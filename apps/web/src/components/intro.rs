//! The Today page's welcome band and card row: headline, call-to-action buttons, an original orbital wheel
//! (12 signs, 27 nakshatras, 8 moon phases, the Sun and the Moon at today's tithi), the Today, Panchang, Moon and
//! Festivals cards and the quick-link strip. All art is original SVG; motion is a one-time CSS reveal.

use super::sky::{elongation, moon_lit_path, phase_at, Phase};
use super::visible;
use crate::state::AppState;
use crate::util::*;
use calendar_data::DayRecord;
use i18n::Lang;
use leptos::prelude::*;
use std::f64::consts::PI;

/// "Label · Other-language label": a bilingual heading in the reader's language plus Gujarati (or English in Gujarati mode).
pub fn bi(l: Lang, key: &'static str) -> String {
    let other = other(l);
    format!("{} · {}", t(l, key), t(other, key))
}

/// The second language shown beside the reader's: English for Gujarati and for every language except English, which gets Gujarati.
pub fn other(l: Lang) -> Lang {
    if l == Lang::En {
        Lang::Gu
    } else {
        Lang::En
    }
}

/// Small line icons, drawn for this app. `currentColor` strokes, decorative.
pub fn icon(kind: &'static str) -> impl IntoView {
    let d = match kind {
        "tithi" => "M12 3a9 9 0 1 0 0 18 7 7 0 0 1 0-18z",
        "nakshatra" => "M12 3l2.6 5.6 6.1.7-4.5 4.2 1.2 6L12 16.5 6.6 19.5l1.2-6L3.3 9.3l6.1-.7z",
        "yoga" => "M9 6a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM15 6a6 6 0 1 0 0 12 6 6 0 0 0 0-12z",
        "karana" => "M6 3h12M6 21h12M7 3c0 6 10 6 10 9s-10 3-10 9M17 3c0 6-10 6-10 9s10 3 10 9",
        "calendar" => "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
        "chogh" => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12 11a1 1 0 1 0 0 2 1 1 0 0 0 0-2z",
        "fest" => "M12 4c2 3 5 4 5 8a5 5 0 0 1-10 0c0-4 3-5 5-8zM8 20h8",
        "moon" => "M17 15A7 7 0 0 1 9 5a8 8 0 1 0 8 10z",
        "sun" => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8",
        "sunrise" => "M3 19h18M7 19a5 5 0 0 1 10 0M12 6v6M9 9l3-3 3 3M4.5 13l1.4 1.4M19.5 13l-1.4 1.4",
        "sunset" => "M3 19h18M7 19a5 5 0 0 1 10 0M12 6v6M9 9l3 3 3-3M4.5 13l1.4 1.4M19.5 13l-1.4 1.4",
        "moonrise" => "M3 20h18M12 19v-5M9.5 16.5L12 14l2.5 2.5M17 9A5 5 0 0 1 11 3a6 6 0 1 0 6 6z",
        "moonset" => "M3 20h18M12 14v5M9.5 16.5L12 19l2.5-2.5M17 9A5 5 0 0 1 11 3a6 6 0 1 0 6 6z",
        "week" => "M4 5h16v15H4zM4 9h16M9 9v11M15 9v11M8 3v4M16 3v4",
        "year" => "M4 5h16v15H4zM4 9h16M8 3v4M16 3v4M8 13h.01M12 13h.01M16 13h.01M8 17h.01M12 17h.01M16 17h.01",
        "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16.5 16.5L21 21",
        "settings" => "M4 7h9M17 7h3M4 17h3M11 17h9M15 4v6M9 14v6",
        "share" => "M12 3v12M8 7l4-4 4 4M5 12v8h14v-8",
        "link" => "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
        "learn" => "M3 5c3-1 6-1 9 1 3-2 6-2 9-1v13c-3-1-6-1-9 1-3-2-6-2-9-1zM12 6v13",
        _ => "M12 4v16M4 12h16",
    };
    view! {
        <svg class="ico-svg" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
            <path d=d/>
        </svg>
    }
}

