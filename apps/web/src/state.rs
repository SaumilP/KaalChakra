//! Shared application state, provided through Leptos context.

use crate::util::*;
use calendar_data::{DayRecord, FestivalInfo, YearData, CITIES, FIRST_YEAR, LAST_YEAR};
use i18n::Lang;
use leptos::prelude::*;
use std::collections::HashMap;

/// Which festival groups are switched on.
#[derive(Clone, Copy, PartialEq)]
pub struct Filters {
    pub hindu: bool,
    pub gujarati: bool,
    pub jain: bool,
    pub vaishnav: bool,
    pub vrat: bool,
    pub holiday: bool,
}

impl Default for Filters {
    fn default() -> Self {
        Filters {
            hindu: true,
            gujarati: true,
            jain: true,
            vaishnav: true,
            vrat: true,
            holiday: true,
        }
    }
}

impl Filters {
    /// Traditions are OR-ed; the vrat switch hides vrat-tagged items; items with no tradition tag
    /// follow the holiday switch.
    pub fn shows(&self, f: &FestivalInfo) -> bool {
        let has = |t: &str| f.tags.iter().any(|x| x == t);
        if has("vrat") && !self.vrat {
            return false;
        }
        if has("hindu") || has("gujarati") || has("jain") || has("vaishnav") {
            (has("hindu") && self.hindu)
                || (has("gujarati") && self.gujarati)
                || (has("jain") && self.jain)
                || (has("vaishnav") && self.vaishnav)
        } else if has("holiday") {
            self.holiday
        } else {
            true
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Today,
    Month,
    Week,
    Year,
    Festivals,
    /// One festival's own page (`#/festival/<id>`).
    Festival,
    Day,
    Explore,
    Choghadiya,
    Moon,
    Nakshatra,
    Search,
    Settings,
}

impl View {
    /// Links in the top bar on wide screens.
    pub const DESK_TABS: [View; 7] = [
        View::Today,
        View::Month,
        View::Week,
        View::Year,
        View::Festivals,
        View::Choghadiya,
        View::Explore,
    ];
    /// Tabs in the phone bottom bar: Today, Calendar, Timings, Festivals and the Explore hub.
    pub const PHONE_TABS: [View; 5] = [
        View::Today,
        View::Month,
        View::Choghadiya,
        View::Festivals,
        View::Explore,
    ];

    /// Pages that live under the Explore hub (so its tab shows as current on phones).
    pub fn under_explore(self) -> bool {
        matches!(
            self,
            View::Explore
                | View::Week
                | View::Year
                | View::Moon
                | View::Nakshatra
                | View::Search
                | View::Settings
        )
    }

    pub fn slug(self) -> &'static str {
        match self {
            View::Today => "today",
            View::Month => "month",
            View::Week => "week",
            View::Year => "year",
            View::Festivals => "festivals",
            View::Festival => "festival",
            View::Day => "day",
            View::Explore => "explore",
            View::Choghadiya => "choghadiya",
            View::Moon => "moon",
            View::Nakshatra => "nakshatra",
            View::Search => "search",
            View::Settings => "settings",
        }
    }

    pub fn from_slug(s: &str) -> Option<View> {
        Some(match s {
            "today" => View::Today,
            "month" => View::Month,
            "week" => View::Week,
            "year" => View::Year,
            "festivals" => View::Festivals,
            "festival" => View::Festival,
            "day" => View::Day,
            "explore" => View::Explore,
            "choghadiya" => View::Choghadiya,
            "moon" => View::Moon,
            "nakshatra" => View::Nakshatra,
            "search" => View::Search,
            "settings" => View::Settings,
            _ => return None,
        })
    }

    pub fn label_key(self) -> &'static str {
        match self {
            View::Today => "today",
            View::Month => "month_view",
            View::Week => "week_view",
            View::Year => "year_view",
            View::Festivals | View::Festival => "festival_view",
            View::Day => "day_view",
            View::Explore => "view_explore",
            View::Choghadiya => "view_chogh",
            View::Moon => "view_moon",
            View::Nakshatra => "nakshatra",
            View::Search => "view_search",
            View::Settings => "view_settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            View::Today => "◉",
            View::Month => "▦",
            View::Week => "☰",
            View::Year => "❖",
            View::Festivals | View::Festival => "✦",
            View::Day => "◐",
            View::Explore => "⋯",
            View::Choghadiya => "◔",
            View::Moon => "☾",
            View::Nakshatra => "✧",
            View::Search => "⌕",
            View::Settings => "⚙",
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub lang: RwSignal<Lang>,
    pub city: RwSignal<String>,
    pub view: RwSignal<View>,
    /// Month on screen in the month and year views.
    pub year: RwSignal<i32>,
    pub month: RwSignal<u32>,
    /// The day whose details are open (sheet on phones, side panel on wide screens).
    pub selected: RwSignal<Option<String>>,
    /// The day the keyboard cursor, week view and day view are anchored on.
    pub focus: RwSignal<String>,
    pub want_focus: RwSignal<bool>,
    pub filters: RwSignal<Filters>,
    pub today_iso: Memo<String>,
    pub catalogue: LocalResource<Result<Vec<FestivalInfo>, String>>,
    /// Bumped to refetch after an error.
    pub reload: RwSignal<u32>,
    pub picker_open: RwSignal<bool>,
    /// The share popup (opened from the footer and the day page).
    pub share_open: RwSignal<bool>,
    pub announce: RwSignal<String>,
    pub online: RwSignal<bool>,
    pub wide: RwSignal<bool>,
    pub can_install: RwSignal<bool>,
    /// Festival search text shared between the Festivals view and the Search page.
    pub fest_q: RwSignal<String>,
    /// Id of the festival shown on its own page.
    pub fest: RwSignal<String>,
    /// Nakshatra shown in the nakshatra page (1..=27).
    pub nak: RwSignal<u8>,
    /// Appearance choices kept on this device: `auto`, `light`, `dark` and `auto`, `reduce`.
    pub theme: RwSignal<String>,
    pub motion: RwSignal<String>,
    /// Text size: `auto` (standard), `large` or `xl`; stored as `kc_text` when not standard.
    pub text: RwSignal<String>,
    /// Digits: `auto` (the language's own) or `ascii` (0-9); stored as `kc_digits` when not auto.
    pub digits: RwSignal<String>,
    /// Sunrise and sunset method: `auto` (upper edge of the Sun, the default) or `centre` (centre of the disc, also
    /// moves moonrise and moonset); stored as `kc_sun` when not the default.
    pub sun: RwSignal<String>,
    /// Tradition profile: `auto` (standard, Smarta) or `pushtimarg` (Nathdwara Tippani, needs review); stored as
    /// `kc_profile` when not the default.
    pub profile: RwSignal<String>,
}

/// The language named by a `?lang=` query parameter, when it is one of ours.
fn lang_from_query() -> Option<Lang> {
    let search = web_sys::window()?.location().search().ok()?;
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix("lang="))
        .and_then(Lang::parse)
}

impl AppState {
    pub fn new() -> AppState {
        // A shared link (`/?lang=mr#/day/...`) opens in the sender's language; otherwise the saved choice.
        let lang = RwSignal::new(
            lang_from_query()
                .unwrap_or_else(|| Lang::from_code(&load_pref("kc_lang").unwrap_or_default())),
        );
        let city = RwSignal::new(
            load_pref("kc_city")
                .filter(|c| CITIES.iter().any(|x| x.id == c))
                .unwrap_or_else(|| "ahmedabad".to_string()),
        );
        let today = Memo::new(move |_| today_in(tz_of(&city.get())));
        let today_iso = Memo::new(move |_| {
            let (y, m, d) = today.get();
            iso(y, m, d)
        });
        let (ty, tm, _) = today.get_untracked();
        let digits_sig = RwSignal::new(pref_of("kc_digits", &["ascii"]));
        // Applied before the first render so the first paint already uses the chosen digits.
        i18n::set_ascii_digits(digits_sig.get_untracked() == "ascii");
        let catalogue =
            LocalResource::new(|| fetch::<Vec<FestivalInfo>>("/api/v1/festivals.json".to_string()));
        AppState {
            lang,
            city,
            view: RwSignal::new(View::Today),
            year: RwSignal::new(ty.clamp(FIRST_YEAR, LAST_YEAR)),
            month: RwSignal::new(tm),
            selected: RwSignal::new(None),
            focus: RwSignal::new(today_iso.get_untracked()),
            want_focus: RwSignal::new(false),
            filters: RwSignal::new(Filters::default()),
            today_iso,
            catalogue,
            reload: RwSignal::new(0),
            picker_open: RwSignal::new(false),
            share_open: RwSignal::new(false),
            announce: RwSignal::new(String::new()),
            online: RwSignal::new(true),
            wide: RwSignal::new(false),
            can_install: RwSignal::new(false),
            fest_q: RwSignal::new(String::new()),
            fest: RwSignal::new(String::new()),
            nak: RwSignal::new(1),
            theme: RwSignal::new(pref_of("kc_theme", &["light", "dark"])),
            motion: RwSignal::new(pref_of("kc_motion", &["reduce"])),
            text: RwSignal::new(pref_of("kc_text", &["large", "xl"])),
            digits: digits_sig,
            sun: RwSignal::new(pref_of("kc_sun", &["centre"])),
            profile: RwSignal::new(pref_of("kc_profile", &["pushtimarg"])),
        }
    }

