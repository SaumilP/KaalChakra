//! Reminders without an account: builds a calendar file (`.ics`) with an alert on every festival day, in the browser,
//! from the static feed the site already serves. The phone's own calendar app then fires the alerts, so nothing is
//! sent to or stored by us. The choices live only in this card and are not saved (no new storage key).

use crate::state::AppState;
use crate::util::*;
use leptos::prelude::*;
use reminders::ics::{add_alarms, Trigger};
use wasm_bindgen::JsCast;

/// When to alert, relative to the all-day event: (id, i18n key, trigger).
const WHEN: &[(&str, &str, Trigger)] = &[
    // 300 minutes before local midnight = 19:00 the evening before.
    ("eve", "rem_eve", Trigger::BeforeStart(300)),
    // 1020 minutes before local midnight = 07:00 the day before.
    ("morn_before", "rem_morn_before", Trigger::BeforeStart(1020)),
    // 420 minutes after local midnight = 07:00 on the day.
    ("morn", "rem_morn", Trigger::AfterStart(420)),
];

/// Which feed: (feed id as in `/ics/{city}/{id}.ics`, i18n key).
const FEEDS: &[(&str, &str)] = &[
    ("all", "rem_all"),
    ("hindu", "hindu"),
    ("gujarati", "gujarati"),
    ("jain", "jain"),
    ("vrat", "vrat"),
    ("holiday", "holiday"),
];

/// Fetch the plain feed as text (same timeout rule as the data requests).
async fn fetch_text(url: String) -> Result<String, String> {
    let ctrl = web_sys::AbortController::new().ok();
    let timer = ctrl.clone().and_then(|c| {
        leptos::prelude::set_timeout_with_handle(
            move || c.abort(),
            std::time::Duration::from_secs(30),
        )
        .ok()
    });
    let mut req = gloo_net::http::Request::get(&url);
    if let Some(c) = &ctrl {
        req = req.abort_signal(Some(&c.signal()));
    }
    let out = async {
        let resp = req.send().await.map_err(|e| e.to_string())?;
        if !resp.ok() {
            return Err(format!("{} {}", resp.status(), url));
        }
        resp.text().await.map_err(|e| e.to_string())
    }
    .await;
    if let Some(h) = timer {
        h.clear();
    }
    out
}

/// Hand `text` to the browser as a downloaded file.
fn save_file(name: &str, text: &str) -> Result<(), String> {
    let parts = js_sys::Array::of1(&text.into());
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("text/calendar;charset=utf-8");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts)
        .map_err(|_| "blob".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| "url".to_string())?;
    let doc = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("no document")?;
    let a = doc
        .create_element("a")
        .map_err(|_| "anchor".to_string())?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "anchor".to_string())?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

#[component]
pub fn ReminderCard() -> impl IntoView {
    let s = expect_context::<AppState>();
    let when = RwSignal::new("eve".to_string());
    let feed = RwSignal::new("all".to_string());
    // "" idle, "busy", "done", "fail"
    let status = RwSignal::new(String::new());

    let download = move |_| {
        let city = s.city.get_untracked();
        let f = feed.get_untracked();
        let w = when.get_untracked();
        let trigger = WHEN
            .iter()
            .find(|x| x.0 == w)
            .map(|x| x.2)
            .unwrap_or(WHEN[0].2);
        status.set("busy".into());
        leptos::task::spawn_local(async move {
            let url = format!("/ics/{city}/{f}.ics");
            let result = fetch_text(url).await.and_then(|text| {
                save_file(
                    &format!("kaalchakra-{city}-{f}-reminders.ics"),
                    &add_alarms(&text, trigger),
                )
            });
            status.set(if result.is_ok() { "done" } else { "fail" }.into());
            let key = if result.is_ok() {
                "rem_done"
            } else {
                "rem_fail"
            };
            s.announce.set(t(s.lang.get_untracked(), key).to_string());
        });
    };

    let seg = move |sig: RwSignal<String>,
                    opts: Vec<(&'static str, &'static str)>,
                    label: &'static str| {
        view! {
            <div class="seg-toggle wrap" role="group" aria-label=move || t(s.lang.get(), label)>
                {opts
                    .into_iter()
                    .map(|(value, key)| {
                        view! {
                            <button class="seg" aria-pressed=move || (sig.get() == value).to_string()
                                on:click=move |_| sig.set(value.to_string())>
                                {move || t(s.lang.get(), key)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        }
    };

    view! {
        <section class="card reminders-set">
            <h3>{move || t(s.lang.get(), "rem_title")}</h3>
            <p class="muted">{move || t(s.lang.get(), "rem_intro")}</p>
            <h4>{move || t(s.lang.get(), "rem_when")}</h4>
            {seg(when, WHEN.iter().map(|x| (x.0, x.1)).collect(), "rem_when")}
            <h4>{move || t(s.lang.get(), "rem_feed")}</h4>
            {seg(feed, FEEDS.to_vec(), "rem_feed")}
            <p>
                <button class="btn" disabled=move || status.get() == "busy" on:click=download>
                    {move || t(s.lang.get(), if status.get() == "busy" { "rem_busy" } else { "rem_download" })}
                </button>
            </p>
            {move || match status.get().as_str() {
                "done" => Some(view! { <p class="muted" role="status">{t(s.lang.get(), "rem_done")}</p> }.into_any()),
                "fail" => Some(view! { <p class="muted" role="alert">{t(s.lang.get(), "rem_fail")}</p> }.into_any()),
                _ => None,
            }}
            <p class="muted">{move || t(s.lang.get(), "rem_note")}</p>
        </section>
    }
}
