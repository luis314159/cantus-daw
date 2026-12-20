"""Fluctus (volume shaper) — round 51 face mock-ups. Its skin kept: carbon weave
(Material::Carbon), a glass display, value rings (KnobShape::Arc), pills, a badge; accent
pink.

A «Editor con audio» (approved 19/12, polished): the curve stays the picture, over the sound
    it shapes (before in grey, after in pink), on a beat grid. Polished: a real shape library
    at its side (Factory | Mine, groups, tiles that are small displays of their own, «Save
    shape»), and the chosen point's settings in a strip above the glass, so nothing covers
    the curve; the tempo readout moved into Cycle.
B «Un botón»: one big Depth, the shapes as large buttons (first pass only).

Three looks: Slate, Paper (a light weave, dark ink; the editor and the tiles stay dark
displays in every theme) and Night.
"""
import math
import random

from common import OUT, WORK, frame, today, sheet, detail, details_sheet, grid_sheet, polish_rows
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, knob_ring)

UNIT = "fluctus"
THEME = "slate"
# The editor and the shape tiles are displays: dark, with their own inks, in every theme.
GL_T, GL_B = "#1f171b", "#140f12"
GRID, GRID_HI = "#33262d", "#4a3640"
ACC_D = "#ff8cc6"
CYAN = "#7fd8ff"
G_DIM = "#b9a7b0"
G_LABEL = "#e8dbe2"
G_INK = "#f6eef2"
THEMES = {
    "slate": dict(DECK="#191417", CARD="#2b2328", EDGE="#080607", ACC="#ff8cc6", ACC_T="#ff9fd0",
                  INK="#f6eef2", LABEL="#e2d4db", DIM="#b19fa8", WEAVE=("#251d21", "#211a1e"),
                  WELL="#0d0a0c", WELL_EDGE="#000000", TRACK="#4a3a43", BODY="#2e252a",
                  BTN=("#352b31", "#241d21"), BTN_INK="#e2d4db", ON_INK="#1a1016", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.3), SHADE=0.35, DASH="#8d7a84", RING="#ff8cc6"),
    "paper": dict(DECK="#dcd6d9", CARD="#efeaec", EDGE="#a99da3", ACC="#c0307a", ACC_T="#a8226a",
                  INK="#1e1519", LABEL="#3a2d33", DIM="#62535a", WEAVE=("#cfc7cb", "#d4cdd0"),
                  WELL="#fcf9fa", WELL_EDGE="#94868d", TRACK="#d3c5cc", BODY="#2e252a",
                  BTN=("#faf7f8", "#e2dade"), BTN_INK="#3a2d33", ON_INK="#ffffff", SEP="#3a2d33",
                  SEG_MIX=("#000000", 0.06), SHADE=0.12, DASH="#7d6d75", RING="#c0307a"),
    "night": dict(DECK="#0f0c0e", CARD="#1d181b", EDGE="#000000", ACC="#ff8cc6", ACC_T="#ff9fd0",
                  INK="#f1e9ed", LABEL="#dacbd2", DIM="#aa98a1", WEAVE=("#181316", "#151114"),
                  WELL="#080607", WELL_EDGE="#000000", TRACK="#41333b", BODY="#271f24",
                  BTN=("#2a2227", "#1b1619"), BTN_INK="#dacbd2", ON_INK="#1a1016", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.35), SHADE=0.5, DASH="#7f6d77", RING="#ff8cc6"),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def weave(s):
    i = s.uid("wv")
    a, b = WEAVE
    s.defs.append(
        f'<pattern id="{i}" width="12" height="12" patternUnits="userSpaceOnUse">'
        f'<rect width="12" height="12" fill="{DECK}"/>'
        f'<rect x="0" y="0" width="6" height="2.6" rx="1.2" fill="{a}"/>'
        f'<rect x="6" y="6" width="6" height="2.6" rx="1.2" fill="{a}"/>'
        f'<rect x="0" y="6" width="2.6" height="6" rx="1.2" fill="{b}"/>'
        f'<rect x="6" y="0" width="2.6" height="6" rx="1.2" fill="{b}"/></pattern>')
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
        env = 0.78 + 0.06 * math.sin(2 * math.pi * 3 * t) + 0.05 * math.sin(2 * math.pi * 37 * t) \
            + rnd.uniform(-0.04, 0.04)
        env = max(0.05, min(1.0, env))
        up_b.append((x, ymid - amp * env))
        dn_b.append((x, ymid + amp * env))
        up_a.append((x, ymid - amp * env * g))
        dn_a.append((x, ymid + amp * env * g))
    s.poly(up_a + dn_a[::-1], fill=ACC_D, op=0.16, closed=True)
    s.poly(up_b, stroke="#a8979f", sw=1, op=0.45)
    s.poly(dn_b, stroke="#a8979f", sw=1, op=0.45)


