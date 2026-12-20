"""Tonsor (clipper) — round 51 face mock-ups. Its skin kept: carbon weave (Material::Carbon),
a scope (Display::Scope), dark skirts under silver caps (KnobShape::Cap), bat toggles,
screen-printed legend boxes (Plate::Legend); accent orange.

A «Navaja» (approved 19/12, polished): the wave itself is the picture — what came in (a faint
    grey body), what goes out (orange), the tops the blade took (red) under a ceiling you
    drag; the curve in its own box beside the scope, the numbers under it; meters.
B «Curva y medidor»: today's two displays kept and made to speak (first pass only).

Three looks: Slate (the default), Paper (a light composite weave, printed legends in dark
ink; the scope and the meters stay dark, as displays do in every theme) and Night.
"""
import math
import random

from common import OUT, WORK, frame, today, sheet, detail, details_sheet, grid_sheet, polish_rows
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, knob_cap, screw)

UNIT = "tonsor"
THEME = "slate"
# What every theme shares: the displays (scope, curve box, meters) stay dark.
SCOPE = "#0d0b0a"
GRAT = "#33261b"
GRAT_HI = "#4a3725"
AXIS = "#a58d78"
IN_FILL = "#a2928a"
CEIL = "#ffd29c"
ACC_D = "#ff9a3d"
RED = "#ff5a48"
METER_BG = "#070605"
METER_OFF = "#1f1a17"
METER_IN = "#cfa27a"
THEMES = {
    "slate": dict(DECK="#141211", CARD="#262120", EDGE="#070606", ACC="#ff9a3d", ACC_T="#ff9a3d",
                  RED_T="#ff7a6b", INK="#f1ebe6", LABEL="#ddd2ca", DIM="#ab9e95", LEGEND="#cdbba8",
                  WELL="#0a0908", WELL_EDGE="#000000", SKIRT="#1d1a19", SCALE="#b8aa9e",
                  CARBON=("#151312", "#1e1b1a", 0.035), ON_INK="#14161a", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.3), SHADE=0.35, LEG_OP=0.55),
    "paper": dict(DECK="#d6d2cd", CARD="#e8e4df", EDGE="#a39b93", ACC="#9a4704", ACC_T="#963f00",
                  RED_T="#b0281c", INK="#1d1815", LABEL="#3a322d", DIM="#4e4640", LEGEND="#5c524b",
                  WELL="#f8f5f1", WELL_EDGE="#8a8179", SKIRT="#1d1a19", SCALE="#5c524b",
                  CARBON=("#d2cec9", "#c6c1bb", 0.4), ON_INK="#ffffff", SEP="#3a322d",
                  SEG_MIX=("#000000", 0.07), SHADE=0.12, LEG_OP=0.8),
    "night": dict(DECK="#0b0a09", CARD="#1a1716", EDGE="#000000", ACC="#ff9a3d", ACC_T="#ff9a3d",
                  RED_T="#ff7a6b", INK="#ece6e1", LABEL="#d2c7bf", DIM="#a2958c", LEGEND="#b9a896",
                  WELL="#060505", WELL_EDGE="#000000", SKIRT="#1a1716", SCALE="#a89a8f",
                  CARBON=("#0d0c0b", "#141211", 0.03), ON_INK="#14161a", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.35), SHADE=0.5, LEG_OP=0.6),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def carbon(s):
    """The weave (Material::Carbon): two tones on a 45° check, a faint sheen on each thread.
    Paper's is a light composite — the same weave in warm greys."""
    c0, c1, hi = CARBON
    i = s.uid("cb")
    s.defs.append(
        f'<pattern id="{i}" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
        f'<rect width="8" height="8" fill="{c0}"/><rect width="4" height="4" fill="{c1}"/>'
        f'<rect x="4" y="4" width="4" height="4" fill="{c1}"/>'
        f'<rect width="4" height="1" fill="#ffffff" opacity="{hi}"/><rect x="4" y="4" width="4" height="1" '
        f'fill="#ffffff" opacity="{hi}"/></pattern>')
    return f"url(#{i})"


def legend_box(s, x, y, w, h, title):
    """A screen-printed legend box: a thin printed line, its title broken into the top edge."""
    tw = len(title) * 7.4 + 14
    s.path(f"M{x + 10},{y} L{x},{y} L{x},{y + h} L{x + w},{y + h} L{x + w},{y} L{x + 10 + tw},{y}",
           stroke=LEGEND, sw=1, op=LEG_OP)
    s.text(x + 16, y + 4, title, 10.5, LABEL, SANS, 600, track=0.16, upper=True)


