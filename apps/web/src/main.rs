//! KalaChakra web app: a Gujarati-first Panchang calendar. Client-side rendered with Leptos; all
//! data comes from the static JSON API (`/api/v1/...`) written by the `gen` crate.

use calendar_data::muhurat::{self, Window};
use calendar_data::{City, DayRecord, FestivalInfo, YearData, CITIES, FIRST_YEAR, LAST_YEAR};
use gloo_net::http::Request;
use i18n::{ui, Lang};
use leptos::prelude::*;
use serde::de::DeserializeOwned;
use std::collections::HashMap;

/// Which festival groups are switched on.
#[derive(Clone, Copy, PartialEq)]
struct Filters {
    hindu: bool,
    gujarati: bool,
    jain: bool,
    vrat: bool,
    holiday: bool,
}

impl Default for Filters {
    fn default() -> Self {
        Filters {
            hindu: true,
            gujarati: true,
            jain: true,
            vrat: true,
            holiday: true,
        }
    }
}

impl Filters {
    /// Traditions are OR-ed; the vrat switch hides vrat-tagged items; items with no tradition tag
    /// follow the holiday switch.
    fn shows(&self, f: &FestivalInfo) -> bool {
        let has = |t: &str| f.tags.iter().any(|x| x == t);
        if has("vrat") && !self.vrat {
            return false;
        }
        if has("hindu") || has("gujarati") || has("jain") {
            (has("hindu") && self.hindu)
                || (has("gujarati") && self.gujarati)
                || (has("jain") && self.jain)
        } else if has("holiday") {
            self.holiday
        } else {
            true
        }
    }
}

async fn fetch<T: DeserializeOwned>(url: String) -> Result<T, String> {
    let resp = Request::get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("{} {}", resp.status(), url));
    }
    resp.json::<T>().await.map_err(|e| e.to_string())
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn load_pref(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

fn save_pref(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

/// Today's date in the given IANA time zone as `(year, month, day)`.
fn today_in(tz: &str) -> (i32, u32, u32) {
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"timeZone".into(), &tz.into());
    // The `en-CA` locale formats dates as `YYYY-MM-DD`.
    let text: String = js_sys::Date::new_0()
        .to_locale_date_string("en-CA", &opts.into())
        .into();
    let mut it = text.split('-').map(|p| p.parse::<i64>().unwrap_or(1));
    (
        it.next().unwrap_or(2026) as i32,
        it.next().unwrap_or(1) as u32,
        it.next().unwrap_or(1) as u32,
    )
}

fn tz_of(city_id: &str) -> &'static str {
    calendar_data::city(city_id)
        .map(|c| c.tz)
        .unwrap_or("Asia/Kolkata")
}

fn group_label(group: &str, lang: Lang) -> &'static str {
    let (gu, en) = match group {
        "gujarat" => ("ગુજરાત", "Gujarat"),
        "maharashtra" => ("મહારાષ્ટ્ર", "Maharashtra"),
        "india" => ("ભારતના અન્ય શહેરો", "Rest of India"),
        "uk" => ("યુનાઇટેડ કિંગડમ", "United Kingdom"),
        "europe" => ("યુરોપ", "Europe"),
        "usa" => ("અમેરિકા", "United States"),
        "canada" => ("કેનેડા", "Canada"),
        "africa" => ("આફ્રિકા", "Africa"),
        "gulf" => ("ખાડી દેશો", "Gulf"),
        _ => ("એશિયા-પેસિફિક", "Asia-Pacific"),
    };
    if lang == Lang::Gu {
        gu
    } else {
        en
    }
}

fn iso(y: i32, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

fn city_name(c: &City, lang: Lang) -> &'static str {
    if lang == Lang::Gu {
        c.name_gu
    } else {
        c.name_en
    }
}

fn fest_name(f: &FestivalInfo, lang: Lang) -> String {
    if lang == Lang::Gu {
        f.name_gu.clone()
    } else {
        f.name_en.clone()
    }
}

