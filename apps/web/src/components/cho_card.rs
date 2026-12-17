//! Choghadiya as a card: a ring of eight equal intervals (coloured by kind, labelled) beside a time table, with a
//! sun (day) or moon (night) icon. Used on Today, the day page and the day panel.

use super::intro::icon;
use crate::util::*;
use calendar_data::muhurat::{Choghadiya, Window};
use i18n::Lang;
use leptos::prelude::*;
use std::f64::consts::PI;

fn kind_class(k: Choghadiya) -> &'static str {
    match k {
        Choghadiya::Amrit => "k-amrit",
        Choghadiya::Shubh => "k-shubh",
        Choghadiya::Labh => "k-labh",
        Choghadiya::Chal => "k-chal",
        Choghadiya::Rog => "k-rog",
        Choghadiya::Kaal => "k-kaal",
        Choghadiya::Udveg => "k-udveg",
    }
}

fn arc(cx: f64, cy: f64, r: f64, a: f64) -> (f64, f64) {
    (cx + r * a.cos(), cy + r * a.sin())
}

fn clock_min(w: f64) -> i32 {
    (w * 1440.0).round() as i32
}

pub fn cho_card(l: Lang, slots: Vec<(Choghadiya, Window)>, night: bool) -> impl IntoView {
    let n = slots.len().max(1) as f64;
    let (cx, cy, ro, ri) = (120.0, 120.0, 112.0, 64.0);
    let start = slots.first().map(|(_, w)| w.start).unwrap_or(0.0);
    let end = slots.last().map(|(_, w)| w.end).unwrap_or(0.0);
    let span = format!(
        "{} – {}",
        i18n::clock(l, clock_min(start)),
        i18n::clock(l, clock_min(end))
    );
    let segs = slots
        .iter()
        .enumerate()
        .map(|(i, (k, _))| {
            // Start at the top and run clockwise, one equal step per interval.
            let a0 = -PI / 2.0 + 2.0 * PI * (i as f64) / n;
            let a1 = -PI / 2.0 + 2.0 * PI * ((i + 1) as f64) / n;
            let (x0, y0) = arc(cx, cy, ro, a0);
            let (x1, y1) = arc(cx, cy, ro, a1);
            let (x2, y2) = arc(cx, cy, ri, a1);
            let (x3, y3) = arc(cx, cy, ri, a0);
            let d = format!(
                "M{x0:.1} {y0:.1}A{ro} {ro} 0 0 1 {x1:.1} {y1:.1}L{x2:.1} {y2:.1}A{ri} {ri} 0 0 0 {x3:.1} {y3:.1}Z"
            );
            let (tx, ty) = arc(cx, cy, (ro + ri) / 2.0, (a0 + a1) / 2.0);
            view! {
                <path class=format!("cs {}", kind_class(*k)) d=d/>
                <a href=crate::util::cho_learn_href(l, Some(*k as u8)) class="cl-link" aria-label=i18n::choghadiya(l, *k as u8)>
                    <text class="cl" x=format!("{tx:.1}") y=format!("{ty:.1}") text-anchor="middle" dominant-baseline="central">
                        {i18n::choghadiya(l, *k as u8)}
                    </text>
                </a>
            }
        })
        .collect_view();
    let rows = slots
        .iter()
        .map(|(k, w)| {
            view! {
                <li class="cr">
                    <span class="ct">
                        {format!("{} – {}", i18n::clock(l, clock_min(w.start)), i18n::clock(l, clock_min(w.end)))}
                    </span>
                    <span class="cn"><i class=format!("cd {}", kind_class(*k))></i><a class="learn-link" href=crate::util::cho_learn_href(l, Some(*k as u8))>{i18n::choghadiya(l, *k as u8)}</a></span>
                </li>
            }
        })
        .collect_view();
    let title = if night {
        "choghadiya_night"
    } else {
        "choghadiya_day"
    };
    let mid = if night {
        t(l, "cho_night_btn")
    } else {
        t(l, "cho_day_btn")
    };
    view! {
        <section class=if night { "card cho-card night" } else { "card cho-card" }>
            <div class="cho-head">
                <span class="cho-ico">{icon(if night { "moon" } else { "sun" })}</span>
                <h4>{bi_ui(l, title)}</h4>
                <span class="cho-span">{span}</span>
                <a class="learn-link cho-learn" href=crate::util::cho_learn_href(l, None)>{t(l, "cho_learn")}</a>
            </div>
            <div class="cho-body">
                <svg class="cho-ring" viewBox="0 0 240 240" role="img" aria-label=t(l, "cho_wheel")>
                    {segs}
                    <g transform="translate(120 100) scale(1.6) translate(-12 -12)" class="cho-mid-ico">{icon_paths(night)}</g>
                    <text class="cho-mid" x="120" y="150" text-anchor="middle">{mid}</text>
                </svg>
                <ul class="plain cho-table">{rows}</ul>
            </div>
        </section>
    }
}

/// Bilingual heading for keys that live in the main table (`ui`) rather than the web table.
fn bi_ui(l: Lang, key: &'static str) -> String {
    let other = super::intro::other(l);
    format!("{} · {}", i18n::ui(l, key), i18n::ui(other, key))
}

fn icon_paths(night: bool) -> impl IntoView {
    let d = if night {
        "M17 15A7 7 0 0 1 9 5a8 8 0 1 0 8 10z"
    } else {
        "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"
    };
    view! { <path d=d/> }
}
