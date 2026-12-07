"""Round 46, `grooves` (ADR 0178): the mock-up of the Grooves browser panel, for the owner's
word before its look is built. Drawn with Pillow at the scale asked (never an enlarged
picture), in Cantus's default dark room (Slate Lapis Calm) and Slate Lapis Paper, in Spanish,
with the app's own fonts; each groove's thumbnail is drawn from the library's real file.

Usage:
    python -I tools/grooves/mock_panel.py <out_dir>

Writes `<out_dir>/panel-125.png` (both themes side by side at 125 %, the panel docked at the
left beside a slice of the arrangement with a groove being dropped on the drum track) and
`<out_dir>/panel-250-night.png` (the Night panel alone, drawn at 250 % to read the details).
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
FONTS = os.path.join(ROOT, "crates", "cantus-ui", "assets", "fonts")
LIB = os.path.join(ROOT, "crates", "cantus-core", "grooves")


def hx(v, a=255):
    return ((v >> 16) & 255, (v >> 8) & 255, v & 255, a)


# The tokens (crates/cantus-ui/src/theme_slate_lapis_calm.rs, theme_slate_lapis.rs, theme_slate.rs).
NIGHT = dict(
    name="Slate Lapis Calm (oscuro, el predeterminado)", ink=hx(0x151B26), well=hx(0x181E29),
    panel=hx(0x1E2736), toolbar=hx(0x2E3847), deck_title=hx(0x323C4C), menu=hx(0x414A5B),
    grid=hx(0x1D2635), grid_strong=hx(0x273141), grid_bar=hx(0x3B4555), row_a=hx(0x161C27),
    row_b=hx(0x16202F), edge=hx(0x78869D), dim=hx(0xBBBFC8), text=hx(0xE3E8ED),
    placeholder=hx(0x97A5BF), accent=hx(0x7EA2F6), accent_ink=hx(0x121723),
    hover=hx(0x596D99), select=hx(0x7EA2F6, 46), lip=hx(0x3D4757), clip=hx(0x5C8FD6),
)
PAPER = dict(
    name="Slate Lapis Paper (claro)", ink=hx(0xFBFCFF), well=hx(0xC8D1EF), panel=hx(0xEDF1FC),
    toolbar=hx(0xDBE2F7), deck_title=hx(0xD5DCF4), menu=hx(0xFBFCFF), grid=hx(0xEFF2FD),
    grid_strong=hx(0xE1E7F9), grid_bar=hx(0xCBD4F0), row_a=hx(0xF8FAFF), row_b=hx(0xF5F7FE),
    edge=hx(0x506FD3), dim=hx(0x36424F), text=hx(0x17202A), placeholder=hx(0x2A48A9),
    accent=hx(0x2443A8), accent_ink=hx(0xFFFFFF), hover=hx(0x90A0D3), select=hx(0x2443A8, 34),
    lip=hx(0xF6F8FE), clip=hx(0x3D6FC4),
)


class Fonts:
    def __init__(self, s):
        f = lambda n, pt: ImageFont.truetype(os.path.join(FONTS, n), max(6, round(pt * s)))
        self.title = f("BarlowSemiCondensed-SemiBold.ttf", 14)
        self.body = f("BarlowSemiCondensed-Regular.ttf", 13)
        self.body_m = f("BarlowSemiCondensed-Medium.ttf", 13)
        self.small = f("BarlowSemiCondensed-Regular.ttf", 11.5)
        self.small_m = f("BarlowSemiCondensed-Medium.ttf", 11.5)
        self.caps = f("BarlowSemiCondensed-SemiBold.ttf", 10.5)
        self.mono = f("IBMPlexMono-Regular.ttf", 10.5)


def read_library(style):
    """The grid rows of a style's file: {groove id: (name, kind, tempo, intensity, bars, length,
    tags, [(role, [(tick, velocity)])])} — a small reader of the format's grid rows."""
    vel = dict(g=30, s=55, m=75, x=95, X=115)
    vel["!"] = 127
    out, cur, tempo = {}, None, ""
    with open(os.path.join(LIB, style + ".groove"), encoding="utf-8") as fh:
        for line in fh:
            line = line.split(" #")[0].strip()
            if not line or line.startswith("#"):
                continue
            w = line.split()
            if w[0] == "tempo" and cur is None:
                tempo = w[1]
            elif w[0] == "groove":
                cur = w[1]
                out[cur] = dict(name=" ".join(w[2:]), kind="", tempo=tempo, intensity=0,
                                length=None, tags=[], rows=[])
            elif cur is None:
                continue
            elif w[0] == "kind":
                out[cur]["kind"] = w[1]
            elif w[0] == "intensity":
                out[cur]["intensity"] = int(w[1])
            elif w[0] == "bars":
                out[cur]["length"] = ("bars", int(w[1]))
            elif w[0] == "length":
                out[cur]["length"] = ("fill", w[1])
            elif w[0] == "tags":
                out[cur]["tags"] = w[1:]
            elif "|" in line:
                role = w[0]
                segs = line[line.index("|"):].strip("|").split("|")
                hits = []
                for b, seg in enumerate(segs):
                    seg = seg.replace(" ", "")
                    for k, c in enumerate(seg):
                        if c in vel or c.isdigit():
                            v = vel.get(c) or round(127 * int(c) / 9)
                            hits.append((b + k / len(seg), v))
                out[cur]["rows"].append((role, len(segs), hits))
    return out


