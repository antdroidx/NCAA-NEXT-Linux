"""Real bundled CLI integration using synthetic data; no disc image or BIOS."""
from pathlib import Path
import subprocess
import tempfile
import zipfile
import re
root = Path("src-tauri/resources/iso-builder").resolve()
cli = [str(root / "lib/runtime/bin/java"), "-Djava.awt.headless=true", "-jar", str(root / "lib/app/PS2-ISO-Builder-0.4.0.jar")]
def run(*args, ok=True):
    p = subprocess.run(cli + list(map(str, args)), capture_output=True, text=True)
    assert (p.returncode == 0) == ok, (p.stdout, p.stderr)
    return p.stdout
with tempfile.TemporaryDirectory(prefix="NEXT integration ") as temp:
    work = Path(temp)
    game = work / "game"; game.mkdir()
    (game / "SYSTEM.CNF").write_text("BOOT2 = cdrom0:\\SLUS_212.14;1\nVER = 1.00\nVMODE = NTSC\n")
    (game / "SLUS_212.14").write_bytes(b"\x7fELF" + b"synthetic executable fixture" * 100)
    (game / "DATA.DAT").write_bytes(b"original payload")
    out = work / "out"; out.mkdir()
    iso = Path(run("create", "--folder", game, "--output", out).strip().splitlines()[-1])
    original_bytes = iso.read_bytes()
    installer = work / "patch package.zip"
    with zipfile.ZipFile(installer, "w") as z:
        z.writestr("install.txt", "[patch]\nformat=1\nname=Integration fixture\nversion=27-test\n\n[replace]\nDATA.DAT=payload/DATA.DAT\n")
        z.writestr("payload/DATA.DAT", b"patched data")
    review = run("review", "--original", iso, "--installer", installer)
    token = re.search(r"Approval token:\s*(\S+)", review).group(1)
    patched = Path(run("ncaa", "--original", iso, "--installer", installer, "--output", out, "--approval", token).strip().splitlines()[-1])
    assert patched.exists() and patched != iso
    assert iso.read_bytes() == original_bytes
    assert "DATA.DAT" in run("list", "--iso", patched)
    run("ncaa", "--original", iso, "--installer", installer, "--output", out, "--approval", "stale-token", ok=False)
    bad = work / "source archive.zip"
    with zipfile.ZipFile(bad, "w") as z:
        z.writestr("README.md", "This is not an installer")
    run("review", "--original", iso, "--installer", bad, ok=False)
    run("recover", "--output", out)
    assert iso.exists() and patched.exists()
print("PASS: real builder review/build/verification, approval rejection, unsupported ZIP, source preservation, recovery")
