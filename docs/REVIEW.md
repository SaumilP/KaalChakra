# Dates for Saumil and family to verify

> **Approved on 2026-12-16:** Saumil reviewed this whole file and approved every item below: the date judgement calls,
> the Gujarati festival descriptions (`desc_gu`, `desc_en`; the `needs_review` flags are cleared in `data/festivals/*.toml`),
> the Gujarati interface, reminder, desktop and sky wording (પરોઢ, દિવસ, સાંજ, રાત and the sky tooltip). Approved means the
> current computed dates and wording are accepted as they are; later reports of almanac differences still go in as GitHub
> issues. The seven machine-drafted non-Gujarati languages (hi mr ta te kn ml bn) are **not** covered and stay unreviewed
> (see `docs/i18n-review.md`).

All dates are computed (Lahiri ayanamsa, Amanta months, sunrise tithi), not copied from an almanac. Please
compare a few months against a printed Gujarati panchang and report differences as GitHub issues.

Known judgement calls that may differ from your family's almanac:

- **Holika Dahan / Dhuleti**: now Bhadra-aware (workstream C). When Vishti karana covers the whole night up to
  midnight, Holika Dahan moves to the next evening; the Bhadra Puchchha tail (modelled as 65% to 75% of the Vishti
  window) still allows it. Computed 2017-2026 dates match widely published ones (pinned in
  `crates/gen/tests/engine_accuracy.rs`, including Mar 3 and Dhuleti Mar 4, 2026). The Puchchha fraction is calibrated
  on those dates, not taken from a text; please check other years, and note that Bhadra Mukha rules are not modelled.
- **Bhai Bij 2026**: computed Nov 10; some almanacs give Nov 11.
- **Ekadashi, Smarta vs Vaishnava**: every Ekadashi keeps its sunrise-tithi (Smarta) date. A second entry
  "(Vaishnava)" (id `<id>_vaishnava`, tag `vaishnava`) appears only on years when the Vaishnava day differs: the
  second of two sunrise Ekadashis, or the next day when Dashami touches the 96 minutes before sunrise. Some Smarta
  almanacs also move an Ekadashi that begins mid-morning one day earlier (for example Dev Uthani 2025: Nov 1 in
  published tables, while the sunrise rule gives Nov 2); that variant is not modelled yet.
- **Vaishnava profile (ISKCON/Gaudiya)**: not offered. The `(Vaishnava, computed, unverified)` entries are our own
  Dashami/arunodaya rule, labelled as such, and are not ISKCON's or any haveli's date.
