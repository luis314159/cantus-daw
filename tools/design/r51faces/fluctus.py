"""Fluctus (volume shaper) — round 51 face mock-ups. Its skin kept: carbon weave
(Material::Carbon), a glass display, value rings (KnobShape::Arc), pills, a badge; accent
pink.

A «Editor con audio»: the curve stays the picture, now over the sound it shapes (before in
    grey, after in pink), on a beat grid, a shape library at its side and the chosen
    point's own chip; the controls in one calm row.
B «Un botón»: for the quick job — one big Depth, the shapes as large buttons, the curve
    smaller; the full editor one click away.
"""
import math
import random

from common import OUT, WORK, frame, today, sheet, detail, details_sheet
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, knob_ring)

UNIT = "fluctus"
DECK = "#191417"
CARD = "#2b2328"
EDGE = "#080607"
ACC = "#ff8cc6"
CYAN = "#7fd8ff"
INK = "#f6eef2"
LABEL = "#e2d4db"
DIM = "#b19fa8"
GL_T, GL_B = "#1f171b", "#140f12"
GRID, GRID_HI = "#33262d", "#4a3640"


def weave(s):
    i = s.uid("wv")
    s.defs.append(
        f'<pattern id="{i}" width="12" height="12" patternUnits="userSpaceOnUse">'
        f'<rect width="12" height="12" fill="{DECK}"/>'
        f'<rect x="0" y="0" width="6" height="2.6" rx="1.2" fill="#251d21"/>'
        f'<rect x="6" y="6" width="6" height="2.6" rx="1.2" fill="#251d21"/>'
        f'<rect x="0" y="6" width="2.6" height="6" rx="1.2" fill="#211a1e"/>'
        f'<rect x="6" y="0" width="2.6" height="6" rx="1.2" fill="#211a1e"/></pattern>')
    return f"url(#{i})"


def glass(s, x, y, w, h):
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill="#050404")
    s.rect(x, y, w, h, 4, fill=s.lin([(0, GL_T), (1, GL_B)]))


def curve_pts(x0, x1, ytop, ybot, n=400):
    """The demo shape: a sidechain pump — down at the beat, a quick rise, a long hold."""
    pts = []
    for i in range(n + 1):
        t = i / n
        ph = (t * 2) % 1.0
        if ph < 0.04:
            g = 0.08
        elif ph < 0.42:
            u = (ph - 0.04) / 0.38
            g = 0.08 + 0.92 * (1 - (1 - u) ** 2.6)
        else:
            g = 1.0
        pts.append((x0 + (x1 - x0) * t, ybot - (ybot - ytop) * g, g))
    return pts


def audio(s, x0, x1, ymid, amp, pts, seed=2):
    """The sound the curve shapes: a held chord — before as a thin
    grey outline, after as a soft pink fill (the analyser's two voices, canvas::Ink::voice)."""
    rnd = random.Random(seed)
    n = len(pts)
    up_b, dn_b, up_a, dn_a = [], [], [], []
    for i, (x, _, g) in enumerate(pts):
        t = i / (n - 1)
        ph = (t * 2) % 1.0
        env = 0.78 + 0.06 * math.sin(2 * math.pi * 3 * t) + 0.05 * math.sin(2 * math.pi * 37 * t) \
            + rnd.uniform(-0.04, 0.04)
        env = max(0.05, min(1.0, env))
        up_b.append((x, ymid - amp * env))
        dn_b.append((x, ymid + amp * env))
        up_a.append((x, ymid - amp * env * g))
        dn_a.append((x, ymid + amp * env * g))
    s.poly(up_a + dn_a[::-1], fill=ACC, op=0.16, closed=True)
    s.poly(up_b, stroke="#a8979f", sw=1, op=0.45)
    s.poly(dn_b, stroke="#a8979f", sw=1, op=0.45)


