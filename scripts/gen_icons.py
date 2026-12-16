#!/usr/bin/env python3
"""Generate the KaalChakra icon: a terracotta orbital mark on porcelain.
Writes apps/web/assets/icons/icon.svg and renders PNGs with Playwright (node must find `playwright`)."""
import math
import subprocess
import tempfile
import os

OUT = "apps/web/assets/icons"


def svg(maskable=False):
    """Porcelain tile with a terracotta orbital mark (three interlocking orbits around a centre point)."""
    bg = (
        '<rect width="100" height="100" fill="#FAF7F0"/>'
        if maskable
        else '<rect x=".75" y=".75" width="98.5" height="98.5" rx="22" fill="#FAF7F0" stroke="#E5DDD0" stroke-width="1.5"/>'
    )
    scale = 1.0 if maskable else 1.25
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
{bg}
<g transform="translate(50 50) scale({scale * 0.8 if maskable else scale}) translate(-32 -32) translate(-18 -18) translate(18 18)" fill="none" stroke="#A34428" stroke-width="2.6" stroke-linecap="round">
<circle cx="32" cy="32" r="25"/><ellipse cx="32" cy="32" rx="12" ry="25" transform="rotate(45 32 32)"/><ellipse cx="32" cy="32" rx="12" ry="25" transform="rotate(-45 32 32)"/>
<circle cx="32" cy="32" r="4" fill="#A34428"/><circle cx="32" cy="7" r="2.6" fill="#DCA45B" stroke="none"/>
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
