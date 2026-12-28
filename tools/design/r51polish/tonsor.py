"""Tonsor — round 51, the polish pass (1000 x 640, the approved «Navaja» deepened).

What is new, and the data each part needs (all of it already in the face or published):

* **The wave is a wave.** `Wave` keeps the highest and the lowest of every 64 samples, in and
  out; today both are clamped at zero, so the trace falls to the centre at each turn. Drawn as
  they are, with the body filled to the centre, the picture is the sound: orange is what leaves,
  red the tops the blade took. A scope's grid says 50 ms a division (`SAMPLE_RATE`).
* **The blade** is a steel line on both sides; its handle stands in a margin of its own at the
  right, so no peak ever passes behind it.
* **How much, over time**: the cut of the last five seconds hangs under the wave, from the points
  `Envelope` already keeps (`tel::REDUCTION`, `GUARD`) and never drew. It answers what a hand
  on Drive asks: one stray peak, or every beat?
* **The curve** shows what it takes: the red between the straight line and the curve, and where
  the knee begins.
* **The meters have a scale**, and the cut hangs from 0 dB on that same scale.
* The controls stand on one line: names, centres, wells; Drive leads. Its arc starts at 0 dB.

    python tonsor.py [night slate paper es delta]
"""
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (HEADER, OUT, TODAY, WORK, Image, Svg, bloom, check, close, contrast, data_open, save, sheet,
                       shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

SCOPE_T, SCOPE_B = "#17120f", "#0b0908"
GRID, GRID_HI, AXIS, S_INK = "#2f241b", "#56412e", "#b39b86", "#eadfd6"
ORANGE, RED, STEEL, BODY = "#ff9a3d", "#ff5a48", "#ffe2c0", "#a2928a"
THEMES = {
    "slate": dict(GLOW=0, CARBON=("#1d1a19", "#151312", "#2a2624", "#0f0d0c"), CARD="#282322", EDGE="#070606", ACC="#ff9a3d", ACC_T="#ff9a3d",
                  RED_T="#ff7a6b", INK="#f4eee9", LABEL="#e0d5cd", DIM="#ab9e95", LEGEND="#cdbba8", LEG=0.62, WELL="#0a0908", WELL_EDGE="#000000",
                  SCALE="#c4b6aa", BTN=("#433b38", "#262120"), SHADE=0.4, BASE="#1a1716", FOOT="#1b1817",
                  SHELL_INK="#e4dbd4", SHELL_DIM="#b9ada4", SHELL_WELL="#0f0d0c", SHELL_EDGE="#0a0808"),
    "paper": dict(GLOW=0, CARBON=("#d3cfc9", "#c9c4bd", "#dcd8d3", "#bdb7b0"), CARD="#ebe7e2", EDGE="#a39b93", ACC="#9a4704", ACC_T="#733100",
                  RED_T="#a8231a", INK="#1d1815", LABEL="#3a322d", DIM="#4e4640", LEGEND="#5c524b", LEG=0.85, WELL="#fbf9f6", WELL_EDGE="#8a8179",
                  SCALE="#4f463f", BTN=("#fbf9f6", "#d8d3cc"), SHADE=0.15, BASE="#cec9c3", FOOT="#efebe6",
                  SHELL_INK="#2b2622", SHELL_DIM="#4f4741", SHELL_WELL="#dbd6d0", SHELL_EDGE="#aea69e"),
    "night": dict(GLOW=2.2, CARBON=("#100e0d", "#0b0a09", "#191615", "#060505"), CARD="#1a1716", EDGE="#000000", ACC="#ff9a3d", ACC_T="#ff9a3d",
                  RED_T="#ff7a6b", INK="#efe9e4", LABEL="#d6cbc3", DIM="#a2958c", LEGEND="#b9a896", LEG=0.6, WELL="#060505", WELL_EDGE="#000000",
                  SCALE="#b3a59a", BTN=("#332d2a", "#1b1716"), SHADE=0.55, BASE="#0d0c0b", FOOT="#0f0d0c",
                  SHELL_INK="#d8cec6", SHELL_DIM="#a89c93", SHELL_WELL="#080706", SHELL_EDGE="#000000"),
}
WORDS = {
    "en": dict(name="Tonsor clipper", where="(Insert 3 · Strip 6 · Drums)", preset="Default", status="Point at a control to see what it does",
               chips=("Latency 1.9 ms", "Oversampling 8×"), out="OUT", i="In", o="Out", t="Taken off", div="50 ms a division", cut="CUT", now="now",
               ceil="CEILING", knee="Knee", curves=("Hard", "Soft", "Analog"), nums=("CUT NOW", "CLIPPED", "OVERS IN", "GUARD"),
               m=("IN", "OUT", "CUT"), delta="Listen to difference", badge="Hearing the difference", boxes=("INPUT", "SHAPE", "OUTPUT"),
               drive="DRIVE", match="GAIN MATCH", on="ON", off="OFF", curve="CURVE", kn="KNEE", os="OVERSAMPLING", tp="TRUE PEAK", level="OUTPUT"),
    "es": dict(name="Tonsor recortador", where="(Inserto 3 · Canal 6 · Batería)", preset="Predeterminado", status="Señala un control para ver qué hace",
               chips=("Latencia 1.9 ms", "Sobremuestreo 8×"), out="SAL", i="Entrada", o="Salida", t="Recortado", div="50 ms por división", cut="CORTE",
               now="ahora", ceil="TECHO", knee="Transición", curves=("Dura", "Suave", "Analógica"),
               nums=("CORTE AHORA", "RECORTADO", "SOBREPICOS", "PROTECCIÓN TP"), m=("ENT.", "SAL.", "CORTE"), delta="Escuchar diferencia",
               badge="Se oye la diferencia", boxes=("ENTRADA", "FORMA", "SALIDA"), drive="EMPUJE", match="IGUALAR NIVEL", on="SÍ", off="NO",
               curve="CURVA", kn="TRANSICIÓN", os="SOBREMUESTREO", tp="PICO REAL", level="SALIDA"),
}
T = W = P = None


class Th(dict):
    __getattr__ = dict.__getitem__


BASE = dict(drive=4.0, ceil=-0.5, knee=3.0, curve=1, os=3, tp=True, match=False, out=0.0, delta=False)


def use(theme, lang="en", **st):
    global T, W, P
    T, W, P = Th(THEMES[theme]), Th(WORDS[lang]), Th({**BASE, **st})


# ------------------------------------------------------------------ the unit's own law
def gain(db):
    return 10 ** (db / 20)


def shape(u):
    """`cantus_dsp::tonsor::shape`."""
    c = gain(P.ceil)
    k = c * gain(-P.knee)
    m = abs(u)
    if m <= k:
        return u
    w = c - k
    if w <= c * 1e-6:
        y = c
    else:
        v = (m - k) / w
        y = (c if v >= 2 else k + w * (v - .25 * v * v)) if P.curve == 0 else k + w * math.tanh(v) if P.curve == 1 else k + w * v / math.sqrt(1 + v * v)
    return math.copysign(min(y, c), u)


SR, COLS, PER = 48000, 256, 64


def sound():
    """A third of a second of a loop — a kick, a snare on it, a bass under them — driven, then
    through the curve: (in high, in low, out high, out low) for each 64 samples."""
    rnd = random.Random(11)
    n = COLS * PER
    g = gain(P.drive)
    lp, x = 0., []
    for i in range(n):
        t = i / SR
        v = 0.30 * math.sin(math.tau * 55 * t + .4) + 0.10 * math.sin(math.tau * 110 * t + 1.1) + 0.045 * math.sin(math.tau * 392 * t)
        k = t - 0.018
        if k > 0:
            v += 0.74 * math.exp(-k / .055) * math.sin(math.tau * (52 * k + 1.9 * (1 - math.exp(-k / .012))))
        k = t - 0.205
        if k > 0:
            lp += .35 * (rnd.uniform(-1, 1) - lp)
            v += 0.66 * math.exp(-k / .034) * math.sin(math.tau * 186 * k) + 0.55 * math.exp(-k / .045) * lp
        x.append(v * g)
    y = [shape(v) for v in x]
    return [(max(x[c:c + PER]), min(x[c:c + PER]), max(y[c:c + PER]), min(y[c:c + PER])) for c in range(0, n, PER)]


def cuts():
    """`Envelope`: the cut of the last five seconds, a point each time the engine reports; its
    beats and what lies between them are cut as the wave above is."""
    rnd = random.Random(3)
    red = [20 * math.log10(max(abs(m[0]), abs(m[1]), 1e-6) / max(abs(m[2]), abs(m[3]), 1e-6)) for m in sound()]
    top, floor = max(red), max(red[70:120])
    v, out = 0., []
    for i in range(330):
        t = i / 66 + 0.53
        ph = t % 0.5
        hit = floor * (0.72 + 0.28 * abs(math.sin(t * 9.1)) + rnd.uniform(-.06, .06)) if floor > 0.05 else 0.
        if ph < 0.016:
            hit = top * (1 if int(t / .5) % 2 else 0.68) * rnd.uniform(0.92, 1)
        elif abs(t % 1 - .75) < 0.008:
            hit = max(hit, top * 0.34)
        v = max(hit, v - max(0.42, top / 14))
        out.append(max(0, v))
    return out


# ------------------------------------------------------------------ parts
def cap(s, x, y, t, size=11.5, ink=None, track=0.1, anchor="middle", weight=600):
    s.text(x + (track * size / 2 if anchor == "middle" else 0), y, t, size, ink or T.LABEL, SANS, weight, anchor, track=track)


def carbon(s):
    """Carbon twill: two threads over, two under, each lit along its length."""
    a, b, hi, lo = T.CARBON
    q, n = 5, 4
    i = s.uid("tw")
    # each thread shows as a float two cells long; the warp catches more of the light
    warp = s.lin([(0, lo), (0.18, mix(a, lo, 0.35)), (0.5, hi), (0.82, mix(a, lo, 0.35)), (1, lo)], 0, 0, 1, 0)
    weft = s.lin([(0, lo), (0.18, b), (0.5, mix(b, a, 0.75)), (0.82, b), (1, lo)], 0, 0, 0, 1)
    cells = f'<rect width="{q * n}" height="{q * n}" fill="{b}"/>'
    for c in range(n):
        for k in range(n):
            if (c + k) % 4 == 0:  # the float covers this cell and the next one down
                for y in (k * q, k * q - q * n):
                    cells += f'<rect x="{c * q + 0.2}" y="{y + 0.3}" width="{q - 0.4}" height="{2 * q - 0.6}" rx="1" fill="{warp}"/>'
            if (c + k) % 4 == 2:
                for x in (c * q, c * q - q * n):
                    cells += f'<rect x="{x + 0.3}" y="{k * q + 0.2}" width="{2 * q - 0.6}" height="{q - 0.4}" rx="1" fill="{weft}"/>'
    s.defs.append(f'<pattern id="{i}" width="{q * n}" height="{q * n}" patternUnits="userSpaceOnUse">{cells}</pattern>')
    return f"url(#{i})"


def well(s, cx, y, w, value, unit, size=13, h=22):
    x = cx - w / 2
    s.rect(x, y, w, h, 3.5, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, y + h + 0.6, x + w - 4, y + h + 0.6, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.8)
    vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500) + 3
    x0 = cx - (vw + uw) / 2
    s.text(x0, y + h / 2 + size * 0.35, value, size, T.INK, MONO, 500)
    s.text(x0 + vw + 3, y + h / 2 + size * 0.35, unit, 11, T.DIM, SANS, 500)


