//! Festival dates for Ahmedabad checked against widely published dates (facts, not copied text),
//! plus structural checks on a generated year.

use astro::SwissBackend;
use calendar_data::{city, YearData};
use festivals::load_rules;
use gen::build_year;

fn year(y: i32) -> YearData {
    let eph = SwissBackend::new().unwrap();
    build_year(&eph, &load_rules().unwrap(), city("ahmedabad").unwrap(), y)
}

fn dates(data: &YearData, id: &str) -> Vec<String> {
    data.days
        .iter()
        .filter(|d| d.festivals.iter().any(|f| f == id))
        .map(|d| d.date[5..].to_string())
        .collect()
}

#[test]
fn major_festivals_2025() {
    let d = year(2025);
    for (id, date) in [
        ("makar_sankranti", "01-14"),
        ("maha_shivratri", "02-26"),
        ("holika_dahan", "03-13"),
        ("dhuleti", "03-14"),
        ("ram_navami", "04-06"),
        ("mahavir_jayanti", "04-10"),
        ("hanuman_jayanti", "04-12"),
        ("akshaya_tritiya", "04-30"),
        ("ekadashi_nirjala", "06-06"),
        ("rath_yatra", "06-27"),
        ("ekadashi_devshayani", "07-06"),
        ("guru_purnima", "07-10"),
        ("raksha_bandhan", "08-09"),
        ("janmashtami", "08-16"),
        ("ganesh_chaturthi", "08-27"),
        ("dussehra", "10-02"),
        ("dhanteras", "10-18"),
        ("diwali", "10-20"),
        ("bestu_varas", "10-22"),
        ("bhai_bij", "10-23"),
        ("labh_pancham", "10-26"),
        ("kartik_purnima", "11-05"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2025");
    }
}

#[test]
fn navratri_2025_spans_nine_days_from_22_september() {
    let d = dates(&year(2025), "navratri");
    assert_eq!(
        (d.len(), d[0].as_str(), d[8].as_str()),
        (9, "09-22", "09-30")
    );
}

#[test]
fn major_festivals_2026() {
    let d = year(2026);
    for (id, date) in [
        ("maha_shivratri", "02-15"),
        ("ram_navami", "03-26"),
        ("mahavir_jayanti", "03-31"),
        ("raksha_bandhan", "08-28"),
        ("janmashtami", "09-04"),
        ("ganesh_chaturthi", "09-14"),
        ("dussehra", "10-20"),
        ("diwali", "11-08"),
        ("bestu_varas", "11-10"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2026");
    }
}

#[test]
fn structure_of_a_generated_year() {
    let d = year(2026);
    assert_eq!(d.days.len(), 365);
    assert_eq!(d.days[0].date, "2026-01-01");
    assert_eq!(d.days[364].date, "2026-12-31");
    let first = &d.days[0];
    assert!(
        (6 * 60 + 50..7 * 60 + 30).contains(&first.sunrise),
        "sunrise {}",
        first.sunrise
    );
    assert!(
        (17 * 60 + 40..18 * 60 + 30).contains(&first.sunset),
        "sunset {}",
        first.sunset
    );
    assert!(first.tithi.ends > first.sunrise);
    // Exactly one Adhik month in 2026 (Adhik Jyeshtha), lasting 29-30 days.
    let adhik = d.days.iter().filter(|r| r.adhik).count();
    assert!((28..=31).contains(&adhik), "adhik days: {adhik}");
    // Vikram Samvat changes exactly once, on Bestu Varas.
    let change = d
        .days
        .windows(2)
        .find(|w| w[0].vikram_samvat != w[1].vikram_samvat)
        .unwrap();
    assert_eq!(change[1].date, "2026-11-10");
    assert_eq!(
        (change[0].vikram_samvat, change[1].vikram_samvat),
        (2082, 2083)
    );
}

/// Checks use well-known published dates (facts) from public almanacs; the source type is noted per test.
#[test]
fn named_ekadashis_2025_follow_purnimanta_names() {
    // Source type: widely published Ekadashi lists for 2025. Krishna-paksha Ekadashis carry the Purnimanta
    // month name, so they sit one Amanta month earlier (regression test for an off-by-one-month bug).
    let d = year(2025);
    for (id, date) in [
        ("ekadashi_shattila", "01-25"),
        ("ekadashi_vijaya", "02-24"),
        ("ekadashi_papmochani", "03-25"),
        ("ekadashi_kamada", "04-08"),
        ("ekadashi_varuthini", "04-24"),
        ("ekadashi_apara", "05-23"),
        ("ekadashi_yogini", "06-21"),
        ("ekadashi_kamika", "07-21"),
        ("ekadashi_aja", "08-19"),
        ("ekadashi_indira", "09-17"),
        ("ekadashi_rama", "10-17"),
        ("ekadashi_utpanna", "11-15"),
        ("ekadashi_saphala", "12-15"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2025");
    }
}

#[test]
fn major_festivals_2024_and_2023() {
    // Source type: public national almanac dates (a fact per date, not copied text).
    let d = year(2024);
    for (id, date) in [
        ("maha_shivratri", "03-08"),
        ("holika_dahan", "03-24"),
        ("dhuleti", "03-25"),
        ("ram_navami", "04-17"),
        ("mahavir_jayanti", "04-21"),
        ("akshaya_tritiya", "05-10"),
        ("raksha_bandhan", "08-19"),
        ("janmashtami", "08-26"),
        ("ganesh_chaturthi", "09-07"),
        ("dussehra", "10-12"),
        ("dhanteras", "10-29"),
        ("ekadashi_prabodhini", "11-12"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2024");
    }
    let d = year(2023);
    for (id, date) in [
        ("ram_navami", "03-30"),
        ("janmashtami", "09-07"),
        ("ganesh_chaturthi", "09-19"),
        ("dussehra", "10-24"),
        ("diwali", "11-12"),
        ("bestu_varas", "11-14"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2023");
    }
}

#[test]
fn gujarati_and_jain_additions_2025() {
    // Source type: Gujarati and Jain almanac convention (tithi rule); dates are computed and listed in
    // docs/REVIEW.md for family verification. This test pins the tithi relationships, not unverified dates.
    let d = year(2025);
    let one = |id: &str| {
        let v = dates(&d, id);
        assert_eq!(v.len(), 1, "{id}: {v:?}");
        v[0].clone()
    };
    // Vagh Baras (Dwadashi at pradosh) is the evening before Dhanteras (10-18).
    assert_eq!(one("vagh_baras"), "10-17");
    // Jalaram Jayanti is Kartik Sud 7, two days after Labh Pancham (Sud 5).
    assert_eq!(one("labh_pancham"), "10-26");
    // 10-28 or 10-29 depending on the almanac (Saptami spans both sunrises); listed in docs/REVIEW.md.
    assert!(["10-28", "10-29"].contains(&one("jalaram_jayanti").as_str()));
    // Swaminarayan Jayanti shares Chaitra Sud 9 with Ram Navami in 2025.
    assert_eq!(one("swaminarayan_jayanti"), one("ram_navami"));
    // Vallabhacharya Jayanti is the day of Varuthini Ekadashi's tithi (Krishna 11 of the same month).
    assert_eq!(one("vallabhacharya_jayanti"), one("ekadashi_varuthini"));
    // Digambar Dashlakshan lasts 10 days and ends on Anant Chaturdashi.
    assert_eq!(one("dashlakshan_end"), one("anant_chaturdashi"));
    assert_eq!(dates(&d, "dashlakshan_start").len(), 10);
    // Tarnetar fair spans three days.
    assert_eq!(dates(&d, "tarnetar_mela").len(), 3);
}

/// Observances added from a checklist of names in a public Hindu calendar. The dates are our own engine output
/// (Ahmedabad, 2026, a year with an Adhik month); they were compared with widely published 2026 dates as a sanity
/// check only and agree. Known one-day differences in other years are in docs/REVIEW.md.
#[test]
fn checklist_observances_2026() {
    let d = year(2026);
    for (id, date) in [
        ("mauni_amavasya", "01-18"),
        ("sakat_chauth", "01-06"),
        ("bhishma_ashtami", "01-26"),
        ("kumbha_sankranti", "02-13"),
        ("sheetala_ashtami", "03-11"),
        ("yamuna_chhath", "03-24"),
        ("mesha_sankranti", "04-14"),
        ("parashurama_jayanti", "04-19"),
        ("narada_jayanti", "05-02"),
        ("shani_jayanti", "05-16"),
        ("karka_sankranti", "07-16"),
        ("hariyali_teej", "08-15"),
        ("vishwakarma_puja", "09-17"),
        ("maha_navami", "10-19"),
        ("ahoi_ashtami", "11-01"),
        ("chhath_puja", "11-15"),
        ("gita_jayanti", "12-20"),
        ("dhanu_sankranti", "12-16"),
    ] {
        assert_eq!(dates(&d, id), [date], "{id} in 2026");
    }
}
