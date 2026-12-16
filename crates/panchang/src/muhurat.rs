//! Daily time windows: choghadiya, Rahu kaal, Yamaganda, Gulika, Abhijit and Brahma muhurta.
//! All times are Julian Days (UT). `weekday` is 0 = Sunday.

/// A named time window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    /// Start (JD, UT).
    pub start: f64,
    /// End (JD, UT).
    pub end: f64,
}

/// The seven choghadiya kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choghadiya {
    /// Udveg (anxiety), inauspicious.
    Udveg,
    /// Chal (moving), neutral.
    Chal,
    /// Labh (gain), auspicious.
    Labh,
    /// Amrit (nectar), most auspicious.
    Amrit,
    /// Kaal (death), inauspicious.
    Kaal,
    /// Shubh (good), auspicious.
    Shubh,
    /// Rog (disease), inauspicious.
    Rog,
}

impl Choghadiya {
    /// True for Amrit, Shubh and Labh.
    pub fn is_auspicious(self) -> bool {
        matches!(
            self,
            Choghadiya::Amrit | Choghadiya::Shubh | Choghadiya::Labh
        )
    }
}

const DAY_SEQUENCE: [Choghadiya; 7] = [
    Choghadiya::Udveg,
    Choghadiya::Chal,
    Choghadiya::Labh,
    Choghadiya::Amrit,
    Choghadiya::Kaal,
    Choghadiya::Shubh,
    Choghadiya::Rog,
];
const DAY_START: [usize; 7] = [0, 3, 6, 2, 5, 1, 4]; // Sun..Sat -> index in DAY_SEQUENCE

const NIGHT_SEQUENCE: [Choghadiya; 7] = [
    Choghadiya::Shubh,
    Choghadiya::Amrit,
    Choghadiya::Chal,
    Choghadiya::Rog,
    Choghadiya::Kaal,
    Choghadiya::Labh,
    Choghadiya::Udveg,
];
const NIGHT_START: [usize; 7] = [0, 2, 4, 6, 1, 3, 5]; // Sun..Sat -> index in NIGHT_SEQUENCE

fn split(start: f64, end: f64, parts: usize) -> impl Iterator<Item = Window> {
    let len = (end - start) / parts as f64;
    (0..parts).map(move |i| Window {
        start: start + len * i as f64,
        end: start + len * (i + 1) as f64,
    })
}

/// The eight daytime choghadiya windows between sunrise and sunset.
pub fn day_choghadiya(weekday: u8, sunrise: f64, sunset: f64) -> Vec<(Choghadiya, Window)> {
    split(sunrise, sunset, 8)
        .enumerate()
        .map(|(i, w)| (DAY_SEQUENCE[(DAY_START[weekday as usize % 7] + i) % 7], w))
        .collect()
}

/// The eight night choghadiya windows between sunset and the next sunrise.
pub fn night_choghadiya(weekday: u8, sunset: f64, next_sunrise: f64) -> Vec<(Choghadiya, Window)> {
    split(sunset, next_sunrise, 8)
        .enumerate()
        .map(|(i, w)| {
            (
                NIGHT_SEQUENCE[(NIGHT_START[weekday as usize % 7] + i) % 7],
                w,
            )
        })
        .collect()
}

fn eighth(sunrise: f64, sunset: f64, part: usize) -> Window {
    split(sunrise, sunset, 8).nth(part - 1).expect("part 1..=8")
}

/// Rahu kaal: one eighth of the day, position depends on weekday.
pub fn rahu_kaal(weekday: u8, sunrise: f64, sunset: f64) -> Window {
    eighth(sunrise, sunset, [8, 2, 7, 5, 6, 4, 3][weekday as usize % 7])
}

/// Yamaganda kaal.
pub fn yamaganda(weekday: u8, sunrise: f64, sunset: f64) -> Window {
    eighth(sunrise, sunset, [5, 4, 3, 2, 1, 7, 6][weekday as usize % 7])
}

/// Gulika kaal.
pub fn gulika(weekday: u8, sunrise: f64, sunset: f64) -> Window {
    eighth(sunrise, sunset, [7, 6, 5, 4, 3, 2, 1][weekday as usize % 7])
}

/// Abhijit muhurta: the eighth of fifteen equal parts of the day (around local noon).
pub fn abhijit(sunrise: f64, sunset: f64) -> Window {
    split(sunrise, sunset, 15).nth(7).expect("part 8")
}

/// Brahma muhurta: the 48 minutes starting 96 minutes before sunrise.
pub fn brahma_muhurta(sunrise: f64) -> Window {
    Window {
        start: sunrise - 96.0 / 1440.0,
        end: sunrise - 48.0 / 1440.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choghadiya_sequences_match_published_tables() {
        use Choghadiya::*;
        let kinds =
            |v: Vec<(Choghadiya, Window)>| v.into_iter().map(|(k, _)| k).collect::<Vec<_>>();
        assert_eq!(
            kinds(day_choghadiya(0, 0.0, 1.0)),
            [Udveg, Chal, Labh, Amrit, Kaal, Shubh, Rog, Udveg]
        );
        assert_eq!(
            kinds(day_choghadiya(1, 0.0, 1.0)),
            [Amrit, Kaal, Shubh, Rog, Udveg, Chal, Labh, Amrit]
        );
        assert_eq!(
            kinds(night_choghadiya(0, 0.0, 1.0)),
            [Shubh, Amrit, Chal, Rog, Kaal, Labh, Udveg, Shubh]
        );
        assert_eq!(kinds(day_choghadiya(6, 0.0, 1.0))[0], Kaal); // Saturday starts with Kaal
    }

    #[test]
    fn kaal_windows_are_eighths() {
        let w = rahu_kaal(0, 0.0, 0.8); // Sunday: last eighth
        assert!((w.start - 0.7).abs() < 1e-12 && (w.end - 0.8).abs() < 1e-12);
        let a = abhijit(0.0, 1.5); // 8th of 15 parts of 1.5 days
        assert!((a.start - 0.7).abs() < 1e-12 && (a.end - 0.8).abs() < 1e-12);
    }
}
