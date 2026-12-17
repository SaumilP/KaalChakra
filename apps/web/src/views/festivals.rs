use crate::components::filters::FilterBar;
use crate::components::{chips, period_nav, resource_view, visible};
use crate::state::{use_year, AppState};
use crate::util::*;
use calendar_data::{FIRST_YEAR, LAST_YEAR};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Month,
    Year,
    Range,
}

#[component]
pub fn FestivalsView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let data = use_year(s, move || s.year.get());
    let scope = RwSignal::new(Scope::Month);
    let query = s.fest_q;
    let from = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());
    let shift = move |n: i32| {
        if scope.get_untracked() == Scope::Month {
            s.shift_month(n);
        } else {
            let y = s.year.get_untracked() + n;
            if (FIRST_YEAR..=LAST_YEAR).contains(&y) {
                s.year.set(y);
            }
        }
    };
    let title = move || {
        let l = s.lang.get();
        if scope.get() == Scope::Month {
            format!(
                "{} {}",
                i18n::gregorian_month(l, s.month.get()),
                i18n::number(l, s.year.get() as i64)
            )
        } else {
            i18n::number(l, s.year.get() as i64)
        }
    };
    let scope_btn = move |sc: Scope, key: &'static str| {
        view! {
            <button
                class="seg"
                class:on=move || scope.get() == sc
                aria-pressed=move || (scope.get() == sc).to_string()
                on:click=move |_| scope.set(sc)
            >
                {move || t(s.lang.get(), key)}
            </button>
        }
    };
    view! {
        <section class="view view-fest">
            {period_nav(
                s,
                title,
                "prev_month",
                "next_month",
                move || shift(-1),
                move || shift(1),
            )}
            <div class="fest-tools">
                <input
                    class="search"
                    type="search"
                    placeholder=move || t(s.lang.get(), "search_festivals")
                    aria-label=move || t(s.lang.get(), "search_festivals")
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                />
                <div class="segs" role="group" aria-label=move || t(s.lang.get(), "scope_range")>
                    {scope_btn(Scope::Month, "scope_month")}
                    {scope_btn(Scope::Year, "scope_year")}
                    {scope_btn(Scope::Range, "scope_range")}
                </div>
                <Show when=move || scope.get() == Scope::Range>
                    <label class="date-field">
                        <span>{move || t(s.lang.get(), "from")}</span>
                        <input
                            type="date"
                            prop:min=move || format!("{:04}-01-01", s.year.get())
                            prop:max=move || format!("{:04}-12-31", s.year.get())
                            prop:value=move || from.get()
                            on:input=move |e| from.set(event_target_value(&e))
                        />
                    </label>
                    <label class="date-field">
                        <span>{move || t(s.lang.get(), "to")}</span>
                        <input
                            type="date"
                            prop:min=move || format!("{:04}-01-01", s.year.get())
                            prop:max=move || format!("{:04}-12-31", s.year.get())
                            prop:value=move || to.get()
                            on:input=move |e| to.set(event_target_value(&e))
                        />
                    </label>
                </Show>
            </div>
            <FilterBar/>
            {resource_view(s, data, 8, move |yd| {
                let l = s.lang.get();
                let f = s.filters.get();
                let cat = s.cat();
                let q = query.get().trim().to_lowercase();
                let (sc, m) = (scope.get(), s.month.get());
                let (a, b) = (from.get(), to.get());
                let mut last_month = 0u32;
                let rows: Vec<_> = yd
                    .days
                    .iter()
                    .filter(|d| match sc {
                        Scope::Month => month_of(&d.date) == m,
                        Scope::Year => true,
                        Scope::Range => (a.is_empty() || d.date >= a) && (b.is_empty() || d.date <= b),
                    })
                    .filter_map(|d| {
                        // One row per day: every matching festival of that day becomes a pill in the row.
                        let xs: Vec<_> = visible(d, &cat, f)
                            .into_iter()
                            .filter(|x| {
                                q.is_empty()
                                    || x.name_en.to_lowercase().contains(&q)
                                    || x.name_gu.contains(&q)
                                    || x.names.values().any(|n| n.to_lowercase().contains(&q))
                            })
                            .collect();
                        (!xs.is_empty()).then_some((d, xs))
                    })
                    .map(|(d, xs)| {
                        let date = d.date.clone();
                        let header = (month_of(&date) != last_month).then(|| {
                            last_month = month_of(&date);
                            view! {
                                <li class="month-head" aria-hidden="true">
                                    {i18n::gregorian_month(l, last_month)}
                                </li>
                            }
                        });
                        view! {
                            {header}
                            <li>
                                <a
                                    class="row"
                                    href=format!("#/day/{date}")
                                    on:click={
                                        let date = date.clone();
                                        move |_| s.focus.set(date.clone())
                                    }
                                >
                                    <span class="rd">{i18n::number(l, day_of(&date) as i64)}</span>
                                    <span class="rw">{i18n::weekday_short(l, d.weekday)}</span>
                                    <span class="rn chips wrap">{chips(&xs, l)}</span>
                                    <span class="rt">
                                        {i18n::month(l, d.month, d.adhik)} " " {i18n::paksha(l, d.paksha == 0)} " "
                                        {i18n::number(l, d.tithi_in_paksha as i64)}
                                    </span>
                                </a>
                            </li>
                        }
                    })
                    .collect();
                if rows.is_empty() {
                    view! { <p class="state">{t(l, "no_results")}</p> }.into_any()
                } else {
                    view! { <ul class="list">{rows}</ul> }.into_any()
                }
            })}
        </section>
    }
}
