//! Kept for source compatibility: the web shell's keys now live in the same per-language tables as every
//! other key (see `langs/`), so this simply forwards to [`crate::ui`].

use crate::Lang;

/// Interface label for `key`; unknown keys return the key itself so a gap is visible.
pub fn ui(lang: Lang, key: &'static str) -> &'static str {
    crate::ui(lang, key)
}
