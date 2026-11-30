"""Test the components after linuxdeploy has processed the AppImage contents."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

appdir = Path(sys.argv[1]).resolve()
resources = list(appdir.glob("usr/lib/*/resources"))
assert len(resources) == 1, resources
resources = resources[0]
env = os.environ.copy()
for key in ("APPDIR", "APPIMAGE", "LD_LIBRARY_PATH", "LD_PRELOAD", "QT_PLUGIN_PATH", "QT_QPA_PLATFORM_PLUGIN_PATH"):
    env.pop(key, None)
env["JAVA_TOOL_OPTIONS"] = "-Djava.awt.headless=true"
subprocess.run([str(resources / "iso-builder/bin/PS2-ISO-Builder"), "--version"], env=env, check=True, timeout=30)
git = str(resources / "git/bin/git")
subprocess.run([git, "--version"], env=env, check=True, timeout=30)
with tempfile.TemporaryDirectory(prefix="NEXT packaged test ") as temp:
    work = Path(temp)
    # Real bundled Git operations in a path containing spaces; no network/game data.
    repo = work / "git source"; repo.mkdir()
    subprocess.run([git, "init", str(repo)], env=env, check=True)
    (repo / "fixture.txt").write_text("synthetic integration fixture\n")
    subprocess.run([git, "-C", str(repo), "add", "."], env=env, check=True)
    subprocess.run([git, "-C", str(repo), "-c", "user.name=CI", "-c", "user.email=ci@example.invalid", "commit", "-m", "fixture"], env=env, check=True)
    dest = work / "git clone"
    subprocess.run([git, "clone", "--sparse", str(repo), str(dest)], env=env, check=True)
    assert (dest / "fixture.txt").read_text() == "synthetic integration fixture\n"
    env["XDG_CONFIG_HOME"] = str(work / "isolated config")
    Path(env["XDG_CONFIG_HOME"]).mkdir()
    subprocess.run(["xvfb-run", "-a", str(resources / "pcsx2/AppRun"), "-testconfig"], env=env, check=True, timeout=60)
    assert (Path(env["XDG_CONFIG_HOME"]) / "PCSX2/inis/PCSX2.ini").is_file()
print("PASS: packaged Java/ISO Builder, Git init/commit/sparse clone, Extended RAM PCSX2 isolated startup")
