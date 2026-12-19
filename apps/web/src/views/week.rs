use crate::components::filters::FilterBar;
use crate::components::{chips, period_nav, resource_view, visible};
use crate::state::{use_range, AppState};
use crate::util::*;
use calendar_data::muhurat;
use leptos::prelude::*;

#[component]
pub fn WeekView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let start = Memo::new(move |_| week_start(&s.focus.get()));
    let data = use_range(s, move || start.get(), 7);
    let shift = move |n: i32| {
        let t = add_days(&s.focus.get_untracked(), n);
        if in_supported_range(&t) {
            s.go_to(&t);
        }
    };
    let title = move || {
        let l = s.lang.get();
        let a = start.get();
        let b = add_days(&a, 6);
        format!(
            "{} {} – {} {}",
            i18n::number(l, day_of(&a) as i64),
            i18n::gregorian_month(l, month_of(&a)),
            i18n::number(l, day_of(&b) as i64),
            i18n::gregorian_month(l, month_of(&b)),
        )
    };
    view! {
        <section class="view view-week">
            {period_nav(s, title, "prev_week", "next_week", move || shift(-7), move || shift(7))}
            <FilterBar/>
            {resource_view(s, data, 7, move |days| {
                let l = s.lang.get();
                let cat = s.cat();
                let f = s.filters.get();
                let today = s.today_iso.get();
                days.into_iter()
                    .map(|d| {
                        let fests = visible(&d, &cat, f);
                        let (rise, set) = (d.sunrise as f64 / 1440.0, d.sunset as f64 / 1440.0);
                        let rahu = muhurat::rahu_kaal(d.weekday, rise, set);
                        let date = d.date.clone();
                        let rahu_text = if d.polar.is_some() {
                            String::new()
                        } else {
                            format!(
                                "{} {} – {}",
                                t(l, "rahu"),
                                i18n::clock(l, (rahu.start * 1440.0).round() as i32),
                                i18n::clock(l, (rahu.end * 1440.0).round() as i32)
                            )
                        };
                        view! {
                            <button
                                id=format!("d-{date}")
                                class="wk-day"
                                class:today=date == today
                                class:sun=d.weekday == 0
                                class:sel=move || s.selected.get().as_deref() == Some(date.as_str())
                                on:click={
                                    let date = d.date.clone();
                                    move |_| s.open_day(&date)
                                }
                            >
                                <span class="wk-date">
                                    <span class="wk-dow">{i18n::weekday(l, d.weekday)}</span>
                                    <span class="wk-num">{i18n::number(l, day_of(&d.date) as i64)}</span>
                                </span>
                                <span class="wk-main">
                                    <span class="wk-tithi">
                                        {i18n::tithi(l, d.tithi.index)} " " {i18n::paksha(l, d.paksha == 0)}
                                        " · " {i18n::nakshatra(l, d.nakshatra.index)}
                                    </span>
                                    <span class="chips wrap">{chips(&fests, l)}</span>
                                    <span class="wk-meta">
                                        <span>"☀ " {sun_clock(l, &d, d.sunrise)}</span>
                                        <span>"☾ " {sun_clock(l, &d, d.sunset)}</span>
                                        <span class="bad-text">{rahu_text}</span>
                                    </span>
                                </span>
                            </button>
                        }
                    })
                    .collect_view()
            })}
        </section>
    }
}
