//! Shared data schema for KaalChakra: what the generator writes and the web app, widgets and API
//! consumers read. Times are whole minutes since local midnight of the record's date (they can exceed
//! 1440 for events after midnight). The crate has no astronomy dependencies.

pub mod content;
pub mod muhurat;
pub mod profile;
pub mod regional;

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
    /// Sunrise of the Sun's disc centre, minutes since local midnight (the "centre" convention; `sunrise` is the
    /// upper edge). Absent in files written before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunrise_c: Option<i32>,
    /// Sunset of the Sun's disc centre, minutes since local midnight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunset_c: Option<i32>,
    /// Next day's sunrise of the Sun's disc centre, minutes since this date's local midnight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_sunrise_c: Option<i32>,
    /// Moonrise of the Moon's disc centre, minutes since local midnight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moonrise_c: Option<i32>,
    /// Moonset of the Moon's disc centre, minutes since local midnight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moonset_c: Option<i32>,
    /// Tithi at sunrise.
    pub tithi: LimbRecord,
    /// Nakshatra at sunrise.
    pub nakshatra: LimbRecord,
    /// Moon sign (janma rashi) at sunrise, 1 = Mesha .. 12 = Meena; `ends` is when the Moon enters the next sign.
    /// Absent in files written before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rashi: Option<LimbRecord>,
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
    /// Local time zone offset east of UTC on this day, in minutes (includes daylight saving).
    #[serde(default)]
    pub utc_offset: i32,
    /// Ids of the festivals and vrats observed on this day (see `FestivalInfo`).
    pub festivals: Vec<String>,
    /// `midnight_sun` or `polar_night` when the Sun neither rises nor sets; sunrise, sunset and the limbs
    /// then use nominal 06:00 and 18:00 local mean solar time and must not be shown as real sunrise or sunset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polar: Option<String>,
    /// Eclipses whose greatest phase (as seen here, or globally if not visible) falls on this day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eclipses: Vec<EclipseRecord>,
}

/// A solar or lunar eclipse on a day. Times are wall-clock minutes since the midnight that starts this
/// day's date, and can be negative (Sutak starting the evening before) or above 1440.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EclipseRecord {
    /// `solar` or `lunar`.
    pub kind: String,
    /// Global type: `total`, `annular`, `hybrid`, `partial` or `penumbral`.
    #[serde(rename = "type")]
    pub typ: String,
    /// True if any phase can be seen from the city (Sun or Moon above the horizon).
    pub visible: bool,
    /// Greatest eclipse (as seen from the city when visible, otherwise globally).
    pub max: i32,
    /// First visible contact; visible eclipses only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<i32>,
    /// Last visible contact; visible eclipses only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<i32>,
    /// What the city sees: `total`, `annular`, `partial` or `penumbral`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_type: Option<String>,
    /// Magnitude at greatest eclipse from the city (umbral for lunar), three decimals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnitude: Option<f64>,
    /// Share of the Sun's disc covered, solar eclipses only, three decimals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obscuration: Option<f64>,
    /// Start of Sutak (12 hours before a solar and 9 before a lunar eclipse); it ends at `end`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sutak_start: Option<i32>,
}

impl DayRecord {
    /// This day with the disc-centre times (`sunrise_c` and friends) in place of the upper-edge ones, where the file
    /// carries them. Used by the "centre of the Sun's disc" display option; limbs and dates are untouched.
    pub fn with_disc_centre(mut self) -> DayRecord {
        if self.polar.is_none() {
            self.sunrise = self.sunrise_c.unwrap_or(self.sunrise);
            self.sunset = self.sunset_c.unwrap_or(self.sunset);
            self.next_sunrise = self.next_sunrise_c.unwrap_or(self.next_sunrise);
        }
        self.moonrise = self.moonrise_c.or(self.moonrise);
        self.moonset = self.moonset_c.or(self.moonset);
        self
    }
}

