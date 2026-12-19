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
/// Noto Sans Devanagari Bold (OFL) merged with the Latin glyphs of Anek, used for Hindi and Marathi cards.
const FONT_DEVA: &[u8] = include_bytes!("../fonts/DevanagariCard-Bold-subset.ttf");
/// Font family named in the SVG for Devanagari cards.
const FONT_FAMILY_DEVA: &str = "Noto Sans Devanagari";

/// Languages that get their own picture card (the rest share the English card).
pub const CARD_LANGS: [Lang; 4] = [Lang::Gu, Lang::En, Lang::Hi, Lang::Mr];

/// The language whose card illustrates a page in `lang`.
pub fn card_lang(lang: Lang) -> Lang {
    if CARD_LANGS.contains(&lang) {
        lang
    } else {
        Lang::En
    }
}

/// File suffix of a language's card (`""` for Gujarati, `.en`, `.mr`, ...).
pub fn card_suffix(lang: Lang) -> String {
    if lang == Lang::Gu {
        String::new()
    } else {
        format!(".{}", lang.code())
    }
}

/// Path prefix of a language's preview pages (`s/` for Gujarati, `s/en/`, `s/mr/`, ...).
pub fn page_dir(lang: Lang) -> String {
    if lang == Lang::Gu {
        "s".to_string()
    } else {
        format!("s/{}", lang.code())
    }
}