fn chip_class(f: &FestivalInfo) -> &'static str {
    let has = |t: &str| f.tags.iter().any(|x| x == t);
    if has("jain") && !has("hindu") {
        "chip jain"
    } else if has("vrat") {
        "chip vrat"
    } else if has("holiday") && !has("hindu") && !has("gujarati") {
        "chip holiday"
    } else {
        "chip"
    }
}

fn day_of(date: &str) -> u32 {
    date[8..10].parse().unwrap_or(1)
}

fn month_of(date: &str) -> u32 {
    date[5..7].parse().unwrap_or(1)
}

#[component]
fn App() -> impl IntoView {
    let lang = RwSignal::new(Lang::from_code(&load_pref("kc_lang").unwrap_or_default()));
    let city_id = RwSignal::new(
        load_pref("kc_city")
            .filter(|c| CITIES.iter().any(|x| x.id == c))
            .unwrap_or_else(|| "ahmedabad".to_string()),
    );
    let today = Memo::new(move |_| today_in(tz_of(&city_id.get())));
    let (ty0, tm0, _) = today.get_untracked();
    let today_iso = Memo::new(move |_| {
        let (y, m, d) = today.get();
        iso(y, m, d)
    });
    let year = RwSignal::new(ty0.clamp(FIRST_YEAR, LAST_YEAR));
    let month = RwSignal::new(tm0);
    let selected = RwSignal::new(None::<String>);
    let tab = RwSignal::new(0u8);
    let filters = RwSignal::new(Filters::default());

    Effect::new(move |_| save_pref("kc_lang", lang.get().code()));
    Effect::new(move |_| save_pref("kc_city", &city_id.get()));
    Effect::new(move |_| {
        if let Some(d) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            let _ = d.set_attribute("lang", lang.get().code());
        }
    });

    let catalogue =
        LocalResource::new(|| fetch::<Vec<FestivalInfo>>("/api/v1/festivals.json".to_string()));
    let data = LocalResource::new(move || {
        let (c, y) = (city_id.get(), year.get());
        async move { fetch::<YearData>(format!("/api/v1/{c}/{y}.json")).await }
    });

    let today_data = LocalResource::new(move || {
        let c = city_id.get();
        let ty = today.get().0;
        async move { fetch::<YearData>(format!("/api/v1/{c}/{ty}.json")).await }
    });

    let shift_month = move |delta: i32| {
        let idx = year.get_untracked() * 12 + month.get_untracked() as i32 - 1 + delta;
        let (y, m) = (idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1);
        if (FIRST_YEAR..=LAST_YEAR).contains(&y) {
            year.set(y);
            month.set(m);
            selected.set(None);
        }
    };
    let go_today = move |_| {
        let (y, m, _) = today.get_untracked();
        year.set(y.clamp(FIRST_YEAR, LAST_YEAR));
        month.set(m);
        selected.set(Some(today_iso.get_untracked()));
    };

    let t = move |key: &'static str| ui(lang.get(), key);

    let toggle =
        move |label: &'static str, get: fn(&Filters) -> bool, set: fn(&mut Filters, bool)| {
            view! {
                <button
                    class="toggle"
                    class:on=move || get(&filters.get())
                    aria-pressed=move || get(&filters.get()).to_string()
                    on:click=move |_| filters.update(|f| set(f, !get(f)))
                >
                    {move || ui(lang.get(), label)}
                </button>
            }
        };

    view! {
        <header class="top">
            <div class="brand">
                <img src="/icons/icon.svg" alt="" width="40" height="40"/>
                <div>
                    <h1>{move || t("app_name")}</h1>
                    <p>{move || t("tagline")}</p>
                </div>
            </div>
            <div class="controls">
                <label class="sr">{move || t("city")}</label>
                <select
                    aria-label="city"
                    prop:value=move || city_id.get()
                    on:change=move |e| {
                        city_id.set(event_target_value(&e));
                        selected.set(None);
                    }
                >
                    {{
                        let mut groups: Vec<&'static str> = Vec::new();
                        for c in CITIES.iter() {
                            if !groups.contains(&c.group) {
                                groups.push(c.group);
                            }
                        }
                        groups
                            .into_iter()
                            .map(|g| {
                                view! {
                                    <optgroup label=move || group_label(g, lang.get())>
                                        {CITIES
                                            .iter()
                                            .filter(|c| c.group == g)
                                            .map(|c| {
                                                view! { <option value=c.id>{move || city_name(c, lang.get())}</option> }
                                            })
                                            .collect_view()}
                                    </optgroup>
                                }
                            })
                            .collect_view()
                    }}
                </select>
                <button
                    class="lang"
                    aria-label="language"
                    on:click=move |_| lang.update(|l| *l = if *l == Lang::Gu { Lang::En } else { Lang::Gu })
                >
                    {move || if lang.get() == Lang::Gu { "EN" } else { "ગુ" }}
                </button>
            </div>
        </header>

        {
            move || {
                let today_iso = today_iso.get();
                let yd = today_data.get()?.ok()?;
                let day = yd.days.into_iter().find(|d| d.date == today_iso)?;
                let cat: HashMap<String, FestivalInfo> = match catalogue.get() {
                    Some(Ok(v)) => v.into_iter().map(|f| (f.id.clone(), f)).collect(),
                    _ => HashMap::new(),
                };
                Some(hero(day, cat, lang, filters, selected))
            }
        }

        <nav class="bar">
            <div class="tabs" role="tablist">
                <button role="tab" class:on=move || tab.get() == 0 on:click=move |_| tab.set(0)>
                    {move || t("month_view")}
                </button>
                <button role="tab" class:on=move || tab.get() == 1 on:click=move |_| tab.set(1)>
                    {move || t("festival_view")}
                </button>
            </div>
            <div class="nav">
                <button aria-label="previous" on:click=move |_| shift_month(-1)>"‹"</button>
                <h2>
                    {move || {
                        let l = lang.get();
                        format!(
                            "{} {}",
                            i18n::gregorian_month(l, month.get()),
                            i18n::number(l, year.get() as i64)
                        )
                    }}
                </h2>
                <button aria-label="next" on:click=move |_| shift_month(1)>"›"</button>
                <button class="today" on:click=go_today>{move || t("today")}</button>
            </div>
        </nav>

        <section class="filters" aria-label="filters">
            {toggle("hindu", |f| f.hindu, |f, v| f.hindu = v)}
            {toggle("gujarati", |f| f.gujarati, |f, v| f.gujarati = v)}
            {toggle("jain", |f| f.jain, |f, v| f.jain = v)}
            {toggle("vrat", |f| f.vrat, |f, v| f.vrat = v)}
            {toggle("holiday", |f| f.holiday, |f, v| f.holiday = v)}
        </section>

        <main>
            {move || {
                let cat: HashMap<String, FestivalInfo> = match catalogue.get() {
                    Some(Ok(v)) => v.into_iter().map(|f| (f.id.clone(), f)).collect(),
                    _ => HashMap::new(),
                };
                match data.get() {
                    None => view! { <p class="note">{t("loading")}</p> }.into_any(),
                    Some(Err(_)) => view! { <p class="note err">{t("error")}</p> }.into_any(),
                    Some(Ok(yd)) => {
                        let days: Vec<DayRecord> = yd
                            .days
                            .into_iter()
                            .filter(|d| month_of(&d.date) == month.get())
                            .collect();
                        if tab.get() == 0 {
                            month_grid(days, cat, lang, filters, selected, today_iso.get()).into_any()
                        } else {
                            festival_list(days, cat, lang, filters, selected, tab).into_any()
                        }
                    }
                }
            }}
        </main>

        {move || {
            let sel = selected.get()?;
            let cat: HashMap<String, FestivalInfo> = match catalogue.get() {
                Some(Ok(v)) => v.into_iter().map(|f| (f.id.clone(), f)).collect(),
                _ => HashMap::new(),
            };
            let yd = data.get()?.ok()?;
            let day = yd.days.into_iter().find(|d| d.date == sel)?;
            Some(day_sheet(day, cat, lang, filters, selected))
        }}

        <footer>
            <p>{ui(Lang::En, "verify")}</p>
            <p>
                <a href=move || format!("/ics/{}/all.ics", city_id.get())>{ui(Lang::En, "subscribe")}</a>
                " · "
                <a href="https://github.com/SaumilP/KaalChakra" rel="noopener">{ui(Lang::En, "source")}</a>
            </p>
            <nav class="foot-links" aria-label="Footer">
                <a href="/about">"About"</a>
                <a href="/help">"Help"</a>
                <a href="/privacy">"Privacy"</a>
                <a href="/cookies">"Cookies"</a>
                <a href="/terms">"Terms"</a>
                <a href="/accessibility">"Accessibility"</a>
                <a href="/licences">"Licences"</a>
                <a href="/contact">"Contact"</a>
            </nav>
        </footer>
    }
}

