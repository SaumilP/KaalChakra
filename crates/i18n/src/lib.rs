//! Names and numerals for the Panchang in Gujarati and English.
//!
//! Gujarati names follow common Gujarati almanac usage (for example Sud/Vad for the two pakshas and
//! Aaso, Kartak, Magshar for months). Another language is added by extending [`Lang`] and the tables.
//! A native Gujarati reader should review these tables (see docs/REVIEW.md).

pub mod web;

/// Interface language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    /// Gujarati (default).
    Gu,
    /// English.
    En,
}

impl Lang {
    /// Parse a language code (`gu`, `en`); anything else gives Gujarati.
    pub fn from_code(code: &str) -> Lang {
        if code.eq_ignore_ascii_case("en") {
            Lang::En
        } else {
            Lang::Gu
        }
    }

    /// The language code.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Gu => "gu",
            Lang::En => "en",
        }
    }
}

const GUJARATI_DIGITS: [char; 10] = ['૦', '૧', '૨', '૩', '૪', '૫', '૬', '૭', '૮', '૯'];

/// Replace ASCII digits in `s` with Gujarati digits.
pub fn to_gujarati_digits(s: &str) -> String {
    s.chars()
        .map(|c| c.to_digit(10).map_or(c, |d| GUJARATI_DIGITS[d as usize]))
        .collect()
}

/// Format a number in the language's digits.
pub fn number(lang: Lang, n: i64) -> String {
    match lang {
        Lang::Gu => to_gujarati_digits(&n.to_string()),
        Lang::En => n.to_string(),
    }
}

fn pick(lang: Lang, gu: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Gu => gu,
        Lang::En => en,
    }
}

const TITHI_GU: [&str; 15] = [
    "એકમ",
    "બીજ",
    "ત્રીજ",
    "ચોથ",
    "પાંચમ",
    "છઠ",
    "સાતમ",
    "આઠમ",
    "નોમ",
    "દશમ",
    "અગિયારસ",
    "બારસ",
    "તેરસ",
    "ચૌદસ",
    "પૂનમ",
];
const TITHI_EN: [&str; 15] = [
    "Pratipada",
    "Dwitiya",
    "Tritiya",
    "Chaturthi",
    "Panchami",
    "Shashthi",
    "Saptami",
    "Ashtami",
    "Navami",
    "Dashami",
    "Ekadashi",
    "Dwadashi",
    "Trayodashi",
    "Chaturdashi",
    "Purnima",
];

/// Name of tithi `index` (1..=30). Tithi 30 is Amavasya; 15 is Purnima.
pub fn tithi(lang: Lang, index: u8) -> &'static str {
    if index == 30 {
        return pick(lang, "અમાસ", "Amavasya");
    }
    let i = ((index.clamp(1, 30) - 1) % 15) as usize;
    pick(lang, TITHI_GU[i], TITHI_EN[i])
}

/// Name of a paksha: `shukla` true for the waxing half (Sud), false for the waning half (Vad).
pub fn paksha(lang: Lang, shukla: bool) -> &'static str {
    match (lang, shukla) {
        (Lang::Gu, true) => "સુદ",
        (Lang::Gu, false) => "વદ",
        (Lang::En, true) => "Shukla",
        (Lang::En, false) => "Krishna",
    }
}

const NAKSHATRA_GU: [&str; 27] = [
    "અશ્વિની",
    "ભરણી",
    "કૃત્તિકા",
    "રોહિણી",
    "મૃગશીર્ષ",
    "આર્દ્રા",
    "પુનર્વસુ",
    "પુષ્ય",
    "આશ્લેષા",
    "મઘા",
    "પૂર્વા ફાલ્ગુની",
    "ઉત્તરા ફાલ્ગુની",
    "હસ્ત",
    "ચિત્રા",
    "સ્વાતિ",
    "વિશાખા",
    "અનુરાધા",
    "જ્યેષ્ઠા",
    "મૂળ",
    "પૂર્વાષાઢા",
    "ઉત્તરાષાઢા",
    "શ્રવણ",
    "ધનિષ્ઠા",
    "શતભિષા",
    "પૂર્વાભાદ્રપદ",
    "ઉત્તરાભાદ્રપદ",
    "રેવતી",
];
const NAKSHATRA_EN: [&str; 27] = [
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashlesha",
    "Magha",
    "Purva Phalguni",
    "Uttara Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyeshtha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Shravana",
    "Dhanishta",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
];

