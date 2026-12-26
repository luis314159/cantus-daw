"""Impetus — round 51, the polish pass (1000 x 640, the approved «Dos perillas» deepened).

What is new, and the data each part needs:

* **Each hero has its own time beside it.** `dynfx_transient::DiffTimes` gives Speed to the
  attack pair only and Length to the sustain pair only, so Speed stands beside Attack (lime)
  and Length beside Sustain (violet). No control is lost; the middle plate keeps what is common
  to both: the band, its crossover, what the detector hears.
* **One glass, two windows on one scale.** Left the test hit (as today, the real DSP: `Diff` +
  `gain_db`), right the last three seconds (`ColumnHistory`: the input's peak, the gain's
  highest and lowest, already published). In both: the input's body in grey, what is added in
  lime over it, what is taken in violet, the gain in dB under it. Level lines run through both.
* **The hit's time opens at the start** (a square root of time), where a transient lives; the
  editor needs finer points there from the same run. Speed and Length stand on it as marks.
* **The words say decibels**: how much louder the hit's peak comes out, how far the tail goes
  down, measured on the same run. The knob already says the per cent.
* The meters (`tel::IN_PEAK`, `OUT_PEAK`) have a scale between them.

    python impetus.py [night slate paper es split]
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (HEADER, OUT, TODAY, WORK, Image, Svg, bloom, bump, check, close, contrast, data_open, save,
                       sheet, shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

GLASS_T, GLASS_B = "#171c17", "#0a0d0b"
GRID, G_DIM, G_INK = "#27322b", "#a8ad9e", "#f1f4ea"
LIME, VIOLET, BODY = "#b9f04d", "#d9a3ff", "#8d9486"
THEMES = {
    "slate": dict(GLOW=0, VINYL=("#2b2d27", "#3a3d34", "#1a1c17"), PLATE="#34362f", EDGE="#0b0c0a", ACC="#b9f04d", SUS="#d9a3ff",
                  ACC_T="#b9f04d", SUS_T="#d9a3ff", INK="#f1f4ea", LABEL="#dfe3d6", DIM="#a8ad9e", SCALE="#e9ecdf",
                  SCALE_DIM="#8d9284", WELL="#0b0c0a", WELL_EDGE="#000000", BTN=("#474a40", "#272922"), PIN=0.26, SHADE=0.4,
                  FOOT="#24261f", SHELL_INK="#e2e5d8", SHELL_DIM="#b9beaf", SHELL_WELL="#171914", SHELL_EDGE="#0c0d0a"),
    "paper": dict(GLOW=0, VINYL=("#c9c7b0", "#dbd9c6", "#a9a78e"), PLATE="#e6e5d7", EDGE="#8c8a76", ACC="#4d7a00", SUS="#7d45b8",
                  ACC_T="#3d6400", SUS_T="#6a32a3", INK="#1c1e17", LABEL="#33362c", DIM="#585c4f", SCALE="#2b2d26",
                  SCALE_DIM="#6f7366", WELL="#fafaf3", WELL_EDGE="#86846f", BTN=("#f7f7ee", "#d6d5c4"), PIN=0.34, SHADE=0.16,
                  FOOT="#eeeee4", SHELL_INK="#2a2d25", SHELL_DIM="#4d5145", SHELL_WELL="#dcdbc9", SHELL_EDGE="#aeac97"),
    "night": dict(GLOW=2.2, VINYL=("#171813", "#262820", "#0b0c09"), PLATE="#22241d", EDGE="#000000", ACC="#b9f04d", SUS="#d9a3ff",
                  ACC_T="#b9f04d", SUS_T="#d9a3ff", INK="#eef1e7", LABEL="#d6dacd", DIM="#a0a596", SCALE="#e2e5d8",
                  SCALE_DIM="#868b7d", WELL="#070806", WELL_EDGE="#000000", BTN=("#383a31", "#1c1e18"), PIN=0.20, SHADE=0.55,
                  FOOT="#12130f", SHELL_INK="#d6dacd", SHELL_DIM="#a6ab9b", SHELL_WELL="#0b0c09", SHELL_EDGE="#000000"),
}
WORDS = {
    "en": dict(name="Impetus transient shaper", where="(Insert 3 · Strip 2 · Drums)", preset="Default",
               status="Point at a control to see what it does", latency="No latency", out="OUT",
               hit="A TEST HIT", live="LIVE, 3 SECONDS", i="In", o="Out", ch="Change", gain="GAIN", now="now",
               att="ATTACK", sus="SUSTAIN", speed="SPEED", length="LENGTH", output="OUTPUT", m=("IN", "OUT"), delta="Listen to difference",
               band="BAND", bands=("Full", "Highs", "Lows"), xover="CROSSOVER", key="DETECT FROM", own="Its own signal",
               side="Strip 1 · Kick", ways=(("SOFTER", "HARDER"), ("SHORTER", "LONGER")), badge="Hearing the difference"),
    "es": dict(name="Impetus moldeador", where="(Inserto 3 · Canal 2 · Batería)", preset="Predeterminado",
               status="Señala un control para ver qué hace", latency="Sin latencia", out="SAL",
               hit="GOLPE DE PRUEBA", live="EN VIVO, 3 SEGUNDOS", i="Entrada", o="Salida", ch="Cambio", gain="GAN.", now="ahora",
               att="ATAQUE", sus="SOSTENIDO", speed="RAPIDEZ", length="DURACIÓN", output="SALIDA", m=("ENT.", "SAL."),
               delta="Escuchar diferencia", band="BANDA", bands=("Toda", "Agudos", "Graves"), xover="CRUCE", key="DETECTAR EN",
               own="Su propia señal", side="Canal 1 · Bombo", ways=(("SUAVE", "DURO"), ("CORTO", "LARGO")), badge="Se oye la diferencia"),
}
T = W = P = None


class Th(dict):
    __getattr__ = dict.__getitem__


def more_less(v, on_plate=False):
    """The one law of the colours, as the code's arcs have it: lime adds, violet takes away."""
    return (T.ACC if v >= 0 else T.SUS) if on_plate else LIME if v >= 0 else VIOLET


