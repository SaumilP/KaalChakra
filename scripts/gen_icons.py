#!/usr/bin/env python3
"""Generate the KaalChakra "Udaya" icon: a sunrise with five rays (one per Panchang limb) in a ring,
gold and porcelain on a maroon tile. Writes the web icons, the README mark and the desktop app icons.
Needs node with `playwright` on NODE_PATH and Pillow. Run from the repo root."""
import math
import os
import subprocess
import tempfile

from PIL import Image

WEB = "apps/web/assets/icons"
DESK = "apps/desktop/src-tauri/icons"
MAROON, PORCELAIN, GOLD = "#6E1F25", "#FAF7F0", "#E7B877"


def mark():
    """The Udaya mark in a 64-unit box."""
    s = f'<circle cx="32" cy="32" r="27" fill="none" stroke="{PORCELAIN}" stroke-width="3.4"/>'
    s += f'<path d="M21,40 A11,11 0 0 1 43,40Z" fill="{GOLD}"/>'
    for ang in (18, 54, 90, 126, 162):
        t = math.radians(-ang)
        x1, y1 = 32 + 16.5 * math.cos(t), 40 + 16.5 * math.sin(t)
        x2, y2 = 32 + 23 * math.cos(t), 40 + 23 * math.sin(t)
        s += f'<line x1="{x1:.2f}" y1="{y1:.2f}" x2="{x2:.2f}" y2="{y2:.2f}" stroke="#EBA588" stroke-width="3.2" stroke-linecap="round"/>'
    s += f'<line x1="14" y1="40" x2="50" y2="40" stroke="{PORCELAIN}" stroke-width="3.2" stroke-linecap="round"/>'
    s += f'<line x1="22" y1="47" x2="42" y2="47" stroke="{PORCELAIN}" stroke-width="3.2" stroke-linecap="round"/>'
    return s


def svg(kind="tile"):
    """kind: tile (rounded), full (square, mark inside the maskable safe zone)."""
    if kind == "full":
        bg, scale = f'<rect width="64" height="64" fill="{MAROON}"/>', 0.56
    else:
        bg, scale = f'<rect width="64" height="64" rx="14" fill="{MAROON}"/>', 0.68
    off = 32 - 32 * scale
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">{bg}<g transform="translate({off:.2f} {off:.2f}) scale({scale})">{mark()}</g></svg>\n'


os.makedirs(WEB, exist_ok=True)
open(f"{WEB}/icon.svg", "w").write(svg())
open("docs/assets/mark.svg", "w").write(svg())  # README header
jobs = [
    (f"{WEB}/icon-192.png", 192, "tile"),
    (f"{WEB}/icon-512.png", 512, "tile"),
    (f"{WEB}/icon-maskable-512.png", 512, "full"),
    (f"{WEB}/apple-touch-icon.png", 180, "full"),
    (f"{DESK}/icon.png", 512, "tile"),
    (f"{DESK}/icon-1024.tmp.png", 1024, "tile"),
    (f"{DESK}/128x128@2x.png", 256, "tile"),
    (f"{DESK}/128x128.png", 128, "tile"),
    (f"{DESK}/64x64.png", 64, "tile"),
    (f"{DESK}/32x32.png", 32, "tile"),
]
with tempfile.TemporaryDirectory() as t:
    js = "const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage();"
    for i, (path, size, kind) in enumerate(jobs):
        open(f"{t}/{i}.svg", "w").write(svg(kind).replace("<svg ", f'<svg width="{size}" height="{size}" ', 1))
        js += f"await p.setViewportSize({{width:{size},height:{size}}});await p.goto('file://{t}/{i}.svg');await p.screenshot({{path:'{path}',omitBackground:true}});"
    js += "await b.close();})()"
    open(f"{t}/r.js", "w").write(js)
    subprocess.run(["node", f"{t}/r.js"], check=True, env={**os.environ, "NODE_PATH": subprocess.check_output(["npm", "root", "-g"]).decode().strip()})

big = Image.open(f"{DESK}/icon-1024.tmp.png").convert("RGBA")
big.save(f"{DESK}/icon.icns")
big.save(f"{DESK}/icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
os.remove(f"{DESK}/icon-1024.tmp.png")
