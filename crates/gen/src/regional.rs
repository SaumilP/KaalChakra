//! `api/v1/{city}/regional/{year}.json`: regional calendar metadata derived from the year file and the
//! sankranti times. No day records are duplicated.

use crate::{location, utc_offset_minutes, wall_minutes};
use astro::{julian_day, SwissBackend};
use calendar_data::regional::{
    samvatsara, samvatsara_id, LunisolarNewYear, Region, RegionalYear, SolarCalendarYear,
    SolarMonthEntry, SolarSystem,
};
use calendar_data::{City, YearData, SCHEMA_VERSION};
use panchang::day_panchang;
use panchang::regional::{solar_months, DayTimes};

fn iso((y, m, d): (i32, u32, u32)) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// Build the regional metadata for one city-year. `year` must be the year file of the same city and year.
pub fn build_regional(eph: &SwissBackend, c: &City, year: &YearData) -> RegionalYear {
    let mut lunisolar = Vec::new();
    for region in Region::ALL {
        for i in region.new_year_days(&year.days) {
            let day = &year.days[i];
            lunisolar.push(LunisolarNewYear {
                region: region.id().to_string(),
                month_system: region.month_system().id().to_string(),
                era: region.primary_era().id().to_string(),
                date: day.date.clone(),
                // The new year day is the first of the new year: Gujarat's Vikram year has already advanced on
                // Kartik Shukla 1 (the record's own number), Chaitra-based eras advance on Chaitra Shukla 1.
                era_year: calendar_data::regional::era_year(day, region.primary_era()),
                samvatsara: samvatsara_id(samvatsara(day.shaka)).to_string(),
            });
        }
    }

    let times = |(y, m, d): (i32, u32, u32)| {
        let offset = utc_offset_minutes(c, y, m, d);
        let p = day_panchang(eph, y, m, d, &location(c, offset))?;
        let date_jd = julian_day(y, m, d as f64);
        Ok(DayTimes {
            utc_offset: offset,
            sunrise: wall_minutes(c, p.sunrise, date_jd),
            sunset: wall_minutes(c, p.sunset, date_jd),
        })
    };
    let mut solar = Vec::new();
    for system in SolarSystem::ALL {
        let months = solar_months(eph, system, year.year, times).expect("solar months");
        let ids = system.month_ids();
        let in_year: Vec<SolarMonthEntry> = months
            .starts
            .iter()
            .filter(|s| s.date.0 == year.year)
            .map(|s| SolarMonthEntry {
                month: s.month,
                id: ids[usize::from(s.month) - 1].to_string(),
                date: iso(s.date),
            })
            .collect();
        let start = months.year_start(year.year).expect("year start");
        let era_year = system.era_year(start, start);
        solar.push(SolarCalendarYear {
            system: system.id().to_string(),
            era_year,
            // Tamil years carry the 60-year name of the Shaka year that starts at Mesha sankranti.
            samvatsara: (system == SolarSystem::Tamil)
                .then(|| samvatsara_id(samvatsara(era_year)).to_string()),
            months: in_year,
        });
    }
    RegionalYear {
        schema: SCHEMA_VERSION,
        city: c.id.to_string(),
        year: year.year,
        lunisolar,
        solar,
    }
}