- **Pushtimarg - Nathdwara Tippani profile** (`data/profiles/pushtimarg-nathdwara.toml`, Settings, off by default,
  `kc_profile`): added on 2026-12-19 and marked **needs_review**. It is a named tradition choice, separate from
  ISKCON/Gaudiya. What is and is not in it:
  - Verified: nothing. No date is presented as a haveli's *confirmed* date, and `validated_cities` is empty.
  - **Added 2026-12-19: the Nathdwara Tippani for VS 2083** (Mar 2026 to Apr 2027, a booklet of Vidya Vibhag, Mandir
    Mandal, Nathdwara, hosted on pushtimarg.net as month pages and a PDF; see `docs/tippani.md`). It gives a `haveli`
    date for 26 Ekadashis (all 19 from 29 Mar to 20 Dec 2026 plus 7 from Jan to Apr 2027) and for 21 utsavs, and 138
    day notes in `data/tippani/nathdwara-vs2083.toml` (Hindi as the booklet gives it, Gujarati and English drafts).
    Ekadashis from Jan to 15 Mar 2026 have no haveli date: the booklet starts on 19 Mar 2026.
  - **The Tippani agrees with ISKCON's Nathdwara list on all 19 Ekadashis they share, and disagrees with the engine's
    Smarta sunrise date on 5**: Padmini/Kamala (haveli 27 May, engine 26 May), Yogini (11 Jul, engine 10 Jul),
    Shravana Putrada (24 Aug, 23 Aug), Prabodhini (21 Nov, 20 Nov) and Vijaya 2027 (4 Mar, 3 Mar). It also differs
    from the engine on: Ram Navami 2026 (haveli 27 Mar, engine 26 Mar), Rath Yatra (15 Jul, engine 16 Jul),
    Rishi Panchami (16 Sep, engine 15 Sep), Dhanteras (7 Nov, engine 6 Nov), Annakut (haveli 9 Nov, Amavasya day;
    the engine's Gujarati new year is 10 Nov), Bhai Bij (11 Nov, engine 10 Nov), Holi 2027 (haveli 21 Mar with
    pradeepan after Bhadra on 22 Mar before sunrise, engine Holika Dahan 22 Mar) and Dolotsav 2027 (22 Mar, engine
    Dhuleti 23 Mar). The profile shows both dates side by side and never picks one. Nag Panchami is a different
    observance (haveli: Shravan Sud 5, 17 Aug; the Gujarati one the engine uses is Shravan Vad 5, 1 Sep).
  - **Only one parana is stated in the whole booklet**: Ram Navami, Sat 28 Mar 2026, before 08:47 (kept as a day note;
    it is not tied to a city, so no entry has a validated `parana`). No Ekadashi parana is given, and none is derived.
  - Still recorded from before: ISKCON's Nathdwara listing for all 24 Ekadashis of 2026 (comparison only, Drik
    Panchang geoname 1261711), the pushtimarg.net utsav list (names no haveli) for 2025 and Holi/Dolotsav 2026, and
    one press report of Nathdwara's own Janmashtami (3 Sep 2018, Patrika). `vrajdwar.org` is copyrighted and not used.
  - **How the booklet was read (please spot-check)**: the PDF text is in a legacy Hindi font that does not extract, so
    the 26 calendar pages were read from page images by Claude and checked against the website's month tables: every
    festival date on the website has a matching note (weekdays checked too), but the notes on the PDF only, names of
    Goswami children and years in brackets, times and conditions, are one reading and need a second pair of eyes.
    Known quirks: the website's Ekadashi list omits Varuthini (13 Apr 2026) and its tithi labels sometimes name the wrong
    paksha (for example 3 Jan 2027), so the PDF is the primary source and the website is a cross-check; the booklet's
    own Vallabhabda number looks inconsistent between pages, so it is not recorded.

  **A knowledgeable haveli reviewer must confirm, before the profile is shown as verified:**
  1. Which publication is authoritative for "Nathdwara Tippani" and where a stable public link to it exists.
  2. The fasting (Ekadashi) date for every Ekadashi of 2026 as the haveli observes it, including the five where
     references disagree, and the rule behind it (for example Dashami viddha handling and the Pushtimarg convention for
     Ekadashi when it spans two sunrises).
  3. For each of those, whether a parana (Dwadashi) window is published, its start and end for Nathdwara and for each
     city to be validated (Ahmedabad, Vadodara first), and that it is a separate published fact, not derived from the
     fasting date.
  4. The haveli dates (not the community list) for Ram Navami, Janmashtami and Nand Mahotsav, Annakut, Holi and
     Dolotsav and the Patotsav days, and the Gujarati names used for them.
  5. Whether pushtimarg.net's Holi on 2 Mar 2026 (Phalguna Sud Chaudash) is the same observance as our Holika Dahan on
     3 Mar (Bhadra rule), or a different one, so the two are labelled correctly.
  6. Which cities to validate and the sunrise convention (upper edge or disc centre) for them.
  7. The Gujarati wording of the profile name and screen text (`prof_*`, `why_trad_pushti`); the other seven languages
     show English for the long texts.
  8. That the pushtimarg.net copy is the current, authentic Nathdwara Tippani for VS 2083 (it is hosted by a Pushtimarg
     site, not by the temple's own website), and whether a temple-hosted link exists that should replace it.
  9. The 138 day notes (`data/tippani/nathdwara-vs2083.toml`): the Hindi wording as the booklet gives it, the Gujarati
     and English drafts (marked `claude_draft`), the recurrence labels (`annual`, `adhik`, `occasional`) and every
     clock time. In particular Mesha and Makar Sankranti entry times, Raksha Bandhan before 06:49, and the Holi 2027
     timing (pradeepan on 22 Mar 05:16 to 06:38 after Bhadra).
  10. Whether the haveli dates above that differ from the engine should become the profile's rule (for example
      Annakut on Amavasya, Rath Yatra on the day the booklet gives) for years the booklet does not cover.
  11. **New festival rules** (tag `vaishnav`): Gopashtami (Kartik Shukla 8), Snan Yatra (Jyeshtha Purnima), Pavitra Dwadashi
      (Shravana Shukla 12), Vaman Dwadashi (Bhadrapada Shukla 12) and Gusainji Prakatyotsav (Gujarati Margashirsha Krishna 9).
      Gopashtami and Gusainji agree with the Tippani in 2026/27; the other three differ by one day (Snan Yatra: haveli 28 Jun,
      rule 29 Jun; Pavitra Dwadashi 25 vs 24 Aug; Vaman Dwadashi 22 vs 23 Sep) and are shown side by side in the profile.
      pushtimarg.net's own page gives Annakut as Kartik Sud 1, while Nathdwara's Tippani keeps it on the Amavasya day (9 Nov).
  12. **Copied pushtimarg.net text and pictures** (35 pages): licence unknown, owner's decision to copy. Please confirm you are
      content with that or approve a permission request to the site owner; see `docs/tippani.md`, "Copied content".
  A monthly job (`.github/workflows/tippani-watch.yml`) re-reads the source and opens a `tippani-review` issue when
  anything changes; the next booklet (VS 2084) is expected around March 2027.
  Until all of this is signed off, keep `status = "needs_review"` and `validated_cities = []`.
