"""Libra (the utility, 1180 × 600) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side.rs LIBRA, ADR 0130): a measuring instrument — blue-grey anodised
aluminium (Material::Anodised), the needle and the cloud a signal green on an oscilloscope's
graticule (Display::Phosphor, dark in every theme), the balance and the width amber/brass,
plain caps (KnobShape::Cap), lamp keys (SwitchShape::Lamp), an engraved legend, screws, rules.

A «Fiel» (pick): a triptych. In the middle the balance, wide on its glass: the beam tilts with
    the balance, the arms reach as far as the width, each pan holds its channel (level,
    delay, polarity) and the correlation runs along the foot. Each pan hangs over its own
    card — Left and Right, each with its delay, its polarity and the moment its transient
    arrives beside the other's (the two microphones lined up) — and between them the shared
    corrections: the operation, the balance and width (the heroes), the delays' unit. The
    tuner stands tall on the left (the note large, a needle of ±50 cents, the reference A);
    the goniometer and the output (gain, DC, mute) on the right.
B «Tira»: a utility channel strip lying across the window — tuner, delays, image, gain in a
    row of modules under one long meter bridge.

The state drawn is today's shot: Stereo, DC on, delays 0.0 / 0.6 ms (shown in ms), balance
L 10, width 85 %, gain −3.0 dB, reference A 440 Hz; a sung A4 8 ct flat (438 Hz), levels −13 /
−14 dB, correlation +1.00, the goniometer's cloud near mono. Parameters from
cantus-core/src/fx/libra.rs; the beam's tilt (12° at full balance) and the arms' reach
(0.55 + 0.225 × width of the arm) from views/fx/libra_balance.rs.
"""
import math

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import MONO, SANS, mix, arc, ang, pt, well, screw

UNIT = "libra"
NAME_ES = "Libra (utilidad)"
DIRS = {"A": "«Fiel»", "B": "«Tira»"}
PICK = "A"
W, H = 1180, 600
TOP, BOT = 38, 576


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The phosphor glass is dark in every theme.
GLASS = "#08140d"
GLASS_HI = "#10241a"
PGRID = "#16301f"
PGRID_HI = "#24452f"
P_INK = "#dff7e8"
P_DIM = "#9cc7ad"
GREEN = "#55e08c"
GREEN_HI = "#b4f5cd"
AMBERP = "#f4b552"
BRASS = ("#f2cf7a", "#c8952f", "#7c5a1b")

THEMES = {
    "slate": dict(GLOW=0, CASE=("#202a35", "#161d26"), PLATE="#323c47", EDGE="#0d1218", LABEL="#e3e8ee", DIM="#b0bac6",
                  INK="#f3f6f9", ACC="#4bd27d", ACC2="#f0af4c", WELL="#10161c", WELL_EDGE="#000000", KEY="#434f5c",
                  KEY_ON="#43976a", KEY_ON_INK="#f4fff8", SKIRT="#1b2027", SCALE="#a9b4c1", RULE="#58656f", SHADE=0.42,
                  SCREW="#9aa4ae", OFF=0.32, CAP=("#f4f6f8", "#a6aeb8", "#626b75")),
    "paper": dict(GLOW=0, CASE=("#d7e2ee", "#c4d3e3"), PLATE="#c9d8e8", EDGE="#7e93aa", LABEL="#1b2a3a", DIM="#3c4d60",
                  INK="#0f1c2a", ACC="#15753e", ACC2="#9c5711", WELL="#f6f9fc", WELL_EDGE="#7e93aa", KEY="#e1e9f2",
                  KEY_ON="#1f7a48", KEY_ON_INK="#ffffff", SKIRT="#2a323c", SCALE="#40526a", RULE="#93a7bc", SHADE=0.12,
                  SCREW="#8794a3", OFF=0.32, CAP=("#ffffff", "#c2c9d1", "#7c8590")),
    "night": dict(GLOW=2.2, CASE=("#132131", "#0b1420"), PLATE="#243549", EDGE="#04080d", LABEL="#d9e3ee", DIM="#a6b6c8",
                  INK="#eef3f8", ACC="#46c978", ACC2="#e8a743", WELL="#081019", WELL_EDGE="#000000", KEY="#30455d",
                  KEY_ON="#3a9068", KEY_ON_INK="#f4fff8", SKIRT="#161c24", SCALE="#9cacbf", RULE="#46586c", SHADE=0.55,
                  SCREW="#8692a0", OFF=0.32, CAP=("#e9edf1", "#9aa3ad", "#59626c")),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
PAN, WIDTH, GAIN = -0.10, 0.85, -3.0
DELAY_L, DELAY_R = 0.0, 0.6
CHAN, DC, MUTE, POL_L, POL_R, SAMPLES = 0, True, False, False, False, False
REF, NOTE, CENTS, HZ = 440.0, "A4", -8, 438
LVL_L, LVL_R, CORR = -13.0, -14.0, 1.00
TILT = math.radians(12)
CHANS = ["Stereo", "Swap", "Mono", "Left", "Right", "Mid", "Side"]


def reach(arm, width=WIDTH):
    return arm * (0.55 + 0.225 * width)


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))


