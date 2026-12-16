//! Regional calendar systems derived from the same astronomy: lunisolar conventions (re-exported from
//! `calendar_data::regional`, pure and wasm-safe) and the ephemeris-driven solar month starts of the
//! Tamil, Malayalam and Bengali calendars.

pub use calendar_data::regional::*;

use crate::calendar::next_sankranti;
use astro::{calendar_date, julian_day, Ephemeris, Error};

/// Local clock facts of one civil date, supplied by the caller (the generator knows the city's zone).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayTimes {
    /// UTC offset in minutes (east positive) at that date.
    pub utc_offset: i32,
    /// Sunrise, minutes since local midnight.
    pub sunrise: i32,
    /// Sunset, minutes since local midnight.
    pub sunset: i32,
}

/// Month starts of `system` that fall in Gregorian `year` (plus the month before and after, so any date of the
/// year can be located). `day_times` returns the local clock facts for a date.
pub fn solar_months<E: Ephemeris>(
    eph: &E,
    system: SolarSystem,
    year: i32,
    day_times: impl Fn((i32, u32, u32)) -> Result<DayTimes, Error>,
) -> Result<SolarMonths, Error> {
    let mut jd = julian_day(year - 1, 11, 25.0);
    let stop = julian_day(year + 1, 2, 15.0);
    let mut starts = Vec::new();
    while jd < stop {
        let (t, sign) = next_sankranti(eph, jd)?;
        jd = t + 1.0;
        // Local date and minute of the sankranti: use the offset of the UTC date, then confirm on the local date.
        let (y, m, d, _) = calendar_date(t);
        let guess = day_times((y, m, d))?;
        let (ly, lm, ld, hours) = calendar_date(t + f64::from(guess.utc_offset) / 1440.0);
        let local = (ly, lm, ld);
        let times = day_times(local)?;
        let minute = (hours * 60.0).floor() as i32;
        let offset = system.start_offset_days(SankrantiContext {
            minute,
            sunrise: times.sunrise,
            sunset: times.sunset,
        });
        let month = ((i32::from(sign) - i32::from(system.first_rashi())).rem_euclid(12) + 1) as u8;
        starts.push(SolarMonthStart {
            month,
            date: add_days(local, i64::from(offset)),
        });
    }
    Ok(SolarMonths { system, starts })
}
