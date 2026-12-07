"""Round 46, `clip-make`: drawing primitives for the *Make...* panel's mock-up, in the look of
Cantus's hand-drawn kit (ADR 0024) — the default theme's two lights, Slate Lapis Calm (Night)
and Slate Lapis Paper, their colours copied from `theme_slate_lapis*.rs`.

Not run on its own: `mock_make_panel.py` imports it. Everything is drawn at `SS` times the
target scale and reduced once (supersampled), so lines and letters are sharp at 125 %.
"""
import os

from PIL import ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "assets", "fonts")
SS = 2  # supersampling

NIGHT = dict(
    dark=True,
    room=(0x15, 0x1B, 0x26), panel=(0x1E, 0x27, 0x36), raised=(0x2E, 0x38, 0x47),
    title=(0x32, 0x3C, 0x4C), band=(0x18, 0x1E, 0x29), well=(0x18, 0x1E, 0x29),
    display=(0x13, 0x19, 0x24), grid=(0x1D, 0x26, 0x35), grid_strong=(0x27, 0x31, 0x41),
    grid_bar=(0x3B, 0x45, 0x55), edge=(0x78, 0x86, 0x9D), lip=(0x3D, 0x47, 0x57),
    cell_on=(0x41, 0x4A, 0x5B), text=(0xE9, 0xEC, 0xF1), dim=(0xBB, 0xBF, 0xC8),
    faint=(0x97, 0xA5, 0xBF), accent=(0x7E, 0xA2, 0xF6), accent_hi=(0xA5, 0xBE, 0xF9),
    on_accent=(0x12, 0x17, 0x23), gold=(0xE2, 0xB8, 0x5A), shadow=(0, 0, 0, 120),
    knob_track=(0x7A, 0x85, 0x91), knob_rim=(0x7C, 0x87, 0x93),
    cap_hi=(0x9C, 0xA7, 0xB3), cap_lo=(0x4A, 0x53, 0x5E),
    wave=(0xD9, 0x8E, 0x5B), wave_body=(0x5E, 0x3E, 0x2E), section=(0x4F, 0xB0, 0x8F),
    hatch=(0x5A, 0x64, 0x76),
)

PAPER = dict(
    dark=False,
    room=(0xED, 0xF1, 0xFC), panel=(0xED, 0xF1, 0xFC), raised=(0xDB, 0xE2, 0xF7),
    title=(0xD5, 0xDC, 0xF4), band=(0xC8, 0xD1, 0xEF), well=(0xFB, 0xFC, 0xFF),
    display=(0xFB, 0xFC, 0xFF), grid=(0xEF, 0xF2, 0xFD), grid_strong=(0xE1, 0xE7, 0xF9),
    grid_bar=(0xCB, 0xD4, 0xF0), edge=(0x50, 0x6F, 0xD3), lip=(0xF6, 0xF8, 0xFE),
    cell_on=(0xFB, 0xFC, 0xFF), text=(0x14, 0x1A, 0x24), dim=(0x36, 0x42, 0x4F),
    faint=(0x2A, 0x48, 0xA9), accent=(0x24, 0x43, 0xA8), accent_hi=(0x47, 0x61, 0xB6),
    on_accent=(0xFF, 0xFF, 0xFF), gold=(0x9A, 0x6E, 0x1C), shadow=(40, 50, 90, 70),
    knob_track=(0x9A, 0xA6, 0xC4), knob_rim=(0x6A, 0x76, 0x90),
    cap_hi=(0xF4, 0xF6, 0xFB), cap_lo=(0xB9, 0xC1, 0xD3),
    wave=(0xB4, 0x5F, 0x22), wave_body=(0xF1, 0xD9, 0xC6), section=(0x1E, 0x7D, 0x5C),
    hatch=(0xA9, 0xB4, 0xD6),
)

_fonts = {}


def font(size_px, weight="Regular", family="BarlowSemiCondensed"):
    key = (round(size_px), weight, family)
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(os.path.join(FONTS, f"{family}-{weight}.ttf"), key[0])
    return _fonts[key]


