---
name: open-pr
description: Raise a KalaChakra pull request correctly (body template, assignee, subscription). Use after pr-gatekeeper says READY.
---
0. Before committing run `git status` and `git diff --cached --stat`; stage explicit paths, never `git add -A`; confirm no `.env*` or `.vercel/` files are staged.
1. Push with `git -c push.negotiate=true push -u origin <branch>`.
2. Create the PR with `gh api repos/SaumilP/KaalChakra/pulls` (REST only; `gh pr` and GraphQL are refused): body starts with the
   attribution comment and "Requested by" line from the session context, then Summary and Test plan (tick only what you ran), then
   the Claude footer lines from the session context. Mirror the repository PR template if one exists.
3. `gh api -X POST repos/SaumilP/KaalChakra/issues/<n>/assignees -f 'assignees[]=SaumilP'`.
4. Subscribe to PR activity; wait for events instead of polling. Never merge or approve.
5. Branch deletion is blocked for sessions: ask the owner to enable auto-delete of head branches.