def knob(s, cx, cy, r, v, marks, base, minor=()):
    """A machined knob: a knurled black skirt with one white line, a spun silver cap set in it."""
    dark = T.SHADE > 0.2
    for m in minor:
        a = ang(m)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 9.5, a), T.SCALE, 1, op=0.7)
    for m, word in marks:
        a = ang(m)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 11, a), T.SCALE, 1.5)
        hw = tw(word, 11, MONO, 500) / 2
        rr = r + 14.5 + abs(math.cos(a)) * hw + abs(math.sin(a)) * 4.6
        x, y = pt(cx, cy, rr, a)
        s.text(x, y + 4, word, 11, T.SCALE, MONO, 500, "middle")
    if abs(v - base) > 1e-3:
        d = arc(cx, cy, r + 2.8, ang(min(v, base)), ang(max(v, base)))
        if T.GLOW:
            s.path(d, stroke=ORANGE, sw=6, op=0.5, filt=bloom(s, 3), extra=' stroke-linecap="round"')
        s.path(d, stroke=T.ACC, sw=3, extra=' stroke-linecap="round"')
    s.circle(cx, cy + 2, r, fill="#000000", op=0.55, filt=s.shadow(r * 0.06 + 1, r * 0.07 + 1.5, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, "#3d3836"), (0.5, "#1f1c1b"), (1, "#0d0b0b")]))
    n = int(r * 2.1)
    for i in range(n):  # the knurl: each ridge lit from above
        a = 2 * math.pi * (i + .5) / n
        up = max(0., -math.sin(a))
        s.line(*pt(cx, cy, r * 0.84, a), *pt(cx, cy, r - 0.9, a), mix("#2a2624", "#b9aea6", 0.25 + 0.55 * up), 0.9, op=0.75, cap="butt")
        s.line(*pt(cx, cy, r * 0.84, a + math.pi / n), *pt(cx, cy, r - 0.9, a + math.pi / n), "#000000", 1, op=0.7, cap="butt")
    s.circle(cx, cy, r - 0.5, stroke="#000000" if dark else "#1a1614", sw=1)
    s.circle(cx, cy, r * 0.84, fill=s.lin([(0, "#12100f"), (1, "#383230")]))
    k = r * 0.70
    s.circle(cx, cy, k + 1.2, fill="#050404")
    s.circle(cx, cy, k, fill=s.lin([(0, "#f2f3f4"), (0.5, "#a7adb4"), (1, "#5f666e")]))
    for a0 in (-2.3, 0.84):
        for w, o in ((0.5, 0.10), (0.3, 0.13), (0.12, 0.20)):
            x0, y0 = pt(cx, cy, k - 0.8, a0 - w)
            x1, y1 = pt(cx, cy, k - 0.8, a0 + w)
            s.path(f"M{cx:.2f},{cy:.2f} L{x0:.2f},{y0:.2f} A{k:.2f},{k:.2f} 0 0 1 {x1:.2f},{y1:.2f} Z", fill="#ffffff", op=o)
    s.circle(cx, cy, k - 0.7, stroke=s.lin([(0, "#ffffff", 0.9), (0.5, "#ffffff", 0.12), (1, "#000000", 0.3)]), sw=1.2)
    a = ang(v)
    lw = max(2.4, r * 0.075)
    s.line(*pt(cx, cy, k * 0.30, a), *pt(cx, cy, k - 0.8, a), "#15171b", lw, cap="butt")
    s.line(*pt(cx, cy, k + 1.4, a), *pt(cx, cy, r - 1.4, a), "#fff7ee", lw, cap="butt")


