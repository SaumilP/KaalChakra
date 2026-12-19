# KaalChakra (કાળચક્ર): working agreement for every session

Free, open-source, Gujarati-first Panchang calendar in Rust. Non-commercial, no ads, no tracking. Accuracy of dates is
the product: a wrong tithi is a worse bug than a missing feature.

## Map
- `crates/astro` ephemeris trait + Swiss backend; `crates/panchang` limbs, months, samvat; `crates/festivals` rule engine
  fed by `data/festivals/*.toml`; `crates/calendar-data` schema, cities, muhurat windows; `crates/i18n` glossaries and
  UI strings; `crates/gen` static API + `.ics` generator; `apps/web` Leptos PWA (trunk).
- Plan and workstreams: `docs/PLAN.md` and `docs/workstreams/*.md`. API: `docs/API.md`. Dates to verify: `docs/REVIEW.md`.
- Deployed on Vercel project `kaal-chakra` (`vercel.json`, `scripts/vercel-build.sh`).

## Commands
- Gate (run before every commit and before a PR): `scripts/check.sh` (add `--full` for trunk build + browser smoke test).
- Web dev: `cd apps/web && trunk serve`; data: `cargo run --release -p gen -- --out dist --cities ahmedabad --from 2026 --to 2026`.
- Git in a fresh empty repo must use `git init --object-format=sha1`.

## Guardrails (do not break these, even if a task seems to need it)
1. Never merge or approve PRs; never push to `main`; never force-push a shared branch. One workstream = one branch
   `ws-<id>/<slug>` = ideally one comprehensive PR. Assign `SaumilP`; a review request on your own PR is refused.
2. `scripts/check.sh` must pass before a PR is raised. Never skip, disable or loosen a test, lint or the CSP to get green.
   If the same check fails 5 times in a row, stop and report with the failing output instead of looping.
3. Date accuracy: any change touching panchang, festivals or data must pass the oracle and festival-date tests, and add or
   update a fixture with a cited public source (a fact, never copied text). Unverified dates go in `docs/REVIEW.md`.
4. Security: no new third-party origins, no inline `style` attributes, no `unsafe-eval`, no secrets in git (`.env*`,
   `.vercel/`), no analytics or cookies without an approved privacy update. Keep `vercel.json` headers intact.
5. Privacy: the site stores only `kc_lang`, `kc_city` and, when chosen in Settings, `kc_theme`, `kc_motion`, `kc_text`, `kc_digits`, `kc_sun` and `kc_profile` in localStorage. Anything more needs `docs` + privacy page updates.
6. Stay inside the files your workstream owns (see its brief). For shared files (`Cargo.toml`, `i18n`, README) make small
   additive edits and rebase on `main` before opening the PR.
7. Licences: AGPL-3.0-or-later project; fonts and data must be OFL/CC0/MIT-compatible and attributed. No Kalnirnay (or any
   other product's) text, layout or branding.
8. Stage files explicitly (`git add <paths>`), never `git add -A`: tool-generated files such as `.env.local` and `.vercel/` hold tokens.
   Check `git status` and `git diff --cached --stat` before every commit.
9. Destructive or outward actions (deleting branches or projects, production deploys, publishing, messaging) need the
   person's go-ahead in the thread.

## Conventions
- Gujarati is the default language, English second; every user-visible string goes through `crates/i18n`
  (footer/legal pages are English-only by decision). Gujarati digits in Gujarati mode.
- Times in the API are minutes since local midnight in the city's own zone, plus `utc_offset`.
- Commit trailer and PR body attribution come from the session context; keep them exactly.
- Prefer few, comprehensive commits and PRs over many small ones (the owner's preference).
- Rust 2021, MSRV 1.89, `cargo fmt`, clippy `-D warnings`. Wasm crates must stay free of native-only deps.
