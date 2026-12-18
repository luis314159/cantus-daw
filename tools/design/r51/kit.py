"""Round 51 design: the kit's controls drawn in Pillow for the mock-ups (ADR 0024's look:
the knob with its ridged cap, its track and its value's arc; the section's header with its
accent tick; segmented tabs; label over the knob, value under it with the unit in the
accent). Shapes are drawn at 4x and reduced (antialiased); text is set at the final scale.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.abspath(os.path.join(HERE, "..", "..", "..", "crates", "cantus-ui", "assets", "fonts"))
SS = 4


def font(name, size):
    files = {"sans": "IBMPlexSans-Regular.ttf", "sans-b": "IBMPlexSans-SemiBold.ttf",
             "mono": "IBMPlexMono-Regular.ttf", "cond": "BarlowSemiCondensed-Regular.ttf",
             "cond-m": "BarlowSemiCondensed-Medium.ttf", "cond-sb": "BarlowSemiCondensed-SemiBold.ttf"}
    return ImageFont.truetype(os.path.join(FONTS, files[name]), int(round(size)))


SYMBOL = "C:/Windows/Fonts/seguisym.ttf"
_cover = {}


def has_glyph(face, ch):
    key = (face, ch)
    if key not in _cover:
        f = font(face, 20)
        try:
            _cover[key] = f.getmask(ch).getbbox() is not None and f.getbbox(ch) != f.getbbox("\uffff")
        except Exception:
            _cover[key] = False
    return _cover[key]


def runs(s, face):
    """Split a string into runs set in the face, or in the symbol font where the face has no glyph."""
    out = []
    plex_ok = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789áéíóúñÁÉÍÓÚÑü¿¡ .,:;·%+-–—()/|¢'\"…·")
    for ch in s:
        sym = ch not in plex_ok and not ch.isalnum()
        if out and out[-1][1] == sym:
            out[-1][0] += ch
        else:
            out.append([ch, sym])
    return out


def draw_text(d, xy, s, f, fsym, fill, anchor):
    """Set a string with symbol fallback; the anchor applies to the whole line."""
    rr = runs(s, None)
    widths = [(fsym if sym else f).getlength(t) for t, sym in rr]
    total = sum(widths)
    x, y = xy
    h = anchor[0] if anchor else "l"
    v = anchor[1] if anchor else "s"
    if h == "m":
        x -= total / 2
    elif h == "r":
        x -= total
    for (t, sym), w in zip(rr, widths):
        d.text((x, y), t, font=fsym if sym else f, fill=fill, anchor="l" + v)
        x += w


def hexc(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def mix(a, b, t):
    a, b = hexc(a) if isinstance(a, str) else a, hexc(b) if isinstance(b, str) else b
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(4))


class Canvas:
    """Coordinates in points; `scale` pixels a point in the result."""

    def __init__(self, w, h, scale=2, bg="#000000"):
        self.w, self.h, self.scale = w, h, scale
        self.k = scale * SS
        self.img = Image.new("RGBA", (int(w * self.k), int(h * self.k)), hexc(bg))
        self.d = ImageDraw.Draw(self.img)
        self.texts = []
        self.pastes = []

    def P(self, x, y):
        return (x * self.k, y * self.k)

    def rect(self, x, y, w, h, fill=None, outline=None, r=0, width=1.0):
        box = [x * self.k, y * self.k, (x + w) * self.k - 1, (y + h) * self.k - 1]
        self.d.rounded_rectangle(box, radius=r * self.k, fill=hexc(fill) if isinstance(fill, str) else fill,
                                 outline=hexc(outline) if isinstance(outline, str) else outline,
                                 width=max(1, int(width * self.k)))

    def grad(self, x, y, w, h, top, bottom, r=0):
        g = Image.new("RGBA", (1, 256))
        for i in range(256):
            g.putpixel((0, i), mix(top, bottom, i / 255))
        g = g.resize((max(1, int(w * self.k)), max(1, int(h * self.k))))
        mask = Image.new("L", g.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, g.size[0] - 1, g.size[1] - 1], radius=r * self.k, fill=255)
        self.img.paste(g, (int(x * self.k), int(y * self.k)), mask)

    def line(self, pts, fill, width=1.0):
        self.d.line([self.P(*p) for p in pts], fill=hexc(fill) if isinstance(fill, str) else fill,
                    width=max(1, int(width * self.k)))

    def circle(self, cx, cy, r, fill=None, outline=None, width=1.0):
        self.d.ellipse([(cx - r) * self.k, (cy - r) * self.k, (cx + r) * self.k, (cy + r) * self.k],
                       fill=hexc(fill) if isinstance(fill, str) else fill,
                       outline=hexc(outline) if isinstance(outline, str) else outline,
                       width=max(1, int(width * self.k)))

    def arc(self, cx, cy, r, a0, a1, fill, width):
        self.d.arc([(cx - r) * self.k, (cy - r) * self.k, (cx + r) * self.k, (cy + r) * self.k],
                   a0, a1, fill=hexc(fill) if isinstance(fill, str) else fill, width=max(1, int(width * self.k)))

    def text(self, x, y, s, size=11, fill="#ffffff", face="sans", anchor="ls"):
        self.texts.append((x, y, s, size, fill, face, anchor))

    def image(self, im, x, y, w, h, r=0):
        """Pasted at once (what is drawn after it lies over it)."""
        im2 = im.convert("RGBA").resize((int(w * self.k), int(h * self.k)), Image.BICUBIC)
        mask = Image.new("L", im2.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, im2.size[0] - 1, im2.size[1] - 1],
                                               radius=int(r * self.k), fill=255)
        self.img.paste(im2, (int(x * self.k), int(y * self.k)), mask)
        self.d = ImageDraw.Draw(self.img)

    def done(self):
        out = self.img.resize((int(self.w * self.scale), int(self.h * self.scale)), Image.LANCZOS)
        for im, x, y, w, h, r in self.pastes:
            im2 = im.convert("RGBA").resize((int(w * self.scale), int(h * self.scale)), Image.LANCZOS)
            mask = Image.new("L", im2.size, 0)
            ImageDraw.Draw(mask).rounded_rectangle([0, 0, im2.size[0] - 1, im2.size[1] - 1],
                                                   radius=int(r * self.scale), fill=255)
            out.paste(im2, (int(x * self.scale), int(y * self.scale)), mask)
        d = ImageDraw.Draw(out)
        for x, y, s, size, fill, face, anchor in self.texts:
            draw_text(d, (x * self.scale, y * self.scale), s, font(face, size * self.scale),
                      ImageFont.truetype(SYMBOL, int(round(size * self.scale * 0.95))),
                      hexc(fill) if isinstance(fill, str) else fill, anchor)
        return out.convert("RGB")


def knob(c, cx, cy, r, value, label, readout, unit, skin, bipolar=False, dim=False):
    """A kit knob: label over it, the value under it (the unit in the accent)."""
    a0, a1 = 135, 405
    track = skin["track"]
    acc = skin["accent"] if not dim else skin["dim"]
    c.arc(cx, cy, r, a0, a1, track, r * 0.14)
    if bipolar:
        mid = (a0 + a1) / 2
        v = a0 + (a1 - a0) * value
        if abs(v - mid) > 0.5:
            c.arc(cx, cy, r, min(mid, v), max(mid, v), acc, r * 0.14)
    elif value > 0.003:
        c.arc(cx, cy, r, a0, a0 + (a1 - a0) * value, acc, r * 0.14)
    # the ridged cap
    c.circle(cx, cy, r * 0.8, fill=skin["cap_edge"])
    for i in range(36):
        a = math.radians(i * 10)
        c.line([(cx + math.cos(a) * r * 0.66, cy + math.sin(a) * r * 0.66),
                (cx + math.cos(a) * r * 0.79, cy + math.sin(a) * r * 0.79)], skin["ridge"], r * 0.05)
    c.circle(cx, cy, r * 0.6, fill=skin["cap"])
    c.circle(cx - r * 0.12, cy - r * 0.14, r * 0.32, fill=skin["cap_hi"])
    c.circle(cx, cy, r * 0.5, fill=None, outline=skin["cap_edge"], width=r * 0.04)
    ang = math.radians(a0 + (a1 - a0) * value)
    c.line([(cx + math.cos(ang) * r * 0.22, cy + math.sin(ang) * r * 0.22),
            (cx + math.cos(ang) * r * 0.62, cy + math.sin(ang) * r * 0.62)], skin["pointer"], r * 0.1)
    c.circle(cx, cy - r * 1.17, r * 0.05, fill=skin["text_dim"])
    tcol = skin["text"] if not dim else skin["text_dim"]
    c.text(cx, cy - r - 9, label, size=11.5, fill=tcol, face="cond-m", anchor="ms")
    if unit:
        w = font("sans", 11).getlength(readout + " ") / 2 + font("sans", 11).getlength(unit) / 2
        wr, wu = font("sans", 11).getlength(readout), font("sans", 11).getlength(unit)
        left = cx - (wr + 3 + wu) / 2
        c.text(left, cy + r + 15, readout, size=11, fill=tcol, face="sans")
        c.text(left + wr + 3, cy + r + 15, unit, size=11, fill=skin["unit"], face="sans")
        del w
    else:
        c.text(cx, cy + r + 15, readout, size=11, fill=tcol, face="sans", anchor="ms")


def section(c, x, y, w, h, title, skin, r=5):
    c.grad(x, y, w, h, skin["panel_top"], skin["panel"], r=r)
    c.rect(x, y, w, h, outline=skin["panel_edge"], r=r, width=0.6)
    c.rect(x + 9, y + 9, 2.5, 11, fill=skin["tick"], r=1)
    c.text(x + 17, y + 19, title, size=12.5, fill=skin["title"], face="sans-b", anchor="ls")
    tw = font("sans-b", 12.5).getlength(title)
    c.line([(x + 24 + tw, y + 15), (x + w - 10, y + 15)], skin["rule"], 0.7)


def tabs(c, x, y, w, h, items, on, skin, dim_from=None):
    c.rect(x, y, w, h, fill=skin["well"], outline=skin["well_edge"], r=4, width=0.8)
    n = len(items)
    cw = w / n
    for i, s in enumerate(items):
        if i == on:
            c.grad(x + i * cw + 2, y + 2, cw - 4, h - 4, skin["sel_top"], skin["sel"], r=3)
        elif i > 0 and i - 1 != on:
            c.line([(x + i * cw, y + 6), (x + i * cw, y + h - 6)], skin["rule"], 0.7)
        dim = dim_from is not None and i >= dim_from
        col = skin["sel_text"] if i == on else (skin["text_dim"] if dim else skin["tab_text"])
        c.text(x + i * cw + cw / 2, y + h / 2 + 4.3, s, size=12, fill=col, face="sans-b" if i == on else "sans", anchor="ms")


def chip(c, x, y, s, skin, on=False, w=None, h=20):
    f = font("sans", 11)
    w = w or f.getlength(s) + 18
    c.rect(x, y, w, h, fill=skin["sel"] if on else skin["well"], outline=skin["well_edge"], r=4, width=0.8)
    c.text(x + w / 2, y + h / 2 + 4, s, size=11, fill=skin["sel_text"] if on else skin["tab_text"], face="sans", anchor="ms")
    return w


def soften(im, radius):
    return im.filter(ImageFilter.GaussianBlur(radius))
