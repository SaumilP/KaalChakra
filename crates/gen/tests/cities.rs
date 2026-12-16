//! Worldwide cities: daylight saving offsets, local sunrise sanity and unique ids.

use astro::SwissBackend;
use calendar_data::{city, CITIES};
use festivals::load_rules;
use gen::{build_year, utc_offset_minutes};

#[test]
fn ids_are_unique_and_zones_parse() {
    let mut ids: Vec<_> = CITIES.iter().map(|c| c.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), CITIES.len());
    for c in CITIES {
        c.tz.parse::<chrono_tz::Tz>()
            .unwrap_or_else(|_| panic!("bad zone for {}", c.id));
    }
}

#[test]
fn daylight_saving_offsets() {
    let c = |id| city(id).unwrap();
    assert_eq!(utc_offset_minutes(c("ahmedabad"), 2026, 7, 1), 330);
    assert_eq!(utc_offset_minutes(c("london"), 2026, 1, 15), 0);
    assert_eq!(utc_offset_minutes(c("london"), 2026, 7, 15), 60);
    assert_eq!(utc_offset_minutes(c("new_york"), 2026, 7, 15), -240);
    assert_eq!(utc_offset_minutes(c("new_york"), 2026, 1, 15), -300);
    assert_eq!(utc_offset_minutes(c("sydney"), 2026, 1, 15), 660);
    assert_eq!(utc_offset_minutes(c("sydney"), 2026, 7, 15), 600);
    assert_eq!(utc_offset_minutes(c("nairobi"), 2026, 7, 15), 180);
}

#[test]
fn local_sunrise_is_sane_abroad() {
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    // Approximate published sunrise times (minutes since local midnight), generous tolerance.
    for (id, date, want) in [
        ("london", "2026-06-21", 4 * 60 + 43),
        ("new_york", "2026-06-21", 5 * 60 + 25),
        ("sydney", "2026-06-21", 7 * 60),
        ("nairobi", "2026-06-21", 6 * 60 + 32),
    ] {
        let y = build_year(&eph, &rules, city(id).unwrap(), 2026);
        let d = y.days.iter().find(|d| d.date == date).unwrap();
        assert!(
            (d.sunrise - want).abs() <= 6,
            "{id}: sunrise {} vs {}",
            d.sunrise,
            want
        );
        assert_eq!(
            d.utc_offset,
            utc_offset_minutes(city(id).unwrap(), 2026, 6, 21)
        );
        assert!(d.sunset > d.sunrise);
    }
}