BASE = dict(attack=0.6, sustain=-0.4, speed=10.0, length=220.0, band=0, xover=200.0, out=-2.8, delta=False, side=False)


def use(theme, lang="en", **st):
    global T, W, P
    T, W, P = Th(THEMES[theme]), Th(WORDS[lang]), Th({**BASE, **st})


# ------------------------------------------------------------------ the unit's own law
SR = 48000


def coef(ms):
    return 1 - math.exp(-1 / max(ms * 0.001 * SR, 1e-3))


def gains(x):
    """`dynfx_transient::Diff` and `impetus::gain_db`, sample by sample: the gain in dB."""
    sp, ln = max(P.speed, 0.6), max(P.length, 10)
    fast, rel = coef(0.3), coef(max(sp * 4, 20))
    slow, rs, rl = coef(sp), coef(max(ln / 8, 5)), coef(ln)
    hold = int(0.010 * SR)
    from collections import deque
    q, af, asl, rf, rsl, out = deque(), 0., 0., 0., 0., []

    def ratio(a, b):
        return 0. if a <= b or a <= 0 else 24. if b <= a * 1e-3 else min(24., 20 * math.log10(a / b))
    for i, v in enumerate(x):
        v = abs(v)
        while q and q[-1][0] <= v:
            q.pop()
        q.append((v, i))
        if i - q[0][1] >= hold:
            q.popleft()
        m = q[0][0]
        af += (m - af) * (fast if m > af else rel)
        asl += (m - asl) * (slow if m > asl else rel)
        rf += (m - rf) * (fast if m > rf else rs)
        rsl += (m - rsl) * (fast if m > rsl else rl)
        if m < 1e-6 and af < 1e-6:
            af = asl = rf = rsl = 0.
        out.append(max(-24., min(24., P.attack * ratio(af, asl) + P.sustain * ratio(rsl, rf))))
    return out


SPAN = 0.4  # HIT_MS


def test_hit():
    """`hit_sample` through the unit: (levels in, out, the gain) at points close together at the
    start, and what changed: the peak's rise and the tail's deepest cut, dB."""
    n = int(SPAN * SR)
    x = [0.6 * math.exp(-i / SR / .12) * math.sin(math.tau * 180 * i / SR)
         + 0.3 * math.exp(-i / SR / .004) * math.sin(math.tau * 3100 * i / SR) for i in range(n)]
    g = gains(x)
    y = [a * 10 ** (b / 20) for a, b in zip(x, g)]
    half = int(SR / 360)  # half a turn of its tone: its peaks, not its waveform

    def env(v):
        """The line through its crests: those no higher crest follows within half a turn."""
        a = [abs(q) for q in v]
        cr = [i for i in range(1, n - 1) if a[i] >= a[i - 1] and a[i] > a[i + 1]]
        keep = [i for i in cr if a[i] >= max(a[i + 1:i + half + 24], default=0)]
        e, j = [], 0
        for k in range(161):
            i = (k / 160) ** 2 * (n - 1)
            while j < len(keep) - 1 and keep[j + 1] < i:
                j += 1
            p, q = keep[j], keep[min(j + 1, len(keep) - 1)]
            f = min(1, max(0, (i - p) / max(1, q - p)))
            e.append(a[p] + (a[q] - a[p]) * f)
        return e
    gg = [g[max(2, int((k / 160) ** 2 * (n - half - 1)))] for k in range(161)]
    db = lambda v: 20 * math.log10(v)  # noqa: E731
    return env(x), env(y), gg, db(max(map(abs, y)) / max(map(abs, x)))


