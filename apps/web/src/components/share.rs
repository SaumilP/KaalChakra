//! Share bar: send a day's panchang to WhatsApp, Telegram, Facebook or X, copy the link, or use the phone's own
//! share sheet. The link points at a static preview page (`/s/<city>/<date>`, made by `crates/gen`) whose Open
//! Graph tags show the day's 1200x630 card, so the message looks good wherever it lands. Nothing is sent
//! anywhere until a button is pressed, and the buttons are plain links (no third-party scripts or widgets).

use crate::components::intro::icon;
use crate::components::visible;
use crate::components::{focus_id, resource_view};
use crate::state::{use_range, AppState, View};
use crate::util::*;
use calendar_data::DayRecord;
use i18n::Lang;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

/// Cities that have preview pages and cards (keep in step with `DEFAULT_SHARE_CITIES` in `crates/gen`).
const SHARE_CITIES: [&str; 4] = ["ahmedabad", "vadodara", "surat", "rajkot"];
/// Days of preview pages published from the day of the build (keep in step with `DEFAULT_SHARE_DAYS`).
const SHARE_DAYS: i32 = 90;

fn origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}

/// The card image path for this city, date and language, when one is published.
fn card_path(s: AppState, date: &str, l: Lang) -> Option<String> {
    let city = s.city.get_untracked();
    let today = s.today_iso.get_untracked();
    let ok = SHARE_CITIES.contains(&city.as_str())
        && date >= today.as_str()
        && date < add_days(&today, SHARE_DAYS).as_str();
    ok.then(|| {
        format!(
            "/share/{city}/{date}{}.png",
            if l == Lang::Gu { "" } else { ".en" }
        )
    })
}

/// The link to share: the preview page when the day has a card, otherwise the app on that day.
pub fn share_url(s: AppState, date: &str, l: Lang) -> String {
    let o = origin();
    match card_path(s, date, l) {
        Some(_) => format!(
            "{o}/s/{}{}/{date}",
            if l == Lang::Gu { "" } else { "en/" },
            s.city.get_untracked()
        ),
        None => format!("{o}/#/day/{date}"),
    }
}

/// The message text (without the link): date, tithi and festivals in the reader's language.
fn share_text(s: AppState, d: &DayRecord, l: Lang) -> String {
    let sl = if l == Lang::Gu { Lang::Gu } else { Lang::En };
    let when = format!(
        "{}, {} {} {}",
        i18n::weekday(sl, d.weekday),
        i18n::number(sl, day_of(&d.date) as i64),
        i18n::gregorian_month(sl, month_of(&d.date)),
        i18n::number(sl, year_of(&d.date) as i64)
    );
    let tithi = format!(
        "{} {}",
        i18n::paksha(sl, d.paksha == 0),
        i18n::tithi(sl, d.tithi.index)
    );
    let mut out = format!(
        "🪔 {} · {when}\n{tithi} · {}",
        if sl == Lang::Gu {
            "કાળચક્ર પંચાંગ"
        } else {
            "KaalChakra Panchang"
        },
        i18n::month(sl, d.month, d.adhik)
    );
    let fests = visible(d, &s.cat(), s.filters.get_untracked());
    if !fests.is_empty() {
        let names: Vec<&str> = fests
            .iter()
            .take(3)
            .map(|f| {
                if sl == Lang::Gu {
                    f.name_gu.as_str()
                } else {
                    f.name_en.as_str()
                }
            })
            .collect();
        out += &format!("\n✨ {}", names.join(", "));
    }
    out
}

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).into()
}

/// Open the device's own share sheet when there is one. Returns false when it is missing.
fn native_share(title: &str, text: &str, url: &str) -> bool {
    let Some(nav) = web_sys::window().map(|w| w.navigator()) else {
        return false;
    };
    let nav: JsValue = nav.into();
    let Ok(f) = js_sys::Reflect::get(&nav, &"share".into()) else {
        return false;
    };
    let Some(f) = f.dyn_ref::<js_sys::Function>() else {
        return false;
    };
    let o = js_sys::Object::new();
    for (k, v) in [("title", title), ("text", text), ("url", url)] {
        let _ = js_sys::Reflect::set(&o, &k.into(), &v.into());
    }
    // A cancelled share sheet rejects the promise; that is not an error worth showing.
    let _ = f.call1(&nav, &o);
    true
}

fn copy_text(text: &str) -> bool {
    let Some(nav) = web_sys::window().map(|w| JsValue::from(w.navigator())) else {
        return false;
    };
    let Ok(clip) = js_sys::Reflect::get(&nav, &"clipboard".into()) else {
        return false;
    };
    if clip.is_undefined() || clip.is_null() {
        return false;
    }
    let Ok(f) = js_sys::Reflect::get(&clip, &"writeText".into()) else {
        return false;
    };
    match f.dyn_ref::<js_sys::Function>() {
        Some(f) => f.call1(&clip, &text.into()).is_ok(),
        None => false,
    }
}

