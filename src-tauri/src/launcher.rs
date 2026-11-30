//! Integration only: ISO Builder CLI and unmodified PCSX2 processes.
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering}, Mutex}};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{io::{AsyncBufReadExt, BufReader}, process::Command};

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);
static LAUNCHER_IO: Mutex<()> = Mutex::new(());

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Installation {
    pub storage: String,
    pub original: String,
    pub installer: String,
    pub game_iso: String,
    pub game_version: String,
    pub emulator: String,
    pub bundled_emulator: bool,
    pub high_memory_confirmed: bool,
    pub bios: String,
    pub textures: String,
    pub setup_complete: bool,
}

fn state_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    fs::create_dir_all(&dir).map_err(err)?;
    Ok(dir.join("installation.json"))
}
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn valid_path(value: &str) -> Result<(), String> {
    if value.contains(['\n', '\r', '\0']) { return Err("Paths cannot contain line breaks or NUL.".into()); }
    if !value.is_empty() && !Path::new(value).is_absolute() { return Err("Select an absolute filesystem path.".into()); }
    Ok(())
}
fn require_file(path: &str, label: &str) -> Result<PathBuf, String> {
    valid_path(path)?;
    let p = PathBuf::from(path);
    if !p.is_file() { return Err(format!("{label} missing. Select an existing file in Setup.")); }
    p.canonicalize().map_err(err)
}
#[tauri::command]
pub fn load_installation(app: AppHandle) -> Result<Installation, String> {
    let path = state_path(&app)?;
    if !path.exists() { return Ok(Installation::default()); }
    serde_json::from_str(&fs::read_to_string(path).map_err(err)?).map_err(err)
}
#[tauri::command]
pub fn save_installation(app: AppHandle, installation: Installation) -> Result<Installation, String> {
    let _lock = LAUNCHER_IO.lock().map_err(err)?;
    for path in [&installation.storage, &installation.original, &installation.installer, &installation.game_iso,
        &installation.emulator, &installation.bios, &installation.textures] { valid_path(path)?; }
    if installation.storage.is_empty() { return Err("Choose a persistent storage directory first.".into()); }
    let mut i = installation;
    let bundled = app.path().resource_dir().map_err(err)?.join("resources/pcsx2/AppRun");
    if i.emulator.is_empty() && bundled.is_file() {
        i.bundled_emulator = true;
        i.high_memory_confirmed = true;
    }
    if i.bundled_emulator && !bundled.is_file() { return Err("Bundled emulator is missing. Select an existing Extended RAM build or reinstall the AppImage.".into()); }
    let root = PathBuf::from(&i.storage);
    fs::create_dir_all(&root).map_err(err)?;
    let root = root.canonicalize().map_err(err)?;
    // Never permit data inside the read-only AppImage mount.
    if let Ok(appdir) = std::env::var("APPDIR") {
        if root.starts_with(appdir) { return Err("Choose storage outside the application package.".into()); }
    }
    i.storage = root.to_string_lossy().into();
    if i.textures.is_empty() { i.textures = root.join("textures").to_string_lossy().into(); }
    for path in [root.join("isos"), root.join("emulator/PCSX2/inis"), root.join("bios"), PathBuf::from(&i.textures)] {
        fs::create_dir_all(path).map_err(err)?;
    }
    // Check writability without truncating any existing file.
    let probe = root.join(format!(".next-write-test-{}", std::process::id()));
    fs::OpenOptions::new().write(true).create_new(true).open(&probe).map_err(err)?;
    fs::remove_file(probe).map_err(err)?;
    let path = state_path(&app)?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, serde_json::to_vec_pretty(&i).map_err(err)?).map_err(err)?;
    fs::rename(temp, path).map_err(err)?;
    super::commands::set_textures_path(app, i.textures.clone())?;
    Ok(i)
}

#[tauri::command]
pub fn detect_emulators(app: AppHandle) -> Result<Vec<String>, String> {
    let home = app.path().home_dir().map_err(err)?;
    let mut found = Vec::new();
    for dir in [home.join("Applications"), home.join(".local/bin"), home.join("Emulation/tools"), home.join("Downloads")] {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if entry.path().is_file() && name.contains("pcsx2") {
                    found.push(entry.path().to_string_lossy().into());
                }
            }
        }
    }
    found.sort(); found.dedup(); Ok(found)
}

