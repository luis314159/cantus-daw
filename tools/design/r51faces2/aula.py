"""Aula (convolution reverb) — round 51's second batch of face mock-ups. Its skin kept: a hall's
brass plaque (Material::Brushed), the response under dark glass (Display::Glass) in gold with
the highs in slate blue, soft knobs (KnobShape::Soft), lamp keys, a stripe under the name,
screws and engraved rules.

A «Placa de la sala» (recommended): the response is an envelope editor — its handles are the
    time controls (pre-delay, attack, decay, gate, length); the tail's tone drawn as two
    bodies, the lows in gold and the highs in blue dying sooner (damping, the cuts); under it
    on brushed brass the rooms as engraved name plates by group, and Time / Tone / Output with
    Stretch and Mix as the heroes.
B «Cascada»: a waterfall (frequency × level × time) of the shaped tail, a room carousel over
    it, Stretch and Mix stacked at the right, the rest as label-beside-knob cells.

Three looks for A: Slate (the default), Paper (light champagne brass, dark ink; the glass stays
dark) and Night.
"""
import math
import random

from common2 import OUT, WORK, frame, save as _save1, standard_sheets, data_open, data_close
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, segmented, led, screw, A0, A1

UNIT = "aula"
NAME_ES = "Aula (reverb de convolución)"
DIRS = {"A": "«Placa de la sala»", "B": "«Cascada»"}
PICK = "A"

# The glass is dark in every theme.
GLASS = "#0f0d0a"
GRID = "#2b261d"
GRID_HI = "#40382a"
AXIS = "#b3a284"
GOLD_D = "#ecc751"       # accent on the glass (dark pair)
BLUE_D = "#84adcd"       # second voice on the glass
GHOST = "#8d8474"        # the original response, an outline
CHIP = "#241f17"
CHIP_INK = "#f3ead6"
CHIP_DIM = "#cbb994"
def save(s, unit, tag):
    """common2.save with retries: Edge can time out while other renders run."""
    for k in range(3):
        try:
            return _save1(s, unit, tag)
        except Exception:
            if k == 2:
                raise


