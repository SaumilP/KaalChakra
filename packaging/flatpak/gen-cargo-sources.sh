#!/usr/bin/env bash
# Generate cargo-sources.json (every crate in apps/desktop/src-tauri/Cargo.lock as a Flatpak source with its checksum),
# so flatpak-builder can compile offline. Needs python3 with the `aiohttp`, `tomlkit` and `PyYAML` packages
# (pip install aiohttp tomlkit PyYAML). The file is generated, never committed to this repository; the Flathub repository
# carries a copy of it.
set -euo pipefail
cd "$(dirname "$0")"
GEN_URL="https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py"
gen="${TMPDIR:-/tmp}/flatpak-cargo-generator.py"
[ -f "$gen" ] || curl -sSfL "$GEN_URL" -o "$gen"
python3 "$gen" ../../apps/desktop/src-tauri/Cargo.lock -o cargo-sources.json
echo "wrote $(pwd)/cargo-sources.json"