def shape_g(kind, t):
    """The library's shapes, as gain over one cycle (0..1)."""
    if kind == "pump":
        ph = t
        return 0.08 if ph < 0.04 else min(1, 0.08 + 0.92 * (1 - (1 - (ph - 0.04) / 0.38) ** 2.6)) if ph < 0.42 else 1
    if kind == "pump_soft":
        return 0.35 + 0.65 * (1 - math.exp(-t * 4.5))
    if kind == "gate8":
        return 1.0 if (t * 4) % 1 < 0.55 else 0.06
    if kind == "trance":
        pat = (1, 1, 0, 1, 0, 1, 1, 0)
        return 1.0 if pat[int(t * 8) % 8] and (t * 8) % 1 < 0.7 else 0.06
    if kind == "swell":
        return 0.06 + 0.94 * t ** 1.8
    if kind == "fade":
        return 1.0 - 0.94 * t ** 0.7
    if kind == "stutter":
        return 1 - ((t * 8) % 1) * 0.9
    return 0.53 + 0.42 * math.sin(2 * math.pi * 2 * t)


def tile(s, x, y, w, h, kind, name, on):
    """A shape tile — a small display of its own (a kit `Display::Glass` cell): a faint beat
    grid, the area under the curve in a pink gradient, the curve, the name on a dark band;
    the chosen one ringed in the accent with a soft glow."""
    if on:
        s.rect(x - 3, y - 3, w + 6, h + 6, 7, fill=RING, op=0.18)
    s.rect(x, y, w, h, 5, fill=s.lin([(0, "#241a1f"), (1, "#120d10")]), stroke=RING if on else "#000",
           sw=1.4 if on else 0.8)
    gx0, gx1, gy0, gy1 = x + 6, x + w - 6, y + 7, y + h - 19
    for k in (1, 2, 3):
        s.line(gx0 + (gx1 - gx0) * k / 4, gy0, gx0 + (gx1 - gx0) * k / 4, gy1, "#3a2b33", 0.8)
    s.line(gx0, gy1, gx1, gy1, "#4a3640", 0.8)
    n = 60
    pts = [(gx0 + (gx1 - gx0) * i / n, gy1 - (gy1 - gy0) * shape_g(kind, i / n)) for i in range(n + 1)]
    gid = s.lin([(0, ACC_D, 0.55 if on else 0.32), (1, ACC_D, 0.0)])
    s.poly(pts + [(gx1, gy1), (gx0, gy1)], fill=gid, closed=True)
    s.poly(pts, stroke=ACC_D if on else "#e9b6cf", sw=1.7 if on else 1.3)
    s.rect(x + 1, y + h - 17, w - 2, 16, 4, fill="#0c080a", op=0.85)
    s.text(x + 7, y + h - 5, name, 10, G_INK if on else G_LABEL, SANS, 600 if on else 500)


def icon_btn(s, bx, by, ic, on):
    s.rect(bx, by, 26, 22, 3, fill=ACC if on else s.lin([(0, BTN[0]), (1, BTN[1])]),
           stroke=WELL_EDGE if not on else None, sw=0.8)
    ink = ON_INK if on else BTN_INK
    cy = by - 26
    if ic == "curve":
        s.path(f"M{bx + 5},{cy + 43} Q{bx + 7},{cy + 30} {bx + 21},{cy + 30}", stroke=ink, sw=1.5)
    elif ic == "s":
        s.path(f"M{bx + 5},{cy + 43} C{bx + 15},{cy + 43} {bx + 11},{cy + 30} {bx + 21},{cy + 30}", stroke=ink, sw=1.5)
    elif ic == "hold":
        s.poly([(bx + 5, cy + 43), (bx + 13, cy + 43), (bx + 13, cy + 30), (bx + 21, cy + 30)], stroke=ink, sw=1.5)
    elif ic == "stairs":
        s.poly([(bx + 5, cy + 43), (bx + 9, cy + 43), (bx + 9, cy + 39), (bx + 13, cy + 39), (bx + 13, cy + 35),
                (bx + 17, cy + 35), (bx + 17, cy + 31), (bx + 21, cy + 31)], stroke=ink, sw=1.4)
    elif ic == "pulse":
        s.poly([(bx + 5, cy + 43), (bx + 8, cy + 43), (bx + 8, cy + 30), (bx + 12, cy + 30), (bx + 12, cy + 43),
                (bx + 16, cy + 43), (bx + 16, cy + 30), (bx + 21, cy + 30)], stroke=ink, sw=1.4)
    else:
        s.path(f"M{bx + 5},{cy + 37} Q{bx + 9},{cy + 28} {bx + 13},{cy + 37} T{bx + 21},{cy + 37}", stroke=ink, sw=1.5)


