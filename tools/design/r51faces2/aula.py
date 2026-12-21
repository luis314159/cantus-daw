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

from common2 import OUT, WORK, frame, save as _save1, standard_sheets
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
                  SHADE=0.45, SCREW="#9a8c70", GRAIN=0.10),
    "paper": dict(DECK="#cfc4ac", PLATE=("#e2d8c2", "#d6cbb2"), EDGE="#8f826a", ACC="#86600a", ACC_T="#7a5808",
                  BLUE="#2e5c8a", INK="#1f1a12", LABEL="#33291b", DIM="#5a4d38", ENGRAVE="#3d3222",
                  RULE="#6e5f42", WELL="#f8f3e8", WELL_EDGE="#8f826a", BODY="#2b2620", SCALE="#5e5039",
                  PLAQUE=("#efe6d2", "#ddd1b6"), PLAQUE_INK="#2a2216", PLAQUE_ON=("#b88a20", "#8a640a"),
                  ON_INK="#ffffff", SEG_GROUND="#e2d8c2", SEP="#3d3222", SEG_MIX=("#000000", 0.08),
                  SHADE=0.14, SCREW="#8a7d64", GRAIN=0.16),
    "night": dict(DECK="#15120e", PLATE=("#2a241b", "#332b20"), EDGE="#050403", ACC="#ecc751", ACC_T="#ecc751",
                  BLUE="#84adcd", INK="#efe6d4", LABEL="#ddd0b6", DIM="#ad9e7f", ENGRAVE="#d0bf98",
                  RULE="#8c7a56", WELL="#080705", WELL_EDGE="#000000", BODY="#221e19", SCALE="#9d8b6b",
                  PLAQUE=("#3a3226", "#2b251b"), PLAQUE_INK="#e6d9bd", PLAQUE_ON=("#e8c560", "#b8912c"),
                  ON_INK="#1c160b", SEG_GROUND="#211c15", SEP="#ffffff", SEG_MIX=("#000000", 0.4),
                  SHADE=0.55, SCREW="#857860", GRAIN=0.08),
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


def engraved(s, x, y, w, title, size=10.5):
    """An engraved section name with printed rules either side (Plate::Engraved header)."""
    tw = len(title) * size * 0.72 + 8
    cx = x + w / 2
    s.line(x, y - 3.5, cx - tw / 2 - 6, y - 3.5, RULE, 1, op=0.8)
    s.line(cx + tw / 2 + 6, y - 3.5, x + w, y - 3.5, RULE, 1, op=0.8)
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


def lamp_key(s, x, y, w, h, label, on):
    """A lamp key (SwitchShape::Lamp): a dark key with a lamp that lights in the accent."""
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=0.45)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, "#3a3328"), (1, "#1d1913")]), stroke="#000", sw=0.8)
    s.line(x + 4, y + 1, x + w - 4, y + 1, "#ffffff", 0.8, op=0.14)
    led(s, x + 13, y + h / 2, 3.2, on, hue=GOLD_D, off="#4a4234")
    s.text(x + 24 + (w - 24) / 2 - 2, y + h / 2 + 4, label, 10.5, GOLD_D if on else "#e2d6bd", SANS, 600,
           "middle", track=0.06)


