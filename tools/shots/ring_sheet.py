#!/usr/bin/env python3
"""The mixer's knobs as they are (Glow) and crisp, for the owner (round 45, `polish`; BACKLOG
§6l.G item 45; ADR 0175 §4): each theme at **real size** (the 125 % shot, pixel for pixel) and
in a **true close-up** (the same window drawn at 375 % on a canvas three times as large — the
vectors drawn large, never enlarged pixels), "Hoy · Brillo" beside "Propuesta · Nítido".

    bash <scratchpad>/ring2.sh            (shoot_polish: real/<ring>/ and close/<ring>/ per theme;
                                           CANTUS_SHOT_W=5760 CANTUS_SHOT_H=3240 --zoom=3.75)
    python tools/shots/ring_sheet.py <dir> <out.png>

`<dir>` holds `real/glow`, `real/crisp`, `close/glow`, `close/crisp` (and `crisp-all` for the
dark theme's option). Nothing is resampled.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

THEMES = [
    ("ultraviolet_paper", "Ultravioleta papel", "paper"),
    ("daylight", "Luz de día", "paper"),
    ("parchment", "Pergamino", "paper"),
    ("slate_lapis_calm", "Pizarra lapislázuli (oscuro, control)", "dark"),
]
# Strips 1–8 at 125 %: names to the knobs (x, y, w, h) in the real shot; the close-up is x3.
REAL = (100, 125, 785, 250)
CLOSE = (100 * 3, 312 * 3, 330 * 3, 66 * 3)
NAMES = ["Bombo", "Palmas", "Charles", "Percusión"]


def font(size):
    for f in ("C:/Windows/Fonts/segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def shot(d, kind, ring, theme, dark):
    name = f"mixer-{theme}-es-{'125' if kind == 'real' else '375'}.png"
    if not dark:
        name = f"mixer-paper-{theme}-es-{'125' if kind == 'real' else '375'}.png"
    p = os.path.join(d, kind, ring, name)
    return Image.open(p).convert("RGB") if os.path.exists(p) else None


def crop(im, box):
    x, y, w, h = box
    return im.crop((x, y, x + w, y + h))


def main(d, out):
    big, mid, small = font(30), font(22), font(18)
    pad = 24
    rows = []
    for theme, label, kind in THEMES:
        dark = kind == "dark"
        right = "crisp-all" if dark else "crisp"
        pair = []
        for ring in ("glow", right):
            r = shot(d, "real", ring, theme, dark)
            c = shot(d, "close", ring, theme, dark)
            if r is None or c is None:
                print("missing", theme, ring)
                break
            pair.append((crop(r, REAL), crop(c, CLOSE)))
        if len(pair) == 2:
            rows.append((label, dark, pair))
    cw = max(p[1].width for _, _, pr in rows for p in pr)
    rw = max(p[0].width for _, _, pr in rows for p in pr)
    col = max(cw, rw)
    w = pad * 3 + col * 2
    h = 110 + sum(70 + pr[0][0].height + 50 + pr[0][1].height + 60 for _, _, pr in rows)
    sheet = Image.new("RGB", (w, h), (24, 26, 30))
    dr = ImageDraw.Draw(sheet)
    dr.text((pad, 20), "Perillas del mezclador en los temas claros", fill=(240, 240, 240), font=big)
    dr.text((pad, 62), "Arriba de cada tema: tamaño real (125 %). Abajo: el mismo mezclador dibujado a "
            "375 % (vectores, sin ampliar píxeles).", fill=(190, 190, 190), font=small)
    y = 110
    for label, dark, pair in rows:
        dr.text((pad, y), label, fill=(235, 235, 235), font=mid)
        heads = ("Hoy · Brillo", "Opción: Nítido también en oscuro" if dark else "Propuesta · Nítido")
        for j, head in enumerate(heads):
            dr.text((pad + j * (col + pad), y + 34), head, fill=(220, 200, 150), font=small)
        y += 70
        for j, (r, _) in enumerate(pair):
            sheet.paste(r, (pad + j * (col + pad), y))
        y += pair[0][0].height + 10
        # The channel names over the close-up's columns (strips 1–4: 77.5 pt apart at 125 %).
        for j, (_, c) in enumerate(pair):
            x0 = pad + j * (col + pad)
            for i, n in enumerate(NAMES):
                cx = x0 + (143 + 77.5 * i) * 3 - CLOSE[0]
                tw = dr.textlength(n, font=small)
                dr.text((cx - tw / 2, y + 8), n, fill=(200, 200, 200), font=small)
        y += 40
        for j, (_, c) in enumerate(pair):
            sheet.paste(c, (pad + j * (col + pad), y))
        y += pair[0][1].height + 60
    sheet = sheet.crop((0, 0, w, y))
    sheet.save(out)
    print(out, sheet.size, len(rows), "themes")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
