//! KalaChakra data generator.
//!
//! ```text
//! cargo run --release -p gen -- --out dist --from 2016 --to 2036 [--cities ahmedabad,vadodara] [--ayanamsa lahiri|raman|kp]
//! ```
//!
//! Writes the static API: `api/v1/cities.json`, `api/v1/festivals.json`, `api/v1/meta.json`,
//! `api/v1/{city}/{year}.json` and subscribable calendars `ics/{city}/{tradition}.ics`.

use astro::{Ayanamsa, SwissBackend};
use calendar_data::{city, City, YearData, CITIES, FIRST_YEAR, LAST_YEAR, SCHEMA_VERSION};
use festivals::{catalogue, load_rules};
use gen::{build_year, ics, write};
use std::path::PathBuf;

struct Args {
    out: PathBuf,
    from: i32,
    to: i32,
    cities: Vec<&'static City>,
    ayanamsa: Ayanamsa,
}

fn parse_args() -> Args {
    let mut out = PathBuf::from("dist");
    let (mut from, mut to) = (FIRST_YEAR, LAST_YEAR);
    let mut cities: Vec<&'static City> = CITIES.iter().collect();
    let mut ayanamsa = Ayanamsa::Lahiri;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = PathBuf::from(it.next().expect("--out needs a path")),
            "--from" => {
                from = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--from needs a year")
            }
            "--to" => {
                to = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--to needs a year")
            }
            "--cities" => {
                cities = it
                    .next()
                    .expect("--cities needs a list")
                    .split(',')
                    .map(|id| city(id).unwrap_or_else(|| panic!("unknown city {id}")))
                    .collect()
            }
            "--ayanamsa" => {
                let id = it.next().expect("--ayanamsa needs lahiri, raman or kp");
                ayanamsa =
                    Ayanamsa::from_id(&id).unwrap_or_else(|| panic!("unknown ayanamsa {id}"));
            }
            other => panic!("unknown argument {other}"),
        }
    }
    Args {
        out,
        from,
        to,
        cities,
        ayanamsa,
    }
}

/// First year included in the `.ics` feeds.
const ICS_FIRST_YEAR: i32 = 2024;

fn main() {
    let args = parse_args();
    let eph = SwissBackend::with_ayanamsa(args.ayanamsa).expect("ephemeris");
    let rules = load_rules().expect("festival rules");
    let info = catalogue(&rules);
    let api = args.out.join("api/v1");

    write(
        api.join("cities.json"),
        serde_json::to_vec(&CITIES.to_vec()).unwrap(),
    );
    write(
        api.join("festivals.json"),
        serde_json::to_vec(&info).unwrap(),
    );
    write(
        api.join("meta.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema": SCHEMA_VERSION, "first_year": args.from, "last_year": args.to,
            "ayanamsa": args.ayanamsa.id(), "month_system": "amanta", "ephemeris": "swiss-ephemeris (moshier)",
        }))
        .unwrap(),
    );

    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let jobs: Vec<(&City, i32)> = args
        .cities
        .iter()
        .flat_map(|c| (args.from..=args.to).map(move |y| (*c, y)))
        .collect();
    let results = std::sync::Mutex::new(Vec::<YearData>::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some((c, year)) = jobs.get(i) else { break };
                let data = build_year(&eph, &rules, c, *year);
                write(
                    api.join(format!("{}/{}.json", c.id, year)),
                    serde_json::to_vec(&data).unwrap(),
                );
                eprintln!("{} {} done", c.id, year);
                results.lock().unwrap().push(data);
            });
        }
    });
    let mut all = results.into_inner().unwrap();
    all.sort_by_key(|y| (y.city.clone(), y.year));

    for c in &args.cities {
        // Calendar feeds only cover recent and future years; the JSON API has the full range.
        let years: Vec<YearData> = all
            .iter()
            .filter(|y| y.city == c.id && y.year >= ICS_FIRST_YEAR)
            .cloned()
            .collect();
        for tradition in ["all", "hindu", "gujarati", "jain", "vrat", "holiday"] {
            write(
                args.out.join(format!("ics/{}/{}.ics", c.id, tradition)),
                ics(c, tradition, &years, &info),
            );
        }
    }
}