def lane_of(role):
    if role.startswith(("hat", "ride", "crash", "china", "splash", "cowbell", "shaker", "tamb")):
        return 0
    if role.startswith(("snare", "tom", "clap")):
        return 1
    return 2


ES_NAMES = {
    "verse-a": "Corcheas rectas", "verse-b": "Corcheas con notas fantasma",
    "verse-c": "Verso con aro", "chorus-a": "Coro en el ride",
    "chorus-b": "Coro con el charles abierto", "fill-beat-a": "Crescendo en la caja",
    "fill-half-a": "Bajando por los toms", "fill-bar-a": "Vuelta por la batería",
    "fill-2bars-a": "Flams hacia los toms",
}
FILL_LEN = {"beat": "1 tiempo", "half": "½ compás", "bar": "1 compás", "2bars": "2 compases"}
TAG_ES = {"eighths": "corcheas", "ghost-notes": "notas fantasma", "backbeat": "contratiempo"}


class P:
    """Draws in points at a scale, from an origin."""

    def __init__(self, img, s, ox, oy, t, f):
        self.d = ImageDraw.Draw(img, "RGBA")
        self.s, self.ox, self.oy, self.t, self.f = s, ox, oy, t, f

    def xy(self, x, y):
        return (self.ox + x * self.s, self.oy + y * self.s)

    def rect(self, x, y, w, h, fill=None, outline=None, r=0, width=1):
        a, b = self.xy(x, y), self.xy(x + w, y + h)
        self.d.rounded_rectangle([a, b], radius=r * self.s, fill=fill, outline=outline,
                                 width=max(1, round(width * self.s)))

    def line(self, x0, y0, x1, y1, fill, width=1):
        self.d.line([self.xy(x0, y0), self.xy(x1, y1)], fill=fill, width=max(1, round(width * self.s)))

    def text(self, x, y, s, font, fill, anchor="lm"):
        self.d.text(self.xy(x, y), s, font=font, fill=fill, anchor=anchor)

    def width(self, s, font):
        return self.d.textlength(s, font=font) / self.s

    def circle(self, cx, cy, r, fill=None, outline=None, width=1):
        a, b = self.xy(cx - r, cy - r), self.xy(cx + r, cy + r)
        self.d.ellipse([a, b], fill=fill, outline=outline, width=max(1, round(width * self.s)))

    def poly(self, pts, fill):
        self.d.polygon([self.xy(x, y) for x, y in pts], fill=fill)


def chevron(p, x, y, open_, col):
    if open_:
        p.poly([(x - 3.5, y - 2), (x + 3.5, y - 2), (x, y + 2.5)], col)
    else:
        p.poly([(x - 2, y - 3.5), (x - 2, y + 3.5), (x + 2.5, y)], col)


def chip(p, x, y, label, value=None, on=False, h=22):
    t, f = p.t, p.f
    w = p.width(label, f.small) + 16 + (p.width(value, f.small_m) + 14 if value else 0)
    if on:
        p.rect(x, y, w, h, fill=t["accent"], r=h / 2)
        p.text(x + 8, y + h / 2, label, f.small_m, t["accent_ink"])
    else:
        p.rect(x, y, w, h, fill=t["well"], outline=t["lip"], r=h / 2, width=0.75)
        p.text(x + 8, y + h / 2, label, f.small, t["dim"])
        if value:
            vx = x + 8 + p.width(label, f.small) + 5
            p.text(vx, y + h / 2, value, f.small_m, t["text"])
            chevron(p, x + w - 9, y + h / 2, True, t["dim"])
    return w


