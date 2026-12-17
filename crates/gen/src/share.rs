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
            "<rect x=\"500\" y=\"{}\" width=\"640\" height=\"52\" rx=\"26\" fill=\"#D9822B\"/><text x=\"530\" y=\"{}\" font-size=\"28\" fill=\"#141F2E\">{}</text>",
            yy,
            yy + 37,
            esc(name)
        );
    }
    if names.len() > 2 {
        fest += &format!(
            "<text x=\"1140\" y=\"528\" font-size=\"26\" fill=\"#E5DDD0\" text-anchor=\"end\">+{}</text>",
            names.len() - 2
        );
    }
    if names.is_empty() {
        fest += &format!(
            "<text x=\"500\" y=\"428\" font-size=\"30\" fill=\"#E5DDD0\">{}</text>",
            pick("આજે કોઈ ખાસ તહેવાર નથી", "No festival today")
        );
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{ff}, sans-serif\" font-weight=\"700\" role=\"img\" aria-label=\"{aria}\">\
<defs>\
<linearGradient id=\"band\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#E8913A\"/><stop offset=\"1\" stop-color=\"#DCA45B\"/></linearGradient>\
<clipPath id=\"tile\"><rect x=\"48\" y=\"118\" width=\"380\" height=\"404\" rx=\"34\"/></clipPath>\
</defs>\
<rect width=\"{w}\" height=\"{h}\" fill=\"#1B2A41\"/>\
{halo}\
{wheel}\
<text x=\"112\" y=\"86\" font-size=\"42\" fill=\"#DCA45B\">{brand}</text>\
<text x=\"1140\" y=\"86\" font-size=\"32\" fill=\"#E5DDD0\" text-anchor=\"end\">{city}</text>\
<rect x=\"48\" y=\"128\" width=\"380\" height=\"404\" rx=\"34\" fill=\"#0B121C\" opacity=\"0.45\"/>\
<rect x=\"48\" y=\"118\" width=\"380\" height=\"404\" rx=\"34\" fill=\"#FAF7F0\"/>\
<g clip-path=\"url(#tile)\"><rect x=\"48\" y=\"118\" width=\"380\" height=\"72\" fill=\"url(#band)\"/></g>\
<text x=\"238\" y=\"168\" font-size=\"38\" fill=\"#1B2A41\" text-anchor=\"middle\">{wd}</text>\
<text x=\"238\" y=\"392\" font-size=\"220\" fill=\"#1B2A41\" text-anchor=\"middle\">{day}</text>\
<text x=\"238\" y=\"458\" font-size=\"42\" fill=\"#A34428\" text-anchor=\"middle\">{mg} {year}</text>\
<text x=\"238\" y=\"504\" font-size=\"28\" fill=\"#6B5E4F\" text-anchor=\"middle\">{city}</text>\
<text x=\"480\" y=\"236\" font-size=\"92\" fill=\"#FFFFFF\">{tithi}</text>\
<text x=\"480\" y=\"296\" font-size=\"40\" fill=\"#F0B866\">{paksha} · {lunar}</text>\
<text x=\"480\" y=\"344\" font-size=\"30\" fill=\"#E5DDD0\">{samvat}</text>\
{fest}\
<rect x=\"0\" y=\"560\" width=\"{w}\" height=\"70\" fill=\"#0B121C\"/>\
<circle cx=\"72\" cy=\"595\" r=\"11\" fill=\"#F0B866\"/><text x=\"96\" y=\"606\" font-size=\"28\" fill=\"#FFFFFF\">{sr} {srt}</text>\
<circle cx=\"492\" cy=\"595\" r=\"11\" fill=\"#E8913A\"/><text x=\"516\" y=\"606\" font-size=\"28\" fill=\"#FFFFFF\">{ss} {sst}</text>\
<text x=\"1140\" y=\"606\" font-size=\"24\" fill=\"#DCA45B\" text-anchor=\"end\">{tag}</text>\
</svg>",
        w = WIDTH,
        h = HEIGHT,
        ff = FONT_FAMILY,
        halo = halo(1010.0, 300.0),
        wheel = wheel(1010.0, 300.0, 9.0, 0.2),
        aria = esc(&format!("{city_name} {weekday} {d} {month_greg} {y}: {paksha} {tithi}")),
        brand = pick("કાળચક્ર", "KaalChakra"),
        tag = pick("ગુજરાતી પંચાંગ", "Gujarati Panchang"),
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

/// The KaalChakra mark (a wheel of two crossed ellipses) as SVG, centred on (`cx`, `cy`); `k` scales the 25-unit
/// radius. Used large and faint as a watermark, and small and bright as the logo.
fn wheel(cx: f64, cy: f64, k: f64, opacity: f64) -> String {
    format!(
        "<g transform=\"translate({cx} {cy}) scale({k}) translate(-32 -32)\" fill=\"none\" stroke=\"#DCA45B\" stroke-width=\"{sw}\" stroke-linecap=\"round\" opacity=\"{opacity}\">\
<circle cx=\"32\" cy=\"32\" r=\"25\"/><ellipse cx=\"32\" cy=\"32\" rx=\"12\" ry=\"25\" transform=\"rotate(45 32 32)\"/><ellipse cx=\"32\" cy=\"32\" rx=\"12\" ry=\"25\" transform=\"rotate(-45 32 32)\"/>\
<circle cx=\"32\" cy=\"32\" r=\"4\" fill=\"#DCA45B\"/></g>",
        sw = if k > 3.0 { 1.4 } else { 2.6 }
    )
}

/// Concentric flat rings behind the wheel: a stepped glow that stays crisp in the 256-colour PNG (a smooth
/// gradient would band).
fn halo(cx: f64, cy: f64) -> String {
    [(520.0, 0.06), (420.0, 0.07), (320.0, 0.08), (230.0, 0.09)]
        .iter()
        .map(|(r, o)| {
            format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"#E8913A\" opacity=\"{o}\"/>")
        })
        .collect()
}

