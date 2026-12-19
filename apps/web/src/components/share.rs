//! Share bar: send a day's panchang to WhatsApp, Telegram, Facebook or X, copy the link, save the picture, or use
//! the phone's own share sheet (which attaches the picture card itself, with the message as its caption). The
//! link points at a static preview page (`/s/[<lang>/]<city>/<date>`, made by `crates/gen`) whose Open Graph
//! tags show the day's 1200x630 card, so the message looks good wherever it lands, and whose "open" link carries
//! `?lang=<code>`, so the receiver sees the app in the sender's language. Messages end with a short invitation
//! in that language. Nothing is sent anywhere until a button is pressed, and the buttons are plain links (no
//! third-party scripts or widgets).

use crate::components::intro::icon;
use crate::components::visible;
use crate::components::{focus_id, resource_view};
use crate::state::{use_range, AppState, View};
use crate::util::*;
use calendar_data::DayRecord;
use i18n::Lang;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Cities that have preview pages and cards (keep in step with `DEFAULT_SHARE_CITIES` in `crates/gen`).
const SHARE_CITIES: [&str; 4] = ["ahmedabad", "vadodara", "surat", "rajkot"];
/// Days of preview pages published from the day of the build (keep in step with `DEFAULT_SHARE_DAYS`).
const SHARE_DAYS: i32 = 90;

fn origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}

/// Languages with their own picture card (keep in step with `CARD_LANGS` in `crates/gen`); the others show the
/// English card with their own message text.
fn card_lang(l: Lang) -> Lang {
    match l {
        Lang::Gu | Lang::En | Lang::Hi | Lang::Mr => l,
        _ => Lang::En,
    }
}

/// The brand card for an invitation in this language (keep in step with `share::brand_path` in `crates/gen`).
pub(crate) fn brand_path(l: Lang) -> String {
    match card_lang(l) {
        Lang::Gu => "/share/brand.png".to_string(),
        cl => format!("/share/brand.{}.png", cl.code()),
    }
}

/// The invitation's link: a preview page in the sender's language (`/s/[<lang>/]invite`), so the link's
/// preview picture and text match the message.
pub(crate) fn invite_url(l: Lang) -> String {
    let dir = if l == Lang::Gu {
        String::new()
    } else {
        format!("{}/", l.code())
    };
    format!("{}/s/{dir}invite", origin())
}

/// The card image path for this city, date and language, when one is published.
fn card_path(s: AppState, date: &str, l: Lang) -> Option<String> {
    let city = s.city.get_untracked();
    let today = s.today_iso.get_untracked();
    let ok = SHARE_CITIES.contains(&city.as_str())
        && date >= today.as_str()
        && date < add_days(&today, SHARE_DAYS).as_str();
    ok.then(|| {
        let cl = card_lang(l);
        format!(
            "/share/{city}/{date}{}.png",
            if cl == Lang::Gu {
                String::new()
            } else {
                format!(".{}", cl.code())
            }
        )
    })
}

/// The link to share: the preview page when the day has a card, otherwise the app on that day. Both carry the
/// language, so the receiver reads the same language the sender did.
pub fn share_url(s: AppState, date: &str, l: Lang) -> String {
    let o = origin();
    match card_path(s, date, l) {
        Some(_) => format!(
            "{o}/s/{}{}/{date}",
            if l == Lang::Gu {
                String::new()
            } else {
                format!("{}/", l.code())
            },
            s.city.get_untracked()
        ),
        None => format!("{o}/?lang={}#/day/{date}", l.code()),
    }
}

