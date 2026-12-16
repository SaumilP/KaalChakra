# KalaChakra static API (v1)

Everything is pre-computed by `cargo run -p gen -- --out dist` and served as static files, so it works on
any CDN (Vercel free tier included) and from WhatsApp bots, mobile apps and widgets. CORS is open.

| Path | Content |
| --- | --- |
| `/api/v1/meta.json` | ayanamsa, ephemeris, month system, first/last year, schema version |
| `/api/v1/cities.json` | bundled cities with coordinates |
| `/api/v1/festivals.json` | festival catalogue: `id`, `name_gu`, `name_en`, `tags`; optional `desc_gu`, `desc_en`, `needs_review` (additive in this release) |
| `/api/v1/{city}/{year}.json` | one `YearData` document: a `DayRecord` per civil day |
| `/ics/{city}/{tradition}.ics` | iCalendar feed; `tradition` is `all`, `hindu`, `gujarati`, `jain`, `vrat` or `holiday` |

Times are whole **minutes since local midnight in the city's own time zone**, so `sunrise: 433` is 07:13. Each day has `utc_offset` (minutes east of UTC, daylight saving included) and the year file names the IANA zone in `tz`.
Values can exceed 1440 for events after midnight. `tithi`, `nakshatra`, `yoga` and `karana` are the limbs
prevailing at sunrise: `index` is 1-based and `ends` is when the limb ends. `month` is the Amanta month
(1 Chaitra .. 12 Phalguna), `paksha` 0 = Shukla (Sud) and 1 = Krishna (Vad). Festival ids in a day refer to
`festivals.json`. The Rust types live in `crates/calendar-data`.

```sh
curl https://<your-site>/api/v1/ahmedabad/2026.json | jq '.days[0]'
```

Subscribe in Google or Apple Calendar with `https://<your-site>/ics/ahmedabad/all.ics`.

Cities (`/api/v1/cities.json`, 60 of them): 18 in Gujarat, 5 in Maharashtra, 9 elsewhere in India, and Gujarati
diaspora hubs in the UK, Belgium, USA, Canada, Africa, the Gulf, Singapore, Malaysia, Hong Kong, Australia, New
Zealand and Fiji. Each has `group`, `tz` (IANA zone), coordinates and altitude. Daylight saving is applied per day
(offset at local noon). `.ics` feeds cover 2024 onward; the JSON API covers 2016-2036.

## Security headers

`vercel.json` sets a strict CSP (no third-party origins, `object-src 'none'`, `frame-ancestors 'none'`),
HSTS, `nosniff`, `Referrer-Policy: no-referrer`, a locked-down Permissions-Policy and COOP. `/api` and `/ics`
add open CORS and `Cross-Origin-Resource-Policy: cross-origin`. `script-src` keeps `'unsafe-inline'` only because
trunk injects an inline module loader with hashed file names; the app renders no user-supplied HTML and
`connect-src` is `'self'`. Replacing it with a per-build hash is a possible hardening step.
