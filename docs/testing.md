# Testing and CI

`scripts/check.sh` is the single entry point and CI runs the same script, so a green local run predicts a green PR.

| Layer | Where | Runs |
| --- | --- | --- |
| Unit and rule tests | `crates/*/src`, `crates/*/tests` | `check.sh`, CI `gate` |
| Oracle (engine vs C Swiss Ephemeris) | `crates/astro/tests/oracle.rs`, `tests/oracle/*.csv` | `check.sh`; nightly regenerates the CSV with pyswisseph and fails on drift beyond 1e-6 (`scripts/compare_oracle.py`) |
| Festival date fixtures | `crates/gen/tests/festival_dates.rs` | `check.sh`, nightly |
| Browser smoke | `scripts/smoke.mjs` | `check.sh --full`, CI `web` |
| Playwright e2e | `tests/e2e/specs` | `check.sh --full`, CI `web` |
| Accessibility (axe, WCAG 2.2 A/AA) | `tests/e2e/specs/a11y.spec.ts` | same |
| Lighthouse budgets | `.github/lighthouse/lighthouserc.json` | CI `web` |
| Licences, advisories, sources | `deny.toml` | CI `supply-chain`, nightly |
| MSRV (1.89, set by uuid and swisseph-rs) | CI `msrv` | every PR |

## Required checks for `main`
`gate`, `web`, `supply-chain`, `msrv`. The repository owner enables these in branch protection (Settings, Branches).

## e2e suite
- Specs cover month navigation, tabs, day sheet, filters, city and language switching, the privacy guardrail (only
  `kc_lang`/`kc_city` plus the optional `kc_theme`/`kc_motion`/`kc_text`/`kc_digits`/`kc_sun`/`kc_profile`, no cookies), keyboard operation, offline PWA reloads, security headers and CSP, and axe.
- `tests/e2e/serve.mjs` serves `dist/` with the headers from `vercel.json`, so tests run under the production CSP.
- Run locally: `trunk build --release` in `apps/web`, generate data into `dist` (see `CLAUDE.md`), then
  `cd tests/e2e && npm ci && npx playwright install chromium && npm test`. In a container with a preinstalled Chromium set
  `KC_CHROMIUM=/path/to/chrome`.
- `tests/e2e/known-a11y.json` lists accessibility issues that existed when the suite was added, each owned by workstream A.
  The list may only shrink. Never add entries to hide a new regression.
- Selectors use roles, aria labels and the classes `.cell`, `.grid`, `.sheet`, `.toggle`, `.scrim`. A UI rewrite must keep
  them or update the specs in the same PR.

## Lighthouse
Thresholds in `lighthouserc.json` are a baseline that ratchets up, not the target: performance >= 0.5 and best practices >= 0.9
today, accessibility >= 0.95. Workstream A's targets are performance >= 0.9, accessibility >= 0.95, best practices 1.0; raise
the numbers in the same PR that reaches them.

## Nightly
`nightly.yml` (02:17 UTC) regenerates the oracle with pyswisseph (fails if the committed CSV drifts by more than 1e-6), runs the 2016-2036
comparison, generates every city for 2016-2036, and runs `cargo audit` plus `cargo deny` advisories. A failure opens an issue


## Releases
Push a tag `vX.Y.Z`: `release.yml` re-runs the gate, builds the site and data with `scripts/vercel-build.sh`, and publishes a
GitHub release with generated notes, a tarball and `SHA256SUMS`. Dependabot proposes weekly cargo, npm and Actions updates.

## CI time budget
Target under 10 minutes per PR: jobs run in parallel, Rust builds use `Swatinem/rust-cache`, npm uses the lockfile cache,
the web job builds `dist` once and reuses it for smoke, e2e and Lighthouse. Playwright traces are off by default.

## Not yet verified
The workflows could not be executed in the authoring environment (no GitHub runner). Local equivalents were run: e2e (44
tests), Lighthouse CLI, `cargo deny check bans licenses sources`. The advisory database fetch needs network access that
the authoring sandbox lacked, so the first CI run is the first advisory run.