def bat(s, cx, cy, places, now, deg):
    """A bat lever on its nut; `places` = (word, x, y, anchor)."""
    for i, (t, x, y, an) in enumerate(places):
        cap(s, x, y, t, 11.5, T.ACC_T if i == now else T.DIM, 0.05, an)
    a = math.radians(deg)
    s.circle(cx, cy + 1.5, 14, fill="#000000", op=0.5, filt=s.shadow(1.5, 2, 0.5))
    hexa = [pt(cx, cy, 14, math.radians(30 + 60 * i)) for i in range(6)]
    s.poly(hexa, fill=s.lin([(0, "#eceef0"), (0.5, "#9aa0a7"), (1, "#565c64")]), stroke="#1a1715", sw=0.8, closed=True)
    s.circle(cx, cy, 10.6, stroke=s.lin([(0, "#ffffff", 0.7), (1, "#000000", 0.35)]), sw=1)
    s.circle(cx, cy, 8, fill=s.lin([(0, "#0a0808"), (1, "#3b3634")]))
    # the lever: a taper from the nut to its round tip
    L, u = 25, (math.cos(a), math.sin(a))
    nx, ny = -u[1], u[0]
    p = lambda d, w: (cx + u[0] * d + nx * w, cy + u[1] * d + ny * w)  # noqa: E731
    tip = (cx + u[0] * L, cy + u[1] * L)
    body = [p(0, 2.6), p(L, 4.4), p(L, -4.4), p(0, -2.6)]
    s.raw('<g transform="translate(1.5 3)" opacity="0.4">')
    s.poly(body, fill="#000000", closed=True)
    s.circle(*tip, 5, fill="#000000")
    s.raw("</g>")
    lg = s.lin([(0, "#fbfcfd"), (0.45, "#b4bac1"), (1, "#6b727b")], *p(L / 2, 5), *p(L / 2, -5), units="userSpaceOnUse")
    s.poly(body, fill=lg, stroke="#26221f", sw=0.8, closed=True)
    s.circle(*tip, 5, fill=s.rad([(0, "#ffffff"), (0.5, "#c3c9cf"), (1, "#737a83")], cx=0.38, cy=0.3, r=0.75), stroke="#26221f", sw=0.8)
    s.poly([p(4, 1.9), p(L - 2, 3.4), p(L - 2, -3.4), p(4, -1.9)], fill=lg, closed=True)


