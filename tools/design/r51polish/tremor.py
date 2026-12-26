"""Tremor — round 51, the polish pass (1000 x 640, the approved «The amplifier» deepened).

What keeps today's code from 9.8, and what is drawn here instead:

* **The chart had no scale.** Its paper is ruled by twelfths that mean nothing, and nothing says
  how long a cycle is. The paper is now ruled in dB (the gain is linear, so 0, -3, -6, -12 fall
  where they are) and in ms; the dip's own level stands in the right margin, at its height.
* **The playhead was in the wrong place** with a Start phase or with Swing (it is drawn at
  `PHASE_L`, which already carries both, over a curve that starts at the offset), and only ever in
  the first cycle. Here two pens ride the two curves, over both cycles.
* **The two channels were two lines.** Each has its body of ink now: green what the left keeps,
  amber what the right has while the left is down. The paper is a sheet under glass, not a card.
* **Four dials alike, no hero.** Intensity is the hero, Speed the second; Edge stands by the shapes
  it softens, the clock by the Speed it sets; the chosen shape says its name.
* **The rear row** stands under what each knob belongs to: Crossover under Mode, Swing and Start
  under the clock and the speed, Output at the end.

    python tremor.py [night slate paper es paper-es pan]
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (OUT, TODAY, WORK, Image, Svg, bloom, bump, check, close, contrast, data_open, save, sheet, shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

TRACE_L = "#16614f"
CHART_INK, CHART_DIM = "#1d2a25", "#3d5249"
POINTER = "#f4f6f2"
JEWEL = ("#eafff6", "#3fcf9f", "#0f5a42")
THEMES = {
    "slate": dict(GLOW=0, TOLEX=("#1d2826", "#2c3a37", "#0f1614"), PLATE=("#232927", "#141817"), EDGE="#000000", LABEL="#d3ddd7", DIM="#9fb1aa",
                  INK="#e8efe9", ACC="#3fcf9f", ACC_T="#3fcf9f", MARK="#dfe6e1", MARK_DIM="#7f918a", ARC_DIM="#5d7a70", WELL="#0a0d0c",
                  WELL_EDGE="#000000", RULE="#000000", ROCK=("#2f3634", "#1a1f1e"), ROCK_ON=("#0f1312", "#202725"), ROCK_BG="#050606",
                  BTN=("#333c39", "#1d2321"), BTN_ON="#0d1211", REAR="#121917", BODY="#22282a", SHADE=0.5, SCREW="#8d949c",
                  TRACE_R="#9a6312", PAPER=("#ece7d7", "#dfd8c4"), GRID=("#d2d6c6", "#aab9ab"),
                  BEZEL=("#eef1ee", "#a4aba5", "#676e68"),
                  FOOT="#1b2422", SHELL_INK="#dfe7e2", SHELL_DIM="#a9b9b2", SHELL_WELL="#101716", SHELL_EDGE="#080c0b"),
    "paper": dict(GLOW=0, TOLEX=("#c8b48e", "#d8c6a3", "#a8946c"), PLATE=("#eee8da", "#dbd2be"), EDGE="#857b64", LABEL="#2b332f", DIM="#4b554f",
                  INK="#1b211e", ACC="#137a57", ACC_T="#09583e", MARK="#2a2f2c", MARK_DIM="#6f776e", ARC_DIM="#7f958b", WELL="#fbf8ef",
                  WELL_EDGE="#8a8270", RULE="#9a9078", ROCK=("#f7f2e6", "#ddd4c0"), ROCK_ON=("#c9c0aa", "#e0d8c6"), ROCK_BG="#6e6754",
                  BTN=("#f9f5ea", "#ddd4c0"), BTN_ON="#fbf8ef", REAR="#e6dfcd", BODY="#22282a", SHADE=0.18, SCREW="#7d848c",
                  TRACE_R="#a0660f", PAPER=("#fbf9f2", "#f0ecdf"), GRID=("#dfe4d7", "#b3c3b6"),
                  BEZEL=("#f8faf8", "#aeb5af", "#616863"),
                  FOOT="#e9dfc9", SHELL_INK="#2a2a22", SHELL_DIM="#4a4636", SHELL_WELL="#e6dbc1", SHELL_EDGE="#99875f"),
    "night": dict(GLOW=2.2, TOLEX=("#111816", "#1d2725", "#070a09"), PLATE=("#171c1a", "#0c0f0e"), EDGE="#000000", LABEL="#cdd8d1", DIM="#98aaa3",
                  INK="#e3ebe5", ACC="#3fcf9f", ACC_T="#3fcf9f", MARK="#d0dad3", MARK_DIM="#71827b", ARC_DIM="#56736a", WELL="#060807",
                  WELL_EDGE="#000000", RULE="#000000", ROCK=("#272d2c", "#141817"), ROCK_ON=("#0a0d0c", "#181e1c"), ROCK_BG="#030404",
                  BTN=("#29302e", "#151a18"), BTN_ON="#090c0b", REAR="#0a0e0d", BODY="#1d2224", SHADE=0.6, SCREW="#7d848c",
                  TRACE_R="#82520c", PAPER=("#d3cdba", "#cac3af"), GRID=("#bcbfab", "#97a596"),
                  BEZEL=("#c4c9c4", "#7f8680", "#4a514b"),
                  FOOT="#0f1513", SHELL_INK="#d5ded8", SHELL_DIM="#9caca5", SHELL_WELL="#080c0b", SHELL_EDGE="#030504"),
}
WORDS = {
    "en": dict(name="Tremor tremolo", where="(Insert 3 · Strip 6 · Chords)", preset="Default", status="Point at a control to see what it does",
               latency="No latency", out="OUT", mode="MODE", modes=("TREMOLO", "AUTO-PAN", "HARMONIC"), clock="CLOCK", free="FREE", sync="SYNC",
               speed="SPEED", depth="INTENSITY", stereo="STEREO", shape="SHAPE", edge="EDGE", xover="CROSSOVER", swing="SWING", start="START", beat="BEAT",
               output="OUTPUT", shapes=("Sine", "Triangle", "Square", "Saw up", "Saw down", "Random"),
               title=("LEVEL OVER TWO CYCLES", "PAN OVER TWO CYCLES", "LOWS AND HIGHS OVER TWO CYCLES"), l="Left", r="Right", both="Left and right",
               lows="Lows", highs="Highs", dip="DIP", silent="Silent", sides=("R", "C", "L"), idle="Depth is 0 %: the sound passes untouched",
               notes=("8/1", "4/1", "2/1", "1/1", "1/2D", "1/2", "1/4D", "1/2T", "1/4", "1/8D", "1/4T", "1/8", "1/16D", "1/8T", "1/16", "1/16T", "1/32")),
    "es": dict(name="Tremor trémolo", where="(Inserto 3 · Canal 6 · Acordes)", preset="Predeterminado", status="Señala un control para ver qué hace",
               latency="Sin latencia", out="SAL", mode="MODO", modes=("TRÉMOLO", "AUTOPANEO", "ARMÓNICO"), clock="RELOJ", free="LIBRE", sync="TEMPO",
               speed="VELOCIDAD", depth="INTENSIDAD", stereo="ESTÉREO", shape="FORMA", edge="BORDE", xover="CRUCE", swing="SWING", start="INICIO", beat="PULSO",
               output="SALIDA", shapes=("Seno", "Triángulo", "Cuadrada", "Sierra arriba", "Sierra abajo", "Aleatoria"),
               title=("NIVEL EN DOS CICLOS", "PANORAMA EN DOS CICLOS", "GRAVES Y AGUDOS EN DOS CICLOS"), l="Izquierdo", r="Derecho", both="Izquierdo y derecho",
               lows="Graves", highs="Agudos", dip="VALLE", silent="Silencio", sides=("D", "C", "I"), idle="Profundidad en 0 %: el sonido pasa intacto",
               notes=("8/1", "4/1", "2/1", "1/1", "1/2P", "1/2", "1/4P", "1/2T", "1/4", "1/8P", "1/4T", "1/8", "1/16P", "1/8T", "1/16", "1/16T", "1/32")),
}
BEATS = (32, 16, 8, 4, 3, 2, 1.5, 4 / 3, 1, .75, 2 / 3, .5, .375, 1 / 3, .25, 1 / 6, .125)  # `modfx_clock::DIVISIONS`
T = W = P = None
BASE = dict(mode=0, depth=0.75, sync=False, div=11, rate=6.2, shape=2, edge=0.35, swing=0.25, spread=90.0, offset=0.0, xover=700.0, out=3.3,
            now=1.32, sound=True, bpm=120)


class Th(dict):
    __getattr__ = dict.__getitem__


def use(theme, lang="en", **st):
    global T, W, P
    T, W, P = Th(THEMES[theme]), Th(WORDS[lang]), Th({**BASE, **st})


# ------------------------------------------------------------------ the unit's own law
def smooth(x):
    x = max(0., min(1., x))
    return x * x * (3 - 2 * x)


STEPS = (0.55, -0.72, 0.86, -0.28, 0.12, -0.9)  # stands for `random_bipolar(seed, cycle)`


def wave(shape, p, n, edge):
    """`modfx_lfo::wave`."""
    p -= math.floor(p)
    e = max(edge * 0.5, 0.004)
    if shape == 0:
        return math.sin(math.tau * p)
    if shape == 1:
        return 4 * p if p < .25 else 2 - 4 * p if p < .75 else 4 * p - 4
    if shape == 2:
        h = e / 2
        if p < h:
            return 2 * smooth(.5 + p / e) - 1
        if p > 1 - h:
            return 2 * smooth((p - (1 - h)) / e) - 1
        if abs(p - .5) < h:
            return 1 - 2 * smooth((p - (.5 - h)) / e)
        return 1 if p < .5 else -1
    if shape in (3, 4):
        q = (p + (1 - e) * .5) % 1
        v = -1 + 2 * q / (1 - e) if q < 1 - e else 1 - 2 * smooth((q - (1 - e)) / e)
        return v if shape == 3 else -v
    a, b = STEPS[n % 6], STEPS[(n - 1) % 6]
    return a if p >= e else b + (a - b) * smooth(p / e)


def phase_at(c):
    """`Lfo::phase_at`: the phase and the cycle at `c` cycles, the start phase and the swing in it."""
    q = c + P.offset / 360
    sw = P.swing * 0.5 if P.sync else 0
    if sw:
        pair = math.floor(q / 2)
        v = q - 2 * pair
        return (v / (1 + sw), pair * 2) if v < 1 + sw else ((v - 1 - sw) / (1 - sw), pair * 2 + 1)
    return q - math.floor(q), math.floor(q)


def lfo(c):
    p, n = phase_at(c)
    return wave(P.shape, p, n, P.edge)


def moves(c):
    """`tremor::movement_at`, as gains 0 .. 1 (or the pan's place, 0 left .. 1 right)."""
    a, b = lfo(c), lfo(c + P.spread / 360)
    if P.mode == 1:
        return .5 + .5 * P.depth * a, .5 + .5 * P.depth * b
    if P.mode == 2:
        return 1 - P.depth * (.5 - .5 * a), 1 - P.depth * (.5 + .5 * a)
    return 1 - P.depth * (.5 - .5 * a), 1 - P.depth * (.5 - .5 * b)


def cycle_ms():
    return BEATS[P.div] * 60000 / P.bpm if P.sync else 1000 / P.rate


# ------------------------------------------------------------------ parts
def cap(s, x, y, t, size=11.5, ink=None, track=0.12, anchor="middle"):
    s.text(x + (track * size / 2 if anchor == "middle" else 0), y, t, size, ink or T.LABEL, SANS, 600, anchor, track=track)


def screw(s, x, y, t):
    s.circle(x, y + 0.8, 4.2, fill="#000000", op=0.45)
    s.circle(x, y, 3.8, fill=s.lin([(0, mix(T.SCREW, "#ffffff", 0.4)), (1, mix(T.SCREW, "#000000", 0.45))]))
    c, q = 2.7 * math.cos(math.radians(t)), 2.7 * math.sin(math.radians(t))
    s.line(x - c, y - q, x + c, y + q, "#171a1c", 1.1)


def well(s, cx, y, w, value, unit, size=13, h=22, dim=False):
    x = cx - w / 2
    s.rect(x, y, w, h, 3.5, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, y + h + 0.6, x + w - 4, y + h + 0.6, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.8)
    if unit == "\u00b0":  # the degree is part of the number
        s.text(cx, y + h / 2 + size * 0.35, value + unit, size, T.DIM if dim else T.INK, MONO, 500, "middle")
        return
    if not unit:
        s.text(cx, y + h / 2 + 4.2, value, size, T.DIM if dim else T.INK, SANS, 500, "middle")
        return
    vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500) + 3
    x0 = cx - (vw + uw) / 2
    s.text(x0, y + h / 2 + size * 0.35, value, size, T.DIM if dim else T.INK, MONO, 500)
    s.text(x0 + vw + 3, y + h / 2 + size * 0.35, unit, 11, T.DIM, SANS, 500)


