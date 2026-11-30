use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
static SESSION_TOKEN: Mutex<Option<String>> = Mutex::new(None);
static STATE_WRITE: Mutex<()> = Mutex::new(());
static TOKEN_OVERRIDDEN: AtomicBool = AtomicBool::new(false);
fn token_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("com.ncaanext.launcher", "github-token").map_err(|e| e.to_string())
}

/// Persistent app state
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    /// Path to the PCSX2 textures directory (parent of SLUS folder)
    pub textures_path: Option<String>,
    /// Whether initial installation has been completed
    pub initial_setup_done: bool,
    /// SHA of the last synced commit
    pub last_sync_commit: Option<String>,
    /// Timestamp of when the last sync was performed (ISO 8601 UTC)
    pub last_sync_timestamp: Option<String>,
    /// GitHub API token for higher rate limits
    #[serde(skip_serializing)]
    pub github_token: Option<String>,
    /// Whether the user has acknowledged the sync disclaimer
    #[serde(default)]
    pub sync_disclaimer_acknowledged: bool,
}

/// Get the path to the state file
fn get_state_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    // Ensure directory exists
    fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    Ok(app_data_dir.join("state.json"))
}

/// Load the app state from disk
#[tauri::command]
pub fn load_state(app: AppHandle) -> Result<AppState, String> {
    let state_path = get_state_path(&app)?;

    if !state_path.exists() {
        return Ok(AppState::default());
    }

    let contents = fs::read_to_string(&state_path)
        .map_err(|e| format!("Failed to read state file: {}", e))?;

    let mut state: AppState = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse state file: {}", e))?;
    if let Some(legacy) = state.github_token.take() {
        // Migrate old plaintext storage into the credential service or memory.
        let _ = token_entry().and_then(|e| e.set_password(&legacy).map_err(|e| e.to_string()));
        *SESSION_TOKEN.lock().map_err(|e| e.to_string())? = Some(legacy);
        save_state(app.clone(), state.clone())?;
    }
    let session = SESSION_TOKEN.lock().map_err(|e| e.to_string())?.clone();
    state.github_token = if TOKEN_OVERRIDDEN.load(Ordering::SeqCst) { session } else {
        session.or_else(|| token_entry().ok().and_then(|e| e.get_password().ok()))
    };
    Ok(state)
}

/// Save the app state to disk
#[tauri::command]
pub fn save_state(app: AppHandle, state: AppState) -> Result<(), String> {
    let _lock = STATE_WRITE.lock().map_err(|e| e.to_string())?;
    let state_path = get_state_path(&app)?;

    let contents = serde_json::to_string_pretty(&state)
        .map_err(|e| format!("Failed to serialize state: {}", e))?;

    let temp = state_path.with_extension("json.tmp");
    fs::write(&temp, contents)
        .map_err(|e| format!("Failed to write state file: {}", e))?;
    fs::rename(temp, &state_path).map_err(|e| e.to_string())?;

    Ok(())
}

/// Update just the textures_path in state
#[tauri::command]
pub fn set_textures_path(app: AppHandle, path: String) -> Result<(), String> {
    let mut state = load_state(app.clone())?;
    state.textures_path = Some(path);
    save_state(app, state)
}

/// Mark initial setup as complete and save the commit SHA
#[tauri::command]
pub fn mark_setup_complete(app: AppHandle, commit_sha: String) -> Result<(), String> {
    let mut state = load_state(app.clone())?;
    state.initial_setup_done = true;
    state.last_sync_commit = Some(commit_sha);
    state.last_sync_timestamp = Some(Utc::now().to_rfc3339());
    save_state(app, state)
}

/// Update the last sync commit SHA and timestamp
#[tauri::command]
pub fn update_last_sync_commit(app: AppHandle, commit_sha: String) -> Result<(), String> {
    let mut state = load_state(app.clone())?;
    state.last_sync_commit = Some(commit_sha);
    state.last_sync_timestamp = Some(Utc::now().to_rfc3339());
    save_state(app, state)
}

/// Manually set initial_setup_done (for users who already have textures installed)
#[tauri::command]
pub fn set_initial_setup_done(app: AppHandle, done: bool) -> Result<(), String> {
    let mut state = load_state(app.clone())?;
    state.initial_setup_done = done;
    save_state(app, state)
}

/// Set the GitHub API token
#[tauri::command]
pub fn set_github_token(app: AppHandle, token: String) -> Result<(), String> {
    TOKEN_OVERRIDDEN.store(true, Ordering::SeqCst);
    *SESSION_TOKEN.lock().map_err(|e| e.to_string())? = if token.is_empty() { None } else { Some(token.clone()) };
    if let Ok(entry) = token_entry() {
        if token.is_empty() { let _ = entry.delete_credential(); }
        else { let _ = entry.set_password(&token); }
    }
    let mut state = load_state(app.clone())?;
    state.github_token = if token.is_empty() { None } else { Some(token) };
    save_state(app, state)
}

/// Set the sync disclaimer acknowledged flag
#[tauri::command]
pub fn set_sync_disclaimer_acknowledged(app: AppHandle, acknowledged: bool) -> Result<(), String> {
    let mut state = load_state(app.clone())?;
    state.sync_disclaimer_acknowledged = acknowledged;
    save_state(app, state)
}

#[cfg(test)]
mod credential_tests {
    use super::*;
    #[test]
    fn secrets_never_appear_in_persisted_json() {
        let state = AppState { github_token: Some("test-secret-do-not-persist".into()), ..Default::default() };
        let json = serde_json::to_string(&state).unwrap();
        assert!(!json.contains("test-secret-do-not-persist"));
        assert!(!json.contains("github_token"));
    }
}
