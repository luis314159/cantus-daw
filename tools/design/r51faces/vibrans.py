"""Vibrans (vibrato) — round 51 face mock-ups. Its skin kept: indigo glass, an LCD, value
rings (KnobShape::Arc), pills, an engraved plate; accent violet, the right channel coral.

A «Cinta de tono»: one picture of a held note — the wobble, its rise and its depth in one
    ribbon (today's two displays become one) — over two hero rings, Depth and Rate.
B «Afinador»: a tuner's needle swinging ±depth round the note, Depth and Rate either side.
"""
import math
import sys

from common import OUT, WORK, frame, today, sheet, detail, details_sheet
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, sector, knob_ring, well, segmented, card, led, A0, A1)

UNIT = "vibrans"
DECK = "#101019"
CARD = "#24243a"
EDGE = "#08080e"
ACC = "#a89bff"
ACC2 = "#ff8d9b"
INK = "#e6e6f5"
LABEL = "#c3c3dc"
DIM = "#9a9ac0"
LCD_TOP, LCD_BOT = "#1d1f44", "#14152f"
GRID = "#2e3166"
GRID_HI = "#454a94"


def lcd(s, x, y, w, h):
    """The backlit LCD (Display::Lcd, negative): a lit indigo ground, a cover's edge."""
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill="#05050a")
    s.rect(x, y, w, h, 4, fill=s.lin([(0, LCD_TOP), (1, LCD_BOT)]))
    # the glass's sheen along the top: one soft band (canvas::edge_b's cover)
    s.rect(x, y, w, h * 0.42, 4, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0.0)]))


def shape_btn(s, x, y, w, h, kind, on):
    g = "#2b2b44"
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(g, "#ffffff", 0.08)), (1, mix(g, "#000000", 0.2))]) if not on
           else s.lin([(0, mix(ACC, "#ffffff", 0.1)), (1, mix(ACC, "#000000", 0.15))]), stroke="#000", sw=0.8)
    ink = "#15152a" if on else LABEL
    pts = []
    for i in range(41):
        t = i / 40
        v = math.sin(2 * math.pi * t) if kind == "sine" else (1 - 4 * abs(((t + 0.25) % 1) - 0.5))
        pts.append((x + 8 + t * (w - 16), y + h / 2 - v * (h / 2 - 6)))
    s.poly(pts, stroke=ink, sw=1.6)


def ring(s, cx, cy, r, v, default=0.0, sw=3.4):
    knob_ring(s, cx, cy, r, v, ACC, track="#3a3a5c", body="#262640", default=default, sw=sw)


def cell(s, cx, top, label, value, unit, r, v, default=0.0, hero=False):
    s.text(cx, top + 10, label, 11 if hero else 10.5, LABEL, SANS, 600, "middle", track=0.12, upper=True)
    cy = top + 24 + r
    ring(s, cx, cy, r, v, default, sw=4.2 if hero else 3.2)
    ww, wh = (92, 26) if hero else (62, 19)
    wy = cy + r + (10 if hero else 8)
    well(s, cx - ww / 2, wy, ww, wh, 4, ground="#0b0b16")
    fs = 17 if hero else 11.5
    if unit:
        s.text(cx + 4, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "end")
        s.text(cx + 7, wy + wh / 2 + fs * 0.36, unit, fs * 0.72, DIM, SANS, 500)
    else:
        s.text(cx, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "middle")


