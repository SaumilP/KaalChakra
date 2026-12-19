//! KaalChakra web app: a Gujarati-first Panchang calendar. Client-side rendered with Leptos; all
//! data comes from the static JSON API (`/api/v1/...`) written by the `gen` crate.

mod components;
mod state;
mod util;
mod views;

use components::banners::Banners;
use components::city_picker::CityPicker;
use components::footer::Footer;
use components::panel::{view_has_panel, DayPanel};
use components::share::ShareDialog;
use components::topbar::{TabBar, TopBar};
use i18n::Lang;
use leptos::prelude::*;
use state::{apply_route, route_string, AppState, View};
use util::*;
use views::choghadiya::ChoghadiyaView;
use views::day::DayView;
use views::explore::ExploreView;
use views::festival::FestivalView;
use views::festivals::FestivalsView;
use views::month::MonthView;
use views::moon::MoonView;
use views::nakshatra::NakshatraView;
use views::search::SearchView;
use views::settings::SettingsView;
use views::today::TodayView;
use views::week::WeekView;
use views::year::YearView;

const WIDE_QUERY: &str = "(min-width: 1100px)";

fn measure_wide() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media(WIDE_QUERY).ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// True inside the desktop app (Tauri serves the page from `tauri://localhost`, or `http(s)://tauri.localhost` on
/// Windows). Its data is bundled, so being offline never matters there; a Flatpak without network access even reports
/// `navigator.onLine == false` all the time.
fn is_bundled_app() -> bool {
    web_sys::window()
        .map(|w| w.location())
        .map(|l| {
            l.protocol().unwrap_or_default() == "tauri:"
                || l.hostname().unwrap_or_default() == "tauri.localhost"
        })
        .unwrap_or(false)
}

#[component]
fn App() -> impl IntoView {
    let s = AppState::new();
    provide_context(s);

    // Initial route from the URL hash, then keep the hash in step with the app state.
    if let Some(h) = web_sys::window().and_then(|w| w.location().hash().ok()) {
        apply_route(&s, &h);
    }
    window_event_listener_untyped("hashchange", move |_| {
        if let Some(h) = web_sys::window().and_then(|w| w.location().hash().ok()) {
            apply_route(&s, &h);
            s.selected.set(None);
        }
    });
    Effect::new(move |_| {
        let route = route_string(&s);
        if let Some(w) = web_sys::window() {
            if w.location().hash().ok().as_deref() != Some(route.as_str()) {
                if let Ok(h) = w.history() {
                    let _ =
                        h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&route));
                }
            }
        }
    });

    // Opening another page starts at its top, so a menu tap from the footer area does not leave the reader at the bottom.
    Effect::new(move |prev: Option<()>| {
        s.view.track();
        if prev.is_some() {
            if let Some(w) = web_sys::window() {
                w.scroll_to_with_x_and_y(0.0, 0.0);
            }
        }
    });

    // Preferences: only the language and the city are stored.
    Effect::new(move |_| save_pref("kc_lang", s.lang.get().code()));
    Effect::new(move |_| save_pref("kc_city", &s.city.get()));
    // Appearance: `auto` follows the device and is not stored; only an explicit choice is saved.
    for (key, sig, attr) in [
        ("kc_theme", s.theme, "data-theme"),
        ("kc_motion", s.motion, "data-motion"),
        ("kc_text", s.text, "data-text"),
        ("kc_sun", s.sun, "data-sun"),
        ("kc_profile", s.profile, "data-profile"),
    ] {
        Effect::new(move |_| {
            let v = sig.get();
            if v == "auto" {
                remove_pref(key);
            } else {
                save_pref(key, &v);
            }
            if let Some(d) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.document_element())
            {
                if v == "auto" {
                    let _ = d.remove_attribute(attr);
                } else {
                    let _ = d.set_attribute(attr, &v);
                }
            }
        });
    }
    // Digits: `auto` follows the language. Changing the choice re-renders every view by nudging the language signal.
    Effect::new(move |prev: Option<()>| {
        let ascii = s.digits.get() == "ascii";
        if ascii {
            save_pref("kc_digits", "ascii");
        } else {
            remove_pref("kc_digits");
        }
        i18n::set_ascii_digits(ascii);
        if prev.is_some() {
            s.lang.set(s.lang.get_untracked());
        }
    });
    Effect::new(move |_| {
        if let Some(d) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            let _ = d.set_attribute("lang", s.lang.get().code());
        }
    });

    // Environment: screen width, connectivity, install prompt.
    s.wide.set(measure_wide());
    window_event_listener(leptos::ev::resize, move |_| s.wide.set(measure_wide()));
    if !is_bundled_app() {
        s.online.set(
            web_sys::window()
                .map(|w| w.navigator().on_line())
                .unwrap_or(true),
        );
        window_event_listener(leptos::ev::online, move |_| s.online.set(true));
        window_event_listener(leptos::ev::offline, move |_| s.online.set(false));
    }
    window_event_listener_untyped("beforeinstallprompt", move |e| {
        e.prevent_default();
        if let Some(w) = web_sys::window() {
            let _ = js_sys::Reflect::set(&w, &"__kc_install".into(), &e);
        }
        s.can_install.set(true);
    });
    window_event_listener_untyped("appinstalled", move |_| s.can_install.set(false));

    let page = move || match s.view.get() {
        View::Today => view! { <TodayView/> }.into_any(),
        View::Month => view! { <MonthView/> }.into_any(),
        View::Week => view! { <WeekView/> }.into_any(),
        View::Year => view! { <YearView/> }.into_any(),
        View::Festivals => view! { <FestivalsView/> }.into_any(),
        View::Festival => view! { <FestivalView/> }.into_any(),
        View::Day => view! { <DayView/> }.into_any(),
        View::Explore => view! { <ExploreView/> }.into_any(),
        View::Choghadiya => view! { <ChoghadiyaView/> }.into_any(),
        View::Moon => view! { <MoonView/> }.into_any(),
        View::Nakshatra => view! { <NakshatraView/> }.into_any(),
        View::Search => view! { <SearchView/> }.into_any(),
        View::Settings => view! { <SettingsView/> }.into_any(),
    };

    view! {
        <a class="skip" href="#main">{move || t(s.lang.get(), "skip")}</a>
        <TopBar/>
        <Banners/>
        <div class="layout" class:with-panel=move || view_has_panel(s.view.get())>
            <main id="main" tabindex="-1">{page}</main>
            <DayPanel/>
        </div>
        <Footer/>
        <TabBar/>
        <CityPicker/>
        <ShareDialog/>
        <p class="sr" aria-live="polite" role="status">{move || s.announce.get()}</p>
    }
}

/// After a panic the reactive graph is dead and the page just sits there. Log it, then offer a one-tap reload.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        if doc.get_element_by_id("crash").is_some() {
            return;
        }
        let lang = Lang::from_code(&load_pref("kc_lang").unwrap_or_default());
        if let (Some(body), Ok(a)) = (doc.body(), doc.create_element("a")) {
            let _ = a.set_attribute("id", "crash");
            let _ = a.set_attribute("class", "crash");
            let _ = a.set_attribute("role", "alert");
            let _ = a.set_attribute("href", "");
            a.set_text_content(Some(i18n::ui(lang, "crashed")));
            let _ = body.append_child(&a);
        }
    }));
}

fn main() {
    install_panic_hook();
    leptos::mount::mount_to_body(App);
}
