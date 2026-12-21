"""Discrimen (transient splitter) — round 51, second batch of faces (design only). Its skin kept:
a lab instrument's printed card (Material::Paper, hue 36), the transient magenta and the body
teal as a dual-beam scope's two channels (Display::Scope), numbered dials (KnobShape::Dial),
pills, a stripe under each name (Plate::Stripe), printed rules, mono values.

A «Dos carriles» (recommended): the scope's two beams are two lanes — the transient above, the
    body below, the dividing line between them (the unit's name) — each showing the same hits
    split, the input as a faint outline in both; each lane's controls sit beside it (Gain the
    lane's hero, Comp, Tilt, Solo), so a part and its controls are one row. Sensitivity is shown
    by which hits count (a quiet ghost note stays body), Length as a bracket on a hit. A
    Detection strip and Output at the foot.
B «Mesa partida»: one hit large on top; two mirrored channel strips below (Transient left,
    Body right) with Detection on the dividing line between them.

Values drawn are today's default preset's (the shot): Look-ahead (2.0 ms), Sensitivity 50 %,
Length 10 ms; Transient +3.0 dB, comp 0 %, tilt +2.0 dB; Body −2.0 dB, comp 40 %, tilt 0;
Output −1.9 dB; Listen both.
"""
import math
import random

import common2
from common2 import data_open, data_close
from common2 import frame, standard_sheets
import common2 as _c2


def save(s, unit, tag, tries=3):
    """common2.save, tried again when Edge fails under load."""
    for k in range(tries):
        try:
            return _c2.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw, contrast  # noqa: F401

UNIT = "discrimen"
NAME_ES = "Discrimen (separador de transitorios)"
DIRS = {"A": "«Dos carriles»", "B": "«Mesa partida»"}
PICK = "A"
W, H = common2.SIZE[UNIT]

# The scope stays dark in every theme.
SCOPE = "#0a0d0e"
GRAT = "#1b2427"
GRAT_HI = "#2c3a3e"
AXIS = "#9fb3b6"
GLASS_INK = "#dde6e6"
MAG = "#ef72c9"     # the transient beam
TEAL = "#3fd6c1"    # the body beam
GHOST = "#8d9a9c"   # the input, outlined
CHIP = "#141b1d"

THEMES = {
    "slate": dict(SKIRT_RIM="#3a3c40", DECK="#24211e", FIB="#3a352f", CARD="#322e29", EDGE="#100e0c", INK="#f1ece5", LABEL="#e2dbd1",
                  DIM="#b0a699", WELL="#0f0e0c", WELL_EDGE="#000000", SCALE="#bdb3a6", RULE="#5e564c",
                  MAG_T="#f39bd6", TEAL_T="#5fe0cc", PILL="#24211e", ACC="#ef72c9", ON_INK="#1a1016",
                  SKIRT=("#d9dcdf", "#8b9096"), CAP="#1c1d20", SHADE=0.4, SCREW="#9a948c"),
    "paper": dict(SKIRT_RIM="#5d6168", DECK="#dcd3c2", FIB="#c9bea9", CARD="#ece5d7", EDGE="#a99d88", INK="#1f1a15", LABEL="#332b23",
                  DIM="#5b5045", WELL="#fbf8f2", WELL_EDGE="#9c907c", SCALE="#4f453b", RULE="#b5a891",
                  MAG_T="#a3197a", TEAL_T="#0f6b63", PILL="#e3dac9", ACC="#a91e7f", ON_INK="#ffffff",
                  SKIRT=("#f4f5f6", "#a3a8ae"), CAP="#1c1d20", SHADE=0.14, SCREW="#8c8274"),
    "night": dict(SKIRT_RIM="#3a3c40", DECK="#0f0d0b", FIB="#1f1b18", CARD="#1a1715", EDGE="#000000", INK="#ece7e0", LABEL="#d8d1c7",
                  DIM="#a59b8f", WELL="#090807", WELL_EDGE="#000000", SCALE="#aea496", RULE="#4a443c",
                  MAG_T="#f39bd6", TEAL_T="#5fe0cc", PILL="#151311", ACC="#ef72c9", ON_INK="#1a1016",
                  SKIRT=("#c9ccd0", "#7d8288"), CAP="#18191b", SHADE=0.55, SCREW="#857f78"),
}
THEME = "slate"


# Text floors: A lifts every word to >= 11 px and section names to 11.5 px; B keeps its sizes.
FLOOR, SECTION, MARK_FS = None, 11, 9.5


def lift(s):
    """A's text rule on this drawing: nothing under FLOOR px."""
    orig = s.text

    def text(x, y, st, size=12, *a, **k):
        return orig(x, y, st, max(size, FLOOR) if FLOOR else size, *a, **k)
    s.text = text


def use(theme):
    global THEME, FLOOR, SECTION, MARK_FS
    THEME = theme
    FLOOR, SECTION, MARK_FS = None, 11, 9.5
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ the signal
LEN_MS, WIN_MS = 10.0, 300.0
HITS = [(18.0, 1.0, True), (98.0, 0.82, True), (178.0, 0.95, True), (252.0, 0.22, False)]  # ms, level, counted


