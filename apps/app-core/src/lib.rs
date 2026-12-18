//! Shared logic for the native KaalChakra shells (desktop now; Android and iOS reuse it).
//!
//! Everything here is pure: the shell passes "now" and a closure that reads bundled data files, and gets back values to
//! show (tray summary), notifications that became due, or a validated web route for a deep link. There is no windowing,
//! no clock and no network, so it is unit-tested on every platform without a display server.

use calendar_data::{city, DayRecord, FestivalInfo, YearData, SCHEMA_VERSION};
use reminders::date::Civil;
use reminders::{Preferences, Reminder};
use serde::{Deserialize, Serialize};

pub use reminders;

pub mod render;

/// URL scheme registered by the shells: `kaalchakra://day/2026-11-08`.
pub const DEEP_LINK_SCHEME: &str = "kaalchakra";

/// A desktop reminder that fired more than this many minutes ago is dropped (the computer was asleep or off).
pub const MAX_LATE_MINUTES: i64 = 15;

/// Settings the native shell keeps in a small local file. City and language follow the web UI (which stores them as
/// `kc_city` and `kc_lang`); `notifications` is the only setting that lives in the shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopPrefs {
    /// City id from the bundled list.
    pub city: String,
    /// A supported interface language code (`gu`, `en`, `hi`, ...).
    pub lang: String,
    /// Whether local notifications are on.
    pub notifications: bool,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        DesktopPrefs {
            city: "ahmedabad".into(),
            lang: "gu".into(),
            notifications: true,
        }
    }
}

impl DesktopPrefs {
    /// Update from values the web UI reported. Unknown cities and languages are ignored, so a bad value can never
    /// point the shell at a data file that does not exist. Returns true when something changed.
    pub fn update_from_web(&mut self, new_city: Option<&str>, new_lang: Option<&str>) -> bool {
        let before = self.clone();
        if let Some(c) = new_city.filter(|c| city(c).is_some()) {
            self.city = c.to_string();
        }
        if let Some(l) = new_lang.and_then(i18n::Lang::parse).map(|l| l.code()) {
            self.lang = l.to_string();
        }
        *self != before
    }

    /// Parse the stored file, falling back to the defaults for anything unreadable or invalid.
    pub fn from_json(s: &str) -> DesktopPrefs {
        let mut p: DesktopPrefs = serde_json::from_str(s).unwrap_or_default();
        let (c, l) = (p.city.clone(), p.lang.clone());
        p = DesktopPrefs {
            notifications: p.notifications,
            ..DesktopPrefs::default()
        };
        p.update_from_web(Some(&c), Some(&l));
        p
    }

    /// Serialise for the settings file.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("prefs serialise")
    }

    /// An interface label in the current language (menus and window title go through `crates/i18n` like the web UI).
    pub fn label(&self, key: &'static str) -> &'static str {
        i18n::ui(i18n::Lang::from_code(&self.lang), key)
    }

    /// The reminder preferences for this city and language (everything else at the crate defaults).
    pub fn reminder_prefs(&self) -> Preferences {
        Preferences {
            city: self.city.clone(),
            lang: self.lang.clone(),
            ..Preferences::default()
        }
    }
}

/// Window title: both names, as the web page title does.
pub fn window_title() -> String {
    format!(
        "{} · {}",
        i18n::ui(i18n::Lang::Gu, "app_name"),
        i18n::ui(i18n::Lang::En, "app_name")
    )
}

/// Generated data for one city, read from the bundled static API.
#[derive(Debug, Clone)]
pub struct DataSet {
    /// Year files, ascending.
    pub years: Vec<YearData>,
    /// Festival catalogue.
    pub info: Vec<FestivalInfo>,
}

/// Load `years` of `city` plus the festival catalogue through `read`, which maps a path such as
/// `api/v1/ahmedabad/2026.json` to the file's bytes. Missing years are skipped; no year at all is an error. A file
/// with another schema version is rejected, so an old cache can never be read by a newer app.
pub fn load(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    city_id: &str,
    years: &[i32],
) -> Result<DataSet, String> {
    if city(city_id).is_none() {
        return Err(format!("unknown city {city_id}"));
    }
    let info: Vec<FestivalInfo> = read("api/v1/festivals.json")
        .ok_or("festivals.json is missing")
        .and_then(|b| serde_json::from_slice(&b).map_err(|_| "festivals.json is invalid"))?;
    let mut out = Vec::new();
    for y in years {
        let Some(bytes) = read(&format!("api/v1/{city_id}/{y}.json")) else {
            continue;
        };
        let yd: YearData =
            serde_json::from_slice(&bytes).map_err(|e| format!("{city_id} {y}: {e}"))?;
        if yd.schema != SCHEMA_VERSION {
            return Err(format!(
                "{city_id} {y}: data schema {} but this app reads {SCHEMA_VERSION}",
                yd.schema
            ));
        }
        out.push(yd);
    }
    if out.is_empty() {
        return Err(format!("no data for {city_id} in {years:?}"));
    }
    Ok(DataSet { years: out, info })
}