THEME = "slate"
THEMES = {
    "slate": dict(DECK="#211d17", PLATE=("#3a3226", "#463c2d"), EDGE="#0c0a07", ACC="#ecc751", ACC_T="#ecc751",
                  BLUE="#84adcd", INK="#f4ecdc", LABEL="#e4d8c0", DIM="#b8a988", ENGRAVE="#d9c9a4",
                  RULE="#a08c64", WELL="#0d0b08", WELL_EDGE="#000000", BODY="#2b2620", SCALE="#a89676",
                  PLAQUE=("#4c4130", "#3a3124"), PLAQUE_INK="#ece0c6", PLAQUE_ON=("#e8c560", "#b8912c"),
                  ON_INK="#1c160b", SEG_GROUND="#2a241b", SEP="#ffffff", SEG_MIX=("#000000", 0.35),
                  SHADE=0.45, SCREW="#9a8c70", GRAIN=0.10, GLOW=False, RIM="#9a8a6c"),
    "paper": dict(DECK="#cfc4ac", PLATE=("#e2d8c2", "#d6cbb2"), EDGE="#8f826a", ACC="#86600a", ACC_T="#7a5808",
                  BLUE="#2e5c8a", INK="#1f1a12", LABEL="#33291b", DIM="#5a4d38", ENGRAVE="#3d3222",
                  RULE="#6e5f42", WELL="#f8f3e8", WELL_EDGE="#8f826a", BODY="#2b2620", SCALE="#5e5039",
                  PLAQUE=("#efe6d2", "#ddd1b6"), PLAQUE_INK="#2a2216", PLAQUE_ON=("#b88a20", "#8a640a"),
                  ON_INK="#ffffff", SEG_GROUND="#e2d8c2", SEP="#3d3222", SEG_MIX=("#000000", 0.08),
                  SHADE=0.14, SCREW="#8a7d64", GRAIN=0.16, GLOW=False, RIM=None),
    "night": dict(DECK="#0e0c09", PLATE=("#1f1a14", "#241e17"), EDGE="#000000", ACC="#f0cd5e", ACC_T="#f0cd5e",
                  BLUE="#8fb6d4", INK="#f2e9d6", LABEL="#e0d2b2", DIM="#b19f7c", ENGRAVE="#e3c674",
                  RULE="#8a7444", WELL="#070604", WELL_EDGE="#000000", BODY="#1d1915", SCALE="#a3906a",
                  PLAQUE=("#2c251c", "#221d16"), PLAQUE_INK="#e6d8ba", PLAQUE_ON=("#e8c560", "#b8912c"),
                  ON_INK="#1c160b", SEG_GROUND="#1a1611", SEP="#ffffff", SEG_MIX=("#000000", 0.35),
                  SHADE=0.6, SCREW="#7a6c52", GRAIN=0.07, GLOW=True, RIM="#857455"),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ parts
def brushed(s, base, hi):
    """Brushed brass (Material::Brushed): long horizontal grain lines on a soft vertical
    gradient — a seamless tile."""
    i = s.uid("br")
    rnd = random.Random(11)
    lines = "".join(
        f'<rect x="0" y="{y:.1f}" width="240" height="{rnd.uniform(0.4, 1.0):.2f}" fill="{"#ffffff" if rnd.random() < 0.55 else "#000000"}" '
        f'opacity="{rnd.uniform(0.15, 1.0) * GRAIN:.3f}"/>' for y in [k * 1.7 + rnd.uniform(-0.4, 0.4) for k in range(36)])
    s.defs.append(f'<pattern id="{i}" width="240" height="61" patternUnits="userSpaceOnUse">'
                  f'<rect width="240" height="61" fill="{base}"/>{lines}</pattern>')
    return f"url(#{i})"


def plate(s, x, y, w, h, r=6):
    """A brass plate: brushed fill, a darker edge, a lit top lip, four screws."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=brushed(s, PLATE[0], PLATE[1]), stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.lin([(0, "#ffffff", 0.06), (0.5, "#ffffff", 0.0), (1, "#000000", 0.10)]))
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.14)
    for cx, cy in ((x + 9, y + 9), (x + w - 9, y + 9), (x + 9, y + h - 9), (x + w - 9, y + h - 9)):
        screw(s, cx, cy, 3.6, SCREW)


def tw(text, size, weight=600, mono=False, track=0.0, upper=False):
    """A string's width at `size` px, measured with the real font (IBM Plex; no Medium cut, so
    500 measures with Regular)."""
    from PIL import ImageFont
    from common2 import FONT
    face = ("IBMPlexMono-Medium.ttf" if weight >= 500 else "IBMPlexMono-Regular.ttf") if mono else \
        ("IBMPlexSans-SemiBold.ttf" if weight >= 600 else "IBMPlexSans-Regular.ttf")
    text = text.upper() if upper else text
    return ImageFont.truetype(str(FONT / face), round(size * 4)).getlength(text) / 4 + track * size * len(text)


def engraved(s, x, y, w, title, size=11.5):
    """An engraved section name with printed rules either side (Plate::Engraved header)."""
    tw_ = tw(title, size, 600, track=0.16, upper=True)
    cx = x + w / 2
    s.line(x, y - 4, cx - tw_ / 2 - 10, y - 4, RULE, 1, op=0.8)
    s.line(cx + tw_ / 2 + 8, y - 4, x + w, y - 4, RULE, 1, op=0.8)
    s.text(cx, y, title, size, ENGRAVE, SANS, 600, "middle", track=0.16, upper=True)


def soft_knob(s, cx, cy, r, v, default=0.0, ticks=11, hero=False):
    """KnobShape::Soft: a soft-touch rubber body with a satin rim, a cream pointer, the value
    arc from the default on its track, a printed tick ring."""
    tr = r + (7 if hero else 5)
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = i in (0, ticks - 1, ticks // 2)
        x0, y0 = pt(cx, cy, tr + 2, a)
        x1, y1 = pt(cx, cy, tr + (7 if big else 5) + (1 if hero else 0), a)
        s.line(x0, y0, x1, y1, SCALE, 1.2 if big else 1.0)
    s.path(arc(cx, cy, r + 3.2, A0, A1), stroke=mix(PLATE[1], "#000000", 0.45), sw=3,
           extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 3.2, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy, r, fill="#000", op=0.6, filt=s.shadow(2.5, 2.6, 0.6))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.20)), (0.6, BODY), (1, mix(BODY, "#000000", 0.4))],
                                   cx=0.4, cy=0.32, r=0.75))
    if RIM:  # a satin rim (≥ 3:1 on the plate): on the dark themes the rubber body alone is ~1.1–1.4:1
        s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    else:
        s.circle(cx, cy, r - 1.2, fill="none", stroke=mix(BODY, "#ffffff", 0.25), sw=1, op=0.55)
    if hero:
        s.circle(cx, cy, r * 0.62, fill="none", stroke="#000000", sw=1, op=0.35)
        s.circle(cx, cy, r * 0.62 - 1, fill="none", stroke="#ffffff", sw=0.6, op=0.08)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.32, a)
    x1, y1 = pt(cx, cy, r * 0.86, a)
    s.line(x0, y0, x1, y1, "#f3e6c8", max(2.0, r * 0.085))


def cell(s, cx, top, label, value, unit, v, r=19, default=0.0, hero=False, ww=None):
    """The param cell: the label above, the knob, the value in a well with its unit dimmed."""
    s.text(cx, top + 10, label, 12 if hero else 10.5, LABEL, SANS, 600, "middle", track=0.04)
    cy = top + (30 if hero else 23) + r
    soft_knob(s, cx, cy, r, v, default, hero=hero)
    wy = cy + r + (17 if hero else 12)
    ww = ww or (84 if hero else 64)
    wh = 22 if hero else 19
    well(s, cx - ww / 2, wy, ww, wh, 3, ground=WELL, edge=WELL_EDGE)
    vs = 13.5 if hero else 11.5
    if unit:
        s.text(cx + (6 if hero else 4), wy + wh * 0.5 + vs * 0.36, value, vs, INK, MONO, 500, "end")
        s.text(cx + (9 if hero else 7), wy + wh * 0.5 + vs * 0.36, unit, 10, DIM, SANS, 500)
    else:
        s.text(cx, wy + wh * 0.5 + vs * 0.36, value, vs, INK, MONO, 500, "middle")
    return wy + wh


def lamp_key(s, x, y, w, h, label, on, glyph=False):
    """A lamp key (SwitchShape::Lamp): a dark key with a lamp that lights in the accent; with
    `glyph`, a small reversed envelope (a swell) says what the key does."""
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=0.45)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, "#3a3328"), (1, "#1d1913")]), stroke="#000", sw=0.8)
    s.line(x + 4, y + 1, x + w - 4, y + 1, "#ffffff", 0.8, op=0.14)
    led(s, x + 13, y + h / 2, 3.2, on, hue=GOLD_D, off="#4a4234")
    tx = x + 24
    if glyph:
        gx, gy = x + 24, y + h / 2 + 5
        s.poly([(gx, gy), (gx + 14, gy - 10), (gx + 14, gy)], fill="#e2d6bd", op=0.25, closed=True)
        s.poly([(gx, gy), (gx + 14, gy - 10), (gx + 14, gy)], stroke="#e2d6bd", sw=1.1)
        tx = x + 42
    s.text(tx + (x + w - tx) / 2 - 2, y + h / 2 + 4, label, 11, GOLD_D if on else "#e2d6bd", SANS, 600,
           "middle", track=0.06)


def chip(s, x, y, label, value, anchor="start", hot=False):
    """A label plate on the glass: label dim, value bright, on its own plate (ADR 0175 §1.1)."""
    lw = tw(label, 11, 600, track=0.06, upper=True)
    vw = tw(value, 12, 500, mono=True)
    w = 8 + lw + 9 + vw + 8
    x0 = x if anchor == "start" else x - w if anchor == "end" else x - w / 2
    s.rect(x0, y, w, 20, 3, fill=CHIP, stroke=mix(CHIP, GOLD_D, 0.35) if hot else None, sw=0.8)
    s.text(x0 + 8, y + 14, label, 11, CHIP_DIM, SANS, 600, track=0.06, upper=True)
    s.text(x0 + w - 8, y + 14.3, value, 12, CHIP_INK, MONO, 500, "end")
    return x0, w


# ------------------------------------------------------------------ the response (A)
T_END = 3.0           # the axis, seconds
PD, ATT = 0.060, 0.120
SLOPE_LO, SLOPE_HI = 29.0, 47.0    # dB/s: damping 45 % makes the highs die sooner
GATE_DB = -60.0
LEN_END = 2.86        # 100 % of the stretched response (2.6 s × 110 %)
ORIG_SLOPE = 27.3     # the original response, as loaded


def env(t, slope, start=0.0, rnd=None):
    """The shaped response's level in dB at t (None before it starts or after the gate)."""
    if t < PD:
        return None
    u = t - PD
    db = start - slope * u
    if u < ATT:
        g = max(u / ATT, 1e-4)
        db += 20 * math.log10(g)
    if rnd:
        db += rnd.gauss(0, 1.1)
    return db


