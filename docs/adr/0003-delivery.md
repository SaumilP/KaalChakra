# ADR 0003: Delivery pipeline, CSP and caching

Status: accepted (workstream H, 2026-12-16)

## Context
The first Vercel build compiled Rust from scratch and generated 60 cities x 21 years of data every time (about 340 MB). The CSP needed
`'unsafe-inline'` because trunk emits an inline module loader whose file names change on every build.

## Decisions
1. **External boot scripts instead of CSP hashes.** `scripts/postbuild-csp.py` moves every inline `<script>` in the built HTML into
   `boot-<sha256-prefix>.js` and fails the build if any inline script or `on*=` handler remains. `script-src 'self' 'wasm-unsafe-eval'`
   is then enough; no per-build hash has to reach `vercel.json` (static headers cannot see build output) and the Build Output API
   is not needed. The cost is one extra small request, which is immutable-cached.
2. **Cache in `node_modules/.cache/kalachakra`.** Vercel restores `node_modules` between builds of a project, so the Rust toolchain,
   cargo registry, `target/`, trunk's wasm-bindgen/wasm-opt and the generated data live there. Data is keyed by a hash of the crates,
   data and `Cargo.lock`, so web-only changes skip generation. `KC_NO_CACHE=1` forces a cold build. Vercel does not document which
   directories survive for a no-framework project, so treat the warm numbers as to be confirmed on the second deploy (see `docs/deploy.md`).
3. **Pinned, verified tools.** Rust 1.97.0 via rustup-init 1.28.2 and trunk 0.22.2, both checked against SHA-256 before running.
   trunk fetches wasm-bindgen matching `Cargo.lock` (`--locked` builds), so that version is pinned by the lockfile.
4. **No precompression step.** Vercel compresses text responses (Brotli/gzip) at the edge and ignores `.br` files in a static output,
   so precompressing would only grow the build. Measured: wasm 519 KB raw.
5. **`.ics` stays static for now.** `dist/ics` is 159 MB and `dist/api` 179 MB. On-demand functions would add a runtime, a cold-start
   and cost, for data that changes once a year. Revisit when workstream G ships compact formats; the data cache means size costs
   build time once, not on every deploy.
6. **Cache policy.** Hashed assets (`name-<16hex>.js|css|wasm`) are immutable for a year; fonts a week; icons a day; API and `.ics`
   one hour in browsers, one day at the edge, with stale-while-revalidate; HTML and `sw.js` always revalidate.

## Consequences
`scripts/check.sh` rejects `unsafe-inline` in `vercel.json`; `scripts/smoke.mjs` serves `dist/` with the production CSP, so an inline
script or style fails the browser test. Any new inline script in `apps/web/index.html` is externalized automatically.
