# KaalChakra static API (v1)

Machine-readable contract: OpenAPI 3.1 at `/api/v1/openapi.yaml` and JSON Schemas at
`/api/v1/schema/kalachakra-v1.schema.json` (sources in `api-spec/`, policy and history in `api-spec/CHANGELOG.md`).
Additive changes keep `schema: 1`; clients must ignore unknown fields. CI validates generator output against the schemas.

Everything is pre-computed by `cargo run -p gen -- --out dist` and served as static files, so it works on
any CDN (Vercel free tier included) and from WhatsApp bots, mobile apps and widgets. CORS is open on `/api`, `/ics` and `/share`.

| Path | Content |
| --- | --- |
| `/api/v1/meta.json` | ayanamsa, ephemeris, month system, first/last year, schema version |
| `/api/v1/cities.json` | bundled cities with coordinates |
| `/api/v1/festivals.json` | festival catalogue: `id`, `name_gu`, `name_en`, `tags`; optional `desc_gu`, `desc_en`, `needs_review`, and `names` (language code to name for `hi mr ta te kn ml bn`; machine drafts, fall back to `name_en`) |
| `/api/v1/{city}/{year}.json` | one `YearData` document: a `DayRecord` per civil day |
| `/api/v1/{city}/{year}.min.json` | the same year in columnar form (one array per field, dates implied from `start`) |
| `/api/v1/{city}/{year}/{MM}.json` | one Gregorian month (`MonthData`, about 12 KB) |
| `/api/v1/{city}/today.json` | the build day and six more days (`TodayData`), for widgets and bots |
| `/api/v1/profiles/pushtimarg-nathdwara.json` | Pushtimarg - Nathdwara Tippani profile: observances with source links per date, `status` (`needs_review` until a haveli reviewer signs off), `validated_cities` and an optional separately sourced `parana`; never read a `references` or `computed` date as the haveli's |
| `/api/v1/profiles/pushtimarg-nathdwara-days.json` | Day notes of the Nathdwara Tippani (VS 2083): date, tithi, kind, `recurrence` (`annual`, `adhik`, `occasional`), Hindi as the booklet gives it plus Gujarati and English drafts, optional `parana_before` and `time`, and the `source` (PDF link, SHA-256, retrieval date). `needs_review` until a haveli reviewer signs off |
| `/api/v1/content/pushtimarg.json` | 35 festival and personality pages copied from pushtimarg.net (English text, one picture each under `/content/pushtimarg/`), each with `source_url`. Third-party works with no published licence, not covered by the project licence: show the source link beside any use and remove on request. Day notes reference them by id (`content`) |
| `/api/v1/{city}/next-festivals.json` | the next 30 festival entries from the build day |
| `/api/v1/{city}/regional/{year}.json` | regional calendar metadata (`RegionalYear`): new-year dates, Tamil/Malayalam/Bengali month starts, era years and Samvatsara ids; see `docs/regional-calendars.md` |
| `/s/{city}/{date}` (Gujarati), `/s/{lang}/{city}/{date}` (`en`, `hi`, `mr`, `ta`, `te`, `kn`, `ml`, `bn`) | Link-preview landing page in that language (Open Graph + Twitter large card, redirects to `/?lang={lang}#/day/{date}` so the app opens in the sender's language). This is the URL the in-app Share buttons send |
| `/share/brand.png`, `/share/brand.<en\|hi\|mr>.png` | Evergreen 1200x630 brand cards (Gujarati is bilingual; other languages use the English card) |
| `/s/[<lang>/]invite` | Invitation landing page in a language: that language's brand card as the preview, then opens the app with `?lang=` |
| `/share/{city}/{date}.png` | 1200x630 share card (Gujarati); `{date}.en.png` is English, `.hi.png` Hindi and `.mr.png` Marathi (other languages' pages show the English card); `.svg` variants exist |
| `/api/v1/openapi.yaml`, `/api/v1/schema/*.json` | the contract |
| `/ics/{city}/{tradition}-alarm.ics` | the same feed with a 07:00 reminder (`VALARM`) on every event day; many calendar apps ignore alarms on subscribed feeds, so import the file if you need them |
| `/ics/{city}/{tradition}.ics` | iCalendar feed; `tradition` is `all`, `hindu`, `gujarati`, `jain`, `vrat` or `holiday` |

Times are whole **wall-clock minutes since 00:00 of that date in the city's own time zone**, so `sunrise: 433` is 07:13. Each day has `utc_offset` (minutes east of UTC at local noon, daylight saving included) and the year file names the IANA zone in `tz`. Each instant uses the offset in force at that moment, so on a daylight-saving switch day times after the switch already include it (do not subtract `utc_offset` to get UTC on those two days).
Values can exceed 1440 for events after midnight. `tithi`, `nakshatra`, `yoga` and `karana` are the limbs
prevailing at sunrise: `index` is 1-based and `ends` is when the limb ends. `month` is the Amanta month
(1 Chaitra .. 12 Phalguna), `paksha` 0 = Shukla (Sud) and 1 = Krishna (Vad). Festival ids in a day refer to
`festivals.json`. The Rust types live in `crates/calendar-data`.

Disc-centre variants (additive): `sunrise_c`, `sunset_c`, `next_sunrise_c`, `moonrise_c` and `moonset_c` are the same events for the centre of the Sun's or Moon's disc (refraction included); the plain fields are the upper edge, which is the default everywhere. Centre sunrise is about 1 to 3 minutes later and sunset 1 to 3 minutes earlier, which is how many printed almanacs list them. `rashi` is the sidereal Moon sign at sunrise (`index` 1 Mesha .. 12 Meena) with `ends`, the minute the Moon enters the next sign. The columnar file adds `sunrise_c`.. `moonset_c`, `rashi` and `rashi_ends`.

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

## Small endpoints

`today.json` and `next-festivals.json` are static files regenerated on every deployment, because a static host cannot
know "today". Each carries `generated_for` (the city-local date it was built for). `today.json` holds that day plus six
more, so a client that is a few days stale still finds its own date; when it does not, fall back to the month or year file.
Schedule a daily deployment (a Vercel cron or deploy hook) to keep both fresh; the owner has to set that up.

The columnar `*.min.json` carries the same values as the year file: `columns.sunrise[i]` belongs to the date
`start` + `i` days; absent moonrise or moonset are `null`; `adhik` is 0 or 1; each `festivals[i]` is a list of ids. Gzip
makes the object form compress well already, and the columnar form leaves out the optional `polar` and `eclipses` fields, so use the columnar form mainly where the client parses less (embedded, widgets).

## Share cards

`/share/{city}/{date}.png` is a 1200x630 palette PNG of about 27 KB showing the date, tithi, paksha, lunar month, Vikram
Samvat, up to two festivals, sunrise and sunset. Send the direct URL in WhatsApp and the image previews inline. The `.svg`
twin (about 2 KB) uses the Anek Gujarati font if installed; PNG is the portable format. Cards are generated for
`ahmedabad`, `vadodara`, `surat` and `rajkot`, for the build day and the 89 days after it (`--share-days`, `--share-cities`
change this; `--share-cities none` skips them), because each day costs about 54 KB in both languages and the
deployment size matters. Other cities and dates return 404 and clients should fall back to text built from `today.json`.
The font is Anek Gujarati Bold (OFL), see `crates/gen/fonts/`.

## Client snippets

```sh
curl -s https://<your-site>/api/v1/ahmedabad/today.json | jq '.days[0] | {date, sunrise, tithi: .tithi.index, festivals}'
```

```js
// JavaScript (browser or Node 18+)
const base = "https://<your-site>";
const t = await (await fetch(`${base}/api/v1/ahmedabad/today.json`)).json();
const day = t.days.find(d => d.date === new Date().toISOString().slice(0, 10)) ?? t.days[0];
const hhmm = m => `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
console.log(day.date, "sunrise", hhmm(day.sunrise));
```

```rust
// Rust: depend on the `calendar-data` crate for the types (reqwest + serde shown)
let t: calendar_data::TodayData =
    reqwest::get("https://<your-site>/api/v1/ahmedabad/today.json").await?.json().await?;
println!("{} sunrise {}", t.days[0].date, t.days[0].sunrise);
```

```kotlin
// Kotlin (kotlinx.serialization; fields are snake_case, ignoreUnknownKeys = true)
@Serializable data class Limb(val index: Int, val ends: Int)
@Serializable data class Day(val date: String, val sunrise: Int, val sunset: Int, val tithi: Limb,
    val festivals: List<String>, val utc_offset: Int)
@Serializable data class Today(val generated_for: String, val days: List<Day>)
val today = Json { ignoreUnknownKeys = true }
    .decodeFromString<Today>(URL("https://<your-site>/api/v1/ahmedabad/today.json").readText())
```

```swift
// Swift (Codable; use convertFromSnakeCase)
struct Limb: Decodable { let index: Int; let ends: Int }
struct Day: Decodable { let date: String; let sunrise: Int; let sunset: Int; let tithi: Limb; let festivals: [String] }
struct Today: Decodable { let generatedFor: String; let days: [Day] }
let d = JSONDecoder(); d.keyDecodingStrategy = .convertFromSnakeCase
let today = try d.decode(Today.self, from: Data(contentsOf: URL(string: "https://<your-site>/api/v1/ahmedabad/today.json")!))
```

## Widget data contract

Widgets read `today.json` (`TodayData`) and the festival catalogue, nothing else. The fields a widget may rely on:
`days[].date`, `weekday`, `sunrise`, `sunset`, `tithi.index`, `tithi.ends`, `paksha`, `month`, `adhik`, `vikram_samvat`,
`festivals` (ids resolved through `festivals.json`) and `utc_offset`. Names come from the app's own strings (`crates/i18n`)
or the catalogue, never from the API. The reminders crate (workstream L) builds its local snapshot from the same
`DayRecord`, so a widget can run offline from a cached `today.json`; treat entries whose `date` is before the device's local
date as stale. See also `docs/integrations/whatsapp.md`.

## Security headers

`vercel.json` sets a strict CSP (no third-party origins, `object-src 'none'`, `frame-ancestors 'none'`),
HSTS, `nosniff`, `Referrer-Policy: no-referrer`, a locked-down Permissions-Policy and COOP. `/api`, `/ics`
and `/share` add open CORS and `Cross-Origin-Resource-Policy: cross-origin`. `script-src` keeps `'unsafe-inline'` only because
trunk injects an inline module loader with hashed file names; the app renders no user-supplied HTML and
`connect-src` is `'self'`. Replacing it with a per-build hash is a possible hardening step.