fn can_native_share() -> bool {
    web_sys::window()
        .map(|w| JsValue::from(w.navigator()))
        .and_then(|n| js_sys::Reflect::get(&n, &"share".into()).ok())
        .is_some_and(|f| f.is_function())
}

/// The share card for one day: a preview of the image people will receive, and the buttons.
fn share_bar(s: AppState, d: &DayRecord) -> impl IntoView {
    let l = s.lang.get();
    let sl = if l == Lang::Gu { Lang::Gu } else { Lang::En };
    let url = share_url(s, &d.date, l);
    let text = share_text(s, d, l);
    let message = format!("{text}\n{url}");
    let title = if sl == Lang::Gu {
        "કાળચક્ર પંચાંગ"
    } else {
        "KaalChakra Panchang"
    };
    let wa = format!("https://wa.me/?text={}", enc(&message));
    let tg = format!(
        "https://t.me/share/url?url={}&text={}",
        enc(&url),
        enc(&text)
    );
    let fb = format!("https://www.facebook.com/sharer/sharer.php?u={}", enc(&url));
    let x = format!(
        "https://twitter.com/intent/tweet?text={}&url={}",
        enc(&text),
        enc(&url)
    );
    let preview = card_path(s, &d.date, l);
    let broken = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let native = can_native_share();
    let on_native = {
        let (text, url) = (text.clone(), url.clone());
        move |_| {
            native_share(title, &text, &url);
        }
    };
    let on_copy = {
        let url = url.clone();
        move |_| {
            if copy_text(&url) {
                copied.set(true);
            }
        }
    };
    let link = |href: String, cls: &'static str, label: &'static str, glyph: &'static str| {
        view! {
            <a class=format!("sh-btn {cls}") href=href target="_blank" rel="noopener noreferrer">
                <span class="sh-g" aria-hidden="true">{glyph}</span>
                <span>{label}</span>
            </a>
        }
    };
    view! {
        <section class="card share-card" aria-label=t(l, "share")>
            {preview.map(|p| view! {
                <img class="sh-img" src=p alt="" width="1200" height="630" loading="lazy"
                    class:hide=move || broken.get() on:error=move |_| broken.set(true)/>
            })}
            <div class="sh-body">
                <h4>{t(l, "share")}</h4>
                <p class="sh-lead">{t(l, "share_lead")}</p>
                <div class="sh-row">
                    {native.then(|| view! {
                        <button class="sh-btn sh-native" on:click=on_native.clone()>
                            <span class="sh-ico">{icon("share")}</span>
                            <span>{t(l, "share")}</span>
                        </button>
                    })}
                    {link(wa, "wa", "WhatsApp", "W")}
                    {link(tg, "tg", "Telegram", "T")}
                    {link(fb, "fb", "Facebook", "f")}
                    {link(x, "x", "X", "𝕏")}
                    <button class="sh-btn sh-copy" on:click=on_copy>
                        <span class="sh-ico">{icon("link")}</span>
                        <span>{move || if copied.get() { t(l, "share_copied") } else { t(l, "share_copy") }}</span>
                    </button>
                </div>
                <p class="sh-live" role="status">{move || if copied.get() { t(l, "share_copied") } else { "" }}</p>
            </div>
        </section>
    }
}

/// A compact "Share" button that opens the share popup.
pub fn share_button(s: AppState, id: &'static str, class: &'static str) -> impl IntoView {
    view! {
        <button id=id class=class aria-haspopup="dialog" on:click=move |_| s.share_open.set(true)>
            <span class="sh-ico">{icon("share")}</span>
            <span>{move || t(s.lang.get(), "share")}</span>
        </button>
    }
}

/// Popup with the picture card and the share buttons for the day on screen (the selected day, the day page's date,
/// otherwise today).
#[component]
pub fn ShareDialog() -> impl IntoView {
    let s = expect_context::<AppState>();
    let date = Memo::new(move |_| match s.selected.get() {
        Some(d) => d,
        None if s.view.get() == View::Day => s.focus.get(),
        None => s.today_iso.get(),
    });
    let range = use_range(s, move || date.get(), 1);
    let close = move || {
        s.share_open.set(false);
        focus_id("share-btn".into());
    };
    Effect::new(move |_| {
        if s.share_open.get() {
            focus_id("share-close".into());
        }
    });
    view! {
        <Show when=move || s.share_open.get()>
            <div class="scrim" on:click=move |_| close()></div>
            <div
                class="share-dialog"
                role="dialog"
                aria-modal="true"
                aria-label=move || t(s.lang.get(), "share")
                on:keydown=move |e: web_sys::KeyboardEvent| {
                    if e.key() == "Escape" {
                        e.prevent_default();
                        close();
                    }
                }
            >
                <div class="picker-head">
                    <h2>{move || t(s.lang.get(), "share")}</h2>
                    <button id="share-close" class="icon-btn" aria-label=move || t(s.lang.get(), "close") on:click=move |_| close()>
                        "×"
                    </button>
                </div>
                {resource_view(s, range, 3, move |days| {
                    let _ = s.lang.get();
                    days.first().cloned().map(|d| share_bar(s, &d))
                })}
            </div>
        </Show>
    }
}