fn pt(cx: f64, cy: f64, r: f64, deg: f64) -> (f64, f64) {
    // 0 degrees at the top, clockwise.
    let a = (deg - 90.0) * PI / 180.0;
    (cx + r * a.cos(), cy + r * a.sin())
}

/// The orbital wheel. `tithi` places the Moon on its orbit and highlights the matching phase.
pub fn wheel(l: Lang, tithi: Option<u8>, night: bool) -> impl IntoView {
    let (cx, cy) = (200.0, 200.0);
    let e = elongation(tithi.unwrap_or(8));
    let cur = ((e / 45.0).round() as usize) % 8;
    let signs = (0..12)
        .map(|i| {
            let (x1, y1) = pt(cx, cy, 152.0, i as f64 * 30.0);
            let (x2, y2) = pt(cx, cy, 190.0, i as f64 * 30.0);
            let (px, py) = pt(cx, cy, 171.0, i as f64 * 30.0 + 15.0);
            view! {
                <line class="w-div" x1=format!("{x1:.1}") y1=format!("{y1:.1}") x2=format!("{x2:.1}") y2=format!("{y2:.1}")/>
                <path class="w-orn" transform=format!("translate({px:.1} {py:.1}) rotate({})", i * 30 + 15)
                    d="M0 -9 L4 0 L0 9 L-4 0Z M-9 0 L0 -3 L9 0 L0 3Z"/>
            }
        })
        .collect_view();
    let ticks = (0..27)
        .map(|i| {
            let (x1, y1) = pt(cx, cy, 138.0, i as f64 * 360.0 / 27.0);
            let (x2, y2) = pt(cx, cy, 149.0, i as f64 * 360.0 / 27.0);
            view! { <line class="w-tick" x1=format!("{x1:.1}") y1=format!("{y1:.1}") x2=format!("{x2:.1}") y2=format!("{y2:.1}")/> }
        })
        .collect_view();
    let phases = (0..8)
        .map(|i| {
            let (x, y) = pt(cx, cy, 122.0, i as f64 * 45.0);
            let ph = i as f64 * 45.0;
            view! {
                <g transform=format!("translate({x:.1} {y:.1})") class:cur=(i == cur)>
                    <circle class="wm-dark" r="11"/>
                    <path class="wm-lit" d=moon_lit_path(ph, 11.0)/>
                </g>
            }
        })
        .collect_view();
    let rays = (0..16)
        .map(|i| {
            let a = i as f64 * 22.5;
            let long = i % 2 == 0;
            let (x1, y1) = pt(cx, cy, 46.0, a - 6.0);
            let (x2, y2) = pt(cx, cy, if long { 78.0 } else { 64.0 }, a);
            let (x3, y3) = pt(cx, cy, 46.0, a + 6.0);
            view! { <path class="w-ray" d=format!("M{x1:.1} {y1:.1} L{x2:.1} {y2:.1} L{x3:.1} {y3:.1}Z")/> }
        })
        .collect_view();
    let (mx, my) = pt(cx, cy, 98.0, e);
    let stars = night.then(|| {
        (0..16)
            .map(|i| {
                let a = i as f64 * 22.5 + (i % 3) as f64 * 5.0;
                let r = 196.0 + ((i * 7) % 5) as f64 * 4.0;
                let (x, y) = pt(cx, cy, r, a);
                view! { <circle class="w-star" cx=format!("{x:.1}") cy=format!("{y:.1}") r=format!("{:.1}", 1.2 + (i % 3) as f64 * 0.5)/> }
            })
            .collect_view()
    });
    let centre = if night {
        view! {
            <g class="w-sun w-night-moon">
                <circle class="w-halo" cx="200" cy="200" r="64"/>
                <circle class="wm-dark" cx="200" cy="200" r="46"/>
                <g transform="translate(200 200)"><path class="wm-lit" d=moon_lit_path(e, 46.0)/></g>
            </g>
        }
        .into_any()
    } else {
        view! {
            <g class="w-sun"><circle class="w-sunhalo" cx="200" cy="200" r="74"/><g class="w-rays">{rays}</g><circle cx="200" cy="200" r="42" fill="url(#kc-w-sun)"/><circle class="w-sun-ring" cx="200" cy="200" r="30"/></g>
            <g class="w-moon" transform=format!("translate({mx:.1} {my:.1})")>
                <circle class="w-halo" r="26"/>
                <circle class="wm-dark" r="17"/>
                <path class="wm-lit" d=moon_lit_path(e, 17.0)/>
            </g>
        }
        .into_any()
    };
    view! {
        <svg class="wheel" viewBox="0 0 400 400" role="img" aria-label=t(l, "wheel_alt")>
            <defs>
                <radialGradient id="kc-w-glow"><stop offset="0" stop-color="#F4C77A" stop-opacity=".55"/><stop offset="1" stop-color="#F4C77A" stop-opacity="0"/></radialGradient>
                <radialGradient id="kc-w-sun" cx=".4" cy=".35"><stop offset="0" stop-color="#FBE3A0"/><stop offset="1" stop-color="#E39A3E"/></radialGradient>
            </defs>
            <circle class="w-glow" cx="200" cy="200" r="198" fill="url(#kc-w-glow)"/>
            <g class="w-rings">
                <circle class="w-ring" cx="200" cy="200" r="190"/>
                <circle class="w-ring" cx="200" cy="200" r="152"/>
                <circle class="w-ring" cx="200" cy="200" r="138"/>
                <g class="w-spin">{signs}<g class="w-phases">{phases}</g></g>
                <g class="w-spin-r">{ticks}</g>
            </g>
            <circle class="w-orbit" cx="200" cy="200" r="98"/>
            {centre}
            {stars}
        </svg>
    }
}