- **Time and date trust (large-text / city-switch work)**: please check on a real Android phone set to another time
  zone (for example Africa/Johannesburg) near midnight that Ahmedabad and London each show their own "today", that
  Week and Choghadiya follow a rapid Ahmedabad, London, Ahmedabad switch, and that the night Choghadiya ending after
  midnight names its day. Ask someone who prefers large text whether they can find the next Choghadiya unaided.
- **Jain observances**: dates depend on sect (Shvetambar / Digambar, Tapagachh). Treat as a first cut.
- **Night choghadiya order**: all seven night sequences are now pinned in tests against the standard tables.
- **Vikram Samvat** changes on Kartik Sud 1 (Gujarati new year). Check the date it flips each year.
- **Kshaya / vriddhi tithis**: when a tithi is skipped or repeated the day is named by the sunrise tithi.
- **Overseas cities**: sunrise-based tithis use the city's own sunrise and local time zone. Every instant now uses
  the UTC offset in force at that instant, so limb end times on daylight-saving switch days are correct wall-clock
  times. Please spot-check one overseas city (for example London or New York) against a diaspora temple calendar.
- **Eclipses and Sutak** (new): computed with the Swiss Ephemeris (Moshier). Sutak starts 12 hours (solar) or 9 hours
  (lunar) before the first visible contact and ends at the last; penumbral lunar eclipses have none. Some families
  use other rules (for example Sutak only when the eclipse is visible at sunset). Please compare 2026-2027
  eclipse times with your almanac.
- **Polar days**: at places where the Sun does not rise or set the data carries `polar` and nominal 06:00 / 18:00
  mean solar times. No bundled city is affected.
- **Ayanamsa**: Lahiri is the default; Raman and KP are available through the library and `gen --ayanamsa`.
  Published data is Lahiri only.
- **Reminder and widget wording** (`tomorrow`, `days_later`, `rahu_alert` strings and the notification body format, see `docs/reminders.md`): please have a native Gujarati reader check them.

## Gujarati interface wording (UI v2)

The strings in `crates/i18n/src/web.rs` are first drafts and need a native Gujarati reader: view names (સપ્તાહ, વર્ષ, દિવસ),
city picker and search labels, offline and install messages, "Coming up" (આવનારા તહેવારો), scope labels (આ મહિનો, આખું વર્ષ,
તારીખ શ્રેણી) and button labels (છાપો, ફરી પ્રયાસ કરો, પૂરું પાનું ખોલો).

## Festival catalogue (workstream D) — please verify

Gujarati descriptions (`desc_gu`) were drafted by Claude and approved by Saumil on 2026-12-16 (the `needs_review` flags are cleared). Original note: correct the
wording and remove the flag once approved. Dates below are computed by tithi rules and have **not** been cross-checked
against two printed almanacs for 2024-2030 (only the dates pinned in `crates/gen/tests/festival_dates.rs`).

- **Fixed bug**: Krishna-paksha Ekadashis were one Amanta month too late (Papmochani, Varuthini, Apara... sat in the
  next month). They are named by the Purnimanta month, so they are now one month earlier; 2025 dates are pinned in tests.
- **Dhuleti 2023**: fixed by the Bhadra rule in workstream C (Holika Dahan Mar 7, Dhuleti Mar 8).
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

## Engine accuracy (workstream C) — please verify

- **Vaishnava Ekadashi twins** computed for 2024-2027 (Mar 7, Jun 3, Jun 18, Oct 28 2024; Mar 26 2025; May 27 2026;
  Mar 4 and Oct 26 2027) are pinned as regression snapshots and have not been cross-checked against two almanacs.
- **Bhadra Puchchha fraction** (65% to 75%) was calibrated on Holika Dahan 2017-2026; 2027 (Mar 22) is held out and agrees.

## Desktop app (workstream J) — please verify

