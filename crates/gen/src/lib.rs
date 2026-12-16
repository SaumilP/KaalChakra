//! KalaChakra data generator library: builds year data, festival resolution and `.ics` feeds.

use astro::{calendar_date, julian_day, GeoLocation, SwissBackend};
use calendar_data::{
    minutes_since_local_midnight as minutes, City, DayRecord, FestivalInfo, LimbRecord, YearData,
    SCHEMA_VERSION,
};
use festivals::{resolve, DayContext, Rule};
use panchang::{day_panchang, DayPanchang};
pub mod endpoints;
pub mod share;

use std::{fs, path::PathBuf};

/// UTC offset in minutes (east positive, daylight saving included) of the city's zone at local noon on a date.
pub fn utc_offset_minutes(c: &City, y: i32, m: u32, d: u32) -> i32 {
    use chrono::{NaiveDate, Offset, TimeZone};
    let tz: chrono_tz::Tz = c.tz.parse().expect("valid IANA zone");
    let noon = NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let off = tz
        .from_local_datetime(&noon)
        .earliest()
        .expect("noon exists")
        .offset()
        .fix();
    off.local_minus_utc() / 60
}

/// The city's location with the UTC offset valid on the given civil date.
pub fn location(c: &City, offset_minutes: i32) -> GeoLocation {
    GeoLocation {
        longitude: c.longitude,
        latitude: c.latitude,
        altitude: c.altitude,
        utc_offset_hours: offset_minutes as f64 / 60.0,
    }
}

pub fn limb(l: panchang::Limb, midnight: f64) -> LimbRecord {
    LimbRecord {
        index: l.index,
        ends: minutes(l.ends, midnight),
    }
}

pub struct Computed {
    date: (i32, u32, u32),
    offset: i32,
    midnight: f64,
    p: DayPanchang,
}

/// Compute one year (plus margin days either side so festivals at the edges resolve).
pub fn build_year(eph: &SwissBackend, rules: &[Rule], c: &City, year: i32) -> YearData {
    const MARGIN_BEFORE: i32 = 6;
    const MARGIN_AFTER: i32 = 12;
    let first = julian_day(year, 1, 1.0);
    let last = julian_day(year, 12, 31.0);
    let total = (last - first) as i32 + 1;

    let mut days: Vec<Computed> = Vec::new();
    for k in -MARGIN_BEFORE..total + MARGIN_AFTER {
        let (y, m, d, _) = calendar_date(first + k as f64 + 0.01);
        let offset = utc_offset_minutes(c, y, m, d);
        let loc = location(c, offset);
        let p = day_panchang(eph, y, m, d, &loc).expect("panchang for day");
        days.push(Computed {
            date: (y, m, d),
            offset,
            midnight: julian_day(y, m, d as f64) - offset as f64 / 1440.0,
            p,
        });
    }
    let ctx: Vec<DayContext> = days
        .iter()
        .map(|d| DayContext {
            date: d.date,
            midnight: d.midnight,
            sunrise: d.p.sunrise,
            sunset: d.p.sunset,
            next_sunrise: d.p.next_sunrise,
            moonrise: d.p.moonrise,
        })
        .collect();
    let fest = resolve(eph, rules, &ctx).expect("festival resolution");

    let records = days
        .iter()
        .zip(fest)
        .skip(MARGIN_BEFORE as usize)
        .take(total as usize)
        .map(|(d, festivals)| {
            let p = &d.p;
            let cal = &p.calendar;
            DayRecord {
                date: format!("{:04}-{:02}-{:02}", d.date.0, d.date.1, d.date.2),
                weekday: p.weekday,
                sunrise: minutes(p.sunrise, d.midnight),
                sunset: minutes(p.sunset, d.midnight),
                next_sunrise: minutes(p.next_sunrise, d.midnight),
                moonrise: p.moonrise.map(|t| minutes(t, d.midnight)),
                moonset: p.moonset.map(|t| minutes(t, d.midnight)),
                tithi: limb(p.tithi, d.midnight),
                nakshatra: limb(p.nakshatra, d.midnight),
                yoga: limb(p.yoga, d.midnight),
                karana: limb(p.karana, d.midnight),
                month: cal.month.number,
                adhik: cal.month.adhik,
                paksha: (cal.paksha == panchang::calendar::Paksha::Krishna) as u8,
                tithi_in_paksha: cal.tithi_in_paksha,
                vikram_samvat: cal.vikram_samvat,
                shaka: cal.shaka,
                utc_offset: d.offset,
                festivals,
            }
        })
        .collect();
    YearData {
        schema: SCHEMA_VERSION,
        city: c.id.to_string(),
        year,
        tz: c.tz.to_string(),
        days: records,
    }
}

pub fn write(path: PathBuf, contents: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

pub fn ics_escape(s: &str) -> String {
    s.replace('\\', r"\\")
        .replace(';', r"\;")
        .replace(',', r"\,")
}

/// A subscribable calendar with one all-day event per festival day whose tags include `tradition`.
pub fn ics(city: &City, tradition: &str, years: &[YearData], info: &[FestivalInfo]) -> String {
    let title = match tradition {
        "all" => "KalaChakra (કાળચક્ર)".to_string(),
        t => format!("KalaChakra: {t}"),
    };
    let mut s = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//KalaChakra//Panchang//GU\r\nCALSCALE:GREGORIAN\r\n");
    s += &format!(
        "X-WR-CALNAME:{} - {}\r\nX-WR-TIMEZONE:{}\r\n",
        ics_escape(&title),
        ics_escape(city.name_en),
        city.tz
    );
    for y in years {
        for d in &y.days {
            for id in &d.festivals {
                let Some(f) = info.iter().find(|f| &f.id == id) else {
                    continue;
                };
                if tradition != "all" && !f.tags.iter().any(|t| t == tradition) {
                    continue;
                }
                let ymd = d.date.replace('-', "");
                s += &format!(
                    "BEGIN:VEVENT\r\nUID:{id}-{ymd}-{}@kalachakra\r\nDTSTAMP:20260101T000000Z\r\nDTSTART;VALUE=DATE:{ymd}\r\nSUMMARY:{}\r\nDESCRIPTION:{}\r\nTRANSP:TRANSPARENT\r\nEND:VEVENT\r\n",
                    city.id,
                    ics_escape(&f.name_gu),
                    ics_escape(&f.name_en),
                );
            }
        }
    }
    s + "END:VCALENDAR\r\n"
}
