//! Share cards: one 1200x630 image per city, day and language, drawn as SVG and rasterised to PNG so it
//! previews well in WhatsApp. Flat colours keep a PNG near 30 KB. Fonts are bundled (Anek Gujarati, OFL).

use calendar_data::{City, DayRecord, FestivalInfo};
use i18n::Lang;

/// Card width in pixels.
pub const WIDTH: u32 = 1200;
/// Card height in pixels.
pub const HEIGHT: u32 = 630;
/// Font family used in the SVG; the PNG renderer resolves it to the bundled font.
pub const FONT_FAMILY: &str = "Anek Gujarati";

/// Anek Gujarati Bold: the Gujarati and Latin subsets of the web app's font merged into one file, so
/// text shaping never has to switch fonts in the middle of a word.
const FONT: &[u8] = include_bytes!("../fonts/AnekGujarati-Bold-subset.ttf");

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Shorten to `max` characters with an ellipsis.
fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    }
}

/// `h:mm` with a day-part word in the card's language.
fn clock(lang: Lang, minutes: i32) -> String {
    i18n::clock(lang, minutes)
}

/// The card as a standalone SVG document. `names` resolves festival ids to their catalogue entries.
pub fn card_svg(city: &City, day: &DayRecord, info: &[FestivalInfo], lang: Lang) -> String {
    let gu = lang == Lang::Gu;
    let pick = |g: &'static str, e: &'static str| if gu { g } else { e };
    let n = |v: i64| i18n::number(lang, v);
    let ymd: Vec<i64> = day
        .date
        .split('-')
        .map(|p| p.parse().expect("ISO date"))
        .collect();
    let (y, m, d) = (ymd[0], ymd[1] as u32, ymd[2]);
    let month_greg = i18n::gregorian_month(lang, m);
    let weekday = i18n::weekday(lang, day.weekday);
    let tithi = i18n::tithi(lang, day.tithi.index);
    let paksha = i18n::paksha(lang, day.paksha == 0);
    let lunar = i18n::month(lang, day.month, day.adhik);
    let city_name = if gu { city.name_gu } else { city.name_en };
    let samvat = format!(
        "{} {}",
        pick("વિક્રમ સંવત", "Vikram Samvat"),
        n(day.vikram_samvat as i64)
    );

    let mut fest = String::new();
    let names: Vec<String> = day
        .festivals
        .iter()
        .filter_map(|id| info.iter().find(|f| &f.id == id))
        .map(|f| {
            clip(
                if gu { &f.name_gu } else { &f.name_en },
                if gu { 30 } else { 34 },
            )
        })
        .collect();
    for (i, name) in names.iter().take(2).enumerate() {
        let yy = 392 + i as i32 * 64;
        fest += &format!(
            "<rect x=\"500\" y=\"{}\" width=\"640\" height=\"52\" rx=\"26\" fill=\"#FF8A3D\"/><text x=\"530\" y=\"{}\" font-size=\"28\" fill=\"#1A0F44\">{}</text>",
            yy,
            yy + 37,
            esc(name)
        );
    }
    if names.len() > 2 {
        fest += &format!(
            "<text x=\"1140\" y=\"528\" font-size=\"26\" fill=\"#C9B8FF\" text-anchor=\"end\">+{}</text>",
            names.len() - 2
        );
    }
    if names.is_empty() {
        fest += &format!(
            "<text x=\"500\" y=\"428\" font-size=\"30\" fill=\"#C9B8FF\">{}</text>",
            pick("આજે કોઈ ખાસ તહેવાર નથી", "No festival today")
        );
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{ff}, sans-serif\" font-weight=\"700\" role=\"img\" aria-label=\"{aria}\">\
<rect width=\"{w}\" height=\"{h}\" fill=\"#2E1A6B\"/>\
<circle cx=\"1090\" cy=\"90\" r=\"220\" fill=\"#3B2486\"/><circle cx=\"110\" cy=\"600\" r=\"170\" fill=\"#251559\"/>\
<rect x=\"0\" y=\"0\" width=\"12\" height=\"{h}\" fill=\"#FFC53D\"/>\
<text x=\"60\" y=\"92\" font-size=\"40\" fill=\"#FFC53D\">{brand}</text>\
<text x=\"1140\" y=\"92\" font-size=\"32\" fill=\"#C9B8FF\" text-anchor=\"end\">{city}</text>\
<text x=\"60\" y=\"360\" font-size=\"220\" fill=\"#FFFFFF\">{day}</text>\
<text x=\"64\" y=\"430\" font-size=\"40\" fill=\"#FFC53D\">{mg} {year}</text>\
<text x=\"64\" y=\"482\" font-size=\"34\" fill=\"#C9B8FF\">{wd}</text>\
<text x=\"500\" y=\"230\" font-size=\"84\" fill=\"#FFFFFF\">{tithi}</text>\
<text x=\"500\" y=\"290\" font-size=\"38\" fill=\"#FFC53D\">{paksha} · {lunar}</text>\
<text x=\"500\" y=\"338\" font-size=\"30\" fill=\"#C9B8FF\">{samvat}</text>\
{fest}\
<rect x=\"0\" y=\"560\" width=\"{w}\" height=\"70\" fill=\"#1A0F44\"/>\
<circle cx=\"72\" cy=\"595\" r=\"11\" fill=\"#FFC53D\"/><text x=\"96\" y=\"606\" font-size=\"28\" fill=\"#FFFFFF\">{sr} {srt}</text>\
<circle cx=\"492\" cy=\"595\" r=\"11\" fill=\"#FF8A3D\"/><text x=\"516\" y=\"606\" font-size=\"28\" fill=\"#FFFFFF\">{ss} {sst}</text>\
<text x=\"1140\" y=\"606\" font-size=\"24\" fill=\"#C9B8FF\" text-anchor=\"end\">kalachakra</text>\
</svg>",
        w = WIDTH,
        h = HEIGHT,
        ff = FONT_FAMILY,
        aria = esc(&format!("{city_name} {weekday} {d} {month_greg} {y}: {paksha} {tithi}")),
        brand = pick("કાળચક્ર", "KalaChakra"),
        city = esc(city_name),
        day = n(d),
        mg = month_greg,
        year = n(y),
        wd = weekday,
        tithi = tithi,
        paksha = paksha,
        lunar = esc(&lunar),
        samvat = samvat,
        fest = fest,
        sr = pick("સૂર્યોદય", "Sunrise"),
        srt = clock(lang, day.sunrise),
        ss = pick("સૂર્યાસ્ત", "Sunset"),
        sst = clock(lang, day.sunset),
    )
}