def song():
    """A drum bar through the unit: the 320 columns of 512 samples the audio publishes."""
    n = 320 * 512
    x = [0.0] * n
    beat = SR // 2
    import random
    rnd = random.Random(5)
    noise = [rnd.uniform(-1, 1) for _ in range(SR)]

    def put(at, amp, tau, f, nz):
        lp = 0.
        for i in range(int(tau * 6 * SR)):
            if 0 <= at + i < n:
                t = i / SR
                lp = noise[(i + at) % SR]
                x[at + i] += amp * math.exp(-t / tau) * ((1 - nz) * math.sin(math.tau * (f * t + 1.2 * (1 - math.exp(-t / .02)))) + nz * lp)
    off = SR // 9
    for b in range(-1, 8):
        a = off + b * beat
        if b % 2 == 0:
            put(a, 0.80, 0.11, 55, .03)
        else:
            put(a, 0.62, 0.085, 190, .45)
        if b % 4 == 2:
            put(a + beat * 3 // 4, 0.55, 0.10, 55, .03)
        for h in (0, 1):
            put(a + h * beat // 2, 0.16 + .05 * h, 0.035, 7000, .8)
    g = gains(x)
    cols = []
    for c in range(320):
        r = range(c * 512, c * 512 + 512)
        cols.append((max(abs(x[i]) for i in r), max(0, max(g[i] for i in r)), min(0, min(g[i] for i in r))))
    return cols


# ------------------------------------------------------------------ parts
def cap(s, x, y, t, size=11.5, ink=None, track=0.12, anchor="middle"):
    s.text(x + (track * size / 2 if anchor == "middle" else 0), y, t, size, ink or T.LABEL, SANS, 600, anchor, track=track)


def plate(s, x, y, w, h, pin=True):
    """An amplifier's olive plate, a fine printed line just inside its edge."""
    dark = T.SHADE > 0.2
    s.rect(x, y + 2, w, h, 6, fill="#000000", op=T.SHADE, filt=s.shadow(1, 2.5, 0.5))
    s.rect(x, y, w, h, 6, fill=s.lin([(0, mix(T.PLATE, "#ffffff", 0.055)), (0.25, T.PLATE), (1, mix(T.PLATE, "#000000", 0.12 if dark else 0.05))]),
           stroke=T.EDGE, sw=1)
    s.line(x + 6, y + 1.2, x + w - 6, y + 1.2, "#ffffff", 1, op=0.11 if dark else 0.9)
    if pin:
        s.rect(x + 5.5, y + 5.5, w - 11, h - 11, 3.5, stroke=mix(T.PLATE, T.SCALE, T.PIN), sw=1)


def well(s, cx, y, w, value, unit, size=13, h=22, ink=None, dim=False):
    x = cx - w / 2
    s.rect(x, y, w, h, 3.5, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, y + h + 0.6, x + w - 4, y + h + 0.6, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.8)
    us = 11 if size < 16 else 14
    vw, uw = tw(value, size, MONO, 500), tw(unit, us, SANS, 500) + 3
    x0 = cx - (vw + uw) / 2
    s.text(x0, y + h / 2 + size * 0.35, value, size, T.DIM if dim else ink or T.INK, MONO, 500)
    s.text(x0 + vw + 3, y + h / 2 + size * 0.35, unit, us, T.DIM if dim else mix(ink, T.DIM, 0.3) if ink else T.DIM, SANS, 500)


def chicken(s, cx, cy, r, v, *, nums, ticks, base=None, hue=None, ink=None, dim=False):
    """A chicken head: black bakelite with a ridge, on a spun aluminium skirt, over its printed
    scale; the arc from `base` in the control's own light."""
    ink = T.SCALE_DIM if dim else T.SCALE
    big = r > 50
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        five = i % 5 == 0
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + (14 if five and big else 11 if five else 9), a), ink, 1.6 if five else 1, op=1 if five else 0.65)
    fs = 12 if big else 11
    for q, word in nums:
        a = ang(q)
        hw = tw(word, fs, MONO, 500) / 2
        rr = r + (19 if big else 14.5) + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.42
        x, y = pt(cx, cy, rr, a)
        s.text(x, y + fs * 0.36, word, fs, ink, MONO, 500, "middle")
    if base is not None and abs(v - base) > 1e-3 and not dim:
        d = arc(cx, cy, r + 1.8, ang(min(v, base)), ang(max(v, base)))
        if T.GLOW:
            s.path(d, stroke=hue, sw=6, op=0.45, filt=bloom(s, 3), extra=' stroke-linecap="round"')
        s.path(d, stroke=hue, sw=3.4 if big else 2.6, extra=' stroke-linecap="round"')
    # the skirt: spun aluminium, two soft glints across it
    k = r * 0.66
    s.circle(cx, cy + 2, k, fill="#000000", op=0.5, filt=s.shadow(r * 0.05, r * 0.06 + 1.5, 0.55))
    s.circle(cx, cy, k, fill=s.lin([(0, "#dfe2d8"), (0.5, "#a9ad9f"), (1, "#6a6e62")]))
    for a0 in (-2.45, 0.70):
        for w, o in ((0.42, 0.10), (0.24, 0.12), (0.10, 0.16)):
            x0, y0 = pt(cx, cy, k - 0.6, a0 - w)
            x1, y1 = pt(cx, cy, k - 0.6, a0 + w)
            s.path(f"M{cx:.2f},{cy:.2f} L{x0:.2f},{y0:.2f} A{k:.2f},{k:.2f} 0 0 1 {x1:.2f},{y1:.2f} Z", fill="#ffffff", op=o)
    s.circle(cx, cy, k - 0.5, stroke=s.lin([(0, "#ffffff", 0.75), (0.5, "#ffffff", 0.1), (1, "#000000", 0.35)]), sw=1.2)
    s.circle(cx, cy, k, stroke="#0d0e0b", sw=1, op=0.75)
    s.circle(cx, cy, k * 0.86, stroke="#33362e", sw=0.8, op=0.35)
    # the head: a round back joined by tangents to a blunt nose
    a = ang(v)
    b, off = r * 0.41, r * 0.17
    c = pt(cx, cy, off, a + math.pi)
    phi = math.acos(b / (r + off))
    nose = pt(cx, cy, r, a)
    nw = 3.4 if big else 2.2
    back = [pt(*c, b, a + phi + (2 * math.pi - 2 * phi) * i / 28) for i in range(29)]
    n1, n2 = pt(*nose, nw, a + math.pi / 2), pt(*nose, nw, a - math.pi / 2)
    tip = pt(*nose, nw * 0.9, a)
    d = (f"M{n2[0]:.2f},{n2[1]:.2f} Q{tip[0]:.2f},{tip[1]:.2f} {n1[0]:.2f},{n1[1]:.2f} " + " ".join(f"L{x:.2f},{y:.2f}" for x, y in back) + " Z")
    s.raw(f'<g transform="translate(0 {r * 0.045:.2f})">')
    s.path(d, fill="#000000", op=0.5, filt=s.shadow(r * 0.03, r * 0.05 + 1, 0.6))
    s.raw("</g>")
    s.path(d, fill=s.lin([(0, "#4d4f48"), (0.4, "#22231f"), (1, "#0b0c0a")]), stroke="#050505", sw=1)
    s.circle(*c, b * 0.93, stroke=s.lin([(0, "#ffffff", 0.30), (0.45, "#ffffff", 0.02), (1, "#ffffff", 0.0)]), sw=1.1)
    s.circle(*c, b * 0.60, fill=s.lin([(0, "#0e0f0d"), (1, "#3b3d37")]))
    s.circle(*c, b * 0.55, fill=s.rad([(0, "#3a3c36"), (1, "#1c1d1a")], cx=0.45, cy=0.3, r=0.8))
    lw = max(2.2, r * 0.052)
    x0, y0 = pt(cx, cy, r * 0.20, a)
    x1, y1 = pt(cx, cy, r - (5 if big else 3.5), a)
    s.line(x0, y0, x1, y1, "#f6f6ef", lw)


