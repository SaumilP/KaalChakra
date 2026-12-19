//! Settings page: language, city, festival traditions, reminders file, tradition profile, theme and motion. Everything chosen here is
//! kept on this device only (`kc_lang`, `kc_city`, and `kc_theme`, `kc_motion`, `kc_text`, `kc_digits`, `kc_sun` and
//! `kc_profile` when they differ from "match my device").

use crate::components::filters::FilterBar;
use crate::components::reminders::ReminderCard;
use crate::state::{AppState, Filters};
use crate::util::*;
use i18n::Lang;
use leptos::prelude::*;

fn choice(
    s: AppState,
    sig: RwSignal<String>,
    options: &'static [(&'static str, &'static str)],
    label_key: &'static str,
) -> impl IntoView {
    view! {
        <div class="seg-toggle" role="group" aria-label=move || t(s.lang.get(), label_key)>
            {options
                .iter()
                .map(|&(value, key)| {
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
}

#[component]
pub fn SettingsView() -> impl IntoView {
    let s = expect_context::<AppState>();
    let done = RwSignal::new(false);
    let reset = move |_| {
        for key in [
            "kc_lang",
            "kc_city",
            "kc_theme",
            "kc_motion",
            "kc_text",
            "kc_digits",
            "kc_sun",
            "kc_profile",
        ] {
            remove_pref(key);
        }
        s.lang.set(Lang::Gu);
        s.city.set("ahmedabad".to_string());
        s.theme.set("auto".to_string());
        s.motion.set("auto".to_string());
        s.text.set("auto".to_string());
        s.digits.set("auto".to_string());
        s.sun.set("auto".to_string());
        s.profile.set("auto".to_string());
        s.filters.set(Filters::default());
        done.set(true);
        s.announce.set(t(Lang::Gu, "set_reset_done").to_string());
    };
    let city = move || {
        let l = s.lang.get();
        calendar_data::city(&s.city.get())
            .map(|c| city_name(c, l))
            .unwrap_or("")
    };
    view! {
        <section class="view view-settings">
            <h2 class="page-title">{move || t(s.lang.get(), "set_title")}</h2>
            <section class="card">
                <h3>{move || t(s.lang.get(), "set_lang")}</h3>
                <div class="seg-toggle wrap" role="group" aria-label=move || t(s.lang.get(), "set_lang")>
                    {Lang::ALL
                        .into_iter()
                        .map(|l| {
                            view! {
                                <button class="seg" lang=l.code() aria-pressed=move || (s.lang.get() == l).to_string()
                                    on:click=move |_| s.lang.set(l)>
                                    {l.native_name()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </section>
            <section class="card">
                <h3>{move || t(s.lang.get(), "set_city")}</h3>
                <p>
                    <button class="pill" on:click=move |_| s.picker_open.set(true)>
                        <span aria-hidden="true">"⌖"</span>
                        <span>{city}</span>
                    </button>
                </p>
                <p class="muted">
                    {move || t(s.lang.get(), "set_tz")} ": " <strong>{move || tz_of(&s.city.get())}</strong>
                </p>
            </section>
            <section class="card">
                <h3>{move || t(s.lang.get(), "set_trad")}</h3>
                <FilterBar/>
            </section>
            <section class="card">
                <h3>{move || t(s.lang.get(), "set_theme")}</h3>
                {choice(s, s.theme, &[("auto", "theme_auto"), ("light", "theme_light"), ("dark", "theme_dark")], "set_theme")}
                <h3>{move || t(s.lang.get(), "set_motion")}</h3>
                {choice(s, s.motion, &[("auto", "motion_auto"), ("reduce", "motion_reduce")], "set_motion")}
                <h3>{move || t(s.lang.get(), "set_text")}</h3>
                {choice(s, s.text, &[("auto", "text_std"), ("large", "text_large"), ("xl", "text_xl")], "set_text")}
                <h3>{move || t(s.lang.get(), "set_digits")}</h3>
                {choice(s, s.digits, &[("auto", "digits_native"), ("ascii", "digits_ascii")], "set_digits")}
            </section>
            <ReminderCard/>
            <section class="card profile-set">
                <h3>{move || t(s.lang.get(), "prof_title")}</h3>
                {choice(s, s.profile, &[("auto", "prof_none"), ("pushtimarg", "prof_pushti")], "prof_title")}
                <p class="muted">{move || t(s.lang.get(), "prof_intro")}</p>
                <p class="muted"><strong>{move || t(s.lang.get(), "prof_review")}</strong></p>
            </section>
            <section class="card sun-set">
                <h3>{move || t(s.lang.get(), "set_sun")}</h3>
                {choice(s, s.sun, &[("auto", "sun_edge"), ("centre", "sun_centre")], "set_sun")}
                <p class="muted"><strong>{move || t(s.lang.get(), "sun_edge")}</strong>": " {move || t(s.lang.get(), "sun_info_edge")}</p>
                <p class="muted"><strong>{move || t(s.lang.get(), "sun_centre")}</strong>": " {move || t(s.lang.get(), "sun_info_centre")}</p>
                <p class="muted">{move || t(s.lang.get(), "sun_info_scope")}</p>
            </section>
            <section class="card">
                <p class="muted">{move || t(s.lang.get(), "set_stored")}</p>
                <button class="btn ghost" on:click=reset>{move || t(s.lang.get(), "set_reset")}</button>
                {move || done.get().then(|| view! { <p class="muted" role="status">{t(s.lang.get(), "set_reset_done")}</p> })}
            </section>
        </section>
    }
}
