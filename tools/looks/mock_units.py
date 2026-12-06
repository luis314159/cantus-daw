"""Round 45, `looks` (ADR 0177 §3): the mock-ups of Comprimo's and Multiplex's dense knob
rows in Culmen's new look (knobs a kit size up, 28 → 36 pt; each section's arc in its own
colour, from the unit's own family; the arc only away from the default) — for the owner's
word before either is built (the owner, 2026-12-05: *"Comprimo and Multiplex each get their
own mock-up first"*).

Usage:
    python -I tools/looks/mock_units.py <comprimo.png> <multiplex.png> <out_dir>

The inputs are 1920 x 1080 renders at 125 % (Night, English) of the two editors as the
review shots draw them (`cargo run -p cantus-ui --example shoot -- <dir> dev-comp
dev-multiband`); the outputs are `<out_dir>/comprimo-knobs.png` and
`<out_dir>/multiplex-knobs.png`: today above, the proposal under it, each at 1:1 and x2.
Pure Pillow: each knob is the unit's own, enlarged, its lit parts recoloured.
"""
import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "assets", "fonts")
SHEET_BG = (24, 27, 32)
CAPTION = (225, 230, 236)
CAPTION_DIM = (150, 160, 172)


def font(size, weight="Regular"):
    return ImageFont.truetype(os.path.join(FONTS, f"BarlowSemiCondensed-{weight}.ttf"), size)


def lerp(a, b, t):
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))