def dial(s, cx, cy, r, v, *, base=0.0, marks=21, long=5, nums=(), dim=False):
    """The amplifier's graduated dial: long even marks round a black fluted knob with one bright
    line, its arc in the unit's green."""
    big = r > 24
    ink = T.MARK_DIM if dim else T.MARK
    for i in range(marks):
        a = ang(i / (marks - 1))
        five = i % long == 0
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + (12.5 if five and big else 10.5 if five else 8.5), a), ink, 1.5 if five else 1, op=1 if five else 0.6)
    for q, word in nums:
        a = ang(q)
        hw = tw(word, 11, MONO, 500) / 2
        rr = r + 15.5 + abs(math.cos(a)) * hw + abs(math.sin(a)) * 4.6
        x, y = pt(cx, cy, rr, a)
        s.text(x, y + 4, word, 11, T.DIM, MONO, 500, "middle")
    if abs(v - base) > 1e-3:
        d = arc(cx, cy, r + 2.6, ang(min(v, base)), ang(max(v, base)))
        if T.GLOW and not dim:
            s.path(d, stroke=T.ACC, sw=5, op=0.4, filt=bloom(s, 2.6), extra=' stroke-linecap="round"')
        s.path(d, stroke=T.ARC_DIM if dim else T.ACC, sw=3 if big else 2.4, extra=' stroke-linecap="round"')
    b = T.BODY
    s.circle(cx, cy + 2, r, fill="#000000", op=0.6, filt=s.shadow(r * 0.05 + 1, r * 0.06 + 1.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(b, "#ffffff", 0.24)), (0.5, b), (1, mix(b, "#000000", 0.5))]))
    n = max(20, int(r * 1.1))
    for i in range(n):  # the flutes: each a groove with its lit edge
        a = math.tau * (i + .5) / n
        s.line(*pt(cx, cy, r * 0.83, a), *pt(cx, cy, r - 0.5, a), "#000000", max(1.0, r * 0.045), op=0.6, cap="butt")
        e = a + 0.42 * math.tau / n
        s.line(*pt(cx, cy, r * 0.84, e), *pt(cx, cy, r - 0.9, e), "#ffffff", 0.8, op=0.05 + 0.17 * max(0, -math.sin(a)), cap="butt")
    s.circle(cx, cy, r - 0.5, stroke="#000000", sw=1, op=0.8)
    k = r * 0.80
    s.circle(cx, cy, k, fill=s.lin([(0, mix(b, "#ffffff", 0.32)), (1, mix(b, "#000000", 0.45))]))
    s.circle(cx, cy, k - 1.4, fill=s.lin([(0, mix(b, "#000000", 0.05)), (1, mix(b, "#ffffff", 0.13))]))
    if big:  # the dish catches the light in two soft fans
        for a0 in (-2.2, 0.94):
            for w, o in ((0.5, 0.022), (0.28, 0.03)):
                x0, y0 = pt(cx, cy, k - 1.6, a0 - w)
                x1, y1 = pt(cx, cy, k - 1.6, a0 + w)
                s.path(f"M{cx:.2f},{cy:.2f} L{x0:.2f},{y0:.2f} A{k - 1.6:.2f},{k - 1.6:.2f} 0 0 1 {x1:.2f},{y1:.2f} Z", fill="#ffffff", op=o)
    a = ang(v)
    lw = max(2.2, r * 0.075)
    s.line(*pt(cx, cy, r * 0.30, a), *pt(cx, cy, r - 2, a), "#000000", lw + 1.6, op=0.45)
    s.line(*pt(cx, cy, r * 0.30, a), *pt(cx, cy, r - 2, a), POINTER, lw)


