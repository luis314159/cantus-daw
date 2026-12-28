"""Culmen (mastering maximizer, 1240 × 720) — round 51 faces, third batch (design only).

Its skin kept (kit/skin/dynamics.rs CULMEN): a mastering rack's deep sapphire lacquer
(Material::Lacquer) with rack ears, its gain and loudness on a fluorescent display
(Display::Vfd), LED-ring encoders (KnobShape::Custom(led_ring_encoder)), lamp keys
(SwitchShape::Lamp), wide light capitals (Case::Upper, tracking 0.18,
Regular). Its badge (Plate::Badge) is left to the header, which already carries the name.

A «Cumbre» (pick): the summit. The loudness first, top left: a tall column, the short-term
    and momentary bars climbing to the target (the summit mark), the integrated value big, the
    target's menu and value in the title row. Beside it the gain over time is the hero VFD — the
    output's peaks over the input's, the brickwall's reduction hanging from the top, the ceiling
    a line you drag, a thin lane per band (Low, Mid, High, Full). Under them three modules: the
    Brickwall (Drive the one big LED-ring hero, Ceiling beside it, the character as five lamp
    keys, the rest in one row), the Bands (a module per band with its on and solo lamps, its
    two-sided curve and what it took; the splits between them; the selected band large with
    where it listens — Stereo, Mid, Side — every number of its curve in a well, and its four
    knobs) and what you Hear. Every control of today's face is on it (ADR 0190's e2e finds each).
B «Montaña»: the loudness as a mountain — a histogram of the short-term loudness over the
    song, the target a flag on its slope — over a console of big encoders; the bands folded.

The state drawn is today's shot (Default, playing): drive +7.0 dB, ceiling −1.0 dB, Punch,
look-ahead 2.0 ms, attack 10 ms, release 200 ms, links 75 / 100 %, clipper 0 %; three bands at
150 Hz and 5.0 kHz, dynamic, 24 dB/oct; the full band selected (above −14 dB 1.5:1, below −36 dB
1.6:1, ranges 12 dB, knee 6 dB, 10 / 150 ms, gain 0); integrated −13.5 LUFS against Streaming
−14; momentary −15.3, short-term −13.3, range 0.8 LU, true peak −1.2 dB, PLR 12.3 dB, input
−15.3 LUFS; true peak on.
"""
import math
import random

from common3 import frame, standard_sheets, data_open, data_close, tw
import common3 as _c3
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "culmen"
NAME_ES = "Culmen (maximizador)"
DIRS = {"A": "«Cumbre»", "B": "«Montaña»"}
PICK = "A"
W, H = 1240, 720


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c3.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The VFD stays dark in every theme.
VFD = "#04070d"
VGRID = "#14203a"
VGRID_HI = "#22335a"
V_INK = "#d6e6ff"      # words on the glass
V_DIM = "#93a8c8"      # scale words on the glass
OUTC = "#5aa8ff"       # the output's peaks
INC = "#c9dcff"        # the input's peaks (a line)
RED = "#ff6b6b"        # the brickwall's reduction, the upper section
GREEN = "#62d98a"      # the lower section, on target
BANDS = (("Low", "#5fd0dc"), ("Mid", "#7fe08a"), ("High", "#c99bff"), ("Full", "#ffb070"))

THEMES = {
    "slate": dict(GLOW=0, LACQ=("#1d2d55", "#142142"), PLATE="#18264a", EDGE="#070c1a", INK="#f0f5ff",
                  LABEL="#dbe5f7", DIM="#a7b6d1", ACC="#8cc4ff", ACC_T="#9fceff", WELL="#070b16",
                  WELL_EDGE="#000000", BODY="#141a26", RIM="#8d9bb5", LED_OFF="#2a3756", KEY="#22325a",
                  KEY_ON="#2e4a80", RULE="#344a78", SHADE=0.45, SCREW="#9aa6b8", EAR=("#22345f", "#16244a")),
    "paper": dict(GLOW=0, LACQ=("#dfe6f3", "#d0d9ea"), PLATE="#e9eef7", EDGE="#93a1bb", INK="#0d1a33",
                  LABEL="#1b2a48", DIM="#46577a", ACC="#1f5fb8", ACC_T="#164f9e", WELL="#fafcff",
                  WELL_EDGE="#93a1bb", BODY="#141a26", RIM="#141a26", LED_OFF="#b7c3d8", KEY="#d7dfec",
                  KEY_ON="#bcd2f3", RULE="#aab7cf", SHADE=0.14, SCREW="#8a94a6", EAR=("#c9d3e5", "#b8c4da")),
    "night": dict(GLOW=2.2, LACQ=("#0d1530", "#080e22"), PLATE="#0b1228", EDGE="#000000", INK="#eaf1ff",
                  LABEL="#d0dcf2", DIM="#9cadc9", ACC="#8cc4ff", ACC_T="#9fceff", WELL="#03060d",
                  WELL_EDGE="#000000", BODY="#10151f", RIM="#7d8ba6", LED_OFF="#1d2843", KEY="#16213f",
                  KEY_ON="#203a6a", RULE="#26385e", SHADE=0.6, SCREW="#7b879a", EAR=("#121d3c", "#0b1430")),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ parts
def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.16, weight=500, op=None):
    """The skin's wide light capitals."""
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True, op=op)


def caps_w(text, size=11.5, track=0.16, weight=500):
    return tw(text.upper(), size, SANS, weight, track)


def plate(s, x, y, w, h, name=None, rule=True):
    s.rect(x, y + 2, w, h, 6, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + 6, y + 1, x + w - 6, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)
    if name:
        caps(s, x + 16, y + 24, name, 12, LABEL, weight=600, track=0.18)
        if rule:
            x0 = x + 16 + caps_w(name, 12, 0.18, 600) + 12
            s.line(x0, y + 20, x + w - 16, y + 20, RULE, 1)


def vwell(s, cx, y, w, value, unit, size=13, h=22):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw = tw(value, size, SANS, 600)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y + h / 2 + size * 0.36, value, size, INK, SANS, 600)
    if unit:
        s.text(x0 + vw + 4, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)