def anodised(s, x, y, w, h, r=6):
    """Material::Anodised: a satin plate, a fine horizontal sheen, a lit top edge."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.06)), (0.5, PLATE), (1, mix(PLATE, "#000000", 0.08))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h * 0.4, r, fill=s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.25), (1, "#ffffff", 0)]))
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.12 if THEME != "paper" else 0.7)


def screws(s, x, y, w, h):
    for sx, sy in ((x + 9, y + 9), (x + w - 9, y + 9), (x + 9, y + h - 9), (x + w - 9, y + h - 9)):
        screw(s, sx, sy, 3.6, SCREW)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.08, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.08, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w, size=12):
    """Plate::Engraved with rules: the green tab, the name engraved, a rule to the end."""
    s.rect(x, y - 10, 3, 12, 1, fill=ACC)
    caps(s, x + 9, y, text, size, track=0.12)
    x0 = x + 9 + caps_w(text, size, 0.12) + 8
    if x0 < x + w - 6:
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def sub(s, x, y, text, w):
    caps(s, x, y, text, 11, DIM, track=0.08)
    x0 = x + caps_w(text, 11, 0.08) + 8
    if x0 < x + w - 4:
        s.line(x0, y - 4, x + w, y - 4, RULE, 0.8, op=0.7)


def off_ink():
    return mix(DIM, PLATE, OFF)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 2, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def cap_knob(s, cx, cy, r, v, default=0.0, hue=None):
    """KnobShape::Cap: a dark knurled skirt under a plain silver cap, a dark index line; the
    value's arc from the default in green (amber for the image), the default's notch."""
    hue = hue or ACC
    for i in range(11):
        a = ang(i / 10)
        big = i in (0, 5, 10)
        s.line(*pt(cx, cy, r + 4, a), *pt(cx, cy, r + (8.5 if big else 6.5), a), SCALE, 1.2 if big else 0.9)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.2, ang(min(v, default)), ang(max(v, default))), stroke=hue, sw=3,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 4, a), *pt(cx, cy, r + 10, a), INK, 2, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.2)), (1, mix(SKIRT, "#000000", 0.35))]))
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        s.line(*pt(cx, cy, r * 0.80, a), *pt(cx, cy, r - 0.8, a), mix(SKIRT, "#ffffff", 0.16), 0.7, op=0.8)
    s.circle(cx, cy, r - 0.6, fill="none", stroke=mix(SKIRT, "#ffffff", 0.45), sw=1.2)
    cr = r * 0.64
    hi, mid, lo = CAP
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, hi), (0.55, mid), (1, lo)], cx=0.38, cy=0.3, r=0.85))
    a = ang(v)
    s.line(*pt(cx, cy, cr * 0.15, a), *pt(cx, cy, r - 1.5, a), "#101317", max(1.8, r * 0.09))


def knob_cell(s, cx, top, lab, v, val, unit, r=22, ww=64, default=0.0, hue=None):
    s.text(cx, top + 10, lab, 12, LABEL, SANS, 500, "middle")
    ky = top + 28 + r
    cap_knob(s, cx, ky, r, v, default, hue)
    vwell(s, cx, ky + r + 11, ww, val, unit)
    return ky


def lamp_keys(s, x, y, w, h, labels, chosen, size=12, gap=4, rows=1):
    cols = math.ceil(len(labels) / rows)
    kw, kh = (w - gap * (cols - 1)) / cols, (h - gap * (rows - 1)) / rows
    for i, lab in enumerate(labels):
        kx, ky = x + (i % cols) * (kw + gap), y + (i // cols) * (kh + gap)
        on = i in (chosen if isinstance(chosen, (set, tuple, list)) else (chosen,))
        if on:
            if GLOW:
                s.rect(kx - 3, ky - 3, kw + 6, kh + 6, 6, fill=ACC, op=0.16)
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.16)), (1, KEY_ON)]),
                   stroke=mix(KEY_ON, "#000000", 0.4), sw=0.8)
            ink = KEY_ON_INK
        else:
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.10)), (1, mix(KEY, "#000000", 0.14))]),
                   stroke=EDGE, sw=0.8)
            ink = LABEL
        s.text(kx + kw / 2, ky + kh / 2 + size * 0.36, lab, size, ink, SANS, 600 if on else 500, "middle")


def glass(s, x, y, w, h, r=5):
    """Display::Phosphor: a black bezel, the green-black glass, its graticule laid by the caller."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, "#030605"), (1, mix(PLATE, "#000000", 0.55))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.38, r=0.9))