def bat(s, cx, cy, pos, labels, n=2):
    """A bat toggle (SwitchShape::Bat): a nut, a tapered lever up or down (or, with three
    positions, left, up and right); the chosen position's word lit."""
    s.circle(cx, cy, 11, fill=s.lin([(0, "#d0d3d6"), (1, "#6c7076")]), stroke=mix(DECK, "#000000", 0.5), sw=0.8)
    s.circle(cx, cy, 7.5, fill=s.lin([(0, "#3a3d41"), (1, "#121416")]))
    if n == 2:
        a = math.radians(-90) if pos == 0 else math.radians(90)
        L = 20
    else:
        a = math.radians(-90 + (pos - 1) * 42)
        L = 22
    tip = pt(cx, cy, L, a)
    w0 = pt(cx, cy, 3, a + math.pi / 2)
    w1 = pt(cx, cy, 3, a - math.pi / 2)
    t0 = (tip[0] + 4.5 * math.cos(a + math.pi / 2), tip[1] + 4.5 * math.sin(a + math.pi / 2))
    t1 = (tip[0] + 4.5 * math.cos(a - math.pi / 2), tip[1] + 4.5 * math.sin(a - math.pi / 2))
    s.poly([w0, t0, t1, w1], fill=s.lin([(0, "#f2f3f4"), (1, "#8b9096")]), closed=True,
           stroke="#3c3f44" if THEME == "paper" else None, sw=0.6)
    s.circle(*tip, 4.5, fill=s.rad([(0, "#ffffff"), (1, "#9aa0a6")], cx=0.35, cy=0.3),
             stroke="#3c3f44" if THEME == "paper" else None, sw=0.6)
    for i, lab in enumerate(labels):
        on = i == pos
        if n == 2:
            s.text(cx, cy - 32 if i == 0 else cy + 42, lab, 10, ACC_T if on else DIM, SANS, 600, "middle",
                   track=0.06, upper=True)
        else:
            aa = math.radians(-90 + (i - 1) * 42)
            tx, ty = pt(cx, cy, 40, aa)
            anchor = "end" if i == 0 else "start" if i == 2 else "middle"
            s.text(tx + (-2 if i == 0 else 2 if i == 2 else 0), ty + (4 if i != 1 else -2), lab, 10,
                   ACC_T if on else DIM, SANS, 600, anchor, track=0.06, upper=True)


def cap(s, cx, cy, r, v, default=0.0):
    knob_cap(s, cx, cy, r, v, ACC, skirt=SKIRT, scale_ink=SCALE, default=default)


def ccell(s, cx, top, label, value, unit, r, v, default=0.0, size=11):
    s.text(cx, top + 10, label, size, LABEL, SANS, 600, "middle", track=0.14, upper=True)
    cy = top + 30 + r
    cap(s, cx, cy, r, v, default)
    wy = cy + r + 16
    ww = 76 if r > 30 else 62
    well(s, cx - ww / 2, wy, ww, 21, 3, ground=WELL, edge=WELL_EDGE)
    s.text(cx + 4, wy + 15, value, 12.5, INK, MONO, 500, "end")
    if unit:
        s.text(cx + 7, wy + 15, unit, 10, DIM, SANS, 500)


def wave(n, seed=3, amp=1.55):
    """A drum-ish signal: three decaying hits over a bass line; peaks pass the ceiling."""
    rnd = random.Random(seed)
    out = []
    for i in range(n):
        t = i / n * 3.0
        ph = t % 1.0
        hit = math.exp(-ph * 4.2) * math.sin(2 * math.pi * 7.5 * ph) * amp
        bass = 0.32 * math.sin(2 * math.pi * 1.5 * t + 0.6)
        out.append(hit + bass + rnd.uniform(-0.015, 0.015))
    return out


def soft(x, ceil=0.94, knee=0.25):
    a = abs(x)
    if a <= ceil - knee:
        y = a
    else:
        y = ceil - knee + knee * math.tanh((a - (ceil - knee)) / knee)
    return math.copysign(min(y, ceil), x)


