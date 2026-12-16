# Workstream F: Regional calendar systems

Wave 2 · Depends on: C merged (shares panchang internals) · Branch: `ws-f/regional-calendars`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `panchang-verifier`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Serve other Hindu calendars from the same astronomical data: Purnimanta, Chaitradi Vikram Samvat, Tamil, Malayalam, Bengali, Telugu/Kannada and Marathi conventions, plus the 60-year Samvatsara names.

## Context

- Do not multiply the dataset. Day records keep the Amanta month and paksha; consumers derive Purnimanta (Krishna paksha moves to the next month name), era numbers and year names with library functions that also compile to wasm.
- Solar calendars (Tamil, Malayalam, Bengali, Odia) need sankranti-based month and day numbering and region-specific rules for which day a month starts; document each rule and its source.

## Owned paths
- `crates/panchang/src/calendar.rs`
- `crates/panchang/src/regional/** (new)`
- `crates/calendar-data/src/lib.rs (additive)`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. API: `MonthSystem` enum and pure functions `month_label(record, system)`, `era_year(record, era)`, `samvatsara(year)`; no new astronomy.
2. Implement Purnimanta, Chaitradi/Kartikadi Vikram, Shaka, Kali Yuga, Tamil, Malayalam (Kollam), Bengali (Bangabda), Telugu/Kannada Ugadi year naming.
3. Solar-month day counting for Tamil, Malayalam and Bengali with the regional sunrise or midnight rules.
4. Tests with fixtures from published new-year dates (Ugadi, Gudi Padwa, Puthandu, Vishu, Pohela Boishakh) for 2016-2036.
5. Expose in the generator as metadata only; no duplicate year files.

## Definition of done
- Fixtures pass; wasm build of `calendar-data`/`panchang` helpers is dependency-free.
- `panchang-verifier` PASS.
- Docs explain each system and its conventions.
- Brief status line for workstream F in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Language names for months belong to E; agree on key ids in the PRs.
