# API changelog and schema policy

## Policy
- The URL prefix (`/api/v1`) and the `schema` integer in every document are the contract version.
- **Additive changes** (new optional fields, new endpoints, new files) do not bump `schema`. Clients must ignore unknown fields.
- **Breaking changes** (removing or renaming a field, changing units or meaning) bump `schema` and ship under a new prefix
  (`/api/v2`) while `/api/v1` keeps being generated for at least six months.
- JSON Schemas live in `api-spec/schema/` and are published at `/api/v1/schema/kalachakra-v1.schema.json`; the OpenAPI
  description is published at `/api/v1/openapi.yaml`. CI validates generator output against them (`cargo test -p gen`).

## 1.5.0
- Added `content/pushtimarg.json` (schema `ContentPages`): pages copied from pushtimarg.net with source links; day notes gain an optional `content` list of page ids. Festival entries gain the tag `vaishnav` (Vaishnav / Pushtimarg observances) and five new festivals (Gopashtami, Snan Yatra, Pavitra Dwadashi, Vaman Dwadashi, Gusainji Prakatyotsav). Additive.
- Added `profiles/pushtimarg-nathdwara-days.json` (schema `TippaniDays`): day-by-day Tippani notes with `recurrence` and the source link and hash. The profile now carries `haveli` dates from the Nathdwara Tippani for VS 2083. Additive, no `schema` bump.

## 1.4.0
- Added `profiles/pushtimarg-nathdwara.json` (schema `Profile`): a named tradition profile with dated entries, each carrying its sources. Status `needs_review`; additive, no `schema` bump.

## 1.3.0
- Added optional `names` (language code to name, for `hi mr ta te kn ml bn`) to `festivals.json` entries and `next-festivals.json` entries. Machine drafts awaiting native review; absent or incomplete means use `name_en`.

## 1.2.0
- Added `/ics/{city}/{tradition}-alarm.ics` (same events with a 07:00 `VALARM`).

## 1.1.0 (API v1, schema 1)
- Added `{city}/today.json`, `{city}/next-festivals.json`, `{city}/{year}/{MM}.json` and `{city}/{year}.min.json` (columnar).
- Added share cards `/share/{city}/{date}[.en].{png,svg}` for a limited set of cities and dates.
- Added OpenAPI 3.1 and JSON Schema files; `meta.json` gained `api`, `openapi` and `schema_file`.
- `/share` gets open CORS like `/api` and `/ics`.
- Schema now describes the optional `polar` and `eclipses` day fields (added by the engine workstream, additive).
- The columnar `*.min.json` omits `polar` and `eclipses`; use the year or month files for those.
- New file `/api/v1/{city}/regional/{year}.json` (`RegionalYear`): Ugadi, Gudi Padwa and other lunisolar new years, Tamil, Malayalam and Bengali month starts, era years and Samvatsara ids. Metadata only; day records are not duplicated.
- No existing field changed.

## 1.0.0
- `meta.json`, `cities.json`, `festivals.json`, `{city}/{year}.json` and `.ics` feeds.
