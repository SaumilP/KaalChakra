//! Astronomy primitives for KalaChakra: time scales and the `Ephemeris` trait.

/// Julian Day Number (UT) for a proleptic Gregorian calendar date and fractional day.
/// `day` may include a fraction (e.g. 1.5 = noon on the 1st).
pub fn julian_day(year: i32, month: u32, day: f64) -> f64 {
    let (mut y, mut m) = (year as f64, month as f64);
    if m <= 2.0 {
        y -= 1.0;
        m += 12.0;
    }
    let a = (y / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + day + b - 1524.5
}

/// Source of Sun and Moon positions. Backends: Swiss Ephemeris (primary), pure Rust (cross-check).
pub trait Ephemeris {
    /// Tropical ecliptic longitude of the Sun in degrees at the given Julian Day (UT).
    fn sun_longitude(&self, jd_ut: f64) -> f64;
    /// Tropical ecliptic longitude of the Moon in degrees at the given Julian Day (UT).
    fn moon_longitude(&self, jd_ut: f64) -> f64;
    /// Ayanamsa (Lahiri) in degrees at the given Julian Day (UT).
    fn ayanamsa_lahiri(&self, jd_ut: f64) -> f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn j2000_epoch() {
        // 2000-01-01 12:00 UT is JD 2451545.0 (Meeus).
        assert!((julian_day(2000, 1, 1.5) - 2451545.0).abs() < 1e-9);
    }

    #[test]
    fn meeus_example_1957() {
        // Meeus ch. 7: 1957-10-04.81 -> JD 2436116.31
        assert!((julian_day(1957, 10, 4.81) - 2436116.31).abs() < 1e-6);
    }
}
