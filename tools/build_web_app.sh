#!/usr/bin/env bash
# Prepare the pinned local font database, then build the browser app.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

command -v trunk >/dev/null || { echo "error: trunk not found (cargo install trunk --locked)" >&2; exit 1; }
python3 "$ROOT/tools/prepare_font_database.py"
export CRAFT_FONTS_DIR="$ROOT/assets/fonts/system-db"
export CRAFT_FONTS_REQUIRED=1

cd "$ROOT/apps/deckcraft-web"
exec trunk build --release --locked
