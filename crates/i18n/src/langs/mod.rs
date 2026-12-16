//! One static table per language. Adding a language is: a new file here, a `Lang` variant and one line in
//! `Lang::data`. The completeness test in `lib.rs` then tells you what is missing.

pub mod bn;
pub mod en;
pub mod gu;
pub mod hi;
pub mod kn;
pub mod ml;
pub mod mr;
pub mod ta;
pub mod te;
