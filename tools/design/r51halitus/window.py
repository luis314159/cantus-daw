"""Round 51, Halitus: the window (1040 x 680), Play and Edit, in Night and Paper. The picture
comes from picture.py; the rest is drawn with shapes the kit paints.

window.py <board> <out folder>      boards: see BOARDS at the foot; `all` for every one
"""
import colorsys
import json
import math
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(1, str(HERE.parent / "r51faces"))
import numpy as np  # noqa: E402
from PIL import Image  # noqa: E402

import fingering as fg  # noqa: E402
import picture  # noqa: E402
import svgkit  # noqa: E402
from svgkit import Svg, ang, arc, mix, pt  # noqa: E402

SANS, MONO = svgkit.SANS + ", Cantus Signs", svgkit.MONO + ", Cantus Signs"

WORK = pathlib.Path(os.environ["HALITUS_LAYERS"])
REED = json.load(open(HERE / "reed_cycles.json"))
# `note_names::key_class`: F sharp and C sharp, E, A and B flat, as a player's chart spells them;
# the system is the user's setting (letters unless they choose otherwise)
SOLFEGE = "Do Do♯ Re Mi♭ Mi Fa Fa♯ Sol La♭ La Si♭ Si".split()
LETTERS = "C C♯ D E♭ E F F♯ G A♭ A B♭ B".split()
NAMES = [SOLFEGE]
MARKS = ("pp", "p", "mf", "f", "ff")

NIGHT = dict(name="noche", light=False, bg="#0a171c", chrome="#071216", top="#142a31", panel="#0e2127", edge="#27464e",
             tick="#d4b648", title="#e6efee", rule="#2b4a52", text="#dce9e8", dim="#8ba7a7", unit="#e0c25a", accent="#d4b648",
             track="#5d8285", cap="#22292b", cap_hi="#4a5557", pointer="#f2f6f5", well="#07161a", well_edge="#27464e",
             key_w="#d6dcdc", key_b="#0d1416", trim="#b8933a", ice="#9fe6ec", glass="#07161a", grid="#1d3a42", on="#1d3b43")
PAPER = dict(name="papel", light=True, bg="#e2ebe8", chrome="#d4e0dc", top="#f3f7f5", panel="#e9f0ed", edge="#b4c7c2",
             tick="#86690f", title="#10262b", rule="#c2d2ce", text="#12282d", dim="#465d61", unit="#74570e", accent="#8c6f18",
             track="#6f878a", cap="#2e3537", cap_hi="#66716f", pointer="#ffffff", well="#d9e4e1", well_edge="#b0c2be",
             key_w="#fbfcfb", key_b="#1a2224", trim="#a37f24", ice="#1f7f8c", glass="#d9e4e1", grid="#bccdc8", on="#fbfdfc")


def note_name(n):
    return f"{NAMES[0][n % 12]}{n // 12 - 1}"


def club(t):
    """The Club's petrol: every neutral at 200 degrees, 26 from Lapsus's teal body (174) and 8
    past Cribrum's Petrol, whose orange stands 27 from this brass (see halitus-face.md)."""
    for k in ("bg", "chrome", "top", "panel", "edge", "title", "rule", "text", "dim", "track", "well", "well_edge", "glass", "grid", "on"):
        r, g, b = (int(t[k][i:i + 2], 16) / 255 for i in (1, 3, 5))
        _, li, s = colorsys.rgb_to_hls(r, g, b)
        t[k] = "#" + "".join(f"{round(v * 255):02x}" for v in colorsys.hls_to_rgb(200 / 360, li, s))
    return t


club(NIGHT)
club(PAPER)


