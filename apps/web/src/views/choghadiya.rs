//! Choghadiya page: a dial of the whole day (sunrise at the top, going round to the next sunrise), with every
//! interval drawn at its real length, plus the same intervals as an ordered list for keyboard and screen readers.

use crate::components::{period_nav, resource_view};
use crate::state::{use_range, AppState};
use crate::util::*;
use calendar_data::muhurat::{self, Choghadiya};
use calendar_data::DayRecord;
use i18n::Lang;
use leptos::prelude::*;
use std::f64::consts::PI;

const C: f64 = 150.0;
const R_OUT: f64 = 142.0;
const R_IN: f64 = 84.0;

/// One interval on the dial: minutes since the date's local midnight (night runs past 1440).
#[derive(Clone, Copy)]
struct Slot {
    kind: Choghadiya,
    start: i32,
    end: i32,
    night: bool,
    /// Weekday (0 = Sunday) of the date the minutes are counted from.
    wd: u8,
}

fn slots_of(d: &DayRecord) -> Vec<Slot> {
    let (rise, set, next) = (
        d.sunrise as f64 / 1440.0,
        d.sunset as f64 / 1440.0,
        d.next_sunrise as f64 / 1440.0,
    );
    let mk = |night: bool| {
        move |(kind, w): (Choghadiya, muhurat::Window)| Slot {
            kind,
            start: (w.start * 1440.0).round() as i32,
            end: (w.end * 1440.0).round() as i32,
            night,
            wd: d.weekday,
        }
    };
    muhurat::day_choghadiya(d.weekday, rise, set)
        .into_iter()
        .map(mk(false))
        .chain(
            muhurat::night_choghadiya(d.weekday, set, next)
                .into_iter()
                .map(mk(true)),
        )
        .collect()
}

/// Angle in radians for minute `m` on a dial that starts at `rise` and spans `span` minutes, clockwise from the top.
fn angle(m: f64, rise: f64, span: f64) -> f64 {
    (m - rise) / span * 2.0 * PI
}

fn pt(r: f64, a: f64) -> (f64, f64) {
    (C + r * a.sin(), C - r * a.cos())
}

fn arc_path(a0: f64, a1: f64) -> String {
    let (x0, y0) = pt(R_OUT, a0);
    let (x1, y1) = pt(R_OUT, a1);
    let (x2, y2) = pt(R_IN, a1);
    let (x3, y3) = pt(R_IN, a0);
    let large = if a1 - a0 > PI { 1 } else { 0 };
    format!(
        "M{x0:.1} {y0:.1} A{R_OUT} {R_OUT} 0 {large} 1 {x1:.1} {y1:.1} L{x2:.1} {y2:.1} A{R_IN} {R_IN} 0 {large} 0 {x3:.1} {y3:.1}Z"
    )
}

fn range_text(l: Lang, s: &Slot) -> String {
    format!(
        "{} – {}",
        i18n::clock_day(l, s.start, s.wd),
        i18n::clock_day(l, s.end, s.wd)
    )
}

/// Index of the slot running at `now` (minutes since midnight of this date), if any.
fn running(slots: &[Slot], now: i32) -> Option<usize> {
    slots.iter().position(|s| now >= s.start && now < s.end)
}

