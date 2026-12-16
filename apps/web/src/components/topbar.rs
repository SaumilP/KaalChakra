use crate::state::{AppState, View};
use crate::util::*;
use i18n::Lang;
use leptos::prelude::*;

fn view_links(s: AppState, class: &'static str, with_icon: bool) -> impl IntoView {
    View::TABS
        .iter()
        .map(|&v| {
            let active = move || {
                let cur = s.view.get();
                cur == v || (v == View::Month && cur == View::Day)
            };
            view! {
                <a
                    class=class
                    href=format!("#/{}", v.slug())
                    aria-current=move || active().then_some("page")
                    class:on=active
                >
                    {with_icon.then(|| view! { <span class="ico" aria-hidden="true">{v.icon()}</span> })}
                    <span class="lbl">{move || t(s.lang.get(), v.label_key())}</span>
                </a>
            }
        })
        .collect_view()
}

/// Sticky glass top bar: brand, views (wide screens), city picker and language switch.
#[component]
pub fn TopBar() -> impl IntoView {
    let s = expect_context::<AppState>();
    let city_label = move || {
        let l = s.lang.get();
        calendar_data::city(&s.city.get())
            .map(|c| city_name(c, l))
            .unwrap_or("")
    };
    view! {
        <header class="top">
            <a class="brand" href="#/today" aria-label=move || t(s.lang.get(), "app_name")>
                <img src="/icons/icon.svg" alt="" width="40" height="40"/>
                <span class="brand-text">
                    <span class="brand-name">{move || t(s.lang.get(), "app_name")}</span>
                    <span class="brand-tag">{move || t(s.lang.get(), "tagline")}</span>
                </span>
            </a>
            <nav class="desk-nav" aria-label=move || t(s.lang.get(), "views")>
                {view_links(s, "navlink", false)}
            </nav>
            <div class="controls">
                <button
                    id="city-btn"
                    class="pill city-btn"
                    aria-haspopup="dialog"
                    title=move || t(s.lang.get(), "city_in_use")
                    on:click=move |_| s.picker_open.set(true)
                >
                    <span aria-hidden="true" class="pin">"⌖"</span>
                    <span class="city-name">{city_label}</span>
                </button>
                <button
                    class="pill lang-btn"
                    lang=move || if s.lang.get() == Lang::Gu { "en" } else { "gu" }
                    title=move || t(s.lang.get(), "switch_lang")
                    on:click=move |_| s.lang.update(|l| *l = if *l == Lang::Gu { Lang::En } else { Lang::Gu })
                >
                    <span class="lang-full">{move || if s.lang.get() == Lang::Gu { "English" } else { "ગુજરાતી" }}</span>
                    <span class="lang-short">{move || if s.lang.get() == Lang::Gu { "EN" } else { "ગુ" }}</span>
                </button>
            </div>
        </header>
    }
}

/// Bottom tab bar for phones.
#[component]
pub fn TabBar() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <nav class="tabbar" aria-label=move || t(s.lang.get(), "views")>{view_links(s, "tab", true)}</nav>
    }
}