def glyph(s, x, y, w, h, kind, ink, sw=1.6):
    """A shape as a key draws it. Random is four steps: one step alone (today's) reads as a line."""
    if kind == 5:
        lv, pts = (0.35, -0.75, 0.95, -0.25), []
        for i, v in enumerate(lv):
            pts += [(x + w * i / 4, y + h / 2 - v * h / 2), (x + w * (i + 1) / 4, y + h / 2 - v * h / 2)]
    elif kind == 0:
        pts = [(x + w * i / 40, y + h / 2 - math.sin(math.tau * i / 40) * h / 2) for i in range(41)]
    else:
        q = {1: ((0, 0), (.25, 1), (.75, -1), (1, 0)), 2: ((0, -1), (0, 1), (.5, 1), (.5, -1), (1, -1), (1, 1)),
             3: ((0, -1), (.5, 1), (.5, -1), (1, 1), (1, -1)), 4: ((0, -1), (0, 1), (.5, -1), (.5, 1), (1, -1))}[kind]
        pts = [(x + w * a, y + h / 2 - b * h / 2) for a, b in q]
    s.poly(pts, stroke=ink, sw=sw)


# ------------------------------------------------------------------ the chart
BX = (16, 40, 968, 258)
PAPER = (24, 48, 952, 242)
X0, X1, TOP, BOT = 76, 904, 86, 264