fn is_deva(lang: Lang) -> bool {
    matches!(lang, Lang::Hi | Lang::Mr)
}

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
        i18n::ui(lang, "samvat"),
        n(day.vikram_samvat as i64)
    );

    // Headline ribbon: the day's festivals, or a plain "Panchang" label when there are none.
    let names: Vec<String> = day
        .festivals
        .iter()
        .filter_map(|id| info.iter().find(|f| &f.id == id))
        .map(|f| f.name(lang.code()).to_string())
        .collect();
    let (ribbon, ribbon_fill) = if names.is_empty() {
        (i18n::ui(lang, "panchang").to_string(), "#FFD36B")
    } else {
        let mut t = clip(&names[0], if gu { 26 } else { 30 });
        if names.len() > 1 {
            t += &format!(" +{}", n(names.len() as i64 - 1));
        }
        (t, "#F29A2E")
    };
    // The four limbs as panchang boxes: label, name, and when it ends.
    let limbs: [(&str, String, i32); 4] = [
        (
            "tithi",
            i18n::tithi(lang, day.tithi.index).to_string(),
            day.tithi.ends,
        ),
        (
            "nakshatra",
            i18n::nakshatra(lang, day.nakshatra.index).to_string(),
            day.nakshatra.ends,
        ),
        (
            "yoga",
            i18n::yoga(lang, day.yoga.index).to_string(),
            day.yoga.ends,
        ),
        (
            "karana",
            i18n::karana(lang, day.karana.index).to_string(),
            day.karana.ends,
        ),
    ];
    let mut boxes = String::new();
    for (i, (key, value, ends)) in limbs.iter().enumerate() {
        let x = 480 + (i % 2) as i32 * 336;
        let y = 250 + (i / 2) as i32 * 140;
        boxes += &format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"324\" height=\"124\" rx=\"20\" fill=\"#FFF4DC\"/>\
<rect x=\"{x}\" y=\"{y}\" width=\"10\" height=\"124\" rx=\"5\" fill=\"#E0457B\"/>\
<text x=\"{}\" y=\"{}\" font-size=\"24\" fill=\"#A34428\">{}</text>\
<text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"#2A1020\">{}</text>\
<text x=\"{}\" y=\"{}\" font-size=\"24\" fill=\"#6B5E4F\">{}</text>",
            x + 28,
            y + 36,
            i18n::ui(lang, key),
            x + 28,
            y + 80,
            if value.split(" (").next().unwrap_or(value).chars().count() > 11 {
                32
            } else {
                38
            },
            esc(&clip(value.split(" (").next().unwrap_or(value), 22)),
            x + 28,
            y + 110,
            i18n::until_day(lang, *ends, day.weekday),
        );
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{ff}, sans-serif\" font-weight=\"700\" role=\"img\" aria-label=\"{aria}\">\
<defs><clipPath id=\"tile\"><rect x=\"52\" y=\"122\" width=\"376\" height=\"400\" rx=\"30\"/></clipPath></defs>\
{back}\
<text x=\"112\" y=\"96\" font-size=\"40\" fill=\"#FFD36B\">{brand}</text>\
<text x=\"1136\" y=\"96\" font-size=\"32\" fill=\"#FFF4DC\" text-anchor=\"end\">{city}</text>\
<rect x=\"52\" y=\"132\" width=\"376\" height=\"400\" rx=\"30\" fill=\"#2A0A18\" opacity=\"0.5\"/>\
<rect x=\"52\" y=\"122\" width=\"376\" height=\"400\" rx=\"30\" fill=\"#FFF4DC\"/>\
<g clip-path=\"url(#tile)\"><rect x=\"52\" y=\"122\" width=\"376\" height=\"70\" fill=\"#E0457B\"/></g>\
<text x=\"240\" y=\"172\" font-size=\"38\" fill=\"#FFFFFF\" text-anchor=\"middle\">{wd}</text>\
<text x=\"240\" y=\"396\" font-size=\"220\" fill=\"#7A1530\" text-anchor=\"middle\">{day}</text>\
<text x=\"240\" y=\"462\" font-size=\"42\" fill=\"#A34428\" text-anchor=\"middle\">{mg} {year}</text>\
<text x=\"240\" y=\"506\" font-size=\"28\" fill=\"#6B5E4F\" text-anchor=\"middle\">{samvat}</text>\
<text x=\"480\" y=\"170\" font-size=\"36\" fill=\"#FFD36B\">{paksha} · {lunar}</text>\
<rect x=\"480\" y=\"188\" width=\"660\" height=\"48\" rx=\"24\" fill=\"{rf}\"/>\
<text x=\"810\" y=\"224\" font-size=\"30\" fill=\"#2A1020\" text-anchor=\"middle\">{ribbon}</text>\
{boxes}\
<rect x=\"0\" y=\"560\" width=\"{w}\" height=\"70\" fill=\"#2A0A18\"/>\
<circle cx=\"80\" cy=\"589\" r=\"11\" fill=\"#FFD36B\"/><text x=\"104\" y=\"598\" font-size=\"28\" fill=\"#FFFFFF\">{sr} {srt}</text>\
<circle cx=\"500\" cy=\"589\" r=\"11\" fill=\"#F29A2E\"/><text x=\"524\" y=\"598\" font-size=\"28\" fill=\"#FFFFFF\">{ss} {sst}</text>\
<text x=\"1136\" y=\"598\" font-size=\"24\" fill=\"#FFD36B\" text-anchor=\"end\">{tag}</text>\
{front}\
</svg>",
        w = WIDTH,
        h = HEIGHT,
        ff = if is_deva(lang) {
            FONT_FAMILY_DEVA.to_string()
        } else {
            FONT_FAMILY.to_string()
        },
        back = backdrop(),
        front = frame_and_toran(),
        aria = esc(&format!("{city_name} {weekday} {d} {month_greg} {y}: {paksha} {tithi}")),
        brand = i18n::ui(lang, "app_name"),
        tag = i18n::ui(lang, "tagline"),
        city = esc(city_name),
        day = n(d),
        mg = month_greg,
        year = n(y),
        wd = weekday,
        paksha = paksha,
        lunar = esc(&lunar),
        samvat = samvat,
        rf = ribbon_fill,
        ribbon = esc(&ribbon),
        boxes = boxes,
        sr = i18n::ui(lang, "sunrise"),
        srt = clock(lang, day.sunrise),
        ss = i18n::ui(lang, "sunset"),
        sst = clock(lang, day.sunset),
    )
}

