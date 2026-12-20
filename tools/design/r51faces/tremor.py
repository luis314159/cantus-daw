"""Tremor (tremolo) — round 51 face mock-ups. Its skin kept: green vinyl amp covering
(Material::Tolex), the level on chart paper (Display::Paper), graduated dials
(KnobShape::Dial), rockers, an engraved plate; accent green.

A «Amplificador» (approved 19/12; kept as is in Slate): an amp's faceplate — the chart in a
    chrome window, a black engraved plate with four big dials, a pilot jewel that beats at
    the rate, the mode on a rotary selector.
B «Carta limpia»: today's order kept, done right (first pass only).

Three looks: Slate; Paper — a fawn covering, a champagne brushed plate with engraving in dark
ink, black dials kept, the chrome bezel edged darker so it holds on a light ground, whiter
chart paper; Night — darker covering and plate, the chart paper dimmed a step.
"""
import math

from common import OUT, WORK, frame, today, sheet, detail, details_sheet, grid_sheet, polish_rows
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, screw, A0, A1)

UNIT = "tremor"
THEME = "slate"
TRACE_L, TRACE_R = "#16614f", "#a8701a"
CHART_INK, CHART_DIM = "#1d2a25", "#3d5249"
THEMES = {
    "slate": dict(TOLEX="#1d2826", SPECK="#3b4c48", ACC="#3fcf9f", ACC_T="#3fcf9f", INK="#e8efe9",
                  LABEL="#d3ddd7", DIM="#9fb1aa", PLATE_T="#1a1f1e", PLATE="#131716", PLATE_HI=("#c9d1cc", 0.55),
                  MARK="#dfe6e1", DIM_LIT="#5d7a70", WELL="#0a0d0c", WELL_EDGE="#000000",
                  ROCK_OFF=("#2f3634", "#1a1f1e"), ROCK_ON=("#0f1312", "#202725"), ROCK_BG="#050606",
                  BTN=("#2c3432", "#181d1c"), BTN_ON="#0d1211", REAR=("#0e1312", 0.55), RULE=("#ffffff", 0.08),
                  PAPER="#ece7d7", PAPER2="#e2dcc9", GRID_MIN="#d3d9cb", GRID_MAJ="#aebfb2",
                  BEZEL=("#e7ebe7", "#a7aea8", "#6e756f"), BEZEL_EDGE=None, SHADOW=0.5, SCREW="#8d949c"),
    "paper": dict(TOLEX="#c8b48e", SPECK="#9e8a64", ACC="#137a57", ACC_T="#09583e", INK="#1b211e",
                  LABEL="#2b332f", DIM="#4b554f", PLATE_T="#ebe4d4", PLATE="#d8cfba", PLATE_HI=("#ffffff", 0.9),
                  MARK="#2a2f2c", DIM_LIT="#8fa39a", WELL="#fbf8ef", WELL_EDGE="#8a8270",
                  ROCK_OFF=("#f7f2e6", "#ddd4c0"), ROCK_ON=("#c9c0aa", "#e0d8c6"), ROCK_BG="#6e6754",
                  BTN=("#f7f2e6", "#ddd4c0"), BTN_ON="#fbf8ef", REAR=("#efe8d8", 0.75), RULE=("#000000", 0.16),
                  PAPER="#faf8f0", PAPER2="#f1ede0", GRID_MIN="#dde3d6", GRID_MAJ="#b5c6b9",
                  BEZEL=("#f4f6f4", "#a9b0aa", "#5f6661"), BEZEL_EDGE="#4a4f4b", SHADOW=0.35, SCREW="#7d848c"),
    "night": dict(TOLEX="#131b19", SPECK="#2a3633", ACC="#3fcf9f", ACC_T="#3fcf9f", INK="#e3ebe5",
                  LABEL="#cdd8d1", DIM="#98aaa3", PLATE_T="#121615", PLATE="#0c0f0e", PLATE_HI=("#aeb8b2", 0.45),
                  MARK="#d6dfd9", DIM_LIT="#56736a", WELL="#060807", WELL_EDGE="#000000",
                  ROCK_OFF=("#272d2c", "#141817"), ROCK_ON=("#0a0d0c", "#181e1c"), ROCK_BG="#030404",
                  BTN=("#242b29", "#121615"), BTN_ON="#090c0b", REAR=("#080b0a", 0.6), RULE=("#ffffff", 0.07),
                  PAPER="#e3decd", PAPER2="#e0dbca", GRID_MIN="#c3c9bb", GRID_MAJ="#9fb0a3",
                  BEZEL=("#c9cec9", "#8f9690", "#5a615b"), BEZEL_EDGE=None, SHADOW=0.6, SCREW="#7d848c"),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def level(t, edge=0.35, phase=0.0):
    """The tremolo's gain over a cycle: a sine squared toward a square by Edge."""
    v = math.sin(2 * math.pi * (t + phase))
    k = 1 + edge * 9
    v = math.tanh(k * v) / math.tanh(k)
    return 0.5 + 0.5 * v


def chart(s, x, y, w, h, depth=0.75, title=True):
    s.rect(x, y, w, h, 3, fill=s.lin([(0, PAPER), (1, PAPER2)]))
    # chart paper: fine grid, every fifth line stronger
    n = 40
    for i in range(1, n):
        xx = x + w * i / n
        s.line(xx, y + 1, xx, y + h - 1, GRID_MAJ if i % 5 == 0 else GRID_MIN, 1 if i % 5 == 0 else 0.6)
    m = 12
    for j in range(1, m):
        yy = y + h * j / m
        s.line(x + 1, yy, x + w - 1, yy, GRID_MAJ if j % 3 == 0 else GRID_MIN, 1 if j % 3 == 0 else 0.6)
    top, bot = y + 44, y + h - 22
    for ph, col, sw in ((0.25, TRACE_R, 1.5), (0.0, TRACE_L, 2.4)):
        pts = []
        N = 600
        for i in range(N + 1):
            t = 2.0 * i / N
            g = 1 - depth + depth * level(t, phase=ph)
            pts.append((x + 10 + (w - 20) * i / N, bot - (bot - top) * g))
        if ph == 0.0:
            s.poly(pts + [(x + w - 10, bot), (x + 10, bot)], fill=TRACE_L, op=0.10, closed=True)
        s.poly(pts, stroke=col, sw=sw)
    s.line(x + 10, top, x + w - 10, top, "#6d8a7c", 1, dash="4 4")
    s.line(x + 10, bot - (bot - top) * (1 - depth), x + w - 10, bot - (bot - top) * (1 - depth), "#6d8a7c", 1,
           dash="4 4")
    s.text(x + 14, top - 6, "FULL", 9.5, CHART_DIM, SANS, 600, track=0.1)
    s.text(x + 14, bot - (bot - top) * (1 - depth) + 13, "−12 dB AT THE DIP", 9.5, CHART_DIM, SANS, 600, track=0.1)
    if title:
        s.text(x + w - 14, y + 18, "6.20 Hz", 12, CHART_INK, MONO, 500, "end")
        s.text(x + w / 2, y + 18, "LEVEL OVER TWO CYCLES", 10, CHART_DIM, SANS, 600, "middle", track=0.12)
        s.line(x + 16, y + 14, x + 30, y + 14, TRACE_L, 2.4)
        s.text(x + 36, y + 18, "Left", 10.5, CHART_INK, SANS, 500)
        s.line(x + 76, y + 14, x + 90, y + 14, TRACE_R, 1.6)
        s.text(x + 96, y + 18, "Right", 10.5, CHART_INK, SANS, 500)
    # the playhead
    px = x + 10 + (w - 20) * 0.58
    s.line(px, y + 26, px, y + h - 6, CHART_INK, 1.2)
    s.poly([(px - 5, y + h - 6), (px + 5, y + h - 6), (px, y + h - 12)], fill=CHART_INK, closed=True)


def dial(s, cx, cy, r, v, marks=21, ink=None, body="#22282a", lit=None, default=0.0):
    """A graduated dial (KnobShape::Dial): long even marks round a black knob with a
    bright line; the value arc from the default in the accent."""
    ink = ink or MARK
    for i in range(marks):
        a = ang(i / (marks - 1))
        big = i % 5 == 0
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (13 if big else 9), a)
        s.line(x0, y0, x1, y1, ink, 1.5 if big else 1, op=0.95 if big else 0.6)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.4, ang(min(v, default)), ang(max(v, default))), stroke=lit or ACC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy, r, fill="#000", op=0.7, filt=s.shadow(3, 3, 0.65))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(body, "#ffffff", 0.18)), (0.5, body), (1, mix(body, "#000000", 0.4))]))
    # fluted edge
    n = max(18, int(r * 1.2))
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r - 3, a)
        x1, y1 = pt(cx, cy, r - 0.6, a)
        s.line(x0, y0, x1, y1, "#000000", 1, op=0.5)
    s.circle(cx, cy, r * 0.72, fill=s.lin([(0, mix(body, "#ffffff", 0.12)), (1, mix(body, "#000000", 0.2))]))
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.25, a)
    x1, y1 = pt(cx, cy, r - 2, a)
    s.line(x0, y0, x1, y1, "#f4f6f2", max(2, r * 0.08))


