# Workstream C: Engine accuracy, eclipses and ayanamsa options

Wave 1 · Depends on: none · Branch: `ws-c/engine-accuracy`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `panchang-verifier`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Make every computed value defensible: close the known gaps in `docs/REVIEW.md`, widen the independent oracle, and add the features astrologically literate users expect.

## Context

- Known gaps: Holika Dahan needs Bhadra (Vishti karana) avoidance; Smarta vs Vaishnava Ekadashi; DST switch-day limb times use noon offset; night choghadiya order only tested for Sunday; polar and very high latitudes untested.
- Oracle: C Swiss Ephemeris through `pyswisseph` (`scripts/gen_oracle.py`); the Rust backend is `swisseph-rs` (Moshier).

## Owned paths
- `crates/astro/**`
- `crates/panchang/src/lib.rs`
- `crates/panchang/tests/**`
- `tests/oracle/**`
- `crates/festivals/src/**`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Bhadra/Vishti computation and the Holika Dahan rule using it; fixtures for 2016-2036.
2. Ekadashi variants: Smarta (default for Gujarat) and Vaishnava as a rule-level option exposed in the data as an extra id or tag; document.
3. Per-event UTC offset on DST switch days (replace the noon-offset shortcut) in `crates/gen` with the owner of G informed.
4. Eclipses (solar and lunar): dates, start/peak/end per city, visibility, Sutak windows; new data fields and tests against published NASA tables.
5. Ayanamsa options (Lahiri default, Raman, KP) as a library parameter; keep Lahiri output byte-identical.
6. Expand the oracle test to tithi/nakshatra/yoga/karana end times for 6 cities incl. London, New York and Sydney for 2016-2036; report max errors in minutes and fail above 2 minutes.
7. Verify all seven night choghadiya sequences; polar-night/midnight-sun fallbacks that never panic (return explicit absence).
8. Benchmark guard: a test that fails if one day takes more than 20 ms in release.

## Definition of done
- All `docs/REVIEW.md` engine items closed or explained with sources; `panchang-verifier` PASS.
- Existing JSON output for Ahmedabad 2016-2036 unchanged except where a bug fix is documented in the PR.
- `scripts/check.sh` passes.
- Brief status line for workstream C in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
D owns `data/festivals/**`; if a rule needs engine support, add the support here and let D use it. Coordinate through the PR descriptions, not by editing each other's files.
