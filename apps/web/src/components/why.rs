//! "Why this date or time?" on Today, and the Pushtimarg - Nathdwara profile card.
//!
//! The panel states the city and time zone, the local date, the calculation method and tradition, and, for each
//! observance today, where its date comes from (the festival page explains the rule). The profile card shows dates only
//! as the profile's data records them: a haveli's date only when a haveli source exists, everything else as a
//! comparison, and a parana window only when validated for the city.

use crate::components::visible;
use crate::state::{AppState, Fresh};
use crate::util::*;
use calendar_data::content::ContentPages;
use calendar_data::profile::{DayNote, DayNotes, Profile, ProfileEntry, Source};
use calendar_data::DayRecord;
use leptos::prelude::*;

/// Open the panel and bring it into view (the small link under the city name).
fn open_why(ev: leptos::ev::MouseEvent) {
    ev.prevent_default();
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("why-time"))
    {
        let _ = el.set_attribute("open", "");
        el.scroll_into_view();
    }
}

/// The small link shown next to the city on Today.
pub fn why_link(s: AppState) -> impl IntoView {
    view! {
        <a class="why-link" href="#why-time" on:click=open_why>
            {move || t(s.lang.get(), "why_time")}
        </a>
    }
}

pub fn why_panel(s: AppState, ahead: Fresh<(String, String), Vec<DayRecord>>) -> impl IntoView {
    view! {
        <details id="why-time" class="why-time card">
            <summary>{move || t(s.lang.get(), "why_time")}</summary>
            {move || {
                let l = s.lang.get();
                let id = s.city.get();
                let name = calendar_data::city(&id).map(|c| city_name(c, l)).unwrap_or("");
                let sun = t(l, if s.sun.get() == "centre" { "sun_short_centre" } else { "sun_short_edge" });
                let day = ahead.get().and_then(|r| r.ok()).and_then(|v| v.first().cloned());
                let cat = s.cat();
                let f = s.filters.get();
                let obs = day.as_ref().map(|d| visible(d, &cat, f)).unwrap_or_default();
                let pushti = s.profile.get() == "pushtimarg";
                view! {
                    <dl class="why-list">
                        <dt>{t(l, "why_city")}</dt>
                        <dd>{name} " · " {tz_of(&id)}</dd>
                        <dt>{t(l, "why_date")}</dt>
                        <dd>{long_date(l, &s.today_iso.get())}</dd>
                        <dt>{t(l, "why_method")}</dt>
                        <dd>{t(l, "why_method_body").replace("{sun}", sun)}</dd>
                        <dt>{t(l, "why_tradition")}</dt>
                        <dd>{t(l, if pushti { "why_trad_pushti" } else { "why_trad_smarta" })}</dd>
                        <dt>{t(l, "why_obs")}</dt>
                        <dd>
                            {if obs.is_empty() {
                                view! { <span>{t(l, "why_obs_none")}</span> }.into_any()
                            } else {
                                view! {
                                    <ul class="plain">
                                        {obs
                                            .into_iter()
                                            .map(|x| {
                                                let href = format!("#/festival/{}", x.id);
                                                let nm = fest_name(&x, l);
                                                view! {
                                                    <li>
                                                        <strong>{nm}</strong> ": "
                                                        <a href=href>{t(l, "fd_how")}</a>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                }
                                .into_any()
                            }}
                        </dd>
                    </dl>
                    <p>{t(l, "why_time_body").replace("{city}", name).replace("{tz}", tz_of(&id))}</p>
                }
            }}
        </details>
    }
}

fn source_line(l: i18n::Lang, label_key: &'static str, src: &Source) -> impl IntoView {
    let tag = match src.kind.as_str() {
        "computed" => String::new(),
        _ => src.url.clone(),
    };
    let link = (!tag.is_empty()).then(|| {
        view! {
            " " <a href=tag target="_blank" rel="noopener noreferrer">{t(l, "prof_source")}</a>
        }
    });
    view! {
        <li class="prof-ref">
            <span class="prof-k">{t(l, label_key)}</span> ": "
            <strong>{long_date(l, &src.date)}</strong> " · " <span class="muted">{src.label.clone()}</span>
            {link}
        </li>
    }
}

fn entry_row(l: i18n::Lang, city: &str, validated: &[String], e: &ProfileEntry) -> impl IntoView {
    let name = if l == i18n::Lang::Gu {
        e.name_gu.clone()
    } else {
        e.name_en.clone()
    };
    let disagree = e.references_disagree();
    let haveli = match &e.haveli {
        Some(h) => source_line(l, "prof_haveli", h).into_any(),
        None => view! { <li class="prof-ref"><strong>{t(l, "prof_haveli_none")}</strong></li> }
            .into_any(),
    };
    let refs: Vec<_> = e
        .references
        .iter()
        .map(|r| source_line(l, "prof_ref", r))
        .collect();
    // A parana window is shown only for a validated city and only when it has its own source.
    let parana = match (&e.parana, validated.iter().any(|c| c == city)) {
        (Some(p), true) if p.city == city => view! {
            <li class="prof-ref"><strong>{format!("{} – {}", p.from, p.to)}</strong></li>
        }
        .into_any(),
        _ => view! { <li class="prof-ref muted">{t(l, "prof_parana_na")}</li> }.into_any(),
    };
    view! {
        <li class="prof-row">
            <h4>
                {name}
                {disagree.then(|| view! { <span class="chip warn">{t(l, "prof_disagree")}</span> })}
            </h4>
            <ul class="plain">{haveli}{refs}{parana}</ul>
        </li>
    }
}

/// One Tippani day note: date, the note in the reader's language (Hindi as the booklet gives it, Gujarati and English
/// translations, other languages show English), and chips for notes that do not come every year.
fn note_row(l: i18n::Lang, n: &DayNote, content: Option<&ContentPages>) -> impl IntoView {
    let text = match l {
        i18n::Lang::Gu => n.gu.clone(),
        i18n::Lang::Hi => n.hi.clone(),
        _ => n.en.clone(),
    };
    let chip = match n.recurrence.as_str() {
        "adhik" => Some(t(l, "prof_note_adhik")),
        "occasional" => Some(t(l, "prof_note_rare")),
        _ => None,
    };
    let parana = n.parana_before.clone().map(|p| {
        let clock = i18n::clock(l, hhmm_minutes(&p));
        format!(" · {} {}", t(l, "prof_note_parana"), clock)
    });
    view! {
        <li class="prof-ref">
            <strong>{long_date(l, &n.date)}</strong> " · " {text}
            {chip.map(|c| view! { " " <span class="chip">{c}</span> })}
            {parana}
            {content.and_then(|c| crate::components::source_content::note_details(l, c, &n.content))}
        </li>
    }
}

/// `HH:MM` as minutes since midnight (0 when malformed).
fn hhmm_minutes(s: &str) -> i32 {
    let mut it = s.split(':').map(|x| x.parse::<i32>().unwrap_or(0));
    it.next().unwrap_or(0) * 60 + it.next().unwrap_or(0)
}

/// The next few Tippani notes from today, with the source link.
fn notes_block(
    l: i18n::Lang,
    today: &str,
    notes: &DayNotes,
    content: Option<&ContentPages>,
) -> impl IntoView {
    let rows: Vec<_> = notes
        .days
        .iter()
        .filter(|n| n.date.as_str() >= today)
        .take(5)
        .map(|n| note_row(l, n, content))
        .collect();
    let pdf = notes.source.pdf_url.clone();
    (!rows.is_empty()).then(|| {
        view! {
            <h4>{t(l, "prof_notes")}</h4>
            <ul class="plain">{rows}</ul>
            <p class="muted">
                <a href=pdf target="_blank" rel="noopener noreferrer">{t(l, "prof_notes_source")}</a>
            </p>
        }
    })
}

/// The profile card: upcoming entries (or the nearest earlier ones when nothing is ahead).
pub fn profile_card(s: AppState) -> impl IntoView {
    let res = LocalResource::new(move || {
        let on = s.profile.get() == "pushtimarg";
        async move {
            if on {
                // The day notes are optional extras: the card still works without them.
                let notes = fetch_profile_days("pushtimarg-nathdwara").await.ok();
                let content = crate::components::source_content::fetch_content()
                    .await
                    .ok();
                Some(
                    fetch_profile("pushtimarg-nathdwara")
                        .await
                        .map(|p| (p, notes, content)),
                )
            } else {
                None
            }
        }
    });
    move || {
        let l = s.lang.get();
        let today = s.today_iso.get();
        let city = s.city.get();
        match res.get().flatten() {
            None => ().into_any(),
            Some(Err(_)) => ().into_any(),
            Some(Ok((p, notes, content))) => {
                let p: Profile = p;
                let notes_view = notes.map(|n| notes_block(l, &today, &n, content.as_ref()));
                let mut upcoming: Vec<&ProfileEntry> = p
                    .entries
                    .iter()
                    .filter(|e| e.sort_date().is_some_and(|d| d >= today.as_str()))
                    .collect();
                if upcoming.is_empty() {
                    upcoming = p.entries.iter().rev().take(4).collect();
                    upcoming.reverse();
                }
                upcoming.truncate(6);
                let rows: Vec<_> = upcoming
                    .into_iter()
                    .map(|e| entry_row(l, &city, &p.validated_cities, e))
                    .collect();
                view! {
                    <section class="card prof-card" id="profile-card">
                        <h3>{t(l, "prof_card")}</h3>
                        <p class="muted">{t(l, "prof_intro")}</p>
                        <ul class="plain">{rows}</ul>
                        {notes_view}
                    </section>
                }
                .into_any()
            }
        }
    }
}
