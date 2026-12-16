//! Lunar month, Adhik month and Samvat checks against well-known facts (Ahmedabad, IST).

use astro::{GeoLocation, SwissBackend};
use panchang::calendar::{Paksha, MONTH_KARTIK};
use panchang::day_panchang;

const LOC: GeoLocation = GeoLocation::AHMEDABAD;

fn cal(y: i32, m: u32, d: u32) -> panchang::calendar::CalendarDay {
    let eph = SwissBackend::new().unwrap();
    day_panchang(&eph, y, m, d, &LOC).unwrap().calendar
}

#[test]
fn festival_months_and_pakshas() {
    // (date, month number, paksha, tithi in paksha, Vikram Samvat)
    let cases = [
        ((2025, 3, 14), 12, Paksha::Shukla, 15, 2081), // Holi, Phalguna Purnima
        ((2025, 4, 6), 1, Paksha::Shukla, 9, 2081),    // Ram Navami, Chaitra Sud 9
        ((2025, 6, 6), 3, Paksha::Shukla, 11, 2081),   // Nirjala Ekadashi, Jyeshtha Sud 11
        ((2025, 8, 16), 5, Paksha::Krishna, 8, 2081),  // Janmashtami, Shravan Vad 8 (Amanta)
        ((2025, 10, 21), 7, Paksha::Krishna, 15, 2081), // Diwali, Ashwin Amavasya
        ((2025, 10, 22), 8, Paksha::Shukla, 1, 2082),  // Bestu Varas, Kartik Sud 1
    ];
    for ((y, m, d), month, paksha, t, vs) in cases.into_iter() {
        let c = cal(y, m, d);
        assert_eq!(c.month.number, month, "month on {y}-{m}-{d}");
        assert!(!c.month.adhik, "{y}-{m}-{d} is not Adhik");
        assert_eq!(c.paksha, paksha, "paksha on {y}-{m}-{d}");
        assert_eq!(c.tithi_in_paksha, t, "tithi on {y}-{m}-{d}");
        assert_eq!(c.vikram_samvat, vs, "samvat on {y}-{m}-{d}");
    }
}

#[test]
fn vikram_samvat_changes_on_bestu_varas() {
    assert_eq!(cal(2025, 10, 21).vikram_samvat, 2081);
    assert_eq!(cal(2025, 10, 22).vikram_samvat, 2082);
    assert_eq!(cal(2026, 1, 14).vikram_samvat, 2082);
    assert_eq!(cal(2026, 10, 1).vikram_samvat, 2082);
    assert_eq!(cal(2026, 11, 10).month.number, MONTH_KARTIK); // after Diwali 2026 (8 Nov)
    assert_eq!(cal(2026, 11, 10).vikram_samvat, 2083);
    assert_eq!(cal(2025, 3, 14).shaka, 1946);
    assert_eq!(cal(2025, 4, 6).shaka, 1947); // Shaka 1947 begins at Chaitra Shukla Pratipada, 30 March 2025
    assert_eq!(cal(2026, 1, 14).shaka, 1947);
}

#[test]
fn adhik_months_2018_to_2026() {
    // (date inside the Adhik month, month number it is named after)
    let adhik = [
        ((2018, 6, 1), 3),  // Adhik Jyeshtha 2018
        ((2020, 10, 1), 7), // Adhik Ashwin 2020
        ((2023, 8, 1), 5),  // Adhik Shravan 2023
        ((2026, 6, 1), 3),  // Adhik Jyeshtha 2026
    ];
    for ((y, m, d), number) in adhik {
        let c = cal(y, m, d);
        assert!(c.month.adhik, "{y}-{m}-{d} should be Adhik");
        assert_eq!(c.month.number, number, "name of Adhik month on {y}-{m}-{d}");
    }
    // The following regular month carries the same name and is not Adhik.
    let nij = cal(2023, 8, 25);
    assert!(!nij.month.adhik);
    assert_eq!(nij.month.number, 5);
}