/// Which festival symbols today's welcome band may show: clay diyas only on the Diwali days, kites only on Uttarayan.
/// An ordinary day shows neither. Ids are listed on purpose; the generic `motif()` icon also marks other observances
/// (for example the Jain Chaudas and Gregorian New Year) that are not Diwali.
fn festival_motifs(day: &Option<DayRecord>) -> (bool, bool) {
    const DIWALI: [&str; 6] = [
        "dhanteras",
        "kali_chaudas",
        "diwali",
        "jain_diwali",
        "bestu_varas",
        "labh_pancham",
    ];
    const UTTARAYAN: [&str; 3] = ["uttarayan", "vasi_uttarayan", "makar_sankranti"];
    let has = |list: &[&str]| {
        day.as_ref()
            .is_some_and(|d| d.festivals.iter().any(|id| list.contains(&id.as_str())))
    };
    (has(&DIWALI), has(&UTTARAYAN))
}

/// Welcome band. Headline in the reader's language, the other language as the subline.
pub fn intro(s: AppState, day: Option<DayRecord>) -> impl IntoView {
    let tithi = day.as_ref().map(|d| d.tithi.index);
    let phase = day.as_ref().map(|d| {
        let tz = calendar_data::city(&s.city.get_untracked())
            .map(|c| c.tz)
            .unwrap_or("Asia/Kolkata");
        phase_at(minutes_now_in(tz), d.sunrise, d.sunset, d.polar.as_deref())
    });
    let night = phase == Some(Phase::Night);
    let (diyas, kites) = festival_motifs(&day);
    let phase_slug = phase.map(Phase::slug).unwrap_or("day");
    let l = s.lang.get();
    let o = other(l);
    let today = s.today_iso.get();
    // Pause the wheel's ambient motion while it is off screen or the tab is hidden.
    let node = NodeRef::<leptos::html::Div>::new();
    let live = RwSignal::new(true);
    let check = move || {
        let hidden = web_sys::window()
            .and_then(|w| w.document())
            .map(|d| d.hidden())
            .unwrap_or(false);
        let on_screen = node
            .try_get_untracked()
            .flatten()
            .map(|el| el.get_bounding_client_rect().bottom() > 0.0)
            .unwrap_or(true);
        live.try_set(on_screen && !hidden);
    };
    window_event_listener(leptos::ev::scroll, move |_| check());
    window_event_listener_untyped("visibilitychange", move |_| check());
    view! {
        <section class="intro" class:night=night aria-labelledby="intro-h">
            <div class=format!("bd bd-{phase_slug}") class:paused=move || !live.get() aria-hidden="true">{super::scene::sky(kites)}</div>
            <div class=format!("bd bd-fg bd-{phase_slug}") class:paused=move || !live.get() aria-hidden="true">{super::scene::ground(diyas)}</div>
            <div class="intro-text">
                <p class="eyebrow">{t(l, "intro_eyebrow")}</p>
                <h1 id="intro-h">{t(l, "intro_h")}</h1>
                <p class="intro-alt" lang=o.code()>{t(o, "intro_h")}</p>
                <p class="intro-sub">{t(l, "intro_sub")}</p>
                <div class="intro-cta">
                    <a class="btn" href=format!("#/day/{today}")>{t(l, "intro_cta1")}" →"</a>
                    <a class="btn ghost" href="#/month">{t(l, "intro_cta2")}</a>
                </div>
            </div>
            <div class="intro-art" node_ref=node class:paused=move || !live.get()>
                <canvas class="v3-gl" aria-hidden="true"></canvas>
                {wheel(l, tithi, night)}
            </div>
        </section>
    }
}

