//! Lunisolar new years (Ugadi, Gudi Padwa, Bestu Varas) and the regional metadata file.
//!
//! Sources (checked by the panchang-verifier agent): timeanddate.com/holidays/india/gudi-padwa (2020-2026), Wikipedia
//! Ugadi (2025, 2026), Drik Panchang (2017, 2018), Mumbailive (2017), hindupad.com (2016), ibtimes.co.in (2018),
//! Statesman (2019); Bestu Varas from officeholidays.com (Gujarat) and Gujarati news reports.

use astro::SwissBackend;
use calendar_data::regional::Region;
use calendar_data::{city, YearData};
use festivals::load_rules;
use gen::{build_year, regional::build_regional};

fn year(id: &str, y: i32) -> YearData {
    let eph = SwissBackend::new().unwrap();
    build_year(&eph, &load_rules().unwrap(), city(id).unwrap(), y)
}

#[test]
fn ugadi_and_gudi_padwa() {
    // (year, month-day). 2017 is the skipped-Pratipada case (it starts 08:27 IST on 28 March and ends before the
    // next sunrise): Mumbailive and Drik give 28 March, some Gulf and European listings 29 March (docs/REVIEW.md).
    let expected = [
        (2016, "04-08"),
        (2017, "03-28"),
        (2018, "03-18"),
        (2019, "04-06"),
        (2020, "03-25"),
        (2021, "04-13"),
        (2022, "04-02"),
        (2023, "03-22"),
        (2024, "04-09"),
        (2025, "03-30"),
        (2026, "03-19"),
    ];
    for (y, md) in expected {
        let d = year("pune", y);
        let idx = Region::Maharashtra.new_year_days(&d.days);
        let got: Vec<&str> = idx.iter().map(|&i| &d.days[i].date[5..]).collect();
        assert_eq!(got, vec![md], "Gudi Padwa {y}");
    }
}

#[test]
fn gujarati_new_year_follows_diwali() {
    for (y, md) in [(2023, "11-14"), (2024, "11-02"), (2025, "10-22")] {
        let d = year("ahmedabad", y);
        let idx = Region::Gujarat.new_year_days(&d.days);
        let got: Vec<&str> = idx.iter().map(|&i| &d.days[i].date[5..]).collect();
        assert_eq!(got, vec![md], "Bestu Varas {y}");
    }
}

#[test]
fn regional_metadata_for_2025() {
    let eph = SwissBackend::new().unwrap();
    let c = city("chennai").unwrap();
    let r = build_regional(&eph, c, &year("chennai", 2025));
    let ugadi = r.lunisolar.iter().find(|n| n.region == "telugu").unwrap();
    assert_eq!(ugadi.date, "2025-03-30");
    assert_eq!(ugadi.era, "shaka");
    assert_eq!(ugadi.era_year, 1947);
    assert_eq!(ugadi.samvatsara, "vishvavasu");
    let north = r
        .lunisolar
        .iter()
        .find(|n| n.region == "north_india")
        .unwrap();
    assert_eq!(
        (north.month_system.as_str(), north.era_year),
        ("purnimanta", 2082)
    );
    let tamil = r.solar.iter().find(|s| s.system == "tamil").unwrap();
    let m1 = tamil.months.iter().find(|m| m.month == 1).unwrap();
    assert_eq!(
        (m1.id.as_str(), m1.date.as_str()),
        ("chithirai", "2025-04-14")
    );
    assert_eq!(tamil.samvatsara.as_deref(), Some("vishvavasu"));
    let mal = r.solar.iter().find(|s| s.system == "malayalam").unwrap();
    // Kollam year 1201 begins at Chingam in August 2025.
    assert_eq!(mal.era_year, 1201);
    let ben = r.solar.iter().find(|s| s.system == "bengali").unwrap();
    assert_eq!(ben.era_year, 1432);
}
