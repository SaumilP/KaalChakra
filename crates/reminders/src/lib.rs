//! Reminders and widget snapshots for KaalChakra.
//!
//! Pure functions from [`Preferences`] plus generated day data (`calendar_data::YearData`) to
//! * a bounded, sorted list of local notifications ([`schedule`]), and
//! * a small versioned JSON document for home-screen widgets ([`snapshot`]),
//!
//! shared by the web, desktop, Android and iOS shells. There is no clock and no time-zone database here: the caller
//! passes "now" and the day data already carries each day's UTC offset, so output is deterministic and the crate
//! compiles to WebAssembly. See `docs/reminders.md` for the JSON contract.

pub mod date;
pub mod ics;
pub mod prefs;

use std::collections::BTreeMap;

use calendar_data::{muhurat, DayRecord, FestivalInfo, YearData};
use date::{local_string, utc_string, Civil};
use i18n::Lang;
use serde::{Deserialize, Serialize};

pub use prefs::{Offset, Preferences, QuietHours, VratPrefs};

/// Snapshot document version. Bump on breaking changes; consumers must ignore unknown fields.
pub const SNAPSHOT_VERSION: u32 = 1;

/// Days of data a widget snapshot carries: today plus the next seven.
pub const SNAPSHOT_DAYS: usize = 8;

/// What a reminder is about. Also used as the notification `tag` so apps can replace or cancel a whole group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A festival or other observance.
    Festival,
    /// Ekadashi, Pradosh, Sankashti, Amavasya or Purnima.
    Vrat,
    /// Rahu kaal is about to begin.
    Rahu,
    /// Daily morning summary.
    Summary,
}

impl Kind {
    /// The tag string, equal to the serialised name.
    pub fn tag(self) -> &'static str {
        match self {
            Kind::Festival => "festival",
            Kind::Vrat => "vrat",
            Kind::Rahu => "rahu",
            Kind::Summary => "summary",
        }
    }
}

/// One local notification to schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    /// Stable id (`kind:subject:local time`; reminders that collapse onto the same minute become one), safe to use as the platform notification identifier.
    pub id: String,
    /// Group tag, see [`Kind::tag`].
    pub tag: String,
    /// Local wall-clock time `YYYY-MM-DDTHH:MM` in the city's zone (what iOS calendar triggers and Android need).
    pub when_local: String,
    /// The same instant in UTC, `YYYY-MM-DDTHH:MMZ`.
    pub when_utc: String,
    /// Minutes since 1970-01-01T00:00Z, for platforms that want an absolute timestamp.
    pub epoch_minutes: i64,
    /// The city's UTC offset in minutes on that day.
    pub utc_offset: i32,
    /// Notification title.
    pub title: String,
    /// Notification body.
    pub body: String,
}

/// Day records of several years indexed by date, with a fallback offset for dates outside the data.
struct Index<'a> {
    days: BTreeMap<i64, &'a DayRecord>,
}

impl<'a> Index<'a> {
    fn new(years: &'a [YearData]) -> Self {
        let days = years
            .iter()
            .flat_map(|y| &y.days)
            .filter_map(|d| Civil::parse(&d.date).map(|c| (c.to_days(), d)))
            .collect();
        Index { days }
    }

    fn get(&self, c: Civil) -> Option<&'a DayRecord> {
        self.days.get(&c.to_days()).copied()
    }

    /// UTC offset on `c`, or that of the nearest known day.
    fn offset(&self, c: Civil) -> i32 {
        if let Some(r) = self.get(c) {
            return r.utc_offset;
        }
        let d = c.to_days();
        self.days
            .range(d..)
            .next()
            .or_else(|| self.days.range(..d).next_back())
            .map_or(0, |(_, r)| r.utc_offset)
    }
}

/// How a festival id is treated by the preferences.
fn classify(prefs: &Preferences, id: &str, info: &FestivalInfo) -> Option<Kind> {
    let v = &prefs.vrats;
    let vrat = if id.starts_with("ekadashi_") {
        Some(v.ekadashi)
    } else {
        match id {
            "pradosh_vrat" => Some(v.pradosh),
            "sankashti_chaturthi" => Some(v.sankashti),
            "amavasya" => Some(v.amavasya),
            "purnima" => Some(v.purnima),
            _ => None,
        }
    };
    match vrat {
        Some(true) => Some(Kind::Vrat),
        Some(false) => None,
        None => prefs.wants_tags(&info.tags).then_some(Kind::Festival),
    }
}

fn name(lang: Lang, f: &FestivalInfo) -> &str {
    match lang {
        Lang::Gu => &f.name_gu,
        // Festival names exist in Gujarati and English only; other languages show the English name.
        _ => &f.name_en,
    }
}

fn lead_text(lang: Lang, days_before: u8) -> String {
    match (days_before, lang) {
        (0, _) => i18n::ui(lang, "today").to_string(),
        (1, _) => i18n::ui(lang, "tomorrow").to_string(),
        (n, Lang::En) => format!("In {n} days"),
        (n, _) => format!(
            "{} {}",
            i18n::number(lang, n.into()),
            i18n::ui(lang, "days_later")
        ),
    }
}