# ------------------------------------------------------------------ the glass
def area(s, a, b, fill, op=1.0):
    s.poly(a + b[::-1], fill=fill, op=op, closed=True)


def shaped(s, xs, lo, i_, o_, base):
    """The input's body, what is put over it and what is taken from it, then the output's line."""
    pin, pout = list(zip(xs, i_)), list(zip(xs, o_))
    flat = [(x, base) for x in xs]
    under = [(x, max(a, b)) for x, a, b in zip(xs, i_, o_)]  # what is left of the input
    area(s, under, flat, s.lin([(0, BODY, 0.70), (1, BODY, 0.24)]))
    runs, cur, up = [], [], None
    for k in range(len(xs)):
        u = o_[k] <= i_[k]
        if u != up and cur:
            runs.append((up, cur + [k]))
            cur = []
        up = u
        cur.append(k)
    runs.append((up, cur))
    for up, ks in runs:
        if len(ks) > 1:
            f = s.lin([(0, LIME, 0.85), (1, LIME, 0.38)]) if up else s.lin([(0, VIOLET, 0.62), (1, VIOLET, 0.42)])
            area(s, [pin[k] for k in ks], [pout[k] for k in ks], f)
    s.poly(pin, stroke="#c4cabb", sw=1.1, op=0.8)
    if T.GLOW:
        s.raw(f'<g filter="{bloom(s, T.GLOW)}" opacity="0.6">')
        s.poly(pout, stroke=LIME, sw=3)
        s.raw("</g>")
    s.poly(pout, stroke=LIME, sw=1.9)


def gain_row(s, xs, ups, downs, mid, half, top):
    y = lambda v: mid - half * v / top  # noqa: E731
    flat = [(x, mid) for x in xs]
    area(s, [(x, y(v)) for x, v in zip(xs, ups)], flat, s.lin([(0, LIME, 0.95), (1, LIME, 0.55)]))
    area(s, [(x, y(v)) for x, v in zip(xs, downs)], flat, s.lin([(0, VIOLET, 0.55), (1, VIOLET, 0.95)]))


