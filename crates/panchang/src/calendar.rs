//! Lunar months (Amanta), Adhik months, paksha and the Vikram Samvat / Shaka years.
//!
//! Rules (Gujarati / Amanta):
//! - A lunar month runs from one new moon to the next.
//! - It is named after the Sun's sign entered (sankranti) during it: Mesha -> Chaitra, Vrishabha ->
//!   Vaishakha, ... Meena -> Phalguna.
//! - A month with no sankranti is Adhik and takes the name of the month that follows.
//! - Vikram Samvat (Gujarati) begins on Kartik Shukla Pratipada, the day after Diwali.

use crate::{next_boundary, tithi_at};
use astro::{Ephemeris, Error};

/// Amanta lunar month numbers 1..=12 in order from Chaitra.
pub const MONTH_CHAITRA: u8 = 1;
/// Kartik, the first month of the Gujarati year.
pub const MONTH_KARTIK: u8 = 8;

/// A lunar month with its boundaries (JD, UT).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LunarMonth {
    /// New moon that starts the month.
    pub start: f64,
    /// New moon that ends the month.
    pub end: f64,
    /// 1 = Chaitra .. 12 = Phalguna (for an Adhik month, the month it precedes).
    pub number: u8,
    /// True for an Adhik (intercalary) month.
    pub adhik: bool,
}

/// Shukla (waxing) or Krishna (waning) half of a lunar month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paksha {
    /// Waxing half, tithis 1..=15.
    Shukla,
    /// Waning half, tithis 16..=30.
    Krishna,
}

/// Calendar position of a day: month, paksha, day within paksha and years.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalendarDay {
    /// The Amanta lunar month the day falls in.
    pub month: LunarMonth,
    /// Waxing or waning half.
    pub paksha: Paksha,
    /// Tithi number inside the paksha, 1..=15 (15 = Purnima or Amavasya).
    pub tithi_in_paksha: u8,
    /// Gujarati Vikram Samvat year.
    pub vikram_samvat: i32,
    /// Shaka Samvat year.
    pub shaka: i32,
}

/// Paksha for a tithi 1..=30.
pub fn paksha(tithi: u8) -> Paksha {
    if tithi <= 15 {
        Paksha::Shukla
    } else {
        Paksha::Krishna
    }
}

/// Tithi number inside its paksha, 1..=15.
pub fn tithi_in_paksha(tithi: u8) -> u8 {
    (tithi - 1) % 15 + 1
}

/// Moon-minus-Sun elongation wrapped to (-180, 180].
fn signed_elongation<E: Ephemeris>(eph: &E, jd: f64) -> Result<f64, Error> {
    let (s, m) = eph.sun_moon(jd)?;
    Ok((m - s + 180.0).rem_euclid(360.0) - 180.0)
}

/// First new moon (JD, UT) strictly after `jd`.
pub fn next_new_moon<E: Ephemeris>(eph: &E, jd: f64) -> Result<f64, Error> {
    let step = 0.25;
    let mut lo = jd;
    let mut f_lo = signed_elongation(eph, lo)?;
    for _ in 0..200 {
        let hi = lo + step;
        let f_hi = signed_elongation(eph, hi)?;
        // New moon: elongation passes from just below 360 to just above 0.
        if f_lo < 0.0 && f_hi >= 0.0 && f_lo > -90.0 {
            let (mut a, mut b) = (lo, hi);
            for _ in 0..40 {
                let mid = 0.5 * (a + b);
                if signed_elongation(eph, mid)? < 0.0 {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            return Ok(0.5 * (a + b));
        }
        lo = hi;
        f_lo = f_hi;
    }
    Err(Error::Backend("no new moon found within 50 days".into()))
}

/// The lunar month that contains instant `jd`.
pub fn lunar_month_at<E: Ephemeris>(eph: &E, jd: f64) -> Result<LunarMonth, Error> {
    let mut start = next_new_moon(eph, jd - 31.0)?;
    loop {
        let end = next_new_moon(eph, start + 1.0)?;
        if end > jd {
            return month_between(eph, start, end);
        }
        start = end;
    }
}

fn month_between<E: Ephemeris>(eph: &E, start: f64, end: f64) -> Result<LunarMonth, Error> {
    let sankranti = |from: f64| next_boundary(eph, from, 30.0, 0.5, |sun, _| sun.rem_euclid(360.0));
    let rashi_after = |t: f64| -> Result<u8, Error> {
        let (sun, _) = eph.sun_moon(t + 0.01)?;
        Ok((sun.rem_euclid(360.0) / 30.0).floor() as u8 + 1)
    };
    let s1 = sankranti(start)?;
    if s1 < end {
        Ok(LunarMonth {
            start,
            end,
            number: rashi_after(s1)?,
            adhik: false,
        })
    } else {
        // No sankranti inside the month: Adhik, named for the month that follows.
        Ok(LunarMonth {
            start,
            end,
            number: rashi_after(s1)?,
            adhik: true,
        })
    }
}

/// Gujarati Vikram Samvat for a lunar month number and Gregorian date month (1..=12) and year.
pub fn vikram_samvat(month_number: u8, gregorian_year: i32, gregorian_month: u32) -> i32 {
    if month_number >= MONTH_KARTIK && gregorian_month >= 8 {
        gregorian_year + 57
    } else {
        gregorian_year + 56
    }
}

/// Shaka Samvat for a lunar month number and Gregorian date month and year.
pub fn shaka_year(month_number: u8, gregorian_year: i32, gregorian_month: u32) -> i32 {
    if month_number >= 10 && gregorian_month <= 6 {
        gregorian_year - 79
    } else {
        gregorian_year - 78
    }
}

/// Calendar position for the civil day whose sunrise is `sunrise` (JD, UT) on Gregorian
/// `year`-`month`.
pub fn calendar_day<E: Ephemeris>(
    eph: &E,
    sunrise: f64,
    year: i32,
    month: u32,
) -> Result<CalendarDay, Error> {
    let t = tithi_at(eph, sunrise)?;
    let m = lunar_month_at(eph, sunrise)?;
    Ok(CalendarDay {
        month: m,
        paksha: paksha(t.index),
        tithi_in_paksha: tithi_in_paksha(t.index),
        vikram_samvat: vikram_samvat(m.number, year, month),
        shaka: shaka_year(m.number, year, month),
    })
}
