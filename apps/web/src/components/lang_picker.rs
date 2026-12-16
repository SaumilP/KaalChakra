//! Language picker: a native `<select>` listing every language by its own name, shown closed as a short code
//! (GU, EN, ...) with the full name as the hover tooltip. The select sits invisibly over the code. A native control gives
//! keyboard, screen-reader and mobile-picker behaviour for free, and each option carries its own `lang`
//! so that the right font is used for its script even while another language is active.

use crate::state::AppState;
use crate::util::t;
use i18n::Lang;
use leptos::prelude::*;

/// Drop-in language switch. Data comes from [`Lang::ALL`] and [`Lang::native_name`].
#[component]
pub fn LangPicker() -> impl IntoView {
    let s = expect_context::<AppState>();
    view! {
        <span class="lang-wrap" title=move || s.lang.get().native_name()>
            <span class="lang-short" aria-hidden="true">
                {move || s.lang.get().code().to_uppercase()}
                <span class="caret">"▾"</span>
            </span>
        <select
            class="pill lang-btn"
            aria-label=move || t(s.lang.get(), "switch_lang")
            title=move || t(s.lang.get(), "switch_lang")
            on:change=move |e| s.lang.set(Lang::from_code(&event_target_value(&e)))
        >
            {Lang::ALL
                .into_iter()
                .map(|l| {
                    view! {
                        <option value=l.code() lang=l.code() selected=move || s.lang.get() == l>
                            {l.native_name()}
                        </option>
                    }
                })
                .collect_view()}
        </select>
        </span>
    }
}
