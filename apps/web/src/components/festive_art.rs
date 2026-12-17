//! Festival scenes: one original, animated SVG per kind of festival, so a page shows what the festival is
//! about (kites for Uttarayan, the diya only on Diwali days, a tree for Christmas, and a neutral lotus for
//! everything without its own scene). Reused by the festival page, the day page's celebration layout and
//! anywhere else that wants a festive illustration. Animation is CSS-only and transform-only (style.css,
//! ".fa-*"), and it stops under reduced motion. Pass a festival id to [`scene`] or a kind to [`scene_of`].

use crate::components::intro::motif;
use leptos::prelude::*;

/// The scene kind for a festival id. Kinds without a drawing of their own fall back to the neutral lotus.
pub fn kind(id: &str) -> &'static str {
    match motif(id) {
        k @ ("diya" | "kite" | "tree" | "colours" | "flag" | "dandiya" | "moon" | "fire"
        | "flute") => k,
        _ => "flower",
    }
}

/// True when the scene throws embers (the page adds rising sparks behind it).
pub fn has_embers(kind: &str) -> bool {
    matches!(kind, "diya" | "fire")
}

/// Scene for a festival id.
pub fn scene(id: &str) -> impl IntoView {
    scene_of(kind(id))
}

/// Scene for a kind from [`kind`].
pub fn scene_of(kind: &'static str) -> impl IntoView {
    let art = match kind {
        "diya" => view! {
            <defs>
                <radialGradient id="fa-glow" cx="50%" cy="38%" r="55%">
                    <stop offset="0" stop-color="#FFD27A" stop-opacity=".9"/>
                    <stop offset=".5" stop-color="#F59E0B" stop-opacity=".25"/>
                    <stop offset="1" stop-color="#F59E0B" stop-opacity="0"/>
                </radialGradient>
                <linearGradient id="fa-clay" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#C77A3A"/>
                    <stop offset="1" stop-color="#6B3414"/>
                </linearGradient>
            </defs>
            <circle class="fa-halo" cx="150" cy="86" r="130" fill="url(#fa-glow)"/>
            <g class="fa-flame">
                <path d="M150 26c18 24 22 42 12 58-6 9-18 9-24 0-10-16-6-34 12-58z" fill="#FFB02E"/>
                <path d="M150 52c8 12 10 22 5 30-3 5-9 5-12 0-5-8-1-18 7-30z" fill="#FFF3C2"/>
            </g>
            <path d="M60 118c0 44 38 72 90 72s90-28 90-72z" fill="url(#fa-clay)"/>
            <path d="M60 118h180" stroke="#F0B268" stroke-width="5" stroke-linecap="round"/>
            <ellipse cx="150" cy="198" rx="70" ry="9" fill="#000" opacity=".35"/>
        }
        .into_any(),
        "kite" => view! {
            <circle class="fa-halo" cx="232" cy="52" r="34" fill="#FFD27A" opacity=".35"/>
            <g class="fa-kite fa-k1">
                <path d="M110 18l42 48-42 78-42-78z" fill="#F97316"/>
                <path d="M110 18l42 48H68z" fill="#FDBA74"/>
                <path d="M110 18v126M68 66h84" stroke="#7C2D12" stroke-width="2" fill="none"/>
                <path d="M110 144c-12 14 12 20 0 34s12 18 0 34" stroke="#FDE68A" stroke-width="3" fill="none"/>
            </g>
            <g class="fa-kite fa-k2">
                <path d="M220 70l30 34-30 56-30-56z" fill="#EC4899"/>
                <path d="M220 70l30 34h-60z" fill="#F9A8D4"/>
                <path d="M220 70v90M190 104h60" stroke="#831843" stroke-width="2" fill="none"/>
                <path d="M220 160c-9 10 9 14 0 24s9 12 0 24" stroke="#FDE68A" stroke-width="3" fill="none"/>
            </g>
            <g class="fa-kite fa-k3">
                <path d="M40 90l24 28-24 46-24-46z" fill="#22C55E"/>
                <path d="M40 90l24 28H16z" fill="#BBF7D0"/>
                <path d="M40 90v74M16 118h48" stroke="#14532D" stroke-width="2" fill="none"/>
                <path d="M40 164c-8 8 8 12 0 20s8 10 0 18" stroke="#FDE68A" stroke-width="3" fill="none"/>
            </g>
        }
        .into_any(),
        "tree" => view! {
            <g class="fa-snow">
                <circle cx="40" cy="20" r="3" fill="#fff"/><circle cx="90" cy="10" r="2.5" fill="#fff"/>
                <circle cx="210" cy="14" r="3" fill="#fff"/><circle cx="260" cy="24" r="2.5" fill="#fff"/>
                <circle cx="130" cy="6" r="2" fill="#fff"/><circle cx="180" cy="4" r="3" fill="#fff"/>
            </g>
            <path d="M150 36l50 62h-24l42 52h-36l34 40H84l34-40H82l42-52h-24z" fill="#15803D"/>
            <path d="M150 36l50 62h-24l42 52h-36l34 40H150z" fill="#166534" opacity=".55"/>
            <rect x="138" y="190" width="24" height="22" rx="3" fill="#7C4A21"/>
            <path class="fa-star" d="M150 6l7 15 16 2-12 11 3 16-14-8-14 8 3-16-12-11 16-2z" fill="#FDE047"/>
            <circle class="fa-bauble fa-b1" cx="132" cy="110" r="6" fill="#EF4444"/>
            <circle class="fa-bauble fa-b2" cx="168" cy="140" r="6" fill="#38BDF8"/>
            <circle class="fa-bauble fa-b3" cx="120" cy="165" r="6" fill="#FDE047"/>
            <circle class="fa-bauble fa-b1" cx="176" cy="178" r="6" fill="#F472B6"/>
        }
        .into_any(),
        "colours" => view! {
            <circle class="fa-puff fa-p1" cx="100" cy="120" r="56" fill="#EC4899" opacity=".78"/>
            <circle class="fa-puff fa-p2" cx="190" cy="100" r="50" fill="#FACC15" opacity=".78"/>
            <circle class="fa-puff fa-p3" cx="150" cy="150" r="46" fill="#22C55E" opacity=".72"/>
            <circle class="fa-puff fa-p4" cx="220" cy="160" r="38" fill="#3B82F6" opacity=".72"/>
            <circle class="fa-puff fa-p5" cx="70" cy="70" r="30" fill="#F97316" opacity=".75"/>
        }
        .into_any(),
        "flag" => view! {
            <rect x="60" y="14" width="6" height="200" rx="3" fill="#E5E7EB"/>
            <g class="fa-cloth">
                <rect x="66" y="22" width="190" height="42" fill="#FF9933"/>
                <rect x="66" y="64" width="190" height="42" fill="#F8FAFC"/>
                <rect x="66" y="106" width="190" height="42" fill="#138808"/>
            </g>
            <g class="fa-wheel">
                <circle cx="161" cy="85" r="17" fill="none" stroke="#1E3A8A" stroke-width="3"/>
                <path d="M161 68v34M144 85h34M149 73l24 24M173 73l-24 24" stroke="#1E3A8A" stroke-width="2"/>
            </g>
        }
        .into_any(),
        "dandiya" => view! {
            <g class="fa-ring">
                <circle cx="150" cy="110" r="84" fill="none" stroke="#FDE68A" stroke-width="2" stroke-dasharray="3 12" stroke-linecap="round"/>
                <circle cx="150" cy="26" r="9" fill="#EC4899"/><circle cx="234" cy="110" r="9" fill="#FACC15"/>
                <circle cx="150" cy="194" r="9" fill="#22C55E"/><circle cx="66" cy="110" r="9" fill="#38BDF8"/>
            </g>
            <g class="fa-stick fa-s1"><rect x="143" y="40" width="14" height="140" rx="7" fill="#F59E0B"/><rect x="143" y="40" width="14" height="22" rx="7" fill="#DC2626"/><rect x="143" y="158" width="14" height="22" rx="7" fill="#DC2626"/></g>
            <g class="fa-stick fa-s2"><rect x="143" y="40" width="14" height="140" rx="7" fill="#FB923C"/><rect x="143" y="40" width="14" height="22" rx="7" fill="#16A34A"/><rect x="143" y="158" width="14" height="22" rx="7" fill="#16A34A"/></g>
        }
        .into_any(),
        "moon" => view! {
            <circle class="fa-halo" cx="150" cy="104" r="100" fill="#E0E7FF" opacity=".16"/>
            <circle cx="150" cy="104" r="62" fill="#F1F5F9"/>
            <circle cx="128" cy="86" r="12" fill="#CBD5E1"/><circle cx="170" cy="118" r="16" fill="#CBD5E1"/><circle cx="142" cy="132" r="7" fill="#CBD5E1"/>
            <circle class="fa-tw fa-t1" cx="46" cy="40" r="3" fill="#fff"/><circle class="fa-tw fa-t2" cx="250" cy="52" r="3" fill="#fff"/>
            <circle class="fa-tw fa-t3" cx="60" cy="170" r="2.5" fill="#fff"/><circle class="fa-tw fa-t1" cx="258" cy="164" r="3" fill="#fff"/>
        }
        .into_any(),
        "fire" => view! {
            <path d="M70 196l160-34M70 162l160 34" stroke="#7C4A21" stroke-width="12" stroke-linecap="round"/>
            <g class="fa-flame fa-big">
                <path d="M150 20c34 40 52 76 30 112-14 22-46 22-60 0-22-36-4-72 30-112z" fill="#F97316"/>
                <path d="M150 62c18 24 26 44 14 66-8 12-28 12-36 0-12-22-4-42 22-66z" fill="#FDE047"/>
            </g>
        }
        .into_any(),
        "flute" => view! {
            <circle class="fa-halo" cx="150" cy="100" r="86" fill="#38BDF8" opacity=".16"/>
            <g class="fa-feather">
                <path d="M150 196C130 140 120 90 150 30c30 60 20 110 0 166z" fill="#0F766E"/>
                <ellipse cx="150" cy="78" rx="26" ry="38" fill="#2563EB"/>
                <ellipse cx="150" cy="76" rx="14" ry="22" fill="#14B8A6"/>
                <ellipse cx="150" cy="74" rx="6" ry="11" fill="#1E1B4B"/>
            </g>
            <g transform="rotate(-32 150 130)"><rect x="40" y="124" width="220" height="12" rx="6" fill="#F59E0B"/><circle cx="96" cy="130" r="3" fill="#78350F"/><circle cx="124" cy="130" r="3" fill="#78350F"/><circle cx="152" cy="130" r="3" fill="#78350F"/><circle cx="180" cy="130" r="3" fill="#78350F"/></g>
        }
        .into_any(),
        _ => view! {
            <g class="fa-lotus">
                <g fill="#F472B6"><ellipse cx="150" cy="70" rx="22" ry="52"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(45 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(90 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(135 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(180 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(225 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(270 150 120)"/><ellipse cx="150" cy="70" rx="22" ry="52" transform="rotate(315 150 120)"/></g>
                <g fill="#FBCFE8" opacity=".85"><ellipse cx="150" cy="86" rx="14" ry="34"/><ellipse cx="150" cy="86" rx="14" ry="34" transform="rotate(90 150 120)"/><ellipse cx="150" cy="86" rx="14" ry="34" transform="rotate(180 150 120)"/><ellipse cx="150" cy="86" rx="14" ry="34" transform="rotate(270 150 120)"/></g>
            </g>
            <circle class="fa-halo" cx="150" cy="120" r="16" fill="#FDE047"/>
        }
        .into_any(),
    };
    view! {
        <svg class=format!("fa fa-{kind}") viewBox="0 0 300 220" aria-hidden="true">{art}</svg>
    }
}