def knob(size, value, arc, default, body=(34, 34, 40), rim=(84, 84, 96), track=(58, 58, 68)):
    """A knob `size` px: its track, the arc from `default` to `value` only when they
    differ, a body lit from above and a pointer."""
    s = 4
    n = size * s
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rw = max(2, size // 13) * s
    a0, a1 = 225.0, -45.0

    def ang(v):
        return a0 + (a1 - a0) * v

    box = (rw // 2, rw // 2, n - rw // 2 - 1, n - rw // 2 - 1)
    d.arc(box, start=-a0, end=-a1, fill=track, width=rw)
    if abs(value - default) > 1e-3:
        lo, hi = sorted((ang(default), ang(value)))
        d.arc(box, start=-hi, end=-lo, fill=arc, width=rw)
    inset = int(rw * 1.9)
    for i in range(12):
        t = i / 11
        o = inset + int(i * s * 0.35)
        d.ellipse((o, o - int(s * 0.6 * (1 - t)), n - o, n - o), fill=lerp(rim, body, t ** 0.6))
    th = math.radians(ang(value))
    c = n / 2
    r_in, r_out = (c - inset) * 0.35, (c - inset) * 0.92
    d.line([(c + r_in * math.cos(th), c - r_in * math.sin(th)),
            (c + r_out * math.cos(th), c - r_out * math.sin(th))],
           fill=(236, 238, 242), width=max(s * 2, n // 22))
    return im.resize((size, size), Image.LANCZOS)


def recolour(im, col):
    """The unit's own lit pixels (its arc, its LEDs: saturated and bright) moved to the
    hue of `col`, their lightness kept; the rest (the cap, the skirt, the ground) as they
    are, so the unit's skin stays its own."""
    import colorsys
    th, _, ts = colorsys.rgb_to_hls(*[c / 255 for c in col])
    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b = px[x, y][:3]
            h, l, sat = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
            if sat > 0.35 and l > 0.30:
                nr, ng, nb = colorsys.hls_to_rgb(th, l, max(sat * 0.9, ts * 0.8))
                px[x, y] = (int(nr * 255), int(ng * 255), int(nb * 255))
    return im


def regrow(base, cells, captions, new_d, shift, words=None):
    """`cells`: (cx, cy, old_r, label_y, value_y, value, default, colour). Each knob is the
    unit's own, enlarged from `2 * old_r` to `new_d` and its lit parts recoloured in its
    section's colour; the ground behind it copied from the column beside it (gradients
    kept); its label lifted and its value lowered by `shift`. `captions`: (x, y, text,
    colour) redrawn in their colour."""
    im = base.copy()
    d = ImageDraw.Draw(im)
    for cx, cy, r, ly, vy, _v, _dflt, col in cells:
        half = 32
        lab = base.crop((cx - half, ly - 11, cx + half, ly + 6))  # the words, not the old ticks
        val = base.crop((cx - half, vy - 11, cx + half, vy + 11))
        pad = 5
        old = base.crop((cx - r - pad, cy - r - pad, cx + r + pad, cy + r + pad))
        for y in range(ly - 11 - shift, vy + 12 + shift):
            g = base.getpixel((cx - half - 3, y))
            d.line((cx - half, y, cx + half, y), fill=g)
        if words:
            # The label set again in the unit's ink (a copy would carry the old knob's ticks).
            ink = max(lab.get_flattened_data(), key=lambda c: sum(c))
            d.text((cx, ly - shift), words.pop(0), font=font(15), fill=ink, anchor="mm")
        else:
            im.paste(lab, (cx - half, ly - 11 - shift))
        im.paste(val, (cx - half, vy - 11 + shift))
        f = new_d / (2 * r)
        big = old.resize((round(old.width * f), round(old.height * f)), Image.LANCZOS)
        big = recolour(big, col)
        im.paste(big, (cx - big.width // 2, cy - big.height // 2))
    for x, y, text, col in captions:
        f = font(13, "SemiBold")
        w = d.textlength(text, font=f)
        bg = base.getpixel((int(x - w / 2 - 4), y))
        d.rectangle((x - w / 2 - 2, y - 8, x + w / 2 + 2, y + 8), fill=bg)
        d.text((x, y), text, font=f, fill=col, anchor="mm")
    return im


def sheet(title, subtitle, panels, out):
    margin, gap, label_h = 32, 28, 58
    W = margin * 2 + max(p[2].width for p in panels)
    H = margin * 2 + 96 + sum(p[2].height + label_h + gap for p in panels)
    sh = Image.new("RGB", (W, H), SHEET_BG)
    d = ImageDraw.Draw(sh)
    d.text((margin, margin), title, font=font(30, "SemiBold"), fill=CAPTION)
    d.text((margin, margin + 42), subtitle, font=font(19), fill=CAPTION_DIM)
    y = margin + 96
    for cap, sub, im in panels:
        d.text((margin, y), cap, font=font(21, "SemiBold"), fill=CAPTION)
        d.text((margin, y + 26), sub, font=font(16), fill=CAPTION_DIM)
        sh.paste(im, (margin, y + label_h))
        y += im.height + label_h + gap
    sh.save(out)
    print(out, sh.size)


def x2(im):
    return im.resize((im.width * 2, im.height * 2), Image.NEAREST)


# Multiplex: the band card (crop at 320, 620 of the 1920 x 1080 render).
MB_BOX = (320, 620, 1300, 820)
MB_COL = {"above": (236, 124, 156), "below": (92, 198, 180), "response": (132, 158, 246),
          "key": (186, 134, 238)}
MB_X = [42, 108, 175, 256, 322, 388, 467, 533, 598, 667, 736, 815, 882]
MB_SEC = ["above"] * 3 + ["below"] * 3 + ["response"] * 5 + ["key"] * 2
# (value, default) along each knob's travel, read off today's pointers.
MB_VAL = [(0.55, 1.0), (0.42, 0.0), (0.62, 0.62), (0.38, 0.0), (0.10, 0.10), (0.62, 0.62),
          (0.30, 0.30), (0.25, 0.10), (0.45, 0.30), (0.18, 0.18), (0.50, 0.50), (0.70, 0.40),
          (0.78, 0.60)]
MB_CAPS = [(108, 80, "ABOVE", "above"), (322, 80, "BELOW", "below"),
           (598, 80, "RESPONSE", "response"), (849, 80, "KEY", "key")]

# Comprimo: Dynamics' small knobs, Time and Output (crop at 180, 580).
CP_BOX = (180, 580, 1740, 800)
CP_COL = {"dynamics": (244, 190, 64), "time": (92, 198, 180), "output": (126, 166, 246)}
CP_CELLS = [
    (197, 113, 75, 151, "dynamics", (0.45, 0.10)), (282, 113, 75, 151, "dynamics", (0.30, 0.30)),
    (367, 113, 75, 151, "dynamics", (0.62, 0.40)),
    (551, 113, 75, 151, "time", (0.40, 0.25)), (636, 113, 75, 151, "time", (0.50, 0.35)),
    (722, 113, 75, 151, "time", (0.30, 0.30)), (808, 113, 75, 151, "time", (0.12, 0.0)),
    (995, 99, 61, 137, "output", (0.50, 0.50)), (1080, 99, 61, 137, "output", (0.0, 0.0)),
    (1165, 99, 61, 137, "output", (1.0, 1.0)), (1250, 99, 61, 137, "output", (0.50, 0.50)),
    (1335, 99, 61, 137, "output", (0.50, 0.50)),
]


def main():
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(2)
    comp, mb, out = sys.argv[1:4]
    os.makedirs(out, exist_ok=True)
    # Multiplex.
    base = Image.open(mb).convert("RGB").crop(MB_BOX)
    cells = [(x, 138, 18, 110, 173, v, dflt, MB_COL[sec])
             for x, sec, (v, dflt) in zip(MB_X, MB_SEC, MB_VAL)]
    caps = [(x, y, t, MB_COL[c]) for x, y, t, c in MB_CAPS]
    words = ["Threshold", "Ratio", "Range"] * 2 + [
        "Knee", "Attack", "Release", "Lookahead", "Gain", "From", "To"]
    prop = regrow(base, cells, caps, 42, 10, words)  # the labels clear of the arcs and ticks
    sheet("Multiplex · perillas por sección, como Culmen (§6h)",
          "Hoy 28 pt (35 px a 125 %), un color. Propuesta: una talla más (42 px a 125 %, en su columna, las etiquetas con aire), ABOVE coral · BELOW verde agua · "
          "RESPONSE azul · KEY violeta, de la familia de colores de Multiplex; arco solo fuera del valor por defecto.",
          [("Hoy", "Multiplex › Band 3, Night 125 %, ×2", x2(base)),
           ("Propuesta", "la piel de Multiplex intacta, ×2", x2(prop))],
          os.path.join(out, "multiplex-knobs.png"))
    # Comprimo.
    base = Image.open(comp).convert("RGB").crop(CP_BOX)
    cells = [(cx, cy, 19, ly, vy, v, dflt, CP_COL[sec])
             for cx, cy, ly, vy, sec, (v, dflt) in CP_CELLS]
    caps = []
    prop = regrow(base, cells, caps, 45, 5)
    sheet("Comprimo · perillas por sección (§6h)",
          "Hoy 28 pt, todas en el ámbar de Comprimo. Propuesta: 36 pt (45 px a 125 %), DYNAMICS ámbar (el suyo) · "
          "TIME verde agua · OUTPUT azul; arco solo fuera del valor por defecto. Threshold, la grande, no cambia.",
          [("Hoy", "Comprimo › Dynamics, Time, Output, Night 125 %", base),
           ("Propuesta", "la piel de Comprimo intacta", prop)],
          os.path.join(out, "comprimo-knobs.png"))


if __name__ == "__main__":
    main()