fn hero(
    d: DayRecord,
    cat: HashMap<String, FestivalInfo>,
    lang: RwSignal<Lang>,
    filters: RwSignal<Filters>,
    selected: RwSignal<Option<String>>,
) -> impl IntoView {
    let l = lang.get();
    let f = filters.get();
    let date = d.date.clone();
    let chips: Vec<_> = d
        .festivals
        .iter()
        .filter_map(|id| cat.get(id))
        .filter(|x| f.shows(x))
        .map(|x| view! { <span class=chip_class(x)>{fest_name(x, l)}</span> })
        .collect();
    let line = format!(
        "{} {} {} · {} {}",
        i18n::month(l, d.month, d.adhik),
        i18n::paksha(l, d.paksha == 0),
        i18n::number(l, d.tithi_in_paksha as i64),
        i18n::nakshatra(l, d.nakshatra.index),
        ui(l, "nakshatra")
    );
    view! {
        <button class="hero" on:click=move |_| selected.set(Some(date.clone()))>
            <span class="hero-num">{i18n::number(l, day_of(&d.date) as i64)}</span>
            <span class="hero-body">
                <span class="hero-top">
                    {i18n::weekday(l, d.weekday)} " · " {i18n::gregorian_month(l, month_of(&d.date))}
                </span>
                <span class="hero-tithi">
                    {i18n::tithi(l, d.tithi.index)} " " {i18n::paksha(l, d.paksha == 0)}
                </span>
                <span class="hero-line">{line}</span>
                <span class="hero-sun">
                    "☀ " {i18n::clock(l, d.sunrise)} "  ·  🌇 " {i18n::clock(l, d.sunset)}
                </span>
                <span class="chips row-chips">{chips}</span>
            </span>
        </button>
    }
}