def encoder(s, cx, cy, r, v, bipolar=False, n=None, hero=False):
    """The LED-ring encoder (led_ring_encoder): a knurled black encoder with a lit rim, a ring of
    LED dots round it lit up to the value (from the middle when bipolar)."""
    n = n or (27 if hero else 15)
    rr = r + (9 if hero else 7)
    d = 0.5 if bipolar else 0.0
    for i in range(n):
        t = i / (n - 1)
        x, y = pt(cx, cy, rr, ang(t))
        lit = (min(v, d) - 1e-6 <= t <= max(v, d) + 1e-6) and (abs(v - d) > 1e-3 or abs(t - d) < 1e-6)
        rd = 2.4 if hero else 1.9
        if lit:
            if THEME != "paper":
                s.circle(x, y, rd * 2.3, fill=ACC, op=0.22)
            s.circle(x, y, rd, fill=ACC)
        else:
            s.circle(x, y, rd, fill=LED_OFF)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(BODY, "#ffffff", 0.2)), (1, mix(BODY, "#000000", 0.3))]))
    nn = int(r * 1.8)
    for i in range(nn):
        a = 2 * math.pi * i / nn
        x0, y0 = pt(cx, cy, r * 0.82, a)
        x1, y1 = pt(cx, cy, r - 1.2, a)
        s.line(x0, y0, x1, y1, mix(BODY, "#ffffff", 0.18), 0.7, op=0.8)
    s.circle(cx, cy, r * 0.74, fill=s.rad([(0, mix(BODY, "#ffffff", 0.22)), (1, BODY)], cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.25, a)
    x1, y1 = pt(cx, cy, r * 0.70, a)
    s.line(x0, y0, x1, y1, "#eef3fb", max(1.8, r * 0.08))


def lamp_key(s, x, y, w, h, text, on, size=11.5, lamp=ACC):
    """A lamp key (SwitchShape::Lamp): a square key whose word lights, a lamp line above it."""
    fill = s.lin([(0, mix(KEY_ON, "#ffffff", 0.08)), (1, KEY_ON)]) if on else \
        s.lin([(0, mix(KEY, "#ffffff", 0.07)), (1, mix(KEY, "#000000", 0.18))])
    s.rect(x, y, w, h, 3, fill=fill, stroke=EDGE, sw=0.8)
    s.rect(x + 6, y + 3, w - 12, 2.4, 1.2, fill=lamp if on else LED_OFF)
    s.text(x + w / 2, y + h / 2 + 5.5, text, size, INK if on else LABEL, SANS, 600 if on else 500, "middle")


def ears(s, y0, y1):
    """The rack ears, a slot top and bottom on each."""
    for x in (0, W - 20):
        s.rect(x, y0, 20, y1 - y0, 0, fill=s.lin([(0, EAR[0]), (1, EAR[1])], x2=1, y2=0))
        s.line(x + (19.5 if x == 0 else 0.5), y0, x + (19.5 if x == 0 else 0.5), y1, "#000", 1, op=0.5)
        for yy in (y0 + 34, y1 - 34):
            s.rect(x + 5, yy - 9, 10, 18, 5, fill="#04070d", stroke="#000", sw=0.6)


# ------------------------------------------------------------------ the gain over time
DRIVE, CEIL = 7.0, -1.0


def music(n, seed=5):
    """A song's input peaks (dB), loud beats over a busy bed, deterministic."""
    rnd = random.Random(seed)
    out = []
    for i in range(n):
        ph = (i % 20) / 20
        base = -15.0 + 1.6 * math.sin(i / 17.0) + rnd.uniform(-0.9, 0.9)
        hit = -6.0 + rnd.uniform(-0.8, 0.5)
        base = max(base, hit - 34 * ph) if ph < 0.35 else base
        out.append(base)
    return out


def history(s, x, y, w, h, lanes=True):
    """The gain over time on the VFD: the output's peaks (filled) over the input's (a line), the
    brickwall's reduction from the top, the ceiling dashed; a lane per band below."""
    s.rect(x, y, w, h, 8, fill=VFD, stroke=EDGE, sw=1)
    s.rect(x + 1, y + 1, w - 2, 26, 7, fill="#ffffff", op=0.025)
    caps(s, x + 16, y + 21, "Gain over time", 12, V_INK, weight=600, track=0.18)
    gx0, gx1 = x + 96, x + w - 14
    hy0 = y + 44
    hy1 = y + h - (106 if lanes else 30)
    DB0, DB1 = 0.0, -24.0
    Y = lambda db: hy0 + (DB0 - db) / (DB0 - DB1) * (hy1 - hy0)
    for db in (0, -3, -6, -12, -18, -24):
        s.line(gx0, Y(db), gx1, Y(db), VGRID_HI if db in (0, -12, -24) else VGRID, 1)
        s.text(gx0 - 8, Y(db) + 4, "0 dB" if db == 0 else f"−{-db}", 11, V_DIM, SANS, 500, "end")
    for k in range(1, 6):  # the bars (four beats a bar at 120 BPM, 10 s shown)
        xx = gx0 + (gx1 - gx0) * k / 6
        s.line(xx, hy0, xx, hy1, VGRID, 1, dash="2 4")
    n = 200
    inp = music(n)
    cols = []
    for i, d in enumerate(inp):
        pushed = d + DRIVE
        out = min(pushed, CEIL)
        cols.append((gx0 + (gx1 - gx0) * i / (n - 1), d, out, max(0.0, pushed - CEIL)))
    data_open(s)
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-5%" y="-20%" width="110%" height="140%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
    area = [(gx0, hy1)] + [(cx, Y(o)) for cx, _, o, _ in cols] + [(gx1, hy1)]
    s.poly(area, fill=s.lin([(0, OUTC, 0.55), (1, OUTC, 0.12)]), closed=True)
    if GLOW:  # Night: the VFD's phosphor blooms round the output's edge
        s.raw(f'<g filter="url(#{gid})" opacity="0.9">')
        s.poly([(cx, Y(o)) for cx, _, o, _ in cols], stroke=OUTC, sw=2.6)
        s.raw("</g>")
    s.poly([(cx, Y(o)) for cx, _, o, _ in cols], stroke=OUTC, sw=1.2)
    s.poly([(cx, Y(d)) for cx, d, _, _ in cols], stroke=INC, sw=1.0, op=0.85)
    gr = [(gx0, hy0)] + [(cx, Y(-g)) for cx, _, _, g in cols] + [(gx1, hy0)]
    s.poly(gr, fill=RED, op=0.55, closed=True)
    run = []
    for cx, _, _, g in cols + [(None, 0, 0, 0)]:
        if g > 0.05 and cx is not None:
            run.append((cx, Y(-g)))
        elif run:
            s.poly(run, stroke=RED, sw=1.4)
            run = []
    data_close(s)
    s.line(gx0, Y(CEIL), gx1, Y(CEIL), "#ffd0d0", 1.2, dash="5 4")
    s.circle(gx0, Y(CEIL), 4.5, fill="#ffd0d0", stroke=VFD, sw=1.5)
    # the legend in the title row (outside the data)
    lx = x + w - 16
    items = [("line", "#ffd0d0", "Ceiling −1.0 dB"), ("fill", RED, "Brickwall 0.0 dB"), ("none", None, "True peak −8.7 dB"),
             ("line", INC, "Input"), ("fill", OUTC, "Output")]
    for kind, col, lab in items:
        lw = tw(lab, 11, SANS, 500)
        s.text(lx, y + 21, lab, 11, V_INK, SANS, 500, "end")
        lx -= lw + 8
        if kind == "none":  # a live reading, no swatch
            lx -= 10
            continue
        if kind == "line":
            s.line(lx - 16, y + 17, lx, y + 17, col, 2, dash="4 3" if lab.startswith("Ceil") else None)
        else:
            s.rect(lx - 14, y + 12, 14, 9, 2, fill=col, op=0.8)
        lx -= 16 + 18
    if not lanes:
        return
    # a lane per band: what each took (under its line) or lifted
    ly = hy1 + 26
    vals = {"Low": -2.6, "Mid": 0.0, "High": 0.0, "Full": 0.0}
    for j, (name, col) in enumerate(BANDS):
        cy = ly + j * 20
        s.line(gx0, cy, gx1, cy, VGRID_HI, 1)
        s.text(x + 16, cy + 4, name.upper(), 11, col, SANS, 600, track=0.1)
        v = vals[name]
        s.text(gx0 - 8, cy + 4, f"{v:+.1f}".replace("-", "−"), 11, V_INK, SANS, 500, "end")
        pts = []
        for i in range(n):
            cx = gx0 + (gx1 - gx0) * i / (n - 1)
            if name == "Low":
                ph = (i % 20) / 20
                g = -2.6 * (1 - math.exp(-ph * 6)) - 0.6 * math.exp(-ph * 9)
            else:
                g = -0.25 * max(0, math.sin(i / 7.0 + j)) ** 6
            pts.append((cx, cy - g * 3.0))
        data_open(s)
        s.poly(pts, stroke=col, sw=1.3)
        data_close(s)


# ------------------------------------------------------------------ loudness: the summit
def loudness(s, x, y, w, h):
    s.rect(x, y, w, h, 8, fill=VFD, stroke=EDGE, sw=1)
    s.rect(x + 1, y + 1, w - 2, 26, 7, fill="#ffffff", op=0.025)
    caps(s, x + 16, y + 21, "Loudness", 12, V_INK, weight=600, track=0.18)
    # the target, a menu field in the title row
    tvw, fw = 70, 108  # the target's value (typed or dragged), and the menu of delivery targets
    s.rect(x + w - 10 - tvw, y + 7, tvw, 22, 3, fill="#0c1424", stroke=VGRID_HI, sw=1)
    s.text(x + w - 10 - tvw / 2 - 16, y + 22, "−14.0", 11.5, V_INK, SANS, 600, "middle")
    s.text(x + w - 10 - tvw / 2 + 4, y + 22, "LUFS", 11, V_DIM, SANS, 500)
    fx0 = x + w - 10 - tvw - 6 - fw
    s.rect(fx0, y + 7, fw, 22, 3, fill="#0c1424", stroke=VGRID_HI, sw=1)
    s.text(fx0 + 8, y + 22, "Streaming −14", 11.5, V_INK, SANS, 500)
    s.poly([(fx0 + fw - 13, y + 15), (fx0 + fw - 5, y + 15), (fx0 + fw - 9, y + 21)], fill=V_DIM, closed=True)
    # the column: momentary and short-term climbing to the target (the summit)
    c0, c1 = y + 52, y + h - 40
    L0, L1 = -6.0, -30.0
    Y = lambda l: c0 + (L0 - l) / (L0 - L1) * (c1 - c0)
    bx = x + 56
    for l in (-6, -10, -14, -18, -22, -26, -30):
        s.text(bx - 8, Y(l) + 4, f"−{-l}", 11, V_DIM, SANS, 500, "end")
        s.line(bx - 4, Y(l), bx, Y(l), V_DIM, 1)
    s.text(bx - 8, c0 - 14, "LUFS", 11, V_DIM, SANS, 500, "end")
    for k, (val, lab) in enumerate(((-15.3, "M"), (-13.3, "S"))):
        xx = bx + 4 + k * 22
        s.rect(xx, c0, 16, c1 - c0, 2, fill="#0b1426")
        data_open(s)
        s.rect(xx, Y(val), 16, c1 - Y(val), 2, fill=s.lin([(0, ACC_BAR[0]), (1, ACC_BAR[1])]))
        data_close(s)
        s.text(xx + 8, c1 + 17, lab, 11, V_INK, SANS, 600, "middle")
    # the target: the summit mark and its line across both bars
    ty = Y(-14)
    s.line(bx - 2, ty, bx + 48, ty, GREEN, 1.6, dash="4 2")
    s.poly([(bx + 52, ty), (bx + 66, ty - 9), (bx + 66, ty + 9)], fill=GREEN, closed=True)
    # (its number is the scale's own −14 and the target's well in the title row)
    # the integrated: a white bar across the column
    iy = Y(-13.5)
    s.line(bx, iy, bx + 46, iy, "#ffffff", 2.4)
    # the integrated, big, and the verdict
    rx = x + 146
    caps(s, rx, y + 58, "Integrated", 11.5, V_DIM, track=0.16)
    s.text(rx, y + 96, "−13.5", 36, "#eaf3ff", SANS, 500)
    s.text(rx + tw("−13.5", 36, SANS, 500) + 6, y + 96, "LUFS", 13, V_DIM, SANS, 500)
    s.circle(rx + 6, y + 114, 4.5, fill=GREEN)
    s.text(rx + 18, y + 118, "On target (+0.5 LU)", 11.5, GREEN, SANS, 500)
    rows = (("Momentary", "−15.3", "LUFS"), ("Short-term", "−13.3", "LUFS"), ("Range", "0.8", "LU"),
            ("True peak", "−1.2", "dB"), ("PLR", "12.3", "dB"), ("Input", "−15.3", "LUFS"))
    for i, (k, v, u) in enumerate(rows):
        ry = y + 146 + i * 18.5
        s.text(rx, ry, k.upper(), 11, V_DIM, SANS, 500, track=0.05)
        s.text(x + w - 46, ry, v, 13, V_INK, SANS, 600, "end")
        s.text(x + w - 42, ry, u, 11, V_DIM, SANS, 500)
    # actions
    ky = y + h - 32
    for i, lab in enumerate(("Learn drive", "Reset")):
        kw = 104 if i == 0 else 62
        kx = (x + w - 12 - 62 - 8 - 104) if i == 0 else (x + w - 12 - 62)
        s.rect(kx, ky, kw, 24, 3, fill=s.lin([(0, "#1c2a4a"), (1, "#121c33")]), stroke=VGRID_HI, sw=1)
        s.text(kx + kw / 2, ky + 16.5, lab, 11.5, V_INK, SANS, 500, "middle")


ACC_BAR = ("#9fd0ff", "#3d7fd6")
FULL_T = "#ffb070"


# ------------------------------------------------------------------ the band modules
def two_sided(s, x, y, w, h, col, thr=-14, ratio=1.5, thr_lo=-36, ratio_lo=1.6, level=-18.0, selected=False):
    """A band's two-sided curve (in across, out up, −60 … 0 dB): the upper section above thr,
    the lower below thr_lo, 1:1 between; the band's level now a dot."""
    X = lambda db: x + (db + 60) / 60 * w
    Y = lambda db: y + h - (db + 60) / 60 * h
    s.line(X(-60), Y(-60), X(0), Y(0), VGRID_HI, 1)

    def out(i):
        if i > thr:
            return thr + (i - thr) / ratio
        if i < thr_lo:
            return thr_lo - (thr_lo - i) / ratio_lo
        return i
    pts = [(X(i), Y(out(i))) for i in [k * 0.5 - 60 for k in range(121)]]
    data_open(s)
    s.poly(pts, stroke=col, sw=1.8 if selected else 1.5)
    data_close(s)
    s.circle(X(level), Y(out(level)), 3.6, fill="#ffffff", stroke=col, sw=1.4)


def band_module(s, x, y, w, h, name, col, gr, curve, selected=False):
    s.rect(x, y, w, h, 6, fill=VFD, stroke=ACC if selected else EDGE, sw=2 if selected else 1)
    if selected:
        s.rect(x - 3, y - 3, w + 6, h + 6, 8, fill="none", stroke=ACC, sw=1, op=0.35)
    s.text(x + 10, y + 18, name.upper(), 11.5, col, SANS, 600, track=0.12)
    # on (a power lamp, lit) and solo (S, dark) — small lamp keys on the head
    for j, (kx, on) in enumerate(((x + w - 44, True), (x + w - 23, False))):
        s.rect(kx, y + 5, 18, 17, 3, fill="#0f1a2e" if not on else "#13284a", stroke=VGRID_HI, sw=1)
        c = OUTC if on else V_DIM
        if j == 0:
            pr, pa = 4.6, math.radians(40)  # the power sign: a ring open at the top, its stem in the gap
            ax, ay = pr * math.sin(pa), pr * math.cos(pa)
            s.path(f"M{kx + 9 + ax:.2f},{y + 14 - ay:.2f} A{pr},{pr} 0 1 1 {kx + 9 - ax:.2f},{y + 14 - ay:.2f}",
                   stroke=c, sw=1.5)
            s.line(kx + 9, y + 8, kx + 9, y + 13.5, c, 1.5)
        else:
            s.text(kx + 9, y + 18, "S", 11, c, SANS, 700, "middle")
    two_sided(s, x + 12, y + 28, w - 24, h - 54, col, selected=selected, **curve)
    s.text(x + w / 2, y + h - 9, gr, 12, V_INK, SANS, 600, "middle")


# ------------------------------------------------------------------ A
def big_curve(s, x, y, w, h, thr=-14, ratio=1.5, rng=12, thr_lo=-36, ratio_lo=1.6, rng_lo=12, level=-18.0):
    """The selected band's two-sided curve, large: in across, out up (-60 ... 0 dB); the threshold
    points and both slopes are dragged on it; the ranges are its dashed limit lines; the level
    now a dot; the numbers in the empty corner above the curve."""
    col = BANDS[3][1]
    s.rect(x, y, w, h, 6, fill=VFD, stroke=EDGE, sw=1)
    px0, px1, py0, py1 = x + 10, x + w - 10, y + 10, y + h - 10
    X = lambda db: px0 + (db + 60) / 60 * (px1 - px0)
    Y = lambda db: py1 - (db + 60) / 60 * (py1 - py0)
    for db in (-48, -36, -24, -12):
        s.line(X(db), py0, X(db), py1, VGRID, 1)
        s.line(px0, Y(db), px1, Y(db), VGRID, 1)
    s.line(X(-60), Y(-60), X(0), Y(0), VGRID_HI, 1)
    # the ranges: how far either side may move the gain (12 dB under and over the diagonal)
    s.line(X(-60 + rng), Y(-60), X(0), Y(-rng), RED, 1, op=0.55, dash="3 3")
    s.line(X(-60), Y(-60 + rng_lo), X(-rng_lo), Y(0), GREEN, 1, op=0.55, dash="3 3")

    def out(i):
        if i > thr:
            return max(i - rng, thr + (i - thr) / ratio)
        if i < thr_lo:
            return min(i + rng_lo, thr_lo - (thr_lo - i) / ratio_lo)
        return i
    pts = [(X(i), Y(out(i))) for i in [k * 0.5 - 60 for k in range(121)]]
    data_open(s)
    s.poly(pts, stroke=col, sw=2)
    data_close(s)
    for tdb, c in ((thr, RED), (thr_lo, GREEN)):
        s.circle(X(tdb), Y(out(tdb)), 4.6, fill=VFD, stroke=c, sw=2)
    s.circle(X(level), Y(out(level)), 3.8, fill="#ffffff", stroke=col, sw=1.4)


def knob_cell(s, cx, top, lab, v, val, unit, r=20, bipolar=False, ww=64, hero=False, lab_size=11, track=0.08):
    caps(s, cx, top, lab, lab_size, LABEL, "middle", track=track)
    cy = top + 14 + r + (9 if hero else 7)
    encoder(s, cx, cy, r, v, bipolar=bipolar, hero=hero)
    vwell(s, cx, cy + r + (14 if hero else 11), ww, val, unit, 14 if hero else 12.5, h=24 if hero else 21)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, LACQ[1], theme=theme)
    s.rect(0, 38, W, H - 62, fill=s.lin([(0, LACQ[0]), (1, LACQ[1])]))
    ears(s, 38, H - 24)
    loudness(s, 30, 48, 318, 282)  # the summit first, at the left: no other face leads with it
    history(s, 360, 48, 850, 282)
    # BRICKWALL
    bx, by, bw, bh = 30, 342, 470, 346
    plate(s, bx, by, bw, bh, "Brickwall")
    knob_cell(s, bx + 86, by + 44, "Drive", (DRIVE + 12) / 42, "+7.0", "dB", r=46, hero=True, ww=96)
    knob_cell(s, bx + 218, by + 62, "Ceiling", (CEIL + 30) / 30, "−1.0", "dB", r=28, ww=78)
    caps(s, bx + 318, by + 44, "Character", 11, LABEL, track=0.08)
    for i, lab in enumerate(("Clean", "Punch", "Loud", "Bus", "Safe")):
        lamp_key(s, bx + 318, by + 54 + i * 28, 136, 24, lab, i == 1)
    s.line(bx + 16, by + 208, bx + bw - 16, by + 208, RULE, 1)
    row = (("Lookahead", 0.4, "2.0", "ms"), ("Attack", 0.25, "10", "ms"), ("Release", 0.45, "200", "ms"),
           ("Fast", 0.75, "75", "%"), ("Slow", 1.0, "100", "%"), ("Clipper", 0.0, "0", "%"))
    for i, (lab, v, val, unit) in enumerate(row):
        knob_cell(s, bx + 52 + i * 74, by + 244, lab, v, val, unit, r=20, ww=60, track=0.05)
    # STEREO LINK over Fast and Slow, its rule either side
    gx = bx + 52 + 3 * 74
    caps(s, gx + 37, by + 228, "Stereo link", 11, DIM, "middle", track=0.08)
    hw = caps_w("Stereo link", 11, 0.08) / 2
    s.line(gx - 28, by + 224, gx + 37 - hw - 6, by + 224, RULE, 1)
    s.line(gx + 37 + hw + 6, by + 224, gx + 102, by + 224, RULE, 1)
    # BANDS
    nx, ny, nw, nh = 512, 342, 488, 346
    plate(s, nx, ny, nw, nh, "Bands", rule=False)
    kx = nx + 104
    for i, lab in enumerate(("1", "2", "3")):
        lamp_key(s, kx + i * 30, ny + 8, 26, 24, lab, i == 2)
    fx0 = kx + 100
    sx0 = nx + nw - 16 - (4 * 24 + 3 * 2)  # the slope: four keys, one press each, as today, named dB/oct
    wd = 116                                # the crossover's way (Dynamic, Minimum phase, Linear phase)
    s.rect(fx0, ny + 8, wd, 24, 3, fill=WELL, stroke=WELL_EDGE, sw=1)
    s.text(fx0 + 10, ny + 25, "Dynamic", 11.5, INK, SANS, 500)
    s.poly([(fx0 + wd - 18, ny + 17), (fx0 + wd - 10, ny + 17), (fx0 + wd - 14, ny + 23)], fill=DIM, closed=True)
    s.text(sx0 - 6, ny + 25, "dB/oct", 11, DIM, SANS, 500, "end")
    for i, lab in enumerate(("6", "12", "24", "48")):
        lamp_key(s, sx0 + i * 26, ny + 8, 24, 24, lab, lab == "24")
    gap = 8
    mw = (nw - 22 - 3 * gap) / 4
    curves = [dict(thr=-20, ratio=2.0, thr_lo=-60, ratio_lo=1.0, level=-16),
              dict(thr=-14, ratio=1.0, thr_lo=-60, ratio_lo=1.0, level=-19),
              dict(thr=-14, ratio=1.0, thr_lo=-60, ratio_lo=1.0, level=-24),
              dict(thr=-14, ratio=1.5, thr_lo=-36, ratio_lo=1.6, level=-18)]
    grs = ("−2.6 dB", "0.0 dB", "0.0 dB", "0.0 dB")
    for i, ((name, col), cv, g) in enumerate(zip(BANDS, curves, grs)):
        mx = nx + 11 + i * (mw + gap)
        band_module(s, mx, ny + 42, mw, 86, name, col, g, cv, selected=(i == 3))
    for i, lab in ((0, "150 Hz"), (1, "5.0 kHz")):
        gxm = nx + 11 + (i + 1) * (mw + gap) - gap / 2
        s.poly([(gxm, ny + 132), (gxm - 5, ny + 140), (gxm + 5, ny + 140)], fill=ACC, closed=True)
        s.text(gxm, ny + 154, lab, 11.5, INK, SANS, 600, "middle")
    # the selected band (its module's lit frame says which): its curve large — thresholds and slopes
    # dragged on it, the ranges its dashed limit lines — and where it listens under it
    big_curve(s, nx + 14, ny + 166, 170, 140)
    kw3 = (170 - 8) / 3
    for i, lab in enumerate(("Stereo", "Mid", "Side")):
        lamp_key(s, nx + 14 + i * (kw3 + 4), ny + 312, kw3, 24, lab, i == 0)
    # beside it, every number the curve holds, in wells (typed or dragged): no value only behind a drag
    rx0 = nx + 196
    cols = [nx + 294, nx + 364, nx + 434]
    for cxw, lab in zip(cols, ("Threshold", "Ratio", "Range")):
        caps(s, cxw, ny + 172, lab, 11, LABEL, "middle", track=0.05)
    red_t, green_t = (RED, GREEN) if THEME != "paper" else ("#b3261e", "#17683a")
    for j, (lab, c, vals) in enumerate((("Above", red_t, (("−14.0", "dB"), ("1.5", ":1"), ("12.0", "dB"))),
                                         ("Below", green_t, (("−36.0", "dB"), ("1.6", ":1"), ("12.0", "dB"))))):
        wy = ny + 178 + j * 26
        s.circle(rx0 + 4, wy + 11, 3.6, fill=c)
        caps(s, rx0 + 12, wy + 15, lab, 11, c, weight=600, track=0.05)
        for cxw, (v, u) in zip(cols, vals):
            vwell(s, cxw, wy, 62, v, u, 12.5, h=22)
    for i, (lab, v, val, unit, bp) in enumerate((("Knee", 0.25, "6.0", "dB", False),
                                                  ("Attack", 0.5, "10", "ms", False),
                                                  ("Release", 0.45, "150", "ms", False),
                                                  ("Gain", 0.5, "0.0", "dB", True))):
        knob_cell(s, nx + 230 + i * 72, ny + 245, lab, v, val, unit, r=20, ww=60, bipolar=bp, track=0.05)
    # HEAR
    ox, oy, ow, oh = 1012, 342, 198, 346
    plate(s, ox, oy, ow, oh, "Hear")
    # one grid, 28 px between items: the first keys' tops on the band modules' (ny + 42), the last
    # menu's foot on the Stereo keys' and the brickwall's wells' (≈ + 336); no badge — the header
    # already carries the name
    kh, step = 32, 60
    kw3 = (ow - 32 - 8) / 3
    for i, lab in enumerate(("Output", "1:1", "Match")):
        lamp_key(s, ox + 16 + i * (kw3 + 4), oy + 42, kw3, kh, lab, i == 0)
    lamp_key(s, ox + 16, oy + 42 + step, ow - 32, kh, "Delta: what it changes", False)
    hw2 = (ow - 36) / 2
    lamp_key(s, ox + 16, oy + 42 + 2 * step, hw2, kh, "True peak", True)
    lamp_key(s, ox + 20 + hw2, oy + 42 + 2 * step, hw2, kh, "DC filter", False)
    for j, (lab, val) in enumerate((("Dither", "Off"), ("Noise shaping", "Flat"))):
        top = oy + 222 + j * 70          # the block: its capitals (8 px), 6 px, a 28 px menu
        caps(s, ox + 16, top + 8, lab, 11, LABEL, track=0.08)
        my = top + 14
        s.rect(ox + 16, my, ow - 32, 28, 3, fill=WELL, stroke=WELL_EDGE, sw=1)
        s.text(ox + 26, my + 19, val, 11.5, INK, SANS, 500)
        s.poly([(ox + ow - 34, my + 11), (ox + ow - 26, my + 11), (ox + ow - 30, my + 17)], fill=DIM, closed=True)
    return s


