# Dates for Saumil and family to verify

All dates are computed (Lahiri ayanamsa, Amanta months, sunrise tithi), not copied from an almanac. Please
compare a few months against a printed Gujarati panchang and report differences as GitHub issues.

Known judgement calls that may differ from your family's almanac:

- **Holika Dahan / Dhuleti**: the Bhadra restriction is not modelled. 2026 shows Mar 2 and 3; some almanacs
  give Mar 3 and 4.
- **Bhai Bij 2026**: computed Nov 10; some almanacs give Nov 11.
- **Dev Uthi Ekadashi**: uses the sunrise tithi (Smarta). The Vaishnava day can differ by one day.
- **Jain observances**: dates depend on sect (Shvetambar / Digambar, Tapagachh). Treat as a first cut.
- **Night choghadiya order**: only the Sunday night sequence is covered by a test. Please check other nights.
- **Vikram Samvat** changes on Kartik Sud 1 (Gujarati new year). Check the date it flips each year.
- **Kshaya / vriddhi tithis**: when a tithi is skipped or repeated the day is named by the sunrise tithi.
- **Overseas cities**: sunrise-based tithis use the city's own sunrise and local time zone. Daylight saving uses the
  offset at local noon, so limb end times on the two switch days can be off by an hour. Please spot-check one
  overseas city (for example London or New York) against a diaspora temple calendar.
- **Reminder and widget wording** (`tomorrow`, `days_later`, `rahu_alert` strings and the notification body format, see `docs/reminders.md`): please have a native Gujarati reader check them.