fn month_grid(
    days: Vec<DayRecord>,
    cat: HashMap<String, FestivalInfo>,
    lang: RwSignal<Lang>,
    filters: RwSignal<Filters>,
    selected: RwSignal<Option<String>>,
    today: String,
) -> impl IntoView {
    let lead = days.first().map(|d| d.weekday as usize).unwrap_or(0);
    let l = lang.get();
    let head = (0..7u8)
        .map(|w| view! { <div class="dow" class:sun=move || w == 0>{i18n::weekday_short(l, w)}</div> })
        .collect_view();
    let blanks = (0..lead)
        .map(|_| view! { <div class="cell blank"></div> })
        .collect_view();
    let f = filters.get();
    let cells = days
        .into_iter()
        .map(|d| {
            let chips: Vec<_> = d
                .festivals
                .iter()
                .filter_map(|id| cat.get(id))
                .filter(|x| f.shows(x))
                .map(|x| view! { <span class=chip_class(x)>{fest_name(x, l)}</span> })
                .collect();
            let has_fest = !chips.is_empty();
            let moon = match d.tithi_in_paksha {
                15 if d.paksha == 0 => "○",
                15 => "●",
                _ => "",
            };
            let date = d.date.clone();
            let is_today = date == today;
            let is_sel = date.clone();
            let click = date.clone();
            let label = format!(
                "{} {}",
                i18n::tithi(l, d.tithi.index),
                i18n::paksha(l, d.paksha == 0)
            );
            let month_name = i18n::month(l, d.month, d.adhik);
            let first_of_month = day_of(&date) == 1;
            view! {
                <button
                    class="cell"
                    class:has-fest=has_fest
                    class:sun=d.weekday == 0
                    class:today=is_today
                    class:sel=move || selected.get().as_deref() == Some(is_sel.as_str())
                    on:click=move |_| selected.set(Some(click.clone()))
                >
                    <span class="num">{i18n::number(l, day_of(&date) as i64)}</span>
                    <span class="moon">{moon}</span>
                    <span class="tithi">{label}</span>
                    {first_of_month.then(|| view! { <span class="lunar">{month_name}</span> })}
                    <span class="chips">{chips}</span>
                </button>
            }
        })
        .collect_view();
    view! { <div class="grid">{head}{blanks}{cells}</div> }
}

