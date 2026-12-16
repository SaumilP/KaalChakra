# ADR 0001: Web UI stack

Status: accepted (2026-12-16) · Workstream A

## Decision
Keep **Leptos 0.8 (client-side rendered, built with trunk)** and style it with **hand-written CSS driven by design tokens**
(`apps/web/assets/style.css`, documented in `docs/design.md`). Routing is a small hash router (`#/today`, `#/month/2026-12`,
`#/week/<date>`, `#/year/<year>`, `#/festivals`, `#/day/<date>`). No JavaScript framework, no CSS framework.

## Why
- The project is Rust-first and the calendar engine's types (`calendar-data`, `i18n`) are shared with the web app, so a Rust
  UI removes a whole class of schema drift. Leptos gives fine-grained reactivity with a small wasm payload.
- Hash routing needs no server rewrites, so the static Vercel output and the strict CSP stay as they are, and the same bundle can
  later be wrapped by Tauri.
- Tokens (colour, type, space, radius, elevation, motion) are CSS custom properties, so light/dark themes and the Gujarati/English
  type pairing are one switch each.

## Tailwind CSS v4 evaluated, not adopted
| | Tailwind v4 via trunk | Hand-written CSS with tokens |
| --- | --- | --- |
| Build | needs the standalone Tailwind binary downloaded in the Vercel build (a new network dependency and failure mode) | none: trunk copies one stylesheet |
| CSP | utility classes are fine, but generated styles must still avoid inline style attributes | no impact |
| Class discipline | class strings spread through Rust `view!` macros, hard to lint | semantic class names, one file to review |
| Gujarati typography | same work either way | same work either way |
| Size | purged CSS is small | about 30 KB unminified, 7 KB gzipped |
Result: the extra build step buys little here. Revisit if the stylesheet grows past roughly 1500 lines or if several
contributors start working on styles at once.

## Other alternatives considered
- Dioxus or Yew: comparable, but Leptos already ships in the repo and its signals fit the calendar's derived data well.
- A JavaScript front end (SvelteKit, Next.js): best ecosystem, but duplicates the data model, breaks the Rust-only goal and
  complicates Tauri reuse.

## Consequences
- All user-visible strings go through `crates/i18n` (new keys live in `crates/i18n/src/web.rs` to avoid merge conflicts with
  the languages workstream; `util::t` falls back to it).
- Only `kc_lang` and `kc_city` were stored at first and the theme followed `prefers-color-scheme`. Settings now offers a light/dark theme and reduced-motion choice; they are stored as `kc_theme` and `kc_motion` only when changed from "match my device", and the privacy and cookies pages say so.
- Dynamic per-element styles use the CSSOM (`style:` directive), never `style=""` attributes.
