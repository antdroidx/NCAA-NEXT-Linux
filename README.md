# NCAA NEXT 27 — Linux / Steam Deck launcher

Test candidate integrating the existing Texture Downloader v2, PS2 ISO Builder
and a pinned, unmodified prebuilt PCSX2 Extended RAM Linux build. No emulator core changes.

Download the [v0.1.0-rc1 pre-release](https://github.com/antdroidx/NCAA-NEXT-Linux/releases/tag/v0.1.0-rc1).
See [validated checks and remaining hardware tests](BUILD_RESULTS.md).

## Install and play

Download the Linux x86-64 AppImage from this repository's Actions artifacts or
prereleases. In Desktop Mode, mark it executable in file Properties and open it.
Add the same AppImage to Steam as a non-Steam game for Gaming Mode, without Proton.

The wizard selects persistent SSD/microSD storage, your original NCAA Football 06
ISO and compatible NEXT installation ZIP. Review the builder's change plan,
approve it and build a new ISO. Your original remains unchanged. Existing NEXT
ISOs can be imported instead. The builder is bundled with its Java runtime.

Install or import textures using the embedded upstream downloader. Git is bundled.
The matching PCSX2 Extended RAM build is included and selected automatically.
Import an extracted BIOS ROM you own. Fresh profiles include SDL controller 0
bindings for the Deck (View + Menu opens the pause menu). You can select an existing
compatible emulator or import an existing PCSX2.ini before opening the profile.
Imported and subsequently customized controller mappings are retained.
Finish setup, then use Play. Exit PCSX2 to return to the launcher.

The bundled PCSX2 binary is the unchanged artifact from upstream Linux workflow
46415795742 at commit b0a46924377f444300e72d46459a22ef440f695d. Its SHA-256 is
verified during packaging. It is not rebuilt or modified. The corresponding
source (including submodules) accompanies the candidate.

## Persistent data

App configuration: `$XDG_DATA_HOME/com.ncaanext.launcher` (Tauri platform default).
Chosen storage holds `isos/`, `textures/`, `bios/`, `emulator/PCSX2/`. PCSX2 receives
an isolated `XDG_CONFIG_HOME`; ordinary system and EmuDeck profiles are untouched.
An adjacent portable.ini is rejected because it bypasses that isolation.
Copied profiles retain renderer/controller options; explicit texture and BIOS
keys are updated. Changing storage does not move or delete existing data.

Texture repository rules, sparse checkout, GitHub Compare updates, hash sync,
retry/resume, user-customs and dash-disabled behavior come from upstream.
Cancellation is cooperative; Git jobs receive SIGTERM. HTTP transfers and retry waits observe cancellation. Repository metadata
requests can take until their configured timeout to return. Retry/verify after interruption.
Full sync retains upstream analysis/warnings before destructive changes.

GitHub tokens use the desktop Secret Service when available; otherwise they are
kept in memory for this session. They are excluded from JSON state. Reenter the
token after reopening if no credential service is available in Gaming Mode.

## Development

On Ubuntu 22.04 x86-64 with Tauri 2 dependencies and GitHub access to staged components: `npm ci`,
`bash scripts/prepare-linux.sh`, `npm run tauri -- dev`.
Release CI builds and smoke-tests an AppImage, runs Rust tests and invokes the
actual bundled builder with synthetic data. It uploads the AppImage, checksums,
test handoff and corresponding bundled component sources.

Launcher version is independent of the downloader's upstream protocol version.
The current integration retains downloader 2.0.3 compatibility.
See [TESTING.md](TESTING.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md),
and [README.upstream.md](README.upstream.md). The modified downloader remains
CC BY-NC 4.0; GPL components are separate processes with their licenses/sources.

Physical Steam Deck LCD/OLED, Gaming Mode and actual gameplay remain unverified
until community testers report results. No original ISO, BIOS or textures are
included in the downloadable application.
