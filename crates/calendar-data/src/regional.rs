//! Regional calendar conventions derived from the Amanta day records: no new astronomy and no new
//! data. Everything here is pure (no ephemeris, no I/O), so it compiles to wasm for the web app.
//!
//! The day record always stores the Amanta month, paksha and the Gujarati (Kartikadi) Vikram Samvat. Other
//! lunisolar conventions are derived by [`month_label`] and [`era_year`]; solar calendars (Tamil, Malayalam,
//! Bengali) are derived from the twelve sankranti-based month starts by [`solar_rule_offset`] and
//! [`SolarMonths`]. Month and year names are not here: they are language data (`crates/i18n`) keyed by the
//! ids in this module.

use crate::DayRecord;
use serde::{Deserialize, Serialize};

/// How lunar months are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthSystem {
    /// Month ends at the new moon (Gujarat, Maharashtra, Karnataka, Andhra Pradesh, Telangana).
    Amanta,
    /// Month ends at the full moon: the Krishna paksha is counted in the next month's name (North India, Nepal).
    Purnimanta,
}

impl MonthSystem {
    /// Stable id: `amanta` or `purnimanta`.
    pub fn id(self) -> &'static str {
        match self {
            MonthSystem::Amanta => "amanta",
            MonthSystem::Purnimanta => "purnimanta",
        }
    }
}

/// A lunar month name as shown to a user: 1 = Chaitra .. 12 = Phalguna, plus the Adhik flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthLabel {
    /// 1 = Chaitra .. 12 = Phalguna.
    pub number: u8,
    /// True for an Adhik (intercalary) month.
    pub adhik: bool,
}

/// Month name of a day under `system`.
///
/// Amanta returns the record's month. Purnimanta moves the Krishna paksha of an ordinary month to the next
/// month name (Phalguna Krishna becomes Chaitra). Both pakshas of an Adhik month keep the Adhik month's name,
/// because a record cannot see the neighbouring month; see `docs/regional-calendars.md` for this limit.
pub fn month_label(record: &DayRecord, system: MonthSystem) -> MonthLabel {
    let n = record.month;
    let number = match system {
        MonthSystem::Purnimanta if record.paksha == 1 && !record.adhik => n % 12 + 1,
        _ => n,
    };
    MonthLabel {
        number,
        adhik: record.adhik,
    }
}

/// Era counted from a lunisolar year start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Era {
    /// Gujarati Vikram Samvat: the year changes on Kartik Shukla 1 (the day after Diwali).
    VikramKartikadi,
    /// North Indian, Nepali and Marathi-style Vikram Samvat: the year changes on Chaitra Shukla 1.
    VikramChaitradi,
    /// Shaka Samvat (national calendar, Marathi, Telugu, Kannada): changes on Chaitra Shukla 1.
    Shaka,
    /// Kali Yuga year (Chaitra Shukla 1), written as Shaka + 3179.
    KaliYuga,
}

impl Era {
    /// Stable id for APIs.
    pub fn id(self) -> &'static str {
        match self {
            Era::VikramKartikadi => "vikram_kartikadi",
            Era::VikramChaitradi => "vikram_chaitradi",
            Era::Shaka => "shaka",
            Era::KaliYuga => "kali_yuga",
        }
    }
}

/// Year number of the day's lunar year in `era`.
pub fn era_year(record: &DayRecord, era: Era) -> i32 {
    // The record carries the Gujarati VS and the Chaitradi Shaka. Chaitra..Ashwin (1..=7) are one Chaitradi
    // Vikram year ahead of the Gujarati one; Kartik..Phalguna (8..=12) agree.
    match era {
        Era::VikramKartikadi => record.vikram_samvat,
        Era::VikramChaitradi => record.vikram_samvat + i32::from(record.month < 8),
        Era::Shaka => record.shaka,
        Era::KaliYuga => record.shaka + 3179,
    }
}

/// A region's lunisolar new-year convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    /// Gujarat: Amanta, Vikram Samvat from Kartik Shukla 1 (Bestu Varas).
    Gujarat,
    /// Maharashtra and Goa: Amanta, Shaka from Chaitra Shukla 1 (Gudi Padwa).
    Maharashtra,
    /// Andhra Pradesh and Telangana: Amanta, Ugadi on Chaitra Shukla 1.
    Telugu,
    /// Karnataka: Amanta, Ugadi on Chaitra Shukla 1.
    Kannada,
    /// North India and Nepal: Purnimanta, Vikram Samvat from Chaitra Shukla 1 (Nepal's civil year is solar).
    NorthIndia,
}

