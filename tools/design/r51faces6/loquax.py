"""Loquax (the vocoder, 1340 × 900) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side_fxa.rs LOQUAX): a studio vocoder's console — brushed aluminium,
its bands a column of green light on a phosphor screen (the voice lighting them), the carrier's
second voice a violet; chicken-head knobs, rockers, an engraved plate, rules, screws; the object
the voice speaks into (today's gooseneck microphone).

A «La costura» (pick): one phosphor glass split by a seam, and the seam is the frequency axis.
    Above it what each band says now — the vocoded output, green cells lit from the seam up,
    the peak held — with the band levels as short bars to draw across the columns and the
    formant's ticks along the top; below it, mirrored, what the carrier gives each band
    (violet). At the left the microphone rises from the seam into the voice's half with its
    needle and lamps (consonant, hold); the carrier hangs below it — the robot's note on a
    small keyboard, its needle and lamp. The deck follows the seam: Voice (followers,
    character with Formant the hero, consonants), Carrier (where it comes from, who speaks,
    through, the oscillators), its voices (unison, envelope, robot), and Bands with Output
    (Mix the second hero).
B «Rack del 70»: a 70s vocoder rack — a row of sixteen band faders with their LEDs lit by the
    voice as the hero, the microphone plugged into the front, the knobs in two rows.
"""
import math
import random

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "loquax"
NAME_ES = "Loquax (vocoder)"
DIRS = {"A": "«La costura»", "B": "«Rack del 70»"}
PICK = "A"
W, H = 1340, 900
TOP, BOT = 38, 876


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The screen is phosphor-dark in every theme (Display::Phosphor).
GLASS, GLASS_HI = "#081709", "#0e2611"
G_GRID = "#1d3b22"
G_INK, G_DIM = "#d9f5dc", "#9cc5a2"
GREEN, GREEN_HI, GREEN_OFF = "#5ad36c", "#b6f5bf", "#163a1d"
VIO, VIO_HI, VIO_OFF = "#c58ce0", "#ecd0f7", "#2c1835"
THEMES = {
    "slate": dict(GLOW=0, CASE="#131a1c", PLATE="#36434a", PLATE_LO="#2b353b", EDGE="#0b1113", INK="#f2f7f9",
                  LABEL="#dde7ec", DIM="#a7b6bd", ACC="#62d675", ACC_T="#7fe08f", VIO_T="#e0b0f2",
                  WELL="#0b1012", WELL_EDGE="#000000", KEY="#28323a", KEY_ON="#46545c", RULE="#8fa0a8",
                  VK="#c58ce0", BODY="#17191c", RIM="#8f9aa1", TICK="#c3ced4", TRACK="#1e262b", NOTCH="#e3ecf0", SHADE=0.40),
    "paper": dict(GLOW=0, CASE="#a3cde1", PLATE="#d6e6ee", PLATE_LO="#c6dae4", EDGE="#6f97ab", INK="#0a1a22",
                  LABEL="#10232c", DIM="#3c5866", ACC="#1d7a33", ACC_T="#1a6e2e", VIO_T="#6e2f8c",
                  WELL="#f7fbfd", WELL_EDGE="#7f9fb0", KEY="#e4eef3", KEY_ON="#ffffff", RULE="#4f6f7e",
                  VK="#7a3f9a", BODY="#1c1f22", RIM="#1c1f22", TICK="#2e4450", TRACK="#a9c1cd", NOTCH="#163040", SHADE=0.14),
    "night": dict(GLOW=1, CASE="#060e11", PLATE="#21394a", PLATE_LO="#1a2e3b", EDGE="#04090c", INK="#eef6fa",
                  LABEL="#d6e5ed", DIM="#a2b8c4", ACC="#62d675", ACC_T="#7fe08f", VIO_T="#e0b0f2",
                  WELL="#061017", WELL_EDGE="#000000", KEY="#1b2d39", KEY_ON="#33505f", RULE="#86a1b0",
                  VK="#c58ce0", BODY="#14171a", RIM="#86939b", TICK="#bccbd3", TRACK="#132330", NOTCH="#e2edf2", SHADE=0.5),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the laws
# Today's state (the starting preset, Robot: mix 100 %, robot on, 16 bands, out +0.5 dB; the
# rest at their defaults): a sung /a/ on A2 (harmonics of 110 Hz under formants at 700, 1 220
# and 2 600 Hz — loquax.rs demo_feed) speaks through it; the carrier is the synthesiser, the
# robot's drone on C3 (saw 100 %, noise 4 %, three copies ±12 ct). The bank: 16 bands from
# 100 Hz to 8 kHz, log-spaced (cantus_dsp::loquax::bank::layout), order 6, width 1.00×.
N_BANDS, LO, HI = 16, 100.0, 8000.0


def centres(n=N_BANDS, lo=LO, hi=HI):
    return [lo * (hi / lo) ** (i / (n - 1)) for i in range(n)]


def edges(c):
    """A band's edges: half-way (geometric) to its neighbours, width 1.00×."""
    r = (HI / LO) ** (1 / (N_BANDS - 1))
    return c / math.sqrt(r), c * math.sqrt(r)


def voice_db(lo, hi):
    """The sung /a/'s energy in [lo, hi): its harmonics of 110 Hz under the three formants."""
    bump = lambda f, c, w: 1.0 / (1.0 + ((f - c) / w) ** 2)
    e = 0.0
    for h in range(1, 120):
        f = 110.0 * h
        if lo <= f < hi:
            a = 0.05 * (bump(f, 700, 130) + 0.6 * bump(f, 1220, 140) + 0.3 * bump(f, 2600, 220))
            e += a * a
    return 10 * math.log10(e + 1e-9)


def carrier_db(lo, hi):
    """The robot's drone on C3: a saw (1/n) and 4 % noise, in [lo, hi)."""
    f0 = 130.81
    e = 0.0
    for h in range(1, 200):
        f = f0 * h
        if lo <= f < hi:
            e += (1.0 / h) ** 2
    e += 0.04 ** 2 * (hi - lo) / 20000.0 * 40
    return 10 * math.log10(e + 1e-9)


def bank():
    """Per band: its centre, the carrier's level, the output's (voice envelope × carrier), both
    in dB under the loudest output band at −6 dB (the screen's −54 … 0 dB)."""
    cs = centres()
    v = [voice_db(*edges(c)) for c in cs]
    k = [carrier_db(*edges(c)) for c in cs]
    vmax, kmax = max(v), max(k)
    out = [(a - vmax) + 0.5 * (b - kmax) for a, b in zip(v, k)]
    omax = max(out)
    out = [o - omax - 6 for o in out]
    car = [b - kmax - 4 for b in k]
    return cs, out, car


def _log(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def _lin(v, lo, hi):
    return (v - lo) / (hi - lo)


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, mix(CASE, "#ffffff", 0.04)), (1, mix(CASE, "#000000", 0.10))]))


