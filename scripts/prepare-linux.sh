#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .build src-tauri/resources
base=https://github.com/antdroidx/PS2-ISO-Builder/releases/download/v0.4.0
curl --fail --location --retry 3 "$base/PS2-ISO-Builder-0.4.0-linux-x64.tar.gz" -o .build/builder.tar.gz
echo '8efa6b17c57bba15ca6e737461579408eaecb651cc6624cc78f2189f9de8585f  .build/builder.tar.gz' | sha256sum -c -
tar xzf .build/builder.tar.gz -C .build
cp -a .build/PS2-ISO-Builder/PS2-ISO-Builder src-tauri/resources/iso-builder
mkdir -p src-tauri/resources/notices
cp -a .build/PS2-ISO-Builder/{LICENSE,LICENSES,THIRD_PARTY_NOTICES.md,PROVENANCE.md} src-tauri/resources/notices/
curl --fail --location --retry 3 https://github.com/antdroidx/PS2-ISO-Builder/archive/8aeb4e29f4102154e8627973f422bf12ea8e62a8.tar.gz -o .build/iso-builder-source.tar.gz
python3 scripts/bundle-git.py
cp LICENSE THIRD_PARTY_NOTICES.md src-tauri/resources/notices/
src-tauri/resources/git/bin/git --version
src-tauri/resources/iso-builder/lib/runtime/bin/java -jar src-tauri/resources/iso-builder/lib/app/PS2-ISO-Builder-0.4.0.jar --version
