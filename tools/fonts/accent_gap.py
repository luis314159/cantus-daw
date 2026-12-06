#!/usr/bin/env python3
"""Where a small bold weight closes its accents (round 45, `polish`; ADR 0175 §6).

    cargo run -p cantus-ui --example accent_gap -- <out.png>
    python tools/fonts/accent_gap.py <out.png> [--threshold 0.45]

Reads the picture `examples/accent_gap.rs` writes («i», «í», «Í» in each bundled SemiBold and
Medium file at 7–24 px by half pixels, white on black, through egui's rasteriser) and says,
per file and glyph, at which sizes the dot or the accent stands clear of its stem: some row
between them whose brightest pixel is under `threshold` of the glyph's peak (default 45 %: a
gap the eye reads as a gap at arm's length). The last line per file is the smallest size from
which every glyph is clear at every larger size — the size under which the kit sets that
weight in Medium instead (`design::role::clear_bold_px`).
"""
import sys

from PIL import Image

FILES = [
    "gap-barlow-regular", "gap-barlow-semibold", "gap-barlow-medium", "gap-sofia-650", "gap-sofia-600",
    "gap-sofia-500", "gap-plexcond-semibold", "gap-plexcond-medium",
    "gap-plexsans-semibold", "gap-plexcond-regular",
]
FILES = FILES + [f + "-nohint" for f in FILES]
GLYPHS = ["i", "í", "Í"]
CELL = 40
FIRST_PX = 7.0
STEPS = 35


def clear(im, x0, y0, threshold):
    w, h = CELL, CELL
    rows = []
    for y in range(y0, y0 + h):
        rows.append(max(im.getpixel((x, y)) for x in range(x0, x0 + w)))
    peak = max(rows)
    if peak == 0:
        return None
    ink = [i for i, v in enumerate(rows) if v >= 0.5 * peak]
    top, bottom = ink[0], ink[-1]
    between = rows[top:bottom + 1]
    # A gap: a row under the threshold between the first and the last inked row.
    return min(between) < threshold * peak


def main(argv):
    path = argv[0]
    threshold = 0.45
    if "--threshold" in argv:
        threshold = float(argv[argv.index("--threshold") + 1])
    im = Image.open(path).convert("L")
    sys.stdout.reconfigure(encoding="utf-8")
    for f, key in enumerate(FILES):
        opens = []
        for g, glyph in enumerate(GLYPHS):
            row = f * len(GLYPHS) + g
            line = []
            for step in range(STEPS):
                px = FIRST_PX + step * 0.5
                ok = clear(im, step * CELL, row * CELL, threshold)
                line.append((px, ok))
            first = None
            for px, ok in line:
                if ok and first is None:
                    first = px
                elif not ok:
                    first = None
            opens.append(first)
            marks = "".join("." if ok else "#" for _, ok in line)
            print(f"{key:24s} {glyph}  {marks}  clear from {first}")
        worst = None if None in opens else max(opens)
        print(f"{key:24s} all clear from {worst} px")
    print("(# closed, . clear; columns 7.0 … 24.0 px by 0.5)")


if __name__ == "__main__":
    main(sys.argv[1:])
