use crate::components::filters::FilterBar;
use crate::components::{chips, dots, period_nav, resource_view, visible};
use crate::state::{use_year, AppState};
use crate::util::*;
use calendar_data::{DayRecord, YearData};
use leptos::prelude::*;

fn grid(s: AppState, yd: YearData) -> impl IntoView {
    let l = s.lang.get();
    let f = s.filters.get();
    let cat = s.cat();
    let month = s.month.get();
    let days: Vec<DayRecord> = yd
        .days
        .into_iter()
        .filter(|d| month_of(&d.date) == month)
        .collect();
    let days_for_lunar = days.clone();
    let lead = days.first().map(|d| d.weekday as usize).unwrap_or(0);
    let head = (0..7u8)
        .map(|w| view! { <div class="dow" class:sun=move || w == 0 aria-hidden="true">{i18n::weekday_short(l, w)}</div> })
        .collect_view();
    let blanks = (0..lead)
        .map(|_| view! { <div class="cell blank" aria-hidden="true"></div> })
        .collect_view();
    let today = s.today_iso.get();
    let cells = days
        .into_iter()
        .map(|d| {
            let fests = visible(&d, &cat, f);
            let moon = match d.tithi_in_paksha {
                15 if d.paksha == 0 => "○",
                15 => "●",
                _ => "",
            };
            let date = d.date.clone();
            let first_of_month = day_of(&date) == 1;
            let (a, b, c, e) = (date.clone(), date.clone(), date.clone(), date.clone());
            view! {
                <button
                    id=format!("d-{date}")
                    class="cell"
                    class:has-fest=!fests.is_empty()
                    class:sun=d.weekday == 0
                    class:today=date == today
                    class:sel=move || s.selected.get().as_deref() == Some(a.as_str())
                    tabindex=move || if s.focus.get() == e { "0" } else { "-1" }
                    aria-current=(date == today).then_some("date")
                    aria-pressed=move || (s.selected.get().as_deref() == Some(b.as_str())).to_string()
                    on:click=move |_| s.open_day(&c)
                >
                    <span class="sr">{format!("{}, {}", i18n::weekday(l, d.weekday), i18n::gregorian_month(l, month))}</span>
                    <span class="num">{i18n::number(l, day_of(&date) as i64)}</span>
                    <span class="moon" aria-hidden="true">{moon}</span>
                    <span class="tithi">
                        <span class="tn">{i18n::tithi(l, d.tithi.index)}</span>
                        " "
                        <span class="pk">{i18n::paksha(l, d.paksha == 0)}</span>
                    </span>
                    {first_of_month.then(|| view! { <span class="lunar">{i18n::month(l, d.month, d.adhik)}</span> })}
                    <span class="chips">{chips(&fests, l)}</span>
                    <span class="dots" aria-hidden="true">{dots(&fests)}</span>
                </button>
            }
        })
        .collect_view();
    let mut lunar: Vec<String> = Vec::new();
    for d in &days_for_lunar {
        let m = i18n::month(l, d.month, d.adhik);
        if lunar.last() != Some(&m) {
            lunar.push(m);
        }
    }
    let lunar_line = lunar.join(" · ");
    view! { <p class="print-only print-lunar">{lunar_line}</p><div class="grid" role="group" aria-label=format!("{} {}", i18n::gregorian_month(l, month), i18n::number(l, s.year.get() as i64))>{head}{blanks}{cells}</div> }
}

fn on_key(s: AppState, e: web_sys::KeyboardEvent) {
    let cur = s.focus.get_untracked();
    let target = match e.key().as_str() {
        "ArrowLeft" => add_days(&cur, -1),
        "ArrowRight" => add_days(&cur, 1),
        "ArrowUp" => add_days(&cur, -7),
        "ArrowDown" => add_days(&cur, 7),
        "PageUp" => add_months(&cur, -1),
        "PageDown" => add_months(&cur, 1),
        "Home" => {
            let (y, m, _) = parse_iso(&cur);
            iso(y, m, 1)
        }
        "End" => {
            let (y, m, _) = parse_iso(&cur);
            iso(y, m, days_in_month(y, m))
        }
        _ => return,
    };
    e.prevent_default();
    if in_supported_range(&target) {
        s.want_focus.set(true);
        s.go_to(&target);
    }
}

#[component]
pub fn MonthView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let data = use_year(s, move || s.year.get());
    // Announce the month to screen readers whenever it changes.
    Effect::new(move |_| {
        let l = s.lang.get();
        s.announce.set(format!(
            "{} {}",
            i18n::gregorian_month(l, s.month.get()),
            i18n::number(l, s.year.get() as i64)
        ));
    });
    // Move DOM focus to the keyboard cursor once the month has rendered.
    Effect::new(move |_| {
        let (f, _loaded) = (s.focus.get(), data.get().is_some());
        if s.want_focus.get_untracked() && data.get_untracked().map(|r| r.is_ok()).unwrap_or(false)
        {
            s.want_focus.set(false);
            crate::components::focus_id(format!("d-{f}"));
        }
    });
    let print_title = move || {
        let l = s.lang.get();
        let c = calendar_data::city(&s.city.get())
            .map(|c| city_name(c, l))
            .unwrap_or("");
        format!(
            "{} · {} {}",
            c,
            i18n::gregorian_month(l, s.month.get()),
            i18n::number(l, s.year.get() as i64)
        )
    };
    view! {
        <section class="view view-month">
            <header class="print-only print-head">
                <img class="print-mark" src="/icons/icon.svg?v=2" alt=""/>
                <p class="print-title">{print_title}</p>
            </header>
            {period_nav(
                s,
                move || {
                    let l = s.lang.get();
                    format!("{} {}", i18n::gregorian_month(l, s.month.get()), i18n::number(l, s.year.get() as i64))
                },
                "prev_month",
                "next_month",
                move || s.shift_month(-1),
                move || s.shift_month(1),
            )}
            <FilterBar/>
            <div on:keydown=move |e| on_key(s, e)>
                {resource_view(s, data, 6, move |yd| {
                    let _ = (s.lang.get(), s.month.get(), s.filters.get());
                    grid(s, yd)
                })}
            </div>
            <button class="btn ghost print-btn" on:click=move |_| {
                if let Some(w) = web_sys::window() {
                    let _ = w.print();
                }
            }>{move || t(s.lang.get(), "print")}</button>
            <footer class="print-only print-foot">
                <img class="print-qr" src="/qr.svg" alt=""/>
                <div class="print-foot-text">
                    <p class="pf-brand">"KaalChakra · કાળચક્ર"</p>
                    <p class="pf-tag">"Free, open-source Gujarati Panchang calendar. No ads, no tracking."</p>
                    <p class="pf-url">"kaal-chakra-kappa.vercel.app"</p>
                    <p class="pf-scan">"Scan for today's tithi, festivals and choghadiya"</p>
                </div>
            </footer>
        </section>
    }
}
