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

Times are whole **wall-clock minutes since 00:00 of that date in the city's own time zone**, so `sunrise: 433` is 07:13. Each day has `utc_offset` (minutes east of UTC at local noon, daylight saving included) and the year file names the IANA zone in `tz`. Each instant uses the offset in force at that moment, so on a daylight-saving switch day times after the switch already include it (do not subtract `utc_offset` to get UTC on those two days).
Values can exceed 1440 for events after midnight. `tithi`, `nakshatra`, `yoga` and `karana` are the limbs
prevailing at sunrise: `index` is 1-based and `ends` is when the limb ends. `month` is the Amanta month
(1 Chaitra .. 12 Phalguna), `paksha` 0 = Shukla (Sud) and 1 = Krishna (Vad). Festival ids in a day refer to
`festivals.json`. The Rust types live in `crates/calendar-data`.

Additive day fields (omitted when empty): `polar` is `midnight_sun` or `polar_night` when the Sun neither rises nor
sets (sunrise and sunset are then nominal 06:00 and 18:00 mean solar time). `eclipses` lists solar and lunar
eclipses whose greatest phase is on that date: `kind` (`solar`, `lunar`), `type` (`total`, `annular`, `hybrid`,
`partial`, `penumbral`), `visible` (can be seen from the city), `max`, and for visible ones `start`, `end`,
`local_type`, `magnitude`, `obscuration` (solar) and `sutak_start` (12 h before a solar, 9 h before a lunar eclipse,
absent for penumbral; it lasts until `end`). These times are minutes from the day's midnight and can be negative.
Festival ids ending in `_vaishnava` are Vaishnava-rule twins of an Ekadashi, present only when their date differs.

```sh
curl https://<your-site>/api/v1/ahmedabad/2026.json | jq '.days[0]'
```

Subscribe in Google or Apple Calendar with `https://<your-site>/ics/ahmedabad/all.ics`.

Cities (`/api/v1/cities.json`, 60 of them): 18 in Gujarat, 5 in Maharashtra, 9 elsewhere in India, and Gujarati
diaspora hubs in the UK, Belgium, USA, Canada, Africa, the Gulf, Singapore, Malaysia, Hong Kong, Australia, New
Zealand and Fiji. Each has `group`, `tz` (IANA zone), coordinates and altitude. Daylight saving is applied per day
(offset at each instant). `.ics` feeds cover 2024 onward; the JSON API covers 2016-2036.

## Security headers

`vercel.json` sets a strict CSP (no third-party origins, `object-src 'none'`, `frame-ancestors 'none'`),
HSTS, `nosniff`, `Referrer-Policy: no-referrer`, a locked-down Permissions-Policy and COOP. `/api` and `/ics`
add open CORS and `Cross-Origin-Resource-Policy: cross-origin`. `script-src` keeps `'unsafe-inline'` only because
trunk injects an inline module loader with hashed file names; the app renders no user-supplied HTML and
`connect-src` is `'self'`. Replacing it with a per-build hash is a possible hardening step.
