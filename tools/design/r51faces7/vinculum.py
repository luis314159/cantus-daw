"""Vinculum (the VCA bus compressor, 1340 × 900) — round 51 faces, seventh batch (design only).

Its skin kept (kit/skin/side_fxb.rs VINCULUM «Console», kit/skin/racks.rs CHARCOAL): a charcoal
anodised faceplate screwed into a rack (its ears and slots, button-head screws), engraved
legend, faceted jewel lamps, two needle meters on cream with a yellow lamp, the window on the
model's gain element (the VCA board), a vacuum-fluorescent screen (Display::Vfd) in yellow-green
with the reduction in signal red, skirted stepped knobs (KnobShape::Skirted), bat toggles.

A «Consola» (pick): the whole window is the unit, nothing in a strip under it. The meter
    bridge across the top — the reduction's VU, the screen (the transfer at the settings by
    the VCA's own law with the signal on it, the reduction over eight seconds), the output's
    VU; under it one engraved row of the controls as a console bus compressor has them —
    Model, **Threshold the hero**, Ratio, Attack, Release, Make-up — with their positions
    engraved; at the foot the gain element's window beside the side chain and the output.
    Today's lower strip (Threshold at 28 px) is gone into the faceplate.
B «Placa»: the board is the face — the controls as pots on the green board with silkscreen
    names, the two meters stacked at the right, the screen across the foot.

The state is today's shot (preset «Glue»): VCA, Threshold −18.0 dB, Ratio 4:1, Attack 30 ms,
Release Auto (its lamp lit), Make-up +2.0 dB, key «Its own input», High-pass off, Mix 100 %,
Output −1.5 dB; External key off; the reduction now 1.2 dB, the ratio now 4.0:1.
Parameters from cantus-core/src/fx/vinculum.rs; the law from cantus-dsp vinculum_law.rs
(vca_gr_db, a 3 dB knee, VCA_KNEE_DB).
"""
import math
import random

from common7 import frame, standard_sheets, data_open, data_close, tw as _tw
import common7 as _c7


def tw(text, *a, **k):
    return _tw(T(text), *a, **k)
from svgkit import MONO, SANS, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "vinculum"
NAME_ES = "Vinculum (compresor de bus)"
DIRS = {"A": "«Consola»", "B": "«Placa»"}
PICK = "A"
W, H = 1340, 900
TOP, BOT = 38, 876


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c7.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The faceplate is the unit's object: charcoal anodised in every theme (racks::CHARCOAL), as
# today; the theme dresses the rack round it. Its colourway «Broadcast» is the light plate.
FACE_TOP, FACE, FACE_FOOT = "#474d55", "#2c3036", "#17191d"
GRAIN, F_EDGE, LEGEND, CUT = "#6d757f", "#8c96a1", "#e9e3d6", "#0b0d10"
LEG_DIM = "#c3bcae"
VU_FACE, VU_INK, VU_RED = "#e4e3a8", "#1f1d16", "#c4322b"
VU_RED_T = "#a8241e"     # the red figures, 4.5:1 on the cream
VFD, VFD_HI, VFD_GRID = "#16170a", "#22240f", "#34361a"
VFD_INK, VFD_DIM, YEL, RED = "#f3f6a6", "#c9cc7c", "#e6ea5c", "#ff6a5a"
ACC = "#e3e85c"         # the skin's accent (64°) on the plate: arcs, the threshold
WELL, WELL_EDGE = "#0d0f12", "#000000"
SKIRT, CAP = "#1a1d21", ("#f4f5f6", "#aab0b7", "#5d646d")

THEMES = {
    "slate": dict(GLOW=0, CASE=("#2b333e", "#1f252e"), RAIL="#0b0c0e", HOLE="#202328"),
    "paper": dict(GLOW=0, CASE=("#cfd9e5", "#bccad9"), RAIL="#2d3137", HOLE="#4a4f57"),
    "night": dict(GLOW=2.2, CASE=("#1c2b44", "#132036"), RAIL="#07090c", HOLE="#191c22"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
MODEL, THR, RATIO_I, ATT_I, REL_I, MAKEUP = 0, -18.0, 1, 5, 4, 2.0
HPF, MIX, OUT, EXT_KEY = 20.0, 1.0, -1.5, False
RATIOS = [2.0, 4.0, 10.0]
ATTACKS = ["0.1", "0.3", "1", "3", "10", "30"]
RELEASES = ["0.1", "0.3", "0.6", "1.2", "AUTO"]
MODELS = ["VCA", "OPTO", "VARI-MU"]
KNEE = 3.0
GR_NOW, RATIO_NOW = 1.2, 4.0


def vca_gr(x, t=THR, r=RATIOS[RATIO_I], w=KNEE):
    """cantus-dsp vinculum_law::vca_gr_db: below the knee nothing, a quadratic knee of width
    w, then (x − t)(1 − 1/r)."""
    d = x - t
    if 2 * d < -w:
        return 0.0
    if 2 * abs(d) <= w:
        return (1 - 1 / r) * (d + w / 2) ** 2 / (2 * w)
    return d * (1 - 1 / r)


def transfer(x):
    """vinculum_screen.rs transfer: the reduction, the make-up and the mix, the output."""
    gr = vca_gr(x)
    g = (1 - MIX) + MIX * 10 ** ((MAKEUP - gr) / 20)
    return x + 20 * math.log10(max(g, 1e-6)) + OUT


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def lnorm(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# ------------------------------------------------------------------ parts
def rack(s):
    """The rack round the unit: the theme's case, the rails with their square holes."""
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))
    for x in (0, W - 18):
        s.rect(x, TOP, 18, BOT - TOP, 0, fill=RAIL)
        for y in range(TOP + 22, BOT - 10, 44):
            s.rect(x + 5, y, 8, 8, 1, fill=HOLE)


def faceplate(s, x, y, w, h):
    """Anodised charcoal with a fine brushed grain, a lit top edge and its ears' slots."""
    s.rect(x, y + 3, w, h, 4, fill="#000", op=0.55)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, FACE_TOP), (0.08, FACE), (0.92, FACE), (1, FACE_FOOT)]))
    rnd = random.Random(4)
    for i in range(160):
        yy = y + 4 + rnd.random() * (h - 8)
        s.line(x + 4, yy, x + w - 4, yy, GRAIN, 0.5, op=0.05 + rnd.random() * 0.05)
    s.line(x + 4, y + 1, x + w - 4, y + 1, F_EDGE, 1, op=0.5)
    for ex in (x + 14, x + w - 14):
        for ey in (y + 120, y + h - 120):
            s.rect(ex - 6, ey - 12, 12, 24, 6, fill=CUT)
            hexscrew(s, ex, ey)


