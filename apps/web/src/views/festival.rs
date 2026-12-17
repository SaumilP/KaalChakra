//! One festival on its own page: `#/festival/<id>`.
//!
//! Colour follows the festival's tradition (the same palette as the filter chips). Everything shown comes from the
//! festival catalogue and the day records already served by the static API, so no new data or storage is involved.

use crate::components::resource_view;
use crate::state::{use_year, AppState};
use crate::util::*;
use calendar_data::{DayRecord, FestivalInfo, LAST_YEAR};
use leptos::prelude::*;
use std::collections::HashMap;

/// The other interface languages, in the order their names are listed.
const OTHER_LANGS: [&str; 7] = ["hi", "mr", "ta", "te", "kn", "ml", "bn"];

/// Page colour class for a festival (same precedence as `chip_class`).
fn kind_class(f: &FestivalInfo) -> &'static str {
    match chip_class(f) {
        "chip jain" => "fd-jain",
        "chip vrat" => "fd-vrat",
        "chip holiday" => "fd-hol",
        "chip gujarati" => "fd-guj",
        _ => "fd-hindu",
    }
}

/// A run of consecutive days of one festival (a multi-day festival is one run).
#[derive(Clone)]
struct Run {
    first: DayRecord,
    last_date: String,
    days: usize,
}

/// Collapse the days that carry `id` on or after `from` into runs.
fn runs_of(days: &[DayRecord], id: &str, from: &str) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for d in days
        .iter()
        .filter(|d| d.date.as_str() >= from && d.festivals.iter().any(|x| x == id))
    {
        match out.last_mut() {
            Some(r) if add_days(&r.last_date, 1) == d.date => {
                r.last_date = d.date.clone();
                r.days += 1;
            }
            _ => out.push(Run {
                first: d.clone(),
                last_date: d.date.clone(),
                days: 1,
            }),
        }
    }
    out
}

fn long_date(l: i18n::Lang, date: &str) -> String {
    format!(
        "{} {} {}",
        i18n::number(l, day_of(date) as i64),
        i18n::gregorian_month(l, month_of(date)),
        i18n::number(l, year_of(date) as i64)
    )
}

fn lunar_text(l: i18n::Lang, d: &DayRecord) -> String {
    format!(
        "{} {} {}",
        i18n::month(l, d.month, d.adhik),
        i18n::paksha(l, d.paksha == 0),
        i18n::number(l, d.tithi_in_paksha as i64)
    )
}

