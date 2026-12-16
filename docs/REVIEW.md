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

## Festival catalogue (workstream D) — please verify

Gujarati descriptions (`desc_gu`) are drafted by Claude and flagged `needs_review = true` in the TOML; please correct the
wording and remove the flag once approved. Dates below are computed by tithi rules and have **not** been cross-checked
against two printed almanacs for 2024-2030 (only the dates pinned in `crates/gen/tests/festival_dates.rs`).

- **Fixed bug**: Krishna-paksha Ekadashis were one Amanta month too late (Papmochani, Varuthini, Apara... sat in the
  next month). They are named by the Purnimanta month, so they are now one month earlier; 2025 dates are pinned in tests.
- **Dhuleti 2023**: computed Mar 7 (Holika Dahan Mar 6) because Bhadra is not modelled; almanacs give Holika Dahan Mar 7
  and Dhuleti Mar 8. Waits for the Bhadra feature in workstream C.
- **Kali Chaudas**: sunrise tithi gives the day of Diwali in some years; many Gujarati almanacs name the previous night.
- **Vagh Baras**: computed with Dwadashi at pradosh (2025: Oct 17).
- **Jalaram Jayanti (Kartik Sud 7)** 2025: Oct 28 or 29 depending on the almanac.
- **Swaminarayan Jayanti** is Chaitra Sud 9 at midday, usually the Ram Navami day; some years differ. Vallabhacharya
  Jayanti is Chaitra Vad 11 in the Gujarati (Amanta) reckoning (Vaishakh Vad 11 elsewhere).
- **Tarnetar Mela (Bhadarva Sud 4-6), Ramdev Pir Beej, Hartalika Teej, Radhashtami, Gauri Vrat (Ashadh Sud 11, 5 days),
  Narasimha Jayanti, Sita Navami, Ganga Saptami, Ratha Saptami, Kalabhairav Jayanti** are tithi rules from general
  knowledge; please confirm the tithi and month.
- **Ambaji Bhadarvi Poonam Mela** is a multi-day fair around Bhadarva Purnima; only the Purnima day is marked. **Dwarka
  fairs (Phooldol, Janmashtami)** are not added separately: please tell us which Dwarka dates you want.
- **Jain additions** (Shwetambar/Digambar sect tags added): Kshamavani (Digambar, day after Dashlakshan ends),
  Rishabhdev Janma (Phalguna Vad 8), Parshvanath Janma (Posh Vad 10), Meru Teras (Posh Vad 13), Shatrunjay Chha Gau
  Yatra (Phalguna Sud 13). The sect split of Paryushan and Samvatsari is Tapagachha only; other gachhas can differ by a day.
- **Holidays**: only fixed-date holidays are modelled. Good Friday, Eid, Muharram and similar moving holidays are not
  (they follow other calendars). The Gujarat state and bank holiday list for 2024-2030 was not checked against the
  official notifications: please check the annual list once and report differences. Bank annual closing (1 April) is
  tagged `holiday` but is a working day in some places.

## API v2 and share cards (workstream G)
- **Share card wording and look**: please look at a few `/share/ahmedabad/{date}.png` cards (Gujarati and `.en.png`). Check the
  labels (સૂર્યોદય, સૂર્યાસ્ત, વિક્રમ સંવત), the long festival names that are cut with "…", and whether you want other cities in
  the default set (ahmedabad, vadodara, surat, rajkot, next 90 days).
- **Font coverage**: cards use a Gujarati plus Latin subset of Anek Gujarati Bold. A rare conjunct or a character outside it
  would show as a blank box; tell us if you see one.
- **WhatsApp preview**: not yet tested on a phone; a direct PNG link should preview inline.
- **Daily refresh**: `today.json`, `next-festivals.json` and the share-card window move forward only on a deployment, so a daily
  scheduled deploy has to be set up (workstream H or the owner).
