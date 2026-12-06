#!/usr/bin/env python3
"""The mixer's knobs in one look beside another, for the owner (round 45, `polish`; BACKLOG
§6l.G item 45; ADR 0175 §4): each theme at **real size** (the 125 % shot, pixel for pixel) and
in a **true close-up** (the same window drawn at 375 % on a canvas three times as large — the
vectors drawn large, never enlarged pixels). The close-up shows strips 3 and 4, panned, so the
light shows.

    shoot_polish <dir>/real/<variant>  [--paper] --theme=<id> --lang=es --zoom=1.25 \
        --finish=glow|crisp --line=0|1|2 mixer
    CANTUS_SHOT_W=5760 CANTUS_SHOT_H=3240 shoot_polish <dir>/close/<variant> … --zoom=3.75 …
    python tools/shots/ring_sheet.py [--set=light|dark] <dir> <out.png> glow:"Hoy · Resplandor" crisp:"Nítido" …

Nothing is resampled.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

# (id, label, dark): the light set the owner chose from, with the dark control; every dark theme.
SETS = {
    "light": [
        ("ultraviolet_paper", "Ultravioleta papel", False),
        ("daylight", "Luz de día", False),
        ("parchment", "Pergamino", False),
        ("slate_lapis_calm", "Pizarra lapislázuli (oscuro, control)", True),
    ],
    "dark": [
        ("slate_lapis_calm", "Slate Lapis Calm (predeterminado)", True),
        ("slate_lapis_night", "Slate Lapis Night", True),
        ("slate_lapis_grey", "Slate Lapis Grey", True),
        ("slate_night", "Slate Night", True),
        ("graphite_night", "Graphite Night", True),
        ("studio_ink_night", "Studio Ink Night", True),
        ("cantus_night", "Cantus Night", True),
        ("blue_hour", "Blue Hour", True),
        ("slate", "Pewter", True),
        ("ink_gold", "Ink & Gold", True),
        ("ultraviolet", "Ultraviolet", True),
        ("lagoon", "Lagoon", True),
        ("evergreen_night", "Evergreen Night", True),
        ("bordeaux", "Bordeaux", True),
        ("violet_night", "Violet Night", True),
        ("contrast", "Alto contraste", True),
    ],
}
# Strips 1–4 at 125 %, from the names to the knobs (x, y, w, h); the close-up: strips 3–4's
# knobs at 375 % (Charles and Percusión, panned).
REAL = (100, 125, 322, 250)
CLOSE = (740, 915, 470, 220)
STRIPS = [(2, "Charles"), (3, "Percusión")]


def font(size):
    for f in ("C:/Windows/Fonts/segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def shot(d, kind, v, theme, dark):
    z = "125" if kind == "real" else "375"
    name = f"mixer-{theme}-es-{z}.png" if dark else f"mixer-paper-{theme}-es-{z}.png"
    p = os.path.join(d, kind, v, name)
    return Image.open(p).convert("RGB") if os.path.exists(p) else None


def crop(im, box):
    x, y, w, h = box
    return im.crop((x, y, x + w, y + h))


def main(which, d, out, variants):
    big, mid, small = font(30), font(22), font(18)
    pad = 20
    col = max(REAL[2], CLOSE[2])
    w = pad + len(variants) * (col + pad)
    sheet = Image.new("RGB", (w, 20000), (24, 26, 30))
    dr = ImageDraw.Draw(sheet)
    title = {
        "light": "Perillas del mezclador: la luz con una línea fina",
        "dark": "Perillas del mezclador en los temas oscuros",
    }[which]
    dr.text((pad, 18), title, fill=(240, 240, 240), font=big)
    dr.text((pad, 58), "En cada tema: arriba a tamaño real (125 %); abajo el mismo mezclador dibujado "
            "a 375 % (vectores, sin ampliar píxeles).", fill=(190, 190, 190), font=small)
    y = 100
    for theme, label, dark in SETS[which]:
        imgs = []
        for v, _ in variants:
            r, c = shot(d, "real", v, theme, dark), shot(d, "close", v, theme, dark)
            if r is None or c is None:
                print("missing", theme, v)
                imgs = None
                break
            imgs.append((crop(r, REAL), crop(c, CLOSE)))
        if not imgs:
            continue
        dr.text((pad, y), label, fill=(235, 235, 235), font=mid)
        y += 34
        for j, (_, head) in enumerate(variants):
            dr.text((pad + j * (col + pad), y), head, fill=(220, 200, 150), font=small)
        y += 30
        for j, (r, _) in enumerate(imgs):
            sheet.paste(r, (pad + j * (col + pad), y))
        y += REAL[3] + 8
        for j in range(len(imgs)):
            for i, n in STRIPS:
                cx = pad + j * (col + pad) + (143 + 77.5 * i) * 3 - CLOSE[0]
                tw = dr.textlength(n, font=small)
                dr.text((cx - tw / 2, y), n, fill=(200, 200, 200), font=small)
        y += 28
        for j, (_, c) in enumerate(imgs):
            sheet.paste(c, (pad + j * (col + pad), y))
        y += CLOSE[3] + 40
    sheet = sheet.crop((0, 0, w, y))
    sheet.save(out)
    print(out, sheet.size)


if __name__ == "__main__":
    args = sys.argv[1:]
    which = "light"
    if args and args[0].startswith("--set="):
        which = args.pop(0).split("=", 1)[1]
    main(which, args[0], args[1], [tuple(a.split(":", 1)) for a in args[2:]])
