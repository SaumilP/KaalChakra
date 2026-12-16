//! Shared data schema for KalaChakra: what the generator writes and the web app, widgets and API
//! consumers read. Times are whole minutes since local midnight of the record's date (they can exceed
//! 1440 for events after midnight). The crate has no astronomy dependencies.

pub mod muhurat;

use serde::{Deserialize, Serialize};

/// A limb (tithi, nakshatra, yoga or karana) prevailing at sunrise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimbRecord {
    /// 1-based index (tithi 1..=30, nakshatra 1..=27, yoga 1..=27, karana 1..=60).
    pub index: u8,
    /// Minutes since local midnight when this limb ends.
    pub ends: i32,
}

/// Everything shown for one civil day at one place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayRecord {
    /// ISO date, `YYYY-MM-DD`.
    pub date: String,
    /// 0 = Sunday .. 6 = Saturday.
    pub weekday: u8,
    /// Sunrise, minutes since local midnight.
    pub sunrise: i32,
    /// Sunset, minutes since local midnight.
    pub sunset: i32,
    /// Next day's sunrise, minutes since this date's local midnight.
    pub next_sunrise: i32,
    /// Moonrise, if the Moon rises that civil day.
    pub moonrise: Option<i32>,
    /// Moonset after that moonrise.
    pub moonset: Option<i32>,
    /// Tithi at sunrise.
    pub tithi: LimbRecord,
    /// Nakshatra at sunrise.
    pub nakshatra: LimbRecord,
    /// Yoga at sunrise.
    pub yoga: LimbRecord,
    /// Karana at sunrise.
    pub karana: LimbRecord,
    /// Amanta month 1 (Chaitra) ..= 12 (Phalguna).
    pub month: u8,
    /// True if the month is Adhik.
    pub adhik: bool,
    /// 0 = Shukla, 1 = Krishna.
    pub paksha: u8,
    /// Tithi within its paksha, 1..=15.
    pub tithi_in_paksha: u8,
    /// Gujarati Vikram Samvat.
    pub vikram_samvat: i32,
    /// Shaka Samvat.
    pub shaka: i32,
    /// Ids of the festivals and vrats observed on this day (see `FestivalInfo`).
    pub festivals: Vec<String>,
}

/// One calendar year of data for one city.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YearData {
    /// Schema version, bumped on breaking changes.
    pub schema: u32,
    /// City id, e.g. `ahmedabad`.
    pub city: String,
    /// Gregorian year.
    pub year: i32,
    /// Local time zone offset east of UTC, in minutes.
    pub tz_minutes: i32,
    /// One record per civil day.
    pub days: Vec<DayRecord>,
}

/// Current schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// A city with the data needed to compute its Panchang.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct City {
    /// URL-safe id.
    pub id: &'static str,
    /// Gujarati name.
    pub name_gu: &'static str,
    /// English name.
    pub name_en: &'static str,
    /// Degrees east.
    pub longitude: f64,
    /// Degrees north.
    pub latitude: f64,
    /// Metres above sea level.
    pub altitude: f64,
    /// Hours east of UTC (fixed; all bundled cities observe IST).
    pub utc_offset_hours: f64,
}

/// Cities bundled in v1. All are in India (IST, no daylight saving).
pub const CITIES: [City; 8] = [
    City {
        id: "ahmedabad",
        name_gu: "અમદાવાદ",
        name_en: "Ahmedabad",
        longitude: 72.5714,
        latitude: 23.0225,
        altitude: 49.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "vadodara",
        name_gu: "વડોદરા",
        name_en: "Vadodara",
        longitude: 73.1812,
        latitude: 22.3072,
        altitude: 39.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "surat",
        name_gu: "સુરત",
        name_en: "Surat",
        longitude: 72.8311,
        latitude: 21.1702,
        altitude: 13.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "rajkot",
        name_gu: "રાજકોટ",
        name_en: "Rajkot",
        longitude: 70.8022,
        latitude: 22.3039,
        altitude: 128.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "bhavnagar",
        name_gu: "ભાવનગર",
        name_en: "Bhavnagar",
        longitude: 72.1519,
        latitude: 21.7645,
        altitude: 24.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "gandhinagar",
        name_gu: "ગાંધીનગર",
        name_en: "Gandhinagar",
        longitude: 72.6369,
        latitude: 23.2156,
        altitude: 81.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "mumbai",
        name_gu: "મુંબઈ",
        name_en: "Mumbai",
        longitude: 72.8777,
        latitude: 19.0760,
        altitude: 14.0,
        utc_offset_hours: 5.5,
    },
    City {
        id: "delhi",
        name_gu: "દિલ્હી",
        name_en: "Delhi",
        longitude: 77.2090,
        latitude: 28.6139,
        altitude: 216.0,
        utc_offset_hours: 5.5,
    },
];

/// Look up a bundled city by id.
pub fn city(id: &str) -> Option<&'static City> {
    CITIES.iter().find(|c| c.id == id)
}

/// First and last Gregorian year covered by the bundled data.
pub const FIRST_YEAR: i32 = 2016;
/// Last Gregorian year covered by the bundled data.
pub const LAST_YEAR: i32 = 2036;

/// Catalogue entry for a festival or vrat (written once as `festivals.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FestivalInfo {
    /// Stable id, e.g. `diwali`.
    pub id: String,
    /// Gujarati name.
    pub name_gu: String,
    /// English name.
    pub name_en: String,
    /// Tradition and kind tags: `hindu`, `gujarati`, `jain`, `vrat`, `holiday`, ...
    pub tags: Vec<String>,
}

/// Minutes since local midnight for a Julian Day (UT), rounded to the nearest minute.
pub fn minutes_since_local_midnight(jd_ut: f64, local_midnight_jd_ut: f64) -> i32 {
    ((jd_ut - local_midnight_jd_ut) * 1440.0).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cities_have_unique_ids_and_exist() {
        let mut ids: Vec<_> = CITIES.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CITIES.len());
        assert!(city("ahmedabad").is_some() && city("nowhere").is_none());
    }

    #[test]
    fn minutes_rounding() {
        assert_eq!(
            minutes_since_local_midnight(0.5 + 1.0 / 1440.0 * 0.4, 0.0),
            720
        );
    }
}