fn festival_list(
    days: Vec<DayRecord>,
    cat: HashMap<String, FestivalInfo>,
    lang: RwSignal<Lang>,
    filters: RwSignal<Filters>,
    selected: RwSignal<Option<String>>,
    tab: RwSignal<u8>,
) -> impl IntoView {
    let l = lang.get();
    let f = filters.get();
    let rows: Vec<_> = days
        .iter()
        .flat_map(|d| {
            d.festivals
                .iter()
                .filter_map(|id| cat.get(id))
                .filter(|x| f.shows(x))
                .map(move |x| (d, x))
        })
        .map(|(d, x)| {
            let date = d.date.clone();
            let n = day_of(&date) as i64;
            let wk = i18n::weekday_short(l, d.weekday);
            view! {
                <li>
                    <button
                        class="row"
                        on:click=move |_| {
                            selected.set(Some(date.clone()));
                            tab.set(0);
                        }
                    >
                        <span class="rd">{i18n::number(l, n)}</span>
                        <span class="rw">{wk}</span>
                        <span class=chip_class(x)>{fest_name(x, l)}</span>
                    </button>
                </li>
            }
        })
        .collect();
    if rows.is_empty() {
        view! { <p class="note">{ui(l, "none")}</p> }.into_any()
    } else {
        view! { <ul class="list">{rows}</ul> }.into_any()
    }
}

fn win_row(label: &'static str, w: Window, lang: Lang, bad: Option<bool>) -> impl IntoView {
    let cls = match bad {
        Some(true) => "win bad",
        Some(false) => "win good",
        None => "win",
    };
    view! {
        <li class=cls>
            <span>{ui(lang, label)}</span>
            <span>
                {format!("{} – {}", i18n::clock(lang, (w.start * 1440.0).round() as i32), i18n::clock(lang, (w.end * 1440.0).round() as i32))}
            </span>
        </li>
    }
}

fn limb_row(key: &'static str, name: &'static str, ends: i32, lang: Lang) -> impl IntoView {
    view! {
        <li class="limb">
            <span class="k">{ui(lang, key)}</span>
            <span class="v">{name}</span>
            <span class="e">{format!("{} {}", ui(lang, "until"), i18n::clock(lang, ends))}</span>
        </li>
    }
}

