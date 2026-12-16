# Workstream M: iOS app, WidgetKit and notifications

Wave 3 · Depends on: J (app-core), L · Branch: `ws-m/ios`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, `ui-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
An App Store-ready iOS and iPadOS app with Home and Lock Screen widgets, notifications and a TestFlight pipeline.

## Context

- Needs macOS and Xcode: it cannot be built in the Linux sandbox. Verification is through GitHub Actions macOS runners. Apple Developer account, certificates and App Store Connect are owner action items.

## Owned paths
- `apps/ios/**`
- `widgets/ios/**`
- `docs/ios.md`
- `docs/store/app-store.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Tauri v2 iOS target using `apps/app-core`; app icon set from the new icon.
2. WidgetKit extension in Swift (small, medium, Lock Screen) reading L's snapshot through an App Group; timeline refresh strategy.
3. Local notifications within iOS limits using L's bounded schedule; permissions flow in Gujarati and English.
4. GitHub Actions workflow that builds for the simulator and archives (signing optional); fastlane or xcodebuild instructions for TestFlight.
5. App Store listing pack and privacy nutrition label (no data collected), review notes.

## Definition of done
- CI simulator build and unit tests pass; widget previews captured; privacy label matches the privacy page.
- Brief status line for workstream M in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Do not attempt to publish. Prepare everything and list the owner steps.