def thumb(p, x, y, w, h, g, playhead=None, accent=False):
    """A groove's thumbnail: three lanes (cymbals, snare and toms, kick), each stroke a tick
    as tall and strong as it is loud."""
    t = p.t
    p.rect(x, y, w, h, fill=t["ink"], r=3)
    bars = max(r[1] for r in g["rows"])
    for b in range(1, bars):
        p.line(x + w * b / bars, y + 2, x + w * b / bars, y + h - 2, t["grid_bar"], 0.75)
    lh = (h - 6) / 3
    ink = t["accent"] if accent else t["dim"]
    for role, nseg, hits in g["rows"]:
        lane = lane_of(role)
        for pos, v in hits:
            k = v / 127
            cx = x + 3 + (w - 6) * pos / nseg
            top = y + 3 + lane * lh + lh * (1 - k) * 0.7
            col = (ink[0], ink[1], ink[2], round(90 + 165 * k))
            p.line(cx, top, cx, y + 3 + (lane + 1) * lh - 1, col, 1.4)
    if playhead is not None:
        px = x + 3 + (w - 6) * playhead
        p.line(px, y + 1, px, y + h - 1, t["text"], 1)


def pips(p, x, y, n, col, dim):
    for i in range(5):
        hh = 3 + i * 1.6
        p.rect(x + i * 4.5, y + 5 - hh, 3, hh, fill=col if i < n else dim, r=0.6)


PW, PH = 340, 900


