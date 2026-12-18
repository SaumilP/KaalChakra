#!/usr/bin/env bash
# Build and install the Flatpak from this checkout and run it. Needs flatpak and flatpak-builder, plus the Flathub remote:
#   flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
# The offline payload (./dist) must exist: run apps/desktop/prepare.sh first (or KC_FROM/KC_TO/KC_CITIES for a small one).
#   packaging/flatpak/build-local.sh            build + install for the current user
#   packaging/flatpak/build-local.sh --run      ...and start it
set -euo pipefail
cd "$(dirname "$0")"
need() { command -v "$1" >/dev/null || { echo "missing $1: $2" >&2; exit 1; }; }
need flatpak "sudo apt install flatpak"
need flatpak-builder "sudo apt install flatpak-builder"
need python3 "sudo apt install python3 python3-venv"
need curl "sudo apt install curl"
flatpak remotes --user --columns=name 2>/dev/null | grep -qx flathub || flatpak remotes --columns=name | grep -qx flathub || {
  echo "the Flathub remote is not set up: flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo" >&2; exit 1; }
[ -d ../../dist/api ] || { echo "dist/ is missing: run apps/desktop/prepare.sh first" >&2; exit 1; }
./gen-cargo-sources.sh
flatpak-builder --user --install --install-deps-from=flathub --force-clean --disable-rofiles-fuse \
  build-dir io.github.saumilp.kaalchakra.local.yml
if [ "${1:-}" = "--run" ]; then flatpak run io.github.saumilp.kaalchakra; fi