impl Region {
    /// All regions, in display order.
    pub const ALL: [Region; 5] = [
        Region::Gujarat,
        Region::Maharashtra,
        Region::Telugu,
        Region::Kannada,
        Region::NorthIndia,
    ];

    /// Stable id for APIs and i18n keys.
    pub fn id(self) -> &'static str {
        match self {
            Region::Gujarat => "gujarat",
            Region::Maharashtra => "maharashtra",
            Region::Telugu => "telugu",
            Region::Kannada => "kannada",
            Region::NorthIndia => "north_india",
        }
    }

    /// Month naming used by the region.
    pub fn month_system(self) -> MonthSystem {
        match self {
            Region::NorthIndia => MonthSystem::Purnimanta,
            _ => MonthSystem::Amanta,
        }
    }

    /// The era the region quotes first.
    pub fn primary_era(self) -> Era {
        match self {
            Region::Gujarat => Era::VikramKartikadi,
            Region::NorthIndia => Era::VikramChaitradi,
            _ => Era::Shaka,
        }
    }

    /// Indices into `days` (consecutive civil days) of the region's new-year days.
    ///
    /// The year starts on the civil day that has Pratipada of the year's first month (Chaitra Shukla, or Kartik
    /// Shukla for Gujarat) at sunrise. If Pratipada is skipped at sunrise (Amavasya at one sunrise, Dvitiya at
    /// the next), the whole Pratipada falls inside the Amavasya civil day and that day is the new year (for
    /// example Gudi Padwa 2026, 19 March). Almanacs may differ in such years; see `docs/REVIEW.md`.
    pub fn new_year_days(self, days: &[DayRecord]) -> Vec<usize> {
        let target = match self {
            Region::Gujarat => 8,
            _ => 1,
        };
        let in_month = |r: &DayRecord| r.month == target && !r.adhik;
        (1..days.len())
            .filter(|&i| {
                let (p, d) = (&days[i - 1], &days[i]);
                let normal = in_month(d) && d.paksha == 0 && d.tithi.index == 1;
                normal && p.tithi.index != 1
            })
            .chain((0..days.len().saturating_sub(1)).filter(|&i| {
                let (d, n) = (&days[i], &days[i + 1]);
                d.tithi.index == 30 && n.tithi.index == 2 && in_month(n) && n.paksha == 0
            }))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// The Samvatsara (60-year name) number 1..=60 of the day's Chaitradi Shaka year. Gujarat's own almanacs
    /// may switch names on Diwali; that is not modelled and is listed in `docs/REVIEW.md`.
    pub fn samvatsara(self, record: &DayRecord) -> u8 {
        let _ = self;
        samvatsara(record.shaka)
    }
}

/// English (ASCII) ids of the 60 Samvatsara names in order, 1 = Prabhava .. 60 = Akshaya.
pub const SAMVATSARA_IDS: [&str; 60] = [
    "prabhava",
    "vibhava",
    "shukla",
    "pramoda",
    "prajapati",
    "angirasa",
    "shrimukha",
    "bhava",
    "yuva",
    "dhatri",
    "ishvara",
    "bahudhanya",
    "pramathi",
    "vikrama",
    "vrisha",
    "chitrabhanu",
    "subhanu",
    "tarana",
    "parthiva",
    "vyaya",
    "sarvajit",
    "sarvadhari",
    "virodhi",
    "vikriti",
    "khara",
    "nandana",
    "vijaya",
    "jaya",
    "manmatha",
    "durmukhi",
    "hevilambi",
    "vilambi",
    "vikari",
    "sharvari",
    "plava",
    "shubhakrit",
    "shobhakrit",
    "krodhi",
    "vishvavasu",
    "parabhava",
    "plavanga",
    "kilaka",
    "saumya",
    "sadharana",
    "virodhikrit",
    "paridhavi",
    "pramadicha",
    "ananda",
    "rakshasa",
    "nala",
    "pingala",
    "kalayukti",
    "siddharthi",
    "raudra",
    "durmati",
    "dundubhi",
    "rudhirodgari",
    "raktakshi",
    "krodhana",
    "akshaya",
];

/// Samvatsara number 1..=60 of a Shaka year (Chaitra Shukla 1 to the day before the next). Shaka 1947
/// (2025-26) is Vishvavasu (39). This is the mean-motion (southern, Amanta) reckoning used by Gujarati,
/// Marathi, Telugu, Kannada and Tamil almanacs; Jupiter-based northern almanacs can differ by one name.
pub fn samvatsara(shaka: i32) -> u8 {
    ((shaka + 11).rem_euclid(60) + 1) as u8
}

