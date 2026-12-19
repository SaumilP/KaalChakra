//! KaalChakra data generator.
//!
//! ```text
//! cargo run --release -p gen -- --out dist --from 2016 --to 2036 [--cities ahmedabad,vadodara] [--ayanamsa lahiri|raman|kp]
//! ```
//!
//! Writes the static API: `api/v1/cities.json`, `api/v1/festivals.json`, `api/v1/meta.json`,
//! `api/v1/{city}/{year}.json`, `api/v1/{city}/{year}.min.json`, `api/v1/{city}/{year}/{MM}.json`,
//! `api/v1/{city}/today.json`, `api/v1/{city}/next-festivals.json`, the OpenAPI and JSON Schema files,
//! share cards `share/{city}/{date}[.en].{svg,png}` and subscribable calendars `ics/{city}/{tradition}.ics`.
//!
//! Extra flags: `--today YYYY-MM-DD` (date for today.json, default: now), `--share-cities a,b|none`,
//! `--share-days N` (share cards cover `today` and the N-1 days after it, default 90, for a few cities;
//! see `DEFAULT_SHARE_CITIES`).
//!
//! `--part static|dynamic|all` (default `all`) splits the output so the slow, input-only half can be prebuilt:
//! `static` is everything that depends only on the engine, rules and city list; `dynamic` is what depends on the
//! date (`today.json`, `next-festivals.json`, share cards) and only needs the years around `--today`.
//! See docs/deploy.md.

use astro::{Ayanamsa, SwissBackend};
use calendar_data::{city, City, YearData, CITIES, FIRST_YEAR, LAST_YEAR, SCHEMA_VERSION};
use festivals::{catalogue, load_rules};
use gen::{build_year, endpoints, ics, share, utc_offset_minutes, write};
use i18n::Lang;
use std::path::{Path, PathBuf};

trait WithExt {
    fn with_extension_str(&self, ext: &str) -> PathBuf;
}

impl WithExt for PathBuf {
    /// Append `.ext` (unlike `with_extension`, keeps dots already in the name such as `.en`).
    fn with_extension_str(&self, ext: &str) -> PathBuf {
        let mut s = self.clone().into_os_string();
        s.push(".");
        s.push(ext);
        Path::new(&s).to_path_buf()
    }
}

struct Args {
    out: PathBuf,
    from: i32,
    to: i32,
    cities: Vec<&'static City>,
    today: Option<String>,
    share_cities: Vec<&'static City>,
    share_days: usize,
    ayanamsa: Ayanamsa,
    /// Write the input-only files (catalogues, yearly data, `.ics`).
    emit_static: bool,
    /// Write the date-dependent files (`today.json`, `next-festivals.json`, share cards).
    emit_dynamic: bool,
}

/// Cities that get share cards by default (a card is about 30 KB, so the set stays small).
const DEFAULT_SHARE_CITIES: [&str; 4] = ["ahmedabad", "vadodara", "surat", "rajkot"];
/// Default share-card window in days (the cards are about 27 KB each, two languages per day).
const DEFAULT_SHARE_DAYS: usize = 90;

fn city_list(list: &str) -> Vec<&'static City> {
    if list == "none" {
        return Vec::new();
    }
    list.split(',')
        .map(|id| city(id).unwrap_or_else(|| panic!("unknown city {id}")))
        .collect()
}

