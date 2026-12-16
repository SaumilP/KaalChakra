//! Localisation helpers: Gujarati numerals and (later) Panchang term glossaries.

const GUJARATI_DIGITS: [char; 10] = ['૦', '૧', '૨', '૩', '૪', '૫', '૬', '૭', '૮', '૯'];

/// Replace ASCII digits in `s` with Gujarati digits.
pub fn to_gujarati_digits(s: &str) -> String {
    s.chars()
        .map(|c| c.to_digit(10).map_or(c, |d| GUJARATI_DIGITS[d as usize]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_year() {
        assert_eq!(to_gujarati_digits("2027"), "૨૦૨૭");
        assert_eq!(to_gujarati_digits("૧૨ Jan"), "૧૨ Jan");
    }
}
