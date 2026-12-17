//! The welcome band's living backdrop: a Gujarati-style temple on hills with clouds, birds and (at night) fireflies,
//! following the city's time of day. Festival symbols are not part of an ordinary day: clay diyas appear only on the
//! Diwali days and kites only on Uttarayan (see `festival_motifs` in intro.rs). All drawings are original
//! SVG; the motion is CSS only (transform/opacity), paused off screen and removed by reduced motion. Colours come from
//! the `.bd-<phase>` classes in style.css, so no inline styles are needed.

use leptos::prelude::*;

/// Layers that sit behind the headline and the wheel. `phase` is one of `dawn`, `day`, `dusk`, `night`.
pub fn sky(kites_on: bool) -> impl IntoView {
    let kites = (0..4)
        .map(|i| {
            let x = 820 + i * 220;
            let y = 130 + (i % 2) * 100;
            view! {
                <g transform=format!("translate({x} {y})")>
                    <g class=format!("bd-kite k{i}")>
                        <path class="bd-kb" d="M0 -30L20 0L0 40L-20 0Z"/>
                        <path class="bd-kl" d="M0 -30V40M-20 0H20"/>
                        <path class="bd-kl" d="M0 40C-10 70 10 90 0 125C-8 150 8 165 0 185"/>
                    </g>
                </g>
            }
        })
        .collect_view();
    let birds = (0..5)
        .map(|i| {
            let y = 40 + i * 30;
            view! {
                <g transform=format!("translate(0 {y})")>
                    <g class=format!("bd-bird b{i}")><path d="M-14 0Q-7 -9 0 0Q7 -9 14 0"/></g>
                </g>
            }
        })
        .collect_view();
    let flies = (0..16)
        .map(|i| {
            let x = 90 + (i * 97) % 1420;
            let y = 330 + (i * 53) % 280;
            view! { <circle class=format!("bd-fly f{}", i % 6) cx=x cy=y r=2 + (i % 3)/> }
        })
        .collect_view();
    let clouds = view! {
        <g transform="translate(0 150)"><g class="bd-cloud c1"><ellipse cx="0" cy="0" rx="120" ry="30"/><ellipse cx="-60" cy="-18" rx="60" ry="26"/><ellipse cx="50" cy="-22" rx="70" ry="28"/></g></g>
        <g transform="translate(0 300)"><g class="bd-cloud c2"><ellipse cx="0" cy="0" rx="150" ry="34"/><ellipse cx="-70" cy="-22" rx="70" ry="30"/><ellipse cx="60" cy="-26" rx="80" ry="32"/></g></g>
    };
    view! {
        <svg class="bd-sky" viewBox="0 0 1600 700" preserveAspectRatio="xMidYMid slice" focusable="false">
            <g class="bd-clouds">{clouds}</g>
            {kites_on.then(|| view! { <g class="bd-kites">{kites}</g> })}
            <g class="bd-birds">{birds}</g>
            <g class="bd-flies">{flies}</g>
        </svg>
    }
}