def panel(p, lib):
    t, f = p.t, p.f
    p.rect(0, 0, PW, PH, fill=t["panel"])
    # The header: the pane's glyph and name; Mine; import a .mid.
    p.rect(0, 0, PW, 34, fill=t["toolbar"])
    for i in range(3):
        for j in range(3):
            p.rect(11 + i * 4.5, 11 + j * 4.5, 3, 3, fill=t["accent"] if (i + j) % 2 == 0 else t["dim"], r=0.5)
    p.text(32, 17, "Grooves", f.title, t["text"])
    cx = PW - 40 - p.width("Mis grooves", f.small) - 16
    chip(p, cx, 6, "Mis grooves")
    p.rect(PW - 32, 6, 24, 22, fill=t["well"], outline=t["lip"], r=4, width=0.75)
    p.line(PW - 20, 11, PW - 20, 20, t["dim"], 1.4)
    p.poly([(PW - 24, 17), (PW - 16, 17), (PW - 20, 22)], t["dim"])
    p.line(PW - 26, 24, PW - 14, 24, t["dim"], 1.2)
    # Search.
    p.rect(8, 42, PW - 16, 26, fill=t["well"], outline=t["lip"], r=5, width=0.75)
    p.circle(21, 54, 4.2, outline=t["placeholder"], width=1.3)
    p.line(24, 57.5, 27.5, 61, t["placeholder"], 1.3)
    p.text(34, 55, "Buscar estilo, etiqueta o nombre", f.body, t["placeholder"])
    # Filters.
    x = 8
    for lab, val in (("Compás", "4/4"), ("Sensación", "todas"), ("Tempo", "≈ 120")):
        x += chip(p, x, 76, lab, val) + 6
    x, y = 8, 106
    for lab, on in (("Todo", False), ("Intro", False), ("Verso", True), ("Pre-coro", False),
                    ("Coro", False), ("Puente", False), ("Relleno", False), ("Final", False)):
        w = p.width(lab, f.small) + 16
        if x + w > PW - 8:
            x, y = 8, y + 26
        chip(p, x, y, lab, on=on)
        x += w + 5
    y += 34
    p.text(10, y, "Intensidad", f.small, t["dim"])
    bx = 70
    for i in range(5):
        hh = 5 + i * 2.6
        on = 1 <= i <= 3
        p.rect(bx + i * 12, y + 7 - hh, 8, hh, fill=t["accent"] if on else t["grid_bar"], r=1)
    p.text(bx + 66, y, "2 – 4", f.small_m, t["text"])
    y += 18
    p.line(0, y, PW, y, t["lip"], 1)
    y += 6
    # The list: shelves, styles, grooves.
    def family(y, name):
        p.text(10, y + 11, name, f.caps, t["dim"])
        return y + 22

    def style(y, name, meta, open_=False):
        if open_:
            p.rect(4, y, PW - 8, 24, fill=t["deck_title"], r=3)
        chevron(p, 14, y + 12, open_, t["text"] if open_ else t["dim"])
        p.text(24, y + 12, name, f.body_m if open_ else f.body, t["text"])
        p.text(PW - 12, y + 12, meta, f.small, t["dim"], anchor="rm")
        return y + 25

    def kind(y, name):
        p.text(26, y + 9, name, f.small_m, t["dim"])
        p.line(26 + p.width(name, f.small_m) + 6, y + 9, PW - 12, y + 9, t["grid_strong"], 0.75)
        return y + 18

    def groove(y, gid, playing=False, selected=False):
        g = lib[gid]
        h = 62 if selected else 42
        if selected:
            p.rect(4, y, PW - 8, h - 2, fill=t["select"], outline=t["accent"], r=4, width=0.75)
        name = ES_NAMES.get(gid, g["name"])
        if playing:
            p.circle(24, y + 15, 9, fill=t["accent"])
            p.rect(20.5, y + 11.5, 7, 7, fill=t["accent_ink"], r=1)
        else:
            p.circle(24, y + 15, 9, outline=t["edge"], width=1)
            p.poly([(21.5, y + 10.5), (21.5, y + 19.5), (29, y + 15)], t["dim"])
        p.text(40, y + 12, name, f.body_m, t["text"])
        kind_, n = g["length"]
        meta = FILL_LEN[n] if kind_ == "fill" else f"{n} compases"
        meta += f" · {g['tempo'].replace('-', '–')} BPM"
        p.text(40, y + 29, meta, f.small, t["dim"])
        pips(p, 40 + p.width(meta, f.small) + 8, y + 26, g["intensity"], t["accent"], t["grid_bar"])
        thumb(p, PW - 112, y + 6, 100, 28, g, playhead=0.62 if playing else None, accent=selected)
        if selected:
            cx = 40
            for tag in g["tags"]:
                tg = TAG_ES.get(tag, tag)
                w = p.width(tg, f.small) + 12
                p.rect(cx, y + 41, w, 16, fill=t["well"], r=8)
                p.text(cx + 6, y + 49, tg, f.small, t["dim"])
                cx += w + 4
        return y + h

    y = family(y, "IGLESIA")
    y = style(y, "Alabanza", "4/4 · 18")
    y = style(y, "Alabanza en 6/8", "6/8 · 18")
    y = style(y, "Góspel", "4/4 · 18")
    y = family(y + 2, "POP Y ROCK")
    y = style(y, "Pop", "4/4 · 18")
    y = style(y, "Rock", "4/4 · 18", open_=True)
    y = kind(y, "Verso · 3")
    y = groove(y, "verse-a")
    y = groove(y, "verse-b", playing=True, selected=True)
    y = groove(y, "verse-c")
    y = kind(y, "Relleno · 5")
    for gid in ("fill-beat-a", "fill-half-a", "fill-bar-a", "fill-2bars-a"):
        y = groove(y, gid)
    y = style(y, "Hard rock y metal", "4/4 · 18")
    y = style(y, "Punk", "4/4 · 18")
    y = family(y + 2, "SOUL Y URBANO")
    y = style(y, "Funk", "4/4 · 18")
    # The footer: where the preview plays, and how.
    fy = PH - 82
    p.rect(0, fy, PW, 82, fill=t["toolbar"])
    p.line(0, fy, PW, fy, t["lip"], 1)
    p.text(10, fy + 16, "Escuchar en", f.small, t["dim"])
    chip(p, 74, fy + 5, "Batería", "Tympanum · Studio")
    p.circle(22, fy + 44, 11, fill=t["accent"])
    p.rect(17.5, fy + 39.5, 9, 9, fill=t["accent_ink"], r=1.2)
    p.rect(40, fy + 33, 26, 22, fill=t["accent"], r=4)
    # The loop: two arrows round a rounded rectangle.
    p.rect(46, fy + 39, 14, 10, outline=t["accent_ink"], r=3, width=1.3)
    p.rect(51, fy + 37, 5, 4, fill=t["accent"])
    p.poly([(52, fy + 36.5), (55.5, fy + 39), (52, fy + 41.5)], t["accent_ink"])
    p.text(76, fy + 44, "120 BPM", f.body_m, t["text"])
    p.text(76 + p.width("120 BPM ", f.body_m), fy + 44, "· el del proyecto", f.small, t["dim"])
    p.text(10, fy + 70, "Arrastra al arreglo o al piano roll · doble clic: en el cursor", f.small, t["dim"])