/// The evergreen link-preview card used for the home page and every info page: bilingual, no date, so it never
/// goes stale. Same size as the daily cards.
pub fn brand_svg() -> String {
    let chips = ["તિથિ", "નક્ષત્ર", "ચોઘડિયાં", "તહેવાર", "વ્રત"];
    let mut pills = String::new();
    let mut x = 72;
    for c in chips {
        let w = 40 + c.chars().count() as i32 * 26;
        pills += &format!(
            "<rect x=\"{x}\" y=\"440\" width=\"{w}\" height=\"58\" rx=\"29\" fill=\"#E8913A\"/><text x=\"{}\" y=\"480\" font-size=\"30\" fill=\"#141F2E\" text-anchor=\"middle\">{c}</text>",
            x + w / 2
        );
        x += w + 16;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{ff}, sans-serif\" font-weight=\"700\" role=\"img\" aria-label=\"કાળચક્ર · KaalChakra: ગુજરાતી પંચાંગ, Gujarati Panchang\">\
<rect width=\"{w}\" height=\"{h}\" fill=\"#1B2A41\"/>\
{halo}\
{big}\
<text x=\"72\" y=\"250\" font-size=\"150\" fill=\"#FFFFFF\">કાળચક્ર</text>\
<text x=\"76\" y=\"322\" font-size=\"60\" fill=\"#F0B866\">KaalChakra</text>\
<text x=\"76\" y=\"384\" font-size=\"36\" fill=\"#E5DDD0\">ગુજરાતી પંચાંગ · Free Gujarati Panchang</text>\
{pills}\
<rect x=\"0\" y=\"560\" width=\"{w}\" height=\"70\" fill=\"#0B121C\"/>\
<text x=\"72\" y=\"606\" font-size=\"28\" fill=\"#FFFFFF\">Tithi · Choghadiya · Festivals · Vrat</text>\
<text x=\"1140\" y=\"606\" font-size=\"26\" fill=\"#DCA45B\" text-anchor=\"end\">Free · Open source · No ads</text>\
</svg>",
        w = WIDTH,
        h = HEIGHT,
        ff = FONT_FAMILY,
        halo = halo(940.0, 290.0),
        big = wheel(940.0, 290.0, 9.0, 0.7),
        pills = pills,
    )
}

