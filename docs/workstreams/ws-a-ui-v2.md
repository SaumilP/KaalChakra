# Workstream A: UI v2: modern design system and views

Wave 1 · Depends on: none (B adds footer links later) · Branch: `ws-a/ui-v2`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `ui-reviewer`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Make the web app look and feel top-tier on phone, tablet and desktop, with the best front-end stack for a Rust PWA, while staying fast, accessible and readable in Gujarati.

## Context

- Owner feedback so far: Gujarati display font was too fancy (now Anek Gujarati headings + Hind Vadodara body: keep calm, legible Gujarati faces); the dark maroon top bar blended with the hero (now a light glass top bar and a vivid indigo to magenta to saffron hero: keep the top bar, hero and calendar clearly distinct); footer must be English-only.
- Stack decision to confirm in an ADR: keep Leptos (Rust requirement). Evaluate Tailwind CSS v4 through trunk's `tailwind-css` pipeline plus design tokens versus hand-written CSS, and choose with a short pros/cons and a build-time check (Vercel builds must stay simple).
- Keep CSP intact: no inline style attributes, no third-party origins.

## Owned paths
- `apps/web/src/**`
- `apps/web/assets/style.css`
- `apps/web/index.html`
- `docs/adr/0001-ui-stack.md`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Design tokens: colour (light/dark, AA contrast), type scale, spacing, radii, elevation, motion; document them in `docs/design.md` with swatches.
2. App shell: sticky top bar, bottom tab bar on phones, two-pane layout on tablet/desktop (calendar + persistent day panel).
3. Views: Month (wall-calendar feel, original design), Week, Day (full page), Year overview (festival density), Festival list with search and date range, Today.
4. City picker with search and region groups; tradition filter chips; language switch; all persisted (`kc_lang`, `kc_city` only).
5. Print stylesheet for a printable month page.
6. Loading skeletons, offline and error states, PWA install prompt UI, tasteful motion that respects `prefers-reduced-motion`.
7. Keyboard grid navigation (arrow keys, PageUp/PageDown for months), `aria-live` month announcements, focus management for the sheet.
8. Every string via `crates/i18n` (add keys additively; footer and legal copy stay English).

## Definition of done
- Lighthouse mobile: performance >= 90, accessibility >= 95, best practices 100 (record scores in the PR).
- `scripts/check.sh --full` passes; `ui-reviewer` returns PASS on phone/desktop, light/dark, Gujarati/English screenshots attached to the PR.
- No horizontal overflow at 320px; tap targets >= 44px; contrast AA.
- ADR merged explaining the stack decision.
- Brief status line for workstream A in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Shares `apps/web/src/main.rs` with B only for footer links; B adds a footer component hook, you own everything else. Split `main.rs` into modules early to reduce conflicts.