def panel(s, x, y, w, h, r=6):
    """A brushed aluminium card (Material::Brushed): fine horizontal grain, a lit top edge."""
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PLATE), (1, PLATE_LO)]), stroke=EDGE, sw=1)
    for yy in range(int(y) + 3, int(y + h) - 2, 2):
        s.line(x + 2, yy, x + w - 2, yy, "#ffffff" if THEME != "paper" else "#000000", 0.4,
               op=0.025 if THEME != "paper" else 0.02)
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.12 if THEME != "paper" else 0.7)


def heading(s, x, y, text, w, col=None, size=12):
    """An engraved section name with its printed rule (Plate::Engraved, Case::Upper, 0.12)."""
    s.rect(x, y - 10, 3, 12, 1.2, fill=col or ACC)
    s.text(x + 9, y, text, size, LABEL, SANS, 600, track=0.12, upper=True)
    rx = x + 9 + tw(text.upper(), size, SANS, 600, 0.12) + 10
    if rx < x + w:
        s.line(rx, y - 4, x + w, y - 4, RULE, 0.8, op=0.5)


def sub(s, x, y, text):
    """A small printed caption over a group of controls (today's «WHO SPEAKS»)."""
    s.text(x, y, text, 11, DIM, SANS, 600, track=0.08, upper=True)


