//! Astronomy layer for KaalChakra: Julian days, geographic locations and the `Ephemeris` trait,
//! with a Swiss Ephemeris backend (pure-Rust port, Moshier theory, no data files).
//!
//! All longitudes returned by [`Ephemeris`] are sidereal in degrees. The ayanamsa defaults to
//! Lahiri (Chitrapaksha); see [`Ayanamsa`] for the alternatives.

pub mod eclipse;

use swisseph::flags::{CalcFlags, RiseSetFlags};
use swisseph::types::SiderealMode;
use swisseph::{Body, Ephemeris as Swe, EphemerisConfig};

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

/// Gregorian calendar date (year, month, day, fractional hours) for a Julian Day (UT).
pub fn calendar_date(jd_ut: f64) -> (i32, u32, u32, f64) {
    let (y, m, d, h) = swisseph::date::revjul(jd_ut, swisseph::types::CalendarType::Gregorian);
    (y, m as u32, d as u32, h)
}

/// A place on Earth. East longitude and north latitude are positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoLocation {
    /// Degrees east of Greenwich.
    pub longitude: f64,
    /// Degrees north of the equator.
    pub latitude: f64,
    /// Metres above sea level.
    pub altitude: f64,
    /// Hours east of UTC for the civil day (e.g. 5.5 for India).
    pub utc_offset_hours: f64,
}

impl GeoLocation {
    /// Ahmedabad, Gujarat (IST).
    pub const AHMEDABAD: GeoLocation = GeoLocation {
        longitude: 72.5714,
        latitude: 23.0225,
        altitude: 49.0,
        utc_offset_hours: 5.5,
    };
    /// Vadodara, Gujarat (IST).
    pub const VADODARA: GeoLocation = GeoLocation {
        longitude: 73.1812,
        latitude: 22.3072,
        altitude: 39.0,
        utc_offset_hours: 5.5,
    };
}

/// Errors from the ephemeris backend.
#[derive(Debug)]
pub enum Error {
    /// The backend failed (message from the underlying library).
    Backend(String),
    /// The Sun never rises or sets on this day at this place.
    NoRiseSet,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Backend(m) => write!(f, "ephemeris error: {m}"),
            Error::NoRiseSet => write!(f, "no sunrise or sunset at this place on this day"),
        }
    }
}

impl std::error::Error for Error {}

/// Source of sidereal Sun and Moon positions and rise/set times.
pub trait Ephemeris {
    /// Sidereal (Lahiri) longitudes in degrees of the Sun and Moon at `jd_ut`.
    fn sun_moon(&self, jd_ut: f64) -> Result<(f64, f64), Error>;
    /// First sunrise after `jd_ut` at `loc`, as a Julian Day (UT).
    fn sunrise(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// First sunset after `jd_ut` at `loc`, as a Julian Day (UT).
    fn sunset(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// First moonrise after `jd_ut` at `loc`, as a Julian Day (UT).
    fn moonrise(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// First moonset after `jd_ut` at `loc`, as a Julian Day (UT).
    fn moonset(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// Like [`Ephemeris::sunrise`] but for the centre of the Sun's disc instead of its upper edge (refraction
    /// still applies). Newspaper almanacs often print this convention; it is 1 to 3 minutes later at sunrise.
    fn sunrise_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// Sunset of the centre of the Sun's disc (see [`Ephemeris::sunrise_centre`]); earlier than the edge sunset.
    fn sunset_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// Moonrise of the centre of the Moon's disc (see [`Ephemeris::sunrise_centre`]).
    fn moonrise_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
    /// Moonset of the centre of the Moon's disc (see [`Ephemeris::sunrise_centre`]).
    fn moonset_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error>;
}

/// Sidereal zodiac offset (ayanamsa) used for all longitudes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ayanamsa {
    /// Lahiri / Chitrapaksha, the Indian government standard and the default everywhere.
    #[default]
    Lahiri,
    /// B. V. Raman's ayanamsa (about 1.4 degrees less than Lahiri).
    Raman,
    /// Krishnamurti (KP) ayanamsa, within a few arc-minutes of Lahiri.
    Krishnamurti,
}

impl Ayanamsa {
    /// Every supported ayanamsa.
    pub const ALL: [Ayanamsa; 3] = [Ayanamsa::Lahiri, Ayanamsa::Raman, Ayanamsa::Krishnamurti];

    /// Stable lowercase id used in the API and on the command line.
    pub fn id(self) -> &'static str {
        match self {
            Ayanamsa::Lahiri => "lahiri",
            Ayanamsa::Raman => "raman",
            Ayanamsa::Krishnamurti => "kp",
        }
    }

    /// Parse an id from [`Ayanamsa::id`] (case-insensitive; `krishnamurti` is accepted for `kp`).
    pub fn from_id(id: &str) -> Option<Self> {
        match id.to_ascii_lowercase().as_str() {
            "lahiri" => Some(Ayanamsa::Lahiri),
            "raman" => Some(Ayanamsa::Raman),
            "kp" | "krishnamurti" => Some(Ayanamsa::Krishnamurti),
            _ => None,
        }
    }

    fn mode(self) -> SiderealMode {
        match self {
            Ayanamsa::Lahiri => SiderealMode::Lahiri,
            Ayanamsa::Raman => SiderealMode::Raman,
            Ayanamsa::Krishnamurti => SiderealMode::Krishnamurti,
        }
    }
}

/// Swiss Ephemeris backend (Moshier theory, sidereal; Lahiri unless another [`Ayanamsa`] is chosen).
pub struct SwissBackend {
    eph: Swe,
    ayanamsa: Ayanamsa,
}

impl SwissBackend {
    /// Create the backend with the Lahiri ayanamsa. Needs no data files.
    pub fn new() -> Result<Self, Error> {
        Self::with_ayanamsa(Ayanamsa::Lahiri)
    }

    /// Create the backend with a chosen ayanamsa.
    pub fn with_ayanamsa(ayanamsa: Ayanamsa) -> Result<Self, Error> {
        let mut config = EphemerisConfig::default();
        // Fills the reference epoch and offset from the library's table.
        config.set_sidereal_mode(ayanamsa.mode() as i32, 0.0, 0.0);
        let eph = Swe::new(config).map_err(|e| Error::Backend(e.to_string()))?;
        Ok(Self { eph, ayanamsa })
    }

    /// The ayanamsa in use.
    pub fn ayanamsa(&self) -> Ayanamsa {
        self.ayanamsa
    }

    /// The underlying Swiss Ephemeris handle (for modules in this crate).
    pub(crate) fn swe(&self) -> &Swe {
        &self.eph
    }

    fn rise_set(
        &self,
        jd_ut: f64,
        body: Body,
        flag: RiseSetFlags,
        loc: &GeoLocation,
    ) -> Result<f64, Error> {
        self.eph
            .rise_trans(
                jd_ut,
                body,
                None,
                CalcFlags::MOSEPH,
                flag,
                [loc.longitude, loc.latitude, loc.altitude],
                1013.25,
                15.0,
            )
            .map(|r| r.time)
            .map_err(|e| match e {
                swisseph::Error::CircumpolarBody => Error::NoRiseSet,
                other => Error::Backend(other.to_string()),
            })
    }
}

impl Ephemeris for SwissBackend {
    fn sun_moon(&self, jd_ut: f64) -> Result<(f64, f64), Error> {
        let flags = CalcFlags::MOSEPH | CalcFlags::SIDEREAL;
        let sun = self
            .eph
            .calc_ut(jd_ut, Body::Sun, flags)
            .map_err(|e| Error::Backend(e.to_string()))?;
        let moon = self
            .eph
            .calc_ut(jd_ut, Body::Moon, flags)
            .map_err(|e| Error::Backend(e.to_string()))?;
        Ok((sun.data[0], moon.data[0]))
    }

    fn sunrise(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(jd_ut, Body::Sun, RiseSetFlags::RISE, loc)
    }

    fn sunset(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(jd_ut, Body::Sun, RiseSetFlags::SET, loc)
    }

    fn moonrise(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(jd_ut, Body::Moon, RiseSetFlags::RISE, loc)
    }

    fn moonset(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(jd_ut, Body::Moon, RiseSetFlags::SET, loc)
    }

    fn sunrise_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(
            jd_ut,
            Body::Sun,
            RiseSetFlags::RISE | RiseSetFlags::DISC_CENTER,
            loc,
        )
    }

    fn sunset_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(
            jd_ut,
            Body::Sun,
            RiseSetFlags::SET | RiseSetFlags::DISC_CENTER,
            loc,
        )
    }