/// Resolves every font request to the one bundled face, so output never depends on the machine.
struct BundledFont;

impl resvg::usvg::FontResolver for BundledFont {
    fn select_font(&self, _font: &resvg::usvg::Font) -> Option<resvg::usvg::FontKey> {
        Some(resvg::usvg::FontKey(0))
    }

    fn select_fallback(
        &self,
        _c: char,
        _font: &resvg::usvg::Font,
        _used: &[resvg::usvg::FontKey],
    ) -> Option<resvg::usvg::FontKey> {
        None
    }

    fn load(&self, _key: resvg::usvg::FontKey) -> Option<resvg::usvg::FontData> {
        Some(resvg::usvg::FontData::new(FONT, 0))
    }
}

/// Rasterises card SVGs with the bundled font. Cheap to share between threads.
#[derive(Default)]
pub struct Renderer {
    options: resvg::usvg::Options,
}

impl Renderer {
    /// Create a renderer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Render an SVG document to PNG bytes.
    pub fn png(&self, svg: &str) -> Vec<u8> {
        let resolvers = resvg::usvg::Resolvers {
            font: &BundledFont,
            ..Default::default()
        };
        let tree =
            resvg::usvg::Tree::from_str(svg, &self.options, &resolvers).expect("valid card svg");
        let mut pixmap = resvg::tiny_skia::Pixmap::new(WIDTH, HEIGHT).expect("pixmap");
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::identity(),
            &mut pixmap.as_mut(),
        );
        indexed_png(&pixmap)
    }
}

/// Encode as an 8-bit palette PNG: the cards are flat colour plus anti-aliasing, so the 255 most used colours
/// (and the nearest of them for every other pixel) look identical and the file is about a fifth of the size.
fn indexed_png(pixmap: &resvg::tiny_skia::Pixmap) -> Vec<u8> {
    use std::collections::HashMap;
    let px = pixmap.data(); // premultiplied RGBA; the card is fully opaque so this is plain RGB
    let mut count: HashMap<[u8; 3], u32> = HashMap::new();
    for p in px.as_chunks::<4>().0 {
        *count.entry([p[0], p[1], p[2]]).or_default() += 1;
    }
    let mut by_use: Vec<([u8; 3], u32)> = count.into_iter().collect();
    by_use.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let palette: Vec<[u8; 3]> = by_use.iter().take(256).map(|(c, _)| *c).collect();
    let nearest = |c: [u8; 3]| -> u8 {
        let d = |q: &[u8; 3]| -> i32 { (0..3).map(|i| (q[i] as i32 - c[i] as i32).pow(2)).sum() };
        (0..palette.len()).min_by_key(|&i| d(&palette[i])).unwrap() as u8
    };
    let mut cache: HashMap<[u8; 3], u8> = HashMap::new();
    let indices: Vec<u8> = px
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let c = [p[0], p[1], p[2]];
            *cache.entry(c).or_insert_with(|| nearest(c))
        })
        .collect();
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, pixmap.width(), pixmap.height());
    enc.set_color(png::ColorType::Indexed);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_palette(palette.iter().flatten().copied().collect::<Vec<u8>>());
    enc.set_compression(png::Compression::High);
    let mut w = enc.write_header().expect("png header");
    w.write_image_data(&indices).expect("png data");
    drop(w);
    out
}
