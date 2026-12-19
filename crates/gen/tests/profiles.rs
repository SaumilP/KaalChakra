//! Guards for the tradition profiles: they must never claim more than their sources support.
//!
//! Sources (facts only): the Nathdwara Tippani for VS 2083 (Mar 2026 to Apr 2027, hosted on pushtimarg.net), the ISKCON
//! list for Nathdwara on drikpanchang.com (geoname 1261711, 2026), the utsav list on pushtimarg.net (March 2025 to
//! March 2026) and a Patrika report of Nathdwara's Janmashtami of 3 September 2018.
//! The Tippani states no Ekadashi parana, so no entry carries a validated `parana`.

use astro::SwissBackend;
use calendar_data::city;
use calendar_data::profile::Profile;
use festivals::{catalogue, load_content, load_day_notes, load_profiles, load_rules};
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
fn every_ekadashi_in_the_tippani_range_has_a_haveli_date() {
    let p = profile();
    let ek: Vec<_> = p.entries.iter().filter(|e| e.kind == "ekadashi").collect();
    assert_eq!(ek.len(), 31, "24 for 2026 plus 7 from Jan to Apr 2027");
    for e in &ek {
        let covered = e.sort_date().is_some_and(|d| d >= "2026-03-19");
        assert_eq!(e.haveli.is_some(), covered, "{}", e.id);
        if let Some(h) = &e.haveli {
            assert_eq!(h.kind, "haveli");
            assert!(h.url.ends_with("Tippni-2083-Final.pdf"), "{}", e.id);
        }
    }
}

#[test]
fn a_haveli_date_matches_a_day_note_of_the_same_day() {
    let notes = &load_day_notes().unwrap()[0];
    for e in profile().entries.iter().filter(|e| {
        e.haveli
            .as_ref()
            .is_some_and(|h| h.url.ends_with("Tippni-2083-Final.pdf"))
    }) {
        let h = e.haveli.as_ref().unwrap();
        let day: Vec<_> = notes.days.iter().filter(|d| d.date == h.date).collect();
        assert!(!day.is_empty(), "{}: no note on {}", e.id, h.date);
        assert!(
            day.iter()
                .any(|d| d.rule_id == e.rule_id || d.kind == "ekadashi" || d.kind == "utsav"),
            "{}",
            e.id
        );
    }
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
        "ekadashi_padmini_2026",
        "ekadashi_vijaya_2027",
        "ram_navami_2026",
        "rath_yatra_2026",
        "dhanteras_2026",
        "annakut_2026",
        "snan_yatra_2026",
        "pavitra_dwadashi_2026",
        "vaman_dwadashi_2026",
        "holi_2027",
        "holi_2026",
        "dolotsav_2026",
    ] {
        assert!(split.contains(&id), "{id} should disagree: {split:?}");
    }
    // Where the references agree there is no disagreement flag.
    assert!(!split.contains(&"janmashtami_2025"));
    assert!(!split.contains(&"ekadashi_kamada_2026"));
    assert!(!split.contains(&"diwali_2026"));
    assert!(!split.contains(&"gopashtami_2026"));
    assert!(!split.contains(&"gusainji_prakatyotsav_2027"));
}