def hexscrew(s, x, y, r=7):
    """A button-head hex screw on its nylon washer."""
    s.circle(x, y, r + 2, fill="#d9d6cf", op=0.9)
    s.circle(x, y, r, fill=s.rad([(0, "#c9ced4"), (1, "#5b6168")], cx=0.35, cy=0.3))
    pts = [pt(x, y, r * 0.42, math.pi / 6 + k * math.pi / 3) for k in range(6)]
    s.poly(pts, fill="#1d2024", closed=True)


def engr(s, x, y, text, size=12, fill=None, anchor="start", track=0.10, weight=600):
    """Engraved, paint-filled: condensed capitals (the skin's lettering)."""
    s.text(x, y, text.upper(), size, fill or LEGEND, COND, weight, anchor, track=track)


def engr_w(text, size=12, track=0.10, weight=600):
    return tw(text.upper(), size, COND, weight, track)


def jewel(s, x, y, on, hue):
    """A faceted jewel lamp in its bezel."""
    s.circle(x, y, 11, fill=s.rad([(0, "#9aa1a8"), (1, "#2a2e33")]), stroke="#000", sw=0.8)
    if on:
        if GLOW:
            s.circle(x, y, 22, fill=s.rad([(0, hue, 0.45), (1, hue, 0)]))
        s.circle(x, y, 14, fill=s.rad([(0, hue, 0.35), (1, hue, 0)]))
        s.circle(x, y, 7.5, fill=s.rad([(0, "#ffffff"), (0.45, hue), (1, mix(hue, "#000000", 0.35))], cx=0.4, cy=0.35))
    else:
        s.circle(x, y, 7.5, fill=s.rad([(0, mix(hue, "#ffffff", 0.15)), (1, mix(hue, "#000000", 0.75))], cx=0.4,
                                         cy=0.35))
    for k in range(6):
        a = k * math.pi / 3
        s.line(x, y, *pt(x, y, 7, a), "#ffffff", 0.5, op=0.25)


def window(s, x, y, w, h, r=6):
    """A window cut into the plate: its bevel, dark lip and the shadow under the top edge."""
    s.rect(x - 4, y - 4, w + 8, h + 8, r + 3, fill=s.lin([(0, "#0c0e10"), (1, "#5b626b")]))
    s.rect(x - 1, y - 1, w + 2, h + 2, r + 1, fill=CUT)


def vwell(s, cx, y, w, value, unit="", size=12.5, h=22):
    need = tw(value, size, MONO, 500) + (tw(unit, 11, SANS, 500) + 3 if unit else 0) + 18
    w = max(w, need)
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, "#f4f6f8", MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, LEG_DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, "#f4f6f8", MONO, 500, "middle")


def skirted(s, cx, cy, r, v, default=None, arc_on=True, a=None):
    """KnobShape::Skirted: a dark knurled skirt with a lit rim under a silver cap, the index on
    the cap; for a continuous control the value's arc from the default and the default's notch."""
    if arc_on and default is not None and abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 3, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    if default is not None and 1e-3 < default < 1 - 1e-3:
        q = ang(default)
        s.line(*pt(cx, cy, r + 4, q), *pt(cx, cy, r + 10, q), LEGEND, 2, cap="butt")
    s.circle(cx, cy + 2, r, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.18)), (1, mix(SKIRT, "#000000", 0.4))]))
    n = int(r * 1.6)
    for i in range(n):
        q = 2 * math.pi * i / n
        s.line(*pt(cx, cy, r * 0.78, q), *pt(cx, cy, r - 0.8, q), mix(SKIRT, "#ffffff", 0.14), 0.7, op=0.8)
    s.circle(cx, cy, r - 0.6, fill="none", stroke="#8a929c", sw=1.3)
    cr = r * 0.66
    hi, mid, lo = CAP
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, hi), (0.55, mid), (1, lo)], cx=0.38, cy=0.3, r=0.85))
    for k in range(int(cr * 1.2)):
        b = 2 * math.pi * k / int(cr * 1.2)
        s.line(*pt(cx, cy, cr * 0.25, b), *pt(cx, cy, cr * 0.9, b), "#ffffff", 0.4, op=0.18)
    a = ang(v) if a is None else a
    s.line(*pt(cx, cy, cr * 0.1, a), *pt(cx, cy, r - 1.5, a), "#111317", max(2.0, r * 0.08))


