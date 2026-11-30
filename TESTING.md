# Steam Deck candidate handoff

This is a community test candidate, not a hardware-validated release.
No Steam Deck was available during development. Record the candidate commit/tag,
Deck model, SteamOS version, Desktop/Gaming Mode and storage type for every report.

## Requirements

- Your original NCAA Football 06 ISO, or an already built NEXT 27 ISO.
- A supported NEXT 27 installer ZIP if building. Source code ZIPs are not installers.
- Your legally obtained, extracted PS2 BIOS ROM (4 or 8 MiB, not a ZIP).
- Extended RAM PCSX2 is bundled; an existing compatible build is optional.
- Space for the new ISO plus safety margin, textures and saves; network for textures.

## Normal path — no terminal required

1. Download AppImage; Properties → Permissions → Is executable; open in Desktop Mode.
2. Choose a directory on internal SSD. Repeat later with microSD, including spaces.
3. Select original ISO and NEXT installation ZIP. Validate/review; inspect plan;
   approve and create. Confirm a new ISO registers automatically.
4. Install textures; verify SLUS-21214 lands under the selected texture root.
5. Keep the bundled Extended RAM emulator selected and import your BIOS. Fresh
   profiles bind the first SDL controller. View + Menu opens the emulator pause
   menu. Open Emulator Settings to customize mappings, then close PCSX2 to return.
6. Finish setup and Play. Confirm textures appear and gameplay reaches a match.
   Save, exit, relaunch and verify save/controller/graphics settings persist.
7. Close/reopen launcher: home appears; no repeated setup. Update textures.
8. Add AppImage to Steam as a non-Steam game; Gamepad with Joystick Trackpad layout;
   launch in Gaming Mode without compatibility/Proton. Test Steam+X keyboard,
   D-pad/left-stick focus, A activation, touchscreen and return after game exit.
9. Repeat on LCD and OLED and on internal/microSD storage.

## Imports and recovery

- Import existing NEXT ISO and texture root. Full verify before trusting an imported
  texture installation whose recorded commit is unknown.
- Import existing PCSX2.ini before opening isolated settings. Confirm the source
  profile remains unchanged and controller/renderer options survive.
- Keep a distinctive user-customs file and a dash-disabled replacement; incremental
  and full sync must preserve them. Review full-sync replacement/deletion warnings.
- Cancel an ISO build; original must remain unchanged. Use Recover and rebuild.
- Cancel texture installation; retry and confirm cached chunks resume.
- Disconnect/reconnect Wi-Fi; verify retry/resume and clear errors. Do not eject SD
  during writes. After interrupted sync, rerun full verification.
- Missing ISO, BIOS, executable, denied permissions, disk full, unsupported ZIP and
  absent GitHub token must yield actionable errors without erasing existing data.
- Replace AppImage with updated candidate; saved setup and data must remain.

## Report

Record PASS/FAIL per step; expected vs actual behavior; UI error text; a screenshot
when useful; and `emulator/PCSX2/launcher-emulator.log` for launch problems. Do not
upload your BIOS, game ISO, GitHub token or private saves. Config and logs can reveal
local paths; review them before sharing.

Automated evidence is recorded separately in BUILD_RESULTS.md and CI. Synthetic
CLI tests and a headless Linux UI smoke test do not establish gameplay validity.