class Face(Svg):
    def __init__(self, t, w=1040, h=680):
        super().__init__(w, h, t["bg"])
        self.t = t

    def text(self, *a, **k):
        """The signs as `design.rs` tunes them: 0.92 of the size, raised 0.15 em."""
        super().text(*a, **k)
        for c in "♯♭":
            self.body[-1] = self.body[-1].replace(c, f'<tspan font-size="0.92em" dy="-0.163em">{c}</tspan><tspan dy="0.15em">\u200b</tspan>')

    # ---- parts of the Club skin
    def card(self, x, y, w, h, title, tail=None):
        t = self.t
        self.rect(x, y, w, h, 5, fill=self.lin([(0, t["top"]), (min(.5, 40 / h), t["panel"]), (1, t["panel"])]), stroke=t["edge"], sw=1)
        self.rect(x + 11, y + 8.5, 3, 11, 1, fill=t["tick"])
        self.text(x + 20, y + 18.5, title, 13, t["title"], SANS, 600)

    def knob(self, cx, cy, r, v, d=0.0):
        t = self.t
        self.path(arc(cx, cy, r + 4, ang(0), ang(1)), stroke=t["track"], sw=2, extra=' stroke-linecap="round"')
        if abs(v - d) > 1e-3:
            self.path(arc(cx, cy, r + 4, ang(min(v, d)), ang(max(v, d))), stroke=t["accent"], sw=3, extra=' stroke-linecap="round"')
        self.circle(cx, cy + 1.6, r, fill="#000", op=.38)
        self.circle(cx, cy, r, fill=self.lin([(0, t["cap_hi"]), (.5, mix(t["cap"], t["cap_hi"], .35)), (1, t["cap"])]))
        self.circle(cx, cy, r - .6, stroke=t["trim"], sw=1.2)
        self.circle(cx, cy, r * .70, fill=self.lin([(0, mix(t["cap"], t["cap_hi"], .25)), (1, mix(t["cap"], t["cap_hi"], .55))]))
        a = ang(v)
        self.line(*pt(cx, cy, r * .28, a), *pt(cx, cy, r * .88, a), t["pointer"], 2.4)

    def value(self, x, y, w, val, unit=""):
        """A well with a value and its unit, centred as one phrase."""
        t = self.t
        self.rect(x, y, w, 19, 3, fill=t["well"], stroke=t["well_edge"], sw=1)
        cw = 6.6
        n = len(val) * cw + (3 + len(unit) * 5.9 if unit else 0)
        x0 = x + (w - n) / 2
        self.text(x0, y + 13.5, val, 11, t["text"], MONO, 500)
        if unit:
            self.text(x0 + len(val) * cw + 3, y + 13.5, unit, 11, t["unit"], SANS, 400)

    def cell(self, x, y, label, val, unit, v, d=0.0, w=62, r=19):
        """A knob with its label and its value beside it. x, y: the knob's centre."""
        self.knob(x, y, r, v, d)
        lx = x + r + 11
        self.text(lx, y - 7, label, 12, self.t["text"], SANS, 400)
        self.value(lx, y + 1, w, val, unit)

    def below(self, x, y, label, val, unit, v, d=0.0, w=62, r=19):
        """The same, stacked: the label over the knob, the value under it."""
        self.text(x, y - r - 11, label, 12, self.t["text"], SANS, 400, "middle")
        self.knob(x, y, r, v, d)
        self.value(x - w / 2, y + r + 7, w, val, unit)

    def over(self, x, y, label, val, unit, v, d=0.0, w=50, r=17):
        """The same with its label over both: for a name longer than its place beside a knob.
        x, y: the knob's centre."""
        self.text(x - r - 3, y - r - 12, label, 12, self.t["text"], SANS, 400)
        self.knob(x, y, r, v, d)
        self.value(x + r + 9, y - 9.5, w, val, unit)

    def choice(self, x, y, w, h, names, on, size=12):
        t = self.t
        self.rect(x, y, w, h, h / 2, fill=t["well"], stroke=t["well_edge"], sw=1)
        cw = w / len(names)
        for i, n in enumerate(names):
            if i == on:
                self.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, h / 2 - 2, fill=t["on"], stroke=t["edge"], sw=.8)
                self.rect(x + i * cw + cw / 2 - 15, y + h - 5, 30, 2, 1, fill=t["accent"])
            self.text(x + (i + .5) * cw, y + h / 2 + size * .33 - (1 if i == on else 0), n, size, t["title"] if i == on else t["text"], SANS, 600 if i == on else 400, "middle")

    def glass(self, x, y, w, h):
        self.rect(x, y, w, h, 4, fill=self.t["glass"], stroke=self.t["well_edge"], sw=1)

    def handle(self, x, y):
        t = self.t
        self.circle(x, y, 9, fill=t["accent"], op=.22)
        self.circle(x, y, 5, fill=t["accent"], stroke=t["glass"], sw=1.5)

    # ---- the shell
    def shell(self, view, preset, voices, level=0.0):
        t = self.t
        self.rect(0, 0, 1040, 28, fill=t["chrome"])
        self.rect(0, 27, 1040, 1, fill=t["trim"], op=.85)
        self.path("M13,9.5 L18,14 L13,18.5 Z", fill=t["dim"])
        # the unit's own mark: a bell and its breath
        self.path("M27,8 V15.2 A4.6,4.6 0 0 0 36.2,15.2 V12.5 L39.5,8.5", stroke=t["accent"], sw=2, extra=' stroke-linecap="round" stroke-linejoin="round"')
        self.text(47, 18.6, "Halitus", 13.5, t["title"], SANS, 600)
        self.path("M231,9.5 L226.5,14 L231,18.5", stroke=t["text"], sw=1.4)
        self.path("M485,9.5 L489.5,14 L485,18.5", stroke=t["text"], sw=1.4)
        self.rect(240, 4, 237, 20, 3, fill=t["well"], stroke=t["well_edge"], sw=1)
        st = [(252 + r * math.sin(i * math.pi / 5), 14.3 - r * math.cos(i * math.pi / 5)) for i, r in enumerate([5.6, 2.5] * 5)]
        self.poly(st, stroke=t["text"], sw=1.2, closed=True)
        self.text(358, 18.2, preset, 12, t["text"], SANS, 400, "middle")
        self.path("M464,12.5 L470.4,12.5 L467.2,16.4 Z", fill=t["text"])
        for i, n in enumerate(("Tocar", "Editar", "Matriz")):
            on = i == view
            if on:
                self.rect(608 + i * 58, 4, 56, 20, 3, fill=t["on"], stroke=t["edge"], sw=1)
                self.rect(608 + i * 58 + 13, 21, 30, 2, 1, fill=t["accent"])
            self.text(636 + i * 58, 18.2, n, 12, t["title"] if on else t["text"], SANS, 600 if on else 400, "middle")
        for i in range(3):
            self.circle(794 + i * 5, 14, 1.7, fill=t["text"])
        self.line(961, 15.5, 969, 15.5, t["text"], 1.6)
        self.path("M1021,10 L1029,18 M1029,10 L1021,18", stroke=t["text"], sw=1.6)
        # the foot
        self.rect(0, 656, 1040, 24, fill=t["chrome"])
        self.rect(0, 656, 1040, 1, fill=t["edge"])
        self.text(10, 672.5, self.hint, 12, t["dim"], SANS, 400)
        self.rect(852, 660, 66, 16, 3, fill=t["well"])
        self.text(885, 672, voices, 11, t["text"], SANS, 400, "middle")
        self.text(934, 672, "SAL", 11, t["dim"], SANS, 600)
        self.rect(960, 664, 60, 8, 2, fill=t["well"], stroke=t["well_edge"], sw=.8)
        if level:
            self.rect(961, 665, 58 * level, 6, 1.5, fill=t["accent"])
        self.path("M1028,676 L1036,668 M1032,676 L1036,672", stroke=t["dim"], sw=1.2)

    hint = "Señala un control para ver qué hace"

    def keyboard(self, inst, lit=None):
        t = self.t
        lo, hi = 36, 96
        self.rect(8, 594, 1024, 57, 5, fill=t["chrome"], stroke=t["edge"], sw=1)
        whites = [n for n in range(lo, hi + 1) if n % 12 not in (1, 3, 6, 8, 10)]
        x0, y0, w, h = 12, 601, 1016, 46
        wk = w / len(whites)
        a, b = fg.RANGE[inst]
        at = {n: x0 + i * wk for i, n in enumerate(whites)}
        for n in whites:
            inside = a <= n <= b
            c = t["key_w"] if inside else mix(t["key_w"], t["chrome"], .55)
            if n == lit:
                c = t["ice"] if not t["light"] else "#7fd3dc"
            self.rect(at[n] + .5, y0, wk - 1, h, 2, fill=c)
        for n in range(lo, hi + 1):
            if n in at:
                continue
            x = at[n + 1] if n + 1 in at else x0 + w
            inside = a <= n <= b
            c = t["key_b"] if inside else mix(t["key_b"], t["chrome"], .5)
            if n == lit:
                c = "#5fc3cd"
            self.rect(x - wk * .3, y0, wk * .6, h * .60, 1.5, fill=c)
        # what the instrument reaches: a brass line over its keys
        xa = at.get(a) or at[a + 1] - wk * .3
        xb = (at[b] + wk) if b in at else at[b + 1] + wk * .3
        self.rect(xa, 597, xb - xa, 2, 1, fill=t["trim"])


