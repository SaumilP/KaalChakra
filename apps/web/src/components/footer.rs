//! English-only footer. Workstream B appends the legal and help pages to `LINKS`.

use crate::state::AppState;
use i18n::Lang;
use leptos::prelude::*;

/// Extra footer links as `(label, href)`.
pub const LINKS: &[(&str, &str)] = &[];

#[component]
pub fn Footer() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <footer class="foot" lang="en">
            <p>{i18n::ui(Lang::En, "verify")}</p>
            <p class="foot-links">
                <a href=move || format!("/ics/{}/all.ics", s.city.get())>{i18n::ui(Lang::En, "subscribe")}</a>
                <a href="https://github.com/SaumilP/KaalChakra" rel="noopener">{i18n::ui(Lang::En, "source")}</a>
                {LINKS.iter().map(|(label, href)| view! { <a href=*href>{*label}</a> }).collect_view()}
            </p>
        </footer>
    }
}
