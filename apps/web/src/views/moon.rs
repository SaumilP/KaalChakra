//! Lunar page: a large Moon for the chosen day, a date scrubber and an accessible table of the next 30 days.
//! The shape and lit share come from the tithi at sunrise (the Sun-Moon angle in steps of 12 degrees), so they
//! can differ a little from the exact moment; the page says so.

use crate::components::sky::{elongation, moon_lit_path};
use crate::components::{period_nav, resource_view};
use crate::state::{use_range, AppState};
use crate::util::*;
use leptos::prelude::*;

#[component]
pub fn MoonView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let data = use_range(s, move || s.focus.get(), 30);
    let idx = RwSignal::new(0usize);
    let shift = move |n: i32| {
        let t = add_days(&s.focus.get_untracked(), n);
        if in_supported_range(&t) {
            s.go_to(&t);
            idx.set(0);
        }
    };
    view! {
        <section class="view view-moon">
            {period_nav(
                s,
                move || t(s.lang.get(), "moon_title").to_string(),
                "prev_week",
                "next_week",
                move || shift(-7),
                move || shift(7),
            )}
            {resource_view(s, data, 6, move |days| {
                let south = calendar_data::city(&s.city.get())
                    .map(|c| c.latitude < 0.0)
                    .unwrap_or(false);
                let n = days.len();
                if n == 0 {
                    return ().into_any();
                }
                let last = n - 1;
                let days_for_moon = days.clone();
                let moon = move || {
                    let l = s.lang.get();
                    let d = &days_for_moon[idx.get().min(last)];
                    let e = elongation(d.tithi.index);
                    let lit = (1.0 - e.to_radians().cos()) / 2.0;
                    let pct = (lit * 100.0).round() as i64;
                    let waxing = d.paksha == 0;
                    let tf = if south { "translate(120 120) scale(-1 1)" } else { "translate(120 120)" };
                    let path = moon_lit_path(e, 100.0);
                    let when = format!(
                        "{} {} {}",
                        i18n::number(l, day_of(&d.date) as i64),
                        i18n::gregorian_month(l, month_of(&d.date)),
                        i18n::number(l, year_of(&d.date) as i64)
                    );
                    let rise = d.moonrise.map(|m| i18n::clock(l, m)).unwrap_or_else(|| "–".into());
                    let set = d.moonset.map(|m| i18n::clock(l, m)).unwrap_or_else(|| "–".into());
                    view! {
                        <div class="moon-hero card">
                            <svg viewBox="0 0 240 240" class="moon-big" role="img"
                                aria-label=format!("{} {}, {}% {}", i18n::tithi(l, d.tithi.index), i18n::paksha(l, waxing), pct, t(l, "moon_lit"))>
                                <defs>
                                    <radialGradient id="kc-moon-halo"><stop offset="0.7" stop-color="#EAF0FF" stop-opacity="0.35"/><stop offset="1" stop-color="#EAF0FF" stop-opacity="0"/></radialGradient>
                                </defs>
                                <circle cx="120" cy="120" r="118" fill="url(#kc-moon-halo)"/>
                                <g transform=tf>
                                    <circle class="moon-dark" r="100"/>
                                    <path class="moon-lit" d=path/>
                                </g>
                            </svg>
                            <div class="moon-facts">
                                <h3>{when}</h3>
                                <p class="cho-big">{i18n::tithi(l, d.tithi.index)} " · " {i18n::paksha(l, waxing)}</p>
                                <p class="cho-sub">{if waxing { t(l, "moon_waxing") } else { t(l, "moon_waning") }}</p>
                                <p class="cho-sub">{format!("{}: {}%", t(l, "moon_lit"), i18n::number(l, pct))}</p>
                                <p class="cho-sub">
                                    {format!("{} {} · {} {}", t(l, "moonrise"), rise, t(l, "moonset"), set)}
                                </p>
                            </div>
                        </div>
                    }
                };
                let rows_days = days.clone();
                let rows = move || {
                    let l = s.lang.get();
                    rows_days
                        .iter()
                        .enumerate()
                        .map(|(i, d)| {
                            let date = d.date.clone();
                            let when = format!(
                                "{} {}",
                                i18n::number(l, day_of(&d.date) as i64),
                                i18n::gregorian_month(l, month_of(&d.date))
                            );
                            let tithi = format!(
                                "{} · {}",
                                i18n::tithi(l, d.tithi.index),
                                i18n::paksha(l, d.paksha == 0)
                            );
                            let rise = d.moonrise.map(|m| i18n::clock(l, m)).unwrap_or_else(|| "–".into());
                            let set = d.moonset.map(|m| i18n::clock(l, m)).unwrap_or_else(|| "–".into());
                            view! {
                                <tr class:on=move || idx.get() == i>
                                    <th scope="row">
                                        <button class="link-btn" aria-pressed=move || (idx.get() == i).to_string()
                                            on:click=move |_| idx.set(i) title=date.clone()>
                                            {when}
                                        </button>
                                    </th>
                                    <td>{tithi}</td>
                                    <td>{rise}</td>
                                    <td>{set}</td>
                                </tr>
                            }
                        })
                        .collect_view()
                };
                view! {
                    {moon}
                    <div class="card scrub">
                        <label for="moon-scrub">{move || t(s.lang.get(), "moon_pick")}</label>
                        <input id="moon-scrub" type="range" min="0" max=last.to_string() step="1"
                            prop:value=move || idx.get().to_string()
                            on:input=move |e| idx.set(event_target_value(&e).parse().unwrap_or(0))/>
                    </div>
                    <div class="card tablewrap">
                        <table class="data">
                            <caption>{move || t(s.lang.get(), "moon_table")}</caption>
                            <thead>
                                <tr>
                                    <th scope="col">{move || t(s.lang.get(), "col_date")}</th>
                                    <th scope="col">{move || t(s.lang.get(), "tithi")}</th>
                                    <th scope="col">{move || t(s.lang.get(), "moonrise")}</th>
                                    <th scope="col">{move || t(s.lang.get(), "moonset")}</th>
                                </tr>
                            </thead>
                            <tbody>{rows}</tbody>
                        </table>
                    </div>
                    <p class="muted note">{move || t(s.lang.get(), "moon_note")}</p>
                }
                .into_any()
            })}
        </section>
    }
}
