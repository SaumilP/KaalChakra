# Workstream K: Android app, Glance widgets and notifications

Wave 3 · Depends on: J (app-core), L · Branch: `ws-k/android`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, `ui-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
A Play-Store-ready Android app with home-screen widgets and reliable local reminders; Google Play is the first store launch target.

## Owned paths
- `apps/android/**`
- `widgets/android/**`
- `docs/android.md`
- `docs/store/google-play.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Tauri v2 Android target in `apps/android` (or the chosen shell) reusing `apps/app-core`; adaptive icon from the new icon.
2. Widgets with Jetpack Glance: 2x2 today (tithi, festival, sunrise) and 4x2 or 4x4 month; data from L's snapshot JSON refreshed by WorkManager; Gujarati text legible at small sizes.
3. Notifications: exact-alarm permission handling, Doze behaviour, channels per tradition; test on API 26 to 35 emulators.
4. Gradle build in CI producing an unsigned AAB; signing setup documented with secrets kept out of the repo.
5. Play listing pack: title, short and long descriptions (Gujarati and English), data-safety answers (no data collected), content rating, screenshots from a deterministic script.

## Definition of done
- CI produces an AAB; instrumentation or emulator smoke test passes; widgets render in screenshots.
- Data-safety statement matches the privacy page.
- Brief status line for workstream K in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Owner action: Google Play developer account, upload key. Do not publish.
