//! Festival and vrat rule engine.
//!
//! Rules are data (`data/festivals/*.toml`). A rule says, for example, "Ashwin Krishna 15 (Amavasya) at
//! pradosh" for Diwali. [`resolve`] applies all rules to a run of consecutive days and returns, for each
//! day, the ids of the festivals observed.

use astro::{Ephemeris, Error};
use calendar_data::FestivalInfo;
use panchang::calendar::{lunar_month_at, next_sankranti, LunarMonth};
use serde::Deserialize;

/// Rule files compiled into the crate.
const SOURCES: [&str; 4] = [
    include_str!("../../../data/festivals/hindu.toml"),
    include_str!("../../../data/festivals/vrat.toml"),
    include_str!("../../../data/festivals/jain.toml"),
    include_str!("../../../data/festivals/holiday.toml"),
];

/// How a festival date is determined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// By tithi, paksha and lunar month.
    #[default]
    Lunar,
    /// By the day the Sun enters a sign.
    Solar,
    /// A fixed Gregorian date.
    Fixed,
    /// A fixed number of days after another festival (`after`, `offset`).
    After,
}

/// The part of the day at which the tithi must prevail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum At {
    /// At sunrise (default).
    #[default]
    Udaya,
    /// Midday (middle of the day).
    Madhyahna,
    /// Afternoon (seven tenths of the way through the day).
    Aparahna,
    /// Evening, twenty minutes after sunset (the start of pradosh kaal).
    Pradosh,
    /// Midnight, the middle of the night of the day that began at that sunrise.
    Nishita,
    /// At moonrise.
    Moonrise,
}

/// Whether Adhik months count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AdhikRule {
    /// Only regular (Nija) months (default).
    #[default]
    No,
    /// Regular and Adhik months.
    Yes,
    /// Only Adhik months.
    Only,
}

fn one() -> u32 {
    1
}

/// One festival or vrat rule.
#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    /// Stable id.
    pub id: String,
    /// Gujarati name.
    pub name_gu: String,
    /// English name.
    pub name_en: String,
    /// Tags such as `hindu`, `gujarati`, `jain`, `vrat`, `holiday`.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Short Gujarati description (wording awaiting review while `needs_review` is set).
    #[serde(default)]
    pub desc_gu: String,
    /// Short English description.
    #[serde(default)]
    pub desc_en: String,
    /// Gujarati wording not yet approved by the owner or family.
    #[serde(default)]
    pub needs_review: bool,
    /// Rule kind.
    #[serde(default)]
    pub kind: Kind,
    /// Amanta lunar month 1..=12 (0 = any month); for fixed rules the Gregorian month.
    #[serde(default)]
    pub month: u8,
    /// `shukla`, `krishna` or `both`.
    #[serde(default)]
    pub paksha: String,
    /// Tithi inside the paksha, 1..=15.
    #[serde(default)]
    pub tithi: u8,
    /// Time of day the tithi must prevail.
    #[serde(default)]
    pub at: At,
    /// Number of consecutive days the observance lasts.
    #[serde(default = "one")]
    pub days: u32,
    /// Adhik handling.
    #[serde(default)]
    pub adhik: AdhikRule,
    /// Months in which a recurring rule does not apply (it is covered by a more specific rule).
    #[serde(default)]
    pub not_months: Vec<u8>,
    /// For solar rules: the sign entered (1 = Mesha .. 12 = Meena).
    #[serde(default)]
    pub sankranti: u8,
    /// For fixed rules: day of month.
    #[serde(default)]
    pub day: u8,
    /// For `after` rules: id of the festival this one follows (it must be defined earlier).
    #[serde(default)]
    pub after: String,
    /// For `after` rules: days after the referenced festival.
    #[serde(default)]
    pub offset: u32,
}

#[derive(Deserialize)]
struct File {
    festival: Vec<Rule>,
}

/// Load all bundled rules.
pub fn load_rules() -> Result<Vec<Rule>, toml::de::Error> {
    let mut rules = Vec::new();
    for src in SOURCES {
        rules.extend(toml::from_str::<File>(src)?.festival);
    }
    Ok(rules)
}

/// The festival catalogue (names and tags) for rules.
pub fn catalogue(rules: &[Rule]) -> Vec<FestivalInfo> {
    rules
        .iter()
        .map(|r| FestivalInfo {
            id: r.id.clone(),
            name_gu: r.name_gu.clone(),
            name_en: r.name_en.clone(),
            tags: r.tags.clone(),
            desc_gu: r.desc_gu.clone(),
            desc_en: r.desc_en.clone(),
            needs_review: r.needs_review,
        })
        .collect()
}

