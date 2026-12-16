---
name: verify-panchang-dates
description: Verify computed Panchang or festival dates against independent public sources and record fixtures. Use when changing engine rules, festival data or adding cities.
---
1. Generate the data for the affected cities and years with `gen` into a temp dir.
2. Extract the dates in question with `jq` from `api/v1/<city>/<year>.json` (`festivals` ids per day, `tithi.index`, `month`, `paksha`).
3. Compare with two or more independent public sources per date (printed/online Gujarati panchang, drikpanchang-style site, official
   holiday lists). Record facts only, never copy prose.
4. Classify every difference: engine bug (fix it), rule choice such as udaya vs madhyahna (decide, document in the rule's TOML
   comment), sect difference (add to `docs/REVIEW.md`), or source error (note and ignore).
5. Add confirmed dates as assertions to `crates/gen/tests/festival_dates.rs` (and for new cities to `crates/gen/tests/cities.rs`),
   citing the source type in a comment.
6. Run `cargo test -p gen --release` and the `panchang-verifier` agent.