/// Name of nakshatra `index` (1..=27).
pub fn nakshatra(lang: Lang, index: u8) -> &'static str {
    let i = (index.clamp(1, 27) - 1) as usize;
    pick(lang, NAKSHATRA_GU[i], NAKSHATRA_EN[i])
}

const YOGA_GU: [&str; 27] = [
    "વિષ્કુંભ",
    "પ્રીતિ",
    "આયુષ્માન",
    "સૌભાગ્ય",
    "શોભન",
    "અતિગંડ",
    "સુકર્મા",
    "ધૃતિ",
    "શૂલ",
    "ગંડ",
    "વૃદ્ધિ",
    "ધ્રુવ",
    "વ્યાઘાત",
    "હર્ષણ",
    "વજ્ર",
    "સિદ્ધિ",
    "વ્યતીપાત",
    "વરીયાન",
    "પરિઘ",
    "શિવ",
    "સિદ્ધ",
    "સાધ્ય",
    "શુભ",
    "શુક્લ",
    "બ્રહ્મ",
    "ઐન્દ્ર",
    "વૈધૃતિ",
];
const YOGA_EN: [&str; 27] = [
    "Vishkambha",
    "Priti",
    "Ayushman",
    "Saubhagya",
    "Shobhana",
    "Atiganda",
    "Sukarma",
    "Dhriti",
    "Shula",
    "Ganda",
    "Vriddhi",
    "Dhruva",
    "Vyaghata",
    "Harshana",
    "Vajra",
    "Siddhi",
    "Vyatipata",
    "Variyan",
    "Parigha",
    "Shiva",
    "Siddha",
    "Sadhya",
    "Shubha",
    "Shukla",
    "Brahma",
    "Indra",
    "Vaidhriti",
];

/// Name of yoga `index` (1..=27).
pub fn yoga(lang: Lang, index: u8) -> &'static str {
    let i = (index.clamp(1, 27) - 1) as usize;
    pick(lang, YOGA_GU[i], YOGA_EN[i])
}

const KARANA_GU: [&str; 11] = [
    "બવ",
    "બાલવ",
    "કૌલવ",
    "તૈતિલ",
    "ગર",
    "વણિજ",
    "વિષ્ટિ (ભદ્રા)",
    "શકુનિ",
    "ચતુષ્પદ",
    "નાગ",
    "કિંસ્તુઘ્ન",
];
const KARANA_EN: [&str; 11] = [
    "Bava",
    "Balava",
    "Kaulava",
    "Taitila",
    "Garaja",
    "Vanija",
    "Vishti (Bhadra)",
    "Shakuni",
    "Chatushpada",
    "Naga",
    "Kimstughna",
];

/// Name of karana by its index 1..=60 within the lunar month.
pub fn karana(lang: Lang, index: u8) -> &'static str {
    let kind = match index {
        1 => 10,
        58 => 7,
        59 => 8,
        60 => 9,
        n => ((n.clamp(2, 57)) - 2) % 7,
    } as usize;
    pick(lang, KARANA_GU[kind], KARANA_EN[kind])
}

const MONTH_GU: [&str; 12] = [
    "ચૈત્ર",
    "વૈશાખ",
    "જેઠ",
    "અષાઢ",
    "શ્રાવણ",
    "ભાદરવો",
    "આસો",
    "કારતક",
    "માગશર",
    "પોષ",
    "મહા",
    "ફાગણ",
];
const MONTH_EN: [&str; 12] = [
    "Chaitra",
    "Vaishakha",
    "Jyeshtha",
    "Ashadha",
    "Shravana",
    "Bhadrapada",
    "Ashwin",
    "Kartik",
    "Margashirsha",
    "Pausha",
    "Magha",
    "Phalguna",
];

