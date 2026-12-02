# Web font database

Web builds download the pinned `storytold/craft-fonts` database into the ignored
`assets/fonts/system-db/` folder before compiling. Run `bash tools/build_web_app.sh` for a local
build; the GitHub Pages workflow uses the same preparation script. The build verifies the source
revision, manifest files, font hashes and OFL notices, then requires the browser's bundled font
set to be present.

The WASM build embeds the small font set allowed by `crates/fonts/build.rs` (Inter and BIZ UDPGothic)
to keep the initial download manageable. Other missing presentation families continue to load
from Google Fonts into the tab's memory when available. This database is a pinned open-font source
for the build, not a copy of fonts installed on the user's computer.
