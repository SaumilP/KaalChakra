# Changelog

Notable changes per release. Dates in the calendar data are described in `docs/REVIEW.md`; this file covers the app.

## Unreleased
- Better sharing: the phone's share sheet now attaches the day's picture card with the message as its caption, there is a
  "Save picture" button and an "Invite friends" share (brand picture, a short invitation and the site link), and every message
  ends with an invitation in the sender's language. Shared links carry the language (`/?lang=mr`), so a Marathi share opens in
  Marathi; link-preview pages exist in all nine languages, with picture cards in Gujarati, English, Hindi and Marathi.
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