/// Rahu kaal for a day as local minutes since midnight `(start, end)`.
pub fn rahu_minutes(d: &DayRecord) -> (i32, i32) {
    let w = muhurat::rahu_kaal(
        d.weekday,
        f64::from(d.sunrise) / 1440.0,
        f64::from(d.sunset) / 1440.0,
    );
    (
        (w.start * 1440.0).round() as i32,
        (w.end * 1440.0).round() as i32,
    )
}

/// Move `minute` (local minutes since midnight of its date) out of the quiet window. `None` when it is
/// inside the window and `drop` is set.
fn apply_quiet(q: Option<QuietHours>, minute: i32, drop: bool) -> Option<i32> {
    let Some(q) = q else { return Some(minute) };
    let base = minute.div_euclid(1440) * 1440;
    let rem = minute.rem_euclid(1440);
    if !q.contains(rem) {
        return Some(minute);
    }
    if drop {
        return None;
    }
    let wraps = q.start > q.end;
    Some(if wraps && rem >= q.start {
        base + 1440 + q.end
    } else {
        base + q.end
    })
}

/// Build the reminder schedule.
///
/// * `from` is the first local date to consider and `now_utc_minutes` the current instant (minutes since the
///   Unix epoch); reminders at or before `now` are dropped.
/// * The result is sorted by time, de-duplicated by id and capped at `prefs.max_pending`, keeping the earliest.
///   Re-run after the app starts, after preferences change and when the cap has been used up.
pub fn schedule(
    prefs: &Preferences,
    years: &[YearData],
    info: &[FestivalInfo],
    from: Civil,
    now_utc_minutes: i64,
) -> Vec<Reminder> {
    let lang = prefs.language();
    let index = Index::new(years);
    let catalogue: BTreeMap<&str, &FestivalInfo> =
        info.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut out: BTreeMap<String, Reminder> = BTreeMap::new();

    let mut push = |kind: Kind,
                    subject: &str,
                    date: Civil,
                    minute: i32,
                    drop_in_quiet: bool,
                    title: String,
                    body: String| {
        let Some(minute) = apply_quiet(prefs.quiet_hours, minute, drop_in_quiet) else {
            return;
        };
        let date = date.plus_days(i64::from(minute.div_euclid(1440)));
        let minute = minute.rem_euclid(1440);
        let offset = index.offset(date);
        let epoch = date.to_days() * 1440 + i64::from(minute) - i64::from(offset);
        if epoch <= now_utc_minutes {
            return;
        }
        let when_local = local_string(date, minute);
        let id = format!("{}:{subject}:{when_local}", kind.tag());
        out.insert(
            id.clone(),
            Reminder {
                id,
                tag: kind.tag().into(),
                when_local,
                when_utc: utc_string(epoch),
                epoch_minutes: epoch,
                utc_offset: offset,
                title,
                body,
            },
        );
    };

    for i in 0..=i64::from(prefs.look_ahead_days) {
        let day = from.plus_days(i);
        let Some(d) = index.get(day) else { continue };
        let day_label = format!(
            "{}, {} {}",
            i18n::weekday(lang, d.weekday),
            i18n::number(lang, day.d.into()),
            i18n::gregorian_month(lang, day.m)
        );

        for id in &d.festivals {
            let Some(f) = catalogue.get(id.as_str()) else {
                continue;
            };
            let Some(kind) = classify(prefs, id, f) else {
                continue;
            };
            for o in &prefs.offsets {
                let when = day.plus_days(-i64::from(o.days_before));
                push(
                    kind,
                    id,
                    when,
                    o.at_minute,
                    false,
                    name(lang, f).to_string(),
                    format!("{} · {day_label}", lead_text(lang, o.days_before)),
                );
            }
        }

        if let Some(lead) = prefs.rahu_alert_lead_minutes {
            let (start, end) = rahu_minutes(d);
            push(
                Kind::Rahu,
                "rahu",
                day,
                start - lead,
                true,
                i18n::ui(lang, "rahu_alert").to_string(),
                format!("{} – {}", i18n::clock(lang, start), i18n::clock(lang, end)),
            );
        }

        if let Some(at) = prefs.daily_summary_at {
            let names: Vec<&str> = d
                .festivals
                .iter()
                .filter_map(|id| catalogue.get(id.as_str()).map(|f| name(lang, f)))
                .collect();
            let mut body = format!(
                "{} · {}: {}",
                i18n::nakshatra(lang, d.nakshatra.index),
                i18n::ui(lang, "sunrise"),
                i18n::clock(lang, d.sunrise)
            );
            if !names.is_empty() {
                body = format!("{} · {body}", names.join(", "));
            }
            push(
                Kind::Summary,
                "day",
                day,
                at,
                false,
                tithi_line(lang, d),
                body,
            );
        }
    }

    let mut list: Vec<Reminder> = out.into_values().collect();
    list.sort_by(|a, b| (a.epoch_minutes, &a.id).cmp(&(b.epoch_minutes, &b.id)));
    list.truncate(prefs.max_pending);
    list
}