# ------------------------------------------------------------------ B
def option_b():
    use("slate")
    s = frame(UNIT, LACQ[1])
    s.rect(0, 38, W, H - 62, fill=s.lin([(0, LACQ[0]), (1, LACQ[1])]))
    ears(s, 38, H - 24)
    x, y, w, h = 30, 48, 1180, 380
    s.rect(x, y, w, h, 8, fill=VFD, stroke=EDGE, sw=1)
    caps(s, x + 16, y + 22, "The song's loudness, a mountain", 12, V_INK, weight=600, track=0.18)
    gx0, gx1, gy0, gy1 = x + 300, x + w - 30, y + 60, y + h - 40
    X = lambda l: gx0 + (l + 30) / 24 * (gx1 - gx0)
    for l in range(-30, -5, 2):
        s.line(X(l), gy0, X(l), gy1, VGRID, 1)
        if (l % 4 == 2 or l == -30) and l != -6:
            s.text(X(l), gy1 + 18, f"−{-l}", 11, V_DIM, SANS, 500, "middle")
    s.text(gx1, gy1 + 18, "LUFS", 11, V_DIM, SANS, 500, "end")
    pts = [(gx0, gy1)]
    for i in range(241):
        l = -30 + 24 * i / 240
        d = math.exp(-((l + 13.6) / 2.2) ** 2) + 0.35 * math.exp(-((l + 18) / 3.2) ** 2)
        pts.append((X(l), gy1 - d * (gy1 - gy0) * 0.9))
    pts.append((gx1, gy1))
    data_open(s)
    s.poly(pts, fill=s.lin([(0, "#9fd0ff", 0.8), (1, "#1d3f78", 0.4)]), closed=True)
    s.poly(pts[1:-1], stroke="#cfe6ff", sw=1.6)
    data_close(s)
    tx = X(-14)
    s.line(tx, gy0 - 10, tx, gy1, GREEN, 1.6, dash="4 3")
    s.poly([(tx, gy0 - 26), (tx + 26, gy0 - 19), (tx, gy0 - 12)], fill=GREEN, closed=True)
    s.text(tx + 32, gy0 - 14, "Target −14", 12, GREEN, SANS, 600)
    caps(s, x + 30, y + 90, "Integrated", 12, V_DIM)
    s.text(x + 30, y + 150, "−13.5", 54, "#eaf3ff", SANS, 400)
    s.text(x + 30, y + 178, "LUFS · on target", 14, GREEN, SANS, 500)
    for i, (k, v) in enumerate((("Range", "0.8 LU"), ("True peak", "−1.2 dB"), ("PLR", "12.3 dB"))):
        caps(s, x + 30, y + 226 + i * 30, k, 11, V_DIM)
        s.text(x + 250, y + 226 + i * 30, v, 13, V_INK, SANS, 600, "end")
    plate(s, 30, 440, 1180, 248, "Console")
    for i, (lab, v, val, u) in enumerate((("Drive", 0.45, "+7.0", "dB"), ("Ceiling", 0.97, "−1.0", "dB"),
                                         ("Release", 0.45, "200", "ms"), ("Lookahead", 0.4, "2.0", "ms"))):
        knob_cell(s, 140 + i * 230, 486, lab, v, val, u, r=46 if i == 0 else 36, hero=(i == 0), ww=96)
    for i, lab in enumerate(("Bands ▸", "Hear ▸", "Learn drive")):
        lamp_key(s, 1010, 490 + i * 40, 180, 30, lab, False)
    return s