def stepped(s, cx, cy, r, labels, i, spread=None, size=11):
    """A stepped control: its positions engraved round it, the chosen one lit."""
    n = len(labels)
    spread = spread or (240 if n > 3 else 120)
    a0 = -90 - spread / 2
    angles = [math.radians(a0 + spread * k / (n - 1)) for k in range(n)]
    for k, (lab, a) in enumerate(zip(labels, angles)):
        s.line(*pt(cx, cy, r + 5, a), *pt(cx, cy, r + 10, a), LEGEND if k == i else LEG_DIM, 1.4 if k == i else 1)
        lx, ly = pt(cx, cy, r + 14 + engr_w(lab, size) * 0.5 * abs(math.cos(a)) + 4 * abs(math.sin(a)), a)
        engr(s, lx, ly + size * 0.36, lab, size, LEGEND if k == i else LEG_DIM, "middle", track=0.04,
             weight=600 if k == i else 500)
    skirted(s, cx, cy, r, 0.0, a=angles[i])


# ------------------------------------------------------------------ the meters and the screen
def vu(s, x, y, w, h, kind):
    """A needle meter on cream with its lamp (meter.rs): the reduction's (20 … 0 dB, red to 10,
    the peak held) or the output's (40 … 0 dBFS, red past −3)."""
    window(s, x, y, w, h)
    s.rect(x, y, w, h, 6, fill=s.rad([(0, "#fbf8c6"), (1, VU_FACE)], cx=0.5, cy=0.85, r=0.8))
    s.rect(x + 1, y + 1, w - 2, h * 0.45, 5, fill=s.lin([(0, "#ffffff", 0.22), (1, "#ffffff", 0)]))
    cx, cy = x + w / 2, y + h * 0.92
    R = w * 0.44
    a0, a1 = math.radians(-150), math.radians(-30)

    def at(p):
        return a0 + (a1 - a0) * p
    if kind == "gr":
        marks = [20, 15, 10, 6, 4, 3, 2, 1, 0]
        pos = lambda g: 1 - (g / 20) ** 0.6
        red = (pos(20), pos(10))
        needle, hold = pos(GR_NOW), pos(4)
        label, unit = "Gain reduction", "dB"
    else:
        marks = [40, 30, 20, 12, 6, 3, 0]
        pos = lambda v: 1 - (v / 40) ** 0.6
        red = (pos(3), pos(0))
        needle, hold = pos(14.2), None
        label, unit = "Output", "dBFS"
    s.path(arc(cx, cy, R, at(0), at(1)), stroke=VU_INK, sw=1.4)
    s.path(arc(cx, cy, R + 3, at(red[0]), at(red[1])), stroke=VU_RED, sw=5)
    for m in marks:
        a = at(pos(m))
        s.line(*pt(cx, cy, R - 1, a), *pt(cx, cy, R + 10, a), VU_INK, 1.4)
        tx, ty = pt(cx, cy, R + 24, a)
        s.text(tx, ty + 4, str(m), 12, VU_RED_T if (kind == "gr" and m >= 10) or (kind != "gr" and m <= 3) else VU_INK,
               MONO, 500, "middle")
    for k in range(40):
        p = k / 39
        a = at(p)
        s.line(*pt(cx, cy, R - 1, a), *pt(cx, cy, R + 5, a), VU_INK, 0.7, op=0.6)
    if hold is not None:
        hx, hy = pt(cx, cy, R - 6, at(hold))
        s.poly([(hx, hy + 2), (hx - 4, hy - 6), (hx + 4, hy - 6)], fill=VU_RED, closed=True)
    # the foot's dark band with the meter's name
    s.path(f"M{x},{y + h} L{x},{y + h - 34} Q{cx},{y + h - 62} {x + w},{y + h - 34} L{x + w},{y + h} Z",
           fill="#1e1f22")
    lw, uw = tw(label.upper(), 11.5, COND, 600, 0.08), tw(unit, 11.5, COND, 500)
    lx = cx - (lw + 5 + uw) / 2
    s.text(lx, y + h - 12, label.upper(), 11.5, LEGEND, COND, 600, track=0.08)
    s.text(lx + lw + 5, y + h - 12, unit, 11.5, LEG_DIM, COND, 500)
    data_open(s)
    a = at(needle)
    s.line(*pt(cx, cy, R * 0.45, a), *pt(cx, cy, R + 6, a), "#15140f", 1.6)  # its foot hidden under the band
    data_close(s)


def history():
    """Eight seconds of a glued bus at 120 bpm: input and output peaks, the reduction (dB)."""
    rnd = random.Random(8)
    out = []
    for i in range(400):
        t = 8.0 * i / 399
        ph = (t * 2) % 1.0
        hit = math.exp(-ph * 9)
        inp = -24 + 12 * hit + rnd.uniform(-3, 3) - (2 if int(t * 2) % 4 == 3 else 0)
        gr = max(0.0, vca_gr(inp + 4) * 0.55 + 0.4) if hit > 0.1 else 0.3 + 0.5 * hit
        outp = inp - gr + MAKEUP + OUT
        out.append((t, inp, outp, gr))
    return out


