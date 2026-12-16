#!/usr/bin/env python3
"""Generate the KalaChakra icon: a clock face whose dial is a 24-spoke chakra (wheel of time).
Writes apps/web/assets/icons/icon.svg and renders PNGs with Playwright (node must find `playwright`)."""
import math
import subprocess
import tempfile
import os

OUT = "apps/web/assets/icons"


def svg(maskable=False):
    bg = (
        '<rect width="100" height="100" fill="url(#bg)"/>'
        if maskable
        else '<rect width="100" height="100" rx="22" fill="url(#bg)"/>'
    )
    scale = 0.8 if maskable else 1.0
    spokes = "".join(
        f'<line x1="50" y1="{50 - 11}" x2="50" y2="{50 - 29}" transform="rotate({i * 15} 50 50)" '
        f'stroke="url(#gold)" stroke-width="{1.5 if i % 2 == 0 else 0.8}" stroke-linecap="round"/>'
        for i in range(24)
    )
    dots = "".join(
        f'<circle cx="50" cy="{50 - 37}" r="{1.9 if i % 3 == 0 else 1.2}" transform="rotate({i * 30} 50 50)" '
        f'fill="{"#FF8A3D" if i % 3 == 0 else "#FFF1D6"}"/>'
        for i in range(12)
    )
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
<defs>
<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#9B2247"/><stop offset=".55" stop-color="#5B1450"/><stop offset="1" stop-color="#2B1146"/></linearGradient>
<radialGradient id="glow" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#FF8A3D" stop-opacity=".55"/><stop offset="1" stop-color="#FF8A3D" stop-opacity="0"/></radialGradient>
<linearGradient id="gold" gradientUnits="userSpaceOnUse" x1="15" y1="15" x2="85" y2="85"><stop offset="0" stop-color="#FFE59A"/><stop offset=".5" stop-color="#E8B23E"/><stop offset="1" stop-color="#B9791F"/></linearGradient>
</defs>
{bg}
<g transform="translate(50 50) scale({scale}) translate(-50 -50)">
<circle cx="50" cy="50" r="40" fill="url(#glow)"/>
<circle cx="50" cy="50" r="42" fill="none" stroke="url(#gold)" stroke-width="3"/>
<circle cx="50" cy="50" r="33" fill="none" stroke="url(#gold)" stroke-width=".9" opacity=".9"/>
<circle cx="50" cy="50" r="30.5" fill="#2B1146" fill-opacity=".35"/>
{dots}
{spokes}
<g stroke-linecap="round">
<line x1="50" y1="50" x2="36.5" y2="38.5" stroke="#2B1146" stroke-width="5.2"/>
<line x1="50" y1="50" x2="73" y2="31" stroke="#2B1146" stroke-width="4"/>
<line x1="50" y1="50" x2="36.5" y2="38.5" stroke="#FFF7E8" stroke-width="3.2"/>
<line x1="50" y1="50" x2="73" y2="31" stroke="#FFF7E8" stroke-width="2.2"/>
<line x1="50" y1="50" x2="73" y2="31" stroke="#FF8A3D" stroke-width="2.2" stroke-dasharray="0 17 7 100"/>
</g>
<circle cx="50" cy="50" r="5" fill="url(#gold)" stroke="#2B1146" stroke-width="1.2"/>
<circle cx="50" cy="50" r="1.8" fill="#E8590C"/>
</g>
</svg>
'''


os.makedirs(OUT, exist_ok=True)
open(f"{OUT}/icon.svg", "w").write(svg())
jobs = [("icon-192.png", 192, False), ("icon-512.png", 512, False), ("icon-maskable-512.png", 512, True), ("apple-touch-icon.png", 180, False)]
with tempfile.TemporaryDirectory() as t:
    for name, size, mask in jobs:
        open(f"{t}/{name}.svg", "w").write(svg(mask))
    js = "const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage();" + "".join(
        f"await p.setViewportSize({{width:{s},height:{s}}});await p.goto('file://{t}/{n}.svg');"
        f"await p.screenshot({{path:'{OUT}/{n}',omitBackground:true}});"
        for n, s, _ in jobs
    ) + "await b.close();})()"
    open(f"{t}/r.js", "w").write(js)
    subprocess.run(["node", f"{t}/r.js"], check=True, env={**os.environ, "NODE_PATH": subprocess.check_output(["npm", "root", "-g"]).decode().strip()})
