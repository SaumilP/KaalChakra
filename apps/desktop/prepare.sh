#!/usr/bin/env bash
# Build the offline payload the desktop app embeds: the web app (trunk) plus the static data API, trimmed to what the
# UI fetches. Output: ./dist (the `frontendDist` of src-tauri/tauri.conf.json).
#   apps/desktop/prepare.sh                     all cities, years 2025..2029
#   KC_FROM=2026 KC_TO=2030 KC_CITIES=ahmedabad,london apps/desktop/prepare.sh
#   KC_SKIP_WEB=1 apps/desktop/prepare.sh       reuse an existing dist/ web build (CI downloads it) and only add data
set -euo pipefail
cd "$(dirname "$0")/../.."
FROM="${KC_FROM:-2025}"; TO="${KC_TO:-2029}"

if [ "${KC_SKIP_WEB:-0}" != 1 ]; then
  rm -rf dist
  (cd apps/web && trunk build --release --locked)
fi
args=(--out dist --from "$FROM" --to "$TO" --share-cities none)
[ -n "${KC_CITIES:-}" ] && args+=(--cities "$KC_CITIES")
cargo run -q --release -p gen -- "${args[@]}"
node apps/web/pages/build.mjs dist
python3 scripts/postbuild-csp.py dist

# The desktop UI only fetches api/v1/festivals.json and api/v1/<city>/<year>.json. Drop the rest to keep the installer small.
find dist/api/v1 -name '*.min.json' -delete
find dist/api/v1 -mindepth 2 -maxdepth 2 -type d -regex '.*/[0-9][0-9][0-9][0-9]' -exec rm -rf {} +
rm -rf dist/ics dist/share dist/api/v1/*/today.json dist/api/v1/*/next-festivals.json
du -sh dist
