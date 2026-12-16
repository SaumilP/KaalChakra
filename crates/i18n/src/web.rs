//! Extra interface strings for the web app's v2 shell. They live in their own module so that the
//! web redesign and the languages workstream can add keys without editing the same match arms.
//! Gujarati wording here is a first draft and should be reviewed by a native speaker.

use crate::Lang;

/// Interface label for `key`; unknown keys return the key itself so a gap is visible.
pub fn ui(lang: Lang, key: &'static str) -> &'static str {
    let (gu, en) = match key {
        "week_view" => ("સપ્તાહ", "Week"),
        "year_view" => ("વર્ષ", "Year"),
        "day_view" => ("દિવસ", "Day"),
        "views" => ("દૃશ્યો", "Views"),
        "skip" => ("મુખ્ય સામગ્રી પર જાઓ", "Skip to content"),
        "choose_city" => ("શહેર પસંદ કરો", "Choose a city"),
        "search_city" => ("શહેર શોધો", "Search cities"),
        "no_city" => ("કોઈ શહેર મળ્યું નહીં", "No city found"),
        "search_festivals" => ("તહેવાર શોધો", "Search festivals"),
        "from" => ("થી", "From"),
        "to" => ("સુધી", "To"),
        "clear" => ("સાફ કરો", "Clear"),
        "no_results" => ("કોઈ પરિણામ મળ્યું નહીં", "Nothing matches"),
        "prev_month" => ("પાછલો મહિનો", "Previous month"),
        "next_month" => ("આગલો મહિનો", "Next month"),
        "prev_week" => ("પાછલું સપ્તાહ", "Previous week"),
        "next_week" => ("આગલું સપ્તાહ", "Next week"),
        "prev_day" => ("પાછલો દિવસ", "Previous day"),
        "next_day" => ("આગલો દિવસ", "Next day"),
        "prev_year" => ("પાછલું વર્ષ", "Previous year"),
        "next_year" => ("આગલું વર્ષ", "Next year"),
        "open_day" => ("પૂરું પાનું ખોલો", "Open full page"),
        "pick_day" => (
            "વિગતો જોવા કોઈ દિવસ પસંદ કરો.",
            "Pick a day to see its details.",
        ),
        "upcoming" => ("આવનારા તહેવારો", "Coming up"),
        "offline" => (
            "તમે ઑફલાઇન છો. જોયેલા વર્ષો હજી ચાલશે.",
            "You are offline. Years you have already viewed still work.",
        ),
        "retry" => ("ફરી પ્રયાસ કરો", "Try again"),
        "install" => ("ઍપ ઇન્સ્ટૉલ કરો", "Install app"),
        "install_hint" => (
            "હોમ સ્ક્રીન પર ઉમેરો, ઑફલાઇન પણ ચાલશે.",
            "Add it to your home screen. It works offline too.",
        ),
        "dismiss" => ("હમણાં નહીં", "Not now"),
        "print" => ("છાપો", "Print"),
        "festival_density" => ("તહેવારોની ઘનતા", "Festival density"),
        "festivals_count" => ("તહેવારો", "festivals"),
        "month_festivals" => ("આ મહિનાના તહેવારો", "Festivals this month"),
        "this_week" => ("આ સપ્તાહ", "This week"),
        "scope_month" => ("આ મહિનો", "This month"),
        "scope_year" => ("આખું વર્ષ", "Whole year"),
        "scope_range" => ("તારીખ શ્રેણી", "Date range"),
        "city_in_use" => ("પસંદ કરેલું શહેર", "Selected city"),
        "switch_lang" => ("ભાષા બદલો", "Switch language"),
        "moon_full" => ("પૂનમ", "Full moon"),
        "moon_new" => ("અમાસ", "New moon"),
        "loading_day" => ("દિવસની વિગતો લોડ થાય છે…", "Loading the day…"),
        "now" => ("હમણાં", "Now"),
        "legend_hindu" => ("હિંદુ / ગુજરાતી", "Hindu / Gujarati"),
        "legend_vrat" => ("વ્રત", "Vrat"),
        "legend_jain" => ("જૈન", "Jain"),
        "legend_holiday" => ("રજા", "Holiday"),
        "more" => ("વધુ", "more"),
        _ => return key,
    };
    match lang {
        Lang::Gu => gu,
        Lang::En => en,
    }
}