/// Id of the Samvatsara with number `n` (1..=60).
pub fn samvatsara_id(n: u8) -> &'static str {
    SAMVATSARA_IDS[usize::from(n.clamp(1, 60)) - 1]
}

/// A solar (sankranti-based) regional calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolarSystem {
    /// Tamil Nadu: year starts at Mesha sankranti (Puthandu), month 1 = Chithirai.
    Tamil,
    /// Kerala (Kollam era): year starts at Simha sankranti (Chingam), month 1 = Chingam.
    Malayalam,
    /// Bengal (Bangabda): year starts at Mesha sankranti (Pohela Boishakh), month 1 = Boishakh.
    Bengali,
}

/// Local-time facts of the civil date on which a sankranti happens, minutes since local midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SankrantiContext {
    /// Minute of the sankranti on its calendar date (0..1440).
    pub minute: i32,
    /// Sunrise that date.
    pub sunrise: i32,
    /// Sunset that date.
    pub sunset: i32,
}

impl SolarSystem {
    /// All systems.
    pub const ALL: [SolarSystem; 3] = [
        SolarSystem::Tamil,
        SolarSystem::Malayalam,
        SolarSystem::Bengali,
    ];

    /// Stable id.
    pub fn id(self) -> &'static str {
        match self {
            SolarSystem::Tamil => "tamil",
            SolarSystem::Malayalam => "malayalam",
            SolarSystem::Bengali => "bengali",
        }
    }

    /// Sun sign (1 = Mesha .. 12 = Meena) whose sankranti opens month 1.
    pub fn first_rashi(self) -> u8 {
        match self {
            SolarSystem::Malayalam => 5, // Simha = Chingam
            _ => 1,
        }
    }

    /// Month ids in order from month 1.
    pub fn month_ids(self) -> [&'static str; 12] {
        match self {
            SolarSystem::Tamil => [
                "chithirai",
                "vaikasi",
                "aani",
                "aadi",
                "aavani",
                "purattasi",
                "aippasi",
                "karthigai",
                "margazhi",
                "thai",
                "maasi",
                "panguni",
            ],
            SolarSystem::Malayalam => [
                "chingam",
                "kanni",
                "thulam",
                "vrishchikam",
                "dhanu",
                "makaram",
                "kumbham",
                "meenam",
                "medam",
                "edavam",
                "mithunam",
                "karkidakam",
            ],
            SolarSystem::Bengali => [
                "boishakh",
                "joishtho",
                "asharh",
                "shrabon",
                "bhadro",
                "ashwin",
                "kartik",
                "ogrohayon",
                "poush",
                "magh",
                "falgun",
                "choitro",
            ],
        }
    }

    /// Whole days after the sankranti's calendar date on which the new month's day 1 falls (0 = same date).
    ///
    /// - Tamil: the sankranti date if the sankranti is before sunset, else the next date.
    /// - Malayalam: the sankranti date if it is before the end of Aparahna (three fifths of the daytime after
    ///   sunrise), else the next date.
    /// - Bengali: always the next date. Sunrise-to-midnight sankrantis start the month on the next civil day;
    ///   those between midnight and sunrise count in the previous civil day and start it two days later,
    ///   which is also the next calendar date.
    pub fn start_offset_days(self, c: SankrantiContext) -> u8 {
        match self {
            SolarSystem::Tamil => u8::from(c.minute >= c.sunset),
            SolarSystem::Malayalam => {
                let aparahna_end = c.sunrise + (3 * (c.sunset - c.sunrise)) / 5;
                u8::from(c.minute >= aparahna_end)
            }
            SolarSystem::Bengali => 1,
        }
    }

    /// Year number of the system's era on a Gregorian date, given the Gregorian date the year began.
    /// `date` and `year_start` are `(year, month, day)`; `year_start` is the start in `date`'s Gregorian year.
    pub fn era_year(self, date: (i32, u32, u32), year_start: (i32, u32, u32)) -> i32 {
        let offset = match self {
            SolarSystem::Tamil => 78, // Shaka-based count used with the Samvatsara names
            SolarSystem::Malayalam => 824,
            SolarSystem::Bengali => 593,
        };
        // The era number rolls over on `year_start`; before it the previous number applies.
        date.0 - offset - i32::from(date < year_start)
    }
}