# ------------------------------------------------------------------ the displays
def silhouette(inst):
    """The instrument's own picture, small, for its tile."""
    p = WORK / f"tile-{inst}.png"
    q = picture.layer(inst, "rest")[0]
    ys, xs = np.nonzero(q[..., 3] > .3)
    im = Image.fromarray((q * 255 + .5).astype(np.uint8), "RGBA").crop((xs.min() - 4, ys.min() - 4, xs.max() + 5, ys.max() - 30))
    h = 232
    im = im.resize((round(im.width * h / im.height), h), Image.LANCZOS)
    im.save(p)
    return p, im.width / im.height


def curve(pts, n):
    """A smooth line through the points (Catmull-Rom)."""
    p = [pts[0]] + list(pts) + [pts[-1]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, e = (np.array(q, float) for q in p[i - 1:i + 3])
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(tuple(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - e) * t * t + (3 * b - a - 3 * c + e) * t ** 3)))
    return out + [pts[-1]]


def reed_view(s, x, y, w, h, inst, dyn, aire, live, trace=False):
    """The mouthpiece cut open, its tip to the left as in the picture: the reed below, where it
    swings over one period at this dynamic, and the breath that enters over it."""
    t = s.t
    s.glass(x, y, w, h)
    clip = s.clip(f'<rect x="{x + 1}" y="{y + 1}" width="{w - 2}" height="{h - 2}" rx="4"/>')
    s.open(clip=clip)
    k = w / 150
    ox, oy = x + 34 * k, y + h * .60                 # the tip's edge
    P = lambda a, b: (ox + a * k, oy + b * k)
    d = lambda pts: "M" + " L".join(f"{p[0]:.2f},{p[1]:.2f}" for p in pts)
    body = "#1b2023" if not t["light"] else "#353c3e"
    line = "#5b686b" if not t["light"] else "#1c2325"
    # the beak and its roof
    roof = [(0, -12), (14, -17), (40, -26), (66, -34), (90, -38), (140, -38)]
    inner = [(140, -25), (96, -25), (74, -23.5), (52, -19), (30, -13.5), (12, -10.0), (0, -10.4)]
    roof = curve(roof[:5], 8) + [roof[-1]]
    inner = [inner[0]] + curve(inner[1:], 8)
    s.path(d([P(*p) for p in roof + inner]) + " Z", fill=s.lin([(0, mix(body, "#ffffff", .22)), (1, body)]), stroke=line, sw=1)
    # the table under, where the reed is held
    s.path(d([P(62, -.8), P(140, 1.9), P(140, -7), P(76, -7), P(62, -3)]) + " Z", fill=body, stroke=line, sw=1)
    marks = ("pp", "p", "mf", "f", "ff")
    m = marks[int(round(min(max(dyn, 0), 4)))]
    cyc = np.array(REED[f"{inst}.{m}"])
    rest = 1.0
    # the reed's upper face at `a` when its tip stands open by q: it bends over the lay
    top = lambda q, a: -9.4 + 13.0 * q * np.clip(1 - np.asarray(a) / 62, 0, 1) ** 2.2 + 8.6 * (1 - np.clip(1 - np.asarray(a) / 62, 0, 1) ** 2.0) + .035 * np.clip(np.asarray(a) - 62, 0, None)
    thick = lambda a: 1.0 + 11.0 * np.sin(np.pi / 2 * np.clip(np.asarray(a) / 84, 0, 1)) ** 1.7
    L = np.linspace(0, 118, 60)
    M = np.linspace(0, 62, 40)
    cane = s.lin([(0, "#efd29a"), (.55, "#d3a55c"), (1, "#a87a3a")])

    def reed(q):
        s.path(d([P(a, v) for a, v in zip(L, top(q, L))] + [P(a, v) for a, v in zip(L[::-1], (top(q, L) + thick(L))[::-1])]) + " Z", fill=cane)
    if live:
        a, b = float(cyc.max()), float(cyc.min())
        glow = t["unit"] if not t["light"] else t["trim"]
        s.path(d([P(q, v) for q, v in zip(M, top(b, M))] + [P(q, v) for q, v in zip(M[::-1], (top(a, M) + thick(M))[::-1])]) + " Z", fill=glow, op=.28)
        reed(float(np.interp(8, np.arange(48), cyc)))
        for q in (a, b):
            s.poly([P(e, v) for e, v in zip(M, top(q, M) + (thick(M) if q == a else 0))], stroke=glow, sw=1.2)
    else:
        reed(rest)
    # the ligature's two bands, round the mouthpiece and over the reed
    for a in (84, 102):
        s.rect(*P(a, -39.5), 7 * k, 3 * k, 1, fill=t["trim"])
        s.rect(*P(a, -1.5), 7 * k, 17 * k, 1.5, fill=s.lin([(0, mix(t["trim"], "#ffffff", .3)), (1, t["trim"])]))
    # the breath: smooth lines in; past the tip they break up as far as Aire says
    ice = t["ice"]
    reach = 18 + 82 * aire / 12
    n = 4
    for i in range(n if live else 0):
        u = (i + .5) / n
        y0 = -20 + 26 * u
        q = [(-40, y0), (-24, y0 * .92), (-9, -5 + (u - .5) * 9), (2, -5.4 + (u - .5) * 6.4), (13, -6.4 + (u - .5) * 6.0)]
        pts = [P(*p) for p in q]
        s.path(f"M{pts[0][0]:.2f},{pts[0][1]:.2f} C{pts[1][0]:.2f},{pts[1][1]:.2f} {pts[2][0]:.2f},{pts[2][1]:.2f} {pts[3][0]:.2f},{pts[3][1]:.2f} L{pts[4][0]:.2f},{pts[4][1]:.2f}",
               stroke=ice, sw=1.6 if live else 1.1, op=1 if live else .55, extra=' stroke-linecap="round"')
    mid = lambda a: -6.4 - 8.0 * min(max((a - 12) / 78, 0), 1)
    half = lambda a: 2.8 + 6.0 * min(max((a - 12) / 78, 0), 1)
    if aire > 0:
        rng = np.random.default_rng(5)
        up = [P(a, mid(a) - half(a)) for a in np.linspace(12, reach, 20)]
        lo = [P(a, mid(a) + half(a)) for a in np.linspace(12, reach, 20)]
        g = s.lin([(0, ice, .34 if live else .16), (1, ice, .10)], 0, 0, 1, 0)
        s.path(d(up + lo[::-1]) + " Z", fill=g)
        for _ in range(int(16 + 9 * aire) if live else 0):
            a = 14 + (reach - 18) * rng.random()
            s.circle(*P(a, mid(a) + half(a) * rng.uniform(-.85, .85)), rng.uniform(.6, 1.15), fill=ice, op=.95 if live else .5)
    s.close()
    hx, hy = P(reach, mid(reach))
    s.handle(hx, hy)


