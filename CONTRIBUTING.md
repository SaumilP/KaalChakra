# Contributing to KaalChakra

Thank you for helping. Accuracy of dates is the product, so please read `CLAUDE.md` (the working agreement, also useful for
humans) and `docs/PLAN.md`.

## Quick start
```bash
scripts/check.sh            # fast gate: fmt, clippy, tests, wasm check, headers, secret scan, generator smoke
scripts/check.sh --full     # also builds with trunk, runs the browser smoke test and the Playwright e2e suite
cd apps/web && trunk serve  # develop the web app
```
Requires Rust stable (MSRV 1.89), the `wasm32-unknown-unknown` target, [trunk](https://trunkrs.dev) 0.22 and Node 22 for e2e.

## Pull requests
- One focused branch, ideally one comprehensive PR, against `main`. Fill in the PR template honestly.
- `scripts/check.sh` must pass. Never skip or loosen a test, lint or the CSP to get green.
- Required CI checks: `gate`, `web`, `supply-chain`, `msrv` (see `docs/testing.md`).
- Dates: any change to panchang, festivals or data needs a fixture citing a public source (a fact, never copied text). Anything
  unverified goes in `docs/REVIEW.md`.
- Privacy: no cookies, analytics or new third-party origins. The site stores only `kc_lang` and `kc_city`.
- Licence: AGPL-3.0-or-later. Fonts and data must be OFL, CC0 or MIT compatible. Do not copy text, layout or branding from
  other panchang products.

## Reporting wrong dates
Use the "Wrong date" issue form with the city, date and a source.