/// The years worth loading at `now`: last year (late reminders), this year and the next.
pub fn years_around(now_utc_minutes: i64) -> Vec<i32> {
    let y = Civil::from_days(now_utc_minutes.div_euclid(1440)).y;
    vec![y - 1, y, y + 1]
}

fn record<'a>(years: &'a [YearData], date: &str) -> Option<&'a DayRecord> {
    years
        .iter()
        .flat_map(|y| y.days.iter())
        .find(|d| d.date == date)
}

/// The city's local date and UTC offset at an instant (minutes since the Unix epoch), from the day data's own offsets.
/// `None` when the data has no day near that instant.
pub fn local_date(years: &[YearData], now_utc_minutes: i64) -> Option<(Civil, i32)> {
    let utc_day = Civil::from_days(now_utc_minutes.div_euclid(1440));
    let offset = record(years, &utc_day.iso())
        .or_else(|| record(years, &utc_day.plus_days(1).iso()))
        .or_else(|| record(years, &utc_day.plus_days(-1).iso()))?
        .utc_offset;
    let local = now_utc_minutes + i64::from(offset);
    Some((Civil::from_days(local.div_euclid(1440)), offset))
}

/// What the tray menu shows for today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraySummary {
    /// Tooltip and first menu line: tithi and month.
    pub title: String,
    /// Tithi, paksha, nakshatra.
    pub panchang_line: String,
    /// Festival names for today, or `None`.
    pub festival_line: Option<String>,
    /// Rahu kaal.
    pub rahu_line: String,
    /// Sunrise and sunset.
    pub sun_line: String,
}

/// The tray summary for the local date at `now`, localised by `prefs.lang`. `None` when the data does not cover it.
pub fn tray_summary(
    prefs: &DesktopPrefs,
    data: &DataSet,
    now_utc_minutes: i64,
) -> Option<TraySummary> {
    let (today, _) = local_date(&data.years, now_utc_minutes)?;
    let rp = prefs.reminder_prefs();
    let snap = reminders::snapshot(&rp, &data.years, &data.info, today)?;
    let d = snap.days.first()?;
    let lang = rp.language();
    let label = |k| i18n::ui(lang, k);
    let festival_line = (!d.festivals.is_empty()).then(|| {
        d.festivals
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    });
    Some(TraySummary {
        title: format!("{} · {}", d.tithi, d.month),
        panchang_line: format!("{}: {}", label("nakshatra"), d.nakshatra),
        festival_line,
        rahu_line: format!("{}: {}", label("rahu"), d.rahu_text),
        sun_line: format!(
            "{} {} · {} {}",
            label("sunrise"),
            d.sunrise_text,
            label("sunset"),
            d.sunset_text
        ),
    })
}

/// Reminders that became due in `(last_checked, now]` (both minutes since the Unix epoch). The shell calls this on a
/// timer and then sets `last_checked = now`; a reminder is therefore delivered once. When the computer was asleep, the
/// window is cut to the last [`MAX_LATE_MINUTES`] so a long sleep does not replay old notifications.
pub fn due_reminders(
    prefs: &DesktopPrefs,
    data: &DataSet,
    last_checked: i64,
    now: i64,
) -> Vec<Reminder> {
    if !prefs.notifications || now <= last_checked {
        return Vec::new();
    }
    let since = last_checked.max(now - MAX_LATE_MINUTES);
    let Some((today, _)) = local_date(&data.years, now) else {
        return Vec::new();
    };
    let mut rp = prefs.reminder_prefs();
    rp.look_ahead_days = 3;
    rp.max_pending = 500;
    // `schedule` drops reminders at or before its `now`, which is exactly the window start.
    reminders::schedule(&rp, &data.years, &data.info, today.plus_days(-1), since)
        .into_iter()
        .filter(|r| r.epoch_minutes <= now)
        .collect()
}

/// A validated in-app destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route(pub String);

impl Route {
    /// The hash the web app understands (`#/day/2026-11-08`).
    pub fn hash(&self) -> String {
        format!("#/{}", self.0)
    }
}

