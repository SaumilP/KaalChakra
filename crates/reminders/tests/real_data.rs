//! Reminders and snapshots against the real generator output (Ahmedabad and London, 2026).

use std::sync::OnceLock;

use astro::SwissBackend;
use calendar_data::{city, FestivalInfo, YearData};
use festivals::{catalogue, load_rules};
use reminders::date::Civil;
use reminders::{ics, schedule, snapshot, snapshot_json, Preferences, QuietHours, Snapshot};

struct Fixture {
    ahmedabad: Vec<YearData>,
    london: Vec<YearData>,
    info: Vec<FestivalInfo>,
}

fn fixture() -> &'static Fixture {
    static F: OnceLock<Fixture> = OnceLock::new();
    F.get_or_init(|| {
        let eph = SwissBackend::new().expect("ephemeris");
        let rules = load_rules().expect("rules");
        let year = |id: &str, y: i32| gen::build_year(&eph, &rules, city(id).unwrap(), y);
        Fixture {
            ahmedabad: vec![year("ahmedabad", 2026), year("ahmedabad", 2027)],
            london: vec![year("london", 2026)],
            info: catalogue(&rules),
        }
    })
}

fn civil(s: &str) -> Civil {
    Civil::parse(s).unwrap()
}

/// 2026-11-01T00:00Z, well before the Diwali week.
const NOW: i64 = 20_758 * 1440;

#[test]
fn diwali_2026_reminders_are_in_local_time_with_correct_utc() {
    let f = fixture();
    let prefs = Preferences {
        lang: "en".into(),
        ..Preferences::default()
    };
    let r = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-11-01"), NOW);
    let diwali: Vec<_> = r.iter().filter(|x| x.id.contains(":diwali:")).collect();
    assert_eq!(diwali.len(), 2, "{diwali:#?}");
    // Diwali 2026 is Sunday 8 November (see docs/REVIEW.md for the source list).
    assert_eq!(diwali[0].when_local, "2026-11-07T19:00");
    assert_eq!(diwali[0].when_utc, "2026-11-07T13:30Z");
    assert_eq!(diwali[0].utc_offset, 330);
    assert_eq!(diwali[1].when_local, "2026-11-08T07:00");
    assert_eq!(diwali[1].when_utc, "2026-11-08T01:30Z");
    assert!(diwali[0].body.starts_with("Tomorrow"));
    assert!(diwali[1].body.starts_with("Today") && diwali[1].body.contains("Sunday"));
    assert_eq!(diwali[0].tag, "festival");
}

#[test]
fn schedule_is_sorted_unique_capped_and_deterministic() {
    let f = fixture();
    let prefs = Preferences {
        rahu_alert_lead_minutes: Some(15),
        daily_summary_at: Some(7 * 60 + 30),
        max_pending: 40,
        ..Preferences::default()
    };
    let a = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-11-01"), NOW);
    let b = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-11-01"), NOW);
    assert_eq!(a, b);
    assert_eq!(a.len(), 40);
    assert!(a
        .windows(2)
        .all(|w| w[0].epoch_minutes <= w[1].epoch_minutes));
    let mut ids: Vec<_> = a.iter().map(|r| &r.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), a.len());
    assert!(a.iter().all(|r| r.epoch_minutes > NOW));
    for r in &a {
        // local wall clock minus the offset must equal the UTC instant
        let local = Civil::parse(&r.when_local[..10]).unwrap().to_days() * 1440
            + i64::from(r.when_local[11..13].parse::<i32>().unwrap()) * 60
            + i64::from(r.when_local[14..16].parse::<i32>().unwrap());
        assert_eq!(local - i64::from(r.utc_offset), r.epoch_minutes, "{r:?}");
    }
    // the cap keeps the earliest reminders
    let all = schedule(
        &Preferences {
            max_pending: 1000,
            ..prefs.clone()
        },
        &f.ahmedabad,
        &f.info,
        civil("2026-11-01"),
        NOW,
    );
    assert_eq!(&all[..40], &a[..]);
}