def pairs():
    k = mix(KEY, "#ffffff", 0.03)
    kon = mix(KEY_ON, "#ffffff", 0.03)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("key word, other", LABEL, k, "text"), ("key word, lit", INK, kon, "text"),
        ("key lamp, lit", ACC, kon, "ui"), ("encoder LED, lit", ACC, PLATE, "ui"),
        ("encoder's lit rim", RIM, PLATE, "ui"), ("encoder pointer", "#eef3fb", BODY, "ui"),
        ("Above, row head on plate", RED if THEME != "paper" else "#b3261e", PLATE, "text"),
        ("Below, row head on plate", GREEN if THEME != "paper" else "#17683a", PLATE, "text"),
        ("band on, power lamp", OUTC, "#13284a", "ui"), ("band solo off, S", V_DIM, "#0f1a2e", "text"),
        ("target value", V_INK, "#0c1424", "text"), ("target unit", V_DIM, "#0c1424", "text"),
        ("above head, on the curve's glass", RED, VFD, "text"),
        ("below head, on the curve's glass", GREEN, VFD, "text"),
        ("split mark", ACC, PLATE, "ui"), ("printed rule", RULE, PLATE, "decor"),
        ("VFD words", V_INK, VFD, "text"), ("VFD scale", V_DIM, VFD, "text"),
        ("output peaks", OUTC, VFD, "ui"), ("input line", INC, VFD, "ui"), ("brickwall", RED, VFD, "ui"),
        ("ceiling line", "#ffd0d0", VFD, "ui"), ("target, on the column", GREEN, VFD, "text"),
        ("low lane", BANDS[0][1], VFD, "text"), ("mid lane", BANDS[1][1], VFD, "text"),
        ("high lane", BANDS[2][1], VFD, "text"), ("full band", BANDS[3][1], VFD, "text"),
        ("bar, short-term", ACC_BAR[1], VFD, "ui"), ("VFD grid", VGRID_HI, VFD, "decor"),
    ]