def signal(n=900):
    """Four snare-ish hits over 300 ms (the last a ghost note under the sensitivity), as level
    envelopes: times (ms), input, transient part, body part (linear; the parts sum to the
    input before gain). Look-ahead: a counted hit's transient starts at its first sample, holds
    for Length, then fades."""
    ts, xin, tr, bo = [], [], [], []
    for i in range(n):
        t = WIN_MS * i / (n - 1)
        x, tpart = 0.004, 0.0015  # the room's floor
        for t0, lev, counted in HITS:
            d = t - t0
            if d < 0:
                continue
            att = min(1.0, d / 0.5)
            env = lev * att * (0.62 * math.exp(-d / 4.0) + 0.38 * math.exp(-d / 55.0))
            x += env
            if counted:
                m = 1.0 if d < LEN_MS else math.exp(-(d - LEN_MS) / 2.2)
                tpart += env * m * 0.92
        ts.append(t)
        xin.append(x)
        tr.append(tpart)
        bo.append(max(1e-4, x - tpart))
    return ts, xin, tr, bo


def db(g):
    return 10 ** (g / 20)


# ------------------------------------------------------------------ small parts
def glow(s, std=3.0):
    i = s.uid("gl")
    s.defs.append(f'<filter id="{i}" x="-60%" y="-60%" width="220%" height="220%">'
                  f'<feGaussianBlur stdDeviation="{std}"/></filter>')
    return f"url(#{i})"


def fibre(s):
    """The printed card: a fibre speckle (Material::Paper)."""
    return s.grain(DECK, FIB, n=900, size=96, seed=36, rmax=0.7, op=0.5)


def card(s, x0, y0, x1, y1, r=6, printed=False):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, r, fill="#000", op=SHADE)
    s.rect(x0, y0, x1 - x0, y1 - y0, r, fill=CARD, stroke=EDGE, sw=1)
    if printed:  # the card stock itself: a faint fibre, and the printer's corner marks
        s.rect(x0, y0, x1 - x0, y1 - y0, r, fill=s.grain(CARD, mix(CARD, EDGE, 0.45), n=500, size=90, seed=7,
                                                          rmax=0.6, op=0.45))
        for cx, cy, sx, sy in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
            s.line(cx + sx * 5, cy + sy * 5, cx + sx * 12, cy + sy * 5, RULE, 1)
            s.line(cx + sx * 5, cy + sy * 5, cx + sx * 5, cy + sy * 12, RULE, 1)
    s.line(x0 + r, y0 + 0.8, x1 - r, y0 + 0.8, "#ffffff", 0.8, op=0.07)


def stripe_title(s, x, y, text, colr, rule_to=None):
    s.rect(x, y - 10, 3, 12, 1, fill=colr)
    s.text(x + 9, y, text, SECTION, LABEL, SANS, 700, track=0.14, upper=True)
    if rule_to:
        s.line(x + 9 + len(text) * 8.7 + 8, y - 4, rule_to, y - 4, RULE, 1, op=0.8)


def knob_dial(s, cx, cy, r, v, colr, default=0.0, marks=(), ticks=11, fs=None):
    """A numbered dial (KnobShape::Dial): a silver skirt printed with an index, a black fluted
    cap; ticks and numbers printed on the card; the value arc in the part's colour."""
    fs = fs or MARK_FS
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        s.line(*pt(cx, cy, r + 5, a), *pt(cx, cy, r + 8, a), SCALE, 1.0)
    for mv, text in marks:
        a = ang(mv)
        s.line(*pt(cx, cy, r + 5, a), *pt(cx, cy, r + 10, a), SCALE, 1.4)
        if text:
            lx, ly = pt(cx, cy, r + 14 + len(text) * 2.7 * fs / 9.5, a)
            s.text(lx, ly + fs * 0.36, text, fs, SCALE, COND, 500, "middle")
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.5, ang(min(v, default)), ang(max(v, default))), stroke=colr, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    hi, lo = SKIRT
    # A: the skirt's edge drawn firm (1.4 px), dark enough on Paper's light card that the dial's
    # whole size reads there too
    s.circle(cx, cy, r, fill=s.lin([(0, hi), (1, lo)]), stroke=SKIRT_RIM if FLOOR else "#3a3c40",
             sw=1.4 if FLOOR else 0.8)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.70, a), *pt(cx, cy, r - 1.5, a), "#15171a", max(1.8, r * 0.09))
    cr = r * 0.64
    s.circle(cx, cy, cr, fill=s.lin([(0, mix(CAP, "#ffffff", 0.22)), (1, CAP)]))
    nf = max(16, int(cr * 1.3))
    for i in range(nf):  # flutes
        b = 2 * math.pi * i / nf
        s.line(*pt(cx, cy, cr * 0.78, b), *pt(cx, cy, cr - 0.6, b), mix(CAP, "#ffffff", 0.18), 0.9, op=0.8)
    s.circle(cx, cy, cr * 0.72, fill=s.rad([(0, mix(CAP, "#ffffff", 0.18)), (1, CAP)], cx=0.4, cy=0.35))
    s.line(*pt(cx, cy, cr * 0.15, a), *pt(cx, cy, cr * 0.7, a), "#e9ecef", 1.6)