def chip(s, x, y, label, value, anchor="start", hot=False):
    """A label plate on the glass: label dim, value bright, on its own plate (ADR 0175 §1.1)."""
    lw = len(label) * 6.1 + 6
    vw = len(value) * 6.9 + 4
    w = lw + vw + 14
    x0 = x if anchor == "start" else x - w if anchor == "end" else x - w / 2
    s.rect(x0, y, w, 18, 3, fill=CHIP, stroke=mix(CHIP, GOLD_D, 0.35) if hot else None, sw=0.8)
    s.text(x0 + 7, y + 12.5, label, 9.5, CHIP_DIM, SANS, 600, track=0.06, upper=True)
    s.text(x0 + w - 7, y + 12.8, value, 11, CHIP_INK, MONO, 500, "end")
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
    Y0, YF = gy + 48, gy + 188          # 0 dB, −72 dB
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
        s.text(X0 - 8, Y(db) + 3.5, "0 dB" if db == 0 else f"−{-db}", 9.5, AXIS, MONO, 400, "end")
    for k in range(0, 7):
        t = k * 0.5
        lab = "0" if k == 0 else f"{t:.1f} s"
        s.text(X(t), gy + gh - 8, lab, 9.5, AXIS, MONO, 400, "start" if k == 0 else "end" if k == 6 else "middle")
    # the original response: a faint outline from 0, as it was loaded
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
    for slope, start, col, fop, sw in ((SLOPE_LO, 0.0, GOLD_D, 0.42, 1.5), (SLOPE_HI, -4.0, BLUE_D, 0.55, 1.3)):
        rr = random.Random(9 if col == GOLD_D else 13)
        top = []
        for i in range(n + 1):
            t = PD + i / n * (gate_t - PD)
            db = env(t, slope, start, rr)
            if db is None:
                continue
            top.append((X(t), Y(db)))
        body = [(X(PD), YF)] + top + [(top[-1][0], YF)]
        s.poly(body, fill=s.lin([(0, col, fop), (1, col, fop * 0.35)]), closed=True)
        s.poly(top, stroke=col, sw=sw)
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
    s.line(X(PD), ry - 3, X(PD), ry + 3, "#e9d9b4", 1.2)
    s.line(X(LEN_END), Y0, X(LEN_END), YF + 9, "#e9d9b4", 1, dash="3 3", op=0.85)
    s.poly([(X(LEN_END) - 5, YF + 11), (X(LEN_END) + 5, YF + 11), (X(LEN_END), YF + 4)], fill="#e9d9b4", closed=True)
    if labels:
        chip(s, X(PD) + 8, ry - 2, "Pre-delay", "60 ms")
        chip(s, X(PD + ATT) + 10, Y0 - 24, "Attack", "120 ms")
        chip(s, X(td) + 12, Y(-SLOPE_LO * (td - PD)) - 34, "Decay", "70 %")
        chip(s, X(LEN_END) - 14, gy_ - 24, "Gate", "−60 dB", anchor="end")
        chip(s, X(LEN_END) - 10, ry - 2, "Length", "100 %", anchor="end")
    return X, Y


def legend(s, x, y):
    """The glass's legend, top right: what each drawn thing is."""
    items = (("Original", "line"), ("Lows", GOLD_D), ("Highs", BLUE_D))
    xx = x
    for lab, col in items:
        if col == "line":
            s.line(xx, y - 4, xx + 16, y - 4, GHOST, 1.4)
        else:
            s.rect(xx, y - 9, 14, 10, 1.5, fill=col, op=0.65, stroke=col, sw=1)
        s.text(xx + 21, y, lab, 10.5, "#e4d8c0", SANS, 500)
        xx += 21 + len(lab) * 6.2 + 18


# ------------------------------------------------------------------ the rooms
GROUPS = {
    "Rooms": [("Studio room", "0.4 s"), ("Small room", "0.2 s"), ("Wood room", "0.6 s"), ("Live room", "0.9 s"),
              ("Ambience", "0.2 s")],
    "Halls": [("Chamber", "1.3 s"), ("Stone chamber", "1.8 s"), ("Concert hall", "2.2 s"), ("Large hall", "3.0 s"),
              ("Cathedral", "6.0 s")],
    "Plates & springs": [("Plate", "1.8 s"), ("Vocal plate", "1.2 s"), ("Dark plate", "2.5 s"), ("Spring", "1.8 s"),
                         ("Long spring", "3.2 s")],
}


def name_plate(s, x, y, w, h, name, rt, on):
    """An engraved brass name plate: bevelled, a lamp at the left, the room's decay time at
    the right; the chosen one polished gold with dark ink."""
    s.rect(x, y + 1.2, w, h, 3, fill="#000", op=0.35 if THEME != "paper" else 0.12)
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
    s.text(x + w - 9, y + h / 2 + 4, rt, 10.5, dim, MONO, 500, "end")


