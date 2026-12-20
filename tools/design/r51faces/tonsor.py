"""Tonsor (clipper) — round 51 face mock-ups. Its skin kept: carbon weave (Material::Carbon),
a scope (Display::Scope), dark skirts under silver caps (KnobShape::Cap), bat toggles,
screen-printed legend boxes (Plate::Legend); accent orange.

A «Navaja»: the wave itself is the picture — what came in (ghost), what goes out (orange),
    the tops the blade took (red) under a ceiling you drag; the curve a small inset; meters.
B «Curva y medidor»: today's two displays kept and made to speak — where the signal lives
    along the curve, the clipped side shaded, real meters; bigger controls.
"""
import math
import random

from common import OUT, WORK, frame, today, sheet, detail, details_sheet
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, knob_cap, screw)

UNIT = "tonsor"
DECK = "#141211"
CARD = "#262120"
EDGE = "#070606"
ACC = "#ff9a3d"
RED = "#ff5a48"
INK = "#f1ebe6"
LABEL = "#ddd2ca"
DIM = "#ab9e95"
SCOPE = "#0d0b0a"
GRAT = "#33261b"
GRAT_HI = "#4a3725"
LEGEND = "#cdbba8"


def carbon(s):
    i = s.uid("cb")
    s.defs.append(
        f'<pattern id="{i}" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
        f'<rect width="8" height="8" fill="#151312"/><rect width="4" height="4" fill="#1e1b1a"/>'
        f'<rect x="4" y="4" width="4" height="4" fill="#1e1b1a"/>'
        f'<rect width="4" height="1" fill="#ffffff" opacity="0.035"/><rect x="4" y="4" width="4" height="1" '
        f'fill="#ffffff" opacity="0.035"/></pattern>')
    return f"url(#{i})"


def legend_box(s, x, y, w, h, title):
    """A screen-printed legend box: a thin printed line, its title broken into the top edge."""
    tw = len(title) * 7.4 + 14
    s.path(f"M{x + 10},{y} L{x},{y} L{x},{y + h} L{x + w},{y + h} L{x + w},{y} L{x + 10 + tw},{y}",
           stroke=LEGEND, sw=1, op=0.55)
    s.text(x + 16, y + 4, title, 10.5, LABEL, SANS, 600, track=0.16, upper=True)


def bat(s, cx, cy, pos, labels, n=2):
    """A bat toggle (SwitchShape::Bat): a nut, a tapered lever up or down (or, with three
    positions, left, up and right); the chosen position's word lit."""
    s.circle(cx, cy, 11, fill=s.lin([(0, "#d0d3d6"), (1, "#6c7076")]))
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
    s.poly([w0, t0, t1, w1], fill=s.lin([(0, "#f2f3f4"), (1, "#8b9096")]), closed=True)
    s.circle(*tip, 4.5, fill=s.rad([(0, "#ffffff"), (1, "#9aa0a6")], cx=0.35, cy=0.3))
    for i, lab in enumerate(labels):
        on = i == pos
        if n == 2:
            s.text(cx, cy - 32 if i == 0 else cy + 42, lab, 10, ACC if on else DIM, SANS, 600, "middle",
                   track=0.06, upper=True)
        else:
            aa = math.radians(-90 + (i - 1) * 42)
            tx, ty = pt(cx, cy, 40, aa)
            anchor = "end" if i == 0 else "start" if i == 2 else "middle"
            s.text(tx + (-2 if i == 0 else 2 if i == 2 else 0), ty + (4 if i != 1 else -2), lab, 10,
                   ACC if on else DIM, SANS, 600, anchor, track=0.06, upper=True)


def cap(s, cx, cy, r, v, default=0.0):
    knob_cap(s, cx, cy, r, v, ACC, skirt="#1d1a19", scale_ink="#b8aa9e", default=default)


