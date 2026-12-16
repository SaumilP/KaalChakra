use crate::state::AppState;
use crate::util::t;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Offline notice and the PWA install prompt.
#[component]
pub fn Banners() -> impl IntoView {
    let s = expect_context::<AppState>();
    let install = move |_| {
        if let Some(w) = web_sys::window() {
            if let Ok(ev) = js_sys::Reflect::get(&w, &"__kc_install".into()) {
                if let Ok(f) = js_sys::Reflect::get(&ev, &"prompt".into()) {
                    if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                        let _ = f.call0(&ev);
                    }
                }
            }
        }
        s.can_install.set(false);
    };
    view! {
        <Show when=move || !s.online.get()>
            <div class="banner offline" role="status">{move || t(s.lang.get(), "offline")}</div>
        </Show>
        <Show when=move || s.can_install.get()>
            <div class="banner install">
                <span>{move || t(s.lang.get(), "install_hint")}</span>
                <button class="btn" on:click=install>{move || t(s.lang.get(), "install")}</button>
                <button class="btn ghost" on:click=move |_| s.can_install.set(false)>
                    {move || t(s.lang.get(), "dismiss")}
                </button>
            </div>
        </Show>
    }
}