def chart(s):
    x, y, w, h = BX
    # the chrome
    s.rect(x, y + 2, w, h, 9, fill="#000000", op=T.SHADE, filt=s.shadow(2, 3, 0.6))
    s.rect(x, y, w, h, 9, fill=s.lin([(0, T.BEZEL[0]), (0.28, T.BEZEL[1]), (0.5, mix(T.BEZEL[1], T.BEZEL[0], 0.35)), (1, T.BEZEL[2])]),
           stroke="#4a4f4b" if T.SHADE < 0.2 else "#0a0d0c", sw=1)
    s.rect(x + 1.2, y + 1.2, w - 2.4, h - 2.4, 8, stroke=s.lin([(0, "#ffffff", 0.95), (0.3, "#ffffff", 0.15), (1, "#ffffff", 0.35)]), sw=1)
    s.rect(x + 5, y + 5, w - 10, h - 10, 5.5, fill="#0d1110")
    px, py, pw, ph = PAPER
    s.rect(px, py, pw, ph, 3, fill=s.lin([(0, T.PAPER[0]), (1, T.PAPER[1])]))
    # the sheet's ruling: fine squares; then the lines that mean something
    n = 40
    for i in range(n + 1):
        xx = X0 + (X1 - X0) * i / n
        s.line(xx, TOP, xx, BOT, T.GRID[0], 0.7, cap="butt")
    Y = lambda g: BOT - (BOT - TOP) * g  # noqa: E731
    for i in range(1, 10):
        s.line(X0, Y(i / 10), X1, Y(i / 10), T.GRID[0], 0.7, cap="butt")
    pan = P.mode == 1
    if pan:
        rows = ((1, W.sides[0]), (.5, W.sides[1]), (0, W.sides[2]))
    else:
        rows = ((1, "0"), (10 ** (-3 / 20), "\u22123"), (10 ** (-6 / 20), "\u22126"), (10 ** (-12 / 20), "\u221212"), (0, "\u2212\u221e"))
    for g, t in rows:
        s.line(X0, Y(g), X1, Y(g), T.GRID[1], 1, cap="butt")
        s.text(X0 - 8, Y(g) + 4, t, 11, CHART_DIM, SANS if pan else MONO, 600 if pan else 400, "end")
    if not pan:
        s.text(X0 - 8, (Y(10 ** (-12 / 20)) + BOT) / 2 + 4, "dB", 11, CHART_DIM, SANS, 500, "end")
    X = lambda c: X0 + (X1 - X0) * c / 2  # noqa: E731
    # the cycles' starts and halves, as the swing and the start phase leave them, in ms
    sw = P.swing * 0.5 if P.sync else 0
    ms = cycle_ms()
    for c in (0, .5, 1, 1.5, 2):
        c = c * (1 + sw) if c <= 1 else 1 + sw + (c - 1) * (1 - sw)
        s.line(X(c), TOP, X(c), BOT, T.GRID[1], 1, cap="butt")
        s.line(X(c), BOT + 2, X(c), BOT + 6, CHART_DIM, 1, cap="butt")
        v = c * ms
        t = "0" if c == 0 else f"{v:.0f}" if v < 9999.5 else f"{v / 1000:.1f}"
        s.text(X(c), BOT + 18, t, 11, CHART_DIM, MONO, 400, "middle")
        if c == 2:
            s.text(X(c) + tw(t, 11, MONO, 400) / 2 + 3, BOT + 18, "ms" if v < 9999.5 else "s", 11, CHART_DIM, SANS, 500)

    # ---- the two bodies of ink, then their lines
    N = 720
    pts = [(X(2 * i / N), *moves(2 * i / N)) for i in range(N + 1)]
    a = [(q, Y(l)) for q, l, _ in pts]
    b = [(q, Y(r)) for q, _, r in pts]
    same = P.mode != 2 and P.spread == 0
    data_open(s)
    if pan:
        for p, c in ((b, T.TRACE_R), (a, TRACE_L)):
            if p is a or not same:
                s.poly([(X0, Y(.5))] + p + [(X1, Y(.5))], closed=True, fill=c, op=0.16)
    else:
        for p, c, o in ((b, T.TRACE_R, (0.42, 0.16)), (a, TRACE_L, (0.50, 0.20))):
            if p is a or not same:
                s.poly([(X0, BOT)] + p + [(X1, BOT)], closed=True, fill=s.lin([(0, c, o[0]), (1, c, o[1])], 0, TOP, 0, BOT, units="userSpaceOnUse"))
    if not same:
        s.poly(b, stroke=T.TRACE_R, sw=1.8)
    s.poly(a, stroke=TRACE_L, sw=2.6)
    # the pens: where the unit is, on each curve
    if P.now is not None:
        c = P.now
        xx, (gl, gr) = X(c), moves(c)
        s.line(xx, TOP - 4, xx, BOT, CHART_INK, 1.3, cap="butt")
        s.poly([(xx - 5, TOP - 10), (xx + 5, TOP - 10), (xx, TOP - 3)], fill=CHART_INK, closed=True)
        for g, k, r in ((gr, T.TRACE_R, 4.6), (gl, TRACE_L, 5.4)):
            if k == TRACE_L or not same:
                s.circle(xx, Y(g), r + 1.6, fill=T.PAPER[0])
                s.circle(xx, Y(g), r, fill=k if P.sound else T.PAPER[0], stroke=k, sw=1.8)
    close(s)

    # ---- how deep, at its own height in the margin
    if P.depth > 0:
        lows = ((.5 + .5 * P.depth, f"{W.sides[0]} {P.depth * 100:.0f} %"), (.5 - .5 * P.depth, f"{W.sides[2]} {P.depth * 100:.0f} %")) if pan else (
            (1 - P.depth, None),)
        if pan and P.depth < 0.12:  # too close to tell apart: one tag at the centre
            lows = ((.5, f"\u00b1{P.depth * 100:.0f} %"),)
        for g, t in lows:
            yy = Y(g)
            s.poly([(X1 + 4, yy), (X1 + 10, yy - 4.5), (X1 + 10, yy + 4.5)], fill=CHART_INK, closed=True)
            if t:
                s.text(X1 + 15, yy + 4, t, 11.5, CHART_INK, SANS, 600)
            else:
                d = 20 * math.log10(max(g, 1e-6))
                s.text(X1 + 15, yy - 9, W.dip, 11, CHART_DIM, SANS, 600, track=0.06)
                if g <= 0.0005:
                    s.text(X1 + 15, yy + 4.5, W.silent, 11.5, CHART_INK, SANS, 600)
                else:
                    s.text(X1 + 15, yy + 4.5, (f"\u2212{-d:.1f}" if d > -9.95 else f"\u2212{-d:.0f}") + " dB", 12, CHART_INK, MONO, 500)
    # ---- the title row
    ty = py + 20
    lx = X0
    names = ((W.lows, TRACE_L, 2.6), (W.highs, T.TRACE_R, 2)) if P.mode == 2 else ((W.both, TRACE_L, 2.6),) if same else (
        (W.l, TRACE_L, 2.6), (W.r, T.TRACE_R, 2))
    for t, c, q in names:
        s.rect(lx, ty - 9.5, 14, 10.5, 1, fill=c, op=0.32)
        s.line(lx, ty - 9.5, lx + 14, ty - 9.5, c, q, cap="butt")
        s.text(lx + 20, ty, t, 11.5, CHART_INK, SANS, 500)
        lx += 20 + tw(t, 11.5, SANS, 500) + 16
    if P.depth > 0:
        cap(s, (X0 + X1) / 2, ty, W.title[P.mode], 11.5, CHART_DIM, 0.12)
    else:  # nothing moves: the title gives its place to the reason
        s.text((X0 + X1) / 2, ty, W.idle, 12, CHART_INK, SANS, 600, "middle")
    s.text(X1, ty, f"{W.notes[P.div]} · {P.bpm} BPM" if P.sync else f"{P.rate:.2f} Hz", 12.5, CHART_INK, MONO, 500, "end")
    # ---- the sheet turns away at its ends, under the bezel's shadow and a soft glass
    for a0, b0 in (((px, 0.20), (px + 34, 0)), ((px + pw - 34, 0), (px + pw, 0.20))):
        s.rect(a0[0], py, 34, ph, 0, fill=s.lin([(0, "#2a2415", a0[1]), (0.5, "#2a2415", 0.045), (1, "#2a2415", b0[1])], 0, 0, 1, 0))
    s.rect(px, py, pw, 9, 3, fill=s.lin([(0, "#000000", 0.30), (1, "#000000", 0)]))
    s.poly([(px + 560, py), (px + 700, py), (px + 560, py + ph), (px + 420, py + ph)], fill="#ffffff", op=0.07, closed=True)