/// The message text (without the invitation and link): date, tithi and festivals in the reader's language.
fn share_text(s: AppState, d: &DayRecord, l: Lang) -> String {
    let when = format!(
        "{}, {} {} {}",
        i18n::weekday(l, d.weekday),
        i18n::number(l, day_of(&d.date) as i64),
        i18n::gregorian_month(l, month_of(&d.date)),
        i18n::number(l, year_of(&d.date) as i64)
    );
    let tithi = format!(
        "{} {}",
        i18n::paksha(l, d.paksha == 0),
        i18n::tithi(l, d.tithi.index)
    );
    let mut out = format!(
        "🪔 {} {} · {when}\n{tithi} · {}",
        t(l, "app_name"),
        t(l, "panchang"),
        i18n::month(l, d.month, d.adhik)
    );
    let fests = visible(d, &s.cat(), s.filters.get_untracked());
    if !fests.is_empty() {
        let names: Vec<&str> = fests.iter().take(3).map(|f| f.name(l.code())).collect();
        out += &format!("\n✨ {}", names.join(", "));
    }
    out
}

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).into()
}

/// A `File` made from fetched picture bytes (`None` where the browser has no `File` constructor).
fn make_file(bytes: &[u8], name: &str) -> Option<JsValue> {
    let ctor = js_sys::Reflect::get(&js_sys::global(), &"File".into()).ok()?;
    let ctor = ctor.dyn_ref::<js_sys::Function>()?;
    let part = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&part);
    let opts = js_sys::Object::new();
    js_sys::Reflect::set(&opts, &"type".into(), &"image/png".into()).ok()?;
    js_sys::Reflect::construct(ctor, &js_sys::Array::of3(&parts, &name.into(), &opts)).ok()
}

/// Download the picture once so the share sheet can attach it (the share call must follow the tap at once,
/// so it cannot wait for a download). Missing pictures and slow networks just leave the slot empty.
fn fetch_picture(path: String, slot: RwSignal<Option<JsValue>, LocalStorage>) {
    wasm_bindgen_futures::spawn_local(async move {
        let name = path
            .rsplit('/')
            .next()
            .unwrap_or("kaalchakra.png")
            .to_string();
        let Ok(resp) = gloo_net::http::Request::get(&path).send().await else {
            return;
        };
        if !resp.ok() {
            return;
        }
        if let Ok(bytes) = resp.binary().await {
            slot.set(make_file(&bytes, &name));
        }
    });
}