/// Kumkum-maroon backdrop in flat colours (so the 256-colour PNG stays crisp): a bandhani dot pattern, stepped
/// glow rings and a rangoli mandala at the right.
fn backdrop() -> String {
    let (cx, cy) = (990.0, 300.0);
    let rings: String = [(560.0, "#8A1F3E"), (440.0, "#9A2547"), (330.0, "#A82B4F")]
        .iter()
        .map(|(r, c)| format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{c}\"/>"))
        .collect();
    let petals: String = (0..16)
        .map(|k| {
            format!(
                "<ellipse cx=\"{cx}\" cy=\"{}\" rx=\"34\" ry=\"96\" transform=\"rotate({} {cx} {cy})\"/>",
                cy - 96.0,
                k as f64 * 22.5
            )
        })
        .collect();
    format!(
        "<defs><pattern id=\"bd\" width=\"36\" height=\"36\" patternUnits=\"userSpaceOnUse\"><circle cx=\"18\" cy=\"18\" r=\"3.2\" fill=\"#8A1F3E\"/></pattern></defs>\
<rect width=\"{w}\" height=\"{h}\" fill=\"#6E1230\"/><rect width=\"{w}\" height=\"{h}\" fill=\"url(#bd)\"/>\
{rings}\
<g fill=\"none\" stroke=\"#FFD36B\" stroke-width=\"2.5\" opacity=\"0.55\">{petals}\
<circle cx=\"{cx}\" cy=\"{cy}\" r=\"200\"/><circle cx=\"{cx}\" cy=\"{cy}\" r=\"250\" stroke-dasharray=\"2 14\" stroke-linecap=\"round\" stroke-width=\"6\"/></g>\
<circle cx=\"{cx}\" cy=\"{cy}\" r=\"22\" fill=\"#FFD36B\" opacity=\"0.6\"/>",
        w = WIDTH,
        h = HEIGHT,
    )
}

/// Gold double frame and a colourful toran (a hanging string of pennants) along the top edge.
fn frame_and_toran() -> String {
    let colours = ["#F29A2E", "#1FA29B", "#E0457B", "#FFD36B"];
    let mut t = String::new();
    for i in 0..20 {
        let x = i * 60;
        t += &format!(
            "<path d=\"M{x} 0H{} L{} 40Z\" fill=\"{}\"/>",
            x + 60,
            x + 30,
            colours[i as usize % 4]
        );
    }
    format!(
        "<rect x=\"14\" y=\"14\" width=\"{fw}\" height=\"{fh}\" rx=\"22\" fill=\"none\" stroke=\"#FFD36B\" stroke-width=\"4\"/>\
<rect x=\"24\" y=\"24\" width=\"{iw}\" height=\"{ih}\" rx=\"14\" fill=\"none\" stroke=\"#F29A2E\" stroke-width=\"1.5\"/>\
{t}",
        fw = WIDTH - 28,
        fh = HEIGHT - 28,
        iw = WIDTH - 48,
        ih = HEIGHT - 48,
    )
}

/// The evergreen link-preview card used for the home page and every info page: bilingual, no date, so it never
/// goes stale. Same size and style as the daily cards.
pub fn brand_svg(lang: Lang) -> String {
    let lang = card_lang(lang);
    // Gujarati keeps its bilingual card (Gujarati and English); the others are single-language.
    // Wording outside gu/en is a draft that needs a native review (docs/i18n-review.md).
    let (chips, sub, line, promise): ([&str; 5], String, &str, &str) = match lang {
        Lang::Gu => (
            ["તિથિ", "નક્ષત્ર", "ચોઘડિયાં", "તહેવાર", "વ્રત"],
            "ગુજરાતી પંચાંગ · Free Gujarati Panchang".to_string(),
            "Tithi · Choghadiya · Festivals · Vrat",
            "Free · Open source · No ads",
        ),
        Lang::Hi => (
            ["तिथि", "नक्षत्र", "चौघड़िया", "त्योहार", "व्रत"],
            i18n::ui(lang, "tagline").to_string(),
            "तिथि · चौघड़िया · त्योहार · व्रत",
            "मुफ़्त · ओपन सोर्स · विज्ञापन नहीं",
        ),
        Lang::Mr => (
            ["तिथी", "नक्षत्र", "चौघडिये", "सण", "व्रत"],
            i18n::ui(lang, "tagline").to_string(),
            "तिथी · चौघडिये · सण · व्रत",
            "मोफत · ओपन सोर्स · जाहिरात नाही",
        ),
        _ => (
            ["Tithi", "Nakshatra", "Choghadiya", "Festivals", "Vrat"],
            "Free Gujarati Panchang".to_string(),
            "Tithi · Choghadiya · Festivals · Vrat",
            "Free · Open source · No ads",
        ),
    };
    let name = i18n::ui(lang, "app_name");
    let fills = ["#F29A2E", "#1FA29B", "#E0457B", "#FFD36B", "#F29A2E"];
    let latin = !is_deva(lang) && lang != Lang::Gu;
    let per_char = if latin { 17 } else { 26 };
    let mut pills = String::new();
    let mut x = 72;
    for (c, fill) in chips.iter().zip(fills) {
        let w = (40 + c.chars().count() as i32 * per_char).max(130);
        pills += &format!(
            "<rect x=\"{x}\" y=\"440\" width=\"{w}\" height=\"58\" rx=\"29\" fill=\"{fill}\"/><text x=\"{}\" y=\"480\" font-size=\"30\" fill=\"#2A1020\" text-anchor=\"middle\">{c}</text>",
            x + w / 2
        );
        x += w + 16;
    }
    // The English card names the app once; the others show the name in their script above "KaalChakra".
    let (title, kaal) = if lang == Lang::En {
        (
            "<text x=\"72\" y=\"250\" font-size=\"150\" fill=\"#FFFFFF\">KaalChakra</text>"
                .to_string(),
            String::new(),
        )
    } else {
        (
            format!("<text x=\"72\" y=\"250\" font-size=\"150\" fill=\"#FFFFFF\">{name}</text>"),
            "<text x=\"76\" y=\"322\" font-size=\"60\" fill=\"#FFD36B\">KaalChakra</text>"
                .to_string(),
        )
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{ff}, sans-serif\" font-weight=\"700\" role=\"img\" aria-label=\"{aria}\">\
{back}\
{title}\
{kaal}\
<text x=\"76\" y=\"384\" font-size=\"36\" fill=\"#FFF4DC\">{sub}</text>\
{pills}\
<rect x=\"0\" y=\"560\" width=\"{w}\" height=\"70\" fill=\"#2A0A18\"/>\
<text x=\"72\" y=\"598\" font-size=\"28\" fill=\"#FFFFFF\">{line}</text>\
<text x=\"1136\" y=\"598\" font-size=\"26\" fill=\"#FFD36B\" text-anchor=\"end\">{promise}</text>\
{front}\
</svg>",
        w = WIDTH,
        h = HEIGHT,
        ff = if is_deva(lang) {
            FONT_FAMILY_DEVA
        } else {
            FONT_FAMILY
        },
        aria = esc(&format!("{name} · KaalChakra: {sub}")),
        back = backdrop(),
        front = frame_and_toran(),
    )
}