AW = 400


def arrangement(p, lib):
    """A slice of the arrangement beside the panel: the drum track, a groove dragged over it."""
    t, f = p.t, p.f
    x0 = PW
    p.rect(x0, 0, AW, PH, fill=t["row_a"])
    p.line(x0, 0, x0, PH, t["grid_bar"], 1)
    p.rect(x0, 0, AW, 34, fill=t["toolbar"])
    hw, bw = 118, (AW - 118) / 4
    for b in range(5):
        bx = x0 + hw + b * bw
        p.line(bx, 34, bx, PH, t["grid_bar"], 0.75)
        if b < 4:
            p.text(bx + 4, 17, str(9 + b), f.small_m, t["dim"])
            for q in range(1, 4):
                p.line(bx + q * bw / 4, 34, bx + q * bw / 4, PH, t["grid"], 0.5)
    tracks = (("Batería", "Tympanum · Studio"), ("Bajo", "Firmus"), ("Guitarra", "Audio"))
    for i, (name, sub) in enumerate(tracks):
        ty = 34 + i * 64
        p.rect(x0, ty, hw, 64, fill=t["panel"])
        p.line(x0, ty + 64, x0 + AW, ty + 64, t["grid_strong"], 0.75)
        p.rect(x0 + 6, ty + 8, 4, 48, fill=t["accent"] if i == 0 else t["edge"], r=1)
        p.text(x0 + 16, ty + 22, name, f.body_m, t["text"])
        p.text(x0 + 16, ty + 40, sub, f.small, t["dim"])
    # The bass clip, under it.
    cx = x0 + hw
    p.rect(cx + 1, 34 + 64 + 6, bw * 4 - 2, 52, fill=t["clip"], r=3)
    p.text(cx + 6, 34 + 64 + 16, "Bajo", f.small_m, t["accent_ink"] if t is NIGHT else hx(0xFFFFFF))
    # The groove being dropped on the drum track: two bars at bar 9.
    g = lib["verse-b"]
    gx, gy, gw = cx + 1, 34 + 4, bw * 2 - 2
    acc = t["accent"]
    p.rect(gx, gy, gw, 56, fill=(acc[0], acc[1], acc[2], 70), outline=acc, r=3, width=1.2)
    p.text(gx + 6, gy + 10, "Rock · Corcheas con…", f.small_m, t["text"])
    thumb(p, gx + 4, gy + 20, gw - 8, 32, g, accent=True)
    # The pointer, and what dropping does.
    px, py = gx + 60, gy + 40
    p.poly([(px, py), (px, py + 16), (px + 4.5, py + 12), (px + 8, py + 19), (px + 10.5, py + 18),
            (px + 7, py + 11), (px + 12, py + 11)], t["text"])
    tx, ty = gx + 20, 34 + 128 + 14
    tip = "Soltar: clip de 2 compases en Batería"
    tip2 = "Un paso para deshacer · teclas del kit Studio"
    w = max(p.width(tip, f.small_m), p.width(tip2, f.small)) + 16
    p.rect(tx, ty, w, 40, fill=t["menu"], outline=t["grid_bar"], r=4, width=0.75)
    p.text(tx + 8, ty + 13, tip, f.small_m, t["text"])
    p.text(tx + 8, ty + 29, tip2, f.small, t["dim"])


def sheet(s, themes, with_arrangement):
    lib = read_library("rock")
    margin, cap = 24, 30
    each = PW + (AW if with_arrangement else 0)
    W = round((margin + len(themes) * (each + margin)) * s)
    H = round((margin + cap + PH + margin) * s)
    img = Image.new("RGB", (W, H), (24, 27, 32))
    for i, t in enumerate(themes):
        ox = (margin + i * (each + margin)) * s
        oy = (margin + cap) * s
        p = P(img, s, ox, oy, t, Fonts(s))
        cap_p = P(img, s, ox, margin * s, t, p.f)
        cap_p.text(0, 12, f"{t['name']} · español · {round(s * 100)} %", p.f.title, (225, 230, 236, 255))
        panel(p, lib)
        if with_arrangement:
            arrangement(p, lib)
    return img


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(2)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    sheet(1.25, [NIGHT, PAPER], True).save(os.path.join(out, "panel-125.png"))
    sheet(2.5, [NIGHT], False).save(os.path.join(out, "panel-250-night.png"))
    print("written", out)


if __name__ == "__main__":
    main()
