import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, confirm } from "@tauri-apps/plugin-dialog";
import TextureManager from "./TextureManager";
import { useController } from "./useController";

interface Installation {
  storage: string; original: string; installer: string; game_iso: string;
  game_version: string; emulator: string; bundled_emulator: boolean; high_memory_confirmed: boolean;
  bios: string; textures: string; setup_complete: boolean;
}
const empty: Installation = { storage: "", original: "", installer: "", game_iso: "", game_version: "", emulator: "", bundled_emulator: false, high_memory_confirmed: false, bios: "", textures: "", setup_complete: false };
type Screen = "home" | "setup" | "iso" | "textures" | "help";
const steps = ["Storage", "Original ISO", "NEXT package", "Create ISO", "Textures", "Emulator & BIOS", "Play"];

export default function App() {
  const [installation, setInstallation] = useState<Installation>(empty);
  const [screen, setScreen] = useState<Screen>("home");
  const [step, setStep] = useState(0);
  const [busy, setBusy] = useState("");
  const [textureBusy, setTextureBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [output, setOutput] = useState<string[]>([]);
  const [review, setReview] = useState("");
  const [approval, setApproval] = useState("");
  const [candidates, setCandidates] = useState<string[]>([]);
  const [textureStatus, setTextureStatus] = useState("Not checked");
  const [loaded, setLoaded] = useState(false);
  const locked = !!busy || textureBusy;
  useController();

  useEffect(() => {
    invoke<Installation>("load_installation").then(i => {
      setInstallation(i); setScreen(i.setup_complete ? "home" : "setup");
    }).catch(e => setError(String(e))).finally(() => setLoaded(true));
    const unlisten = listen<string>("iso-progress", e => setOutput(lines => [...lines.slice(-149), e.payload]));
    return () => { void unlisten.then(fn => fn()); };
  }, []);

  async function task(label: string, action: () => Promise<void>) {
    setBusy(label); setError(""); setNotice("");
    try { await action(); } catch (e) { setError(String(e)); } finally { setBusy(""); }
  }
  async function save(value = installation) {
    const saved = await invoke<Installation>("save_installation", { installation: value });
    setInstallation(saved); return saved;
  }
  function change(key: keyof Installation, value: string | boolean) {
    setInstallation(i => ({ ...i, [key]: value, ...(key === "emulator" ? { bundled_emulator: false, high_memory_confirmed: false } : {}) }));
    if (key === "original" || key === "installer" || key === "storage") { setApproval(""); setReview(""); }
  }
  async function pick(key: keyof Installation, directory = false, extensions?: string[]) {
    try {
      const path = await open({ directory, multiple: false, filters: extensions ? [{ name: key === "installer" ? "NEXT installation ZIP" : "Game image", extensions }] : undefined });
      if (typeof path === "string") { change(key, path); }
    } catch (e) { setError(String(e)); }
  }
  function field(key: keyof Installation, label: string, directory = false, extensions?: string[]) {
    return <label className="path-field"><span>{label}</span><div><input aria-label={label} value={String(installation[key])} disabled={locked} onChange={e => change(key, e.target.value)} placeholder="Choose a location…" />
      <button disabled={locked} onClick={() => void pick(key, directory, extensions)}>Browse</button></div></label>;
  }
  async function doReview() {
    await save(); setOutput([]); setApproval("");
    const text = await invoke<string>("review_iso"); setReview(text);
    const token = /Approval token:\s*(\S+)/.exec(text)?.[1];
    if (!token) { throw new Error("Builder did not provide an approval token. Check the review output."); }
    setApproval(token);
  }
  async function doBuild() {
    await save(); setOutput([]);
    setInstallation(await invoke<Installation>("build_iso", { approval }));
    setNotice("ISO verified and registered. Your original ISO is unchanged."); setApproval("");
  }
  async function checkTextures() {
    const state = await invoke<{ initial_setup_done: boolean; last_sync_timestamp: string | null }>("load_state");
    setTextureStatus(state.initial_setup_done ? `Installed · last sync ${state.last_sync_timestamp ? new Date(state.last_sync_timestamp).toLocaleDateString() : "unknown"}` : "Not installed / imported");
  }
  useEffect(() => { if (loaded && !textureBusy) { void checkTextures().catch(e => setError(String(e))); } }, [screen, loaded, textureBusy]);
  async function launch(settings = false) {
    await save(); await invoke("launch_emulator", { settings });
  }
  const isoPanel = <>
    {field("original", "Original NCAA Football 06 ISO", false, ["iso"])}
    {field("installer", "NEXT 27 installation ZIP", false, ["zip"])}
    <label className="path-field"><span>Installed version label (from your package)</span><input disabled={locked} value={installation.game_version} onChange={e => change("game_version", e.target.value)} placeholder="For example: NEXT 27 v17.2" /></label>
    <p>Review validates the source and detects supported patch-manifest or legacy installer layouts. Unsupported ZIPs are rejected by the original builder.</p>
    <div className="actions"><button disabled={locked || !installation.original || !installation.installer || !installation.storage} onClick={() => void task("Reviewing package", doReview)}>1. Validate & review</button>
      <button className="primary" disabled={locked || !approval} onClick={() => void task("Building and verifying ISO", doBuild)}>2. Approve review & create ISO</button>
      <button disabled={locked || !installation.storage} onClick={() => void task("Recovering", async () => {
        if (await confirm("Discard only the ISO Builder's recognized incomplete jobs? Completed ISOs and sources are retained.", { title: "Recover interrupted build", kind: "warning" })) {
          await save(); setNotice(await invoke<string>("recover_iso"));
        }
      })}>Recover interrupted build</button></div>
    {review && <details open><summary>Review changes before approving</summary><pre>{review}</pre></details>}
    {installation.game_iso && <p className="success">Registered ISO: {installation.game_iso}</p>}
  </>;
  const emulatorPanel = <>
    <p>The verified prebuilt Linux emulator from <strong>JDHalfrack’s ncaa-next-highmem-fix branch</strong> is included. You may also select an existing compatible Extended RAM build.</p>
    {installation.bundled_emulator && <p className="success">Bundled PCSX2 Extended RAM is selected. No separate emulator download needed.</p>}
    <button disabled={locked || !installation.storage} onClick={() => void task("Selecting bundled emulator", async () => { await save({ ...installation, emulator: "", bundled_emulator: true, high_memory_confirmed: true }); })}>Use bundled Extended RAM emulator</button>
    {field("emulator", "PCSX2 Extended RAM executable or AppImage")}
    <div className="actions"><button disabled={locked} onClick={() => void task("Finding PCSX2", async () => setCandidates(await invoke<string[]>("detect_emulators")))}>Find installed PCSX2</button></div>
    {candidates.map(path => <button className="candidate" disabled={locked} key={path} onClick={() => { change("emulator", path); change("high_memory_confirmed", false); }}>{path}</button>)}
    {!installation.bundled_emulator && <label className="check"><input type="checkbox" disabled={locked} checked={installation.high_memory_confirmed} onChange={e => change("high_memory_confirmed", e.target.checked)} />I confirm this is the NCAA NEXT Extended RAM build.</label>}
    <p className="muted">Filename detection cannot verify the high-memory patch. Configurations and saves use {installation.storage || "your storage directory"}/emulator/PCSX2. Existing system and EmuDeck settings stay separate.</p>
    <div className="actions"><button disabled={locked || !installation.storage} onClick={() => void task("Importing BIOS", async () => {
      await save(); const source = await open({ multiple: false, title: "Select your extracted PS2 BIOS ROM (not ZIP)" });
      if (typeof source === "string") setInstallation(await invoke<Installation>("import_bios", { source }));
    })}>Import your BIOS ROM</button>
    <button disabled={locked || !installation.storage} onClick={() => void task("Importing profile", async () => {
      await save(); const source = await open({ multiple: false, title: "Copy existing PCSX2.ini into isolated profile", filters: [{ name: "PCSX2 configuration", extensions: ["ini"] }] });
      if (typeof source === "string") { await invoke("import_profile", { source }); setNotice("Profile copied. Original configuration retained."); }
    })}>Import PCSX2.ini / controller mappings</button>
    <button disabled={locked || (!installation.emulator && !installation.bundled_emulator) || !installation.storage} onClick={() => void task("PCSX2 settings open — close PCSX2 to return", () => launch(true))}>Open emulator settings & configure controller</button></div>
    <p>{installation.bios ? `BIOS imported: ${installation.bios}` : "Import an extracted BIOS ROM that you own. ZIP archives must be extracted first."}</p>
    <p>Fresh profiles include Steam Deck bindings for SDL controller 0. View + Menu opens the pause menu. In PCSX2 Settings → Controllers you can customize mappings or map another controller. Imported mappings are retained. Steam’s Gamepad layout exposes the Deck controls in Gaming Mode.</p>
  </>;
  const texturesPanel = <>
    <p>The original Texture Downloader v2 handles installation, incremental updates, verification, retries and custom texture preservation. The selected directory is automatically shared with the isolated emulator profile.</p>
    <p className="muted">Texture root: {installation.textures || "Choose storage first"}. GitHub authentication applies to updates.</p>
    {!!installation.storage && <TextureManager onBusyChange={setTextureBusy} onPathChange={path => setInstallation(i => ({ ...i, textures: path }))} />}
  </>;

  if (!loaded) return <main className="launcher"><p>Loading your installation…</p></main>;
  return <div className="launcher">
    <header className="launcher-header"><div><span className="eyebrow">STEAM DECK / LINUX · TEST CANDIDATE</span><h1>NCAA <strong>NEXT 27</strong></h1></div><span className="badge">All-in-one launcher</span></header>
    <nav aria-label="Main navigation">{([ ["home", "Home"], ["setup", "Setup & storage"], ["iso", "Rebuild / update ISO"], ["textures", "Update textures"], ["help", "Steam & testing"] ] as [Screen, string][]).map(([id, title]) => <button key={id} disabled={locked} aria-current={screen === id ? "page" : undefined} onClick={() => setScreen(id)}>{title}</button>)}</nav>
    <main>
      {error && <div className="alert" role="alert">{error}</div>}
      {notice && <div className="success" role="status">{notice}</div>}
      {busy && <div className="job" role="status"><span className="pulse" />{busy}
        {(busy.includes("Building") || busy.includes("Reviewing")) && <button onClick={() => void invoke("cancel_iso_job")}>Cancel ISO operation</button>}</div>}
      {screen === "home" && <>
        <section className="hero"><span className="eyebrow">YOUR GAME. READY WHEN YOU ARE.</span><h2>College football,<br />on your Deck.</h2>
          <p>{installation.game_version || "NEXT 27 · version not recorded"}</p>
          <button className="play" disabled={locked || !installation.game_iso || !installation.bios || (!installation.emulator && !installation.bundled_emulator) || !installation.high_memory_confirmed} onClick={() => void task("Game running — exit PCSX2 to return", () => launch())}>▶ Play NCAA NEXT 27</button>
          <p className="muted">{installation.game_iso ? installation.game_iso : "Complete setup or import your existing ISO to get started."}</p></section>
        <section className="status-grid"><article><h3>Installation</h3><p>{installation.setup_complete ? "Setup saved" : "Setup incomplete"}</p></article><article><h3>Textures</h3><p>{textureStatus}</p></article><article><h3>Emulator</h3><p>{installation.bundled_emulator ? "Bundled Extended RAM" : installation.emulator ? (installation.high_memory_confirmed ? "Extended RAM confirmed by user" : "Compatibility confirmation required") : "Not configured"}</p></article></section>
        <section className="panel"><h2>Manage installation</h2><div className="actions"><button disabled={locked} onClick={() => { setStep(5); setScreen("setup"); }}>Emulator settings</button><button disabled={locked} onClick={() => { setStep(0); setScreen("setup"); }}>Storage settings</button><button disabled={locked} onClick={() => void task("Changing game ISO", async () => {
          const path = await open({ multiple: false, filters: [{ name: "Installed NEXT ISO", extensions: ["iso"] }] });
          if (typeof path === "string") await save({ ...installation, game_iso: path, game_version: "NEXT 27 (imported; version unverified)" });
        })}>Change game ISO</button></div></section>
      </>}
      {screen === "setup" && <section className="panel"><h2>Setup · {steps[step]}</h2>
        <ol className="steps">{steps.map((name, index) => <li key={name}><button disabled={locked} aria-current={step === index ? "step" : undefined} onClick={() => setStep(index)}>{index + 1}. {name}</button></li>)}</ol>
        {step === 0 && <><p>Choose persistent storage on the internal SSD or microSD. Allow space for a new ISO, the texture pack and saves. Changing this location uses a separate emulator profile; existing data is retained in its original location.</p>{field("storage", "Installation directory", true)}{field("textures", "Texture root (optional: import existing directory containing SLUS-21214)", true)}<button disabled={locked || !installation.storage} onClick={() => void task("Saving storage", async () => { await save(); setNotice("Storage saved. ISOs, BIOS and emulator data remain outside the application."); })}>Save storage</button></>}
        {step === 1 && <>{field("original", "Your original NCAA Football 06 ISO", false, ["iso"])}<p>The source is validated by the builder together with your installation package in step 4.</p><button disabled={locked || !installation.storage} onClick={() => void task("Importing existing game", async () => {
          const path = await open({ multiple: false, filters: [{ name: "Existing NEXT ISO", extensions: ["iso"] }] });
          if (typeof path === "string") { await save({ ...installation, game_iso: path, game_version: "NEXT 27 (imported; version unverified)" }); setStep(4); }
        })}>I already have a NEXT ISO — import it</button></>}
        {step === 2 && <>{field("installer", "Downloaded NEXT 27 installation ZIP", false, ["zip"])}<p>Select an official supported patch ZIP. The review in the next step checks its contents; a GitHub source archive is not automatically an installation package.</p></>}
        {step === 3 && isoPanel}
        {step === 4 && texturesPanel}
        {step === 5 && emulatorPanel}
        {step === 6 && <><p>Your original game and BIOS are never included in distribution packages. Complete the checklist below, then save setup.</p><ul><li>Game ISO: {installation.game_iso || "Missing"}</li><li>BIOS: {installation.bios || "Missing"}</li><li>Emulator: {installation.bundled_emulator ? "Bundled Extended RAM" : installation.emulator || "Missing"}</li><li>Textures: {textureStatus}</li></ul><button className="primary" disabled={locked || !installation.game_iso || !installation.bios || (!installation.emulator && !installation.bundled_emulator) || !installation.high_memory_confirmed} onClick={() => void task("Finishing setup", async () => { await save({ ...installation, setup_complete: true }); setScreen("home"); })}>Finish setup & go home</button></>}
        <div className="wizard-actions"><button disabled={locked || step === 0} onClick={() => setStep(step - 1)}>Back</button><button className="primary" disabled={locked || step === 6 || !installation.storage} onClick={() => void task("Saving setup", async () => { await save(); setStep(step + 1); })}>Save & continue</button></div>
      </section>}
      {screen === "iso" && <section className="panel"><h2>Rebuild or update game ISO</h2>{isoPanel}</section>}
      {screen === "textures" && <section className="panel"><h2>Install, update & repair textures</h2>{texturesPanel}</section>}
      {screen === "help" && <section className="panel"><h2>Steam Deck test candidate</h2><p>In Desktop Mode: download the AppImage, open Properties → Permissions → “Is executable”, then open it. No root or SteamOS partition changes are needed.</p><p>Add it to Steam using Games → Add a Non-Steam Game → Browse. Select the AppImage and use the Gamepad with Joystick Trackpad layout. Launch it in Gaming Mode without Proton. Steam + X opens the on-screen keyboard.</p><p>Use touch, mouse, Tab / Shift+Tab, or controller D-pad / left stick to move focus. A activates the focused control. B closes an open dialog where supported.</p><p>Tester checklist: install on internal SSD and microSD; review and build a real package; interrupt and resume textures; check user-customs and dash-disabled files; import BIOS and controller mappings; play a game; exit and relaunch; update textures without repeating setup. Test LCD and OLED, Desktop and Gaming modes.</p><p>Physical Deck tests and actual gameplay are pending community testing. Automated Linux process tests do not establish hardware compatibility.</p><p>Keep your installation folder when replacing the AppImage. Do not move or disconnect the SD card during a build or sync.</p></section>}
      {output.length > 0 && <details className="panel" open={!!busy}><summary>ISO Builder progress</summary><pre aria-live="polite">{output.join("\n")}</pre></details>}
    </main><footer>NCAA NEXT 27 · Linux x86-64 · Built on Texture Downloader v2 and PS2 ISO Builder · No game or BIOS included</footer>
  </div>;
}
