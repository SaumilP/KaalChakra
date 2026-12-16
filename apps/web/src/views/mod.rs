pub mod choghadiya;
pub mod day;
pub mod explore;
pub mod festivals;
pub mod month;
pub mod moon;
pub mod nakshatra;
pub mod search;
pub mod settings;
pub mod today;
pub mod week;
pub mod year;

use crate::components::sky::Sky;
use crate::components::{chips, visible};
use crate::state::AppState;
use crate::util::*;
use calendar_data::DayRecord;
use leptos::prelude::*;

/// The "today" card: a time-of-day sky for the selected city with the date and tithi panel over it. Call inside a reactive closure.
pub fn hero(s: AppState, d: DayRecord) -> impl IntoView {
    let l = s.lang.get();
    let fests = visible(&d, &s.cat(), s.filters.get());
    let date = d.date.clone();
    let sky_day = d.clone();
    let line = format!(
        "{} {} {} · {} {}",
        i18n::month(l, d.month, d.adhik),
        i18n::paksha(l, d.paksha == 0),
        i18n::number(l, d.tithi_in_paksha as i64),
        i18n::nakshatra(l, d.nakshatra.index),
        t(l, "nakshatra")
    );
    view! {
        <div class="hero-stage">
        <Sky day=sky_day/>
        <button class="hero" on:click=move |_| s.open_day(&date)>
            <span class="hero-num">{i18n::number(l, day_of(&d.date) as i64)}</span>
            <span class="hero-body">
                <span class="hero-top">
                    {i18n::weekday(l, d.weekday)} " · " {i18n::gregorian_month(l, month_of(&d.date))}
                    " " {i18n::number(l, year_of(&d.date) as i64)}
                </span>
                <span class="hero-tithi">{i18n::tithi(l, d.tithi.index)} " " {i18n::paksha(l, d.paksha == 0)}</span>
                <span class="hero-line">{line}</span>
                <span class="hero-sun">
                    <span>"☀ " {i18n::clock(l, d.sunrise)}</span>
                    <span>"☾ " {i18n::clock(l, d.sunset)}</span>
                </span>
                <span class="chips wrap">{chips(&fests, l)}</span>
            </span>
        </button>
        </div>
    }
}