def screen(s, x, y, w, h, ro=None):
    """The VFD (vinculum_screen.rs): the static transfer at the settings with the signal on it
    and the reduction large; the reduction over the last eight seconds over the levels."""
    window(s, x, y, w, h)
    s.rect(x, y, w, h, 6, fill=s.rad([(0, VFD_HI), (1, VFD)], cx=0.4, cy=0.3, r=0.9))
    s.rect(x + 2, y + 2, w * 0.4, h - 4, 5, fill=s.lin([(0, "#ffffff", 0.04), (1, "#ffffff", 0)], x2=1, y2=0.3))
    # the transfer
    tx0, ty0, side = x + 40, y + 24, h - 58
    tx1, ty1 = tx0 + side, ty0 + side

    def mx(db):
        return tx0 + side * (db + 48) / 48

    def my(db):
        return ty1 - side * (db + 48) / 48
    for d in (-48, -36, -24, -12, 0):
        s.line(mx(d), ty0, mx(d), ty1, VFD_GRID, 0.8)
        s.line(tx0, my(d), tx1, my(d), VFD_GRID, 0.8)
        s.text(mx(d), ty1 + 15, "0" if d == 0 else f"−{-d}", 11, VFD_DIM, MONO, 500, "middle")
        s.text(tx0 - 5, my(d) + 4, "0" if d == 0 else f"−{-d}", 11, VFD_DIM, MONO, 500, "end")
    s.line(mx(-48), my(-48), mx(0), my(0), VFD_DIM, 0.9, dash="3 3")
    xin = -16.4
    data_open(s)
    pts = []
    for i in range(97):
        xi = -48 + 48 * i / 96
        pts.append((mx(xi), my(max(-48, min(0, transfer(xi))))))
    if GLOW:
        s.poly(pts, stroke=YEL, sw=6, op=0.15)
    s.poly(pts, stroke=YEL, sw=2)
    px, py = mx(xin), my(transfer(xin))
    s.line(px, py, px, ty1, RED, 0.9, dash="2 2")
    s.line(tx0, py, px, py, RED, 0.9, dash="2 2")
    data_close(s)
    s.circle(px, py, 4.2, fill=RED)
    ttx = mx(THR)
    s.poly([(ttx, ty1 - 2), (ttx - 5, ty1 - 10), (ttx + 5, ty1 - 10)], fill=YEL, closed=True)
    s.text(tx0 + 8, ty0 + 14, "REDUCTION", 11, VFD_DIM, COND, 600, track=0.06)
    s.text(tx0 + 8, ty0 + 38, f"{GR_NOW:.1f}", 22, RED, MONO, 500)
    s.text(tx0 + 8 + tw(f"{GR_NOW:.1f}", 22, MONO, 500) + 4, ty0 + 38, "dB", 12, RED, SANS, 500)
    rx, ry = ro if ro else (tx0 + 8, ty0 + 58)
    s.text(rx, ry, f"RATIO NOW  {RATIO_NOW:.1f}:1", 11, VFD_INK, COND, 600, track=0.04)
    s.text(rx, ry + 16, f"THRESHOLD  {THR:.1f} dB".replace("-", "−"), 11, VFD_INK, COND, 600, track=0.04)
    # the history
    hx0, hx1 = tx1 + 52, x + w - 34
    hy0, hy1 = ty0 + 30, ty1

    def hxp(t):
        return hx0 + (hx1 - hx0) * t / 8.0

    def lvy(db):  # levels, −48 … 0
        return hy1 - (hy1 - hy0) * (db + 48) / 48

    def gry(g):   # the reduction hangs from the top, 0 … 18
        return hy0 + (hy1 - hy0) * 0.55 * g / 18
    for d in (-12, -24, -36, -48):
        s.line(hx0, lvy(d), hx1, lvy(d), VFD_GRID, 0.7)
        s.text(hx0 - 5, lvy(d) + 4, f"−{-d}", 11, VFD_DIM, MONO, 500, "end")
    for g in (6, 12, 18):
        s.text(hx1 + 5, gry(g) + 4, str(g), 11, RED, MONO, 500)
    for t, lab in ((2, "−6 s"), (4, "−4 s"), (6, "−2 s")):
        s.text(hxp(t), ty1 + 15, lab, 11, VFD_DIM, MONO, 500, "middle")
    for lab, col, dx, dyy in (("Gain reduction", RED, 0, 0), ("Output", YEL, 0, 15), ("Input", VFD_DIM, 90, 15)):
        s.line(hx0 + dx, ty0 - 2 + dyy, hx0 + dx + 12, ty0 - 2 + dyy, col, 2)
        s.text(hx0 + dx + 16, ty0 + 2 + dyy, lab.upper(), 11, VFD_INK, COND, 600, track=0.04)
    hist = history()
    data_open(s)
    s.poly([(hxp(t), lvy(max(-48, i))) for t, i, o, g in hist], stroke=VFD_DIM, sw=0.9, op=0.8)
    s.poly([(hxp(t), lvy(max(-48, o))) for t, i, o, g in hist], stroke=YEL, sw=1.3)
    grp = [(hxp(t), gry(g)) for t, i, o, g in hist]
    s.poly(grp + [(hx1, hy0), (hx0, hy0)], fill=RED, op=0.3, closed=True)
    s.poly(grp, stroke=RED, sw=1.4)
    data_close(s)


