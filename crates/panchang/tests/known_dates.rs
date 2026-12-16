//! Checks against well-known festival dates and times (Ahmedabad, IST).
//! These are facts published by many almanacs; none of their text is copied.

use astro::{julian_day, Ephemeris, GeoLocation, SwissBackend};
use panchang::day_panchang;

const LOC: GeoLocation = GeoLocation::AHMEDABAD;

fn tithi_on(eph: &SwissBackend, y: i32, m: u32, d: u32) -> u8 {
    day_panchang(eph, y, m, d, &LOC).unwrap().tithi.index
}

fn ist_hours(jd: f64, y: i32, m: u32, d: u32) -> f64 {
    (jd - (julian_day(y, m, d as f64) - 5.5 / 24.0)) * 24.0
}

#[test]
fn bestu_varas_is_the_day_after_diwali_amavasya() {
    let eph = SwissBackend::new().unwrap();
    // (year, month, day of Bestu Varas = Kartik Shukla Pratipada, Gujarati new year)
    for (y, m, d) in [(2023, 11, 14), (2024, 11, 2), (2025, 10, 22)] {
        assert_eq!(
            tithi_on(&eph, y, m, d),
            1,
            "Pratipada at sunrise on {y}-{m}-{d}"
        );
        let before = julian_day(y, m, d as f64) - 1.0;
        let (py, pm, pd, _) = astro::calendar_date(before + 0.5);
        assert_eq!(tithi_on(&eph, py, pm, pd), 30, "Amavasya on {py}-{pm}-{pd}");
    }
}

#[test]
fn holi_2025_purnima_and_end_time() {
    let eph = SwissBackend::new().unwrap();
    assert_eq!(tithi_on(&eph, 2025, 3, 13), 14);
    let day = day_panchang(&eph, 2025, 3, 14, &LOC).unwrap();
    assert_eq!(day.tithi.index, 15);
    // Purnima ends at the full moon, about 12:24 IST on 14 March 2025.
    let h = ist_hours(day.tithi.ends, 2025, 3, 14);
    assert!((h - 12.4).abs() < 0.1, "Purnima ends at {h} h IST");
}

#[test]
fn ram_navami_janmashtami_nirjala_ekadashi_2025() {
    let eph = SwissBackend::new().unwrap();
    assert_eq!(tithi_on(&eph, 2025, 4, 6), 9); // Chaitra Shukla Navami
    assert_eq!(tithi_on(&eph, 2025, 8, 16), 23); // Bhadrapada Krishna Ashtami
    assert_eq!(tithi_on(&eph, 2025, 6, 6), 11); // Jyeshtha Shukla Ekadashi
}

#[test]
fn makar_sankranti_2025_falls_on_14_january() {
    let eph = SwissBackend::new().unwrap();
    let before = julian_day(2025, 1, 13.0) - 5.5 / 24.0 + 0.75; // 18:00 IST on 13 Jan
    let after = julian_day(2025, 1, 14.0) - 5.5 / 24.0 + 0.5; // noon IST on 14 Jan
    assert!(eph.sun_moon(before).unwrap().0 < 270.0);
    assert!(eph.sun_moon(after).unwrap().0 > 270.0);
}

#[test]
fn tithi_sequence_is_monotonic_over_two_years() {
    let eph = SwissBackend::new().unwrap();
    let mut prev: Option<u8> = None;
    let (mut skipped, mut repeated) = (0, 0);
    for (y, days) in [(2026, 365), (2027, 365)] {
        let mut jd = julian_day(y, 1, 1.0) + 0.5;
        for _ in 0..days {
            let (cy, cm, cd, _) = astro::calendar_date(jd);
            let t = tithi_on(&eph, cy, cm, cd);
            if let Some(p) = prev {
                match (t + 30 - p) % 30 {
                    0 => repeated += 1,
                    1 => {}
                    2 => skipped += 1,
                    other => {
                        panic!("tithi jumped from {p} to {t} on {cy}-{cm}-{cd} (step {other})")
                    }
                }
            }
            prev = Some(t);
            jd += 1.0;
        }
    }
    // A tithi lasts 0.984 days on average, so 730 civil days cover ~741 tithis: skipped tithis (kshaya)
    // outnumber repeated ones (vriddhi) by about 11.
    println!("skipped {skipped}, repeated {repeated}");
    assert!((8..=40).contains(&skipped), "skipped tithis: {skipped}");
    assert!(
        (8..=14).contains(&(skipped - repeated)),
        "repeated {repeated} vs skipped {skipped}"
    );
}