class Pen:
    """Draws in points: `k` pixels per point (scale x supersampling)."""

    def __init__(self, img, k, th):
        self.img = img
        self.d = ImageDraw.Draw(img, "RGBA")
        self.k = k
        self.th = th

    def p(self, *v):
        return [round(x * self.k) for x in v]

    def rect(self, x0, y0, x1, y1, fill=None, outline=None, width=1.0, r=2.0):
        self.d.rounded_rectangle(self.p(x0, y0, x1, y1), radius=round(r * self.k),
                                 fill=fill, outline=outline,
                                 width=max(1, round(width * self.k)) if outline else 0)

    def line(self, pts, fill, width=1.0):
        flat = []
        for x, y in pts:
            flat += self.p(x, y)
        self.d.line(flat, fill=fill, width=max(1, round(width * self.k)), joint="curve")

    def circle(self, cx, cy, r, fill=None, outline=None, width=1.0):
        self.d.ellipse(self.p(cx - r, cy - r, cx + r, cy + r), fill=fill, outline=outline,
                       width=max(1, round(width * self.k)) if outline else 0)

    def arc(self, cx, cy, r, a0, a1, fill, width):
        self.d.arc(self.p(cx - r, cy - r, cx + r, cy + r), a0, a1, fill=fill,
                   width=max(1, round(width * self.k)))

    def text(self, x, y, s, size=13, weight="Regular", fill=None, anchor="la",
             family="BarlowSemiCondensed"):
        f = font(size * self.k, weight, family)
        self.d.text(self.p(x, y), s, font=f, fill=fill or self.th["text"], anchor=anchor)

    def width_of(self, s, size=13, weight="Regular"):
        f = font(size * self.k, weight)
        return f.getlength(s) / self.k

    # --- kit pieces ------------------------------------------------------------------

    def band(self, x0, y0, x1, label):
        """A section's title band: caps on the band's colour, as the dialogs draw it."""
        th = self.th
        self.rect(x0, y0, x1, y0 + 22, fill=th["band"], r=1.5)
        self.rect(x0, y0 + 5, x0 + 3, y0 + 17, fill=th["accent"], r=1)
        self.text(x0 + 10, y0 + 11, label, 11.5, "SemiBold", th["dim"], anchor="lm")

    def segmented(self, x0, y0, x1, labels, on, h=26, size=12.5):
        th = self.th
        self.rect(x0, y0, x1, y0 + h, fill=th["well"], outline=th["lip"], width=1, r=3)
        n = len(labels)
        w = (x1 - x0) / n
        for i, s in enumerate(labels):
            a = x0 + i * w
            if i == on:
                self.rect(a + 2, y0 + 2, a + w - 2, y0 + h - 2, fill=th["cell_on"],
                          outline=th["accent"], width=1, r=2.5)
            elif i > 0 and i - 1 != on:
                self.line([(a, y0 + 7), (a, y0 + h - 7)], th["grid_bar"], 1)
            self.text(a + w / 2, y0 + h / 2, s, size, "SemiBold" if i == on else "Medium",
                      th["text"] if i == on else th["dim"], anchor="mm")

    def dropdown(self, x0, y0, x1, label, h=26):
        th = self.th
        self.rect(x0, y0, x1, y0 + h, fill=th["well"], outline=th["lip"], width=1, r=3)
        self.text(x0 + 9, y0 + h / 2, label, 12.5, "Medium", th["text"], anchor="lm")
        cx, cy = x1 - 12, y0 + h / 2
        self.line([(cx - 4, cy - 2), (cx, cy + 2), (cx + 4, cy - 2)], th["dim"], 1.4)

    def button(self, x0, y0, x1, label, primary=False, h=30, icon=None):
        th = self.th
        if primary:
            self.rect(x0, y0, x1, y0 + h, fill=th["accent"], r=3.5)
            ink = th["on_accent"]
        else:
            self.rect(x0, y0, x1, y0 + h, fill=th["raised"] if th["dark"] else th["well"],
                      outline=th["edge"], width=1, r=3.5)
            ink = th["text"]
        cx = (x0 + x1) / 2
        if icon == "play":
            tw = self.width_of(label, 13, "SemiBold")
            ix = cx - (tw + 16) / 2
            cy = y0 + h / 2
            self.d.polygon(self.p(ix, cy - 5, ix + 9, cy, ix, cy + 5), fill=ink)
            self.text(ix + 16, cy, label, 13, "SemiBold", ink, anchor="lm")
        else:
            self.text(cx, y0 + h / 2, label, 13, "SemiBold", ink, anchor="mm")

    def lamp(self, x0, y0, x1, label, on, h=24):
        th = self.th
        self.rect(x0, y0, x1, y0 + h, fill=th["well"], outline=th["lip"], width=1, r=3)
        self.circle(x0 + 12, y0 + h / 2, 3.6, fill=th["accent"] if on else None,
                    outline=th["accent"] if on else th["faint"], width=1.2)
        self.text(x0 + 22, y0 + h / 2, label, 12.5, "Medium", th["text"], anchor="lm")

    def knob(self, cx, cy, r, frac, label, value, unit="", from_frac=0.0, big=False):
        """The kit's knob: a 270-degree track, the arc in the accent from its default to
        its value, a metal cap, a pointer; its label above, its value under it."""
        th = self.th
        a0, sweep = 135.0, 270.0
        self.arc(cx, cy, r, a0, a0 + sweep, th["knob_track"], 1.6)
        lo, hi = sorted((from_frac, frac))
        if hi - lo > 1e-3:
            self.arc(cx, cy, r, a0 + sweep * lo, a0 + sweep * hi, th["accent"], 3.2)
        cr = r - 5.5
        steps = 10
        for i in range(steps):
            t = i / (steps - 1)
            col = tuple(int(th["cap_hi"][j] * (1 - t) + th["cap_lo"][j] * t) for j in range(3))
            rr = cr * (1 - 0.06 * t)
            self.circle(cx - 0.9 * (1 - t), cy - 1.2 * (1 - t), rr, fill=col)
        self.circle(cx, cy, cr, outline=th["knob_rim"], width=1.0)
        import math
        ang = math.radians(a0 + sweep * frac)
        px, py = cx + math.cos(ang) * (cr - 2.0), cy + math.sin(ang) * (cr - 2.0)
        qx, qy = cx + math.cos(ang) * cr * 0.35, cy + math.sin(ang) * cr * 0.35
        self.line([(qx, qy), (px, py)], (20, 24, 32) if not th["dark"] else (245, 247, 250),
                  2.0)
        self.text(cx, cy - r - 9, label, 12.5, "Medium", th["dim"], anchor="mb")
        vs = 15 if big else 13
        tw = self.width_of(value, vs, "SemiBold")
        uw = self.width_of(unit, 11, "Regular") if unit else 0
        x = cx - (tw + (uw + 2 if unit else 0)) / 2
        self.text(x, cy + r + 15, value, vs, "SemiBold", th["text"], anchor="lm")
        if unit:
            self.text(x + tw + 2, cy + r + 15.5, unit, 11, "Regular", th["dim"], anchor="lm")