/// A tiny landing page for one shared day: link previews read its Open Graph tags (they do not run scripts),
/// people who click are sent straight into the app on that day. `site` is the absolute origin without a slash.
pub fn share_page_html(
    site: &str,
    city: &City,
    day: &DayRecord,
    info: &[FestivalInfo],
    lang: Lang,
) -> String {
    let gu = lang == Lang::Gu;
    let n = |v: i64| i18n::number(lang, v);
    let ymd: Vec<i64> = day
        .date
        .split('-')
        .map(|p| p.parse().expect("ISO date"))
        .collect();
    let when = format!(
        "{}, {} {} {}",
        i18n::weekday(lang, day.weekday),
        n(ymd[2]),
        i18n::gregorian_month(lang, ymd[1] as u32),
        n(ymd[0])
    );
    let city_name = if gu { city.name_gu } else { city.name_en };
    let tithi = format!(
        "{} {}",
        i18n::paksha(lang, day.paksha == 0),
        i18n::tithi(lang, day.tithi.index)
    );
    let fests: Vec<&str> = day
        .festivals
        .iter()
        .filter_map(|id| info.iter().find(|f| &f.id == id))
        .map(|f| {
            if gu {
                f.name_gu.as_str()
            } else {
                f.name_en.as_str()
            }
        })
        .collect();
    let title = if fests.is_empty() {
        format!(
            "{when} · {tithi} · {}",
            if gu {
                "કાળચક્ર"
            } else {
                "KaalChakra"
            }
        )
    } else {
        format!(
            "{} · {when} · {}",
            fests[..fests.len().min(2)].join(", "),
            if gu {
                "કાળચક્ર"
            } else {
                "KaalChakra"
            }
        )
    };
    let desc = format!(
        "{tithi} · {} · {city_name} · {} {} · {} {}",
        i18n::month(lang, day.month, day.adhik),
        if gu {
            "સૂર્યોદય"
        } else {
            "Sunrise"
        },
        clock(lang, day.sunrise),
        if gu {
            "સૂર્યાસ્ત"
        } else {
            "Sunset"
        },
        clock(lang, day.sunset),
    );
    let suffix = if gu { "" } else { ".en" };
    let img = format!("{site}/share/{}/{}{suffix}.png", city.id, day.date);
    // English pages live under /s/en/ (a dot in the last path segment would defeat clean URLs).
    let url = format!(
        "{site}/s/{}{}/{}",
        if gu { "" } else { "en/" },
        city.id,
        day.date
    );
    let app = format!("/#/day/{}", day.date);
    let (title, desc) = (esc(&title), esc(&desc));
    let alt = esc(&format!("{city_name} {when}: {tithi}"));
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\"><head><meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n\
<meta name=\"robots\" content=\"noindex\">\n\
<meta http-equiv=\"refresh\" content=\"0;url={app}\">\n\
<link rel=\"canonical\" href=\"{url}\">\n\
<meta property=\"og:type\" content=\"article\">\n\
<meta property=\"og:site_name\" content=\"KaalChakra\">\n\
<meta property=\"og:locale\" content=\"{loc}\">\n\
<meta property=\"og:title\" content=\"{title}\">\n\
<meta property=\"og:description\" content=\"{desc}\">\n\
<meta property=\"og:url\" content=\"{url}\">\n\
<meta property=\"og:image\" content=\"{img}\">\n\
<meta property=\"og:image:type\" content=\"image/png\">\n\
<meta property=\"og:image:width\" content=\"{w}\">\n<meta property=\"og:image:height\" content=\"{h}\">\n\
<meta property=\"og:image:alt\" content=\"{alt}\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<meta name=\"twitter:title\" content=\"{title}\">\n<meta name=\"twitter:description\" content=\"{desc}\">\n\
<meta name=\"twitter:image\" content=\"{img}\">\n<meta name=\"twitter:image:alt\" content=\"{alt}\">\n\
<meta name=\"theme-color\" content=\"#141A22\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"/icons/icon.svg\">\n\
<link rel=\"stylesheet\" href=\"/s/share.css\">\n</head>\n\
<body><main><img src=\"{img}\" width=\"{w}\" height=\"{h}\" alt=\"{alt}\"><a class=\"go\" href=\"{app}\">{go}</a></main></body></html>\n",
        lang = if gu { "gu" } else { "en" },
        loc = if gu { "gu_IN" } else { "en_IN" },
        w = WIDTH,
        h = HEIGHT,
        go = if gu { "કાળચક્ર ખોલો" } else { "Open KaalChakra" },
    )
}

/// Stylesheet for [`share_page_html`] (served at `/s/share.css`; the CSP forbids inline styles).
pub const SHARE_PAGE_CSS: &str = "html{background:#121c2b;color:#fff;font-family:system-ui,sans-serif}body{margin:0;min-height:100vh;display:grid;place-items:center}main{display:grid;gap:20px;justify-items:center;padding:20px;max-width:960px}img{width:100%;height:auto;border-radius:16px}.go{background:#e8913a;color:#141f2e;font-weight:700;text-decoration:none;padding:14px 28px;border-radius:999px}\n";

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