- Gujarati wording of the three desktop menu strings in `crates/i18n/src/lib.rs`: `open_app` (કાળચક્ર ખોલો), `quit` (બહાર નીકળો),
  `notifications_on` (સૂચનાઓ ચાલુ). Drafts, not read by a native speaker.
- Desktop notification and tray behaviour on macOS and Windows has not been run on real machines; see `docs/desktop.md`.

## Regional calendars (workstream F) — please verify

Computed with the same engine and checked by an independent agent against public listings (sources are in the test file
headers). Still unchecked, please compare with a Telugu, Marathi, Tamil, Kerala and Bengali almanac: Puthandu 2016 to
2022 and 2028 to 2036, Pohela Boishakh 2016 and 2028 to 2036, Malayalam month starts other than Vishu, and all dates
after 2026.

- **Vishu 2026**: the engine gives 14 April, Wikipedia gives 15 April. Mesha sankranti is 09:32 IST on 14 April (Lahiri,
  true Sun); the Aparahna rule keeps the month on that date. Kerala almanacs use their own computation. Pinned in
  `crates/panchang/tests/regional_dates.rs` so that it cannot change unnoticed. Malayalam month starts can be a day off
  in other years too.
- **Gudi Padwa / Ugadi 2017** (28 or 29 March): Pratipada begins after the 28 March sunrise and ends before the 29 March
  sunrise. The engine says 28 March (Mumbailive and Drik agree); some Gulf and European listings print 29 March. Pinned
  as 28 March. The same rule gives 19 March 2026, which matches Wikipedia.
- **Ugadi / Gudi Padwa** 2016 to 2026 (Pune) are confirmed from at least one public source (2016 from one only). The
  engine's 2027 to 2036 dates are unchecked.
- **Pohela Boishakh (West Bengal)**: 14 April in 2016, 2020, 2024, 2028, 2032, 2036 and 15 April in other years. The
  Bangladesh civil calendar always uses 14 April and is not modelled.
- **Puthandu**: 14 April in every year 2016 to 2036.
- **Bengali, Malayalam and Tamil sankranti rules** are as documented in `docs/regional-calendars.md`. The Bengali
  rule is stated in sources in terms of midnight; please confirm it against the printed West Bengal panchang.
- **Purnimanta labels** around an Adhik month, **Samvatsara names** where Gujarati or North Indian almanacs use Jupiter's
  true motion, and **Kollam / Bangabda year numbers on the changeover day** are not verified.


- **Sky hero wording (Gujarati approved 2026-12-16; the seven other languages are still machine drafts):** `sky_dawn` (પરોઢ), `sky_day` (દિવસ), `sky_dusk` (સાંજ), `sky_night` (રાત) and
  `sky_note` (the "illustrative sky" tooltip) are new. Please have a fluent reader confirm the Gujarati; the other seven are machine drafts like the rest.
- **Explore pages wording (Gujarati):** about 90 new interface strings for the Explore hub, Choghadiya, Moon, Nakshatra, Search and Settings
  pages exist in Gujarati and English only (the other seven languages show English until reviewed; they are listed in `FALLBACK_TO_EN`). Please have a
  fluent reader check them, especially `cho_note`, `moon_note`, `nak_note`, `set_stored` and the nine planet names.
- **Nakshatra deity and symbol** (`i18n::nakshatra_lore`) follow the common Vedic tradition but sources differ for some (for example Ardra, Swati, Ashadha
  pairs); confirm against your family almanac before relying on them.
- **Learn guides** (eight English articles in `apps/web/pages/content/learn/`): facts are standard conventions (12 degree tithi, 13 degrees 20 minutes
  nakshatras, 60 karanas, Rahu kaal parts, Amanta months). Please have them read by someone who knows the Gujarati tradition; Gujarati drafts now live in `apps/web/pages/content/learn/gu/` and the Gujarati titles, summaries and descriptions in `pages.json` (`learn.gu`, `articles[].gu`); they are served at `/gu/learn` and are **machine-drafted, not yet read by a native speaker**. Please check the terms (ચોઘડિયાં, રાહુકાળ, અમાંત/પૂર્ણિમાંત, અધિક માસ, ક્ષય/વૃદ્ધિ), the tone, and the Gujarati numerals in the reading time and date line. Other languages still read the English guides.
