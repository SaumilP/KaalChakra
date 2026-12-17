//! KaalChakra data generator library: builds year data, festival resolution and `.ics` feeds.

use astro::eclipse::{Eclipse, EclipseKind};
use astro::{calendar_date, julian_day, GeoLocation, SwissBackend};
use calendar_data::{
    City, DayRecord, EclipseRecord, FestivalInfo, LimbRecord, YearData, SCHEMA_VERSION,
};
use festivals::{resolve, DayContext, Rule};
use panchang::{day_panchang, DayPanchang};
pub mod endpoints;
pub mod regional;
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

/// UTC offset in minutes at an exact instant (JD, UT). Used so limb times on a daylight-saving switch day
/// are shown in the wall-clock time in force at that moment, not at noon.
pub fn utc_offset_at(c: &City, jd_ut: f64) -> i32 {
    use chrono::{DateTime, Offset, TimeZone};
    let tz: chrono_tz::Tz = c.tz.parse().expect("valid IANA zone");
    let secs = ((jd_ut - 2440587.5) * 86400.0).round() as i64;
    let utc = DateTime::from_timestamp(secs, 0).expect("representable instant");
    tz.offset_from_utc_datetime(&utc.naive_utc())
        .fix()
        .local_minus_utc()
        / 60
}

/// Wall-clock minutes since 00:00 of the civil date whose naive midnight is `date_jd` (a plain calendar JD),
/// using the offset in force at the instant itself.
pub fn wall_minutes(c: &City, jd_ut: f64, date_jd: f64) -> i32 {
    let off = utc_offset_at(c, jd_ut) as f64;
    ((jd_ut + off / 1440.0 - date_jd) * 1440.0).round() as i32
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

pub fn limb(c: &City, l: panchang::Limb, date_jd: f64) -> LimbRecord {
    LimbRecord {
        index: l.index,
        ends: wall_minutes(c, l.ends, date_jd),
    }
}

pub struct Computed {
    date: (i32, u32, u32),
    offset: i32,
    /// Local midnight using the noon offset (for festival rules).
    midnight: f64,
    /// Naive calendar JD of the date at 00:00, the zero of wall-clock minutes.
    date_jd: f64,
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
            date_jd: julian_day(y, m, d as f64),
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

    // Eclipses, bucketed by the civil date of their greatest phase.
    let loc0 = location(c, utc_offset_minutes(c, year, 1, 1));
    let jd_lo = first - MARGIN_BEFORE as f64 - 2.0;
    let jd_hi = last + 3.0;
    let eclipses = eph.eclipses(jd_lo, jd_hi, &loc0).expect("eclipse search");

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
                sunrise: wall_minutes(c, p.sunrise, d.date_jd),
                sunset: wall_minutes(c, p.sunset, d.date_jd),
                next_sunrise: wall_minutes(c, p.next_sunrise, d.date_jd),
                moonrise: p.moonrise.map(|t| wall_minutes(c, t, d.date_jd)),
                moonset: p.moonset.map(|t| wall_minutes(c, t, d.date_jd)),
                sunrise_c: Some(wall_minutes(c, p.sunrise_centre, d.date_jd)),
                sunset_c: Some(wall_minutes(c, p.sunset_centre, d.date_jd)),
                next_sunrise_c: Some(wall_minutes(c, p.next_sunrise_centre, d.date_jd)),
                moonrise_c: p.moonrise_centre.map(|t| wall_minutes(c, t, d.date_jd)),
                moonset_c: p.moonset_centre.map(|t| wall_minutes(c, t, d.date_jd)),
                tithi: limb(c, p.tithi, d.date_jd),
                nakshatra: limb(c, p.nakshatra, d.date_jd),
                rashi: Some(limb(c, p.rashi, d.date_jd)),
                yoga: limb(c, p.yoga, d.date_jd),
                karana: limb(c, p.karana, d.date_jd),
                month: cal.month.number,
                adhik: cal.month.adhik,
                paksha: (cal.paksha == panchang::calendar::Paksha::Krishna) as u8,
                tithi_in_paksha: cal.tithi_in_paksha,
                vikram_samvat: cal.vikram_samvat,
                shaka: cal.shaka,
                utc_offset: d.offset,
                festivals,
                polar: p.polar.map(|k| k.id().to_string()),
                eclipses: eclipse_records(c, &eclipses, d.date_jd),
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

/// Eclipse records for the civil date whose naive midnight is `date_jd`.
fn eclipse_records(c: &City, all: &[Eclipse], date_jd: f64) -> Vec<EclipseRecord> {
    let day_of = |t: f64| {
        let off = utc_offset_at(c, t) as f64 / 1440.0;
        (t + off - date_jd).floor() == 0.0
    };
    let round3 = |x: f64| (x * 1000.0).round() / 1000.0;
    let kind = |k: EclipseKind| match k {
        EclipseKind::Solar => "solar",
        EclipseKind::Lunar => "lunar",
    };
    all.iter()
        .filter_map(|e| {
            let wm = |t: f64| wall_minutes(c, t, date_jd);
            match e.local {
                Some(l) if day_of(l.max) => Some(EclipseRecord {
                    kind: kind(e.kind).into(),
                    typ: e.typ.id().into(),
                    visible: true,
                    max: wm(l.max),
                    start: Some(wm(l.start)),
                    end: Some(wm(l.end)),
                    local_type: Some(l.kind.id().into()),
                    magnitude: Some(round3(l.magnitude)),
                    obscuration: (e.kind == EclipseKind::Solar).then(|| round3(l.obscuration)),
                    sutak_start: l.sutak_start.map(wm),
                }),
                None if day_of(e.greatest) => Some(EclipseRecord {
                    kind: kind(e.kind).into(),
                    typ: e.typ.id().into(),
                    visible: false,
                    max: wm(e.greatest),
                    start: None,
                    end: None,
                    local_type: None,
                    magnitude: None,
                    obscuration: None,
                    sutak_start: None,
                }),
                _ => None,
            }
        })
        .collect()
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
        "all" => "KaalChakra (કાળચક્ર)".to_string(),
        t => format!("KaalChakra: {t}"),
    };
    let mut s = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//KaalChakra//Panchang//GU\r\nCALSCALE:GREGORIAN\r\n");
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
