//! The home-page sky: a decorative, schematic scene whose light follows the *selected city's* local time
//! (dawn, day, dusk, night) and whose scenery follows the place (temple landscape for India, skyline plus
//! mandir elsewhere). Sunrise and sunset come from the day record; the sun and moon positions are
//! schematic progress along an arc (labelled as such), and the moon's shape is derived from the tithi.
//! Motion is CSS only (transform and opacity), paused off screen and removed by `prefers-reduced-motion`.

use super::sky_art as art;
use crate::state::AppState;
use crate::util::*;
use calendar_data::DayRecord;
use leptos::prelude::*;
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl Phase {
    pub fn slug(self) -> &'static str {
        match self {
            Phase::Dawn => "dawn",
            Phase::Day => "day",
            Phase::Dusk => "dusk",
            Phase::Night => "night",
        }
    }
    pub fn label_key(self) -> &'static str {
        match self {
            Phase::Dawn => "sky_dawn",
            Phase::Day => "sky_day",
            Phase::Dusk => "sky_dusk",
            Phase::Night => "sky_night",
        }
    }
}

/// Twilight band either side of sunrise and sunset, in minutes.
const TWILIGHT: i32 = 60;
const SUN_X0: f64 = 560.0;
const SUN_SPAN: f64 = 500.0;
const HORIZON: f64 = 336.0;
const SUN_ARC: f64 = 140.0;
const MOON_ARC: f64 = 130.0;

/// Phase of the day at `now` (minutes since local midnight) from the day's sunrise and sunset. In polar
/// conditions the record's sunrise and sunset are nominal, so the scene stays in day or night.
pub fn phase_at(now: i32, sunrise: i32, sunset: i32, polar: Option<&str>) -> Phase {
    match polar {
        Some("midnight_sun") => return Phase::Day,
        Some(_) => return Phase::Night,
        None => {}
    }
    if now >= sunrise - TWILIGHT && now < sunrise + TWILIGHT {
        Phase::Dawn
    } else if now >= sunrise + TWILIGHT && now < sunset - TWILIGHT {
        Phase::Day
    } else if now >= sunset - TWILIGHT && now < sunset + TWILIGHT {
        Phase::Dusk
    } else {
        Phase::Night
    }
}

/// Sun position: progress `p` is 0 at sunrise and 1 at sunset (negative or above 1 puts it below the horizon).
pub fn sun_pos(now: i32, sunrise: i32, sunset: i32) -> (f64, f64) {
    let span = (sunset - sunrise).max(1) as f64;
    let p = ((now - sunrise) as f64 / span).clamp(-0.4, 1.4);
    (SUN_X0 + SUN_SPAN * p, HORIZON - SUN_ARC * (PI * p).sin())
}

/// Schematic moon position across the night between sunset and the next sunrise.
pub fn moon_pos(now: i32, sunset: i32, next_sunrise: i32) -> (f64, f64) {
    let t = if now >= sunset { now } else { now + 1440 };
    let span = (next_sunrise - sunset).max(1) as f64;
    let q = ((t - sunset) as f64 / span).clamp(0.0, 1.0);
    (SUN_X0 + SUN_SPAN * q, HORIZON - MOON_ARC * (PI * q).sin())
}

/// Sun-moon elongation in degrees, from the tithi (1..=30) at its midpoint, so within 6 degrees of the engine.
pub fn elongation(tithi: u8) -> f64 {
    (tithi as f64 - 0.5) * 12.0
}

/// Path of the lit part of the Moon for radius `r`, centred on the origin, as seen from the northern hemisphere.
pub fn moon_lit_path(elong_deg: f64, r: f64) -> String {
    let e = elong_deg.rem_euclid(360.0);
    let c = e.to_radians().cos();
    let rx = r * c.abs();
    let waxing = e <= 180.0;
    let (half, term) = match (waxing, c > 0.0) {
        (true, true) => (1, 0),
        (true, false) => (1, 1),
        (false, true) => (0, 1),
        (false, false) => (0, 0),
    };
    format!(
        "M0 {} A{r} {r} 0 0 {half} 0 {r} A{rx:.2} {r} 0 0 {term} 0 {}Z",
        -r, -r
    )
}

/// Temple landscape for India, skyline plus mandir for diaspora cities.
pub fn is_india(group: &str) -> bool {
    matches!(group, "gujarat" | "maharashtra" | "india")
}

