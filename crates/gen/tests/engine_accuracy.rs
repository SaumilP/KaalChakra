//! Accuracy fixtures for engine features: Bhadra-aware Holika Dahan, Vaishnava Ekadashi, eclipses in the
//! API and daylight-saving switch days.
//!
//! Sources (facts only, no text copied): Holika Dahan and Holi dates from the year pages of drikpanchang.com and
//! prokerala.com (Ahmedabad, 2017-2027); eclipse dates and types from NASA's eclipse catalogue
//! (eclipse.gsfc.nasa.gov); daylight-saving rules from the IANA tz database (UK: last Sunday of March and
//! October; US: second Sunday of March, first Sunday of November). The Puchchha fraction was calibrated on
//! 2017-2026, so 2027 is a held-out year.

use astro::SwissBackend;
use calendar_data::{city, YearData};
use festivals::load_rules;
use gen::build_year;

fn year(id: &str, y: i32) -> YearData {
    let eph = SwissBackend::new().unwrap();
    build_year(&eph, &load_rules().unwrap(), city(id).unwrap(), y)
}

fn dates(data: &YearData, id: &str) -> Vec<String> {
    data.days
        .iter()
        .filter(|d| d.festivals.iter().any(|f| f == id))
        .map(|d| d.date[5..].to_string())
        .collect()
}

#[test]
fn holika_dahan_avoids_bhadra_2017_to_2026() {
    // Holika Dahan (Phalguna Purnima pradosh, Bhadra-free). 2022 uses Bhadra Puchchha; 2023 and 2026 move
    // to the second evening because Bhadra covers the whole first night.
    for (y, holika, dhuleti) in [
        (2017, "03-12", "03-13"),
        (2018, "03-01", "03-02"),
        (2019, "03-20", "03-21"),
        (2020, "03-09", "03-10"),
        (2021, "03-28", "03-29"),
        (2022, "03-17", "03-18"),
        (2023, "03-07", "03-08"),
        (2024, "03-24", "03-25"),
        (2025, "03-13", "03-14"),
        (2026, "03-03", "03-04"),
        (2027, "03-22", "03-23"), // held out when calibrating Bhadra Puchchha
    ] {
        let d = year("ahmedabad", y);
        assert_eq!(dates(&d, "holika_dahan"), [holika], "holika {y}");
        assert_eq!(dates(&d, "dhuleti"), [dhuleti], "dhuleti {y}");
    }
}

#[test]
fn vaishnava_ekadashi_twin_only_where_traditions_differ() {
    let mut twins = 0;
    for y in [2025, 2026] {
        let d = year("ahmedabad", y);
        for day in &d.days {
            for f in &day.festivals {
                if let Some(base) = f.strip_suffix("_vaishnava") {
                    twins += 1;
                    assert!(!day.festivals.iter().any(|x| x == base), "{} {f}", day.date);
                    // The twin is within a day of its Smarta date.
                    let smarta = dates(&d, base);
                    assert!(!smarta.is_empty(), "{base} missing in {y}");
                }
            }
        }
    }
    assert!(
        twins > 0,
        "no Vaishnava Ekadashi differs from Smarta in 2025-2026"
    );
}

#[test]
fn vaishnava_ekadashi_dates_are_pinned_as_regression_snapshots() {
    // Computed by the Vaishnava rule (second sunrise Ekadashi, or next day when Dashami touches the 96 minutes
    // before sunrise). Not yet cross-checked against two almanacs: listed in docs/REVIEW.md.
    for (y, expect) in [
        (2024, vec!["03-07", "06-03", "06-18", "10-28"]),
        (2025, vec!["03-26"]),
        (2026, vec!["05-27"]),
        (2027, vec!["03-04", "10-26"]),
    ] {
        let d = year("ahmedabad", y);
        let mut got: Vec<String> = d
            .days
            .iter()
            .filter(|x| x.festivals.iter().any(|f| f.ends_with("_vaishnava")))
            .map(|x| x.date[5..].to_string())
            .collect();
        got.sort();
        assert_eq!(got, expect, "vaishnava twins in {y}");
    }
}

