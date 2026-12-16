# KaalChakra execution plan

Status 2026-12-16: Phases 0-4 are merged to `main` (engine, calendar months and samvat, festival rules, static API and `.ics`
feeds, Leptos PWA, 60 cities with time zones, security headers). The site deploys to Vercel project `kaal-chakra`.
The remaining work is split into 14 independent workstreams that parallel threads can execute.

## How the work is run (loop engineering)

Every workstream is a loop with hard gates, defined in `.claude/skills/workstream-loop`:

```
brief -> branch ws-<id>/<slug> -> slice -> scripts/check.sh -> (fix root cause, max 5 tries) -> next slice
      -> reviewer agents (panchang-verifier / ui-reviewer / security-reviewer) -> squash -> pr-gatekeeper READY -> one PR
      -> CI and review feedback -> owner merges
```

- **Single gate:** `scripts/check.sh` (fmt, clippy `-D warnings`, tests, wasm check, header validation, secret scan, generator smoke;
  `--full` adds trunk build and a headless-browser smoke test). CI runs the same script.
- **Guardrails:** `CLAUDE.md` (no merging, no weakened tests or CSP, no secrets, date-accuracy rules, privacy rules, file ownership).
- **Agents:** `.claude/agents/`. Loop gates: `panchang-verifier`, `ui-reviewer`, `security-reviewer`, `pr-gatekeeper`.
  Roles for building and evolving the product (optional in the loop): `senior-developer` (implement and refactor), `unit-tester` (tests and
  coverage), `senior-architect` (ADRs, schema and API design, conflict resolution), `researcher` (competitors, conventions, platform rules,
  product evaluation with cited sources).
- **Skills:** `workstream-loop`, `verify-panchang-dates`, `add-festival-rule`, `add-city`, `ui-change`, `open-pr`, `vercel-deploy`.
- **Stop conditions:** five consecutive failures of the same check, an ambiguous goal, a guardrail conflict, a new paid service or third-party
  origin, or work in another workstream's paths. The thread then reports with evidence instead of pushing on.

## Workstreams

| ID | Workstream | Wave | Depends on | Status |
| --- | --- | --- | --- | --- |
| A | [UI v2: modern design system and views](workstreams/ws-a-ui-v2.md) | 1 | none (B adds footer links later) | In review: PR #17 |
| B | [Legal, help and about pages plus SEO](workstreams/ws-b-pages-seo.md) | 1 | A for the footer slot (add links additively) | Done: PR #16 |
| C | [Engine accuracy, eclipses and ayanamsa options](workstreams/ws-c-engine-accuracy.md) | 1 | none | PR open: Bhadra, Vaishnava Ekadashi, eclipses/Sutak, ayanamsa, DST, 6-city oracle |
| D | [Festival and observance data coverage](workstreams/ws-d-festival-data.md) | 1 | C for new engine features (Bhadra, Smarta/Vaishnava) | In PR: +25 rules, descriptions, sect tags, Ekadashi month fix; date audit pending family |
| E | [More languages and fonts](workstreams/ws-e-languages.md) | 2 | A (string keys stable), F (regional month names) | In PR: 7 draft languages (hi, mr, ta, te, kn, ml, bn), Noto Sans per script, picker; all drafts await native review ([sheet](i18n-review.md)) |
| F | [Regional calendar systems](workstreams/ws-f-regional-calendars.md) | 2 | C merged (shares panchang internals) | In PR: docs/regional-calendars.md, `calendar_data::regional`, `/regional/{year}.json` (unverified dates in docs/REVIEW.md) |
| G | [Public API v2, integrations and share cards](workstreams/ws-g-api-v2.md) | 1 | D (additive schema notes) | In review: endpoints, schemas, OpenAPI, share cards, WhatsApp design (PR raised) |
| H | [Build speed, size, deployment and CSP hardening](workstreams/ws-h-delivery-security.md) | 1 | none (G informs payload choices) | In review: external boot scripts (no `unsafe-inline`), pinned verified tools, build cache, deploy docs; Vercel warm timing unverified |
| I | [Testing, CI/CD and repository hygiene](workstreams/ws-i-quality-ci.md) | 1 | none | PR open: e2e, axe, Lighthouse, nightly, deny, MSRV, templates, release |
| J | [Tauri v2 shell: Linux, macOS and Windows](workstreams/ws-j-desktop-tauri.md) | 2 | L (snapshot and reminders crate), A (UI stable enough to wrap) | In review: `apps/app-core`, Tauri shell (tray, notifications, deep links, single-instance), CI matrix, signing and updater design in `docs/desktop.md`; only Linux built locally |
| K | [Android app, Glance widgets and notifications](workstreams/ws-k-android.md) | 3 | J (app-core), L | Not started |
| L | [Reminders and widget snapshot core crate](workstreams/ws-l-reminders-core.md) | 1 | none | PR open: `crates/reminders` and `docs/reminders.md` (contract published) |
| M | [iOS app, WidgetKit and notifications](workstreams/ws-m-ios.md) | 3 | J (app-core), L | Not started |
| N | [Launch plan, store listings and community review](workstreams/ws-n-launch-growth.md) | 1 | none (uses A/K/M screenshots later) | Drafted: docs/launch/ pack and screenshot script in PR (owner actions listed in docs/launch/OWNER-ACTIONS.md) |

