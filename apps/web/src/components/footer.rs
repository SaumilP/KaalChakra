//! English-only footer: brand and promise, three link columns, and a legal bar.

use crate::state::AppState;
use i18n::Lang;
use leptos::prelude::*;

/// Static pages built by `apps/web/pages` as `(label, href)`.
pub const LINKS: &[(&str, &str)] = &[
    ("About", "/about"),
    ("Help", "/help"),
    ("Privacy", "/privacy"),
    ("Cookies", "/cookies"),
    ("Terms", "/terms"),
    ("Accessibility", "/accessibility"),
    ("Licences", "/licences"),
    ("Contact", "/contact"),
];

fn col(title: &'static str, links: Vec<(&'static str, String)>) -> impl IntoView {
    view! {
        <nav class="foot-col" aria-label=title>
            <p class="foot-h">{title}</p>
            <ul>
                {links.into_iter().map(|(label, href)| view! { <li><a href=href>{label}</a></li> }).collect_view()}
            </ul>
        </nav>
    }
}

#[component]
pub fn Footer() -> impl IntoView {
    let s = expect_context::<AppState>();
    let ics = move || format!("/ics/{}/all.ics", s.city.get());
    let explore = vec![
        ("Today", "#/today".to_string()),
        ("Month", "#/month".to_string()),
        ("Festivals", "#/festivals".to_string()),
        ("Choghadiya", "#/choghadiya".to_string()),
        ("Learn", "/learn".to_string()),
    ];
    let legal: Vec<(&'static str, String)> = LINKS
        .iter()
        .filter(|(l, _)| {
            matches!(
                *l,
                "Privacy" | "Cookies" | "Terms" | "Accessibility" | "Licences"
            )
        })
        .map(|(l, h)| (*l, h.to_string()))
        .collect();
    view! {
        <footer class="foot" lang="en">
            <div class="foot-in">
                <div class="foot-brand">
                    <a class="foot-logo" href="/">
                        <img src="/icons/icon.svg?v=2" alt="" width="40" height="40"/>
                        <span>"KaalChakra "<span lang="gu">"કાળચક્ર"</span></span>
                    </a>
                    <p>"A free, open-source Panchang calendar for the Gujarati community and everyone who follows the Indian calendar."</p>
                    <p class="foot-note">{i18n::ui(Lang::En, "verify")}</p>
                    <button id="share-btn" class="foot-btn" aria-haspopup="dialog" on:click=move |_| s.share_open.set(true)>
                        <span aria-hidden="true">"↗"</span>
                        <span>"Share today's Panchang"</span>
                    </button>
                </div>
                {col("Explore", explore)}
                <nav class="foot-col" aria-label="Project">
                    <p class="foot-h">"Project"</p>
                    <ul>
                        <li><a href="/about">"About"</a></li>
                        <li><a href="/help">"Help"</a></li>
                        <li><a href="/contact">"Contact"</a></li>
                        <li><a href="https://github.com/SaumilP/KaalChakra" rel="noopener">{i18n::ui(Lang::En, "source")}</a></li>
                        <li><a href=ics>{i18n::ui(Lang::En, "subscribe")}</a></li>
                    </ul>
                </nav>
                {col("Legal", legal)}
            </div>
            <div class="foot-bar">
                <span>"© KaalChakra · AGPL-3.0-or-later"</span>
                <span>"Non-commercial · No ads · No tracking"</span>
            </div>
        </footer>
    }
}
