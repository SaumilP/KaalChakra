---
name: workstream-loop
description: Run one KaalChakra workstream end to end (brief, slices, checks, reviewer agents, one PR). Use when a thread is told to execute a workstream from docs/workstreams.
---
# Workstream loop

Input: a brief in `docs/workstreams/ws-<id>-*.md`. Output: one reviewed branch and one PR that meets the brief's definition of done.

1. **Orient.** Read `CLAUDE.md`, `docs/PLAN.md` (your row and its dependencies) and your brief. Read the memory notes for the project. If a
   dependency workstream is unmerged, work only on the parts the brief marks independent.
2. **Branch.** `git fetch origin main && git checkout -b ws-<id>/<slug> origin/main`.
3. **Plan the slices.** Write 3 to 7 slices in your checklist, each independently testable, ordered riskiest first.
3b. **Optional roles.** Ask `senior-architect` for an ADR when a change crosses crates or alters a schema, `researcher` when a convention or
   platform rule is unclear, `senior-developer` to implement a slice, and `unit-tester` after each slice for tests and coverage.
4. **Loop per slice** (at most 5 attempts per failing check, then stop and report):
   implement, then `scripts/check.sh`; fix root causes (never weaken a test, lint or the CSP); commit locally only when green.
   UI slices: screenshot at phone and desktop, light and dark, Gujarati and English, and look at them.
5. **Review gate.** Run the agents the brief requires: `panchang-verifier` for engine, data or gen work, `ui-reviewer` for
   `apps/web`, `security-reviewer` always. Fix every blocking finding and re-run `scripts/check.sh --full`.
6. **Squash** to one comprehensive commit (message explains why, with the required trailers). Update the status line for your
   workstream in `docs/PLAN.md` and any docs.
7. **Definition of done.** Run `pr-gatekeeper`. Only on READY: `git push -u origin <branch>`, open the PR against `main` using
   the project body template from the session context (attribution lines first, test plan with honest checkboxes),
   assign `SaumilP`, subscribe to PR activity.
8. **After the PR.** Fix red CI at the root cause. Answer review comments. Never merge. When merged, report once in the thread, save any
   durable learning to project memory, and resolve the thread.

Stop and ask (decision card) when: the brief is ambiguous in a way that changes the goal, a guardrail in `CLAUDE.md` would be
broken, a paid service or new third-party origin is needed, or you would touch paths another workstream owns.