Waves: 1 starts now and runs in parallel; 2 starts when its dependency has merged (or has published its contract); 3 follows wave 2.
Each brief in `docs/workstreams/` is self-contained: goal, owned paths, tasks, definition of done.

## Conflict map (who may edit what)

| Area | Owner | Others |
| --- | --- | --- |
| `apps/web/src`, `style.css` | A | B (footer links, additive), E (picker data) |
| `crates/panchang`, `crates/astro`, `crates/festivals/src` | C (F for `calendar.rs`) | none |
| `data/festivals` | D | C (adds engine features only) |
| `crates/i18n` | E | A and others add keys additively |
| `crates/gen`, `docs/API.md`, schema | G | C (DST offsets), D (additive fields), L (snapshot) |
| `vercel.json`, `scripts/vercel-build.sh` | H | none |
| `.github`, `tests/e2e`, `scripts/check.sh` | I (check.sh additive for all) | none |
| `crates/reminders` | L | J, K, M consume |
| `apps/desktop`, `apps/app-core` | J | K, M consume |

Shared files (`Cargo.toml`, `Cargo.lock`, `README.md`): additive edits, rebase on `main` before the PR, resolve conflicts by keeping both sides.

## Milestones

1. **v0.9 web beta**: A, B, H, I merged; site live on the production domain; owner and family have verified dates (C, D).
2. **v1.0 web launch**: C, D, G, N done; `.ics` and API documented; launch channels ready.
3. **v1.1 Android and desktop**: L, J, K merged; Play internal testing, then production.
4. **v1.2 iOS and languages**: M, E, F merged; TestFlight, then App Store.

## Owner action items (cannot be done by a thread)

- Connect the GitHub repo to Vercel project `kaal-chakra` and turn on automatic deletion of merged branches in the GitHub repo settings.
- Delete the merged branches `phase-0-scaffold`, `phase-1-astro`, `phase-2-calendar`, `phase-3-product`, `phase-4-cities`.
- Domain name decision and DNS; approve each production deploy.
- Family review of dates (`docs/REVIEW.md`) and Gujarati wording (`needs_review` markers).
- Native-speaker reviewers for each added language.
- Accounts and signing: Google Play developer account and upload key, Apple Developer Program, Microsoft Store, desktop code-signing certificates.
- Decide on privacy-friendly analytics (N will bring a decision card).
- Approve legal wording on the privacy, cookie and disclaimer pages (B).