def ccell(s, cx, top, label, value, unit, r, v, default=0.0, size=11):
    s.text(cx, top + 10, label, size, LABEL, SANS, 600, "middle", track=0.14, upper=True)
    cy = top + 30 + r
    cap(s, cx, cy, r, v, default)
    wy = cy + r + 16
    ww = 76 if r > 30 else 62
    well(s, cx - ww / 2, wy, ww, 21, 3, ground="#0a0908")
    s.text(cx + 4, wy + 15, value, 12.5, INK, MONO, 500, "end")
    if unit:
        s.text(cx + 7, wy + 15, unit, 10, DIM, SANS, 500)


def wave(n, seed=3):
    """A drum-ish signal: three decaying hits over a bass line; peaks pass the ceiling."""
    rnd = random.Random(seed)
    out = []
    for i in range(n):
        t = i / n * 3.0
        ph = t % 1.0
        hit = math.exp(-ph * 4.2) * math.sin(2 * math.pi * 7.5 * ph) * 1.55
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
    s.rect(x, y, w, h, 2, fill="#070605")
    nseg = 30
    for i in range(nseg):
        sy = y + h - (i + 1) * h / nseg + 1
        on = (i + 1) / nseg <= lev
        c = col if i < nseg - 3 else RED
        s.rect(x + 1.5, sy, w - 3, h / nseg - 2, 0.8, fill=c if on else "#1f1a17", op=1 if on else 1)
    s.text(x + w / 2, y + h + 14, lab, 9.5, LABEL, SANS, 600, "middle", track=0.08)