def shape_thumb_first(s, x, y, w, h, kind, on):
    """The first pass's plain thumbnail (kept for B)."""
    s.rect(x, y, w, h, 5, fill="#140f12" if on else s.lin([(0, "#352b31"), (1, "#241d21")]),
           stroke=ACC if on else "#000", sw=1.3 if on else 0.8)
    kmap = {"gate": "gate8", "ramp": "fade"}
    pts = [(x + 6 + i / 40 * (w - 12), y + h - 8 - (h - 16) * shape_g(kmap.get(kind, kind), i / 40) * 0.9)
           for i in range(41)]
    s.poly(pts, stroke=ACC_D if on else "#e2d4db", sw=1.5)


def rcell(s, cx, top, label, value, unit, r, v, default=0.0, hero=False):
    s.text(cx, top + 10, label, 11 if hero else 10.5, LABEL, SANS, 600, "middle", track=0.12, upper=True)
    cy = top + 26 + r
    knob_ring(s, cx, cy, r, v, ACC, track=TRACK, body=BODY, default=default, sw=4.4 if hero else 3.2)
    ww, wh = (86, 24) if hero else (62, 19)
    wy = cy + r + 10
    well(s, cx - ww / 2, wy, ww, wh, 4, ground=WELL, edge=WELL_EDGE)
    fs = 16 if hero else 11.5
    s.text(cx + 3, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "end")
    if unit:
        s.text(cx + 6, wy + wh / 2 + fs * 0.36, unit, fs * 0.72, DIM, SANS, 500)


# ------------------------------------------------------------------ A
LIBRARY = (("Pump", (("pump", "Pump 1/4", True), ("pump_soft", "Pump soft", False))),
           ("Gate", (("gate8", "Gate 1/8", False), ("trance", "Trance", False))),
           ("Motion", (("swell", "Swell", False), ("fade", "Fade out", False),
                       ("stutter", "Stutter", False), ("wave", "Wave", False))))