def response(s, gx, gy, gw, gh, labels=True):
    """The glass: the original response as an outline, the shaped one as two bodies (lows gold,
    highs blue), and the handles that are the time controls, each with its chip."""
    s.rect(gx, gy, gw, gh, 4, fill=GLASS)
    s.rect(gx, gy, gw, gh, 4, fill=s.lin([(0, "#ffffff", 0.04), (0.35, "#ffffff", 0.0)]))
    X0, X1 = gx + 50, gx + gw - 14
    Y0, YF = gy + 54, gy + gh - 50      # 0 dB, −72 dB
    pxs = (X1 - X0) / T_END
    pdb = (YF - Y0) / 72.0
    X = lambda t: X0 + t * pxs
    Y = lambda db: Y0 + min(72.0, max(0.0, -db)) * pdb
    # grid on the dB marks and the half seconds
    for db in (-12, -24, -36, -48, -60):
        s.line(X0, Y(db), X1, Y(db), GRID, 1)
    for k in range(1, 7):
        s.line(X(k * 0.5), Y0, X(k * 0.5), YF, GRID, 1)
    s.line(X0, YF, X1, YF, GRID_HI, 1.2)
    s.line(X0, Y0, X1, Y0, GRID, 1)
    for db in (0, -24, -48, -72):
        s.text(X0 - 8, Y(db) + 3.5, "0 dB" if db == 0 else f"−{-db}", 11, AXIS, MONO, 400, "end")
    for k in range(0, 7):
        t = k * 0.5
        lab = "0" if k == 0 else f"{t:.1f} s"
        s.text(X(t), gy + gh - 8, lab, 11, AXIS, MONO, 400, "start" if k == 0 else "end" if k == 6 else "middle")
    # the original response: a faint outline from 0, as it was loaded
    data_open(s)
    rnd = random.Random(4)
    pts = []
    n = 420
    for i in range(n + 1):
        t = i / n * T_END
        db = -ORIG_SLOPE * t + (-6 + 6 * min(1, t / 0.02)) + rnd.gauss(0, 1.0)
        pts.append((X(t), Y(db)))
    s.poly(pts, stroke=GHOST, sw=1, op=0.9)
    # the shaped response's bodies: the lows (gold) and the highs (blue) inside them
    gate_t = PD + (-GATE_DB) / SLOPE_LO
    edges = []
    for slope, start, col, fop, sw in ((SLOPE_LO, 0.0, GOLD_D, 0.40, 1.6), (SLOPE_HI, -4.0, BLUE_D, 0.42, 1.3)):
        rr = random.Random(9 if col == GOLD_D else 13)
        top = []
        for i in range(n + 1):
            t = PD + i / n * (gate_t - PD)
            db = env(t, slope, start, rr)
            if db is None:
                continue
            top.append((X(t), Y(db)))
        body = [(X(PD), YF)] + top + [(top[-1][0], YF)]
        s.poly(body, fill=s.lin([(0, col, fop), (1, col, fop * 0.3)]), closed=True)
        edges.append((top, col, sw))
    for top, col, sw in reversed(edges):
        s.poly(top, stroke=col, sw=sw)
    data_close(s)
    # the gate: a dashed line across, the body ends where the lows reach it
    gy_ = Y(GATE_DB)
    s.line(X0, gy_, X1, gy_, "#e9d9b4", 1, dash="5 4", op=0.85)
    s.line(X(gate_t), Y(-SLOPE_LO * (gate_t - PD)), X(gate_t), YF, GOLD_D, 1.4)
    s.circle(X1 - 4, gy_, 5, fill="#e9d9b4", stroke=GLASS, sw=1.5)
    # the attack ramp's handle at its top, the decay's handle on the slope
    s.circle(X(PD + ATT), Y(-SLOPE_LO * ATT) + 1, 5, fill="#ffffff", stroke=GLASS, sw=1.5)
    td = 1.05
    s.circle(X(td), Y(-SLOPE_LO * (td - PD)), 5, fill="#ffffff", stroke=GLASS, sw=1.5)
    # pre-delay: a bracket from zero to where the response starts; length: its end
    ry = YF + 6
    s.line(X0, ry, X(PD), ry, "#e9d9b4", 1.2)
    s.line(X0, ry - 3, X0, ry + 3, "#e9d9b4", 1.2)
    s.circle(X(PD), ry, 5, fill="#e9d9b4", stroke=GLASS, sw=1.5)
    s.line(X(LEN_END), Y(-36), X(LEN_END), ry, "#e9d9b4", 1, dash="3 3", op=0.85)
    s.circle(X(LEN_END), ry, 5, fill="#e9d9b4", stroke=GLASS, sw=1.5)
    if labels:
        chip(s, X(PD) + 10, ry - 2, "Pre-delay", "60 ms")
        chip(s, X(PD + ATT) + 10, Y0 - 24, "Attack", "120 ms")
        chip(s, X(td) + 12, Y(-SLOPE_LO * (td - PD)) - 34, "Decay", "70 %")
        chip(s, X(LEN_END) - 14, gy_ - 24, "Gate", "−60 dB", anchor="end")
        chip(s, X(LEN_END) - 12, ry - 2, "Length", "100 %", anchor="end")
    return X, Y


def tone_inset(s, x, y, w, h):
    """The tail's tone in frequency, in the glass's empty top-right corner: the low and high
    cuts (12 dB/oct) at the start (gold), and one second later (blue, dashed) the highs
    pulled down by damping."""
    s.rect(x, y, w, h, 3, fill="#17140f", stroke=GRID_HI, sw=1)
    s.text(x + 9, y + 17, "TONE", 11.5, "#e4d8c0", SANS, 600, track=0.1)
    w2 = tw("at 1 s", 11, 500)
    w1 = tw("start", 11, 500)
    xb = x + w - 9 - w2
    s.text(xb, y + 17, "at 1 s", 11, "#cbb994", SANS, 500)
    s.line(xb - 20, y + 13, xb - 5, y + 13, BLUE_D, 1.8, dash="3 2")
    xa = xb - 32 - w1
    s.text(xa, y + 17, "start", 11, "#cbb994", SANS, 500)
    s.line(xa - 20, y + 13, xa - 5, y + 13, GOLD_D, 1.8)
    px0, px1, py0, py1 = x + 8, x + w - 8, y + 28, y + h - 22
    lo, hi = math.log10(20), math.log10(20000)
    FX = lambda f: px0 + (math.log10(f) - lo) / (hi - lo) * (px1 - px0)
    FY = lambda db: py0 + min(30.0, -db) / 30.0 * (py1 - py0)
    for f in (100, 1000, 10000):
        s.line(FX(f), py0, FX(f), py1, GRID, 1)
    s.line(px0, FY(0), px1, FY(0), GRID, 1)
    s.line(px0, py1, px1, py1, GRID_HI, 1)

    def resp(f, late):
        db = 0.0
        if f < 120:
            db -= 12 * math.log2(120 / f)
        if f > 9000:
            db -= 12 * math.log2(f / 9000)
        if late and f > 600:
            db -= 0.45 * 26 * math.log2(f / 600) / 4
        return db
    fs = [20 * 1000 ** (k / 80) for k in range(81)]
    data_open(s)
    s.path("M" + " L".join(f"{FX(f):.1f},{FY(resp(f, True)):.1f}" for f in fs), stroke=BLUE_D, sw=1.5,
           extra=' stroke-dasharray="3 2" stroke-linejoin="round"')
    s.poly([(FX(f), FY(resp(f, False))) for f in fs], stroke=GOLD_D, sw=1.8)
    data_close(s)
    for f in (120, 9000):
        s.circle(FX(f), FY(-3), 3, fill="#ffffff", stroke="#17140f", sw=1)
    s.text(FX(120) + 2, py1 + 15, "120 Hz", 11, AXIS, MONO, 400, "middle")
    s.text(FX(9000) - 6, py1 + 15, "9.0 kHz", 11, AXIS, MONO, 400, "middle")
    s.text(FX(1000), py1 + 15, "1k", 11, AXIS, MONO, 400, "middle")


def legend(s, x, y):
    """The glass's legend, top right: what each drawn thing is."""
    items = (("Original", "line"), ("Lows", GOLD_D), ("Highs", BLUE_D))
    xx = x
    for lab, col in items:
        if col == "line":
            s.line(xx, y - 4, xx + 16, y - 4, GHOST, 1.4)
        else:
            s.rect(xx, y - 9, 14, 10, 1.5, fill=col, op=0.65, stroke=col, sw=1)
        s.text(xx + 21, y, lab, 11, "#e4d8c0", SANS, 500)
        xx += 21 + tw(lab, 11, 500) + 18


# ------------------------------------------------------------------ the rooms
GROUPS = {
    "Rooms": [("Studio room", "0.4 s"), ("Small room", "0.2 s"), ("Wood room", "0.6 s"), ("Live room", "0.9 s"),
              ("Ambience", "0.2 s")],
    "Halls": [("Chamber", "1.3 s"), ("Stone chamber", "1.8 s"), ("Concert hall", "2.2 s"), ("Large hall", "3.0 s"),
              ("Cathedral", "6.0 s")],
    "Plates & springs": [("Plate", "1.8 s"), ("Vocal plate", "1.2 s"), ("Dark plate", "2.5 s"), ("Spring", "1.8 s"),
                         ("Long spring", "3.2 s")],
}