def bloom(s, pts, col, sw=1.6):
    if not GLOW:
        return
    for k, op in ((9, 0.08), (5, 0.15)):
        s.poly(pts, stroke=col, sw=sw + k, op=op)


# ------------------------------------------------------------------ the balance
def rod(s, x0, y0, x1, y1, w):
    s.line(x0, y0, x1, y1, BRASS[2], w + 1.6)
    s.line(x0, y0, x1, y1, BRASS[1], w)
    s.line(x0 - 0.4, y0, x1 - 0.4, y1, BRASS[0], max(0.8, w * 0.35), op=0.8)


def balance(s, cx, py, arm, gy1):
    """The scales: the beam tilted by the balance, the arms as long as the width, a pan per
    channel holding its level, delay and polarity; the pointer over a fine scale; the
    correlation along the foot."""
    tilt = PAN * TILT
    dx, dy = math.cos(tilt), math.sin(tilt)
    rch = reach(arm)
    lx, ly = cx - dx * rch, py - dy * rch
    rx, ry = cx + dx * rch, py + dy * rch
    # the pointer's scale over the pivot: L 100 … C … R 100
    R0 = 34
    for i in range(21):
        a = math.radians(-90 + (i - 10) * 3)
        big = i % 5 == 0
        s.line(*pt(cx, py, R0, a), *pt(cx, py, R0 + (8 if big else 5), a), AMBERP if big else P_DIM, 1.2 if big else 0.9)
    for lab, i in (("L", 0), ("C", 10), ("R", 20)):
        a = math.radians(-90 + (i - 10) * 3)
        tx, ty = pt(cx, py, R0 + 17, a)
        s.text(tx, ty + 4, lab, 11, P_INK, SANS, 600, "middle")
    data_open(s)
    pa = math.radians(-90) + tilt
    s.line(cx, py, *pt(cx, py, R0 + 6, pa), AMBERP, 1.6)
    data_close(s)
    s.text(cx + R0 + 30, py - R0 + 2, "L 10", 12, AMBERP, MONO, 500)
    # the post and the foot
    rod(s, cx, py, cx, gy1 - 30, 7)
    s.rect(cx - 92, gy1 - 30, 184, 8, 3, fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]))
    s.rect(cx - 140, gy1 - 22, 280, 8, 3, fill=s.lin([(0, BRASS[1]), (1, BRASS[2])]))
    # the beam and its pivot
    data_open(s)
    rod(s, lx, ly, rx, ry, 5)
    data_close(s)
    s.circle(cx, py, 9, fill=s.rad([(0, BRASS[0]), (1, BRASS[2])]), stroke="#3b2a0c", sw=1)
    s.circle(cx, py, 3, fill="#2a1d07")
    # the pans
    for side, (ex, ey, name, lvl, dly) in enumerate(((lx, ly, "Left", LVL_L, DELAY_L), (rx, ry, "Right", LVL_R, DELAY_R))):
        rim = ey + 62
        half = 48
        s.circle(ex, ey, 3.4, fill=BRASS[0])
        for ox in (-half + 6, 0, half - 6):
            s.line(ex, ey, ex + ox, rim, BRASS[1], 1, op=0.9)
        s.path(f"M{ex - half},{rim} Q{ex},{rim + 26} {ex + half},{rim} Z", fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]))
        s.line(ex - half, rim, ex + half, rim, BRASS[0], 2)
        s.text(ex, rim + 34, name, 12.5, P_INK, SANS, 600, "middle")
        bw = 96
        s.rect(ex - bw / 2, rim + 42, bw, 5, 2, fill=PGRID_HI)
        data_open(s)
        s.rect(ex - bw / 2, rim + 42, bw * (1 + lvl / 60), 5, 2, fill=GREEN)
        data_close(s)
        s.text(ex, rim + 64, f"Level {lvl:.0f} dB · Delay {dly:.1f} ms".replace("-", "−"), 11.5, P_INK, SANS, 500,
               "middle")
    # the correlation along the foot
    bx0, bx1, by = cx - 150, cx + 150, gy1 - 6
    s.line(bx0, by, bx1, by, PGRID_HI, 3)
    s.line(cx, by - 5, cx, by + 3, P_DIM, 1)
    data_open(s)
    s.line(cx, by, cx + (bx1 - cx) * CORR, by, GREEN, 3)
    data_close(s)
    s.text(bx0 - 8, by + 4, "−1", 11, P_DIM, MONO, 500, "end")
    s.text(bx1 + 8, by + 4, "+1", 11, P_DIM, MONO, 500)
    s.text(bx1 + 34, by + 4, "Correlation +1.00", 11.5, GREEN_HI, SANS, 600)