# ------------------------------------------------------------------ the plate
PL = (16, 308, 968, 206)
NAME, AX, WY = 336, 408, 480


def lg(v, a, b):
    return math.log(v / a) / math.log(b / a)


def plate(s):
    x, y, w, h = PL
    dark = T.SHADE > 0.2
    s.rect(x, y + 2, w, h, 6, fill="#000000", op=T.SHADE, filt=s.shadow(1.5, 2.5, 0.5))
    s.rect(x, y, w, h, 6, fill=s.lin([(0, T.PLATE[0]), (1, T.PLATE[1])]), stroke=T.EDGE, sw=1)
    i = s.uid("br")  # brushed: fine horizontal strokes
    s.defs.append(f'<pattern id="{i}" width="40" height="4" patternUnits="userSpaceOnUse"><rect width="40" height="0.7" y="0.5" fill="#000000" '
                  f'opacity="{0.10 if dark else 0.03}"/><rect width="40" height="0.7" y="2.5" fill="#ffffff" opacity="{0.02 if dark else 0.25}"/></pattern>')
    s.rect(x + 1, y + 1, w - 2, h - 2, 5, fill=f"url(#{i})")
    s.line(x + 6, y + 1.3, x + w - 6, y + 1.3, "#ffffff", 1, op=0.22 if dark else 0.95)
    for sx, sy, t in ((x + 11, y + 11, 25), (x + w - 11, y + 11, 70), (x + 11, y + h - 11, 110), (x + w - 11, y + h - 11, 40)):
        screw(s, sx, sy, t)
    for xx in (214, 690):
        s.line(xx, y + 16, xx, y + h - 12, T.RULE, 1, op=0.8 if dark else 0.7, cap="butt")
        s.line(xx + 1, y + 16, xx + 1, y + h - 12, "#ffffff", 1, op=0.07 if dark else 0.8, cap="butt")


