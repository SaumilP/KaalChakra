//! Small helpers: storage, fetching, civil-date arithmetic and labels.

use calendar_data::{City, DayRecord, FestivalInfo, YearData, FIRST_YEAR, LAST_YEAR};
use gloo_net::http::Request;
use i18n::Lang;
use serde::de::DeserializeOwned;

/// A request that has not answered in this long is abandoned, so a stalled mobile connection shows the retry
/// state instead of a skeleton that never ends.
const FETCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

pub async fn fetch<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let ctrl = web_sys::AbortController::new().ok();
    let timer = ctrl.clone().and_then(|c| {
        leptos::prelude::set_timeout_with_handle(move || c.abort(), FETCH_TIMEOUT).ok()
    });
    let mut req = Request::get(&url);
    if let Some(c) = &ctrl {
        req = req.abort_signal(Some(&c.signal()));
    }
    let out = async {
        let resp = req.send().await.map_err(|e| e.to_string())?;
        if !resp.ok() {
            return Err(format!("{} {}", resp.status(), url));
        }
        resp.json::<T>().await.map_err(|e| e.to_string())
    }
    .await;
    if let Some(h) = timer {
        h.clear();
    }
    out
}

thread_local! {
    static YEARS: std::cell::RefCell<std::collections::HashMap<(String, i32), YearData>> = Default::default();
}

/// One city-year of data, remembered for the life of the page so views share a single download.
pub async fn fetch_year(city: String, year: i32) -> Result<YearData, String> {
    let key = (city.clone(), year);
    if let Some(hit) = YEARS.with(|c| c.borrow().get(&key).cloned()) {
        return Ok(hit);
    }
    let yd = fetch::<YearData>(format!("/api/v1/{city}/{year}.json")).await?;
    YEARS.with(|c| c.borrow_mut().insert(key, yd.clone()));
    Ok(yd)
}

/// Days from `start` (inclusive, ISO date) for `n` days, fetching a second year when needed.
pub async fn fetch_range(city: String, start: String, n: i32) -> Result<Vec<DayRecord>, String> {
    let end = add_days(&start, n - 1);
    let (y0, y1) = (year_of(&start), year_of(&end));
    let mut all: Vec<DayRecord> = Vec::new();
    for y in y0..=y1 {
        if (FIRST_YEAR..=LAST_YEAR).contains(&y) {
            match fetch_year(city.clone(), y).await {
                Ok(yd) => all.extend(yd.days),
                // A missing later year (for example a lookahead past the generated data) is not fatal.
                Err(e) if all.is_empty() => return Err(e),
                Err(_) => break,
            }
        }
    }
    Ok(all
        .into_iter()
        .filter(|d| d.date.as_str() >= start.as_str() && d.date.as_str() <= end.as_str())
        .collect())
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load_pref(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

/// Forget a saved choice (used when a setting goes back to following the device).
pub fn remove_pref(key: &str) {
    if let Some(s) = storage() {
        let _ = s.remove_item(key);
    }
}

pub fn save_pref(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

/// Today's date in the given IANA time zone as `(year, month, day)`.
pub fn today_in(tz: &str) -> (i32, u32, u32) {
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"timeZone".into(), &tz.into());
    // The `en-CA` locale formats dates as `YYYY-MM-DD`.
    let text: String = js_sys::Date::new_0()
        .to_locale_date_string("en-CA", &opts.into())
        .into();
    let mut it = text.split('-').map(|p| p.parse::<i64>().unwrap_or(1));
    (
        it.next().unwrap_or(2026) as i32,
        it.next().unwrap_or(1) as u32,
        it.next().unwrap_or(1) as u32,
    )
}

/// Minutes since local midnight right now in the given IANA time zone (the selected city's, not the browser's).
pub fn minutes_now_in(tz: &str) -> i32 {
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"timeZone".into(), &tz.into());
    let _ = js_sys::Reflect::set(&opts, &"hour".into(), &"2-digit".into());
    let _ = js_sys::Reflect::set(&opts, &"minute".into(), &"2-digit".into());
    let _ = js_sys::Reflect::set(&opts, &"hourCycle".into(), &"h23".into());
    // `en-GB` formats as `HH:MM`.
    let text: String = js_sys::Date::new_0()
        .to_locale_string("en-GB", &opts.into())
        .into();
    parse_hhmm(&text)
}

/// `"14:05"` to minutes since midnight; anything unreadable becomes noon so the scene stays in daylight.
pub fn parse_hhmm(text: &str) -> i32 {
    let mut it = text.trim().split(':').map(|p| p.trim().parse::<i32>());
    match (it.next(), it.next()) {
        (Some(Ok(h)), Some(Ok(m))) if (0..24).contains(&h) && (0..60).contains(&m) => h * 60 + m,
        _ => 720,
    }
}

pub fn tz_of(city_id: &str) -> &'static str {
    calendar_data::city(city_id)
        .map(|c| c.tz)
        .unwrap_or("Asia/Kolkata")
}