# ------------------------------------------------------------------ the tuner and the goniometer
def tuner(s, x, y, w, h):
    glass(s, x, y, w, h)
    cx = x + w / 2
    s.text(cx, y + 74, NOTE, 52, GREEN_HI, SANS, 500, "middle")
    s.text(cx, y + 106, f"−8 ct · {HZ} Hz", 13, P_INK, MONO, 500, "middle")
    # the needle on ±50 cents
    acx, acy, R = cx, y + h - 120, w / 2 - 30
    for c in range(-50, 51, 5):
        a = math.radians(-90 + c * 1.3)
        big = c % 25 == 0
        s.line(*pt(acx, acy, R, a), *pt(acx, acy, R + (10 if big else 6), a), P_INK if big else P_DIM, 1.3 if big else 0.9)
        if big:
            tx, ty = pt(acx, acy, R + 22, a)
            s.text(tx, ty + 4, f"{c:+d}".replace("+0", "0").replace("-", "−"), 11, P_DIM, MONO, 500, "middle")
    s.path(arc(acx, acy, R - 6, math.radians(-90 - 5 * 1.3), math.radians(-90 + 5 * 1.3)), stroke=GREEN, sw=4, op=0.55)
    data_open(s)
    a = math.radians(-90 + CENTS * 1.3)
    tip = pt(acx, acy, R - 2, a)
    bloom(s, [(acx, acy), tip], GREEN)
    s.line(acx, acy, *tip, GREEN, 2)
    data_close(s)
    s.circle(acx, acy, 5, fill=GLASS, stroke=GREEN, sw=1.5)
    s.text(cx, acy + 26, "cents", 11, P_DIM, SANS, 500, "middle")


