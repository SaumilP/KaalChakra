//! Panchang elements (tithi, nakshatra, yoga, karana) computed from an [`astro::Ephemeris`].
//!
//! Conventions: sidereal Lahiri zodiac, udaya (sunrise) tithi names the civil day, all instants are
//! Julian Days (UT). Indices are 1-based: tithi 1..=30, nakshatra 1..=27, yoga 1..=27, karana 1..=60.

pub mod calendar;
pub use calendar_data::muhurat;

use astro::{julian_day, Ephemeris, Error, GeoLocation};

const NAKSHATRA_SPAN: f64 = 360.0 / 27.0; // 13 deg 20 min
const TITHI_SPAN: f64 = 12.0;
const KARANA_SPAN: f64 = 6.0;

fn norm(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Moon minus Sun longitude, 0..360.
pub fn elongation(sun: f64, moon: f64) -> f64 {
    norm(moon - sun)
}

/// Tithi 1..=30 from Sun and Moon longitudes (1 = Shukla Pratipada ... 15 = Purnima, 30 = Amavasya).
pub fn tithi(sun: f64, moon: f64) -> u8 {
    (elongation(sun, moon) / TITHI_SPAN).floor() as u8 + 1
}

/// Nakshatra 1..=27 (1 = Ashwini) from the Moon's sidereal longitude.
pub fn nakshatra(moon: f64) -> u8 {
    (norm(moon) / NAKSHATRA_SPAN).floor() as u8 + 1
}

/// Yoga 1..=27 (1 = Vishkambha) from the sum of Sun and Moon sidereal longitudes.
pub fn yoga(sun: f64, moon: f64) -> u8 {
    (norm(sun + moon) / NAKSHATRA_SPAN).floor() as u8 + 1
}

/// Karana 1..=60 within the lunar month (half-tithis). 1 = Kimstughna, 58..=60 = Shakuni, Chatushpada, Naga.
pub fn karana(sun: f64, moon: f64) -> u8 {
    (elongation(sun, moon) / KARANA_SPAN).floor() as u8 + 1
}

/// Karana kind 0..=10: 0..=6 are the seven repeating karanas (Bava, Balava, Kaulava, Taitila, Garaja,
/// Vanija, Vishti), 7 = Shakuni, 8 = Chatushpada, 9 = Naga, 10 = Kimstughna.
pub fn karana_kind(index: u8) -> u8 {
    match index {
        1 => 10,
        58 => 7,
        59 => 8,
        60 => 9,
        n => (n - 2) % 7,
    }
}

/// Weekday 0 = Sunday .. 6 = Saturday for a Julian Day at local civil noon.
pub fn weekday(jd_local_noon: f64) -> u8 {
    ((jd_local_noon + 1.5).floor() as i64).rem_euclid(7) as u8
}

/// The four limbs that change during the day, each with its end time (JD, UT).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limb {
    /// 1-based index, see the module docs.
    pub index: u8,
    /// When this limb ends (JD, UT).
    pub ends: f64,
}

/// Panchang values for one civil day at one place, taken at local sunrise.
#[derive(Debug, Clone, PartialEq)]
pub struct DayPanchang {
    /// Weekday, 0 = Sunday.
    pub weekday: u8,
    /// Sunrise (JD, UT).
    pub sunrise: f64,
    /// Sunset (JD, UT).
    pub sunset: f64,
    /// Next sunrise (JD, UT); ends the Vedic day.
    pub next_sunrise: f64,
    /// Moonrise after local midnight (JD, UT), if any that civil day.
    pub moonrise: Option<f64>,
    /// Moonset following the moonrise (JD, UT).
    pub moonset: Option<f64>,
    /// Tithi at sunrise (udaya tithi).
    pub tithi: Limb,
    /// Nakshatra at sunrise.
    pub nakshatra: Limb,
    /// Yoga at sunrise.
    pub yoga: Limb,
    /// Karana at sunrise.
    pub karana: Limb,
    /// Sidereal longitudes (Sun, Moon) at sunrise, degrees.
    pub sun_moon_at_sunrise: (f64, f64),
    /// Lunar month, paksha, Vikram Samvat and Shaka year.
    pub calendar: calendar::CalendarDay,
}

/// Mean rates of change in degrees per day, used for first guesses.
pub(crate) const ELONGATION_RATE: f64 = 12.1908;
pub(crate) const MOON_RATE: f64 = 13.1764;
pub(crate) const SUN_MOON_RATE: f64 = 14.1621;
pub(crate) const SUN_RATE: f64 = 0.9856;