struct Job;
impl Job {
    fn start() -> Result<Self, String> {
        RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| "Another ISO/emulator operation is running.".to_string())?;
        CANCEL.store(false, Ordering::SeqCst); Ok(Self)
    }
}
impl Drop for Job { fn drop(&mut self) { RUNNING.store(false, Ordering::SeqCst); } }
#[tauri::command]
pub fn cancel_iso_job() { CANCEL.store(true, Ordering::SeqCst); }

fn builder(app: &AppHandle) -> Result<Command, String> {
    let root = app.path().resource_dir().map_err(err)?.join("resources/iso-builder");
    // jpackage's runtime deliberately has no bin/java. Use its supported CLI launcher.
    let executable = root.join("bin/PS2-ISO-Builder");
    if !executable.is_file() { return Err("Bundled ISO Builder is missing. Re-download the complete AppImage.".into()); }
    let mut cmd = Command::new(executable);
    cmd.env("JAVA_TOOL_OPTIONS", "-Djava.awt.headless=true").env_remove("LD_LIBRARY_PATH").env_remove("LD_PRELOAD");
    Ok(cmd)
}

async fn run_builder(app: &AppHandle, mut cmd: Command) -> Result<String, String> {
    use std::process::Stdio;
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    let mut child = cmd.spawn().map_err(|e| format!("Could not start ISO Builder: {e}"))?;
    let stdout = child.stdout.take().ok_or("Missing builder stdout")?;
    let stderr = child.stderr.take().ok_or("Missing builder stderr")?;
    let a = app.clone();
    let output = tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines(); let mut text = String::new();
        while let Some(line) = lines.next_line().await.map_err(err)? {
            let _ = a.emit("iso-progress", &line);
            text.push_str(&line); text.push('\n');
        }
        Ok::<_, String>(text)
    });
    let a = app.clone();
    let errors = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines(); let mut tail = Vec::new();
        while let Some(line) = lines.next_line().await.map_err(err)? {
            let _ = a.emit("iso-progress", &line); tail.push(line);
            if tail.len() > 30 { tail.remove(0); }
        }
        Ok::<_, String>(tail.join("\n"))
    });
    let mut cancelled = false;
    let status = loop {
        if CANCEL.load(Ordering::SeqCst) && !cancelled {
            cancelled = true;
            #[cfg(unix)]
            if let Some(pid) = child.id() { unsafe { libc::kill(pid as i32, libc::SIGTERM); } }
            #[cfg(not(unix))]
            child.start_kill().map_err(err)?;
        }
        if let Some(status) = child.try_wait().map_err(err)? { break status; }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    };
    let out = output.await.map_err(err)??; let errors = errors.await.map_err(err)??;
    if cancelled { return Err("ISO operation cancelled. Sources retained. Use Recover interrupted build before retrying if needed.".into()); }
    if !status.success() { return Err(format!("ISO Builder failed ({status}):\n{errors}")); }
    Ok(out)
}

#[tauri::command]
pub async fn review_iso(app: AppHandle) -> Result<String, String> {
    let _job = Job::start()?;
    let i = load_installation(app.clone())?;
    let original = require_file(&i.original, "Original NCAA Football 06 ISO")?;
    let installer = require_file(&i.installer, "NEXT installer ZIP")?;
    let mut cmd = builder(&app)?;
    cmd.arg("review").arg("--original").arg(original).arg("--installer").arg(installer);
    run_builder(&app, cmd).await
}
#[tauri::command]
pub async fn build_iso(app: AppHandle, approval: String) -> Result<Installation, String> {
    let _job = Job::start()?;
    if approval.is_empty() { return Err("Review the source and package before creating the ISO.".into()); }
    let mut i = load_installation(app.clone())?;
    let mut cmd = builder(&app)?;
    cmd.arg("ncaa").arg("--original").arg(require_file(&i.original, "Original ISO")?)
        .arg("--installer").arg(require_file(&i.installer, "Installer ZIP")?)
        .arg("--output").arg(Path::new(&i.storage).join("isos")).arg("--approval").arg(approval);
    let output = run_builder(&app, cmd).await?;
    let path = output.lines().rev().find(|s| s.trim().to_lowercase().ends_with(".iso")).ok_or("Builder did not report its output ISO.")?;
    i.game_iso = require_file(path.trim(), "Completed ISO")?.to_string_lossy().into();
    if i.game_version.trim().is_empty() { i.game_version = "NEXT 27 (user-selected package)".into(); }
    save_installation(app, i)
}
#[tauri::command]
pub async fn recover_iso(app: AppHandle) -> Result<String, String> {
    let _job = Job::start()?;
    let i = load_installation(app.clone())?;
    let mut cmd = builder(&app)?;
    cmd.arg("recover").arg("--output").arg(Path::new(&i.storage).join("isos"));
    run_builder(&app, cmd).await
}