def tabs(s, x, y, w, h, labels, weights, chosen):
    """The room groups: a segmented choice whose segments are sized to their words."""
    s.rect(x, y, w, h, 4, fill=mix(SEG_GROUND, SEG_MIX[0], SEG_MIX[1]), stroke=WELL_EDGE, sw=0.8)
    xx = x
    for i, (lab, k) in enumerate(zip(labels, weights)):
        cw = w * k
        if i == chosen:
            s.rect(xx + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, mix(ACC, "#ffffff", 0.12)), (1, ACC)]))
        elif i and i != chosen + 1:
            s.line(xx, y + 5, xx, y + h - 5, SEP, 0.6, op=0.08 if SEP == "#ffffff" else 0.35)
        s.text(xx + cw / 2, y + h / 2 + 4, lab, 11, ON_INK if i == chosen else LABEL, SANS,
               600 if i == chosen else 500, "middle")
        xx += cw


def name_plate(s, x, y, w, h, name, rt, on):
    """An engraved brass name plate: bevelled, a lamp at the left, the room's decay time at
    the right; the chosen one polished gold with dark ink."""
    s.rect(x, y + 1.2, w, h, 3, fill="#000", op=0.35 if THEME != "paper" else 0.12)
    if on and GLOW:
        s.rect(x - 3, y - 3, w + 6, h + 6, 6, fill=GOLD_D, op=0.16)
    if on:
        s.rect(x, y, w, h, 3, fill=s.lin([(0, PLAQUE_ON[0]), (1, PLAQUE_ON[1])]), stroke=mix(PLAQUE_ON[1], "#000000", 0.4),
               sw=0.8)
        s.line(x + 3, y + 1, x + w - 3, y + 1, "#ffffff", 0.8, op=0.45)
        led(s, x + 12, y + h / 2, 3.2, True, hue="#fff1c2")
        ink, dim = ("#1c160b", "#3a2c10") if THEME != "paper" else ("#ffffff", "#fff4d8")
    else:
        s.rect(x, y, w, h, 3, fill=s.lin([(0, PLAQUE[0]), (1, PLAQUE[1])]), stroke=EDGE, sw=0.8)
        s.line(x + 3, y + 1, x + w - 3, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)
        s.circle(x + 12, y + h / 2, 3.2, fill=mix(PLAQUE[1], "#000000", 0.45))
        ink, dim = PLAQUE_INK, DIM
    s.text(x + 24, y + h / 2 + 4, name, 11, ink, SANS, 600 if on else 500)
    s.text(x + w - 9, y + h / 2 + 4, rt, 11, dim, MONO, 500, "end")


def rooms(s, x, y, w, group="Halls", chosen="Concert hall", rows_h=30, gap=6):
    engraved(s, x, y + 12, w, "Room")
    labels = list(GROUPS)
    tabs(s, x, y + 22, w, 22, ["Rooms", "Halls", "Plates & springs"], (0.27, 0.27, 0.46), labels.index(group))
    yy = y + 52
    for name, rt in GROUPS[group]:
        name_plate(s, x, yy, w, rows_h, name, rt, name == chosen)
        yy += rows_h + gap
    # a file: drop it anywhere on the face, or load one
    fy = yy + 4
    s.rect(x, fy, w, 34, 4, fill="none", stroke=RULE, sw=1, extra=' stroke-dasharray="4 3"')
    s.text(x + 10, fy + 21, "Drop a WAV here, or", 10.5, DIM, SANS, 500)
    bx = x + w - 100
    s.rect(bx, fy + 6, 92, 22, 3, fill=s.lin([(0, "#4a4132"), (1, "#2a241b")]), stroke="#000", sw=0.8)
    s.line(bx + 3, fy + 7, bx + 89, fy + 7, "#ffffff", 0.8, op=0.14)
    s.text(bx + 46, fy + 21, "Load file", 10.5, "#efe3c8", SANS, 600, "middle")
    return fy + 34


def vrule(s, x, y0, y1):
    s.line(x, y0, x, y1, "#000000", 1, op=0.35 if THEME != "paper" else 0.18)
    s.line(x + 1, y0, x + 1, y1, "#ffffff", 1, op=0.08 if THEME != "paper" else 0.5)


