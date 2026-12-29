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

    def leaf(a, y, ang, L, fat=.34, w=.048):
        t = np.linspace(0, 1, 26)
        c, s = np.cos(ang), np.sin(ang)
        for sg in (1, -1):
            v = sg * fat * L * np.sin(np.pi * t ** .8)
            u = t * L
            stroke(np.stack([a + c * u - s * v, y + s * u + c * v], 1), w)
        stroke([(a, y), (a + c * L * .82, y + s * L * .82)], w * .6)
        for q in np.linspace(.2, .75, 6):
            for sg in (1, -1):
                v = sg * fat * L * np.sin(np.pi * q ** .8) * .72
                u = q * L
                stroke([(a + c * u, y + s * u), (a + c * (u + .16 * L) - s * v, y + s * (u + .16 * L) + c * v)], w * .42)

    # the stem: an S up the bell's outer side, leaves on alternate sides, tendrils that curl
    t = np.linspace(0, 1, 240)
    sa = 1.35 + .75 * np.sin(2 * np.pi * (t * 1.35 + .10))
    sy = .6 + 13.2 * t
    stroke(np.stack([sa, sy], 1), .075)
    for i, q in enumerate(np.linspace(.04, .96, 13)):
        k = int(q * 239)
        tang = np.arctan2(sy[min(k + 2, 239)] - sy[max(k - 2, 0)], sa[min(k + 2, 239)] - sa[max(k - 2, 0)])
        sg = 1 if i % 2 else -1
        leaf(sa[k], sy[k], tang - sg * .95, 1.35 - .35 * q)
        r = np.linspace(.62, .05, 60)
        th = np.linspace(0, 4.6, 60)
        a0 = tang + sg * .8
        cx, cy = sa[k] + np.cos(a0) * .75, sy[k] + np.sin(a0) * .75
        stroke(np.stack([cx + r * np.cos(a0 + np.pi + sg * th), cy + r * np.sin(a0 + np.pi + sg * th)], 1), .05)
    # an open flower on the stem, and a spray under the name
    for fa, fy, R in ((1.35, 5.1, .92),):
        for i in range(7):
            leaf(fa, fy, i * 2 * np.pi / 7 + .3, R, .28, .042)
        for q in (.10, .20):
            u = np.linspace(0, 2 * np.pi, 40)
            stroke(np.stack([fa + q * np.cos(u), fy + q * np.sin(u)], 1), .05)
    for sg in (1, -1):
        u = np.linspace(0, 1, 60)
        stroke(np.stack([-.45 + sg * (.2 + 1.9 * u), 14.2 + .55 * np.sin(np.pi * u) - .3 * u], 1), .05)
        for q in (.2, .45, .7, .95):
            leaf(-.45 + sg * (.2 + 1.9 * q), 14.2 + .55 * np.sin(np.pi * q) - .3 * q, np.pi / 2 - sg * (.7 + .5 * q), .62, .30, .045)
    # the maker's name
    f = ImageFont.truetype(os.path.join(FONTS, "IBMPlexSans-SemiBold.ttf"), int(1.05 * CY))
    x, y = P(-.45, 16.5)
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
