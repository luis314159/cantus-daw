"""Fluctus — round 51, the polish pass (1000 x 640, the approved «The editor with its sound»).

What keeps today's code from 9.8, and what is drawn here instead:

* **The curve and its sound did not meet.** The sound hangs about the middle at a third of the
  height while the curve runs from floor to ceiling: they cross and nothing follows. The sound now
  stands on the curve's own floor, its loudest moment at 100 %: what is left lies under the curve,
  what is taken away stands dim above it. Cause and effect in one picture.
* **Depth and Offset were not in the picture.** The lowest level Depth allows is named on the scale,
  in the curve's pink, and dashed across; the song's beat (or the start a note gives) has its mark on
  the time line, and Offset moves it.
* **Two lines, one truth each.** The shape as it is drawn, with its points, is a fine line; the level
  the unit gives (the shape through Depth and Smoothing) is the bold one. The sound lies under the
  bold line, the playhead's bead rides on it, and it never goes under the floor Depth names.
* **The chosen point** carries its number inside itself, the same disc as in the strip above; its
  echo in the second cycle is hollow, since it is the same point.
* **Two crowded rows over the glass** are one row of the point's own settings, in groups, and one of
  what is seen and how it is drawn on.
* **Three titled cards that said everything twice** (Amount / Depth, Output / Output) lose the
  titles: names on one line, centres on one line, wells on one line. Depth is the hero.
* **The weave** is a woven cloth, quiet in the three rooms (on Paper it shouted).

    python fluctus.py [night slate paper es paper-es audio]
"""
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (OUT, TODAY, WORK, Image, Svg, bloom, check, close, contrast, data_open, save, sheet, shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

PINK, CYAN = "#ff8cc6", "#7fd4ff"
GL_T, GL_B = "#1f171b", "#120d10"
GRID, GRID_HI = "#33262d", "#574450"
G_DIM, G_LABEL, G_INK = "#b9a7b0", "#e8dbe1", "#f6eef2"
TAKEN = "#7d6673"
THEMES = {
    "slate": dict(GLOW=0, DECK=("#191417", "#231c20", "#100c0e"), CARD="#2b2328", EDGE="#080607", ACC="#ff8cc6", ACC_T="#ff9fd0", INK="#f6eef2",
                  LABEL="#e2d4db", DIM="#b19fa8", WELL="#0d0a0c", WELL_EDGE="#000000", TRACK="#4a3a43", BODY="#2e252a", BTN=("#3a2f36", "#261f23"),
                  BTN_INK="#e2d4db", ON_INK="#1a1016", GROUND="#1d171b", RULE="#110d0f", SHADE=0.4, DASH="#8d7a84",
                  BAR="#2a2126", FOOT="#1c1619", SHELL_INK="#e6dce1", SHELL_DIM="#b9a9b1", SHELL_WELL="#120d10", SHELL_EDGE="#080607"),
    "paper": dict(GLOW=0, DECK=("#dcd6d9", "#e6e1e3", "#cbc3c7"), CARD="#f1ecee", EDGE="#a99da3", ACC="#c0307a", ACC_T="#a8226a", INK="#1e1519",
                  LABEL="#3a2d33", DIM="#62535a", WELL="#fcf9fa", WELL_EDGE="#94868d", TRACK="#cdbdc5", BODY="#2e252a", BTN=("#fcfafb", "#e2dade"),
                  BTN_INK="#3a2d33", ON_INK="#ffffff", GROUND="#e2dade", RULE="#b9adb3", SHADE=0.15, DASH="#7d6d75",
                  BAR="#e6dfe2", FOOT="#efeaec", SHELL_INK="#30262b", SHELL_DIM="#55474e", SHELL_WELL="#d5cbd0", SHELL_EDGE="#a99da3"),
    "night": dict(GLOW=2.4, DECK=("#0f0c0e", "#171215", "#080607"), CARD="#1d181b", EDGE="#000000", ACC="#ff8cc6", ACC_T="#ff9fd0", INK="#f1e9ed",
                  LABEL="#dacbd2", DIM="#aa98a1", WELL="#080607", WELL_EDGE="#000000", TRACK="#41333b", BODY="#271f24", BTN=("#2d252a", "#1b1619"),
                  BTN_INK="#dacbd2", ON_INK="#1a1016", GROUND="#120e10", RULE="#060405", SHADE=0.55, DASH="#7f6d77",
                  BAR="#181316", FOOT="#110d0f", SHELL_INK="#dfd3d9", SHELL_DIM="#ab9ba3", SHELL_WELL="#080607", SHELL_EDGE="#000000"),
}
WORDS = {
    "en": dict(name="Fluctus volume shaper", where="(Insert 3 · Strip 6 · Chords)", preset="Default", status="Point at a control to see what it does",
               latency="No latency", out="OUT", tabs=("Factory", "Mine"), groups=("PUMP", "GATE", "MOTION"),
               lib=("Pump", "Pump soft", "Gate", "Trance", "Swell", "Fade out", "Stutter", "Wave"), my="My shape", save="Save shape", none="No shapes of your own yet",
               point="POINT", level="LEVEL", at="AT", seg="SEGMENT", ten="TENSION", nopoint="No point: the level stays full",
               title="LEVEL OVER TWO CYCLES", before="Before", after="After", grid="GRID", off="Off", beat="Beat", start="Start",
               depth="DEPTH", smooth="SMOOTHING", cycle="CYCLE", bar="1 bar", atbpm="{} ms at {} BPM", trig="TRIGGER", trigs=("Sync", "Notes", "Audio"),
               sens="SENSITIVITY", dotted="D", own="Its own input", offset="OFFSET", output="OUTPUT", idle="Depth is 0 %: the sound passes untouched"),
    "es": dict(name="Fluctus modelador de volumen", where="(Inserto 3 · Canal 6 · Acordes)", preset="Predeterminado",
               status="Señala un control para ver qué hace", latency="Sin latencia", out="SAL", tabs=("Fábrica", "Mías"),
               groups=("BOMBEO", "CORTE", "MOVIMIENTO"), lib=("Bombeo", "Bombeo suave", "Corte", "Trance", "Crescendo", "Desvanecer", "Tartamudeo", "Onda"),
               my="Mi forma", save="Guardar forma", none="Aún no tienes formas propias", point="PUNTO", level="NIVEL", at="EN", seg="TRAMO", ten="TENSIÓN",
               nopoint="Sin puntos: el nivel queda pleno", title="NIVEL EN DOS CICLOS", before="Antes", after="Después", grid="REJILLA", off="No",
               beat="Pulso", start="Inicio", depth="PROFUNDIDAD", smooth="SUAVIZADO", cycle="CICLO", bar="1 compás", atbpm="{} ms a {} BPM", trig="DISPARO",
               trigs=("Tempo", "Notas", "Audio"), sens="SENSIBILIDAD", dotted="P", own="Su propia entrada", offset="DESFASE", output="SALIDA",
               idle="Profundidad en 0 %: el sonido pasa intacto"),
}
# `fluctus_shapes::FACTORY`: place, level, tension, shape
FACTORY = (((0, 0, -.6, 0), (.5, 1, 0, 2)), ((0, .3, -.3, 0), (.65, 1, 0, 2)), ((0, 1, 0, 2), (.5, 0, 0, 2)),
           tuple((x, 1 - i % 2, 0, 2) for i, x in enumerate((0, .1875, .25, .375, .5, .6875, .75, .875))),
           ((0, 0, .5, 0), (.9375, 1, 0, 2)), ((0, 1, -.5, 0), (.9375, 0, 0, 2)), tuple((i / 16, 1 - i % 2, 0, 2) for i in range(7)),
           ((0, 0, 0, 1), (.5, 1, 0, 1)))
MINE = (((0, 1, .4, 0), (.375, .1, 0, 2), (.5, 1, .4, 0), (.875, .1, 0, 2)),
        ((0, .05, -.45, 0), (.25, .75, 0, 2), (.375, .2, -.45, 0), (.625, 1, 0, 2)), ((0, .2, 0, 3), (.75, 1, 0, 2)))
DIVS = {5: ("1/2", 2), 3: ("1/1", 4), 8: ("1/4", 1), 11: ("1/8", .5), 14: ("1/16", .25), 1: ("4/1", 16), 6: ("1/4D", 1.5)}
LENGTHS = (14, 11, 8, 5, 3)
GRIDS = (0, 1, .5, .25, .125, 1 / 3, 1 / 6)
T = W = P = None
BASE = dict(points=((0, 0, -.6, 0), (.25, .8, .6, 0), (.5, 1, 0, 2)), sel=0, depth=.9, smooth=2.0, div=8, offset=0., out=1.0, trigger=0, thresh=-24.0,
            side="", bpm=124, grid=4, tool=0, mine=False, user=2, stroke=None, now=1.48, sound=True)


class Th(dict):
    __getattr__ = dict.__getitem__


def use(theme, lang="en", **st):
    global T, W, P
    T, W, P = Th(THEMES[theme]), Th(WORDS[lang]), Th({**BASE, **st})


# ------------------------------------------------------------------ the unit's own law
def bend(u, t):
    if t == 0:
        return u
    p = 1 + 7 * abs(t)
    return u ** p if t > 0 else 1 - (1 - u) ** p


def shape_at(k, t, u):
    """`automation::Shape::at`."""
    n = 2 * (1 + round(abs(t) * 7))
    if k == 0:
        return bend(u, t)
    if k == 1:
        return .5 * bend(2 * u, abs(t)) if u < .5 else 1 - .5 * bend(2 - 2 * u, abs(t))
    if k == 2:
        return 0
    if k == 3:
        return min(1, math.floor(u * n) / (n - 1))
    if k == 4:
        return 0 if (u * n / 2) % 1 < .5 else 1
    return .5 - .5 * math.cos(math.tau * u * (n // 2))


def curve(pts, ph):
    """`fluctus::Curve::at`."""
    if not pts:
        return 1.
    p = sorted(pts, key=lambda q: q[0])
    i = sum(q[0] <= ph for q in p)
    a, b = p[i - 1], p[i % len(p)]
    x0, x1 = a[0] - (1 if i == 0 else 0), b[0] + (1 if i == len(p) else 0)
    u = min(1, max(0, (ph - x0) / (x1 - x0))) if x1 > x0 else 0
    return max(0, min(1, a[1] + (b[1] - a[1]) * shape_at(a[3], a[2], u)))


COLS = 192


def cycle_ms():
    return DIVS[P.div][1] * 60000 / P.bpm


def heard():
    """The level the unit gives, a value a column of one cycle: `1 - depth (1 - curve)`, glided by
    Smoothing (run once before, so it starts as a cycle does)."""
    per = 24
    dt = cycle_ms() / COLS / per
    k = 1 if P.smooth <= 0 else 1 - math.exp(-dt / P.smooth)
    lv, out = 1., []
    for _ in range(2):
        out = []
        for c in range(COLS):
            for j in range(per):
                lv += (1 - P.depth * (1 - curve(P.points, (c + (j + .5) / per) / COLS)) - lv) * k
            out.append(lv)
    return out


def sound():
    """What the analyser's columns hold while a strummed chord plays: the input's peak per column."""
    rnd = random.Random(4)
    out = []
    v = .8
    for c in range(COLS):
        u = c / COLS
        e = .74 + .26 * math.exp(-u * 7) + (.16 * math.exp(-(u - .5) * 9) if u >= .5 else 0)
        v += (rnd.uniform(.86, 1.0) - v) * .55
        out.append(min(1, e * v))
    m = max(out)
    return [q / m for q in out]


def note_at(u):
    """`fluctus_editor::note_at`: a place in the cycle as a note value from its start."""
    beats = u * DIVS[P.div][1]
    if beats == 0:
        return "0"
    for d in (1, 2, 4, 8, 16, 32, 64, 3, 6, 12, 24, 48):
        n = beats / 4 * d
        if abs(n - round(n)) < 1e-4:
            return f"{round(n)}/{d}" if d > 1 else f"{round(n)}/1"
    return f"{u * 100:.0f} %"


# ------------------------------------------------------------------ parts
def cap(s, x, y, t, size=11.5, ink=None, track=0.12, anchor="middle"):
    s.text(x + (track * size / 2 if anchor == "middle" else 0), y, t, size, ink or T.LABEL, SANS, 600, anchor, track=track)


def cloth(s):
    """Speaker cloth: one thread over, one under, each lit along its back."""
    a, hi, lo = T.DECK
    q, i = 4, s.uid("wv")
    warp = s.lin([(0, lo), (0.5, hi), (1, lo)], 0, 0, 1, 0)
    weft = s.lin([(0, lo), (0.45, mix(a, hi, .55)), (1, lo)], 0, 0, 0, 1)
    c = f'<rect width="{2 * q}" height="{2 * q}" fill="{lo}"/>'
    for x, y in ((0, 0), (q, q)):
        c += f'<rect x="{x + .3}" y="{y}" width="{q - .6}" height="{q}" rx="1" fill="{warp}"/>'
    for x, y in ((q, 0), (0, q)):
        c += f'<rect x="{x}" y="{y + .3}" width="{q}" height="{q - .6}" rx="1" fill="{weft}"/>'
    s.defs.append(f'<pattern id="{i}" width="{2 * q}" height="{2 * q}" patternUnits="userSpaceOnUse">{c}</pattern>')
    return f"url(#{i})"


def card(s, x, y, w, h):
    dark = T.SHADE > 0.2
    s.rect(x, y + 2, w, h, 7, fill="#000000", op=T.SHADE, filt=s.shadow(1.5, 2.5, 0.5))
    s.rect(x, y, w, h, 7, fill=s.lin([(0, mix(T.CARD, "#ffffff", 0.055)), (0.25, T.CARD), (1, mix(T.CARD, "#000000", 0.13 if dark else 0.04))]), stroke=T.EDGE, sw=1)
    s.line(x + 7, y + 1.2, x + w - 7, y + 1.2, "#ffffff", 1, op=0.12 if dark else 0.9)


def well(s, x, y, w, value, unit="", size=13, h=22, dim=False):
    s.rect(x, y, w, h, 3.5, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, y + h + 0.6, x + w - 4, y + h + 0.6, "#ffffff", 1, op=0.09 if T.SHADE > 0.2 else 0.8)
    us = 11 if size < 17 else 13
    vw, uw = tw(value, size, MONO, 500), tw(unit, us, SANS, 500) + 3 if unit else 0
    x0 = x + (w - vw - uw) / 2
    s.text(x0, y + h / 2 + size * 0.35, value, size, T.DIM if dim else T.INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 3, y + h / 2 + size * 0.35, unit, us, T.DIM, SANS, 500)


def keys(s, x, y, w, h, words, on, size=11.5, glass=False, widths=None):
    """One key of several: a sunk rail, the chosen one lit."""
    rail, edge = ("#0b0709", "#3a2b33") if glass else (T.GROUND, T.WELL_EDGE)
    s.rect(x, y, w, h, 4.5, fill=rail, stroke=edge, sw=1)
    s.line(x + 5, y + h + 0.6, x + w - 5, y + h + 0.6, "#ffffff", 1, op=0.09 if T.SHADE > 0.2 or glass else 0.8)
    ws = widths or [w / len(words)] * len(words)
    xx = x
    for i, (t, kw) in enumerate(zip(words, ws)):
        lit = i == on
        c = PINK if glass else T.ACC
        if lit:
            if T.GLOW:
                s.rect(xx + 2, y + 2, kw - 4, h - 4, 3, fill=c, op=0.35, filt=bloom(s, 3))
            s.rect(xx + 2, y + 2, kw - 4, h - 4, 3, fill=s.lin([(0, mix(c, "#ffffff", 0.16 if T.SHADE > 0.2 or glass else 0.05)), (1, mix(c, "#000000", 0.08))]))
            s.line(xx + 5, y + 3.2, xx + kw - 5, y + 3.2, "#ffffff", 1, op=0.45)
        elif i and i - 1 != on:
            s.line(xx, y + 6, xx, y + h - 6, "#ffffff" if T.SHADE > 0.2 or glass else "#000000", 1, op=0.10, cap="butt")
        ink = ("#1a1016" if glass else T.ON_INK) if lit else (G_LABEL if glass else T.LABEL)
        if callable(t):
            t(s, xx + kw / 2, y + h / 2, ink)
        else:
            s.text(xx + kw / 2, y + h / 2 + size * 0.36, t, size, ink, SANS, 600 if lit else 500, "middle")
        xx += kw


def ring(s, cx, cy, r, v, base=0.0, big=False):
    """The ring knob: the value a ring of light round a dark satin cap with one white dot."""
    g = 8 if big else 6
    sw = 5 if big else 3.6
    s.path(arc(cx, cy, r + g, ang(0), ang(1)), stroke=T.TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - base) > 1e-3:
        d = arc(cx, cy, r + g, ang(min(v, base)), ang(max(v, base)))
        if T.GLOW:
            s.path(d, stroke=T.ACC, sw=sw + 3, op=0.45, filt=bloom(s, 3.5), extra=' stroke-linecap="round"')
        s.path(d, stroke=T.ACC, sw=sw, extra=' stroke-linecap="round"')
    if base:  # its rest
        s.line(*pt(cx, cy, r + g + sw / 2 + 2, ang(base)), *pt(cx, cy, r + g + sw / 2 + 5, ang(base)), T.DIM, 1.4)
    b = T.BODY
    s.circle(cx, cy + 2, r, fill="#000000", op=0.6, filt=s.shadow(r * 0.06 + 1, r * 0.08 + 1.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(b, "#ffffff", 0.30)), (0.5, mix(b, "#ffffff", 0.05)), (1, mix(b, "#000000", 0.55))]))
    s.circle(cx, cy, r - 0.5, stroke="#000000", sw=1, op=0.75)
    s.circle(cx, cy, r * 0.86, fill=s.lin([(0, mix(b, "#ffffff", 0.16)), (1, mix(b, "#000000", 0.28))]))
    s.circle(cx, cy, r * 0.86, stroke=s.lin([(0, "#ffffff", 0.30), (0.4, "#ffffff", 0.03), (1, "#ffffff", 0)]), sw=1)
    s.circle(cx, cy, r * 0.80, fill=s.rad([(0, mix(b, "#ffffff", 0.13)), (1, mix(b, "#ffffff", 0.0))], cx=0.45, cy=0.2, r=0.85))
    x, y = pt(cx, cy, r * 0.60, ang(v))
    s.circle(x, y + 0.8, max(3, r * 0.105), fill="#000000", op=0.55)
    s.circle(x, y, max(2.8, r * 0.10), fill="#ffffff")


def seg_glyph(kind):
    def draw(s, cx, cy, ink):
        a, b, u, d = cx - 8, cx + 8, cy - 6, cy + 6
        if kind == 0:
            s.path(f"M{a},{d} C{a + 2},{u + 2} {a + 7},{u} {b},{u}", stroke=ink, sw=1.6)
        elif kind == 1:
            s.path(f"M{a},{d} C{cx + 2},{d} {cx - 2},{u} {b},{u}", stroke=ink, sw=1.6)
        elif kind == 5:
            s.poly([(a + i * 16 / 30, cy - math.sin(math.tau * i / 30) * 5.5) for i in range(31)], stroke=ink, sw=1.6)
        else:
            p = {2: ((a, d), (cx, d), (cx, u), (b, u)), 3: ((a, d), (a + 4, d), (a + 4, d - 4), (a + 8, d - 4), (a + 8, d - 8), (a + 12, d - 8), (a + 12, u), (b, u)),
                 4: ((a, d), (a + 3, d), (a + 3, u), (a + 7, u), (a + 7, d), (a + 10, d), (a + 10, u), (a + 14, u), (a + 14, d), (b, d))}[kind]
            s.poly(p, stroke=ink, sw=1.6, join="miter")
    return draw


def tool_glyph(kind):
    def draw(s, cx, cy, ink):
        at = lambda x, y: (cx + x, cy + y)  # noqa: E731
        if kind == 0:
            s.poly([at(-3.5, -6.5), at(-3.5, 5), at(-.8, 2.6), at(1.4, 6.8), at(3.4, 5.8), at(1.3, 1.8), at(4.8, 1.5)], fill=ink, closed=True)
        elif kind == 1:
            s.line(*at(-2.4, 2.4), *at(4.4, -4.4), ink, 3.2, cap="butt")
            s.poly([at(-3.8, 1.6), at(-1.6, 3.8), at(-5.8, 5.8)], fill=ink, closed=True)
        elif kind == 2:
            s.line(*at(-5.5, 4.5), *at(5.5, -4.5), ink, 1.5)
            s.circle(*at(-5.5, 4.5), 2.2, fill=ink)
            s.circle(*at(5.5, -4.5), 2.2, fill=ink)
        else:
            s.rect(cx - 6, cy - 6, 12, 12, 2.4, stroke=ink, sw=1.4)
            for d in (-2.8, 0, 2.8):
                s.circle(cx + d, cy + d, 1.2, fill=ink)
    return draw


# ------------------------------------------------------------------ the library
def polyline(pts, x0, x1, y0, y1, n=120):
    """A shape's line in a box: `n` steps, its jumps upright."""
    out, last = [], None
    for i in range(n + 1):
        u = i / n
        v = curve(pts, min(u, .9999))
        x, y = x0 + (x1 - x0) * u, y1 - (y1 - y0) * v
        if last is not None and abs(y - last) > (y1 - y0) * .3:
            out.append((x, last))
        out.append((x, y))
        last = y
    return out


def tile(s, x, y, w, h, pts, name, on):
    """A shape: its picture on glass, its name under it on the card."""
    ph = h - 17
    if on:
        s.rect(x - 2.5, y - 2.5, w + 5, ph + 5, 6, fill=T.ACC, op=0.30)
    s.rect(x, y, w, ph, 4, fill=s.lin([(0, GL_T), (1, GL_B)]), stroke=T.ACC if on else T.EDGE if T.SHADE > 0.2 else "#6d5f66", sw=1.6 if on else 1)
    gx0, gx1, gy0, gy1 = x + 6, x + w - 6, y + 7, y + ph - 6
    for k in (1, 2, 3):
        s.line(gx0 + (gx1 - gx0) * k / 4, gy0, gx0 + (gx1 - gx0) * k / 4, gy1, GRID, 1, cap="butt")
    p = polyline(pts, gx0, gx1, gy0, gy1)
    s.poly(p + [(gx1, gy1), (gx0, gy1)], fill=s.lin([(0, PINK, 0.50), (1, PINK, 0.08)]), closed=True)
    s.poly(p, stroke=PINK if on else "#efb7d1", sw=1.6)
    s.text(x + w / 2, y + h - 3, name, 11, T.INK if on else T.LABEL, SANS, 600 if on else 500, "middle")


def library(s, x, y, w, h):
    keys(s, x, y, w, 26, W.tabs, 1 if P.mine else 0)
    tw0, th, gx = (w - 10) / 2, 56, 10
    if P.mine:
        yy = y + 40
        for i, pts in enumerate(MINE[:P.user]):
            tile(s, x + (i % 2) * (tw0 + gx), yy + (i // 2) * (th + 8), tw0, th, pts, W.my + (f" {i + 1}" if i else ""), pts == P.points)
        if not P.user:
            s.text(x + w / 2, y + 120, W.none, 11, T.DIM, SANS, 500, "middle")
    else:
        yy = y + 45
        for g, idx in zip(W.groups, ((0, 1), (2, 3), (4, 5, 6, 7))):
            s.text(x, yy, g, 11, T.DIM, SANS, 600, track=0.12)
            yy += 7
            for j, i in enumerate(idx):
                tile(s, x + (j % 2) * (tw0 + gx), yy + (j // 2) * (th + 5), tw0, th, FACTORY[i], W.lib[i], FACTORY[i] == P.points)
            yy += (len(idx) + 1) // 2 * (th + 5) + 14
    fy = y + h - 28
    s.rect(x, fy + 1.5, w, 28, 4.5, fill="#000000", op=0.30 if T.SHADE > 0.2 else 0.15)
    s.rect(x, fy, w, 28, 4.5, fill=s.lin([(0, T.BTN[0]), (1, T.BTN[1])]), stroke=T.WELL_EDGE, sw=1)
    s.line(x + 5, fy + 1.3, x + w - 5, fy + 1.3, "#ffffff", 1, op=0.14 if T.SHADE > 0.2 else 0.9)
    ww = tw(W.save, 11.5, SANS, 600)
    x0 = x + (w - ww - 18) / 2
    s.line(x0, fy + 14, x0 + 9, fy + 14, T.ACC_T, 2, cap="butt")
    s.line(x0 + 4.5, fy + 9.5, x0 + 4.5, fy + 18.5, T.ACC_T, 2, cap="butt")
    s.text(x0 + 18, fy + 18.2, W.save, 11.5, T.BTN_INK, SANS, 600)


# ------------------------------------------------------------------ the chosen point's strip
def disc(s, x, y, r, n, edge):
    s.circle(x, y, r, fill="#ffffff", stroke=edge, sw=2.2)
    s.text(x, y + 4, str(n), 11, "#1a1016", SANS, 600, "middle")


def strip(s, x, y, w):
    s.rect(x, y, w, 34, 5, fill=T.GROUND, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 6, y + 34.8, x + w - 6, y + 34.8, "#ffffff", 1, op=0.08 if T.SHADE > 0.2 else 0.8)
    by, wy = y + 21, y + 6
    xx = x + 14
    if not P.points:
        s.text(xx, by, W.nopoint, 11.5, T.LABEL, SANS, 500)
        return

    def word(t, q, ink=None):
        s.text(q, by, t, 11, ink or T.LABEL, SANS, 600, track=0.08)
        return q + tw(t, 11, SANS, 600, 0.08)
    order = sorted(range(len(P.points)), key=lambda i: P.points[i][0])
    q = P.points[P.sel]
    xx = word(W.point, xx) + 17
    disc(s, xx, y + 17, 9, order.index(P.sel) + 1, T.ACC)
    xx = word(W.level, xx + 24) + 8
    well(s, xx, wy, 58, f"{q[1] * 100:.0f}", "%", 12.5)
    xx = word(W.at, xx + 58 + 14) + 8
    well(s, xx, wy, 54, note_at(q[0]), "", 12.5)
    left = xx + 54
    # the segment that starts at it, from the right end
    hold = q[3] == 2
    v = f"{'+' if q[2] > .004 else chr(0x2212) if q[2] < -.004 else ''}{abs(q[2]):.2f}"
    xx = x + w - 6 - 62
    well(s, xx, wy, 62, v, "", 12.5, dim=hold)
    xx -= 8 + tw(W.ten, 11, SANS, 600, 0.08)
    word(W.ten, xx, T.DIM if hold else None)
    xx -= 16 + 192
    keys(s, xx, wy, 192, 22, [seg_glyph(i) for i in range(6)], q[3])
    xx -= 10 + tw(W.seg, 11, SANS, 600, 0.08)
    word(W.seg, xx)
    m = (left + xx) / 2
    s.line(m, y + 8, m, y + 26, T.DIM, 1, op=0.45, cap="butt")
    if xx - left < 12:
        print("  strip overrun", round(xx - left, 1))


# ------------------------------------------------------------------ the glass
GX, GY, GW, GH = 210, 90, 762, 338
PX0, PX1, TOP, BOT = 266, 958, 138, 400


def given(X, Y):
    """The level the unit gives over the two cycles: the shape through Depth and Smoothing. A step
    four times finer than the pixels, so a jump that Smoothing rounds is seen round."""
    n, lv = 1600, 1.
    k = 1 if P.smooth <= 0 else 1 - math.exp(-cycle_ms() / n / P.smooth)
    for _ in range(3):
        out, last = [], lv
        for i in range(n):
            lv += (1 - P.depth * (1 - curve(P.points, (i + .5) / n)) - lv) * k
            if k > .6 and abs(lv - last) > .1:  # with no Smoothing a jump stays upright
                out.append((i / n, last))
                out.append((i / n, lv))
            out.append(((i + .5) / n, lv))
            last = lv
    return [(X(0), Y(out[-1][1]))] + [(X(u + c), Y(v)) for c in (0, 1) for u, v in out] + [(X(2), Y(out[-1][1]))]


def glass(s):
    s.rect(GX - 1, GY - 1, GW + 2, GH + 2, 6, fill="#000000")
    s.rect(GX, GY, GW, GH, 5, fill=s.lin([(0, GL_T), (1, GL_B)]))
    s.line(GX + 6, GY + GH + 1.4, GX + GW - 6, GY + GH + 1.4, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.9)
    X = lambda u: PX0 + (PX1 - PX0) * u / 2  # noqa: E731
    Y = lambda v: BOT - (BOT - TOP) * v  # noqa: E731
    cb = DIVS[P.div][1]
    steps = round(cb / GRIDS[P.grid]) if GRIDS[P.grid] else 0
    n = steps if 0 < steps <= 32 else 16
    for i in range(2 * max(1, n) + 1):
        u = i / max(1, n)
        major = abs(u - round(u)) < 1e-6
        s.line(X(u), TOP, X(u), BOT, GRID_HI if major else GRID, 1.2 if major else 1, cap="butt")
    for q in range(5):  # the ruler's ticks, under the points
        s.line(X(q / 2), BOT + 2, X(q / 2), BOT + 5, G_DIM, 1, cap="butt")
    floor = 1 - P.depth
    for v in (0, .5, 1):
        s.line(PX0, Y(v), PX1, Y(v), GRID_HI if v != .5 else GRID, 1, cap="butt")
        if v == 1 and floor > .94 or v == .5 and .44 < floor < .56 or v == 0 and 0 < floor < .06:
            continue
        s.text(PX0 - 16, Y(v) + 4, f"{v * 100:.0f} %", 11, G_DIM, MONO, 400, "end")

    # ---- the sound: what is left, on the curve's own floor; what is taken away above it
    lv = heard()
    be = sound() if P.sound else None
    data_open(s)
    s.open(clip=s.clip(f'<rect x="{PX0}" y="{TOP - 4}" width="{PX1 - PX0}" height="{BOT - TOP + 4}"/>'))
    if be:
        for cyc in (0, 1):
            xs = [X(cyc + (c + .5) / COLS) for c in range(COLS)]
            xs[0], xs[-1] = X(cyc), X(cyc + 1)
            top = [(q, Y(v)) for q, v in zip(xs, be)]
            left = [(q, Y(v * g)) for q, v, g in zip(xs, be, lv)]
            s.poly(top + left[::-1], closed=True, fill=TAKEN, op=0.30)
            s.poly(top, stroke="#a8979f", sw=1, op=0.75)
            s.poly(left + [(xs[-1], BOT), (xs[0], BOT)], closed=True,
                   fill=s.lin([(0, PINK, 0.62), (1, PINK, 0.16)], 0, TOP, 0, BOT, units="userSpaceOnUse"))
    s.close()
    # the least Depth lets through
    if 0 < P.depth and floor > .001:
        s.line(PX0, Y(floor), PX1, Y(floor), PINK, 1, op=0.65, dash="2 4", cap="butt")
    # ---- the curve
    line = polyline(P.points, X(0), X(1), Y(1), Y(0), 240)
    two = [(q + X(1) - X(0), v) for q, v in line]
    whole = line + two
    # the shape as it is drawn, fine; the level the unit gives with it, bold
    bold = given(X, Y)
    s.poly(whole, stroke=PINK, sw=1.3, op=0.70)
    if T.GLOW:
        s.raw(f'<g filter="{bloom(s, T.GLOW)}" opacity="0.7">')
        s.poly(bold, stroke=PINK, sw=3.6)
        s.raw("</g>")
    s.poly(bold, stroke="#120d10", sw=5, op=0.55)
    s.poly(bold, stroke=PINK, sw=2.6)
    if P.stroke:
        a, b = P.stroke
        s.line(X(a[0]), Y(a[1]), X(b[0]), Y(b[1]), CYAN, 2, dash="5 4", cap="butt")
        for q in (a, b):
            s.circle(X(q[0]), Y(q[1]), 4, fill=CYAN)
    order = sorted(range(len(P.points)), key=lambda i: P.points[i][0])
    for cyc in (1, 0):
        for i, q in enumerate(P.points):
            x, y = X(q[0] + cyc), Y(q[1])
            if i == P.sel and cyc == 0:
                s.circle(x, y, 12, fill=PINK, op=0.30)
                disc(s, x, y, 9, order.index(i) + 1, PINK)
            elif cyc == 0:
                s.circle(x, y, 5, fill=PINK, stroke="#120d10", sw=1.4)
            else:
                s.circle(x, y, 6.4 if i == P.sel else 4.2, fill=GL_B, stroke=PINK, sw=2 if i == P.sel else 1.6)
    # where the unit is, at the level it gives now
    if P.now is not None:
        c = P.now
        s.line(X(c), TOP - 6, X(c), BOT, CYAN, 1.4, cap="butt")
        s.poly([(X(c) - 5, TOP - 10), (X(c) + 5, TOP - 10), (X(c), TOP - 4)], fill=CYAN, closed=True)
        g = lv[min(COLS - 1, int(c % 1 * COLS))]
        s.circle(X(c), Y(g), 5, fill=CYAN, stroke="#120d10", sw=1.4)
    close(s)
    if P.depth > 0 and .001 < floor < .999:
        s.poly([(PX0 - 9, Y(floor) - 4), (PX0 - 3, Y(floor)), (PX0 - 9, Y(floor) + 4)], fill=PINK, closed=True)
        s.text(PX0 - 16, Y(floor) + 4, f"{floor * 100:.0f} %", 11, PINK, MONO, 500, "end")

    # ---- the time, and where the song's beat falls on it
    for q in range(5):
        u = q / 2
        s.text(X(u), BOT + 20, note_at(u), 11, G_DIM, MONO, 400, "middle")
    b0 = P.offset % 1
    if b0 > 1e-6:  # with no Offset the beat is the start of the cycle: nothing to say
        for cyc in (0, 1):
            x = X(b0 + cyc)
            s.poly([(x - 5, BOT + 1), (x + 5, BOT + 1), (x, BOT - 7)], fill=G_INK, stroke="#120d10", sw=1, closed=True)
        name = W.beat if P.trigger == 0 else W.start
        x, tick = X(b0), X(round(b0 * 2) / 2)
        need = tw(name, 11, SANS, 600) / 2 + 24  # its word, clear of the ruler's
        if abs(x - tick) < need:
            x = tick + need if x >= tick else tick - need
        s.text(x, BOT + 20, name, 11, G_INK, SANS, 600, "middle")

    # ---- the title row
    ty = GY + 21
    if P.depth > 0:
        s.text(GX + 12, ty, W.title, 11, G_DIM, SANS, 600, track=0.06)
    else:  # nothing is shaped: the row gives its place to the reason
        s.text(GX + 12, ty, W.idle, 11.5, G_INK, SANS, 600)
    if P.depth > 0:
        lx = GX + 12 + tw(W.title, 11, SANS, 600, 0.06) + 18
        for t, k in ((W.before, 0), (W.after, 1)):
            s.rect(lx, ty - 9.5, 12, 10.5, 1, fill=PINK if k else TAKEN, op=0.6)
            s.line(lx, ty - 9.5, lx + 12, ty - 9.5, PINK if k else "#c4b3bb", 1.6, cap="butt")
            s.text(lx + 17, ty, t, 11.5, G_LABEL, SANS, 500)
            lx += 17 + tw(t, 11.5, SANS, 500) + 12
    gw = [36, 34, 34, 38, 38, 42, 48]
    kx = GX + GW - 12 - sum(gw)
    keys(s, kx, GY + 6, sum(gw), 22, (W.off, "1/4", "1/8", "1/16", "1/32", "1/8T", "1/16T"), P.grid, 11, glass=True, widths=gw)
    s.text(kx - 9, ty, W.grid, 11, G_DIM, SANS, 600, "end", track=0.06)
    tx = kx - 9 - tw(W.grid, 11, SANS, 600, 0.06) - 14 - 112
    keys(s, tx, GY + 6, 112, 22, [tool_glyph(i) for i in range(4)], P.tool, glass=True)
    if P.depth > 0 and lx > tx:
        print("  title row overrun", round(lx - tx, 1))
    s.rect(GX, GY, GW, 30, 5, fill=s.lin([(0, "#ffffff", 0.05), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ the controls
CY, NAME, AX, WY = 444, 466, 520, 574


def controls(s):
    for x, w in ((16, 330), (354, 446), (808, 176)):
        card(s, x, CY, w, 160)
    cap(s, 112, NAME, W.depth, 13, track=0.16)
    ring(s, 112, AX, 37, P.depth, big=True)
    well(s, 112 - 46, WY, 92, f"{P.depth * 100:.0f}", "%", 14)
    cap(s, 260, NAME, W.smooth)
    ring(s, 260, AX, 27, P.smooth / 50)
    well(s, 260 - 36, WY, 72, f"{P.smooth:.1f}", "ms")
    # the cycle and what starts it
    x, w = 370, 286
    s.text(x, NAME, W.cycle, 11.5, T.LABEL, SANS, 600, track=0.12)
    word = DIVS[P.div][0].replace("D", W.dotted)
    said = W.atbpm.format(f"{cycle_ms():.0f}", P.bpm)
    s.text(x + w, NAME, said if P.div in LENGTHS else f"{word} · {said}", 11, T.DIM, SANS, 500, "end")
    keys(s, x, NAME + 9, w, 28, ("1/16", "1/8", "1/4", "1/2", W.bar), LENGTHS.index(P.div) if P.div in LENGTHS else -1, widths=(51, 51, 51, 51, 82))
    audio = P.trigger == 2
    s.text(x, 526, W.trig, 11.5, T.LABEL, SANS, 600, track=0.12)
    keys(s, x, 535, 192, 28, W.trigs, P.trigger)
    s.text(x + w, 526, W.sens, 11.5, T.LABEL if audio else T.DIM, SANS, 600, "end", track=0.06)
    well(s, x + w - 82, 535, 82, f"\u2212{-P.thresh:.1f}", "dB", h=28, dim=not audio)
    # where Audio listens; dim with the sensitivity in the other two
    s.rect(x, WY - 2, w, 24, 4, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, WY + 22.6, x + w - 4, WY + 22.6, "#ffffff", 1, op=0.09 if T.SHADE > 0.2 else 0.8)
    s.text(x + 12, WY + 14.2, P.side or W.own, 12, T.INK if audio else T.DIM, SANS, 500)
    vx = x + w - 15
    s.poly([(vx - 5, WY + 8), (vx, WY + 13), (vx + 5, WY + 8)], stroke=T.LABEL if audio else T.DIM, sw=1.6)
    cap(s, 728, NAME, W.offset)
    ring(s, 728, AX, 27, P.offset)
    well(s, 728 - 36, WY, 72, f"{P.offset * 100:.0f}", "%")
    cap(s, 896, NAME, W.output)
    ring(s, 896, AX, 27, .5 + P.out / 48, .5)
    sg = "+" if P.out > .05 else "\u2212" if P.out < -.05 else ""
    well(s, 896 - 36, WY, 72, f"{sg}{abs(P.out):.1f}", "dB")


def board(theme="slate", lang="en", **st):
    use(theme, lang, **st)
    dark = T.SHADE > 0.2
    s = Svg(1000, 640, T.DECK[0])
    s.rect(0, 0, 1000, 640, fill=cloth(s))
    s.rect(0, 28, 1000, 588, fill=s.lin([(0, "#ffffff", 0.03 if dark else 0.2), (1, "#000000", 0.22 if dark else 0.04)]))
    card(s, 16, 40, 968, 396)
    library(s, 28, 50, 170, 378)
    strip(s, 210, 50, 762)
    glass(s)
    controls(s)
    shell(s, name=W.name, where=W.where, preset=W.preset, status=W.status, latency=W.latency, ink=T.SHELL_INK, dim=T.SHELL_DIM, acc=T.ACC, caps=False,
          bar=s.lin([(0, mix(T.BAR, "#ffffff", 0.10 if dark else 0.5)), (1, T.BAR)]), foot=T.FOOT, well=T.SHELL_WELL, edge=T.SHELL_EDGE,
          badge=(s.lin([(0, "#ffb0d8"), (1, "#f07fb8")]), "#24101b", "#8d3f68") if dark else (s.lin([(0, "#cf3f89"), (1, "#a8246a")]), "#ffffff", "#7a1449"),
          out=(W.out, "#5fd08a" if dark else "#1f8a4c", T.SHELL_EDGE))
    return s


def pairs(theme):
    use(theme)
    c = mix(T.CARD, "#ffffff", 0.055)
    return [("label / card", T.LABEL, c, 4.5), ("dim / card", T.DIM, c, 4.5), ("label / rail", T.LABEL, T.GROUND, 4.5), ("dim / rail", T.DIM, T.GROUND, 4.5),
            ("value / well", T.INK, T.WELL, 4.5), ("unit / well", T.DIM, T.WELL, 4.5), ("lit key", T.ON_INK, mix(T.ACC, "#ffffff", .16 if T.SHADE > .2 else .05), 4.5),
            ("save / key", T.BTN_INK, T.BTN[0], 4.5), ("save sign / key", T.ACC_T, T.BTN[0], 3), ("arc / card", T.ACC, c, 3), ("arc / track", T.ACC, T.TRACK, 3 if theme != "paper" else 2.6),
            ("glass words", G_DIM, GL_T, 4.5), ("curve / glass", PINK, GL_T, 3), ("curve / its sound", PINK, mix(GL_T, PINK, .5), 2), ("before / glass", "#a8979f", GL_T, 3),
            ("head / glass", CYAN, GL_T, 3), ("chosen tile / card", T.ACC, c, 3), ("shell", T.SHELL_INK, T.BAR, 4.5), ("shell place", T.SHELL_DIM, T.BAR, 4.5)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"), "paper-es": ("paper", "es"),
          "audio": ("slate", "en")}
AUDIO = dict(points=MINE[1], sel=2, mine=True, user=3, trigger=2, side="Strip 1 · Kick", thresh=-18.0, div=5, offset=.25, depth=.7, smooth=12.0, out=0.0,
             tool=2, stroke=((.625, 1.0), (.95, .45)), grid=2, now=.3)


def before_after():
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"fluctus-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"fluctus-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    big = lambda im: im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)  # noqa: E731
    for n, i, o, b in (("The editor", 0, (252, 60, 1224, 530), (258, 60, 1220, 540)), ("The library", 1, (24, 58, 246, 530), (30, 58, 252, 540)),
                       ("The controls", 1, (14, 544, 1236, 758), (16, 552, 1234, 758))):
        k = min(1250 / (o[2] - o[0]), 1250 / (b[2] - b[0]), 1.6)
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Fluctus: today's code and the new board", rows, OUT / "fluctus-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(AUDIO if n == "audio" else {}))
        print(n, save(s, f"fluctus-{n}"))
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
