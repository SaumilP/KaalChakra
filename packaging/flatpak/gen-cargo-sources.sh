#!/usr/bin/env bash
# Generate cargo-sources.json (every crate in apps/desktop/src-tauri/Cargo.lock as a Flatpak source with its checksum),
# so flatpak-builder can compile offline. The file is generated, never committed to this repository; the Flathub
# repository carries a copy of it. Needs python3 with venv support and curl (Ubuntu/Debian: sudo apt install python3-venv curl);
# the Python packages are installed into a private virtualenv, so nothing is installed system-wide.
set -euo pipefail
cd "$(dirname "$0")"
# flatpak-builder-tools, pinned to a commit and a checksum of the script (update both together after reviewing the change).
GEN_COMMIT="9d86d336a39b9af38b86f114b6ce5820fe260f91"
GEN_SHA256="0a2db6be87d75910facef28ab46d4d6460802e8419ab850d0caa6a364d26b380"
GEN_URL="https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/${GEN_COMMIT}/cargo/flatpak-cargo-generator.py"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/kaalchakra-flatpak"
mkdir -p "$cache"
for tool in python3 curl sha256sum; do
  command -v "$tool" >/dev/null || { echo "missing $tool (Ubuntu/Debian: sudo apt install python3 python3-venv curl coreutils)" >&2; exit 1; }
done
gen="$cache/flatpak-cargo-generator-${GEN_COMMIT}.py"
if [ ! -f "$gen" ]; then curl -sSfL "$GEN_URL" -o "$gen"; fi
echo "$GEN_SHA256  $gen" | sha256sum -c --quiet - || { rm -f "$gen"; echo "generator checksum mismatch" >&2; exit 1; }
venv="$cache/venv"
if [ ! -x "$venv/bin/python" ]; then
  python3 -m venv "$venv" || { echo "python3 venv support is missing (Ubuntu/Debian: sudo apt install python3-venv)" >&2; exit 1; }
  "$venv/bin/pip" install -q --disable-pip-version-check "aiohttp>=3.9,<4" "tomlkit>=0.13.3,<1.0"
fi
"$venv/bin/python" "$gen" ../../apps/desktop/src-tauri/Cargo.lock -o cargo-sources.json
echo "wrote $(pwd)/cargo-sources.json"