/// Update only explicitly owned INI keys; preserve imported renderer/controller options.
fn set_ini(text: &str, section: &str, key: &str, value: &str) -> String {
    let header = format!("[{section}]");
    let mut result = Vec::<String>::new(); let mut inside = false; let mut seen = false; let mut written = false;
    for line in text.lines() {
        if line.trim().starts_with('[') {
            if inside && !written { result.push(format!("{key} = {value}")); written = true; }
            inside = line.trim() == header; seen |= inside;
        }
        if inside && line.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            if !written { result.push(format!("{key} = {value}")); written = true; }
        } else { result.push(line.into()); }
    }
    if !written {
        if !seen { result.push(header); }
        result.push(format!("{key} = {value}"));
    }
    result.join("\n") + "\n"
}
fn prepare_profile(i: &Installation) -> Result<PathBuf, String> {
    let root = Path::new(&i.storage).join("emulator/PCSX2");
    fs::create_dir_all(root.join("inis")).map_err(err)?;
    let ini = root.join("inis/PCSX2.ini");
    let mut text = if ini.exists() { fs::read_to_string(&ini).map_err(err)? } else { String::new() };
    for (section, key, value) in [
        ("Folders", "Textures", i.textures.clone()),
        ("Folders", "Bios", Path::new(&i.bios).parent().unwrap_or(Path::new("")).to_string_lossy().into()),
        ("Filenames", "BIOS", Path::new(&i.bios).file_name().unwrap_or_default().to_string_lossy().into()),
        ("EmuCore/GS", "LoadTextureReplacements", "true".into()),
    ] { text = set_ini(&text, section, key, &value); }
    // Imported profiles may contain absolute EmuDeck save paths. Keep all writes
    // inside this installation while retaining renderer and controller options.
    for (key, dir) in [("MemoryCards", "memcards"), ("Savestates", "sstates"),
        ("Snapshots", "snaps"), ("Logs", "logs"), ("Cache", "cache"),
        ("Cheats", "cheats"), ("CheatsWS", "cheats_ws"), ("InputProfiles", "inputprofiles")] {
        let path = root.join(dir);
        fs::create_dir_all(&path).map_err(err)?;
        text = set_ini(&text, "Folders", key, &path.to_string_lossy());
    }
    fs::write(&ini, text).map_err(err)?;
    Ok(root)
}
fn deck_controller_defaults(text: &str) -> String {
    let mut text = set_ini(text, "InputSources", "SDL", "true");
    text = set_ini(&text, "Pad1", "Type", "DualShock2");
    for (key, binding) in [("Cross", "A"), ("Circle", "B"), ("Square", "X"), ("Triangle", "Y"),
        ("Up", "DPadUp"), ("Down", "DPadDown"), ("Left", "DPadLeft"), ("Right", "DPadRight"),
        ("Select", "Back"), ("Start", "Start"), ("L1", "LeftShoulder"), ("R1", "RightShoulder"),
        ("L2", "+LeftTrigger"), ("R2", "+RightTrigger"), ("L3", "LeftStick"), ("R3", "RightStick"),
        ("LUp", "-LeftY"), ("LDown", "+LeftY"), ("LLeft", "-LeftX"), ("LRight", "+LeftX"),
        ("RUp", "-RightY"), ("RDown", "+RightY"), ("RLeft", "-RightX"), ("RRight", "+RightX"),
    ] { text = set_ini(&text, "Pad1", key, &format!("SDL-0/{binding}")); }
    set_ini(&text, "Hotkeys", "OpenPauseMenu", "SDL-0/Back & SDL-0/Start")
}
#[tauri::command]
pub fn import_profile(app: AppHandle, source: String) -> Result<(), String> {
    let i = load_installation(app)?;
    let source = require_file(&source, "PCSX2.ini")?;
    let dest = Path::new(&i.storage).join("emulator/PCSX2/inis/PCSX2.ini");
    // Import is a copy. Never overwrite an already configured isolated profile.
    let data = fs::read(source).map_err(err)?;
    use std::io::Write;
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(dest)
        .map_err(|e| format!("Profile import failed (existing profiles are retained): {e}"))?;
    file.write_all(&data).map_err(err)
}
#[tauri::command]
pub fn import_bios(app: AppHandle, source: String) -> Result<Installation, String> {
    let mut i = load_installation(app.clone())?;
    let source = require_file(&source, "Extracted BIOS file (.bin/.rom)")?;
    let size = fs::metadata(&source).map_err(err)?.len();
    if size != 4 * 1024 * 1024 && size != 8 * 1024 * 1024 { return Err("Select an extracted 4 or 8 MiB PS2 BIOS ROM, not a ZIP archive. PCSX2 validates the ROM when opened.".into()); }
    let dest = Path::new(&i.storage).join("bios").join(source.file_name().ok_or("Invalid BIOS filename")?);
    if dest.exists() {
        if fs::read(&dest).map_err(err)? != fs::read(&source).map_err(err)? { return Err("A different BIOS with this name already exists; rename the source before importing.".into()); }
    } else {
        use std::io::Write;
        fs::OpenOptions::new().write(true).create_new(true).open(&dest).map_err(err)?
            .write_all(&fs::read(&source).map_err(err)?).map_err(err)?;
    }
    i.bios = dest.to_string_lossy().into(); save_installation(app, i)
}

