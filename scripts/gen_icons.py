#!/usr/bin/env python3
"""Draw the KalaChakra app icon (a 24-spoke wheel of time) as PNG files. Needs Pillow."""
import math
from PIL import Image, ImageDraw

MAROON, SAFFRON, GOLD, IVORY = (123, 30, 43), (232, 89, 12), (232, 178, 62), (255, 247, 232)


def icon(size, maskable=False):
    s = size * 4  # supersample
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    r = int(s * (0.0 if maskable else 0.22))
    d.rounded_rectangle([0, 0, s - 1, s - 1], radius=r, fill=MAROON)
    c = s / 2
    outer = s * (0.30 if maskable else 0.36)
    d.ellipse([c - outer, c - outer, c + outer, c + outer], outline=GOLD, width=int(s * 0.035))
    for i in range(24):
        a = math.radians(i * 15)
        d.line([c + math.cos(a) * s * 0.10, c + math.sin(a) * s * 0.10, c + math.cos(a) * (outer - s * 0.02), c + math.sin(a) * (outer - s * 0.02)], fill=GOLD if i % 2 == 0 else SAFFRON, width=int(s * 0.012))
    hub = s * 0.085
    d.ellipse([c - hub, c - hub, c + hub, c + hub], fill=SAFFRON, outline=IVORY, width=int(s * 0.014))
    return img.resize((size, size), Image.LANCZOS)


for name, size, maskable in [("icon-192.png", 192, False), ("icon-512.png", 512, False), ("icon-maskable-512.png", 512, True), ("apple-touch-icon.png", 180, False)]:
    icon(size, maskable).save(f"apps/web/assets/icons/{name}")
