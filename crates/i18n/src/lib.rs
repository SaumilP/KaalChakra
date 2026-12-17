//! Names and numerals for the Panchang in Gujarati, English and seven more Indian languages.
//!
//! Each language is one static [`Data`] table in `langs/`. Gujarati names follow common Gujarati almanac usage
//! (Sud/Vad for the two pakshas; Aaso, Kartak, Magshar for months). Every non-Gujarati, non-English table is a
//! draft that a native reader must review: see docs/i18n-review.md. Missing interface keys fall back to English
//! only where `keys::FALLBACK_TO_EN` says so, and a test enforces that.

pub mod keys;
mod langs;
pub mod web;

/// Interface language. Order is the order shown in the language picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    /// Gujarati (default).
    Gu,
    /// English.
    En,
    /// Hindi (Devanagari).
    Hi,
    /// Marathi (Devanagari).
    Mr,
    /// Tamil.
    Ta,
    /// Telugu.
    Te,
    /// Kannada.
    Kn,
    /// Malayalam.
    Ml,
    /// Bengali.
    Bn,
}

/// Everything that varies by language. All tables are `static`, so lookups never allocate.
pub struct Data {
    /// BCP 47 code, also the value stored in `kc_lang`.
    pub code: &'static str,
    /// The language's name in its own script, for the picker.
    pub native: &'static str,
    /// ISO 15924 script code (`Gujr`, `Latn`, `Deva`, `Taml`, `Telu`, `Knda`, `Mlym`, `Beng`).
    pub script: &'static str,
    /// Digits 0..=9 as shown in this language (ASCII where Western digits are customary).
    pub digits: [char; 10],
    /// Tithi 1..=15 names (Pratipada to Purnima).
    pub tithi: [&'static str; 15],
    /// Name of tithi 30.
    pub amavasya: &'static str,
    /// Waxing-half name.
    pub shukla: &'static str,
    /// Waning-half name.
    pub krishna: &'static str,
    /// Nakshatra 1..=27.
    pub nakshatra: [&'static str; 27],
    /// Yoga 1..=27.
    pub yoga: [&'static str; 27],
    /// The 11 karana kinds: the 7 movable ones (Bava to Vishti), then Shakuni, Chatushpada, Naga, Kimstughna (see [`karana`]).
    pub karana: [&'static str; 11],
    /// Amanta lunar months, Chaitra first.
    pub month: [&'static str; 12],
    /// Prefix for an intercalary month ("Adhik").
    pub adhik: &'static str,
    /// Weekday names, Sunday first.
    pub weekday: [&'static str; 7],
    /// Short weekday names, Sunday first.
    pub weekday_short: [&'static str; 7],
    /// Gregorian month names.
    pub gregorian_month: [&'static str; 12],
    /// Choghadiya kinds: Udveg, Chal, Labh, Amrit, Kaal, Shubh, Rog.
    pub choghadiya: [&'static str; 7],
    /// Day-part words used before the time: morning (04-11), afternoon (12-15), evening (16-19), night.
    pub day_parts: [&'static str; 4],
    /// AM/PM suffixes when the language writes the time as `7:05 AM`; `None` to use `day_parts` as a prefix.
    pub ampm: Option<[&'static str; 2]>,
    /// Interface strings by key (see [`keys::KEYS`]).
    pub ui: &'static [(&'static str, &'static str)],
}

impl Lang {
    /// Every language, in picker order.
    pub const ALL: [Lang; 9] = [
        Lang::Gu,
        Lang::En,
        Lang::Hi,
        Lang::Mr,
        Lang::Ta,
        Lang::Te,
        Lang::Kn,
        Lang::Ml,
        Lang::Bn,
    ];

    /// The language's table.
    pub fn data(self) -> &'static Data {
        match self {
            Lang::Gu => &langs::gu::DATA,
            Lang::En => &langs::en::DATA,
            Lang::Hi => &langs::hi::DATA,
            Lang::Mr => &langs::mr::DATA,
            Lang::Ta => &langs::ta::DATA,
            Lang::Te => &langs::te::DATA,
            Lang::Kn => &langs::kn::DATA,
            Lang::Ml => &langs::ml::DATA,
            Lang::Bn => &langs::bn::DATA,
        }
    }

    /// Parse a language code (case-insensitive); `None` if it is not one of ours.
    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL
            .into_iter()
            .find(|l| l.data().code.eq_ignore_ascii_case(code.trim()))
    }

    /// Parse a language code; anything unknown gives Gujarati, the default.
    pub fn from_code(code: &str) -> Lang {
        Lang::parse(code).unwrap_or(Lang::Gu)
    }

    /// The language code.
    pub fn code(self) -> &'static str {
        self.data().code
    }

    /// The language's name in its own script.
    pub fn native_name(self) -> &'static str {
        self.data().native
    }

    /// ISO 15924 script code.
    pub fn script(self) -> &'static str {
        self.data().script
    }

    /// True for the two languages with full, reviewed data (Gujarati, English). The others are drafts.
    pub fn is_reviewed(self) -> bool {
        matches!(self, Lang::Gu | Lang::En)
    }
}

/// Replace ASCII digits in `s` with Gujarati digits.
pub fn to_gujarati_digits(s: &str) -> String {
    to_digits(Lang::Gu, s)
}

thread_local! {
    // Per thread (the web app is single threaded), so parallel tests never see each other's choice.
    static ASCII_DIGITS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Show 0-9 whatever the language (a reader's choice, kept independent of the language).
pub fn set_ascii_digits(on: bool) {
    ASCII_DIGITS.with(|c| c.set(on));
}

/// Replace ASCII digits in `s` with the digits of `lang` (unless [`set_ascii_digits`] is on).
pub fn to_digits(lang: Lang, s: &str) -> String {
    if ASCII_DIGITS.with(|c| c.get()) {
        return s.to_string();
    }
    let d = &lang.data().digits;
    s.chars()
        .map(|c| c.to_digit(10).map_or(c, |n| d[n as usize]))
        .collect()
}

/// Format a number in the language's digits.
pub fn number(lang: Lang, n: i64) -> String {
    to_digits(lang, &n.to_string())
}

/// Name of tithi `index` (1..=30). Tithi 30 is Amavasya; 15 is Purnima.
pub fn tithi(lang: Lang, index: u8) -> &'static str {
    let d = lang.data();
    if index == 30 {
        return d.amavasya;
    }
    d.tithi[((index.clamp(1, 30) - 1) % 15) as usize]
}

/// Name of a paksha: `shukla` true for the waxing half, false for the waning half.
pub fn paksha(lang: Lang, shukla: bool) -> &'static str {
    let d = lang.data();
    if shukla {
        d.shukla
    } else {
        d.krishna
    }
}

/// Name of nakshatra `index` (1..=27).
pub fn nakshatra(lang: Lang, index: u8) -> &'static str {
    lang.data().nakshatra[(index.clamp(1, 27) - 1) as usize]
}

const RASHI_EN: [&str; 12] = [
    "Mesha",
    "Vrishabha",
    "Mithuna",
    "Karka",
    "Simha",
    "Kanya",
    "Tula",
    "Vrishchika",
    "Dhanu",
    "Makara",
    "Kumbha",
    "Meena",
];
const RASHI_GU: [&str; 12] = [
    "મેષ",
    "વૃષભ",
    "મિથુન",
    "કર્ક",
    "સિંહ",
    "કન્યા",
    "તુલા",
    "વૃશ્ચિક",
    "ધન",
    "મકર",
    "કુંભ",
    "મીન",
];
const RASHI_HI: [&str; 12] = [
    "मेष",
    "वृषभ",
    "मिथुन",
    "कर्क",
    "सिंह",
    "कन्या",
    "तुला",
    "वृश्चिक",
    "धनु",
    "मकर",
    "कुंभ",
    "मीन",
];
const RASHI_MR: [&str; 12] = [
    "मेष",
    "वृषभ",
    "मिथुन",
    "कर्क",
    "सिंह",
    "कन्या",
    "तूळ",
    "वृश्चिक",
    "धनू",
    "मकर",
    "कुंभ",
    "मीन",
];
const RASHI_BN: [&str; 12] = [
    "মেষ",
    "বৃষ",
    "মিথুন",
    "কর্কট",
    "সিংহ",
    "কন্যা",
    "তুলা",
    "বৃশ্চিক",
    "ধনু",
    "মকর",
    "কুম্ভ",
    "মীন",
];
const RASHI_TA: [&str; 12] = [
    "மேஷம்",
    "ரிஷபம்",
    "மிதுனம்",
    "கடகம்",
    "சிம்மம்",
    "கன்னி",
    "துலாம்",
    "விருச்சிகம்",
    "தனுசு",
    "மகரம்",
    "கும்பம்",
    "மீனம்",
];
const RASHI_TE: [&str; 12] = [
    "మేషం",
    "వృషభం",
    "మిథునం",
    "కర్కాటకం",
    "సింహం",
    "కన్య",
    "తుల",
    "వృశ్చికం",
    "ధనుస్సు",
    "మకరం",
    "కుంభం",
    "మీనం",
];
const RASHI_KN: [&str; 12] = [
    "ಮೇಷ",
    "ವೃಷಭ",
    "ಮಿಥುನ",
    "ಕರ್ಕಾಟಕ",
    "ಸಿಂಹ",
    "ಕನ್ಯಾ",
    "ತುಲಾ",
    "ವೃಶ್ಚಿಕ",
    "ಧನು",
    "ಮಕರ",
    "ಕುಂಭ",
    "ಮೀನ",
];
const RASHI_ML: [&str; 12] = [
    "മേടം",
    "ഇടവം",
    "മിഥുനം",
    "കർക്കടകം",
    "ചിങ്ങം",
    "കന്നി",
    "തുലാം",
    "വൃശ്ചികം",
    "ധനു",
    "മകരം",
    "കുംഭം",
    "മീനം",
];
/// Traditional first letters of a baby's name for each rashi, as Gujarati almanacs print them.
const RASHI_LETTERS: [&str; 12] = [
    "અ.લ.ઈ.",
    "બ.વ.ઉ.",
    "ક.છ.ઘ.",
    "ડ.હ.",
    "મ.ટ.",
    "પ.ઠ.ણ.",
    "ર.ત.",
    "ન.ય.",
    "ભ.ધ.ફ.ઢ.",
    "ખ.જ.",
    "ગ.શ.સ.ષ.",
    "દ.ચ.ઝ.થ.",
];

/// Name of the Moon sign (rashi) `index` (1 = Mesha .. 12 = Meena).
pub fn rashi(lang: Lang, index: u8) -> &'static str {
    let i = (index.clamp(1, 12) - 1) as usize;
    match lang {
        Lang::Gu => RASHI_GU[i],
        Lang::En => RASHI_EN[i],
        Lang::Hi => RASHI_HI[i],
        Lang::Mr => RASHI_MR[i],
        Lang::Bn => RASHI_BN[i],
        Lang::Ta => RASHI_TA[i],
        Lang::Te => RASHI_TE[i],
        Lang::Kn => RASHI_KN[i],
        Lang::Ml => RASHI_ML[i],
    }
}

/// Traditional name-start letters of rashi `index` (1..=12), in Gujarati script in every language because the
/// custom is Gujarati; reviewed by the owner family (see docs/REVIEW.md).
pub fn rashi_letters(index: u8) -> &'static str {
    RASHI_LETTERS[(index.clamp(1, 12) - 1) as usize]
}

/// Name of yoga `index` (1..=27).
pub fn yoga(lang: Lang, index: u8) -> &'static str {
    lang.data().yoga[(index.clamp(1, 27) - 1) as usize]
}

/// Name of karana by its index 1..=60 within the lunar month.
pub fn karana(lang: Lang, index: u8) -> &'static str {
    let kind = match index {
        1 => 10,
        58 => 7,
        59 => 8,
        60 => 9,
        n => ((n.clamp(2, 57)) - 2) % 7,
    } as usize;
    lang.data().karana[kind]
}

/// Name of Amanta lunar month `number` (1 = Chaitra .. 12 = Phalguna), with the "Adhik" prefix if `adhik`.
pub fn month(lang: Lang, number: u8, adhik: bool) -> String {
    let d = lang.data();
    let name = d.month[(number.clamp(1, 12) - 1) as usize];
    if adhik {
        format!("{} {name}", d.adhik)
    } else {
        name.to_string()
    }
}

/// Weekday name, 0 = Sunday.
pub fn weekday(lang: Lang, day: u8) -> &'static str {
    lang.data().weekday[(day % 7) as usize]
}

