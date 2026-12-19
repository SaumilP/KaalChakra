use crate::state::{AppState, Filters};
use crate::util::t;
use leptos::prelude::*;

fn toggle(
    s: AppState,
    key: &'static str,
    cls: &'static str,
    get: fn(&Filters) -> bool,
    set: fn(&mut Filters, bool),
) -> impl IntoView {
    view! {
        <button
            class=format!("toggle {cls}")
            class:on=move || get(&s.filters.get())
            aria-pressed=move || get(&s.filters.get()).to_string()
            on:click=move |_| s.filters.update(|f| set(f, !get(f)))
        >
            <span class="tick" aria-hidden="true"></span>
            {move || t(s.lang.get(), key)}
        </button>
    }
}

/// Tradition filter chips (Hindu, Gujarati, Jain, Vaishnav, vrat, holidays).
#[component]
pub fn FilterBar() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <section class="filters" role="group" aria-label=move || t(s.lang.get(), "filters")>
            {toggle(s, "hindu", "k-hindu", |f| f.hindu, |f, v| f.hindu = v)}
            {toggle(s, "gujarati", "k-guj", |f| f.gujarati, |f, v| f.gujarati = v)}
            {toggle(s, "jain", "k-jain", |f| f.jain, |f, v| f.jain = v)}
            {toggle(s, "vaishnav", "k-vaishnav", |f| f.vaishnav, |f, v| f.vaishnav = v)}
            {toggle(s, "vrat", "k-vrat", |f| f.vrat, |f, v| f.vrat = v)}
            {toggle(s, "holiday", "k-hol", |f| f.holiday, |f, v| f.holiday = v)}
        </section>
    }
}
