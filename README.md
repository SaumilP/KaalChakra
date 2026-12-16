# KalaChakra (કાળચક્ર)

A free, open-source, Gujarati-first Panchang calendar written in Rust: daily tithi, nakshatra, yoga, karana,
sunrise/sunset, choghadiya, vrat and festivals (Hindu, Gujarati and Jain) for Vikram Samvat years covering
2016–2036. Targets: web (Vercel), Android, iOS, macOS, Linux, Windows and home-screen widgets.

Status: Phase 0 (scaffold). See the execution plan: https://claude.ai/artifact/5mg22AkgD7oWrsY1YFZJUc

## Layout

- `crates/astro`: time scales and the `Ephemeris` trait (Swiss Ephemeris primary, pure-Rust cross-check)
- `crates/panchang`: tithi, nakshatra, yoga, karana, months, muhurat
- `crates/festivals`: rule engine fed by `data/festivals/*.toml`
- `crates/calendar-data`: day-record schema and data-pack generator
- `crates/i18n`: Gujarati numerals and Panchang glossaries
- `apps/` (Tauri shell, web), `widgets/` (Swift WidgetKit, Kotlin Glance): later phases

## Develop

```sh
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

## Licence and content

AGPL-3.0-or-later (so Swiss Ephemeris can be used). Dates are computed astronomically; no almanac text or
branding from other products is copied. KalaChakra is an independent project.
