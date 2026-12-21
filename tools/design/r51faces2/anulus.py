"""Anulus (ring modulator) — round 51's second batch of face boards (design only).

Its skin kept (kit/skin/modulation.rs ANULUS): a modular's ring-modulator module in a walnut
case (Material::Wood), the sidebands on a lab scope (Display::Scope) in gold with the carrier
in orchid, its own ring knob (a torus, the face through its hole, the pointer a notch across
the ring), rockers, a printed legend (Plate::Legend), screws and rules, condensed capitals,
mono values.

A «Módulo» (recommended): a walnut case with rails, three tall module panels — Carrier (the
    hero ring, Frequency, with its note; the wave), LFO (Rate with a beating lamp, the clock
    rocker, the six shapes, Swing), Output (Stereo phase, Mix as the second hero, Output) —
    and a fourth, the scope: «what a tone becomes» on a linear axis, where the mirror is
    exact (every partial f lands at c − f and c + f), the LFO's swing a band round the
    carrier; under it the product itself, in × carrier = out. No «two LFO cycles».
B «Espejo»: the mirror on a log axis across the whole width with a keyboard under it (the
    carrier's key lit), arcs pairing each sideband; a printed legend panel below.
"""
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import common2  # noqa: E402
from common2 import frame, data_open, data_close  # noqa: E402


def save(s, unit, tag, tries=3):
    """common2.save, patient with Edge: under load it can write the picture and then hang
    past render.py's 90 s; a picture newer than its SVG counts, otherwise it tries again."""
    import subprocess
    import time
    for k in range(tries):
        t0 = time.time()
        try:
            return common2.save(s, unit, tag)
        except subprocess.CalledProcessError:
            png = common2.OUT / f"{unit}-{tag}.png"
            if png.exists() and png.stat().st_mtime >= t0 - 1:
                return png
    raise RuntimeError(f"render failed: {unit}-{tag}")
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, A0, A1, contrast  # noqa: E402

UNIT = "anulus"
NAME_ES = "Anulus (modulador en anillo)"
DIRS = {"A": "«Módulo»", "B": "«Espejo»"}
PICK = "A"
THEME = "slate"

# Displays stay dark in every theme.
SCOPE = "#0b1113"
GRAT = "#1c282b"
GRAT_HI = "#2c3c40"
AXIS = "#8fa3a6"
S_INK = "#d4dcdc"
GHOST = "#7f8c8e"
GOLD_D = "#e3c94a"
ORCH = "#e7a6e7"

