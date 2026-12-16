use crate::components::day_detail::day_detail_ex;
use crate::components::intro;
use crate::components::sky::Sky;
use crate::components::{chips, resource_view, visible};
use crate::state::{use_range, AppState};
use crate::util::*;
use leptos::prelude::*;

#[component]
pub fn TodayView() -> impl IntoView {
    let s = expect_context::<AppState>();
    // One request covers the hero, the day detail and the "coming up" list.
    let ahead = use_range(s, move || s.today_iso.get(), 90);
    view! {
        <section class="view view-today">
            {move || {
                let _ = s.lang.get();
                let tithi = ahead.get().and_then(|r| r.ok()).and_then(|v| v.first().map(|d| d.tithi.index));
                intro::intro(s, tithi)
            }}
            <div class="today-main">
                {resource_view(s, ahead, 6, move |days| {
                    let _ = (s.lang.get(), s.filters.get());
                    days.first().cloned().map(|d| {
                        view! {
                            <div class="quad">
                                {intro::today_card(s, &d)}
                                {intro::panchang_card(s, &d)}
                                {intro::moon_card(s, &d)}
                                {intro::fest_card(s, &days)}
                            </div>
                            {intro::quicklinks(s)}
                            <div class="today-detail">{day_detail_ex(s, d.clone(), true)}</div>
                            <div class="hero-stage scene"><Sky day=d/></div>
                        }
                    })
                })}
            </div>
            <section class="upcoming">
                <h3>{move || t(s.lang.get(), "upcoming")}</h3>
                {move || match ahead.get() {
                    None => ().into_any(),
                    Some(Err(_)) => ().into_any(),
                    Some(Ok(days)) => {
                    let l = s.lang.get();
                    let cat = s.cat();
                    let f = s.filters.get();
                    let today = s.today_iso.get();
                    let rows: Vec<_> = days
                        .iter()
                        .filter(|d| d.date > today)
                        .flat_map(|d| visible(d, &cat, f).into_iter().map(move |x| (d.date.clone(), d.weekday, x)))
                        .take(8)
                        .map(|(date, wd, x)| {
                            view! {
                                <li>
                                    <a class="row" href=format!("#/day/{date}") on:click={
                                        let date = date.clone();
                                        move |_| s.focus.set(date.clone())
                                    }>
                                        <span class="rd">{i18n::number(l, day_of(&date) as i64)}</span>
                                        <span class="rw">{i18n::weekday_short(l, wd)}</span>
                                        <span class="rn">{chips(&[x], l)}</span>
                                        <span class="rt">{i18n::gregorian_month(l, month_of(&date))}</span>
                                    </a>
                                </li>
                            }
                        })
                        .collect();
                    view! { <ul class="list">{rows}</ul> }.into_any()
                    }
                }}
            </section>
        </section>
    }
}