def glass(s):
    """One bezel, two windows; the level lines run through both."""
    x, y, w, h = 16, 40, 780, 264
    dark = T.SHADE > 0.2
    s.rect(x, y, w, h, 8, fill="#000000", op=0.5, filt=s.shadow(2, 2.5, 0.55))
    s.rect(x, y, w, h, 8, fill=s.lin([(0, "#262822"), (0.5, "#14150f"), (1, "#0c0d0a")]), stroke="#000000", sw=1)
    s.rect(x + 0.8, y + 0.8, w - 1.6, h - 1.6, 7.4, stroke=s.lin([(0, "#ffffff", 0.32), (0.3, "#ffffff", 0.06), (1, "#ffffff", 0.10)]), sw=1)
    A, B = (x + 7, 458), (x + 471, 302)
    y0, h0 = y + 7, h - 14
    for px, pw in (A, B):
        s.rect(px, y0, pw, h0, 4, fill=s.lin([(0, GLASS_T), (1, GLASS_B)]))
        s.rect(px + 0.5, y0 + 0.5, pw - 1, h0 - 1, 3.5, stroke="#000000", sw=1)
    head, top, base, words, mid, half, foot = y + 26, y + 40, y + 160, y + 177, y + 210, 24, y + 251
    gi, go, gg, rise = test_hit()
    cols = song()
    full = max(1.0, max(go), max(gi), max(c[0] * 10 ** (c[1] / 20) for c in cols)) * 1.06
    yl = lambda v: base - (base - top) * math.sqrt(min(1, v / full))  # noqa: E731
    peak = max(max(map(abs, gg)), max(max(c[1], -c[2]) for c in cols))
    rng = next(v for v in (6, 12, 18, 24) if v >= peak - 1e-6)
    rows = []  # the level's lines, the ones that matter most first, none closer than a word needs
    for d in (0, 24, 12, 6, -12, -24, -6):
        q = yl(10 ** (d / 20))
        if q > top + 3 and base - q > 9 and all(abs(q - yl(10 ** (e / 20))) > 11 for e in rows) and not (d == 6 and 12 in rows):
            rows.append(d)
    ax0, ax1 = A[0] + 48, A[0] + A[1] - 12
    bx0, bx1 = B[0] + 12, B[0] + B[1] - 12
    for a, b in ((ax0, ax1), (bx0, bx1)):
        for d in rows:
            s.line(a, yl(10 ** (d / 20)), b, yl(10 ** (d / 20)), GRID, 1, cap="butt")
        s.line(a, base, b, base, mix(GRID, "#ffffff", 0.16), 1, cap="butt")
        for sg in (-1, 1):
            s.line(a, mid + sg * half, b, mid + sg * half, GRID, 1, cap="butt", dash="2 3")
    for d in rows:
        s.text(ax0 - 8, yl(10 ** (d / 20)) + 4, f"+{d}" if d > 0 else str(d).replace("-", "\u2212"), 11, G_DIM, MONO, 400, "end")
    s.text(ax0 - 8, words, W.gain, 11, G_DIM, SANS, 600, "end", track=0.04)
    for d, t in ((-1, f"+{rng}"), (1, f"\u2212{rng}")):
        s.text(ax0 - 8, mid + d * half + 4, t, 11, G_DIM, MONO, 400, "end")
    s.text(ax0 - 8, mid + 4, "0", 11, G_DIM, MONO, 400, "end")

    # ---- the hit: time opens at its start
    hx = ax0 + 14
    X = lambda ms: hx + (ax1 - hx) * math.sqrt(ms / 1000 / SPAN)  # noqa: E731
    xs = [hx + (ax1 - hx) * k / 160 for k in range(161)]
    for ms, c in ((P.speed, more_less(P.attack)), (min(P.length, 400), more_less(P.sustain))):
        s.rect(hx, top - 6, X(ms) - hx, base - top + 6, 0, fill=s.lin([(0, c, 0.0), (1, c, 0.075)]))
    data_open(s)
    lead = [ax0]
    shaped(s, lead + [hx - 0.01] + xs, 0, [base, base] + [yl(v) for v in gi], [base, base] + [yl(v) for v in go], base)
    gain_row(s, xs, [max(0, v) for v in gg], [min(0, v) for v in gg], mid, half, rng)
    close(s)
    s.line(ax0, mid, ax1, mid, "#6b7565", 1, cap="butt")
    s.line(bx0, mid, bx1, mid, "#6b7565", 1, cap="butt")
    # Speed's and Length's marks, their names in the row between the two pictures
    ends = []
    for name, val, c in ((W.speed, P.speed, more_less(P.attack)), (W.length, P.length, more_less(P.sustain))):
        xx = min(X(min(val, 400)), ax1)
        s.line(xx, top - 2, xx, base, c, 1.2, op=0.75, dash="3 3", cap="butt")
        s.poly([(xx - 4.5, base + 8), (xx + 4.5, base + 8), (xx, base + 1)], fill=c, closed=True)
        w0 = tw(name, 11, SANS, 600, 0.06)  # the value is in the knob's well; here, only which it is
        x0 = xx - 9 - w0 if xx + 9 + w0 > ax1 else xx + 9
        if ends and x0 < ends[-1] + 12:
            x0 = max(xx + 9, ends[-1] + 12)
        s.text(x0, words, name, 11, c, SANS, 600, track=0.06)
        ends.append(x0 + w0)
    for ms in (0, 10, 50, 100, 200, 400):
        s.line(X(ms), foot - 13, X(ms), foot - 10, G_DIM, 1, cap="butt")
        s.text(X(ms), foot + 1, "0" if ms == 0 else f"{ms}" + (" ms" if ms == 400 else ""), 11, G_DIM, MONO, 400, "middle" if ms < 400 else "end")
    # what each knob does to it, in dB, where it does it
    sg = lambda v: f"{'+' if v >= 0 else chr(0x2212)}{abs(v):.1f} dB"  # noqa: E731
    for name, v, d, right in ((W.att, P.attack, rise, False), (W.sus, P.sustain, (min if P.sustain < 0 else max)(gg[60:]), True)):
        if abs(v) > 0.005:  # on the free side of the zero line
            w0 = tw(name, 11, SANS, 600, 0.06) + 7
            w1 = tw(sg(d), 11.5, MONO, 500)
            x0, yy = ax1 - w0 - w1 if right else hx + 8, mid + 17 if d >= 0 else mid - 9
            s.text(x0, yy, name, 11, more_less(d), SANS, 600, track=0.06)
            s.text(x0 + w0, yy, sg(d), 11.5, G_INK, MONO, 500)
    s.text(A[0] + 12, head, W.hit, 11.5, G_DIM, SANS, 600, track=0.1)
    lx = A[0] + A[1] - 12
    for lab, kind in ((W.ch, 2), (W.o, 1), (W.i, 0)):
        lx -= tw(lab, 11.5, SANS, 500)
        s.text(lx, head, lab, 11.5, "#dfe3d6", SANS, 500)
        lx -= 20
        if kind == 2:
            s.poly([(lx, head - 9), (lx + 13, head - 9), (lx, head + 0.5)], fill=LIME, closed=True)
            s.poly([(lx + 13, head - 9), (lx + 13, head + 0.5), (lx, head + 0.5)], fill=VIOLET, closed=True)
        elif kind == 1:
            s.line(lx, head - 4, lx + 14, head - 4, LIME, 2.2)
        else:
            s.rect(lx, head - 9, 13, 9.5, 1, fill=BODY, op=0.6)
            s.line(lx, head - 9, lx + 13, head - 9, "#c4cabb", 1.2, cap="butt")
        lx -= 14

    # ---- the last three seconds
    n = 281  # three seconds of columns (512 samples each)
    cs = cols[-n:]
    xs = [bx0 + (bx1 - bx0) * k / (n - 1) for k in range(n)]
    data_open(s)
    # A column keeps the gain's highest and lowest. Where the input leaps, its peak is the new
    # hit's, so the gain on it is Attack's; elsewhere it is the larger of the two.
    outs = []
    for k, c in enumerate(cs):
        leap = c[0] > 1.4 * cs[max(0, k - 1)][0]
        g = (c[1] if P.attack >= 0 else c[2]) if leap else c[1] if c[1] > -c[2] else c[2]
        outs.append(c[0] * 10 ** (g / 20))
    shaped(s, xs, 0, [yl(c[0]) for c in cs], [yl(v) for v in outs], base)
    gain_row(s, xs, [c[1] for c in cs], [c[2] for c in cs], mid, half, rng)
    close(s)
    s.text(B[0] + 12, head, W.live, 11.5, G_DIM, SANS, 600, track=0.1)
    if P.delta:  # ADR 0195: the picture says what is heard
        bw = tw(W.badge, 11, SANS, 600) + 14
        s.rect(B[0] + B[1] - 8 - bw, head - 13, bw, 18, 3, fill="#24300f", stroke=LIME, sw=1)
        s.text(B[0] + B[1] - 1 - bw, head, W.badge, 11, "#e3f9b8", SANS, 600)
    nx = B[0] + B[1] - 12
    sn = lambda v: "0.0" if abs(v) < 0.05 else f"{'+' if v > 0 else chr(0x2212)}{abs(v):.1f}"  # noqa: E731
    now = f"{sn(max(c[1] for c in cs[-6:]))} / {sn(min(c[2] for c in cs[-6:]))} dB"
    s.text(nx, words, now, 11.5, G_INK, MONO, 500, "end")
    for k, t in ((0, "\u22123 s"), (1, "\u22122 s"), (2, "\u22121 s"), (3, W.now)):
        xx = bx0 + (bx1 - bx0) * k / 3
        s.line(xx, foot - 13, xx, foot - 10, G_DIM, 1, cap="butt")
        s.text(xx, foot + 1, t, 11, G_DIM, MONO, 400, "start" if k == 0 else "end" if k == 3 else "middle")
    for px, pw in (A, B):
        s.rect(px, y0, pw, 30, 4, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ output
def output(s, x, y, w, h):
    plate(s, x, y, w, h)
    my, mh = y + 20, 156
    law = lambda d: 1 - (min(48, -d) / 48) ** 0.72  # noqa: E731  (0 at the top, -48 at the foot)
    ix, ox = x + 14, x + 58
    for mx, lv, lab in ((ix, -5.1, W.m[0]), (ox, -7.4, W.m[1])):
        s.rect(mx, my, 12, mh, 2.5, fill="#070806", stroke="#000000", sw=1)
        n = 31
        for i in range(n):
            f = (i + 0.5) / n
            on = f <= law(lv)
            c = "#ff5a48" if i == n - 1 else "#ffd24d" if i >= n - 5 else LIME
            s.rect(mx + 2, my + mh - 1.5 - (i + 1) * (mh - 3) / n + 0.8, 8, (mh - 3) / n - 1.5, 0.6, fill=c if on else "#1d211a")
        cap(s, mx + 6, my + mh + 17, lab, 11, track=0.04)
    for d in (0, -6, -12, -24, -48):
        yy = my + 2 + (mh - 4) * (1 - law(d))
        yy = max(my + 5, min(my + mh - 4, yy))
        s.text((ix + 12 + ox) / 2, yy + 4, str(d).replace("-", "\u2212"), 11, T.DIM, MONO, 500, "middle")
    cx = x + 123
    cap(s, cx, y + 29, W.output)
    chicken(s, cx, y + 87, 26, 0.5 + P.out / 48, nums=((0, "\u221224"), (0.5, "0"), (1, "+24")), ticks=11, base=0.5, hue=more_less(P.out, True))
    well(s, cx, y + 141, 70, f"{'+' if P.out >= 0 else chr(0x2212)}{abs(P.out):.1f}", "dB")
    kx, ky, kw, kh = x + 14, y + h - 50, w - 28, 34
    lamp(s, kx, ky, kw, kh, W.delta, P.delta, "\u0394")


def lamp(s, x, y, w, h, word, on, sign=None):
    s.rect(x, y + 1.5, w, h, 4, fill="#000000", op=0.35)
    g = (mix(LIME, "#ffffff", 0.22), mix(LIME, "#000000", 0.14)) if on else T.BTN
    if on and T.GLOW:
        s.rect(x, y, w, h, 4, fill=LIME, op=0.4, filt=bloom(s, 5))
    s.rect(x, y, w, h, 4, fill=s.lin([(0, g[0]), (1, g[1])]), stroke="#000000" if T.SHADE > 0.2 or on else T.EDGE, sw=1)
    s.line(x + 4, y + 1.3, x + w - 4, y + 1.3, "#ffffff", 1, op=0.5 if on or T.SHADE < 0.2 else 0.16)
    ink = "#1a220c" if on else T.LABEL
    ww = tw(word, 11.5, SANS, 600)
    x0 = x + w / 2 - ww / 2
    if sign:
        sw = tw(sign, 15, SANS, 600) + 7
        x0 += sw / 2
        s.text(x0 - sw, y + h / 2 + 5.3, sign, 15, ink, SANS, 600)
    s.text(x0, y + h / 2 + 4.2, word, 11.5, ink, SANS, 600)


# ------------------------------------------------------------------ the two knobs and the middle
Y0, H0, AX = 314, 290, 455


def lg(v, a, b):
    return math.log(v / a) / math.log(b / a)


def small(s, cx, name, value, unit, v, nums, base=None, hue=None, dim=False):
    cap(s, cx, AX - 53, name, ink=T.DIM if dim else None)
    chicken(s, cx, AX, 26, v, nums=nums, ticks=11, base=base, hue=hue, dim=dim)
    well(s, cx, AX + 46, 74, value, unit, dim=dim)


def hero(s, x, cx, name, v, ways):
    hue, ink = more_less(v, True), T.ACC_T if v >= 0 else T.SUS_T
    plate(s, x, Y0, 334, H0)
    cap(s, cx, Y0 + 29, name, 15, track=0.2)
    chicken(s, cx, AX, 74, 0.5 + v / 2, nums=((0, "\u2212100"), (0.25, "\u221250"), (0.5, "0"), (0.75, "+50"), (1, "+100")),
            ticks=21, base=0.5, hue=hue)
    wy = Y0 + H0 - 44
    well(s, cx, wy, 104, f"{'+' if v > 0 else chr(0x2212) if v < 0 else ''}{abs(v) * 100:.0f}", "%", 20, 30, ink)
    s.text(cx - 62, wy + 19, ways[0], 11, T.DIM, SANS, 600, "end", track=0.08)
    s.text(cx + 62, wy + 19, ways[1], 11, T.DIM, SANS, 600, track=0.08)


def middle(s, x, w):
    plate(s, x, Y0, w, H0)
    cx = x + w / 2
    cap(s, cx, Y0 + 28, W.band)
    kx, gap = x + 16, 6
    kw = (w - 32 - 2 * gap) / 3
    for i, t in enumerate(W.bands):
        lamp(s, kx + i * (kw + gap), Y0 + 38, kw, 28, t, i == P.band)
    split = P.band > 0
    f = P.xover
    small(s, cx, W.xover, f"{f:.0f}" if f < 1000 else f"{f / 1000:.1f}", "Hz" if f < 1000 else "kHz", lg(f, 40, 8000),
          ((0, "40"), (1, "8k")), base=(0 if P.band == 2 else 1) if split else None, hue=T.ACC, dim=not split)
    wy = Y0 + H0 - 44
    cap(s, cx, wy - 9, W.key)
    s.rect(kx, wy, w - 32, 30, 4, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(kx + 4, wy + 30.6, kx + w - 36, wy + 30.6, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.8)
    if P.side:  # `tel::KEYED`: the key is arriving
        s.circle(kx + 15, wy + 15, 3.6, fill=T.ACC)
    s.text(kx + (26 if P.side else 12), wy + 19.2, W.side if P.side else W.own, 12.5, T.INK, SANS, 500)
    vx = kx + w - 32 - 16
    s.poly([(vx - 5, wy + 13), (vx, wy + 18), (vx + 5, wy + 13)], stroke=T.LABEL, sw=1.6)


def board(theme="slate", lang="en", **st):
    use(theme, lang, **st)
    s = Svg(1000, 640, T.VINYL[0])
    cover = bump(s, *T.VINYL)
    s.rect(0, 0, 1000, 640, fill=cover)
    glass(s)
    output(s, 806, 40, 178, 264)
    hero(s, 16, 142, W.att, P.attack, W.ways[0])
    small(s, 298, W.speed, f"{P.speed:.1f}", "ms", lg(P.speed, 1, 50), ((0, "1"), (1, "50")), base=0, hue=more_less(P.attack, True))
    middle(s, 360, 280)
    hero(s, 650, 858, W.sus, P.sustain, W.ways[1])
    small(s, 702, W.length, f"{P.length:.0f}", "ms", lg(P.length, 20, 1000), ((0, "20"), (1, "1k")), base=0, hue=more_less(P.sustain, True))
    dark = T.SHADE > 0.2
    shell(s, name=W.name, where=W.where, preset=W.preset, status=W.status, latency=W.latency, ink=T.SHELL_INK, dim=T.SHELL_DIM,
          acc=T.ACC, bar=cover, foot=T.FOOT, well=T.SHELL_WELL, edge=T.SHELL_EDGE,
          badge=(s.lin([(0, "#c3f35f"), (1, "#8fc428")]), "#1a220c", "#5d8413") if dark else (s.lin([(0, "#5b8a0a"), (1, "#3f6300")]), "#f7faee", "#2e4a00"),
          out=(W.out, "#5fd08a" if dark else "#1f8a4c", T.SHELL_EDGE))
    return s


def pairs(theme):
    use(theme)
    p = mix(T.PLATE, "#ffffff", 0.05)
    return [("label / plate", T.LABEL, p, 4.5), ("dim / plate", T.DIM, p, 4.5), ("scale / plate", T.SCALE, p, 4.5),
            ("dim scale / plate", T.SCALE_DIM, p, 3), ("value / well", T.INK, T.WELL, 4.5), ("unit / well", T.DIM, T.WELL, 4.5),
            ("attack / well", T.ACC_T, T.WELL, 4.5), ("sustain / well", T.SUS_T, T.WELL, 4.5), ("attack arc / plate", T.ACC, p, 3),
            ("sustain arc / plate", T.SUS, p, 3), ("key / key", T.LABEL, T.BTN[0], 4.5), ("lit key", "#1a220c", mix(LIME, "#000000", .14), 4.5),
            ("glass words", G_DIM, GLASS_T, 4.5), ("violet / glass", VIOLET, GLASS_T, 4.5), ("body / glass", mix(GLASS_T, BODY, .70), GLASS_T, 3),
            ("shell", T.SHELL_INK, T.VINYL[0], 4.5), ("shell place", T.SHELL_DIM, T.VINYL[0], 4.5)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"),
          "paper-es": ("paper", "es"), "split": ("slate", "en")}
SPLIT = dict(attack=-0.35, sustain=0.5, speed=22.0, length=600.0, band=2, xover=180.0, out=1.5, delta=True, side=True)


def before_after():
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"impetus-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"impetus-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    big = lambda im: im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)  # noqa: E731
    for n, i, o, b in (("The glass", 0, (18, 50, 1048, 380), (18, 48, 998, 382)), ("Attack, and what times it", 1, (16, 386, 890, 756), (16, 388, 806, 758)),
                       ("The output", 0, (1042, 52, 1234, 380), (1004, 48, 1234, 382))):
        k = min(1250 / (o[2] - o[0]), 1250 / (b[2] - b[0]), 2.0)
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Impetus: today's code and the new board", rows, OUT / "impetus-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(SPLIT if n == "split" else {}))
        print(n, save(s, f"impetus-{n}"))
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