def vibrato_view(s, x, y, w, h, depth, rate, span=1.5):
    """The pitch of a held note over its first second and a half, as the player bends it:
    straight for a quarter of a second, then the jaw's wave grows (`vib_wave`)."""
    t = s.t
    s.glass(x, y, w, h)
    x0, x1, ym, a = x + 48, x + w - 10, y + (h - 12) / 2 + 1, (h - 12) / 2 - 8
    X = lambda q: x0 + (x1 - x0) * q / span
    Y = lambda c: ym - a * c / 40
    for c in (40, 0, -40):
        s.line(x0, Y(c), x1, Y(c), t["grid"], 1)
        s.text(x0 - 5, Y(c) + 4, f"{'+' if c > 0 else '−' if c < 0 else ''}{abs(c)}{' ct' if c > 0 else ''}", 11, t["dim"], SANS, 400, "end")
    for q in (.5, 1.0, 1.5):
        s.line(X(q), Y(40), X(q), Y(-40), t["grid"], 1)
    s.text(X(.5), y + h - 4, "0.5 s", 11, t["dim"], SANS, 400, "middle")
    s.text(X(1), y + h - 4, "1 s", 11, t["dim"], SANS, 400, "middle")
    q = np.linspace(0, span, 400)
    tt = np.maximum(q - .25, 0)
    v = depth * np.sin(2 * np.pi * rate * tt) * np.clip(tt / .4, 0, 1)
    s.poly([(X(a_), Y(b_)) for a_, b_ in zip(q, v)], stroke=t["accent"], sw=2)
    n = math.ceil((.45 * rate) - .25)
    tc = .25 + (n + .25) / rate
    s.handle(X(tc), Y(depth))