def gonio(s, x, y, w, h):
    glass(s, x, y, w, h)
    cx, cy, R = x + w / 2, y + h / 2 + 2, min(w, h) / 2 - 22
    dia = [(cx, cy - R), (cx + R, cy), (cx, cy + R), (cx - R, cy)]
    s.poly(dia, stroke=PGRID_HI, sw=1, closed=True)
    s.line(cx, cy - R, cx, cy + R, PGRID, 1)
    s.line(cx - R, cy, cx + R, cy, PGRID, 1)
    s.text(cx, cy - R - 6, "M", 11, P_INK, SANS, 600, "middle")
    s.text(cx - R - 9, cy + 4, "S", 11, P_DIM, SANS, 600, "middle")
    s.text(cx + R + 9, cy + 4, "S", 11, P_DIM, SANS, 600, "middle")
    s.text(cx - R * 0.55 - 8, cy - R * 0.55 - 4, "L", 11, P_INK, SANS, 600, "middle")
    s.text(cx + R * 0.55 + 8, cy - R * 0.55 - 4, "R", 11, P_INK, SANS, 600, "middle")
    import random
    rnd = random.Random(4)
    data_open(s)
    for _ in range(260):
        m = rnd.gauss(0, 0.32)
        sd = rnd.gauss(0, 0.03)
        px, py = cx + (sd + 0.02 * m) * R, cy - m * R
        if abs(px - cx) + abs(py - cy) < R:
            s.circle(px, py, 1.1, fill=GREEN, op=0.75)
    data_close(s)
    # the balance and the width as set: a tick under the diamond, two on the side axis
    bx = cx + PAN * R
    s.line(bx, cy + R + 6, bx, cy + R + 14, AMBERP, 2)
    for sx in (-1, 1):
        wx = cx + sx * R * WIDTH / 2
        s.line(wx, cy - 6, wx, cy + 6, AMBERP, 2)


# ------------------------------------------------------------------ the cards
def arrival(s, x, y, w, h, own, other):
    """When the channel's transient arrives (0 … 2 ms), its own bright, the other side's faint:
    the two microphones lined up, from the delays as set."""
    glass(s, x, y, w, h, 4)
    x0, x1, base = x + 10, x + w - 10, y + h - 22
    X = lambda ms: x0 + (x1 - x0) * ms / 2.0
    for ms in (0, 0.5, 1, 1.5, 2):
        s.line(X(ms), y + 18, X(ms), base, PGRID if ms % 1 else PGRID_HI, 0.8)
    for ms, anc in ((0, "start"), (1, "middle"), (2, "end")):
        s.text(X(ms) + (-2 if anc == "start" else 2 if anc == "end" else 0), y + h - 7, f"{ms} ms", 11, P_DIM, MONO,
               500, anc)
    s.line(x0, base - 18, x1, base - 18, PGRID, 0.8)

    def hit(t0, col, op, sw):
        pts = []
        for i in range(121):
            t = 2.0 * i / 120
            v = 0.0 if t < t0 else math.exp(-(t - t0) / 0.38) * math.sin(2 * math.pi * (t - t0) / 0.5)
            pts.append((X(t), base - 18 - v * (h - 46) / 2))
        s.poly(pts, stroke=col, sw=sw, op=op)
    data_open(s)
    hit(other, P_DIM, 0.55, 1)
    hit(own, GREEN, 1, 1.8)
    data_close(s)
    s.text(x + 10, y + 14, "When it arrives", 11, P_DIM, SANS, 500)


def side_card(s, x, y, w, h, name, delay, pol, other):
    anodised(s, x, y, w, h)
    title(s, x + 12, y + 22, name, w - 24)
    v = delay / 100.0
    knob_cell(s, x + 62, y + 30, "Delay", v, f"{delay:.1f}", "ms", r=24, ww=70)
    caps(s, x + 124, y + 52, "Polarity", 11, DIM)
    lamp_keys(s, x + 122, y + 60, w - 134, 26, ["Ø Invert"], 0 if pol else -1)
    arrival(s, x + 12, y + 156, w - 24, h - 168, delay, other)


