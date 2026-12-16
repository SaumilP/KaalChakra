//! Solar new-year dates (Puthandu, Vishu, Pohela Boishakh, Chingam) for 2016-2036 at reference cities, IST.
//!
//! Sources (checked by the panchang-verifier agent): officeholidays.com (Tamil New Year 2023-2026, Vishu 2023-2026,
//! Bengali New Year 2024-2026), Wikipedia (Puthandu and Vishu 2026), Statesman (Vishu and Poila Boishakh 2019),
//! Business Standard (Poila Boishakh 2018-2020), The Quint (2024). Years without a source are in docs/REVIEW.md.
use astro::{julian_day, GeoLocation, SwissBackend};
use panchang::day_panchang;
use panchang::regional::{solar_months, DayTimes, SolarSystem};

fn loc(lat: f64, lon: f64) -> GeoLocation {
    GeoLocation {
        longitude: lon,
        latitude: lat,
        altitude: 10.0,
        utc_offset_hours: 5.5,
    }
}

fn starts(
    eph: &SwissBackend,
    sys: SolarSystem,
    l: GeoLocation,
    year: i32,
    month: u8,
) -> (i32, u32, u32) {
    let times = |d: (i32, u32, u32)| {
        let p = day_panchang(eph, d.0, d.1, d.2, &l)?;
        let m = |t: f64| {
            ((t - (julian_day(d.0, d.1, d.2 as f64) - 5.5 / 24.0)) * 1440.0).round() as i32
        };
        Ok(DayTimes {
            utc_offset: 330,
            sunrise: m(p.sunrise),
            sunset: m(p.sunset),
        })
    };
    let months = solar_months(eph, sys, year, times).unwrap();
    months
        .starts
        .iter()
        .find(|s| s.month == month && s.date.0 == year)
        .unwrap()
        .date
}

const CHENNAI: (f64, f64) = (13.08, 80.27);
const THIRUVANANTHAPURAM: (f64, f64) = (8.52, 76.94);
const KOLKATA: (f64, f64) = (22.57, 88.36);

fn at(p: (f64, f64)) -> GeoLocation {
    loc(p.0, p.1)
}

#[test]
fn puthandu_is_14_april_every_year() {
    let eph = SwissBackend::new().unwrap();
    for y in 2016..=2036 {
        assert_eq!(
            starts(&eph, SolarSystem::Tamil, at(CHENNAI), y, 1),
            (y, 4, 14),
            "{y}"
        );
    }
}

#[test]
fn vishu_matches_published_dates() {
    let eph = SwissBackend::new().unwrap();
    for (y, d) in [(2019, 15), (2023, 15), (2024, 14), (2025, 14)] {
        assert_eq!(
            starts(&eph, SolarSystem::Malayalam, at(THIRUVANANTHAPURAM), y, 9),
            (y, 4, d),
            "{y}"
        );
    }
}

/// Known difference, pinned so that it cannot change unnoticed: Wikipedia gives Vishu 2026 as 15 April, but the
/// Lahiri true-Sun Mesha sankranti falls at 09:32 IST on 14 April, before the end of Aparahna, so the rule
/// gives 14 April. Kerala panchangams use their own Surya Siddhanta based computation. See docs/REVIEW.md.
#[test]
fn vishu_2026_known_difference_from_kerala_almanacs() {
    let eph = SwissBackend::new().unwrap();
    assert_eq!(
        starts(
            &eph,
            SolarSystem::Malayalam,
            at(THIRUVANANTHAPURAM),
            2026,
            9
        ),
        (2026, 4, 14)
    );
}

#[test]
fn pohela_boishakh_west_bengal() {
    let eph = SwissBackend::new().unwrap();
    for (y, d) in [
        (2018, 15),
        (2019, 15),
        (2020, 14),
        (2024, 14),
        (2025, 15),
        (2026, 15),
    ] {
        assert_eq!(
            starts(&eph, SolarSystem::Bengali, at(KOLKATA), y, 1),
            (y, 4, d),
            "{y}"
        );
    }
}

#[test]
fn solar_years_stay_in_their_windows() {
    let eph = SwissBackend::new().unwrap();
    for y in 2016..=2036 {
        let b = starts(&eph, SolarSystem::Bengali, at(KOLKATA), y, 1);
        assert!(b == (y, 4, 14) || b == (y, 4, 15), "boishakh {b:?}");
        let c = starts(&eph, SolarSystem::Malayalam, at(THIRUVANANTHAPURAM), y, 1);
        assert!(c.1 == 8 && (16..=18).contains(&c.2), "chingam {c:?}");
    }
}

#[test]
fn month_lengths_are_29_to_32_days_and_cover_the_year() {
    let eph = SwissBackend::new().unwrap();
    let l = at(CHENNAI);
    let times = |d: (i32, u32, u32)| {
        let p = day_panchang(&eph, d.0, d.1, d.2, &l)?;
        let m = |t: f64| {
            ((t - (julian_day(d.0, d.1, d.2 as f64) - 5.5 / 24.0)) * 1440.0).round() as i32
        };
        Ok(DayTimes {
            utc_offset: 330,
            sunrise: m(p.sunrise),
            sunset: m(p.sunset),
        })
    };
    let months = solar_months(&eph, SolarSystem::Tamil, 2026, times).unwrap();
    for w in months.starts.windows(2) {
        let n = panchang::regional::days_between(w[0].date, w[1].date);
        assert!((29..=32).contains(&n), "{:?} -> {:?} = {n}", w[0], w[1]);
    }
    assert_eq!(months.locate((2026, 4, 14)), Some((1, 1)));
    assert_eq!(months.locate((2026, 4, 15)), Some((1, 2)));
    assert_eq!(months.era_year((2026, 4, 13)), Some(1947)); // Tamil year 1947 (Shaka count) until Puthandu 2026
    assert_eq!(months.era_year((2026, 4, 14)), Some(1948));
}
