//! Everything about one day: festivals, the five limbs, sun and moon, inauspicious and auspicious
//! periods and both choghadiya tables. Shared by the side panel, the sheet and the day page.

use crate::components::{chips, visible};
use crate::state::AppState;
use crate::util::*;
use calendar_data::muhurat::{self, Window};
use calendar_data::DayRecord;
use i18n::{ui, Lang};
use leptos::prelude::*;

fn range_text(l: Lang, w: Window) -> String {
    format!(
        "{} – {}",
        i18n::clock(l, (w.start * 1440.0).round() as i32),
        i18n::clock(l, (w.end * 1440.0).round() as i32)
    )
}

fn win_row(label: &'static str, w: Window, l: Lang, good: bool) -> impl IntoView {
    view! {
        <li class=if good { "win good" } else { "win bad" }>
            <span>{t(l, label)}</span>
            <span class="time">{range_text(l, w)}</span>
        </li>
    }
}

fn limb_row(key: &'static str, name: &'static str, ends: i32, l: Lang) -> impl IntoView {
    view! {
        <li class="limb">
            <span class="k">{t(l, key)}</span>
            <span class="v">{name}</span>
            <span class="e">{format!("{} {}", t(l, "until"), i18n::clock(l, ends))}</span>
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
    let slot = move |(k, w): (muhurat::Choghadiya, Window)| {
        view! {
            <li class=if k.is_auspicious() { "win good" } else { "win" }>
                <span>{i18n::choghadiya(l, k as u8)}</span>
                <span class="time">{range_text(l, w)}</span>
            </li>
        }
    };
    let day_slots = muhurat::day_choghadiya(d.weekday, rise, set);
    let night_slots = muhurat::night_choghadiya(d.weekday, set, next_rise);
    let fests = visible(&d, &cat, f);
    let moon = match (d.moonrise, d.moonset) {
        (Some(r), Some(x)) => format!("{} · {}", i18n::clock(l, r), i18n::clock(l, x)),
        (Some(r), None) => i18n::clock(l, r),
        _ => "–".to_string(),
    };
    view! {
        <div class="detail">
            {(!compact).then(|| view! {
            <section class="card">
                <h4>{t(l, "festivals_today")}</h4>
                {if fests.is_empty() {
                    view! { <p class="muted">{t(l, "none")}</p> }.into_any()
                } else {
                    view! { <p class="chips wrap">{chips(&fests, l)}</p> }.into_any()
                }}
            </section>
            <section class="card">
                <h4>{t(l, "panchang")}</h4>
                <ul class="plain">
                    {limb_row("tithi", i18n::tithi(l, d.tithi.index), d.tithi.ends, l)}
                    {limb_row("nakshatra", i18n::nakshatra(l, d.nakshatra.index), d.nakshatra.ends, l)}
                    {limb_row("yoga", i18n::yoga(l, d.yoga.index), d.yoga.ends, l)}
                    {limb_row("karana", i18n::karana(l, d.karana.index), d.karana.ends, l)}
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
                <div>
                    <h4>{t(l, "sunrise")}</h4>
                    <p class="big">{i18n::clock(l, d.sunrise)}</p>
                </div>
                <div>
                    <h4>{t(l, "sunset")}</h4>
                    <p class="big">{i18n::clock(l, d.sunset)}</p>
                </div>
                <div class="span2">
                    <h4>{format!("{} · {}", t(l, "moonrise"), t(l, "moonset"))}</h4>
                    <p>{moon}</p>
                </div>
            </section>
            <section class="card">
                <h4>{t(l, "kaal")}</h4>
                <ul class="plain">
                    {win_row("rahu", muhurat::rahu_kaal(d.weekday, rise, set), l, false)}
                    {win_row("yamaganda", muhurat::yamaganda(d.weekday, rise, set), l, false)}
                    {win_row("gulika", muhurat::gulika(d.weekday, rise, set), l, false)}
                </ul>
                <h4>{t(l, "shubh_time")}</h4>
                <ul class="plain">
                    {win_row("abhijit", muhurat::abhijit(rise, set), l, true)}
                    {win_row("brahma", muhurat::brahma_muhurta(rise), l, true)}
                </ul>
            </section>
            <section class="card">
                <h4>{ui(l, "choghadiya_day")}</h4>
                <ul class="plain cho">{day_slots.into_iter().map(slot).collect_view()}</ul>
            </section>
            <section class="card">
                <h4>{ui(l, "choghadiya_night")}</h4>
                <ul class="plain cho">{night_slots.into_iter().map(slot).collect_view()}</ul>
            </section>
        </div>
    }
}
