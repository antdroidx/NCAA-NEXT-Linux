#!/usr/bin/env bash
set -euo pipefail
mkdir -p .build/corresponding-source
git init .build/pcsx2-source
git -C .build/pcsx2-source remote add origin https://github.com/JDHalfrack/pcsx2.git
git -C .build/pcsx2-source fetch --depth 1 origin b0a46924377f444300e72d46459a22ef440f695d
git -C .build/pcsx2-source checkout --detach FETCH_HEAD
test "$(git -C .build/pcsx2-source rev-parse HEAD)" = b0a46924377f444300e72d46459a22ef440f695d
git -C .build/pcsx2-source submodule update --init --recursive --depth 1
git -C .build/pcsx2-source submodule status --recursive > .build/corresponding-source/PCSX2-SUBMODULES.txt
tar --exclude=.git -czf .build/corresponding-source/pcsx2-highmem-b0a4692-source.tar.gz -C .build pcsx2-source
cp .build/pcsx2-source/COPYING.* src-tauri/resources/notices/
cp .build/pcsx2-source/.github/workflows/scripts/linux/build-dependencies-qt.sh .build/corresponding-source/PCSX2-dependency-build-recipe.sh