def value_well(s, cx, y, text, unit, w=66):
    well(s, cx - w / 2, y, w, 20, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        s.text(cx + 8, y + 14.5, text, 12, INK, MONO, 500, "end")
        s.text(cx + 11, y + 14.5, unit, 10, DIM, SANS, 500)
    else:
        s.text(cx, y + 14.5, text, 12, INK, MONO, 500, "middle")


def dial_cell(s, cx, wb, r, v, label, val, unit, colr, default=0.0, marks=(), ww=66, hero=False):
    cy = wb - 14 - r
    knob_dial(s, cx, cy, r, v, colr, default, marks)
    s.text(cx, cy - r - (24 if marks else 16), label, 11.5 if hero else 11, LABEL, SANS, 600, "middle",
           track=0.12, upper=True)
    value_well(s, cx, wb, val, unit, ww + (10 if hero else 0))


def pills(s, x, y, w, h, labels, chosen, colr, size=10.5):
    trough = mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06)
    s.rect(x, y, w, h, h / 2, fill=trough, stroke=WELL_EDGE, sw=0.8)
    cw = w / len(labels)
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, (h - 4) / 2,
                   fill=s.lin([(0, mix(colr, "#ffffff", 0.12)), (1, colr)]))
        s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, ON_INK if i == chosen else LABEL,
               SANS, 600, "middle", track=0.04)


def solo_key(s, x, y, w, h, colr, on=False):
    """The lane's listen key: «Solo» with a lamp in the part's colour."""
    trough = mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06)
    s.rect(x, y, w, h, h / 2, fill=trough, stroke=WELL_EDGE, sw=0.8)
    s.circle(x + 12, y + h / 2, 3.6, fill=colr if on else mix(colr, trough, 0.6))
    s.text(x + 22, y + h / 2 + 3.8, "Solo", 10.5, LABEL, SANS, 600, track=0.04)


def chip(s, x, y, label, value, colr, anchor="end"):
    """A live number on the glass, on its own plate (ADR 0175)."""
    k = (FLOOR or 9.5) / 9.5
    w = 8 + len(label) * 6.6 * k + len(value) * 7.2 * min(k, 11 / 10.5) + 14
    x0 = x - w if anchor == "end" else x
    s.rect(x0, y - 12, w, 17, 3, fill=CHIP, stroke=mix(CHIP, colr, 0.45), sw=0.8)
    s.text(x0 + 7, y, label, 9.5, colr, SANS, 600, track=0.08, upper=True)
    s.text(x0 + w - 7, y, value, 10.5, GLASS_INK, MONO, 500, "end")


# ------------------------------------------------------------------ the lanes
FLOOR_DB = -48.0


def hdb(v, amp):
    """A level as a half-height on a dB scale (−48 … 0 dBFS)."""
    d = 20 * math.log10(max(v, 1e-6))
    return max(0.0, min(1.0, (d - FLOOR_DB) / -FLOOR_DB)) * amp


def lane(s, x0, x1, yc, amp, ts, xin, part, gain, colr, comp=0.0, fill_op=(0.75, 0.35)):
    """One beam: the part's level (after its gain, dB scale) mirrored round the beam's centre
    and filled in its colour; the input as a faint outline over it."""
    X = lambda t: x0 + (x1 - x0) * t / WIN_MS
    for k, lab in ((1.0, "0"), (0.5, "−24"), (0.25, "−36")):
        for sg in (1, -1):
            s.line(x0, yc - sg * k * amp, x1, yc - sg * k * amp, GRAT, 1)
    s.line(x0, yc, x1, yc, GRAT_HI, 1)
    for k in range(int(WIN_MS / 10) + 1):  # the scope's graticule: minor ticks on the centre line
        xx = x0 + (x1 - x0) * k * 10 / WIN_MS
        h = 4 if k % 5 == 0 else 2.2
        s.line(xx, yc - h, xx, yc + h, GRAT_HI, 1)
    g = db(gain)
    vals = []
    for v in part:
        y = v * g
        if comp:  # the one-knob compressor: the loud part brought down
            y = y / (1 + comp * 1.6 * y)
        vals.append(y)
    top = [(X(t), yc - hdb(v, amp)) for t, v in zip(ts, vals)]
    bot = [(X(t), yc + hdb(v, amp)) for t, v in zip(ts, vals)][::-1]
    e, c = fill_op
    s.poly(top + bot, fill=s.lin([(0, colr, e), (0.5, colr, c), (1, colr, e)]), closed=True)
    # the beam's edges only where the part has level; at the floor the trace is a quiet line,
    # so between hits the lane reads as empty, not as signal
    data_open(s)
    s.line(x0, yc, x1, yc, mix(SCOPE, colr, 0.4), 1)
    hs = [hdb(v, amp) for v in vals]
    runs, cur = [], []
    for i, h in enumerate(hs):
        if h > 0.4:
            cur.append(i)
        elif cur:
            runs.append(cur)
            cur = []
    if cur:
        runs.append(cur)
    for run in runs:
        a, b = max(0, run[0] - 1), min(len(ts) - 1, run[-1] + 1)
        for sg in (-1, 1):
            d = "M" + " L".join(f"{X(ts[i]):.1f},{yc + sg * hs[i]:.1f}" for i in range(a, b + 1))
            if THEME == "night":  # Night: each beam blooms on the tube
                s.path(d, stroke=colr, sw=4.5, op=0.5, filt=glow(s, 2.2))
            s.path(d, stroke=colr, sw=1.3)
    s.poly([(X(t), yc - hdb(v, amp)) for t, v in zip(ts, xin)], stroke=GHOST, sw=1, op=0.8)
    s.poly([(X(t), yc + hdb(v, amp)) for t, v in zip(ts, xin)], stroke=GHOST, sw=1, op=0.8)
    data_close(s)
    return X


