---
name: vercel-deploy
description: Deploy or diagnose the KaalChakra site on Vercel (project kaal-chakra). Use for production deploys and build failures.
---
- Project: `kaal-chakra` in team `tdh-projects`. Build is `scripts/vercel-build.sh` (installs Rust, wasm target and trunk's musl build, runs
  trunk, then `gen --out dist`). Free plan: one build at a time, 45 minute limit, 2 vCPU; the full 60-city build takes about 20 minutes.
- CLI needs the hosts `vercel.com`, `api.vercel.com` and the deployment host allowed for the session; login is a device-code flow the owner approves.
- Link with `vercel link --yes --project kaal-chakra`; this writes `.env.local` and `.vercel/`: never commit them. Revert any `.gitignore` edit it makes.
- Deploy without waiting: `vercel deploy --prod --yes --no-wait`; poll `vercel inspect <url>`; logs with `--logs`.
- A deployment stuck in Queued with nothing else running: cancel (`vercel api -X PATCH /v12/deployments/<id>/cancel`) and redeploy.
- Never create a second project for this app. Production deploys and domain changes need the owner's go-ahead.