def hairpin(s, x, y, w, h, dyn, live):
    """The dynamic: a crescendo's own sign, filled as far as the note's dynamic goes."""
    t = s.t
    wedge = lambda a, b: (f"M{x + w * a:.2f},{y + h / 2 - h / 2 * a:.2f} L{x + w * b:.2f},{y + h / 2 - h / 2 * b:.2f} "
                          f"L{x + w * b:.2f},{y + h / 2 + h / 2 * b:.2f} L{x + w * a:.2f},{y + h / 2 + h / 2 * a:.2f} Z")
    s.path(wedge(0, 1), fill=t["well"], stroke=t["track"], sw=1.2)
    q = (dyn + .5) / 5
    if live:
        s.path(wedge(0, q), fill=t["ice"])
    for i, m in enumerate(MARKS):
        on = live and i == round(dyn)
        s.text(x + w * (i + .5) / 5, y + h + 14, m, 13, t["title"] if on else t["dim"], SANS, 600 if on else 500, "middle", italic=True)


def fingers(s, cx, y, inst, note):
    """The fingering as a teacher writes it: the left hand's three over the right's, the octave
    key and the palm's at the top, the little fingers' and the side keys beside."""
    f = fg.of(inst, note) if note is not None else dict(held=(), octave=False)
    h = set(f["held"])
    ivory, ice = "#efe6da" if h or note is not None else "#b9a79c", "#74f0ff"
    off = dict(fill="#000", op=None)

    def dot(x, yy, r, on):
        s.circle(x, yy, r, fill=ice if on else "#14090b", stroke=ice if on else ivory, sw=1.5)

    def bar(x, yy, w, hh, on):
        s.rect(x - w / 2, yy - hh / 2, w, hh, min(w, hh) / 2, fill=ice if on else "#14090b", stroke=ice if on else ivory, sw=1.3)
    # two hands, each on its own ground under its own name
    for yy, hh, n in ((y, 112, "Mano izquierda"), (y + 118, 136, "Mano derecha")):
        s.rect(cx - 49, yy, 100, hh, 8, fill="#000", op=.34)
        s.rect(cx - 49, yy, 100, hh, 8, stroke=ivory, sw=1, op=.26)
        s.text(cx + 1, yy + 17, n, 12, "#f3e6d2", SANS, 400, "middle")
    y += 26
    for i, k in enumerate(("t1", "t2", "t3")):
        dot(cx, y + 12 + i * 25, 9, k in h)
    y += 34
    for i, k in enumerate(("r1", "r2", "r3")):
        dot(cx, y + 102 + i * 25, 9, k in h)
    y -= 34
    bar(cx - 25, y + 12, 7, 18, f["octave"])
    for i, k in enumerate(("palmD", "palmEb", "palmF")):
        bar(cx + 22 + i * 10, y + 8 + i * 3, 6, 16, k in h)
    bar(cx + 31, y + 50, 26, 7, "tGs" in h)
    bar(cx + 31, y + 60, 26, 7, "tCs" in h)
    bar(cx + 24, y + 70, 12, 7, "tB" in h)
    bar(cx + 38, y + 70, 12, 7, "tBb" in h)
    for i, k in enumerate(("sideE", "sideC", "sideBb")):
        bar(cx - 28, y + 130 + i * 17, 7, 13, k in h)
    bar(cx - 14, y + 205, 22, 7, "tEb" in h)
    bar(cx - 14, y + 215, 22, 7, "tC" in h)
    del off