# ------------------------------------------------------------------ A
def option_a4(theme="slate"):
    """Pass 4's A at 1000 × 640 (kept for the record; not rendered)."""
    """A «Placa de la sala»: the response is the editor; the rooms are name plates; Stretch and
    Mix lead Time and Output."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    # the bezel round the glass (a brass frame, no screws) and the lower brass plate
    s.rect(14, 48, 972, 254, 6, fill="#000", op=SHADE)
    s.rect(14, 46, 972, 254, 6, fill=brushed(s, PLATE[0], PLATE[1]), stroke=EDGE, sw=1)
    if GLOW:  # Night: the glass's backlight bleeds a gold line round its edge
        s.rect(19, 49, 962, 248, 8, fill="none", stroke=GOLD_D, sw=5, op=0.10)
        s.rect(22, 52, 956, 242, 5, fill="none", stroke=GOLD_D, sw=1.2, op=0.45)
    response(s, 24, 54, 952, 238)
    s.text(36, 71, "CONCERT HALL", 10.5, "#e4d8c0", SANS, 600, track=0.12)
    s.text(130, 71, "· true stereo · 2.86 s · stretched 110 %", 10.5, "#cbb994", SANS, 500)
    legend(s, 742, 71)
    tone_inset(s, 740, 84, 226, 96)
    plate(s, 14, 308, 972, 300)
    # the rooms
    rooms(s, 30, 316, 236)
    vrule(s, 278, 322, 596)
    # time: Stretch leads; the grid's six are the glass's handles
    engraved(s, 290, 328, 326, "Time")
    cell(s, 334, 386, "Stretch", "110", "%", 0.40, r=40, hero=True, default=1 / 3)
    s.text(334, 562, "RT60  2.4 s", 10.5, DIM, MONO, 500, "middle")
    top1, top2 = 348, 484
    cell(s, 420, top1, "Pre-delay", "60", "ms", 0.12)
    cell(s, 498, top1, "Attack", "120", "ms", 0.12)
    cell(s, 576, top1, "Decay", "70", "%", 0.68, default=1.0)
    cell(s, 420, top2, "Length", "100", "%", 1.0, default=1.0)
    cell(s, 498, top2, "Gate", "−60", "dB", 0.55)
    s.text(576, top2 + 10, "Reverse", 10.5, LABEL, SANS, 600, "middle", track=0.04)
    lamp_key(s, 538, top2 + 32, 76, 26, "Off", False, glyph=True)
    vrule(s, 628, 322, 596)
    # tone and width
    engraved(s, 640, 328, 162, "Tone and width")
    cell(s, 680, top1, "Low cut", "120", "Hz", 0.24)
    cell(s, 762, top1, "High cut", "9.0", "kHz", 0.72, default=1.0)
    cell(s, 680, top2, "Damping", "45", "%", 0.45)
    cell(s, 762, top2, "Width", "120", "%", 0.60, default=0.5)
    vrule(s, 814, 322, 596)
    # output: Mix leads
    engraved(s, 826, 328, 150, "Output")
    cell(s, 901, 338, "Mix", "25", "%", 0.25, r=40, hero=True)
    cell(s, 901, 502, "Level", "+0.0", "dB", 0.5, default=0.5)
    return s


def frame_wide(unit, deck, theme="slate", W=1100):
    """The shell at 1100 px. The app's header and footer come from the 1000-px shot (halved
    200 %), cut where they are empty and laid out again the way the app lays a wider window:
    the title at the left, the preset field centred, the buttons at the right, the gaps filled
    with an empty column of the same header (its ground and its accent line). Nothing is
    scaled, so no glyph is stretched."""
    from PIL import Image
    from common2 import shell_parts, HEADER, FOOTER
    from svgkit import Svg
    (w, h), hp, fp = shell_parts(unit, theme)
    hd = Image.open(hp).convert("RGB")
    ft = Image.open(fp).convert("RGB")
    H2 = Image.new("RGB", (W, HEADER))
    fill = hd.crop((330, 0, 331, HEADER)).resize((W, HEADER))
    H2.paste(fill, (0, 0))
    H2.paste(hd.crop((0, 0, 335, HEADER)), (0, 0))
    H2.paste(hd.crop((335, 0, 625, HEADER)), (335 + (W - w) // 2 + 20, 0))
    H2.paste(hd.crop((625, 0, w, HEADER)), (625 + (W - w), 0))
    F2 = Image.new("RGB", (W, FOOTER))
    F2.paste(ft.crop((600, 0, 601, FOOTER)).resize((W, FOOTER)), (0, 0))
    F2.paste(ft.crop((0, 0, 500, FOOTER)), (0, 0))
    F2.paste(ft.crop((500, 0, w, FOOTER)), (500 + (W - w), 0))
    hp2 = WORK / f"{unit}-{theme}-header-{W}.png"
    fp2 = WORK / f"{unit}-{theme}-footer-{W}.png"
    H2.save(hp2)
    F2.save(fp2)
    s = Svg(W, h, deck)
    s.image(0, 0, W, HEADER, hp2)
    s.image(0, h - FOOTER, W, FOOTER, fp2)
    return s


def rooms_compact(s, x, y, w, group="Halls", chosen="Concert hall"):
    """The rooms for the lower plate's one row: the header with a Load-file key at its
    right, the group tabs, five name plates."""
    s.text(x, y + 13, "ROOM", 11.5, ENGRAVE, SANS, 600, track=0.16)
    s.line(x + tw("Room", 11.5, 600, track=0.16, upper=True) + 8, y + 9, x + w - 106, y + 9, RULE, 1, op=0.8)
    bx = x + w - 96
    s.rect(bx, y, 96, 20, 3, fill=s.lin([(0, "#4a4132"), (1, "#2a241b")]), stroke="#000", sw=0.8)
    s.line(bx + 3, y + 1, bx + 93, y + 1, "#ffffff", 0.8, op=0.14)
    s.text(bx + 48, y + 14.5, "Load file…", 11, "#efe3c8", SANS, 600, "middle")
    labels = list(GROUPS)
    tabs(s, x, y + 28, w, 22, ["Rooms", "Halls", "Plates & springs"], (0.27, 0.27, 0.46), labels.index(group))
    yy = y + 58
    for name, rt in GROUPS[group]:
        name_plate(s, x, yy, w, 24, name, rt, name == chosen)
        yy += 28


def rcell(s, cx, label, value, unit, v, r=22, default=0.0, hero=False, ly=433, cy=498, wy=558):
    """A cell of the one row: every label on one baseline, every knob on one centre, every
    value well on one line — heroes larger, the rhythm the same."""
    s.text(cx, ly, label, 12 if hero else 11, LABEL, SANS, 600, "middle", track=0.04)
    soft_knob(s, cx, cy, r, v, default, hero=hero)
    ww = 84 if hero else 66
    wh = 22 if hero else 20
    well(s, cx - ww / 2, wy, ww, wh, 3, ground=WELL, edge=WELL_EDGE)
    vs = 13.5 if hero else 12
    s.text(cx + (6 if hero else 4), wy + wh * 0.5 + vs * 0.36, value, vs, INK, MONO, 500, "end")
    s.text(cx + (9 if hero else 7), wy + wh * 0.5 + vs * 0.36, unit, 11, DIM, SANS, 500)


def group_head(s, x0, x1, y, title):
    engraved(s, x0, y, x1 - x0, title)


def option_a(theme="slate"):
    """A «Placa de la sala», pass 5 (1100 × 640): the glass is the editor — attack, decay, gate
    and length live only as its handles; one row of knobs below (Stretch and Mix the heroes,
    every knob ≥ 44 px); the rooms as plates beside it."""
    use(theme)
    W = 1100
    s = frame_wide(UNIT, DECK, theme=theme, W=W)
    s.rect(14, 48, W - 28, 344, 6, fill="#000", op=SHADE)
    s.rect(14, 46, W - 28, 344, 6, fill=brushed(s, PLATE[0], PLATE[1]), stroke=EDGE, sw=1)
    if GLOW:  # Night: the glass's backlight bleeds a gold line round its edge
        s.rect(19, 49, W - 38, 338, 8, fill="none", stroke=GOLD_D, sw=5, op=0.10)
        s.rect(22, 52, W - 44, 332, 5, fill="none", stroke=GOLD_D, sw=1.2, op=0.45)
    response(s, 24, 54, W - 48, 328)
    s.text(36, 74, "CONCERT HALL", 11.5, "#e4d8c0", SANS, 600, track=0.12)
    s.text(36 + tw("Concert hall", 11.5, 600, track=0.12, upper=True) + 6, 74, "· true stereo · 2.86 s", 11,
           "#cbb994", SANS, 500)
    lamp_key(s, 330, 61, 108, 21, "Reverse", False, glyph=True)
    legend(s, W - 258, 73)
    tone_inset(s, W - 290, 86, 256, 112)
    plate(s, 14, 398, W - 28, 210)
    rooms_compact(s, 32, 412, 262)
    vrule(s, 308, 412, 594)
    group_head(s, 322, 506, 418, "Time")
    rcell(s, 370, "Stretch", "110", "%", 0.40, r=40, hero=True, default=1 / 3)
    rcell(s, 462, "Pre-delay", "60", "ms", 0.12)
    vrule(s, 520, 412, 594)
    group_head(s, 534, 790, 418, "Tone")
    rcell(s, 578, "Low cut", "120", "Hz", 0.24)
    rcell(s, 662, "High cut", "9.0", "kHz", 0.72, default=1.0)
    rcell(s, 746, "Damping", "45", "%", 0.45)
    vrule(s, 804, 412, 594)
    group_head(s, 818, 1072, 418, "Space and output")
    rcell(s, 860, "Width", "120", "%", 0.60, default=0.5)
    rcell(s, 948, "Mix", "25", "%", 0.25, r=40, hero=True)
    rcell(s, 1036, "Level", "+0.0", "dB", 0.5, default=0.5)
    return s


# ------------------------------------------------------------------ B
def hcell(s, x, y, w, label, value, unit, v, default=0.0, r=18):
    """A cell with the label beside the knob: the knob at the left, the label over the value
    well at its right (B's cells, so its rows read as a list of instruments, not cards)."""
    cx, cy = x + r + 8, y + 33
    soft_knob(s, cx, cy, r, v, default, ticks=0)
    tx = x + 2 * r + 22
    s.text(tx, y + 23, label, 10.5, LABEL, SANS, 600, track=0.04)
    ww = w - (tx - x) - 8
    well(s, tx, y + 30, ww, 19, 3, ground=WELL, edge=WELL_EDGE)
    s.text(tx + ww - (26 if unit else 8), y + 44, value, 11.5, INK, MONO, 500, "end")
    if unit:
        s.text(tx + ww - 23, y + 44, unit, 10, DIM, SANS, 500)


def level_ft(f, t, rnd):
    """The shaped tail's level (dB) at frequency f and time t: the cuts at 120 Hz and 9 kHz
    (12 dB/oct), the highs dying sooner (damping), the attack's fade-in."""
    lf = math.log2(f / 1000.0)
    base = -6 - 2.5 * lf
    if f < 120:
        base -= 12 * math.log2(120 / f)
    if f > 9000:
        base -= 12 * math.log2(f / 9000)
    slope = SLOPE_LO + max(0.0, lf + 2.5) * 6.5
    u = t - PD
    db = base - slope * u
    if u < ATT:
        db += 20 * math.log10(max(u / ATT, 1e-3))
    return db + rnd.uniform(-1.2, 1.2)


def option_b():
    use("slate")
    s = frame(UNIT, DECK, theme="slate")
    # the carousel
    plate(s, 14, 46, 746, 40)
    for bx, gl in ((26, "‹"), (722, "›")):
        s.rect(bx, 54, 26, 24, 3, fill=s.lin([(0, "#4a4132"), (1, "#2a241b")]), stroke="#000", sw=0.8)
        s.text(bx + 13, 71, gl, 15, "#efe3c8", SANS, 600, "middle")
    s.rect(300, 53, 260, 26, 4, fill=WELL, stroke="#000", sw=0.8)
    s.text(430, 71, "Concert hall  ·  2.2 s", 12.5, ACC, SANS, 600, "middle")
    s.text(70, 71, "HALLS  3 / 5", 10.5, ENGRAVE, SANS, 600, track=0.12)
    s.text(706, 71, "true stereo · 2.86 s", 10.5, DIM, SANS, 500, "end")
    # the waterfall
    s.rect(14, 92, 746, 356, 6, fill=brushed(s, PLATE[0], PLATE[1]), stroke=EDGE, sw=1)
    gx, gy, gw, gh = 22, 100, 730, 340
    s.rect(gx, gy, gw, gh, 4, fill=GLASS)
    fx0, fx1, by, hs = 74, 520, 418, 2.2
    n = 14
    dx, dy = 13.5, -13.0
    lo, hi = math.log10(20), math.log10(20000)
    FX = lambda f: fx0 + (math.log10(f) - lo) / (hi - lo) * (fx1 - fx0)
    gate_t = PD + (-GATE_DB) / SLOPE_LO
    # the floor's grid: frequency lines running back in time
    for f in (100, 1000, 10000):
        s.line(FX(f), by, FX(f) + dx * (n - 1), by + dy * (n - 1), GRID_HI, 1)
    s.line(fx0, by, fx0 + dx * (n - 1), by + dy * (n - 1), GRID_HI, 1)
    s.line(fx1, by, fx1 + dx * (n - 1), by + dy * (n - 1), GRID_HI, 1)
    rnd = random.Random(5)
    freqs = [20 * (1000 ** (k / 90)) for k in range(91)]
    for i in reversed(range(n)):
        t = PD + ATT + i / (n - 1) * (gate_t - PD - ATT)
        ox, oy = dx * i, dy * i
        pts = []
        for f in freqs:
            db = max(-72.0, min(0.0, level_ft(f, t, rnd)))
            pts.append((FX(f) + ox, by + oy - (db + 72) * hs))
        poly = [(fx0 + ox, by + oy)] + pts + [(fx1 + ox, by + oy)]
        k = i / (n - 1)
        col = mix(GOLD_D, BLUE_D, k * 0.85)
        s.poly(poly, fill=GLASS, op=0.92, closed=True)
        s.poly(poly, fill=col, op=0.16 * (1 - k * 0.6), closed=True)
        s.poly(pts, stroke=col, sw=1.6 if i == 0 else 1.1, op=1.0 - k * 0.45)
    for f, lab in ((100, "100"), (1000, "1k"), (10000, "10k")):
        s.text(FX(f), by + 18, lab, 9.5, AXIS, MONO, 400, "middle")
    s.text(fx0, by + 18, "20 Hz", 9.5, AXIS, MONO, 400, "start")
    for db in (0, -24, -48, -72):
        yy = by - (db + 72) * hs
        s.line(fx0 - 4, yy, fx0, yy, AXIS, 1)
        s.text(fx0 - 8, yy + 3.5, "0 dB" if db == 0 else f"−{-db}", 9.5, AXIS, MONO, 400, "end")
    for k, lab in ((0, "0.2 s"), (n // 2, "1.1 s"), (n - 1, "2.1 s")):  # the slices' times
        x, y = fx1 + dx * k + 10, by + dy * k + 8
        s.text(x, y, lab, 9.5, AXIS, MONO, 400)
    s.text(36, 122, "THE TAIL — LEVEL BY FREQUENCY, OVER TIME", 10.5, "#e4d8c0", SANS, 600, track=0.1)
    s.text(36, 140, "the highs die sooner (damping 45 %) · cut under 120 Hz and over 9 kHz", 10.5, "#cbb994", SANS, 500)
    # the heroes, stacked at the right
    plate(s, 770, 46, 216, 402)
    engraved(s, 784, 76, 188, "Size and mix")
    cell(s, 878, 96, "Stretch", "110", "%", 0.40, r=46, hero=True, default=1 / 3)
    cell(s, 878, 268, "Mix", "25", "%", 0.25, r=46, hero=True)
    # the rest: label-beside-knob cells in two rows
    plate(s, 14, 456, 746, 152)
    engraved(s, 28, 476, 718, "Time, tone and output")
    xs = [24 + k * 122 for k in range(6)]
    for x, (lab, val, u, v, d) in zip(xs, (("Pre-delay", "60", "ms", 0.12, 0), ("Attack", "120", "ms", 0.12, 0),
                                          ("Decay", "70", "%", 0.68, 1), ("Length", "100", "%", 1.0, 1),
                                          ("Gate", "−60", "dB", 0.55, 0))):
        hcell(s, x, 482, 120, lab, val, u, v, d)
    s.text(xs[5] + 8, 505, "Reverse", 10.5, LABEL, SANS, 600, track=0.04)
    lamp_key(s, xs[5] + 8, 512, 90, 24, "Off", False)
    xs2 = [24 + k * 146 for k in range(5)]
    for x, (lab, val, u, v, d) in zip(xs2, (("Low cut", "120", "Hz", 0.24, 0), ("High cut", "9.0", "kHz", 0.72, 1),
                                           ("Damping", "45", "%", 0.45, 0), ("Width", "120", "%", 0.6, 0.5),
                                           ("Level", "+0.0", "dB", 0.5, 0.5))):
        hcell(s, x, 540, 144, lab, val, u, v, d)
    # a file
    plate(s, 770, 456, 216, 152)
    engraved(s, 784, 476, 188, "From a file")
    s.rect(784, 488, 188, 104, 4, fill="none", stroke=RULE, sw=1, extra=' stroke-dasharray="4 3"')
    s.text(878, 516, "Drop a WAV here,", 10.5, DIM, SANS, 500, "middle")
    s.text(878, 532, "or load one", 10.5, DIM, SANS, 500, "middle")
    s.rect(832, 548, 92, 24, 3, fill=s.lin([(0, "#4a4132"), (1, "#2a241b")]), stroke="#000", sw=0.8)
    s.text(878, 564, "Load file", 10.5, "#efe3c8", SANS, 600, "middle")
    return s


# ------------------------------------------------------------------ checks and text
def pairs():
    """The contrast pairs of the current theme (what, ink, ground, kind): text 4.5:1, ui 3:1."""
    pl = PLATE[1]
    rim = [("knob rim on brass", RIM, PLATE[0], "ui"), ("knob rim on brass, light stop", RIM, PLATE[1], "ui")] \
        if RIM else [("knob body on brass", BODY, PLATE[0], "ui"), ("knob body on brass, dark stop", BODY, PLATE[1], "ui")]
    return rim + [
        ("label on brass", LABEL, pl, "text"), ("dim text on brass", DIM, pl, "text"),
        ("engraved header on brass", ENGRAVE, pl, "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("room name on plate", PLAQUE_INK, PLAQUE[1], "text"),
        ("room time on plate", DIM, PLAQUE[1], "text"),
        ("chosen room name", "#1c160b" if THEME != "paper" else "#ffffff", PLAQUE_ON[1], "text"),
        ("segment, chosen", ON_INK, ACC, "text"),
        ("segment, other", LABEL, mix(SEG_GROUND, SEG_MIX[0], SEG_MIX[1]), "text"),
        ("lamp key word", "#e2d6bd", "#2a241b", "text"), ("load button word", "#efe3c8", "#3a3226", "text"),
        ("knob arc on brass", ACC, pl, "ui"), ("knob scale on brass", SCALE, pl, "ui"),
        ("pointer on knob body", "#f3e6c8", BODY, "ui"), ("knob body on brass", BODY, pl, "decor"),
        ("printed rule", RULE, pl, "decor"), ("drop outline", RULE, pl, "ui"),
        ("glass axis text", AXIS, GLASS, "text"), ("glass title", "#e4d8c0", GLASS, "text"),
        ("glass subtitle", "#cbb994", GLASS, "text"), ("chip label", CHIP_DIM, CHIP, "text"),
        ("chip value", CHIP_INK, CHIP, "text"), ("lows trace", GOLD_D, GLASS, "ui"),
        ("highs trace", BLUE_D, GLASS, "ui"), ("original outline", GHOST, GLASS, "ui"),
        ("gate line", mix(GLASS, "#e9d9b4", 0.85), GLASS, "ui"), ("glass on bezel", GLASS, pl, "decor"),
    ]


TEXT = dict(
    hoy_es="Genérica: la respuesta al impulso como una masa gris, la lista de salas como una columna de texto y "
           "una fila de perillas pequeñas (Ø ~28) en cuatro tarjetas iguales. No se ve qué hace cada control a la "
           "cola: el pre-retardo, el ataque, la caída, la puerta y la amortiguación son números sueltos.",
    piel_es="Se conserva: placa de latón cepillado, la respuesta tras un cristal oscuro en oro con los agudos en "
            "azul pizarra, perillas blandas, teclas con lámpara, tornillos y filetes grabados; acento oro.",
    A_es="La respuesta es el editor: el pre-retardo, el ataque, la caída, la puerta y la longitud son tiradores "
         "sobre la curva, cada uno con su ficha (60 ms, 120 ms, 70 %, −60 dB, 100 %); la original queda como "
         "contorno. El tono de la cola se ve de verdad: los graves en oro y los agudos en azul, que se apagan antes "
         "(amortiguación 45 %, cortes a 120 Hz y 9 kHz). Ninguna palabra, cifra ni unidad baja de 11 px (los nombres "
         "de sección, 11.5), medidas con las fuentes reales; «estirado 110 %» sale del título porque ya lo dice "
         "Estirar. El ataque, la caída, la puerta y la longitud son solo "
         "tiradores (sin perilla aparte); Invertir es una tecla en la fila del título del cristal. Abajo, en latón, "
         "una sola fila tranquila: las salas como placas grabadas con su tiempo (Salas / Auditorios / Placas y "
         "muelles, la elegida en oro, y «Cargar archivo…»), y luego Tiempo (Estirar grande, Pre-retardo), Tono "
         "(Corte grave, Corte agudo, Amortiguación) y Espacio y salida (Anchura, Mezcla grande, Nivel): todas a la "
         "misma altura, las pequeñas de 44 px y las dos protagonistas de 80 px. Para que crezcan sin apretarse, la "
         "ventana pasa de 1000 × 640 a 1100 × 640 (la cabecera y el pie reales, recompuestos al ancho sin escalar "
         "nada). Arriba a la derecha, un recuadro de tono: los cortes al empezar y, un segundo después, los agudos "
         "apagados por la amortiguación. En Night el latón pasa a bronce ahumado y el cristal se ilumina en oro.",
    B_es="Una cascada (frecuencia × nivel × tiempo) de la cola como protagonista, al estilo Pro-R: se ve cómo los "
         "agudos caen antes y dónde cortan los filtros. Arriba un carrusel de salas «‹ Concert hall · 2.2 s ›»; "
         "Estirar y Mezcla grandes a la derecha; el resto en dos filas de perillas con la etiqueta al lado.",
    why_es="A pone cada control de tiempo sobre lo que cambia y muestra las salas como lo que son, una elección "
           "a la vista; B es más espectacular pero esconde las salas tras un carrusel y la cascada se lee peor de "
           "un vistazo.",
    fault_en="generic: a grey IR, a text list of rooms, a row of small knobs in four identical cards; the time "
             "controls are loose numbers",
    A_en="«Hall plaque»: the response is an envelope editor whose handles are pre-delay, attack, decay, gate and "
         "length; the tail's lows (gold) and highs (blue, dying sooner) drawn apart; rooms as engraved brass name "
         "plates by group; attack, decay, gate and length only as handles; below, one row of knobs (Stretch and Mix "
         "heroes at 80 px, the rest 44 px); a Tone inset with the cuts and damping; Night in smoked bronze; the "
         "window grows to 1100 × 640 (the real header and footer recomposed to the width, nothing scaled); no word, "
         "number or unit under 11 px (section names 11.5), measured with the real fonts",
    B_en="«Waterfall»: a Pro-R-like frequency × level × time waterfall of the shaped tail, a room carousel, Stretch "
         "and Mix stacked at the right, the rest as label-beside-knob rows",
    why_en="every time control sits on what it changes and the rooms stay in sight; B is showier but hides the "
           "rooms and reads slower",
)

# The owner approved A (20/12) and asked for 10/10. Each pass judged at 100 % and 200 % in the
# three themes beside Pro-R, Soundtoys, FL and the approved Tonsor/Tremor/Vibrans boards; lenses
# C composition, P personality, K controls, D display, L legibility and space (1–5); score = sum ÷ 2.5.
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["first board: envelope editor with handles, rooms as name plates, Stretch and Mix heroes"],
         still=["the blue highs hide the gold edge at the start", "the Attack chip crowds the title row",
                "room tabs cramped («Plates & springs» touches its edges)", "Night only a step from Slate",
                "the low and high cuts are drawn nowhere"]),
    dict(n=2, lenses=(4, 5, 4, 4, 5), score=8.8,
         changed=["both edges drawn over both bodies: gold and blue readable everywhere",
                  "0 dB lowered 6 px: the Attack chip clears the title row",
                  "room tabs sized to their words", "Night: smoked bronze plate, brighter gold engraving, the glass's "
                  "backlight bleeding round its edge, the lit room plate glowing"],
         still=["the cuts are still not drawn", "the glass's top right is empty",
                "the Reverse key says Off without saying what it reverses"]),
    dict(n=3, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["a Tone inset in the empty top right: the cuts at 120 Hz and 9.0 kHz (gold, at the start) and "
                  "one second later the highs pulled down by damping (blue, dashed)",
                  "Night's glow made visible (a soft halo plus the line)"],
         still=["the Reverse key still reads as a bare Off", "the Time grid's knobs sit at the 38-px minimum"]),
    dict(n=4, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["the Reverse key carries a swell glyph (a reversed envelope) beside its lamp"],
         still=["the lower half holds four different structures (plates, a hero and grid, a 2×2, a hero over "
                "one knob): ordered, but not as calm as Tremor's one row",
                "the Time grid's six knobs are at the 38-px minimum; only a wider window (1100 px) would let them "
                "grow to 44 px without crowding",
                "the Tone inset (226 × 96) is readable but secondary; a larger one would cover the tail"]),
    dict(n=5, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["window 1000 × 640 → 1100 × 640; the shell rebuilt to the width from the real 200 % header and "
                  "footer (title, preset and buttons slices moved, the empty columns stretched; no glyph scaled)",
                  "attack, decay, gate and length are handles only (no duplicate knobs); pre-delay and length "
                  "now round handles like the rest",
                  "the lower half is one calm row: rooms (compact plates, a «Load file…» key) then Time "
                  "(Stretch hero 80 px, Pre-delay), Tone (Low cut, High cut, Damping), Space and output (Width, "
                  "Mix hero 80 px, Level): one label line, one centre line, one value line; small knobs 44 px",
                  "Reverse moved into the glass's title row as a key with its swell glyph",
                  "Tone inset 256 × 112, clear of the length line"],
         still=["L stays 4: the handle chips' captions (9.5 px capitals) and the Tone inset's axis are at the small "
                "end at 100 %; larger chips would cover the tail they label (a trade-off, not a known fix)",
                "the drag-and-drop target for a WAV is now the whole glass, shown only while dragging (not drawn "
                "here)", "the room list shows five plates per group; a sixth scrolls",
                "1100 px is 100 px wider than today's window: the code change has to widen Aula's default size"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word, number and unit ≥ 11 px, section names 11.5 px, all measured with the real fonts "
                  "(was 9.5–10.5): the handle chips (captions 11, values 12, plates sized to their text), the "
                  "response's dB and time axes, the Tone inset's title, legend and axis, the glass legend, the "
                  "room tabs and decay times, the units in the wells, the key words",
                  "the engraved headers' rules start where the measured word ends (they were estimated)",
                  "«stretched 110 %» dropped from the glass's title (the Stretch knob says it); the Reverse key "
                  "moved left beside the shorter title"],
         still=["nothing I know how to change; the drop target (the whole glass, shown only while dragging) and "
                "Aula's default size growing to 1100 px are code-side notes, not faults of the board"]),
    # Pass 7: measured with measure2 (covered data, visible knob size, density) after the review
    # found two other boards' 10s overstated. It found row 6's K overstated here too.
    dict(n=7, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["covered data: none before and after (the handle chips sit beside the tail, the Tone inset "
                  "and legend on empty glass); the response's curves and the inset's curves now wrapped as data",
                  "knobs: on Slate and Night the rubber body stood only 1.19–1.39:1 (Slate) and 1.01–1.16:1 "
                  "(Night) off the brass, so the knob the eye saw was its dark track; a satin rim (r − 0.7, "
                  "1.4 px; Slate #9a8a6c 3.2–3.7:1, Night #857455 3.6–3.8:1, in pairs() as ui) makes every "
                  "knob's visible diameter its body: 44 px, heroes 80 px (Paper's body was already 9.3:1)",
                  "density: the densest 200 × 200 is the room list (14 items against a median cell of 5): a "
                  "chooser of five named rooms with their times, earned, kept"],
         still=["the Tone inset is a second, small plot (256 × 112) in the response's corner; a Tone view of "
                "its own (a toggle on the glass) would read better, at the cost of not seeing both at once",
                "code-side: the drop target and the 1100-px default size"]),
]

SPANISH = [  # (string, size, face, tracking, slot px) — the A board's words in Spanish, pass 6 (all ≥ 11 px)
    ("Estirar", 12, "IBMPlexSans-SemiBold.ttf", 0.04, 100), ("Mezcla", 12, "IBMPlexSans-SemiBold.ttf", 0.04, 100),
    ("Pre-retardo", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84), ("Corte grave", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84),
    ("Corte agudo", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84), ("Amortiguación", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84),
    ("Anchura", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84), ("Nivel", 11, "IBMPlexSans-SemiBold.ttf", 0.04, 84),
    ("TIEMPO", 11.5, "IBMPlexSans-SemiBold.ttf", 0.16, 140), ("TONO", 11.5, "IBMPlexSans-SemiBold.ttf", 0.16, 210), ("ESPACIO Y SALIDA", 11.5, "IBMPlexSans-SemiBold.ttf", 0.16, 210),
    ("SALA", 11.5, "IBMPlexSans-SemiBold.ttf", 0.16, 140), ("Cargar archivo…", 11, "IBMPlexSans-SemiBold.ttf", 0, 90),
    ("Salas", 11, "IBMPlexSans-Regular.ttf", 0, 62), ("Auditorios", 11, "IBMPlexSans-SemiBold.ttf", 0, 62), ("Placas y muelles", 11, "IBMPlexSans-Regular.ttf", 0, 112),
    ("Sala de conciertos", 11, "IBMPlexSans-SemiBold.ttf", 0, 190), ("Cámara de piedra", 11, "IBMPlexSans-Regular.ttf", 0, 190),
    ("Invertir", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 58),
    ("SALA DE CONCIERTOS", 11.5, "IBMPlexSans-SemiBold.ttf", 0.12, 150), ("· estéreo real · 2.86 s", 11, "IBMPlexSans-Regular.ttf", 0, 130),
    ("PRE-RETARDO", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 120), ("ATAQUE", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 120), ("CAÍDA", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 120),
    ("PUERTA", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 120), ("LONGITUD", 11, "IBMPlexSans-SemiBold.ttf", 0.06, 120),
    ("Original", 11, "IBMPlexSans-Regular.ttf", 0, 50), ("Graves", 11, "IBMPlexSans-Regular.ttf", 0, 50), ("Agudos", 11, "IBMPlexSans-Regular.ttf", 0, 50),
    ("TONO", 11.5, "IBMPlexSans-SemiBold.ttf", 0.1, 60), ("inicio", 11, "IBMPlexSans-Regular.ttf", 0, 50), ("a 1 s", 11, "IBMPlexSans-Regular.ttf", 0, 50),
    ("No", 11, "IBMPlexSans-SemiBold.ttf", 0, 40),
]


def spanish_fit():
    from PIL import ImageFont
    from common2 import FONT
    bad = []
    for st, size, face, tr, slot in SPANISH:
        w = ImageFont.truetype(str(FONT / face), round(size * 4)).getlength(st) / 4 + tr * size * len(st)
        if w > slot:
            bad.append((st, round(w, 1), slot))
    return bad


def main():
    for th in ("slate", "paper", "night"):
        tag = "A" if th == "slate" else f"A-{th}"
        save(option_a(th), UNIT, tag)
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, None, DIRS, [
        ("slate", (14, 46, 545, 390), "Slate: tiradores y fichas sobre la respuesta"),
        ("slate", (300, 398, 1086, 608), "Slate: una fila: Tiempo, Tono, Espacio y salida"),
        ("paper", (14, 398, 528, 608), "Paper: salas en placas, Tiempo"),
        ("night", (590, 46, 1086, 390), "Night: recuadro de tono, puerta, longitud"),
    ], note="A en 1100 × 640 (hoy 1000 × 640): cabecera y pie reales recompuestos al ancho sin escalar; B en 1000 × 640.")
    print("spanish that does not fit:", spanish_fit() or "none")


if __name__ == "__main__":
    main()