#[test]
fn past_reminders_are_dropped() {
    let f = fixture();
    let prefs = Preferences::default();
    let late = civil("2026-11-08").to_days() * 1440 + 12 * 60;
    let r = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-11-08"), late);
    assert!(r.iter().all(|x| x.epoch_minutes > late));
}

#[test]
fn tradition_filter_and_vrat_toggles() {
    let f = fixture();
    let jain_only = Preferences {
        traditions: vec!["jain".into()],
        holidays: false,
        vrats: reminders::VratPrefs {
            ekadashi: false,
            pradosh: false,
            sankashti: false,
            amavasya: false,
            purnima: false,
        },
        look_ahead_days: 365,
        max_pending: 10_000,
        ..Preferences::default()
    };
    let r = schedule(&jain_only, &f.ahmedabad, &f.info, civil("2026-01-01"), 0);
    assert!(!r.is_empty());
    assert!(r.iter().all(|x| x.tag == "festival"));
    assert!(
        !r.iter().any(|x| x.id.contains(":diwali:"))
            || f.info
                .iter()
                .any(|i| i.id == "diwali" && i.tags.contains(&"jain".to_string()))
    );

    let ekadashi = Preferences {
        look_ahead_days: 60,
        ..Preferences::default()
    };
    let r = schedule(&ekadashi, &f.ahmedabad, &f.info, civil("2026-11-01"), NOW);
    assert!(r.iter().any(|x| x.id.starts_with("vrat:ekadashi_")));
}

#[test]
fn quiet_hours_shift_reminders_and_drop_rahu_alerts() {
    let f = fixture();
    let prefs = Preferences {
        // 07:00 morning reminders and 19:00 eve reminders both fall in quiet hours 18:00-09:00
        quiet_hours: Some(QuietHours {
            start: 18 * 60,
            end: 9 * 60,
        }),
        rahu_alert_lead_minutes: Some(10),
        ..Preferences::default()
    };
    let r = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-11-01"), NOW);
    for x in &r {
        let mm: i32 = x.when_local[11..13].parse::<i32>().unwrap() * 60
            + x.when_local[14..16].parse::<i32>().unwrap();
        assert!(
            (9 * 60..18 * 60).contains(&mm),
            "{x:?} is inside quiet hours"
        );
    }
    let diwali: Vec<_> = r
        .iter()
        .filter(|x| x.id.contains(":diwali:"))
        .map(|x| x.when_local.as_str())
        .collect();
    // 19:00 on the 7th moves to 09:00 on the 8th; 07:00 on the 8th moves to 09:00 the same day (same id key, so one remains)
    assert_eq!(diwali, ["2026-11-08T09:00"]);
    // Rahu kaal mid-afternoon on some weekdays is outside quiet hours and kept; morning ones (before 09:00) are dropped
    assert!(r
        .iter()
        .all(|x| x.tag != "rahu" || x.when_local[11..13].parse::<i32>().unwrap() >= 9));
}

#[test]
fn dst_change_in_london_keeps_wall_clock_and_shifts_utc() {
    let f = fixture();
    let prefs = Preferences {
        city: "london".into(),
        traditions: vec![],
        daily_summary_at: Some(9 * 60),
        offsets: vec![],
        look_ahead_days: 6,
        ..Preferences::default()
    };
    // clocks went forward on 2026-03-29 (01:00 UTC)
    let r = schedule(&prefs, &f.london, &f.info, civil("2026-03-26"), 0);
    let s: Vec<_> = r.iter().filter(|x| x.tag == "summary").collect();
    assert_eq!(s.len(), 7);
    assert!(s.iter().all(|x| x.when_local.ends_with("T09:00")));
    let by_date = |d: &str| s.iter().find(|x| x.when_local.starts_with(d)).unwrap();
    assert_eq!(by_date("2026-03-28").utc_offset, 0);
    assert_eq!(by_date("2026-03-29").utc_offset, 60);
    assert_eq!(by_date("2026-03-28").when_utc, "2026-03-28T09:00Z");
    assert_eq!(by_date("2026-03-29").when_utc, "2026-03-29T08:00Z");
    // 23 real hours between the two 09:00 local reminders
    assert_eq!(
        by_date("2026-03-29").epoch_minutes - by_date("2026-03-28").epoch_minutes,
        23 * 60
    );
}