def scene(s, x, y, w, h, inst, note, dyn, aire, folded=False):
    """The picture in its brass frame: 442 x 526, set at the foot, the curtain above it."""
    t = s.t
    im = picture.scene(inst, t["name"], note, dyn, aire)
    H, W = round((h - 2) * 2), round((w - 2) * 2)
    full = np.zeros((H, W, 3))
    extra = H - im.shape[0]
    # the curtain goes on upward: its own rows, mirrored once
    full[extra:, :] = im[:, :W]
    A = picture.app(inst)
    c = A.room[t["name"]]
    full[:extra, :] = c[:extra][::-1, :W]
    # the read-out's place: the light falls off behind it
    yy, xx = np.mgrid[0:H, 0:W] / 2
    q = np.clip(1 - np.hypot((xx - 372) / 118, (yy - 215) / 260), 0, 1)
    q = q * q * (3 - 2 * q)
    cov = np.zeros((H, W))
    cov[extra:] = A.rest[:, :W, 3]
    full *= (1 - (.62 if t["light"] else .55) * q * (1 - cov))[..., None]
    p = WORK / f"scene-{inst}-{t['name']}-{note}-{dyn}-{aire}.png"
    Image.fromarray((np.clip(full, 0, 1) * 255 + .5).astype(np.uint8)).save(p)
    s.rect(x - 1.5, y - 1.5, w + 3, h + 3, 6, fill=s.lin([(0, mix(t["trim"], "#ffffff", .35)), (.5, t["trim"]), (1, mix(t["trim"], "#000000", .35))]))
    clip = s.clip(f'<rect x="{x + 1}" y="{y + 1}" width="{w - 2}" height="{h - 2}" rx="4"/>')
    s.open(clip=clip)
    s.image(x + 1, y + 1, w - 2, h - 2, p)
    s.close()
    cx = x + 372
    if note is None:
        fingers(s, cx, y + 138, inst, None)
        return
    s.text(cx, y + 66, note_name(note), 46, "#fdf6e8", SANS, 600, "middle")
    s.text(cx, y + 90, f"escrita {note_name(note + fg.WRITTEN_UP[inst])}", 13, "#f3e6d2", SANS, 400, "middle")
    s.text(cx, y + 118, MARKS[int(round(dyn))], 21, "#bff3f5", SANS, 600, "middle", italic=True)
    fingers(s, cx, y + 138, inst, note)


def tiles(s, x, y, w, h, inst, stack=False):
    t = s.t
    for i, (k, n) in enumerate((("alto", "Saxofón alto"), ("tenor", "Saxofón tenor"))):
        tx, tw = x + i * (w + 8) / 2, (w - 8) / 2
        on = k == inst
        s.rect(tx, y, tw, h, 4, fill=t["on"] if on else t["well"], stroke=t["accent"] if on else t["well_edge"], sw=1.6 if on else 1)
        p, a = silhouette(k)
        ih = h - 8
        s.image(tx + 8, y + 4, round(ih * a, 1), ih, p)
        lx = tx + 8 + ih * .56 + 8
        if stack:
            n = n.split()[1].capitalize()
        s.text(lx, y + h / 2 - 3, n, 12, t["title"] if on else t["text"], SANS, 600 if on else 500)
        a, b = fg.RANGE[k]
        s.text(lx, y + h / 2 + 13, f"{note_name(a)} – {note_name(b)}", 11, t["text"] if on else t["dim"], SANS, 400)


def dots(s, x, y):
    for i in range(3):
        s.circle(x + i * 5, y, 1.7, fill=s.t["text"])


def macros(s, x, y, w, h):
    s.card(x, y, w, h, "Macros")
    dots(s, x + w - 24, y + 14)
    for i in range(4):
        cx = x + 34 + i * (w - 16) / 4
        s.knob(cx, y + h - 32, 16.5, 0)
        s.text(cx + 25.5, y + h - 37, f"Macro {i + 1}", 11.5, s.t["text"], SANS, 400)
        s.text(cx + 25.5, y + h - 21, "0 %", 11, s.t["dim"], MONO, 500)


def modulation(s, x, y, w, h):
    t = s.t
    s.card(x, y, w, h, "Modulación")
    dots(s, x + w - 24, y + 14)
    n = ("MW", "AT", "PB", "EXPR", "SUS")
    q, r = x + 10, y + 30
    for m, a in zip(n, (43, 43, 43, 66.5, 66.5)):
        if m == "EXPR":
            q, r = x + 10, y + 61
        s.rect(q, r, a, 25, 4, fill=t["well"], stroke=t["well_edge"], sw=1)
        s.rect(q + 5, r + 6, 2.5, 13, 1, fill="#6fbf73" if not t["light"] else "#2f7d3a")
        s.text(q + a / 2 + 3, r + 16.5, m, 11, t["text"], SANS, 600, "middle")
        q += a + 6


PRESETS = {"ballad": ("alto", "Alto de balada", 10, 4.85, 6, -6.5), "smoky": ("tenor", "Tenor ahumado", 12, 4.6, 9, -7.0)}


