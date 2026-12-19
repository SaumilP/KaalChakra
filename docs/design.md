# KaalChakra design system (v2)

Source of truth: the `:root` tokens at the top of `apps/web/assets/style.css`. The stack decision is in `docs/adr/0001-ui-stack.md`.

## Principles
1. Readable first: Gujarati text is set in calm faces (Anek Gujarati for headings, Hind Vadodara for body), body at 16px, line height 1.65 for Gujarati.
2. Three clearly separate layers: a light (or dark) glass **top bar**, a vivid indigo to magenta to saffron **hero**, and white **calendar surfaces** on a soft lavender page.
3. Colour never carries meaning alone: festival kinds also differ by label, and every state has text or an icon.
4. Motion is decoration and stops under `prefers-reduced-motion`.

## Colour tokens
| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `--bg` / `--bg-2` | `#FAF7F0` / `#F3EDE1` | `#141A22` / `#1A222D` | page (porcelain / night slate) |
| `--surface` / `--surface-2` | `#FFFFFF` / `#F6F1E7` | `#1F2833` / `#27323F` | cards, wells |
| `--ink` | `#242D35` | `#F2EDE3` | text (>= 12:1) |
| `--muted` | `#5E666B` | `#B4B9BC` | secondary text (>= 5.5:1) |
| `--primary` (text) / `--primary-solid` | `#A34428` | `#EBA588` / `#B5502F` | terracotta: links, active pills, primary buttons |
| `--accent` | `#DCA45B` | `#E7B877` | gold, decorative only (never small text) |
| `--saffron` / `--saffron-ink` | `#D9822B` / `#8A3F12` | `#E39A4C` / `#F0B27A` | today ring; text variant for contrast |
| `--teal` / `--good` | `#35664D` | `#7FC4A0` | Jain, favourable |
| `--bad` | `#963F36` | `#F0948A` | Sundays, caution |
| `--celestial` / `--neutral` | `#24364D` / `#526579` | `#9DB3CF` | restrained indigo for night and astronomy |
| `--ring` | `#235A96` | `#7FB2E6` | focus ring |
Festival chips: default terracotta, vrat ochre, Jain green, holiday brick; all carry white text at >= 5:1. Palette from the independent design kit
(Dec 2026); fonts stay Anek Gujarati, Hind Vadodara and Plus Jakarta Sans (the kit's serif headings were not adopted: Saumil asked for calm, legible
Gujarati). The logo is the "Udaya" mark (sunrise with five rays, one per Panchang limb) in gold and porcelain on maroon (`scripts/gen_icons.py`, which also writes the desktop icons); its trademark and identity still need an independent check.

## Type
Scale: 12, 14, 16, 20, 25.6, 35, 67 px (`--t-xs` to `--t-hero`). Display font only for headings and big numerals. English pairs Plus Jakarta Sans.

## Space, shape, elevation, motion
Space 4/8/12/16/24/32. Radius 8/14/22/pill. Elevation `--shadow-1..3`. Motion `--ease: cubic-bezier(.2,.8,.2,1)`, 250 ms.

## Sky hero (Today)
The Today hero is a decorative, original SVG scene (`apps/web/src/components/sky.rs`, art in `sky_art.rs`) with the date and tithi panel over it.
- **Light follows the selected city's local time, not the browser's.** `phase_at` compares the city's current minutes (from its IANA zone)
  with the day record's sunrise and sunset: dawn and dusk are the hour either side of them, day and night otherwise. Polar days stay in day
  (midnight sun) or night (polar night) because their sunrise and sunset are nominal.
- **Scenery follows the place:** India groups (`gujarat`, `maharashtra`, `india`) get hills and a mandir; other regions get a skyline with a
  small mandir. Southern-hemisphere cities mirror the Moon.
- **Schematic, not astronomy.** The Sun and Moon move along a fixed arc between the day's sunrise and sunset (Moon: sunset to next sunrise); the
  tag and tooltip say it is an illustrative sky. The Moon's lit shape is computed from the tithi (elongation at the tithi's midpoint, within 6 degrees).
  No number on the page is animated, so no reading can be wrong.
- **Motion:** CSS and SVG only, transform and opacity (plus colour fades), no parallax, no rotation. Clouds drift, stars twinkle, the flag flutters, diyas
  flicker at dusk and night, birds cross by day. Animations pause when the scene is off screen or the tab is hidden, and `prefers-reduced-motion`
  turns all of it off. The panel keeps its own surface colour, so text contrast does not change with the phase.
