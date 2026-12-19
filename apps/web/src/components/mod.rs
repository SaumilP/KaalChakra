pub mod banners;
pub mod cho_card;
pub mod city_picker;
pub mod day_detail;
pub mod festive_art;
pub mod filters;
pub mod footer;
pub mod intro;
pub mod lang_picker;
pub mod panel;
pub mod reminders;
pub mod scene;
pub mod share;
pub mod sky;
mod sky_art;
pub mod source_content;
pub mod topbar;
pub mod why;

use crate::state::{AppState, Filters, Fresh};
use crate::util::*;
use calendar_data::{DayRecord, FestivalInfo};
use leptos::prelude::*;
use std::collections::HashMap;

/// Festivals of `d` that pass the filters, in catalogue order.
pub fn visible(
    d: &DayRecord,
    cat: &HashMap<String, FestivalInfo>,
    f: Filters,
) -> Vec<FestivalInfo> {
    d.festivals
        .iter()
        .filter_map(|id| cat.get(id))
        .filter(|x| f.shows(x))
        .cloned()
        .collect()
}

/// Coloured festival chips.
pub fn chips(list: &[FestivalInfo], l: i18n::Lang) -> impl IntoView {
    list.iter()
        .map(|x| view! { <span class=chip_class(x)>{fest_name(x, l)}</span> })
        .collect_view()
}

/// Festival chips that open the festival's own page (for places that are not already inside a link).
pub fn chip_links(list: &[FestivalInfo], l: i18n::Lang) -> impl IntoView {
    list.iter()
        .map(|x| {
            view! { <a class=chip_class(x) href=format!("#/festival/{}", x.id)>{fest_name(x, l)}</a> }
        })
        .collect_view()
}

/// Round dots standing in for chips on small screens.
pub fn dots(list: &[FestivalInfo]) -> impl IntoView {
    list.iter()
        .take(3)
        .map(|x| {
            let c = chip_class(x).replace("chip", "dot");
            view! { <span class=c></span> }
        })
        .collect_view()
}

/// Placeholder while the selected city's data is on its way; it names the city so old times are never mistaken for it.
pub fn loading_city(s: AppState, rows: usize) -> impl IntoView {
    let text = move || {
        let l = s.lang.get();
        let name = calendar_data::city(&s.city.get())
            .map(|c| city_name(c, l))
            .unwrap_or("");
        t(l, "loading_city").replace("{city}", name)
    };
    view! {
        <p class="loading-city" role="status">{text}</p>
        {skeleton(rows)}
    }
}

pub fn skeleton(rows: usize) -> impl IntoView {
    view! {
        <div class="skeleton" aria-hidden="true">
            {(0..rows).map(|_| view! { <span class="sk"></span> }).collect_view()}
        </div>
    }
}

/// Shows `skeleton` while loading, an error card with retry on failure, `render` on success.
pub fn resource_view<K, T, V>(
    s: AppState,
    res: Fresh<K, T>,
    rows: usize,
    render: impl Fn(T) -> V + Send + Sync + 'static,
) -> impl IntoView
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + crate::state::DiscCentre + 'static,
    V: IntoView + 'static,
{
    move || match res.get() {
        None => loading_city(s, rows).into_any(),
        Some(Err(_)) => {
            let l = s.lang.get();
            view! {
                <div class="state err" role="alert">
                    <p>{move || if s.online.get() { t(l, "error") } else { t(l, "offline") }}</p>
                    <button class="btn" on:click=move |_| s.reload.update(|n| *n += 1)>{t(l, "retry")}</button>
                </div>
            }
            .into_any()
        }
        Some(Ok(v)) => render(v).into_any(),
    }
}

/// Previous / title / next row shared by the period views.
pub fn period_nav(
    s: AppState,
    title: impl Fn() -> String + Send + Sync + 'static,
    prev_key: &'static str,
    next_key: &'static str,
    on_prev: impl Fn() + Copy + Send + Sync + 'static,
    on_next: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <div class="period">
            <button class="icon-btn" aria-label=move || t(s.lang.get(), prev_key) on:click=move |_| on_prev()>
                "‹"
            </button>
            <h2 class="period-title">{title}</h2>
            <button class="icon-btn" aria-label=move || t(s.lang.get(), next_key) on:click=move |_| on_next()>
                "›"
            </button>
            <button class="btn ghost today-btn" on:click=move |_| s.go_today()>
                {move || t(s.lang.get(), "today")}
            </button>
        </div>
    }
}

/// Focus an element by id on the next animation frame (after the DOM has caught up).
pub fn focus_id(id: String) {
    request_animation_frame(move || {
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(&id))
        {
            if let Ok(h) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el) {
                let _ = h.focus();
            }
        }
    });
}