def rooms(s, x, y, w, group="Halls", chosen="Concert hall", rows_h=30, gap=6):
    engraved(s, x, y + 12, w, "Room")
    labels = list(GROUPS)
    segmented(s, x, y + 22, w, 22, ["Rooms", "Halls", "Plates & springs"], labels.index(group), ACC,
              ground=SEG_GROUND, ink=LABEL, size=10, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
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
def option_a(theme="slate"):
    """A «Placa de la sala»: the response is the editor; the rooms are name plates; Stretch and
    Mix lead Time and Output."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    # the bezel round the glass (a brass frame, no screws) and the lower brass plate
    s.rect(14, 48, 972, 254, 6, fill="#000", op=SHADE)
    s.rect(14, 46, 972, 254, 6, fill=brushed(s, PLATE[0], PLATE[1]), stroke=EDGE, sw=1)
    response(s, 24, 54, 952, 238)
    s.text(36, 71, "CONCERT HALL", 10.5, "#e4d8c0", SANS, 600, track=0.12)
    s.text(130, 71, "· true stereo · 2.86 s · stretched 110 %", 10.5, "#cbb994", SANS, 500)
    legend(s, 742, 71)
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
    lamp_key(s, 542, top2 + 32, 68, 26, "Off", False)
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
    return [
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
         "(amortiguación 45 %, cortes a 120 Hz y 9 kHz). Abajo, en latón: las salas como placas grabadas con su "
         "tiempo (Salas / Auditorios / Placas y muelles, la elegida en oro) y la zona para soltar un WAV; Tiempo "
         "con Estirar grande (y su RT60), Tono y anchura, y Salida con Mezcla grande.",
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
         "plates by group; Stretch and Mix the heroes",
    B_en="«Waterfall»: a Pro-R-like frequency × level × time waterfall of the shaped tail, a room carousel, Stretch "
         "and Mix stacked at the right, the rest as label-beside-knob rows",
    why_en="every time control sits on what it changes and the rooms stay in sight; B is showier but hides the "
           "rooms and reads slower",
)

SPANISH = [  # (string, size, face, tracking, slot px) — the A board's labels in Spanish
    ("Estirar", 12, "IBMPlexSans-SemiBold.ttf", 0.04, 100), ("Pre-retardo", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76),
    ("Ataque", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76), ("Caída", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76),
    ("Longitud", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76), ("Puerta", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76),
    ("Invertir", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 76),
    ("Corte grave", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 80), ("Corte agudo", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 80),
    ("Amortiguación", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 80), ("Anchura", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 80),
    ("Mezcla", 12, "IBMPlexSans-SemiBold.ttf", 0.04, 140), ("Nivel", 10.5, "IBMPlexSans-SemiBold.ttf", 0.04, 140),
    ("SALA", 10.5, "IBMPlexSans-SemiBold.ttf", 0.16, 150), ("TIEMPO", 10.5, "IBMPlexSans-SemiBold.ttf", 0.16, 260),
    ("TONO Y ANCHURA", 10.5, "IBMPlexSans-SemiBold.ttf", 0.16, 150), ("SALIDA", 10.5, "IBMPlexSans-SemiBold.ttf", 0.16, 120),
    ("Salas", 10, "IBMPlexSans-Regular.ttf", 0, 74), ("Auditorios", 10, "IBMPlexSans-Regular.ttf", 0, 74),
    ("Placas y muelles", 10, "IBMPlexSans-Regular.ttf", 0, 76),
    ("Sala de conciertos", 11, "IBMPlexSans-SemiBold.ttf", 0, 160), ("Cámara de piedra", 11, "IBMPlexSans-Regular.ttf", 0, 160),
    ("Suelta aquí un WAV, o", 10.5, "IBMPlexSans-Regular.ttf", 0, 124), ("Cargar archivo", 10.5, "IBMPlexSans-SemiBold.ttf", 0, 84),
    ("PRE-RETARDO", 9.5, "IBMPlexSans-SemiBold.ttf", 0.06, 90), ("Graves", 10.5, "IBMPlexSans-Regular.ttf", 0, 40),
    ("Agudos", 10.5, "IBMPlexSans-Regular.ttf", 0, 40), ("No", 10.5, "IBMPlexSans-SemiBold.ttf", 0, 40),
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
        ("slate", (14, 46, 520, 300), "Slate: tiradores y fichas sobre la respuesta"),
        ("slate", (14, 308, 500, 608), "Slate: salas en placas, Tiempo"),
        ("paper", (500, 308, 986, 608), "Paper: Tono y anchura, Salida"),
        ("night", (480, 46, 986, 300), "Night: la puerta, la longitud, la leyenda"),
    ], note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")
    print("spanish that does not fit:", spanish_fit() or "none")


if __name__ == "__main__":
    main()