/// Short weekday name, 0 = Sunday.
pub fn weekday_short(lang: Lang, day: u8) -> &'static str {
    lang.data().weekday_short[(day % 7) as usize]
}

/// Gregorian month name, 1..=12.
pub fn gregorian_month(lang: Lang, month: u32) -> &'static str {
    lang.data().gregorian_month[(month.clamp(1, 12) - 1) as usize]
}

/// Choghadiya name by kind index 0..=6 in the order Udveg, Chal, Labh, Amrit, Kaal, Shubh, Rog.
pub fn choghadiya(lang: Lang, kind: u8) -> &'static str {
    lang.data().choghadiya[(kind % 7) as usize]
}

/// Format minutes since local midnight as `h:mm` in the language's digits with a day-part word.
/// Minutes beyond 1440 wrap to the next morning (`24:30` style is avoided).
pub fn clock(lang: Lang, minutes: i32) -> String {
    let d = lang.data();
    let m = minutes.rem_euclid(1440);
    let (h, mm) = (m / 60, m % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let t = to_digits(lang, &format!("{h12}:{mm:02}"));
    if let Some(ampm) = d.ampm {
        return format!("{t} {}", ampm[usize::from(h >= 12)]);
    }
    let part = match h {
        4..=11 => d.day_parts[0],
        12..=15 => d.day_parts[1],
        16..=19 => d.day_parts[2],
        _ => d.day_parts[3],
    };
    format!("{part} {t}")
}

/// Like [`clock`], but a time that falls on another civil day than `weekday` (0 = Sunday, the day the minutes are
/// counted from) is prefixed with that day's short name, so "Fri 1:05 am" is never shown as a bare "1:05 am".
pub fn clock_day(lang: Lang, minutes: i32, weekday: u8) -> String {
    if (0..1440).contains(&minutes) {
        return clock(lang, minutes);
    }
    let wd = (weekday as i32 + minutes.div_euclid(1440)).rem_euclid(7) as u8;
    format!("{} {}", weekday_short(lang, wd), clock(lang, minutes))
}

/// "until <time>" with the day shown when the time is not on the day `weekday`; see [`clock_day`].
pub fn until_day(lang: Lang, minutes: i32, weekday: u8) -> String {
    let (word, time) = (ui(lang, "until"), clock_day(lang, minutes, weekday));
    if lang == Lang::En {
        format!("{word} {time}")
    } else {
        format!("{time} {word}")
    }
}

/// "until <time>" in the language's own word order: English puts the word first ("until 10:21 AM"); every other
/// supported language is postpositional, so the time comes first and the word follows ("સવારે ૧૦:૨૧ સુધી").
pub fn until(lang: Lang, minutes: i32) -> String {
    let (word, time) = (ui(lang, "until"), clock(lang, minutes));
    if lang == Lang::En {
        format!("{word} {time}")
    } else {
        format!("{time} {word}")
    }
}

/// True if `key` is declared as falling back to English for languages without their own text.
fn falls_back(key: &str) -> bool {
    keys::FALLBACK_TO_EN.contains(&key)
}

fn find(lang: Lang, key: &str) -> Option<&'static str> {
    lang.data()
        .ui
        .iter()
        .find_map(|(k, v)| (*k == key).then_some(*v))
}

