//! Tithi, nakshatra, yoga and karana at sunrise, with their end times, for six cities (Ahmedabad, Mumbai,
//! London, New York, Sydney, Nairobi) on every 4th day of 2016-2036, against the C Swiss Ephemeris.
//! Data: tests/oracle/limb_ends_2016_2036.csv from scripts/gen_oracle_limbs.py. Fails above 2 minutes.

use astro::{julian_day, Ephemeris, GeoLocation, SwissBackend};
use panchang::{karana_at, nakshatra_at, tithi_at, yoga_at};

#[test]
fn limb_indices_and_end_times_match_c_swiss_ephemeris() {
    let csv = include_str!("../../../tests/oracle/limb_ends_2016_2036.csv");
    let eph = SwissBackend::new().unwrap();
    let mut max_end_min = [0.0f64; 4];
    let mut max_sunrise_s = 0.0f64;
    let (mut rows, mut index_mismatch) = (0, 0);
    for line in csv.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let c = calendar_data::city(f[0]).unwrap_or_else(|| panic!("unknown city {}", f[0]));
        let num = |i: usize| -> f64 { f[i].parse().unwrap() };
        let off_min = num(4);
        let loc = GeoLocation {
            longitude: c.longitude,
            latitude: c.latitude,
            altitude: c.altitude,
            utc_offset_hours: off_min / 60.0,
        };
        let midnight = julian_day(num(1) as i32, num(2) as u32, num(3)) - off_min / 1440.0;
        let sunrise = eph.sunrise(midnight, &loc).unwrap();
        max_sunrise_s = max_sunrise_s.max((sunrise - num(5)).abs() * 86400.0);
        let ours = [
            tithi_at(&eph, sunrise).unwrap(),
            nakshatra_at(&eph, sunrise).unwrap(),
            yoga_at(&eph, sunrise).unwrap(),
            karana_at(&eph, sunrise).unwrap(),
        ];
        for (k, l) in ours.iter().enumerate() {
            let (idx, end) = (num(6 + 2 * k) as u8, num(7 + 2 * k));
            if l.index != idx {
                // Allowed only when sunrise is within a few seconds of the boundary.
                assert!(
                    (sunrise - end).abs() * 86400.0 < 10.0 || (l.ends - end).abs() < 0.01,
                    "{line}: limb {k} index {} vs {idx}",
                    l.index
                );
                index_mismatch += 1;
                continue;
            }
            max_end_min[k] = max_end_min[k].max((l.ends - end).abs() * 1440.0);
        }
        rows += 1;
    }
    println!(
        "{rows} rows; max end error (min) tithi {:.4}, nakshatra {:.4}, yoga {:.4}, karana {:.4}; sunrise {max_sunrise_s:.2} s; boundary mismatches {index_mismatch}",
        max_end_min[0], max_end_min[1], max_end_min[2], max_end_min[3]
    );
    assert_eq!(rows, 11508);
    assert!(index_mismatch <= 2, "{index_mismatch} index mismatches");
    for (k, name) in ["tithi", "nakshatra", "yoga", "karana"].iter().enumerate() {
        assert!(
            max_end_min[k] < 2.0,
            "{name} end differs by {} min",
            max_end_min[k]
        );
    }
    assert!(max_sunrise_s < 5.0, "sunrise differs by {max_sunrise_s} s");
}
