use crate::components::focus_id;
use crate::state::AppState;
use crate::util::*;
use calendar_data::CITIES;
use leptos::prelude::*;

/// Full-screen sheet with a search box and cities grouped by region.
#[component]
pub fn CityPicker() -> impl IntoView {
    let s = expect_context::<AppState>();
    let query = RwSignal::new(String::new());
    Effect::new(move |_| {
        if s.picker_open.get() {
            query.set(String::new());
            focus_id("city-search".into());
        }
    });
    let close = move || {
        s.picker_open.set(false);
        focus_id("city-btn".into());
    };
    let groups = move || {
        let l = s.lang.get();
        let q = query.get().trim().to_lowercase();
        let mut order: Vec<&'static str> = Vec::new();
        for c in CITIES.iter() {
            if !order.contains(&c.group) {
                order.push(c.group);
            }
        }
        order
            .into_iter()
            .filter_map(|g| {
                let items: Vec<_> = CITIES
                    .iter()
                    .filter(|c| c.group == g)
                    .filter(|c| {
                        q.is_empty()
                            || c.name_en.to_lowercase().contains(&q)
                            || c.name_gu.contains(&q)
                            || group_label(g, l).to_lowercase().contains(&q)
                    })
                    .collect();
                if items.is_empty() {
                    return None;
                }
                let current = s.city.get();
                Some(view! {
                    <section class="cp-group">
                        <h3>{group_label(g, l)}</h3>
                        <ul class="cp-list">
                            {items
                                .into_iter()
                                .map(|c| {
                                    let id = c.id;
                                    let on = current == id;
                                    view! {
                                        <li>
                                            <button
                                                class="cp-item"
                                                class:on=on
                                                aria-pressed=on.to_string()
                                                on:click=move |_| {
                                                    s.city.set(id.to_string());
                                                    s.selected.set(None);
                                                    let t = today_in(tz_of(id));
                                                    s.go_to(&iso(t.0, t.1, t.2));
                                                    close();
                                                }
                                            >
                                                <span>{city_name(c, l)}</span>
                                                <span class="cp-sub">{match l { i18n::Lang::Gu => c.name_en, i18n::Lang::En => c.name_gu, _ => "" }}</span>
                                            </button>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </section>
                })
            })
            .collect::<Vec<_>>()
    };
    view! {
        <Show when=move || s.picker_open.get()>
            <div class="scrim" on:click=move |_| close()></div>
            <div
                class="picker"
                role="dialog"
                aria-modal="true"
                aria-label=move || t(s.lang.get(), "choose_city")
                on:keydown=move |e: web_sys::KeyboardEvent| {
                    if e.key() == "Escape" {
                        e.prevent_default();
                        close();
                    }
                }
            >
                <div class="picker-head">
                    <h2>{move || t(s.lang.get(), "choose_city")}</h2>
                    <button class="icon-btn" aria-label=move || t(s.lang.get(), "close") on:click=move |_| close()>
                        "×"
                    </button>
                </div>
                <input
                    id="city-search"
                    class="search"
                    type="search"
                    autocomplete="off"
                    placeholder=move || t(s.lang.get(), "search_city")
                    aria-label=move || t(s.lang.get(), "search_city")
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                />
                <div class="picker-body">
                    {move || {
                        let g = groups();
                        if g.is_empty() {
                            view! { <p class="state">{t(s.lang.get(), "no_city")}</p> }.into_any()
                        } else {
                            g.into_any()
                        }
                    }}
                </div>
            </div>
        </Show>
    }
}