impl YearData {
    /// Every day with the disc-centre times in place of the upper-edge ones (see [`DayRecord::with_disc_centre`]).
    pub fn with_disc_centre(mut self) -> YearData {
        self.days = self
            .days
            .into_iter()
            .map(DayRecord::with_disc_centre)
            .collect();
        self
    }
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
    /// IANA time zone name of the city.
    pub tz: String,
    /// One record per civil day.
    pub days: Vec<DayRecord>,
}

/// One calendar month of one city (`api/v1/{city}/{year}/{MM}.json`): the same day records as the year file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonthData {
    /// Schema version, same as [`YearData::schema`].
    pub schema: u32,
    /// City id.
    pub city: String,
    /// Gregorian year.
    pub year: i32,
    /// Gregorian month, 1..=12.
    pub month: u32,
    /// IANA time zone name of the city.
    pub tz: String,
    /// One record per civil day of the month.
    pub days: Vec<DayRecord>,
}

/// `api/v1/{city}/today.json`: the day the site was built plus the days after it, for widgets and bots.
/// Static hosting cannot know "today" per request, so clients pick the record whose `date` matches their
/// local date and fall back to the year file when it is missing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TodayData {
    /// Schema version.
    pub schema: u32,
    /// City id.
    pub city: String,
    /// IANA time zone name of the city.
    pub tz: String,
    /// ISO date (city-local) the file was built for; `days[0].date` equals it.
    pub generated_for: String,
    /// The build day and up to six following days.
    pub days: Vec<DayRecord>,
}

/// One entry of `api/v1/{city}/next-festivals.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpcomingFestival {
    /// ISO date.
    pub date: String,
    /// Whole days from `generated_for` (0 = that day).
    pub days_away: u32,
    /// 0 = Sunday .. 6 = Saturday.
    pub weekday: u8,
    /// Festival id, see `festivals.json`.
    pub id: String,
    /// Gujarati name.
    pub name_gu: String,
    /// English name.
    pub name_en: String,
    /// Names in the other interface languages by language code (optional; machine drafts).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub names: std::collections::BTreeMap<String, String>,
    /// Tradition tags (`hindu`, `gujarati`, `jain`, `vrat`, `holiday`).
    pub tags: Vec<String>,
    /// Tithi index at sunrise, 1..=30.
    pub tithi: u8,
    /// Amanta month 1..=12.
    pub month: u8,
    /// 0 = Shukla, 1 = Krishna.
    pub paksha: u8,
}

/// `api/v1/{city}/next-festivals.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NextFestivals {
    /// Schema version.
    pub schema: u32,
    /// City id.
    pub city: String,
    /// ISO date (city-local) the list starts from.
    pub generated_for: String,
    /// The next festival days in date order.
    pub festivals: Vec<UpcomingFestival>,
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
    /// Region group: `gujarat`, `maharashtra`, `india`, `uk`, `europe`, `usa`, `canada`, `africa`, `gulf`
    /// or `asia_pacific`.
    pub group: &'static str,
    /// Degrees east.
    pub longitude: f64,
    /// Degrees north.
    pub latitude: f64,
    /// Metres above sea level.
    pub altitude: f64,
    /// IANA time zone name, e.g. `Asia/Kolkata`. Daylight saving is applied per day by the generator.
    pub tz: &'static str,
}

