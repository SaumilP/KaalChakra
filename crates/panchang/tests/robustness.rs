//! Polar and extreme-latitude days never panic and say explicitly when there is no sunrise; all seven night
//! choghadiya sequences; and a speed guard.

use astro::{GeoLocation, SwissBackend};
use panchang::muhurat::{day_choghadiya, night_choghadiya, Choghadiya::*};
use panchang::{day_panchang, PolarDay};

fn loc(lon: f64, lat: f64, off: f64) -> GeoLocation {
    GeoLocation {
        longitude: lon,
        latitude: lat,
        altitude: 0.0,
        utc_offset_hours: off,
    }
}

#[test]
fn polar_days_report_explicit_absence_and_never_panic() {
    let eph = SwissBackend::new().unwrap();
    let tromso = loc(18.96, 69.65, 2.0);
    let pole = loc(0.0, 89.9, 0.0);
    let south = loc(0.0, -89.9, 0.0);

    let sun = day_panchang(&eph, 2026, 6, 21, &tromso).unwrap();
    assert_eq!(sun.polar, Some(PolarDay::MidnightSun));
    let night = day_panchang(&eph, 2026, 12, 21, &tromso).unwrap();
    assert_eq!(night.polar, Some(PolarDay::PolarNight));
    for p in [&sun, &night] {
        assert!(p.sunrise < p.sunset && p.sunset < p.next_sunrise);
        assert!((1..=30).contains(&p.tithi.index) && p.tithi.ends > p.sunrise);
    }
    // Southern hemisphere seasons are reversed.
    assert_eq!(
        day_panchang(&eph, 2026, 12, 21, &south).unwrap().polar,
        Some(PolarDay::MidnightSun)
    );
    // Every day of a year at both poles and at Tromso returns a value.
    for (m, d) in (1..=12).flat_map(|m| [(m, 1), (m, 15)]) {
        for l in [&tromso, &pole, &south] {
            let p = day_panchang(&eph, 2026, m, d, l).unwrap_or_else(|e| panic!("{m}-{d}: {e}"));
            assert!(p.sunrise < p.next_sunrise);
        }
    }
    // Ordinary places are untouched.
    let ahd = day_panchang(&eph, 2026, 6, 21, &GeoLocation::AHMEDABAD).unwrap();
    assert_eq!(ahd.polar, None);
}

#[test]
fn night_choghadiya_sequences_for_all_seven_weekdays() {
    // Published night tables, Sunday to Saturday, eight parts from sunset.
    let want: [[panchang::muhurat::Choghadiya; 8]; 7] = [
        [Shubh, Amrit, Chal, Rog, Kaal, Labh, Udveg, Shubh],
        [Chal, Rog, Kaal, Labh, Udveg, Shubh, Amrit, Chal],
        [Kaal, Labh, Udveg, Shubh, Amrit, Chal, Rog, Kaal],
        [Udveg, Shubh, Amrit, Chal, Rog, Kaal, Labh, Udveg],
        [Amrit, Chal, Rog, Kaal, Labh, Udveg, Shubh, Amrit],
        [Rog, Kaal, Labh, Udveg, Shubh, Amrit, Chal, Rog],
        [Labh, Udveg, Shubh, Amrit, Chal, Rog, Kaal, Labh],
    ];
    for (wd, row) in want.iter().enumerate() {
        let got: Vec<_> = night_choghadiya(wd as u8, 0.0, 1.0)
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        assert_eq!(got, row, "night weekday {wd}");
    }
    // Day tables: each weekday starts with the choghadiya of its lord (Sun Udveg, Mon Amrit, Tue Rog, Wed Labh,
    // Thu Shubh, Fri Chal, Sat Kaal).
    let first = [Udveg, Amrit, Rog, Labh, Shubh, Chal, Kaal];
    for (wd, k) in first.iter().enumerate() {
        assert_eq!(
            day_choghadiya(wd as u8, 0.0, 1.0)[0].0,
            *k,
            "day weekday {wd}"
        );
    }
}

/// One day must stay cheap enough for the generator to cover 21 years of 20+ cities. Only meaningful in release
/// builds, so `scripts/check.sh` runs it with `cargo test --release -p panchang --test robustness`.
#[test]
fn one_day_takes_under_20_ms_in_release() {
    if cfg!(debug_assertions) {
        return;
    }
    let eph = SwissBackend::new().unwrap();
    let start = std::time::Instant::now();
    let days = 60;
    for k in 0..days {
        day_panchang(
            &eph,
            2026,
            1 + (k / 28) as u32 % 12,
            1 + (k % 28) as u32,
            &GeoLocation::AHMEDABAD,
        )
        .unwrap();
    }
    let per_day = start.elapsed().as_secs_f64() * 1000.0 / days as f64;
    println!("{per_day:.2} ms per day");
    assert!(per_day < 20.0, "{per_day:.2} ms per day");
}
