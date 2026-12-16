# Deploying KaalChakra (Vercel project `kaal-chakra`)

## How a build works
`vercel.json` runs `bash scripts/vercel-build.sh`: pinned Rust + trunk (checksum verified) -> `trunk build --release --locked`
-> static data -> date-dependent data -> `scripts/postbuild-csp.py` -> `dist/`. Stage timings are printed as `[build] ...` lines.

### Prebuilt data (why deploys are fast)
The slow step is generating the API JSON and `.ics` feeds for 60 cities x 2016-2036 (about 340 MB, 8 to 16 minutes). That output
depends only on the engine, festival rules, city list, gen crate, API spec and lockfile, so it is built once per change:

1. `scripts/data-key.sh` hashes those inputs into a 24-character key.
2. `.github/workflows/data.yml` runs on pushes to `main` that touch those inputs (or by hand: Actions -> Publish data -> Run
   workflow, optionally on another branch, `force` to replace). If release `data-<key>` is missing it runs
   `gen --part static`, and publishes `kalachakra-data-<key>.tar.gz` plus a `.sha256` as that release's assets. It keeps the
   newest 6 `data-*` releases and deletes older ones.
3. `vercel-build.sh` tries, in order: the build cache, then that release asset (HTTPS, sha256 verified, key inside the archive
   must match), then generating locally. A pull request that changes the inputs has no archive yet, so its preview falls back to
   generating; dispatch the workflow on the branch first if you want a fast preview.
4. Every build then runs `gen --part dynamic --from <year> --to <year+1>`: `today.json`, `next-festivals.json` and the share
   cards (rolling 90 days, four cities). This needs only two years of data, so it adds about a minute, and a daily deploy
   (deploy hook or cron) refreshes "today" without regenerating anything big.

The files are still plain static files under the same paths, so the API URLs, headers and CORS are unchanged. The archive holds
only public data, so the release is public and needs no token. Set `KC_NO_PREBUILT=1` to force local generation,
`KC_DATA_REPO=owner/name` to point at a fork.

Measured on a 4-core dev container (Vercel Hobby has 2 vCPUs, so expect cold builds to be up to about 2x slower):

| Build | Total | Notes |
| --- | --- | --- |
| Cold, no prebuilt data (old behaviour) | 9m26s | toolchain 25s, trunk 77s, data generation 464s |
| Cold with prebuilt data | not yet measured on Vercel | toolchain + trunk + gen compile + download + dynamic part |
| Warm cache, nothing changed | seconds | data cache hit |

If the same inputs are already cached in `node_modules/.cache`, step 3 is skipped. Whether that cache survives on Vercel is
unconfirmed, which is exactly why the archive exists.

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