def chicken(s, cx, cy, rb, v, default=None, ticks=11, col=None):
    """KnobShape::ChickenHead: a dark body with a lit rim, the tapered head pointing; a printed
    scale of ticks; the value as an arc from the parameter's default; the kit's notch at the
    default when it is not an end."""
    col = col or ACC
    R = rb + 4
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, rb + 7, a)
        x1, y1 = pt(cx, cy, rb + (11 if i in (0, ticks - 1) else 9.5), a)
        s.line(x0, y0, x1, y1, TICK, 1.1, op=0.85)
    s.path(arc(cx, cy, R, ang(0), ang(1)), stroke=TRACK, sw=2.4, extra=' stroke-linecap="round"')
    if default is not None and abs(v - default) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, default)), ang(max(v, default))), stroke=col, sw=2.6,
               extra=' stroke-linecap="round"')
    if default is not None and 0.002 < default < 0.998:
        x0, y0 = pt(cx, cy, rb + 6, ang(default))
        x1, y1 = pt(cx, cy, rb + 12.5, ang(default))
        s.line(x0, y0, x1, y1, NOTCH, 1.6)
    s.circle(cx, cy + 1.5, rb, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, rb, fill=s.rad([(0, mix(BODY, "#ffffff", 0.22)), (1, BODY)], cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, rb - 0.7, fill="none", stroke=RIM, sw=1.4)
    a = ang(v)
    tip = pt(cx, cy, rb + 2, a)
    l1 = pt(cx, cy, rb * 0.36, a + math.pi / 2)
    l2 = pt(cx, cy, rb * 0.36, a - math.pi / 2)
    tail = pt(cx, cy, rb * 0.62, a + math.pi)
    s.poly([tip, l1, tail, l2], fill=s.lin([(0, mix(BODY, "#ffffff", 0.32)), (1, mix(BODY, "#ffffff", 0.08))]),
           closed=True, stroke="#000000", sw=0.6)
    x0, y0 = pt(cx, cy, rb * 0.1, a)
    s.line(x0, y0, tip[0] - 2.5 * math.cos(a), tip[1] - 2.5 * math.sin(a), "#f4efe2", 1.8)
    s.circle(cx, cy, max(2.4, rb * 0.13), fill=s.rad([(0, "#c9cfd4"), (1, "#5d646a")], cx=0.4, cy=0.35))


def value(s, cx, y, val, unit, size=12.5, ink=None):
    ink = ink or INK
    vw = tw(val, size, SANS, 500)
    uw = tw(unit, 11, SANS, 500) + 3 if unit else 0
    x0 = cx - (vw + uw) / 2
    s.text(x0, y, val, size, ink, SANS, 500)
    if unit:
        s.text(x0 + vw + 3, y, unit, 11, DIM, SANS, 500)


def cell(s, cx, top, label, v, default, val, unit, rb=19, col=None):
    """Name over the knob, its value in a recessed well under it."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 26 + rb
    chicken(s, cx, cy, rb, v, default, col=col)
    ww = max(54, tw(val + unit, 12.5, SANS, 500) + 18)
    well(s, cx - ww / 2, cy + rb + 13, ww, 20, 3, ground=WELL, edge=WELL_EDGE)
    value(s, cx, cy + rb + 27.5, val, unit)
    return cy


def rocker(s, x, y, w, h, labels, chosen, size=12, widths=None, col=None):
    """SwitchShape::Rocker: a dark trough, the chosen face pressed and lit with its lamp."""
    col = col or ACC
    s.rect(x, y, w, h, 4, fill=mix(KEY, "#000000", 0.35), stroke=EDGE, sw=0.8)
    xs = [x]
    for k in (widths or [w / len(labels)] * len(labels)):
        xs.append(xs[-1] + k)
    for i, lab in enumerate(labels):
        a, b = xs[i], xs[i + 1]
        if i == chosen:
            s.rect(a + 2, y + 2, b - a - 4, h - 4, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.10)), (1, KEY_ON)]),
                   stroke=col, sw=0.9)
            s.line(a + 8, y + h - 4, b - 8, y + h - 4, col, 1.8)
        elif i and i != chosen + 1:
            s.line(a, y + 6, a, y + h - 6, DIM, 0.8, op=0.45)
        s.text((a + b) / 2, y + h / 2 + size * 0.34, lab, size, INK if i == chosen else LABEL, SANS,
               600 if i == chosen else 500, "middle")


def lamp(s, cx, cy, on, col, r=4.5):
    if on:
        s.circle(cx, cy, r * 2.4, fill=s.rad([(0, col, 0.5), (1, col, 0)]))
        s.circle(cx, cy, r, fill=s.rad([(0, "#ffffff"), (0.4, col), (1, mix(col, "#000000", 0.35))], cx=0.4, cy=0.35))
    else:
        s.circle(cx, cy, r, fill="#1a1f22", stroke="#000", sw=0.6)


# ------------------------------------------------------------------ the glass
GX0, GY0, GX1, GY1 = 16, 44, 1324, 420
SEAM0, SEAM1 = 224, 244            # the seam: the frequency axis between the halves
BX0, BX1 = 318, 1306               # the bank
OUT0, OUT1 = 90, 216               # the output's cells (top half), from the seam up
CAR0, CAR1 = 252, 378              # the carrier's cells (bottom half), from the seam down
CELLS = 18                         # 3 dB a cell, −54 … 0 dB


def bx(f):
    return BX0 + (BX1 - BX0) * math.log(f / 80.0) / math.log(10000.0 / 80.0)


def bezel(s):
    """The machined bezel round the screen (today's), four screws."""
    s.rect(GX0 - 6, GY0 - 6, GX1 - GX0 + 12, GY1 - GY0 + 12, 9,
           fill=s.lin([(0, "#a4aab0"), (0.5, "#80868c"), (1, "#5b6167")]), stroke="#2a2e32", sw=1)
    s.rect(GX0, GY0, GX1 - GX0, GY1 - GY0, 5, fill=s.lin([(0, GLASS_HI), (1, GLASS)]), stroke="#000", sw=1)
    for x, y in ((GX0 - 1, GY0 - 1), (GX1 + 1, GY0 - 1), (GX0 - 1, GY1 + 1), (GX1 + 1, GY1 + 1)):
        screw(s, x, y, 3.4)
    # phosphor scanlines, faint
    for y in range(GY0 + 3, GY1, 3):
        s.line(GX0 + 1, y, GX1 - 1, y, "#000000", 0.6, op=0.18)


def needle(s, x, y, w, h, label, db, col, ink):
    """A needle meter in its own window (dBFS −40 … 0), the reading under it."""
    s.rect(x, y, w, h, 4, fill=mix(GLASS, "#000000", 0.35), stroke=G_GRID, sw=1)
    cx, cy, R = x + w / 2, y + h - 14, h - 36
    a0, a1 = math.radians(215), math.radians(325)
    s.path(arc(cx, cy, R, a0, a1), stroke=G_DIM, sw=1.2)
    for i, d in enumerate((-40, -30, -20, -10, 0)):
        a = a0 + (a1 - a0) * (d + 40) / 40
        x0, y0 = pt(cx, cy, R, a)
        x1, y1 = pt(cx, cy, R + 6, a)
        s.line(x0, y0, x1, y1, G_DIM, 1.2)
        lx, ly = pt(cx, cy, R + 15, a)
        s.text(lx, ly + 4, str(d), 11, G_DIM, SANS, 500, "middle")
    s.path(arc(cx, cy, R, a0 + (a1 - a0) * 0.75, a1), stroke="#e0524f", sw=2.4)
    a = a0 + (a1 - a0) * (db + 40) / 40
    tx, ty = pt(cx, cy, R + 2, a)
    s.line(cx, cy, tx, ty, col, 1.8)
    s.circle(cx, cy, 4, fill="#2a2e32")
    s.text(x + 8, y + h - 8, label, 11, ink, SANS, 600, track=0.08, upper=True)
    s.text(x + w - 8, y + h - 8, f"{db:+.0f} dB".replace("+", "−") if db < 0 else f"{db:.0f} dB", 11.5, G_INK,
           MONO, 500, "end")


def microphone(s, cx, base_y, top_y):
    """Today's gooseneck: a chrome socket on the seam, the coiled neck, the grille's capsule
    with its on-air lamp; the sound's arcs follow the voice."""
    s.rect(cx - 30, base_y - 6, 60, 8, 3, fill=s.lin([(0, "#d9dde1"), (1, "#7b8288")]))
    s.rect(cx - 12, base_y - 22, 24, 17, 3, fill=s.lin([(0, "#c8ced3"), (0.5, "#f1f3f5"), (1, "#7d848a")], x2=1, y2=0))
    neck = []
    for i in range(0, 41):
        t = i / 40
        neck.append((cx + 14 * math.sin(t * math.pi) * (1 - t), base_y - 22 - (base_y - 22 - (top_y + 62)) * t))
    s.poly(neck, stroke="#2a2e32", sw=9)
    s.poly(neck, stroke="#6a7177", sw=6)
    for x, y in neck[::2]:
        s.line(x - 4, y, x + 4, y, "#9aa1a7", 1.0, op=0.8)
    s.rect(cx - 8, top_y + 56, 16, 10, 2, fill="#9ba2a8")
    s.rect(cx - 22, top_y, 44, 60, 20, fill=s.lin([(0, "#3a4045"), (0.5, "#1a1d20"), (1, "#0c0e10")], x2=1, y2=0),
           stroke="#4d545a", sw=1.2)
    for k in range(9):
        y = top_y + 8 + k * 5.5
        s.line(cx - 18, y, cx + 18, y, "#5b6268", 0.8, op=0.7)
    lamp(s, cx, top_y + 46, True, GREEN, 3.2)
    for k, r in enumerate((30, 40, 50)):
        s.path(arc(cx, top_y + 28, r, math.radians(190), math.radians(230)), stroke=GREEN, sw=1.4,
               op=0.55 - k * 0.15)


def keyboard(s, x, y, w, lit):
    """One octave from C3, the robot's note lit violet."""
    kw = w / 7
    for i in range(7):
        on = i == 0 and lit
        s.rect(x + i * kw, y, kw - 1, 34, 2, fill=VIO if on else "#d9dde2", stroke="#000", sw=0.6)
    for i in (0, 1, 3, 4, 5):
        s.rect(x + (i + 1) * kw - kw * 0.3, y, kw * 0.6, 20, 1.5, fill="#16191c")
    s.text(x + kw / 2, y + 30, "C3", 11, "#2a0f36", SANS, 600, "middle")


def left_column(s, es=False):
    """The voice's half (microphone, needle, lamps) over the seam, the carrier's under it."""
    microphone(s, 78, SEAM1 - 6, 62)
    s.text(78, SEAM0 - 4 - 2, "", 11, G_INK, SANS, 600, "middle")
    needle(s, 146, 56, 156, 104, "Voz" if es else "Voice", -14, GREEN_HI, GREEN)
    s.text(146, 182, ("Esta pista" if es else "This track"), 11.5, G_INK, SANS, 500)
    for k, (en, es_, on) in enumerate((("Consonant", "Consonante", False), ("Hold", "Retener", False))):
        lx = 146 + k * 86
        lamp(s, lx + 6, 204, on, GREEN)
        s.text(lx + 16, 208, es_ if es else en, 11, G_DIM, SANS, 500)
    # the carrier's half
    keyboard(s, 34, 262, 92, True)
    lamp(s, 40, 318, True, VIO)
    s.text(50, 322, "Robot", 11, G_DIM, SANS, 500)
    needle(s, 146, 256, 156, 104, "Portadora" if es else "Carrier", -1, VIO_HI, VIO)
    s.text(34, 384, ("El sintetizador, tocado por notas" if es else "The synthesiser, played by notes"), 11.5, G_INK,
           SANS, 500)
    s.text(34, 404, ("Zumbido del robot Do3" if es else "Robot drone C3"), 11.5, VIO_HI, SANS, 500)
    s.line(312, GY0 + 8, 312, GY1 - 8, G_GRID, 1)


def cells_col(s, x, w, y_from, y_to, level, col, col_hi, off, up=True, peak=None):
    """A band's ladder of fine cells from the seam: lit to its level (−54 … 0 dB), the peak held."""
    ch = (abs(y_to - y_from)) / CELLS
    lit = max(0, min(CELLS, int(round((level + 54) / 3))))
    pk = None if peak is None else max(0, min(CELLS - 1, int(round((peak + 54) / 3)) - 1))
    for i in range(CELLS):
        yy = (y_from - (i + 1) * ch) if up else (y_from + i * ch)
        on = i < lit
        c = col if on else off
        if pk is not None and i == pk:
            c = col_hi
        s.rect(x, yy + 0.8, w, ch - 1.6, 1, fill=c, op=1.0 if (on or i == pk) else 0.9)


def bank_glass(s, es=False):
    cs, out, car = bank()
    r = (HI / LO) ** (1 / (N_BANDS - 1))
    # captions: the halves named, the formant's ticks named
    s.text(BX0, 66, "LAS BANDAS, ENCENDIDAS POR LA VOZ" if es else "THE BANDS, LIT BY THE VOICE", 11.5, G_INK,
           SANS, 600, track=0.08)
    s.text(BX1, 66, "Formante +0.0 st" if es else "Formant +0.0 st", 11.5, G_DIM, SANS, 500, "end")
    s.text(BX0, GY1 - 10, "LO QUE LA PORTADORA DA A CADA BANDA" if es else "WHAT THE CARRIER GIVES EACH BAND",
           11.5, VIO_HI, SANS, 600, track=0.08)
    s.text(BX1, GY1 - 10, ("Bandas 16 · orden 6" if es else "Bands 16 · order 6"), 11.5, G_DIM, SANS, 500, "end")
    # the seam: the frequency axis
    s.rect(BX0 - 4, SEAM0, BX1 - BX0 + 8, SEAM1 - SEAM0, 2, fill="#030a04")
    for f, lab in ((100, "100 Hz"), (300, "300 Hz"), (1000, "1 kHz"), (3000, "3 kHz"), (8000, "8 kHz")):
        s.text(bx(f), SEAM1 - 6, lab, 11, G_DIM, SANS, 500, "middle")
    data_open(s)
    if GLOW:
        bl = s.uid("bl")
        s.defs.append(f'<filter id="{bl}" x="-30%" y="-30%" width="160%" height="160%">'
                      f'<feGaussianBlur stdDeviation="5"/></filter>')
        for i, c in enumerate(cs):
            lo_, hi_ = c / math.sqrt(r), c * math.sqrt(r)
            x0, x1 = bx(lo_) + 3, bx(hi_) - 3
            lit_h = (OUT1 - OUT0) * max(0.0, (out[i] + 54) / 54)
            s.rect(x0, OUT1 - lit_h, x1 - x0, lit_h, 2, fill=GREEN, op=0.35, filt=f"url(#{bl})")
    for i, c in enumerate(cs):
        lo_, hi_ = c / math.sqrt(r), c * math.sqrt(r)
        x0, x1 = bx(lo_) + 3, bx(hi_) - 3
        cells_col(s, x0, x1 - x0, OUT1, OUT0, out[i], GREEN, GREEN_HI, GREEN_OFF, up=True, peak=out[i] + 3)
        cells_col(s, x0, x1 - x0, CAR0, CAR1, car[i], VIO, VIO_HI, VIO_OFF, up=False)
    data_close(s)
    # the band levels (b0 … b15, 0 dB): a short bar across each column's top, drawn by dragging;
    # the formant's ticks along the top: the analysis bands (green) and the synthesis bands
    # (violet), shifted by the formant — at +0.0 st they meet
    for i, c in enumerate(cs):
        lo_, hi_ = c / math.sqrt(r), c * math.sqrt(r)
        x0, x1 = bx(lo_) + 3, bx(hi_) - 3
        s.line(x0 - 1, OUT0 - 6, x1 + 1, OUT0 - 6, "#f2f7f2", 2.2)
        s.line(bx(c), 72, bx(c), 80, GREEN, 1.6)
        s.line(bx(c) + 0.0, 80, bx(c) + 0.0, 84, VIO, 1.6)


# ------------------------------------------------------------------ the deck
DY0, DY1 = 432, 870


def deck(s, es=False):
    T = (lambda en, es_: es_ if es else en)
    cols = [(16, 362), (386, 330), (724, 296), (1028, 296)]
    for x, w in cols:
        panel(s, x, DY0, w, DY1 - DY0)
    # VOICE: followers, character (Formant the hero), consonants
    x, w = cols[0]
    heading(s, x + 12, DY0 + 24, T("Followers", "Seguidores"), w - 24)
    cell(s, x + 46, DY0 + 32, T("Attack", "Ataque"), _log(2, 0.1, 100), _log(2, 0.1, 100), "2.0", "ms")
    cell(s, x + 122, DY0 + 32, T("Release", "Liberación"), _log(40, 5, 1000), _log(40, 5, 1000), "40.0", "ms")
    sub(s, x + 184, DY0 + 52, T("Hold", "Retener"))
    rocker(s, x + 184, DY0 + 62, 160, 28, [T("Off", "Apagado"), T("On", "Encendido")], 0)
    y2 = DY0 + 150
    heading(s, x + 12, y2 + 18, T("Character", "Carácter"), w - 24)
    cell(s, x + 54, y2 + 26, T("Formant", "Formante"), 0.5, 0.5, "+0.0", "st", rb=27)
    for i, (en, es_, v, d, val, u) in enumerate((("Band shift", "Desplazar", 0.5, 0.5, "0.00", ""),
                                                 ("Tilt", "Inclinación", 0.5, 0.5, "+0.0", "dB"),
                                                 ("Flatten", "Aplanar", 1.0, 1.0, "100", "%"),
                                                 ("Spread", "Apertura", 0.0, 0.0, "0", "%"))):
        cell(s, x + 128 + i * 64, y2 + 34, T(en, es_), v, d, val, u, rb=19)
    y3 = DY0 + 300
    heading(s, x + 12, y3 + 18, T("Consonants", "Consonantes"), w - 24)
    cell(s, x + 40, y3 + 26, T("Sibilance", "Sibilancia"), 0.5, 0.5, "50", "%", rb=19)
    cell(s, x + 104, y3 + 26, T("Corner", "Corte"), _log(5000, 2000, 12000), _log(5000, 2000, 12000), "5.0", "kHz",
         rb=19)
    sub(s, x + 146, y3 + 44, T("When", "Cuándo"))
    rocker(s, x + 146, y3 + 54, 136, 28, [T("Always", "Siempre"), T("Consonants", "Consonantes")], 1,
           widths=[54, 82], size=11.5)
    cell(s, x + 322, y3 + 26, T("Noise", "Ruido"), 0.5, 0.5, "50", "%", rb=19)
    # CARRIER: where it comes from; who speaks (and how much carrier passes through); the oscillators
    x, w = cols[1]
    heading(s, x + 12, DY0 + 24, T("Carrier", "Portadora"), w - 24, col=VK)
    rocker(s, x + 12, DY0 + 40, w - 24, 30, [T("Sidechain", "Cadena lateral"), T("Synthesiser", "Sintetizador"),
                                             T("Both", "Ambas")], 1, col=VK, widths=[96, 114, w - 24 - 210])
    y2 = DY0 + 96
    heading(s, x + 12, y2 + 18, T("Who speaks", "Quién habla"), w - 24, col=VK)
    rocker(s, x + 12, y2 + 52, 196, 30, [T("This track", "Esta pista"), T("Sidechain", "Cadena lateral")], 0, col=VK)
    cell(s, x + 268, y2 + 26, T("Through", "Directa"), 0.0, 0.0, "0", "%", rb=19, col=VK)
    y3 = DY0 + 240
    heading(s, x + 12, y3 + 18, T("Oscillators", "Osciladores"), w - 24, col=VK)
    for i, (en, es_, v, d, val, u) in enumerate((("Saw", "Sierra", 1.0, 1.0, "100", "%"),
                                                 ("Pulse", "Pulso", 0.0, 0.0, "0", "%"),
                                                 ("Width", "Ancho", _lin(0.3, 0.05, 0.5), _lin(0.3, 0.05, 0.5), "30",
                                                  "%"),
                                                 ("Noise", "Ruido", 0.04, 0.04, "4", "%"),
                                                 ("Octave", "Octava", 0.5, 0.5, "0", ""))):
        cell(s, x + 38 + i * 63, y3 + 40, T(en, es_), v, d, val, u, rb=19, col=VK)
    # the wave the oscillators make: one cycle of the mix (saw, pulse at its width, noise)
    wy, wx0, wx1 = y3 + 166, x + 24, x + w - 24
    s.rect(wx0 - 8, wy - 24, wx1 - wx0 + 16, 42, 4, fill=GLASS, stroke=G_GRID, sw=1)
    data_open(s)
    rnd = random.Random(3)
    pts = []
    for i in range(0, int(wx1 - wx0) + 1):
        ph = (i / (wx1 - wx0) * 2) % 1.0
        v = (1 - 2 * ph) * 1.0 + 0.0 * (1 if ph < 0.3 else -1) + 0.04 * rnd.uniform(-1, 1)
        pts.append((wx0 + i, wy - 3 - v * 14))
    s.poly(pts, stroke=VIO, sw=1.4)
    data_close(s)
    # ITS VOICES: unison, envelope, robot
    x, w = cols[2]
    heading(s, x + 12, DY0 + 24, T("Unison", "Unísono"), w - 24, col=VK)
    for i, (en, es_, v, d, val, u) in enumerate((("Copies", "Copias", _lin(3, 1, 7), _lin(3, 1, 7), "3", ""),
                                                 ("Detune", "Desafinar", 0.12, 0.12, "+12", "ct"),
                                                 ("Spread", "Apertura", 0.5, 0.5, "50", "%"))):
        cell(s, x + 54 + i * 94, DY0 + 32, T(en, es_), v, d, val, u, rb=19, col=VK)
    y2 = DY0 + 150
    heading(s, x + 12, y2 + 18, T("Envelope", "Envolvente"), w - 24, col=VK)
    for i, (en, es_, v, d, val, u) in enumerate((("Attack", "Ataque", _log(5, 0.5, 2000), _log(5, 0.5, 2000), "5.0",
                                                  "ms"),
                                                 ("Release", "Liberación", _log(180, 5, 5000), _log(180, 5, 5000),
                                                  "180", "ms"),
                                                 ("Level", "Nivel", _lin(-6, -48, 12), _lin(-6, -48, 12), "−6.0",
                                                  "dB"))):
        cell(s, x + 54 + i * 94, y2 + 26, T(en, es_), v, d, val, u, rb=19, col=VK)
    y3 = DY0 + 300
    heading(s, x + 12, y3 + 18, "Robot", w - 24, col=VK)
    rocker(s, x + 12, y3 + 46, 132, 30, [T("Off", "Apagado"), T("On", "Encendido")], 1, col=VK)
    cell(s, x + 186, y3 + 26, T("Note", "Nota"), _lin(48, 24, 96), _lin(48, 24, 96), "C3" if not es else "Do3", "",
         rb=19, col=VK)
    cell(s, x + 254, y3 + 26, T("Gate", "Puerta"), _lin(-45, -80, 0), _lin(-45, -80, 0), "−45.0", "dB", rb=19,
         col=VK)
    # BANDS
    x, w = cols[3]
    heading(s, x + 12, DY0 + 24, T("Bands", "Bandas"), w - 24)
    cell(s, x + 44, DY0 + 32, T("Bands", "Bandas"), _lin(16, 8, 64), _lin(32, 8, 64), "16", "")
    cell(s, x + 112, DY0 + 32, T("Lowest", "Más grave"), _log(100, 40, 1000), _log(100, 40, 1000), "100", "Hz")
    cell(s, x + 184, DY0 + 32, T("Highest", "Más aguda"), _log(8000, 1500, 18000), _log(8000, 1500, 18000), "8.0",
         "kHz")
    cell(s, x + 252, DY0 + 32, T("Width", "Anchura"), _lin(1.0, 0.5, 2.0), _lin(1.0, 0.5, 2.0), "1.00", "×")
    y2 = DY0 + 150
    heading(s, x + 12, y2 + 18, T("Slope", "Pendiente"), w - 24)
    rocker(s, x + 12, y2 + 40, w - 24, 30, [T("Order 4", "Orden 4"), T("Order 6", "Orden 6"),
                                              T("Order 8", "Orden 8")], 1)
    y3 = DY0 + 250
    heading(s, x + 12, y3 + 18, T("Output", "Salida"), w - 24)
    cell(s, x + 82, y3 + 44, T("Mix", "Mezcla"), 1.0, 0.0, "100", "%", rb=30)
    cell(s, x + 214, y3 + 56, T("Output", "Salida"), _lin(0.5, -24, 24), 0.5, "+0.5", "dB", rb=19)


def option_a(theme="slate", es=False):
    use(theme)
    s = frame(UNIT, CASE, theme=theme)
    case(s)
    bezel(s)
    left_column(s, es)
    bank_glass(s, es)
    deck(s, es)
    return s


def option_b():
    """«Rack del 70»: a vocoder rack's front — sixteen band faders with their LED ladders lit by
    the voice (the hero), the microphone plugged into the panel, the knobs in two rows."""
    use("slate")
    s = frame(UNIT, CASE)
    case(s)
    panel(s, 16, 46, W - 32, 520, r=8)
    for x in (30, W - 30):
        for y in (60, 550):
            screw(s, x, y, 4.2)
    s.text(W / 2, 82, "LOQUAX  ·  VOCODER", 16, LABEL, SANS, 600, "middle", track=0.3)
    microphone(s, 110, 420, 150)
    s.text(110, 448, "VOICE · This track", 11.5, LABEL, SANS, 600, "middle")
    cs, out, car = bank()
    x0, x1 = 230, W - 50
    cw = (x1 - x0) / N_BANDS
    data_open(s)
    for i, c in enumerate(cs):
        cx = x0 + (i + 0.5) * cw
        for k in range(14):
            on = k < int((out[i] + 54) / 54 * 14)
            s.rect(cx - 10, 330 - k * 15, 20, 11, 2, fill=GREEN if on else "#203126")
    data_close(s)
    for i, c in enumerate(cs):
        cx = x0 + (i + 0.5) * cw
        s.rect(cx - 3, 360, 6, 150, 3, fill="#0c1012")
        s.rect(cx - 13, 380, 26, 16, 3, fill=s.lin([(0, "#eceff1"), (1, "#8e959b")]))
        lab = f"{c / 1000:.1f}k" if c >= 1000 else f"{c:.0f}"
        s.text(cx, 530, lab, 11, DIM, SANS, 500, "middle")
    panel(s, 16, 576, W - 32, 292, r=8)
    for i, (lab, v, d, val, u) in enumerate((("Bands", _lin(16, 8, 64), _lin(32, 8, 64), "16", ""),
                                             ("Formant", 0.5, 0.5, "+0.0", "st"),
                                             ("Attack", _log(2, 0.1, 100), _log(2, 0.1, 100), "2.0", "ms"),
                                             ("Release", _log(40, 5, 1000), _log(40, 5, 1000), "40.0", "ms"),
                                             ("Mix", 1.0, 0.0, "100", "%"),
                                             ("Output", _lin(0.5, -24, 24), 0.5, "+0.5", "dB"))):
        cell(s, 120 + i * 220, 590, lab, v, d, val, u, rb=26)
    for i, (lab, v, d, val, u) in enumerate((("Sibilance", 0.5, 0.5, "50", "%"), ("Through", 0.0, 0.0, "0", "%"),
                                             ("Saw", 1.0, 1.0, "100", "%"), ("Detune", 0.12, 0.12, "+12", "ct"),
                                             ("Note", _lin(48, 24, 96), _lin(48, 24, 96), "C3", ""),
                                             ("Gate", _lin(-45, -80, 0), _lin(-45, -80, 0), "−45.0", "dB"))):
        cell(s, 120 + i * 220, 730, lab, v, d, val, u, rb=20, col=VIO)
    return s


def option_es():
    return option_a("slate", es=True)


def pairs():
    return [
        ("label on plate", LABEL, PLATE_LO, "text"), ("dim on plate", DIM, PLATE_LO, "text"),
        ("value on well", INK, WELL, "text"), ("unit on well", DIM, WELL, "text"),
        ("rocker word", LABEL, mix(KEY, "#000000", 0.35), "text"), ("rocker chosen", INK, KEY_ON, "text"),
        ("knob rim on plate", RIM, PLATE_LO, "ui"), ("value arc on plate", ACC, PLATE_LO, "ui"),
        ("carrier arc on plate", VK, PLATE_LO, "ui"), ("carrier heading bar", VK, PLATE, "ui"),
        ("default notch on plate", NOTCH, PLATE_LO, "ui"), ("ticks on plate", TICK, PLATE_LO, "ui"),
        ("glass word", G_INK, GLASS, "text"), ("glass dim word", G_DIM, GLASS, "text"),
        ("carrier word on glass", VIO_HI, GLASS, "text"), ("lit cell on glass", GREEN, GLASS, "ui"),
        ("lit cell on unlit", GREEN, GREEN_OFF, "ui"), ("carrier cell on unlit", VIO, VIO_OFF, "ui"),
        ("band level bar on glass", "#f2f7f2", GLASS, "ui"), ("seam label", G_DIM, "#030a04", "text"),
        ("needle on meter", GREEN_HI, mix(GLASS, "#000000", 0.35), "ui"),
        ("heading bar", ACC, PLATE, "ui"),
    ]


TEXT = dict(
    hoy_es="Un micrófono con carácter y el banco de bandas encendido por la voz, con dos agujas a la derecha y "
           "cuatro líneas que repiten las perillas; debajo, nueve tarjetas de perillas pequeñas en tres filas, sin "
           "orden entre lo que es de la voz y lo que es de la portadora.",
    piel_es="Se conserva: la consola de un vocoder de estudio — aluminio cepillado, las bandas como columnas de luz "
            "verde en una pantalla de fósforo (la voz las enciende), el violeta de la portadora como segunda voz, "
            "perillas de cabeza de gallo, balancines, placa grabada, reglas y tornillos; el micrófono de cuello de "
            "ganso de hoy.",
    A_es="Una pantalla de fósforo partida por una costura, y la costura es el eje de frecuencia. Arriba, lo que dice "
         "cada banda ahora (la salida del vocoder, celdas verdes encendidas desde la costura, el pico retenido), con "
         "el nivel de cada banda como una barra corta que se dibuja arrastrando y las marcas del formante arriba; "
         "abajo, en espejo, lo que la portadora da a cada banda (violeta). A la izquierda el micrófono sale de la "
         "costura hacia la mitad de la voz, con su aguja y sus pilotos (consonante, retener); la portadora cuelga "
         "debajo: la nota del robot en un teclado pequeño, su aguja y su piloto. La placa sigue la costura: Voz "
         "(seguidores, carácter con Formante protagonista, consonantes), Portadora (de dónde viene, quién habla, "
         "a través, osciladores con su onda), sus voces (unísono, envolvente, robot) y Bandas con Salida (Mezcla, "
         "la segunda protagonista).",
    B_es="Un rack de vocoder de los 70: dieciséis faders de banda con sus escaleras de LED encendidas por la voz "
         "como protagonista, el micrófono enchufado al panel y las perillas en dos filas.",
    why_es="A enseña lo que hace un vocoder —la voz por arriba, la portadora por abajo, la banda en la costura— y "
           "ordena las perillas igual; B es bonita pero esconde la portadora y deja fuera la mitad de los controles.",
    fault_en="a microphone and a bank with character, two needles at the right and four lines repeating the knobs; "
             "under them nine cards of small knobs in three rows, with no order between what is the voice's and "
             "what is the carrier's",
    A_en="«The seam»: one phosphor glass split by a seam that is the frequency axis — above it what each band says "
         "now (the vocoded output, green cells lit from the seam up, the peak held), the band levels as short bars "
         "to draw across the columns and the formant's ticks along the top; below it, mirrored, what the carrier "
         "gives each band (violet); at the left the microphone rises from the seam into the voice's half with its "
         "needle and lamps (consonant, hold), the carrier hangs below (the robot's note on a small keyboard, its "
         "needle and lamp); the deck follows the seam: Voice (followers, character with Formant the hero, "
         "consonants), Carrier (where from, who speaks, through, the oscillators with their wave), its voices "
         "(unison, envelope, robot), Bands with Output (Mix the second hero)",
    B_en="«70s rack»: a vocoder rack's front — sixteen band faders with their LED ladders lit by the voice as the "
         "hero, the microphone plugged into the panel, the knobs in two rows",
    why_en="A shows what a vocoder does — the voice above, the carrier below, each band on the seam — and orders "
           "the knobs the same way; B is handsome but hides the carrier and leaves half the controls out",
)
EXTRA = [("loquax-A-es.png", "A en español (Slate)")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_es(), UNIT, "A-es")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (10, 40, 660, 424), "Slate: el micrófono, la costura y la portadora"),
                     ("slate", (650, 40, 1330, 424), "Slate: las bandas, sus niveles y el formante"),
                     ("paper", (10, 428, 720, 872), "Paper: voz y portadora en la placa"),
                     ("night", (720, 428, 1330, 872), "Night: sus voces, bandas y salida")],
                    note="Misma ventana (1340 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5