/// Parse `kaalchakra://<view>[/<date|month|year>]` into a route. Only the web app's own views and well-formed dates
/// are accepted, so a hostile link cannot inject anything into the page.
pub fn parse_deep_link(url: &str) -> Option<Route> {
    let rest = url
        .strip_prefix(DEEP_LINK_SCHEME)?
        .strip_prefix("://")?
        .trim_end_matches('/');
    let rest = rest.split(['?', '#']).next()?;
    let mut parts = rest.splitn(2, '/');
    let view = parts.next()?;
    let arg = parts.next();
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    match (view, arg) {
        ("today" | "month" | "week" | "year" | "festivals" | "day", None) => {
            Some(Route(view.to_string()))
        }
        ("day" | "week", Some(d)) if Civil::parse(d).is_some() => {
            Some(Route(format!("{view}/{d}")))
        }
        ("month", Some(m))
            if m.len() == 7
                && m.as_bytes()[4] == b'-'
                && digits(&m[..4], 4)
                && digits(&m[5..], 2)
                && (1..=12).contains(&m[5..].parse::<u32>().ok()?) =>
        {
            Some(Route(format!("month/{m}")))
        }
        ("year", Some(y)) if digits(y, 4) => Some(Route(format!("year/{y}"))),
        _ => None,
    }
}

