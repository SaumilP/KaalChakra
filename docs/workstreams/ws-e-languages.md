# Workstream E: More languages and fonts

Wave 2 · Depends on: A (string keys stable), F (regional month names) · Branch: `ws-e/languages`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `ui-reviewer`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Support Hindi, Marathi, Tamil, Telugu, Kannada, Malayalam and Bengali (priority order) beside Gujarati and English, with correct scripts, digits and readable fonts.

## Context

- Currently `Lang {Gu, En}` with match-based tables. Restructure so adding a language is data, not code spread across functions.
- Fonts must be OFL, self-hosted, loaded lazily per script through `unicode-range` so users download only what they use (Noto Sans families are the default choice; display weight must stay highly legible).

## Owned paths
- `crates/i18n/**`
- `apps/web/assets/fonts/** (additive)`
- `docs/i18n-review.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Redesign `Lang` and glossary storage (static tables per language, a trait or const struct, compile-time completeness test: every key present in every language or explicitly falling back).
2. Add languages in priority order; native digits where customary; Devanagari for Hindi and Marathi.
3. Draft translations of tithi, paksha, nakshatra, yoga, karana, weekday, month and UI keys from authoritative glossaries; mark each language `draft` in `docs/i18n-review.md` with the exact items a native reviewer must check.
4. Language picker UI (A owns layout; you provide the data and the picker component API).
5. Per-script font loading and line-height tuning; screenshots for each language.

## Definition of done
- Completeness test passes; no key falls back silently except where declared.
- `ui-reviewer` PASS for each new script (no tofu, readable sizes).
- Review sheet lists every unverified term; nothing machine-translated is presented as verified.
- Brief status line for workstream E in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Regional month systems and era names come from F; coordinate the key names for them.
