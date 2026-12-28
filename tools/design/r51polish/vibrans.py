"""Vibrans — round 51, the polish pass (1000 x 640, the approved pitch ribbon deepened).

What is new, and the data each part needs:

* **The ribbon is a ribbon.** Its two edges are the two channels' pitch (`pitch_at`, as today)
  and between them there is a surface that turns over where they cross: violet where the left
  is above, amber where the right is. Stereo is now something seen: 0 degrees is one line.
* **Its clock starts at the note.** Today 0 is the picture's left end, so a rise of 400 ms ends
  at 0.52 s on the axis. Here the note is 0 and the rise ends at 0.40.
* **The measures stand in one line over it**, as on a drawing: the rise, one cycle, the depth,
  each over the knob that sets it. None covers the ribbon. The cycle goes crest to crest (today
  it starts at a crossing), and it is the one the playhead turns in (`PHASE_L`, `PHASE_R`).
* **Mix is seen**: the dry note is a straight line at 0 ct, as strong as its share.
* Names, centres and wells on one line each; Depth leads; every knob has its scale.

    python vibrans.py [night slate paper es paper-es sync]
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (HEADER, OUT, TODAY, WORK, Image, Svg, bloom, check, close, contrast, data_open, save, sheet,
                       shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

THEMES = {
    "slate": dict(DARK=1, GLOW=0.34, DECK="#101019", CARD="#24243a", EDGE="#08080e", ACC="#a89bff", ACC_T="#b9afff", INK="#e6e6f5",
                  LABEL="#c9c9e0", DIM="#a3a3c8", LCD=("#20224c", "#12132b"), LCD_EDGE="#05050a", GL=("#1b1c38", "#121327"),
                  GRID="#2d3065", GRID_HI="#4a4f9c", AX="#a5a9e2", L_INK="#ececfa", FACE=("#8f80ff", "#ffa748"), FOP=(.50, .56),
                  WAVE="#b3a7ff", WAVE2="#ffb35c", WELL="#0b0b16", WELL_EDGE="#000000", TRACK="#3a3a5e", BODY=("#3b3b5c", "#1b1b2e"),
                  RIM="#5c5c88", BTN=("#35355a", "#242440"), ON=("#b6abff", "#8f80f0"), ON_INK="#14142a", RULE="#6c6eb6", SCALE="#b7b9e8", SHADE=.4,
                  BAR=("#2b2b40", "#1a1a29"), FOOT="#1d1d2c", SHELL_INK="#dedeec", SHELL_DIM="#b9b9cf", SHELL_WELL="#11111c", SHELL_EDGE="#08080e"),
    "paper": dict(DARK=0, GLOW=0, DECK="#dcdbe8", CARD="#ecebf5", EDGE="#a09fbf", ACC="#5a45d0", ACC_T="#4a35c0", INK="#191a33",
                  LABEL="#2f3052", DIM="#53557b", LCD=("#f8f7ff", "#e9e7f8"), LCD_EDGE="#8d8bb8", GL=("#e4e2f4", "#d8d6ec"),
                  GRID="#d3d1ec", GRID_HI="#a5a2d6", AX="#4a4c8a", L_INK="#1d1e45", FACE=("#7c69e6", "#e08a3c"), FOP=(.40, .42),
                  WAVE="#5a45d0", WAVE2="#a84806", WELL="#fbfbff", WELL_EDGE="#8d8bb8", TRACK="#bcbada", BODY=("#50507a", "#262640"),
                  RIM="#7a7aa8", BTN=("#fbfaff", "#e3e1f1"), ON=("#6a55e0", "#4c38be"), ON_INK="#ffffff", RULE="#7b79a8", SCALE="#3a3c6a", SHADE=.16,
                  BAR=("#d6d5e2", "#c3c2d2"), FOOT="#eae9f3", SHELL_INK="#242540", SHELL_DIM="#4a4b68", SHELL_WELL="#d3d2e2", SHELL_EDGE="#a09fbf"),
    "night": dict(DARK=1, GLOW=0.62, DECK="#08080d", CARD="#151526", EDGE="#000000", ACC="#a89bff", ACC_T="#b9afff", INK="#e1e1f2",
                  LABEL="#c0c0da", DIM="#9a9ac0", LCD=("#15173a", "#0a0b1d"), LCD_EDGE="#000000", GL=("#121330", "#0a0b1b"),
                  GRID="#232655", GRID_HI="#40458c", AX="#9a9edc", L_INK="#e6e6f6", FACE=("#8272ff", "#ff9c38"), FOP=(.48, .50),
                  WAVE="#b3a7ff", WAVE2="#ffb35c", WELL="#05050c", WELL_EDGE="#000000", TRACK="#31315a", BODY=("#2f2f4e", "#131322"),
                  RIM="#4c4c78", BTN=("#29294a", "#19192f"), ON=("#ab9fff", "#8474e6"), ON_INK="#101024", RULE="#5559a0", SCALE="#aeb0e2", SHADE=.55,
                  BAR=("#1a1a2a", "#0f0f1a"), FOOT="#0f0f19", SHELL_INK="#d3d3e4", SHELL_DIM="#a5a5bf", SHELL_WELL="#07070d", SHELL_EDGE="#000000"),
}
WORDS = {
    "en": dict(name="Vibrans vibrato", where="(Insert 3 · Strip 6 · Chords)", preset="Default", status="Point at a control to see what it does", lat="No latency",
               out="OUT", title="Pitch on a held note", l="Left", r="Right", dry="Dry", heard="Note heard", cents="cents", on="Note on", rise="Rise", cycle="One cycle", dotted="D",
               rate="Rate", depth="Depth", boxes=("Motion", "Vibrato", "Output"), clock="Clock", free="Free", sync="Sync", shape="Shape",
               shapes=("Sine", "Triangle"), stereo="Stereo", mix="Mix", level="Output", idle="Depth is 0 ct: the sound passes untouched"),
    "es": dict(name="Vibrans vibrato", where="(Inserto 3 · Canal 6 · Acordes)", preset="Predeterminado", status="Señala un control para ver qué hace", lat="Sin latencia",
               out="SAL", title="Tono de una nota sostenida", l="Izquierdo", r="Derecho", dry="Directo", heard="Nota que suena", cents="cents", on="Nota", cycle="Un ciclo", dotted="P",
               rise="Subida", rate="Velocidad", depth="Profundidad", boxes=("Movimiento", "Vibrato", "Salida"), clock="Reloj", free="Libre",
               sync="Tempo", shape="Forma", shapes=("Seno", "Triángulo"), stereo="Estéreo", mix="Mezcla", level="Salida",
               idle="Profundidad en 0 ct: el sonido pasa intacto"),
}
DIVS = ("8/1", "4/1", "2/1", "1/1", "1/2D", "1/2", "1/4D", "1/2T", "1/4", "1/8D", "1/4T", "1/8", "1/16D", "1/8T", "1/16", "1/16T", "1/32")
BEATS = (32, 16, 8, 4, 3, 2, 1.5, 4 / 3, 1, .75, 2 / 3, .5, .375, 1 / 3, .25, 1 / 6, .125)
T = W = P = None


class Th(dict):
    __getattr__ = dict.__getitem__


BASE = dict(sync=False, div=11, tempo=120.0, rate=5.5, shape=0, rise=400.0, depth=35.0, spread=30.0, mix=1.0, out=0.0, note=("A4", "440.3"), phase=0.70)
OTHER = dict(sync=True, div=11, tempo=104.0, shape=1, rise=900.0, depth=70.0, spread=90.0, mix=0.6, out=-1.5, note=("E3", "164.8"), phase=0.62)


def use(theme, lang="en", **st):
    global T, W, P
    T, W, P = Th(THEMES[theme]), Th(WORDS[lang]), Th({**BASE, **st})


# ------------------------------------------------------------------ the unit's own law
def hz():
    return P.tempo / 60 / BEATS[P.div] if P.sync else P.rate


def pitch(c):
    """`vibrans::pitch_at`: the delay's slope, -1 to 1 of the depth."""
    if P.shape == 1:
        return -1.0 if (c + .25) % 1 < .5 else 1.0
    return -math.cos(math.tau * c)


