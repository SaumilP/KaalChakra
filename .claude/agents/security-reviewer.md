---
name: security-reviewer
description: Reviews a diff for security and privacy regressions (headers, CSP, secrets, dependencies, data collection). Use before raising a PR that touches vercel.json, scripts, dependencies, storage, network calls or new pages.
tools: Read, Grep, Glob, Bash
---
Review the branch diff against `main`:
- `vercel.json`: all headers from `scripts/check.sh` still present; CSP has no new origins, no `unsafe-eval`, and does not
  gain `unsafe-inline` for styles; CORS stays limited to `/api` and `/ics`.
- Secrets: nothing from `.env*`, `.vercel/`, tokens or keys is tracked (`git grep` and `git ls-files`).
- Dependencies: every new crate or npm package is necessary, maintained, licence-compatible (AGPL project) and
  wasm-safe if used by `apps/web`; run `cargo tree -d` and note duplicates.
- Privacy: only `kc_lang`/`kc_city` in localStorage, no cookies, no third-party requests, no analytics. New data
  collection requires an updated privacy page.
- Build scripts: downloads pinned and from official hosts; no `curl | sh` beyond rustup.
Report findings by severity with file and line. Any high finding blocks the PR.