def centre_card(s, x, y, w, h):
    anodised(s, x, y, w, h)
    title(s, x + 12, y + 22, "Channels", w - 24)
    lamp_keys(s, x + 12, y + 32, w - 24, 48, CHANS, CHAN, rows=2, gap=4)
    sub(s, x + 14, y + 98, "Image", w - 26)
    knob_cell(s, x + w * 0.3, y + 102, "Balance", (PAN + 1) / 2, "L 10", "", r=28, ww=72, default=0.5)
    knob_cell(s, x + w * 0.7, y + 102, "Width", WIDTH / 2, "85", "%", r=28, ww=72, default=0.5)
    caps(s, x + 14, y + h - 14, "Delays in", 11, DIM)
    lamp_keys(s, x + 104, y + h - 30, w - 116, 22, ["ms", "Samples"], 1 if SAMPLES else 0, size=11.5)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[0], theme)
    case(s)
    # the tuner, tall on the left
    anodised(s, 12, 46, 200, 522)
    title(s, 24, 68, "Tuner", 176)
    tuner(s, 24, 80, 176, 396)
    caps(s, 26, 504, "Reference A", 11, DIM)
    vwell(s, 112, 512, 120, "440", "Hz")
    # the measure: the balance
    anodised(s, 222, 46, 736, 258)
    title(s, 234, 68, "The measure", 712)
    glass(s, 234, 78, 712, 218)
    balance(s, 590, 150, 355, 296)
    # the pans' cards and the shared corrections
    side_card(s, 222, 314, 210, 254, "Left", DELAY_L, POL_L, DELAY_R)
    centre_card(s, 442, 314, 296, 254)
    side_card(s, 748, 314, 210, 254, "Right", DELAY_R, POL_R, DELAY_L)
    # the goniometer and the output on the right
    anodised(s, 968, 46, 200, 522)
    title(s, 980, 68, "Goniometer", 176)
    gonio(s, 980, 80, 176, 238)
    sub(s, 982, 348, "Output", 174)
    knob_cell(s, 1068, 354, "Gain", (GAIN + 36) / 72, "−3.0", "dB", r=24, ww=78, default=0.5)
    lamp_keys(s, 980, 498, 176, 28, ["DC", "Mute"], (0,) if DC else ())
    for (sx, sy, sw_, sh_) in ((12, 46, 200, 522), (968, 46, 200, 522)):
        screws(s, sx, sy, sw_, sh_)
    return s


# ------------------------------------------------------------------ B «Tira»
def option_b():
    """A utility channel strip lying across: one long meter bridge over a row of modules."""
    use("slate")
    s = frame(UNIT, CASE[0])
    case(s)
    anodised(s, 12, 46, 1156, 150)
    title(s, 24, 68, "Meter bridge", 1132)
    glass(s, 24, 80, 1132, 104)
    for i, (lab, v) in enumerate((("L", LVL_L), ("R", LVL_R))):
        yy = 100 + i * 28
        s.text(40, yy + 8, lab, 12, P_INK, SANS, 600)
        s.rect(60, yy, 760, 10, 2, fill=PGRID_HI)
        s.rect(60, yy, 760 * (1 + v / 60), 10, 2, fill=GREEN)
        s.text(830, yy + 9, f"{v:.0f} dB".replace("-", "−"), 12, P_INK, MONO, 500)
    s.text(40, 172, "Correlation", 11.5, P_DIM, SANS, 500)
    s.rect(130, 164, 690, 5, 2, fill=PGRID_HI)
    s.rect(475, 164, 345 * CORR, 5, 2, fill=GREEN)
    s.text(900, 118, "A4  −8 ct", 22, GREEN_HI, SANS, 500)
    s.text(900, 146, "438 Hz · A = 440 Hz", 12, P_DIM, MONO, 500)
    mods = [("Channels", 300), ("Polarity", 150), ("Delays", 220), ("Image", 220), ("Gain", 226)]
    x = 12
    for name, w in mods:
        anodised(s, x, 206, w, 362)
        title(s, x + 12, 228, name, w - 24)
        if name == "Channels":
            lamp_keys(s, x + 12, 246, w - 24, 100, CHANS, CHAN, rows=4)
        elif name == "Polarity":
            lamp_keys(s, x + 12, 246, w - 24, 60, ["Ø Left", "Ø Right"], -1, rows=2)
            lamp_keys(s, x + 12, 330, w - 24, 60, ["DC", "Mute"], (0,), rows=2)
        elif name == "Delays":
            knob_cell(s, x + 56, 250, "Left", 0.0, "0.0", "ms")
            knob_cell(s, x + 164, 250, "Right", 0.006, "0.6", "ms")
            lamp_keys(s, x + 12, 380, w - 24, 26, ["ms", "Samples"], 0)
        elif name == "Image":
            knob_cell(s, x + 56, 250, "Balance", 0.45, "L 10", "", default=0.5)
            knob_cell(s, x + 164, 250, "Width", 0.425, "85", "%", default=0.5)
        else:
            knob_cell(s, x + w / 2, 250, "Gain", 0.458, "−3.0", "dB", r=30, default=0.5)
        x += w + 10
    return s
