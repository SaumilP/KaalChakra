//! Tradition profiles: dates that follow one named community's published calendar instead of the engine's
//! default (Smarta, tithi at sunrise). A profile is *data with provenance*: every date carries the source it
//! came from, and a profile is only shown as verified when a reviewer from that community has confirmed it.
//!
//! The first profile is `pushtimarg-nathdwara` (Nathdwara Tippani). It is deliberately separate from any
//! ISKCON or Gaudiya reckoning.

use serde::{Deserialize, Serialize};

/// Where a date comes from. Dates are recorded as facts with a link, never as copied calendar text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// What kind of source: `haveli` (the temple's own Tippani), `press` (a report of the haveli's date),
    /// `community` (a Pushtimarg listing that names no haveli), `iskcon` (comparison only) or `computed`
    /// (KaalChakra's own rule, not a source).
    pub kind: String,
    /// Human-readable label, for example "ISKCON calendar for Nathdwara (Drik Panchang)".
    pub label: String,
    /// `YYYY-MM-DD` the source gives, or the engine computes for `computed`.
    pub date: String,
    /// Link to the page the fact was read from. Empty for `computed`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
}

/// A parana (fast-breaking) window. Its own fact with its own source: never derived from the fasting date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parana {
    /// City id the window was validated for.
    pub city: String,
    /// `HH:MM` local start.
    pub from: String,
    /// `HH:MM` local end.
    pub to: String,
    /// Where the window comes from.
    pub source: Source,
}

/// One observance in a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileEntry {
    /// Stable id, for example `ekadashi_yogini_2026`.
    pub id: String,
    /// `ekadashi` or `utsav`.
    pub kind: String,
    /// Id of the engine rule this observance corresponds to, when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rule_id: String,
    /// Gregorian year.
    pub year: i32,
    /// English name (filled from the festival catalogue when the data file leaves it out).
    #[serde(default)]
    pub name_en: String,
    /// Gujarati name (filled from the festival catalogue when the data file leaves it out).
    #[serde(default)]
    pub name_gu: String,
    /// The haveli's own published date. Absent until a haveli source is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub haveli: Option<Source>,
    /// Other references, for comparison. Not the haveli's date.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<Source>,
    /// Parana window, only where validated for this profile and city.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parana: Option<Parana>,
    /// `needs_review` until a haveli reviewer confirms it.
    pub status: String,
}

impl ProfileEntry {
    /// True when the recorded references do not all give the same date.
    pub fn references_disagree(&self) -> bool {
        let mut dates: Vec<&str> = self.references.iter().map(|r| r.date.as_str()).collect();
        if let Some(h) = &self.haveli {
            dates.push(&h.date);
        }
        dates.sort_unstable();
        dates.dedup();
        dates.len() > 1
    }

    /// The date used to order entries: the haveli's when known, otherwise the earliest reference.
    pub fn sort_date(&self) -> Option<&str> {
        self.haveli
            .as_ref()
            .map(|h| h.date.as_str())
            .or_else(|| self.references.iter().map(|r| r.date.as_str()).min())
    }
}

/// A named tradition profile and its entries (written as `api/v1/profiles/{id}.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Stable id, `pushtimarg-nathdwara`.
    pub id: String,
    /// English name.
    pub name_en: String,
    /// Gujarati name.
    pub name_gu: String,
    /// `needs_review` until a haveli reviewer signs it off; `verified` afterwards.
    pub status: String,
    /// Cities for which parana windows and fasting dates are validated. Empty while nothing is verified.
    pub validated_cities: Vec<String>,
    /// The observances.
    pub entries: Vec<ProfileEntry>,
}

/// Where a Tippani (haveli calendar) was read from, so the same source can be re-checked later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TippaniSource {
    /// Stable id, for example `tippani-nathdwara-vs2083`.
    pub id: String,
    /// Publisher, English.
    pub publisher_en: String,
    /// Publisher, Gujarati.
    pub publisher_gu: String,
    /// Vikram Samvat the booklet covers.
    pub vikram_samvat: i32,
    /// First and last date covered (`YYYY-MM-DD`).
    pub covers_from: String,
    /// Last date covered.
    pub covers_to: String,
    /// Date the source was last read.
    pub retrieved: String,
    /// Link to the booklet PDF.
    pub pdf_url: String,
    /// SHA-256 of the PDF that was read, to notice a re-issue.
    pub pdf_sha256: String,
    /// Month-wise page, Ekadashi list and festival list on the same site.
    pub month_url: String,
    /// Ekadashi list page.
    pub ekadashi_url: String,
    /// Festival list page.
    pub festival_url: String,
    /// Who translated `gu`/`en` (`claude_draft` until a native reader checks).
    pub translations: String,
    /// `needs_review` until a haveli reviewer confirms.
    pub status: String,
}

/// One note on one day of the Tippani: what the day is and why it matters. `hi` is the booklet's own wording
/// (shortened); `gu` and `en` are translations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayNote {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Month as the booklet names it (Purnimanta, with the Gujarati month in brackets where they differ).
    pub month_hi: String,
    /// `shukla` or `krishna`.
    pub paksha: String,
    /// Tithi number in the paksha (30 for Amavasya).
    pub tithi: u8,
    /// `ekadashi`, `vrat`, `utsav`, `janmotsav`, `patotsav`, `seva`, `niyam`, `punya`, `sankranti` or `parana`.
    pub kind: String,
    /// `annual`, `adhik` (only in an adhik-maas year) or `occasional` (depends on how tithis and yogas fall).
    pub recurrence: String,
    /// Engine festival this note is the haveli's version of, when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rule_id: String,
    /// Hindi, as the booklet gives it (shortened).
    pub hi: String,
    /// Gujarati translation (draft).
    pub gu: String,
    /// English translation (draft).
    pub en: String,
    /// Latest time of the parana, `HH:MM`, only where the booklet states one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parana_before: Option<String>,
    /// A clock time the note states (sankranti, yoga, Bhadra end), `HH:MM`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Ids of copied source pages (`api/v1/content/pushtimarg.json`) that explain this day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub content: Vec<String>,
    /// `month-page` when the fact is only on the website's month table; absent when read from the PDF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// PDF page the note was read from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_page: Option<u32>,
    /// `needs_review` until a haveli reviewer confirms it.
    pub status: String,
}

/// The day notes of one Tippani with their source (written as `api/v1/profiles/{id}-days.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayNotes {
    /// Profile these notes belong to.
    pub profile: String,
    /// Where they were read from.
    pub source: TippaniSource,
    /// Notes in date order.
    pub days: Vec<DayNote>,
}
