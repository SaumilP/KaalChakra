#!/usr/bin/env bash
# Vercel build: compile the Leptos web app with trunk, generate the static data API (JSON + .ics), then make the
# HTML CSP-clean. Vercel has no Rust toolchain, so install a pinned one first.
#
# Data comes from the prebuilt archive when one exists (docs/deploy.md). Caching: Vercel restores node_modules between
# builds of a project, so toolchain, cargo registry, target/ and the data live in node_modules/.cache/kalachakra. The data is keyed by a hash of
# everything that can change it, so a web-only change skips the long generation step.
# Set KC_NO_CACHE=1 to force a cold build. Local runs can use KC_CACHE_DIR=/some/dir.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
T0=$(date +%s)
lap() { printf '[build] %-28s %4ss (total %ss)\n' "$1" "$(( $(date +%s) - ${LAP:-$T0} ))" "$(( $(date +%s) - T0 ))"; LAP=$(date +%s); }

# Pinned tool versions. Bump deliberately and update the checksum (docs/deploy.md explains how).
RUST_VERSION="${RUST_VERSION:-1.97.0}"
RUSTUP_VERSION="1.28.2"
RUSTUP_SHA256="20a06e644b0d9bd2fbdbfd52d42540bdde820ea7df86e92e533c073da0cdd43c"   # rustup-init, x86_64-unknown-linux-gnu
TRUNK_VERSION="${TRUNK_VERSION:-0.22.2}"
TRUNK_SHA256="4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b"     # trunk-x86_64-unknown-linux-musl.tar.gz

CACHE="${KC_CACHE_DIR:-$ROOT/node_modules/.cache/kalachakra}"
[ "${KC_NO_CACHE:-0}" = 1 ] && rm -rf "$CACHE"
mkdir -p "$CACHE"
export CARGO_HOME="$CACHE/cargo" RUSTUP_HOME="$CACHE/rustup" CARGO_TARGET_DIR="$CACHE/target"
export CARGO_INCREMENTAL=0 CARGO_NET_RETRY=5 CARGO_TERM_COLOR=never
export PATH="$CARGO_HOME/bin:$CACHE/bin:$PATH"

verify() { echo "$2  $1" | sha256sum -c --quiet - || { echo "checksum mismatch for $1" >&2; exit 1; }; }

if ! command -v rustc >/dev/null 2>&1 || ! rustc --version | grep -q " ${RUST_VERSION} "; then
  curl --proto '=https' --tlsv1.2 -sSfLo "$CACHE/rustup-init" "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init"
  verify "$CACHE/rustup-init" "$RUSTUP_SHA256"
  chmod +x "$CACHE/rustup-init"
  "$CACHE/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" -t wasm32-unknown-unknown
else
  rustup target add wasm32-unknown-unknown --toolchain "$RUST_VERSION" >/dev/null 2>&1 || true
fi

if ! command -v trunk >/dev/null 2>&1 || ! trunk --version | grep -q " ${TRUNK_VERSION}$"; then
  mkdir -p "$CACHE/bin" "$CACHE/dl"
  curl --proto '=https' --tlsv1.2 -sSfLo "$CACHE/dl/trunk.tgz" \
    "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz"
  verify "$CACHE/dl/trunk.tgz" "$TRUNK_SHA256"
  tar -xz -C "$CACHE/bin" -f "$CACHE/dl/trunk.tgz"
fi
# trunk downloads wasm-bindgen (matched to Cargo.lock) and wasm-opt into its own cache; keep that in the build cache too.
export XDG_CACHE_HOME="$CACHE/xdg"
lap "toolchain"

# Web app. cargo's own fingerprinting makes this incremental when target/ was restored.
rm -rf dist
(cd apps/web && trunk build --release --locked)
lap "trunk build"

# Static data (API JSON, .ics). Three sources, fastest first; the first that works wins:
#  1. the build cache (node_modules/.cache), keyed by KEY;
#  2. the archive prebuilt by .github/workflows/data.yml, published as release `data-KEY` and checksum-verified;
#  3. generating it here (slow, about 8 minutes on 2 vCPUs). KC_NO_PREBUILT=1 skips step 2.
KEY=$(bash scripts/data-key.sh)
DATA="$CACHE/data-$KEY"
REPO="${KC_DATA_REPO:-SaumilP/KaalChakra}"
if [ -f "$DATA/.complete" ]; then
  echo "[build] data cache hit ($KEY)"
else
  rm -rf "$CACHE"/data-* "$CACHE/data-tmp"
  mkdir -p "$CACHE/data-tmp"
  NAME="kalachakra-data-$KEY.tar.gz"
  URL="https://github.com/$REPO/releases/download/data-$KEY"
  if [ "${KC_NO_PREBUILT:-0}" != 1 ] \
     && curl --proto '=https' --tlsv1.2 -sSfL --retry 3 -o "$CACHE/dl-$NAME" "$URL/$NAME" \
     && curl --proto '=https' --tlsv1.2 -sSfL --retry 3 -o "$CACHE/dl-$NAME.sha256" "$URL/$NAME.sha256" \
     && echo "$(cut -d' ' -f1 "$CACHE/dl-$NAME.sha256")  $CACHE/dl-$NAME" | sha256sum -c --quiet - \
     && tar -xzf "$CACHE/dl-$NAME" -C "$CACHE/data-tmp" \
     && [ "$(cat "$CACHE/data-tmp/.data-key")" = "$KEY" ]; then
    echo "[build] prebuilt data downloaded ($KEY)"
    rm -f "$CACHE/data-tmp/.data-key"
  else
    echo "[build] no usable prebuilt data for $KEY: generating (see docs/deploy.md)"
    rm -rf "$CACHE/data-tmp" && mkdir -p "$CACHE/data-tmp"
    cargo run --release --locked -p gen -- --out "$CACHE/data-tmp" --part static
  fi
  rm -f "$CACHE"/dl-*
  touch "$CACHE/data-tmp/.complete"
  mv "$CACHE/data-tmp" "$DATA"
fi
cp -a "$DATA/." dist/ && rm -f dist/.complete
lap "static data"

# Date-dependent files (today.json, next-festivals.json, share cards) are generated on every build, but only for the
# current and next year, so a daily deploy stays cheap.
YEAR=$(date -u +%Y)
cargo run --release --locked -p gen -- --out dist --part dynamic --from "$YEAR" --to "$((YEAR + 1))"
lap "dynamic data"

command -v node >/dev/null || { echo "node is required to build the info pages" >&2; exit 1; }
node apps/web/pages/build.mjs dist   # info pages, sitemap.xml, robots.txt (set SITE_URL for the production origin)
python3 scripts/postbuild-csp.py dist
# Build artefacts only; never ship build bookkeeping.
rm -f dist/.trunk-lock
lap "postbuild"
echo "built $(du -sh dist | cut -f1) into dist/ in $(( $(date +%s) - T0 ))s"