def dcell(s, cx, top, label, value, unit, r, v, dim=False, default=0.0, lab_size=11):
    s.text(cx, top + 10, label, lab_size, DIM if dim else LABEL, SANS, 600, "middle", track=0.16, upper=True)
    cy = top + 30 + r
    dial(s, cx, cy, r, v, default=default, lit=DIM_LIT if dim else None)
    wy = cy + r + 18
    ww = 70 if r > 30 else 60
    well(s, cx - ww / 2, wy, ww, 20, 3, ground=WELL, edge=WELL_EDGE)
    col = DIM if dim else INK
    s.text(cx + 3, wy + 14.5, value, 12, col, MONO, 500, "end")
    if unit:
        s.text(cx + 6, wy + 14.5, unit, 10, DIM, SANS, 500)


def shape_icon(s, x, y, w, h, kind, ink, sw=1.6):
    pts = []
    for i in range(41):
        t = i / 40
        if kind == "sine":
            v = math.sin(2 * math.pi * t)
        elif kind == "tri":
            v = 1 - 4 * abs(((t + 0.25) % 1) - 0.5)
        elif kind == "square":
            v = 1 if t < 0.5 else -1
        elif kind == "up":
            v = 2 * t - 1
        elif kind == "down":
            v = 1 - 2 * t
        else:
            v = 0.6 if t < 0.25 else (-0.4 if t < 0.5 else (0.9 if t < 0.75 else -0.8))
        pts.append((x + t * w, y + h / 2 - v * h / 2))
    if kind in ("square", "random"):
        q = []
        for i, p in enumerate(pts):
            if i and abs(p[1] - pts[i - 1][1]) > 1:
                q.append((p[0], pts[i - 1][1]))
            q.append(p)
        pts = q
    s.poly(pts, stroke=ink, sw=sw)