THEMES = {
    "slate": dict(
        WOOD=("#3a2517", "#4a3020", "#2c1b10"), RAIL=("#b9b4ab", "#6e6a63"), PANEL=("#2f2a26", "#25211e"),
        EDGE="#0d0b09", LABEL="#ece2d1", DIM="#b9ad9b", LEGEND="#8e8170", INK="#f6efe4", WELL="#0c0a08",
        WELL_EDGE="#000000", ACC="#e0ca3e", ACC_T="#e6d160", CARR_T="#eab3ea", KEY=("#3c3631", "#24201c"),
        KEY_INK="#d9cfbf", ON_INK="#191408", RING=("#efe3c7", "#b8a37f", "#5b4a33"), FACE="#1a1613",
        TRACK="#4a423a", SCALE="#c8bba6", SHADE=0.45, BEZEL="#14110e", ROCK_D=0.25, KNOB_EDGE="#000000", GLOW=False),
    "paper": dict(
        WOOD=("#b88c5f", "#c99d6e", "#a77c51"), RAIL=("#d8d4cc", "#8d8981"), PANEL=("#ebe5da", "#ddd6c9"),
        EDGE="#8d8170", LABEL="#2a2118", DIM="#5a4e40", LEGEND="#7c6e5c", INK="#1f1810", WELL="#faf6ef",
        WELL_EDGE="#8a7f70", ACC="#7a6400", ACC_T="#544200", CARR_T="#8a2f8a", KEY=("#f7f3ec", "#d9d1c4"),
        KEY_INK="#3a3026", ON_INK="#ffffff", RING=("#efe3c7", "#b8a37f", "#5b4a33"), FACE="#1a1613",
        TRACK="#ddd5c7", SCALE="#4e4234", SHADE=0.18, BEZEL="#3a332c", ROCK_D=0.06, KNOB_EDGE="#5b4a33", GLOW=False),
    "night": dict(
        WOOD=("#1c120b", "#26180f", "#140c07"), RAIL=("#8f8a82", "#4a4741"), PANEL=("#191614", "#100e0d"),
        EDGE="#000000", LABEL="#e4dacb", DIM="#ab9f8e", LEGEND="#6f6455", INK="#f2ebdf", WELL="#060505",
        WELL_EDGE="#000000", ACC="#dcc43c", ACC_T="#e2cc58", CARR_T="#e6b0e6", KEY=("#26221f", "#141210"),
        KEY_INK="#d2c8b8", ON_INK="#191408", RING=("#ddd0b3", "#a3906e", "#4a3c29"), FACE="#100e0c",
        TRACK="#36302a", SCALE="#bcae99", SHADE=0.65, BEZEL="#070605", ROCK_D=0.25, KNOB_EDGE="#000000",
        GLOW=True),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ materials and parts
def wood(s):
    """The walnut case (Material::Wood): long wavy grain lines on a warm ground."""
    base, hi, lo = WOOD
    i = s.uid("wd")
    rnd = random.Random(11)
    lines = []
    for k in range(34):
        y = k * 6 + rnd.uniform(-1.5, 1.5)
        amp = rnd.uniform(0.8, 2.6)
        ph = rnd.uniform(0, 6.28)
        pts = " L".join(f"{x:.0f},{y + amp * math.sin(x / rnd.uniform(28, 60) + ph):.1f}" for x in range(0, 401, 20))
        col = hi if rnd.random() < 0.5 else lo
        lines.append(f'<path d="M{pts}" stroke="{col}" stroke-width="{rnd.uniform(0.6, 1.8):.1f}" fill="none" '
                     f'opacity="{rnd.uniform(0.35, 0.8):.2f}"/>')
    s.defs.append(f'<pattern id="{i}" width="400" height="204" patternUnits="userSpaceOnUse">'
                  f'<rect width="400" height="204" fill="{base}"/>{"".join(lines)}</pattern>')
    return f"url(#{i})"


def rail(s, x0, x1, y):
    """An aluminium rail with a long slot, as a modular case has."""
    hi, lo = RAIL
    s.rect(x0, y, x1 - x0, 14, 1.5, fill=s.lin([(0, hi), (0.5, mix(hi, lo, 0.4)), (1, lo)]), stroke=EDGE, sw=0.8)
    s.rect(x0 + 6, y + 5, x1 - x0 - 12, 4, 2, fill=mix(lo, "#000000", 0.55))


def module_screw(s, cx, cy):
    s.circle(cx, cy, 3.6, fill=s.rad([(0, "#f4f1ea"), (1, "#7d776d")], cx=0.35, cy=0.3), stroke="#2a2622", sw=0.6)
    s.line(cx - 2.2, cy, cx + 2.2, cy, "#3b3631", 1.1)


def module(s, x, y, w, h, name):
    """A module panel: printed legend plate, its name and a printed rule, screws on the rails."""
    top, bot = PANEL
    s.rect(x, y + 2, w, h, 2, fill="#000", op=SHADE * 0.6)
    s.rect(x, y, w, h, 2, fill=s.lin([(0, mix(top, "#ffffff", 0.04)), (1, bot)]), stroke=EDGE, sw=1)
    s.rect(x + 1, y + 1, w - 2, h - 2, 1, fill=brush(s))
    s.line(x + 1, y + 1, x + w - 1, y + 1, "#ffffff", 0.8, op=0.10)
    for sx in (x + 10, x + w - 10):
        module_screw(s, sx, y - 7)
        module_screw(s, sx, y + h + 7)
    if name:
        s.text(x + w / 2, y + 26, name, 11.5, LABEL, COND, 600, "middle", track=0.16, upper=True)
        printed_rule(s, x + 12, x + w - 12, y + 36)


def brush(s):
    """A faint vertical brushing on the module panels (aluminium under the print)."""
    i = s.uid("br")
    rnd = random.Random(5)
    ls = "".join(f'<rect x="{rnd.uniform(0, 60):.1f}" width="{rnd.uniform(0.4, 1.1):.1f}" height="9" '
                 f'fill="{"#ffffff" if rnd.random() < 0.5 else "#000000"}" opacity="{rnd.uniform(0.008, 0.022):.3f}"/>'
                 for _ in range(26))
    s.defs.append(f'<pattern id="{i}" width="60" height="9" patternUnits="userSpaceOnUse">{ls}</pattern>')
    return f"url(#{i})"


def glow(s, op=0.3, blur=6):
    """Night's phosphor bloom: a soft blur filter (the kit's light recipe draws it as glow rings)."""
    i = s.uid("gl")
    s.defs.append(f'<filter id="{i}" x="-20%" y="-20%" width="140%" height="140%">'
                  f'<feGaussianBlur stdDeviation="{blur}"/></filter>')
    return f"url(#{i})"


def level_meter(s, x, y, w, levels):
    """IN and OUT as two LED rows in a small dark window (a display: dark in every theme), the
    dB marks printed under it on the panel."""
    s.rect(x, y, w, 44, 3, fill=SCOPE)
    bx, bw = x + 35, w - 43
    n = 16
    for k, (name, db) in enumerate(levels):
        ry = y + 8 + k * 18
        s.text(x + 7, ry + 9, name, 11, S_INK, COND, 600, track=0.08)
        for i in range(n):
            lo = -36 + 36 * i / n
            on = lo < db
            col = "#e8743a" if lo >= -4 else GOLD_D
            if on:
                data_open(s)
            s.rect(bx + i * bw / n + 0.6, ry, bw / n - 1.4, 9, 1, fill=col if on else "#1f2628", op=1 if on else 1)
            if on:
                data_close(s)
    for db, t_ in ((-36, "−36"), (-24, "−24"), (-12, "−12"), (0, "0")):
        xx = bx + bw * (db + 36) / 36
        s.line(xx, y + 46, xx, y + 50, SCALE, 1)
        s.text(xx + (2 if db == 0 else 0), y + 62, t_, 11, SCALE, COND, 500, "end" if db == 0 else "middle")


def printed_rule(s, x0, x1, y):
    s.line(x0, y, x1, y, LEGEND, 1, op=0.9)


def label(s, cx, y, txt, size=11, ink=None, anchor="middle"):
    s.text(cx, y, txt, size, ink or LABEL, COND, 600, anchor, track=0.12, upper=True)


def value_well(s, cx, y, w, val, unit, h=22, size=12.5):
    s.rect(cx - w / 2, y, w, h, 3, fill=WELL)
    s.rect(cx - w / 2 + 0.5, y + 0.5, w - 1, h - 1, 3, stroke=WELL_EDGE, sw=1, op=0.7)
    s.line(cx - w / 2 + 3, y + h - 0.4, cx + w / 2 - 3, y + h - 0.4, "#ffffff", 0.8, op=0.10)
    base = y + h / 2 + size * 0.36
    if unit:
        s.text(cx + 3, base, val, size, INK, MONO, 500, "end")
        s.text(cx + 6, base, unit, max(11, size * 0.8), DIM, SANS, 400, "start")
    else:
        s.text(cx, base, val, size, INK, MONO, 500, "middle")


def ring_knob(s, cx, cy, r, v, default=0.0, scale=None, ticks=11, arc_w=None):
    """Anulus's own knob: a torus lit from above, the face through its hole, the pointer a
    notch across the ring; round it the track, the value arc from the default, the default's
    notch. `scale` = [(v, text)] prints numbers round it."""
    aw = arc_w or max(2.4, r * 0.06)
    tr = r + 5 + aw / 2
    s.path(arc(cx, cy, tr, A0, A1), stroke=TRACK, sw=aw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, tr, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=aw,
               extra=' stroke-linecap="round"')
    dx, dy = pt(cx, cy, tr + aw / 2 + 1.5, ang(default))
    ex, ey = pt(cx, cy, tr + aw / 2 + 5, ang(default))
    s.line(dx, dy, ex, ey, SCALE, 1.4)
    if ticks:
        for i in range(ticks):
            a = ang(i / (ticks - 1))
            x0, y0 = pt(cx, cy, tr + aw / 2 + 2.5, a)
            x1, y1 = pt(cx, cy, tr + aw / 2 + (6.5 if i % 5 == 0 else 4.5), a)
            s.line(x0, y0, x1, y1, SCALE, 1)
    if scale:
        for sv, txt in scale:
            lx, ly = pt(cx, cy, tr + aw / 2 + 19, ang(sv))
            s.text(lx, ly + 3.9, txt, 11, SCALE, COND, 500, "middle")
    hi, mid, lo = RING
    s.circle(cx, cy, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.rad([(0, hi), (0.6, mid), (1, lo)], cx=0.42, cy=0.25, r=0.85))
    s.circle(cx, cy, r - 0.6, stroke="#ffffff", sw=0.8, op=0.35)
    s.circle(cx, cy, r + 0.4, stroke=KNOB_EDGE, sw=1, op=0.9)
    hr = r * 0.56
    s.circle(cx, cy, hr + 1.2, fill=mix(lo, "#000000", 0.4))
    s.circle(cx, cy, hr, fill=s.lin([(0, mix(FACE, "#000000", 0.3)), (1, mix(FACE, "#ffffff", 0.08))]))
    s.circle(cx, cy - hr * 0.15, hr * 0.7, fill=mix(FACE, "#ffffff", 0.05), op=0.6)
    a = ang(v)
    x0, y0 = pt(cx, cy, hr + 1, a)
    x1, y1 = pt(cx, cy, r - 1.2, a)
    s.line(x0, y0, x1, y1, "#1b140c", max(2.4, r * 0.075))
    ox, oy = math.cos(a + math.pi / 2) * 1.6, math.sin(a + math.pi / 2) * 1.6
    s.line(x0 + ox, y0 + oy, x1 + ox, y1 + oy, "#fff8e8", 0.9, op=0.7)


def glyph(s, kind, cx, cy, w, h, ink, sw=1.6):
    """The family's wave glyphs: sine, tri, square, saw up, saw down, random steps."""
    x0, x1 = cx - w / 2, cx + w / 2
    yt, yb = cy - h / 2, cy + h / 2
    if kind == "sine":
        pts = [(x0 + w * k / 40, cy - h / 2 * math.sin(2 * math.pi * k / 40)) for k in range(41)]
    elif kind == "tri":
        pts = [(x0, cy), (x0 + w / 4, yt), (x0 + 3 * w / 4, yb), (x1, cy)]
    elif kind == "square":
        pts = [(x0, yt), (cx, yt), (cx, yb), (x1, yb)]
    elif kind == "up":
        pts = [(x0, yb), (cx, yt), (cx, yb), (x1, yt)]
    elif kind == "down":
        pts = [(x0, yt), (cx, yb), (cx, yt), (x1, yb)]
    else:
        lv = [0.3, -0.6, 0.8, -0.2, 0.5]
        pts = []
        for i, l in enumerate(lv):
            xa, xb = x0 + w * i / 5, x0 + w * (i + 1) / 5
            pts += [(xa, cy - l * h / 2), (xb, cy - l * h / 2)]
    s.poly(pts, stroke=ink, sw=sw)


def key(s, x, y, w, h, on, glyph_kind=None, word=None, gh=None):
    """A key with a glyph (and a word under it, inside the key): lit in the accent when chosen."""
    k0, k1 = KEY
    if on:
        s.rect(x, y, w, h, 3, fill=s.lin([(0, mix(ACC, "#ffffff", 0.18)), (1, ACC)]), stroke=EDGE, sw=0.8)
    else:
        s.rect(x, y, w, h, 3, fill=s.lin([(0, k0), (1, k1)]), stroke=EDGE, sw=0.8)
        s.line(x + 3, y + 1, x + w - 3, y + 1, "#ffffff", 0.8, op=0.10)
    ink = ON_INK if on else KEY_INK
    if glyph_kind:
        gy = y + (h * 0.38 if word else h / 2)
        glyph(s, glyph_kind, x + w / 2, gy, w * 0.5, gh or h * 0.32, ink)
    if word:
        s.text(x + w / 2, y + h - 8, word, 11, ink, COND, 600, "middle", track=0.04)


def rocker(s, x, y, w, h, words, pos):
    """SwitchShape::Rocker: a recessed housing, the rocker pressed on one side, both words
    printed on it, the pressed side's word lit."""
    s.rect(x - 3, y - 3, w + 6, h + 6, 5, fill=mix(PANEL[1], "#000000", 0.55), stroke=EDGE, sw=0.8)
    half = w / 2
    for i, wd in enumerate(words):
        xx = x + i * half
        down = i == pos
        top = mix(KEY[0], "#ffffff", 0.0 if down else 0.10)
        bot = mix(KEY[1], "#000000", ROCK_D if down else 0.0)
        s.rect(xx + 1, y + 1, half - 2, h - 2, 3, fill=s.lin([(0, bot if down else top), (1, top if down else bot)]))
        s.text(xx + half / 2, y + h / 2 + 4, wd, 11, ACC_T if down else KEY_INK, COND, 600, "middle",
               track=0.08, upper=True)
    s.line(x + half, y + 3, x + half, y + h - 3, "#000000", 1, op=0.6)


def lamp(s, cx, cy, r, glow):
    s.circle(cx, cy, r * 3.2, fill=s.rad([(0, ACC, 0.55 * glow), (1, ACC, 0)]))
    s.circle(cx, cy, r + 1, fill="#120e08")
    s.circle(cx, cy, r, fill=s.rad([(0, "#fffbe6"), (0.4, ACC), (1, mix(ACC, "#000000", 0.4))], cx=0.4, cy=0.35))


def knob_cell(s, cx, top, name, val, unit, r, v, default=0.0, scale=None, well_w=74):
    """Label above, the ring knob, the value in a well below — one unit."""
    label(s, cx, top + 11, name)
    extra = 16 if scale else 0
    cy = top + 24 + extra + r + 8
    ring_knob(s, cx, cy, r, v, default, scale)
    wy = cy + r + 14 + (6 if scale else 0)
    value_well(s, cx, wy, well_w, val, unit)
    return wy + 22


# ------------------------------------------------------------------ what the unit does
ROOT_F = 196.0  # the input: G3 with five harmonics
AMPS = [1.0, 0.62, 0.46, 0.34, 0.24, 0.17]
CARRIER = 660.0  # E5 +2 ct
SWING_ST = 5.0
PARTIALS = [ROOT_F * (k + 1) for k in range(len(AMPS))]


def sidebands():
    """Every input partial f → |c − f| and c + f, each at half its level (sine carrier)."""
    out = []
    for f, a in zip(PARTIALS, AMPS):
        out.append((abs(CARRIER - f), a, f, -1))
        out.append((CARRIER + f, a, f, 1))
    return out


def mirror_linear(s, x, y, w, h, fmax=2000.0):
    """The mirror, on a linear axis where it is exact: the input ghosted, the carrier an
    orchid line with the LFO's swing as a band round it, the sidebands gold at c ± f; the
    first pair's distances drawn. Returns the plot's base line."""
    X = lambda f: x + w * f / fmax
    yb = y + h
    hm = h * 0.76
    for k in range(0, 5):
        s.line(X(k * 500), y, X(k * 500), yb, GRAT, 1)
    for k in range(1, 4):
        s.line(x, yb - hm * k / 3, x + w, yb - hm * k / 3, GRAT, 1)
    lo, hi = CARRIER * 2 ** (-SWING_ST / 12), CARRIER * 2 ** (SWING_ST / 12)
    data_open(s)
    # the LFO's swing: a range bar on the base line under the carrier (no tint over the plot,
    # so the numbers above it cover nothing)
    s.rect(X(lo), yb - 7, X(hi) - X(lo), 7, 1, fill=ORCH, op=0.35)
    s.line(X(lo), yb - 12, X(lo), yb, ORCH, 1, op=0.8)
    s.line(X(hi), yb - 12, X(hi), yb, ORCH, 1, op=0.8)
    # the input, ghosted
    for f, a in zip(PARTIALS, AMPS):
        s.line(X(f), yb, X(f), yb - hm * a, GHOST, 1.4, op=0.85, dash="3 2")
        s.circle(X(f), yb - hm * a, 2.2, fill=GHOST)
    # the carrier
    s.line(X(CARRIER), y + 22, X(CARRIER), yb, ORCH, 1.6)
    # the sidebands (Night: with the phosphor's bloom under them)
    if GLOW:
        s.body.append(f'<g filter="{glow(s, blur=3.5)}" opacity="0.55">')
        s.line(X(CARRIER), y + 22, X(CARRIER), yb, ORCH, 4)
        for f, a, _, _ in sidebands():
            if 8 <= f <= fmax:
                s.line(X(f), yb, X(f), yb - hm * a * 0.92, GOLD_D, 5, cap="butt")
        s.body.append("</g>")
    for f, a, _, _ in sidebands():
        if f < 8 or f > fmax:
            continue
        hh = hm * a * 0.92
        s.line(X(f), yb, X(f), yb - hh, GOLD_D, 2.2, cap="butt")
        s.circle(X(f), yb - hh, 3, fill=GOLD_D)
    data_close(s)
    # the first pair's distances: −f and +f, equal on this axis
    f1 = PARTIALS[0]
    by = yb - hm * 0.92 - 16
    xc = X(CARRIER)
    for xa, xb, t, side in ((X(CARRIER - f1), xc, f"−{f1:.0f}", -1), (xc, X(CARRIER + f1), f"+{f1:.0f}", 1)):
        s.line(xa + 1, by, xb - 1, by, S_INK, 1)
        s.line(xa, by - 4, xa, by + 4, S_INK, 1)
        s.line(xb, by - 4, xb, by + 4, S_INK, 1)
        # the number either side of the carrier line, on clear glass (no box over the plot)
        s.text(xc + 6 * side, by - 8, t, 11, S_INK, MONO, 400, "end" if side < 0 else "start")
    s.line(x, yb, x + w, yb, GRAT_HI, 1.2)
    for k, t in enumerate(("0", "500", "1 k", "1.5 k", "2 kHz")):
        s.text(X(k * 500), yb + 16, t, 11, AXIS, MONO, 400, "start" if k == 0 else "end" if k == 4 else "middle")
    return yb


def carrier_chip(s, xc, y, text):
    w = len(text) * 6.6 + 14
    s.rect(xc - w / 2, y, w, 18, 3, fill="#2a1d2a", stroke=ORCH, sw=0.8)
    s.text(xc, y + 13, text, 11, "#f3d6f3", MONO, 500, "middle")


_TW = {}


def text_w(txt, size, face="IBMPlexSans-Regular.ttf"):
    """A string's width as the real font sets it (so legend gaps come out even)."""
    from PIL import ImageFont
    key_ = (face, size)
    if key_ not in _TW:
        _TW[key_] = ImageFont.truetype(str(common2.FONT / face), round(size * 4))
    return _TW[key_].getlength(txt) / 4


def legend(s, x, y, items):
    """The display's legend: a swatch for each thing drawn."""
    for kind, col, txt in items:
        if kind == "dash":
            s.line(x, y - 4, x + 14, y - 4, col, 1.4, dash="3 2")
        elif kind == "band":
            s.rect(x, y - 9, 14, 10, 1, fill=col, op=0.35, stroke=col, sw=0.8)
        else:
            s.line(x, y - 4, x + 14, y - 4, col, 2.4)
        s.text(x + 19, y, txt, 11, S_INK, SANS, 400)
        x += 19 + text_w(txt, 11) + 18
    return x


def wave_in(t):
    """The input tone as heard: its first harmonics in sine phase (a smooth, readable trace)."""
    return sum(a * math.sin(2 * math.pi * f * t) for f, a in zip(PARTIALS[:3], (1.0, 0.45, 0.22)))


def wave_car(t):
    return math.sin(2 * math.pi * CARRIER * t)


def product_rows(s, x, y, w, rows_h, gap, ms=12.0):
    """The product itself, three rows on one time axis: in × carrier = out."""
    n = 420
    rows = (("IN", GHOST, wave_in, None), ("CARRIER", ORCH, wave_car, "×"), ("OUT", GOLD_D,
            lambda t: wave_in(t) * wave_car(t), "="))
    lx = x + 90
    pw = w - 90
    for i, (name, col, fn, op_) in enumerate(rows):
        ry = y + i * (rows_h + gap)
        mid = ry + rows_h / 2
        s.line(lx, mid, lx + pw, mid, GRAT_HI, 1)
        vals = [fn(ms / 1000 * k / (n - 1)) for k in range(n)]
        peak = max(abs(v) for v in vals) or 1.0
        pts = [(lx + pw * k / (n - 1), mid - v / peak * rows_h * 0.46) for k, v in enumerate(vals)]
        data_open(s)
        if GLOW:
            s.body.append(f'<g filter="{glow(s, blur=2.5)}" opacity="0.6">')
            s.poly(pts, stroke=col, sw=4)
            s.body.append("</g>")
        s.poly(pts, stroke=col, sw=1.5 if i < 2 else 1.8)
        data_close(s)
        if op_:  # the formula reads down the rows: in × carrier = out
            s.text(x + 4, mid + 4.5, op_, 13, S_INK, SANS, 400, "middle")
        s.text(x + 14, mid + 4, name, 11, S_INK, COND, 600, "start", track=0.1)
    yb = y + 3 * rows_h + 2 * gap
    return yb


def keyboard_log(s, x, y, w, h, fmin, fmax, lit):
    """A keyboard on a log axis (one semitone per equal step): white strip, black keys over
    it, lit keys by MIDI note → colour."""
    X = lambda f: x + w * math.log(f / fmin) / math.log(fmax / fmin)
    s.rect(x, y, w, h, 2, fill="#e9e4da")
    m0 = math.ceil(69 + 12 * math.log2(fmin / 440)) - 1
    m1 = int(69 + 12 * math.log2(fmax / 440)) + 1
    fq = lambda m: 440 * 2 ** ((m - 69) / 12)
    for m in range(m0, m1 + 1):
        xa, xb = max(x, X(fq(m - 0.5))), min(x + w, X(fq(m + 0.5)))
        if xb <= xa:
            continue
        black = m % 12 in (1, 3, 6, 8, 10)
        if m in lit and not black:
            s.rect(xa, y, xb - xa, h, 0, fill=lit[m], op=0.9)
        if not black and m % 12 in (0, 5):
            s.line(xa, y, xa, y + h, "#8a8478", 0.8)
        if black:
            s.rect(xa, y, xb - xa, h * 0.6, 1, fill=lit.get(m, "#1e1c1a"))
        elif m % 12 in (2, 4, 7, 9, 11) and X(fq(m - 1)) > x + 1:
            s.line(X(fq(m - 1)), y + h * 0.6, X(fq(m - 1)), y + h, "#8a8478", 0.8)
        if m % 12 == 0:
            s.text(xa + 2, y + h - 3, f"C{m // 12 - 1}", 9.5, "#3d382f", COND, 600)
    s.rect(x, y, w, h, 2, stroke="#000", sw=1)
    return X


# ------------------------------------------------------------------ A
LOGF = lambda f: math.log(f) / math.log(5000)
F_SCALE = [(0.0, "1"), (LOGF(10), "10"), (LOGF(100), "100"), (LOGF(1000), "1 k"), (1.0, "5 k")]
SHAPES = ["sine", "tri", "square", "up", "down", "random"]


def brand(s, cx, y):
    """The module maker's mark at the foot of a panel: the ring and the name, printed."""
    s.line(cx - 50, y + 8, cx + 50, y + 8, LEGEND, 1)
    s.text(cx, y + 30, "ANULUS", 11, LABEL, COND, 600, "middle", track=0.3)
    s.text(cx, y + 44, "RING MODULATOR", 9.5, DIM, COND, 500, "middle", track=0.14)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, WOOD[0], theme=theme)
    s.rect(0, 38, 1000, 578, fill=wood(s))
    MY, MH = 62, 532
    rail(s, 16, 984, MY - 14)
    rail(s, 16, 984, MY + MH)
    # --- Carrier
    x0, w = 24, 222
    cx = x0 + w / 2
    module(s, x0, MY, w, MH, "Carrier")
    label(s, cx, 121, "Frequency")
    ring_knob(s, cx, 216, 58, LOGF(660), LOGF(440), F_SCALE, ticks=0)
    for f in (2, 5, 20, 50, 200, 500, 2000):  # the scale's minor marks, log
        a = ang(LOGF(f))
        p0 = pt(cx, 216, 58 + 9, a)
        p1 = pt(cx, 216, 58 + 13, a)
        s.line(*p0, *p1, SCALE, 1)
    for f in (1, 10, 100, 1000, 5000):
        a = ang(LOGF(f))
        p0 = pt(cx, 216, 58 + 9, a)
        p1 = pt(cx, 216, 58 + 16, a)
        s.line(*p0, *p1, SCALE, 1.3)
    value_well(s, cx, 294, 128, "660", "Hz", h=28, size=16)
    s.circle(cx - 36, 343, 3.5, fill=ORCH if THEME != "paper" else CARR_T)
    s.text(cx + 6, 347, "E5  +2 ct", 12, CARR_T, MONO, 500, "middle")
    printed_rule(s, x0 + 12, x0 + w - 12, 362)
    label(s, cx, 384, "Wave")
    for i, (g, wd) in enumerate((("sine", "Sine"), ("tri", "Tri"), ("square", "Square"))):
        key(s, x0 + 11 + i * 69, 394, 62, 46, i == 0, g, wd, gh=12)
    printed_rule(s, x0 + 12, x0 + w - 12, 458)
    knob_cell(s, cx, 468, "Stereo phase", "90", "°", 24, 0.5)
    # --- LFO
    x0, w = 248, 156
    cx = x0 + w / 2
    module(s, x0, MY, w, MH, "LFO")
    lamp(s, cx + 30, 84, 3.6, 0.9)
    knob_cell(s, cx, 108, "Rate", "0.50", "Hz", 30, math.log(0.5 / 0.02) / math.log(1000), 
              math.log(0.5 / 0.02) / math.log(1000) + 1e-9)
    printed_rule(s, x0 + 12, x0 + w - 12, 252)
    label(s, cx, 272, "Clock")
    rocker(s, cx - 62, 282, 124, 26, ["Free", "Sync"], 0)
    printed_rule(s, x0 + 12, x0 + w - 12, 324)
    label(s, cx, 344, "Shape")
    for i, g in enumerate(SHAPES):
        key(s, cx - 66 + (i % 3) * 45, 352 + (i // 3) * 35, 42, 30, i == 0, g, None, gh=11)
    printed_rule(s, x0 + 12, x0 + w - 12, 428)
    knob_cell(s, cx, 438, "Swing", "±5.0", "st", 24, 5 / 24)
    # --- Output
    x0, w = 406, 146
    cx = x0 + w / 2
    module(s, x0, MY, w, MH, "Output")
    label(s, cx, 135, "Mix")
    ring_knob(s, cx, 220, 46, 0.7, 0.0, [(0, "0"), (0.5, "50"), (1, "100")], ticks=11)
    value_well(s, cx, 290, 84, "70", "%", h=26, size=15)
    printed_rule(s, x0 + 12, x0 + w - 12, 336)
    knob_cell(s, cx, 344, "Output", "−1.6", "dB", 28, (24 - 1.6) / 48, 0.5)
    printed_rule(s, x0 + 12, x0 + w - 12, 488)
    label(s, cx, 508, "Level")
    level_meter(s, x0 + 10, 516, w - 20, [("IN", -9.5), ("OUT", -12.0)])
    # --- the scope
    x0, w = 554, 422
    module(s, x0, MY, w, MH, "What a tone becomes")
    s.rect(x0 + 10, 108, w - 20, 478, 5, fill=BEZEL)
    s.rect(x0 + 15, 113, w - 30, 468, 3, fill=SCOPE)
    s.line(x0 + 18, 114, x0 + w - 18, 114, "#ffffff", 0.8, op=0.08)
    if GLOW:
        s.rect(x0 + 15, 113, w - 30, 468, 3, fill=GOLD_D, op=0.05)
    legend(s, 583, 134, [("dash", GHOST, "In (G3)"), ("line", ORCH, "Carrier"), ("line", GOLD_D, "Out"),
                         ("band", ORCH, "LFO swing ±5 st")])
    px, pw = 595, 352
    yb = mirror_linear(s, px, 148, pw, 210)
    carrier_chip(s, px + pw * CARRIER / 2000, 148, "c = 660 Hz")  # the caption's c; the note is in the module
    s.text(px + pw / 2, yb + 35, "A partial at f comes out at c − f and c + f", 11, S_INK, SANS, 400, "middle")
    s.line(x0 + 26, yb + 50, x0 + w - 26, yb + 50, GRAT_HI, 1)
    ry = yb + 62
    yy = product_rows(s, 583, ry, 362, 36, 10)
    xe, xs = 945, 945 - (362 - 90) * 10 / 12
    s.text(xe, yy + 23, "10 ms", 11, AXIS, MONO, 400, "end")
    s.line(xs, yy + 8, xe, yy + 8, AXIS, 1)
    s.line(xs, yy + 4, xs, yy + 12, AXIS, 1)
    s.line(xe, yy + 4, xe, yy + 12, AXIS, 1)
    return s



# ------------------------------------------------------------------ B
def legend_box(s, x, y, w, h, title):
    """Plate::Legend: a printed line box, its title broken into the top edge."""
    tw = len(title) * 7.6 + 14
    s.path(f"M{x + 10},{y} L{x},{y} L{x},{y + h} L{x + w},{y + h} L{x + w},{y} L{x + 10 + tw},{y}",
           stroke=LEGEND, sw=1)
    s.text(x + 16, y + 4, title, 11, LABEL, COND, 600, track=0.16, upper=True)


def option_b():
    use("slate")
    s = frame(UNIT, WOOD[0], theme="slate")
    s.rect(0, 38, 1000, 578, fill=wood(s))
    s.rect(14, 46, 972, 306, 5, fill=BEZEL)
    s.rect(19, 51, 962, 296, 3, fill=SCOPE)
    legend(s, 34, 72, [("dash", GHOST, "In (G3)"), ("line", ORCH, "Carrier"), ("line", GOLD_D, "Out"),
                       ("band", ORCH, "LFO swing")])
    s.text(966, 72, "WHAT A TONE BECOMES", 10.5, AXIS, COND, 600, "end", track=0.14)
    fmin, fmax = 50.0, 4000.0
    x, w, y, h = 40, 920, 84, 196
    X = lambda f: x + w * math.log(f / fmin) / math.log(fmax / fmin)
    yb = y + h
    hm = h * 0.66
    for f in (100, 200, 500, 1000, 2000):
        s.line(X(f), y, X(f), yb, GRAT, 1)
    lo, hi = CARRIER * 2 ** (-SWING_ST / 12), CARRIER * 2 ** (SWING_ST / 12)
    s.rect(X(lo), y, X(hi) - X(lo), h, 0, fill=ORCH, op=0.10)
    for f, a in zip(PARTIALS, AMPS):
        s.line(X(f), yb, X(f), yb - hm * a, GHOST, 1.4, op=0.85, dash="3 2")
        s.circle(X(f), yb - hm * a, 2.2, fill=GHOST)
    s.line(X(CARRIER), y + 20, X(CARRIER), yb, ORCH, 1.6)
    sb = sidebands()
    for k in range(2):  # arcs pair the first two: c − f and c + f, stem top to stem top
        (fl, a, _, _), (fu, _, _, _) = sb[2 * k], sb[2 * k + 1]
        xa, xb = X(fl), X(fu)
        top = yb - hm * a * 0.92
        s.path(f"M{xa:.1f},{top - 5:.1f} Q{(xa + xb) / 2:.1f},{top - 46 + 12 * k:.1f} {xb:.1f},{top - 5:.1f}",
               stroke=ORCH, sw=1.1, op=0.8)
    for f, a, _, _ in sb:
        hh = hm * a * 0.92
        s.line(X(f), yb, X(f), yb - hh, GOLD_D, 2.2, cap="butt")
        s.circle(X(f), yb - hh, 3, fill=GOLD_D)
    carrier_chip(s, X(CARRIER), y - 2, "660 Hz · E5 +2 ct")
    s.line(x, yb, x + w, yb, GRAT_HI, 1.2)
    lit = {76: ORCH, 55: "#9aa6a8"}
    keyboard_log(s, x, yb + 6, w, 30, fmin, fmax, lit)
    for f, t_ in ((100, "100"), (200, "200"), (500, "500"), (1000, "1 k"), (2000, "2 kHz")):
        s.text(X(f), yb + 52, t_, 10, AXIS, MONO, 400, "middle")
    # the printed legend panel
    s.rect(14, 362, 972, 246, 4, fill=s.lin([(0, PANEL[0]), (1, PANEL[1])]), stroke=EDGE, sw=1)
    for sx, sy in ((24, 372), (976, 372), (24, 598), (976, 598)):
        module_screw(s, sx, sy)
    legend_box(s, 34, 384, 330, 208, "Carrier")
    ring_knob(s, 126, 492, 48, LOGF(660), LOGF(440), F_SCALE, ticks=0)
    label(s, 126, 406, "Frequency")
    value_well(s, 126, 562, 110, "660", "Hz", h=24, size=14)
    label(s, 286, 412, "Wave")
    for i, (g, wd) in enumerate((("sine", "Sine"), ("tri", "Tri"), ("square", "Square"))):
        key(s, 246, 422 + i * 40, 80, 32, i == 0, g, None, gh=10)
        s.text(330, 442 + i * 40, wd, 10, DIM, COND, 600, "start")
    s.text(286, 562 + 16, "E5 +2 ct", 12, CARR_T, MONO, 500, "middle")
    legend_box(s, 376, 384, 360, 208, "LFO")
    knob_cell(s, 432, 400, "Swing", "±5.0", "st", 26, 5 / 24)
    knob_cell(s, 532, 400, "Rate", "0.50", "Hz", 26, 0.466, 0.4661)
    label(s, 660, 412, "Clock")
    rocker(s, 606, 422, 108, 26, ["Free", "Sync"], 0)
    label(s, 660, 476, "Shape")
    for i, g in enumerate(SHAPES):
        key(s, 594 + (i % 3) * 46, 486 + (i // 3) * 32, 40, 26, i == 0, g, None, gh=10)
    legend_box(s, 748, 384, 228, 208, "Output")
    knob_cell(s, 790, 400, "Stereo", "90", "°", 22, 0.5, well_w=58)
    knob_cell(s, 862, 400, "Mix", "70", "%", 30, 0.7, well_w=64)
    knob_cell(s, 936, 400, "Output", "−1.6", "dB", 22, (24 - 1.6) / 48, 0.5, well_w=62)
    return s


# ------------------------------------------------------------------ contrast, words, main
def pairs():
    panel = PANEL[0]
    return [
        ("module name / label on panel", LABEL, panel, "text"), ("label, lower panel", LABEL, PANEL[1], "text"),
        ("dim word on panel", DIM, PANEL[1], "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("note (carrier ink) on panel", CARR_T, panel, "text"),
        ("rocker word, lit", ACC_T, mix(KEY[1], "#000000", ROCK_D), "text"),
        ("rocker word, other", KEY_INK, KEY[1], "text"), ("key word, chosen", ON_INK, ACC, "text"),
        ("key word, other", KEY_INK, KEY[1], "text"), ("scale number on panel", SCALE, PANEL[0], "text"),
        ("value arc on panel", ACC, panel, "ui"), ("arc against its track", ACC, TRACK, "ui"),
        ("scale tick on panel", SCALE, PANEL[1], "ui"), ("printed rule", LEGEND, PANEL[1], "ui"),
        ("knob edge on panel", RING[1] if THEME != "paper" else KNOB_EDGE, panel, "ui"), ("pointer notch on the ring", "#1b140c", RING[1], "ui"),
        ("glyph on key", KEY_INK, KEY[0], "ui"), ("track on panel", TRACK, panel, "decor"),
        ("scope text", S_INK, SCOPE, "text"), ("scope axis", AXIS, SCOPE, "text"),
        ("carrier chip text", "#f3d6f3", "#2a1d2a", "text"),
        ("sideband (gold)", GOLD_D, SCOPE, "ui"), ("carrier line", ORCH, SCOPE, "ui"),
        ("input ghost", mix(SCOPE, GHOST, 0.85), SCOPE, "ui"),
        ("swing band edge", mix(SCOPE, ORCH, 0.45), SCOPE, "decor"),
        ("meter word", S_INK, SCOPE, "text"), ("meter scale on panel", SCALE, PANEL[1], "text"),
        ("lit LED in window", GOLD_D, SCOPE, "ui"),
        ("rail on wood", RAIL[1], WOOD[0], "decor"), ("panel on wood", PANEL[0], WOOD[0], "decor"),
    ]


# The passes towards 10 (the owner, 20/12: «buscamos un 10»). Lenses 1–5: C composition,
# P personality, K controls, D display, L legibility and space; score = sum / 2.5.
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0, changed=["the approved A as first drawn"],
         still=["a printed maker's plate fills the Output module's foot",
                "shape keys small (40 x 26)", "Night is Slate a step darker, nothing of its own",
                "module panels flat; the carrier's note spaced loosely",
                "200 % crops cut words at their edges"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["an IN/OUT level meter in a small dark window replaces the maker's plate",
                  "shape keys 42 x 30", "the carrier's note centred under its readout",
                  "brushed module panels",
                  "Night of its own: darker walnut and panels, deeper shadows, phosphor bloom on the "
                  "sidebands, the carrier and the three traces",
                  "legend says the input (G3) and the swing (±5 st)"],
         still=["the brushing is too strong: it reads as grain behind the labels",
                "the walnut shows only as thin edges"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["brushing at half strength", "the case's walnut cheeks widened (modules inset 24 px)",
                  "200 % crops reframed on module edges"],
         still=["× and = float between the product rows' labels"]),
    dict(n=4, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the product reads down the rows as a formula: IN, × CARRIER, = OUT (Spanish fits)"],
         still=["L: axis, scale and meter numbers are 9.5–10 px (the house minimum) — fine at 200 %, "
                "small at 100 %",
                "the dry share (Mix 70 %) is not drawn in the mirror; drawing it beside the input ghost "
                "would confuse more than it tells",
                "the level meter needs the unit's in/out level from the engine (new telemetry for Anulus)",
                "Night's bloom is an SVG blur here; the kit must draw it with its glow rings and be diffed"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word, number and unit at 11 px or more (labels, key and rocker words, knob scales, "
                  "well units, scope axis, ±196 chips, carrier chip, legend, product rows, caption, 10 ms, "
                  "meter names and dB marks); module names stay 11.5 px",
                  "the level window grows to 44 px with 18 px rows and the Output module moves up 8 px to "
                  "hold it; the product rows' label slot widens to 90 px so PORTADORA fits",
                  "legends spaced by the real font's widths (even gaps); Spanish measured with each "
                  "string's own tracking — no misfit"],
         still=["nothing on the board I would change; for the kit: the meter needs Anulus's in/out level "
                "as new telemetry, and Night's bloom must be drawn with the kit's glow rings and diffed"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["measured (measure2): covered data 4 → none in all three themes — the carrier chip, the "
                  "−196/+196 chips and their boxes lay over the LFO swing tint; the swing is now a range bar "
                  "on the base line under the carrier, the ±196 numbers sit unboxed either side of the "
                  "carrier line, and the chip reads «c = 660 Hz» (the caption's c; the note stays in the "
                  "Carrier module, so the scope no longer repeats it)",
                  "knobs: every knob ≥ 48 px visible (Frequency 116 and Mix 92 the two heroes); the only "
                  "disc under 36 px is the LFO's lamp (23 px), a lamp, not a knob",
                  "density: densest window 24 items at (420,378) against a median of 6.5 — 9 of them are the "
                  "meter's unlit LED segments; the real 15 are Output's knob and readout, the level meter "
                  "and its scale: earned"],
         still=["nothing on the board I would change; for the kit: the meter needs Anulus's in/out level "
                "as new telemetry, and Night's bloom must be drawn with the kit's glow rings and diffed"]),
]


SPANISH = [  # (the board's word, its Spanish string, px size, condensed?, slot width)
    ("Carrier", "PORTADORA", 11.5, 200), ("Frequency", "FRECUENCIA", 11, 200), ("Wave", "ONDA", 11, 200),
    ("Sine", "Seno", 11, 56, 0.04), ("Tri", "Triangular", 11, 56, 0.04), ("Square", "Cuadrada", 11, 56, 0.04),
    ("Stereo phase", "FASE ESTÉREO", 11, 200), ("LFO", "LFO", 11.5, 80), ("Rate", "VELOCIDAD", 11, 140),
    ("Clock", "SINCRONÍA", 11, 140), ("Free", "LIBRE", 11, 58, 0.08), ("Sync", "AL TEMPO", 11, 58, 0.08),
    ("Shape", "FORMA", 11, 140), ("Swing", "VAIVÉN", 11, 140), ("Output", "SALIDA", 11.5, 130),
    ("Mix", "MEZCLA", 11, 130), ("What a tone becomes", "EN QUÉ SE CONVIERTE UN TONO", 11.5, 410),
    ("In / Carrier / Out / LFO swing", "Entrada (G3)  Portadora  Salida  Vaivén ±5 st", 11, 362),
    ("Carrier (product row)", "PORTADORA", 11, 72, 0.1), ("Level", "NIVEL", 11, 126),
]


def spanish_fit():
    """Measures each Spanish word as the board sets it (condensed semibold, tracked); returns
    the misfits."""
    from PIL import ImageFont
    bad = []
    for en, es, size, slot, *tr in SPANISH:  # tracking as set (labels 0.12 unless given)
        f = ImageFont.truetype(str(common2.FONT / "IBMPlexSansCondensed-SemiBold.ttf"), round(size * 4))
        wpx = f.getlength(es) / 4 + (tr[0] if tr else 0.12) * size * len(es)
        if wpx > slot:
            bad.append((en, es, round(wpx), slot))
    return bad


TEXT = dict(
    hoy_es="Otra vez «dos ciclos de LFO» (la silueta de toda la familia de modulación) y, al lado, en qué se "
           "convierte un tono, sin escala clara; abajo tres tarjetas con perillas pequeñas. Nada recuerda al "
           "módulo de un sintetizador modular que su piel de nogal sugiere.",
    piel_es="Se conserva: caja de nogal, osciloscopio de laboratorio con las bandas en oro y la portadora en "
            "orquídea, su perilla de anillo (un toro con la cara por el agujero), basculantes, leyenda impresa, "
            "tornillos; mayúsculas condensadas y cifras mono.",
    A_es="Una caja de modular de nogal con rieles y cuatro módulos altos: PORTADORA (el anillo grande de "
         "Frecuencia con escala impresa 1 Hz…5 kHz, su nota «E5 +2 ct», la onda en tres teclas y la fase "
         "estéreo), LFO (Velocidad con una lámpara que late, Libre/Al tempo en basculante, las seis formas, "
         "Vaivén), SALIDA (Mezcla como segundo protagonista, Salida) y el osciloscopio: «en qué se convierte un "
         "tono» en un eje lineal, donde el espejo es exacto (cada parcial f sale en c − f y c + f, con la cota "
         "−196 | +196), el vaivén del LFO como una barra en la base, bajo la portadora; debajo el producto mismo: "
         "entrada × portadora = salida. Sin «dos ciclos de LFO».",
    B_es="El espejo en un eje logarítmico a todo el ancho, con un teclado debajo (la tecla de la portadora "
         "encendida) y arcos que emparejan cada banda; abajo un panel de leyenda impresa con el anillo grande y "
         "el resto en fila.",
    why_es="A le da a Anulus una silueta que ninguna otra unidad tiene (un módulo de modular) y explica el "
           "anillo en dos imágenes exactas: el espejo y la multiplicación. B es más clara de lejos pero vuelve a "
           "la composición de la casa (pantalla arriba, fila abajo).",
    fault_en="Two LFO cycles again (the modulation family's silhouette) and a partials view without a scale; "
             "small knobs in three cards.",
    A_en="«Module»: a walnut modular case with rails — Carrier (hero ring Frequency with its note, the wave, "
         "stereo phase), LFO (Rate with a beating lamp, clock rocker, shapes, Swing), Output (Mix hero) — beside "
         "a lab scope: the mirror on a linear axis (f → c − f, c + f, exact), the swing as a bar on the base line, and in × "
         "carrier = out.",
    B_en="«Mirror»: the mirror on a log axis across the width over a keyboard (the carrier's key lit), arcs "
         "pairing the sidebands; a printed legend panel below.",
    why_en="A silhouette no other unit has, and two exact pictures of what a ring modulator does; B is the "
           "house layout again.",
)


def main():
    save(option_a("slate"), UNIT, "A")
    if not (common2.OUT / f"{UNIT}-B.png").exists():
        save(option_b(), UNIT, "B")
    save(option_a("paper"), UNIT, "A-paper")
    save(option_a("night"), UNIT, "A-night")
    use("slate")
    common2.standard_sheets(
        UNIT, NAME_ES, PICK, None, DIRS,
        details=[("slate", (20, 66, 406, 352), "Slate: Portadora y LFO"),
                 ("slate", (554, 104, 978, 412), "Slate: el espejo"),
                 ("paper", (20, 326, 554, 600), "Paper: abajo de los módulos"),
                 ("night", (554, 104, 978, 592), "Night: el osciloscopio con su brillo")],
        note="Misma ventana (1000 × 640) y mismo marco real (cabecera y pie); solo se redibuja el cuerpo. "
             "A en Paper y Night: las pantallas siguen oscuras.")
    for th in common2.THEMES:
        use(th)
        for what, ink, ground, kind in pairs():
            c = contrast(ink, ground)
            need = {"text": 4.5, "ui": 3.0, "decor": 0}[kind]
            if c < need:
                print(f"  LOW {th} {what}: {c:.2f}")
    use("slate")
    print("Spanish misfits:", spanish_fit())


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "try":
        for th in sys.argv[2:] or ["slate"]:
            if th == "b":
                print(save(option_b(), UNIT, "B"))
            else:
                print(save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}"))
    else:
        main()