/// The date card (keeps the `hero` button and its classes so the day opens on click).
pub fn today_card(s: AppState, d: &DayRecord) -> impl IntoView {
    let l = s.lang.get();
    let date = d.date.clone();
    let city = calendar_data::city(&s.city.get())
        .map(|c| city_name(c, l))
        .unwrap_or("");
    let fests = visible(d, &s.cat(), s.filters.get());
    view! {
        <button class="hero card-today" on:click=move |_| s.open_day(&date)>
            <span class="hero-top">{bi(l, "today")}</span>
            <span class="hero-num">{i18n::number(l, day_of(&d.date) as i64)}</span>
            <span class="hero-tithi">
                {i18n::weekday(l, d.weekday)} " · " {i18n::gregorian_month(l, month_of(&d.date))} " "
                {i18n::number(l, year_of(&d.date) as i64)}
            </span>
            <span class="hero-line">
                {i18n::month(l, d.month, d.adhik)} " " {i18n::paksha(l, d.paksha == 0)} " "
                {i18n::number(l, d.tithi_in_paksha as i64)} " · " {t(l, "samvat")} " " {i18n::number(l, d.vikram_samvat as i64)}
            </span>
            <span class="hero-city">"⌖ " {city}</span>
            <span class="hero-sun">
                <span><b>{t(l, "sunrise")}</b>" "{i18n::clock(l, d.sunrise)}</span>
                <span><b>{t(l, "sunset")}</b>" "{i18n::clock(l, d.sunset)}</span>
            </span>
            <span class="chips wrap">{super::chips(&fests, l)}</span>
        </button>
    }
}

fn limb(
    kind: &'static str,
    key: &'static str,
    name: &'static str,
    ends: i32,
    l: Lang,
    wd: u8,
) -> impl IntoView {
    view! {
        <li class="plimb">
            <span class="pico">{icon(kind)}</span>
            <span class="k">{t(l, key)}</span>
            <span class="v">{name}</span>
            <span class="e">{i18n::until_day(l, ends, wd)}</span>
        </li>
    }
}

/// Janma rashi (Moon sign) row: the sign at sunrise with its name letters, and when the Moon moves into the next.
pub fn rashi_row(l: Lang, r: &calendar_data::LimbRecord, wd: u8) -> impl IntoView {
    let next = r.index % 12 + 1;
    view! {
        <li class="plimb rashi">
            <span class="pico">{icon("moon")}</span>
            <span class="k">{t(l, "rashi")}</span>
            <span class="v">
                {i18n::rashi(l, r.index)} " "
                <span class="rl" lang="gu">"(" {i18n::rashi_letters(r.index)} ")"</span>
            </span>
            <span class="e">{i18n::until_day(l, r.ends, wd)}</span>
            <span class="n">
                {t(l, "rashi_then")} " " {i18n::rashi(l, next)} " "
                <span lang="gu">"(" {i18n::rashi_letters(next)} ")"</span>
            </span>
        </li>
    }
}