/// Path (below the site root) of the evergreen brand card for a language: `share/brand.png` for Gujarati,
/// `share/brand.en.png`, `share/brand.mr.png`, ... The other languages use the English card.
pub fn brand_path(lang: Lang) -> String {
    format!("share/brand{}.png", card_suffix(card_lang(lang)))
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
        .map(|f| f.name(lang.code()))
        .collect();
    let brand = i18n::ui(lang, "app_name");
    let title = if fests.is_empty() {
        format!("{when} · {tithi} · {brand}")
    } else {
        format!(
            "{} · {when} · {brand}",
            fests[..fests.len().min(2)].join(", ")
        )
    };
    let desc = format!(
        "{tithi} · {} · {city_name} · {} {} · {} {}",
        i18n::month(lang, day.month, day.adhik),
        i18n::ui(lang, "sunrise"),
        clock(lang, day.sunrise),
        i18n::ui(lang, "sunset"),
        clock(lang, day.sunset),
    );
    let img = format!(
        "{site}/share/{}/{}{}.png",
        city.id,
        day.date,
        card_suffix(card_lang(lang))
    );
    // Pages for other languages live under /s/<code>/ (a dot in the last path segment would defeat clean URLs).
    let url = format!("{site}/{}/{}/{}", page_dir(lang), city.id, day.date);
    // The app opens in the sender's language, whatever the receiver's own setting was.
    let app = format!("/?lang={}#/day/{}", lang.code(), day.date);
    let loc = format!("{}_IN", lang.code());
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
<link rel=\"icon\" type=\"image/svg+xml\" href=\"/icons/icon.svg?v=2\">\n\
<link rel=\"stylesheet\" href=\"/s/share.css\">\n</head>\n\
<body><main><img src=\"{img}\" width=\"{w}\" height=\"{h}\" alt=\"{alt}\"><a class=\"go\" href=\"{app}\">{go}</a></main></body></html>\n",
        lang = lang.code(),
        loc = loc,
        w = WIDTH,
        h = HEIGHT,
        go = i18n::ui(lang, "open_app"),
    )
}

/// Path (below the site root) of the invitation preview page for a language: `s/invite`, `s/en/invite`, `s/mr/invite`.
pub fn invite_page_path(lang: Lang) -> String {
    format!("{}/invite.html", page_dir(lang))
}