def play(theme, preset, note=None, dyn=2.0, hint=None):
    inst, name, depth, rate, aire, gain = PRESETS[preset]
    s = Face(theme)
    live = note is not None
    s.hint = hint or s.hint
    s.shell(0, name, "Voces 1 / 1" if live else "Voces 0 / 1", (.30 + .13 * dyn) if live else 0)
    scene(s, 9.5, 37.5, 442, 550, inst, note, dyn, aire)
    x, w = 461, 571
    # the instrument
    s.card(x, 36, w, 104, "Instrumento")
    tiles(s, x + 10, 64, 352, 68, inst)
    s.text(x + 466, 84, "Notas solapadas", 12, theme["text"], SANS, 400, "middle")
    s.choice(x + 376, 94, 183, 28, ("Picadas", "Ligadas"), 1)
    # the reed and the vibrato
    y, h, a = 146, 184, 258
    s.card(x, y, a, h, "La caña")
    reed_view(s, x + 10, y + 28, a - 20, 95, inst, dyn, aire, live)
    s.cell(x + 95, y + 156, "Aire", f"{aire:.1f}", "dB", aire / 12)
    bx, bw = x + a + 6, w - a - 6
    s.card(bx, y, bw, h, "Vibrato")
    vibrato_view(s, bx + 10, y + 28, bw - 20, 95, depth, rate)
    s.cell(bx + 33, y + 156, "Vibrato", f"{depth}", "ct", depth / 40, w=52)
    s.cell(bx + 151, y + 156, "Velocidad del vibrato", f"{rate:.2f}", "Hz", (rate - 3) / 4, (4.85 - 3) / 4, w=68)
    # the dynamic and the tuning
    y, h, a = 336, 150, 390
    s.card(x, y, a, h, "Dinámica y afinación")
    s.text(x + 11, y + 40, "Dinámica desde", 12, theme["text"], SANS, 400)
    s.choice(x + 10, y + 47, 224, 26, ("Velocidad", "Soplo", "Expresión"), 0)
    hairpin(s, x + 252, y + 35, 126, 20, dyn, live)
    for i, (n, v, u, q, d) in enumerate((("Rango de inflexión", "2", "st", 2 / 12, 2 / 12), ("Transponer", "0", "st", .5, .5), ("Afinación fina", "0", "ct", .5, .5))):
        s.over(x + 32 + (0, 129, 258)[i], y + 121, n, v, u, q, d, w=52)
    bx, bw = x + a + 6, w - a - 6
    s.card(bx, y, bw, h, "Salida")
    s.below(bx + 48, y + 80, "Ganancia", f"{gain:.1f}".replace("-", "−"), "dB", (gain + 48) / 60, .8, w=72)
    s.text(bx + 131, y + 50, "Semilla", 12, theme["text"], SANS, 400, "middle")
    s.value(bx + 102, y + 106, 58, "0")
    dice(s, bx + 131, y + 80)
    macros(s, x, 492, 404, 96)
    modulation(s, x + 410, 492, 161, 96)
    s.keyboard(inst, note)
    return s


def opening(s, x, y, w, h, inst, note, dyn, live):
    """The reed's opening over one period of the note, from the model's own cycle: how wide,
    and for how long it is shut."""
    t = s.t
    s.glass(x, y, w, h)
    x0, x1, yb, a = x + 12, x + w - 12, y + h - 22, h - 48
    s.text(x0, y + 17, "Abertura", 12, t["text"], SANS, 400)
    s.line(x0, yb, x1, yb, t["track"], 1)
    s.text(x0, y + h - 7, "cerrada", 11, t["dim"], SANS, 400)
    m = MARKS[int(round(dyn))]
    c = np.array(REED[f"{inst}.{m}"])
    if not live:
        s.line(x0, yb - a / 1.15, x1, yb - a / 1.15, t["accent"], 2)
        return
    q = np.interp(np.linspace(0, 48, 240), np.arange(49), np.append(c, c[0]))
    pts = [(x0 + (x1 - x0) * i / 239, yb - a * v / 1.15) for i, v in enumerate(q)]
    s.path("M" + " L".join(f"{u:.2f},{v:.2f}" for u, v in [(x0, yb)] + pts + [(x1, yb)]) + " Z", fill=t["accent"], op=.16)
    s.poly(pts, stroke=t["accent"], sw=2)
    ms = 1000 / (440 * 2 ** ((note - 69) / 12))
    s.text(x1, y + h - 7, f"un periodo, {ms:.1f} ms", 11, t["dim"], SANS, 400, "end")


def edit(theme, preset, note=None, dyn=2.0):
    inst, name, depth, rate, aire, gain = PRESETS[preset]
    s = Face(theme)
    live = note is not None
    s.shell(1, name, "Voces 1 / 1" if live else "Voces 0 / 1", (.30 + .13 * dyn) if live else 0)
    y, h = 36, 330
    s.card(8, y, 610, h, "La caña")
    reed_view(s, 18, y + 30, 410, 222, inst, dyn, aire, live)
    opening(s, 436, y + 30, 172, 222, inst, note, dyn, live)
    s.cell(52, y + 291, "Aire", f"{aire:.1f}", "dB", aire / 12)
    if live:
        s.text(608, y + 288, note_name(note), 22, theme["title"], SANS, 600, "end")
        s.text(608, y + 306, f"escrita {note_name(note + fg.WRITTEN_UP[inst])}", 12, theme["dim"], SANS, 400, "end")
    x, w = 624, 408
    s.card(x, y, w, h, "Vibrato")
    vibrato_view(s, x + 10, y + 30, w - 20, 222, depth, rate)
    s.cell(x + 44, y + 291, "Vibrato", f"{depth}", "ct", depth / 40, w=62)
    s.cell(x + 208, y + 291, "Velocidad del vibrato", f"{rate:.2f}", "Hz", (rate - 3) / 4, (4.85 - 3) / 4, w=70)
    y, h = 372, 216
    s.card(8, y, 330, h, "Instrumento")
    tiles(s, 18, y + 32, 310, 92, inst, stack=True)
    s.text(18, y + 156, "Notas solapadas", 12, theme["text"], SANS, 400)
    s.choice(18, y + 168, 310, 30, ("Picadas", "Ligadas"), 1)
    x, w = 344, 446
    s.card(x, y, w, h, "Dinámica y afinación")
    s.text(x + 10, y + 46, "Dinámica desde", 12, theme["text"], SANS, 400)
    s.choice(x + 10, y + 56, 236, 28, ("Velocidad", "Soplo", "Expresión"), 0)
    hairpin(s, x + 268, y + 52, 164, 28, dyn, live)
    for i, (n, v, u, q, d) in enumerate((("Rango de inflexión", "2", "st", 2 / 12, 2 / 12), ("Transponer", "0", "st", .5, .5), ("Afinación fina", "0", "ct", .5, .5))):
        s.below(x + 76 + i * 147, y + 150, n, v, u, q, d, w=62, r=22)
    x, w = 796, 236
    s.card(x, y, w, h, "Salida")
    s.below(x + 70, y + 150, "Ganancia", f"{gain:.1f}".replace("-", "−"), "dB", (gain + 48) / 60, .8, w=76, r=22)
    s.text(x + 172, y + 117, "Semilla", 12, theme["text"], SANS, 400, "middle")
    dice(s, x + 172, y + 150)
    s.value(x + 142, y + 179, 60, "0")
    s.keyboard(inst, note)
    return s