# ------------------------------------------------------------------ the gain element
def board(s, x, y, w, h, scale=1.0, parts=True):
    """The window on the model's gain element (vinculum_face.rs): for the VCA, its board — the
    chip, the copper, resistors, two trimmers and a preset — a picture, nothing to press."""
    window(s, x, y, w, h)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, "#2a5a41"), (1, "#1c4330")]))
    rnd = random.Random(2)
    cu = "#b07a3a"
    cx, cy = x + w * 0.5, y + h * 0.48
    cw, ch = 70 * scale, 92 * scale
    for k in range(9):
        yy = y + 12 + rnd.random() * (h - 24)
        xx = x + 12 + rnd.random() * (w * 0.3)
        s.poly([(xx, yy), (xx + 40 * scale, yy), (cx - cw / 2 - 8, cy - ch / 2 + 10 + k * ch / 9)], stroke=cu, sw=1.4,
               op=0.9)
        s.circle(xx, yy, 3, fill="none", stroke=cu, sw=1.4)
    for k in range(9):
        yy = y + 12 + rnd.random() * (h - 24)
        xx = x + w - 12 - rnd.random() * (w * 0.3)
        s.poly([(xx, yy), (xx - 40 * scale, yy), (cx + cw / 2 + 8, cy - ch / 2 + 10 + k * ch / 9)], stroke=cu, sw=1.4,
               op=0.9)
        s.circle(xx, yy, 3, fill="none", stroke=cu, sw=1.4)
    s.rect(cx - cw / 2 - 6, cy - ch / 2 - 6, cw + 12, ch + 12, 2, fill="none", stroke="#d9e0d3", sw=0.8, op=0.5)
    s.rect(cx - cw / 2, cy - ch / 2, cw, ch, 3, fill="#141518")
    for k in range(8):
        for side in (-1, 1):
            s.rect(cx + side * (cw / 2 + 1) - (4 if side < 0 else 0), cy - ch / 2 + 8 + k * (ch - 16) / 7 - 1.5, 4, 3, 0,
                   fill="#c9ced4")
    engr(s, cx, cy + 4, "VCA", 12, "#e8e8e8", "middle")
    if not parts:
        for (sx, sy) in ((x + 8, y + 8), (x + w - 8, y + 8), (x + 8, y + h - 8), (x + w - 8, y + h - 8)):
            s.circle(sx, sy, 2.4, fill="#c9ced4")
        return
    for (rx, ry) in ((x + w * 0.2, y + h * 0.22), (x + w * 0.72, y + h * 0.78)):
        s.rect(rx - 22 * scale, ry - 4, 44 * scale, 8, 3, fill="#e3d3b3")
        for j in range(3):
            s.rect(rx - 12 * scale + j * 8 * scale, ry - 4, 3, 8, 0, fill=["#8a3b2b", "#2b2b2b", "#c08a2a"][j])
    for (tx, ty, rr) in ((x + w * 0.14, y + h * 0.7, 24 * scale), (x + w * 0.84, y + h * 0.24, 18 * scale)):
        s.circle(tx, ty, rr, fill=s.rad([(0, "#eef1f4"), (1, "#7c838b")]), stroke="#000", sw=0.8)
        s.line(tx - rr * 0.6, ty, tx + rr * 0.6, ty, "#3b3f45", 2)
        s.line(tx, ty - rr * 0.6, tx, ty + rr * 0.6, "#3b3f45", 2)
    s.rect(x + w * 0.62 - 14, y + h * 0.3 - 14, 28, 28, 2, fill="#4a7fd4")
    s.circle(x + w * 0.62, y + h * 0.3, 9, fill="#e8ecf2")
    s.line(x + w * 0.62 - 6, y + h * 0.3 + 4, x + w * 0.62 + 6, y + h * 0.3 - 4, "#3b3f45", 2)
    s.circle(x + w * 0.42, y + h * 0.8, 4, fill="#c0392b")
    for (sx, sy) in ((x + 8, y + 8), (x + w - 8, y + 8), (x + 8, y + h - 8), (x + w - 8, y + h - 8)):
        s.circle(sx, sy, 2.4, fill="#c9ced4")
    s.rect(x + 2, y + 2, w * 0.45, h - 4, 5, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0)], x2=1, y2=0.2))


def title(s, x, y, w, text):
    """An engraved section name with a rule to its end (Plate::Legend)."""
    engr(s, x, y, text, 12, LEGEND, track=0.12)
    x0 = x + engr_w(text, 12, 0.12) + 8
    if x0 < x + w:
        s.line(x0, y - 4, x + w, y - 4, F_EDGE, 0.8, op=0.6)


def cell(s, cx, cy, r, name, value, unit=""):
    engr(s, cx, cy + r + 32, name, 12, LEGEND, "middle", track=0.10)
    vwell(s, cx, cy + r + 40, max(70, r * 1.6), value, unit)


def cont_scale(s, cx, cy, r, labels, size=11):
    """A continuous control's printed scale: ticks every step, the numbers at their places."""
    n = 21
    for k in range(n):
        a = ang(k / (n - 1))
        big = k % 5 == 0
        s.line(*pt(cx, cy, r + 5, a), *pt(cx, cy, r + (10 if big else 7.5), a), LEG_DIM, 1.1 if big else 0.8)
    for v, lab in labels:
        a = ang(v)
        lx, ly = pt(cx, cy, r + 15 + tw(lab, size, MONO, 500) * 0.5 * abs(math.cos(a)) + 3 * abs(math.sin(a)), a)
        s.text(lx, ly + size * 0.36, lab, size, LEG_DIM, MONO, 500, "middle")


# ------------------------------------------------------------------ A «Consola»
def top_strip(s, x0, x1, y):
    """The maker's strip: the mark, the name, the model's own name, the jewel lamps."""
    s.circle(x0 + 12, y, 9, fill="none", stroke=LEGEND, sw=2)
    s.circle(x0 + 24, y, 9, fill="none", stroke=LEGEND, sw=2)
    s.text(x0 + 44, y + 9, "VINCULUM", 24, LEGEND, SANS, 500, track=0.02)
    lx = x0 + 44 + tw("VINCULUM", 24, SANS, 500, 0.02 * 24) + 16
    s.line(lx, y - 14, lx, y + 14, LEGEND, 1.2, op=0.7)
    engr(s, lx + 14, y + 5, "Console VCA bus compressor", 12, LEGEND, track=0.06)
    tx = x1
    for lab, on, hue in (("Auto release", REL_I == 4, "#46e07a"), ("External key", EXT_KEY, "#ffb030")):
        engr(s, tx, y + 5, lab, 11.5, LEGEND if on else LEG_DIM, "end", track=0.06)
        jx = tx - engr_w(lab, 11.5, 0.06) - 20
        jewel(s, jx, y, on, hue)
        tx = jx - 36