LCD = (28, 68, 944, 292)
GLASS = (28, 368, 944, 228)
PX0, PX1, CY, H = 80, 956, 217, 105
RISE_X, RATE_X, DEPTH_X, STEREO_X, MIX_X, OUT_X = 330, 492, 680, 218, 813, 914
NAME_Y, CEN, WY = 414, 494, 576


class Geo:
    """Where the note lies: its time across, its scale, the cycle that is measured, the arrow."""

    def __init__(self):
        f, rise = hz(), P.rise / 1000
        self.f, self.rise = f, rise
        self.total = max(1.4, (rise + 0.12) / 0.62, rise + 0.12 + 1.75 / f)
        self.lead = self.total * 0.085
        self.cents = 100 if P.depth > 48 else 50
        self.k = H / self.cents
        self.reach = P.depth * self.k
        px = (PX1 - PX0) / self.total
        best = None
        for n in range(0, 4000):
            a = (n / 2 + (.25 if P.shape else 0)) / f
            b = a + 1 / f
            if b > self.total - self.lead - 0.004 and best:
                break
            if (a - rise) * px < 7:
                continue
            d = abs((self.x(a) + self.x(b)) / 2 - RATE_X)
            if best is None or d < best[0]:
                best = (d, a, b)
            if b > self.total - self.lead:
                break
        self.a, self.b = best[1:]
        end = self.x(rise)
        a, b = self.x(self.a), self.x(self.b)
        self.dx = DEPTH_X
        if end > DEPTH_X - 12 or a - 14 < DEPTH_X < b + 14:  # full depth, clear of the measured turn
            self.dx = min(PX1 - 8, b + 22)

    def x(self, t):
        return PX0 + (PX1 - PX0) * (t + self.lead) / self.total

    def env(self, t):
        return 0 if t < 0 else 1 if self.rise <= 0 else min(1, t / self.rise)