pub fn panchang_card(s: AppState, d: &DayRecord) -> impl IntoView {
    let l = s.lang.get();
    view! {
        <section class="card card-panchang">
            <h4>{bi(l, "card_panchang")}</h4>
            <ul class="plain">
                {limb("tithi", "tithi", i18n::tithi(l, d.tithi.index), d.tithi.ends, l, d.weekday)}
                {limb("nakshatra", "nakshatra", i18n::nakshatra(l, d.nakshatra.index), d.nakshatra.ends, l, d.weekday)}
                {d.rashi.as_ref().map(|r| rashi_row(l, r, d.weekday))}
                {limb("yoga", "yoga", i18n::yoga(l, d.yoga.index), d.yoga.ends, l, d.weekday)}
                {limb("karana", "karana", i18n::karana(l, d.karana.index), d.karana.ends, l, d.weekday)}
            </ul>
            <details class="why">
                <summary>{t(l, "why")}</summary>
                <p>{i18n::why(l, "tithi")}</p>
                <p>{i18n::why(l, "nakshatra")}</p>
                <p>{i18n::why(l, "yoga")}</p>
                <p>{i18n::why(l, "karana")}</p>
            </details>
        </section>
    }
}

pub fn moon_card(s: AppState, d: &DayRecord) -> impl IntoView {
    let l = s.lang.get();
    let e = elongation(d.tithi.index);
    let lit = (1.0 - e.to_radians().cos()) / 2.0;
    let pct = (lit * 100.0).round() as i64;
    let waxing = d.paksha == 0;
    let south = calendar_data::city(&s.city.get())
        .map(|c| c.latitude < 0.0)
        .unwrap_or(false);
    let tf = if south {
        "translate(60 60) scale(-1 1)"
    } else {
        "translate(60 60)"
    };
    view! {
        <a class="card card-moon" href="#/moon">
            <h4>{bi(l, "card_moon")}</h4>
            <svg viewBox="0 0 120 120" class="cm-svg" role="img" aria-label=format!("{}% {}", pct, t(l, "moon_lit"))>
                <g transform=tf>
                    <circle class="moon-dark" r="50"/>
                    <path class="moon-lit" d=moon_lit_path(e, 50.0)/>
                </g>
            </svg>
            <p class="cm-t">{i18n::tithi(l, d.tithi.index)} " · " {i18n::paksha(l, waxing)}</p>
            <p class="cm-s">{if waxing { t(l, "moon_waxing") } else { t(l, "moon_waning") }} " · " {format!("{}%", i18n::number(l, pct))}</p>
        </a>
    }
}

/// A little motif for a festival, chosen from its id so people can recognise it at a glance. Original drawings.
pub fn motif(id: &str) -> &'static str {
    let has = |parts: &[&str]| parts.iter().any(|p| id.contains(p));
    if has(&["sankranti", "uttarayan"]) {
        "kite"
    } else if has(&["shivratri", "shivaratri"]) {
        "trishul"
    } else if has(&["ganesh", "vinayaki", "sankashti"]) {
        "modak"
    } else if has(&[
        "republic",
        "independence",
        "gujarat_day",
        "gandhi",
        "sardar",
        "ambedkar",
    ]) {
        "flag"
    } else if has(&["holika"]) {
        "fire"
    } else if has(&["dhuleti"]) {
        "colours"
    } else if has(&["raksha_bandhan", "bhai_bij"]) {
        "rakhi"
    } else if has(&["navratri", "durgashtami", "dussehra", "garba"]) {
        "dandiya"
    } else if has(&["janmashtami", "radhashtami"]) {
        "flute"
    } else if has(&["ram_navami", "sita_navami"]) {
        "bow"
    } else if has(&["hanuman"]) {
        "gada"
    } else if has(&["christmas"]) {
        "tree"
    } else if has(&[
        "diwali",
        "dhanteras",
        "chaudas",
        "labh",
        "bestu",
        "new_year",
    ]) {
        "diya"
    } else if has(&["purnima", "amavasya", "ekadashi", "pradosh", "poonam"]) {
        "moon"
    } else {
        "flower"
    }
}