/// One solar month start: the sign entered and the civil date of day 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolarMonthStart {
    /// 1..=12 position in the system's year (1 = Chithirai, Boishakh or Chingam).
    pub month: u8,
    /// Gregorian date of day 1, `(year, month, day)`.
    pub date: (i32, u32, u32),
}

/// Month starts of one solar calendar, in date order, covering at least one whole Gregorian year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolarMonths {
    /// The system.
    pub system: SolarSystem,
    /// Month starts, ascending by date.
    pub starts: Vec<SolarMonthStart>,
}

impl SolarMonths {
    /// Solar month (1..=12) and day number (1-based) of a Gregorian date, if it is inside the covered range.
    pub fn locate(&self, date: (i32, u32, u32)) -> Option<(u8, u32)> {
        let i = self.starts.iter().rposition(|s| s.date <= date)?;
        self.starts.get(i + 1)?; // a date after the last known start has no known month
        let day = days_between(self.starts[i].date, date) + 1;
        Some((self.starts[i].month, day as u32))
    }

    /// Gregorian date that the era year begins (month 1) in `gregorian_year`, if present.
    pub fn year_start(&self, gregorian_year: i32) -> Option<(i32, u32, u32)> {
        self.starts
            .iter()
            .find(|s| s.month == 1 && s.date.0 == gregorian_year)
            .map(|s| s.date)
    }

    /// Era year of a date, if its Gregorian year's start is covered.
    pub fn era_year(&self, date: (i32, u32, u32)) -> Option<i32> {
        Some(self.system.era_year(date, self.year_start(date.0)?))
    }
}

/// One lunisolar new year in a regional metadata file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LunisolarNewYear {
    /// `Region::id`.
    pub region: String,
    /// `amanta` or `purnimanta`.
    pub month_system: String,
    /// `Era::id` of the region's primary era.
    pub era: String,
    /// ISO date of the new year in the file's Gregorian year.
    pub date: String,
    /// Year number that starts on `date`.
    pub era_year: i32,
    /// Samvatsara id (see `SAMVATSARA_IDS`) of that year.
    pub samvatsara: String,
}

/// One solar month start in a regional metadata file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolarMonthEntry {
    /// 1..=12 position in the system's year.
    pub month: u8,
    /// Month id, e.g. `chithirai`.
    pub id: String,
    /// ISO date of day 1.
    pub date: String,
}

/// A solar calendar's data for a Gregorian year.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolarCalendarYear {
    /// `SolarSystem::id`.
    pub system: String,
    /// Era year that starts at month 1 in this Gregorian year (Kollam, Bangabda or the Tamil Shaka-based count).
    pub era_year: i32,
    /// Samvatsara id of that year (Tamil years carry the 60-year name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub samvatsara: Option<String>,
    /// Month starts that fall in the Gregorian year, in date order.
    pub months: Vec<SolarMonthEntry>,
}

/// `api/v1/{city}/regional/{year}.json`: regional calendar metadata for the same Gregorian year as the year
/// file. Day records are not duplicated; look the day up in the year file and apply `month_label` and
/// `era_year` from this crate, or use the new-year dates and solar month starts given here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegionalYear {
    /// Schema version.
    pub schema: u32,
    /// City id.
    pub city: String,
    /// Gregorian year.
    pub year: i32,
    /// Lunisolar new years (Ugadi, Gudi Padwa, Bestu Varas and the North Indian Vikram year).
    pub lunisolar: Vec<LunisolarNewYear>,
    /// Tamil, Malayalam and Bengali month starts, computed at the city's own sunrise and sunset.
    pub solar: Vec<SolarCalendarYear>,
}

/// Whole days from `a` to `b` (both Gregorian dates, `b >= a`).
pub fn days_between(a: (i32, u32, u32), b: (i32, u32, u32)) -> i64 {
    days_from_civil(b) - days_from_civil(a)
}

/// The Gregorian date `n` days after `d`.
pub fn add_days(d: (i32, u32, u32), n: i64) -> (i32, u32, u32) {
    civil_from_days(days_from_civil(d) + n)
}