# ------------------------------------------------------------------ the parts
def label(s, x, y, t, anchor="middle", size=11.5, ink=None, track=.11):
    s.text(x, y, t, size, ink or T.LABEL, SANS, 600, anchor, track=track, upper=True)


def value(s, x, y, num, unit, size=13, ink=None, dim=None, anchor="middle", us=None):
    """A number and its unit, 3 points apart, as one."""
    us = us or max(11, size - 2)
    if unit == "°":
        num, unit = num + unit, ""
    a, b = tw(num, size, MONO, 500), tw(unit, us, SANS) if unit else -3.2
    x0 = x - (a + 3.2 + b) / 2 if anchor == "middle" else x
    s.text(x0, y, num, size, ink or T.INK, MONO, 500)
    if unit:
        s.text(x0 + a + 3.2, y, unit, us, dim or T.DIM, SANS)
    return a + 3.2 + b


def well(s, cx, w, num, unit, size=13, h=24):
    s.rect(cx - w / 2, WY - h / 2, w, h, 4, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(cx - w / 2 + 4, WY + h / 2 + 1, cx + w / 2 - 4, WY + h / 2 + 1, "#ffffff", 1, op=.10 if T.DARK else .7)
    value(s, cx, WY + size * .35, num, unit, size)


def knob(s, cx, r, v, marks, minor=0, start=0.0):
    """Vibrans's own: a glass dome with one dot of light, in a ring that fills."""
    cy = CEN
    for i in range(minor + 1 if minor else 0):
        a = ang(i / minor)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 9, a), T.SCALE, 1, op=.62)
    for m, word in marks:
        a = ang(m)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 11, a), T.SCALE, 1.4)
        hw = tw(word, 11, MONO, 500) / 2
        rr = r + 15 + abs(math.cos(a)) * hw + abs(math.sin(a)) * 5
        lx, ly = pt(cx, cy, rr, a)
        s.text(lx, ly + 4, word, 11, T.SCALE, MONO, 500, "middle")
    sw = 5 if r > 45 else 4 if r > 30 else 3.4
    s.path(arc(cx, cy, r, ang(0), ang(1)), stroke=T.TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - start) > 1e-4:
        d = arc(cx, cy, r, ang(min(v, start)), ang(max(v, start)))
        if T.GLOW:
            s.path(d, stroke=T.ACC, sw=sw + 1, op=T.GLOW, filt=bloom(s, 3), extra=' stroke-linecap="round"')
        s.path(d, stroke=T.ACC, sw=sw, extra=' stroke-linecap="round"')
    b = r - sw / 2 - 4
    s.circle(cx, cy + 2, b, fill="#000000", op=T.SHADE * .8, filt=bloom(s, 3))
    s.circle(cx, cy, b, fill=s.lin([(0, T.BODY[0]), (1, T.BODY[1])]))
    s.circle(cx, cy, b - .6, stroke=s.lin([(0, T.RIM), (.45, T.RIM, .25), (1, "#000000", .3)]), sw=1.2)
    s.circle(cx, cy, b * .80, fill=s.rad([(0, "#ffffff", .10), (.7, "#ffffff", .02), (1, "#ffffff", 0)], cx=.42, cy=.2, r=.8))
    a = ang(v)
    dx, dy = pt(cx, cy, b * .68, a)
    d = 4.6 if r > 45 else 4 if r > 30 else 2.9
    if T.GLOW:
        s.circle(dx, dy, d + 2, fill="#ffffff", op=T.GLOW * .7, filt=bloom(s, 2.4))
    s.circle(dx, dy, d, fill="#ffffff")