#[test]
fn computed_references_match_the_engine() {
    // The "computed" column is KaalChakra's own Smarta date for Ahmedabad: it must equal what the engine produces.
    let eph = SwissBackend::new().unwrap();
    let rules = load_rules().unwrap();
    let c = city("ahmedabad").unwrap();
    let p = profile();
    for y in [2018, 2025, 2026, 2027] {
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

#[test]
fn day_notes_are_sourced_dated_in_range_and_never_verified() {
    let n = &load_day_notes().unwrap()[0];
    let rules = load_rules().unwrap();
    assert_eq!(n.profile, "pushtimarg-nathdwara");
    assert_eq!(n.source.status, "needs_review");
    assert_eq!(n.source.translations, "claude_draft");
    assert!(n.source.pdf_url.starts_with("https://pushtimarg.net/"));
    assert_eq!(n.source.pdf_sha256.len(), 64);
    assert!(n.days.len() > 100);
    let mut last = "";
    for d in &n.days {
        assert!(
            d.date.as_str() >= n.source.covers_from.as_str(),
            "{}",
            d.date
        );
        assert!(d.date.as_str() <= n.source.covers_to.as_str(), "{}", d.date);
        assert!(d.date.as_str() >= last, "notes are in date order");
        last = &d.date;
        assert_eq!(d.status, "needs_review");
        assert!(
            !d.hi.is_empty() && !d.gu.is_empty() && !d.en.is_empty(),
            "{}",
            d.date
        );
        assert!(
            d.hi.chars().count() < 200,
            "short facts, not copied text: {}",
            d.date
        );
        assert!(d.en.len() < 260, "{}", d.date);
        assert!(["shukla", "krishna"].contains(&d.paksha.as_str()));
        assert!((1..=15).contains(&d.tithi) || d.tithi == 30, "{}", d.date);
        assert!(
            [
                "ekadashi",
                "vrat",
                "utsav",
                "janmotsav",
                "patotsav",
                "seva",
                "niyam",
                "punya",
                "sankranti",
                "parana"
            ]
            .contains(&d.kind.as_str()),
            "{}",
            d.kind
        );
        assert!(["annual", "adhik", "occasional"].contains(&d.recurrence.as_str()));
        if !d.rule_id.is_empty() {
            assert!(rules.iter().any(|r| r.id == d.rule_id), "{}", d.rule_id);
        }
        for t in d.time.iter().chain(d.parana_before.iter()) {
            let (h, m) = t.split_once(':').expect("HH:MM");
            assert!(h.len() == 2 && m.len() == 2 && h < "24" && m < "60", "{t}");
        }
        // A parana time is only ever stated on a parana note, and a parana note must state one.
        assert_eq!(d.kind == "parana", d.parana_before.is_some(), "{}", d.date);
        assert!(d.pdf_page.is_some() || d.source.as_deref() == Some("month-page"));
    }
    // The booklet states exactly one parana: Ram Navami's, 28 Mar 2026, before 08:47.
    let par: Vec<_> = n.days.iter().filter(|d| d.kind == "parana").collect();
    assert_eq!(par.len(), 1);
    assert_eq!(par[0].date, "2026-03-28");
    assert_eq!(par[0].parana_before.as_deref(), Some("08:47"));
}

#[test]
fn rare_days_are_marked_and_adhik_notes_fall_in_the_adhik_month() {
    let n = &load_day_notes().unwrap()[0];
    let adhik: Vec<_> = n.days.iter().filter(|d| d.recurrence == "adhik").collect();
    assert!(!adhik.is_empty());
    for d in adhik {
        assert!(
            ("2026-05-17".."2026-06-16").contains(&d.date.as_str()),
            "{}",
            d.date
        );
    }
    assert!(n.days.iter().any(|d| d.recurrence == "occasional"));
}

#[test]
fn copied_pages_have_a_source_link_and_every_reference_resolves() {
    let c = &load_content().unwrap()[0];
    let rules = load_rules().unwrap();
    assert_eq!(c.source.site, "https://pushtimarg.net/");
    assert!(
        c.source.licence.starts_with("unknown"),
        "the licence status must stay explicit"
    );
    assert_eq!(c.pages.len(), 35);
    let mut ids = std::collections::HashSet::new();
    for p in &c.pages {
        assert!(ids.insert(p.id.as_str()), "duplicate page {}", p.id);
        assert!(
            p.source_url.starts_with("https://pushtimarg.net/") && p.source_url.ends_with('/'),
            "{}: every copy carries its source link",
            p.id
        );
        assert!(!p.title_en.is_empty() && p.text_en.len() > 40, "{}", p.id);
        for r in &p.rule_ids {
            assert!(
                rules.iter().any(|x| &x.id == r),
                "{}: unknown festival {r}",
                p.id
            );
        }
        if !p.image.is_empty() {
            let path = format!(
                "{}/../../apps/web/assets/{}",
                env!("CARGO_MANIFEST_DIR"),
                p.image
            );
            let len = std::fs::metadata(&path)
                .unwrap_or_else(|_| panic!("missing {path}"))
                .len();
            assert!(len < 80_000, "{}: pictures stay small", p.id);
            assert!(
                p.image_origin.starts_with("https://"),
                "{}: picture needs its origin",
                p.id
            );
        }
    }
    // Day notes only point at pages that exist.
    for d in &load_day_notes().unwrap()[0].days {
        for id in &d.content {
            assert!(ids.contains(id.as_str()), "{}: unknown page {id}", d.date);
        }
    }
    // Every page is reachable: from a festival it explains or from a day note.
    let notes = load_day_notes().unwrap();
    let used: std::collections::HashSet<_> = notes[0]
        .days
        .iter()
        .flat_map(|d| d.content.iter().map(String::as_str))
        .collect();
    for p in &c.pages {
        assert!(
            !p.rule_ids.is_empty() || used.contains(p.id.as_str()),
            "{} is orphaned",
            p.id
        );
    }
}

#[test]
fn vaishnav_filter_covers_the_pushtimarg_festival_list() {
    let rules = load_rules().unwrap();
    let tagged = |id: &str| {
        rules
            .iter()
            .any(|r| r.id == id && r.tags.iter().any(|t| t == "vaishnav"))
    };
    for c in &load_content().unwrap()[0].pages {
        for r in &c.rule_ids {
            assert!(
                tagged(r),
                "{r} is explained by a Pushtimarg page but not tagged vaishnav"
            );
        }
    }
    // Every Ekadashi is a Vaishnav observance.
    for r in rules.iter().filter(|r| r.id.starts_with("ekadashi_")) {
        assert!(r.tags.iter().any(|t| t == "vaishnav"), "{}", r.id);
    }
}