def scope_a(s, x0, y0, x1, y1):
    """The dual-beam scope as two lanes: the transient above the dividing line, the body below."""
    s.rect(x0, y0, x1 - x0, y1 - y0, 5, fill=SCOPE, stroke="#000", sw=1)
    # the tube's glass: a faint reflection across the top (under the traces: it hides none of them)
    s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, (y1 - y0) * 0.42, 5,
           fill=s.lin([(0, "#ffffff", 0.05), (1, "#ffffff", 0.0)]))
    ts, xin, tr, bo = signal()
    px0, px1 = x0 + 44, x1 - 12
    amp = 64
    yc1, mid, yc2 = y0 + 114, y0 + 197, y0 + 296
    X = lambda t: px0 + (px1 - px0) * t / WIN_MS
    # time grid and axis
    for k in range(0, 7):
        xx = px0 + (px1 - px0) * k / 6
        s.line(xx, y0 + 30, xx, y1 - 24, GRAT, 1)
        s.text(xx, y1 - 9, f"{k * 50} ms" if k else "0", 9.5, AXIS, MONO, 400,
               "start" if k == 0 else "end" if k == 6 else "middle")
    # the transient's window on each counted hit (Length), shaded in the top lane
    for t0, lev, counted in HITS:
        if counted:
            s.rect(X(t0), yc1 - amp, X(t0 + LEN_MS) - X(t0), 2 * amp, 0, fill=MAG, op=0.13)
    lane(s, px0, px1, yc1, amp, ts, xin, tr, 3.0, MAG)
    # the body is most of the sound: a lighter fill so its long block does not outweigh the hits
    lane(s, px0, px1, yc2, amp, ts, xin, bo, -2.0, TEAL, comp=0.4, fill_op=(0.5, 0.14))
    for yc in (yc1, yc2):
        for k, lab in ((1.0, "0 dB"), (0.5, "−24")):
            s.text(px0 - 6, yc - k * amp + 3.5, lab, 9.5, AXIS, MONO, 400, "end")
    # the dividing line, each hit's detection on it
    s.line(x0 + 1, mid, x1 - 1, mid, "#c9d3d4", 1.2, op=0.6)
    for t0, lev, counted in HITS:
        xx = X(t0)
        tri = [(xx, mid - 2), (xx - 5, mid - 10), (xx + 5, mid - 10)]
        if counted:
            s.poly(tri, fill=MAG, closed=True)
        else:
            s.poly(tri, fill=SCOPE, stroke=GHOST, sw=1.1, closed=True)
    xg = X(HITS[3][0])
    # the ghost note's caption on the dividing strip, beside its hollow mark, off both lanes
    s.text(xg - 10, mid - 2.5, "Under sensitivity", 11, "#c4cfd0", SANS, 500, "end")
    # Length: a bracket over the first hit's window
    xa, xb = X(HITS[0][0]), X(HITS[0][0] + LEN_MS)
    yb = yc1 - amp - 9
    s.line(xa, yb, xb, yb, "#ffd6f0", 1.3)
    for xx in (xa, xb):
        s.line(xx, yb - 5, xx, yb + 5, "#ffd6f0", 1.3)
    chip(s, xb + 8, yb + 4, "Length", "10 ms", MAG, anchor="start")
    # lane names, the legend and the live numbers
    for yy, ch, name, colr in ((y0 + 20, "CH1", "TRANSIENT", MAG), (mid + 21, "CH2", "BODY", TEAL)):
        s.rect(x0 + 11, yy - 11, 30, 15, 3, fill=colr, op=0.18, stroke=colr, sw=0.8)
        s.text(x0 + 26, yy, ch, 11, colr, MONO, 600, "middle")
        s.text(x0 + 48, yy, name, 11.5, colr, SANS, 600, track=0.1)
    s.line(x0 + 156, y0 + 16, x0 + 172, y0 + 16, GHOST, 1.4)
    s.text(x0 + 177, y0 + 20, "Input", 11, GLASS_INK, SANS, 500)
    s.rect(x0 + 226, y0 + 11, 12, 10, 1, fill=MAG, op=0.3)
    s.text(x0 + 243, y0 + 20, "Transient window", 11, GLASS_INK, SANS, 500)
    chip(s, x1 - 10, y0 + 21, "Hits taken", "3 of 4", MAG)
    chip(s, x1 - 10, mid + 22, "Comp", "−2.8 dB", TEAL)
    # the tube's rim inside the bezel
    s.rect(x0 + 1.5, y0 + 1.5, x1 - x0 - 3, y1 - y0 - 3, 4, fill="none", stroke="#000000", sw=3, op=0.5)
    return mid