def rocker(s, x, y, w, h, up, label_up, label_dn):
    """A rocker (SwitchShape::Rocker): two halves, the pressed one sunk and lit."""
    s.rect(x - 2, y - 2, w + 4, h + 4, 4, fill=ROCK_BG)
    half = h / 2
    for k, (lab, on) in enumerate(((label_up, up), (label_dn, not up))):
        yy = y + k * half
        g = s.lin([(0, ROCK_OFF[0]), (1, ROCK_OFF[1])]) if not on else s.lin([(0, ROCK_ON[0]), (1, ROCK_ON[1])])
        s.rect(x, yy, w, half, 3, fill=g)
        s.text(x + w / 2, yy + half / 2 + 4, lab, 10.5, ACC_T if on else DIM, SANS, 600, "middle", track=0.08)
    s.line(x + 3, y + half, x + w - 3, y + half, ROCK_BG, 1.2)


def jewel(s, cx, cy, r):
    """The pilot jewel: a faceted lamp that beats at the rate (lamp switch's glow)."""
    s.circle(cx, cy, r + 6, fill=s.rad([(0, ACC, 0.55), (1, ACC, 0.0)]))
    s.circle(cx, cy, r + 2, fill=s.lin([(0, "#d9ddd9"), (1, "#7d847f")]))
    s.circle(cx, cy, r, fill=s.rad([(0, "#eafff6"), (0.35, ACC), (1, "#0f5a42")], cx=0.4, cy=0.35))
    for i in range(6):
        a = math.pi / 3 * i
        x0, y0 = pt(cx, cy, r * 0.35, a)
        x1, y1 = pt(cx, cy, r * 0.95, a)
        s.line(x0, y0, x1, y1, "#ffffff", 0.7, op=0.35)


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, TOLEX, theme=theme)
    s.rect(0, 38, 1000, 578, fill=s.grain(TOLEX, SPECK, n=1400, rmax=0.8, op=0.45))
    # the chrome window and its chart
    x, y, w, h = 22, 50, 956, 262
    s.rect(x, y + 2, w, h, 9, fill="#000", op=SHADOW)
    if BEZEL_EDGE:
        s.rect(x - 1, y - 1, w + 2, h + 2, 10, fill=BEZEL_EDGE)
    s.rect(x, y, w, h, 9, fill=s.lin([(0, BEZEL[0]), (0.5, BEZEL[1]), (1, BEZEL[2])]))
    s.rect(x + 4, y + 4, w - 8, h - 8, 6, fill="#0d1110")
    chart(s, x + 7, y + 7, w - 14, h - 14)
    # the faceplate
    px, py, pw, ph = 22, 324, 956, 198
    s.rect(px, py + 2, pw, ph, 6, fill="#000", op=SHADOW)
    s.rect(px, py, pw, ph, 6, fill=s.lin([(0, PLATE_T), (1, PLATE)]), stroke=WELL_EDGE if THEME == "paper" else None,
           sw=0.8)
    if THEME == "paper":  # brushed champagne: fine horizontal grain
        for k in range(0, ph, 3):
            s.line(px + 2, py + k + 1, px + pw - 2, py + k + 1, "#ffffff" if k % 2 else "#000000", 0.5,
                   op=0.10 if k % 2 else 0.035)
    s.line(px + 6, py + 1.5, px + pw - 6, py + 1.5, PLATE_HI[0], 1.2, op=PLATE_HI[1])
    for sx, sy in ((px + 12, py + 12), (px + pw - 12, py + 12), (px + 12, py + ph - 12), (px + pw - 12, py + ph - 12)):
        screw(s, sx, sy, 4, metal=SCREW)
    # the mode selector: a small dial with its three positions printed round it
    mx, my = 120, py + 100
    s.text(mx, py + 34, "MODE", 11, LABEL, SANS, 600, "middle", track=0.16)
    pos = (("TREMOLO", -0.62), ("AUTO-PAN", 0.0), ("HARMONIC", 0.62))
    for i, (lab, off) in enumerate(pos):
        a = -math.pi / 2 + off
        x0, y0 = pt(mx, my, 30, a)
        x1, y1 = pt(mx, my, 37, a)
        s.line(x0, y0, x1, y1, ACC if i == 0 else MARK, 1.6)
        tx, ty = pt(mx, my, 50, a)
        s.text(tx + (-8 if i == 0 else 8 if i == 2 else 0), ty + 3, lab, 9.5, ACC_T if i == 0 else LABEL, SANS, 600,
               "end" if i == 0 else "start" if i == 2 else "middle", track=0.06)
    s.circle(mx, my, 24, fill="#000", op=0.6, filt=s.shadow(2, 2, 0.6))
    s.circle(mx, my, 24, fill=s.lin([(0, "#3a4240"), (1, "#151918")]))
    a = -math.pi / 2 - 0.62
    x1, y1 = pt(mx, my, 22, a)
    s.line(mx, my, x1, y1, "#f4f6f2", 2.6)
    s.line(222, py + 24, 222, py + ph - 24, RULE[0], 1, op=RULE[1])
    # the four big dials
    big = (("Speed", "6.20", "Hz", 0.52), ("Intensity", "75", "%", 0.75), ("Edge", "35", "%", 0.35),
           ("Stereo", "90", "°", 0.5))
    for i, (lab, val, unit, v) in enumerate(big):
        dcell(s, 296 + i * 130, py + 16, lab, val, unit, 38, v)
    jewel(s, mx, py + 162, 9)
    s.text(mx + 18, py + 166, "BEAT", 9.5, DIM, SANS, 600, track=0.1)
    s.line(808, py + 24, 808, py + ph - 24, RULE[0], 1, op=RULE[1])
    # clock and shape
    s.text(844, py + 34, "CLOCK", 11, LABEL, SANS, 600, "middle", track=0.16)
    rocker(s, 818, py + 46, 52, 56, True, "FREE", "SYNC")
    s.text(930, py + 34, "SHAPE", 11, LABEL, SANS, 600, "middle", track=0.16)
    kinds = ("sine", "tri", "square", "up", "down", "random")
    for i, kd in enumerate(kinds):
        bx = 892 + (i % 2) * 40
        by = py + 46 + (i // 2) * 36
        on = kd == "square"
        s.rect(bx, by, 36, 30, 3, fill=s.lin([(0, BTN[0]), (1, BTN[1])]) if not on else BTN_ON,
               stroke=ACC if on else ROCK_BG, sw=1.2 if on else 0.8)
        shape_icon(s, bx + 7, by + 8, 22, 14, kd, ACC_T if on else LABEL, 1.5)
    # the rear row on the covering: the less used
    ry = 530
    s.rect(22, ry, 956, 78, 6, fill=REAR[0], op=REAR[1])
    small = (("Swing", "25", "%", 0.25, True), ("Start", "0", "°", 0.0, False),
             ("Crossover", "700", "Hz", 0.45, True), ("Output", "+3.3", "dB", 0.58, False))
    for i, (lab, val, unit, v, dimmed) in enumerate(small):
        cx = 140 + i * 240
        s.text(cx - 58, ry + 41, lab.upper(), 10.5, DIM if dimmed else LABEL, SANS, 600, "end", track=0.12)
        dial(s, cx - 20, ry + 37, 15, v, marks=11, lit=DIM_LIT if dimmed else None,
             default=0.5 if lab == "Output" else 0.0)
        well(s, cx + 6, ry + 27, 66, 20, 3, ground=WELL, edge=WELL_EDGE)
        s.text(cx + 46, ry + 41.5, val, 12, DIM if dimmed else INK, MONO, 500, "end")
        s.text(cx + 49, ry + 41.5, unit, 10, DIM, SANS, 500)
    return s


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, TOLEX)
    s.rect(0, 38, 1000, 578, fill=s.grain(TOLEX, SPECK, n=1400, rmax=0.8, op=0.45))
    CARD = "#26322f"
    EDGE = "#0b100f"
    # mode
    modes = (("Tremolo", "sine"), ("Auto-pan", "tri"), ("Harmonic", "random"))
    for i, (lab, kd) in enumerate(modes):
        bx = 16 + i * 168
        on = i == 0
        s.rect(bx, 48, 160, 34, 5, fill=s.lin([(0, "#3e5a51"), (1, "#2b453d")]) if on else
               s.lin([(0, "#2c3634"), (1, "#1d2523")]), stroke=ACC if on else "#000", sw=1.2 if on else 0.8)
        shape_icon(s, bx + 12, 58, 26, 14, kd, ACC if on else LABEL, 1.6)
        s.text(bx + 48, 70, lab, 12, INK if on else LABEL, SANS, 600)
    # the chart
    card(s, 14, 92, 972, 288, None, ground=CARD, edge=EDGE)
    chart(s, 22, 100, 956, 272)
    # cards
    y0, h = 390, 218
    card(s, 14, y0, 190, h, "Depth", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    dcell(s, 109, y0 + 30, "Intensity", "75", "%", 46, 0.75)
    card(s, 212, y0, 594, h, "Movement", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    segmented(s, 228, y0 + 40, 150, 26, ["Free", "Sync"], 0, ACC, ground=CARD, ink=LABEL)
    kinds = ("sine", "tri", "square", "up", "down", "random")
    for i, kd in enumerate(kinds):
        bx = 228 + (i % 3) * 52
        by = y0 + 82 + (i // 3) * 46
        on = kd == "square"
        s.rect(bx, by, 46, 38, 4, fill="#0f1514" if on else s.lin([(0, "#34403d"), (1, "#222b29")]),
               stroke=ACC if on else "#000", sw=1.3 if on else 0.8)
        shape_icon(s, bx + 9, by + 12, 28, 14, kd, ACC if on else LABEL, 1.6)
    for i, (lab, val, unit, v, dimmed) in enumerate((("Rate", "6.20", "Hz", 0.52, False), ("Edge", "35", "%", 0.35, False),
                                                     ("Swing", "25", "%", 0.25, True), ("Stereo", "90", "°", 0.5, False),
                                                     ("Start", "0", "°", 0.0, False))):
        dcell(s, 430 + i * 82, y0 + 52, lab, val, unit, 22, v, dim=dimmed, lab_size=10.5)
    card(s, 814, y0, 172, h, "Output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    dcell(s, 858, y0 + 52, "Crossover", "700", "Hz", 22, 0.45, dim=True, lab_size=10.5)
    dcell(s, 944, y0 + 52, "Output", "+3.3", "dB", 22, 0.58, default=0.5, lab_size=10.5)
    return s


def pairs():
    """Contrast pairs of the current theme: (what, ink, ground, kind)."""
    return [
        ("engraved label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit word (mode, rocker)", ACC_T, PLATE, "text"), ("rear-row label", LABEL, mix(TOLEX, REAR[0], REAR[1]), "text"),
        ("rear-row dim label", DIM, mix(TOLEX, REAR[0], REAR[1]), "text"),
        ("chart ink", CHART_INK, PAPER2, "text"), ("chart dim text", CHART_DIM, PAPER2, "text"),
        ("left trace on paper", TRACE_L, PAPER2, "ui"), ("right trace on paper", TRACE_R, PAPER2, "ui"),
        ("dial marks on plate", MARK, PLATE, "ui"), ("dial arc on plate", ACC, PLATE, "ui"),
        ("dial pointer on the knob", "#f4f6f2", "#22282a", "ui"),
        ("black dial on plate", "#22282a", PLATE_T, "decor"), ("shape icon, off", LABEL, BTN[1], "ui"),
        ("shape icon, lit", ACC_T, BTN_ON, "ui"), ("bezel edge against covering", BEZEL_EDGE or BEZEL[1], TOLEX, "ui"),
    ]


def main():
    """The polish pass: A unchanged in Slate, drawn in Paper and Night; the rows sheet; 200 %."""
    got = {}
    for th in ("slate", "paper", "night"):
        tag = "" if th == "slate" else f"-{th}"
        got[th] = option_a(th).save(WORK / f"{UNIT}-A{tag}.svg", png_out=OUT / f"{UNIT}-A{tag}.png")
    use("slate")
    grid_sheet("Tremor (trémolo) — A «Amplificador»: aprobada, tal cual en Slate, y en Paper y Night (100 %)",
               polish_rows(UNIT, got), OUT / f"{UNIT}-pulido.jpg",
               note="Sin cambios de diseño (era la más fuerte). Paper: tapizado leonado, placa champán cepillada con "
                    "grabado oscuro, diales negros, bisel cromado con borde oscuro, papel más blanco.")
    items = [("Paper al 200 %: placa champán", detail(got["paper"], (22, 322, 522, 524), 2, WORK / f"{UNIT}-pd-paper.png")),
             ("Paper al 200 %: bisel y papel", detail(got["paper"], (600, 44, 990, 290), 2, WORK / f"{UNIT}-pd-paper2.png")),
             ("Night al 200 %", detail(got["night"], (22, 322, 522, 524), 2, WORK / f"{UNIT}-pd-night.png"))]
    details_sheet("Tremor A — detalles al 200 % (render vectorial a 2×)", items, OUT / f"{UNIT}-pulido-200.jpg")


if __name__ == "__main__":
    main()
