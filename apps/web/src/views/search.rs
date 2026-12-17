//! Search page: one box over festivals and vrat, nakshatras, tithis and the written guides. Matching happens in the
//! browser on data the app already loads (plus the small `/learn/index.json` written at build time), so nothing is
//! sent anywhere. Results are plain links, so Tab works; the arrow keys also move between the box and the results.

use crate::state::AppState;
use crate::util::*;
use i18n::Lang;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::JsCast;

#[derive(Clone, Deserialize)]
struct Guide {
    slug: String,
    title: String,
    summary: String,
    topic: String,
    #[serde(default)]
    title_gu: String,
    #[serde(default)]
    summary_gu: String,
}

/// Case-insensitive match of `q` against any of `hay`.
fn hit(q: &str, hay: &[&str]) -> bool {
    hay.iter().any(|h| h.to_lowercase().contains(q))
}

/// Move keyboard focus between the search box and the result links with the arrow keys.
fn arrow_nav(e: &leptos::ev::KeyboardEvent) {
    let down = match e.key().as_str() {
        "ArrowDown" => true,
        "ArrowUp" => false,
        _ => return,
    };
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(list) = doc.query_selector_all(".view-search #search-q, .view-search a.result") else {
        return;
    };
    let items: Vec<web_sys::HtmlElement> = (0..list.length())
        .filter_map(|i| list.item(i))
        .filter_map(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
        .collect();
    let active = doc.active_element();
    let cur = items
        .iter()
        .position(|el| active.as_ref().map(|a| a == el.as_ref()).unwrap_or(false));
    let next = match (cur, down) {
        (None, _) => 0,
        (Some(i), true) => (i + 1).min(items.len().saturating_sub(1)),
        (Some(i), false) => i.saturating_sub(1),
    };
    if let Some(el) = items.get(next) {
        e.prevent_default();
        let _ = el.focus();
    }
}

#[component]
pub fn SearchView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let q = RwSignal::new(String::new());
    let guides = LocalResource::new(|| fetch::<Vec<Guide>>("/learn/index.json".to_string()));
    view! {
        <section class="view view-search" on:keydown=move |e| arrow_nav(&e)>
            <h2 class="page-title">{move || t(s.lang.get(), "search_title")}</h2>
            <label class="sr" for="search-q">{move || t(s.lang.get(), "search_ph")}</label>
            <input id="search-q" class="search big" type="search" autocomplete="off"
                placeholder=move || t(s.lang.get(), "search_ph")
                prop:value=move || q.get()
                on:input=move |e| q.set(event_target_value(&e))/>
            <div aria-live="polite">
                {move || {
                    let l = s.lang.get();
                    let query = q.get().trim().to_lowercase();
                    if query.chars().count() < 2 {
                        return view! { <p class="muted">{t(l, "search_hint")}</p> }.into_any();
                    }
                    let fests: Vec<_> = match s.catalogue.get() {
                        Some(Ok(v)) => v
                            .into_iter()
                            .filter(|f| hit(&query, &[&f.name_gu, &f.name_en]))
                            .take(8)
                            .collect(),
                        _ => vec![],
                    };
                    let naks: Vec<u8> = (1u8..=27)
                        .filter(|&n| hit(&query, &[i18n::nakshatra(l, n), i18n::nakshatra(Lang::En, n)]))
                        .take(8)
                        .collect();
                    let tithis: Vec<u8> = (1u8..=30)
                        .filter(|&n| hit(&query, &[i18n::tithi(l, n), i18n::tithi(Lang::En, n)]))
                        .take(8)
                        .collect();
                    let learn: Vec<Guide> = match guides.get() {
                        Some(Ok(v)) => v
                            .into_iter()
                            .filter(|g| hit(&query, &[&g.title, &g.summary, &g.topic, &g.title_gu, &g.summary_gu]))
                            .take(8)
                            .collect(),
                        _ => vec![],
                    };
                    if fests.is_empty() && naks.is_empty() && tithis.is_empty() && learn.is_empty() {
                        return view! { <p class="muted">{t(l, "search_none")}</p> }.into_any();
                    }
                    view! {
                        {(!fests.is_empty()).then(|| view! {
                            <section class="card"><h3>{t(l, "grp_fest")}</h3>
                                <ul class="plain results">
                                    {fests.into_iter().map(|f| {
                                        let name = if l == Lang::Gu { f.name_gu.clone() } else { f.name_en.clone() };
                                        let go = name.clone();
                                        view! {
                                            <li><a class="result" href="#/festivals" on:click=move |_| s.fest_q.set(go.clone())>
                                                <strong>{name}</strong>
                                                <span class="muted">{match l { Lang::Gu => f.name_en, Lang::En => f.name_gu, _ => String::new() }}</span>
                                            </a></li>
                                        }
                                    }).collect_view()}
                                </ul>
                            </section>
                        })}
                        {(!naks.is_empty()).then(|| view! {
                            <section class="card"><h3>{t(l, "grp_nak")}</h3>
                                <ul class="plain results">
                                    {naks.into_iter().map(|n| view! {
                                        <li><a class="result" href=format!("#/nakshatra/{n}")>
                                            <strong>{i18n::nakshatra(l, n)}</strong>
                                            <span class="muted">{t(l, i18n::nakshatra_lord_key(n))}</span>
                                        </a></li>
                                    }).collect_view()}
                                </ul>
                            </section>
                        })}
                        {(!tithis.is_empty()).then(|| view! {
                            <section class="card"><h3>{t(l, "grp_tithi")}</h3>
                                <ul class="plain results">
                                    {tithis.into_iter().map(|n| view! {
                                        <li><a class="result" href="#/moon">
                                            <strong>{i18n::tithi(l, n)}</strong>
                                            <span class="muted">{i18n::paksha(l, n <= 15)}</span>
                                        </a></li>
                                    }).collect_view()}
                                </ul>
                            </section>
                        })}
                        {(!learn.is_empty()).then(|| view! {
                            <section class="card"><h3>{t(l, "grp_learn")}</h3>
                                <ul class="plain results">
                                    {learn.into_iter().map(|g| {
                                        let gu = l == Lang::Gu && !g.title_gu.is_empty();
                                        let (title, summary) = if gu { (g.title_gu.clone(), g.summary_gu.clone()) } else { (g.title.clone(), g.summary.clone()) };
                                        view! {
                                        <li><a class="result" href=learn_href(l, &g.slug)>
                                            <strong>{title}</strong>
                                            <span class="muted">{summary}</span>
                                        </a></li>
                                    }}).collect_view()}
                                </ul>
                            </section>
                        })}
                    }
                    .into_any()
                }}
            </div>
        </section>
    }
}