def lane_meter(s, x0, x1, y, lev, colr, val):
    """The lane's own output, a short segment meter in its colour, its peak beside it."""
    s.text(x0, y + 10, "PEAK", 11, DIM, SANS, 600, track=0.08)
    mx0, mx1 = x0 + 40, x1 - 88
    s.rect(mx0, y, mx1 - mx0, 12, 2, fill=SCOPE, stroke="#000", sw=0.8)
    n = 20
    data_open(s)
    sw = (mx1 - mx0 - 4) / n
    for i in range(n):
        on = (i + 1) / n <= lev
        s.rect(mx0 + 2 + i * sw, y + 2, sw - 1.6, 8, 1, fill=colr if on else "#1e2628", op=None if on else 1)
    data_close(s)
    s.text(x1 - 30, y + 10.5, val, 12, INK, MONO, 500, "end")
    s.text(x1 - 27, y + 10.5, "dBFS", 11, DIM, SANS, 500)


def option_a(theme="slate"):
    global FLOOR, SECTION, MARK_FS
    use(theme)
    FLOOR, SECTION, MARK_FS = 11.0, 11.5, 11.0
    s = frame(UNIT, DECK, theme=theme)
    lift(s)
    s.rect(0, 38, W, H - 62, fill=fibre(s))
    if THEME == "night":  # Night: the scope's light on the card round it
        s.rect(12, 44, 604, 414, 8, fill="#7fd9cc", op=0.16, filt=glow(s, 8))
    card(s, 14, 46, 614, 456, printed=True)
    mid = scope_a(s, 20, 52, 608, 450)
    # the lanes' controls, each beside its beam
    for (y0, y1, name, colr, gain, gv, comp, cv, tilt, tv) in (
            (46, 249, "Transient", MAG_T, "+3.0", 0.5 + 3 / 48, "0", 0.0, "+2.0", 0.5 + 2 / 12),
            (253, 456, "Body", TEAL_T, "−2.0", 0.5 - 2 / 48, "40", 0.4, "+0.0", 0.5)):
        card(s, 624, y0, 986, y1, printed=True)
        stripe_title(s, 640, y0 + 26, name, colr, rule_to=884)
        solo_key(s, 900, y0 + 13, 72, 20, colr)
        lv, pv = (0.80, "−9.8") if name == "Transient" else (0.66, "−16.3")
        lane_meter(s, 770, 972, y0 + 46, lv, MAG if name == "Transient" else TEAL, pv)
        wb = y1 - 34
        arc_col = MAG if colr == MAG_T and THEME != "paper" else colr
        dial_cell(s, 696, wb, 42, gv, "Gain", gain, "dB", arc_col, default=0.5, hero=True,
                  marks=[(0, "−24"), (0.25, ""), (0.5, ""), (0.75, ""), (1, "+24")])
        dial_cell(s, 820, wb, 22, cv, "Comp", comp, "%", arc_col, marks=[(0, "0"), (0.5, ""), (1, "100")], ww=60)
        dial_cell(s, 922, wb, 22, tv, "Tilt", tilt, "dB", arc_col, default=0.5,
                  marks=[(0, "−6"), (0.5, ""), (1, "+6")], ww=60)
    # the foot: Detection and Output
    card(s, 14, 466, 986, 610, printed=True)
    stripe_title(s, 30, 492, "Detection", DIM)
    pills(s, 30, 508, 250, 24, ["Zero latency", "Look-ahead"], 1, ACC)
    s.text(30, 557, "Latency 2.0 ms: each hit is in the", 11, DIM, SANS, 500)
    s.text(30, 574, "transient from its first sample.", 11, DIM, SANS, 500)
    dial_cell(s, 380, 584, 26, 0.5, "Sensitivity", "50", "%", ACC, marks=[(0, "0"), (0.5, ""), (1, "100")])
    dial_cell(s, 490, 584, 26, (10 - 1) / 49, "Length", "10.0", "ms", ACC, default=(10 - 1) / 49,
              marks=[(0, "1"), (1, "50")])
    s.line(558, 480, 558, 598, RULE, 1, op=0.8)
    dial_cell(s, 630, 584, 26, 0.5 - 1.9 / 48, "Output", "−1.9", "dB", ACC, default=0.5,
              marks=[(0, "−24"), (0.5, ""), (1, "+24")])
    meters(s, 708, 506, 264)
    s.text(972, 599, "TRANSIENT / BODY SPLITTER", 11, DIM, SANS, 600, "end", track=0.1)
    return s


def meters(s, x, y, w):
    """In and Out, horizontal segment meters on a dark strip, a dB scale under them."""
    s.rect(x, y, w, 50, 4, fill=SCOPE, stroke="#000", sw=1)
    for row, (lab, lev, colr) in enumerate((("IN", 0.78, "#b9c4c6"), ("OUT", 0.74, "#e8edee"))):
        yy = y + 8 + row * 20
        s.text(x + 8, yy + 10.5, lab, 11, AXIS, SANS, 600, track=0.06)
        n = 32
        data_open(s)
        for i in range(n):
            sx = x + 40 + i * (w - 50) / n
            on = (i + 1) / n <= lev
            c = colr if i < n - 4 else "#ff6a5a"
            s.rect(sx, yy + 1, (w - 50) / n - 2, 11, 1, fill=c if on else "#1e2628")
        data_close(s)
    for i, lab in enumerate(("−48", "−24", "0 dBFS")):
        xx = x + 40 + (w - 50) * [0, 0.5, 1.0][i]
        s.text(xx, y + 67, lab, 11 if FLOOR else 9.5, SCALE, MONO, 400,
               "end" if i == 2 else "start" if i == 0 else "middle")