- To preview a phase while developing, fake the clock (Playwright `page.clock.setFixedTime`); there is no user-facing time scrubber (a candidate feature).

## Explore pages (from the design kit)
- **Navigation.** Phones keep five tabs: Today, Month, Choghadiya, Festivals, Explore. The Explore hub (`#/explore`) links to Week, Year, Choghadiya,
  Moon, Nakshatra, Learn, Search and Settings. Wide screens show Today, Month, Week, Year, Festivals, Choghadiya and Explore, plus search and settings icons.
- **Choghadiya (`#/choghadiya`).** A dial from sunrise round to the next sunrise, so every interval has its real length (about 80 minutes in December,
  different in summer), plus the same intervals as an ordered list of buttons. Favourable intervals are tinted and tagged; the others are hatched, so colour
  is never the only cue. The running interval is tagged "Now" (before sunrise it names the tail of last night's intervals); the needle shows the time in the city.
- **Moon (`#/moon`).** Moon graphic, tithi, paksha, lit share, moonrise and moonset for a chosen day, a 30-day scrubber and a table. Shape and lit share
  come from the tithi at sunrise and the page says so.
- **Nakshatra (`#/nakshatra[/n]`).** Searchable list of 27 with ruling planet (Vimshottari order, computed), sky span (computed), deity and symbol
  (English only, in `i18n::nakshatra_lore`), and the days in the next 30 when it is the sunrise nakshatra.
- **Search (`#/search`).** Client-side over the festival catalogue, nakshatras, tithis and `/learn/index.json`; nothing leaves the device. Arrow keys move
  between the box and the results.
- **Settings (`#/settings`).** Language, city (with its IANA zone shown, read-only), traditions, theme (device, light, dark) and animation (device,
  reduce). Theme and animation are stored as `kc_theme` / `kc_motion` only when changed from "match my device"; `assets/theme-init.js` applies them (and `kc_text`) before
  first paint. **Text size** (`kc_text` = `large` or `xl`, also the A / A+ / A++ button beside the city) scales the root font size and sets `data-text` on `<html>`; in that mode Today is a single column that leads with the city, date, tithi and the current or next timing, the welcome art moves below, secondary text gets stronger contrast and nothing that tells the time is clipped. **Digits** (`kc_digits` = `ascii`) shows 0-9 whatever the language. Data shown for a city is tagged with the city and date it was fetched for and is hidden while a newer selection loads ("Loading <city> timings"); times past midnight carry the weekday ("Fri 1:05 AM"). **Sunrise method** (`kc_sun` = `centre`, Settings or the Today pill) swaps the upper-edge sunrise, sunset, moonrise and moonset (and the next sunrise) for the disc-centre values in the day files (`sunrise_c` etc.) when data is read, so it needs no refetch and choghadiya, day length and the sky follow; tithi, nakshatra and festival dates never change. Day sheets and the Today panchang card show the **janma rashi** (Moon sign, letters, entry time of the next sign). **Why this date or time?** (a link beside the sunrise pill on Today and a panel at the foot) states the city and time zone, local date, method, tradition and, per observance, links to its festival page. **Polar days** (`polar` set) show "Not available" instead of sunrise and sunset and hide Rahu kaal, choghadiya and the now strip. **Tradition profile** (`kc_profile` = `pushtimarg`, Settings, off by default): a card of Pushtimarg - Nathdwara entries from `api/v1/profiles/pushtimarg-nathdwara.json`; a date is the haveli's only when it has a haveli source, other dates are labelled comparisons, parana is shown only for a validated city with its own source (docs/REVIEW.md lists what a reviewer must confirm). The privacy and cookies pages list the stored keys.
- **Learn (`/learn`, `/learn/<slug>`).** Static English guides built by `apps/web/pages/build.mjs` from `content/learn/*.html` and the `learn` block of
  `pages.json`; it also writes `learn/index.json` for the app's search. Written for KaalChakra from standard conventions, not reviewed by a scholar yet.

## Layout
- Phone and tablet (< 900px): sticky top bar, bottom tab bar (Today, Month, Week, Year, Festivals), day details in a modal sheet.
- Tablet landscape (900px+): tabs move into the top bar.
- Desktop (1100px+): calendar plus a persistent day panel.
- Touch targets are at least 44px; the layout has no horizontal scroll down to 320px.

## Views
Today (hero, full detail, coming up), Month (wall calendar, print layout), Week, Year (festival density heat map), Festivals (search, month/year/date-range scope), Day (full page, previous/next day).

## Accessibility
Skip link, `aria-current` on navigation and today, `aria-pressed` on toggles, `aria-live` month announcement, roving tab stop in the month grid
(arrows move by day or week, PageUp/PageDown by month, Home/End to month edges), modal sheet with focus trap, Escape and focus return.

## Premium layer (Dec 2026)
A final block in `apps/web/assets/style.css` ("premium layer") adds depth and rhythm without new colours or fonts: a lit top edge and layered shadow on cards, tiles and rows (`--edge`, `--shadow-1`), a gold hairline under the top bar, gradient primary buttons and active nav pill, an accent rule on the date panel, eyebrow dots on card headings, a tab-bar active indicator, warm icon plates on Explore tiles, tabular numerals, and a short staggered transform-only entrance for views, cards and tiles (50 ms steps, first screenful only). Today's month cell pings its ring twice and rests. All motion is transform/opacity, plays once, and is removed by `prefers-reduced-motion` and Settings > Motion.

### Today page v2 (concept-driven)
Today now opens with a welcome band (eyebrow, headline in the reader's language with the other language as subline, two buttons) beside an original SVG orbital wheel: 12 signs, 27 nakshatra ticks, 8 moon phases (the current one ringed), the Sun, and the Moon placed on its orbit from the tithi (`components/intro.rs`). The wheel reveals once and rests. Below: a card row (Today date card, Daily Panchang with icons, dark Moon card, Upcoming festivals with original motif thumbnails), a quick-link strip (Calendar, Choghadiya, Festivals, Moon, Nakshatra, Learn, bilingual labels), the remaining day cards, and the time-of-day sky as a footer scene. All artwork is original; the concept image was used for layout ideas only.

Later Today refinements: the wheel has slow ambient motion (outer ring drifts once per ~4 minutes, tick ring counter-drifts, rays pulse, ornaments twinkle; paused off screen and under reduced motion); after dark the welcome band switches to a night scene with a large Moon and stars; the sun card shows the day's sun path (draws once, Sun rests at its current position); "Coming up" is a card grid with date badges and motif thumbnails; the footer is a three-column dark band; the language switch shows a short code with the full name as its tooltip.

Welcome band as a full background (from Saumil's snippet): warm sky gradient (`--intro-bg`, a dark variant in dark theme), the wheel large and bleeding off the top right on desktop, outer ring turning once per minute (tick ring counter-turns in 90 s), sun rays pulsing with a gentle 12 s glow. This is a deliberate exception to the kit's "no perpetual rotation" rule, made at the owner's request; it pauses off screen and is removed by reduced motion and Settings > Motion.

## Bento home and sun/moon card
The Today page is one 12-column CSS grid (`.bento`, 2 columns on tablets, 1 on phones): date card (3 columns, 2 rows), Panchang (5), moon (4), sun and moon (5), upcoming festivals (4), Rahu/Abhijit (4), day and night choghadiya (8 each) and quick links (4). `.quad` and `.detail` use `display: contents` so their cards join the grid, and `order` sets the reading order. The sun and moon card shows sunrise, an arc over hills and sunset on top, and moonrise, moonset and the paksha below. Pages scroll to the top when the view changes.

## Right now strip
Today shows a strip above the bento grid with the running choghadiya, Rahu kaal (running or next window) and the next auspicious interval (Amrit, Shubh or Labh). It is computed once per render from the city's local time (`intro::now_strip`) and is hidden on other days. On phones the tiles are compact and stacked. Before sunrise the running tile is omitted, because the previous night's intervals are not in today's record.

## Festival page (Dec 2026)
`#/festival/<id>` (`apps/web/src/views/festival.rs`, CSS block "Festival page" at the end of `style.css`) is one festival on its own page. Reached from the
festival chips on the day page (Festivals and vrat card), and from "Around the same time" tiles on other festival pages.
- **Colour follows the tradition**, with the same precedence as `chip_class` (Jain, Vrat, Holiday, Gujarati, else Hindu) and the filter palette tokens
  `--c-hindu/--c-guj/--c-jain/--c-vrat/--c-hol`. The tradition is also written out as a tag, so colour is never the only cue. The hero stays dark in both themes.
- **Content is data already served**: the catalogue (names in all 9 languages, `desc_gu`/`desc_en`, tags) and the next two years of day records. Next date, weekday,
  Amanta month + paksha + tithi, sunrise, upcoming runs of days (a multi-day festival is one run), related festivals within 10 days. No new fields, no storage.
  Other languages show the English description and say so (descriptions exist only in gu and en).
- **The "how the date is decided" text is generic on purpose.** The catalogue does not carry each rule's `at` (udaya, madhyahna, ...), so the page does not claim one.
- **Motion** is CSS only and transform-only: a flame flicker, halo breathing, rising embers, a very slow turning rangoli, an entrance for the title, and a 5 x 5 class-based
  tilt of the depth layers that follows the pointer (classes `rx0..4`/`ry0..4`, no inline styles, mouse and pen only). Off on phones, under `prefers-reduced-motion` and
  with Settings > Motion = reduce. No animation library or particle engine is shipped (the design preview used motion.dev and Phaser; both are MIT but add 90 KB and 1.5 MB).
- Art is original (SVG diya and rangoli); no stock photos, no third-party origins.

## Welcome band backdrop (scene.rs)
Behind the headline and wheel: an upper layer (clouds, kites by day, birds at dawn/day/dusk, fireflies at night) and a foreground (hills, a Gujarati-style temple, nine clay diyas) drawn above the wheel. The phase (dawn, day, dusk, night) comes from the city's local time (`phase_at`) and sets colours through `.bd-<phase>` classes, so there are no inline styles. All art is original SVG; motion is CSS transform/opacity only, paused when the band is off screen, removed by reduced motion and Settings > Motion, and hidden in large-text mode. Kites are hidden on phones and the foreground is shorter there. The foreground fades out under the headline on desktop. A standalone sample with the same art (using the Motion library) was reviewed first; the app uses CSS only, so no new dependency.

## Festival scenes and celebration days (Dec 2026)
- `components/festive_art.rs` draws one original animated SVG per kind of festival: `diya` (Diwali days only), `kite`
  (Uttarayan, Makar Sankranti), `tree` (Christmas), `colours` (Dhuleti), `flag` (national days), `dandiya` (Navratri,
  Dussehra), `moon` (purnima, amavasya, ekadashi), `fire` (Holika), `flute` (Janmashtami) and a neutral `flower` lotus
  for everything else. `kind(id)` reuses `intro::motif`; `scene(id)` / `scene_of(kind)` are public for reuse
  (e.g. a welcome band on festival days). Motion is CSS and transform-only (`.fa-*`) and stops with reduced motion.
- The rangoli and embers on the festival page appear only for `diya` and `fire`.
- Day page: a major festival (`util::is_major`: every public holiday except the bank closing, plus a curated list of big
  Hindu, Gujarati and Jain days; the catalogue has no "major" flag) gets a dark celebration hero in the tradition
  colour with its scene; other festival days get a slim banner; ordinary days stay plain.
- Festivals list: rows carry the tradition colour (`li.fl.fd-*`), a calm lotus hero, chips open the festival page.

Behind the headline and wheel: an upper layer (clouds, birds at dawn/day/dusk, fireflies at night) and a foreground (hills and a Gujarati-style temple) drawn above the wheel. Festival symbols are not part of an ordinary day: nine clay diyas appear only on the Diwali days (`dhanteras`, `kali_chaudas`, `diwali`, `jain_diwali`, `bestu_varas`, `labh_pancham`) and four kites only on Uttarayan (`uttarayan`, `vasi_uttarayan`, `makar_sankranti`), chosen in `festival_motifs` by explicit ids because the generic `motif()` icon also marks other observances. More festival sets can be added there. The phase (dawn, day, dusk, night) comes from the city's local time (`phase_at`) and sets colours through `.bd-<phase>` classes, so there are no inline styles. All art is original SVG; motion is CSS transform/opacity only, paused when the band is off screen, removed by reduced motion and Settings > Motion, and hidden in large-text mode. Kites are hidden on phones and the foreground is shorter there. The foreground fades out under the headline on desktop. A standalone sample with the same art (using the Motion library) was reviewed first; the app uses CSS only, so no new dependency.