def key(s, x, y, w, h, on, word, glyph=None):
    if on:
        if T.GLOW:
            s.rect(x, y, w, h, 4, fill=T.ACC, op=T.GLOW * .45, filt=bloom(s, 4))
        s.rect(x, y, w, h, 4, fill=s.lin([(0, T.ON[0]), (1, T.ON[1])]))
    else:
        s.rect(x, y, w, h, 4, fill=s.lin([(0, T.BTN[0]), (1, T.BTN[1])]), stroke=T.WELL_EDGE, sw=1)
        s.line(x + 4, y + 1.4, x + w - 4, y + 1.4, "#ffffff", .8, op=.12 if T.DARK else .9)
    ink = T.ON_INK if on else T.LABEL
    if glyph is not None:
        gx, gy, gw, gh = x + 13, y + h * .36, w - 26, 9
        if glyph == 0:
            pts = [(gx + gw * i / 40, gy - gh * math.sin(math.tau * i / 40)) for i in range(41)]
        else:
            pts = [(gx, gy), (gx + gw * .25, gy - gh), (gx + gw * .75, gy + gh), (gx + gw, gy)]
        s.poly(pts, stroke=ink, sw=1.8)
        s.text(x + w / 2, y + h - 9, word, 11, ink, SANS, 600, "middle")
    else:
        s.text(x + w / 2, y + h / 2 + 4.1, word, 11.5, ink, SANS, 600, "middle")


def dim_line(s, x0, x1, y, ink, sw=1.3):
    s.line(x0, y, x1, y, ink, sw, cap="butt")
    for x in (x0, x1):
        s.line(x, y - 4, x, y + 4, ink, sw, cap="butt")


def faces(s, xs, a, b):
    """The surface between the two channels: a polygon from each crossing to the next, in the
    colour of the channel that is above."""
    up, down, run, side = [], [], [], None
    for i in range(len(xs)):
        d = b[i] - a[i]
        now = None if abs(d) < 1e-6 else d > 0
        if side is not None and now is not None and now != side:
            j = i - 1
            d0 = b[j] - a[j]
            u = d0 / (d0 - d) if d0 != d else 0
            xc, yc = xs[j] + (xs[i] - xs[j]) * u, a[j] + (a[i] - a[j]) * u
            run.append((xc, yc, yc))
            (up if side else down).append(run)
            run = [(xc, yc, yc)]
        if now is not None:
            side = now
        run.append((xs[i], a[i], b[i]))
    if side is not None:
        (up if side else down).append(run)
    for runs, ink, op in ((up, T.FACE[0], T.FOP[0]), (down, T.FACE[1], T.FOP[1])):
        d = "".join("M" + " L".join(f"{x:.1f},{y:.2f}" for x, y, _ in r) + " L" + " L".join(f"{x:.1f},{y:.2f}" for x, _, y in reversed(r)) + "Z"
                    for r in runs if len(r) > 1)
        if d:
            s.path(d, fill=s.lin([(0, mix(ink, "#ffffff", .30), op), (.5, ink, op * .72), (1, mix(ink, "#000000", .25), op)], 0, CY - 100, 0, CY + 100, "userSpaceOnUse"))