def shape_thumb(s, x, y, w, h, kind, on):
    s.rect(x, y, w, h, 5, fill="#140f12" if on else s.lin([(0, "#352b31"), (1, "#241d21")]),
           stroke=ACC if on else "#000", sw=1.3 if on else 0.8)
    pts = []
    for i in range(41):
        t = i / 40
        if kind == "pump":
            ph = (t * 2) % 1
            g = 0.1 if ph < 0.05 else min(1, 0.1 + 0.9 * (1 - (1 - (ph - 0.05) / 0.4) ** 2.5)) if ph < 0.45 else 1
        elif kind == "swell":
            g = t ** 1.8
        elif kind == "gate":
            g = 1 if (t * 4) % 1 < 0.5 else 0.1
        elif kind == "stutter":
            g = 1 - ((t * 8) % 1) * 0.9
        elif kind == "ramp":
            g = 1 - t * 0.9
        else:
            g = 0.5 + 0.4 * math.sin(2 * math.pi * 2 * t)
        pts.append((x + 6 + t * (w - 12), y + h - 6 - (h - 12) * g * 0.8 - 2))
    s.poly(pts, stroke=ACC if on else LABEL, sw=1.5)


def rcell(s, cx, top, label, value, unit, r, v, default=0.0, hero=False):
    s.text(cx, top + 10, label, 11 if hero else 10.5, LABEL, SANS, 600, "middle", track=0.12, upper=True)
    cy = top + 26 + r
    knob_ring(s, cx, cy, r, v, ACC, track="#4a3a43", body="#2e252a", default=default, sw=4.4 if hero else 3.2)
    ww, wh = (86, 24) if hero else (62, 19)
    wy = cy + r + 10
    well(s, cx - ww / 2, wy, ww, wh, 4, ground="#0d0a0c")
    fs = 16 if hero else 11.5
    s.text(cx + 3, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "end")
    if unit:
        s.text(cx + 6, wy + wh / 2 + fs * 0.36, unit, fs * 0.72, DIM, SANS, 500)