pub fn thumb(kind: &'static str) -> impl IntoView {
    // Every motif is drawn to sit centred in a 48 x 48 box with a few units of margin.
    let inner = match kind {
        "kite" => view! {
            <g transform="translate(4 -1) scale(.92)">
                <path class="t-a" d="M20 6l12 14-12 22L8 20z"/><path class="t-b" d="M20 6v36M8 20h24"/><path class="t-b" d="M20 42c-2 3 2 4 0 7"/>
            </g>
        }
        .into_any(),
        "diya" => view! {
            <g transform="translate(4 0)">
                <path class="t-a" d="M6 28h28c0 8-6 12-14 12S6 36 6 28z"/><path class="t-f" d="M20 6c4 5 5 8 0 14-5-6-4-9 0-14z"/>
            </g>
        }
        .into_any(),
        "moon" => view! {
            <g transform="translate(24 24) scale(1.5) translate(-9.5 -10)">
                <path class="t-a" d="M17 15A7 7 0 0 1 9 5a8 8 0 1 0 8 10z"/>
            </g>
            <circle class="t-f" cx="35" cy="12" r="2.2"/>
        }
        .into_any(),
        "trishul" => view! {
            <g class="t-s"><path d="M24 12v31M15 14v8a9 9 0 0 0 18 0v-8"/><path d="M15 14l-2.5-4M33 14l2.5-4M24 12l0-5"/></g>
            <circle class="t-f" cx="24" cy="6" r="2"/>
        }
        .into_any(),
        "modak" => view! {
            <path class="t-a" d="M24 7c-2 6-14 8-14 20 0 8 6 13 14 13s14-5 14-13C38 15 26 13 24 7z"/>
            <path class="t-b" d="M14 28c4 3 16 3 20 0M17 34c3 2 11 2 14 0"/>
            <circle class="t-f" cx="24" cy="8" r="2.4"/>
        }
        .into_any(),
        "flag" => view! {
            <path class="t-s" d="M11 8v34"/>
            <rect x="13" y="9" width="24" height="6" fill="#F59E2D"/><rect x="13" y="15" width="24" height="6" fill="#FFFFFF" stroke="#E5D9C6" stroke-width=".6"/><rect x="13" y="21" width="24" height="6" fill="#1E8B3E"/>
            <circle cx="25" cy="18" r="2.2" fill="none" stroke="#2B3753" stroke-width="1"/>
        }
        .into_any(),
        "fire" => view! {
            <path class="t-a" d="M24 5c3 8 11 11 11 22a11 11 0 0 1-22 0c0-6 3-9 6-12 0 4 2 5 3 5 0-5-1-9 2-15z"/>
            <path class="t-f" d="M24 22c2 4 5 6 5 10a5 5 0 0 1-10 0c0-3 3-5 5-10z"/>
        }
        .into_any(),
        "colours" => view! {
            <circle cx="17" cy="19" r="9" fill="#E0457B"/><circle cx="31" cy="19" r="9" fill="#F2B134"/><circle cx="24" cy="31" r="9" fill="#35A7C9"/>
            <circle cx="24" cy="23" r="5" fill="#fff" fill-opacity=".55"/>
        }
        .into_any(),
        "rakhi" => view! {
            <circle class="t-s" cx="24" cy="26" r="13" stroke-dasharray="3 3"/>
            <g transform="translate(24 12)">{(0..6).map(|i| view! { <ellipse class="t-a" rx="2.6" ry="5" cy="-4" transform=format!("rotate({})", i * 60)/> }).collect_view()}<circle class="t-f" r="3"/></g>
        }
        .into_any(),
        "dandiya" => view! {
            <g class="t-s"><path d="M12 38L34 10M36 38L14 10"/></g>
            <circle class="t-f" cx="34" cy="10" r="3"/><circle class="t-f" cx="14" cy="10" r="3"/>
            <path class="t-b" d="M19 29l4-3M29 29l-4-3"/>
        }
        .into_any(),
        "flute" => view! {
            <g transform="rotate(-35 24 24)"><rect class="t-a" x="5" y="20" width="38" height="8" rx="4"/><circle class="t-b" cx="16" cy="24" r="1.4"/><circle class="t-b" cx="23" cy="24" r="1.4"/><circle class="t-b" cx="30" cy="24" r="1.4"/></g>
            <circle class="t-f" cx="37" cy="12" r="3"/>
        }
        .into_any(),
        "bow" => view! {
            <path class="t-s" d="M14 8c14 4 14 28 0 32M14 8v32"/>
            <path class="t-s" d="M14 24h26M34 20l6 4-6 4"/>
        }
        .into_any(),
        "gada" => view! {
            <path class="t-s" d="M14 40l14-14"/>
            <circle class="t-a" cx="32" cy="16" r="10"/><circle class="t-f" cx="32" cy="16" r="3"/>
        }
        .into_any(),
        "tree" => view! {
            <path d="M24 5l11 14H29l9 12H10l9-12h-6z" fill="#2F7D4F"/><rect x="21" y="31" width="6" height="8" fill="#8A5A2B"/>
            <path class="t-f" d="M24 3l1.4 3 3.2.4-2.3 2.2.6 3.2-2.9-1.6-2.9 1.6.6-3.2-2.3-2.2 3.2-.4z"/>
        }
        .into_any(),
        _ => view! {
            <g transform="translate(24 24)">
                {(0..8).map(|i| view! { <ellipse class="t-a" rx="4.6" ry="8.5" cy="-8" transform=format!("rotate({})", i * 45)/> }).collect_view()}
                <circle class="t-f" r="5"/>
            </g>
        }
        .into_any(),
    };
    view! { <svg class="thumb" viewBox="0 0 48 48" aria-hidden="true" focusable="false">{inner}</svg> }
}

