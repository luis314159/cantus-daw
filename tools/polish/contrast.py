#!/usr/bin/env python3
"""Contrast of what is drawn in a rectangle of a picture (round 43, polish's audit).

    python tools/polish/contrast.py <png> <label>:<x>,<y>,<w>,<h> ...

For each rectangle: the ground (the commonest colour), the ink (the colour farthest from it
in luminance) and their WCAG contrast. A glyph's anti-aliased edge is lighter than its core,
so the ink is the best case the eye gets; text needs 4.5:1, anything else 3:1.
"""
import sys
from collections import Counter
from PIL import Image


def lum(c):
    def f(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = c[:3]
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)


def ratio(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


im = Image.open(sys.argv[1]).convert("RGB")
for spec in sys.argv[2:]:
    label, box = spec.split(":")
    x, y, w, h = [int(v) for v in box.split(",")]
    cut = im.crop((x, y, x + w, y + h))
    raw = cut.tobytes()
    px = [tuple(raw[i:i + 3]) for i in range(0, len(raw), 3)]
    ground = Counter(px).most_common(1)[0][0]
    ink = max(px, key=lambda c: abs(lum(c) - lum(ground)))
    print(f"{label:28s} ground #{'%02x%02x%02x' % ground}  ink #{'%02x%02x%02x' % ink}  {ratio(ground, ink):5.2f}:1")
