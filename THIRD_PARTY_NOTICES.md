# NCAA NEXT 27 Linux integration

Modified, noncommercial integration of NCAA NEXT Texture Downloader v2 at
`2c2ed441e44bbe5089a8720ca53a18ec79e8baf3`, by its upstream contributors,
forked from jd6-37/ps2-textures-downloader-v2. CC BY-NC 4.0 terms are retained
in LICENSE. Original algorithms and repository mappings are retained.

PS2 ISO Builder 0.4.0 by antdroidx and contributors runs as a separate CLI
component under GPL-3.0-or-later. Exact source revision:
`36af2044e90729c3222fe353421f37408d8098b9`.
https://github.com/antdroidx/PS2-ISO-Builder
Its license, notices and Java runtime legal files accompany the AppImage.
The exact source archive accompanies CI artifacts.

Git and required libraries come from Ubuntu 22.04 packages. Exact versions
and copyright/license texts are under resources/git/notices. Corresponding
source packages accompany the candidate as a separate CI source artifact.
Git is GPL-2.0; library terms are retained individually. Java runtime legal
files are retained in resources/iso-builder/lib/runtime/legal.

PCSX2 is bundled as the unmodified Linux artifact from JDHalfrack/pcsx2
workflow 46415795742, commit b0a46924377f444300e72d46459a22ef440f695d
(ncaa-next-highmem-fix). SHA-256 of the original AppImage:
3baf777b76b03356d565fc6bf92fc6e6479110d265b9cee8b6360772d0a4c4bf.
https://github.com/JDHalfrack/pcsx2/tree/ncaa-next-highmem-fix
GPLv3/LGPLv3 license texts are retained in resources/notices. Exact source
and recursive submodules accompany CI artifacts; the dependency build recipe
identifies external dependency sources. Existing builds may also be selected;
filename detection does not prove their provenance or high-memory capability.

React (MIT), Tauri (MIT/Apache-2.0) and other dependencies retain upstream
terms. Lockfiles identify build dependencies. No game ISO, PS2 BIOS or texture
pack is distributed. This is a community project with no implied affiliation
with EA, Sony, Valve or the NCAA.
