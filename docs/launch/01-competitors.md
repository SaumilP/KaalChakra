# Competitor matrix

Source column: public App Store pages read 2026-12-16 (stored copies dated Nov 2026). Play Store pages were not
reachable from the build environment, so Android-only facts are marked unverified. Re-check before quoting anywhere public.

## Matrix

| App | Seller (per store page) | Price model | Languages listed | Notable features listed | Privacy label | Source |
|---|---|---|---|---|---|---|
| Shubh Panchang: Hindu Calendar | AppStoneLab Technologies LLP | Free + subscription (listed $2.99 monthly, $19.99 yearly) | English, Hindi, Gujarati, Marathi | Tithi, nakshatra, choghadiya, rahu kaal, festival and ekadashi notifications, kundali, rashifal, temple darshan, offline computation, dark theme | Tracking: diagnostics; ads and usage data not linked | [App Store](https://apps.apple.com/us/app/-/id1253005792) |
| Gujarati Calendar (iOS id926002247) | Vaibhav Kavathekar | Free + yearly calendar purchases ($0.99 each), contains ads | English UI, Gujarati shown per description | 91 Indian and 235 world cities, festivals, Rahu Kaal, choghadiya, horai, daily panchang, skins | Data Not Collected | [App Store](https://apps.apple.com/us/app/id926002247) |
| Hindu Calendar (iOS id412690898) | ABCOM Information Systems | Free + yearly calendar purchases | English, Gujarati, Hindi, Marathi, Telugu | Thithis, fasting days, choghadiya, rahu kaal, karan, nakshatra, location-based times, Apple Watch | Other data, third-party advertising | [App Store](https://apps.apple.com/us/app/-/id412690898) |
| Hindu Calendar by Alok Mandavgane (Android, `com.alokmandavgane.hinducalendar`) | Alok Mandavgane | unverified | unverified | unverified | unverified | [AppGoblin](https://appgoblin.info/apps/com.alokmandavgane.hinducalendar) (index only) |
| Tithya | unverified | unverified | unverified | unverified | unverified | no authoritative page found |
| mymuhurat | unverified | unverified | unverified | unverified | unverified | no authoritative page found |
| Supastro list | unverified | n/a | n/a | n/a | n/a | the owner's list, not accessible to the build environment |

The Play Store has many near-identical "Gujarati Calendar 20xx" listings (the App Store shows the same pattern: separate
apps per year and per sect). Page counts are not claimed here; the point is that the category is crowded with year-stamped
apps, ads and paywalls, and that clarity and trust are the opening.

## What the listed competitors do that we do not (yet)

| Gap | Backlog item | Owning workstream |
|---|---|---|
| Choghadiya, rahu kaal, muhurat windows already shipped; hora table and Yama Gandam missing | Add horai and gulika/yamaganda to calendar-data and UI | C / A |
| Notifications for festival and ekadashi | Local reminders | L (core), K/M (platform) |
| Home-screen widget | Widgets | K, M |
| Many cities (91 India + 235 world claimed by one competitor) | We have 60; expand with demand from review programme | D / C |
| Leaders' birth and death anniversaries | Optional "jayanti" data set, sourced and cited | D |
| Kundali, matching, rashifal | Out of scope for v1 (non-commercial, accuracy first); revisit only on user demand | none |
| Temple darshan content | Out of scope | none |
| Apple Watch / Wear | Later, after iOS and Android shells | M, K |
| Alternate regional calendars (Marathi, Tamil, Telugu offered by competitors) | Regional calendars | F |
| Languages beyond Gujarati/English/Hindi | Additional languages | E |

## Where KaalChakra can be clearly different (claims we can back)
- Free, open source (AGPL), no ads, no tracking, offline after first load: verifiable in the repository.
- Computed from a Swiss Ephemeris port with test fixtures against a reference; discrepancies are published in `docs/REVIEW.md`.
- Public static API and `.ics` feeds usable in WhatsApp, Google Calendar and widgets (docs/API.md).
- One calendar for every year, not a purchase per year.

Do not claim "most accurate" publicly until the review programme (05) has produced results to cite.