# ------------------------------------------------------------------ A
def option_a():
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=carbon(s))
    card(s, 14, 46, 972, 336, None, ground=CARD, edge=EDGE)
    sx, sy, sw_, sh = 24, 56, 852, 316
    s.rect(sx, sy, sw_, sh, 4, fill=SCOPE)
    for i in range(1, 12):
        s.line(sx + sw_ * i / 12, sy, sx + sw_ * i / 12, sy + sh, GRAT, 1)
    for j in range(1, 8):
        s.line(sx, sy + sh * j / 8, sx + sw_, sy + sh * j / 8, GRAT_HI if j == 4 else GRAT, 1)
    cy = sy + sh / 2
    A = sh / 2 * 0.62  # px for full scale (0 dBFS)
    n = 900
    w = wave(n)
    X = lambda i: sx + 44 + (sw_ - 52) * i / (n - 1)
    ceil = 0.94
    # ghost input
    s.poly([(X(i), cy - v * A) for i, v in enumerate(w)], stroke="#8a7b70", sw=1, op=0.55)
    # what the blade took: between the input and the output where they part
    outv = [soft(v) for v in w]
    run = []
    for i in range(n):
        if abs(w[i]) > abs(outv[i]) + 0.004:
            run.append(i)
        elif run:
            top = [(X(j), cy - w[j] * A) for j in run]
            bot = [(X(j), cy - outv[j] * A) for j in run][::-1]
            s.poly(top + bot, fill=RED, op=0.55, closed=True)
            run = []
    s.poly([(X(i), cy - v * A) for i, v in enumerate(outv)], stroke=ACC, sw=1.6)
    # the ceiling, a handle you drag
    for sign in (1, -1):
        yy = cy - sign * ceil * A
        s.line(sx + 4, yy, sx + sw_ - 4, yy, "#ffd29c", 1.2, dash="6 4")
    yy = cy - ceil * A
    s.rect(sx + sw_ - 150, yy - 22, 140, 18, 3, fill="#2a1d12")
    s.text(sx + sw_ - 144, yy - 9, "CEILING", 9.5, DIM, SANS, 600, track=0.08)
    s.text(sx + sw_ - 16, yy - 9, "−0.5 dBTP", 11, INK, MONO, 500, "end")
    s.circle(sx + sw_ - 8, yy, 5, fill="#ffd29c", stroke=SCOPE, sw=1.5)
    for lab, yv in (("0 dB", 1.0), ("−6", 0.5), ("−12", 0.25)):
        s.text(sx + 36, cy - yv * A + 3.5, lab, 9.5, "#a58d78", MONO, 400, "end")
        if yv < 1.0:
            s.text(sx + 36, cy + yv * A + 3.5, lab, 9.5, "#a58d78", MONO, 400, "end")
    # legend
    s.line(sx + 50, sy + 18, sx + 30, sy + 18, "#8a7b70", 1.2)
    s.text(sx + 72, sy + 22, "In", 10.5, LABEL, SANS, 500)
    s.line(sx + 98, sy + 18, sx + 114, sy + 18, ACC, 2)
    s.text(sx + 120, sy + 22, "Out", 10.5, LABEL, SANS, 500)
    s.rect(sx + 152, sy + 13, 14, 10, 1, fill=RED, op=0.6)
    s.text(sx + 172, sy + 22, "Taken off", 10.5, LABEL, SANS, 500)
    # the curve inset
    ix, iy, iw = sx + sw_ - 156, sy + sh - 150, 140
    s.rect(ix, iy, iw, iw, 3, fill="#120f0c", stroke=GRAT_HI, sw=1)
    s.line(ix, iy + iw, ix + iw, iy, "#5b4635", 1, dash="3 3")
    pts = [(ix + iw * k / 60, iy + iw - iw * soft(k / 60 * 1.3, 0.94 / 1.0) / 1.3 * 1.0) for k in range(61)]
    pts = []
    for k in range(61):
        xin = k / 60 * 1.25
        pts.append((ix + iw * k / 60, iy + iw - iw * soft(xin) / 1.25))
    s.poly(pts, stroke=ACC, sw=1.8)
    s.circle(pts[44][0], pts[44][1], 3.5, fill="#ffffff")
    s.text(ix + 6, iy + 14, "CURVE", 9, DIM, SANS, 600, track=0.1)
    s.text(ix + iw - 6, iy + 14, "KNEE 3 dB", 9, DIM, SANS, 600, "end", track=0.06)
    # meters at the right
    mx = 888
    meter(s, mx, 64, 22, 282, 0.86, "IN", "#cfa27a")
    meter(s, mx + 30, 64, 22, 282, 0.78, "OUT", ACC)
    s.rect(mx + 60, 64, 22, 282, 2, fill="#070605")
    s.rect(mx + 61.5, 64, 19, 282 * 0.22, 1, fill=RED, op=0.85)
    s.text(mx + 71, 360, "CUT", 9.5, LABEL, SANS, 600, "middle", track=0.08)
    # the numbers under the meters, as one row in the scope's foot
    stats = (("CUT NOW", "6.3 dB"), ("CLIPPED", "6.1 %"), ("OVERS", "496 /s"), ("GUARD", "0.22 dB"))
    for i, (k, v) in enumerate(stats):
        bx = sx + 50 + i * 150
        s.text(bx, sy + sh - 12, k, 9.5, DIM, SANS, 600, track=0.08)
        s.text(bx + 72, sy + sh - 12, v, 11, INK, MONO, 500)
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
              size=10)
    legend_box(s, 648, y0 + 10, 328, 200, "Output")
    ccell(s, 722, y0 + 26, "Ceiling", "−0.5", "dB", 40, 0.95, default=1.0)
    bat(s, 834, y0 + 108, 0, ["True peak", "Sample"])
    ccell(s, 928, y0 + 40, "Output", "+0.0", "dB", 22, 0.5, default=0.5)
    return s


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
    pa = option_a().save(WORK / f"{UNIT}-A.svg", png_out=OUT / f"{UNIT}-A.png")
    pb = option_b().save(WORK / f"{UNIT}-B.svg", png_out=OUT / f"{UNIT}-B.png")
    sheet(UNIT, "Tonsor (recortador) — hoy y dos direcciones, 100 %, Slate Lapis",
          [("Hoy", today(UNIT)), ("A «Navaja» ★", pa), ("B «Curva y medidor»", pb)], OUT / f"{UNIT}-sheet.jpg",
          note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")
    da = detail(pa, (24, 56, 520, 372), 2, WORK / f"{UNIT}-dA.png")
    db = detail(pa, (14, 394, 500, 612), 2, WORK / f"{UNIT}-dA2.png")
    details_sheet("Tonsor — detalles al 200 %",
                  [("A: lo que quitó la navaja", da), ("A: perillas con tapa, palancas, leyendas impresas", db)],
                  OUT / f"{UNIT}-details.jpg")


if __name__ == "__main__":
    main()