/// "Purnima Sud, Kartak" style line.
fn tithi_line(lang: Lang, d: &DayRecord) -> String {
    format!(
        "{} {} · {}",
        i18n::tithi(lang, d.tithi.index),
        i18n::paksha(lang, d.paksha == 0),
        i18n::month(lang, d.month, d.adhik)
    )
}

/// A festival as shown in a widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotFestival {
    /// Catalogue id.
    pub id: String,
    /// Name in the snapshot language.
    pub name: String,
    /// Tradition and kind tags.
    pub tags: Vec<String>,
}

/// One day in a snapshot. Times are minutes since local midnight, with ready-formatted text beside them so widgets
/// need no formatting code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// 0 = Sunday.
    pub weekday: u8,
    /// Weekday name.
    pub weekday_name: String,
    /// Tithi at sunrise, 1..=30.
    pub tithi_index: u8,
    /// "Purnima Sud" style text.
    pub tithi: String,
    /// Lunar month name (Amanta), with Adhik prefix when relevant.
    pub month: String,
    /// Nakshatra name.
    pub nakshatra: String,
    /// Sunrise minutes.
    pub sunrise: i32,
    /// Sunrise text.
    pub sunrise_text: String,
    /// Sunset minutes.
    pub sunset: i32,
    /// Sunset text.
    pub sunset_text: String,
    /// Rahu kaal start minutes.
    pub rahu_start: i32,
    /// Rahu kaal end minutes.
    pub rahu_end: i32,
    /// Rahu kaal "start – end" text.
    pub rahu_text: String,
    /// Festivals and vrats that pass the preferences.
    pub festivals: Vec<SnapshotFestival>,
}

/// Compact document a home-screen widget renders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// [`SNAPSHOT_VERSION`].
    pub version: u32,
    /// City id.
    pub city: String,
    /// Language code of all text.
    pub lang: String,
    /// The local date the first entry of `days` is for.
    pub for_date: String,
    /// Vikram Samvat of the first day, in the snapshot language's digits.
    pub vikram_samvat: String,
    /// UTC offset in minutes on the first day.
    pub utc_offset: i32,
    /// When the widget should next ask for a fresh snapshot (the next local midnight), `YYYY-MM-DDTHH:MMZ`.
    pub refresh_after_utc: String,
    /// Today first, then the following days (up to [`SNAPSHOT_DAYS`], fewer if the data ends).
    pub days: Vec<SnapshotDay>,
}

/// Build the widget snapshot starting at local date `today`. `None` when the data has no record for `today`.
pub fn snapshot(
    prefs: &Preferences,
    years: &[YearData],
    info: &[FestivalInfo],
    today: Civil,
) -> Option<Snapshot> {
    let lang = prefs.language();
    let index = Index::new(years);
    let first = index.get(today)?;
    let catalogue: BTreeMap<&str, &FestivalInfo> =
        info.iter().map(|f| (f.id.as_str(), f)).collect();

    let days: Vec<SnapshotDay> = (0..SNAPSHOT_DAYS as i64)
        .map_while(|i| index.get(today.plus_days(i)))
        .map(|d| {
            let (rs, re) = rahu_minutes(d);
            SnapshotDay {
                date: d.date.clone(),
                weekday: d.weekday,
                weekday_name: i18n::weekday(lang, d.weekday).into(),
                tithi_index: d.tithi.index,
                tithi: format!(
                    "{} {}",
                    i18n::tithi(lang, d.tithi.index),
                    i18n::paksha(lang, d.paksha == 0)
                ),
                month: i18n::month(lang, d.month, d.adhik),
                nakshatra: i18n::nakshatra(lang, d.nakshatra.index).into(),
                sunrise: d.sunrise,
                sunrise_text: i18n::clock(lang, d.sunrise),
                sunset: d.sunset,
                sunset_text: i18n::clock(lang, d.sunset),
                rahu_start: rs,
                rahu_end: re,
                rahu_text: format!("{} – {}", i18n::clock(lang, rs), i18n::clock(lang, re)),
                festivals: d
                    .festivals
                    .iter()
                    .filter_map(|id| {
                        let f = catalogue.get(id.as_str())?;
                        classify(prefs, id, f)?;
                        Some(SnapshotFestival {
                            id: id.clone(),
                            name: name(lang, f).into(),
                            tags: f.tags.clone(),
                        })
                    })
                    .collect(),
            }
        })
        .collect();

    let midnight = (today.plus_days(1).to_days()) * 1440 - i64::from(first.utc_offset);
    Some(Snapshot {
        version: SNAPSHOT_VERSION,
        city: prefs.city.clone(),
        lang: lang.code().into(),
        for_date: first.date.clone(),
        vikram_samvat: i18n::number(lang, first.vikram_samvat.into()),
        utc_offset: first.utc_offset,
        refresh_after_utc: utc_string(midnight),
        days,
    })
}

/// Serialise a snapshot to compact JSON.
pub fn snapshot_json(s: &Snapshot) -> String {
    serde_json::to_string(s).expect("snapshot serialises")
}
