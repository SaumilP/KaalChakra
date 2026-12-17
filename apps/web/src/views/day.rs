use crate::components::day_detail::{day_detail, lunar_line, title_of};
use crate::components::{period_nav, resource_view};
use crate::state::{use_range, AppState};
use crate::util::*;
use leptos::prelude::*;

#[component]
pub fn DayView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let data = use_range(s, move || s.focus.get(), 1);
    let shift = move |n: i32| {
        let t = add_days(&s.focus.get_untracked(), n);
        if in_supported_range(&t) {
            s.go_to(&t);
        }
    };
    view! {
        <section class="view view-day">
            {period_nav(
                s,
                move || {
                    let l = s.lang.get();
                    let d = s.focus.get();
                    format!(
                        "{} {} {}",
                        i18n::number(l, day_of(&d) as i64),
                        i18n::gregorian_month(l, month_of(&d)),
                        i18n::number(l, year_of(&d) as i64)
                    )
                },
                "prev_day",
                "next_day",
                move || shift(-1),
                move || shift(1),
            )}
            {resource_view(s, data, 8, move |days| {
                let l = s.lang.get();
                let _ = s.filters.get();
                days.into_iter().next().map(|d| {
                    view! {
                        <h1 class="day-title">{title_of(&d, l)}</h1>
                        <p class="lunar-line">{lunar_line(&d, l)}</p>
                        {crate::components::share::share_button(s, "share-btn", "btn ghost share-open")}
                        {day_detail(s, d)}
                    }
                })
            })}
        </section>
    }
}
