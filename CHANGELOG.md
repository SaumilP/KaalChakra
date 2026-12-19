# Changelog

Notable changes per release. Dates in the calendar data are described in `docs/REVIEW.md`; this file covers the app.

## Unreleased
- Small phones: choghadiya time rows wrap instead of running into the colour dot and name, and the Explore tiles stack the icon
  above the text so long names (Choghadiya, Nakshatra) stay inside their card.
- Vaishnav community: a new **Vaishnav** filter on the month and festival views (all nine languages) for Vaishnav and Pushtimarg
  observances and every Ekadashi, plus five festivals the standard list lacked (Gopashtami, Snan Yatra, Pavitra Dwadashi, Vaman
  Dwadashi, Shri Gusainji Prakatyotsav). Festival pages and the Tippani notes now show text and a picture copied from
  pushtimarg.net (35 pages, English only) with the source link and a notice; that site states no licence, so the copies are
  third-party content and are removed on request. See `docs/tippani.md`.
- Pushtimarg - Nathdwara profile (still **needs review**): 26 Ekadashis and 21 utsavs now carry the haveli's own date from the
  Nathdwara Tippani for VS 2083 (Mar 2026 to Apr 2027), shown beside ISKCON's and our computed date, with the places they
  disagree. New day-by-day notes (`profiles/pushtimarg-nathdwara-days.json`: Hindi as published, Gujarati and English drafts,
  how often each kind of day comes round) appear under the profile card. A monthly job re-checks the source and opens a review
  issue when it changes; it never edits or publishes data. See `docs/tippani.md`.
- Trust: a "Why this date or time?" link on Today (city and time zone, local date, method, tradition, and a link to how each
  observance is decided); days with no sunrise or sunset (midnight sun, polar night) show "Not available" instead of nominal
  times; browser tests for rapid city switches on Today, Week and Choghadiya and for London daylight-saving days.
- New, off by default and marked **needs review**: a "Pushtimarg - Nathdwara Tippani" tradition profile in Settings
  (`kc_profile`). It lists dates as facts with source links, never presents a comparison date as the haveli's, and shows no
  parana window until one is validated. `docs/REVIEW.md` lists what a haveli reviewer must confirm.
- Better sharing: the phone's share sheet now attaches the day's picture card with the message as its caption, there is a
  "Save picture" button and an "Invite friends" share (brand picture, a short invitation and the site link), and every message
  ends with an invitation in the sender's language. Shared links carry the language (`/?lang=mr`), so a Marathi share opens in
  Marathi; link-preview pages exist in all nine languages, with picture cards in Gujarati, English, Hindi and Marathi.
- Reminders card in Settings: builds a calendar file with day-before alerts, no account needed.
- Flatpak packaging for Flathub (`packaging/flatpak`): manifest on the GNOME runtime, AppStream metainfo, desktop file, icons, CI build.
  Releases now attach the desktop payload tarball. Inside a Flatpak sandbox the app skips the tray (its library is not bundled).

## 0.2.0 (desktop installers for Linux, macOS and Windows; unsigned)

### Today and look
- New Today page: animated welcome band (time-of-day backdrop, festival symbols only on their own days), bento cards,
  right-now strip, sunrise/sunset/moon card, choghadiya cards.
- New Udaya sunrise logo, README showcase and refreshed screenshots.
- Premium polish: depth, gradients and entrance motion; footer and every static page follow the saved theme.

### Calendar and festivals
- Festival detail and celebration pages with tradition colours and nine languages; one row per day in the festival list.
- Explore hub: Choghadiya, Moon, Nakshatra, Search, Settings and Learn guides (Gujarati included).
- Sunrise method setting (upper edge or disc centre) and Janma rashi.
- A5 print sheet for the month calendar; social share previews and Share buttons.
- Large-text Today and hardened city timing.

### Fixes
- Mobile freezes (network-first service worker, fetch timeout, boot rescue), crash bar after unmount, share popup,
  scroll panic, city switching and layout issues, caches busted so phones pick up the new logo.

## 0.1.1
- First published pre-release: site tarball and unsigned desktop installers (Linux, macOS, Windows) with `SHA256SUMS`.
