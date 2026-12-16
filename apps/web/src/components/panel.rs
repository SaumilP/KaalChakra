//! Day panel: a modal bottom sheet on phones and tablets, a persistent side panel on wide screens.

use crate::components::day_detail::{day_detail, lunar_line, title_of};
use crate::components::{focus_id, skeleton};
use crate::state::{use_range, AppState, View};
use crate::util::*;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn focusables(root: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let mut out = Vec::new();
    if let Ok(list) = root.query_selector_all("button, a[href], summary, input, [tabindex=\"0\"]") {
        for i in 0..list.length() {
            if let Some(n) = list.item(i) {
                if let Ok(h) = n.dyn_into::<web_sys::HtmlElement>() {
                    if h.offset_parent().is_some() {
                        out.push(h);
                    }
                }
            }
        }
    }
    out
}

#[component]
pub fn DayPanel() -> impl IntoView {
    let s = expect_context::<AppState>();
    // On wide screens the panel always shows something: the chosen day, or today.
    let date = Memo::new(move |_| match s.selected.get() {
        Some(d) => d,
        None if s.wide.get() => s.today_iso.get(),
        None => String::new(),
    });
    let range = use_range(s, move || date.get(), 1);
    let modal = move || !s.wide.get() && s.selected.get().is_some();

    // Focus management: into the sheet when it opens, back to the day cell when it closes.
    Effect::new(move |prev: Option<Option<String>>| {
        let cur = s.selected.get();
        if !s.wide.get_untracked() {
            match (&prev, &cur) {
                (_, Some(_)) => focus_id("sheet-close".into()),
                (Some(Some(p)), None) => focus_id(format!("d-{p}")),
                _ => {}
            }
        }
        cur
    });

    // Escape closes the sheet wherever focus is.
    window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape"
            && !s.wide.get_untracked()
            && s.selected.get_untracked().is_some()
            && !s.picker_open.get_untracked()
        {
            s.selected.set(None);
        }
    });

    let on_key = move |e: web_sys::KeyboardEvent| {
        if !modal() {
            return;
        }
        match e.key().as_str() {
            "Escape" => {
                e.prevent_default();
                s.selected.set(None);
            }
            "Tab" => {
                if let Some(root) = e
                    .current_target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                {
                    let items = focusables(&root);
                    let doc = web_sys::window().and_then(|w| w.document());
                    let active = doc.and_then(|d| d.active_element());
                    if let (Some(first), Some(last)) = (items.first(), items.last()) {
                        let at = |el: &web_sys::HtmlElement| {
                            active.as_ref().map(|a| a == el.as_ref()).unwrap_or(false)
                        };
                        if e.shift_key() && at(first) {
                            e.prevent_default();
                            let _ = last.focus();
                        } else if !e.shift_key() && at(last) {
                            e.prevent_default();
                            let _ = first.focus();
                        }
                    }
                }
            }
            _ => {}
        }
    };

    view! {
        <Show when=modal>
            <div class="scrim" on:click=move |_| s.selected.set(None)></div>
        </Show>
        <aside
            class="sheet"
            class:open=move || s.selected.get().is_some()
            role=move || if s.wide.get() { "complementary" } else { "dialog" }
            aria-modal=move || modal().then_some("true")
            aria-label=move || format!("{} {}", t(s.lang.get(), "day_view"), date.get())
            on:keydown=on_key
        >
            <div class="sheet-grip" aria-hidden="true"></div>
            <button
                id="sheet-close"
                class="icon-btn close"
                aria-label=move || t(s.lang.get(), "close")
                on:click=move |_| s.selected.set(None)
            >
                "×"
            </button>
            {move || {
                let l = s.lang.get();
                match range.get() {
                    None if date.get().is_empty() => ().into_any(),
                    None => skeleton(6).into_any(),
                    Some(Err(_)) => view! { <p class="state err">{t(l, "error")}</p> }.into_any(),
                    Some(Ok(days)) => match days.into_iter().next() {
                        None => ().into_any(),
                        Some(d) => {
                            let full = d.date.clone();
                            view! {
                                <h3 class="sheet-title">{title_of(&d, l)}</h3>
                                <p class="lunar-line">{lunar_line(&d, l)}</p>
                                <a
                                    class="btn ghost open-full"
                                    href=format!("#/day/{full}")
                                    on:click=move |_| s.selected.set(None)
                                >
                                    {t(l, "open_day")}
                                </a>
                                {day_detail(s, d)}
                            }
                            .into_any()
                        }
                    },
                }
            }}
        </aside>
    }
}

/// Whether the day panel belongs next to this view.
pub fn view_has_panel(v: View) -> bool {
    matches!(v, View::Month | View::Week | View::Year | View::Festivals)
}