def lamp(s, x, y, w, h, word, on, sign=None):
    s.rect(x, y + 1.5, w, h, 4, fill="#000000", op=0.35)
    g = (mix(ORANGE, "#ffffff", 0.22), mix(ORANGE, "#000000", 0.10)) if on else T.BTN
    s.rect(x, y, w, h, 4, fill=s.lin([(0, g[0]), (1, g[1])]), stroke="#000000" if T.SHADE > 0.2 or on else T.EDGE, sw=1)
    s.line(x + 4, y + 1.3, x + w - 4, y + 1.3, "#ffffff", 1, op=0.5 if on or T.SHADE < 0.2 else 0.14)
    ink = "#1e1206" if on else T.LABEL
    x0 = x + w / 2 - tw(word, 12, SANS, 600) / 2
    if sign:
        sw = tw(sign, 15, SANS, 600) + 7
        x0 += sw / 2
        s.text(x0 - sw, y + h / 2 + 5.3, sign, 15, ink, SANS, 600)
    s.text(x0, y + h / 2 + 4.3, word, 12, ink, SANS, 600)


# ------------------------------------------------------------------ the scope
def pane(s, x, y, w, h):
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill="#000000")
    s.rect(x, y, w, h, 4.5, fill=s.lin([(0, SCOPE_T), (1, SCOPE_B)]))