def deck(s, y):
    """The console row: Model, Threshold (the hero), Ratio, Attack, Release, Make-up."""
    cy = y + 104
    stepped(s, 140, cy, 34, MODELS, MODEL)
    cell(s, 140, cy, 34, "Model", MODELS[MODEL])
    cont_scale(s, 356, cy, 56, [(0, "−50"), (20 / 74, "−30"), (40 / 74, "−10"), (60 / 74, "+10"), (1, "+24")])
    skirted(s, 356, cy, 56, lin(THR, -50, 24), default=1.0)
    cell(s, 356, cy, 56, "Threshold", f"{THR:.1f}".replace("-", "−"), "dB")
    # Ratio, Attack and Release are the VCA's own switches (Opto and Vari-mu show theirs here)
    by = y + 14
    s.line(520, by + 6, 520, by, F_EDGE, 1, op=0.7)
    s.line(1032, by + 6, 1032, by, F_EDGE, 1, op=0.7)
    lab = "The VCA's own"
    lw = engr_w(lab, 11, 0.08)
    s.line(520, by, 776 - lw / 2 - 8, by, F_EDGE, 1, op=0.7)
    s.line(776 + lw / 2 + 8, by, 1032, by, F_EDGE, 1, op=0.7)
    engr(s, 776, by + 4, lab, 11, LEG_DIM, "middle", track=0.08)
    stepped(s, 576, cy, 34, ["2:1", "4:1", "10:1"], RATIO_I)
    cell(s, 576, cy, 34, "Ratio", "4:1")
    stepped(s, 776, cy, 34, ATTACKS, ATT_I, spread=250)
    cell(s, 776, cy, 34, "Attack", "30", "ms")
    stepped(s, 976, cy, 34, RELEASES, REL_I, spread=250)
    cell(s, 976, cy, 34, "Release", "Auto")
    cont_scale(s, 1176, cy, 42, [(0, "0"), (0.25, "6"), (0.5, "12"), (0.75, "18"), (1, "24")])
    skirted(s, 1176, cy, 42, lin(MAKEUP, 0, 24), default=0.0)
    cell(s, 1176, cy, 42, "Make-up", f"+{MAKEUP:.1f}", "dB")


def foot(s, y):
    """The gain element's window, the side chain, the output."""
    title(s, 60, y + 16, 456, "The gain element · VCA")
    board(s, 60, y + 30, 456, y + 196 - (y + 30))
    title(s, 548, y + 16, 352, "Sidechain")
    engr(s, 552, y + 62, "Key", 11.5, LEG_DIM, track=0.08)
    well(s, 552, y + 70, 200, 28, 3, ground=WELL, edge=WELL_EDGE)
    s.text(564, y + 89, "Its own input", 12.5, "#f4f6f8", SANS, 500)
    s.poly([(737, y + 81), (742, y + 87), (747, y + 81)], stroke=LEG_DIM, sw=1.6)
    skirted(s, 836, y + 92, 30, lnorm(HPF, 20, 500), default=0.0)
    cell(s, 836, y + 92, 30, "High-pass", "Off")
    title(s, 932, y + 16, 352, "Output")
    skirted(s, 1022, y + 92, 32, MIX, default=1.0)
    cell(s, 1022, y + 92, 32, "Mix", "100", "%")
    skirted(s, 1196, y + 92, 32, lin(OUT, -24, 24), default=0.5)
    cell(s, 1196, y + 92, 32, "Output", f"{OUT:.1f}".replace("-", "−"), "dB")


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[0], theme=theme)
    rack(s)
    faceplate(s, 18, 44, W - 36, 828)
    top_strip(s, 60, 1280, 80)
    vu(s, 58, 112, 318, 280, "gr")
    screen(s, 392, 112, 556, 280)
    vu(s, 964, 112, 318, 280, "out")
    s.line(56, 408, 1284, 408, F_EDGE, 0.8, op=0.5)
    deck(s, 412)
    s.line(56, 660, 1284, 660, F_EDGE, 0.8, op=0.5)
    foot(s, 664)
    return s


# ------------------------------------------------------------------ B «Placa»
def option_b():
    use("slate")
    s = frame(UNIT, CASE[0])
    rack(s)
    faceplate(s, 18, 44, W - 36, 828)
    board(s, 56, 64, 820, 548, scale=1.6, parts=False)
    silk = "#eef2ea"
    for cx, cy, r, name, val in ((170, 470, 30, "R1 · THRESHOLD", "−18.0 dB"), (360, 470, 26, "S1 · RATIO", "4:1"),
                                 (520, 470, 26, "S2 · ATTACK", "30 ms"), (680, 470, 26, "S3 · RELEASE", "Auto"),
                                 (800, 470, 26, "R2 · MAKE-UP", "+2.0 dB")):
        s.rect(cx - r - 14, cy - r - 14, 2 * r + 28, 2 * r + 60, 4, fill="none", stroke=silk, sw=1, op=0.7)
        skirted(s, cx, cy, r, 0.43 if "THRESHOLD" in name else 0.6, default=None)
        s.text(cx, cy + r + 24, name, 11, silk, COND, 600, "middle", track=0.06)
        s.text(cx, cy + r + 40, val, 11.5, silk, MONO, 500, "middle")
    vu(s, 900, 64, 384, 264, "gr")
    vu(s, 900, 348, 384, 264, "out")
    screen(s, 58, 640, 1226, 222, ro=(1000, 664))
    return s


