//! Language picker: a native `<select>` listing every language by its own name. A native control gives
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
    }
}