def scope(s, x, y, w, h):
    # The wave's pane and the strip's, each with its own time under it.
    pane(s, x, y, w, 245)
    pane(s, x, y + 253, w, h - 253)
    ax0, ax1 = x + 46, x + w - 60
    cy, full = y + 131, 72
    lim = 1.36
    Y = lambda v: cy - max(-lim, min(lim, v)) * full  # noqa: E731
    step = (ax1 - ax0) / (COLS - 1)
    div = 0.05 * SR / PER * step
    xx = ax1
    c = gain(P.ceil)
    # over the blade nothing leaves: the ground there is a shade warmer
    for a, b in ((Y(lim), Y(c)), (Y(-c), Y(-lim))):
        s.rect(ax0, a, ax1 - ax0, b - a, 0, fill=RED, op=0.05)
    while xx >= ax0 - 0.1:
        s.line(xx, Y(lim), xx, Y(-lim), GRID, 1, cap="butt")
        xx -= div
    for i in range(1, 4):
        s.text(ax1 - 2 * i * div, y + 241.5, f"\u2212{100 * i} ms", 11, AXIS, MONO, 400, "middle")
    s.text(ax1, y + 241.5, W.now, 11, AXIS, MONO, 400, "end")
    for v in (1, 0.5, 0.25):
        for sg in (1, -1):
            s.line(ax0, Y(sg * v), ax1, Y(sg * v), GRID, 1, cap="butt")
    s.line(ax0, cy, ax1, cy, GRID_HI, 1, cap="butt")
    for v, t in ((1, "0"), (0.5, "\u22126"), (0.25, "\u221212"), (0, "\u2212\u221e"), (-0.25, "\u221212"), (-0.5, "\u22126"), (-1, "0")):
        s.text(ax0 - 8, Y(v) + 4, t, 11, AXIS, MONO, 400, "end")
    cols = sound()
    xs = [ax0 + i * step for i in range(COLS)]
    data_open(s)
    # what came in: its body to the centre, then the part taken off in red
    up_i = [(q, Y(max(0, m[0]))) for q, m in zip(xs, cols)]
    dn_i = [(q, Y(min(0, m[1]))) for q, m in zip(xs, cols)]
    up_o = [(q, Y(max(0, m[2]))) for q, m in zip(xs, cols)]
    dn_o = [(q, Y(min(0, m[3]))) for q, m in zip(xs, cols)]
    for a, b in ((up_i, up_o), (dn_i, dn_o)):
        s.poly(a + b[::-1], fill=RED, op=0.92, closed=True)
    # what leaves: a body of orange light, its edge the trace itself
    s.poly(up_o + dn_o[::-1], closed=True, fill=s.lin(
        [(0, ORANGE, 0.75), (0.5, ORANGE, 0.22), (1, ORANGE, 0.75)], 0, Y(c), 0, Y(-c), units="userSpaceOnUse"))
    s.poly([(q, Y(m[0])) for q, m in zip(xs, cols)], stroke="#d9c9bf", sw=1, op=0.55)
    s.poly([(q, Y(m[1])) for q, m in zip(xs, cols)], stroke="#d9c9bf", sw=1, op=0.55)
    band = [(q, Y(m[2]) - .7) for q, m in zip(xs, cols)] + [(q, Y(m[3]) + .7) for q, m in reversed(list(zip(xs, cols)))]
    if T.GLOW:
        s.raw(f'<g filter="{bloom(s, T.GLOW)}" opacity="0.55">')
        s.poly(band, fill=ORANGE, stroke=ORANGE, sw=1.6, closed=True)
        s.raw("</g>")
    s.poly(band, fill="#ffab5c", stroke="#ffab5c", sw=0.9, closed=True)
    close(s)
    # the blade: steel, with its shadow, on both sides
    for sg in (1, -1):
        yy = Y(sg * c)
        s.line(ax0, yy + 1.2, ax1, yy + 1.2, "#000000", 1.4, op=0.55, cap="butt")
        s.line(ax0, yy, ax1 + (3 if sg > 0 else 0), yy, STEEL, 1.5, cap="butt")
    # its handle, in its own margin
    hx, hy = ax1 + 3, Y(c)
    hw = x + w - 6 - hx
    s.poly([(hx, hy), (hx + 9, hy - 9), (hx + hw, hy - 9), (hx + hw, hy + 27), (hx + 9, hy + 27), (hx + 9, hy + 9)],
           fill=s.lin([(0, "#fff1de"), (0.5, "#f0cda3"), (1, "#c99a66")]), stroke="#000000", sw=1, closed=True)
    v = "0.0" if P.ceil > -0.05 else f"\u2212{-P.ceil:.1f}"
    mx = hx + 9 + (hw - 9) / 2
    s.text(mx, hy + 6, v, 12.5, "#1d1309", MONO, 600, "middle")
    s.text(mx, hy + 21, "dBTP" if P.tp else "dBFS", 11, "#3d2914", SANS, 600, "middle")
    s.text(x + w - 6, hy - 16, W.ceil, 11, STEEL, SANS, 600, "end", track=0.04)
    # the legend and the time
    ly = y + 20
    lx = ax0
    s.rect(lx, ly - 9, 13, 10, 1, fill=ORANGE, op=0.45)
    s.line(lx, ly - 9, lx + 13, ly - 9, "#ffab5c", 2, cap="butt")
    s.text(lx + 19, ly, W.o, 11.5, S_INK, SANS, 500)
    lx += 19 + tw(W.o, 11.5, SANS, 500) + 14
    s.rect(lx, ly - 9, 13, 10, 1, fill=RED)
    s.text(lx + 19, ly, W.t, 11.5, S_INK, SANS, 500)
    lx += 19 + tw(W.t, 11.5, SANS, 500) + 14
    s.line(lx, ly - 4, lx + 14, ly - 4, "#d9c9bf", 1.4)
    s.text(lx + 20, ly, W.i, 11.5, S_INK, SANS, 500)
    if P.delta:
        bw = tw(W.badge, 11, SANS, 600) + 14
        s.rect(ax1 - bw, ly - 13, bw, 18, 3, fill="#37110c", stroke=RED, sw=1)
        s.text(ax1 - bw + 7, ly, W.badge, 11, "#ffd9d3", SANS, 600)
    else:
        s.text(ax1, ly, W.div, 11, AXIS, SANS, 500, "end")

    # ---- the cut over the last five seconds, hanging
    top, bot = y + 260, y + h - 22
    cs = cuts()
    rng = next((v for v in (3, 6, 12, 24) if v >= max(cs)), 24)
    CY = lambda v: top + (bot - top) * min(1, v / rng)  # noqa: E731
    s.line(ax0, CY(rng / 2), ax1, CY(rng / 2), GRID, 1, cap="butt")
    s.line(ax0, bot, ax1, bot, GRID, 1, cap="butt")
    pts = [(ax0 + (ax1 - ax0) * i / 329, CY(v)) for i, v in enumerate(cs)]
    data_open(s)
    s.poly([(ax0, top)] + pts + [(ax1, top)], fill=s.lin([(0, RED, 0.35), (1, RED, 0.95)], 0, top, 0, bot, units="userSpaceOnUse"), closed=True)
    s.poly(pts, stroke="#ff8778", sw=1.2)
    close(s)
    s.line(ax0, top, ax1, top, GRID_HI, 1, cap="butt")
    s.text(ax0 - 8, top + 4, "0", 11, AXIS, MONO, 400, "end")
    s.text(ax0 - 8, bot + 4, f"\u2212{rng}", 11, AXIS, MONO, 400, "end")
    s.text(ax1 + 9, top + 4, W.cut, 11, "#ff9a8c", SANS, 600, track=0.04)
    for i in range(6):
        q = ax0 + (ax1 - ax0) * i / 5
        s.line(q, bot + 2, q, bot + 5, AXIS, 1, cap="butt")
        s.text(q, bot + 16, W.now if i == 5 else f"\u2212{5 - i} s", 11, AXIS, MONO, 400, "start" if i == 0 else "end" if i == 5 else "middle")
    s.rect(x, y, w, 26, 4.5, fill=s.lin([(0, "#ffffff", 0.055), (1, "#ffffff", 0)]))