# ------------------------------------------------------------------ contrast pairs
def pairs():
    return [
        ("legend on the plate", LEGEND, FACE, "text"), ("dim legend on the plate", LEG_DIM, FACE, "text"),
        ("value in well", "#f4f6f8", WELL, "text"), ("unit in well", LEG_DIM, WELL, "text"),
        ("threshold arc on the plate", ACC, FACE, "ui"), ("knob rim on the plate", "#8a929c", FACE, "ui"),
        ("default notch on the plate", LEGEND, FACE, "ui"), ("scale ticks on the plate", LEG_DIM, FACE, "ui"),
        ("meter figures on cream", VU_INK, VU_FACE, "text"), ("meter red figures on cream", VU_RED_T, VU_FACE, "text"),
        ("meter red zone on cream", VU_RED, VU_FACE, "ui"),
        ("needle on cream", "#15140f", VU_FACE, "ui"), ("meter name on its band", LEGEND, "#1e1f22", "text"),
        ("screen words", VFD_INK, VFD, "text"), ("screen scale", VFD_DIM, VFD, "text"),
        ("reduction on the screen", RED, VFD, "text"), ("transfer on the screen", YEL, VFD, "ui"),
        ("unity on the screen", VFD_DIM, VFD, "ui"), ("screen grid", VFD_GRID, VFD, "decor"),
        ("chip's name", "#e8e8e8", "#141518", "text"), ("rack round the plate", RAIL, CASE[0], "decor"),
    ]


TEXT = dict(
    hoy_es="Un rack con carácter: los dos vúmetros y la placa del VCA arriba, el panel del modelo con sus cuatro "
           "conmutadores en un mar vacío, la pantalla; y debajo una franja con lo más usado —Umbral, Ganancia, la "
           "clave, el paso alto, Mezcla y Salida— en perillas de 28 px.",
    piel_es="Se conserva: la placa de aluminio anodizado carbón atornillada al rack (orejas, ranuras, tornillos "
            "hexagonales), la leyenda grabada, las lámparas de joya, los dos vúmetros crema con su luz amarilla, la "
            "ventana sobre el elemento de ganancia (la placa del VCA), la pantalla fluorescente amarillo verdoso con "
            "la reducción en rojo, perillas con faldón. La placa es el objeto de la unidad y no cambia de color con "
            "el tema (como hoy); su variante «Broadcast» es la placa clara.",
    A_es="Toda la ventana es la unidad, sin franja debajo. Arriba el puente de medidores: el vúmetro de reducción, "
         "la pantalla (la curva de transferencia según la ley del VCA con la señal sobre ella y la reducción de "
         "los últimos ocho segundos) y el vúmetro de salida. Debajo una fila grabada como la de un compresor de "
         "bus de consola: Modelo, el Umbral como protagonista, Proporción, Ataque y Liberación (marcados como los "
         "propios del VCA) y Ganancia; al pie la ventana sobre el elemento de ganancia, la cadena lateral y la "
         "salida.",
    B_es="La placa es la cara: los controles como potenciómetros sobre la placa verde con sus nombres serigrafiados, "
         "los dos medidores apilados a la derecha y la pantalla a lo ancho abajo.",
    why_es="A pone el Umbral —el control con que se toca este compresor— grande en el centro de la fila, junto a "
           "sus medidores, en vez de 28 px en la franja; B es simpática pero los controles en la placa se leen como "
           "piezas, no como un panel.",
    fault_en="a rack with character, but the model's panel is four stepped knobs in an empty sea while the controls "
             "used most — Threshold, Make-up, the key, the high-pass, Mix and Output — sit in a strip under it at "
             "28 px",
    A_en="«Console»: the whole window is the unit, no strip under it — the meter bridge (the reduction's VU, the "
         "screen with the transfer at the settings by the VCA's law and the reduction over eight seconds, the "
         "output's VU); one engraved console row (Model, Threshold the hero, Ratio, Attack and Release bracketed as "
         "the VCA's own, Make-up); at the foot the gain element's window, the side chain and the output. The plate "
         "keeps its charcoal in every theme, as today (Broadcast is the light colourway)",
    B_en="«Board»: the board is the face — the controls as pots on the green board with silkscreened names, the two "
         "meters stacked at the right, the screen across the foot",
    why_en="A puts Threshold — what this compressor is played with — large in the row beside its meters instead of "
           "28 px in a strip; B is charming but the pots on the board read as parts, not as a panel",
)

