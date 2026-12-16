//! Nakshatra page: the 27 lunar mansions as a searchable index with a detail panel (ruling planet, span of sky,
//! deity, symbol) and the days in the next 30 when each one is the sunrise nakshatra for the selected city.

use crate::components::resource_view;
use crate::state::{use_range, AppState};
use crate::util::*;
use i18n::Lang;
use leptos::prelude::*;

/// Degrees and arc-minutes for `arcmin` minutes of arc from 0 degrees Aries, e.g. `26° 40′`.
fn dms(l: Lang, arcmin: i64) -> String {
    let m = arcmin.rem_euclid(21_600);
    format!("{}° {}′", i18n::number(l, m / 60), i18n::number(l, m % 60))
}

#[component]
pub fn NakshatraView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let q = RwSignal::new(String::new());
    let ahead = use_range(s, move || s.today_iso.get(), 30);
    let matches = move |n: u8| {
        let q = q.get().trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let l = s.lang.get();
        i18n::nakshatra(l, n).to_lowercase().contains(&q)
            || i18n::nakshatra(Lang::En, n).to_lowercase().contains(&q)
            || n.to_string() == q
    };
    view! {
        <section class="view view-nak">
            <h2 class="page-title">{move || t(s.lang.get(), "nak_title")}</h2>
            <div class="nak-layout">
                <div class="card nak-index">
                    <label class="sr" for="nak-q">{move || t(s.lang.get(), "nak_search")}</label>
                    <input id="nak-q" class="search" type="search" autocomplete="off"
                        placeholder=move || t(s.lang.get(), "nak_search")
                        prop:value=move || q.get()
                        on:input=move |e| q.set(event_target_value(&e))/>
                    <ul class="plain nak-list">
                        {(1u8..=27)
                            .map(|n| {
                                view! {
                                    <li hidden=move || !matches(n)>
                                        <button class="nak-item" class:on=move || s.nak.get() == n
                                            aria-pressed=move || (s.nak.get() == n).to_string()
                                            on:click=move |_| s.nak.set(n)>
                                            <span class="nak-n">{move || i18n::number(s.lang.get(), n as i64)}</span>
                                            <span>{move || i18n::nakshatra(s.lang.get(), n)}</span>
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <p class="muted" hidden=move || (1u8..=27).any(matches)>{move || t(s.lang.get(), "nak_none")}</p>
                </div>
                <div class="nak-detail">
                    {move || {
                        let l = s.lang.get();
                        let n = s.nak.get();
                        let (deity, symbol) = i18n::nakshatra_lore(n);
                        let start = (n as i64 - 1) * 800;
                        view! {
                            <section class="card" aria-live="polite">
                                <p class="cho-sub">{format!("{} / {}", i18n::number(l, n as i64), i18n::number(l, 27))}</p>
                                <h3 class="cho-big">{i18n::nakshatra(l, n)}</h3>
                                <dl class="facts">
                                    <dt>{t(l, "nak_lord")}</dt>
                                    <dd>{t(l, i18n::nakshatra_lord_key(n))}</dd>
                                    <dt>{t(l, "nak_span")}</dt>
                                    <dd>{format!("{} – {}", dms(l, start), dms(l, start + 800))}</dd>
                                    <dt>{t(l, "nak_deity")}</dt>
                                    <dd lang="en">{deity}</dd>
                                    <dt>{t(l, "nak_symbol")}</dt>
                                    <dd lang="en">{symbol}</dd>
                                </dl>
                            </section>
                        }
                    }}
                    {resource_view(s, ahead, 3, move |days| {
                        let l = s.lang.get();
                        let n = s.nak.get();
                        let hits: Vec<_> = days.iter().filter(|d| d.nakshatra.index == n).cloned().collect();
                        let today_hit = days.first().filter(|d| d.nakshatra.index == n).cloned();
                        view! {
                            <section class="card">
                                {today_hit.map(|d| view! {
                                    <p class="cho-live">
                                        {format!("{}: {} {}", t(l, "nak_now"), t(l, "until"), i18n::clock(l, d.nakshatra.ends))}
                                    </p>
                                })}
                                <h4>{t(l, "nak_days")}</h4>
                                {if hits.is_empty() {
                                    view! { <p class="muted">{t(l, "nak_no_days")}</p> }.into_any()
                                } else {
                                    view! {
                                        <ul class="chips wrap datelinks">
                                            {hits.into_iter().map(|d| {
                                                let label = format!(
                                                    "{} {} {}",
                                                    i18n::weekday_short(l, d.weekday),
                                                    i18n::number(l, day_of(&d.date) as i64),
                                                    i18n::gregorian_month(l, month_of(&d.date))
                                                );
                                                let date = d.date.clone();
                                                view! {
                                                    <li><a class="pill" href=format!("#/day/{}", d.date)
                                                        on:click=move |_| s.focus.set(date.clone())>{label}</a></li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </section>
                        }
                    })}
                    <p class="muted note">{move || t(s.lang.get(), "nak_note")}</p>
                </div>
            </div>
        </section>
    }
}
