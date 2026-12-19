#!/usr/bin/env bash
# The single quality gate for KaalChakra. Run it before every commit and before raising a PR.
#   scripts/check.sh          fast gate (what CI runs)
#   scripts/check.sh --full   also builds the web app with trunk and runs the browser smoke test
set -euo pipefail
cd "$(dirname "$0")/.."
FULL=0; [ "${1:-}" = "--full" ] && FULL=1
step() { printf '\n== %s\n' "$*"; }

step "format";  cargo fmt --all -- --check
step "clippy";  cargo clippy --workspace --all-targets -- -D warnings
step "tests";   cargo test --workspace
step "Tippani snapshot and day notes agree (offline)"
python3 scripts/tippani_watch.py --offline > /dev/null

step "speed guard (release): one day must stay under 20 ms"
cargo test -q --release -p panchang --test robustness one_day_takes_under_20_ms_in_release

step "web crate compiles for wasm"
rustup target list --installed | grep -q wasm32-unknown-unknown || rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown -p kalachakra-web --release
cargo check --target wasm32-unknown-unknown -p reminders --release

step "vercel.json is valid and keeps required security headers"
python3 - <<'PY'
import json, sys
v = json.load(open("vercel.json"))
keys = {h["key"] for r in v.get("headers", []) for h in r["headers"]}
need = {"Content-Security-Policy", "Strict-Transport-Security", "X-Content-Type-Options", "X-Frame-Options",
        "Referrer-Policy", "Permissions-Policy", "Cross-Origin-Opener-Policy"}
missing = need - keys
if missing: sys.exit(f"vercel.json is missing headers: {sorted(missing)}")
csp = next(h["value"] for r in v["headers"] for h in r["headers"] if h["key"] == "Content-Security-Policy")
for bad in ("http:", "https:", "*", "unsafe-eval", "unsafe-inline"):
    if bad in csp.replace("'wasm-unsafe-eval'", ""): sys.exit(f"CSP must not contain {bad!r}")
print("ok")
PY

step "no secrets or build artefacts tracked"
if git ls-files | grep -E '(^|/)(\.env(\..*)?|\.vercel/.*|.*\.pem|.*\.p12|.*\.keystore)$'; then echo "tracked secret-like files above"; exit 1; fi
if git grep -nIE '(VERCEL_OIDC_TOKEN|BEGIN (RSA |EC )?PRIVATE KEY|ghp_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16})' -- . ':!scripts/check.sh' ':!.claude'; then echo "secret-like strings above"; exit 1; fi
echo ok

step "generator smoke test (2 cities, 1 year)"
OUT="$(mktemp -d)"; cargo run -q --release -p gen -- --out "$OUT" --from 2026 --to 2026 --cities ahmedabad,london >/dev/null
test -s "$OUT/api/v1/ahmedabad/2026.json" && test -s "$OUT/ics/london/all.ics" && echo ok; rm -rf "$OUT"

step "info pages build and validate (links, SEO tags, CSP-safe markup)"
node apps/web/pages/build.mjs --check

if command -v cargo-deny >/dev/null 2>&1; then
  step "cargo deny (licences, bans, sources)"; cargo deny check bans licenses sources
fi

if [ "$FULL" = 1 ]; then
  step "trunk build and browser smoke test"
  (cd apps/web && trunk build --release)
  cargo run -q --release -p gen -- --out dist --from 2026 --to 2026 --cities ahmedabad,london
  node apps/web/pages/build.mjs dist
  python3 scripts/postbuild-csp.py dist   # same step as the Vercel build: no inline scripts may remain
  node scripts/smoke.mjs dist
  node apps/web/pages/smoke.mjs dist

  step "Playwright e2e and accessibility (tests/e2e)"
  [ -d tests/e2e/node_modules ] || npm ci --prefix tests/e2e
  npm test --prefix tests/e2e -- --trace off
fi
printf '\nALL CHECKS PASSED\n'