#[test]
fn year_boundary_and_missing_data() {
    let f = fixture();
    let prefs = Preferences {
        daily_summary_at: Some(8 * 60),
        offsets: vec![],
        look_ahead_days: 10,
        ..Preferences::default()
    };
    let r = schedule(&prefs, &f.ahmedabad, &f.info, civil("2026-12-28"), 0);
    assert_eq!(r.len(), 11);
    assert!(r.iter().any(|x| x.when_local.starts_with("2027-01-02")));
    // outside the generated years there is simply nothing to schedule
    assert!(schedule(&prefs, &f.ahmedabad, &f.info, civil("2040-01-01"), 0).is_empty());
}

#[test]
fn snapshot_has_today_plus_seven_and_round_trips() {
    let f = fixture();
    for lang in ["gu", "en"] {
        let prefs = Preferences {
            lang: lang.into(),
            ..Preferences::default()
        };
        let s = snapshot(&prefs, &f.ahmedabad, &f.info, civil("2026-12-28")).unwrap();
        assert_eq!(s.version, 1);
        assert_eq!(s.days.len(), 8);
        assert_eq!(s.days[0].date, "2026-12-28");
        assert_eq!(s.days[4].date, "2027-01-01");
        assert_eq!(s.refresh_after_utc, "2026-12-28T18:30Z");
        let json = snapshot_json(&s);
        assert!(
            json.len() < 8 * 1024,
            "snapshot should stay small, got {} bytes",
            json.len()
        );
        let back: Snapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
    }
    let en = snapshot(
        &Preferences {
            lang: "en".into(),
            ..Preferences::default()
        },
        &f.ahmedabad,
        &f.info,
        civil("2026-11-08"),
    )
    .unwrap();
    assert_eq!(en.days[0].weekday_name, "Sunday");
    assert!(en.days[0]
        .festivals
        .iter()
        .any(|x| x.id == "diwali" && x.name.contains("Diwali")));
    assert!(en.days[0].rahu_start < en.days[0].rahu_end);
    let gu = snapshot(
        &Preferences::default(),
        &f.ahmedabad,
        &f.info,
        civil("2026-11-08"),
    )
    .unwrap();
    assert_eq!(gu.days[0].weekday_name, "રવિવાર");
    assert!(snapshot(
        &Preferences::default(),
        &f.ahmedabad,
        &f.info,
        civil("2040-01-01")
    )
    .is_none());
}

#[test]
fn ics_alarms_work_on_generated_feeds() {
    let f = fixture();
    let feed = gen::ics(
        city("ahmedabad").unwrap(),
        "all",
        &f.ahmedabad[..1],
        &f.info,
    );
    let with = ics::add_alarms(&feed, ics::Trigger::AfterStart(7 * 60));
    let events = feed.matches("BEGIN:VEVENT").count();
    assert!(events > 50);
    assert_eq!(with.matches("BEGIN:VALARM").count(), events);
    assert_eq!(with.matches("END:VALARM").count(), events);
    assert!(with.starts_with("BEGIN:VCALENDAR\r\n") && with.ends_with("END:VCALENDAR\r\n"));
}

#[test]
fn negative_offsets_roll_utc_into_the_next_day() {
    let f = fixture();
    let mut years = f.london.clone();
    years[0].days.iter_mut().for_each(|d| d.utc_offset = -480); // Pacific standard time
    let prefs = Preferences {
        daily_summary_at: Some(20 * 60),
        offsets: vec![],
        look_ahead_days: 0,
        ..Preferences::default()
    };
    let r = schedule(&prefs, &years, &f.info, civil("2026-06-10"), 0);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].when_local, "2026-06-10T20:00");
    assert_eq!(r[0].when_utc, "2026-06-11T04:00Z");
}