/// A civil day with the instants festival rules need.
#[derive(Debug, Clone, Copy)]
pub struct DayContext {
    /// Gregorian year, month, day.
    pub date: (i32, u32, u32),
    /// Local midnight (JD, UT).
    pub midnight: f64,
    /// Sunrise (JD, UT).
    pub sunrise: f64,
    /// Sunset (JD, UT).
    pub sunset: f64,
    /// Next sunrise (JD, UT).
    pub next_sunrise: f64,
    /// Moonrise that civil day, if any.
    pub moonrise: Option<f64>,
}

impl DayContext {
    fn time_for(&self, at: At) -> Option<f64> {
        let len = self.sunset - self.sunrise;
        Some(match at {
            At::Udaya => self.sunrise,
            At::Madhyahna => self.sunrise + 0.5 * len,
            At::Aparahna => self.sunrise + 0.7 * len,
            At::Pradosh => self.sunset + 20.0 / 1440.0,
            At::Nishita => self.sunset + 0.5 * (self.next_sunrise - self.sunset),
            At::Moonrise => self.moonrise?,
        })
    }
}

struct MonthCache(Vec<LunarMonth>);

impl MonthCache {
    fn at<E: Ephemeris>(&mut self, eph: &E, jd: f64) -> Result<LunarMonth, Error> {
        if let Some(m) = self.0.iter().find(|m| m.start <= jd && jd < m.end) {
            return Ok(*m);
        }
        let m = lunar_month_at(eph, jd)?;
        self.0.push(m);
        Ok(m)
    }
}

fn tithi_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<u8, Error> {
    let (s, m) = eph.sun_moon(jd)?;
    Ok(panchang::tithi(s, m))
}

fn paksha_matches(rule_paksha: &str, tithi: u8) -> bool {
    match rule_paksha {
        "shukla" => tithi <= 15,
        "krishna" => tithi > 15,
        _ => true,
    }
}

fn month_ok(rule: &Rule, m: &LunarMonth) -> bool {
    let adhik_ok = match rule.adhik {
        AdhikRule::No => !m.adhik,
        AdhikRule::Yes => true,
        AdhikRule::Only => m.adhik,
    };
    adhik_ok && (rule.month == 0 || rule.month == m.number) && !rule.not_months.contains(&m.number)
}