def library(s, x, y, w, h):
    """The shape library rail: Factory | Mine, groups of tiles, «Save shape» at the foot;
    the rail scrolls (its thumb at the right edge)."""
    segmented(s, x, y, w, 24, ["Factory", "Mine"], 0, ACC, ground=CARD, ink=LABEL, size=10.5, on_ink=ON_INK,
              sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    tw, th, gap = (w - 14) / 2, 50, 8
    yy = y + 44
    for group, shapes in LIBRARY:
        s.text(x, yy, group.upper(), 9.5, DIM, SANS, 600, track=0.12)
        yy += 6
        for i, (kd, name, on) in enumerate(shapes):
            tx = x + (i % 2) * (tw + gap)
            ty = yy + (i // 2) * (th + gap)
            tile(s, tx, ty, tw, th, kd, name, on)
        yy += ((len(shapes) + 1) // 2) * (th + gap) + 12
    # the foot: save the curve you drew as a shape of your own
    fy = y + h - 30
    s.rect(x, fy, w - 8, 28, 5, fill="none", stroke=DASH, sw=1.1, extra=' stroke-dasharray="4 3"')
    s.text(x + 12, fy + 18.5, "+", 14, ACC_T, SANS, 600)
    s.text(x + 26, fy + 18, "Save shape", 10.5, LABEL, SANS, 600)
    # scroll thumb: there are more shapes below
    s.rect(x + w - 3, y + 34, 3, h - 72, 1.5, fill=DASH, op=0.25)
    s.rect(x + w - 3, y + 34, 3, (h - 72) * 0.62, 1.5, fill=DASH, op=0.8)


def point_strip(s, x, y, w):
    """The chosen point's settings, in a strip above the glass (no pop-up over the curve)."""
    s.rect(x, y, w, 30, 5, fill=mix(CARD, "#000000", 0.18 if THEME != "paper" else 0.04), stroke=WELL_EDGE, sw=0.8)
    s.text(x + 10, y + 19.5, "POINT", 9.5, DIM, SANS, 600, track=0.1)
    s.circle(x + 58, y + 15, 8, fill="#ffffff", stroke=ACC, sw=2)
    s.text(x + 58, y + 19, "3", 10, "#1a1016", SANS, 700, "middle")
    s.text(x + 76, y + 19.5, "LEVEL", 9.5, DIM, SANS, 600, track=0.1)
    well(s, x + 114, y + 5, 58, 20, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 166, y + 19.5, "100 %", 11, INK, MONO, 500, "end")
    s.text(x + 186, y + 19.5, "AT", 9.5, DIM, SANS, 600, track=0.1)
    well(s, x + 206, y + 5, 52, 20, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 252, y + 19.5, "3/32", 11, INK, MONO, 500, "end")
    s.text(x + 274, y + 19.5, "SEGMENT", 9.5, DIM, SANS, 600, track=0.1)
    for j, ic in enumerate(("curve", "s", "hold", "stairs", "pulse", "wave")):
        icon_btn(s, x + 340 + j * 30, y + 4, ic, j == 0)
    s.text(x + 532, y + 19.5, "TENSION", 9.5, DIM, SANS, 600, track=0.1)
    well(s, x + 590, y + 5, 58, 20, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 642, y + 19.5, "−0.60", 11, INK, MONO, 500, "end")
    # the legend at the strip's right end
    s.line(x + w - 112, y + 15, x + w - 98, y + 15, "#a8979f" if THEME != "paper" else "#6f6268", 1.4)
    s.text(x + w - 94, y + 19.5, "Before", 10.5, LABEL, SANS, 500)
    s.rect(x + w - 52, y + 10, 12, 10, 1, fill=ACC, op=0.45)
    s.text(x + w - 36, y + 19.5, "After", 10.5, LABEL, SANS, 500)


def option_a(theme="slate"):
    """A «Editor con audio», polished."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    s.rect(0, 38, 1000, 578, fill=weave(s))
    card(s, 14, 46, 972, 390, None, ground=CARD, edge=EDGE, shade=SHADE)
    library(s, 24, 56, 170, 370)
    ex, ey, ew, eh = 206, 92, 770, 334
    point_strip(s, ex, 56, ew)
    glass(s, ex, ey, ew, eh)
    px0, px1, ytop, ybot = ex + 40, ex + ew - 12, ey + 34, ey + eh - 30
    for k in range(17):
        xx = px0 + (px1 - px0) * k / 16
        major = k % 8 == 0
        s.line(xx, ytop - 8, xx, ybot, GRID_HI if major else GRID, 1.2 if major else 0.8)
        if k % 4 == 0:
            s.text(xx, ybot + 16, ["0", "1/8", "1/4", "3/8", "1/2"][k // 4], 10, G_DIM, MONO, 500, "middle")
    for g, lab in ((1.0, "100 %"), (0.5, "50 %"), (0.0, "0 %")):
        yy = ybot - (ybot - ytop) * g
        s.line(px0, yy, px1, yy, GRID, 1)
        s.text(px0 - 6, yy + 3.5, lab, 9.5, G_DIM, MONO, 400, "end")
    pts = curve_pts(px0, px1, ytop, ybot)
    audio(s, px0, px1, (ytop + ybot) / 2, (ybot - ytop) * 0.36, pts)
    s.poly([(x, y) for x, y, _ in pts], stroke=ACC_D, sw=2.4)
    keys = [0, 8, 84, 200, 208, 284, 400]
    for i, k in enumerate(keys):
        x, y, _ = pts[k]
        sel = i == 2
        if sel:
            s.circle(x, y, 12, fill=ACC_D, op=0.22)
        s.circle(x, y, 7 if sel else 4.5, fill="#ffffff" if sel else ACC_D, stroke=ACC_D if sel else "#1a1216",
                 sw=2 if sel else 1.2)
    x, y, _ = pts[84]
    s.text(x, y + 22, "3", 10, G_INK, SANS, 700, "middle")
    x, y, _ = pts[40]
    s.circle(x, y, 3.5, fill="none", stroke=ACC_D, sw=1.4)
    xp = px0 + (px1 - px0) * 0.63
    s.line(xp, ytop - 8, xp, ybot, CYAN, 1.2)
    s.circle(xp, pts[int(400 * 0.63)][1], 4.5, fill=CYAN)
    s.text(ex + 12, ey + 18, "LEVEL OVER TWO CYCLES", 10, G_DIM, SANS, 600, track=0.12)
    # controls
    y0, h = 444, 164
    card(s, 14, y0, 330, h, "Amount", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    rcell(s, 104, y0 + 30, "Depth", "90", "%", 34, 0.9, hero=True)
    rcell(s, 252, y0 + 38, "Smooth", "2.0", "ms", 24, 0.12)
    card(s, 352, y0, 440, h, "Cycle", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    s.text(368, y0 + 56, "LENGTH", 10.5, LABEL, SANS, 600, track=0.12)
    segmented(s, 368, y0 + 66, 280, 30, ["1/16", "1/8", "1/4", "1/2", "1 bar"], 2, ACC, ground=CARD, ink=LABEL,
              size=11, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    s.text(368, y0 + 128, "AT 120 BPM", 10, DIM, SANS, 600, track=0.1)
    well(s, 448, y0 + 114, 74, 20, 4, ground=WELL, edge=WELL_EDGE)
    s.text(500, y0 + 128.5, "500", 11.5, INK, MONO, 500, "end")
    s.text(503, y0 + 128.5, "ms", 9.5, DIM, SANS, 500)
    rcell(s, 724, y0 + 38, "Offset", "0", "%", 24, 0.0)
    card(s, 800, y0, 186, h, "Output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    rcell(s, 893, y0 + 38, "Output", "+1.0", "dB", 24, 0.55, default=0.5)
    return s


def pairs():
    """Contrast pairs of the current theme: (what, ink, ground, kind)."""
    return [
        ("label on plate", LABEL, CARD, "text"), ("dim text on plate", DIM, CARD, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("strip label", DIM, mix(CARD, "#000000", 0.18 if THEME != "paper" else 0.04), "text"),
        ("segment, chosen", ON_INK, ACC, "text"), ("segment, other", LABEL, mix(CARD, SEG_MIX[0], SEG_MIX[1]), "text"),
        ("save shape (+)", ACC_T, CARD, "text"), ("tile name", G_LABEL, "#0c080a", "text"),
        ("editor axis", G_DIM, GL_B, "text"), ("curve on glass", ACC_D, GL_B, "ui"),
        ("chosen tile ring", RING, CARD, "ui"), ("tile on plate", "#120d10", CARD, "decor"),
        ("tile curve", "#e9b6cf", "#1a1317", "ui"), ("ring arc on plate", ACC, CARD, "ui"),
        ("ring dot on the knob", "#ffffff", BODY, "ui"), ("ring arc against its track", ACC, TRACK, "ui"),
        ("icon, off", BTN_INK, BTN[1], "ui"), ("icon, lit", ON_INK, ACC, "ui"),
        ("dashed «Save shape» edge", DASH, CARD, "ui"), ("playhead", CYAN, GL_B, "ui"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=weave(s))
    card(s, 14, 46, 316, 562, None, ground=CARD, edge=EDGE)
    s.text(172, 84, "DEPTH", 14, LABEL, SANS, 600, "middle", track=0.2)
    knob_ring(s, 172, 210, 92, 0.9, ACC, track=TRACK, body=BODY, sw=8)
    well(s, 112, 318, 120, 38, 5, ground=WELL, edge=WELL_EDGE)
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
        shape_thumb_first(s, x, y, 146, 70, kd, i == 0)
        s.text(x + 4, y + 88, lab, 11, INK if i == 0 else LABEL, SANS, 500)
    return s


def main():
    """The polish pass: A in three themes, the rows sheet, 200 % details."""
    got = {}
    for th in ("slate", "paper", "night"):
        tag = "" if th == "slate" else f"-{th}"
        got[th] = option_a(th).save(WORK / f"{UNIT}-A{tag}.svg", png_out=OUT / f"{UNIT}-A{tag}.png")
    use("slate")
    grid_sheet("Fluctus (volumen) — A «Editor con audio»: aprobada y pulida, en tres temas (100 %)",
               polish_rows(UNIT, got), OUT / f"{UNIT}-pulido.jpg",
               note="Pulido: biblioteca de formas (Fábrica | Mías, grupos, fichas que son pantallas, «Save shape»); "
                    "el punto elegido se edita en una franja sobre el cristal, nada tapa la curva; el tempo pasa a Cycle.")
    items = [("Slate al 200 %: la biblioteca", detail(got["slate"], (14, 46, 214, 436), 2, WORK / f"{UNIT}-pd-slate.png")),
             ("Paper al 200 %: la franja del punto", detail(got["paper"], (200, 50, 700, 250), 2,
                                                             WORK / f"{UNIT}-pd-paper.png")),
             ("Night al 200 %", detail(got["night"], (14, 46, 214, 436), 2, WORK / f"{UNIT}-pd-night.png"))]
    details_sheet("Fluctus A pulida — detalles al 200 % (render vectorial a 2×)", items, OUT / f"{UNIT}-pulido-200.jpg")


if __name__ == "__main__":
    main()
