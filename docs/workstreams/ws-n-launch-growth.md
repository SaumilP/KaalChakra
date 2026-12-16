# Workstream N: Launch plan, store listings and community review

Wave 1 · Depends on: none (uses A/K/M screenshots later) · Branch: `ws-n/launch-growth`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Everything needed to launch and grow responsibly: positioning, listings, channels, and a community process that verifies dates.

## Owned paths
- `docs/launch/**`
- `scripts/screenshots.mjs`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Competitor matrix (Tithya, mymuhurat, Shubh Ghadi, Hindu Calendar by Alok Mandavgane, Supastro's list) with feature gaps converted into backlog items filed under the right workstream.
2. Positioning and naming check (KaalChakra, trademark and store-name search), taglines in Gujarati and English, brand voice guide.
3. Store listing drafts for Google Play, App Store, Microsoft Store, Flathub, Snap, F-Droid (where applicable), with keyword research and ASO notes in Gujarati and English.
4. Launch channels and sequencing: Gujarati community groups, Jain sanghs, temple trusts, NRI associations, Gujarati media, Product Hunt, Show HN, r/rust and This Week in Rust, AlternativeTo; a calendar of launch moments (Diwali, Navratri, Uttarayan).
5. Deterministic screenshot script (`scripts/screenshots.mjs`) that regenerates store screenshots in both languages and themes.
6. Community date-review programme: how family and volunteers verify dates, the 'wrong date' issue form (with I), acknowledgement policy.
7. Privacy-friendly metrics proposal (no cookies, no personal data) and a decision card for the owner; non-commercial and donation stance statement.

## Definition of done
- Documents are specific and actionable, no invented statistics or claims about competitors without a cited public source.
- Screenshot script runs in CI-less mode and produces the files listed in the docs.
- Brief status line for workstream N in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
No external posting or account creation: draft only, the owner publishes.
