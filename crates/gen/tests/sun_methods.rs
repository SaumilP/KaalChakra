//! Sunrise and sunset methods (upper edge vs disc centre) and the Moon sign, checked against one printed almanac.
//!
//! Source (facts only, no text copied): the "Aajnu Panchang" box of Gujarat Samachar, Ahmedabad East edition, for
//! Thursday 17 December 2026 (Magshar sud 8): Ahmedabad sunrise 7:16, sunset 17:56, Navkarsi 8:04 (sunrise plus
//! 48 minutes), nakshatra Purva Bhadrapada until 15:31, Moon in Kumbh (letters ગ.શ.સ.ષ.) until 9:13 and then Meen
//! (દ.ચ.ઝ.થ.). Printed times are rounded to the minute and are a reference, not ground truth: they match the
//! disc-centre convention, while the KaalChakra default is the upper edge of the Sun (as most apps and the IMD list).
//! A second, independent implementation (PyEphem, refraction on) gave 7:13:35 / 17:57:47 for the edge and
//! 7:15:11 / 17:56:11 for the centre.

use astro::SwissBackend;
use calendar_data::{city, DayRecord, YearData};
use festivals::load_rules;
use gen::build_year;

fn day() -> (YearData, DayRecord) {
    let eph = SwissBackend::new().unwrap();
    let y = build_year(
        &eph,
        &load_rules().unwrap(),
        city("ahmedabad").unwrap(),
        2026,
    );
    let d = y
        .days
        .iter()
        .find(|d| d.date == "2026-12-17")
        .unwrap()
        .clone();
    (y, d)
}

fn mm(h: i32, m: i32) -> i32 {
    h * 60 + m
}

#[test]
fn upper_edge_is_the_default_and_matches_an_independent_calculation() {
    let (_, d) = day();
    // Edge: 7:13:35 and 17:57:47 in the independent run, so 7:14 and 17:57 to the minute.
    assert!((d.sunrise - mm(7, 14)).abs() <= 1, "sunrise {}", d.sunrise);
    assert!((d.sunset - mm(17, 57)).abs() <= 1, "sunset {}", d.sunset);
}

#[test]
fn disc_centre_is_later_at_sunrise_earlier_at_sunset_and_within_a_minute_of_the_paper() {
    let (_, d) = day();
    let c = d.clone().with_disc_centre();
    assert!(
        (1..=3).contains(&(c.sunrise - d.sunrise)),
        "{} vs {}",
        c.sunrise,
        d.sunrise
    );
    assert!(
        (1..=3).contains(&(d.sunset - c.sunset)),
        "{} vs {}",
        c.sunset,
        d.sunset
    );
    // The paper prints 7:16 and 17:56; the centre times are within a minute of that.
    assert!(
        (c.sunrise - mm(7, 16)).abs() <= 1,
        "centre sunrise {}",
        c.sunrise
    );
    assert!(
        (c.sunset - mm(17, 56)).abs() <= 1,
        "centre sunset {}",
        c.sunset
    );
    // The next sunrise moves with it, and limbs and dates stay put.
    assert!(c.next_sunrise - 1440 >= c.sunrise - 1 && c.next_sunrise > d.next_sunrise - 2);
    assert_eq!(c.tithi, d.tithi);
    assert_eq!(c.nakshatra, d.nakshatra);
    // Moon times shift by the same kind of 1 to 2 minutes.
    let (mr, mrc) = (d.moonrise.unwrap(), c.moonrise.unwrap());
    let (ms, msc) = (d.moonset.unwrap(), c.moonset.unwrap());
    assert!((0..=3).contains(&(mrc - mr)) && (0..=3).contains(&(ms - msc)));
}

#[test]
fn every_day_has_consistent_centre_times() {
    let (y, _) = day();
    for d in &y.days {
        let (a, b) = (d.sunrise_c.unwrap(), d.sunset_c.unwrap());
        assert!((0..=4).contains(&(a - d.sunrise)), "{} sunrise", d.date);
        assert!((0..=4).contains(&(d.sunset - b)), "{} sunset", d.date);
        assert!(a < b && b < d.next_sunrise_c.unwrap(), "{}", d.date);
        // The Moon rises about 50 minutes later each day, so on a few days one method puts the rise just before
        // midnight and the other just after; where both exist they are within 4 minutes.
        if let (Some(e), Some(c)) = (d.moonrise, d.moonrise_c) {
            assert!((0..=4).contains(&(c - e)), "{} moonrise", d.date);
        }
    }
}

#[test]
fn moon_sign_matches_the_paper_kumbh_until_0913_then_meen() {
    let (_, d) = day();
    let r = d.rashi.expect("rashi");
    assert_eq!(r.index, 11, "Kumbh");
    assert_eq!(r.ends, mm(9, 13));
    assert_eq!(d.nakshatra.ends, mm(15, 31));
    assert_eq!(d.nakshatra.index, 25, "Purva Bhadrapada");
    // Next morning the Moon is in Meen.
    let eph = SwissBackend::new().unwrap();
    let y = build_year(
        &eph,
        &load_rules().unwrap(),
        city("ahmedabad").unwrap(),
        2026,
    );
    let n = y.days.iter().find(|d| d.date == "2026-12-18").unwrap();
    assert_eq!(n.rashi.unwrap().index, 12);
}