#[component]
pub fn Sky(day: DayRecord) -> impl IntoView {
    let s = expect_context::<AppState>();
    let city = calendar_data::city(&s.city.get_untracked());
    let tz = city.map(|c| c.tz).unwrap_or("Asia/Kolkata");
    let india = city.map(|c| is_india(c.group)).unwrap_or(true);
    let south = city.map(|c| c.latitude < 0.0).unwrap_or(false);
    let city_label = city
        .map(|c| city_name(c, s.lang.get_untracked()))
        .unwrap_or("");

    let now = RwSignal::new(minutes_now_in(tz));
    if let Ok(h) = leptos::leptos_dom::helpers::set_interval_with_handle(
        move || now.set(minutes_now_in(tz)),
        std::time::Duration::from_secs(30),
    ) {
        on_cleanup(move || h.clear());
    }
    // Timers are throttled or frozen while the page is in the background, so catch up the moment it returns.
    window_event_listener_untyped("visibilitychange", move |_| {
        now.try_set(minutes_now_in(tz));
    });
    window_event_listener_untyped("pageshow", move |_| {
        now.try_set(minutes_now_in(tz));
    });

    // Pause the animations while the scene is off screen or the tab is hidden.
    let node = NodeRef::<leptos::html::Div>::new();
    let live = RwSignal::new(true);
    let check = move || {
        let hidden = web_sys::window()
            .and_then(|w| w.document())
            .map(|d| d.hidden())
            .unwrap_or(false);
        let on_screen = node
            .try_get_untracked()
            .flatten()
            .map(|el| {
                let r = el.get_bounding_client_rect();
                let vh = web_sys::window()
                    .and_then(|w| w.inner_height().ok())
                    .and_then(|v| v.as_f64())
                    .unwrap_or(800.0);
                r.bottom() > 0.0 && r.top() < vh
            })
            .unwrap_or(true);
        live.try_set(on_screen && !hidden);
    };
    window_event_listener(leptos::ev::scroll, move |_| check());
    window_event_listener_untyped("visibilitychange", move |_| check());

    let (sr, ss, nsr) = (day.sunrise, day.sunset, day.next_sunrise);
    let polar = day.polar.clone();
    let phase = Memo::new(move |_| phase_at(now.get(), sr, ss, polar.as_deref()));
    let sun_tf = move || {
        let (x, y) = sun_pos(now.get(), sr, ss);
        format!("translate({x:.1} {y:.1})")
    };
    let moon_tf = move || {
        let (x, y) = moon_pos(now.get(), ss, nsr);
        let flip = if south { " scale(-1 1)" } else { "" };
        format!("translate({x:.1} {y:.1}){flip}")
    };
    let lit = moon_lit_path(elongation(day.tithi.index), 30.0);
    let stars = art::stars();
    let ridges = if india {
        art::RIDGES_HILLS
    } else {
        art::RIDGES_CITY
    };
    // The mandir sits on the middle ridge; abroad it is smaller and stands beside the skyline.
    let temple_tf = if india {
        "translate(1050 348) scale(.72) translate(-1050 -348)"
    } else {
        "translate(1090 348) scale(.58) translate(-1050 -348)"
    };

    view! {
        <div class="sky" node_ref=node class:paused=move || !live.get() data-phase=move || phase.get().slug()
            data-scene=if india { "hills" } else { "city" } aria-hidden="true" title=move || t(s.lang.get(), "sky_note")>
            <svg class="sky-svg" viewBox="0 0 1200 420" preserveAspectRatio="xMaxYMax slice" focusable="false">
                <defs inner_html=art::DEFS></defs>
                <rect class="sky-l sky-dawn" width="1200" height="420" fill="url(#kc-sky-dawn)"/>
                <rect class="sky-l sky-day" width="1200" height="420" fill="url(#kc-sky-day)"/>
                <rect class="sky-l sky-dusk" width="1200" height="420" fill="url(#kc-sky-dusk)"/>
                <rect class="sky-l sky-night" width="1200" height="420" fill="url(#kc-sky-night)"/>
                <g class="stars" inner_html=stars></g>
                <g class="body sun-body" transform=sun_tf>
                    <circle class="sun-glow" r="150" fill="url(#kc-glow)"/>
                    <circle class="sun" r="42"/>
                </g>
                <g class="body moon-body" transform=moon_tf>
                    <circle r="110" fill="url(#kc-moonglow)"/>
                    <circle class="moon-dark" r="30"/>
                    <path class="moon-lit" d=lit/>
                </g>
                <g class="clouds">
                    <g class="cloud c1"><g transform="translate(220 188)" inner_html=art::CLOUD></g></g>
                    <g class="cloud c2"><g transform="translate(660 168)" inner_html=art::CLOUD></g></g>
                    <g class="cloud c3"><g transform="translate(960 214) scale(.8)" inner_html=art::CLOUD></g></g>
                </g>
                <g class="birds">
                    <path class="bird b1" d="M0 0 q6 -7 12 0 q6 -7 12 0"/>
                    <path class="bird b2" d="M0 0 q5 -6 10 0 q5 -6 10 0"/>
                </g>
                <g inner_html=ridges></g>
                <g transform=temple_tf inner_html=art::TEMPLE></g>
                <g inner_html=art::TREES></g>
            </svg>
            <span class="sky-tag">
                <span class="sky-pin" aria-hidden="true"></span>
                {city_label}
                " · "
                {move || t(s.lang.get(), phase.get().label_key())}
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ahmedabad-like day: sunrise 07:13, sunset 17:57 (minutes since midnight).
    const SR: i32 = 433;
    const SS: i32 = 1077;

    #[test]
    fn phases_follow_sunrise_and_sunset() {
        assert_eq!(phase_at(0, SR, SS, None), Phase::Night);
        assert_eq!(phase_at(SR - 59, SR, SS, None), Phase::Dawn);
        assert_eq!(phase_at(SR + 59, SR, SS, None), Phase::Dawn);
        assert_eq!(phase_at(720, SR, SS, None), Phase::Day);
        assert_eq!(phase_at(SS - 60, SR, SS, None), Phase::Dusk);
        assert_eq!(phase_at(SS + 59, SR, SS, None), Phase::Dusk);
        assert_eq!(phase_at(SS + 60, SR, SS, None), Phase::Night);
        assert_eq!(phase_at(1439, SR, SS, None), Phase::Night);
    }

    #[test]
    fn polar_days_stay_put() {
        assert_eq!(phase_at(0, 360, 1080, Some("midnight_sun")), Phase::Day);
        assert_eq!(phase_at(720, 360, 1080, Some("polar_night")), Phase::Night);
    }

    #[test]
    fn sun_rises_peaks_and_sets_on_the_arc() {
        let (x0, y0) = sun_pos(SR, SR, SS);
        let (xm, ym) = sun_pos((SR + SS) / 2, SR, SS);
        let (x1, y1) = sun_pos(SS, SR, SS);
        assert!((x0 - SUN_X0).abs() < 1e-6 && (y0 - HORIZON).abs() < 1e-6);
        assert!((x1 - (SUN_X0 + SUN_SPAN)).abs() < 1e-6 && (y1 - HORIZON).abs() < 1e-6);
        assert!((xm - (SUN_X0 + SUN_SPAN / 2.0)).abs() < 1.0 && ym < HORIZON - 130.0);
        // Before sunrise it is below the horizon.
        assert!(sun_pos(SR - 30, SR, SS).1 > HORIZON);
    }

    #[test]
    fn moon_crosses_the_night_including_after_midnight() {
        let nsr = 1440 + SR;
        let early = moon_pos(SS + 10, SS, nsr);
        let late = moon_pos(60, SS, nsr);
        assert!(early.0 < late.0);
        assert!(late.0 < SUN_X0 + SUN_SPAN);
    }

    #[test]
    fn moon_shape_tracks_the_tithi() {
        // Amavasya (30) is almost entirely dark; Purnima (15) is full: the lit path is a full disc.
        assert!(elongation(15) > 160.0 && elongation(15) < 200.0);
        let full = moon_lit_path(180.0, 30.0);
        assert!(full.contains("A30.00 30 0 0 1 0 -30Z"), "{full}");
        let new = moon_lit_path(0.0, 30.0);
        assert!(new.contains("A30.00 30 0 0 0 0 -30Z"), "{new}");
        // Waxing lights the right side, waning the left.
        assert!(moon_lit_path(90.0, 30.0).starts_with("M0 -30 A30 30 0 0 1 0 30"));
        assert!(moon_lit_path(270.0, 30.0).starts_with("M0 -30 A30 30 0 0 0 0 30"));
    }

    #[test]
    fn india_groups_get_the_temple_landscape() {
        assert!(is_india("gujarat") && is_india("maharashtra") && is_india("india"));
        assert!(!is_india("africa") && !is_india("uk"));
    }
}