/// Interface label. A key a language has not translated falls back to English (only keys in
/// `keys::FALLBACK_TO_EN` may be missing); an unknown key returns the key itself, so a gap is visible.
pub fn ui(lang: Lang, key: &'static str) -> &'static str {
    find(lang, key)
        .or_else(|| {
            if falls_back(key) {
                find(Lang::En, key)
            } else {
                None
            }
        })
        .unwrap_or(key)
}

/// English deity and symbol of a nakshatra (1..=27), after the common Vedic tradition. These are proper names and
/// descriptions, shown in English in every language until a native reviewer supplies translations.
pub fn nakshatra_lore(index: u8) -> (&'static str, &'static str) {
    const LORE: [(&str, &str); 27] = [
        ("Ashwini Kumaras, physicians of the gods", "A horse's head"),
        ("Yama, lord of restraint", "The yoni"),
        ("Agni, the sacred fire", "A razor or flame"),
        ("Brahma, the creator", "A chariot or ox-cart"),
        ("Soma, the Moon", "A deer's head"),
        ("Rudra, the storm", "A teardrop"),
        ("Aditi, mother of the gods", "A quiver of arrows"),
        (
            "Brihaspati, teacher of the gods",
            "A flower or a cow's udder",
        ),
        ("The Nagas, serpents", "A coiled serpent"),
        ("The Pitris, ancestors", "A royal throne"),
        ("Bhaga, lord of fortune", "The front legs of a bed"),
        ("Aryaman, lord of contracts", "The back legs of a bed"),
        ("Savitar, the Sun as inspirer", "An open hand"),
        ("Tvashtar, the divine craftsman", "A bright jewel"),
        ("Vayu, the wind", "A young shoot swaying in the wind"),
        ("Indra and Agni", "A triumphal arch"),
        ("Mitra, lord of friendship", "A lotus"),
        ("Indra, king of the gods", "A circular amulet"),
        ("Nirriti, the dissolver", "A bunch of tied roots"),
        ("Apas, the waters", "A fan or elephant tusk"),
        ("The Vishvadevas, all-gods", "An elephant tusk"),
        ("Vishnu, the preserver", "An ear"),
        ("The eight Vasus", "A drum"),
        ("Varuna, lord of the waters", "An empty circle"),
        (
            "Aja Ekapada, the one-footed goat",
            "The front of a funeral cot",
        ),
        (
            "Ahir Budhnya, the serpent of the deep",
            "The back of a funeral cot",
        ),
        ("Pushan, protector of travellers", "A fish or drum"),
    ];
    LORE[(index.clamp(1, 27) - 1) as usize]
}

/// Interface key of the planet that rules a nakshatra in the Vimshottari order (Ketu, Venus, Sun, Moon, Mars, Rahu,
/// Jupiter, Saturn, Mercury, repeating three times).
pub fn nakshatra_lord_key(index: u8) -> &'static str {
    const LORDS: [&str; 9] = [
        "pl_ketu",
        "pl_venus",
        "pl_sun",
        "pl_moon",
        "pl_mars",
        "pl_rahu",
        "pl_jupiter",
        "pl_saturn",
        "pl_mercury",
    ];
    LORDS[((index.clamp(1, 27) - 1) % 9) as usize]
}