// ---- civil dates (proleptic Gregorian, no time zones) --------------------------------------

pub fn iso(y: i32, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn parse_iso(s: &str) -> (i32, u32, u32) {
    let p = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok());
    (
        p(0, 4).unwrap_or(2026) as i32,
        p(5, 7).unwrap_or(1) as u32,
        p(8, 10).unwrap_or(1) as u32,
    )
}

pub fn year_of(date: &str) -> i32 {
    parse_iso(date).0
}
pub fn month_of(date: &str) -> u32 {
    parse_iso(date).1
}
pub fn day_of(date: &str) -> u32 {
    parse_iso(date).2
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y as i64 - 1 } else { y as i64 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

pub fn add_days(date: &str, n: i32) -> String {
    let (y, m, d) = parse_iso(date);
    let (y, m, d) = civil_from_days(days_from_civil(y, m, d) + n as i64);
    iso(y, m, d)
}

/// 0 = Sunday.
pub fn weekday_of(date: &str) -> u8 {
    let (y, m, d) = parse_iso(date);
    (days_from_civil(y, m, d) + 4).rem_euclid(7) as u8
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    let next = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    (days_from_civil(next.0, next.1, 1) - days_from_civil(y, m, 1)) as u32
}

/// Move by whole months, keeping the day of month where possible.
pub fn add_months(date: &str, delta: i32) -> String {
    let (y, m, d) = parse_iso(date);
    let idx = y * 12 + m as i32 - 1 + delta;
    let (ny, nm) = (idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1);
    iso(ny, nm, d.min(days_in_month(ny, nm)))
}

/// The Sunday on or before `date`.
pub fn week_start(date: &str) -> String {
    add_days(date, -(weekday_of(date) as i32))
}

pub fn in_supported_range(date: &str) -> bool {
    (FIRST_YEAR..=LAST_YEAR).contains(&year_of(date))
}

// ---- labels ----------------------------------------------------------------------------------

pub fn group_label(group: &str, lang: Lang) -> &'static str {
    let (gu, en) = match group {
        "gujarat" => ("ગુજરાત", "Gujarat"),
        "maharashtra" => ("મહારાષ્ટ્ર", "Maharashtra"),
        "india" => ("ભારતના અન્ય શહેરો", "Rest of India"),
        "uk" => ("યુનાઇટેડ કિંગડમ", "United Kingdom"),
        "europe" => ("યુરોપ", "Europe"),
        "usa" => ("અમેરિકા", "United States"),
        "canada" => ("કેનેડા", "Canada"),
        "africa" => ("આફ્રિકા", "Africa"),
        "gulf" => ("ખાડી દેશો", "Gulf"),
        _ => ("એશિયા-પેસિફિક", "Asia-Pacific"),
    };
    if lang == Lang::Gu {
        gu
    } else {
        en
    }
}

pub fn city_name(c: &City, lang: Lang) -> &'static str {
    if lang == Lang::Gu {
        c.name_gu
    } else {
        c.name_en
    }
}

pub fn fest_name(f: &FestivalInfo, lang: Lang) -> String {
    f.name(lang.code()).to_string()
}

/// Festivals that get the celebration layout on their day page: every public holiday (except the bank
/// closing) plus a curated list of the big Hindu, Gujarati and Jain days. The catalogue has no "major" flag.
pub fn is_major(f: &FestivalInfo) -> bool {
    const BIG: &[&str] = &[
        "ram_navami",
        "janmashtami",
        "raksha_bandhan",
        "ganesh_chaturthi",
        "dussehra",
        "navratri",
        "chaitra_navratri",
        "diwali",
        "dhanteras",
        "bestu_varas",
        "bhai_bij",
        "holika_dahan",
        "dhuleti",
        "maha_shivratri",
        "makar_sankranti",
        "hanuman_jayanti",
        "rath_yatra",
        "guru_purnima",
        "sharad_purnima",
        "akshaya_tritiya",
        "buddha_purnima",
        "mahavir_jayanti",
        "jain_diwali",
        "samvatsari",
    ];
    (f.tags.iter().any(|t| t == "holiday") && f.id != "bank_annual_closing")
        || BIG.contains(&f.id.as_str())
}

/// Tradition colour class (`fd-hindu|guj|jain|vrat|hol`) that sets `--tc`; follows `chip_class`.
pub fn kind_class(f: &FestivalInfo) -> &'static str {
    match chip_class(f) {
        "chip jain" => "fd-jain",
        "chip vrat" => "fd-vrat",
        "chip holiday" => "fd-hol",
        "chip gujarati" => "fd-guj",
        _ => "fd-hindu",
    }
}