TEXT = dict(
    hoy_es="Rico pero apretado: tres pantallas (ganancia en el tiempo, bandas sobre el espectro, la curva), la "
           "sonoridad como una tabla de números pequeños, y debajo dos filas densas de perillas pequeñas "
           "(diez de la banda completa, siete del muro) con salida y carácter en menús.",
    piel_es="Se conserva: un rack de masterización en laca zafiro profundo con orejas de rack, la ganancia y la "
            "sonoridad en una pantalla fluorescente (VFD), encoders con anillo de LED, teclas con lámpara y "
            "mayúsculas anchas y ligeras (la placa de marca la lleva ya la cabecera).",
    A_es="«Cumbre». Arriba a la izquierda, lo primero que se lee, la sonoridad es una columna alta: "
         "momentánea y corto plazo suben hacia el objetivo, el objetivo es la marca de la cumbre, la integrada "
         "en grande con su veredicto («En el objetivo (+0,5 LU)») y Aprender empuje a mano. A su lado la "
         "ganancia en el tiempo es la pantalla protagonista: la salida sobre la entrada, el muro marcando cada "
         "golpe desde arriba, el techo una línea que se arrastra y un carril por banda. Debajo tres módulos: "
         "el Muro (Empuje como único gran encoder con anillo de LED, Techo a su lado, el carácter en cinco "
         "teclas con lámpara y el resto en una fila), las Bandas (un módulo por banda con su curva de dos "
         "lados y lo que quitó, los cortes entre ellas; la banda elegida en grande con sus umbrales, sus "
         "rangos como líneas que se arrastran, cada número de la curva en su casilla (umbral, razón y rango, "
         "encima y debajo: se escribe o se arrastra), dónde escucha —Estéreo, Centro, Lados— y cuatro "
         "perillas: Transición, Ataque, Liberación, Ganancia; cada banda con su lámpara de encendido y su "
         "Solo) y Oír. Están todos los controles de hoy.",
    B_es="«Montaña»: la sonoridad de la canción como una montaña (histograma del corto plazo), el objetivo una "
         "bandera en su ladera; debajo una consola de cuatro encoders grandes y las bandas plegadas.",
    why_es="A deja todo a la vista sin apretar: cada número tiene su sitio y su unidad, el Empuje manda, y la "
           "columna dice de un vistazo si llegas al objetivo. B es bonita y clara, pero esconde las bandas y lo "
           "que hace el muro en el tiempo — para masterizar hay que ver las dos cosas.",
    fault_en="rich but cramped: three displays, loudness as a table of small numbers, two dense rows of small "
             "knobs (ten for the full band, seven for the brickwall), output and character in menus",
    A_en="«Summit»: the loudness first, top left, a tall column climbing to the target (the summit mark) with "
         "the integrated big, its verdict and Learn drive; beside it the gain over time the hero VFD (output "
         "over input, the brickwall marking each beat, the ceiling a line, a lane per band); three modules "
         "below — Brickwall (Drive the one big LED-ring hero, Ceiling, character as five lamp keys, the rest "
         "in a row), Bands (a module per band with its two-sided curve and reduction, the splits between; the "
         "selected band large with its thresholds, its ranges as limit lines to drag, every number of the "
         "curve in a well, Stereo/Mid/Side, and Knee, Attack, Release, Gain; on and solo lamps per band) "
         "and Hear — every control of today's face kept",
    B_en="«Mountain»: the song's short-term loudness as a mountain with the target a flag; a console of four big "
         "encoders; the bands folded away",
    why_en="A keeps everything in sight without crowding, Drive leads and the column says at a glance whether "
           "the target is reached; B hides the bands and the brickwall's work over time",
)


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (24, 44, 352, 336), "Slate: la cumbre"),
                     ("night", (354, 44, 830, 336), "Night: la ganancia en el tiempo"),
                     ("paper", (24, 338, 506, 694), "Paper: el muro"),
                     ("slate", (506, 338, 1004, 694), "Slate: las bandas")],
                    note="Misma ventana (1240 × 720) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 4, 3, 4, 3), score=7.2,
         changed=["First drawing: the gain over time beside the loudness column, three modules below"],
         still=["the small rows' wells run past the plates into the footer", "STEREO LINK sits on FAST and SLOW",
                "FULL BAND, ABOVE and BELOW pile up over the selected row", "the history is a jagged comb of "
                "random peaks", "the badge reads as a key"]),
    dict(n=2, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["the displays 306 → 282 px tall and the modules 322 → 346 px: every row inside its plate",
                  "STEREO LINK set above its pair with printed rules; the band row's name dropped — the ring and "
                  "«Selected» under the Full module say whose numbers they are", "the song drawn as beats over a "
                  "bed (calmer, the brickwall catching each beat)", "the badge a sapphire enamel plate with "
                  "rivets", "small encoders 36 → 40 px"],
         still=["the modules split 470/488/198 too evenly for the bands' four knobs", "the selected band's "
                "numbers a flat row of small wells — no picture of what Above and Below do", "«Aprender empuje» "
                "(90 px) overflows its 86 px key; the verdict line runs past the column in Spanish"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the loudness column moved to the top left — the summit is read first, the history beside it",
                  "Brickwall 470, Bands 488, Hear 198 px; the selected band drawn large on its own glass: both "
                  "thresholds as handles, the ranges as dashed limit lines, «ABOVE −14 dB · 1.5:1» and «BELOW "
                  "−36 dB · 1.6:1» as its heads, with Knee, Attack, Release, Gain beside it",
                  "the verdict shortened to «On target (+0.5 LU)» (ES 121 px), Learn drive key 104 px, the row's "
                  "tracking .08 → .05 so «Anticipación» and «Liberación» keep 8 px apart",
                  "Night: the output's edge blooms like VFD phosphor", "the badge's second line «MAXIMIZER»"],
         still=["PREGUNTA: los rangos y las razones de la banda elegida se cambian arrastrando sobre su curva "
                "(líneas discontinuas y asas), sin perilla propia — mi recomendación: así, porque cuatro perillas "
                "más volverían a la fila densa de hoy; en el código cada asa lleva su valor al pasar el ratón y "
                "doble clic para escribirlo",
                "(the coordinator's review against today's inventory found more: no Stereo/Mid/Side per band, "
                "no band on or solo, the FULL lane gone, the loose «SELECTED», and — see pass 4)"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["today's controls listed from the shot and each found on A: target menu and its value (a "
                  "new well beside the menu), Learn drive, Reset; the readouts Integrated + verdict, Momentary "
                  "and Short-term (now as numbers too), Range, True peak, PLR, Input; the ceiling dragged on "
                  "the history; the live True peak and Brickwall readings (in the legend row); band count "
                  "(1/2/3 — today None/Two/Three, Spanish short «Una/Dos/Tres»), crossover way (its own menu), "
                  "slope (four keys as today, named dB/oct), the splits; the selected band's Threshold, Ratio, "
                  "Range above and below, Knee, Attack, Release, Gain, place; Output/1:1/Match, Delta, True "
                  "peak, DC filter, Character, Dither, Noise shaping; Drive, Ceiling, Lookahead, Attack, "
                  "Release, Fast, Slow, Clipper. The streaming rule under today's menu becomes its tooltip",
                  "the per-band place (Stereo / Mid / Side, fx.max.place) under the selected band's curve",
                  "an on lamp (power sign) and an S lamp on every band module's head (fx.max.on, fx.max.solo)",
                  "«SELECTED» dropped — the lit frame says it; the FULL lane back under HIGH",
                  "the PREGUNTA answered in the face: Threshold, Ratio and Range above and below in six "
                  "compact wells beside the curve (typed or dragged), the curve's handles and limit lines "
                  "still drag them — no value hides behind a drag and no knob was added",
                  "the column's loose «−14» dropped (the scale prints it, the well holds it), so the verdict "
                  "has its line; modules 104 → 86 px tall so each row of the band editor breathes",
                  "measure2 and contrast re-run in Slate, Paper and Night; the densest spot is now the Bands "
                  "header (count keys, crossover menu, slope keys) with the eight on/solo lamps — 40 items "
                  "against a median of 11, every one a control of today's face, earned"],
         still=["(the coordinator's review: the CULMEN MAXIMIZER badge at the foot of Hear takes room the "
                "column needs; Hear's items sit on an uneven rhythm — see pass 5)"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the badge removed (the header already carries the name; no new element in its place)",
                  "Hear on one grid, 28 px between every item: Output / 1:1 / Match, Delta, True peak + DC "
                  "filter as 32 px keys, then Dither and Noise shaping as capitals over 28 px menus; the first "
                  "keys' tops on the band modules' (y 384), the last menu's foot on the Stereo keys' and the "
                  "brickwall's wells' (y ≈ 678)",
                  "measure2 and contrast re-run in Slate, Paper and Night (numbers in the report)"],
         still=["nothing on the board I would change; for the kit: the band count keys read 1/2/3 here "
                "(Spanish «Una/Dos/Tres» short forms exist) — a wording choice for the code, not the board"]),
]