/// Cities bundled in v1: Gujarat, Maharashtra and other Indian cities, plus the main Gujarati diaspora
/// centres (UK, Europe, USA, Canada, Africa, Gulf, Asia-Pacific).
pub const CITIES: [City; 64] = [
    City {
        id: "ahmedabad",
        name_gu: "અમદાવાદ",
        name_en: "Ahmedabad",
        group: "gujarat",
        longitude: 72.5714,
        latitude: 23.0225,
        altitude: 49.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "vadodara",
        name_gu: "વડોદરા",
        name_en: "Vadodara",
        group: "gujarat",
        longitude: 73.1812,
        latitude: 22.3072,
        altitude: 39.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "surat",
        name_gu: "સુરત",
        name_en: "Surat",
        group: "gujarat",
        longitude: 72.8311,
        latitude: 21.1702,
        altitude: 13.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "rajkot",
        name_gu: "રાજકોટ",
        name_en: "Rajkot",
        group: "gujarat",
        longitude: 70.8022,
        latitude: 22.3039,
        altitude: 128.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "bhavnagar",
        name_gu: "ભાવનગર",
        name_en: "Bhavnagar",
        group: "gujarat",
        longitude: 72.1519,
        latitude: 21.7645,
        altitude: 24.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "gandhinagar",
        name_gu: "ગાંધીનગર",
        name_en: "Gandhinagar",
        group: "gujarat",
        longitude: 72.6369,
        latitude: 23.2156,
        altitude: 81.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "jamnagar",
        name_gu: "જામનગર",
        name_en: "Jamnagar",
        group: "gujarat",
        longitude: 70.0577,
        latitude: 22.4707,
        altitude: 14.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "junagadh",
        name_gu: "જૂનાગઢ",
        name_en: "Junagadh",
        group: "gujarat",
        longitude: 70.4579,
        latitude: 21.5222,
        altitude: 107.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "bhuj",
        name_gu: "ભુજ",
        name_en: "Bhuj",
        group: "gujarat",
        longitude: 69.6669,
        latitude: 23.242,
        altitude: 110.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "anand",
        name_gu: "આણંદ",
        name_en: "Anand",
        group: "gujarat",
        longitude: 72.9289,
        latitude: 22.5645,
        altitude: 45.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "mehsana",
        name_gu: "મહેસાણા",
        name_en: "Mehsana",
        group: "gujarat",
        longitude: 72.3693,
        latitude: 23.588,
        altitude: 81.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "navsari",
        name_gu: "નવસારી",
        name_en: "Navsari",
        group: "gujarat",
        longitude: 72.952,
        latitude: 20.9467,
        altitude: 10.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "porbandar",
        name_gu: "પોરબંદર",
        name_en: "Porbandar",
        group: "gujarat",
        longitude: 69.6293,
        latitude: 21.6417,
        altitude: 6.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "palanpur",
        name_gu: "પાલનપુર",
        name_en: "Palanpur",
        group: "gujarat",
        longitude: 72.4381,
        latitude: 24.1725,
        altitude: 175.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "bharuch",
        name_gu: "ભરૂચ",
        name_en: "Bharuch",
        group: "gujarat",
        longitude: 72.9959,
        latitude: 21.7051,
        altitude: 15.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "morbi",
        name_gu: "મોરબી",
        name_en: "Morbi",
        group: "gujarat",
        longitude: 70.8378,
        latitude: 22.8173,
        altitude: 30.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "nadiad",
        name_gu: "નડિયાદ",
        name_en: "Nadiad",
        group: "gujarat",
        longitude: 72.8634,
        latitude: 22.6916,
        altitude: 35.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "valsad",
        name_gu: "વલસાડ",
        name_en: "Valsad",
        group: "gujarat",
        longitude: 72.9342,
        latitude: 20.5992,
        altitude: 20.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "mumbai",
        name_gu: "મુંબઈ",
        name_en: "Mumbai",
        group: "maharashtra",
        longitude: 72.8777,
        latitude: 19.076,
        altitude: 14.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "pune",
        name_gu: "પુણે",
        name_en: "Pune",
        group: "maharashtra",
        longitude: 73.8567,
        latitude: 18.5204,
        altitude: 560.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "thane",
        name_gu: "થાણે",
        name_en: "Thane",
        group: "maharashtra",
        longitude: 72.9781,
        latitude: 19.2183,
        altitude: 10.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "nashik",
        name_gu: "નાશિક",
        name_en: "Nashik",
        group: "maharashtra",
        longitude: 73.7898,
        latitude: 19.9975,
        altitude: 565.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "nagpur",
        name_gu: "નાગપુર",
        name_en: "Nagpur",
        group: "maharashtra",
        longitude: 79.0882,
        latitude: 21.1458,
        altitude: 310.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "delhi",
        name_gu: "દિલ્હી",
        name_en: "Delhi",
        group: "india",
        longitude: 77.209,
        latitude: 28.6139,
        altitude: 216.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "bengaluru",
        name_gu: "બેંગલુરુ",
        name_en: "Bengaluru",
        group: "india",
        longitude: 77.5946,
        latitude: 12.9716,
        altitude: 920.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "hyderabad",
        name_gu: "હૈદરાબાદ",
        name_en: "Hyderabad",
        group: "india",
        longitude: 78.4867,
        latitude: 17.385,
        altitude: 542.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "chennai",
        name_gu: "ચેન્નઈ",
        name_en: "Chennai",
        group: "india",
        longitude: 80.2707,
        latitude: 13.0827,
        altitude: 6.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "kolkata",
        name_gu: "કોલકાતા",
        name_en: "Kolkata",
        group: "india",
        longitude: 88.3639,
        latitude: 22.5726,
        altitude: 9.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "jaipur",
        name_gu: "જયપુર",
        name_en: "Jaipur",
        group: "india",
        longitude: 75.7873,
        latitude: 26.9124,
        altitude: 431.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "udaipur",
        name_gu: "ઉદયપુર",
        name_en: "Udaipur",
        group: "india",
        longitude: 73.7125,
        latitude: 24.5854,
        altitude: 598.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "indore",
        name_gu: "ઇન્દોર",
        name_en: "Indore",
        group: "india",
        longitude: 75.8577,
        latitude: 22.7196,
        altitude: 553.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "bhopal",
        name_gu: "ભોપાલ",
        name_en: "Bhopal",
        group: "india",
        longitude: 77.4126,
        latitude: 23.2599,
        altitude: 527.0,
        tz: "Asia/Kolkata",
    },
    City {
        id: "london",
        name_gu: "લંડન",
        name_en: "London",
        group: "uk",
        longitude: -0.1278,
        latitude: 51.5074,
        altitude: 11.0,
        tz: "Europe/London",
    },
    City {
        id: "leicester",
        name_gu: "લેસ્ટર",
        name_en: "Leicester",
        group: "uk",
        longitude: -1.1398,
        latitude: 52.6369,
        altitude: 70.0,
        tz: "Europe/London",
    },
    City {
        id: "birmingham",
        name_gu: "બર્મિંગહામ",
        name_en: "Birmingham",
        group: "uk",
        longitude: -1.8904,
        latitude: 52.4862,
        altitude: 140.0,
        tz: "Europe/London",
    },
    City {
        id: "antwerp",
        name_gu: "એન્ટવર્પ",
        name_en: "Antwerp",
        group: "europe",
        longitude: 4.4025,
        latitude: 51.2194,
        altitude: 8.0,
        tz: "Europe/Brussels",
    },
    City {
        id: "new_york",
        name_gu: "ન્યૂયોર્ક",
        name_en: "New York",
        group: "usa",
        longitude: -74.006,
        latitude: 40.7128,
        altitude: 10.0,
        tz: "America/New_York",
    },
    City {
        id: "edison",
        name_gu: "એડિસન (ન્યૂ જર્સી)",
        name_en: "Edison, NJ",
        group: "usa",
        longitude: -74.4121,
        latitude: 40.5187,
        altitude: 20.0,
        tz: "America/New_York",
    },
    City {
        id: "atlanta",
        name_gu: "એટલાન્ટા",
        name_en: "Atlanta",
        group: "usa",
        longitude: -84.388,
        latitude: 33.749,
        altitude: 320.0,
        tz: "America/New_York",
    },
    City {
        id: "chicago",
        name_gu: "શિકાગો",
        name_en: "Chicago",
        group: "usa",
        longitude: -87.6298,
        latitude: 41.8781,
        altitude: 181.0,
        tz: "America/Chicago",
    },
    City {
        id: "houston",
        name_gu: "હ્યુસ્ટન",
        name_en: "Houston",
        group: "usa",
        longitude: -95.3698,
        latitude: 29.7604,
        altitude: 15.0,
        tz: "America/Chicago",
    },
    City {
        id: "dallas",
        name_gu: "ડલાસ",
        name_en: "Dallas",
        group: "usa",
        longitude: -96.797,
        latitude: 32.7767,
        altitude: 131.0,
        tz: "America/Chicago",
    },
    City {
        id: "los_angeles",
        name_gu: "લોસ એન્જલસ",
        name_en: "Los Angeles",
        group: "usa",
        longitude: -118.2437,
        latitude: 34.0522,
        altitude: 90.0,
        tz: "America/Los_Angeles",
    },
    City {
        id: "fremont",
        name_gu: "ફ્રેમોન્ટ (બે એરિયા)",
        name_en: "Fremont, CA",
        group: "usa",
        longitude: -121.9886,
        latitude: 37.5485,
        altitude: 15.0,
        tz: "America/Los_Angeles",
    },
    City {
        id: "toronto",
        name_gu: "ટોરોન્ટો",
        name_en: "Toronto",
        group: "canada",
        longitude: -79.3832,
        latitude: 43.6532,
        altitude: 76.0,
        tz: "America/Toronto",
    },
    City {
        id: "vancouver",
        name_gu: "વૅન્કુવર",
        name_en: "Vancouver",
        group: "canada",
        longitude: -123.1207,
        latitude: 49.2827,
        altitude: 70.0,
        tz: "America/Vancouver",
    },
    City {
        id: "nairobi",
        name_gu: "નૈરોબી",
        name_en: "Nairobi",
        group: "africa",
        longitude: 36.8219,
        latitude: -1.2921,
        altitude: 1795.0,
        tz: "Africa/Nairobi",
    },
    City {
        id: "mombasa",
        name_gu: "મોમ્બાસા",
        name_en: "Mombasa",
        group: "africa",
        longitude: 39.6682,
        latitude: -4.0435,
        altitude: 17.0,
        tz: "Africa/Nairobi",
    },
    City {
        id: "kampala",
        name_gu: "કમ્પાલા",
        name_en: "Kampala",
        group: "africa",
        longitude: 32.5825,
        latitude: 0.3476,
        altitude: 1190.0,
        tz: "Africa/Kampala",
    },
    City {
        id: "dar_es_salaam",
        name_gu: "દાર એસ સલામ",
        name_en: "Dar es Salaam",
        group: "africa",
        longitude: 39.2083,
        latitude: -6.7924,
        altitude: 10.0,
        tz: "Africa/Dar_es_Salaam",
    },
    City {
        id: "lusaka",
        name_gu: "લુસાકા",
        name_en: "Lusaka",
        group: "africa",
        longitude: 28.3228,
        latitude: -15.3875,
        altitude: 1279.0,
        tz: "Africa/Lusaka",
    },
    City {
        id: "johannesburg",
        name_gu: "જોહાનિસબર્ગ",
        name_en: "Johannesburg",
        group: "africa",
        longitude: 28.0473,
        latitude: -26.2041,
        altitude: 1753.0,
        tz: "Africa/Johannesburg",
    },
    City {
        id: "durban",
        name_gu: "ડર્બન",
        name_en: "Durban",
        group: "africa",
        longitude: 31.0218,
        latitude: -29.8587,
        altitude: 8.0,
        tz: "Africa/Johannesburg",
    },
    City {
        id: "port_louis",
        name_gu: "પોર્ટ લૂઇ (મોરિશિયસ)",
        name_en: "Port Louis, Mauritius",
        group: "africa",
        longitude: 57.5012,
        latitude: -20.1609,
        altitude: 10.0,
        tz: "Indian/Mauritius",
    },
    City {
        id: "dubai",
        name_gu: "દુબઈ",
        name_en: "Dubai",
        group: "gulf",
        longitude: 55.2708,
        latitude: 25.2048,
        altitude: 5.0,
        tz: "Asia/Dubai",
    },
    City {
        id: "muscat",
        name_gu: "મસ્કત",
        name_en: "Muscat",
        group: "gulf",
        longitude: 58.3829,
        latitude: 23.588,
        altitude: 10.0,
        tz: "Asia/Muscat",
    },
    City {
        id: "singapore",
        name_gu: "સિંગાપોર",
        name_en: "Singapore",
        group: "asia_pacific",
        longitude: 103.8198,
        latitude: 1.3521,
        altitude: 15.0,
        tz: "Asia/Singapore",
    },
    City {
        id: "kuala_lumpur",
        name_gu: "કુઆલાલંપુર",
        name_en: "Kuala Lumpur",
        group: "asia_pacific",
        longitude: 101.6869,
        latitude: 3.139,
        altitude: 50.0,
        tz: "Asia/Kuala_Lumpur",
    },
    City {
        id: "hong_kong",
        name_gu: "હોંગકોંગ",
        name_en: "Hong Kong",
        group: "asia_pacific",
        longitude: 114.1694,
        latitude: 22.3193,
        altitude: 30.0,
        tz: "Asia/Hong_Kong",
    },
    City {
        id: "sydney",
        name_gu: "સિડની",
        name_en: "Sydney",
        group: "asia_pacific",
        longitude: 151.2093,
        latitude: -33.8688,
        altitude: 58.0,
        tz: "Australia/Sydney",
    },
    City {
        id: "melbourne",
        name_gu: "મેલ્બોર્ન",
        name_en: "Melbourne",
        group: "asia_pacific",
        longitude: 144.9631,
        latitude: -37.8136,
        altitude: 31.0,
        tz: "Australia/Melbourne",
    },
    City {
        id: "perth",
        name_gu: "પર્થ",
        name_en: "Perth",
        group: "asia_pacific",
        longitude: 115.8605,
        latitude: -31.9505,
        altitude: 25.0,
        tz: "Australia/Perth",
    },
    City {
        id: "auckland",
        name_gu: "ઓકલૅન્ડ",
        name_en: "Auckland",
        group: "asia_pacific",
        longitude: 174.7645,
        latitude: -36.8509,
        altitude: 20.0,
        tz: "Pacific/Auckland",
    },
    City {
        id: "suva",
        name_gu: "સુવા (ફિજી)",
        name_en: "Suva, Fiji",
        group: "asia_pacific",
        longitude: 178.4419,
        latitude: -18.1416,
        altitude: 6.0,
        tz: "Pacific/Fiji",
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
    /// Tradition and kind tags: `hindu`, `gujarati`, `jain`, `jain-shwetambar`, `jain-digambar`, `vrat`,
    /// `holiday`, ...
    pub tags: Vec<String>,
    /// Short Gujarati description (optional, additive field; absent when empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub desc_gu: String,
    /// Short English description (optional, additive field; absent when empty).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub desc_en: String,
    /// True while the Gujarati wording still awaits review by the owner or family.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_review: bool,
    /// Names in the other interface languages, keyed by language code (`hi`, `mr`, `ta`, `te`, `kn`, `ml`,
    /// `bn`). Optional and additive; all of them are machine drafts awaiting a native reader.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub names: std::collections::BTreeMap<String, String>,
}

impl FestivalInfo {
    /// Name in the language with BCP 47 code `lang`: Gujarati and English from their own fields, other
    /// languages from [`names`](Self::names), falling back to English when no translation exists.
    pub fn name(&self, lang: &str) -> &str {
        match lang {
            "gu" => &self.name_gu,
            "en" => &self.name_en,
            _ => self.names.get(lang).unwrap_or(&self.name_en),
        }
    }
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