pub fn chip_class(f: &FestivalInfo) -> &'static str {
    let has = |t: &str| f.tags.iter().any(|x| x == t);
    if has("jain") && !has("hindu") {
        "chip jain"
    } else if has("vrat") {
        "chip vrat"
    } else if has("holiday") && !has("hindu") && !has("gujarati") {
        "chip holiday"
    } else if has("gujarati") && !has("hindu") {
        "chip gujarati"
    } else {
        "chip"
    }
}

/// UI label: the main table first, then the web-specific table.
/// `12 June 2026` in the language's month name and digits.
pub fn long_date(l: Lang, date: &str) -> String {
    format!(
        "{} {} {}",
        i18n::number(l, day_of(date) as i64),
        i18n::gregorian_month(l, month_of(date)),
        i18n::number(l, year_of(date) as i64)
    )
}

/// Fetch a tradition profile (`api/v1/profiles/{id}.json`).
pub async fn fetch_profile(id: &str) -> Result<calendar_data::profile::Profile, String> {
    fetch(format!("/api/v1/profiles/{id}.json")).await
}

/// Fetch the day-by-day Tippani notes of a profile (`api/v1/profiles/{id}-days.json`).
pub async fn fetch_profile_days(id: &str) -> Result<calendar_data::profile::DayNotes, String> {
    fetch(format!("/api/v1/profiles/{id}-days.json")).await
}

/// Clock text for a time that depends on sunrise or sunset. On polar days (midnight sun or polar night) there is no
/// real sunrise or sunset, so it says so instead of showing the nominal 06:00 and 18:00 the data carries.
pub fn sun_clock(lang: Lang, d: &calendar_data::DayRecord, minutes: i32) -> String {
    if d.polar.is_some() {
        t(lang, "sun_na").to_string()
    } else {
        i18n::clock(lang, minutes)
    }
}

pub fn t(lang: Lang, key: &'static str) -> &'static str {
    let v = i18n::ui(lang, key);
    if v == key {
        i18n::web::ui(lang, key)
    } else {
        v
    }
}

/// Link target in the choghadiya Learn guide: the guide itself, or the section for one kind (anchor ids are the
/// English names, shared by every language's copy of the page).
pub fn cho_learn_href(lang: Lang, kind: Option<u8>) -> String {
    let base = learn_href(lang, "choghadiya");
    match kind {
        Some(k) => format!(
            "{base}#{}",
            ["udveg", "chal", "labh", "amrit", "kaal", "shubh", "rog"][(k % 7) as usize]
        ),
        None => base,
    }
}

/// Learn guides exist as static pages; Gujarati has its own copy under `/gu/learn`, every other language reads the
/// English pages (the i18n fallback). `slug` is empty for the index.
pub fn learn_href(lang: Lang, slug: &str) -> String {
    let base = if lang == Lang::Gu {
        "/gu/learn"
    } else {
        "/learn"
    };
    if slug.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{slug}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_text_parses() {
        assert_eq!(parse_hhmm("00:05"), 5);
        assert_eq!(parse_hhmm("23:59"), 1439);
        assert_eq!(parse_hhmm("garbage"), 720);
        assert_eq!(parse_hhmm("24:00"), 720);
    }

    #[test]
    fn date_math() {
        assert_eq!(add_days("2026-12-31", 1), "2027-01-01");
        assert_eq!(add_days("2024-02-28", 1), "2024-02-29");
        assert_eq!(weekday_of("2026-12-16"), 3); // Wednesday
        assert_eq!(weekday_of("1970-01-01"), 4); // Thursday
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(add_months("2026-01-31", 1), "2026-02-28");
        assert_eq!(week_start("2026-12-16"), "2026-12-13");
    }

    #[test]
    fn choghadiya_links_point_at_kind_sections() {
        assert_eq!(cho_learn_href(Lang::En, None), "/learn/choghadiya");
        assert_eq!(
            cho_learn_href(Lang::Gu, Some(3)),
            "/gu/learn/choghadiya#amrit"
        );
        assert_eq!(cho_learn_href(Lang::Hi, Some(4)), "/learn/choghadiya#kaal");
    }

    #[test]
    fn learn_links_follow_language() {
        assert_eq!(learn_href(Lang::Gu, ""), "/gu/learn");
        assert_eq!(learn_href(Lang::Gu, "choghadiya"), "/gu/learn/choghadiya");
        assert_eq!(learn_href(Lang::En, "choghadiya"), "/learn/choghadiya");
        assert_eq!(learn_href(Lang::Hi, ""), "/learn");
    }
}