pub fn emulator_args(game: Option<&str>) -> Vec<String> {
    match game { Some(path) => vec!["-batch".into(), "-fullscreen".into(), "--".into(), path.into()], None => vec![] }
}
#[tauri::command]
pub async fn launch_emulator(app: AppHandle, settings: bool) -> Result<(), String> {
    let _job = Job::start()?;
    let i = load_installation(app.clone())?;
    let selected = if i.bundled_emulator {
        app.path().resource_dir().map_err(err)?.join("resources/pcsx2/AppRun").to_string_lossy().to_string()
    } else { i.emulator.clone() };
    // Do not canonicalize AppRun: the upstream wrapper needs its original location.
    require_file(&selected, "PCSX2 Extended RAM executable")?;
    let exe = PathBuf::from(selected);
    if !i.high_memory_confirmed { return Err("Confirm that the selected PCSX2 build is the NCAA NEXT Extended RAM version.".into()); }
    if exe.parent().unwrap().join("portable.ini").exists() { return Err("This emulator has portable.ini beside it and would ignore the isolated configuration. Select a non-portable build/AppImage.".into()); }
    if !settings { require_file(&i.game_iso, "Installed game ISO")?; require_file(&i.bios, "PS2 BIOS")?; }
    // Let the selected emulator generate its own schema and controller defaults.
    // No invented SettingsVersion or command-line flags.
    let ini = Path::new(&i.storage).join("emulator/PCSX2/inis/PCSX2.ini");
    if !ini.exists() {
        let mut init = Command::new(&exe);
        for key in ["APPIMAGE", "APPDIR", "LD_LIBRARY_PATH", "LD_PRELOAD", "QT_PLUGIN_PATH", "QT_QPA_PLATFORM_PLUGIN_PATH"] { init.env_remove(key); }
        let status = init.env("XDG_CONFIG_HOME", Path::new(&i.storage).join("emulator"))
            .arg("-testconfig").status().await.map_err(err)?;
        if !status.success() || !ini.exists() { return Err("PCSX2 could not initialize the isolated profile. Check this build's Linux dependencies.".into()); }
        let text = fs::read_to_string(&ini).map_err(err)?;
        // Only new profiles receive defaults. Never replace imported/custom bindings.
        fs::write(&ini, deck_controller_defaults(&text)).map_err(err)?;
    }
    let profile = {
        let _lock = LAUNCHER_IO.lock().map_err(err)?;
        prepare_profile(&i)?
    };
    let log = fs::OpenOptions::new().create(true).append(true).open(profile.join("launcher-emulator.log")).map_err(err)?;
    let mut cmd = Command::new(&exe);
    // Remove AppImage loader variables only from the child, so Qt doesn't load Tauri's libraries.
    for key in ["APPIMAGE", "APPDIR", "LD_LIBRARY_PATH", "LD_PRELOAD", "QT_PLUGIN_PATH", "QT_QPA_PLATFORM_PLUGIN_PATH"] { cmd.env_remove(key); }
    cmd.env("XDG_CONFIG_HOME", Path::new(&i.storage).join("emulator"))
        .args(emulator_args(if settings { None } else { Some(&i.game_iso) }))
        .stdout(log.try_clone().map_err(err)?).stderr(log);
    let _ = app.emit("game-status", "running");
    let result = cmd.status().await.map_err(|e| format!("Could not launch PCSX2: {e}. Check that the Linux executable has permission to run."));
    let _ = app.emit("game-status", "stopped");
    let status = result?;
    if !status.success() { return Err(format!("PCSX2 exited with {status}. See {}", profile.join("launcher-emulator.log").display())); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn preserves_settings_and_inserts_missing_keys() {
        let text = "[Pad1]\nType = DualShock2\n[EmuCore/GS]\nRenderer = 12\nLoadTextureReplacements = false\n[Folders]\nTextures = old\n";
        let updated = set_ini(text, "Folders", "Textures", "/media/SD Card/textures");
        let updated = set_ini(&updated, "EmuCore/GS", "LoadTextureReplacements", "true");
        assert!(updated.contains("Renderer = 12")); assert!(updated.contains("Type = DualShock2"));
        assert!(updated.contains("Textures = /media/SD Card/textures"));
        assert!(!updated.contains("LoadTextureReplacements = false"));
        assert_eq!(set_ini(&updated, "EmuCore/GS", "LoadTextureReplacements", "true"), updated);
        assert!(set_ini("[Folders]\nBios = bios\n[Pad1]\nType = DualShock2\n", "Folders", "Textures", "tex").contains("Textures = tex\n[Pad1]"));
    }
    #[test] fn launch_arguments_preserve_spaces_and_no_shell_expansion() {
        let game = "/media/SD Card/$(touch nope).iso";
        assert_eq!(emulator_args(Some(game)), vec!["-batch", "-fullscreen", "--", game]);
        assert!(emulator_args(None).is_empty());
    }
    #[test] fn rejects_ini_injection_and_relative_paths() {
        assert!(valid_path("/games/a\n[Folders]").is_err());
        assert!(valid_path("relative.iso").is_err());
    }
    #[test] fn imported_profile_preserves_controller_but_isolates_saves() {
        let root = std::env::temp_dir().join(format!("next-profile-test-{}", std::process::id()));
        let inis = root.join("emulator/PCSX2/inis");
        fs::create_dir_all(&inis).unwrap();
        fs::write(inis.join("PCSX2.ini"), "[UI]\nSettingsVersion = 1\n[Pad1]\nCross = SDL-0/A\n[EmuCore/GS]\nRenderer = 12\n[Folders]\nMemoryCards = /existing/emudeck/memcards\n").unwrap();
        let i = Installation { storage: root.to_string_lossy().into(), textures: root.join("textures").to_string_lossy().into(), bios: root.join("bios/test.bin").to_string_lossy().into(), ..Default::default() };
        prepare_profile(&i).unwrap();
        let text = fs::read_to_string(inis.join("PCSX2.ini")).unwrap();
        assert!(text.contains("Cross = SDL-0/A"));
        assert!(text.contains("Renderer = 12"));
        assert!(text.contains("LoadTextureReplacements = true"));
        assert!(!text.contains("/existing/emudeck/memcards"));
        assert!(root.join("emulator/PCSX2/memcards").is_dir());
        fs::remove_dir_all(root).unwrap();
    }
    #[test] fn deck_default_binding_names_match_sdl_profile_format() {
        let text = deck_controller_defaults("[UI]\nSettingsVersion = 1\n");
        assert!(text.contains("Cross = SDL-0/A"));
        assert!(text.contains("LUp = SDL-0/-LeftY"));
        assert!(text.contains("R2 = SDL-0/+RightTrigger"));
        assert!(text.contains("SDL = true"));
    }
}
