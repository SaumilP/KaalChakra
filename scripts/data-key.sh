#!/usr/bin/env bash
# Prints the content hash of everything that can change the generated static data (engine, rules, cities, gen, API spec,
# lockfile). Used by the data-publish workflow and scripts/vercel-build.sh so both name the same archive.
# Deliberately independent of git (Vercel builds may not have a usable .git) and of file mtimes.
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C
{ find crates data api-spec -type f -not -path '*/target/*' -print0; printf 'Cargo.lock\0Cargo.toml\0'; } \
  | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-24