def lcd(s):
    x, y, w, h = LCD
    g = Geo()
    top = CY - H - 6
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill=T.LCD_EDGE)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, T.LCD[0]), (1, T.LCD[1])]))
    if T.DARK:  # the pane lies under the card's edge, and it is lit from behind
        s.rect(x, y, w, h, 4, fill=s.rad([(0, "#6f66e8", .16), (1, "#6f66e8", 0)], cx=.5, cy=.5, r=.55))
    s.rect(x, y, w, 9, 4, fill=s.lin([(0, "#000000", .30 if T.DARK else .10), (1, "#000000", 0)]))
    # the ground: cents and seconds from the note
    for q in (-1, -.5, 0, .5, 1):
        yy = CY - q * H
        s.line(PX0, yy, PX1, yy, T.GRID_HI if q == 0 else T.GRID, 1, cap="butt")
        c = q * g.cents
        s.text(PX0 - 10, yy + 4, "0" if q == 0 else f"{'+' if c > 0 else '−'}{abs(c):.0f}", 11, T.AX, MONO, 500, "end")
    s.text(PX0 - 10, y + 22, W.cents, 11, T.AX, SANS, 400, "end")
    step = next(v for v in (.1, .2, .25, .5, 1, 2, 5, 10, 20, 30, 60) if (g.total - g.lead) / v <= 7.2)
    n = 0
    while n * step <= g.total - g.lead + 1e-6:
        t = n * step
        xx = g.x(t)
        if n:
            s.line(xx, top + 6, xx, CY + H, T.GRID, 1, cap="butt")
        num = "0" if n == 0 else f"{t:.2f}" if step == .25 else f"{t:.1f}" if step < 1 else f"{t:.0f}"
        if xx < PX1 - 12:
            value(s, xx, y + h - 11, num, "s", 11, T.AX, T.AX, us=11)
        n += 1
    data_open(s)
    # the turn of the wave that is measured
    if P.depth > 0:
        s.rect(g.x(g.a), CY - H, g.x(g.b) - g.x(g.a), 2 * H, 0, fill=T.ACC, op=.10 if T.DARK else .09)
    N = 5000
    ts = [-g.lead + g.total * i / N for i in range(N + 1)]
    xs = [g.x(t) for t in ts]
    e = [g.env(t) * g.reach for t in ts]
    la = [CY - (pitch(t * g.f) * v if t >= 0 else 0) for t, v in zip(ts, e)]
    ra = [CY - (pitch(t * g.f + P.spread / 360) * v if t >= 0 else 0) for t, v in zip(ts, e)]
    wet = .30 + .70 * P.mix
    if P.depth > 0:
        i0 = next(i for i, t in enumerate(ts) if t >= 0)
        hi, lo = [(a, CY - v) for a, v in zip(xs[i0:], e[i0:])], [(a, CY + v) for a, v in zip(xs[i0:], e[i0:])]
        s.poly(hi + lo[::-1], fill=T.WAVE, op=.07 if T.DARK else .06, closed=True)
        for p in (hi, lo):
            s.poly(p, stroke=T.WAVE, sw=1, op=.55)
    # the ribbon: its shadow, its two faces, its two edges
    s.raw(f'<g opacity="{wet:.2f}">')
    if P.spread > 0 and P.depth > 0:
        faces(s, xs, la, ra)
        s.poly(list(zip(xs, ra)), stroke=T.WAVE2, sw=1.8)
    if T.GLOW:
        s.raw(f'<g opacity="{T.GLOW}" filter="{bloom(s, 4)}">')
        s.poly(list(zip(xs, la)), stroke=T.ACC, sw=4)
        s.raw("</g>")
    s.poly(list(zip(xs, la)), stroke=T.WAVE, sw=2.8)
    close(s)
    if P.mix < 1:
        s.line(g.x(0), CY, PX1, CY, T.L_INK, 2.2, op=round(.25 + .75 * (1 - P.mix), 2))
    # the note's start
    s.line(g.x(0), CY - H, g.x(0), CY + H + 6, T.L_INK, 1.2, op=.75, dash="3 3.5", cap="butt")
    close(s)
    label(s, g.x(0) - 8, CY + H - 8, W.on, "end", 11, T.AX)  # before the note, where the ribbon is flat
    if P.depth <= 0:
        s.text((g.x(0) + PX1) / 2, 90, W.idle, 12, T.L_INK, SANS, 400, "middle")
        handle(s, g)
        return
    measures(s, g)
    # now: the two channels at the unit's phase, in the turn that is measured
    if P.note:
        c0 = g.a * g.f
        c = math.floor(c0) + P.phase
        c += c < c0
        c -= c > c0 + 1
        xx = g.x(c / g.f)
        s.line(xx, CY - H, xx, CY + H, T.L_INK, 1.2, op=.8, cap="butt")
        if P.spread > 0:
            bead(s, xx, CY - pitch(c + P.spread / 360) * g.reach, T.WAVE2, 4)
        bead(s, xx, CY - pitch(c) * g.reach, T.WAVE, 4.8)
    handle(s, g)


