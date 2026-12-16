//! User preferences that drive reminders and widget snapshots. Stored by each app in its own settings
//! (JSON); every field has a default so older stored preferences keep loading.

use serde::{Deserialize, Serialize};

/// When to remind relative to a festival or vrat day, in the city's local time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offset {
    /// Whole days before the observance (0 = the day itself).
    pub days_before: u8,
    /// Minutes since local midnight at which to notify.
    pub at_minute: i32,
}

/// A daily window in which notifications must not fire, in local minutes since midnight.
/// `start > end` means the window crosses midnight (for example 22:00 to 07:00).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuietHours {
    /// Start, minutes since midnight.
    pub start: i32,
    /// End, minutes since midnight.
    pub end: i32,
}

impl QuietHours {
    /// True when `minute_of_day` (0..1440) is inside the window.
    pub fn contains(&self, minute_of_day: i32) -> bool {
        if self.start <= self.end {
            (self.start..self.end).contains(&minute_of_day)
        } else {
            minute_of_day >= self.start || minute_of_day < self.end
        }
    }
}

/// Which recurring vrats and tithis to remind about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VratPrefs {
    /// Ekadashi (both pakshas).
    pub ekadashi: bool,
    /// Pradosh vrat.
    pub pradosh: bool,
    /// Sankashti Chaturthi.
    pub sankashti: bool,
    /// Amavasya.
    pub amavasya: bool,
    /// Purnima.
    pub purnima: bool,
}

impl Default for VratPrefs {
    fn default() -> Self {
        VratPrefs {
            ekadashi: true,
            pradosh: false,
            sankashti: false,
            amavasya: true,
            purnima: true,
        }
    }
}

/// Everything the user can configure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// City id from `calendar_data::CITIES`; informational here, the day data is already for this city.
    pub city: String,
    /// Language code, `gu` or `en`.
    pub lang: String,
    /// Traditions whose festivals are wanted (`hindu`, `gujarati`, `jain`); empty means all.
    pub traditions: Vec<String>,
    /// Also include public holidays (festivals tagged `holiday`) whatever the traditions filter says.
    pub holidays: bool,
    /// Which vrats to include.
    pub vrats: VratPrefs,
    /// When to notify for festivals and vrats (every offset gives one reminder per observance).
    pub offsets: Vec<Offset>,
    /// Notify this many minutes before Rahu kaal each day; `None` turns it off.
    pub rahu_alert_lead_minutes: Option<i32>,
    /// Daily Panchang summary at this local minute; `None` turns it off.
    pub daily_summary_at: Option<i32>,
    /// Quiet hours; reminders inside are moved to the end of the window (Rahu alerts are dropped instead).
    pub quiet_hours: Option<QuietHours>,
    /// Days ahead to schedule.
    pub look_ahead_days: u32,
    /// Hard cap on pending reminders (iOS allows 64 pending local notifications; stay below it).
    pub max_pending: usize,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            city: "ahmedabad".into(),
            lang: "gu".into(),
            traditions: Vec::new(),
            holidays: true,
            vrats: VratPrefs::default(),
            offsets: vec![
                Offset {
                    days_before: 1,
                    at_minute: 19 * 60,
                },
                Offset {
                    days_before: 0,
                    at_minute: 7 * 60,
                },
            ],
            rahu_alert_lead_minutes: None,
            daily_summary_at: None,
            quiet_hours: None,
            look_ahead_days: 60,
            max_pending: 60,
        }
    }
}

impl Preferences {
    /// Interface language.
    pub fn language(&self) -> i18n::Lang {
        i18n::Lang::from_code(&self.lang)
    }

    /// True when a festival with `tags` passes the tradition and holiday filters.
    pub fn wants_tags(&self, tags: &[String]) -> bool {
        let has = |t: &str| tags.iter().any(|x| x == t);
        (self.holidays && has("holiday"))
            || self.traditions.is_empty()
            || self.traditions.iter().any(|t| has(t))
    }
}