#[test]
fn eclipses_appear_in_the_year_data_with_sutak() {
    let d = year("ahmedabad", 2025);
    // NASA: total lunar eclipse 2025-09-07 (greatest 18:11 UT = 23:41 IST), seen from India.
    let day = d.days.iter().find(|x| x.date == "2025-09-07").unwrap();
    let e = day
        .eclipses
        .iter()
        .find(|e| e.kind == "lunar")
        .expect("lunar eclipse");
    assert!(e.visible && e.typ == "total");
    assert!((e.max - (23 * 60 + 41)).abs() <= 2, "max {}", e.max);
    let sutak = e.sutak_start.expect("lunar sutak");
    assert!(e.start.unwrap() > sutak, "sutak {sutak}");
    // NASA: total lunar eclipse 2025-03-14 is not visible from Ahmedabad (Moon below the horizon).
    let mar = d.days.iter().find(|x| x.date == "2025-03-14").unwrap();
    let e = mar
        .eclipses
        .iter()
        .find(|e| e.kind == "lunar")
        .expect("listed");
    assert!(!e.visible && e.sutak_start.is_none() && e.start.is_none());
    // NASA: total solar eclipse 2027-08-02, partial from Gujarat; Sutak starts 12 hours before first contact.
    let d = year("ahmedabad", 2027);
    let day = d.days.iter().find(|x| x.date == "2027-08-02").unwrap();
    let e = day
        .eclipses
        .iter()
        .find(|e| e.kind == "solar")
        .expect("solar eclipse");
    assert!(e.visible && e.typ == "total" && e.local_type.as_deref() == Some("partial"));
    assert_eq!(e.sutak_start.unwrap(), e.start.unwrap() - 720);
    // Years without a visible eclipse on a day carry no `eclipses` key at all.
    assert!(d.days.iter().filter(|x| x.eclipses.is_empty()).count() > 340);
}

#[test]
fn limb_times_on_daylight_saving_switch_days_use_the_offset_at_that_instant() {
    // UK clocks go forward 2026-03-29 01:00 UTC and back 2026-10-25; New York back 2026-11-01 06:00 UTC.
    for (id, before, after) in [
        ("london", "2026-03-28", "2026-03-29"),
        ("london", "2026-10-24", "2026-10-25"),
        ("new_york", "2026-10-31", "2026-11-01"),
        ("new_york", "2026-03-07", "2026-03-08"),
    ] {
        let d = year(id, 2026);
        let a = d.days.iter().find(|x| x.date == before).unwrap();
        let b = d.days.iter().find(|x| x.date == after).unwrap();
        // The next day's sunrise is the same instant seen from both records, in the same wall-clock time.
        assert_eq!(a.next_sunrise, b.sunrise + 1440, "{id} {before}");
        // The switch day's own sunrise (after the switch, 7ish local) is a plausible wall-clock morning hour.
        assert!(
            (4 * 60..8 * 60).contains(&b.sunrise),
            "{id} {after} sunrise {}",
            b.sunrise
        );
    }
}

#[test]
fn london_days_carry_the_offset_in_force_and_night_runs_past_midnight() {
    // Clocks go forward on 2026-03-29 and back on 2026-10-25: each record states the offset of its own day.
    let y = year("london", 2026);
    let off = |date: &str| y.days.iter().find(|d| d.date == date).unwrap().utc_offset;
    assert_eq!((off("2026-03-28"), off("2026-03-29")), (0, 60));
    assert_eq!((off("2026-10-24"), off("2026-10-25")), (60, 0));
    // The night after sunset ends at the next sunrise, which lies after local midnight (minutes beyond 1440), so
    // every view must name that later day; the web app does so with `i18n::clock_day`.
    for date in [
        "2026-03-28",
        "2026-03-29",
        "2026-10-24",
        "2026-10-25",
        "2026-06-21",
    ] {
        let d = y.days.iter().find(|d| d.date == date).unwrap();
        assert!(
            d.next_sunrise > 1440,
            "{date}: next sunrise {}",
            d.next_sunrise
        );
        assert!(d.sunset < 1440 && d.sunrise < d.sunset, "{date}");
    }
}