/// Resolve which festivals fall on each of `days`. The result has one list of ids per day, in order.
/// Pass a few days of margin on both sides of the range you need so multi-day and edge cases resolve.
pub fn resolve<E: Ephemeris>(
    eph: &E,
    rules: &[Rule],
    days: &[DayContext],
) -> Result<Vec<Vec<String>>, Error> {
    let n = days.len();
    let mut out: Vec<Vec<String>> = vec![Vec::new(); n];
    let mut months = MonthCache(Vec::new());

    // Tithi at each time of day, computed once.
    let ats = [
        At::Udaya,
        At::Madhyahna,
        At::Aparahna,
        At::Pradosh,
        At::Nishita,
        At::Moonrise,
    ];
    let mut tithis: Vec<[Option<(f64, u8)>; 6]> = Vec::with_capacity(n);
    for d in days {
        let mut row = [None; 6];
        for (i, at) in ats.iter().enumerate() {
            if let Some(t) = d.time_for(*at) {
                row[i] = Some((t, tithi_at(eph, t)?));
            }
        }
        tithis.push(row);
    }
    let slot = |at: At| {
        ats.iter()
            .position(|a| *a == at)
            .expect("known time of day")
    };

    let mut starts_by_id: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    for rule in rules {
        let mut starts: Vec<usize> = Vec::new();
        match rule.kind {
            Kind::Fixed => {
                for (i, d) in days.iter().enumerate() {
                    if d.date.1 == rule.month as u32 && d.date.2 == rule.day as u32 {
                        starts.push(i);
                    }
                }
            }
            Kind::Solar => {
                let mut t = days.first().map_or(0.0, |d| d.midnight) - 2.0;
                let end = days.last().map_or(0.0, |d| d.midnight + 1.0);
                while t < end {
                    let (when, rashi) = next_sankranti(eph, t)?;
                    t = when + 1.0;
                    if rashi == rule.sankranti {
                        if let Some(i) = days
                            .iter()
                            .position(|d| d.midnight <= when && when < d.midnight + 1.0)
                        {
                            starts.push(i);
                        }
                    }
                }
            }
            Kind::After => {
                if let Some(base) = starts_by_id.get(&rule.after) {
                    starts.extend(base.iter().map(|i| i + rule.offset as usize));
                }
            }
            Kind::Lunar => {
                let s = slot(rule.at);
                let mut matched = vec![false; n];
                for i in 0..n {
                    let Some((t, tithi)) = tithis[i][s] else {
                        continue;
                    };
                    if (tithi - 1) % 15 + 1 != rule.tithi || !paksha_matches(&rule.paksha, tithi) {
                        continue;
                    }
                    if month_ok(rule, &months.at(eph, t)?) {
                        matched[i] = true;
                    }
                }
                // Observe on the first day of each run of matching days (a repeated tithi).
                for i in 0..n {
                    if matched[i] && (i == 0 || !matched[i - 1]) {
                        starts.push(i);
                    }
                }
                // A tithi that never prevails at the preferred time of day (it is too short) is
                // observed on the day it prevails at sunrise, unless a nearby day already has it.
                if rule.at != At::Udaya {
                    for i in 0..n {
                        let Some((t, tithi)) = tithis[i][0] else {
                            continue;
                        };
                        let run_start = i == 0 || tithis[i - 1][0].is_none_or(|(_, p)| p != tithi);
                        if run_start
                            && (tithi - 1) % 15 + 1 == rule.tithi
                            && paksha_matches(&rule.paksha, tithi)
                            && month_ok(rule, &months.at(eph, t)?)
                            && !starts.iter().any(|&j| j + 1 >= i && j <= i + 1)
                        {
                            starts.push(i);
                        }
                    }
                }
                // A skipped (kshaya) tithi: observe on the day it falls inside, only for sunrise rules.
                if rule.at == At::Udaya {
                    for i in 0..n.saturating_sub(1) {
                        let (Some((_, a)), Some((_, b))) = (tithis[i][0], tithis[i + 1][0]) else {
                            continue;
                        };
                        let skipped = a % 30 + 1;
                        if (b + 30 - a) % 30 == 2
                            && (skipped - 1) % 15 + 1 == rule.tithi
                            && paksha_matches(&rule.paksha, skipped)
                            && !matched[i]
                            && !matched[i + 1]
                            && month_ok(rule, &months.at(eph, days[i].sunrise)?)
                        {
                            starts.push(i);
                        }
                    }
                }
            }
        }
        starts.sort_unstable();
        starts.dedup();
        starts_by_id.insert(rule.id.clone(), starts.clone());
        for i in starts {
            for k in 0..rule.days as usize {
                if let Some(day) = out.get_mut(i + k) {
                    if !day.contains(&rule.id) {
                        day.push(rule.id.clone());
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_rules_parse_and_are_consistent() {
        let rules = load_rules().unwrap();
        assert!(rules.len() > 90, "only {} rules", rules.len());
        let mut ids: Vec<_> = rules.iter().map(|r| r.id.as_str()).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "duplicate festival ids");
        for r in &rules {
            assert!(
                !r.name_gu.is_empty() && !r.name_en.is_empty() && !r.tags.is_empty(),
                "{}",
                r.id
            );
            match r.kind {
                Kind::Lunar => {
                    assert!((1..=15).contains(&r.tithi), "{} tithi", r.id);
                    assert!(
                        ["shukla", "krishna", "both"].contains(&r.paksha.as_str()),
                        "{} paksha",
                        r.id
                    );
                    assert!(r.month <= 12, "{} month", r.id);
                }
                Kind::Solar => assert!((1..=12).contains(&r.sankranti), "{}", r.id),
                Kind::Fixed => assert!(
                    (1..=12).contains(&r.month) && (1..=31).contains(&r.day),
                    "{}",
                    r.id
                ),
                Kind::After => assert!(
                    rules.iter().any(|b| b.id == r.after),
                    "{} follows unknown {}",
                    r.id,
                    r.after
                ),
            }
        }
    }

    #[test]
    fn every_rule_has_descriptions_and_sect_tags_are_known() {
        let rules = load_rules().unwrap();
        for r in &rules {
            assert!(
                !r.desc_en.is_empty() && !r.desc_gu.is_empty(),
                "{} desc",
                r.id
            );
            assert!(
                r.needs_review,
                "{}: Gujarati wording must stay flagged until approved",
                r.id
            );
            for t in &r.tags {
                assert!(
                    [
                        "hindu",
                        "gujarati",
                        "jain",
                        "jain-shwetambar",
                        "jain-digambar",
                        "vrat",
                        "holiday",
                        "ekadashi"
                    ]
                    .contains(&t.as_str()),
                    "{}: unknown tag {t}",
                    r.id
                );
            }
            if r.tags.iter().any(|t| t.starts_with("jain-")) {
                assert!(
                    r.tags.iter().any(|t| t == "jain"),
                    "{} needs generic jain tag",
                    r.id
                );
            }
        }
        let cat = catalogue(&rules);
        assert_eq!(cat.len(), rules.len());
        assert!(rules.len() >= 115, "only {} rules", rules.len());
    }
}
