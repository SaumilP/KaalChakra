//! Pages copied from other sites at the owner's request, each with its source link and a notice.
//!
//! These are third-party works (text and pictures of pushtimarg.net). They are not covered by the project's licence,
//! are always shown with their source and a link to the original, and are removed on request.

use serde::{Deserialize, Serialize};

/// Where a set of copied pages comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentSource {
    /// Stable id, `pushtimarg-net`.
    pub id: String,
    /// Site the pages were copied from.
    pub site: String,
    /// Date copied (`YYYY-MM-DD`).
    pub copied: String,
    /// What is known about the licence: `unknown; ...` when the site publishes no terms.
    pub licence: String,
    /// `needs_review` until the owner has cleared the content.
    pub status: String,
}

/// One copied page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPage {
    /// Slug on the source site, for example `annakut`.
    pub id: String,
    /// `festival` or `personality`.
    pub kind: String,
    /// English title.
    pub title_en: String,
    /// The name the Tippani links it by (Hindi), when it has one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title_hi: String,
    /// The page on the source site: always shown beside the text.
    pub source_url: String,
    /// Festival ids (festivals.json) this page explains.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_ids: Vec<String>,
    /// Path of the copied picture under the site root, when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image: String,
    /// Where the picture was copied from, for attribution.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image_origin: String,
    /// The page's English text as the source gives it (cleaned of page furniture).
    pub text_en: String,
}

/// All copied pages of one source (written as `api/v1/content/pushtimarg.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPages {
    /// The source.
    pub source: ContentSource,
    /// The pages.
    pub pages: Vec<ContentPage>,
}
