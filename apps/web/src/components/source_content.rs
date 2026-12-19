//! Pages copied from pushtimarg.net (see `calendar_data::content`): text and a picture, always with the source link and
//! a notice that the content is third-party, English only and removable on request.

use crate::util::*;
use calendar_data::content::{ContentPage, ContentPages};
use leptos::prelude::*;

/// Fetch the copied pages (`api/v1/content/pushtimarg.json`).
pub async fn fetch_content() -> Result<ContentPages, String> {
    fetch("/api/v1/content/pushtimarg.json".to_string()).await
}

/// The page's text: a line ending in a colon is a label, the lines after it are its value.
fn body(text: &str) -> Vec<AnyView> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let l = l.trim().to_string();
            if l.ends_with(':') {
                view! { <strong class="src-k">{l}</strong> }.into_any()
            } else {
                view! { <p>{l}</p> }.into_any()
            }
        })
        .collect()
}

/// One copied page with its picture and source line.
pub fn page_view(l: i18n::Lang, p: &ContentPage) -> impl IntoView {
    let img = (!p.image.is_empty()).then(|| {
        view! { <img class="src-img" src=format!("/{}", p.image) alt=p.title_en.clone() loading="lazy" /> }
    });
    let url = p.source_url.clone();
    view! {
        <article class="src-page" lang="en">
            {img}
            <h3>{p.title_en.clone()}</h3>
            {body(&p.text_en)}
            <p class="src-line">
                <span class="prof-k">{t(l, "content_source")}</span> ": "
                <a href=url target="_blank" rel="noopener noreferrer">{t(l, "content_open")}</a>
                " · pushtimarg.net"
            </p>
        </article>
    }
}

/// A card for the copied pages that explain one festival (empty when there are none).
pub fn festival_card(
    l: i18n::Lang,
    content: &ContentPages,
    festival_id: &str,
) -> Option<impl IntoView> {
    let pages: Vec<_> = content
        .pages
        .iter()
        .filter(|p| p.rule_ids.iter().any(|r| r == festival_id))
        .map(|p| page_view(l, p))
        .collect();
    (!pages.is_empty()).then(|| {
        view! {
            <section class="card fd-wide src-card">
                <h2>{t(l, "content_from")}</h2>
                {pages}
                <p class="muted">{t(l, "content_notice")}</p>
            </section>
        }
    })
}

/// Expandable copies for a Tippani day note: its pages by id.
pub fn note_details(
    l: i18n::Lang,
    content: &ContentPages,
    ids: &[String],
) -> Option<impl IntoView> {
    let pages: Vec<_> = ids
        .iter()
        .filter_map(|id| content.pages.iter().find(|p| &p.id == id))
        .map(|p| page_view(l, p))
        .collect();
    (!pages.is_empty()).then(|| {
        view! {
            <details class="src-more">
                <summary>{t(l, "content_read")}</summary>
                {pages}
                <p class="muted">{t(l, "content_notice")}</p>
            </details>
        }
    })
}