fn parse_args() -> Args {
    let mut out = PathBuf::from("dist");
    let (mut from, mut to) = (FIRST_YEAR, LAST_YEAR);
    let mut cities: Vec<&'static City> = CITIES.iter().collect();
    let mut today = None;
    let mut share_cities: Option<Vec<&'static City>> = None;
    let mut share_days = DEFAULT_SHARE_DAYS;
    let mut ayanamsa = Ayanamsa::Lahiri;
    let (mut emit_static, mut emit_dynamic) = (true, true);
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
            "--cities" => cities = city_list(&it.next().expect("--cities needs a list")),
            "--today" => today = Some(it.next().expect("--today needs YYYY-MM-DD")),
            "--share-cities" => {
                share_cities = Some(city_list(&it.next().expect("--share-cities needs a list")))
            }
            "--share-days" => {
                share_days = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--share-days needs a count")
            }
            "--ayanamsa" => {
                let id = it.next().expect("--ayanamsa needs lahiri, raman or kp");
                ayanamsa =
                    Ayanamsa::from_id(&id).unwrap_or_else(|| panic!("unknown ayanamsa {id}"));
            }
            "--part" => match it.next().as_deref() {
                Some("static") => (emit_static, emit_dynamic) = (true, false),
                Some("dynamic") => (emit_static, emit_dynamic) = (false, true),
                Some("all") => (emit_static, emit_dynamic) = (true, true),
                _ => panic!("--part needs static, dynamic or all"),
            },
            other => panic!("unknown argument {other}"),
        }
    }
    Args {
        out,
        from,
        to,
        cities,
        today,
        share_cities: share_cities.unwrap_or_else(|| city_list(&DEFAULT_SHARE_CITIES.join(","))),
        share_days,
        ayanamsa,
        emit_static,
        emit_dynamic,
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

    if args.emit_static {
        write(
            api.join("cities.json"),
            serde_json::to_vec(&CITIES.to_vec()).unwrap(),
        );
        write(
            api.join("festivals.json"),
            serde_json::to_vec(&info).unwrap(),
        );
        for p in festivals::load_profiles(&info).expect("profiles") {
            write(
                api.join(format!("profiles/{}.json", p.id)),
                serde_json::to_vec(&p).unwrap(),
            );
        }
        for c in festivals::load_content().expect("copied content") {
            write(
                api.join(format!(
                    "content/{}.json",
                    c.source.id.trim_end_matches("-net")
                )),
                serde_json::to_vec(&c).unwrap(),
            );
        }
        for n in festivals::load_day_notes().expect("tippani day notes") {
            write(
                api.join(format!("profiles/{}-days.json", n.profile)),
                serde_json::to_vec(&n).unwrap(),
            );
        }
        write(
            api.join("meta.json"),
            serde_json::to_vec(&serde_json::json!({
                "schema": SCHEMA_VERSION, "first_year": args.from, "last_year": args.to,
                "ayanamsa": args.ayanamsa.id(), "month_system": "amanta", "ephemeris": "swiss-ephemeris (moshier)",
                "api": "v1", "openapi": "openapi.yaml", "schema_file": "schema/kalachakra-v1.schema.json",
            }))
            .unwrap(),
        );

        write(
            api.join("openapi.yaml"),
            include_str!("../../../api-spec/openapi.yaml"),
        );
        write(
            api.join("schema/kalachakra-v1.schema.json"),
            include_str!("../../../api-spec/schema/kalachakra-v1.schema.json"),
        );
    }

    let renderer = share::Renderer::new();
    // Absolute origin for Open Graph URLs (crawlers need absolute image links). Same variable as the info pages.
    let site = std::env::var("SITE_URL")
        .unwrap_or_else(|_| "https://kaal-chakra-kappa.vercel.app".to_string())
        .trim_end_matches('/')
        .to_string();
    if args.emit_dynamic {
        for lang in share::CARD_LANGS {
            let brand = share::brand_svg(lang);
            let path = share::brand_path(lang);
            write(args.out.join(&path), renderer.png(&brand));
            write(args.out.join(path.replace(".png", ".svg")), brand);
        }
        write(args.out.join("s/share.css"), share::SHARE_PAGE_CSS);
        // One invitation landing page per language (preview = that language's brand card).
        for lang in Lang::ALL {
            write(
                args.out.join(share::invite_page_path(lang)),
                share::invite_page_html(&site, lang),
            );
        }
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    // City-local ISO date the build is for (`--today` overrides the clock).
    let today_for = |c: &City| -> String {
        args.today.clone().unwrap_or_else(|| {
            let utc = endpoints::local_date(now, 0);
            let p: Vec<u32> = utc.split('-').map(|v| v.parse().unwrap()).collect();
            endpoints::local_date(now, utc_offset_minutes(c, p[0] as i32, p[1], p[2]))
        })
    };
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
                if args.emit_static {
                    write(
                        api.join(format!("{}/{}.json", c.id, year)),
                        serde_json::to_vec(&data).unwrap(),
                    );
                    write(
                        api.join(format!("{}/{}.min.json", c.id, year)),
                        serde_json::to_vec(&endpoints::columnar(&data)).unwrap(),
                    );
                    write(
                        api.join(format!("{}/regional/{}.json", c.id, year)),
                        serde_json::to_vec(&gen::regional::build_regional(&eph, c, &data)).unwrap(),
                    );
                    for (m, month) in endpoints::months(&data) {
                        write(
                            api.join(format!("{}/{}/{:02}.json", c.id, year, m)),
                            serde_json::to_vec(&month).unwrap(),
                        );
                    }
                }
                if args.emit_dynamic && args.share_cities.iter().any(|s| s.id == c.id) {
                    let from = today_for(c);
                    let to = endpoints::add_days(&from, args.share_days as i64);
                    for day in data.days.iter().filter(|d| d.date >= from && d.date < to) {
                        // Picture cards exist for `share::CARD_LANGS`; every language gets a preview page
                        // (the other languages show the English card with their own text).
                        for lang in Lang::ALL {
                            if share::CARD_LANGS.contains(&lang) {
                                let svg = share::card_svg(c, day, &info, lang);
                                let base = args.out.join(format!(
                                    "share/{}/{}{}",
                                    c.id,
                                    day.date,
                                    share::card_suffix(lang)
                                ));
                                write(base.with_extension_str("png"), renderer.png(&svg));
                                write(base.with_extension_str("svg"), svg);
                            }
                            // Landing page with Open Graph tags: the link people actually share.
                            write(
                                args.out.join(format!(
                                    "{}/{}/{}.html",
                                    share::page_dir(lang),
                                    c.id,
                                    day.date
                                )),
                                share::share_page_html(&site, c, day, &info, lang),
                            );
                        }
                    }
                }
                eprintln!("{} {} done", c.id, year);
                results.lock().unwrap().push(data);
            });
        }
    });
    let mut all = results.into_inner().unwrap();
    all.sort_by_key(|y| (y.city.clone(), y.year));

    for c in &args.cities {
        let years_of_city: Vec<YearData> = all.iter().filter(|y| y.city == c.id).cloned().collect();
        let today = today_for(c);
        if args.emit_dynamic {
            if let Some(t) = endpoints::today(&years_of_city, &today) {
                write(
                    api.join(format!("{}/today.json", c.id)),
                    serde_json::to_vec(&t).unwrap(),
                );
            }
            if let Some(n) = endpoints::next_festivals(&years_of_city, &info, &today) {
                write(
                    api.join(format!("{}/next-festivals.json", c.id)),
                    serde_json::to_vec(&n).unwrap(),
                );
            }
        }
        if !args.emit_static {
            continue;
        }
        // Calendar feeds only cover recent and future years; the JSON API has the full range.
        let years: Vec<YearData> = all
            .iter()
            .filter(|y| y.city == c.id && y.year >= ICS_FIRST_YEAR)
            .cloned()
            .collect();
        for tradition in ["all", "hindu", "gujarati", "jain", "vrat", "holiday"] {
            let feed = ics(c, tradition, &years, &info);
            // `{tradition}-alarm.ics`: the same events with a 07:00 reminder on the day (static hosting
            // cannot take an `?alarm=` parameter, so the variant is its own file).
            write(
                args.out
                    .join(format!("ics/{}/{}-alarm.ics", c.id, tradition)),
                reminders::ics::add_alarms(&feed, reminders::ics::Trigger::AfterStart(420)),
            );
            write(
                args.out.join(format!("ics/{}/{}.ics", c.id, tradition)),
                feed,
            );
        }
    }
}
