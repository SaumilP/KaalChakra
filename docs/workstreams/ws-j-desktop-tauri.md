# Workstream J: Tauri v2 shell: Linux, macOS and Windows

Wave 2 · Depends on: L (snapshot and reminders crate), A (UI stable enough to wrap) · Branch: `ws-j/desktop-tauri`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Ship the web UI as signed-ready native desktop apps with offline data, a tray 'today' menu and local notifications.

## Context

- Same Leptos UI; Tauri v2 hosts the built `dist`. A strict Tauri CSP and capability set are required (no remote origins except the app's own data host when online).

## Owned paths
- `apps/desktop/**`
- `.github/workflows/desktop.yml`
- `docs/desktop.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Scaffold `apps/desktop` (Tauri v2) referencing `apps/web`; dev and build instructions.
2. Offline data: bundle selected cities and years or download-on-first-run and cache; version the cache with the schema version.
3. Native features: tray menu with today's tithi and festival, local notifications from L's schedule, deep links, single-instance.
4. Packaging: AppImage and deb, dmg, msi or nsis; GitHub Actions matrix producing unsigned artefacts; document code signing and notarisation steps the owner must perform (certificates are owner action items).
5. Auto-update design with signature verification (do not store keys in the repo).

## Definition of done
- CI builds all three platforms and launches the app headlessly where possible (smoke).
- Tauri capabilities minimal; `security-reviewer` PASS.
- Brief status line for workstream J in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Mobile targets are K and M, but share the Tauri configuration structure: put shared Rust commands in `apps/app-core` (create it; K and M depend on it).