def bead(s, x, y, ink, r):
    if T.GLOW:
        s.circle(x, y, r + 3, fill=ink, op=T.GLOW, filt=bloom(s, 3))
    s.circle(x, y, r + 1.4, fill=T.LCD[1] if T.DARK else "#ffffff")
    s.circle(x, y, r, fill=mix(ink, "#ffffff", .35) if T.DARK else ink)


def handle(s, g):
    x, y = g.x(g.rise), CY - g.reach
    s.circle(x, y, 8.5, fill=T.WAVE, op=.28)
    s.circle(x, y, 5, fill="#ffffff", stroke=T.ACC, sw=2.4)


def measures(s, g):
    """The three measures in one line over the note: the rise, one cycle, the depth."""
    ly, ty = 100, 90
    a, b = g.x(g.a), g.x(g.b)
    long = (f"{1000 / g.f:.0f}", "ms") if 1000 / g.f < 9999.5 else (f"{1 / g.f:.1f}", "s")
    cyc = [(W.cycle, DIVS[P.div].replace("D", W.dotted), ""), ("", *long)] if P.sync else [(W.cycle, *long)]
    items = [("cycle", (a + b) / 2, cyc), ("depth", g.dx, [(W.depth, f"±{P.depth:.0f}", "ct")])]
    if g.rise > 0:
        items.append(("rise", (g.x(0) + g.x(g.rise)) / 2, [(W.rise, f"{P.rise:.0f}", "ms")]))

    def wide(parts):
        w = 0
        for i, (n, v, u) in enumerate(parts):
            w += (tw(n.upper(), 11, SANS, 600, .09) + 7 if n else 0) + tw(v, 12, MONO, 500) + (3.2 + tw(u, 11, SANS) if u else 0) + (12 if i else 0)
        return w

    items.sort(key=lambda i: i[1])
    ws = [wide(i[2]) for i in items]
    cs = [min(max(i[1], PX0 + w / 2), PX1 - w / 2) for i, w in zip(items, ws)]
    for _ in range(40):  # they make room for each other
        for i in range(len(cs) - 1):
            over = cs[i] + ws[i] / 2 + 22 - (cs[i + 1] - ws[i + 1] / 2)
            if over > 0:
                left = min(over / 2, cs[i] - ws[i] / 2 - PX0)
                cs[i] -= left
                cs[i + 1] += over - left
        cs[-1] = min(cs[-1], PX1 - ws[-1] / 2)
    for (what, _, parts), c, w in zip(items, cs, ws):
        x = c - w / 2
        for i, (n, v, u) in enumerate(parts):
            x += 12 if i else 0
            if n:
                label(s, x, ty, n, "start", 11, T.AX, .09)
                x += tw(n.upper(), 11, SANS, 600, .09) + 7
            x += value(s, x, ty, v, u, 12, T.L_INK, T.AX, "start", 11)
            x += 0 if u else 3.2
    if g.rise > 0:
        dim_line(s, g.x(0), g.x(g.rise), ly, T.WAVE)
        s.line(g.x(g.rise), ly + 4, g.x(g.rise), CY - g.reach - 9, T.WAVE, 1, op=.5, cap="butt")
    dim_line(s, a, b, ly, T.L_INK)
    x, y0, y1 = g.dx, CY - g.reach, CY + g.reach
    s.line(x, ly - 3, x, y0, T.L_INK, 1, op=.45, cap="butt")
    s.line(x, y0 + 1, x, y1 - 1, T.LCD[1] if T.DARK else "#ffffff", 5, op=.7, cap="butt")
    s.line(x, y0 + 1, x, y1 - 1, T.L_INK, 1.6, cap="butt")
    if g.reach > 7:
        for yy, d in ((y0, 6), (y1, -6)):
            s.poly([(x - 4, yy + d), (x, yy), (x + 4, yy + d)], stroke=T.L_INK, sw=1.6)


