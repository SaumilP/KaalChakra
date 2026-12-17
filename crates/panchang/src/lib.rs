//! Panchang elements (tithi, nakshatra, yoga, karana) computed from an [`astro::Ephemeris`].
//!
//! Conventions: sidereal Lahiri zodiac, udaya (sunrise) tithi names the civil day, all instants are
//! Julian Days (UT). Indices are 1-based: tithi 1..=30, nakshatra 1..=27, yoga 1..=27, karana 1..=60.

pub mod calendar;
pub mod regional;
pub use calendar_data::muhurat;

use astro::{julian_day, Ephemeris, Error, GeoLocation};

const NAKSHATRA_SPAN: f64 = 360.0 / 27.0; // 13 deg 20 min
const RASHI_SPAN: f64 = 30.0;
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

/// Why a day has no real sunrise and sunset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarDay {
    /// The Sun stays above the horizon all day (midnight sun).
    MidnightSun,
    /// The Sun stays below the horizon all day (polar night).
    PolarNight,
}

impl PolarDay {
    /// Stable id used in the data files.
    pub fn id(self) -> &'static str {
        match self {
            PolarDay::MidnightSun => "midnight_sun",
            PolarDay::PolarNight => "polar_night",
        }
    }
}

/// Panchang values for one civil day at one place, taken at local sunrise.
#[derive(Debug, Clone, PartialEq)]
pub struct DayPanchang {
    /// `Some` when the Sun neither rises nor sets that day. `sunrise`, `sunset` and `next_sunrise` are then
    /// nominal (06:00 and 18:00 local mean solar time) so the limbs stay defined, and must not be shown as
    /// real sunrise or sunset times.
    pub polar: Option<PolarDay>,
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
    /// Sunrise of the Sun's disc centre (JD, UT); the "centre" convention some almanacs print. Equals `sunrise`
    /// when the Sun neither rises nor sets.
    pub sunrise_centre: f64,
    /// Sunset of the Sun's disc centre (JD, UT).
    pub sunset_centre: f64,
    /// Next day's sunrise of the Sun's disc centre (JD, UT).
    pub next_sunrise_centre: f64,
    /// Moonrise of the Moon's disc centre (JD, UT).
    pub moonrise_centre: Option<f64>,
    /// Moonset of the Moon's disc centre (JD, UT).
    pub moonset_centre: Option<f64>,
    /// Tithi at sunrise (udaya tithi).
    pub tithi: Limb,
    /// Nakshatra at sunrise.
    pub nakshatra: Limb,
    /// Moon sign (janma rashi) at sunrise, with the time the Moon enters the next sign.
    pub rashi: Limb,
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

/// Moon sign (rashi, sidereal, 1 = Mesha .. 12 = Meena) at `jd` with the time the Moon enters the next sign.
pub fn rashi_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<Limb, Error> {
    let (_, m) = eph.sun_moon(jd)?;
    let ends = next_boundary(eph, jd, RASHI_SPAN, MOON_RATE, |_, moon| norm(moon))?;
    Ok(Limb {
        index: (norm(m) / RASHI_SPAN).floor() as u8 + 1,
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

/// One Vishti (Bhadra) karana: a half-tithi that is considered inauspicious for starting new work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VishtiWindow {
    /// Start (JD, UT).
    pub start: f64,
    /// End (JD, UT).
    pub end: f64,
}

impl VishtiWindow {
    /// Bhadra Puchchha, the harmless tail of Bhadra in which urgent work is permitted. Modelled as the
    /// 20th to 23rd of the 30 ghatis (65% to 75% of the window), calibrated against published Holika
    /// Dahan dates 2017-2026; see `docs/REVIEW.md`.
    pub fn puchchha(&self) -> (f64, f64) {
        let len = self.end - self.start;
        (self.start + 0.65 * len, self.start + 0.75 * len)
    }

    /// True if `t` is inside Bhadra but not in its Puchchha.
    pub fn blocks(&self, t: f64) -> bool {
        let (a, b) = self.puchchha();
        t >= self.start && t < self.end && !(t >= a && t < b)
    }
}

/// Every Vishti karana overlapping `[from, to]` (JD, UT), in order.
pub fn vishti_windows<E: Ephemeris>(
    eph: &E,
    from: f64,
    to: f64,
) -> Result<Vec<VishtiWindow>, Error> {
    let mut out = Vec::new();
    // Start a day early so the karana running at `from` has a known start.
    let mut start = from - 1.0;
    let mut cur = karana_at(eph, start)?;
    // `cur` began before `start`; move to its end so every window we see has an exact start.
    start = cur.ends;
    while start <= to {
        cur = karana_at(eph, start + 1e-5)?;
        if karana_kind(cur.index) == 6 && cur.ends >= from {
            out.push(VishtiWindow {
                start,
                end: cur.ends,
            });
        }
        start = cur.ends;
    }
    Ok(out)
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
    // Nominal times from local mean solar time, used only where the Sun does not rise or set.
    let solar_noon = julian_day(year, month, day as f64 + 0.5) - loc.longitude / 360.0;
    let (sunrise, sunset, next_sunrise, polar) = match (|| {
        let sunrise = eph.sunrise(local_midnight, loc)?;
        let sunset = eph.sunset(sunrise, loc)?;
        let next_sunrise = eph.sunrise(sunrise + 0.5, loc)?;
        Ok::<_, Error>((sunrise, sunset, next_sunrise))
    })() {
        Ok((a, b, c)) => (a, b, c, None),
        Err(Error::NoRiseSet) => {
            // Circumpolar: the Sun is up all day in local summer, down all day in local winter.
            let summer = if loc.latitude >= 0.0 {
                (4..=9).contains(&month)
            } else {
                !(4..=9).contains(&month)
            };
            let kind = if summer {
                PolarDay::MidnightSun
            } else {
                PolarDay::PolarNight
            };
            (
                solar_noon - 0.25,
                solar_noon + 0.25,
                solar_noon + 0.75,
                Some(kind),
            )
        }
        Err(e) => return Err(e),
    };
    let sun_moon_at_sunrise = eph.sun_moon(sunrise)?;
    let moonrise = eph
        .moonrise(local_midnight, loc)
        .ok()
        .filter(|&t| t < local_midnight + 1.0);
    let moonset = moonrise.and_then(|r| eph.moonset(r, loc).ok());
    // Disc-centre variants (display option). They fall back to the edge values where the centre has no event.
    let sunrise_centre = if polar.is_some() {
        sunrise
    } else {
        eph.sunrise_centre(local_midnight, loc).unwrap_or(sunrise)
    };
    let sunset_centre = if polar.is_some() {
        sunset
    } else {
        eph.sunset_centre(sunrise_centre, loc).unwrap_or(sunset)
    };
    let next_sunrise_centre = if polar.is_some() {
        next_sunrise
    } else {
        eph.sunrise_centre(sunrise_centre + 0.5, loc)
            .unwrap_or(next_sunrise)
    };
    let moonrise_centre = eph
        .moonrise_centre(local_midnight, loc)
        .ok()
        .filter(|&t| t < local_midnight + 1.0)
        .or(moonrise);
    let moonset_centre = moonrise_centre.and_then(|r| eph.moonset_centre(r, loc).ok().or(moonset));
    Ok(DayPanchang {
        polar,
        weekday: weekday(local_midnight + 0.5),
        sunrise,
        sunset,
        next_sunrise,
        moonrise,
        moonset,
        sunrise_centre,
        sunset_centre,
        next_sunrise_centre,
        moonrise_centre,
        moonset_centre,
        tithi: tithi_at(eph, sunrise)?,
        nakshatra: nakshatra_at(eph, sunrise)?,
        rashi: rashi_at(eph, sunrise)?,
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
    fn vishti_windows_are_half_tithis() {
        let eph = astro::SwissBackend::new().unwrap();
        let from = julian_day(2026, 3, 1.0);
        let w = vishti_windows(&eph, from, from + 30.0).unwrap();
        // Vishti recurs eight times in a lunar month, each about half a tithi (about 11 to 13 hours) long.
        assert!((7..=9).contains(&w.len()), "{} windows", w.len());
        for x in &w {
            let hours = (x.end - x.start) * 24.0;
            assert!((9.0..15.0).contains(&hours), "{hours} h");
            let mid = 0.5 * (x.start + x.end);
            assert!(
                x.blocks(x.start + 1e-3)
                    && !x.blocks(x.end + 1e-3)
                    && x.blocks(mid - 0.2 * (x.end - x.start))
            );
        }
    }

    #[test]
    fn weekday_known() {
        // 2026-12-16 is a Wednesday (3). Noon JD of that day:
        assert_eq!(weekday(julian_day(2026, 12, 16.5)), 3);
    }
}
