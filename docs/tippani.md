# Nathdwara Tippani: source, data and the monthly check

The Pushtimarg - Nathdwara profile follows the Tippani (haveli calendar) of Shrinathji's temple at Nathdwara. Dates in
this app are the engine's Smarta sunrise dates unless a profile says otherwise, so every haveli date is recorded as a
**fact with a source**, beside the engine's own date, and is `needs_review` until a haveli reviewer signs it off.

## The source (saved in the repo)
- Booklet: *Tippani, Vikram Samvat 2083* (19 Mar 2026 to 6 Apr 2027) of Vidya Vibhag, Mandir Mandal, Nathdwara, hosted on
  pushtimarg.net. PDF: `https://pushtimarg.net/wp-content/uploads/2026/03/Tippni-2083-Final.pdf` (SHA-256 in
  `data/tippani/nathdwara-vs2083.toml`).
- Website pages built from it: month-wise (`/new-updates/tippani-month-wise/?month=YYYYMM`), Ekadashi list
  (`/tippani-ekadasi-wise/`) and festival list (`/tippani-festival-wise/`). They are a lossy summary (no parana, no
  conditions, and the Ekadashi list omits Varuthini 13 Apr 2026), so the PDF is the primary source.
- Terms: the site publishes no licence or terms page and its `robots.txt` blocks only `/wp-admin/`. The booklet is a
  priced publication, so we **copy no text wholesale**: a note is a date, a short name or time, and our own plain
  Gujarati and English wording. The PDF itself is not stored in the repo, only its link and hash.
- The PDF text uses a legacy Hindi font (Kruti Dev) and cannot be extracted, so the 26 calendar pages were read from page
  images. `scripts/tippani_watch.py` cross-checks the website tables against the notes.

## Data model (`data/tippani/nathdwara-vs2083.toml`)
- `[source]`: ids, URLs, retrieval date, PDF hash, `translations = "claude_draft"`, `status = "needs_review"`.
- `[[day]]`: `date`, `month_hi` and `paksha` and `tithi` as the booklet prints them, `kind` (`ekadashi`, `vrat`, `utsav`,
  `janmotsav`, `patotsav`, `seva`, `niyam`, `punya`, `sankranti`, `parana`), `recurrence`, optional `rule_id` (the engine
  festival), `hi` (the booklet's own words, shortened), `gu` and `en` (drafts), optional `parana_before` and `time`,
  `pdf_page`, `status`. A parana appears only where the booklet states one (once: Ram Navami 2026).
- **Recurrence** answers "does this come every year?": `annual`; `adhik` (only in an adhik-maas year, about every third
  year: Purushottam month, its two Ekadashis, the Rohini-chandan period); `occasional` (depends on how tithis and yogas
  fall: kshaya-tithi shifts, Somvati Amavasya, Vaidhriti days). A once-in-four-years event is just an `occasional` or `adhik`
  note on its date, so it appears in the year it happens and in no other.
- Profile entries (`data/profiles/pushtimarg-nathdwara.toml`) carry the haveli date as `haveli` (PDF link and page) next to
  the `computed` and `iskcon` references. Tests make the two files agree (a haveli date must have a note that day).

## What users see
- Settings, Pushtimarg profile on: the profile card lists the next entries (haveli date, comparison dates, a "Sources
  disagree" chip) and, under them, the next five Tippani notes in their language (Hindi as published; Gujarati; English
  for the rest), a chip for `adhik` and `occasional` days, a "Parana before" time where stated, and a link to the source.
- API: `/api/v1/profiles/pushtimarg-nathdwara.json` and `/api/v1/profiles/pushtimarg-nathdwara-days.json` (see `docs/API.md`).

## Monthly check (CI) and yearly refresh
- `.github/workflows/tippani-watch.yml` runs on the 3rd of every month (and on demand). It runs
  `python3 scripts/tippani_watch.py --full`, which makes about 25 requests (one every 3 seconds, with a User-Agent that names
  the project, honouring robots.txt) and downloads the PDF once to compare its hash. The result is compared with
  `data/tippani/snapshots/nathdwara-web.json`.
- On a change it opens one issue labelled `tippani-review` (or comments on the open one) listing what changed: a month
  table row, a new month, a new PDF link (the next Samvat's booklet), a re-issued PDF. It edits no data, opens no PR
  and publishes nothing.
- A reviewer then updates `data/tippani/*.toml` and the profile by hand (the PDF is the source), runs
  `python3 scripts/tippani_watch.py --update` to refresh the snapshot, and `scripts/check.sh` (its offline step fails if
  a festival day on the website has no note).
- Each March the next Samvat's booklet appears: add `nathdwara-vs2084.toml`, extend the loader, and keep the old file so
  past years stay available.

## Translations
Hindi is kept as published. Gujarati and English are drafts by Claude (`claude_draft`). Notes tied to an engine festival
(`rule_id`) show that festival's translated name in all nine languages elsewhere in the app; note texts themselves are
Hindi, Gujarati and English only, and other languages show English.

## Copied content (pushtimarg.net pages and pictures)
On 2026-12-19 the owner asked for the pages the Tippani links to (26 festival pages and 9 personality pages of
pushtimarg.net) to be copied, with their pictures, and shown with their source and link.
- Data: `data/content/pushtimarg-pages.toml` (English text as the site gives it, cleaned of page furniture, with `source_url`
  and `rule_ids`), pictures re-encoded to at most 560 px in `apps/web/assets/content/pushtimarg/`, API
  `/api/v1/content/pushtimarg.json`. Day notes list the pages that explain them in `content`.
- **Licence status: unknown.** pushtimarg.net publishes no terms and no licence, so this text and these pictures are not
  covered by the project's AGPL licence and are not claimed by KaalChakra. They are third-party works copied on the owner's
  instruction. A test pins the `licence` field to `unknown...` and every page to its source link.
- Shown: on the festival page (`#/festival/<id>`, card "From the Pushtimarg site") and, expandable, under the Tippani notes in
  the profile card. Always with "Open the original page" and the notice. English only (no translation).
- Take-down: remove a page's entry in the TOML and its picture file, or empty both files; the app handles an absent page.
- Not copied: ISKCON material (no source chosen yet), audio kirtans and aarti links on the pages.
- The `vaishnav` tag and the Vaishnav filter on the month and festival views cover the observances these pages explain,
  every Ekadashi and five new rules (Gopashtami, Snan Yatra, Pavitra Dwadashi, Vaman Dwadashi, Gusainji Prakatyotsav).
