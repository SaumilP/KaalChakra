# Workstream B: Legal, help and about pages plus SEO

Wave 1 · Depends on: A for the footer slot (add links additively) · Branch: `ws-b/pages-seo`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `security-reviewer`, `ui-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Add the missing pages (About, Help/FAQ, Privacy, Cookies and storage, Terms/Disclaimer, Accessibility, Licences and credits, Contact, 404) and the SEO basics, in English.

## Context

- Pages are English-only by owner decision. The app sets no cookies and stores only `kc_lang` and `kc_city` in localStorage; the policy must say exactly that and must be updated by any workstream that changes it.
- Prefer generated static HTML (fast, CSP-friendly, SEO-friendly) over client routing. Record the choice in `docs/adr/0002-static-pages.md`.

## Owned paths
- `apps/web/pages/**`
- `apps/web/assets/sitemap.xml`
- `apps/web/assets/robots.txt`
- `docs/legal/**`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. Write the content: plain-language, accurate (calculation method, ephemeris, accuracy limits, how to report a wrong date through GitHub issues, open-source licence AGPL-3.0, font and data credits incl. Swiss Ephemeris).
2. Help/FAQ: how to read tithi, paksha, nakshatra, yoga, karana, choghadiya, Rahu kaal; Amanta vs Purnimanta; Vikram vs Shaka; subscribing to the `.ics` feeds; using the API.
3. Build step that renders pages to `dist/<page>/index.html` with a shared layout matching the app (reuse the CSS tokens), canonical URLs, Open Graph and Twitter cards, `sitemap.xml`, `robots.txt`, manifest shortcuts.
4. Footer links on every page; a 404 page; skip-link and landmarks; no third-party scripts or fonts.
5. Disclaimer wording reviewed by the owner (not legal advice; owner must confirm jurisdiction wording and a contact route).

## Definition of done
- All pages reachable from the footer, pass `ui-reviewer`, Lighthouse SEO >= 95.
- Privacy and cookie text matches reality (verified by the `security-reviewer` agent against the code).
- `vercel.json` serves the pages with the existing security headers (clean URLs).
- Brief status line for workstream B in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Do not edit the app logic. Contact is a GitHub issues link only (no form, no email collection).