# ------------------------------------------------------------------ A
def option_a():
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=weave(s))
    card(s, 14, 46, 972, 390, None, ground=CARD, edge=EDGE)
    # the shape library
    s.text(26, 70, "SHAPES", 10.5, LABEL, SANS, 600, track=0.14)
    for i, (kd, lab) in enumerate((("pump", "Pump"), ("swell", "Swell"), ("gate", "Gate"), ("stutter", "Stutter"),
                                   ("ramp", "Fade"), ("wave", "Wave"))):
        y = 80 + i * 56
        shape_thumb(s, 24, y, 92, 36, kd, i == 0)
        s.text(26, y + 49, lab, 10, INK if i == 0 else DIM, SANS, 500)
    # the editor
    ex, ey, ew, eh = 128, 56, 848, 370
    glass(s, ex, ey, ew, eh)
    px0, px1, ytop, ybot = ex + 40, ex + ew - 12, ey + 40, ey + eh - 30
    # beat grid: two beats of 1/4, sixteenths
    for k in range(17):
        xx = px0 + (px1 - px0) * k / 16
        major = k % 8 == 0
        s.line(xx, ytop - 8, xx, ybot, GRID_HI if major else GRID, 1.2 if major else 0.8)
        if k % 4 == 0:
            s.text(xx, ybot + 16, ["0", "1/8", "1/4", "3/8", "1/2"][k // 4], 10, DIM, MONO, 500, "middle")
    for g, lab in ((1.0, "100 %"), (0.5, "50 %"), (0.0, "0 %")):
        yy = ybot - (ybot - ytop) * g
        s.line(px0, yy, px1, yy, GRID, 1)
        s.text(px0 - 6, yy + 3.5, lab, 9.5, DIM, MONO, 400, "end")
    pts = curve_pts(px0, px1, ytop, ybot)
    audio(s, px0, px1, (ytop + ybot) / 2, (ybot - ytop) * 0.36, pts)
    s.poly([(x, y) for x, y, _ in pts], stroke=ACC, sw=2.4)
    # points
    keys = [0, 8, 84, 200, 208, 284, 400]
    for i, k in enumerate(keys):
        x, y, _ = pts[k]
        sel = i == 2
        s.circle(x, y, 7 if sel else 4.5, fill="#ffffff" if sel else ACC, stroke=ACC if sel else "#1a1216",
                 sw=2 if sel else 1.2)
    # tension handle between points
    x, y, _ = pts[40]
    s.circle(x, y, 3.5, fill="none", stroke=ACC, sw=1.4)
    # the chosen point's chip
    x, y, _ = pts[84]
    cx, cy = x + 16, y + 18
    s.rect(cx, cy, 236, 58, 6, fill="#100b0e", stroke=ACC, sw=1)
    s.text(cx + 10, cy + 17, "POINT 3", 9.5, DIM, SANS, 600, track=0.1)
    s.text(cx + 226, cy + 17, "100 %  ·  3/32", 11, INK, MONO, 500, "end")
    icons = ("curve", "s", "hold", "stairs", "pulse", "wave")
    for j, ic in enumerate(icons):
        bx = cx + 10 + j * 30
        on = j == 0
        s.rect(bx, cy + 26, 26, 22, 3, fill=ACC if on else "#2a2126")
        ink = "#1a1016" if on else LABEL
        if ic == "curve":
            s.path(f"M{bx + 5},{cy + 43} Q{bx + 7},{cy + 30} {bx + 21},{cy + 30}", stroke=ink, sw=1.5)
        elif ic == "s":
            s.path(f"M{bx + 5},{cy + 43} C{bx + 15},{cy + 43} {bx + 11},{cy + 30} {bx + 21},{cy + 30}", stroke=ink,
                   sw=1.5)
        elif ic == "hold":
            s.poly([(bx + 5, cy + 43), (bx + 13, cy + 43), (bx + 13, cy + 30), (bx + 21, cy + 30)], stroke=ink,
                   sw=1.5)
        elif ic == "stairs":
            s.poly([(bx + 5, cy + 43), (bx + 9, cy + 43), (bx + 9, cy + 39), (bx + 13, cy + 39), (bx + 13, cy + 35),
                    (bx + 17, cy + 35), (bx + 17, cy + 31), (bx + 21, cy + 31)], stroke=ink, sw=1.4)
        elif ic == "pulse":
            s.poly([(bx + 5, cy + 43), (bx + 8, cy + 43), (bx + 8, cy + 30), (bx + 12, cy + 30), (bx + 12, cy + 43),
                    (bx + 16, cy + 43), (bx + 16, cy + 30), (bx + 21, cy + 30)], stroke=ink, sw=1.4)
        else:
            s.path(f"M{bx + 5},{cy + 37} Q{bx + 9},{cy + 28} {bx + 13},{cy + 37} T{bx + 21},{cy + 37}", stroke=ink,
                   sw=1.5)
    s.text(cx + 196, cy + 42, "−0.60", 11, INK, MONO, 500, "start")
    s.text(cx + 196, cy + 52, "tension", 8.5, DIM, SANS, 500)
    # playhead
    xp = px0 + (px1 - px0) * 0.63
    s.line(xp, ytop - 8, xp, ybot, CYAN, 1.2)
    s.circle(xp, pts[int(400 * 0.63)][1], 4.5, fill=CYAN)
    # legend + tempo
    s.text(ex + 12, ey + 20, "LEVEL OVER TWO CYCLES", 10, DIM, SANS, 600, track=0.12)
    s.line(ex + 210, ey + 16, ex + 224, ey + 16, "#a8979f", 1.2)
    s.text(ex + 230, ey + 20, "Before", 10.5, LABEL, SANS, 500)
    s.rect(ex + 282, ey + 11, 14, 10, 1, fill=ACC, op=0.35)
    s.text(ex + 302, ey + 20, "After", 10.5, LABEL, SANS, 500)
    s.text(ex + ew - 12, ey + 20, "1/4 · 120 BPM", 11, INK, MONO, 500, "end")
    # controls
    y0, h = 444, 164
    card(s, 14, y0, 330, h, "Amount", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    rcell(s, 104, y0 + 30, "Depth", "90", "%", 34, 0.9, hero=True)
    rcell(s, 252, y0 + 38, "Smooth", "2.0", "ms", 24, 0.12)
    card(s, 352, y0, 440, h, "Cycle", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    s.text(368, y0 + 56, "LENGTH", 10.5, LABEL, SANS, 600, track=0.12)
    segmented(s, 368, y0 + 66, 280, 30, ["1/16", "1/8", "1/4", "1/2", "1 bar"], 2, ACC, ground=CARD, ink=LABEL,
              size=11)
    s.text(368, y0 + 122, "on the song's tempo", 10.5, DIM, SANS, 500)
    rcell(s, 724, y0 + 38, "Offset", "0", "%", 24, 0.0)
    card(s, 800, y0, 186, h, "Output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    rcell(s, 893, y0 + 38, "Output", "+1.0", "dB", 24, 0.55, default=0.5)
    return s


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=weave(s))
    card(s, 14, 46, 316, 562, None, ground=CARD, edge=EDGE)
    s.text(172, 84, "DEPTH", 14, LABEL, SANS, 600, "middle", track=0.2)
    knob_ring(s, 172, 210, 92, 0.9, ACC, track="#4a3a43", body="#2e252a", sw=8)
    well(s, 112, 318, 120, 38, 5, ground="#0d0a0c")
    s.text(182, 345, "90", 26, INK, MONO, 500, "end")
    s.text(188, 345, "%", 17, DIM, SANS, 500)
    s.text(172, 392, "LENGTH", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    segmented(s, 42, 402, 260, 30, ["1/16", "1/8", "1/4", "1/2", "1"], 2, ACC, ground=CARD, ink=LABEL)
    rcell(s, 90, 450, "Smooth", "2.0", "ms", 24, 0.12)
    rcell(s, 172, 450, "Offset", "0", "%", 24, 0.0)
    rcell(s, 254, 450, "Output", "+1.0", "dB", 24, 0.55, default=0.5)
    # the curve, smaller
    card(s, 338, 46, 648, 300, None, ground=CARD, edge=EDGE)
    ex, ey, ew, eh = 348, 56, 628, 280
    glass(s, ex, ey, ew, eh)
    px0, px1, ytop, ybot = ex + 14, ex + ew - 14, ey + 36, ey + eh - 16
    for k in range(17):
        xx = px0 + (px1 - px0) * k / 16
        s.line(xx, ytop - 8, xx, ybot, GRID_HI if k % 4 == 0 else GRID, 1)
    pts = curve_pts(px0, px1, ytop, ybot)
    audio(s, px0, px1, (ytop + ybot) / 2, (ybot - ytop) * 0.36, pts)
    s.poly([(x, y) for x, y, _ in pts], stroke=ACC, sw=2.4)
    s.text(ex + 12, ey + 20, "LEVEL OVER TWO CYCLES", 10, DIM, SANS, 600, track=0.12)
    s.rect(ex + ew - 112, ey + 8, 100, 20, 4, fill="#2a2126", stroke="#000", sw=0.8)
    s.text(ex + ew - 62, ey + 22, "Edit points", 10.5, LABEL, SANS, 600, "middle")
    xp = px0 + (px1 - px0) * 0.63
    s.line(xp, ytop - 8, xp, ybot, CYAN, 1.2)
    # the shapes, large
    card(s, 338, 354, 648, 254, "Shapes", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    kinds = (("pump", "Pump"), ("swell", "Swell"), ("gate", "Gate 1/8"), ("stutter", "Stutter"),
             ("ramp", "Fade out"), ("wave", "Wave"), ("pump", "Pump, soft"), ("gate", "Gate 1/16"))
    for i, (kd, lab) in enumerate(kinds):
        x = 354 + (i % 4) * 156
        y = 388 + (i // 4) * 106
        shape_thumb(s, x, y, 146, 70, kd, i == 0)
        s.text(x + 4, y + 88, lab, 11, INK if i == 0 else LABEL, SANS, 500)
    return s


def main():
    pa = option_a().save(WORK / f"{UNIT}-A.svg", png_out=OUT / f"{UNIT}-A.png")
    pb = option_b().save(WORK / f"{UNIT}-B.svg", png_out=OUT / f"{UNIT}-B.png")
    sheet(UNIT, "Fluctus (moldeador de volumen) — hoy y dos direcciones, 100 %, Slate Lapis",
          [("Hoy", today(UNIT)), ("A «Editor con audio» ★", pa), ("B «Un botón»", pb)], OUT / f"{UNIT}-sheet.jpg",
          note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")
    da = detail(pa, (128, 56, 620, 430), 2, WORK / f"{UNIT}-dA.png")
    db = detail(pb, (14, 46, 330, 608), 1, WORK / f"{UNIT}-dB.png")
    details_sheet("Fluctus — detalles",
                  [("A al 200 %: el sonido bajo la curva, la ficha del punto", da), ("B al 100 %: un solo Depth grande", db)],
                  OUT / f"{UNIT}-details.jpg")


if __name__ == "__main__":
    main()
