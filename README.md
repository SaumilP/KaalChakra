<div align="center">

<img src="docs/assets/mark.svg" alt="KaalChakra logo" width="96" height="96">

# KaalChakra · કાળચક્ર

**The Gujarati Panchang, computed from the sky, free for everyone.**

Daily tithi, nakshatra, yoga, karana, sunrise, choghadiya, vrat and festivals for Hindu, Gujarati and Jain traditions,
in nine Indian languages. Open source, no ads, no tracking.

[**Open the web app**](https://kaal-chakra-kappa.vercel.app) ·
[Desktop downloads](https://github.com/SaumilP/KaalChakra/releases) ·
[Static API](docs/API.md) ·
[Architecture](#architecture)

![Licence AGPL-3.0-or-later](https://img.shields.io/badge/licence-AGPL--3.0--or--later-blue)
![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-orange)
![No ads, no tracking](https://img.shields.io/badge/ads%20%26%20tracking-none-brightgreen)

</div>

<p align="center">
  <img src="docs/assets/screens/today-gu-light.jpg" alt="Today view in Gujarati, light theme" width="49%">
  <img src="docs/assets/screens/today-en-dark.jpg" alt="Today view in English, dark theme" width="49%">
</p>

## Why KaalChakra

Most calendar apps copy a printed almanac. KaalChakra **calculates** every date from the positions of the Sun and Moon
using the Swiss Ephemeris, then applies written festival rules on top. When two traditions disagree, the rule is
visible in a plain TOML file you can read, challenge and fix. For a Panchang, a wrong tithi is worse than a missing
feature, so accuracy comes first, and every build is checked against an independent ephemeris.

- **Gujarati first.** Gujarati is the default language and Gujarati digits are used in Gujarati mode. English and seven more languages are one tap away.
- **Computed, not copied.** Sidereal Sun and Moon longitudes drive tithi, nakshatra, yoga and karana. Sunrise and sunset are computed for each city.
- **Private by design.** No accounts, no analytics, no cookies. Only your language, city and (if you pick them) theme and motion settings are stored on your device.
- **Works anywhere.** A web app that installs like an app, a desktop app that works offline, and a public static API that other apps, bots and widgets can use.
- **Free forever.** Non-commercial and open source under AGPL-3.0-or-later.

## Features

### Daily Panchang
- Tithi, nakshatra, yoga and karana with exact end times, paksha (Sud/Vad) and the Amanta lunar month
- Vikram Samvat and Shaka year, sunrise, sunset, moonrise and moonset
- **Choghadiya** dial for day and night, plus Rahu Kaal and other muhurat windows
- **Moon** page with phase and lunar details, and a **Nakshatra** page
- Solar and lunar **eclipses** with local visibility and sutak start times
- Polar-day handling: cities with no sunrise or sunset on a day show "Not available" instead of made-up times
- A **Why this date or time?** link on Today shows the city and time zone, the method and the tradition behind what you see
- Sunrise method setting (upper edge or disc centre) and **Janma rashi**

### Festivals and vrat
- Hindu, Gujarati, Jain, vrat and public-holiday tags with filters, so you only see what you observe
- Ekadashi with Smarta and Vaishnava dates where they differ
- Rule-based engine: each festival is a small declarative rule in `data/festivals/*.toml`, not a hand-typed date
- Festival detail and celebration pages, with a colour for each tradition and nine languages
- Search across festivals, and **Learn** guides (including choghadiya) that explain the terms in plain language
- Optional **Pushtimarg - Nathdwara** profile in Settings, off by default and marked **needs review**. It lists dates with
  source links and does not claim to be the haveli's own Tippani; no haveli date or parana window has been validated yet
  (see [REVIEW.md](docs/REVIEW.md))

### Calendar views
- Today, week, month, year and per-day detail pages
- Welcome band on Today with a time-of-day sky that follows dawn, day, dusk and night in your city; festival symbols such as diyas or kites appear only on their own days
- Light and dark themes (the footer and every static page follow your choice), optional motion, and a large-text Today, designed to be readable on a phone in sunlight
- A5 print sheet for the month calendar

### Languages and regions
- Gujarati, English, Hindi, Marathi, Tamil, Telugu, Kannada, Malayalam and Bengali
- Regional calendar modes (including Tamil, Malayalam and Bengali month systems and new-year dates), see [regional-calendars.md](docs/regional-calendars.md)
- 60 bundled cities across Gujarat, India and the Gujarati diaspora, each in its own time zone with daylight saving handled
- Years 2016 to 2036 pre-computed

### For developers and communities
- **Static API v1/v2** on any CDN: per-city year, month, today and next-festivals JSON, with an OpenAPI spec and JSON Schemas
- **`.ics` feeds** for Google, Apple and Outlook calendars, per tradition, with optional reminder variants
- **Share cards**: 1200x630 images of any day for WhatsApp and social posts, in Gujarati, English, Hindi and Marathi
  (other languages show the English card). The phone share sheet attaches the picture with your message, and there is
  a Save picture button and an Invite friends share. Shared links keep the sender's language (`/?lang=mr`) in all nine languages
- **Reminders**: a Settings card that builds a calendar file with day-before alerts, with no account, plus a reminders core shared by web, desktop and (soon) mobile shells

## A look around

<p align="center">
  <img src="docs/assets/screens/month-gu.jpg" alt="Month view in Gujarati" width="49%">
  <img src="docs/assets/screens/year-en-dark.jpg" alt="Year view, dark theme" width="49%">
</p>
<p align="center">
  <img src="docs/assets/screens/choghadiya.jpg" alt="Choghadiya dial" width="32%">
  <img src="docs/assets/screens/moon.jpg" alt="Moon page" width="32%">
  <img src="docs/assets/screens/nakshatra.jpg" alt="Nakshatra page" width="32%">
</p>
<p align="center">
  <img src="docs/assets/screens/today-en-phone.jpg" alt="Today on a phone" width="24%">
  <img src="docs/assets/screens/festivals-gu-phone.jpg" alt="Festivals on a phone, Gujarati" width="24%">
  <img src="docs/assets/screens/learn.jpg" alt="Learn guides" width="48%">
</p>

## Get KaalChakra

| Platform | Status | How |
| --- | --- | --- |
| Web and installable PWA | Live | <https://kaal-chakra-kappa.vercel.app> |
| Linux, macOS, Windows | Pre-release (0.2.0, unsigned) | [GitHub Releases](https://github.com/SaumilP/KaalChakra/releases), a Tauri app with offline data, tray summary and notifications |
| Linux Flatpak | In progress | Packaging is in `packaging/flatpak`, built in CI; not on Flathub yet |
| Calendar feeds | Live | Subscribe to `/ics/{city}/{tradition}.ics` in any calendar app, see [API](docs/API.md) |
| Android and iOS | Planned | Native shells reuse the same core, see [PLAN](docs/PLAN.md) |
| Widgets and WhatsApp | Planned | Powered by the static API, see [WhatsApp plan](docs/integrations/whatsapp.md) |

## Architecture

KaalChakra is a Rust workspace. The astronomy engine, festival rules and generator run at **build time** and publish
plain static files, so the live site is fast, cheap and easy to mirror. The same Rust code compiles to WebAssembly for the UI.

### System context (C4 level 1)

```mermaid
C4Context
  title KaalChakra: system context
  Person(user, "Calendar user", "Checks Panchang, festivals and muhurat")
  Person(dev, "Integrator", "Builds bots, widgets and apps on the API")
  Person(rev, "Date reviewer", "Family and community who verify dates")
  System(kc, "KaalChakra", "Gujarati-first Panchang calendar, static API and apps")
  System_Ext(vercel, "Vercel", "Static hosting and CDN")
  System_Ext(gh, "GitHub", "Source, CI and release assets")
  System_Ext(cal, "Calendar apps", "Google, Apple, Outlook subscribe to .ics")
  System_Ext(msg, "WhatsApp and social", "Shares day cards and links")
  Rel(user, kc, "Uses", "Browser, desktop app")
  Rel(dev, kc, "Reads JSON", "HTTPS")
  Rel(rev, kc, "Reports wrong dates", "GitHub issues")
  Rel(kc, vercel, "Deployed to")
  Rel(kc, gh, "Built and released by")
  Rel(cal, kc, "Subscribes to feeds", "HTTPS")
  Rel(user, msg, "Shares cards via")
```

### Containers (C4 level 2)

```mermaid
C4Container
  title KaalChakra: containers
  Person(user, "Calendar user")
  Person(dev, "Integrator")
  System_Boundary(kc, "KaalChakra") {
    Container(web, "Web app (PWA)", "Rust, Leptos, WebAssembly", "Today, week, month, year, choghadiya, moon, search, learn")
    Container(desktop, "Desktop app", "Tauri v2", "Same UI, bundled offline data, tray, notifications")
    Container(pages, "Static pages", "Node build script", "SEO and Learn pages")
    ContainerDb(api, "Static API and feeds", "JSON, .ics, PNG on a CDN", "Pre-computed per city and year")
    Container(gen, "Generator", "Rust CLI, crates/gen", "Builds API, feeds and share cards")
    Container(engine, "Calculation engine", "Rust crates", "Ephemeris, Panchang limbs, festival rules")
    ContainerDb(rules, "Festival rules and cities", "TOML and Rust data", "Declarative rules, 60 cities")
  }
  System_Ext(swiss, "Swiss Ephemeris", "swisseph-rs backend")
  Rel(user, web, "Uses", "HTTPS")
  Rel(user, desktop, "Uses")
  Rel(web, api, "Fetches day data", "JSON")
  Rel(desktop, api, "Reads bundled copy")
  Rel(dev, api, "Reads", "HTTPS, CORS open")
  Rel(gen, engine, "Calls")
  Rel(engine, rules, "Reads")
  Rel(engine, swiss, "Computes positions")
  Rel(gen, api, "Writes")
  Rel(gen, pages, "Feeds data to")
```

### Components of the engine (C4 level 3)

```mermaid
C4Component
  title KaalChakra: calculation engine components
  Container_Boundary(engine, "Rust workspace") {
    Component(astro, "astro", "crate", "Time scales, Ephemeris trait, eclipses")
    Component(panchang, "panchang", "crate", "Tithi, nakshatra, yoga, karana, months, samvat, regional calendars")
    Component(fest, "festivals", "crate", "Rule engine over data/festivals/*.toml")
    Component(data, "calendar-data", "crate", "DayRecord schema, cities, muhurat windows")
    Component(i18n, "i18n", "crate", "Glossaries, numerals, UI strings in 9 languages")
    Component(rem, "reminders", "crate", "Preferences, due reminders, iCalendar alarms")
    Component(core, "app-core", "crate", "Preferences, data loading, tray summary, deep links")
    Component(gen, "gen", "crate", "Static API, .ics feeds, share cards")
  }
  System_Ext(swiss, "Swiss Ephemeris", "Primary backend")
  Rel(astro, swiss, "Wraps")
  Rel(panchang, astro, "Uses")
  Rel(fest, panchang, "Uses")
  Rel(fest, data, "Emits days")
  Rel(gen, fest, "Calls")
  Rel(gen, i18n, "Localises")
  Rel(gen, rem, "Builds feeds")
  Rel(core, data, "Reads")
  Rel(core, rem, "Schedules")
```

### From the sky to your screen

```mermaid
flowchart LR
  A[Sun and Moon<br/>sidereal longitudes] --> B[Tithi, nakshatra,<br/>yoga, karana]
  B --> C[Lunar month<br/>and samvat]
  C --> D[Festival rules<br/>TOML]
  D --> E[DayRecord per day]
  E --> F[Static JSON, .ics,<br/>share cards]
  F --> G[CDN]
  G --> H[Web, desktop,<br/>bots, widgets]
```

### Build and delivery

```mermaid
flowchart TB
  PR[Pull request] --> CI[CI gate: fmt, clippy, tests,<br/>oracle and festival-date checks]
  CI --> M[Merge to main]
  M --> DATA[Publish data workflow<br/>pre-computes 60 cities x 21 years]
  DATA --> REL[GitHub release asset]
  M --> V[Vercel build]
  REL --> V
  V --> SITE[Live site and API]
  M --> TAG[Version tag] --> DESK[Desktop bundles<br/>Linux, macOS, Windows]
```

Editable [C4-PlantUML sources](docs/architecture/) for the same diagrams are kept alongside, with notes on how to render them.
Deeper reading: [PLAN](docs/PLAN.md), [design](docs/design.md), [deploy](docs/deploy.md), [desktop](docs/desktop.md), [ADRs](docs/adr/).

## Accuracy you can check

- A 21-year **oracle** (2016 to 2036) compares our Sun, Moon, sunrise and sunset values with the reference C Swiss Ephemeris on every day.
- **Festival-date fixtures** cite public sources for known dates; unresolved questions are listed openly in [REVIEW.md](docs/REVIEW.md).
- Found a wrong date? Please [open an issue](https://github.com/SaumilP/KaalChakra/issues). It is the most valuable contribution you can make.

## Use the data

```sh
curl https://kaal-chakra-kappa.vercel.app/api/v1/ahmedabad/today.json
```

Full endpoint list, time conventions and the OpenAPI spec are in [docs/API.md](docs/API.md).

## Contribute

Rust 2021, MSRV 1.89. Run `scripts/check.sh` before every pull request. Setup, local web server and oracle
details are in [docs/development.md](docs/development.md); contributor rules are in [CLAUDE.md](CLAUDE.md).
Good first areas: festival rules and Gujarati wording (see [docs/i18n-review.md](docs/i18n-review.md)), new cities, translations.

## Licence and credits

AGPL-3.0-or-later (this lets us use the Swiss Ephemeris). Dates are computed astronomically; no almanac text, layout or
branding from other products is copied. KaalChakra is an independent, non-commercial project.
