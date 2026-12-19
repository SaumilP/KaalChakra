//! Guards for the tradition profiles: they must never claim more than their sources support.
//!
//! Sources (facts only): the ISKCON list for Nathdwara on drikpanchang.com (geoname 1261711, 2026), the utsav list on
//! pushtimarg.net (March 2025 to March 2026) and a Patrika report of Nathdwara's Janmashtami of 3 September 2018.
//! The Nathdwara temple's own Tippani could not be read, so no entry has a `haveli` date for an Ekadashi.

use astro::SwissBackend;
use calendar_data::city;
use calendar_data::profile::Profile;
use festivals::{catalogue, load_profiles, load_rules};
use gen::build_year;

fn profile() -> Profile {
    let rules = load_rules().unwrap();
    load_profiles(&catalogue(&rules)).unwrap().remove(0)
}

#[test]
fn profile_is_marked_unverified_and_claims_no_validated_city() {
    let p = profile();
    assert_eq!(p.id, "pushtimarg-nathdwara");
    assert_eq!(p.status, "needs_review");
    assert!(
        p.validated_cities.is_empty(),
        "no city may be validated without a haveli reviewer"
    );
    assert!(p.entries.iter().all(|e| e.status == "needs_review"));
}

#[test]
fn every_date_has_a_source_and_a_parana_has_its_own() {
    for e in &profile().entries {
        assert!(!e.name_en.is_empty() && !e.name_gu.is_empty(), "{}", e.id);
        assert!(!e.references.is_empty() || e.haveli.is_some(), "{}", e.id);
        for s in e.references.iter().chain(e.haveli.iter()) {
            assert!(
                matches!(
                    s.kind.as_str(),
                    "haveli" | "press" | "community" | "iskcon" | "computed"
                ),
                "{}: {}",
                e.id,
                s.kind
            );
            if s.kind == "computed" {
                assert!(s.url.is_empty());
            } else {
                assert!(s.url.starts_with("https://"), "{}: {}", e.id, s.label);
            }
            assert!(
                s.label.len() < 120,
                "labels are short facts, not copied text"
            );
        }
        // The haveli's date must come from the haveli or a report of it, never from a comparison source.
        if let Some(h) = &e.haveli {
            assert!(matches!(h.kind.as_str(), "haveli" | "press"), "{}", e.id);
        }
        // A parana window is its own fact: it needs its own source and a city, and no entry has one yet.
        assert!(e.parana.is_none(), "{}: parana needs validated data", e.id);
    }
}

#[test]
fn no_ekadashi_claims_a_haveli_date_yet() {
    let p = profile();
    let ek: Vec<_> = p.entries.iter().filter(|e| e.kind == "ekadashi").collect();
    assert_eq!(ek.len(), 24);
    assert!(ek.iter().all(|e| e.haveli.is_none()));
}

#[test]
fn at_least_one_date_where_references_disagree() {
    let p = profile();
    let split: Vec<&str> = p
        .entries
        .iter()
        .filter(|e| e.references_disagree())
        .map(|e| e.id.as_str())
        .collect();
    // ISKCON for Nathdwara vs the Smarta sunrise rule, and the Pushtimarg Holi and Dolotsav listing vs the engine.
    for id in [
        "ekadashi_yogini_2026",
        "ekadashi_shravana_putrada_2026",
        "ekadashi_prabodhini_2026",
        "holi_2026",
        "dolotsav_2026",
    ] {
        assert!(split.contains(&id), "{id} should disagree: {split:?}");
    }
    // Where the references agree there is no disagreement flag.
    assert!(!split.contains(&"janmashtami_2025"));
}

#[test]
fn computed_references_match_the_engine() {
    // The "computed" column is KaalChakra's own Smarta date for Ahmedabad: it must equal what the engine produces.
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    let c = city("ahmedabad").unwrap();
    let p = profile();
    for y in [2018, 2025, 2026] {
        let data = build_year(&eph, &rules, c, y);
        for e in p.entries.iter().filter(|e| e.year == y) {
            for r in e.references.iter().filter(|r| r.kind == "computed") {
                let on_day: Vec<_> = data
                    .days
                    .iter()
                    .filter(|d| d.festivals.contains(&e.rule_id))
                    .map(|d| d.date.as_str())
                    .collect();
                assert!(
                    on_day.contains(&r.date.as_str()),
                    "{}: engine has {on_day:?}, data says {}",
                    e.id,
                    r.date
                );
            }
        }
    }
}

#[test]
fn every_entry_with_a_rule_id_names_a_real_rule() {
    let rules = load_rules().unwrap();
    for e in &profile().entries {
        assert!(rules.iter().any(|r| r.id == e.rule_id), "{}", e.rule_id);
    }
}
