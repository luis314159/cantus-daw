"""Contrast of marks on a rendered PNG (round 45, roll-views, ADR 0172).

    python -I tools/roll_views/contrast.py <shot.png> <name>=<x0>,<y0>,<x1>,<y1> [...]

For each named box (pixels of the PNG), the ground is the box's most common colour and the
mark is the pixel farthest from it in WCAG relative luminance; the ratio is WCAG 2's
(L1 + 0.05) / (L2 + 0.05). A glyph's body needs 3:1, words 4.5:1 (the kit's rule,
`feedback-themes-legible`). Antialiased edges are left out: the reading is the mark's core.
Needs Pillow.
"""

import sys
from collections import Counter

from PIL import Image


def lum(c):
    def ch(v):
        v = v / 255.0
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4

    r, g, b = c[:3]
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def ratio(a, b):
    la, lb = lum(a), lum(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def main():
    img = Image.open(sys.argv[1]).convert("RGB")
    for arg in sys.argv[2:]:
        name, box = arg.split("=")
        x0, y0, x1, y1 = (int(v) for v in box.split(","))
        px = [img.getpixel((x, y)) for x in range(x0, x1) for y in range(y0, y1)]
        ground = Counter(px).most_common(1)[0][0]
        ranked = sorted(px, key=lambda p: ratio(p, ground), reverse=True)
        # The core: the 95th percentile of the mark's pixels, not one stray pixel.
        marks = [p for p in ranked if ratio(p, ground) > 1.2]
        core = marks[max(0, len(marks) // 20)] if marks else ground
        print(f"{name}: {ratio(core, ground):.2f}:1  (mark {core}, ground {ground}, {len(marks)} px)")


if __name__ == "__main__":
    main()