# ------------------------------------------------------------------ B
def option_b():
    use("slate")
    s = frame(UNIT, DECK, theme="slate")
    s.rect(0, 38, W, H - 62, fill=fibre(s))
    # one hit, large: the input split into its two parts (linear, they add up)
    card(s, 14, 46, 986, 306)
    x0, y0, x1, y1 = 20, 52, 980, 300
    s.rect(x0, y0, x1 - x0, y1 - y0, 5, fill=SCOPE, stroke="#000", sw=1)
    win, t0 = 120.0, 10.0
    px0, px1, yc, amp = x0 + 44, x1 - 14, (y0 + y1) / 2 + 4, 100
    X = lambda t: px0 + (px1 - px0) * t / win
    for k in range(0, 7):
        xx = X(k * 20)
        s.line(xx, y0 + 28, xx, y1 - 22, GRAT, 1)
        s.text(xx, y1 - 8, f"{k * 20} ms" if k else "0", 9.5, AXIS, MONO, 400,
               "start" if k == 0 else "end" if k == 6 else "middle")
    for k in (1.0, 0.5):
        for sg in (1, -1):
            s.line(px0, yc - sg * k * amp, px1, yc - sg * k * amp, GRAT, 1)
    s.line(px0, yc, px1, yc, GRAT_HI, 1)
    for k, lab in ((1.0, "0 dB"), (0.5, "−6")):
        for sg in (1, -1):
            s.text(px0 - 6, yc - sg * k * amp + 3.5, lab, 9.5, AXIS, MONO, 400, "end")
    ts = [win * i / 600 for i in range(601)]
    tot, trn = [], []
    for t in ts:
        d = t - t0
        env = 0 if d < 0 else min(1.0, d / 0.5) * (0.62 * math.exp(-d / 4.0) + 0.38 * math.exp(-d / 55.0))
        m = 0 if d < 0 else (1.0 if d < LEN_MS else math.exp(-(d - LEN_MS) / 2.2))
        tot.append(env)
        trn.append(env * m * 0.92)
    body = [a - b for a, b in zip(tot, trn)]
    for sg in (1, -1):
        s.poly([(X(ts[0]), yc)] + [(X(t), yc - sg * b * amp) for t, b in zip(ts, body)] + [(X(ts[-1]), yc)],
               fill=TEAL, op=0.6, closed=True)
        s.poly([(X(t), yc - sg * b * amp) for t, b in zip(ts, body)] +
               [(X(t), yc - sg * a * amp) for t, a in zip(ts[::-1], tot[::-1])], fill=MAG, op=0.65, closed=True)
        s.poly([(X(t), yc - sg * a * amp) for t, a in zip(ts, tot)], stroke="#f4f7f7", sw=1, op=0.7)
    s.rect(X(t0), y0 + 28, X(t0 + LEN_MS) - X(t0), y1 - y0 - 50, 0, fill=MAG, op=0.08)
    for lab, colr, xx in (("TRANSIENT", MAG, x0 + 14), ("BODY", TEAL, x0 + 126)):
        s.rect(xx, y0 + 11, 12, 10, 2, fill=colr, op=0.85)
        s.text(xx + 18, y0 + 20, lab, 10.5, colr, SANS, 600, track=0.1)
    s.line(x0 + 196, y0 + 16, x0 + 212, y0 + 16, "#f4f7f7", 1.2, op=0.8)
    s.text(x0 + 217, y0 + 20, "Input (the two parts add up to it)", 10, GLASS_INK, SANS, 500)
    chip(s, X(t0 + LEN_MS) + 10, y0 + 46, "Length", "10 ms", MAG, anchor="start")
    chip(s, x1 - 10, y0 + 21, "Transient share", "38 %", MAG)
    for (bx0, bx1, name, colr, cols) in (
            (14, 380, "Transient", MAG_T, (106, 290)), (620, 986, "Body", TEAL_T, (894, 710))):
        card(s, bx0, 316, bx1, 610)
        stripe_title(s, bx0 + 16, 342, name, colr, rule_to=bx1 - 96)
        solo_key(s, bx1 - 86, 329, 72, 20, colr)
        g = (0.5 + 3 / 48, "+3.0") if name == "Transient" else (0.5 - 2 / 48, "−2.0")
        c = (0.0, "0") if name == "Transient" else (0.4, "40")
        tl = (0.5 + 2 / 12, "+2.0") if name == "Transient" else (0.5, "+0.0")
        dial_cell(s, cols[0], 556, 52, g[0], "Gain", g[1], "dB", colr, default=0.5, hero=True,
                  marks=[(0, "−24"), (0.25, "−12"), (0.5, ""), (0.75, "+12"), (1, "+24")])
        dial_cell(s, cols[1], 460, 24, c[0], "Comp", c[1], "%", colr, marks=[(0, "0"), (0.5, ""), (1, "100")], ww=60)
        dial_cell(s, cols[1], 588, 24, tl[0], "Tilt", tl[1], "dB", colr, default=0.5,
                  marks=[(0, "−6"), (0.5, ""), (1, "+6")], ww=60)
    # Detection and Output on the dividing line between the two strips
    card(s, 390, 316, 610, 610)
    s.line(500, 306, 500, 316, RULE, 1.4)
    s.text(500, 339, "DETECTION", 11, LABEL, SANS, 700, "middle", track=0.14)
    pills(s, 402, 348, 196, 22, ["Zero latency", "Look-ahead"], 1, ACC, size=10)
    dial_cell(s, 448, 470, 20, 0.5, "Sensitivity", "50", "%", ACC, marks=[(0, "0"), (1, "100")], ww=58)
    dial_cell(s, 552, 470, 20, 9 / 49, "Length", "10.0", "ms", ACC, default=9 / 49, marks=[(0, "1"), (1, "50")],
              ww=58)
    s.line(404, 506, 596, 506, RULE, 1, op=0.8)
    dial_cell(s, 500, 590, 20, 0.5 - 1.9 / 48, "Output", "−1.9", "dB", ACC, default=0.5,
              marks=[(0, "−24"), (1, "+24")], ww=60)
    return s