fn days_from_civil((y, m, d): (i32, u32, u32)) -> i64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400) as i32 + i32::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(month: u8, adhik: bool, paksha: u8, tip: u8, vs: i32, shaka: i32) -> DayRecord {
        let limb = crate::LimbRecord { index: 1, ends: 0 };
        DayRecord {
            date: "2025-01-01".into(),
            weekday: 3,
            sunrise: 420,
            sunset: 1060,
            next_sunrise: 1860,
            moonrise: None,
            moonset: None,
            sunrise_c: None,
            sunset_c: None,
            next_sunrise_c: None,
            moonrise_c: None,
            moonset_c: None,
            tithi: limb,
            nakshatra: limb,
            rashi: None,
            yoga: limb,
            karana: limb,
            month,
            adhik,
            paksha,
            tithi_in_paksha: tip,
            vikram_samvat: vs,
            shaka,
            utc_offset: 330,
            festivals: vec![],
            polar: None,
            eclipses: vec![],
        }
    }

    #[test]
    fn purnimanta_moves_krishna_paksha() {
        let k = rec(12, false, 1, 3, 2081, 1946);
        assert_eq!(month_label(&k, MonthSystem::Amanta).number, 12);
        assert_eq!(month_label(&k, MonthSystem::Purnimanta).number, 1);
        let s = rec(12, false, 0, 3, 2081, 1946);
        assert_eq!(month_label(&s, MonthSystem::Purnimanta).number, 12);
        let a = rec(6, true, 1, 3, 2080, 1945);
        assert_eq!(
            month_label(&a, MonthSystem::Purnimanta),
            MonthLabel {
                number: 6,
                adhik: true
            }
        );
    }

    #[test]
    fn eras_agree_with_published_years() {
        // Chaitra 2025 (Gudi Padwa 2025-03-30): VS 2082 (Chaitradi) / 2081 (Gujarati), Shaka 1947, Kali 5126.
        let r = rec(1, false, 0, 1, 2081, 1947);
        assert_eq!(era_year(&r, Era::VikramChaitradi), 2082);
        assert_eq!(era_year(&r, Era::VikramKartikadi), 2081);
        assert_eq!(era_year(&r, Era::KaliYuga), 5126);
        // Margashirsha 2025: both Vikram counts say 2082.
        let m = rec(9, false, 0, 5, 2082, 1947);
        assert_eq!(era_year(&m, Era::VikramChaitradi), 2082);
    }

    #[test]
    fn samvatsara_cycle() {
        assert_eq!(samvatsara_id(samvatsara(1947)), "vishvavasu");
        assert_eq!(samvatsara_id(samvatsara(1946)), "krodhi");
        assert_eq!(samvatsara_id(samvatsara(1948)), "parabhava");
        assert_eq!(samvatsara(1947 + 60), samvatsara(1947));
        assert_eq!(samvatsara_id(60), "akshaya");
        assert_eq!(samvatsara(1947 + 21), samvatsara(1947 + 21 - 60));
    }

    #[test]
    fn solar_rules() {
        let c = |minute, sunrise, sunset| SankrantiContext {
            minute,
            sunrise,
            sunset,
        };
        // Tamil: before sunset same day, after sunset next day.
        assert_eq!(SolarSystem::Tamil.start_offset_days(c(300, 360, 1100)), 0);
        assert_eq!(SolarSystem::Tamil.start_offset_days(c(1300, 360, 1100)), 1);
        // Malayalam: Aparahna ends at sunrise + 3/5 of daytime (360 + 444 = 804).
        assert_eq!(
            SolarSystem::Malayalam.start_offset_days(c(800, 360, 1100)),
            0
        );
        assert_eq!(
            SolarSystem::Malayalam.start_offset_days(c(810, 360, 1100)),
            1
        );
        assert_eq!(SolarSystem::Bengali.start_offset_days(c(200, 360, 1100)), 1);
    }

    #[test]
    fn civil_day_arithmetic() {
        assert_eq!(add_days((2024, 2, 28), 2), (2024, 3, 1));
        assert_eq!(add_days((2025, 12, 31), 1), (2026, 1, 1));
        assert_eq!(days_between((2025, 4, 14), (2026, 4, 14)), 365);
    }

    #[test]
    fn solar_locate_and_era() {
        let months = SolarMonths {
            system: SolarSystem::Bengali,
            starts: vec![
                SolarMonthStart {
                    month: 12,
                    date: (2025, 3, 15),
                },
                SolarMonthStart {
                    month: 1,
                    date: (2025, 4, 15),
                },
                SolarMonthStart {
                    month: 2,
                    date: (2025, 5, 15),
                },
            ],
        };
        assert_eq!(months.locate((2025, 4, 15)), Some((1, 1)));
        assert_eq!(months.locate((2025, 5, 1)), Some((1, 17)));
        assert_eq!(months.era_year((2025, 4, 14)), Some(1431));
        assert_eq!(months.era_year((2025, 4, 15)), Some(1432));
    }
}