def curve(s, x, y, w, h):
    """In to out, dB: the straight line, the curve, and the red it takes between them."""
    pane(s, x, y, w, h)
    s.text(x + w / 2, y + 18, f"{W.curves[P.curve]} · {W.knee} {P.knee:.0f} dB", 11.5, S_INK, SANS, 500, "middle")
    px, py, q = x + 35, y + 27, w - 35 - 13
    lo, hi = -24, 6
    F = lambda d: px + q * (d - lo) / (hi - lo)  # noqa: E731
    G = lambda d: py + q - q * (max(lo, min(hi, d)) - lo) / (hi - lo)  # noqa: E731
    for d in (-18, -12, -6, 0):
        s.line(F(d), py, F(d), py + q, GRID, 1, cap="butt")
        s.line(px, G(d), px + q, G(d), GRID, 1, cap="butt")
    s.rect(px, py, q, q, 0, stroke=GRID_HI, sw=1)
    tr = lambda d: 20 * math.log10(max(1e-6, shape(gain(d))))  # noqa: E731
    ds = [lo + (hi - lo) * i / 90 for i in range(91)]
    cur = [(F(d), G(tr(d))) for d in ds]
    s.poly(cur + [(F(hi), G(hi))], fill=RED, op=0.42, closed=True)
    kn = P.ceil - P.knee
    if P.knee > 0.05:
        s.line(F(kn), G(kn), F(kn), py + q, AXIS, 1, op=0.8, dash="2 3", cap="butt")
    s.line(F(lo), G(lo), F(hi), G(hi), "#7d6552", 1, dash="3 3")
    if T.GLOW:
        s.raw(f'<g filter="{bloom(s, T.GLOW)}" opacity="0.6">')
        s.poly(cur, stroke=ORANGE, sw=3.4)
        s.raw("</g>")
    s.poly(cur, stroke=ORANGE, sw=2.2)
    at = min(hi, now()[1])
    s.circle(F(at), G(tr(at)), 5.6, fill="#000000", op=0.5)
    s.circle(F(at), G(tr(at)), 4, fill="#ffffff")
    for d, t in ((-24, "\u221224"), (-12, "\u221212"), (0, "0")):
        s.text(F(d) + (4 if d == -24 else 0), py + q + 13, t, 11, AXIS, MONO, 400, "middle")
        if d > -24:
            s.text(px - 6, G(d) + 4, t, 11, AXIS, MONO, 400, "end")


def now():
    """The moment drawn: the cut, the input that makes it, the share of samples changed."""
    cut = cuts()[-1]
    d = P.ceil - P.knee
    while d < 24 and d - 20 * math.log10(shape(gain(d))) < cut:
        d += 0.02
    k = gain(P.ceil - P.knee)
    share = sum(max(m[0], -m[1]) > k for m in sound()) / COLS
    return cut, d, share


def numbers(s, x, y, w):
    cut, _, share = now()
    vals = ((f"{cut:.1f}", "dB"), (f"{share * 100:.1f}", "%"), ("42", "/s"), ("0.10" if P.tp else "0.00", "dB"))
    for i, (k, (v, u)) in enumerate(zip(W.nums, vals)):
        yy = y + 14 + i * 25
        s.text(x + 2, yy, k, 11, T.DIM, SANS, 600, track=0.02)
        s.text(x + w - 22, yy, v, 12.5, T.RED_T if i == 0 else T.INK, MONO, 600 if i == 0 else 500, "end")
        s.text(x + w - 18, yy, u, 11, T.DIM, SANS, 500)
        if i < 3:
            s.line(x, yy + 8.5, x + w, yy + 8.5, T.LEGEND, 1, op=0.28, cap="butt")


