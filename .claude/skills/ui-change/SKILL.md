---
name: ui-change
description: Make and verify a change to the KaalChakra web UI (apps/web) with screenshots and accessibility checks.
---
1. Edit `apps/web/src/main.rs` and `apps/web/assets/style.css`. No inline `style` attributes (CSP), no new origins, no new fonts without
   OFL licence files in `apps/web/assets/fonts`. All text through `crates/i18n` (footer and legal pages are English-only).
2. Build and serve: `cd apps/web && trunk build --release`, then `cargo run --release -p gen -- --out dist --from 2026 --to 2026 --cities ahmedabad,london`
   and `python3 -m http.server` in `dist`.
3. Screenshot with Playwright (deviceScaleFactor 1): 390x844 and 1280x900, light and dark, Gujarati and English, plus the open day sheet.
   Look at every image. Gujarati must stay in the calm readable faces (Anek Gujarati, Hind Vadodara).
4. Contrast AA, tap targets 44px, keyboard focus visible, `prefers-reduced-motion` respected, no horizontal overflow.
5. `scripts/check.sh --full`, then the `ui-reviewer` agent.
