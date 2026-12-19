//! Everything about one day: festivals, the five limbs, sun and moon, inauspicious and auspicious
//! periods and both choghadiya tables. Shared by the side panel, the sheet and the day page.

use crate::components::{chip_links, visible};
use crate::state::AppState;
use crate::util::*;
use calendar_data::muhurat::{self, Window};
use calendar_data::DayRecord;
use i18n::Lang;
use leptos::prelude::*;

fn range_text(l: Lang, w: Window, wd: u8) -> String {
    format!(
        "{} – {}",
        i18n::clock_day(l, (w.start * 1440.0).round() as i32, wd),
        i18n::clock_day(l, (w.end * 1440.0).round() as i32, wd)
    )
}

fn win_row(label: &'static str, w: Window, l: Lang, good: bool, wd: u8) -> impl IntoView {
    view! {
        <li class=if good { "win good" } else { "win bad" }>
            <span>{t(l, label)}</span>
            <span class="time">{range_text(l, w, wd)}</span>
        </li>
    }
}

fn limb_row(key: &'static str, name: &'static str, ends: i32, l: Lang, wd: u8) -> impl IntoView {
    view! {
        <li class="limb">
            <span class="k">{t(l, key)}</span>
            <span class="v">{name}</span>
            <span class="e">{i18n::until_day(l, ends, wd)}</span>
        </li>
    }
}