pub fn fest_card(s: AppState, days: &[DayRecord]) -> impl IntoView {
    let l = s.lang.get();
    let cat = s.cat();
    let f = s.filters.get();
    let today = s.today_iso.get();
    let items: Vec<_> = days
        .iter()
        .filter(|d| d.date > today)
        .flat_map(|d| {
            visible(d, &cat, f)
                .into_iter()
                .map(move |x| (d.date.clone(), x))
        })
        .take(3)
        .collect();
    let rows = items
        .into_iter()
        .map(|(date, x)| {
            let when = format!(
                "{} {}",
                i18n::number(l, day_of(&date) as i64),
                i18n::gregorian_month(l, month_of(&date))
            );
            let href = format!("#/day/{date}");
            let d2 = date.clone();
            view! {
                <li>
                    <a class="fest-row" href=href on:click=move |_| s.focus.set(d2.clone())>
                        {thumb(motif(&x.id))}
                        <span class="fr-t"><b>{fest_name(&x, l)}</b><span class="muted">{when}</span></span>
                        <span class="fr-go" aria-hidden="true">"›"</span>
                    </a>
                </li>
            }
        })
        .collect_view();
    view! {
        <section class="card card-fests">
            <h4>{bi(l, "card_fests")}</h4>
            <ul class="plain">{rows}</ul>
            <a class="more" href="#/festivals">{t(l, "card_all")}" →"</a>
        </section>
    }
}

pub fn quicklinks(s: AppState) -> impl IntoView {
    let l = s.lang.get();
    let o = other(l);
    let item = move |href: &'static str, ico: &'static str, key: &'static str| {
        view! {
            <a class="ql" href=move || if href == "/learn" { crate::util::learn_href(l, "") } else { href.to_string() }>
                <span class="ql-i">{icon(ico)}</span>
                <span class="ql-t"><b>{t(l, key)}</b><span lang=o.code()>{t(o, key)}</span></span>
            </a>
        }
    };
    view! {
        <nav class="quick" aria-label=t(l, "ql_label")>
            {item("#/month", "calendar", "month_view")}
            {item("#/choghadiya", "chogh", "view_chogh")}
            {item("#/festivals", "fest", "festival_view")}
            {item("#/moon", "moon", "view_moon")}
            {item("#/nakshatra", "nakshatra", "nakshatra")}
            {item("/learn", "learn", "view_learn")}
        </nav>
    }
}

