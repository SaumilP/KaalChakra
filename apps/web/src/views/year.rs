use crate::components::filters::FilterBar;
use crate::components::{period_nav, resource_view, visible};
use crate::state::{use_year, AppState, View};
use crate::util::*;
use calendar_data::FIRST_YEAR;
use calendar_data::LAST_YEAR;
use leptos::prelude::*;

#[component]
pub fn YearView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let data = use_year(s, move || s.year.get());
    let shift = move |n: i32| {
        let y = s.year.get_untracked() + n;
        if (FIRST_YEAR..=LAST_YEAR).contains(&y) {
            s.year.set(y);
        }
    };
    view! {
        <section class="view view-year">
            {period_nav(
                s,
                move || i18n::number(s.lang.get(), s.year.get() as i64),
                "prev_year",
                "next_year",
                move || shift(-1),
                move || shift(1),
            )}
            <FilterBar/>
            <p class="legend" aria-hidden="true">
                <span>{move || t(s.lang.get(), "festival_density")}</span>
                <i class="lg d0"></i><i class="lg d1"></i><i class="lg d2"></i><i class="lg d3"></i>
            </p>
            {resource_view(s, data, 8, move |yd| {
                let l = s.lang.get();
                let f = s.filters.get();
                let cat = s.cat();
                let today = s.today_iso.get();
                let year = s.year.get();
                (1..=12u32)
                    .map(|m| {
                        let days: Vec<_> = yd.days.iter().filter(|d| month_of(&d.date) == m).collect();
                        let lead = days.first().map(|d| d.weekday as usize).unwrap_or(0);
                        let total: usize = days.iter().map(|d| visible(d, &cat, f).len()).sum();
                        let cells = days
                            .iter()
                            .map(|d| {
                                let n = visible(d, &cat, f).len();
                                let level = match n {
                                    0 => "d0",
                                    1 => "d1",
                                    2 => "d2",
                                    _ => "d3",
                                };
                                let date = d.date.clone();
                                let go = date.clone();
                                view! {
                                    <button
                                        class=format!("yd {level}")
                                        class:today=date == today
                                        aria-label=format!(
                                            "{} {}, {} {}",
                                            i18n::number(l, day_of(&date) as i64),
                                            i18n::gregorian_month(l, m),
                                            n,
                                            t(l, "festivals_count"),
                                        )
                                        on:click=move |_| {
                                            s.go_to(&go);
                                            s.view.set(View::Month);
                                            s.open_day(&go);
                                        }
                                    >
                                        {i18n::number(l, day_of(&date) as i64)}
                                    </button>
                                }
                            })
                            .collect_view();
                        view! {
                            <section class="ym">
                                <h3>
                                    <a
                                        href=format!("#/month/{year:04}-{m:02}")
                                        on:click=move |_| s.focus.set(iso(year, m, 1))
                                    >
                                        {i18n::gregorian_month(l, m)}
                                    </a>
                                    <span class="count">{i18n::number(l, total as i64)}</span>
                                </h3>
                                <div class="ym-grid ym-head" aria-hidden="true">
                                    {(0..7u8).map(|w| view! { <span>{i18n::weekday_short(l, w)}</span> }).collect_view()}
                                </div>
                                <div class="ym-grid">
                                    {(0..lead).map(|_| view! { <span class="yd blank"></span> }).collect_view()}
                                    {cells}
                                </div>
                            </section>
                        }
                    })
                    .collect_view()
            })}
        </section>
    }
}