PASSES = [
    dict(n=1, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["First board: the faceplate fills the window — the meter bridge (GR VU, the VFD, the output VU), "
                  "one engraved console row with Threshold the hero (112 px), the gain element's window, the side "
                  "chain and the output at the foot"],
         still=["measure2: the screen's sheen and the VU glass highlight were drawn over the data; «Ratio now» and "
                "«Threshold» sat on the crosshair to the signal's point",
                "today's separator says Ratio, Attack and Release are the model's own switches — missing"]),
    dict(n=2, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the screen's sheen and the VU glass highlight drawn under the data; «Ratio now 4.0:1» and "
                  "«Threshold −18.0 dB» moved under «Reduction 1.2 dB», clear of the curve and the crosshair",
                  "an engraved bracket «The VCA's own» over Ratio, Attack and Release (Opto and Vari-mu show their "
                  "own switches there: Compress/Limit, Time)",
                  "compared with today's 200 % shot, mark by mark: the mark and name, «Console VCA bus compressor», "
                  "the External key (dark) and Auto release (lit) jewels; the GR VU's 20 … 0 with the red to 10 and "
                  "the held peak at 4; the output VU's 40 … 0 with its red; the screen's legend, both scales, «−6 s "
                  "−4 s −2 s», the threshold's triangle, the signal's point with its dotted crosshair; Model, Ratio, "
                  "Attack, Release with every position engraved and the chosen one lit, their values; Threshold "
                  "(its arc from the default at +24, as today), Make-up (arc from 0), the key's menu, High-pass Off, "
                  "Mix 100 % (at its default: no arc), Output −1.5 dB (the default's notch at 0 dB); the ears, slots "
                  "and hex screws; the VCA board",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 60–84 px, Threshold "
                  "112 px (the 28 px «knob» is a jewel lamp); densest 200 × 200 22 items against a median of 6.5 "
                  "(Model's positions, name and well) — earned"],
         still=["differs from today on purpose: the lower strip is gone into the faceplate (Threshold 28 → 112 px, "
                "Make-up 28 → 84 px, High-pass, Mix and Output 60–64 px); the gain element's window moved to the "
                "foot, half its size (a picture, nothing to press); the stepped knobs keep no value arc, as today",
                "the plate keeps its charcoal in every theme as today; the theme dresses the rack round it "
                "(Broadcast is the light colourway)",
                "for code: Opto and Vari-mu put Compress/Limit and Time under the bracket, Vari-mu's Colour beside "
                "Make-up; the screen and the needles from the telemetry; Night's bloom with the kit's glow rings",
                "B is a direction sketch: it leaves out Model, the key, High-pass, Mix and Output"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Spanish drawn and measured as the app lays it out (every word through the locale, measured at "
                  "draw time; vinculum-A-es.png): the lamps spaced by their measured words, the meter's name and unit "
                  "centred as one group, the screen's legend in two rows («Reducción de ganancia» alone on the first), "
                  "a value well grows to its word («Automática»)",
                  "the needle's foot hidden under the meter's band, as on a real meter (it had run through the "
                  "meter's name)",
                  "the meters' red figures a deeper red: 4.13 → 5.4:1 on the cream; the red zone keeps its red",
                  "«the high-pass after it» dropped: it said what the High-pass knob beside it already says",
                  "Threshold's well prints a true minus (−18.0)",
                  "measure2 in Slate, Paper, Night and Spanish: covered none; smallest text 11 px; knobs 60–84 px, "
                  "Threshold 112 px; densest 22 against a median of 6.5 (Model: its positions, name and well) — "
                  "earned; 62 contrast pairs, none below the bar"],
         still=["differs from today on purpose: the lower strip is gone into the faceplate (Threshold 28 → 112 px, "
                "Make-up 28 → 84 px, High-pass, Mix and Output 60–64 px); the gain element's window moved to the "
                "foot, half its size (a picture, nothing to press); the screen's legend is two rows; the stepped "
                "knobs keep no value arc, as today",
                "the plate keeps its charcoal in every theme as today; the theme dresses the rack round it "
                "(Broadcast is the light colourway)",
                "for code: Opto and Vari-mu put Compress/Limit and Time under the bracket, Vari-mu's Colour beside "
                "Make-up; the screen and the needles from the telemetry; Night's bloom with the kit's glow rings",
                "B is a direction sketch: it leaves out Model, the key, High-pass, Mix and Output"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    save(spanish(), UNIT, "A-es")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (380, 100, 960, 400), "Slate: la pantalla entre los vúmetros"),
                     ("slate", (40, 404, 660, 656), "Slate: Modelo y el Umbral"),
                     ("paper", (500, 404, 1300, 656), "Paper: los conmutadores del VCA y la Ganancia"),
                     ("night", (40, 656, 1300, 870), "Night: el elemento, la cadena lateral, la salida")],
                    note="Misma ventana (1340 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()


# ------------------------------------------------------------------ the Spanish board
ES = {
    "CONSOLE VCA BUS COMPRESSOR": "COMPRESOR DE BUS VCA DE CONSOLA", "AUTO RELEASE": "LIBERACIÓN AUTOMÁTICA",
    "EXTERNAL KEY": "CLAVE EXTERNA", "GAIN REDUCTION": "REDUCCIÓN DE GANANCIA", "OUTPUT": "SALIDA",
    "REDUCTION": "REDUCCIÓN", "INPUT": "ENTRADA", "MODEL": "MODELO", "THRESHOLD": "UMBRAL", "RATIO": "RATIO",
    "ATTACK": "ATAQUE", "RELEASE": "LIBERACIÓN", "MAKE-UP": "COMPENSACIÓN", "OPTO": "ÓPTICO",
    "VARI-MU": "MU VARIABLE", "AUTO": "AUTOMÁTICA", "THE VCA'S OWN": "PROPIOS DEL VCA",
    "THE GAIN ELEMENT · VCA": "EL ELEMENTO DE GANANCIA · VCA", "SIDECHAIN": "CADENA LATERAL", "KEY": "CLAVE",
    "Its own input": "Su propia entrada", "the high-pass after it": "el paso alto después",
    "HIGH-PASS": "PASO ALTO", "MIX": "MEZCLA", "Off": "Apagado", "Auto": "Automática", "dB": "dB", "ms": "ms",
    "VCA": "VCA",
}


PARTS = [("RATIO NOW", "RATIO AHORA"), ("THRESHOLD  ", "UMBRAL  ")]
LANG = "en"


def T(text):
    """The word in the board's language: the locale's Spanish (crates/cantus-ui/locales) when
    the board is drawn in Spanish, measured and laid out as the app does."""
    if LANG != "es":
        return text
    if text in ES:
        return ES[text]
    if text.upper() in ES:
        return ES[text.upper()]
    out = text
    for en, es in PARTS:
        out = out.replace(en, es)
    return out


def spanish(_unused=None):
    """A drawn in Spanish: every word through T, at draw and at measure time."""
    global LANG
    import svgkit
    orig = svgkit.Svg.text

    def text(self, x, y, s, *a, **k):
        return orig(self, x, y, T(s), *a, **k)
    LANG = "es"
    svgkit.Svg.text = text
    try:
        return option_a("slate")
    finally:
        svgkit.Svg.text = orig
        LANG = "en"


EXTRA = [("vinculum-A-es.png", "A en español (Slate): cada palabra del locale en su sitio")]