/// Janma rashi in the day sheet: same text as the Today card, in this list's row style.
fn rashi_li(l: Lang, r: &calendar_data::LimbRecord, wd: u8) -> impl IntoView {
    let next = r.index % 12 + 1;
    view! {
        <li class="limb rashi">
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

pub fn title_of(d: &DayRecord, l: Lang) -> String {
    format!(
        "{}, {} {} {}",
        i18n::weekday(l, d.weekday),
        i18n::number(l, day_of(&d.date) as i64),
        i18n::gregorian_month(l, month_of(&d.date)),
        i18n::number(l, year_of(&d.date) as i64)
    )
}

pub fn lunar_line(d: &DayRecord, l: Lang) -> String {
    format!(
        "{} {} {} · {} {} · {} {}",
        i18n::month(l, d.month, d.adhik),
        i18n::paksha(l, d.paksha == 0),
        i18n::number(l, d.tithi_in_paksha as i64),
        t(l, "samvat"),
        i18n::number(l, d.vikram_samvat as i64),
        t(l, "shaka"),
        i18n::number(l, d.shaka as i64)
    )
}

/// The body of a day. Call it inside a reactive closure so it follows language and filter changes.
pub fn day_detail(s: AppState, d: DayRecord) -> impl IntoView {
    day_detail_ex(s, d, false)
}

/// `compact` leaves out the cards the Today page already shows higher up (festivals today and the five limbs).
pub fn day_detail_ex(s: AppState, d: DayRecord, compact: bool) -> impl IntoView {
    let l = s.lang.get();
    let f = s.filters.get();
    let cat = s.cat();
    // The muhurat helpers take times in days, so minutes since local midnight are scaled by 1/1440.
    let (rise, set, next_rise) = (
        d.sunrise as f64 / 1440.0,
        d.sunset as f64 / 1440.0,
        d.next_sunrise as f64 / 1440.0,
    );
    let day_slots = muhurat::day_choghadiya(d.weekday, rise, set);
    let night_slots = muhurat::night_choghadiya(d.weekday, set, next_rise);
    let fests = visible(&d, &cat, f);
    let moonrise = d
        .moonrise
        .map(|r| i18n::clock(l, r))
        .unwrap_or_else(|| "–".to_string());
    let moonset = d
        .moonset
        .map(|r| i18n::clock(l, r))
        .unwrap_or_else(|| "–".to_string());
    view! {
        <div class="detail">
            {(!compact).then(|| view! {
            <section class="card">
                <h4>{t(l, "festivals_today")}</h4>
                {if fests.is_empty() {
                    view! { <p class="muted">{t(l, "none")}</p> }.into_any()
                } else {
                    view! { <p class="chips wrap">{chip_links(&fests, l)}</p> }.into_any()
                }}
            </section>
            <section class="card">
                <h4>{t(l, "panchang")}</h4>
                <ul class="plain">
                    {limb_row("tithi", i18n::tithi(l, d.tithi.index), d.tithi.ends, l, d.weekday)}
                    {limb_row("nakshatra", i18n::nakshatra(l, d.nakshatra.index), d.nakshatra.ends, l, d.weekday)}
                    {d.rashi.as_ref().map(|r| rashi_li(l, r, d.weekday))}
                    {limb_row("yoga", i18n::yoga(l, d.yoga.index), d.yoga.ends, l, d.weekday)}
                    {limb_row("karana", i18n::karana(l, d.karana.index), d.karana.ends, l, d.weekday)}
                </ul>
                <details class="why">
                    <summary>{t(l, "why")}</summary>
                    <p>{i18n::why(l, "tithi")}</p>
                    <p>{i18n::why(l, "nakshatra")}</p>
                    <p>{i18n::why(l, "yoga")}</p>
                    <p>{i18n::why(l, "karana")}</p>
                </details>
            </section>
            })}
            <section class="card suncard">
                <div class="sc-top">
                    <div class="sc-side">
                        <span class="sc-ico up">{super::intro::icon("sunrise")}</span>
                        <h4>{t(l, "sunrise")}</h4>
                        <p class="big">{sun_clock(l, &d, d.sunrise)}</p>
                    </div>
                    <div class="sc-mid">{d.polar.is_none().then(|| sun_arc(s, &d))}</div>
                    <div class="sc-side end">
                        <span class="sc-ico down">{super::intro::icon("sunset")}</span>
                        <h4>{t(l, "sunset")}</h4>
                        <p class="big">{sun_clock(l, &d, d.sunset)}</p>
                    </div>
                </div>
                <div class="sc-moons">
                    <div class="sc-m">
                        <span class="sc-mi">{super::intro::icon("moonrise")}</span>
                        <span><b>{t(l, "moonrise")}</b><i>{moonrise}</i></span>
                    </div>
                    <div class="sc-m">
                        <span class="sc-mi">{super::intro::icon("moonset")}</span>
                        <span><b>{t(l, "moonset")}</b><i>{moonset}</i></span>
                    </div>
                    <div class="sc-m">
                        <span class="sc-mi">{super::intro::icon("moon")}</span>
                        <span><b>{t(l, "card_moon")}</b><i>{i18n::paksha(l, d.paksha == 0)}</i></span>
                    </div>
                </div>
            </section>
            {d.polar.is_some().then(|| view! { <p class="card polar-note" role="note">{t(l, "sun_polar_note")}</p> })}
            {d.polar.is_none().then(|| view! {
            <section class="card kaalcard">
                <h4>{t(l, "kaal")}</h4>
                <ul class="plain">
                    {win_row("rahu", muhurat::rahu_kaal(d.weekday, rise, set), l, false, d.weekday)}
                    {win_row("yamaganda", muhurat::yamaganda(d.weekday, rise, set), l, false, d.weekday)}
                    {win_row("gulika", muhurat::gulika(d.weekday, rise, set), l, false, d.weekday)}
                </ul>
                <h4>{t(l, "shubh_time")}</h4>
                <ul class="plain">
                    {win_row("abhijit", muhurat::abhijit(rise, set), l, true, d.weekday)}
                    {win_row("brahma", muhurat::brahma_muhurta(rise), l, true, d.weekday)}
                </ul>
            </section>
            {super::cho_card::cho_card(l, day_slots.clone(), false, d.weekday)}
            {super::cho_card::cho_card(l, night_slots.clone(), true, d.weekday)}
            })}
        </div>
    }
}

/// A small sun-path arc for the day: the path draws in once, and the Sun rests at its position when the day is today
/// (otherwise at noon). Decorative; the times are in the text beside it.
fn sun_arc(s: AppState, d: &DayRecord) -> impl IntoView {
    let tz = calendar_data::city(&s.city.get_untracked())
        .map(|c| c.tz)
        .unwrap_or("Asia/Kolkata");
    let (p, up) = if d.date == s.today_iso.get_untracked() {
        let now = minutes_now_in(tz);
        let span = (d.sunset - d.sunrise).max(1) as f64;
        let raw = (now - d.sunrise) as f64 / span;
        (raw.clamp(0.0, 1.0), (0.0..=1.0).contains(&raw))
    } else {
        (0.5, true)
    };
    // Quadratic curve from (20,84) over (120,-26) to (220,84).
    let x = 20.0 + 200.0 * p;
    let y = (1.0 - p) * (1.0 - p) * 84.0 + 2.0 * (1.0 - p) * p * -26.0 + p * p * 84.0;
    view! {
        <svg class="sunarc" viewBox="0 0 240 100" aria-hidden="true" focusable="false">
            <defs>
                <linearGradient id="kc-arc" gradientUnits="userSpaceOnUse" x1="20" y1="0" x2="220" y2="0">
                    <stop offset="0" stop-color="#F2B134"/>
                    <stop offset="1" stop-color="#D9482B"/>
                </linearGradient>
            </defs>
            <path class="sa-hill b" d="M0 100V78C30 66 52 74 80 80S140 70 170 76 220 70 240 74V100z"/>
            <path class="sa-hill a" d="M0 100V88C40 76 70 90 110 86S190 78 240 88V100z"/>
            <line class="sa-horizon" x1="6" y1="84" x2="234" y2="84"/>
            <path class="sa-path" d="M20 84 Q120 -26 220 84" pathLength="1"/>
            <g transform=format!("translate({x:.1} {y:.1})") class:sa-down=!up>
                <circle class="sa-halo" r="14"/>
                <circle class="sa-sun" r="7"/>
            </g>
        </svg>
    }
}
