# Workstream D: Festival and observance data coverage

Wave 1 · Depends on: C for new engine features (Bhadra, Smarta/Vaishnava) · Branch: `ws-d/festival-data`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `panchang-verifier`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Make the festival catalogue complete and correct for Hindu, Gujarati and Jain users, with sect tags and short explanations, without copying any almanac text.

## Context

- Rules are TOML (`lunar`, `solar`, `fixed`, `after`); see the `add-festival-rule` skill. Tradition filters in the app use tags `hindu`, `gujarati`, `jain`, `vrat`, `holiday`.

## Owned paths
- `data/festivals/**`
- `crates/gen/tests/festival_dates.rs`
- `docs/REVIEW.md (append only)`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Audit the existing ~100 rules against two public sources per festival for 2024-2030 and fix or document differences.
2. Add Gujarati-specific observances: Bestu Varas, Labh Pancham, Bhai Beej, Dhanteras, Kali Chaudas, Sharad Purnima garba nights, Uttarayan (Vasi Uttarayan), Shravan specials (Shitala Satam, Randhan Chhath, Jaya Parvati, Gokul Ashtami, Nag Panchami), Dev Diwali, Ambaji and Dwarka fairs, Swaminarayan and Jalaram Jayanti, Vallabhacharya Jayanti.
3. Jain: Paryushan, Samvatsari, Das Lakshana (Digambar), Mahavir Jayanti, Diwali (Nirvana), Gyan Panchami, Mauna Ekadashi, Chaturmas start/end, Oli, Akshaya Tritiya; add sect tags `jain-shwetambar` and `jain-digambar` and keep the generic `jain` tag.
4. National and Gujarat state holidays and bank holidays as `holiday` (fixed-date rules, verified against official lists for 2024-2030).
5. Add a short English and Gujarati description to each festival (new optional fields `desc_gu`, `desc_en` in the TOML; extend `FestivalInfo` additively) and mark Gujarati wording `needs_review = true` until the owner or family approves.
6. Add confirmed dates to `festival_dates.rs` with a source-type comment.

## Definition of done
- `panchang-verifier` PASS; `cargo test -p gen --release` and `-p festivals` green.
- Every rule has `name_gu`, `name_en`, tags; catalogue ids unique; ICS output regenerates.
- Open questions appended to `docs/REVIEW.md` for the family.
- Brief status line for workstream D in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Changing `FestivalInfo` fields is a schema change: make it additive and tell G (API) in the PR.
