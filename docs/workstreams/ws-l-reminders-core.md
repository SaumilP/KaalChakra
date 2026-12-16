# Workstream L: Reminders and widget snapshot core crate

Wave 1 · Depends on: none · Branch: `ws-l/reminders-core`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `panchang-verifier`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
One pure-Rust crate that turns user preferences plus the day data into notification schedules and compact widget snapshots, shared by web, desktop, Android and iOS.

## Owned paths
- `crates/reminders/**`
- `docs/reminders.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Define `Preferences` (city, traditions, languages, reminder offsets, quiet hours) and `Reminder {when (UTC and local), title, body, tag}`.
2. Schedule generator for festivals, vrats (Ekadashi, Pradosh, Sankashti), Amavasya and Purnima, Rahu kaal alerts, daily morning summary; bounded look-ahead (for iOS 64 pending notification limit and Android alarm limits).
3. Snapshot generator: today plus next 7 days as a small JSON document (versioned) for widgets, with localised strings from `crates/i18n`.
4. iCalendar `VALARM` support for the `.ics` feeds (coordinate with G).
5. wasm-safe (no threads, no native deps); property tests for DST transitions and overseas cities.

## Definition of done
- `scripts/check.sh` green incl. wasm check; deterministic outputs under test; docs show the JSON contract.
- Brief status line for workstream L in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Defines the contract that J, K and M implement. Publish the snapshot schema in `docs/reminders.md` early (first commit on your branch) so those threads can start.
