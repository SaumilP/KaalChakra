# Deploying KalaChakra (Vercel project `kaal-chakra`)

## How a build works
`vercel.json` runs `bash scripts/vercel-build.sh`: pinned Rust + trunk (checksum verified) -> `trunk build --release --locked` ->
data generation (skipped on a cache hit) -> `scripts/postbuild-csp.py` -> `dist/`. Stage timings are printed as `[build] ...` lines.

Measured on a 4-core dev container (Vercel Hobby has 2 vCPUs, so expect cold builds to be up to about 2x slower):

| Build | Total | Notes |
| --- | --- | --- |
| Cold (no cache) | 9m26s | toolchain 25s, trunk 77s, data generation 464s |
| Warm, nothing changed | 3s | data cache hit |
| Warm, web source changed | 6s | incremental cargo + data cache hit |

Unconfirmed on Vercel itself: whether `node_modules/.cache` survives between deployments of this project. After the first successful
deploy, redeploy once and read the `[build]` lines in the log: "data cache hit" means it works. If it does not, cold builds still fit
inside the 45 minute limit; the fix would be moving generation to a GitHub Action (needs owner approval).

## Owner steps (one time)
1. Vercel dashboard -> project `kaal-chakra` -> Settings -> Git: connect `SaumilP/KaalChakra`, production branch `main`.
2. Settings -> General: Node.js version any; build and output settings are read from `vercel.json`, leave overrides empty.
3. Pull request previews are on by default for connected repositories. The free plan runs one build at a time, so previews queue behind
   a production build; a cold build blocks the queue for its whole duration.
4. Domain: Settings -> Domains -> add the domain, then set the DNS records Vercel shows (A `76.76.21.21` or the CNAME it displays for
   subdomains). HSTS is already sent with `preload`; only submit the domain to the preload list when you are sure every subdomain is HTTPS.
5. Never create a second project and never commit `.vercel/` or `.env*` (they hold tokens).

## Rollback
Dashboard -> Deployments -> pick the last good production deployment -> Promote to Production (instant, no rebuild). From the CLI:
`vercel rollback <deployment-url>`.

## Forcing a cold build
Set `KC_NO_CACHE=1` in project environment variables for one deploy, then remove it. Bump pinned tools by editing the versions and
SHA-256 in `scripts/vercel-build.sh` (checksums: the `.sha256` file next to each trunk release asset; rustup publishes
`rustup-init.sha256` per version).

## Headers
`vercel.json` sets CSP (`script-src 'self' 'wasm-unsafe-eval'`, no inline), HSTS preload, nosniff, frame deny, no-referrer,
Permissions-Policy, COOP same-origin, CORP same-site (cross-origin for `/api` and `/ics`), and the cache policy in ADR 0003.
Check a preview with securityheaders.com style tools; `scripts/smoke.mjs` already fails on any CSP violation.

## Not verified yet
- Warm-build timing on Vercel (see above), cold timing on 2 vCPUs.
- Firefox and WebKit rendering under the new CSP (only Chromium is available in the dev container).
- securityheaders.com grade on a live preview.
