//! Small purpose-built endpoints derived from the year files: per-month files, a columnar `*.min.json`,
//! `today.json` and `next-festivals.json`. All are pure functions of already computed data.

use calendar_data::{
    DayRecord, FestivalInfo, MonthData, NextFestivals, TodayData, UpcomingFestival, YearData,
    SCHEMA_VERSION,
};
use chrono::{DateTime, Datelike, NaiveDate};
use serde_json::{json, Value};

/// Number of days in `today.json` (the build day plus six more).
pub const TODAY_DAYS: usize = 7;
/// Maximum entries in `next-festivals.json`.
pub const NEXT_FESTIVALS: usize = 30;

/// Split a year into twelve month files (`MM` is `01`..`12`).
pub fn months(year: &YearData) -> Vec<(u32, MonthData)> {
    (1..=12)
        .map(|m| {
            let prefix = format!("{:04}-{:02}-", year.year, m);
            let days = year
                .days
                .iter()
                .filter(|d| d.date.starts_with(&prefix))
                .cloned()
                .collect();
            (
                m,
                MonthData {
                    schema: SCHEMA_VERSION,
                    city: year.city.clone(),
                    year: year.year,
                    month: m,
                    tz: year.tz.clone(),
                    days,
                },
            )
        })
        .collect()
}

/// Columnar form of a year: one array per field, dates implied from `start` onward, about a third of the
/// size of the object form once compressed. Absent moonrise or moonset are `null`.
pub fn columnar(year: &YearData) -> Value {
    let d = &year.days;
    let col =
        |f: &dyn Fn(&DayRecord) -> Value| -> Value { Value::Array(d.iter().map(f).collect()) };
    json!({
        "schema": year.schema,
        "city": year.city,
        "year": year.year,
        "tz": year.tz,
        "start": d.first().map(|x| x.date.clone()),
        "count": d.len(),
        "columns": {
            "weekday": col(&|x| json!(x.weekday)),
            "sunrise": col(&|x| json!(x.sunrise)),
            "sunset": col(&|x| json!(x.sunset)),
            "next_sunrise": col(&|x| json!(x.next_sunrise)),
            "moonrise": col(&|x| json!(x.moonrise)),
            "moonset": col(&|x| json!(x.moonset)),
            "sunrise_c": col(&|x| json!(x.sunrise_c)),
            "sunset_c": col(&|x| json!(x.sunset_c)),
            "next_sunrise_c": col(&|x| json!(x.next_sunrise_c)),
            "moonrise_c": col(&|x| json!(x.moonrise_c)),
            "moonset_c": col(&|x| json!(x.moonset_c)),
            "tithi": col(&|x| json!(x.tithi.index)),
            "tithi_ends": col(&|x| json!(x.tithi.ends)),
            "nakshatra": col(&|x| json!(x.nakshatra.index)),
            "nakshatra_ends": col(&|x| json!(x.nakshatra.ends)),
            "rashi": col(&|x| json!(x.rashi.as_ref().map(|r| r.index))),
            "rashi_ends": col(&|x| json!(x.rashi.as_ref().map(|r| r.ends))),
            "yoga": col(&|x| json!(x.yoga.index)),
            "yoga_ends": col(&|x| json!(x.yoga.ends)),
            "karana": col(&|x| json!(x.karana.index)),
            "karana_ends": col(&|x| json!(x.karana.ends)),
            "month": col(&|x| json!(x.month)),
            "adhik": col(&|x| json!(x.adhik as u8)),
            "paksha": col(&|x| json!(x.paksha)),
            "tithi_in_paksha": col(&|x| json!(x.tithi_in_paksha)),
            "vikram_samvat": col(&|x| json!(x.vikram_samvat)),
            "shaka": col(&|x| json!(x.shaka)),
            "utc_offset": col(&|x| json!(x.utc_offset)),
            "festivals": col(&|x| json!(x.festivals)),
        }
    })
}

/// City-local ISO date for a Unix timestamp, given the city's UTC offset in minutes.
pub fn local_date(unix_secs: i64, offset_minutes: i32) -> String {
    let t = DateTime::from_timestamp(unix_secs + offset_minutes as i64 * 60, 0)
        .expect("timestamp in range")
        .naive_utc()
        .date();
    format!("{:04}-{:02}-{:02}", t.year(), t.month(), t.day())
}

/// Every day of the given year files in date order (years must be one city).
fn all_days(years: &[YearData]) -> Vec<&DayRecord> {
    let mut v: Vec<&DayRecord> = years.iter().flat_map(|y| y.days.iter()).collect();
    v.sort_by(|a, b| a.date.cmp(&b.date));
    v.dedup_by(|a, b| a.date == b.date);
    v
}

/// `today.json` for `today` (city-local ISO date), or `None` when the data does not cover it.
pub fn today(years: &[YearData], today: &str) -> Option<TodayData> {
    let first = years.first()?;
    let days = all_days(years);
    let at = days.iter().position(|d| d.date == today)?;
    Some(TodayData {
        schema: SCHEMA_VERSION,
        city: first.city.clone(),
        tz: first.tz.clone(),
        generated_for: today.to_string(),
        days: days[at..]
            .iter()
            .take(TODAY_DAYS)
            .map(|d| (*d).clone())
            .collect(),
    })
}

fn days_between(from: &str, to: &str) -> u32 {
    let p = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").expect("ISO date");
    (p(to) - p(from)).num_days().max(0) as u32
}

/// `next-festivals.json`: up to [`NEXT_FESTIVALS`] festival entries from `today` onward.
pub fn next_festivals(
    years: &[YearData],
    info: &[FestivalInfo],
    today: &str,
) -> Option<NextFestivals> {
    let first = years.first()?;
    let mut out = Vec::new();
    'days: for d in all_days(years)
        .into_iter()
        .filter(|d| d.date.as_str() >= today)
    {
        for id in &d.festivals {
            let Some(f) = info.iter().find(|f| &f.id == id) else {
                continue;
            };
            out.push(UpcomingFestival {
                date: d.date.clone(),
                days_away: days_between(today, &d.date),
                weekday: d.weekday,
                id: f.id.clone(),
                name_gu: f.name_gu.clone(),
                name_en: f.name_en.clone(),
                names: f.names.clone(),
                tags: f.tags.clone(),
                tithi: d.tithi.index,
                month: d.month,
                paksha: d.paksha,
            });
            if out.len() >= NEXT_FESTIVALS {
                break 'days;
            }
        }
    }
    Some(NextFestivals {
        schema: SCHEMA_VERSION,
        city: first.city.clone(),
        generated_for: today.to_string(),
        festivals: out,
    })
}

/// ISO date `n` days after `date`.
pub fn add_days(date: &str, n: i64) -> String {
    let d =
        NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("ISO date") + chrono::Duration::days(n);
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}
