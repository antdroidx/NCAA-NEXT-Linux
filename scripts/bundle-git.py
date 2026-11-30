"""Bundle distro Git, non-glibc dependencies, licenses and source provenance."""
from pathlib import Path
import os
import re
import shutil
import subprocess
root = Path("src-tauri/resources/git")
for part in ("bin/native", "lib", "libexec", "share", "notices"):
    (root / part).mkdir(parents=True, exist_ok=True)
git_binary = Path(shutil.which("git"))
native = (root / "bin/native/git").resolve()
shutil.copy2(git_binary, native)
def copy_helper(source, dest):
    if os.path.samefile(source, git_binary):
        Path(dest).symlink_to(os.path.relpath(native, Path(dest).parent))
        return dest
    return shutil.copy2(source, dest)
git_exec = subprocess.check_output(["git", "--exec-path"], text=True).strip()
shutil.copytree(git_exec, root / "libexec", dirs_exist_ok=True, symlinks=False, copy_function=copy_helper)
shutil.copytree("/usr/share/git-core", root / "share/git-core", dirs_exist_ok=True)
packages = {"git", "git-man"}
glibc = re.compile(r"^(libc\.|libm\.|libpthread\.|libdl\.|librt\.|libresolv\.|libutil\.|ld-linux)")
pending = [native] + list((root / "libexec").iterdir())
visited = set()
while pending:
    file = pending.pop()
    if not file.is_file() or file.resolve() in visited:
        continue
    visited.add(file.resolve())
    libs = subprocess.run(["ldd", str(file)], capture_output=True, text=True).stdout
    for match in re.finditer(r"=> (/\S+)", libs):
        source = Path(match[1])
        if glibc.match(source.name):
            continue
        dest = root / "lib" / source.name
        if not dest.exists():
            shutil.copy2(source, dest)
            pending.append(dest)
            owner = subprocess.run(["dpkg-query", "-S", str(source)], capture_output=True, text=True).stdout
            if not owner:
                owner = subprocess.run(["dpkg-query", "-S", str(source.resolve())], capture_output=True, text=True).stdout
            if owner:
                packages.add(owner.split(": ")[0])
wrapper = root / "bin/git"
wrapper.write_text('''#!/bin/sh
set -eu
base=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
export GIT_EXEC_PATH="$base/libexec"
export GIT_TEMPLATE_DIR="$base/share/git-core/templates"
export LD_LIBRARY_PATH="$base/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$base/bin/native/git" "$@"
''')
wrapper.chmod(0o755)
sources = set()
versions = []
for package in sorted(packages):
    data = subprocess.check_output(["dpkg-query", "-W", "-f", "${binary:Package} ${Version} ${source:Package}=${source:Version}", package], text=True)
    versions.append(data)
    sources.add(data.split()[-1])
    copyright_file = Path("/usr/share/doc") / package.split(":")[0] / "copyright"
    if copyright_file.exists():
        shutil.copy2(copyright_file, root / "notices" / (package.replace(":", "_") + "-copyright"))
(root / "notices/packages.txt").write_text("\n".join(versions) + "\n")
Path(".build/git-source-packages.txt").write_text("\n".join(sorted(sources)) + "\n")
print(f"Bundled Git and {len(list((root / 'lib').iterdir()))} libraries")