def controls(s, y0):
    """The band of controls both directions share (A's arrangement)."""
    h = 616 - 8 - y0
    card(s, 14, y0, 470, h, "Vibrato", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    cell(s, 104, y0 + 30, "Depth", "35", "ct", 44, 0.35, hero=True)
    cell(s, 258, y0 + 30, "Rate", "5.50", "Hz", 44, 0.55, hero=True)
    cell(s, 404, y0 + 46, "Rise", "400", "ms", 26, 0.4)
    card(s, 492, y0, 286, h, "Motion", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    s.text(508, y0 + 50, "CLOCK", 10.5, LABEL, SANS, 600, track=0.12)
    segmented(s, 508, y0 + 58, 150, 26, ["Free", "Sync"], 0, ACC, ground="#24243a", ink=LABEL)
    s.text(508, y0 + 112, "SHAPE", 10.5, LABEL, SANS, 600, track=0.12)
    shape_btn(s, 508, y0 + 120, 72, 32, "sine", True)
    shape_btn(s, 586, y0 + 120, 72, 32, "tri", False)
    cell(s, 722, y0 + 46, "Stereo", "30", "°", 26, 30 / 180)
    card(s, 786, y0, 200, h, "Output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    cell(s, 838, y0 + 46, "Mix", "100", "%", 26, 1.0)
    cell(s, 934, y0 + 46, "Output", "+0.0", "dB", 26, 0.5, default=0.5)


# ------------------------------------------------------------------ A
def option_a():
    s = frame(UNIT, DECK)
    x0, y0, w, h = 14, 46, 972, 344
    card(s, x0, y0, w, h, "Pitch on a held note", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    # legend and the note, right of the title row
    led(s, 744, y0 + 16, 3.2, True, ACC)
    s.text(752, y0 + 20, "Left", 10.5, LABEL, SANS, 500)
    led(s, 792, y0 + 16, 3.2, True, ACC2)
    s.text(800, y0 + 20, "Right", 10.5, LABEL, SANS, 500)
    well(s, 856, y0 + 6, 120, 20, 4, ground="#0b0b16")
    s.text(866, y0 + 20, "A4", 11.5, INK, MONO, 500)
    s.text(966, y0 + 20, "440.0 Hz", 11, DIM, MONO, 500, "end")
    lx, ly, lw, lh = 24, 78, 952, 302
    lcd(s, lx, ly, lw, lh)
    px0, px1 = 84, 960
    cy = ly + 140
    k = 2.3  # px per cent
    for c in (-50, -25, 25, 50):
        y = cy - c * k
        s.line(px0, y, px1, y, GRID, 1)
        s.text(px0 - 8, y + 3.5, f"{c:+d}", 10, "#9da1dc", MONO, 400, "end")
    s.line(px0, cy, px1, cy, GRID_HI, 1.2)
    s.rect(px0 - 50, cy - 9, 34, 18, 3, fill="#2b2f6a")
    s.text(px0 - 33, cy + 4, "A4", 10.5, INK, MONO, 500, "middle")
    s.text(px0 - 8, ly + 16, "cents", 9.5, "#9da1dc", SANS, 500, "end")
    # time
    T = 1.4
    def X(t):
        return px0 + (px1 - px0) * t / T
    for t in (0.0, 0.25, 0.5, 0.75, 1.0, 1.25):
        s.line(X(t), ly + 8, X(t), ly + lh - 24, GRID, 1, op=0.7)
        s.text(X(t), ly + lh - 9, f"{t:.2f} s" if t else "0", 10, "#9da1dc", MONO, 400, "middle")
    on, rise, depth, rate = 0.12, 0.40, 35.0, 5.5
    def env(t):
        return 0.0 if t < on else min(1.0, (t - on) / rise)
    # the envelope band (where the pitch may go)
    top, bot = [], []
    n = 700
    for i in range(n + 1):
        t = T * i / n
        e = env(t) * depth
        top.append((X(t), cy - e * k))
        bot.append((X(t), cy + e * k))
    s.poly(top + bot[::-1], fill=ACC, op=0.10, closed=True)
    s.poly(top, stroke=ACC, sw=1, op=0.55)
    s.poly(bot, stroke=ACC, sw=1, op=0.55)
    for ph, col, sw, op in ((math.radians(30), ACC2, 1.4, 0.9), (0.0, ACC, 2.2, 1.0)):
        pts = []
        for i in range(n + 1):
            t = T * i / n
            v = env(t) * depth * math.sin(2 * math.pi * rate * (t - on) + ph) if t >= on else 0.0
            pts.append((X(t), cy - v * k))
        s.poly(pts, stroke=col, sw=sw, op=op)
    # note on
    s.line(X(on), ly + 26, X(on), ly + lh - 24, "#c9cbf5", 1, dash="3 3", op=0.7)
    s.text(X(on) + 5, ly + 22, "NOTE ON", 9.5, "#c9cbf5", SANS, 600, track=0.08)
    # rise bracket
    by = cy + depth * k + 26
    s.line(X(on), by, X(on + rise), by, ACC, 1.4)
    s.line(X(on), by - 4, X(on), by + 4, ACC, 1.4)
    s.line(X(on + rise), by - 4, X(on + rise), by + 4, ACC, 1.4)
    s.rect(X(on) + 18, by - 22, 98, 17, 3, fill="#101230", op=0.9)
    s.text(X(on) + 24, by - 9, "RISE", 9.5, DIM, SANS, 600, track=0.08)
    s.text(X(on) + 110, by - 9, "400 ms", 10.5, INK, MONO, 500, "end")
    # the rise/depth handle
    hx, hy = X(on + rise), cy - depth * k
    s.circle(hx, hy, 7, fill=ACC, op=0.25)
    s.circle(hx, hy, 4.5, fill="#ffffff", stroke=ACC, sw=2)
    # depth arrow at the right
    dx = X(1.30)
    s.line(dx, cy - depth * k, dx, cy + depth * k, INK, 1.2, op=0.9)
    s.poly([(dx - 4, cy - depth * k + 6), (dx, cy - depth * k), (dx + 4, cy - depth * k + 6)], stroke=INK, sw=1.2)
    s.poly([(dx - 4, cy + depth * k - 6), (dx, cy + depth * k), (dx + 4, cy + depth * k - 6)], stroke=INK, sw=1.2)
    s.rect(dx - 108, cy - 9, 98, 18, 3, fill="#101230", op=0.92)
    s.text(dx - 102, cy + 4, "DEPTH", 9.5, DIM, SANS, 600, track=0.08)
    s.text(dx - 15, cy + 4, "±35 ct", 10.5, INK, MONO, 500, "end")
    # one cycle bracket
    t1 = on + (0.25 + 3) / rate
    t2 = t1 + 1 / rate
    yb = cy - depth * k - 12
    s.line(X(t1), yb, X(t2), yb, INK, 1.1, op=0.85)
    s.line(X(t1), yb - 4, X(t1), yb + 4, INK, 1.1, op=0.85)
    s.line(X(t2), yb - 4, X(t2), yb + 4, INK, 1.1, op=0.85)
    s.text((X(t1) + X(t2)) / 2, yb - 7, "182 ms · 5.50 Hz", 10, INK, MONO, 500, "middle")
    # playhead
    tp = 0.97
    s.line(X(tp), ly + 8, X(tp), ly + lh - 24, "#ffffff", 1, op=0.55)
    vp = depth * math.sin(2 * math.pi * rate * (tp - on))
    s.circle(X(tp), cy - vp * k, 3.6, fill="#ffffff")
    controls(s, 398)
    return s


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, DECK)
    y0, h = 46, 404
    # the side columns: Depth and Rate as heroes
    for x, lab, val, unit, v in ((14, "Depth", "35", "ct", 0.35), (758, "Rate", "5.50", "Hz", 0.55)):
        card(s, x, y0, 228, h, None, ground=CARD, edge=EDGE)
        cx = x + 114
        s.text(cx, y0 + 40, lab, 13, LABEL, SANS, 600, "middle", track=0.16, upper=True)
        ring(s, cx, y0 + 160, 78, v, sw=6)
        well(s, cx - 64, y0 + 262, 128, 34, 5, ground="#0b0b16")
        s.text(cx + 8, y0 + 286, val, 24, INK, MONO, 500, "end")
        s.text(cx + 12, y0 + 286, unit, 15, DIM, SANS, 500)
        lo, hi = ("0", "100 ct") if lab == "Depth" else ("0.1", "20 Hz")
        s.text(cx - 58, y0 + 252, lo, 10, DIM, MONO, 500, "end")
        s.text(cx + 58, y0 + 252, hi, 10, DIM, MONO, 500)
        if lab == "Rate":
            segmented(s, cx - 70, y0 + 322, 140, 26, ["Free", "Sync"], 0, ACC, ground="#24243a", ink=LABEL)
    # the tuner
    card(s, 250, y0, 500, h, None, ground=CARD, edge=EDGE)
    lx, ly, lw, lh = 260, 56, 480, 384
    lcd(s, lx, ly, lw, lh)
    cx, cy, R = 500, 268, 168
    deg = lambda c: math.radians(-90 + c * 1.2)  # ±50 ct = ±60°
    d = 35
    a0, a1 = deg(-d), deg(d)
    s.path(sector(cx, cy, R - 22, R - 4, a0, a1), fill=ACC, op=0.14)
    s.path(arc(cx, cy, R - 4, a0, a1), stroke=ACC, sw=2.4, op=0.9)
    for c in range(-50, 51, 5):
        a = deg(c)
        big = c % 25 == 0
        x0_, y0_ = pt(cx, cy, R, a)
        x1_, y1_ = pt(cx, cy, R + (14 if big else 7), a)
        s.line(x0_, y0_, x1_, y1_, "#c9cbf5" if big else "#7f84c4", 1.6 if big else 1)
        if big:
            tx, ty = pt(cx, cy, R + 27, a)
            s.text(tx, ty + 4, f"{c:+d}" if c else "0", 11, "#c9cbf5", MONO, 500, "middle")
    for i, c in enumerate((12, 17, 21)):
        a = deg(c)
        x_, y_ = pt(cx, cy, R - 8, a)
        s.line(cx, cy, x_, y_, ACC, 1.2, op=0.10 + i * 0.07)
    a = deg(-8)
    x_, y_ = pt(cx, cy, R - 30, a)
    s.line(cx, cy, x_, y_, ACC2, 1.6, op=0.9)
    a = deg(24)
    x_, y_ = pt(cx, cy, R - 4, a)
    s.line(cx, cy, x_, y_, "#ffffff", 2.4)
    s.circle(cx, cy, 9, fill="#2b2f6a", stroke=ACC, sw=1.5)
    s.text(cx, cy + 44, "A4", 30, INK, SANS, 600, "middle")
    s.text(cx, cy + 64, "440.0 Hz  ·  now +24 ct", 11, DIM, MONO, 500, "middle")
    s.text(lx + 12, ly + 20, "THE NOTE, AS IT SWINGS", 10, DIM, SANS, 600, track=0.12)
    led(s, lx + lw - 92, ly + 16, 3, True, "#ffffff")
    s.text(lx + lw - 84, ly + 20, "Left", 10, LABEL, SANS, 500)
    led(s, lx + lw - 48, ly + 16, 3, True, ACC2)
    s.text(lx + lw - 40, ly + 20, "Right", 10, LABEL, SANS, 500)
    rx0, rx1, ry = lx + 20, lx + lw - 20, 392
    s.line(rx0, ry, rx1, ry, GRID_HI, 1)
    pts = []
    for i in range(401):
        t = i / 400 * 1.2
        e = 0 if t < 0.1 else min(1, (t - 0.1) / 0.4)
        pts.append((rx0 + (rx1 - rx0) * i / 400, ry - 18 * e * math.sin(2 * math.pi * 5.5 * (t - 0.1))))
    s.poly(pts, stroke=ACC, sw=1.6)
    s.text(rx0, ry + 36, "RISE 400 ms", 9.5, DIM, SANS, 600, track=0.08)
    s.text(rx1, ry + 36, "LAST 1.2 s", 9.5, DIM, SANS, 600, "end", track=0.08)
    # the strip below
    yb = 458
    hb = 616 - 8 - yb
    card(s, 14, yb, 972, hb, None, ground=CARD, edge=EDGE)
    xs = [80, 270, 470, 690, 890]
    cell(s, xs[0], yb + 14, "Rise", "400", "ms", 26, 0.4)
    s.text(xs[1], yb + 24, "SHAPE", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    shape_btn(s, xs[1] - 78, yb + 44, 74, 36, "sine", True)
    shape_btn(s, xs[1] + 4, yb + 44, 74, 36, "tri", False)
    cell(s, xs[2], yb + 14, "Stereo", "30", "°", 26, 30 / 180)
    cell(s, xs[3], yb + 14, "Mix", "100", "%", 26, 1.0)
    cell(s, xs[4], yb + 14, "Output", "+0.0", "dB", 26, 0.5, default=0.5)
    for x in (170, 375, 575, 790):
        s.line(x, yb + 16, x, yb + hb - 16, "#ffffff", 1, op=0.07)
    return s


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    pa = option_a().save(WORK / f"{UNIT}-A.svg", png_out=OUT / f"{UNIT}-A.png")
    pb = option_b().save(WORK / f"{UNIT}-B.svg", png_out=OUT / f"{UNIT}-B.png")
    t = today(UNIT)
    sheet(UNIT, "Vibrans (vibrato) — hoy y dos direcciones, 100 %, Slate Lapis",
          [("Hoy", t), ("A «Cinta de tono» ★", pa), ("B «Afinador»", pb)], OUT / f"{UNIT}-sheet.jpg",
          note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")
    da = detail(pa, (14, 372, 494, 612), 2, WORK / f"{UNIT}-dA.png")
    dl = detail(pa, (24, 150, 504, 354), 2, WORK / f"{UNIT}-dA2.png")
    db = detail(pb, (250, 46, 750, 450), 1, WORK / f"{UNIT}-dB.png")
    details_sheet("Vibrans — detalles al 200 % (A) y al 100 % (B)",
                  [("A: los dos anillos principales y sus valores", da), ("A: la subida y la profundidad en la cinta", dl),
                   ("B: el afinador", db)], OUT / f"{UNIT}-details.jpg")


if __name__ == "__main__":
    main()
