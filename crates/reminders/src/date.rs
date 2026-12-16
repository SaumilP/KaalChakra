//! Minimal proleptic Gregorian date arithmetic (no clock, no time-zone database), so the crate stays wasm-safe
//! and deterministic. Day numbers count days since 1970-01-01.

/// A civil date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Civil {
    /// Year.
    pub y: i32,
    /// Month 1..=12.
    pub m: u32,
    /// Day 1..=31.
    pub d: u32,
}

impl Civil {
    /// Parse `YYYY-MM-DD`; `None` for anything else, including impossible dates.
    pub fn parse(s: &str) -> Option<Civil> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let y: i32 = s.get(0..4)?.parse().ok()?;
        let m: u32 = s.get(5..7)?.parse().ok()?;
        let d: u32 = s.get(8..10)?.parse().ok()?;
        let c = Civil { y, m, d };
        let valid = (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m);
        (valid && c.is_canonical(s)).then_some(c)
    }

    fn is_canonical(&self, s: &str) -> bool {
        self.iso() == s
    }

    /// `YYYY-MM-DD`.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }

    /// Days since 1970-01-01.
    pub fn to_days(self) -> i64 {
        let y = i64::from(self.y) - i64::from(self.m <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (i64::from(self.m) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.d) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` days since 1970-01-01.
    pub fn from_days(days: i64) -> Civil {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let y = (yoe + era * 400) as i32 + i32::from(m <= 2);
        Civil { y, m, d }
    }

    /// This date shifted by `n` days (negative allowed).
    pub fn plus_days(self, n: i64) -> Civil {
        Civil::from_days(self.to_days() + n)
    }

    /// Weekday, 0 = Sunday.
    pub fn weekday(self) -> u8 {
        (self.to_days() + 4).rem_euclid(7) as u8
    }
}

/// Days in a Gregorian month.
pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
    }
}

/// Format minutes since the Unix epoch (UTC) as `YYYY-MM-DDTHH:MMZ`.
pub fn utc_string(epoch_min: i64) -> String {
    let days = epoch_min.div_euclid(1440);
    let m = epoch_min.rem_euclid(1440);
    format!(
        "{}T{:02}:{:02}Z",
        Civil::from_days(days).iso(),
        m / 60,
        m % 60
    )
}

/// Format a local date plus minutes since local midnight (may be negative or exceed 1440) as `YYYY-MM-DDTHH:MM`.
pub fn local_string(date: Civil, minutes: i32) -> String {
    let days = i64::from(minutes).div_euclid(1440);
    let m = minutes.rem_euclid(1440);
    format!("{}T{:02}:{:02}", date.plus_days(days).iso(), m / 60, m % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn known_dates() {
        assert_eq!(
            Civil {
                y: 1970,
                m: 1,
                d: 1
            }
            .to_days(),
            0
        );
        assert_eq!(
            Civil {
                y: 2026,
                m: 11,
                d: 8
            }
            .weekday(),
            0
        ); // Diwali 2026 is a Sunday
        assert_eq!(
            Civil::parse("2024-02-29").unwrap().plus_days(1).iso(),
            "2024-03-01"
        );
        assert!(Civil::parse("2025-02-29").is_none());
        assert!(Civil::parse("2025-2-9").is_none());
        assert!(Civil::parse("2025-13-01").is_none());
    }

    #[test]
    fn utc_formatting_crosses_midnight() {
        assert_eq!(utc_string(-1), "1969-12-31T23:59Z");
        assert_eq!(
            local_string(
                Civil {
                    y: 2026,
                    m: 1,
                    d: 1
                },
                -30
            ),
            "2025-12-31T23:30"
        );
        assert_eq!(
            local_string(
                Civil {
                    y: 2026,
                    m: 1,
                    d: 1
                },
                1500
            ),
            "2026-01-02T01:00"
        );
    }

    proptest! {
        #[test]
        fn days_round_trip(days in -800_000i64..800_000) {
            let c = Civil::from_days(days);
            prop_assert_eq!(c.to_days(), days);
            prop_assert_eq!(Civil::parse(&c.iso()).unwrap(), c);
            prop_assert_eq!(c.weekday() as i64, (days + 4).rem_euclid(7));
        }
    }
}
