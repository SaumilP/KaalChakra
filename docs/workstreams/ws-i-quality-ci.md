# Workstream I: Testing, CI/CD and repository hygiene

Wave 1 · Depends on: none · Branch: `ws-i/quality-ci`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Make regressions impossible to merge: fast gate on every PR, deeper scheduled checks, and contributor-friendly repository files.

## Owned paths
- `.github/**`
- `tests/e2e/**`
- `scripts/smoke.mjs`
- `deny.toml`
- `CONTRIBUTING.md`
- `SECURITY.md`
- `docs/testing.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Playwright e2e suite in `tests/e2e` (month navigation, filters, city and language switching, day sheet, offline PWA, keyboard navigation) run in CI against a built `dist`.
2. Accessibility (axe) and Lighthouse CI budgets with thresholds from A's acceptance criteria.
3. Scheduled nightly workflow: full 2016-2036 oracle comparison for all cities; fail on drift.
4. `cargo deny` (licences compatible with AGPL, advisories), `cargo audit`, Dependabot for cargo, npm and Actions, MSRV job.
5. PR and issue templates (including a 'wrong date' issue form that collects city, date, source), CODEOWNERS, SECURITY.md, CONTRIBUTING.md, CODE_OF_CONDUCT.
6. Release automation: changelog and tagged releases; artefact retention; CI time budget under 10 minutes with caching.

## Definition of done
- All new jobs green on a PR; required checks documented; no skipped tests.
- `scripts/check.sh` remains the single local entry point and mirrors CI.
- Brief status line for workstream I in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
You may edit `scripts/check.sh` additively. Do not weaken any existing check.
