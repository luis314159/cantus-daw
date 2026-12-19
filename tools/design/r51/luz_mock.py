"""Round 51 design: the stage-light recipe as a setting (the owner, 2026-12-19: «sólo al
saxofón por ahora; dejarlo configurable para quien le guste»).

python luz_mock.py <work dir> <out png>

Settings › Scenes, in the app's default look (Slate Lapis Night): one choice, which scenes
take the stage recipe (back light, colour on the curtain, the spot), «Sólo Halitus» by
default, and per scene a switch with today's picture beside a preview of the recipe on it.
The previews are a 2-D treatment of today's captures (a direction, not a render).
"""
import os
import sys

import numpy as np
from PIL import Image

import kit
import shade
from kit import Canvas

# Slate Lapis Night, as the kit draws it (selection lapis, panels slate)
APP = dict(
    bg="#121419", chrome="#0d0f13", panel_top="#1d2027", panel="#181b21", panel_edge="#2c313b",
    tick="#5b86e5", title="#e8ebf1", rule="#2f3540", text="#e3e6ec", text_dim="#9aa2b0",
    unit="#8fb0f5", accent="#5b86e5", dim="#4a5160", track="#566072", cap="#262a31",
    cap_edge="#0c0e11", cap_hi="#363b44", ridge="#4b5260", pointer="#f3f5f8", well="#0f1115",
    well_edge="#2c313b", sel="#24407e", sel_top="#2f4f95", sel_text="#ffffff", tab_text="#a9bdf0")


def recipe(im):
    """Today's capture under the stage recipe: the room darker, a warm spot on the
    instrument, the back washed in the curtain's deep red, a warm rim on every edge."""
    x = (np.asarray(im.convert("RGB"), float) / 255.0) ** 2.2
    H, Wd = x.shape[:2]
    yy, xx = np.mgrid[0:H, 0:Wd]
    r = np.hypot((xx / Wd - 0.5) * Wd / H, yy / H - 0.56)
    spot = 0.28 + 0.90 * np.exp(-(r / 0.38) ** 2)
    x = x * spot[..., None] * np.array([1.05, 1.0, 0.93])
    back = (1 - np.exp(-(r / 0.45) ** 2))[..., None]
    x = x * (1 - 0.5 * back) + back * (x.mean(-1, keepdims=True) + 0.006) * np.array([1.0, 0.25, 0.18]) * 0.9
    L = (x * [0.2126, 0.7152, 0.0722]).sum(-1)
    edge = np.clip(L - shade.blur(L, 2.5), 0, None)
    x = x + shade.blur(edge, 0.8)[..., None] * np.array([1.2, 1.0, 0.8]) * 0.9
    out = np.clip(x, 0, 1) ** (1 / 2.2)
    return Image.fromarray((out * 255 + 0.5).astype(np.uint8))


def switch(c, x, y, on, sk):
    c.rect(x, y, 34, 18, fill=sk["accent"] if on else sk["well"], outline=sk["well_edge"], r=9, width=0.8)
    c.circle(x + (25 if on else 9), y + 9, 6.5, fill="#ffffff" if on else sk["track"])


def main():
    work, out = sys.argv[1], sys.argv[2]
    sk = APP
    W, H = 1000, 690
    c = Canvas(W, H, 2, sk["bg"])
    c.rect(0, 0, W, 30, fill=sk["chrome"])
    c.text(14, 20, "Ajustes", size=13, fill=sk["title"], face="sans-b")
    c.text(78, 20, "›  Escenas 3D", size=13, fill=sk["text_dim"], face="sans")
    # the list of settings pages on the left, as the app's
    c.rect(0, 30, 180, H - 30, fill=sk["chrome"])
    for i, s in enumerate(("General", "Audio", "MIDI", "Apariencia", "Escenas 3D", "Atajos", "Proyecto")):
        on = s == "Escenas 3D"
        if on:
            c.rect(8, 44 + i * 30, 164, 24, fill=sk["sel"], r=4)
        c.text(20, 61 + i * 30, s, size=12, fill=sk["sel_text"] if on else sk["text"], face="sans-b" if on else "sans")
    x0 = 196
    kit.section(c, x0, 40, W - x0 - 12, 120, "Luz de escenario", sk)
    c.text(x0 + 16, 80, "Contraluz, color en el telón y un foco sobre el instrumento: la receta del saxofón.",
           size=12, fill=sk["text"], face="sans")
    c.text(x0 + 16, 98, "Las otras escenas conservan la suya mientras no la elija.", size=12,
           fill=sk["text_dim"], face="sans")
    c.text(x0 + 16, 132, "Usarla en", size=12, fill=sk["text"], face="cond-m")
    kit.tabs(c, x0 + 86, 117, 390, 22, ["Sólo Halitus", "Todas las escenas", "A elegir"], 2, sk)
    c.text(x0 + 492, 132, "Por defecto: Sólo Halitus", size=11, fill=sk["text_dim"], face="sans")
    kit.section(c, x0, 170, W - x0 - 12, H - 182, "Por escena", sk)
    rows = (("Halitus", "saxofón", True, "view-alto.png", True),
            ("Chorda", "piano", False, "today-chorda.png", False),
            ("Tympanum", "batería", False, "today-tympanum.png", False),
            ("Arcus", "cuerdas", False, "today-arcus-real.png", False))
    tw, th = 176, 99
    c.text(x0 + 330 + tw / 2, 205, "Hoy", size=11, fill=sk["text_dim"], face="sans", anchor="ms")
    c.text(x0 + 342 + tw * 1.5, 205, "Con la receta", size=11, fill=sk["text_dim"], face="sans", anchor="ms")
    for i, (name, kind, on, pic, own) in enumerate(rows):
        y = 214 + i * (th + 14)
        c.text(x0 + 16, y + 40, name, size=13.5, fill=sk["title"], face="sans-b")
        c.text(x0 + 16, y + 58, kind, size=11.5, fill=sk["text_dim"], face="sans")
        switch(c, x0 + 150, y + 32, on, sk)
        c.text(x0 + 194, y + 46, "la suya" if own else ("con la receta" if on else "la de hoy"),
               size=11.5, fill=sk["text"] if on else sk["text_dim"], face="sans")
        src = os.path.join(work, "renders" if own else "", pic)
        im = Image.open(src).convert("RGB")
        # the same framing for both pictures
        im = im.resize((tw * 2, int(im.height * tw * 2 / im.width)), Image.LANCZOS)
        im = im.crop((0, max(0, (im.height - th * 2) // 2), tw * 2, max(0, (im.height - th * 2) // 2) + th * 2))
        if own:
            c.image(im, x0 + 330, y, tw, th, r=4)
            c.text(x0 + 342 + tw * 1.5, y + th / 2 + 4, "(es la suya)", size=11, fill=sk["text_dim"],
                   face="sans", anchor="ms")
        else:
            c.image(im, x0 + 330, y, tw, th, r=4)
            c.image(recipe(im), x0 + 342 + tw, y, tw, th, r=4)
            if on:
                c.rect(x0 + 340 + tw, y - 2, tw + 4, th + 4, outline=sk["accent"], r=5, width=1.4)
    c.text(x0 + 16, H - 22, "Se guarda en las preferencias, no en el proyecto.  Vistas previas simuladas sobre las capturas de hoy.",
           size=11, fill=sk["text_dim"], face="sans")
    img = c.done()
    img.save(out)
    print(out, img.size)


if __name__ == "__main__":
    main()
