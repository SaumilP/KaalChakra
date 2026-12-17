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
                let day = ahead.get().and_then(|r| r.ok()).and_then(|v| v.first().cloned());
                intro::intro(s, day)
            }}
            <div class="today-main">
                <p class="lt-city">
                    <span aria-hidden="true">"⌖ "</span>
                    {move || {
                        let l = s.lang.get();
                        calendar_data::city(&s.city.get()).map(|c| city_name(c, l)).unwrap_or("")
                    }}
                </p>
                <p class="sun-quick">
                    <button class="pill" title=move || t(s.lang.get(), "sun_quick_hint")
                        on:click=move |_| {
                            s.sun.update(|v| *v = if v == "centre" { "auto".into() } else { "centre".into() })
                        }>
                        <span aria-hidden="true">"☀"</span>
                        <span>
                            {move || t(s.lang.get(), "sun_quick")} ": "
                            <strong>
                                {move || t(s.lang.get(), if s.sun.get() == "centre" { "sun_short_centre" } else { "sun_short_edge" })}
                            </strong>
                        </span>
                        <span aria-hidden="true">"⇄"</span>
                    </button>
                </p>
                {resource_view(s, ahead, 6, move |days| {
                    let _ = (s.lang.get(), s.filters.get());
                    days.first().cloned().map(|d| {
                        view! {
                            {intro::now_strip(s, &d)}
                            <div class="bento">
                            <div class="quad">
                                {intro::today_card(s, &d)}
                                {intro::panchang_card(s, &d)}
                                {intro::moon_card(s, &d)}
                                {intro::fest_card(s, &days)}
                            </div>
                            {intro::quicklinks(s)}
                            <div class="today-detail">{day_detail_ex(s, d.clone(), true)}</div>
                            </div>
                            <div class="hero-stage scene"><Sky day=d/></div>
                        }
                    })
                })}
            </div>
            <details class="why-time card">
                <summary>{move || t(s.lang.get(), "why_time")}</summary>
                <p>
                    {move || {
                        let l = s.lang.get();
                        let id = s.city.get();
                        let name = calendar_data::city(&id).map(|c| city_name(c, l)).unwrap_or("");
                        t(l, "why_time_body").replace("{city}", name).replace("{tz}", tz_of(&id))
                    }}
                </p>
            </details>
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
                            let motif = intro::motif(&x.id);
                            view! {
                                <li>
                                    <a class="up-card" href=format!("#/day/{date}") on:click={
                                        let date = date.clone();
                                        move |_| s.focus.set(date.clone())
                                    }>
                                        <span class="up-date">
                                            <b>{i18n::number(l, day_of(&date) as i64)}</b>
                                            <span>{i18n::gregorian_month(l, month_of(&date))}</span>
                                        </span>
                                        <span class="up-t">
                                            <span class="chips wrap">{chips(&[x], l)}</span>
                                            <span class="muted">{i18n::weekday(l, wd)}</span>
                                        </span>
                                        {intro::thumb(motif)}
                                    </a>
                                </li>
                            }
                        })
                        .collect();
                    view! { <ul class="up-grid">{rows}</ul> }.into_any()
                    }
                }}
            </section>
        </section>
    }
}
