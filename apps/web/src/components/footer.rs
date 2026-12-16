//! English-only footer. Workstream B appends the legal and help pages to `LINKS`.

use crate::state::AppState;
use i18n::Lang;
use leptos::prelude::*;

/// Static pages built by `apps/web/pages` (workstream B) as `(label, href)`.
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

#[component]
pub fn Footer() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <footer class="foot" lang="en">
            <p>{i18n::ui(Lang::En, "verify")}</p>
            <p class="foot-links">
                <a href=move || format!("/ics/{}/all.ics", s.city.get())>{i18n::ui(Lang::En, "subscribe")}</a>
                <a href="https://github.com/SaumilP/KaalChakra" rel="noopener">{i18n::ui(Lang::En, "source")}</a>
            </p>
            <nav class="foot-links" aria-label="Footer">
                {LINKS.iter().map(|(label, href)| view! { <a href=*href>{*label}</a> }).collect_view()}
            </nav>
        </footer>
    }
}
