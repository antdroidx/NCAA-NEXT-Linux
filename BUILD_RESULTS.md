# v0.1.0-rc1 validation — November 30, 2026

Candidate built from `9932e27d2d14d20cf8543740094f35c74f475ece`.
[Linux CI run 46479241207](https://github.com/antdroidx/NCAA-NEXT-Linux/actions/runs/46479241207)
completed successfully on Ubuntu 22.04 x86-64.

## Passed

- Production TypeScript/Vite build.
- Five frontend flow tests at 1280 × 800 using mocked Tauri IPC: storage and ISO
  registration, returning-user launch errors, invalidating changed reviews,
  bundled-emulator selection across launches, and completing bundled setup.
- Fifteen Rust tests covering upstream chunking, controller/profile configuration,
  isolated saves, argument handling, custom/disabled texture preservation and
  excluding GitHub tokens from persisted JSON.
- Actual bundled Linux ISO Builder: synthetic ISO creation, patch review,
  approval/build/verification, invalid approval rejection, unsupported ZIP rejection,
  recovery and preservation of completed/source images.
- Prebuilt Extended RAM emulator startup with its native `-testconfig` option.
- AppImage creation, extraction and launcher startup under Xvfb.
- After AppImage deployment: bundled ISO Builder startup, real bundled Git
  init/commit/sparse-clone operations in paths containing spaces, and bundled
  PCSX2 creating its configuration in an external isolated directory.
- Exact source collection for 25 bundled Git/library source packages, including
  superseded Ubuntu publications, plus ISO Builder and recursive PCSX2 sources.

## Real installation-package check on the development host

The existing ISO Builder 0.4.0 JAR ran on Windows against the user's original
NCAA Football 06 ISO and local NEXT 27 v17.2 legacy installer. Review accepted
352 changes; the build completed with exit code 0 and reached 100% payload
verification. The new ISO is 3,820,001,280 bytes. The original ISO's SHA-256
matched before and after. This validates the builder/package workflow, not Linux
gameplay. That private game output is excluded from Git and distribution artifacts.

## Downloadable artifacts

- `NCAA-NEXT-27-v0.1.0-rc1-x86_64.AppImage`: 150,395,384 bytes.
- SHA-256: `3c5a29aa1a5bccdd1b9b0d018e7e5f168727cec4080fcd2ac4276d3ed13b2cb7`.
- `NCAA-NEXT-27-bundled-component-sources.zip`: exact component sources and manifests.
- `SHA256SUMS.txt`, `TESTING.md`, `THIRD_PARTY_NOTICES.md` and this report.

The downloaded AppImage checksum was compared with the successful CI artifact
before release staging. The release filename changes; its bytes do not.

## Integration history and resolved blockers

[Implementation commits](https://github.com/antdroidx/NCAA-NEXT-Linux/commits/linux-launcher/)
include `299105d` (integration foundation), `ca9e2de` (fresh Deck profiles and source
materials), `1d799c1` (jpackage library resolution) and `9932e27` (verified candidate).

The Linux jpackage distribution has no standalone `java` executable; integration
uses its supported native CLI launcher. Linuxdeploy needs the JVM's private
library directory during bundling. Superseded runner libraries require their
exact historical source publications rather than newer source substitutions.
These packaging issues are resolved in the successful run. PCSX2's emulator
core was neither changed nor rebuilt.

## Community testing still required

No physical Steam Deck LCD/OLED, Gaming Mode, actual Linux gameplay, controller
hardware/performance, or full live texture-pack installation was tested here.
The release is explicitly a community test candidate. Use [TESTING.md](TESTING.md)
for the hardware and full-workflow checklist. No game image, BIOS or texture pack
is distributed with the application.
