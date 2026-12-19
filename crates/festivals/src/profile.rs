//! Tradition profiles loaded from `data/profiles/*.toml` (see `calendar_data::profile`).

use calendar_data::content::ContentPages;
use calendar_data::profile::{DayNote, DayNotes, Profile, ProfileEntry, TippaniSource};
use calendar_data::FestivalInfo;
use serde::Deserialize;

const PUSHTIMARG: &str = include_str!("../../../data/profiles/pushtimarg-nathdwara.toml");
const PUSHTIMARG_CONTENT: &str = include_str!("../../../data/content/pushtimarg-pages.toml");
const PUSHTIMARG_DAYS: &str = include_str!("../../../data/tippani/nathdwara-vs2083.toml");

#[derive(Deserialize)]
struct Meta {
    id: String,
    name_en: String,
    name_gu: String,
    status: String,
    #[serde(default)]
    validated_cities: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    profile: Meta,
    entry: Vec<ProfileEntry>,
}

/// All bundled profiles. Entry names are filled from the festival catalogue when the data file leaves them out.
pub fn load_profiles(catalogue: &[FestivalInfo]) -> Result<Vec<Profile>, toml::de::Error> {
    let f: File = toml::from_str(PUSHTIMARG)?;
    let mut entries = f.entry;
    for e in &mut entries {
        if let Some(info) = catalogue.iter().find(|c| c.id == e.rule_id) {
            if e.name_en.is_empty() {
                e.name_en = info.name_en.clone();
            }
            if e.name_gu.is_empty() {
                e.name_gu = info.name_gu.clone();
            }
        }
    }
    entries.sort_by(|a, b| a.sort_date().cmp(&b.sort_date()));
    Ok(vec![Profile {
        id: f.profile.id,
        name_en: f.profile.name_en,
        name_gu: f.profile.name_gu,
        status: f.profile.status,
        validated_cities: f.profile.validated_cities,
        entries,
    }])
}

#[derive(Deserialize)]
struct DaysFile {
    source: TippaniSource,
    day: Vec<DayNote>,
}

/// The day-by-day Tippani notes of every bundled profile, keyed by profile id and sorted by date.
pub fn load_day_notes() -> Result<Vec<DayNotes>, toml::de::Error> {
    let f: DaysFile = toml::from_str(PUSHTIMARG_DAYS)?;
    let mut days = f.day;
    days.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(vec![DayNotes {
        profile: "pushtimarg-nathdwara".into(),
        source: f.source,
        days,
    }])
}

#[derive(Deserialize)]
struct ContentFile {
    source: calendar_data::content::ContentSource,
    page: Vec<calendar_data::content::ContentPage>,
}

/// Pages copied from pushtimarg.net (with source links), keyed by source id in the returned list.
pub fn load_content() -> Result<Vec<ContentPages>, toml::de::Error> {
    let f: ContentFile = toml::from_str(PUSHTIMARG_CONTENT)?;
    Ok(vec![ContentPages {
        source: f.source,
        pages: f.page,
    }])
}