#[component]
pub fn FestivalView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let y0 = Memo::new(move |_| year_of(&s.today_iso.get()));
    let this_year = use_year(s, move || y0.get());
    let next_year = use_year(s, move || (y0.get() + 1).min(LAST_YEAR));

    // Pointer position picks one of 5 x 5 tilt classes (no inline styles, no per-frame work).
    let rx = RwSignal::new(2u8);
    let ry = RwSignal::new(2u8);
    let tilt = move |e: web_sys::PointerEvent| {
        use wasm_bindgen::JsCast;
        if e.pointer_type() == "touch" {
            return;
        }
        if let Some(el) = e
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let r = el.get_bounding_client_rect();
            if r.width() > 0.0 && r.height() > 0.0 {
                let nx = ((e.client_x() as f64 - r.left()) / r.width()).clamp(0.0, 0.999);
                let ny = ((e.client_y() as f64 - r.top()) / r.height()).clamp(0.0, 0.999);
                ry.set((nx * 5.0) as u8);
                rx.set((ny * 5.0) as u8);
            }
        }
    };
    let untilt = move |_| {
        rx.set(2);
        ry.set(2);
    };

    move || {
        let l = s.lang.get();
        let id = s.fest.get();
        match s.catalogue.get() {
            None => view! { <section class="view"><p class="state" role="status">{t(l, "loading")}</p></section> }
                .into_any(),
            Some(Err(_)) => view! {
                <section class="view">
                    <div class="state err" role="alert">
                        <p>{t(l, "error")}</p>
                        <button class="btn" on:click=move |_| s.reload.update(|n| *n += 1)>{t(l, "retry")}</button>
                    </div>
                </section>
            }
            .into_any(),
            Some(Ok(list)) => {
                let cat: HashMap<String, FestivalInfo> =
                    list.into_iter().map(|f| (f.id.clone(), f)).collect();
                let Some(f) = cat.get(&id).cloned() else {
                    return view! {
                        <section class="view">
                            <p class="state">{t(l, "fd_not_found")}</p>
                            <p><a class="btn" href="#/festivals">{t(l, "fd_all")}</a></p>
                        </section>
                    }
                    .into_any();
                };
                let kind = kind_class(&f);
                let cat = StoredValue::new_local(cat);
                let f = StoredValue::new_local(f);
                view! {
                    <section class=format!("view view-festival fd {kind}")>
                        {resource_view(s, this_year, 6, move |a| {
                            // The year after only adds dates; if it is missing or still loading the page still works.
                            match next_year.get() {
                                None => crate::components::loading_city(s, 0).into_any(),
                                Some(r) => {
                                    let b = r.ok();
                                    let l = s.lang.get();
                                    let f = f.get_value();
                                    let cat = cat.get_value();
                                    let today = s.today_iso.get();
                                    let days_b: &[DayRecord] = b.as_ref().map(|y| y.days.as_slice()).unwrap_or(&[]);
                                    let mut runs = runs_of(&a.days, &f.id, &today);
                                    if y0.get_untracked() < LAST_YEAR {
                                        runs.extend(runs_of(days_b, &f.id, &today));
                                    }
                                    runs.truncate(8);
                                    page(s, l, &f, &cat, &a.days, days_b, runs, rx, ry, tilt, untilt).into_any()
                                }
                            }
                        })}
                    </section>
                }
                .into_any()
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn page(
    s: AppState,
    l: i18n::Lang,
    f: &FestivalInfo,
    cat: &HashMap<String, FestivalInfo>,
    days_a: &[DayRecord],
    days_b: &[DayRecord],
    runs: Vec<Run>,
    rx: RwSignal<u8>,
    ry: RwSignal<u8>,
    tilt: impl Fn(web_sys::PointerEvent) + 'static,
    untilt: impl Fn(web_sys::PointerEvent) + 'static,
) -> impl IntoView {
    let next = runs.first().cloned();
    let name = fest_name(f, l);
    let tags: Vec<&'static str> = ["hindu", "gujarati", "jain", "vrat", "holiday"]
        .into_iter()
        .filter(|t| f.tags.iter().any(|x| x == t))
        .collect();
    // Description: Gujarati and English only; every other language shows the English text and says so.
    let (desc, desc_en_only) = match (l.code(), f.desc_gu.is_empty(), f.desc_en.is_empty()) {
        ("gu", false, _) => (f.desc_gu.clone(), false),
        (_, _, false) => (f.desc_en.clone(), l.code() != "en"),
        _ => (String::new(), false),
    };
    let review = l.code() == "gu" && f.needs_review;
    let city = calendar_data::city(&s.city.get_untracked())
        .map(|c| city_name(c, l))
        .unwrap_or("");

    // Festivals within ten days either side of the next date, for "Around the same time".
    let related: Vec<FestivalInfo> = next
        .as_ref()
        .map(|n| {
            let lo = add_days(&n.first.date, -10);
            let hi = add_days(&n.first.date, 10);
            let mut seen = vec![f.id.clone()];
            let mut out = Vec::new();
            for d in days_a
                .iter()
                .chain(days_b.iter())
                .filter(|d| d.date >= lo && d.date <= hi)
            {
                for id in &d.festivals {
                    if let (false, Some(x)) = (seen.contains(id), cat.get(id)) {
                        seen.push(id.clone());
                        out.push(x.clone());
                    }
                }
            }
            out.truncate(6);
            out
        })
        .unwrap_or_default();

    let eyebrow = next.as_ref().map(|n| lunar_text(l, &n.first));
    let ribbon = next.as_ref().map(|n| {
        let d = &n.first;
        view! {
            <dl class="fd-ribbon">
                <div class="hl">
                    <dt>{t(l, "fd_next")}</dt>
                    <dd>{long_date(l, &d.date)}</dd>
                </div>
                <div>
                    <dt>{t(l, "day_view")}</dt>
                    <dd>{i18n::weekday(l, d.weekday)}</dd>
                </div>
                <div>
                    <dt>{t(l, "tithi")}</dt>
                    <dd>{lunar_text(l, d)}</dd>
                </div>
                <div>
                    <dt>{t(l, "sunrise")}</dt>
                    <dd>{i18n::clock(l, d.sunrise)}</dd>
                </div>
            </dl>
        }
    });
    let open_day = next.as_ref().map(|n| {
        let date = n.first.date.clone();
        let href = format!("#/day/{date}");
        view! {
            <a class="fd-btn pri" href=href on:click=move |_| s.focus.set(date.clone())>
                {t(l, "fd_open_day")}
            </a>
        }
    });
    let lunar = eyebrow.clone().unwrap_or_default();
    let how = t(l, "fd_how_text")
        .replace("{lunar}", &lunar)
        .replace("{city}", city);

    let upcoming = if runs.is_empty() {
        view! { <p class="muted">{t(l, "fd_no_dates")}</p> }.into_any()
    } else {
        view! {
            <ul class="fd-dates">
                {runs
                    .iter()
                    .map(|r| {
                        let date = r.first.date.clone();
                        let href = format!("#/day/{date}");
                        let span = (r.days > 1).then(|| {
                            format!(
                                " – {} · {}",
                                long_date(l, &r.last_date),
                                t(l, "fd_days").replace("{n}", &i18n::number(l, r.days as i64))
                            )
                        });
                        view! {
                            <li>
                                <a
                                    href=href
                                    on:click={
                                        let date = date.clone();
                                        move |_| s.focus.set(date.clone())
                                    }
                                >
                                    <span class="fd-wd">{i18n::weekday_short(l, r.first.weekday)}</span>
                                    <span class="fd-dt">{long_date(l, &date)}{span}</span>
                                    <span class="fd-lt">{lunar_text(l, &r.first)}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        }
        .into_any()
    };

    let names = [("gu", f.name_gu.clone()), ("en", f.name_en.clone())]
        .into_iter()
        .chain(
            OTHER_LANGS
                .iter()
                .filter_map(|c| f.names.get(*c).map(|n| (*c, n.clone()))),
        )
        .map(|(code, n)| {
            let cls = if code == l.code() { "on" } else { "" };
            view! {
                <li class=cls>
                    <span class="fd-code">{code}</span>
                    <span lang=code>{n}</span>
                </li>
            }
        })
        .collect_view();

    let related_view = (!related.is_empty()).then(|| {
        view! {
            <section class="card fd-wide">
                <h2>{t(l, "fd_related")}</h2>
                <ul class="fd-rel">
                    {related
                        .iter()
                        .map(|x| {
                            let k = kind_class(x);
                            view! {
                                <li class=k>
                                    <a href=format!("#/festival/{}", x.id)>{fest_name(x, l)}</a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </section>
        }
    });

    view! {
        <header
            class="fd-hero"
            on:pointermove=tilt
            on:pointerleave=untilt
        >
            <div class="fd-bg"></div>
            <div class="fd-depth" aria-hidden="true">
                <div class=move || format!("fd-tilt rx{} ry{}", rx.get(), ry.get())>
                    <div class="fd-layer fd-back">
                        <svg class="fd-motif" viewBox="0 0 200 200">
                            <g fill="none" stroke="currentColor" stroke-width="1.2">
                                <circle cx="100" cy="100" r="18"/>
                                <circle cx="100" cy="100" r="38"/>
                                <circle cx="100" cy="100" r="62"/>
                                <circle cx="100" cy="100" r="88"/>
                                <path d="M100 12v176M12 100h176M38 38l124 124M162 38L38 162"/>
                                <g>
                                    <ellipse cx="100" cy="46" rx="7" ry="24"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(45 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(90 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(135 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(180 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(225 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(270 100 100)"/>
                                    <ellipse cx="100" cy="46" rx="7" ry="24" transform="rotate(315 100 100)"/>
                                </g>
                            </g>
                        </svg>
                    </div>
                    <div class="fd-layer fd-front">
                        <svg class="fd-diya" viewBox="0 0 300 220">
                            <defs>
                                <radialGradient id="fd-glow" cx="50%" cy="38%" r="55%">
                                    <stop offset="0" stop-color="#FFD27A" stop-opacity=".9"/>
                                    <stop offset=".5" stop-color="#F59E0B" stop-opacity=".25"/>
                                    <stop offset="1" stop-color="#F59E0B" stop-opacity="0"/>
                                </radialGradient>
                                <linearGradient id="fd-clay" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0" stop-color="#C77A3A"/>
                                    <stop offset="1" stop-color="#6B3414"/>
                                </linearGradient>
                            </defs>
                            <circle class="fd-halo" cx="150" cy="86" r="130" fill="url(#fd-glow)"/>
                            <g class="fd-flame">
                                <path d="M150 26c18 24 22 42 12 58-6 9-18 9-24 0-10-16-6-34 12-58z" fill="#FFB02E"/>
                                <path d="M150 52c8 12 10 22 5 30-3 5-9 5-12 0-5-8-1-18 7-30z" fill="#FFF3C2"/>
                            </g>
                            <path d="M60 118c0 44 38 72 90 72s90-28 90-72z" fill="url(#fd-clay)"/>
                            <path d="M60 118h180" stroke="#F0B268" stroke-width="5" stroke-linecap="round"/>
                            <ellipse cx="150" cy="198" rx="70" ry="9" fill="#000" opacity=".35"/>
                        </svg>
                    </div>
                </div>
            </div>
            <div class="fd-embers" aria-hidden="true">
                <i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i>
            </div>
            <div class="fd-scrim"></div>
            <div class="fd-copy">
                <a class="fd-crumb" href="#/festivals">{"← "}{t(l, "festival_view")}</a>
                {eyebrow.map(|e| view! { <span class="fd-eyebrow">{e}</span> })}
                <h1>{name}</h1>
                <ul class="fd-tags">
                    {tags
                        .iter()
                        .enumerate()
                        .map(|(i, k)| {
                            let k: &'static str = k;
                            view! { <li class:main=i == 0>{t(l, k)}</li> }
                        })
                        .collect_view()}
                </ul>
                <div class="fd-actions">
                    {open_day}
                    <a class="fd-btn" href="#/festivals">{t(l, "fd_all")}</a>
                </div>
            </div>
        </header>
        {ribbon}
        <div class="fd-grid">
            <section class="card">
                <h2>{t(l, "fd_about")}</h2>
                {(!desc.is_empty()).then(|| {
                    let lang = if desc_en_only { "en" } else { l.code() };
                    view! { <p lang=lang>{desc.clone()}</p> }
                })}
                {desc_en_only.then(|| view! { <p class="muted">{t(l, "fd_desc_en")}</p> })}
                {review.then(|| view! { <p class="muted">{t(l, "fd_review")}</p> })}
            </section>
            <section class="card">
                <h2>{t(l, "fd_upcoming")}</h2>
                {upcoming}
            </section>
            <section class="card">
                <h2>{t(l, "fd_how")}</h2>
                <p>{how}</p>
            </section>
            <section class="card">
                <h2>{t(l, "fd_names")}</h2>
                <ul class="fd-names">{names}</ul>
            </section>
            {related_view}
        </div>
    }
}
