# NCAA NEXT 27 Linux integration

Modified, noncommercial integration of NCAA NEXT Texture Downloader v2 at
`2c2ed441e44bbe5089a8720ca53a18ec79e8baf3`, by its upstream contributors,
forked from jd6-37/ps2-textures-downloader-v2. CC BY-NC 4.0 terms are retained
in LICENSE. Original algorithms and repository mappings are retained.

PS2 ISO Builder 0.4.0 by antdroidx and contributors runs as a separate CLI
component under GPL-3.0-or-later. Exact source revision:
`8aeb4e29f4102154e8627973f422bf12ea8e62a8`.
https://github.com/antdroidx/PS2-ISO-Builder
Its license, notices and Java runtime legal files accompany the AppImage.
The exact source archive accompanies CI artifacts.

Git and required libraries come from Ubuntu 22.04 packages. Exact versions
and copyright/license texts are under resources/git/notices. Corresponding
source packages accompany the candidate as a separate CI source artifact.
Git is GPL-2.0; library terms are retained individually. Java runtime legal
files are retained in resources/iso-builder/lib/runtime/legal.

PCSX2 is neither bundled nor modified. Users select an existing Linux x86-64
Extended RAM build from JDHalfrack's ncaa-next-highmem-fix branch:
https://github.com/JDHalfrack/pcsx2/tree/ncaa-next-highmem-fix
Filename detection does not establish binary authenticity or high-memory support.

React (MIT), Tauri (MIT/Apache-2.0) and other dependencies retain upstream
terms. Lockfiles identify build dependencies. No game ISO, PS2 BIOS or texture
pack is distributed. This is a community project with no implied affiliation
with EA, Sony, Valve or the NCAA.