def meters(s, x, y, w, h):
    law = lambda d: (d + 42) / 45  # noqa: E731  the code's own: -42 to +3
    x1, x2, x3 = x, x + 40, x + w - 23
    n = 45
    Y = lambda d: y + 1.5 + (h - 3) * (1 - law(d))  # noqa: E731
    cut, into, _ = now()
    back = -P.drive if P.match else 0
    for mx, lv, lit in ((x1, min(3, into), "#cfa27a"), (x2, 20 * math.log10(shape(gain(into))) + P.out + back, ORANGE)):
        s.rect(mx, y, 12, h, 2.5, fill="#070605", stroke="#000000", sw=1)
        for i in range(n):  # a segment a decibel
            d = -42 + i
            on = d + 0.5 <= lv
            s.rect(mx + 2, Y(d + 1) + 0.6, 8, (h - 3) / n - 1.3, 0.5, fill=(RED if d >= 0 else lit) if on else "#241e1a")
    s.rect(x3, y, 12, h, 2.5, fill="#070605", stroke="#000000", sw=1)
    s.rect(x3 + 2, Y(0), 8, Y(-min(cut, 42)) - Y(0), 0.8, fill=s.lin([(0, mix(RED, "#000000", 0.25)), (1, "#ff6f5e")]))
    for d in (0, -6, -12, -24, -36):
        s.text((x1 + 12 + x2) / 2, Y(d) + 4, str(d).replace("-", "\u2212"), 11, T.DIM, MONO, 500, "middle")
        s.line(x2 + 17, Y(d), x3 - 5, Y(d), T.DIM, 1, op=0.55, cap="butt")
    s.text(x1 + 6, y + h + 16, W.m[0], 11, T.LABEL, SANS, 600, "middle")
    s.text(x2 + 6, y + h + 16, W.m[1], 11, T.LABEL, SANS, 600, "middle")
    s.text(x3 + 6, y + h + 16, W.m[2], 11, T.LABEL, SANS, 600, "middle")


# ------------------------------------------------------------------ the controls
NAME, AX, WY = 424, 495, 562
def box(s, x, w, title):
    y, h = 396, 208
    t0, tw0 = x + 16, tw(title, 12, SANS, 600, 0.14)
    col = mix(T.BASE, T.LEGEND, T.LEG)
    s.path(f"M{t0 - 7},{y} H{x + 4} Q{x},{y} {x},{y + 4} V{y + h - 4} Q{x},{y + h} {x + 4},{y + h} H{x + w - 4} Q{x + w},{y + h} {x + w},{y + h - 4} "
           f"V{y + 4} Q{x + w},{y} {x + w - 4},{y} H{t0 + tw0 + 8}", stroke=col, sw=1.2)
    s.text(t0, y + 4.2, title, 12, T.LABEL, SANS, 600, track=0.14)


def sgn(v):
    return "0.0" if abs(v) < 0.05 else f"{'+' if v > 0 else chr(0x2212)}{abs(v):.1f}"