def dice(s, x, y):
    t = s.t
    s.rect(x - 14, y - 14, 28, 28, 5, fill=t["on"], stroke=t["track"], sw=1.4)
    for px, py in ((-7, -7), (7, 7), (0, 0), (-7, 7), (7, -7)):
        s.circle(x + px, y + py, 2.1, fill=t["text"])


def gestures(theme):
    """A sheet, not a state of the window: what the hand can take hold of."""
    s = play(theme, "ballad", 69, 3)
    t = theme

    def call(x, y, tx, ty, head, body, w):
        s.line(x, y, min(max(x, tx + 12), tx + w - 12) if ty + 36 < y or tx < x < tx + w else (tx if tx > x else tx + w), ty + (36 if ty + 36 < y and tx - 12 < x < tx + w + 12 else 17), "#ffffff", 1.4)
        s.circle(x, y, 6, fill="#ffffff")
        s.circle(x, y, 3.2, fill="#b01824")
        s.rect(tx, ty, w, 36, 5, fill="#fdf6e8", stroke="#2a1a10", sw=1)
        s.text(tx + 8, ty + 15, head, 12, "#1b1208", SANS, 600)
        s.text(tx + 8, ty + 29, body, 11, "#3d2e20", SANS, 400)
    s.rect(9.5, 37.5, 1022, 550, 0, fill="#000", op=.34)
    call(66, 80, 118, 46, "Boquilla: Afinación fina", "Arrástrala por el corcho", 164)
    call(170, 250, 186, 196, "Tubo: toca la nota", "El primer agujero abierto", 160)
    call(262, 362, 280, 372, "Campana: Ganancia", "Arriba más, abajo menos", 160)
    call(618.5, 213, 572, 146, "Turbulencia: Aire", "Llévala hacia dentro", 150)
    call(892, 208, 888, 146, "Onda: Vibrato", "Alto: cents. Ancho: Hz", 124)
    return s


def save(s, name, out):
    out = pathlib.Path(out)
    svg = WORK / f"{name}.svg"
    svg.write_text(s.svg(), encoding="utf-8")
    for k, tag in ((1, "100"), (2, "200")):
        subprocess.run([sys.executable, str(HERE.parent / "render.py"), str(svg), str(out / f"{name}-{tag}.png"), str(k)], check=True, capture_output=True)
    print(name, flush=True)


CHART = "Digitación: en color, lo que el saxofonista pulsa. La barra junto al primer círculo es la llave de octava, del pulgar."


def pointed(s):
    """The pointer over the finger chart, whose hint is at the foot."""
    x, y = 398, 356
    s.path(f"M{x},{y} v17 l4,-3.6 l2.6,6 l2.8,-1.2 l-2.6,-5.9 h5.4 Z", fill="#ffffff", stroke="#10181a", sw=1)
    return s


def letters(f):
    NAMES[0] = LETTERS
    try:
        return f()
    finally:
        NAMES[0] = SOLFEGE


BOARDS = {
    "tocar-noche-alto-sonando": lambda: play(NIGHT, "ballad", 69, 3),
    "tocar-noche-alto-reposo": lambda: play(NIGHT, "ballad"),
    "tocar-noche-tenor-sonando": lambda: pointed(play(NIGHT, "smoky", 48, 2, hint=CHART)),
    "tocar-papel-alto-sonando": lambda: play(PAPER, "ballad", 69, 3),
    "tocar-papel-alto-reposo": lambda: play(PAPER, "ballad"),
    "tocar-papel-tenor-sonando": lambda: play(PAPER, "smoky", 48, 2),
    "editar-noche-alto-sonando": lambda: edit(NIGHT, "ballad", 69, 3),
    "editar-papel-alto-sonando": lambda: letters(lambda: edit(PAPER, "ballad", 69, 3)),      # the names as they come
    "gestos": lambda: gestures(NIGHT),
}

if __name__ == "__main__":
    which, out = sys.argv[1:3]
    for n in (BOARDS if which == "all" else which.split(",")):
        save(BOARDS[n](), n, out)
