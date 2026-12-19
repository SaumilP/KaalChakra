//! Contract tests: everything the generator publishes validates against `api-spec/schema`, the OpenAPI
//! file references only schemas that exist, and share cards render.

use astro::SwissBackend;
use calendar_data::{city, CITIES};
use festivals::{catalogue, load_rules};
use gen::{build_year, endpoints, share};
use jsonschema::Validator;
use serde_json::{json, Value};

const SCHEMA: &str = include_str!("../../../api-spec/schema/kalachakra-v1.schema.json");
const OPENAPI: &str = include_str!("../../../api-spec/openapi.yaml");

fn validator(def: &str) -> Validator {
    let mut root: Value = serde_json::from_str(SCHEMA).expect("schema is JSON");
    let defs = root["$defs"].clone();
    let wrapper = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$ref": format!("#/$defs/{def}"),
        "$defs": defs,
    });
    root = wrapper;
    jsonschema::validator_for(&root).expect("schema compiles")
}

fn check(def: &str, value: &Value) {
    let v = validator(def);
    let errors: Vec<String> = v
        .iter_errors(value)
        .map(|e| e.to_string())
        .take(5)
        .collect();
    assert!(errors.is_empty(), "{def} does not validate: {errors:?}");
}

#[test]
fn generator_output_validates_against_schemas() {
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    let info = catalogue(&rules);
    let c = city("ahmedabad").unwrap();
    // Two years so today.json and next-festivals.json can cross a year boundary.
    let years = vec![
        build_year(&eph, &rules, c, 2026),
        build_year(&eph, &rules, c, 2027),
    ];

    for p in festivals::load_profiles(&info).unwrap() {
        check("Profile", &serde_json::to_value(&p).unwrap());
    }
    for c in festivals::load_content().unwrap() {
        check("ContentPages", &serde_json::to_value(&c).unwrap());
    }
    for n in festivals::load_day_notes().unwrap() {
        check("TippaniDays", &serde_json::to_value(&n).unwrap());
    }
    check("Cities", &serde_json::to_value(CITIES.to_vec()).unwrap());
    check("Festivals", &serde_json::to_value(&info).unwrap());
    check(
        "Meta",
        &json!({"schema": 1, "first_year": 2016, "last_year": 2036, "ayanamsa": "lahiri",
                "month_system": "amanta", "ephemeris": "x", "api": "v1"}),
    );
    for y in &years {
        check("YearData", &serde_json::to_value(y).unwrap());
        check(
            "RegionalYear",
            &serde_json::to_value(gen::regional::build_regional(&eph, c, y)).unwrap(),
        );
        let col = endpoints::columnar(y);
        check("YearColumnar", &col);
        // Columnar form is the same data: every column has `count` entries and round-trips sunrise.
        let n = y.days.len();
        assert_eq!(col["count"], n);
        for (name, arr) in col["columns"].as_object().unwrap() {
            assert_eq!(arr.as_array().unwrap().len(), n, "column {name}");
        }
        for (i, d) in y.days.iter().enumerate() {
            assert_eq!(col["columns"]["sunrise"][i], d.sunrise);
            assert_eq!(col["columns"]["tithi"][i], d.tithi.index);
        }
        let months = endpoints::months(y);
        assert_eq!(months.iter().map(|(_, m)| m.days.len()).sum::<usize>(), n);
        for (_, m) in &months {
            check("MonthData", &serde_json::to_value(m).unwrap());
        }
    }

    // today.json across the year boundary: seven days, consecutive.
    let today = endpoints::today(&years, "2026-12-30").expect("covered");
    check("TodayData", &serde_json::to_value(&today).unwrap());
    let dates: Vec<&str> = today.days.iter().map(|d| d.date.as_str()).collect();
    assert_eq!(dates[0], "2026-12-30");
    assert_eq!(dates[2], "2027-01-01");
    assert_eq!(dates.len(), 7);
    assert!(endpoints::today(&years, "2030-01-01").is_none());

    let next = endpoints::next_festivals(&years, &info, "2026-12-16").unwrap();
    check("NextFestivals", &serde_json::to_value(&next).unwrap());
    assert!(!next.festivals.is_empty());
    assert!(next.festivals.windows(2).all(|w| w[0].date <= w[1].date));
    assert_eq!(next.festivals[0].days_away as i64, {
        let first = &next.festivals[0].date;
        // 2026-12-16 to the first festival date.
        let a = chrono::NaiveDate::parse_from_str("2026-12-16", "%Y-%m-%d").unwrap();
        let b = chrono::NaiveDate::parse_from_str(first, "%Y-%m-%d").unwrap();
        (b - a).num_days()
    });
}

#[test]
fn local_date_follows_the_city_offset() {
    // 2026-12-16 20:00 UTC is already the 17th in India (+05:30) but still the 16th in London.
    let t = 1_797_451_200; // 2026-12-16T20:00:00Z
    assert_eq!(endpoints::local_date(t, 330), "2026-12-17");
    assert_eq!(endpoints::local_date(t, 0), "2026-12-16");
    assert_eq!(endpoints::add_days("2026-12-30", 3), "2027-01-02");
}