/// The deep link that opens the day a reminder is about (the date part of `when_local`).
pub fn deep_link_for(reminder: &Reminder) -> String {
    let date = reminder.when_local.get(..10).unwrap_or("");
    format!("{DEEP_LINK_SCHEME}://day/{date}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use astro::SwissBackend;
    use festivals::{catalogue, load_rules};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    /// Ahmedabad 2026 and 2027 served like the bundled static API.
    fn files() -> &'static (HashMap<String, Vec<u8>>, DataSet) {
        static F: OnceLock<(HashMap<String, Vec<u8>>, DataSet)> = OnceLock::new();
        F.get_or_init(|| {
            let eph = SwissBackend::new().expect("ephemeris");
            let rules = load_rules().expect("rules");
            let c = city("ahmedabad").unwrap();
            let mut m = HashMap::new();
            for y in [2026, 2027] {
                let yd = gen::build_year(&eph, &rules, c, y);
                m.insert(
                    format!("api/v1/ahmedabad/{y}.json"),
                    serde_json::to_vec(&yd).unwrap(),
                );
            }
            m.insert(
                "api/v1/festivals.json".into(),
                serde_json::to_vec(&catalogue(&rules)).unwrap(),
            );
            let read = |p: &str| m.get(p).cloned();
            let data = load(&read, "ahmedabad", &[2025, 2026, 2027]).unwrap();
            (m, data)
        })
    }

    /// Minutes since the epoch for a UTC date and time.
    fn utc(date: &str, h: i64, m: i64) -> i64 {
        Civil::parse(date).unwrap().to_days() * 1440 + h * 60 + m
    }

    #[test]
    fn load_skips_missing_years_and_rejects_bad_input() {
        let (m, data) = files();
        assert_eq!(data.years.len(), 2);
        let read = |p: &str| m.get(p).cloned();
        assert!(load(&read, "nowhere", &[2026]).is_err());
        assert!(load(&read, "ahmedabad", &[1999]).is_err());
        let mut old: YearData = data.years[0].clone();
        old.schema += 1;
        let bad = |p: &str| {
            if p.ends_with("2026.json") {
                Some(serde_json::to_vec(&old).unwrap())
            } else {
                m.get(p).cloned()
            }
        };
        assert!(load(&bad, "ahmedabad", &[2026])
            .unwrap_err()
            .contains("schema"));
        assert!(load(&|_| None, "ahmedabad", &[2026]).is_err());
    }

    #[test]
    fn local_date_crosses_midnight_in_india() {
        let (_, data) = files();
        // 20:00 UTC on 7 Nov is 01:30 on 8 Nov in India (UTC+5:30).
        let (d, off) = local_date(&data.years, utc("2026-11-07", 20, 0)).unwrap();
        assert_eq!((d.iso().as_str(), off), ("2026-11-08", 330));
        assert!(local_date(&data.years, utc("2031-01-01", 0, 0)).is_none());
    }

    #[test]
    fn tray_summary_for_diwali_2026_in_both_languages() {
        let (_, data) = files();
        let now = utc("2026-11-08", 5, 0); // 10:30 IST, Diwali per docs/REVIEW.md sources
        let en = DesktopPrefs {
            lang: "en".into(),
            ..DesktopPrefs::default()
        };
        let s = tray_summary(&en, data, now).unwrap();
        assert!(
            s.festival_line.as_deref().unwrap().contains("Diwali"),
            "{s:?}"
        );
        assert!(s.rahu_line.starts_with("Rahu kaal: "));
        assert!(s.sun_line.contains("Sunrise"));
        let gu = tray_summary(&DesktopPrefs::default(), data, now).unwrap();
        assert!(gu.rahu_line.starts_with("રાહુકાળ"), "{gu:?}");
        assert!(tray_summary(&en, data, utc("2031-01-01", 0, 0)).is_none());
    }

    #[test]
    fn due_reminders_fire_once_and_only_when_due() {
        let (_, data) = files();
        let prefs = DesktopPrefs {
            lang: "en".into(),
            ..DesktopPrefs::default()
        };
        // The evening-before reminder for Diwali is 19:00 IST on 7 Nov = 13:30 UTC.
        let at = utc("2026-11-07", 13, 30);
        let hit = due_reminders(&prefs, data, at - 1, at);
        assert!(hit.iter().any(|r| r.id.contains(":diwali:")), "{hit:#?}");
        assert!(hit.iter().all(|r| r.epoch_minutes == at));
        // Delivered once: the next window starts where the last one ended.
        assert!(due_reminders(&prefs, data, at, at + 1).is_empty());
        // Before it is due nothing fires.
        assert!(due_reminders(&prefs, data, at - 10, at - 1)
            .iter()
            .all(|r| !r.id.contains(":diwali:")));
    }

    #[test]
    fn due_reminders_respect_toggle_and_do_not_replay_after_sleep() {
        let (_, data) = files();
        let at = utc("2026-11-07", 13, 30);
        let off = DesktopPrefs {
            notifications: false,
            ..DesktopPrefs::default()
        };
        assert!(due_reminders(&off, data, at - 1, at).is_empty());
        // The computer slept for two days: the old reminder is not replayed.
        let on = DesktopPrefs::default();
        assert!(due_reminders(&on, data, at - 2 * 1440, at + 120)
            .iter()
            .all(|r| r.epoch_minutes > at + 120 - MAX_LATE_MINUTES));
    }

    #[test]
    fn prefs_ignore_invalid_values_and_round_trip() {
        let mut p = DesktopPrefs::default();
        assert!(!p.update_from_web(Some("../../etc/passwd"), Some("fr")));
        assert!(p.update_from_web(Some("vadodara"), Some("hi")));
        assert_eq!(p.lang, "hi");
        assert!(p.update_from_web(None, Some("en")));
        assert!(!p.update_from_web(Some("vadodara"), None));
        assert_eq!(DesktopPrefs::from_json(&p.to_json()), p);
        assert_eq!(DesktopPrefs::from_json("not json"), DesktopPrefs::default());
        let hostile =
            DesktopPrefs::from_json(r#"{"city":"x/../y","lang":"zz","notifications":false}"#);
        assert_eq!(
            (hostile.city.as_str(), hostile.lang.as_str()),
            ("ahmedabad", "gu")
        );
        assert!(!hostile.notifications);
    }

    #[test]
    fn deep_links_accept_known_routes_only() {
        let ok = |u: &str| parse_deep_link(u).map(|r| r.hash());
        assert_eq!(
            ok("kaalchakra://day/2026-11-08").as_deref(),
            Some("#/day/2026-11-08")
        );
        assert_eq!(ok("kaalchakra://festivals").as_deref(), Some("#/festivals"));
        assert_eq!(
            ok("kaalchakra://festivals/").as_deref(),
            Some("#/festivals")
        );
        assert_eq!(
            ok("kaalchakra://month/2026-11?x=1").as_deref(),
            Some("#/month/2026-11")
        );
        assert_eq!(ok("kaalchakra://year/2027").as_deref(), Some("#/year/2027"));
        for bad in [
            "https://day/2026-11-08",
            "kaalchakra://day/2026-13-40",
            "kaalchakra://month/2026-13",
            "kaalchakra://admin",
            "kaalchakra://day/2026-11-08'+alert(1)+'",
            "kaalchakra://year/20x7",
            "kaalchakra://today/extra",
            "kaalchakra:day/2026-11-08",
        ] {
            assert_eq!(parse_deep_link(bad), None, "{bad}");
        }
    }

    #[test]
    fn reminder_deep_link_points_at_its_day() {
        let (_, data) = files();
        let at = utc("2026-11-07", 13, 30);
        let r = due_reminders(&DesktopPrefs::default(), data, at - 1, at)
            .into_iter()
            .find(|r| r.id.contains(":diwali:"))
            .unwrap();
        assert_eq!(deep_link_for(&r), "kaalchakra://day/2026-11-07");
        assert!(parse_deep_link(&deep_link_for(&r)).is_some());
    }
}