def notch(s, x):
    y = GLASS[1]
    s.poly([(x - 8, y - 1), (x + 8, y - 1), (x, y + 8.5)], fill=T.LCD_EDGE, closed=True)
    s.poly([(x - 5, y), (x + 5, y), (x, y + 6)], fill=T.ACC, closed=True)


def head(s, x0, x1, word):
    w = tw(word.upper(), 11.5, SANS, 600, .17)
    c = (x0 + x1) / 2
    s.text(c, 391, word, 11.5, T.LABEL, SANS, 600, "middle", track=.17, upper=True)
    for a, b in ((x0, c - w / 2 - 12), (c + w / 2 + 12, x1)):
        s.line(a, 387, b, 387, T.RULE, 1, op=.6, cap="butt")


def glass(s):
    x, y, w, h = GLASS
    s.rect(x, y, w, h, 4, fill=s.lin([(0, T.GL[0]), (1, T.GL[1])]), stroke=T.LCD_EDGE, sw=1.4)
    s.line(x + 4, y + 1.4, x + w - 4, y + 1.4, "#ffffff", 1, op=.09 if T.DARK else .75)
    for c in (RISE_X, RATE_X, DEPTH_X):
        notch(s, c)
    head(s, 40, 264, W.boxes[0])
    head(s, 288, 746, W.boxes[1])
    head(s, 770, 960, W.boxes[2])
    # motion
    label(s, 40, NAME_Y, W.clock, "start")
    for i, t in enumerate((W.free, W.sync)):
        key(s, 40 + i * 64, 424, 60, 28, P.sync == bool(i), t)
    label(s, 40, 508, W.shape, "start")
    for i, t in enumerate(W.shapes):
        key(s, 40 + i * 64, 520, 60, 68, P.shape == i, t, i)
    label(s, STEREO_X, NAME_Y, W.stereo)
    knob(s, STEREO_X, 26, P.spread / 180, ((0, "0"), (.5, "90"), (1, "180")), 4)
    well(s, STEREO_X, 72, f"{P.spread:.0f}", "°")
    # the vibrato
    label(s, RISE_X, NAME_Y, W.rise)
    knob(s, RISE_X, 26, P.rise / 2000, ((0, "0"), (.5, "1 s"), (1, "2 s")), 4)
    well(s, RISE_X, 78, f"{P.rise:.0f}", "ms")
    label(s, RATE_X, NAME_Y, W.rate, size=12)
    if P.sync:
        knob(s, RATE_X, 40, P.div / 16, tuple((i / 16, DIVS[i]) for i in (0, 3, 8, 14, 16)), 16)
        well(s, RATE_X, 96, DIVS[P.div].replace("D", W.dotted), "", 16, 26)
    else:
        at = lambda v: math.log(v / .2) / math.log(75)  # noqa: E731
        knob(s, RATE_X, 40, at(P.rate), ((0, "0.2"), (at(.5), "0.5"), (at(2), "2"), (at(5), "5"), (1, "15")))
        well(s, RATE_X, 96, f"{P.rate:.2f}", "Hz", 16, 26)
    label(s, DEPTH_X, NAME_Y, W.depth, size=12.5, ink=T.INK, track=.13)
    knob(s, DEPTH_X, 50, P.depth / 100, ((0, "0"), (.25, "25"), (.5, "50"), (.75, "75"), (1, "100")), 20)
    well(s, DEPTH_X, 112, f"{P.depth:.0f}", "ct", 20, 30)
    # the output
    label(s, MIX_X, NAME_Y, W.mix)
    knob(s, MIX_X, 26, P.mix, ((0, "0"), (.5, "50"), (1, "100")), 4)
    well(s, MIX_X, 72, f"{P.mix * 100:.0f}", "%")
    label(s, OUT_X, NAME_Y, W.level)
    knob(s, OUT_X, 26, (P.out + 24) / 48, ((0, "−24"), (.5, "0"), (1, "+24")), 4, .5)
    well(s, OUT_X, 78, "0.0" if P.out == 0 else f"{'+' if P.out > 0 else '−'}{abs(P.out):.1f}", "dB")