def selector(s, cx, cy):
    """Three places printed round a pointer knob; the one in use lit."""
    cap(s, cx, NAME, W.mode)
    r = 27
    for i, (t, off) in enumerate(zip(W.modes, (-0.85, 0., 0.85))):
        a = -math.pi / 2 + off
        on = i == P.mode
        c = T.ACC if on else T.MARK
        s.line(*pt(cx, cy, r + 5, a), *pt(cx, cy, r + 12, a), c, 2.2 if on else 1.4)
        ink = T.ACC_T if on else T.LABEL
        if i == 1:
            cap(s, cx, cy - r - 20, t, 11, ink, 0.05)
        else:
            cap(s, cx + (-50 if i == 0 else 52), cy - 30, t, 11, ink, 0.05)
    b = T.BODY
    s.circle(cx, cy + 2, r, fill="#000000", op=0.6, filt=s.shadow(2, 2.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(b, "#ffffff", 0.22)), (1, mix(b, "#000000", 0.5))]))
    s.circle(cx, cy, r - 0.5, stroke="#000000", sw=1, op=0.8)
    a = -math.pi / 2 + (-0.85, 0., 0.85)[P.mode]
    ux, uy = math.cos(a), math.sin(a)
    q = lambda d, w: (cx + ux * d - uy * w, cy + uy * d + ux * w)  # noqa: E731
    # the bar of a pointer knob, its nose at the mark
    bar = [q(-r + 3, 7), q(r - 8, 7), q(r - 1.5, 2.2), q(r - 1.5, -2.2), q(r - 8, -7), q(-r + 3, -7)]
    s.poly(bar, fill=s.lin([(0, mix(b, "#ffffff", 0.36)), (1, mix(b, "#000000", 0.2))]), stroke="#000000", sw=0.8, closed=True)
    s.line(*q(2, 0), *q(r - 3, 0), POINTER, 2.4)


def jewel(s, cx, cy, r, g):
    """The pilot jewel, as bright as the level it lets through now (`tel::MOD_L`)."""
    if g > 0.05:
        s.circle(cx, cy, r + 10, fill=s.rad([(0, T.ACC, 0.50 * g), (1, T.ACC, 0.0)]))
    s.circle(cx, cy + 1, r + 3, fill="#000000", op=0.45)
    s.circle(cx, cy, r + 2.6, fill=s.lin([(0, "#e4e8e4"), (0.5, "#949b96"), (1, "#535a55")]))
    s.circle(cx, cy, r + 0.6, fill="#0b0f0d")
    hot = mix("#1c3b31", JEWEL[0], g)
    s.circle(cx, cy, r, fill=s.rad([(0, hot), (0.42, mix("#14392d", JEWEL[1], g)), (1, mix("#0a1f18", JEWEL[2], g))], cx=0.42, cy=0.36, r=0.72))
    for i in range(8):
        a = math.tau * i / 8 + .2
        s.line(*pt(cx, cy, r * 0.42, a), *pt(cx, cy, r * 0.96, a), "#ffffff", 0.7, op=0.26)
    s.circle(cx, cy, r * 0.42, stroke="#ffffff", sw=0.7, op=0.30)