def meter(s, x, y, w, h, lev, lab, col, scale=True):
    """A segment meter (a display: dark in every theme)."""
    s.rect(x, y, w, h, 2, fill=METER_BG)
    nseg = 30
    for i in range(nseg):
        sy = y + h - (i + 1) * h / nseg + 1
        on = (i + 1) / nseg <= lev
        c = col if i < nseg - 3 else RED
        s.rect(x + 1.5, sy, w - 3, h / nseg - 2, 0.8, fill=c if on else METER_OFF)
    s.text(x + w / 2, y + h + 14, lab, 9.5, LABEL, SANS, 600, "middle", track=0.08)


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    """A «Navaja», polished: the scope gives the wave its whole height (the curve moved to
    its own box beside it, the numbers under the box); the input drawn as a faint grey body
    behind the orange output, so the legend's «In» is something you can see."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    s.rect(0, 38, 1000, 578, fill=carbon(s))
    card(s, 14, 46, 972, 336, None, ground=CARD, edge=EDGE, shade=SHADE)
    sx, sy, sw_, sh = 24, 56, 668, 316
    s.rect(sx, sy, sw_, sh, 4, fill=SCOPE)
    cy = sy + sh / 2 + 6
    A = sh / 2 * 0.56  # px for full scale (0 dBFS)
    for i in range(1, 10):
        s.line(sx + 40 + (sw_ - 40) * i / 10, sy, sx + 40 + (sw_ - 40) * i / 10, sy + sh, GRAT, 1)
    for yv in (1.0, 0.5, 0.25):  # the grid sits on the dB marks, the zero line brighter
        for sign in (1, -1):
            s.line(sx + 40, cy - sign * yv * A, sx + sw_, cy - sign * yv * A, GRAT, 1)
    s.line(sx + 40, cy, sx + sw_, cy, GRAT_HI, 1.2)
    n = 760
    w = wave(n, amp=1.25)
    X = lambda i: sx + 44 + (sw_ - 52) * i / (n - 1)
    ceil = 0.94
    # the input: a faint grey body, from the zero line out to the signal
    body = [(X(0), cy)] + [(X(i), cy - v * A) for i, v in enumerate(w)] + [(X(n - 1), cy)]
    s.poly(body, fill=IN_FILL, op=0.3, closed=True)
    s.poly([(X(i), cy - v * A) for i, v in enumerate(w)], stroke=IN_FILL, sw=1, op=0.75)
    # what the blade took: between the input and the output where they part
    outv = [soft(v) for v in w]
    run = []
    for i in range(n):
        if abs(w[i]) > abs(outv[i]) + 0.004:
            run.append(i)
        elif run:
            top = [(X(j), cy - w[j] * A) for j in run]
            bot = [(X(j), cy - outv[j] * A) for j in run][::-1]
            s.poly(top + bot, fill=RED, op=0.7, closed=True)
            run = []
    s.poly([(X(i), cy - v * A) for i, v in enumerate(outv)], stroke=ACC_D, sw=1.6)
    # the ceiling, a handle you drag
    for sign in (1, -1):
        yy = cy - sign * ceil * A
        s.line(sx + 40, yy, sx + sw_ - 4, yy, CEIL, 1.2, dash="6 4")
    yy = cy - ceil * A
    s.rect(sx + sw_ - 150, yy - 22, 140, 18, 3, fill="#2a1d12")
    s.text(sx + sw_ - 144, yy - 9, "CEILING", 9.5, "#c9b09a", SANS, 600, track=0.08)
    s.text(sx + sw_ - 16, yy - 9, "−0.5 dBTP", 11, "#f6efe9", MONO, 500, "end")
    s.circle(sx + sw_ - 8, yy, 5, fill=CEIL, stroke=SCOPE, sw=1.5)
    for lab, yv in (("0 dB", 1.0), ("−6", 0.5), ("−12", 0.25)):
        s.text(sx + 36, cy - yv * A + 3.5, lab, 9.5, AXIS, MONO, 400, "end")
        s.text(sx + 36, cy + yv * A + 3.5, lab, 9.5, AXIS, MONO, 400, "end")
    # legend: a swatch for each thing drawn, in the scope's top-left corner
    lx, ly = sx + 46, sy + 8
    s.rect(lx, ly, 14, 10, 1, fill=IN_FILL, op=0.6, stroke=IN_FILL, sw=1)
    s.text(lx + 20, ly + 9, "In", 10.5, "#d9cdc4", SANS, 500)
    s.line(lx + 46, ly + 5, lx + 62, ly + 5, ACC_D, 2)
    s.text(lx + 68, ly + 9, "Out", 10.5, "#d9cdc4", SANS, 500)
    s.rect(lx + 102, ly, 14, 10, 1, fill=RED, op=0.75)
    s.text(lx + 122, ly + 9, "Taken off", 10.5, "#d9cdc4", SANS, 500)
    # the curve, in its own box beside the scope (a display too: dark in every theme)
    bx, by, bw = 702, 56, 174
    s.rect(bx, by, bw, bw, 4, fill=SCOPE)
    s.text(bx + 10, by + 18, "CURVE", 9.5, "#c9b09a", SANS, 600, track=0.1)
    s.text(bx + bw - 10, by + 18, "Soft · knee 3 dB", 9.5, "#c9b09a", SANS, 500, "end")
    px, py, pw = bx + 14, by + 28, bw - 28
    for k in range(1, 4):
        s.line(px + pw * k / 4, py, px + pw * k / 4, py + pw - 2, GRAT, 1)
        s.line(px, py + pw * k / 4, px + pw, py + pw * k / 4, GRAT, 1)
    s.line(px, py + pw - 2, px + pw, py - 2, "#6a5241", 1, dash="3 3")
    pts = []
    for k in range(61):
        xin = k / 60 * 1.25
        pts.append((px + pw * k / 60, py + pw - 2 - (pw - 2) * soft(xin) / 1.25))
    s.poly(pts, stroke=ACC_D, sw=1.8)
    s.circle(pts[44][0], pts[44][1], 3.5, fill="#ffffff")
    # the numbers, under the box, on the plate
    stats = (("Cut now", "6.3 dB", True), ("Clipped", "6.1 %", False), ("Overs", "496 /s", False),
             ("Guard", "0.22 dB", False))
    for i, (k, v, hot) in enumerate(stats):
        yy = 254 + i * 30
        s.text(bx + 2, yy, k.upper(), 9.5, DIM, SANS, 600, track=0.08)
        s.text(bx + bw - 2, yy, v, 12, RED_T if hot else INK, MONO, 500, "end")
        if i < 3:
            s.line(bx, yy + 11, bx + bw, yy + 11, LEGEND, 0.8, op=0.3)
    # meters at the right
    mx = 888
    meter(s, mx, 64, 22, 282, 0.86, "IN", METER_IN)
    meter(s, mx + 30, 64, 22, 282, 0.78, "OUT", ACC_D)
    s.rect(mx + 60, 64, 22, 282, 2, fill=METER_BG)
    s.rect(mx + 61.5, 64, 19, 282 * 0.22, 1, fill=RED, op=0.85)
    s.text(mx + 71, 360, "CUT", 9.5, LABEL, SANS, 600, "middle", track=0.08)
    # controls on the carbon
    y0 = 394
    legend_box(s, 24, y0 + 10, 270, 200, "Input")
    ccell(s, 98, y0 + 26, "Drive", "+4.0", "dB", 40, 0.45)
    bat(s, 226, y0 + 108, 1, ["Gain match", "Off"])
    legend_box(s, 306, y0 + 10, 330, 200, "Shape")
    s.text(392, y0 + 36, "CURVE", 11, LABEL, SANS, 600, "middle", track=0.14)
    bat(s, 392, y0 + 108, 1, ["Hard", "Soft", "Analog"], n=3)
    ccell(s, 552, y0 + 20, "Knee", "+3.0", "dB", 26, 0.3)
    s.text(322, y0 + 186, "OVERSAMPLING", 10, LABEL, SANS, 600, track=0.1)
    segmented(s, 420, y0 + 172, 200, 22, ["1×", "2×", "4×", "8×", "16×"], 3, ACC, ground=CARD, ink=LABEL,
              size=10, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    legend_box(s, 648, y0 + 10, 328, 200, "Output")
    ccell(s, 722, y0 + 26, "Ceiling", "−0.5", "dB", 40, 0.95, default=1.0)
    bat(s, 834, y0 + 108, 0, ["True peak", "Sample"])
    ccell(s, 928, y0 + 40, "Output", "+0.0", "dB", 22, 0.5, default=0.5)
    return s


def pairs():
    """The contrast pairs of the current theme: (what, ink, ground, kind) — kind «text» needs
    4.5:1, «ui» (arcs, traces, rims, swatches) 3:1."""
    return [
        ("label on plate", LABEL, CARD, "text"), ("dim text on plate", DIM, CARD, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit bat word", ACC_T, CARD, "text"), ("legend title on weave", LABEL, CARBON[1], "text"),
        ("dim word on weave", DIM, CARBON[1], "text"),
        ("hot stat", RED_T, CARD, "text"), ("segment, chosen", ON_INK, ACC, "text"),
        ("segment, other", LABEL, mix(CARD, SEG_MIX[0], SEG_MIX[1]), "text"),
        ("knob arc on plate", ACC, CARBON[1], "ui"), ("knob scale on weave", SCALE, CARBON[1], "ui"),
        ("dark skirt on weave", SKIRT, CARBON[1], "decor"), ("silver cap on the skirt", "#9aa1aa", SKIRT, "ui"),
        ("pointer on the cap", "#111317", "#f4f5f6", "ui"),
        ("printed legend line", mix(CARBON[1], LEGEND, LEG_OP), CARBON[1], "ui"),
        ("scope axis text", AXIS, SCOPE, "text"), ("scope legend text", "#d9cdc4", SCOPE, "text"),
        ("output trace", ACC_D, SCOPE, "ui"), ("input body edge", mix(SCOPE, IN_FILL, 0.75), SCOPE, "ui"),
        ("ceiling line", CEIL, SCOPE, "ui"), ("taken off", mix(SCOPE, RED, 0.7), SCOPE, "ui"),
        ("scope on plate", SCOPE, CARD, "decor"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=carbon(s))
    # the curve
    card(s, 14, 46, 560, 380, "Input to output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    gx, gy, gw, gh = 58, 78, 500, 312
    s.rect(gx - 34, gy - 4, gw + 42, gh + 34, 3, fill=SCOPE)
    for i in range(0, 7):
        xx = gx + gw * i / 6
        s.line(xx, gy, xx, gy + gh, GRAT_HI if i in (4,) else GRAT, 1)
        s.text(xx, gy + gh + 18, ["−36", "−24", "−12", "−6", "0", "+6", "+12"][i], 9.5, "#a58d78", MONO, 400,
               "middle")
    for j in range(0, 5):
        yy = gy + gh * j / 4
        s.line(gx, yy, gx + gw, yy, GRAT, 1)
    s.text(gx - 6, gy + 10, "0", 9.5, "#a58d78", MONO, 400, "end")
    # where the signal lives: a histogram along the input axis
    for i in range(60):
        xin = i / 59
        hgt = math.exp(-((xin - 0.55) / 0.16) ** 2) * 0.9 + math.exp(-((xin - 0.78) / 0.06) ** 2) * 0.5
        s.rect(gx + gw * xin - 3.5, gy + gh - hgt * 60, 7, hgt * 60, 1, fill="#8a7b70", op=0.35)
    # the clipped side shaded
    kx = gx + gw * (4 / 6) - 18
    s.rect(kx, gy, gx + gw - kx, gh, 0, fill=RED, op=0.08)
    s.text(gx + gw - 8, gy + gh - 70, "CUT HERE", 9.5, RED, SANS, 600, "end", track=0.1)
    pts = []
    for k in range(121):
        xin = k / 120
        lin = gy + gh - gh * xin * 1.4 * 0.71
        cap_y = gy + gh * 0.04
        yv = gy + gh - (gh - gh * 0.04) * soft(xin * 1.5) / 0.94
        pts.append((gx + gw * xin, max(cap_y, yv)))
    s.poly(pts, stroke=ACC, sw=2.2)
    s.line(gx, gy + gh, gx + gw, gy, "#5b4635", 1, dash="3 3")
    s.line(gx, gy + gh * 0.04, gx + gw, gy + gh * 0.04, "#ffd29c", 1.1, dash="6 4")
    s.text(gx + 8, gy + gh * 0.04 + 14, "CEILING −0.5 dBTP", 9.5, "#ffd29c", SANS, 600, track=0.06)
    s.circle(pts[74][0], pts[74][1], 4.5, fill="#ffffff", stroke=ACC, sw=1.5)
    # meters and history
    card(s, 582, 46, 404, 380, "Clip meter", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    meter(s, 600, 82, 24, 230, 0.86, "IN", "#cfa27a")
    meter(s, 632, 82, 24, 230, 0.78, "OUT", ACC)
    s.rect(664, 82, 24, 230, 2, fill="#070605")
    s.rect(665.5, 82, 21, 230 * 0.22, 1, fill=RED, op=0.85)
    s.text(676, 326, "CUT", 9.5, LABEL, SANS, 600, "middle", track=0.08)
    stats = (("Cut now", "6.3 dB"), ("Clipped", "6.1 %"), ("Overs", "496 /s"), ("In", "+5.8 dBTP"),
             ("Out", "−0.6 dBTP"), ("Guard", "0.22 dB"))
    for i, (k, v) in enumerate(stats):
        yy = 96 + i * 22
        s.text(706, yy, k.upper(), 9.5, DIM, SANS, 600, track=0.08)
        s.text(974, yy, v, 11.5, INK, MONO, 500, "end")
    hx, hy, hw, hh = 706, 236, 268, 78
    s.rect(hx, hy, hw, hh, 3, fill=SCOPE)
    rnd = random.Random(5)
    for i in range(54):
        v = (0.85 if i % 6 == 0 else 0.25 if i % 6 == 1 else 0.05) * rnd.uniform(0.6, 1)
        s.rect(hx + 3 + i * 4.9, hy + 3, 3.4, v * (hh - 6), 0.6, fill=RED, op=0.85)
    s.text(hx, hy + hh + 14, "CUT, LAST 5 s", 9.5, DIM, SANS, 600, track=0.08)
    # controls
    y0 = 434
    h = 174
    for (x, w, title) in ((14, 330, "Shape"), (352, 200, "Input"), (560, 236, "Limit"), (804, 182, "Level")):
        card(s, x, y0, w, h, title, ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    s.text(30, y0 + 40, "CURVE", 10, LABEL, SANS, 600, track=0.1)
    segmented(s, 30, y0 + 48, 200, 26, ["Hard", "Soft", "Analog"], 1, ACC, ground=CARD, ink=LABEL)
    ccell(s, 286, y0 + 30, "Knee", "+3.0", "dB", 26, 0.3)
    ccell(s, 420, y0 + 30, "Drive", "+4.0", "dB", 26, 0.45)
    bat(s, 512, y0 + 92, 1, ["Match", "Off"])
    ccell(s, 628, y0 + 30, "Ceiling", "−0.5", "dB", 26, 0.95, default=1.0)
    bat(s, 742, y0 + 92, 0, ["True pk", "Sample"])
    ccell(s, 895, y0 + 30, "Output", "+0.0", "dB", 26, 0.5, default=0.5)
    s.text(30, y0 + 102, "OVERSAMPLING", 10, LABEL, SANS, 600, track=0.1)
    segmented(s, 30, y0 + 112, 200, 24, ["1×", "2×", "4×", "8×", "16×"], 3, ACC, ground=CARD, ink=LABEL, size=10.5)
    return s


def main():
    """The polish pass: A in Slate, Paper and Night, the rows sheet and 200 % details. The
    first pass's B and its sheet stay as they were committed (run main_first to redo them)."""
    got = {}
    for th in ("slate", "paper", "night"):
        tag = "" if th == "slate" else f"-{th}"
        got[th] = option_a(th).save(WORK / f"{UNIT}-A{tag}.svg", png_out=OUT / f"{UNIT}-A{tag}.png")
    use("slate")
    grid_sheet("Tonsor (recortador) — A «Navaja»: aprobada y pulida, en tres temas (100 %)",
               polish_rows(UNIT, got), OUT / f"{UNIT}-pulido.jpg",
               note="Pulido: la curva sale del osciloscopio a su propia caja; la entrada se ve como cuerpo gris "
                    "tenue detrás de la salida; las cifras bajo la caja. Paper: compuesto claro con tinta oscura.")
    items = []
    for th, box in (("slate", (24, 56, 520, 372)), ("slate", (692, 46, 1000, 382)), ("paper", (14, 394, 500, 612)),
                    ("paper", (692, 46, 1000, 382)), ("night", (24, 56, 520, 372))):
        tag = "" if th == "slate" else f"-{th}"
        items.append((f"{th.capitalize()} al 200 %", detail(OUT / f"{UNIT}-A{tag}.png", box, 2,
                                                             WORK / f"{UNIT}-pd-{th}-{box[0]}.png")))
    details_sheet("Tonsor A pulida — detalles al 200 % (render vectorial a 2×)", items[:3], OUT / f"{UNIT}-pulido-200.jpg")


def main_first():
    use("slate")
    pa = option_a().save(WORK / f"{UNIT}-A.svg", png_out=OUT / f"{UNIT}-A.png")
    pb = option_b().save(WORK / f"{UNIT}-B.svg", png_out=OUT / f"{UNIT}-B.png")
    sheet(UNIT, "Tonsor (recortador) — hoy y dos direcciones, 100 %, Slate Lapis",
          [("Hoy", today(UNIT)), ("A «Navaja» ★", pa), ("B «Curva y medidor»", pb)], OUT / f"{UNIT}-sheet.jpg",
          note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")


if __name__ == "__main__":
    main()
