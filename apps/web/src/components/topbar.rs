use crate::components::lang_picker::LangPicker;
use crate::state::{AppState, View};
use crate::util::*;
use leptos::prelude::*;

fn view_links(
    s: AppState,
    tabs: &'static [View],
    class: &'static str,
    with_icon: bool,
) -> impl IntoView {
    tabs.iter()
        .map(|&v| {
            // On phones the Explore tab also covers the pages that live under it, and Week and Year are
            // reached from there; on wide screens those two have their own links.
            let active = move || {
                let cur = s.view.get();
                cur == v
                    || (v == View::Month && cur == View::Day)
                    || (v == View::Festivals && cur == View::Festival)
                    || (v == View::Explore && cur.under_explore() && !tabs.contains(&cur))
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

fn text_label_key(v: &str) -> &'static str {
    match v {
        "large" => "text_large",
        "xl" => "text_xl",
        _ => "text_std",
    }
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
            <a class="brand" href="#/today">
                <img src="/icons/icon.svg?v=2" alt="" width="40" height="40"/>
                <span class="brand-text">
                    <span class="brand-name">{move || t(s.lang.get(), "app_name")}</span>
                    <span class="brand-tag" aria-hidden="true">{move || t(s.lang.get(), "tagline")}</span>
                </span>
            </a>
            <nav class="desk-nav" aria-label=move || t(s.lang.get(), "views")>
                {view_links(s, &View::DESK_TABS, "navlink", false)}
            </nav>
            <div class="controls">
                <a class="icon-btn desk-only" href="#/search" aria-label=move || t(s.lang.get(), "view_search") title=move || t(s.lang.get(), "view_search")>
                    <span aria-hidden="true">"⌕"</span>
                </a>
                <a class="icon-btn desk-only" href="#/settings" aria-label=move || t(s.lang.get(), "view_settings") title=move || t(s.lang.get(), "view_settings")>
                    <span aria-hidden="true">"⚙"</span>
                </a>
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
                    class="pill text-btn"
                    aria-label=move || format!("{}: {}", t(s.lang.get(), "text_aria"), t(s.lang.get(), text_label_key(&s.text.get())))
                    on:click=move |_| {
                        let next = match s.text.get_untracked().as_str() {
                            "auto" => "large",
                            "large" => "xl",
                            _ => "auto",
                        };
                        s.text.set(next.to_string());
                        s.announce.set(t(s.lang.get_untracked(), text_label_key(next)).to_string());
                    }
                >
                    <span aria-hidden="true">{move || match s.text.get().as_str() { "auto" => "A", "large" => "A+", _ => "A++" }}</span>
                </button>
                <LangPicker/>
            </div>
        </header>
    }
}

/// Bottom tab bar for phones.
#[component]
pub fn TabBar() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <nav class="tabbar" aria-label=move || t(s.lang.get(), "views")>
            {view_links(s, &View::PHONE_TABS, "tab", true)}
        </nav>
    }
}