- **Choghadiya guide (machine drafts, please read):** the English and Gujarati guides at `/learn/choghadiya` and `/gu/learn/choghadiya` were rewritten with the story behind the eight-part split, the planet behind each of the seven names, and what each suits or avoids. The planet-to-name pairs (Amrit Moon, Shubh Jupiter, Labh Mercury, Chal Venus, Udveg Sun, Rog Mars, Kaal Saturn) and the weekday starting names follow the engine tables; the "suits / avoid" lists are common custom and differ between families, so please have a family elder confirm them and the Gujarati wording. Other languages still read the English guide; the new `cho_learn` link label exists in all nine languages as a machine draft.
- **"Until" word order:** Gujarati, Hindi, Marathi, Tamil, Telugu, Kannada, Malayalam and Bengali now put the time before the word ("સવારે ૧૦:૨૧ સુધી"), via `i18n::until`. Please confirm this reads naturally in each language.

## Sunrise method and Janma rashi (added 2026-12-17)
- Gujarati copy for the Sunrise method setting (`set_sun`, `sun_*`) and the Janma rashi row (`rashi*`) is new: proofread.
- Name-start letters per rashi (ગ.શ.સ.ષ. for Kumbh, દ.ચ.ઝ.થ. for Meen were checked against the 17 Dec 2026 Gujarat Samachar panchang; the other ten follow the usual Gujarati almanac scheme and are unverified). They are shown in Gujarati script in every language.
- Rashi names for hi, mr, bn, ta, te, kn, ml are standard names, not reviewed by native readers.
- Disc-centre sunrise for Ahmedabad on 17 Dec 2026 is 7:15 (paper 7:16), sunset 17:56 (paper 17:56). The remaining one minute is within the paper's rounding and reference-point uncertainty.

## Observances added from a public calendar checklist (2026-12-19) — please verify

Twenty-seven rules were added after comparing our catalogue with the observance *names* listed in a public Hindu calendar
(names only; no dates, descriptions or text were copied, and the entries carry no source link). Each is computed by our own
engine from tithi, month and paksha, or from the Sun's sign entry. All are `needs_review` (Gujarati wording) and their names
in the seven other languages are machine drafts. Added: Mauni Amavasya, Sakat Chauth, Bhishma Ashtami, Sheetala Ashtami
(Basoda), Yamuna Chhath, Parashurama Jayanti, Narada Jayanti, Shani Jayanti, Hariyali Teej, Kajari Teej, Maha Navami, Ahoi
Ashtami, Chhath Puja, Kansa Vadh, Gita Jayanti, Vishwakarma Puja and the eleven Sankrantis other than Makar.

Choices to confirm: Gujarat counts months Amanta, so a "Magha Krishna" north-Indian observance sits in the Pausha Krishna
slot (Mauni Amavasya, Sakat Chauth), Sheetala Ashtami in Phalguna Krishna, Ahoi Ashtami in Ashwin Krishna, Kajari Teej in
Shravan Krishna and Shani Jayanti in Vaishakha Krishna. Evening observances (Chhath, Ahoi, Parashurama) use the pradosh
rule and moonrise ones (Sakat, Kajari) the moonrise rule; midday ones (Maha Navami, Kansa Vadh, Bhishma Ashtami) use madhyahna.

A sanity comparison with the dates in the same public calendar for 2026 and 2027 (conventions differ, so nothing was forced):

- **2026**: 18 of 20 compared dates agree. Kajari Teej: engine 30 Aug, listing 31 Aug. Kansa Vadh: engine 19 Nov, listing 20 Nov.
- **2027**: 11 of 20 agree. The engine is one day later on Mauni Amavasya (6 Feb vs 5), Sakat Chauth (25 Jan vs 24), Bhishma
  Ashtami (14 Feb vs 13), Sheetala Ashtami (30 Mar vs 29), Narada Jayanti (21 May vs 20), Ahoi Ashtami (22 Oct vs 21), Chhath
  (4 Nov vs 3), Karka Sankranti (17 Jul vs 16, the same sunrise-day rule as Makar Sankranti) and Kumbha Sankranti (13 Feb vs 12).
  Most of these are tithis that straddle sunrise or moonrise; which day to keep is a convention for a reviewer to decide.

Not added, because the rule engine cannot express them or they are regional or dubious: Pongal and Onam (Tamil and Kerala
solar or nakshatra festivals), Varalakshmi Vrat and Somavati Amavasya (weekday rules), Saraswati Avahan/Puja (nakshatra),
Agastya Arghya, Gayatri Jayanti and Balarama Jayanti (tithi differs between traditions), the north-Indian Vat Savitri Vrat on
Amavasya (Gujarat keeps Vat Purnima), Hanuman Janmotsava, Simhasta and Ardha Kumbha events (one-offs), and eclipses (already
in the day data).
