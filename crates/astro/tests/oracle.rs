//! Compare our backend with the C Swiss Ephemeris (pyswisseph) for every day 2016-2036.
//! Data: tests/oracle/limbs_2016_2036.csv, produced by scripts/gen_oracle.py.

use astro::{Ephemeris, GeoLocation, SwissBackend};

fn angle_diff(a: f64, b: f64) -> f64 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

#[test]
fn sun_moon_and_rise_set_match_c_swiss_ephemeris() {
    let csv = include_str!("../../../tests/oracle/limbs_2016_2036.csv");
    let eph = SwissBackend::new().unwrap();
    let ist = 5.5 / 24.0;
    let (mut max_sun, mut max_moon, mut max_rise, mut max_set) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut rows = 0;
    for line in csv.lines().skip(1) {
        let f: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let (jd, sun, moon, rise, set) = (f[0], f[1], f[2], f[3], f[4]);
        let (s, m) = eph.sun_moon(jd).unwrap();
        max_sun = max_sun.max(angle_diff(s, sun));
        max_moon = max_moon.max(angle_diff(m, moon));
        let r = eph.sunrise(jd - ist, &GeoLocation::AHMEDABAD).unwrap();
        let t = eph.sunset(jd - ist, &GeoLocation::AHMEDABAD).unwrap();
        max_rise = max_rise.max((r - rise).abs() * 86400.0);
        max_set = max_set.max((t - set).abs() * 86400.0);
        rows += 1;
    }
    println!("rows {rows}: sun {max_sun:.6} deg, moon {max_moon:.6} deg, sunrise {max_rise:.2} s, sunset {max_set:.2} s");
    assert_eq!(rows, 7671);
    assert!(max_sun < 0.001, "sun differs by {max_sun} deg");
    assert!(max_moon < 0.001, "moon differs by {max_moon} deg");
    assert!(max_rise < 5.0, "sunrise differs by {max_rise} s");
    assert!(max_set < 5.0, "sunset differs by {max_set} s");
}
