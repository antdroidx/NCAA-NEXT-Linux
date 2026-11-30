"""Fetch exact distro source versions, including superseded runner packages.

Ubuntu's current apt indexes can omit versions still installed in a runner image.
Launchpad retains those exact source publications. Never substitute a newer source.
"""
from pathlib import Path
import hashlib
import json
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request

manifest = Path(sys.argv[1]).resolve()
dest = Path(sys.argv[2]).resolve()
dest.mkdir(parents=True, exist_ok=True)
def request(url):
    return urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "NCAA-NEXT-Linux-source-packaging"}), timeout=120)
def get_json(url):
    with request(url) as response:
        return json.load(response)

for spec in manifest.read_text().splitlines():
    if not spec.strip():
        continue
    if subprocess.run(["apt-get", "source", "--download-only", spec], cwd=dest).returncode == 0:
        continue
    name, version = spec.split("=", 1)
    query = urllib.parse.urlencode({"ws.op": "getPublishedSources", "source_name": name, "version": version, "exact_match": "true"})
    archives = ["https://api.launchpad.net/1.0/ubuntu/+archive/primary"]
    if name == "git":
        archives.append("https://api.launchpad.net/1.0/~git-core/+archive/ubuntu/ppa")
    publication = None
    for archive in archives:
        entries = get_json(archive + "?" + query)["entries"]
        publication = next((e for e in entries if e["source_package_name"] == name and e["source_package_version"] == version), None)
        if publication:
            break
    if not publication:
        raise RuntimeError(f"Exact corresponding source unavailable: {spec}")
    urls = get_json(publication["self_link"] + "?ws.op=sourceFileUrls")
    files = []
    for url in urls:
        path = dest / Path(urllib.parse.unquote(urllib.parse.urlparse(url).path)).name
        with request(url) as response, path.open("wb") as output:
            shutil.copyfileobj(response, output)
        files.append(path)
    dsc = next(p for p in files if p.suffix == ".dsc")
    text = dsc.read_text()
    assert f"\nVersion: {version}\n" in text, f"Source version mismatch: {spec}"
    checksums = re.search(r"(?m)^Checksums-Sha256:\n((?: [^\n]+\n)+)", text)
    assert checksums, f"Missing source checksums: {spec}"
    for row in checksums.group(1).splitlines():
        digest, size, filename = row.split()
        data = (dest / filename).read_bytes()
        assert len(data) == int(size) and hashlib.sha256(data).hexdigest() == digest, filename
    with (dest / "SOURCE-URLS.txt").open("a") as record:
        record.write(spec + "\n" + "\n".join(urls) + "\n\n")
    print(f"Retrieved and verified superseded source: {spec}")
shutil.copyfile(manifest, dest / "SOURCE-PACKAGES.txt")