# each, /10 = sum ÷ 2.5). Before any score, A was compared with today's 200 % shot control by
# control and mark by mark (batch 5's lesson).
PASSES = [
    dict(n=1, lenses=(4, 5, 4, 5, 4), score=8.8,
         changed=["First board, scored after the mark-by-mark comparison with today: the glass split by the seam "
                  "(the frequency axis), the vocoded output above in green cells with the peak held, the band levels "
                  "as bars across the column tops, the formant's ticks, the carrier's share of each band mirrored "
                  "below in violet (from the saw's harmonics of C3 and 4 % noise); the microphone rising from the "
                  "seam with the voice's needle (−14 dB), Consonant and Hold lamps; the carrier's keyboard with C3 "
                  "lit, its needle (−1 dB), the Robot lamp, «The synthesiser, played by notes», «Robot drone C3»; "
                  "the deck in four columns following the seam, every one of today's 34 controls on it",
                  "Comparison findings fixed before the score: arcs from each parameter's default (Mix from 0 % "
                  "draws its full arc as today, Bands from 32; the rest sit at their defaults and draw none), the "
                  "kit's notch at every default that is not an end, turns from cantus-core's ranges (Note 24–96 at "
                  "C3, Gate −80…0 dB at −45, the envelope's and followers' log ranges), today's states (Carrier "
                  "Synthesiser, Who speaks This track, Hold Off, Slope Order 6, When Consonants, Robot On)"],
         still=["holes: the Carrier column's lower third and the Bands column's middle stood empty",
                "«VOICE» and «CARRIER» printed twice (on the needle and beside it)",
                "Spanish: my own short forms, not the locale's", "small knobs 36 px, the floor"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Carrier column: Carrier, Who speaks (with Through, «how much carrier passes»), Oscillators with "
                  "one cycle of their wave (saw 100 %, pulse 0 %, 4 % noise); Bands column: Bands, Slope, Output "
                  "(Mix the second hero, 60 px, Output) — no hole left",
                  "The needles name themselves; beside the voice's only «This track», as today's caption",
                  "Spanish from the locale: Directa, Anchura, Desplazar, Inclinación, Corte, Cadena lateral, Ambas, "
                  "Apagado/Encendido, Consonantes, Zumbido del robot; the Robot rocker 132 px and Note/Gate moved so "
                  "«Encendido» clears the Note knob",
                  "Chicken heads with their pivot screw; small knobs 38 px, Formant 54, Mix 60; the carrier's controls "
                  "in its violet (Paper's darker, ≥ 3:1)",
                  "Night its own: the lit cells bloom (SVG blur here, the kit's glow rings in code)"],
         still=["unlabelled dB ticks at the bank's left edge said nothing"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The bank's edge ticks dropped: each cell is 3 dB, the peak held, and the needles read the totals",
                  "Measured in Slate, Paper and Night (measure2): nothing over data, smallest text 11 px, every knob "
                  "38 px visible or more (Formant 54, Mix 60); the Spanish board read at 2× — every word inside its "
                  "slot"],
         still=["review pending"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["My review, trying to withdraw the 10: compared once more with today's 200 % shot control by "
                  "control and mark by mark (34 controls, 3 lamps, 2 needles, the band levels, the formant's ticks, "
                  "«Bands 16», the carrier's words); viewed in full at 100 % in Slate, Paper and Night and the deck "
                  "and glass at 2× (no line through a word); nothing found to change"],
         still=["on purpose, differing from today: the carrier's share of each band (violet, below the seam) is a "
                "new reading — the engine would send the carrier's band levels beside T_BANDS; today's four lines "
                "(BANDS 16 · order 6, RANGE, FOLLOWERS, FORMANT) repeated knobs — only «Formant +0.0 st» stays, as "
                "the ticks' legend, and «Bands 16 · order 6»; the needles moved from the right to the left column, "
                "beside what they measure; the carrier's sections carry its violet, the voice's the green; the "
                "oscillators' one cycle is new, from Saw, Pulse, Width and Noise",
                "for code: the band-level bars drag as today (one stroke, one undo); the cells' bloom at night with "
                "the kit's glow rings; the microphone follows `obj` (tube, desk microphone) as today"]),
]
