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
mkdir -p .build/pcsx2-extract
gh release download components-20261130 --repo antdroidx/NCAA-NEXT-Linux --pattern pcsx2-highmem-b0a4692.AppImage --dir .build
echo '3baf777b76b03356d565fc6bf92fc6e6479110d265b9cee8b6360772d0a4c4bf  .build/pcsx2-highmem-b0a4692.AppImage' | sha256sum -c -
chmod +x .build/pcsx2-highmem-b0a4692.AppImage
(cd .build/pcsx2-extract && ../pcsx2-highmem-b0a4692.AppImage --appimage-extract >/dev/null)
cp -a .build/pcsx2-extract/squashfs-root src-tauri/resources/pcsx2
cp LICENSE THIRD_PARTY_NOTICES.md src-tauri/resources/notices/
src-tauri/resources/git/bin/git --version
JAVA_TOOL_OPTIONS=-Djava.awt.headless=true src-tauri/resources/iso-builder/bin/PS2-ISO-Builder --version
