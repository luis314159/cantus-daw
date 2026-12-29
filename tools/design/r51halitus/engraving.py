"""Round 51, Halitus: the engraving on the bell, as a mask (1 = cut). x is the angle round the
bell (the audience at the middle), y from the band at the foot (0) to the rim (1)."""
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.abspath(os.path.join(HERE, "..", "..", "..", "crates", "cantus-ui", "assets", "fonts"))
W, H = 6144, 3072
# one cm on the bell: round it 2 pi 3.2 = 20 cm over W; along it about 24 cm over H
CX, CY = W / 20.5, H / 23.0


def draw():
    im = Image.new("L", (W, H), 0)
    d = ImageDraw.Draw(im)

    def P(a, y):                     # cm right of the middle, cm up from the foot
        return (W / 2 + a * CX, H - y * CY)

    def stroke(pts, w):
        d.line([P(*p) for p in pts], fill=255, width=max(1, int(w * CX)), joint="curve")

    def leaf(a, y, ang, L, fat=.34):
        t = np.linspace(0, 1, 26)
        c, s = np.cos(ang), np.sin(ang)
        for sg in (1, -1):
            v = sg * fat * L * np.sin(np.pi * t ** .8)
            u = t * L
            stroke(np.stack([a + c * u - s * v, y + s * u + c * v], 1), .035)
        stroke([(a, y), (a + c * L * .82, y + s * L * .82)], .022)
        for q in np.linspace(.2, .75, 6):
            for sg in (1, -1):
                v = sg * fat * L * np.sin(np.pi * q ** .8) * .72
                u = q * L
                stroke([(a + c * u, y + s * u), (a + c * (u + .16 * L) - s * v, y + s * (u + .16 * L) + c * v)], .014)

    # the stem: an S up the bell's outer side, leaves on alternate sides, tendrils that curl
    t = np.linspace(0, 1, 240)
    sa = 1.35 + .75 * np.sin(2 * np.pi * (t * 1.35 + .10))
    sy = 1.4 + 13.6 * t
    stroke(np.stack([sa, sy], 1), .045)
    for i, q in enumerate(np.linspace(.04, .96, 13)):
        k = int(q * 239)
        tang = np.arctan2(sy[min(k + 2, 239)] - sy[max(k - 2, 0)], sa[min(k + 2, 239)] - sa[max(k - 2, 0)])
        sg = 1 if i % 2 else -1
        leaf(sa[k], sy[k], tang - sg * .95, 1.35 - .35 * q)
        r = np.linspace(.62, .05, 60)
        th = np.linspace(0, 4.6, 60)
        a0 = tang + sg * .8
        cx, cy = sa[k] + np.cos(a0) * .75, sy[k] + np.sin(a0) * .75
        stroke(np.stack([cx + r * np.cos(a0 + np.pi + sg * th), cy + r * np.sin(a0 + np.pi + sg * th)], 1), .028)
    # the maker's name
    f = ImageFont.truetype(os.path.join(FONTS, "IBMPlexSans-SemiBold.ttf"), int(1.05 * CY))
    x, y = P(-.55, 18.3)
    ext = f.getlength("CANTUS")
    tile = Image.new("L", (int(ext * 1.3), int(1.5 * CY)), 0)
    dd = ImageDraw.Draw(tile)
    xx = 0
    for ch in "CANTUS":
        dd.text((xx, 0), ch, font=f, fill=255)
        xx += f.getlength(ch) + .10 * CY
    tile = tile.resize((int(tile.width * CX / CY * .72), int(tile.height * .72)), Image.LANCZOS)
    im.paste(tile, (int(x - xx * CX / CY * .72 / 2), int(y)), tile)
    return np.asarray(im.filter(ImageFilter.GaussianBlur(1.0)), np.float32) / 255