/// "Right now" strip for today: the running choghadiya, Rahu kaal and the next auspicious interval.
/// Computed once per render from the city's local time; hidden for other days.
pub fn now_strip(s: AppState, d: &DayRecord) -> impl IntoView {
    use calendar_data::muhurat;
    let l = s.lang.get();
    if d.date != s.today_iso.get_untracked() {
        return ().into_any();
    }
    let tz = calendar_data::city(&s.city.get_untracked())
        .map(|c| c.tz)
        .unwrap_or("Asia/Kolkata");
    let now = minutes_now_in(tz);
    let min = |w: f64| (w * 1440.0).round() as i32;
    let (rise, set, next) = (
        d.sunrise as f64 / 1440.0,
        d.sunset as f64 / 1440.0,
        d.next_sunrise as f64 / 1440.0,
    );
    let mut slots = muhurat::day_choghadiya(d.weekday, rise, set);
    slots.extend(muhurat::night_choghadiya(d.weekday, set, next));
    let running = slots
        .iter()
        .find(|(_, w)| min(w.start) <= now && now < min(w.end))
        .cloned();
    let upcoming = slots
        .iter()
        .find(|(k, w)| k.is_auspicious() && min(w.start) > now)
        .cloned();
    let rahu = muhurat::rahu_kaal(d.weekday, rise, set);
    let (rs, re) = (min(rahu.start), min(rahu.end));
    let tile = |cls: &'static str,
                ico: &'static str,
                label: &'static str,
                value: String,
                sub: String,
                href: Option<String>| {
        let value = match href {
            Some(h) => view! { <a class="learn-link" href=h>{value}</a> }.into_any(),
            None => value.into_any(),
        };
        view! {
            <li class=format!("ns {cls}")>
                <span class="ns-i">{icon(ico)}</span>
                <span class="ns-t"><b>{label}</b><strong>{value}</strong><i>{sub}</i></span>
            </li>
        }
    };
    // Each tile carries the minute it starts so the strip reads in time order, left to right.
    let now_tile = running.map(|(k, w)| {
        let cls = if k.is_auspicious() { "good" } else { "bad" };
        (
            min(w.start),
            tile(
                cls,
                "chogh",
                t(l, "cho_now"),
                i18n::choghadiya(l, k as u8).to_string(),
                i18n::until_day(l, min(w.end), d.weekday),
                Some(crate::util::cho_learn_href(l, Some(k as u8))),
            )
            .into_any(),
        )
    });
    let rahu_tile = (now < re).then(|| {
        let running = now >= rs;
        (
            rs,
            tile(
                "bad",
                "moon",
                t(l, "rahu"),
                if running {
                    t(l, "cho_now").to_string()
                } else {
                    format!("{} – {}", i18n::clock(l, rs), i18n::clock(l, re))
                },
                if running {
                    i18n::until(l, re)
                } else {
                    String::new()
                },
                None,
            )
            .into_any(),
        )
    });
    let next_tile = upcoming.map(|(k, w)| {
        (
            min(w.start),
            tile(
                "good",
                "sun",
                t(l, "next_good"),
                i18n::choghadiya(l, k as u8).to_string(),
                format!(
                    "{} – {}",
                    i18n::clock_day(l, min(w.start), d.weekday),
                    i18n::clock_day(l, min(w.end), d.weekday)
                ),
                Some(crate::util::cho_learn_href(l, Some(k as u8))),
            )
            .into_any(),
        )
    });
    let mut tiles: Vec<(i32, AnyView)> = [now_tile, rahu_tile, next_tile]
        .into_iter()
        .flatten()
        .collect();
    tiles.sort_by_key(|(start, _)| *start); // stable: ties keep the running-first order
    let tiles = tiles.into_iter().map(|(_, v)| v).collect_view();
    view! { <ul class="nowstrip plain" aria-label=t(l, "next_good")>{tiles}</ul> }.into_any()
}