def rocker(s, x, y, w, h):
    s.rect(x - 3, y - 3, w + 6, h + 6, 5, fill=T.ROCK_BG)
    half = h / 2
    for i, t in enumerate((W.free, W.sync)):
        on = i == P.sync
        yy = y + i * half
        g = T.ROCK_ON if on else T.ROCK
        s.rect(x, yy, w, half, 3, fill=s.lin([(0, g[0]), (1, g[1])]))
        if not on:
            s.line(x + 3, yy + 1.2, x + w - 3, yy + 1.2, "#ffffff", 1, op=0.18 if T.SHADE > 0.2 else 0.9)
        else:  # sunk: the shade of the edge above it
            s.rect(x, yy, w, 7, 3, fill=s.lin([(0, "#000000", 0.35 if T.SHADE > 0.2 else 0.16), (1, "#000000", 0)]))
        s.text(x + w / 2 + .3, yy + half / 2 + 4, t, 11, T.ACC_T if on else T.LABEL if T.SHADE < 0.2 else T.DIM, SANS, 600, "middle", track=0.05)


def shapes(s, x, y):
    for i in range(6):
        bx, by = x + (i % 3) * 54, y + (i // 3) * 58
        on = i == P.shape
        s.rect(bx, by + 1.5, 48, 52, 4, fill="#000000", op=0.35 if T.SHADE > 0.2 else 0.2)
        s.rect(bx, by, 48, 52, 4, fill=T.BTN_ON if on else s.lin([(0, T.BTN[0]), (1, T.BTN[1])]), stroke=T.ACC if on else T.ROCK_BG, sw=1.6 if on else 0.8)
        if not on:
            s.line(bx + 4, by + 1.3, bx + 44, by + 1.3, "#ffffff", 1, op=0.14 if T.SHADE > 0.2 else 0.9)
        if on and T.GLOW:
            s.raw(f'<g filter="{bloom(s, 2.4)}" opacity="0.7">')
            glyph(s, bx + 10, by + 17, 28, 18, i, T.ACC, 2.4)
            s.raw("</g>")
        glyph(s, bx + 10, by + 17, 28, 18, i, T.ACC_T if on else T.LABEL, 1.8)


def controls(s):
    selector(s, 115, AX + 8)
    g = moves(P.now)[0] if P.now is not None and P.sound else 0
    jewel(s, 115, 465, 10, g)
    cap(s, 115, WY + 15.5, W.beat, 11, T.DIM)
    # the clock, then the two that make the tremolo
    cap(s, 252, NAME, W.clock)
    rocker(s, 224, 353, 56, 104)
    s.text(252, WY + 15.5, f"{P.bpm} BPM", 11, T.LABEL if P.sync else T.DIM, MONO, 500, "middle")
    cap(s, 366, NAME, W.speed)
    if P.sync:
        dial(s, 366, AX, 38, P.div / 16, nums=((0, "8/1"), (3 / 16, "1/1"), (.5, "1/4"), (11 / 16, "1/8"), (1, "1/32")), marks=17, long=4)
        well(s, 366, WY, 84, W.notes[P.div], "", 13)
    else:
        dial(s, 366, AX, 38, lg(P.rate, .05, 20), nums=((0, "0.05"), (lg(.2, .05, 20), "0.2"), (.5, "1"), (lg(5, .05, 20), "5"), (1, "20")))
        well(s, 366, WY, 84, f"{P.rate:.2f}", "Hz")
    cap(s, 506, NAME, W.depth, 13, track=0.16)
    dial(s, 506, AX, 50, P.depth, nums=((0, "0"), (.25, "25"), (.75, "75"), (1, "100")))
    well(s, 506, WY, 96, f"{P.depth * 100:.0f}", "%", 14)
    cap(s, 632, NAME, W.stereo)
    dial(s, 632, AX, 28, P.spread / 180, nums=((0, "0"), (.5, "90"), (1, "180")), marks=13, long=3)
    well(s, 632, WY, 74, f"{P.spread:.0f}", "\u00b0")
    # the shape and its edge
    cap(s, 782, NAME, W.shape)
    shapes(s, 704, 350)
    well(s, 782, WY, 156, W.shapes[P.shape], "", 12.5)
    off = P.shape < 2
    cap(s, 925, NAME, W.edge, ink=T.DIM if off else None)
    dial(s, 925, AX, 28, P.edge, nums=((0, "0"), (.5, "50"), (1, "100")), marks=11, dim=off)
    well(s, 925, WY, 74, f"{P.edge * 100:.0f}", "%", dim=off)


def rear(s):
    x, y, w, h = 16, 522, 968, 82
    dark = T.SHADE > 0.2
    s.rect(x, y, w, h, 6, fill=T.REAR, op=0.88, stroke=T.EDGE, sw=1)
    s.line(x + 6, y + h + 0.8, x + w - 6, y + h + 0.8, "#ffffff", 1, op=0.10 if dark else 0.5)
    for xx in (214, 690):
        s.line(xx, y + 14, xx, y + h - 14, T.RULE, 1, op=0.8 if dark else 0.5, cap="butt")
        s.line(xx + 1, y + 14, xx + 1, y + h - 14, "#ffffff", 1, op=0.06 if dark else 0.7, cap="butt")
    sg = "+" if P.out > 0.05 else "\u2212" if P.out < -0.05 else ""
    cells = ((115, W.xover, lg(P.xover, 100, 4000), 0, f"{P.xover:.0f}" if P.xover < 1000 else f"{P.xover / 1000:.1f}", "Hz" if P.xover < 1000 else "kHz", P.mode != 2),
             (333, W.swing, P.swing, 0, f"{P.swing * 100:.0f}", "%", not P.sync), (571, W.start, P.offset / 360, 0, f"{P.offset:.0f}", "\u00b0", False),
             (837, W.output, .5 + P.out / 48, .5, f"{sg}{abs(P.out):.1f}", "dB", False))
    for cx, name, v, base, val, unit, dim in cells:
        dial(s, cx - 48, y + 41, 18, v, base=base, marks=11, dim=dim)
        s.text(cx - 8, y + 32, name, 11.5, T.DIM if dim else T.LABEL, SANS, 600, track=0.12)
        well(s, cx + 30, y + 42, 76, val, unit, dim=dim)


def board(theme="slate", lang="en", **st):
    use(theme, lang, **st)
    s = Svg(1000, 640, T.TOLEX[0])
    cover = bump(s, *T.TOLEX)
    s.rect(0, 0, 1000, 640, fill=cover)
    chart(s)
    plate(s)
    controls(s)
    rear(s)
    shell(s, name=W.name, where=W.where, preset=W.preset, status=W.status, latency=W.latency, ink=T.SHELL_INK, dim=T.SHELL_DIM, acc=T.ACC,
          bar=cover, foot=T.FOOT, well=T.SHELL_WELL, edge=T.SHELL_EDGE, caps=False, out=(W.out, "#5fd08a" if T.SHADE > 0.2 else "#1f8a4c", T.SHELL_EDGE))
    return s


def pairs(theme):
    use(theme)
    p, d, q = T.PLATE[0], T.PLATE[1], T.PAPER[1]
    return [("label / plate", T.LABEL, p, 4.5), ("dim / plate", T.DIM, p, 4.5), ("dim / plate foot", T.DIM, d, 4.5), ("lit / plate", T.ACC_T, p, 4.5),
            ("value / well", T.INK, T.WELL, 4.5), ("unit / well", T.DIM, T.WELL, 4.5), ("rear label", T.LABEL, T.REAR, 4.5), ("rear dim", T.DIM, T.REAR, 4.5),
            ("chart ink", CHART_INK, q, 4.5), ("chart dim", CHART_DIM, q, 4.5), ("left / paper", TRACE_L, q, 3), ("right / paper", T.TRACE_R, q, 3),
            ("arc / plate", T.ACC, p, 3), ("dim arc / plate", T.ARC_DIM, T.REAR, 2), ("mark / plate", T.MARK, p, 3), ("dim mark", T.MARK_DIM, T.REAR, 3),
            ("free / rocker", T.LABEL if T.SHADE < 0.2 else T.DIM, T.ROCK[0], 4.5), ("lit / rocker", T.ACC_T, T.ROCK_ON[1], 4.5),
            ("shape / key", T.LABEL, T.BTN[0], 3), ("lit shape", T.ACC_T, T.BTN_ON, 3), ("shell", T.SHELL_INK, T.TOLEX[0], 4.5),
            ("shell place", T.SHELL_DIM, T.TOLEX[0], 4.5)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"), "paper-es": ("paper", "es"),
          "pan": ("slate", "en")}
PAN = dict(mode=1, depth=0.6, sync=True, div=8, shape=1, swing=0.4, spread=0.0, offset=0.0, out=0.0, now=1.62, edge=0.3)


def before_after():
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"tremor-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"tremor-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    big = lambda im: im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)  # noqa: E731
    for n, i, o, b in (("The chart", 0, (26, 54, 1226, 386), (18, 48, 1232, 376)), ("The plate", 1, (26, 396, 1226, 650), (18, 382, 1232, 646)),
                       ("The rear row", 0, (26, 654, 1226, 756), (18, 650, 1232, 758))):
        k = min(1250 / (o[2] - o[0]), 1250 / (b[2] - b[0]), 2.0)
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Tremor: today's code and the new board", rows, OUT / "tremor-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(PAN if n == "pan" else {}))
        print(n, save(s, f"tremor-{n}"))
        for b in check(s):
            print("  ", b)
    if set(which) >= {"slate", "paper"}:
        before_after()
    for th in THEMES:
        for n, a, b, lim in pairs(th):
            if contrast(a, b) < lim:
                print(f"  contrast {th} {n}: {contrast(a, b):.2f} < {lim}")


if __name__ == "__main__":
    main(sys.argv[1:] or list(BOARDS))
