# Legal and policy text

The user-facing pages live in `apps/web/pages/content/` (privacy, cookies, terms, accessibility, licences, contact, about, help).
This folder records what the owner must confirm before launch; none of it is legal advice.

## Owner to confirm
- **Terms and disclaimer**: jurisdiction and governing-law wording (none is stated today), and whether to add one.
- **Privacy**: the hosting paragraph says Vercel may keep standard request logs. Confirm that matches the Vercel plan settings.
- **Contact**: GitHub issues only. If an email address is wanted for security reports or privacy requests, add it to `contact.html`.
- **Canonical domain**: `apps/web/pages/pages.json` uses `https://kaal-chakra-kappa.vercel.app`. Set the real production origin there (or `SITE_URL`
  in Vercel) once a domain is chosen, and in `apps/web/assets/robots.txt`.
- **Accessibility statement**: says WCAG 2.2 AA is the aim and lists a known gap (no full screen-reader review yet).

## Storage inventory (must match the code)
`kc_lang`, `kc_city` and, only when chosen in Settings, `kc_theme`, `kc_motion`, `kc_text`, `kc_digits`, `kc_sun` and `kc_profile` (localStorage); `kc-shell-v1`, `kc-data-v1` (Cache Storage, `apps/web/assets/sw.js`). No cookies. Any new storage,
analytics, cookie or third-party origin needs a privacy and cookies page update in the same PR.