fn day_sheet(
    d: DayRecord,
    cat: HashMap<String, FestivalInfo>,
    lang: RwSignal<Lang>,
    filters: RwSignal<Filters>,
    selected: RwSignal<Option<String>>,
) -> impl IntoView {
    let l = lang.get();
    let f = filters.get();
    // The muhurat helpers take times in days (their windows are fractions of a day), so minutes
    // since local midnight are scaled by 1/1440 and the results scaled back for display.
    let (rise, set, next_rise) = (
        d.sunrise as f64 / 1440.0,
        d.sunset as f64 / 1440.0,
        d.next_sunrise as f64 / 1440.0,
    );
    let day_slots = muhurat::day_choghadiya(d.weekday, rise, set);
    let night_slots = muhurat::night_choghadiya(d.weekday, set, next_rise);
    let slot = move |(k, w): (muhurat::Choghadiya, Window)| {
        let name = i18n::choghadiya(l, k as u8);
        let cls = if k.is_auspicious() { "win good" } else { "win" };
        view! {
            <li class=cls>
                <span>{name}</span>
                <span>
                    {format!("{} – {}", i18n::clock(l, (w.start * 1440.0).round() as i32), i18n::clock(l, (w.end * 1440.0).round() as i32))}
                </span>
            </li>
        }
    };
    let fests: Vec<_> = d
        .festivals
        .iter()
        .filter_map(|id| cat.get(id))
        .filter(|x| f.shows(x))
        .map(|x| view! { <li><span class=chip_class(x)>{fest_name(x, l)}</span></li> })
        .collect();
    let y: i64 = d.date[0..4].parse().unwrap_or(0);
    let title = format!(
        "{}, {} {} {}",
        i18n::weekday(l, d.weekday),
        i18n::number(l, day_of(&d.date) as i64),
        i18n::gregorian_month(l, month_of(&d.date)),
        i18n::number(l, y)
    );
    let lunar = format!(
        "{} {} {} · {} {} · {} {}",
        i18n::month(l, d.month, d.adhik),
        i18n::paksha(l, d.paksha == 0),
        i18n::number(l, d.tithi_in_paksha as i64),
        ui(l, "samvat"),
        i18n::number(l, d.vikram_samvat as i64),
        ui(l, "shaka"),
        i18n::number(l, d.shaka as i64)
    );
    let moon = match (d.moonrise, d.moonset) {
        (Some(r), Some(s)) => format!("{} · {}", i18n::clock(l, r), i18n::clock(l, s)),
        (Some(r), None) => i18n::clock(l, r),
        _ => "–".to_string(),
    };
    let aria_title = title.clone();
    view! {
        <div class="scrim" on:click=move |_| selected.set(None)></div>
        <aside class="sheet" role="dialog" aria-label=aria_title>
            <button class="close" aria-label=ui(l, "close") on:click=move |_| selected.set(None)>"×"</button>
            <h3>{title.clone()}</h3>
            <p class="lunar-line">{lunar}</p>

            <h4>{ui(l, "festivals_today")}</h4>
            {if fests.is_empty() {
                view! { <p class="muted">{ui(l, "none")}</p> }.into_any()
            } else {
                view! { <ul class="plain">{fests}</ul> }.into_any()
            }}

            <h4>{ui(l, "panchang")}</h4>
            <ul class="plain">
                {limb_row("tithi", i18n::tithi(l, d.tithi.index), d.tithi.ends, l)}
                {limb_row("nakshatra", i18n::nakshatra(l, d.nakshatra.index), d.nakshatra.ends, l)}
                {limb_row("yoga", i18n::yoga(l, d.yoga.index), d.yoga.ends, l)}
                {limb_row("karana", i18n::karana(l, d.karana.index), d.karana.ends, l)}
            </ul>
            <details class="why">
                <summary>{ui(l, "why")}</summary>
                <p>{i18n::why(l, "tithi")}</p>
                <p>{i18n::why(l, "nakshatra")}</p>
                <p>{i18n::why(l, "yoga")}</p>
                <p>{i18n::why(l, "karana")}</p>
            </details>

            <h4>{ui(l, "sunrise")} " · " {ui(l, "sunset")}</h4>
            <p>{format!("{} · {}", i18n::clock(l, d.sunrise), i18n::clock(l, d.sunset))}</p>
            <h4>{ui(l, "moonrise")} " · " {ui(l, "moonset")}</h4>
            <p>{moon}</p>

            <h4>{ui(l, "kaal")}</h4>
            <ul class="plain">
                {win_row("rahu", muhurat::rahu_kaal(d.weekday, rise, set), l, Some(true))}
                {win_row("yamaganda", muhurat::yamaganda(d.weekday, rise, set), l, Some(true))}
                {win_row("gulika", muhurat::gulika(d.weekday, rise, set), l, Some(true))}
            </ul>
            <h4>{ui(l, "shubh_time")}</h4>
            <ul class="plain">
                {win_row("abhijit", muhurat::abhijit(rise, set), l, Some(false))}
                {win_row("brahma", muhurat::brahma_muhurta(rise), l, Some(false))}
            </ul>
            <h4>{ui(l, "choghadiya_day")}</h4>
            <ul class="plain cho">{day_slots.into_iter().map(slot).collect_view()}</ul>
            <h4>{ui(l, "choghadiya_night")}</h4>
            <ul class="plain cho">{night_slots.into_iter().map(slot).collect_view()}</ul>
        </aside>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
