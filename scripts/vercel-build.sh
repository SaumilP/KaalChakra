#!/usr/bin/env bash
# Vercel build: compile the Leptos web app with trunk, then generate the static data API (JSON + .ics)
# into the same output directory. Vercel has no Rust toolchain, so install one first.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustup target add wasm32-unknown-unknown

TRUNK_VERSION="${TRUNK_VERSION:-0.22.2}"
if ! command -v trunk >/dev/null 2>&1; then
  mkdir -p "$HOME/.local/bin"
  curl -sSfL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz" \
    | tar -xz -C "$HOME/.local/bin"
  export PATH="$HOME/.local/bin:$PATH"
fi

rm -rf dist
(cd apps/web && trunk build --release)
cargo run --release -p gen -- --out dist
command -v node >/dev/null || { echo "node is required to build the info pages" >&2; exit 1; }
node apps/web/pages/build.mjs dist   # info pages, sitemap.xml, robots.txt (set SITE_URL for the production origin)
echo "built $(du -sh dist | cut -f1) into dist/"
