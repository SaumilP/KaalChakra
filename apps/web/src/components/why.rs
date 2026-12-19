//! "Why this date or time?" on Today, and the Pushtimarg - Nathdwara profile card.
//!
//! The panel states the city and time zone, the local date, the calculation method and tradition, and, for each
//! observance today, where its date comes from (the festival page explains the rule). The profile card shows dates only
//! as the profile's data records them: a haveli's date only when a haveli source exists, everything else as a
//! comparison, and a parana window only when validated for the city.

use crate::components::visible;
use crate::state::{AppState, Fresh};
use crate::util::*;
use calendar_data::profile::{Profile, ProfileEntry, Source};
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

/// The profile card: upcoming entries (or the nearest earlier ones when nothing is ahead).
pub fn profile_card(s: AppState) -> impl IntoView {
    let res = LocalResource::new(move || {
        let on = s.profile.get() == "pushtimarg";
        async move {
            if on {
                Some(fetch_profile("pushtimarg-nathdwara").await)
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
            Some(Ok(p)) => {
                let p: Profile = p;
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
                    </section>
                }
                .into_any()
            }
        }
    }
}
