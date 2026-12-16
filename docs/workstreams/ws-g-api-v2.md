# Workstream G: Public API v2, integrations and share cards

Wave 1 · Depends on: D (additive schema notes) · Branch: `ws-g/api-v2`

## How to run this brief
Read `CLAUDE.md` and `docs/PLAN.md` first, then follow the `workstream-loop` skill in `.claude/skills`. Gate: `scripts/check.sh` (`--full` when `apps/web` changes). Required reviewer agents before the PR: `panchang-verifier`, `security-reviewer`, then `pr-gatekeeper`. Open one comprehensive PR against `main`; never merge.

## Goal
Make the data easy and cheap to consume from WhatsApp bots, mobile apps, widgets and third parties, with a documented versioned contract.

## Context

- Today: static `api/v1/{city}/{year}.json` (about 140 KB per file) and per-tradition `.ics`. The deployment is about 340 MB and slow to build; H reduces cost, you reduce payload per consumer.

## Owned paths
- `crates/gen/src/**`
- `crates/calendar-data/src/lib.rs (schema)`
- `docs/API.md`
- `api-spec/** (new)`

Anything else is shared or owned elsewhere: make small additive edits only, and say so in the PR.

## Tasks
1. OpenAPI 3.1 file for the static endpoints and JSON Schema files published under `api/v1/schema/`; schema version policy and a changelog.
2. Small purpose-built endpoints: `api/v1/{city}/today.json`, `next-festivals.json`, per-month files, and an optional columnar `*.min.json` for bandwidth-sensitive clients.
3. Share cards: generate per-day SVG and PNG images (`/share/{city}/{date}.png`) with the tithi, festival and sunrise for WhatsApp sharing, in the app's visual style; keep size small.
4. WhatsApp integration design (`docs/integrations/whatsapp.md`): channel broadcast vs Cloud API bot, costs, consent and privacy; build only a minimal, feature-flagged webhook function if it needs no secrets in the repo.
5. Client snippets (curl, JavaScript, Rust, Kotlin, Swift) and a widget data contract that L's snapshot reuses.
6. Contract tests: generated files validate against the JSON Schemas.

## Definition of done
- Schemas validate generator output in CI; docs match behaviour; no breaking change to existing v1 fields.
- `security-reviewer` PASS (CORS only on `/api`, `/ics`, `/share`).
- Brief status line for workstream G in `docs/PLAN.md` updated; docs updated; unverified items listed for the owner.

## Notes
Coordinate with H (output size and build time) and L (snapshot format). Do not change festival rules.
