use astro::{GeoLocation, SwissBackend};
fn main() {
    let eph = SwissBackend::new().unwrap();
    let t = std::time::Instant::now();
    for d in 1..=60 {
        panchang::day_panchang(
            &eph,
            2026,
            1 + (d - 1) / 30,
            1 + (d - 1) % 28,
            &GeoLocation::AHMEDABAD,
        )
        .unwrap();
    }
    println!("{:.1} ms/day", t.elapsed().as_secs_f64() * 1000.0 / 60.0);
}
