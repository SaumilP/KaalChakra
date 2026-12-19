# Language review sheet (workstream E)

KaalChakra ships nine interface languages. **Gujarati and English are the reviewed languages.** The other seven are
**drafts**: the Sanskrit-derived names (tithi, nakshatra, yoga, karana, lunar months, choghadiya) are written the way each
region's almanacs usually spell them, and the interface words are plain draft translations. Nobody who reads these
languages natively has checked them yet, and nothing here is presented as verified.

## How languages are stored
- One static table per language in `crates/i18n/src/langs/<code>.rs` (`Data`); the key list and the keys allowed to fall
  back to English live in `crates/i18n/src/keys.rs`.
- Tests fail if a key is missing from a language and is not declared in `FALLBACK_TO_EN`, if a name is duplicated inside a
  table, or if a name contains characters outside the language's script.
- To add a language: copy a table, add a `Lang` variant and one line in `Lang::data`, add a font block and `:lang()` rule
  in `apps/web/assets/style.css`, then let the tests list what is missing.

## What falls back to English on purpose
- Keys in `FALLBACK_TO_EN`: `verify`, `subscribe`, `source` (footer, English-only by decision), `install_hint`, and the four
  "what is this?" paragraphs `why_*` (long explanations need a native writer, not a draft).
- Festival *descriptions*, city names and region group labels exist in Gujarati and English only; every other language shows
  the English text. Festival *names* are translated (see below). `.ics` files stay Gujarati/English. Share *cards* exist in Gujarati, English, Hindi and Marathi (the Hindi and Marathi
  ones are drafts like the rest); link-preview pages exist in all nine languages and show the English card for the others.
  The share invitation line (`share_invite`) and the share button labels are drafts in the seven unreviewed languages.
- The footer and info pages stay English-only.

## Decisions for the owner
- **Digits:** native digits for Gujarati, Hindi, Marathi and Bengali; Western digits for Tamil, Telugu, Kannada and Malayalam
  (modern usage in those languages). One line per language (`digits`) flips this.
- **Paksha names:** Marathi uses शुद्ध / वद्य, Telugu శుద్ధ / బహుళ, Tamil வளர்பிறை / தேய்பிறை; Hindi, Kannada, Malayalam and
  Bengali use Shukla / Krishna. Reviewers may prefer a different convention.
- **Month names** here are the Amanta lunar months in each language. Regional solar months and era names come from
  workstream F and will need their own keys.
- **Fonts:** Noto Sans (SIL OFL 1.1) per script, self-hosted, 400 to 700, loaded only when a page contains that script
  (`unicode-range`). Gujarati keeps Hind Vadodara and Anek Gujarati.

## Items a native reviewer must check (all seven languages: `hi mr ta te kn ml bn`)
1. **Tithi 1-15 and Amavasya**, and the two paksha names.
2. **Nakshatra 1-27.** Tamil and Malayalam use the local star names (for example திருவாதிரை, മകയിരം); Telugu, Kannada,
   Hindi, Marathi and Bengali use the Sanskrit names. Confirm this matches what readers expect.
3. **Yoga 1-27** and **karana** (11 kinds, including Vishti/Bhadra).
4. **Lunar months** (12) and the "Adhik" prefix.
5. **Weekday names**, long and short (Tamil long names end in கிழமை; short forms are single letters).
6. **Gregorian month names** and **choghadiya** names.
7. **Day-part words** used before clock times (for example "सुबह ६:४५"); Marathi, Hindi and the others use a prefix.
8. **All interface strings** in the table (about 95 per language): wording, politeness level and button lengths.
9. Tamil spellings in particular: யோகம், கரணம், சௌகடியா, எமகண்டம், குளிகை (regional variants exist).
10. Bengali: পঞ্জিকা for "Panchang", and the weekday short forms (বৃহঃ for Thursday).

## Status
| Language | Code | Script font | Digits | Status |
| --- | --- | --- | --- | --- |
| Gujarati | `gu` | Hind Vadodara, Anek Gujarati | Gujarati | reviewed (approved 2026-12-16, see docs/REVIEW.md) |
| English | `en` | Plus Jakarta Sans | Western | reviewed |
| Hindi | `hi` | Noto Sans Devanagari | Devanagari | draft |
| Marathi | `mr` | Noto Sans Devanagari | Devanagari | draft |
| Tamil | `ta` | Noto Sans Tamil | Western | draft |
| Telugu | `te` | Noto Sans Telugu | Western | draft |
| Kannada | `kn` | Noto Sans Kannada | Western | draft |
| Malayalam | `ml` | Noto Sans Malayalam | Western | draft |
| Bengali | `bn` | Noto Sans Bengali | Bengali | draft |

Screenshots of the month view in every language (phone light, desktop dark) were reviewed for missing glyphs; none were
found. Reviewers should still look at them on real devices.

## Festival names (all seven languages)
All 119 festival, vrat and holiday names (plus the generated "(Vaishnava)" Ekadashi twins) are drafted in
`data/festivals/names.toml` as `[names] id = { hi = "..", mr = "..", ta = "..", te = "..", kn = "..", ml = "..", bn = ".." }`.
A test fails if a rule lacks a name in any of them or a name contains characters outside its script. Reviewers should check:
1. Whether the language's usual festival name differs from the Sanskrit/Hindi form (for example Marathi गोकुळाष्टमी,
   धुळवड, नाताळ; Telugu వినాయక చవితి; Bengali ভাইফোঁটা, বড়দিন).
2. Gujarati-specific observances (Randhan Chhath, Vagh Baras, Tarnetar, Bestu Varas, Jain parva tithis), which are
   transliterated, not translated.
3. Ekadashi names, and the words used for Adhik and Vaishnava.

## Festival page strings (`fd_*` keys)
Fourteen keys for the festival page (`fd_next`, `fd_upcoming`, `fd_about`, `fd_how`, `fd_how_text`, `fd_names`, `fd_related`, `fd_days`, `fd_no_dates`, `fd_not_found`,
`fd_review`, `fd_desc_en`, `fd_all`, `fd_open_day`) are in all nine tables. Gujarati and English are written to match the rest of the interface; Hindi and Marathi are
reviewed-style drafts; Tamil, Telugu, Kannada, Malayalam and Bengali are machine drafts like the other strings of those languages. `fd_how_text` has the placeholders
`{lunar}` and `{city}`, and `fd_days` has `{n}`. The page shows the English festival description in every language except Gujarati and English, and says so.

## Reminders card (`rem_*` keys)
Thirteen keys for the Settings reminders card (`rem_title`, `rem_intro`, `rem_when`, `rem_eve`, `rem_morn_before`, `rem_morn`,
`rem_feed`, `rem_all`, `rem_download`, `rem_busy`, `rem_done`, `rem_fail`, `rem_note`) exist in Gujarati and English; the other
languages show English until a native reviewer supplies text (`FALLBACK_TO_EN`). Gujarati is a draft for family review: check
"આયાત (import)" and "જોડાણ (subscribe)" wording, and whether "યાદ અપાવો (રિમાઇન્ડર)" is the title people expect.

## Brand card and invitation wording (draft, needs a native Hindi and Marathi review)
`crates/gen/src/share.rs` `brand_svg`: chips, the feature line and the promise line ("मुफ़्त · ओपन सोर्स · विज्ञापन नहीं" for Hindi, "मोफत · ओपन सोर्स · जाहिरात नाही" for Marathi) were drafted by Claude. Tamil, Telugu, Kannada, Malayalam and Bengali have no picture card yet and use the English brand card.
