# ADR 0002: Info pages are generated static HTML

Status: accepted (workstream B)

Context: About, Help, Privacy, Cookies, Terms, Accessibility, Licences, Contact and a 404 page are needed, in English only. The app is a
Leptos client-side single page with a strict CSP.

Decision: render them at build time with `apps/web/pages/build.mjs` (plain Node, no dependencies) from HTML fragments in
`apps/web/pages/content/`, one shared layout and one stylesheet. Output is `dist/<slug>/index.html` (served as `/<slug>` by `cleanUrls`),
`dist/404.html`, `sitemap.xml` and `robots.txt`.

Why: crawlers and users without WASM get real content; no client router or inline script is needed; the pages stay valid under
`script-src` and `style-src 'self'`; legal text lives in reviewable files. Cost: a second tiny build step, and the app footer links to full
page loads rather than in-app routes.

Details:
- The stylesheet is emitted as `pages.<hash>.css` because `vercel.json` serves `*.css` as immutable for a year.
- `node apps/web/pages/build.mjs --check` (part of `scripts/check.sh`) validates titles, descriptions, canonical links, one h1, internal links,
  no inline styles or scripts, no third-party resources, and no placeholder text.
- Canonical origin comes from `pages.json` (`site`), overridable with the `SITE_URL` environment variable at build time.
- Privacy and cookie wording must be updated by any change to what the site stores. `security-reviewer` checks it against the code.
- `apps/web/assets/robots.txt` is a fallback; the build overwrites it with the same rules plus the sitemap line. Keep them in sync.