/// Foreground: hills, temple and diyas. Drawn above the wheel so the temple stands in front of it.
pub fn ground(diyas_on: bool) -> impl IntoView {
    let diyas = (0..9)
        .map(|i| {
            let x = 130 + i * 170;
            let y = 296 + (i % 2) * 8;
            let s = 1.0 + (i % 3) as f64 * 0.08;
            view! {
                <g transform=format!("translate({x} {y}) scale({s})")>
                    <ellipse cx="0" cy="26" rx="44" ry="7" class="bd-pool"/>
                    <circle class=format!("bd-glow g{}", i % 3) cx="0" cy="-14" r="78" fill="url(#kc-bd-glow)"/>
                    <path d="M-30 0C-28 16 -14 26 0 26C14 26 28 16 30 0Z" fill="url(#kc-bd-clay)" class="bd-bowl"/>
                    <ellipse cx="0" cy="0" rx="30" ry="6" class="bd-rim"/>
                    <ellipse cx="0" cy="1" rx="24" ry="4" class="bd-oil"/>
                    <path d="M-24 9Q0 16 24 9" class="bd-shine"/>
                    <path d="M0 0Q3 -5 2 -9" class="bd-wick"/>
                    <g class=format!("bd-flame fl{}", i % 4)>
                        <path d="M0 -42C10 -28 11 -12 0 -6C-11 -12 -10 -28 0 -42Z" fill="url(#kc-bd-flame)"/>
                        <ellipse cx="0" cy="-12" rx="2.6" ry="5.5" class="bd-core"/>
                    </g>
                </g>
            }
        })
        .collect_view();
    view! {
        <svg class="bd-ground" viewBox="0 0 1600 340" preserveAspectRatio="xMaxYMax slice" focusable="false">
            <defs>
                <linearGradient id="kc-bd-temple" x1="0" x2="1"><stop offset="0" class="bd-s1"/><stop offset=".55" class="bd-s2"/><stop offset="1" class="bd-s3"/></linearGradient>
                <linearGradient id="kc-bd-clay" x1="0" x2="1"><stop offset="0" stop-color="#E9A263"/><stop offset=".5" stop-color="#C46A32"/><stop offset="1" stop-color="#7C3516"/></linearGradient>
                <radialGradient id="kc-bd-flame" cx=".5" cy=".78" r=".7"><stop offset="0" stop-color="#FFF7C2"/><stop offset=".35" stop-color="#FFC236"/><stop offset=".8" stop-color="#FF7A12"/><stop offset="1" stop-color="#FF5A00" stop-opacity="0"/></radialGradient>
                <radialGradient id="kc-bd-glow"><stop offset="0" stop-color="#FFB347" stop-opacity=".55"/><stop offset="1" stop-color="#FFB347" stop-opacity="0"/></radialGradient>
            </defs>
            <path class="bd-hill h1" d="M0 190C200 120 380 170 600 150S1000 90 1250 140 1500 160 1600 130V340H0z"/>
            <g class="bd-temple" transform="translate(1330 262) scale(.95)">
                <ellipse cx="0" cy="2" rx="150" ry="9" class="bd-shadow"/>
                <g fill="url(#kc-bd-temple)" class="bd-stone">
                    <rect x="-130" y="-8" width="260" height="10"/><rect x="-118" y="-16" width="236" height="9"/>
                    <rect x="-96" y="-74" width="192" height="58"/>
                    <path d="M-104 -74H104L92 -88H-92Z"/><path d="M-84 -88H84L72 -102H-72Z"/><path d="M-62 -102H62L52 -114H-52Z"/>
                    <path d="M-50 -112C-48 -150 -34 -184 -10 -214L-6 -222H6L10 -214C34 -184 48 -150 50 -112Z"/>
                    <path d="M-86 -88C-84 -112 -74 -132 -60 -146L-54 -146C-50 -128 -48 -108 -48 -88Z"/>
                    <path d="M86 -88C84 -112 74 -132 60 -146L54 -146C50 -128 48 -108 48 -88Z"/>
                    <ellipse cx="0" cy="-224" rx="16" ry="6"/><path d="M-7 -226C-7 -240 7 -240 7 -226Z"/><rect x="-1.5" y="-262" width="3" height="26"/>
                </g>
                <g class="bd-lines">
                    <path d="M-49 -126H49M-46 -140H46M-42 -154H42M-37 -168H37M-31 -182H31M-24 -196H24M-17 -208H17M-96 -60H96M-96 -36H96"/>
                </g>
                <g class="bd-pillars"><rect x="-84" y="-70" width="10" height="52"/><rect x="-52" y="-70" width="10" height="52"/><rect x="-18" y="-70" width="10" height="52"/><rect x="8" y="-70" width="10" height="52"/><rect x="42" y="-70" width="10" height="52"/><rect x="74" y="-70" width="10" height="52"/></g>
                <path class="bd-door" d="M-16 -16V-48a16 16 0 0 1 32 0V-16z"/>
                <path class="bd-door side" d="M-64 -16V-40a10 10 0 0 1 20 0V-16zM44 -16V-40a10 10 0 0 1 20 0V-16z"/>
                <path class="bd-flag" d="M1.5 -262L34 -252L1.5 -242z"/>
                <path class="bd-toran" d="M-44 -50Q0 -34 44 -50"/>
            </g>
            <path class="bd-hill h2" d="M0 255C250 205 450 265 700 235S1150 195 1400 245 1560 255 1600 235V340H0z"/>
            {diyas_on.then(|| view! { <g class="bd-diyas">{diyas}</g> })}
        </svg>
    }
}
