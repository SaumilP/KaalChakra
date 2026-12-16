//! Panchang elements (tithi, nakshatra, yoga, karana) computed from an `astro::Ephemeris`.

/// Names of the 30 tithis are in the `i18n` crate; this is the 1-based index within the lunar month.
pub type TithiIndex = u8;

/// Tithi (1..=30) from Sun and Moon longitudes in degrees (same zodiac for both).
pub fn tithi(sun_lon: f64, moon_lon: f64) -> TithiIndex {
    let elong = (moon_lon - sun_lon).rem_euclid(360.0);
    (elong / 12.0).floor() as u8 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_moon_is_first_tithi() {
        assert_eq!(tithi(100.0, 100.0), 1);
    }

    #[test]
    fn full_moon_is_fifteenth_tithi() {
        assert_eq!(tithi(0.0, 180.0), 16); // just after purnima begins tithi 16 (Krishna Pratipada)
        assert_eq!(tithi(0.0, 179.0), 15);
    }
}