def controls(s):
    box(s, 16, 250, W.boxes[0])
    cap(s, 96, NAME, W.drive, 12.5, track=0.14)
    d = lambda v: (v + 12) / 36  # noqa: E731
    knob(s, 96, AX, 47, d(P.drive), ((0, "\u221212"), (d(0), "0"), (d(12), "+12"), (1, "+24")), d(0), [d(v) for v in (-6, 6, 18)])
    well(s, 96, WY, 88, sgn(P.drive), "dB", 14)
    bx = 208
    cap(s, bx, NAME, W.match, 11.5, track=0.04)
    bat(s, bx, AX, ((W.on, bx, AX - 38, "middle"), (W.off, bx, AX + 46, "middle")), 0 if P.match else 1, -90 if P.match else 90)

    box(s, 278, 416, W.boxes[1])
    cx = 362
    cap(s, cx, NAME, W.curve)
    a = [t.upper() for t in W.curves]
    bat(s, cx, AX, ((a[0], cx - 36, AX - 14, "end"), (a[1], cx, AX - 38, "middle"), (a[2], cx + 36, AX - 14, "start")), P.curve, (-138, -90, -42)[P.curve])
    kx = 518
    cap(s, kx, NAME, W.kn)
    knob(s, kx, AX, 31, P.knee / 12, ((0, "0"), (0.5, "6"), (1, "12")), 0, (0.25, 0.75))
    well(s, kx, WY, 74, f"{P.knee:.1f}", "dB")
    ox, ow = 630, 64
    cap(s, ox, NAME, W.os, track=0.04)
    y0, kh = 442, 28
    s.rect(ox - ow / 2, y0, ow, WY + 22 - y0, 4, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    for i, t in enumerate(("16×", "8×", "4×", "2×", "1×")):
        k = 4 - i
        yy = y0 + 2 + i * (WY + 22 - y0 - 4) / 5
        on = k == P.os
        if on:
            s.rect(ox - ow / 2 + 3, yy + 1, ow - 6, kh - 2.5, 3, fill=s.lin([(0, mix(ORANGE, "#ffffff", 0.2)), (1, mix(ORANGE, "#000000", 0.08))])
                   if T.SHADE > 0.2 else T.ACC)
        elif i and k + 1 != P.os:
            s.line(ox - ow / 2 + 8, yy, ox + ow / 2 - 8, yy, T.SCALE, 1, op=0.22, cap="butt")
        s.text(ox, yy + kh / 2 + 4, t, 12, ("#1e1206" if T.SHADE > 0.2 else "#ffffff") if on else T.LABEL, MONO, 600 if on else 500, "middle")

    box(s, 706, 278, W.boxes[2])
    cap(s, 768, NAME, W.ceil, 12.5, track=0.14)
    knob(s, 768, AX, 38, 1 + P.ceil / 24, ((0, "\u221224"), (0.5, "\u221212"), (1, "0")), 1, (0.25, 0.75))
    well(s, 768, WY, 80, sgn(P.ceil), "dB", 14)
    bx = 855
    cap(s, bx, NAME, W.tp, 11.5, track=0.02)
    bat(s, bx, AX, ((W.on, bx, AX - 38, "middle"), (W.off, bx, AX + 46, "middle")), 0 if P.tp else 1, -90 if P.tp else 90)
    cap(s, 931, NAME, W.level)
    knob(s, 931, AX, 25, 0.5 + P.out / 48, ((0, "\u221224"), (0.5, "0"), (1, "+24")), 0.5, (0.25, 0.75))
    well(s, 931, WY, 70, sgn(P.out), "dB")


def board(theme="slate", lang="en", **st):
    use(theme, lang, **st)
    dark = T.SHADE > 0.2
    W["chips"] = (W.chips[0], W.chips[1].replace("8×", ("1×", "2×", "4×", "8×", "16×")[P.os]))
    s = Svg(1000, 640, T.BASE)
    s.rect(0, 0, 1000, 640, fill=carbon(s))
    s.rect(0, 0, 1000, 640, fill=s.lin([(0, "#ffffff", 0.05 if dark else 0.25), (0.5, "#ffffff", 0), (1, "#000000", 0.18 if dark else 0.05)]))
    # the card the displays sit in
    s.rect(16, 42, 968, 336, 7, fill="#000000", op=T.SHADE, filt=s.shadow(1.5, 2.5, 0.5))
    s.rect(16, 40, 968, 336, 7, fill=s.lin([(0, mix(T.CARD, "#ffffff", 0.06)), (0.2, T.CARD), (1, mix(T.CARD, "#000000", 0.10 if dark else 0.04))]), stroke=T.EDGE, sw=1)
    s.line(23, 41.2, 977, 41.2, "#ffffff", 1, op=0.12 if dark else 0.9)
    scope(s, 25, 49, 655, 318)
    curve(s, 690, 49, 172, 172)
    numbers(s, 690, 228, 172)
    meters(s, 874, 50, 100, 258)
    lamp(s, 689, 334, 286, 34, W.delta, P.delta, "\u0394")
    controls(s)
    shell(s, name=W.name, where=W.where, preset=W.preset, status=W.status, latency=W.chips, ink=T.SHELL_INK, dim=T.SHELL_DIM, acc=T.ACC,
          bar=s.lin([(0, mix(T.BASE, "#ffffff", 0.09 if dark else 0.5)), (1, T.BASE)]), foot=T.FOOT, well=T.SHELL_WELL, edge=T.SHELL_EDGE,
          badge=("none", T.SHELL_INK, mix(T.BASE, T.LEGEND, 0.8)), lamp=mix(T.ACC, "#ffffff", 0.62) if not dark else None,
          out=(W.out, "#5fd08a" if dark else "#1f8a4c", T.SHELL_EDGE))
    return s


def pairs(theme):
    use(theme)
    p, w = mix(T.CARD, "#ffffff", 0.05), T.CARBON[2] if T.SHADE > 0.2 else T.CARBON[1]
    return [("label / carbon", T.LABEL, w, 4.5), ("dim / carbon", T.DIM, w, 4.5), ("chosen word / carbon", T.ACC_T, w, 4.5), ("scale / carbon", T.SCALE, w, 4.5),
            ("dim / card", T.DIM, p, 4.5), ("ink / card", T.INK, p, 4.5), ("red number / card", T.RED_T, p, 4.5), ("arc / carbon", T.ACC, w, 3),
            ("legend box / carbon", mix(T.BASE, T.LEGEND, T.LEG), w, 3), ("value / well", T.INK, T.WELL, 4.5), ("unit / well", T.DIM, T.WELL, 4.5),
            ("axis / scope", AXIS, SCOPE_T, 4.5), ("red / scope", RED, SCOPE_T, 3), ("key / key", T.LABEL, T.BTN[0], 4.5),
            ("handle", "#3d2914", "#c99a66", 4.5), ("shell", T.SHELL_INK, mix(T.BASE, "#ffffff", 0.09 if T.SHADE > .2 else .5), 4.5),
            ("shell place", T.SHELL_DIM, mix(T.BASE, "#ffffff", 0.09 if T.SHADE > .2 else .5), 4.5)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"),
          "paper-es": ("paper", "es"), "delta": ("slate", "en")}
OTHER = dict(drive=9.0, ceil=-6.0, knee=8.0, curve=2, os=4, tp=False, match=True, out=3.0, delta=True)


def before_after():
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"tonsor-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"tonsor-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    for n, i, o, b in (("The wave under the blade", 0, (18, 50, 870, 474), (18, 48, 856, 472)), ("The curve, the numbers, the meters", 1, (870, 50, 1234, 474), (854, 48, 1232, 472)),
                       ("The controls", 0, (18, 484, 1234, 760), (18, 484, 1234, 760))):
        k = min(1250 / (o[2] - o[0]), 1250 / (b[2] - b[0]), 2.0)
        big = lambda im: im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)  # noqa: E731
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Tonsor: today's code and the new board", rows, OUT / "tonsor-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(OTHER if n == "delta" else {}))
        print(n, save(s, f"tonsor-{n}"))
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