/// The invitation's landing page: the language's brand card as the preview and the invitation as the text,
/// then straight into the app in that language. Link previews read the `/?lang=` home page's single static tags,
/// so the invitation links here instead.
pub fn invite_page_html(site: &str, lang: Lang) -> String {
    let img = format!("{site}/{}", brand_path(lang));
    let url = format!("{site}/{}/invite", page_dir(lang));
    let app = format!("/?lang={}", lang.code());
    let title = esc(&format!(
        "{} · {}",
        i18n::ui(lang, "app_name"),
        i18n::ui(lang, "tagline")
    ));
    let desc = esc(i18n::ui(lang, "share_invite"));
    let loc = format!("{}_IN", lang.code());
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\"><head><meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n\
<meta name=\"robots\" content=\"noindex\">\n\
<meta http-equiv=\"refresh\" content=\"0;url={app}\">\n\
<link rel=\"canonical\" href=\"{url}\">\n\
<meta property=\"og:type\" content=\"website\">\n\
<meta property=\"og:site_name\" content=\"KaalChakra\">\n\
<meta property=\"og:locale\" content=\"{loc}\">\n\
<meta property=\"og:title\" content=\"{title}\">\n\
<meta property=\"og:description\" content=\"{desc}\">\n\
<meta property=\"og:url\" content=\"{url}\">\n\
<meta property=\"og:image\" content=\"{img}\">\n\
<meta property=\"og:image:type\" content=\"image/png\">\n\
<meta property=\"og:image:width\" content=\"{w}\">\n<meta property=\"og:image:height\" content=\"{h}\">\n\
<meta property=\"og:image:alt\" content=\"{title}\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<meta name=\"twitter:title\" content=\"{title}\">\n<meta name=\"twitter:description\" content=\"{desc}\">\n\
<meta name=\"twitter:image\" content=\"{img}\">\n<meta name=\"twitter:image:alt\" content=\"{title}\">\n\
<meta name=\"theme-color\" content=\"#141A22\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"/icons/icon.svg?v=2\">\n\
<link rel=\"stylesheet\" href=\"/s/share.css\">\n</head>\n\
<body><main><img src=\"{img}\" width=\"{w}\" height=\"{h}\" alt=\"{title}\"><a class=\"go\" href=\"{app}\">{go}</a></main></body></html>\n",
        lang = lang.code(),
        w = WIDTH,
        h = HEIGHT,
        go = i18n::ui(lang, "open_app"),
    )
}

/// Stylesheet for [`share_page_html`] (served at `/s/share.css`; the CSP forbids inline styles).
pub const SHARE_PAGE_CSS: &str = "html{background:#121c2b;color:#fff;font-family:system-ui,sans-serif}body{margin:0;min-height:100vh;display:grid;place-items:center}main{display:grid;gap:20px;justify-items:center;padding:20px;max-width:960px}img{width:100%;height:auto;border-radius:16px}.go{background:#e8913a;color:#141f2e;font-weight:700;text-decoration:none;padding:14px 28px;border-radius:999px}\n";

/// Resolves every font request to the one bundled face, so output never depends on the machine.
/// Key 0 is Anek Gujarati (Gujarati and Latin), key 1 the Devanagari face (Noto Sans Devanagari merged with the
/// Latin and punctuation glyphs of Anek, so a card never needs a fallback). `devanagari` picks the face.
struct BundledFont {
    devanagari: bool,
}

impl resvg::usvg::FontResolver for BundledFont {
    fn select_font(&self, _font: &resvg::usvg::Font) -> Option<resvg::usvg::FontKey> {
        Some(resvg::usvg::FontKey(u64::from(self.devanagari)))
    }

    fn select_fallback(
        &self,
        _c: char,
        _font: &resvg::usvg::Font,
        _used: &[resvg::usvg::FontKey],
    ) -> Option<resvg::usvg::FontKey> {
        None
    }

    fn load(&self, key: resvg::usvg::FontKey) -> Option<resvg::usvg::FontData> {
        let bytes = if key.0 == 1 { FONT_DEVA } else { FONT };
        Some(resvg::usvg::FontData::new(bytes, 0))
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
            font: &BundledFont {
                devanagari: svg.contains(FONT_FAMILY_DEVA),
            },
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
