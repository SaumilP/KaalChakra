//! Explore hub: one page that links to everything that is not in the phone tab bar.

use crate::state::{AppState, View};
use crate::util::*;
use leptos::prelude::*;

#[component]
pub fn ExploreView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let tiles: [(&'static str, &'static str, &'static str, &'static str); 8] = [
        ("#/week", "week", "week_view", "ex_week_d"),
        ("#/year", "year", "year_view", "ex_year_d"),
        ("#/choghadiya", "chogh", "view_chogh", "ex_cho_d"),
        ("#/moon", "moon", "view_moon", "ex_moon_d"),
        ("#/nakshatra", "nakshatra", "nakshatra", "ex_nak_d"),
        ("/learn", "learn", "view_learn", "ex_learn_d"),
        ("#/search", "search", "view_search", "ex_search_d"),
        ("#/settings", "settings", "view_settings", "ex_set_d"),
    ];
    let _ = View::Explore;
    view! {
        <section class="view view-explore">
            <h2 class="page-title">{move || t(s.lang.get(), "view_explore")}</h2>
            <p class="muted">{move || t(s.lang.get(), "explore_intro")}</p>
            <ul class="plain tiles">
                {tiles
                    .into_iter()
                    .map(|(href, icon, title, desc)| {
                        view! {
                            <li>
                                <a class="tile" href=move || if href == "/learn" { learn_href(s.lang.get(), "") } else { href.to_string() }>
                                    <span class="tile-ico" aria-hidden="true">{crate::components::intro::icon(icon)}</span>
                                    <span class="tile-t">{move || t(s.lang.get(), title)}</span>
                                    <span class="tile-d muted">{move || t(s.lang.get(), desc)}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}
