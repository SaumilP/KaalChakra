//! Original schematic artwork for the home-page sky (all drawn for KaalChakra, no third-party images).
//! Coordinates share one 1200 x 420 viewBox; the horizon sits near y = 330. Colours come from CSS classes
//! (`assets/style.css`, "sky" section) so the art follows the time of day without inline styles.

/// Gradients: one sky per phase plus the sun and moon glows.
pub const DEFS: &str = r##"
<linearGradient id="kc-sky-dawn" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9DB7D1"/><stop offset=".55" stop-color="#F7E7D5"/><stop offset="1" stop-color="#F0A66B"/></linearGradient>
<linearGradient id="kc-sky-day" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7FB2DE"/><stop offset=".7" stop-color="#D5E6F0"/><stop offset="1" stop-color="#F3EEDD"/></linearGradient>
<linearGradient id="kc-sky-dusk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4F4A86"/><stop offset=".5" stop-color="#C98FA0"/><stop offset="1" stop-color="#F08A4B"/></linearGradient>
<linearGradient id="kc-sky-night" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0B1220"/><stop offset=".6" stop-color="#1D2D46"/><stop offset="1" stop-color="#3A4F6C"/></linearGradient>
<radialGradient id="kc-glow"><stop offset="0" stop-color="#FFF4D6" stop-opacity=".95"/><stop offset=".35" stop-color="#FFD58A" stop-opacity=".45"/><stop offset="1" stop-color="#FFD58A" stop-opacity="0"/></radialGradient>
<radialGradient id="kc-moonglow"><stop offset="0" stop-color="#EAF0FF" stop-opacity=".5"/><stop offset="1" stop-color="#EAF0FF" stop-opacity="0"/></radialGradient>
"##;

/// A small drifting cloud (three overlapping ellipses), drawn around the origin.
pub const CLOUD: &str = r#"<ellipse cx="0" cy="0" rx="64" ry="16"/><ellipse cx="-26" cy="-12" rx="34" ry="16"/><ellipse cx="22" cy="-16" rx="40" ry="20"/>"#;

/// Far, middle and near ridges for the temple landscape (the middle ridge carries the temple).
pub const RIDGES_HILLS: &str = r#"
<path class="r1" d="M0 330 L140 292 L300 322 L470 282 L640 334 L820 304 L1000 338 L1200 306 V420 H0Z"/>
<path class="r2" d="M0 368 C160 338 280 366 430 350 C600 332 760 372 930 346 C1040 330 1120 332 1200 346 V420 H0Z"/>
"#;

/// City skyline for places outside India: low towers with lit windows, then a small mandir on the right.
pub const RIDGES_CITY: &str = r#"
<path class="r1" d="M0 340 L180 312 L360 336 L560 318 L760 340 L980 316 L1200 336 V420 H0Z"/>
<g class="r2">
<rect x="300" y="300" width="36" height="70"/><rect x="342" y="278" width="30" height="92"/><rect x="378" y="314" width="44" height="56"/>
<rect x="452" y="290" width="34" height="80"/><rect x="492" y="262" width="26" height="108"/><rect x="524" y="306" width="40" height="64"/>
<rect x="590" y="296" width="30" height="74"/><rect x="626" y="318" width="46" height="52"/><rect x="684" y="284" width="32" height="86"/>
<rect x="724" y="310" width="38" height="60"/><rect x="780" y="292" width="30" height="78"/>
<path d="M0 370 H1200 V420 H0Z"/>
</g>
<g class="win">
<rect x="308" y="312" width="5" height="7"/><rect x="320" y="326" width="5" height="7"/><rect x="350" y="296" width="5" height="7"/><rect x="358" y="316" width="5" height="7"/>
<rect x="460" y="304" width="5" height="7"/><rect x="470" y="324" width="5" height="7"/><rect x="500" y="282" width="5" height="7"/><rect x="504" y="304" width="5" height="7"/>
<rect x="598" y="310" width="5" height="7"/><rect x="636" y="330" width="5" height="7"/><rect x="692" y="298" width="5" height="7"/><rect x="700" y="322" width="5" height="7"/><rect x="788" y="306" width="5" height="7"/>
</g>
"#;

/// A Gujarati-style mandir with a tall curved shikhara, hall, flag and diya row, centred on x = 1050.
/// The flag and lamp flicker are CSS animations (`.flag`, `.diya`).
pub const TEMPLE: &str = r#"
<g class="temple">
<rect x="944" y="326" width="212" height="22"/>
<rect x="956" y="314" width="188" height="14"/>
<path d="M1010 316 V262 C1012 226 1028 192 1040 166 C1045 155 1048 147 1050 134 C1052 147 1055 155 1060 166 C1072 192 1088 226 1090 262 V316Z"/>
<path d="M980 316 V288 C982 262 992 240 1006 222 C1010 232 1010 250 1012 270 V316Z"/>
<path d="M1120 316 V288 C1118 262 1108 240 1094 222 C1090 232 1090 250 1088 270 V316Z"/>
<rect x="990" y="270" width="120" height="16"/><rect x="1002" y="256" width="96" height="14"/><rect x="1016" y="244" width="68" height="12"/>
<ellipse cx="1050" cy="138" rx="10" ry="5"/><path d="M1046 134 H1054 L1052 124 H1048Z"/>
<rect x="1049" y="96" width="2" height="30"/>
<path class="flag" d="M1051 98 L1082 106 L1051 114Z"/>
<g class="tier"><rect x="1018" y="206" width="64" height="2"/><rect x="1024" y="186" width="52" height="2"/><rect x="1032" y="168" width="36" height="2"/><rect x="1014" y="228" width="72" height="2"/></g>
<path class="door" d="M1038 316 V298 A12 12 0 0 1 1062 298 V316Z"/>
<circle class="diya d1" cx="968" cy="322" r="3"/><circle class="diya d2" cx="1000" cy="322" r="3"/><circle class="diya d3" cx="1100" cy="322" r="3"/><circle class="diya d4" cx="1132" cy="322" r="3"/>
</g>
"#;

/// Foreground trees on the near ridge (left and right edges), kept low so text stays readable.
pub const TREES: &str = r#"
<g class="r3">
<path d="M0 420 V372 C20 356 44 360 60 374 C80 362 108 372 120 392 V420Z"/>
<path d="M1070 420 V388 C1092 366 1124 372 1140 390 C1160 376 1190 384 1200 398 V420Z"/>
</g>
"#;

/// Deterministic star field (no randomness at runtime, so the sky never jumps between renders).
pub fn stars() -> String {
    let mut seed: u32 = 0x2F6B_91A3;
    let mut next = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f64 / (1u32 << 24) as f64
    };
    let mut out = String::new();
    for _ in 0..46 {
        let x = 20.0 + next() * 1160.0;
        let y = 146.0 + next() * 130.0;
        let r = 0.8 + next() * 1.4;
        out.push_str(&format!(
            r#"<circle class="star" cx="{x:.0}" cy="{y:.0}" r="{r:.1}"/>"#
        ));
    }
    out
}
