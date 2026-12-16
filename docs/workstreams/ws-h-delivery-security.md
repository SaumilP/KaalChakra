# Workstream H: Build speed, size, deployment and CSP hardening

Wave 1 · Depends on: none (G informs payload choices) · Branch: `ws-h/delivery-security`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
A fast, repeatable, secure deployment: cold build well under the 45 minute limit, incremental builds in minutes, strict headers without `unsafe-inline`, preview deployments for every PR.

## Context

- Vercel project: `kaal-chakra` (team tdh-projects). Free plan: one build at a time, 2 vCPU, 45 minute limit. The full build (Rust toolchain + trunk + 60 cities x 21 years) takes about 20 minutes and outputs about 340 MB.
- CSP currently allows `'unsafe-inline'` scripts because trunk injects an inline module loader with hashed file names.

## Owned paths
- `scripts/vercel-build.sh`
- `vercel.json`
- `.vercelignore`
- `docs/deploy.md`
- `docs/adr/0003-delivery.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Use the Vercel build cache: cache `target/` and the generated data keyed by a hash of engine, data and city list so unchanged builds skip generation; measure cold and warm times.
2. Evaluate moving `.ics` generation to an on-demand function or a smaller static set; reduce bytes with the compact formats from G; precompress with Brotli.
3. Remove `unsafe-inline`: switch to the Build Output API (or a post-build step) that computes the SHA-256 of the inline loader and emits `config.json` headers with that hash; keep `scripts/check.sh` header validation updated.
4. Pin tool versions (trunk, wasm-bindgen) and verify downloads by checksum.
5. Connect the Git repository to the Vercel project (document owner steps), enable preview deployments and production on `main`, write `docs/deploy.md` including domain setup and rollbacks.
6. Headers audit: securityheaders.com style grade A+, COOP/CORP, Permissions-Policy, `Cache-Control` strategy for immutable assets and data.

## Definition of done
- Cold build under 12 minutes, warm under 4 (record numbers).
- CSP has no `unsafe-inline` for scripts and the app still works in Chromium, Firefox and WebKit.
- `scripts/check.sh` header validation updated and passing; preview URL tested.
- Brief status line for workstream H in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Production deploys need the owner's go-ahead. Never create a second Vercel project.