/// Open the device's own share sheet when there is one, with the picture attached when the device can take
/// files (the message then travels as its caption). Returns false when there is no share sheet.
fn native_share(title: &str, text: &str, url: &str, file: Option<JsValue>) -> bool {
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
    let with_file = file.and_then(|file| {
        let files = js_sys::Array::of1(&file);
        let probe = js_sys::Object::new();
        js_sys::Reflect::set(&probe, &"files".into(), &files).ok()?;
        let can = js_sys::Reflect::get(&nav, &"canShare".into()).ok()?;
        let can = can.dyn_ref::<js_sys::Function>()?;
        can.call1(&nav, &probe).ok()?.is_truthy().then_some(files)
    });
    match with_file {
        Some(files) => {
            // The link is part of the text: several apps drop a separate `url` when files are attached.
            let _ = js_sys::Reflect::set(&o, &"files".into(), &files);
            let _ = js_sys::Reflect::set(&o, &"text".into(), &format!("{text}\n{url}").into());
        }
        None => {
            let _ = js_sys::Reflect::set(&o, &"text".into(), &text.into());
            let _ = js_sys::Reflect::set(&o, &"url".into(), &url.into());
        }
    }
    let _ = js_sys::Reflect::set(&o, &"title".into(), &title.into());
    // A cancelled share sheet rejects the promise; that is not an error worth showing.
    if let Ok(p) = f.call1(&nav, &o) {
        if let Ok(p) = p.dyn_into::<js_sys::Promise>() {
            wasm_bindgen_futures::spawn_local(async move {
                let _ = JsFuture::from(p).await;
            });
        }
    }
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

/// A line of buttons that open the same message in other apps.
fn link_btn(
    href: String,
    cls: &'static str,
    label: &'static str,
    glyph: &'static str,
) -> impl IntoView {
    view! {
        <a class=format!("sh-btn {cls}") href=href target="_blank" rel="noopener noreferrer">
            <span class="sh-g" aria-hidden="true">{glyph}</span>
            <span>{label}</span>
        </a>
    }
}

/// The share card for one day: a preview of the image people will receive, and the buttons.
fn share_bar(s: AppState, d: &DayRecord) -> impl IntoView {
    let l = s.lang.get();
    let url = share_url(s, &d.date, l);
    let text = share_text(s, d, l);
    let invite = t(l, "share_invite");
    // WhatsApp and friends: the day, the invitation, then the link (the link's preview adds the picture).
    let message = format!("{text}\n\n{invite}\n{url}");
    let caption = format!("{text}\n\n{invite}");
    let title = format!("{} {}", t(l, "app_name"), t(l, "panchang"));
    let wa = format!("https://wa.me/?text={}", enc(&message));
    let tg = format!(
        "https://t.me/share/url?url={}&text={}",
        enc(&url),
        enc(&format!("{text}\n\n{invite}"))
    );
    let fb = format!("https://www.facebook.com/sharer/sharer.php?u={}", enc(&url));
    // X has a short limit: the day and the link only (the link's preview carries the picture).
    let x = format!(
        "https://twitter.com/intent/tweet?text={}&url={}",
        enc(&text),
        enc(&url)
    );
    let preview = card_path(s, &d.date, l);
    let broken = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let native = can_native_share();
    let file: RwSignal<Option<JsValue>, LocalStorage> = RwSignal::new_local(None);
    if let Some(p) = preview.clone().filter(|_| native) {
        fetch_picture(p, file);
    }
    let on_native = {
        let (caption, url, title) = (caption.clone(), url.clone(), title.clone());
        move |_| {
            native_share(&title, &caption, &url, file.get_untracked());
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
    let save = preview.clone().map(|p| {
        let name = p.rsplit('/').next().unwrap_or("kaalchakra.png").to_string();
        view! {
            <a class="sh-btn sh-save" href=p download=name>
                <span class="sh-ico">{icon("download")}</span>
                <span>{t(l, "share_save")}</span>
            </a>
        }
    });
    // Invitation without a day: the brand picture, the invitation and the app's address in this language.
    let app = invite_url(l);
    let invite_text = format!("{invite}\n{app}");
    let wa_invite = format!("https://wa.me/?text={}", enc(&invite_text));
    let brand: RwSignal<Option<JsValue>, LocalStorage> = RwSignal::new_local(None);
    if native {
        fetch_picture(brand_path(l), brand);
    }
    let on_invite = {
        let (invite, app, title) = (invite.to_string(), app.clone(), title.clone());
        move |_| {
            native_share(&title, &invite, &app, brand.get_untracked());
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
                            <span>{move || if file.with(|f| f.is_some()) { t(l, "share_picture") } else { t(l, "share") }}</span>
                        </button>
                    })}
                    {link_btn(wa, "wa", "WhatsApp", "W")}
                    {link_btn(tg, "tg", "Telegram", "T")}
                    {link_btn(fb, "fb", "Facebook", "f")}
                    {link_btn(x, "x", "X", "𝕏")}
                    {save}
                    <button class="sh-btn sh-copy" on:click=on_copy>
                        <span class="sh-ico">{icon("link")}</span>
                        <span>{move || if copied.get() { t(l, "share_copied") } else { t(l, "share_copy") }}</span>
                    </button>
                </div>
                <div class="sh-row sh-invite">
                    {native.then(|| view! {
                        <button class="sh-btn sh-native" on:click=on_invite.clone()>
                            <span class="sh-ico">{icon("share")}</span>
                            <span>{t(l, "share_invite_btn")}</span>
                        </button>
                    })}
                    {(!native).then(|| link_btn(wa_invite.clone(), "wa", t(l, "share_invite_btn"), "W"))}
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The invitation's picture always matches the sender's language (or the declared fallback).
    #[test]
    fn invite_card_matches_language() {
        assert_eq!(brand_path(Lang::Gu), "/share/brand.png");
        assert_eq!(brand_path(Lang::Mr), "/share/brand.mr.png");
        assert_eq!(brand_path(Lang::Hi), "/share/brand.hi.png");
        assert_eq!(brand_path(Lang::En), "/share/brand.en.png");
        assert_eq!(brand_path(Lang::Ta), "/share/brand.en.png");
    }
}