#[component]
pub fn ChoghadiyaView() -> impl IntoView {
    let s = expect_context::<AppState>();
    // Yesterday as well, so that before sunrise "running now" can name the tail of last night's intervals.
    let data = use_range(s, move || add_days(&s.focus.get(), -1), 2);
    let scope = RwSignal::new(0u8); // 0 all, 1 day, 2 night
    let sel = RwSignal::new(None::<usize>);
    let tz = Memo::new(move |_| tz_of(&s.city.get()));
    let now = RwSignal::new(minutes_now_in(tz.get_untracked()));
    if let Ok(h) = leptos::leptos_dom::helpers::set_interval_with_handle(
        move || now.set(minutes_now_in(tz.get_untracked())),
        std::time::Duration::from_secs(30),
    ) {
        on_cleanup(move || h.clear());
    }
    // Catch up when the page returns from the background (timers are frozen there).
    window_event_listener_untyped("visibilitychange", move |_| {
        if let Some(z) = tz.try_get_untracked() {
            now.try_set(minutes_now_in(z));
        }
    });
    window_event_listener_untyped("pageshow", move |_| {
        if let Some(z) = tz.try_get_untracked() {
            now.try_set(minutes_now_in(z));
        }
    });
    let shift = move |n: i32| {
        let t = add_days(&s.focus.get_untracked(), n);
        if in_supported_range(&t) {
            s.go_to(&t);
            sel.set(None);
        }
    };
    view! {
        <section class="view view-cho">
            {period_nav(
                s,
                move || {
                    let l = s.lang.get();
                    let d = s.focus.get();
                    format!(
                        "{} {} {}",
                        i18n::number(l, day_of(&d) as i64),
                        i18n::gregorian_month(l, month_of(&d)),
                        i18n::number(l, year_of(&d) as i64)
                    )
                },
                "prev_day",
                "next_day",
                move || shift(-1),
                move || shift(1),
            )}
            {resource_view(s, data, 6, move |days| {
                let l = s.lang.get();
                let (Some(prev), Some(d)) = (days.first().cloned(), days.get(1).cloned()) else {
                    return ().into_any();
                };
                if d.polar.is_some() {
                    return view! { <p class="card polar-note" role="note">{t(l, "sun_polar_note")}</p> }.into_any();
                }
                let slots = slots_of(&d);
                let is_today = d.date == s.today_iso.get();
                let n = now.get();
                // Running now: today's intervals once the sun is up, yesterday's night before sunrise.
                let live = if !is_today {
                    None
                } else if n >= d.sunrise {
                    running(&slots, n).map(|i| (slots[i], i, false))
                } else {
                    let ps = slots_of(&prev);
                    running(&ps, n + 1440).map(|i| (ps[i], i, true))
                };
                let (rise, span) = (d.sunrise as f64, (d.next_sunrise - d.sunrise).max(1) as f64);
                let sel_idx = move || sel.get().or(live.filter(|x| !x.2).map(|x| x.1)).or(Some(0));
                let paths = slots
                    .iter()
                    .enumerate()
                    .map(|(i, sl)| {
                        let (a0, a1) = (angle(sl.start as f64, rise, span), angle(sl.end as f64, rise, span));
                        let good = sl.kind.is_auspicious();
                        let night = sl.night;
                        let mid = (a0 + a1) / 2.0;
                        let (tx, ty) = pt((R_OUT + R_IN) / 2.0, mid);
                        let name = i18n::choghadiya(l, sl.kind as u8);
                        let d_attr = arc_path(a0, a1);
                        let hatch = (!good).then(|| view! { <path class="seg-hatch" d=d_attr.clone()/> });
                        view! {
                            <g
                                class="seg-g"
                                class:dim=move || (scope.get() == 1 && night) || (scope.get() == 2 && !night)
                                class:sel=move || sel_idx() == Some(i)
                                on:click=move |_| sel.set(Some(i))
                            >
                                <path class=if good { "dseg good" } else { "dseg other" } d=d_attr/>
                                {hatch}
                                <text class="seg-t" x=format!("{tx:.1}") y=format!("{ty:.1}") text-anchor="middle" dominant-baseline="central">
                                    {name}
                                </text>
                            </g>
                        }
                    })
                    .collect_view();
                let sunset_a = angle(d.sunset as f64, rise, span);
                let (sx0, sy0) = pt(R_IN - 6.0, sunset_a);
                let (sx1, sy1) = pt(R_OUT + 6.0, sunset_a);
                let (rx0, ry0) = pt(R_IN - 6.0, 0.0);
                let (rx1, ry1) = pt(R_OUT + 6.0, 0.0);
                let needle = (is_today && n >= d.sunrise && n < d.next_sunrise).then(|| {
                    let (nx, ny) = pt(R_OUT - 4.0, angle(n as f64, rise, span));
                    view! { <line class="needle" x1=C x2=format!("{nx:.1}") y1=C y2=format!("{ny:.1}")/> }
                });
                let slots_for_list = slots.clone();
                let slots_for_detail = slots.clone();
                let rows = move || {
                    let l = s.lang.get();
                    slots_for_list
                        .iter()
                        .enumerate()
                        .filter(|(_, sl)| match scope.get() {
                            1 => !sl.night,
                            2 => sl.night,
                            _ => true,
                        })
                        .map(|(i, sl)| {
                            let sl = *sl;
                            let is_live = live.map(|x| !x.2 && x.1 == i).unwrap_or(false);
                            view! {
                                <li>
                                    <button
                                        class="cho-row"
                                        class:good=sl.kind.is_auspicious()
                                        class:on=move || sel_idx() == Some(i)
                                        aria-pressed=move || (sel_idx() == Some(i)).to_string()
                                        on:click=move |_| sel.set(Some(i))
                                    >
                                        <span class="cho-name">
                                            {i18n::choghadiya(l, sl.kind as u8)}
                                            {sl.kind.is_auspicious().then(|| view! { <span class="cho-tag">{t(l, "cho_good")}</span> })}
                                            {is_live.then(|| view! { <span class="cho-now">{t(l, "now")}</span> })}
                                        </span>
                                        <span class="cho-time">{range_text(l, &sl)}</span>
                                        <span class="cho-len">
                                            {format!("{} {}", i18n::number(l, (sl.end - sl.start) as i64), t(l, "unit_min"))}
                                        </span>
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()
                };
                let detail = move || {
                    let l = s.lang.get();
                    let i = sel_idx().unwrap_or(0).min(slots_for_detail.len().saturating_sub(1));
                    let sl = slots_for_detail[i];
                    view! {
                        <p class="cho-big">
                            <a class="learn-link" href=cho_learn_href(l, Some(sl.kind as u8))>{i18n::choghadiya(l, sl.kind as u8)}</a>
                        </p>
                        <p class="cho-sub">{range_text(l, &sl)}</p>
                        <p class="cho-sub">
                            {if sl.night { ui_t(l, "choghadiya_night") } else { ui_t(l, "choghadiya_day") }}
                            " · "
                            {if sl.kind.is_auspicious() { t(l, "cho_good") } else { t(l, "cho_other") }}
                        </p>
                        <p class="cho-sub">
                            <a class="learn-link" href=cho_learn_href(l, Some(sl.kind as u8))>{t(l, "cho_learn")}</a>
                        </p>
                    }
                };
                let live_text = move || {
                    let l = s.lang.get();
                    live.map(|(sl, _, _)| {
                        format!(
                            "{}: {} {}",
                            t(l, "cho_now"),
                            i18n::choghadiya(l, sl.kind as u8),
                            range_text(l, &sl)
                        )
                    })
                };
                view! {
                    <div class="cho-layout">
                        <div class="cho-dial card">
                            <svg viewBox="0 0 300 300" class="dial" aria-hidden="true" focusable="false">
                                <defs>
                                    <pattern id="kc-hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                                        <rect width="1.6" height="6" class="hatch-line"/>
                                    </pattern>
                                </defs>
                                {paths}
                                <line class="tick" x1=format!("{rx0:.1}") y1=format!("{ry0:.1}") x2=format!("{rx1:.1}") y2=format!("{ry1:.1}")/>
                                <line class="tick" x1=format!("{sx0:.1}") y1=format!("{sy0:.1}") x2=format!("{sx1:.1}") y2=format!("{sy1:.1}")/>
                                {needle}
                                <circle class="hub" cx=C cy=C r="5"/>
                                <text class="dial-c" x=C y="174" text-anchor="middle">{move || t(s.lang.get(), "sunrise")}</text>
                                <text class="dial-c big" x=C y="196" text-anchor="middle">{i18n::clock(l, d.sunrise)}</text>
                            </svg>
                            <p class="muted dial-note">
                                {move || t(s.lang.get(), "cho_note")}" "
                                <a class="learn-link" href=move || cho_learn_href(s.lang.get(), None)>{move || t(s.lang.get(), "cho_learn")}</a>
                            </p>
                        </div>
                        <div class="cho-side">
                            <div class="seg-toggle" role="group" aria-label=move || t(s.lang.get(), "choghadiya_day")>
                                {[(0u8, "cho_all"), (1, "cho_day_btn"), (2, "cho_night_btn")]
                                    .into_iter()
                                    .map(|(v, key)| {
                                        view! {
                                            <button class="seg" aria-pressed=move || (scope.get() == v).to_string() on:click=move |_| scope.set(v)>
                                                {move || t(s.lang.get(), key)}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            {move || live_text().map(|x| view! { <p class="cho-live" role="status">{x}</p> })}
                            <section class="card cho-sel" aria-live="polite">
                                <h4>{move || t(s.lang.get(), "cho_selected")}</h4>
                                {detail}
                            </section>
                            <section class="card">
                                <h4>{move || t(s.lang.get(), "cho_table")}</h4>
                                <ul class="plain cho-list">{rows}</ul>
                            </section>
                        </div>
                    </div>
                }
                .into_any()
            })}
        </section>
    }
}

fn ui_t(l: Lang, key: &'static str) -> &'static str {
    i18n::ui(l, key)
}