fn wrap180(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

/// Find the first time after `jd` when `angle(sun, moon)` (an increasing angle in degrees, wrapping at
/// 360) next reaches a multiple of `span`. `rate` is the angle's mean speed in degrees per day, used for
/// the first guess; the root is refined with Newton steps to under a millisecond.
pub(crate) fn next_boundary<E: Ephemeris>(
    eph: &E,
    jd: f64,
    span: f64,
    rate: f64,
    angle: impl Fn(f64, f64) -> f64,
) -> Result<f64, Error> {
    let eval = |t: f64| -> Result<f64, Error> {
        let (s, m) = eph.sun_moon(t)?;
        Ok(angle(s, m))
    };
    let a0 = eval(jd)?;
    let target = ((a0 / span).floor() + 1.0) * span;
    let mut t = jd + (target - a0) / rate;
    let h = 0.01;
    for _ in 0..20 {
        let residual = wrap180(eval(t)? - target);
        let speed = (eval(t + h)? - eval(t - h)?).rem_euclid(360.0) / (2.0 * h);
        let step = residual / speed.max(0.1);
        t -= step;
        if step.abs() < 1e-8 {
            if t < jd - 1e-6 || t > jd + 1.6 * span / rate + 1.0 {
                break;
            }
            return Ok(t);
        }
    }
    Err(Error::Backend("boundary search did not converge".into()))
}

/// Limb at instant `jd` with its end time.
pub fn tithi_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<Limb, Error> {
    let (s, m) = eph.sun_moon(jd)?;
    let ends = next_boundary(eph, jd, TITHI_SPAN, ELONGATION_RATE, elongation)?;
    Ok(Limb {
        index: tithi(s, m),
        ends,
    })
}

/// Nakshatra at `jd` with its end time.
pub fn nakshatra_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<Limb, Error> {
    let (_, m) = eph.sun_moon(jd)?;
    let ends = next_boundary(eph, jd, NAKSHATRA_SPAN, MOON_RATE, |_, moon| norm(moon))?;
    Ok(Limb {
        index: nakshatra(m),
        ends,
    })
}

/// Yoga at `jd` with its end time.
pub fn yoga_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<Limb, Error> {
    let (s, m) = eph.sun_moon(jd)?;
    let ends = next_boundary(eph, jd, NAKSHATRA_SPAN, SUN_MOON_RATE, |sun, moon| {
        norm(sun + moon)
    })?;
    Ok(Limb {
        index: yoga(s, m),
        ends,
    })
}

/// Karana at `jd` with its end time.
pub fn karana_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<Limb, Error> {
    let (s, m) = eph.sun_moon(jd)?;
    let ends = next_boundary(eph, jd, KARANA_SPAN, ELONGATION_RATE, elongation)?;
    Ok(Limb {
        index: karana(s, m),
        ends,
    })
}

/// Compute the Panchang for the civil date `year-month-day` at `loc` (using `loc.utc_offset_hours`).
pub fn day_panchang<E: Ephemeris>(
    eph: &E,
    year: i32,
    month: u32,
    day: u32,
    loc: &GeoLocation,
) -> Result<DayPanchang, Error> {
    let tz = loc.utc_offset_hours / 24.0;
    let local_midnight = julian_day(year, month, day as f64) - tz;
    let sunrise = eph.sunrise(local_midnight, loc)?;
    let sunset = eph.sunset(sunrise, loc)?;
    let next_sunrise = eph.sunrise(sunrise + 0.5, loc)?;
    let sun_moon_at_sunrise = eph.sun_moon(sunrise)?;
    let moonrise = eph
        .moonrise(local_midnight, loc)
        .ok()
        .filter(|&t| t < local_midnight + 1.0);
    let moonset = moonrise.and_then(|r| eph.moonset(r, loc).ok());
    Ok(DayPanchang {
        weekday: weekday(local_midnight + 0.5),
        sunrise,
        sunset,
        next_sunrise,
        moonrise,
        moonset,
        tithi: tithi_at(eph, sunrise)?,
        nakshatra: nakshatra_at(eph, sunrise)?,
        yoga: yoga_at(eph, sunrise)?,
        karana: karana_at(eph, sunrise)?,
        sun_moon_at_sunrise,
        calendar: calendar::calendar_day(eph, sunrise, year, month)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limb_indices() {
        assert_eq!(tithi(100.0, 100.0), 1);
        assert_eq!(tithi(0.0, 179.9), 15);
        assert_eq!(tithi(0.0, 180.0), 16);
        assert_eq!(tithi(10.0, 9.9), 30);
        assert_eq!(nakshatra(0.0), 1);
        assert_eq!(nakshatra(359.9), 27);
        assert_eq!(yoga(0.0, 13.4), 2);
        assert_eq!(karana(0.0, 0.0), 1);
        assert_eq!(karana(0.0, 359.0), 60);
    }

    #[test]
    fn karana_kinds() {
        assert_eq!(karana_kind(1), 10); // Kimstughna
        assert_eq!(karana_kind(2), 0); // Bava
        assert_eq!(karana_kind(8), 6); // Vishti
        assert_eq!(karana_kind(9), 0); // Bava again
        assert_eq!(karana_kind(60), 9); // Naga
    }

    #[test]
    fn weekday_known() {
        // 2026-12-16 is a Wednesday (3). Noon JD of that day:
        assert_eq!(weekday(julian_day(2026, 12, 16.5)), 3);
    }
}