def board(theme="slate", lang="en", **st):
    use(theme, lang, **st)
    s = Svg(1000, 640, T.DECK)
    s.rect(16, 38, 968, 566, 7, fill="#000000", op=T.SHADE, filt=bloom(s, 3))
    s.rect(16, 38, 968, 566, 7, fill=s.lin([(0, mix(T.CARD, "#ffffff", .05)), (1, mix(T.CARD, "#000000", .10))]), stroke=T.EDGE, sw=1)
    s.line(22, 39.4, 978, 39.4, "#ffffff", 1, op=.10 if T.DARK else .8)
    # the title, the two channels, the note
    s.rect(28, 48, 3, 11, 1.2, fill=T.ACC)
    s.text(38, 58, W.title, 11.5, T.LABEL, SANS, 600, track=.13, upper=True)
    s.rect(838, 43, 134, 21, 4, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    if P.note:
        s.text(850, 58, P.note[0], 13, T.INK, MONO, 600)
        w = tw(P.note[1], 12, MONO, 500) + 3.2 + tw("Hz", 11, SANS)
        value(s, 962 - w, 58, P.note[1], "Hz", 12, T.DIM, T.DIM, "start", 11)
    else:
        s.text(905, 58, "—", 13, T.DIM, MONO, 500, "middle")
    s.text(828, 58, W.heard, 11.5, T.DIM, SANS, 400, "end")
    x = 828 - tw(W.heard, 11.5, SANS) - 30
    for ink, word in ([(T.L_INK, W.dry)] if P.mix < 1 else []) + [(T.WAVE2, W.r), (T.WAVE, W.l)]:
        w = tw(word, 11.5, SANS)
        s.text(x, 58, word, 11.5, T.LABEL, SANS, 400, "end")
        s.line(x - w - 20, 54, x - w - 8, 54, ink, 3)
        x -= w + 38
    lcd(s)
    glass(s)
    shell(s, name=W.name, where=W.where, preset=W.preset, status=W.status, latency=W.lat, ink=T.SHELL_INK, dim=T.SHELL_DIM, acc=T.ACC,
          bar=s.lin([(0, T.BAR[0]), (1, T.BAR[1])]), foot=T.FOOT, well=T.SHELL_WELL, edge=T.SHELL_EDGE, caps=False,
          out=(W.out, "#3fbf74" if T.DARK else "#1f8a4c", T.SHELL_EDGE))
    return s


def pairs(theme):
    use(theme)
    lt, lb = T.LCD
    return [("label on glass", T.LABEL, T.GL[0], 4.5), ("dim in well", T.DIM, T.WELL, 4.5), ("dim on card", T.DIM, T.CARD, 4.5), ("scale", T.SCALE, T.GL[1], 4.5),
            ("axis top", T.AX, lt, 4.5), ("axis bottom", T.AX, lb, 4.5), ("measure", T.L_INK, lt, 4.5), ("left", T.WAVE, lt, 3), ("right", T.WAVE2, lt, 3),
            ("arc", T.ACC, T.GL[0], 3), ("on key", T.ON_INK, T.ON[1], 4.5), ("off key", T.LABEL, T.BTN[0], 4.5), ("shell", T.SHELL_INK, T.BAR[0], 4.5),
            ("shell dim", T.SHELL_DIM, T.BAR[0], 4.5), ("dry", T.L_INK, lb, 3)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"), "paper-es": ("paper", "es"), "sync": ("slate", "en")}


def before_after():
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"vibrans-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"vibrans-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    for n, i, o, b in (("The ribbon", 0, (18, 50, 1234, 452), (18, 46, 1234, 452)), ("The ribbon on Paper", 1, (18, 50, 1234, 452), (18, 46, 1234, 452)),
                       ("The controls", 0, (18, 452, 1234, 756), (18, 452, 1234, 756))):
        k = 1250 / (o[2] - o[0])
        big = lambda im: im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)  # noqa: E731
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Vibrans: today's code and the new board", rows, OUT / "vibrans-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(OTHER if n == "sync" else {}))
        print(n, save(s, f"vibrans-{n}"))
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
