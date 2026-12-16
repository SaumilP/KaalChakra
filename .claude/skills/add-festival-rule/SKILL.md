---
name: add-festival-rule
description: Add or change a festival, vrat or observance rule in data/festivals/*.toml with tests. Use for any new festival or tradition tag.
---
1. Pick the file: `hindu.toml`, `vrat.toml`, `jain.toml`, `holiday.toml` (a new tradition gets a new file and a tag in `FestivalInfo` docs).
2. Read an existing rule of the same kind in that file (`lunar`, `solar`, `fixed`, `after`). Fields: `id` (snake_case, unique),
   `name_gu`, `name_en`, `tags`, month/paksha/tithi, `at` (udaya default, madhyahna, aparahna, pradosh, nishita, moonrise),
   `adhik` (no/yes/only), `not_months`, `days` for multi-day spans.
3. Gujarati names must be checked spelling (ask for review when unsure) and English names must be neutral and widely used.
4. Run the `verify-panchang-dates` skill for at least three years, including a year with an Adhik month.
5. `scripts/check.sh`. The catalogue test fails if ids are duplicated or names missing.