/// Start of a nakshatra's span in sidereal degrees (each is 13 degrees 20 minutes wide).
pub fn nakshatra_start_degrees(index: u8) -> f64 {
    (index.clamp(1, 27) - 1) as f64 * 360.0 / 27.0
}

/// A short plain-language explanation of a Panchang element (`tithi`, `nakshatra`, `yoga`, `karana`).
pub fn why(lang: Lang, key: &'static str) -> &'static str {
    let k = match key {
        "tithi" => "why_tithi",
        "nakshatra" => "why_nakshatra",
        "yoga" => "why_yoga",
        "karana" => "why_karana",
        _ => return key,
    };
    ui(lang, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn until_puts_the_time_before_the_word_except_in_english() {
        let m = 10 * 60 + 21;
        assert_eq!(
            until(Lang::Gu, m),
            format!("{} {}", clock(Lang::Gu, m), ui(Lang::Gu, "until"))
        );
        assert_eq!(until(Lang::Gu, m), "સવારે ૧૦:૨૧ સુધી");
        assert_eq!(
            until(Lang::En, m),
            format!("{} {}", ui(Lang::En, "until"), clock(Lang::En, m))
        );
        for l in [
            Lang::Hi,
            Lang::Mr,
            Lang::Ta,
            Lang::Te,
            Lang::Kn,
            Lang::Ml,
            Lang::Bn,
        ] {
            assert!(until(l, m).ends_with(ui(l, "until")), "{l:?}");
        }
    }

    #[test]
    fn times_after_midnight_name_their_day() {
        // Thursday (4) night choghadiya ending at 1:05 am Friday.
        assert_eq!(clock_day(Lang::En, 1440 + 65, 4), "Fri 1:05 AM");
        assert_eq!(clock_day(Lang::En, 20 * 60, 4), clock(Lang::En, 20 * 60));
        assert_eq!(clock_day(Lang::En, 1440 + 65, 6), "Sun 1:05 AM");
        assert_eq!(clock_day(Lang::En, -30, 0), "Sat 11:30 PM");
        assert_eq!(until_day(Lang::En, 1440 + 65, 4), "until Fri 1:05 AM");
    }

    #[test]
    fn ascii_digits_switch() {
        set_ascii_digits(true);
        let on = number(Lang::Gu, 2027);
        set_ascii_digits(false);
        assert_eq!(on, "2027");
        assert_eq!(number(Lang::Gu, 2027), "૨૦૨૭");
    }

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
    fn nakshatra_lore_lords_and_spans() {
        assert_eq!(nakshatra_lore(1).1, "A horse's head");
        assert_eq!(nakshatra_lore(27).0, "Pushan, protector of travellers");
        assert_eq!(nakshatra_lord_key(1), "pl_ketu");
        assert_eq!(nakshatra_lord_key(10), "pl_ketu");
        assert_eq!(nakshatra_lord_key(27), "pl_mercury");
        assert!((nakshatra_start_degrees(2) - 13.3333).abs() < 1e-3);
        assert!((nakshatra_start_degrees(27) - 346.6667).abs() < 1e-3);
    }

    #[test]
    fn counts_and_karana() {
        assert_eq!(nakshatra(Lang::En, 27), "Revati");
        // Kumbh and Meen with the letters printed in the Gujarat Samachar panchang of 17 Dec 2026.
        assert_eq!(rashi(Lang::Gu, 11), "કુંભ");
        assert_eq!(rashi_letters(11), "ગ.શ.સ.ષ.");
        assert_eq!(rashi(Lang::Gu, 12), "મીન");
        assert_eq!(rashi_letters(12), "દ.ચ.ઝ.થ.");
        assert_eq!(yoga(Lang::En, 27), "Vaidhriti");
        assert_eq!(karana(Lang::En, 1), "Kimstughna");
        assert_eq!(karana(Lang::En, 2), "Bava");
        assert_eq!(karana(Lang::En, 60), "Naga");
        assert_eq!(month(Lang::Gu, 7, false), "આસો");
        assert_eq!(month(Lang::En, 5, true), "Adhik Shravana");
    }

    #[test]
    fn every_key_is_present_in_every_language_or_declared() {
        for lang in Lang::ALL {
            let d = lang.data();
            for key in keys::KEYS {
                let own = d.ui.iter().any(|(k, _)| k == key);
                let declared = keys::FALLBACK_TO_EN.contains(key);
                assert!(
                    own || declared,
                    "{}: key `{key}` is neither translated nor declared as an English fallback",
                    d.code
                );
                if lang.is_reviewed() {
                    assert!(own, "{}: reviewed language must carry `{key}`", d.code);
                }
                let text = ui(lang, key);
                if lang != Lang::En {
                    assert_ne!(text, *key, "{}: `{key}` resolved to itself", d.code);
                }
                assert!(!text.trim().is_empty());
            }
            for (k, v) in d.ui {
                assert!(keys::KEYS.contains(k), "{}: unknown key `{k}`", d.code);
                assert!(!v.trim().is_empty(), "{}: empty `{k}`", d.code);
            }
            let mut seen: Vec<&str> = d.ui.iter().map(|(k, _)| *k).collect();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), d.ui.len(), "{}: duplicate keys", d.code);
        }
        assert_eq!(ui(Lang::En, "no_such_key"), "no_such_key");
    }

    #[test]
    fn fallback_keys_really_fall_back_to_english() {
        for key in keys::FALLBACK_TO_EN {
            assert_eq!(ui(Lang::Hi, key), ui(Lang::En, key));
        }
        assert!(why(Lang::Gu, "tithi").contains("તિથિ"));
        assert_eq!(why(Lang::Ta, "tithi"), why(Lang::En, "tithi"));
    }

    #[test]
    fn name_tables_are_complete_distinct_and_in_the_right_script() {
        // Unicode block of each script, to catch Latin text or another script pasted into a table.
        let block = |script: &str| match script {
            "Gujr" => 0x0A80..=0x0AFF,
            "Deva" => 0x0900..=0x097F,
            "Beng" => 0x0980..=0x09FF,
            "Taml" => 0x0B80..=0x0BFF,
            "Telu" => 0x0C00..=0x0C7F,
            "Knda" => 0x0C80..=0x0CFF,
            "Mlym" => 0x0D00..=0x0D7F,
            _ => 0..=0,
        };
        for lang in Lang::ALL {
            let d = lang.data();
            assert_eq!(Lang::parse(d.code), Some(lang));
            assert!(
                (d.digits.iter().collect::<std::collections::HashSet<_>>()).len() == 10,
                "{}: digits",
                d.code
            );
            // Names within one table must not collide (a repeated name is a copy and paste error).
            for (what, names) in [
                ("tithi", d.tithi.to_vec()),
                ("nakshatra", d.nakshatra.to_vec()),
                ("yoga", d.yoga.to_vec()),
                ("karana", d.karana.to_vec()),
                ("month", d.month.to_vec()),
                ("weekday", d.weekday.to_vec()),
                ("weekday_short", d.weekday_short.to_vec()),
                ("gregorian_month", d.gregorian_month.to_vec()),
                ("choghadiya", d.choghadiya.to_vec()),
            ] {
                let set: std::collections::HashSet<_> = names.iter().collect();
                assert_eq!(set.len(), names.len(), "{}: duplicate in {what}", d.code);
                assert!(names.iter().all(|n| !n.trim().is_empty()));
                if d.script != "Latn" {
                    let r = block(d.script);
                    for n in &names {
                        let letters = n.chars().filter(|c| c.is_alphabetic());
                        assert!(
                            letters.clone().all(|c| r.contains(&(c as u32))),
                            "{}: `{n}` in {what} has a character outside {}",
                            d.code,
                            d.script
                        );
                    }
                }
            }
            if d.script != "Latn" {
                let r = block(d.script);
                for key in ["app_name", "today", "tithi", "city", "language"] {
                    assert!(
                        ui(lang, key)
                            .chars()
                            .filter(|c| c.is_alphabetic())
                            .all(|c| r.contains(&(c as u32))),
                        "{}: `{key}` is not in {}",
                        d.code,
                        d.script
                    );
                }
            }
        }
    }

    #[test]
    fn codes_round_trip_and_unknown_is_gujarati() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), lang);
            assert_eq!(Lang::from_code(&lang.code().to_uppercase()), lang);
        }
        assert_eq!(Lang::from_code(""), Lang::Gu);
        assert_eq!(Lang::from_code("fr"), Lang::Gu);
        assert_eq!(Lang::parse("fr"), None);
    }

    #[test]
    fn indic_numbers_and_clock() {
        assert_eq!(number(Lang::Hi, 2082), "२०८२");
        assert_eq!(number(Lang::Mr, 2082), "२०८२");
        assert_eq!(number(Lang::Bn, 2026), "২০২৬");
        assert_eq!(number(Lang::Ta, 2026), "2026");
        assert_eq!(clock(Lang::Hi, 6 * 60 + 45), "सुबह ६:४५");
        assert_eq!(clock(Lang::Ta, 18 * 60 + 30), "மாலை 6:30");
        assert_eq!(tithi(Lang::Hi, 11), "एकादशी");
        assert_eq!(tithi(Lang::Mr, 15), "पौर्णिमा");
        assert_eq!(tithi(Lang::Ta, 30), "அமாவாசை");
        assert_eq!(month(Lang::Hi, 5, true), "अधिक श्रावण");
        assert_eq!(nakshatra(Lang::Ml, 1), "അശ്വതി");
        assert_eq!(karana(Lang::Bn, 2), "বব");
    }

    #[test]
    fn clock_formats() {
        assert_eq!(clock(Lang::En, 7 * 60 + 5), "7:05 AM");
        assert_eq!(clock(Lang::En, 18 * 60 + 30), "6:30 PM");
        assert_eq!(clock(Lang::Gu, 6 * 60 + 45), "સવારે ૬:૪૫");
        assert_eq!(clock(Lang::Gu, 1440 + 30), "રાત્રે ૧૨:૩૦");
    }
}