    /// Festival catalogue keyed by id (empty until it has loaded).
    pub fn cat(&self) -> HashMap<String, FestivalInfo> {
        match self.catalogue.get() {
            Some(Ok(v)) => v.into_iter().map(|f| (f.id.clone(), f)).collect(),
            _ => HashMap::new(),
        }
    }

    /// Point the month on screen and the keyboard cursor at `date` (ignored outside the data range).
    pub fn go_to(&self, date: &str) {
        if !in_supported_range(date) {
            return;
        }
        let (y, m, _) = parse_iso(date);
        self.focus.set(date.to_string());
        self.year.set(y);
        self.month.set(m);
    }

    pub fn shift_month(&self, delta: i32) {
        let target = add_months(
            &format!(
                "{:04}-{:02}-01",
                self.year.get_untracked(),
                self.month.get_untracked()
            ),
            delta,
        );
        if in_supported_range(&target) {
            let (y, m, _) = parse_iso(&target);
            self.year.set(y);
            self.month.set(m);
            // keep the cursor inside the visible month
            let (_, _, d) = parse_iso(&self.focus.get_untracked());
            self.focus.set(iso(y, m, d.min(days_in_month(y, m))));
            self.selected.set(None);
        }
    }

    pub fn go_today(&self) {
        let t = self.today_iso.get_untracked();
        self.go_to(&t);
        self.selected.set(Some(t));
    }