    fn moonrise_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(
            jd_ut,
            Body::Moon,
            RiseSetFlags::RISE | RiseSetFlags::DISC_CENTER,
            loc,
        )
    }

    fn moonset_centre(&self, jd_ut: f64, loc: &GeoLocation) -> Result<f64, Error> {
        self.rise_set(
            jd_ut,
            Body::Moon,
            RiseSetFlags::SET | RiseSetFlags::DISC_CENTER,
            loc,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn j2000_epoch() {
        assert!((julian_day(2000, 1, 1.5) - 2451545.0).abs() < 1e-9);
    }

    #[test]
    fn meeus_example_1957() {
        assert!((julian_day(1957, 10, 4.81) - 2436116.31).abs() < 1e-6);
    }

    #[test]
    fn sidereal_sun_at_j2000() {
        // Tropical Sun is ~280.37 deg at J2000; Lahiri ayanamsa ~23.86 deg, so sidereal ~256.5.
        let b = SwissBackend::new().unwrap();
        let (sun, _) = b.sun_moon(2451545.0).unwrap();
        assert!((sun - 256.5).abs() < 0.2, "sun = {sun}");
    }

    #[test]
    fn ayanamsa_options_differ_as_published() {
        // Raman is about 1.4 degrees below Lahiri, KP within a few arc-minutes (Lahiri 23.86 at J2000).
        let get = |a| {
            let b = SwissBackend::with_ayanamsa(a).unwrap();
            b.sun_moon(2451545.0).unwrap().0
        };
        let (l, r, k) = (
            get(Ayanamsa::Lahiri),
            get(Ayanamsa::Raman),
            get(Ayanamsa::Krishnamurti),
        );
        assert!((r - l - 1.4).abs() < 0.1, "raman - lahiri = {}", r - l);
        assert!((k - l).abs() < 0.1, "kp - lahiri = {}", k - l);
        assert_eq!(Ayanamsa::from_id("KP"), Some(Ayanamsa::Krishnamurti));
        for a in Ayanamsa::ALL {
            assert_eq!(Ayanamsa::from_id(a.id()), Some(a));
        }
    }

    #[test]
    fn ahmedabad_sunrise_is_early_morning_ist() {
        let b = SwissBackend::new().unwrap();
        let jd = julian_day(2026, 1, 14.0) - 5.5 / 24.0; // 00:00 IST
        let rise = b.sunrise(jd, &GeoLocation::AHMEDABAD).unwrap();
        let hours_ist = (rise - jd) * 24.0;
        assert!(
            (7.0..7.4).contains(&hours_ist),
            "sunrise at {hours_ist} h IST"
        );
    }
}
