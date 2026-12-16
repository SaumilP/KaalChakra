# Regional calendar systems (workstream F)

KaalChakra stores one dataset: the Amanta month, paksha, tithi and the Gujarati Vikram Samvat per civil day. Every
other regional convention is derived from it by pure functions in `calendar_data::regional` (wasm-safe, re-exported as
`panchang::regional`) or from sankranti times (`panchang::regional::solar_months`). Month and year **names** are
language data (workstream E): this module only provides stable ids.

## Lunisolar conventions

| Region id | Month system | Primary era | New year |
| --- | --- | --- | --- |
| `gujarat` | Amanta | Vikram Samvat from Kartik Shukla 1 (`vikram_kartikadi`) | Bestu Varas, the day after Diwali |
| `maharashtra` | Amanta | Shaka (`shaka`) | Chaitra Shukla 1 (Gudi Padwa) |
| `telugu`, `kannada` | Amanta | Shaka | Chaitra Shukla 1 (Ugadi) |
| `north_india` | Purnimanta | Vikram Samvat from Chaitra Shukla 1 (`vikram_chaitradi`) | Chaitra Shukla 1 |

- `month_label(record, system)`: Purnimanta moves the Krishna paksha of an ordinary month to the next month name
  (Phalguna Krishna is Chaitra Krishna). Both pakshas of an Adhik month keep the Adhik month's name, because a day record
  cannot see the neighbouring month. In real Purnimanta almanacs the Krishna paksha just before an Adhik month may carry
  the Adhik name; that case is not modelled (listed in `docs/REVIEW.md`).
- `era_year(record, era)`: Gujarati VS is the record's `vikram_samvat`; Chaitradi VS is that number plus one from Chaitra to
  Ashwin (months 1 to 7); Shaka is the record's `shaka`; Kali Yuga is Shaka + 3179.
- `Region::new_year_days(days)`: the civil day with Pratipada of the year's first month at sunrise. If Pratipada is
  skipped at sunrise (Amavasya at one sunrise, Dvitiya at the next), the whole Pratipada lies inside the Amavasya civil
  day and that day is the new year (Gudi Padwa 2026 is 19 March by this rule).
- `samvatsara(shaka_year)`: 60-year names, 1 = Prabhava; Shaka 1947 (March 2025 to March 2026) is Vishvavasu. This is
  the mean-motion reckoning used by Telugu, Kannada, Marathi and Tamil almanacs. Gujarati and North Indian almanacs
  that use Jupiter's true motion can differ by one name in some years; they are not modelled.

## Solar calendars

The Sun's sidereal sankranti (Lahiri) starts each solar month. The rule for which civil date is day 1 differs by region
(`SolarSystem::start_offset_days`):

| System | Month 1 | Day 1 is the sankranti date if... | Year number |
| --- | --- | --- | --- |
| Tamil | Chithirai (Mesha) | the sankranti is before sunset; else the next date | Shaka-based count at Puthandu, with the Samvatsara name |
| Malayalam | Chingam (Simha) | the sankranti is before the end of Aparahna (sunrise + 3/5 of the daytime); else the next date | Kollam era: Gregorian year - 824 from Chingam 1 (before it, - 825) |
| Bengali | Boishakh (Mesha) | never: the month starts the calendar date after the sankranti (sunrise-to-midnight sankrantis start it on the next civil day; midnight-to-sunrise ones count in the previous civil day and start it two days later) | Bangabda: Gregorian year - 593 from Pohela Boishakh |

Sunrise and sunset are the city's own. Odia, Assamese and Nepali solar rules are not implemented. Traditional Kerala and
Tamil panchangams use Surya Siddhanta (Vakya) arithmetic, which can place a sankranti hours away from the true Lahiri
Sun and so move a month start by a day; see `docs/REVIEW.md` (Vishu 2026).

## API

`/api/v1/{city}/regional/{year}.json` (`RegionalYear`): for the Gregorian year, each lunisolar new year (date, era year,
Samvatsara id) and each solar month start (month number, id, date), computed at the city's sunrise and sunset. The year
files are not duplicated. Use the solar month starts to count days (`SolarMonths::locate`).