#[test]
fn openapi_references_existing_schemas_and_paths() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let defs = schema["$defs"].as_object().unwrap();
    let mut refs = 0;
    for line in OPENAPI.lines() {
        if let Some(i) = line.find("kalachakra-v1.schema.json#/$defs/") {
            let name: String = line[i + "kalachakra-v1.schema.json#/$defs/".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect();
            assert!(
                defs.contains_key(&name),
                "OpenAPI refers to missing schema {name}"
            );
            refs += 1;
        }
    }
    assert!(
        refs >= 8,
        "expected the OpenAPI file to reference the schemas"
    );
    for p in [
        "today.json",
        "next-festivals.json",
        ".min.json",
        "/share/",
        "/regional/",
    ] {
        assert!(OPENAPI.contains(p), "OpenAPI lacks {p}");
    }
    assert!(OPENAPI.starts_with("openapi: 3.1"));
}

#[test]
fn share_cards_render_in_every_card_language_and_pages_in_all() {
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    let info = catalogue(&rules);
    let c = city("ahmedabad").unwrap();
    let year = build_year(&eph, &rules, c, 2026);
    // Diwali 2026 falls on a festival day: pick the first day with a festival.
    let day = year.days.iter().find(|d| !d.festivals.is_empty()).unwrap();
    let r = share::Renderer::new();
    for lang in share::CARD_LANGS {
        let svg = share::card_svg(c, day, &info, lang);
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        assert!(svg.contains(i18n::tithi(lang, day.tithi.index)));
        let png = r.png(&svg);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(
            u32::from_be_bytes(png[16..20].try_into().unwrap()),
            share::WIDTH
        );
        assert_eq!(
            u32::from_be_bytes(png[20..24].try_into().unwrap()),
            share::HEIGHT
        );
        assert!(png.len() < 60_000, "card is {} bytes", png.len());
        assert!(png.len() > 5_000, "card looks empty");
        // The landing page crawlers read: absolute image URL, large-card Twitter tag, redirect into the app.
        let page = share::share_page_html("https://example.test", c, day, &info, lang);
        let suffix = share::card_suffix(lang);
        for needle in [
            format!(
                "og:image\" content=\"https://example.test/share/ahmedabad/{}{suffix}.png",
                day.date
            ),
            "twitter:card\" content=\"summary_large_image".to_string(),
            "og:image:width\" content=\"1200".to_string(),
            format!("url=/?lang={}#/day/{}", lang.code(), day.date),
        ] {
            assert!(page.contains(&needle), "{lang:?} page lacks {needle}");
        }
        assert!(!page.contains("<script") && !page.contains("style="));
    }
    // Every language has a preview page that opens the app in that language; languages without their own card
    // show the English one.
    for lang in i18n::Lang::ALL {
        let page = share::share_page_html("https://example.test", c, day, &info, lang);
        let card = share::card_suffix(share::card_lang(lang));
        for needle in [
            format!("<html lang=\"{}\"", lang.code()),
            format!("/{}/ahmedabad/{}\"", share::page_dir(lang), day.date),
            format!("/share/ahmedabad/{}{card}.png", day.date),
            format!("url=/?lang={}#/day/{}", lang.code(), day.date),
        ] {
            assert!(page.contains(&needle), "{lang:?} page lacks {needle}");
        }
    }
    // One evergreen brand card per card language, and every language resolves to one of them.
    let mut seen = std::collections::HashSet::new();
    for lang in share::CARD_LANGS {
        let svg = share::brand_svg(lang);
        let brand = r.png(&svg);
        assert!(brand.len() > 5_000 && brand.len() < 100_000, "{lang:?}");
        assert!(svg.contains(i18n::ui(lang, "tagline")) || lang == i18n::Lang::Gu);
        assert!(seen.insert(share::brand_path(lang)));
    }
    // The invitation page previews the sender's language card, and opens the app in it.
    for lang in i18n::Lang::ALL {
        let page = share::invite_page_html("https://example.test", lang);
        for needle in [
            format!(
                "og:image\" content=\"https://example.test/{}\"",
                share::brand_path(lang)
            ),
            format!("url=/?lang={}\"", lang.code()),
            format!("<html lang=\"{}\"", lang.code()),
            format!("https://example.test/{}/invite\"", share::page_dir(lang)),
        ] {
            assert!(page.contains(&needle), "{lang:?} invite lacks {needle}");
        }
    }
    assert_eq!(share::brand_path(i18n::Lang::Gu), "share/brand.png");
    assert_eq!(share::brand_path(i18n::Lang::Mr), "share/brand.mr.png");
    assert_eq!(share::brand_path(i18n::Lang::Ta), "share/brand.en.png");
    // Markup in names must be escaped.
    assert_eq!(
        share::card_svg(c, day, &info, i18n::Lang::En)
            .matches("<svg")
            .count(),
        1
    );
}

#[test]
fn alarm_feed_adds_one_valarm_per_event() {
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    let info = catalogue(&rules);
    let c = city("ahmedabad").unwrap();
    let years = vec![build_year(&eph, &rules, c, 2026)];
    let feed = gen::ics(c, "all", &years, &info);
    let with = reminders::ics::add_alarms(&feed, reminders::ics::Trigger::AfterStart(420));
    let events = feed.matches("BEGIN:VEVENT").count();
    assert!(events > 20);
    assert_eq!(with.matches("BEGIN:VALARM").count(), events);
    assert!(with.contains("TRIGGER;RELATED=START:PT7H"));
}
