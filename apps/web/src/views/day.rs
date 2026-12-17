use crate::components::day_detail::{day_detail, lunar_line, title_of};
use crate::components::{period_nav, resource_view, visible};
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
                    let list = visible(&d, &s.cat(), s.filters.get());
                    let major = list.iter().find(|x| is_major(x)).cloned();
                    let banner = list
                        .iter()
                        .filter(|_| major.is_none())
                        .take(3)
                        .map(|x| {
                            view! {
                                <a class=format!("fest-banner {}", kind_class(x)) href=format!("#/festival/{}", x.id)>
                                    {crate::components::festive_art::scene(&x.id)}
                                    <span class="fb-name">{fest_name(x, l)}</span>
                                    <span class="fb-go">{t(l, "festival_view")}{" →"}</span>
                                </a>
                            }
                        })
                        .collect_view();
                    let head = match major {
                        Some(m) => {
                            let others: Vec<_> = list.iter().filter(|x| x.id != m.id).cloned().collect();
                            view! {
                                <div class=format!("day-hero {}", kind_class(&m))>
                                    <div class="dh-art" aria-hidden="true">
                                        {crate::components::festive_art::scene(&m.id)}
                                        {crate::components::festive_art::has_embers(crate::components::festive_art::kind(&m.id))
                                            .then(|| view! { <i></i><i></i><i></i><i></i><i></i><i></i> })}
                                    </div>
                                    <div class="dh-copy">
                                        <h1 class="day-title">{title_of(&d, l)}</h1>
                                        <p class="lunar-line">{lunar_line(&d, l)}</p>
                                        <div class="chips wrap">
                                            <a class="dh-main" href=format!("#/festival/{}", m.id)>{fest_name(&m, l)}{" →"}</a>
                                            {crate::components::chip_links(&others, l)}
                                        </div>
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                        None => view! {
                            <h1 class="day-title">{title_of(&d, l)}</h1>
                            <p class="lunar-line">{lunar_line(&d, l)}</p>
                        }
                        .into_any(),
                    };
                    view! {
                        {head}
                        {crate::components::share::share_button(s, "share-btn", "btn ghost share-open")}
                        <div class="fest-banners">{banner}</div>
                        {day_detail(s, d)}
                    }
                })
            })}
        </section>
    }
}