/// Name of Amanta lunar month `number` (1 = Chaitra .. 12 = Phalguna), with "Adhik" prefix if `adhik`.
pub fn month(lang: Lang, number: u8, adhik: bool) -> String {
    let i = (number.clamp(1, 12) - 1) as usize;
    let name = pick(lang, MONTH_GU[i], MONTH_EN[i]);
    match (lang, adhik) {
        (_, false) => name.to_string(),
        (Lang::Gu, true) => format!("અધિક {name}"),
        (Lang::En, true) => format!("Adhik {name}"),
    }
}

/// Weekday name, 0 = Sunday.
pub fn weekday(lang: Lang, day: u8) -> &'static str {
    const GU: [&str; 7] = [
        "રવિવાર",
        "સોમવાર",
        "મંગળવાર",
        "બુધવાર",
        "ગુરુવાર",
        "શુક્રવાર",
        "શનિવાર",
    ];
    const EN: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let i = (day % 7) as usize;
    pick(lang, GU[i], EN[i])
}

/// Short weekday name (one or two letters in Gujarati, three in English), 0 = Sunday.
pub fn weekday_short(lang: Lang, day: u8) -> &'static str {
    const GU: [&str; 7] = ["રવિ", "સોમ", "મંગળ", "બુધ", "ગુરુ", "શુક્ર", "શનિ"];
    const EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let i = (day % 7) as usize;
    pick(lang, GU[i], EN[i])
}

/// Gregorian month name, 1..=12.
pub fn gregorian_month(lang: Lang, month: u32) -> &'static str {
    const GU: [&str; 12] = [
        "જાન્યુઆરી",
        "ફેબ્રુઆરી",
        "માર્ચ",
        "એપ્રિલ",
        "મે",
        "જૂન",
        "જુલાઈ",
        "ઓગસ્ટ",
        "સપ્ટેમ્બર",
        "ઓક્ટોબર",
        "નવેમ્બર",
        "ડિસેમ્બર",
    ];
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let i = (month.clamp(1, 12) - 1) as usize;
    pick(lang, GU[i], EN[i])
}

/// Choghadiya name by kind index 0..=6 in the order Udveg, Chal, Labh, Amrit, Kaal, Shubh, Rog.
pub fn choghadiya(lang: Lang, kind: u8) -> &'static str {
    const GU: [&str; 7] = ["ઉદ્વેગ", "ચલ", "લાભ", "અમૃત", "કાળ", "શુભ", "રોગ"];
    const EN: [&str; 7] = ["Udveg", "Chal", "Labh", "Amrit", "Kaal", "Shubh", "Rog"];
    let i = (kind % 7) as usize;
    pick(lang, GU[i], EN[i])
}

