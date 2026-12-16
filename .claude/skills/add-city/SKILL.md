---
name: add-city
description: Add a city to the bundled list with coordinates and time zone. Use when a Gujarati community needs a new location.
---
1. Add a `City` to `CITIES` in `crates/calendar-data/src/lib.rs` (keep the array length constant correct): unique `id` (snake_case ASCII),
   Gujarati and English names, `group`, latitude, longitude (degrees east), altitude in metres, IANA `tz` that `chrono-tz` knows.
2. Check the group label exists in `group_label` in `apps/web/src/main.rs` (add both languages for a new group).
3. Add the city to the sunrise sanity test in `crates/gen/tests/cities.rs` with an approximate published sunrise for a solstice or
   equinox date, tolerance 6 minutes.
4. Generation cost is about 7 seconds per city per 21 years: mention the Vercel build time impact in the PR.
5. `scripts/check.sh`.