    pub fn open_day(&self, date: &str) {
        self.focus.set(date.to_string());
        self.selected.set(Some(date.to_string()));
    }
}

/// A fetch whose answer is only shown while it still matches what is on screen. Every result carries the key it was
/// fetched for (city plus date or year); a late answer for an earlier city or date is hidden, so one city's times
/// can never appear under another city's name. While the newest answer is in flight `get` is `None` (loading).
pub struct Fresh<K: Send + Sync + 'static, T: 'static> {
    res: LocalResource<(K, Result<T, String>)>,
    key: Memo<K>,
    /// The sunrise method (`kc_sun`): applied on read, so changing it needs no refetch.
    sun: RwSignal<String>,
}

/// Data that can show disc-centre rise and set times instead of the upper-edge ones.
pub trait DiscCentre {
    fn disc_centre(self) -> Self;
}
impl DiscCentre for YearData {
    fn disc_centre(self) -> Self {
        self.with_disc_centre()
    }
}
impl DiscCentre for Vec<DayRecord> {
    fn disc_centre(self) -> Self {
        self.into_iter().map(DayRecord::with_disc_centre).collect()
    }
}

impl<K: Send + Sync, T> Clone for Fresh<K, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: Send + Sync, T> Copy for Fresh<K, T> {}

impl<K, T> Fresh<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + DiscCentre + 'static,
{
    fn pick(
        &self,
        got: Option<(K, Result<T, String>)>,
        want: K,
        centre: bool,
    ) -> Option<Result<T, String>> {
        got.filter(|(k, _)| *k == want)
            .map(|(_, r)| r.map(|v| if centre { v.disc_centre() } else { v }))
    }
    pub fn get(&self) -> Option<Result<T, String>> {
        let want = self.key.get();
        let centre = self.sun.get() == "centre";
        self.pick(self.res.get(), want, centre)
    }
    pub fn get_untracked(&self) -> Option<Result<T, String>> {
        let want = self.key.get_untracked();
        let centre = self.sun.get_untracked() == "centre";
        self.pick(self.res.get_untracked(), want, centre)
    }
}

/// Year data for the current city, refetched when `year` or the reload counter changes.
pub fn use_year(
    s: AppState,
    year: impl Fn() -> i32 + Send + Sync + 'static,
) -> Fresh<(String, i32), YearData> {
    let key = Memo::new(move |_| (s.city.get(), year()));
    let res = LocalResource::new(move || {
        let (c, y) = key.get();
        let _ = s.reload.get();
        async move {
            let out = fetch_year(c.clone(), y).await;
            ((c, y), out)
        }
    });
    Fresh {
        res,
        key,
        sun: s.sun,
    }
}

/// A run of `n` days starting at `start`, for the city on screen.
pub fn use_range(
    s: AppState,
    start: impl Fn() -> String + Send + Sync + 'static,
    n: i32,
) -> Fresh<(String, String), Vec<DayRecord>> {
    // The key covers city and start date, so a change of either refetches and hides the old answer at once.
    let key = Memo::new(move |_| (s.city.get(), start()));
    let res = LocalResource::new(move || {
        let (c, st) = key.get();
        let _ = s.reload.get();
        async move {
            let out = fetch_range(c.clone(), st.clone(), n).await;
            ((c, st), out)
        }
    });
    Fresh {
        res,
        key,
        sun: s.sun,
    }
}

/// Hash route: `#/<view>[/<date>]`.
pub fn route_string(s: &AppState) -> String {
    let v = s.view.get();
    match v {
        View::Day => format!("#/day/{}", s.focus.get()),
        View::Festival => format!("#/festival/{}", s.fest.get()),
        View::Month => format!("#/month/{:04}-{:02}", s.year.get(), s.month.get()),
        View::Week => format!("#/week/{}", s.focus.get()),
        View::Moon => format!("#/moon/{}", s.focus.get()),
        View::Choghadiya => format!("#/choghadiya/{}", s.focus.get()),
        View::Year => format!("#/year/{}", s.year.get()),
        View::Nakshatra => format!("#/nakshatra/{}", s.nak.get()),
        _ => format!("#/{}", v.slug()),
    }
}

pub fn apply_route(s: &AppState, hash: &str) {
    let rest = hash.trim_start_matches('#').trim_start_matches('/');
    let mut parts = rest.splitn(2, '/');
    let Some(view) = parts.next().and_then(View::from_slug) else {
        return;
    };
    let arg = parts.next().unwrap_or("");
    if s.view.get_untracked() != view {
        s.view.set(view);
    }
    match view {
        View::Month if arg.len() >= 7 => {
            let (y, m, _) = parse_iso(&format!("{arg}-01"));
            if in_supported_range(&format!("{y:04}-01-01")) && (1..=12).contains(&m) {
                s.year.set(y);
                s.month.set(m);
                if parse_iso(&s.focus.get_untracked()).0 != y
                    || parse_iso(&s.focus.get_untracked()).1 != m
                {
                    s.focus.set(iso(y, m, 1));
                }
            }
        }
        View::Week | View::Day if arg.len() == 10 && in_supported_range(arg) => {
            s.focus.set(arg.to_string());
        }
        View::Festival => {
            // Ids are lowercase letters, digits and underscores; anything else is ignored.
            if !arg.is_empty()
                && arg.len() <= 64
                && arg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            {
                s.fest.set(arg.to_string());
            }
        }
        View::Nakshatra => {
            if let Ok(n) = arg.parse::<u8>() {
                if (1..=27).contains(&n) {
                    s.nak.set(n);
                }
            }
        }
        View::Moon if arg.len() == 10 && in_supported_range(arg) => {
            s.focus.set(arg.to_string());
        }
        View::Choghadiya if arg.len() == 10 && in_supported_range(arg) => {
            s.focus.set(arg.to_string());
        }
        View::Year => {
            if let Ok(y) = arg.parse::<i32>() {
                if (FIRST_YEAR..=LAST_YEAR).contains(&y) {
                    s.year.set(y);
                }
            }
        }
        _ => {}
    }
}

/// A saved appearance choice, accepted only when it is one of `allowed`; otherwise `auto`.
fn pref_of(key: &str, allowed: &[&str]) -> String {
    load_pref(key)
        .filter(|v| allowed.contains(&v.as_str()))
        .unwrap_or_else(|| "auto".to_string())
}