/// Format minutes since local midnight as `h:mm` with Gujarati or Western digits and a day-part word.
/// Minutes beyond 1440 are shown as the next morning (`24:30` style is avoided).
pub fn clock(lang: Lang, minutes: i32) -> String {
    let m = minutes.rem_euclid(1440);
    let (h, mm) = (m / 60, m % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let part = match (lang, h) {
        (Lang::Gu, 4..=11) => "સવારે",
        (Lang::Gu, 12..=15) => "બપોરે",
        (Lang::Gu, 16..=19) => "સાંજે",
        (Lang::Gu, _) => "રાત્રે",
        (Lang::En, 0..=11) => "AM",
        (Lang::En, _) => "PM",
    };
    let t = format!("{h12}:{mm:02}");
    match lang {
        Lang::Gu => format!("{part} {}", to_gujarati_digits(&t)),
        Lang::En => format!("{t} {part}"),
    }
}

/// Interface labels. Unknown keys return the key itself, so a missing translation is visible.
pub fn ui(lang: Lang, key: &'static str) -> &'static str {
    let (gu, en) = match key {
        "app_name" => ("કાળચક્ર", "KalaChakra"),
        "tagline" => ("ગુજરાતી પંચાંગ", "Gujarati Panchang"),
        "today" => ("આજે", "Today"),
        "month_view" => ("માસ", "Month"),
        "festival_view" => ("તહેવારો", "Festivals"),
        "city" => ("શહેર", "City"),
        "language" => ("ભાષા", "Language"),
        "filters" => ("ફિલ્ટર", "Filters"),
        "hindu" => ("હિંદુ", "Hindu"),
        "gujarati" => ("ગુજરાતી", "Gujarati"),
        "jain" => ("જૈન", "Jain"),
        "vrat" => ("વ્રત", "Vrat"),
        "holiday" => ("રજા", "Holidays"),
        "sunrise" => ("સૂર્યોદય", "Sunrise"),
        "sunset" => ("સૂર્યાસ્ત", "Sunset"),
        "moonrise" => ("ચંદ્રોદય", "Moonrise"),
        "moonset" => ("ચંદ્રાસ્ત", "Moonset"),
        "tithi" => ("તિથિ", "Tithi"),
        "nakshatra" => ("નક્ષત્ર", "Nakshatra"),
        "yoga" => ("યોગ", "Yoga"),
        "karana" => ("કરણ", "Karana"),
        "until" => ("સુધી", "until"),
        "samvat" => ("વિક્રમ સંવત", "Vikram Samvat"),
        "shaka" => ("શક સંવત", "Shaka Samvat"),
        "panchang" => ("પંચાંગ", "Panchang"),
        "choghadiya_day" => ("દિવસના ચોઘડિયાં", "Day choghadiya"),
        "choghadiya_night" => ("રાત્રિના ચોઘડિયાં", "Night choghadiya"),
        "kaal" => ("અશુભ સમય", "Inauspicious periods"),
        "rahu" => ("રાહુકાળ", "Rahu kaal"),
        "yamaganda" => ("યમગંડ", "Yamaganda"),
        "gulika" => ("ગુલિક", "Gulika"),
        "shubh_time" => ("શુભ સમય", "Auspicious periods"),
        "abhijit" => ("અભિજિત મુહૂર્ત", "Abhijit muhurta"),
        "brahma" => ("બ્રહ્મ મુહૂર્ત", "Brahma muhurta"),
        "festivals_today" => ("તહેવાર / વ્રત", "Festivals and vrat"),
        "none" => ("કોઈ નહીં", "None"),
        "loading" => ("લોડ થઈ રહ્યું છે…", "Loading…"),
        "error" => ("માહિતી લોડ થઈ શકી નહીં. ઇન્ટરનેટ તપાસો.", "Could not load data. Check your connection."),
        "why" => ("આ શું છે?", "What is this?"),
        "verify" => (
            "સમય શહેર અને ગણતરી પદ્ધતિ પર આધારિત છે. મહત્વના નિર્ણય પહેલાં સ્થાનિક પંચાંગ સાથે ચકાસો.",
            "Times depend on the city and calculation method. Verify with your local almanac before important decisions.",
        ),
        "purnima" => ("પૂનમ", "Purnima"),
        "amavasya" => ("અમાસ", "Amavasya"),
        "close" => ("બંધ કરો", "Close"),
        "prev" => ("પાછલો", "Previous"),
        "next" => ("આગલો", "Next"),
        "year" => ("વર્ષ", "Year"),
        "subscribe" => ("કૅલેન્ડર સબ્સ્ક્રાઇબ કરો (.ics)", "Subscribe to calendar (.ics)"),
        "tomorrow" => ("આવતીકાલે", "Tomorrow"),
        "days_later" => ("દિવસ પછી", "days from now"),
        "rahu_alert" => ("રાહુકાળ શરૂ થાય છે", "Rahu kaal begins"),
        "open_app" => ("કાળચક્ર ખોલો", "Open KaalChakra"),
        "quit" => ("બહાર નીકળો", "Quit"),
        "notifications_on" => ("સૂચનાઓ ચાલુ", "Notifications on"),
        "source" => ("ઓપન સોર્સ · AGPL-3.0", "Open source · AGPL-3.0"),
        _ => return key,
    };
    pick(lang, gu, en)
}

/// A short plain-language explanation of a Panchang element (`tithi`, `nakshatra`, `yoga`, `karana`).
pub fn why(lang: Lang, key: &'static str) -> &'static str {
    let (gu, en) = match key {
        "tithi" => (
            "તિથિ એટલે ચંદ્ર અને સૂર્ય વચ્ચેનું ૧૨° નું અંતર. ચંદ્ર સૂર્યથી ૧૨° આગળ વધે ત્યારે એક તિથિ પૂરી થાય છે. દિવસની તિથિ સૂર્યોદય સમયે ચાલતી તિથિ ગણાય છે.",
            "A tithi is each 12° the Moon gains on the Sun. The tithi running at sunrise names the day.",
        ),
        "nakshatra" => (
            "નક્ષત્ર એટલે ચંદ્ર જે તારાસમૂહમાં હોય તે. આકાશના ૩૬૦°ના ૨૭ ભાગ છે, દરેક ૧૩°૨૦′ નો.",
            "The nakshatra is the star group the Moon is in: 27 equal parts of 13°20′ each along the sky.",
        ),
        "yoga" => (
            "યોગ સૂર્ય અને ચંદ્રના રેખાંશના સરવાળાથી બને છે. દરેક ૧૩°૨૦′ એ નવો યોગ શરૂ થાય છે.",
            "A yoga comes from the sum of the Sun's and Moon's longitudes; a new yoga starts every 13°20′.",
        ),
        "karana" => (
            "કરણ એટલે અડધી તિથિ (૬° નું અંતર). એક ચંદ્રમાસમાં ૬૦ કરણ આવે છે.",
            "A karana is half a tithi (6° of Moon–Sun distance); a lunar month has 60 of them.",
        ),
        _ => return key,
    };
    pick(lang, gu, en)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_and_numbers() {
        assert_eq!(to_gujarati_digits("2027"), "૨૦૨૭");
        assert_eq!(to_gujarati_digits("૧૨ Jan"), "૧૨ Jan");
        assert_eq!(number(Lang::Gu, 2082), "૨૦૮૨");
        assert_eq!(number(Lang::En, 2082), "2082");
    }

    #[test]
    fn tithi_names() {
        assert_eq!(tithi(Lang::Gu, 1), "એકમ");
        assert_eq!(tithi(Lang::Gu, 16), "એકમ");
        assert_eq!(tithi(Lang::Gu, 15), "પૂનમ");
        assert_eq!(tithi(Lang::Gu, 30), "અમાસ");
        assert_eq!(tithi(Lang::En, 11), "Ekadashi");
        assert_eq!(tithi(Lang::En, 26), "Ekadashi");
    }

    #[test]
    fn counts_and_karana() {
        assert_eq!(nakshatra(Lang::En, 27), "Revati");
        assert_eq!(yoga(Lang::En, 27), "Vaidhriti");
        assert_eq!(karana(Lang::En, 1), "Kimstughna");
        assert_eq!(karana(Lang::En, 2), "Bava");
        assert_eq!(karana(Lang::En, 60), "Naga");
        assert_eq!(month(Lang::Gu, 7, false), "આસો");
        assert_eq!(month(Lang::En, 5, true), "Adhik Shravana");
    }

    #[test]
    fn ui_labels_exist_in_both_languages() {
        for key in [
            "today",
            "tomorrow",
            "days_later",
            "rahu_alert",
            "tithi",
            "sunrise",
            "hindu",
            "jain",
            "festival_view",
            "verify",
            "error",
        ] {
            assert_ne!(ui(Lang::Gu, key), key);
            assert_ne!(ui(Lang::En, key), key);
        }
        assert_eq!(ui(Lang::En, "no_such_key"), "no_such_key");
        assert!(why(Lang::Gu, "tithi").contains("તિથિ"));
    }

    #[test]
    fn clock_formats() {
        assert_eq!(clock(Lang::En, 7 * 60 + 5), "7:05 AM");
        assert_eq!(clock(Lang::En, 18 * 60 + 30), "6:30 PM");
        assert_eq!(clock(Lang::Gu, 6 * 60 + 45), "સવારે ૬:૪૫");
        assert_eq!(clock(Lang::Gu, 1440 + 30), "રાત્રે ૧૨:૩૦");
    }
}