# ------------------------------------------------------------------ checks, words, sheets
def pairs():
    trough = mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06)
    return [
        ("label on card", LABEL, CARD, "text"), ("dim words on card", DIM, CARD, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit pill word", ON_INK, ACC, "text"), ("unlit pill word", LABEL, trough, "text"),
        ("Solo word", LABEL, trough, "text"),
        ("transient stripe / arc on card", MAG_T, CARD, "ui"), ("body stripe / arc on card", TEAL_T, CARD, "ui"),
        ("detection arc on card", ACC, CARD, "ui"), ("dial scale on card", SCALE, CARD, "ui"),
        ("dial's edge on the card (Paper: the dial's size)", SKIRT_RIM if THEME == "paper" else SKIRT[1], CARD, "ui"),
        ("dial index on the silver skirt", "#15171a", SKIRT[0], "ui"), ("cap pointer on the cap", "#e9ecef", CAP, "ui"),
        ("silver skirt on card", SKIRT[1], CARD, "decor"), ("card on the fibre deck", CARD, DECK, "decor"),
        ("printed rule", RULE, CARD, "decor"),
        ("scope axis words", AXIS, SCOPE, "text"), ("scope legend words", GLASS_INK, SCOPE, "text"),
        ("lane name, transient", MAG, SCOPE, "text"), ("lane name, body", TEAL, SCOPE, "text"),
        ("chip label, transient", MAG, CHIP, "text"), ("chip label, body", TEAL, CHIP, "text"),
        ("chip value", GLASS_INK, CHIP, "text"), ("ghost-note caption on the glass", "#c4cfd0", SCOPE, "text"),
        ("transient beam edge", MAG, SCOPE, "ui"), ("body beam edge", TEAL, SCOPE, "ui"),
        ("input outline", mix(SCOPE, GHOST, 0.8), SCOPE, "ui"), ("dividing line", mix(SCOPE, "#c9d3d4", 0.6), SCOPE, "ui"),
        ("Length bracket", "#ffd6f0", SCOPE, "ui"),
        ("CH tag on the glass", MAG, mix(SCOPE, MAG, 0.18), "text"), ("CH tag on card", MAG_T, CARD, "text"),
        ("lane peak value", INK, CARD, "text"), ("lane peak segments", MAG, SCOPE, "ui"),
        ("model line on card", DIM, CARD, "text"), ("corner marks", RULE, CARD, "decor"), ("meter segment, lit", "#b9c4c6", SCOPE, "ui"),
    ]


TEXT = dict(
    hoy_es="Una gran pantalla de barras turquesa y rosa sin jerarquía (el cuerpo tapa el golpe), una columna de "
           "cifras como formulario («The parts now»), dos medidores casi vacíos y cuatro tarjetas genéricas con "
           "perillas pequeñas. No se ve qué parte de cada golpe es transitorio ni qué hace cada control.",
    piel_es="Se conserva: tarjeta impresa de instrumento de laboratorio (fibra de papel), osciloscopio de dos haces "
            "(transitorio magenta, cuerpo turquesa), diales numerados, píldoras, franja bajo cada nombre, filetes "
            "impresos, cifras monoespaciadas.",
    A_es="Los dos haces del osciloscopio son dos carriles: arriba el transitorio, abajo el cuerpo, separados por la "
         "línea divisoria (el nombre de la unidad). Los dos muestran los mismos golpes repartidos, en dB, con la "
         "entrada como contorno tenue; la ventana del transitorio (Length) sombreada en cada golpe con su cota "
         "«10 ms»; los triángulos sobre la línea dicen qué golpes cuentan, y la nota fantasma «Under sensitivity» "
         "se queda en el cuerpo. Los controles de cada parte van a su lado, en su fila: Gain grande (−24…+24 dB "
         "impreso), Comp, Tilt y Solo. Las cifras vivas pasan a fichas en cada carril. Abajo, Detection (Zero "
         "latency / Look-ahead con su latencia, Sensitivity, Length) y Output con medidores In/Out.",
    B_es="Un golpe grande arriba, repartido en sus dos partes (suman la entrada); debajo, dos tiras de canal en "
         "espejo — Transitorio a la izquierda, Cuerpo a la derecha, Gain grande hacia fuera — con Detection y "
         "Output en el centro, sobre la línea divisoria.",
    why_es="A pone cada parte junto a sus controles (se ve qué toca cada perilla) y enseña la sensibilidad y la "
           "duración sobre los golpes; B es simétrica y clara, pero un solo golpe dice menos que un compás y el "
           "cuerpo se ve muy fino en escala lineal.",
    fault_en="teal and pink bars without hierarchy (the body hides the hit), a readout column like a form, "
             "generic cards with small dials",
    A_en="«Dos carriles» — the dual-beam scope as two lanes (transient above, body below the dividing line), each "
         "lane's Gain/Comp/Tilt/Solo beside it; Sensitivity shown by which hits count, Length as a shaded window "
         "and a bracket; Detection and Output with meters at the foot",
    B_en="«Mesa partida» — one large split hit on top; mirrored Transient and Body strips with Detection and Output "
         "on the dividing line",
    why_en="A ties each part to its controls row by row and draws Sensitivity and Length on the hits; B is tidy "
           "but one hit says less and the body is thin on a linear scale",
)


PASSES = [
    dict(n=1, lenses=(4, 3, 4, 4, 4), score=7.6,
         changed=["the approved A as first drawn: two lanes, each lane's controls beside it, Detection foot"],
         still=["empty corner above Comp / Tilt in each lane card", "Peak chips crowd the scope's corners",
                "cards plain: little of the printed lab card", "lane Gain barely leads", "Night only darker"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["each lane card gets its peak meter in the lane's colour (fills the corner)",
                  "CH1 / CH2 tags on the glass and on the cards (dual-beam scope)",
                  "«Hits taken 3 of 4» shows Sensitivity at work", "printed cards: fibre and corner marks",
                  "Gain r 42"],
         still=["Night only darker", "In / Out scale crowds «−12 0 dB»", "scope reads as a plain dark box"]),
    dict(n=3, lenses=(5, 4, 5, 5, 5), score=9.6,
         changed=["Night: beams bloom, scope light on the card, darker cards", "meter scale «dBFS −48 … 0»"],
         still=["the scope is still a plain box, not a tube", "empty strip under the meters"]),
    dict(n=4, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["graticule ticks on each beam's centre", "tube glass: reflection and inner rim",
                  "printed model line under the meters"],
         still=["between hits the transient's floor draws as a bright magenta trace: reads as signal"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["beam edges only where the part has level; the floor is a quiet line"],
         still=[]),
    dict(n=6, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["integrator's rescore on the house text rule, no drawing change"],
         still=["axis numbers, knob scales and chip captions at 9.5–10 px (house minimum): L 4"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word, number and unit at >= 11 px (A only; B keeps its sizes): scope axes, chips, "
                  "legend, CH tags, «Under sensitivity», lane PEAK and dBFS, knob scale numbers, units, pills, "
                  "Solo, the latency note, In/Out and their scale; section and lane names at 11.5 px",
                  "re-spaced: chips sized for the larger captions, legend moved right, lane meter re-spaced",
                  "merged: the meter scale is «−48 · −24 · 0 dBFS» (−12 and the loose «dBFS» dropped); the "
                  "model line shortened to «TRANSIENT / BODY SPLITTER» so it clears Output's well",
                  "checked in the SVGs: no font-size under 11 in any theme; Spanish captions measured with "
                  "the real fonts fit"],
         still=[]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["measured with measure2 in all three themes. Covered data: the «Under sensitivity» chip on "
                  "the transient lane (81 + 123 points) and the glass reflection drawn over the traces (5 113) "
                  "-> the caption moved to the dividing strip beside its hollow mark, the reflection under the "
                  "traces -> none. LENGTH, COMP and HITS TAKEN measured clear",
                  "knobs: Slate and Night 84 / 44 / 52 px visible; Paper 54 / 28 / 33 (silver skirt on the "
                  "light card) -> the skirt's edge 1.4 px, #5d6168 on Paper (in pairs()): now 85 / 45 / 53",
                  "density: 21 -> 20 items in the transient lane card against a median of 6.5 (the card's CH "
                  "tag and Gain's ±12 numbers dropped); earned: one lane's whole control set",
                  "the body lane's fill lightened (edges 0.5, centre 0.14, was 0.75 / 0.35): the body is most of "
                  "the sound, and its long block no longer outweighs the hits; its lit edges carry it"],
         still=[]),
]


def main():
    for th in ("slate", "paper", "night"):
        tag = "A" if th == "slate" else f"A-{th}"
        print(save(option_a(th), UNIT, tag))
    print(save(option_b(), UNIT, "B"))
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, None, DIRS, details=[
        ("slate", (14, 46, 614, 456), "Slate: los dos carriles y la línea divisoria"),
        ("slate", (618, 46, 992, 456), "Slate: cada parte con sus controles"),
        ("paper", (14, 46, 614, 300), "Paper: el carril del transitorio"),
        ("night", (14, 460, 992, 614), "Night: Detection y Output"),
    ], note="Misma ventana (1000 × 640) y mismo marco real; solo se redibuja el cuerpo. B se muestra en Slate.")


if __name__ == "__main__":
    main()
