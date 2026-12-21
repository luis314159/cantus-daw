"""Terminus (the limiter, 1000 × 640) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/dynamics.rs TERMINUS): a modern brickwall's flat graphite with a red
cast (Material::Matte), the ceiling a red line, the waveform and what is cut behind dark glass
(Display::Glass), value rings without bodies (KnobShape::Arc), pills, mono readouts, a stripe
(Plate::Stripe).

A «El techo» (pick): the ceiling is the horizon of the picture — one dark glass, one dB scale:
    the output under the red line, and above it, hatched red, exactly what the limiter takes
    away (the input after the gain, over the ceiling; the reduction decays at the release), the
    cut of each bar printed under it. Under the glass the delivery as a horizontal loudness
    ruler: the platform's target a lit mark, the integrated loudness and the short-term and
    momentary pointers on it, the over in red, the verdict and one small table (now, song,
    selection). The deck: Gain and Ceiling the two heroes, Style with its engine's words, the
    output pills, the seven settings as small rings.
B «El objetivo»: the target as a big round loudness dial (integrated needle, target mark, the
    over in red) between Gain and Ceiling; a slim history strip under it.
"""
import math
import random

from common5 import frame, standard_sheets, data_open, data_close, tw
import common5 as _c5
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well  # noqa: F401

UNIT = "terminus"
NAME_ES = "Terminus (limitador)"
DIRS = {"A": "«El techo»", "B": "«El objetivo»"}
PICK = "A"
W, H = 1000, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c5.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The glass is dark in every theme (Display::Glass).
GLASS = "#120b0d"
GLASS_HI = "#1d1417"
GRID = "#3a292d"
G_INK = "#f6e7e6"
G_DIM = "#c7aaab"
RED = "#ff5f56"
RED_HI = "#ffb3ac"
WAVE = "#8fb0c4"
LOUD = "#b6e06a"
AMBER = "#ffd166"
SEL = "#9a94ff"

THEMES = {
    "slate": dict(GLOW=0, CASE=("#3a2d2f", "#2a2022"), PLATE="#3f3234", EDGE="#170f10", INK="#fdf1ef",
                  LABEL="#f3dedb", DIM="#d3b6b3", ACC="#ff8f87", ACC_T="#ffa59e", STRIPE="#ff5f56",
                  TRACK="#5e4a4c", DISC="#2a2022", RIM="#b1908d", POINTER="#fdf1ef", WELL="#160e10",
                  WELL_EDGE="#000000", PILL="#33282a", PILL_ON="#ffb0aa", PILL_ON_INK="#2a0d0b",
                  PILL_INK="#f3dedb", RULE="#5b4749", SHADE=0.45),
    "paper": dict(GLOW=0, CASE=("#f4e8e7", "#e6d5d4"), PLATE="#faf1f0", EDGE="#c9aeac", INK="#2b1113",
                  LABEL="#3c1b1d", DIM="#6f4a4b", ACC="#b3261e", ACC_T="#9d1f18", STRIPE="#c62e25",
                  TRACK="#dcc5c3", DISC="#fffaf9", RIM="#8a5f5e", POINTER="#2b1113", WELL="#ffffff",
                  WELL_EDGE="#b98f8c", PILL="#f1e2e0", PILL_ON="#b3261e", PILL_ON_INK="#ffffff",
                  PILL_INK="#3c1b1d", RULE="#cfb4b2", SHADE=0.12),
    "night": dict(GLOW=2.2, CASE=("#241a1b", "#170f10"), PLATE="#271c1e", EDGE="#0a0506", INK="#fbeeec",
                  LABEL="#efd9d6", DIM="#c9aca9", ACC="#ff8f87", ACC_T="#ffa59e", STRIPE="#f0564d",
                  TRACK="#483739", DISC="#1a1213", RIM="#a3827f", POINTER="#fbeeec", WELL="#0d0708",
                  WELL_EDGE="#000000", PILL="#1f1617", PILL_ON="#ffa9a2", PILL_ON_INK="#2a0d0b",
                  PILL_INK="#efd9d6", RULE="#473638", SHADE=0.55),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# Today's settings (the shot): gain +7.5 dB, ceiling −1.0 dBTP, Clean, lookahead 2 ms, attack
# 10 ms, release 200 ms, link 75 / 100 %, knee 1 dB, clipper 25 %, true peak on, target
# −14 LUFS (Spotify). Bars at 120 bpm: 2 s; the song's twelve bars, 33 ms a column.
GAIN, CEIL, KNEE, RELEASE, TARGET = 7.5, -1.0, 1.0, 200.0, -14.0
BARS, BAR_S = 12, 2.0
STEP_S = 0.0333
NCOL = int(BARS * BAR_S / STEP_S)


def need(x):
    """The reduction a peak of `x` dB (after the gain) needs to stay under the ceiling: a
    brick wall with a soft knee of KNEE dB ending at the ceiling."""
    thr = CEIL - KNEE / 2
    over = x - thr
    if over <= -KNEE / 2:
        return 0.0
    if over < KNEE / 2:
        return (over + KNEE / 2) ** 2 / (2 * KNEE)
    return over


CLIP = 0.25


def clip(x):
    """The clipper (cantus_dsp::terminus): its threshold falls from 6 dB over the ceiling to the
    ceiling as the knob rises; straight up to 70 % of it, then a tanh knee. Returns the level
    after it, dB."""
    lin = 10 ** (x / 20)
    th = 10 ** ((CEIL + 6 * (1 - CLIP)) / 20)
    k = 0.7 * th
    return x if lin <= k else 20 * math.log10(k + (th - k) * math.tanh((lin - k) / (th - k)))


def song():
    """Peak per column of a made-up song (dB before the gain) and the reduction the limiter
    takes: the need, let go at the release (the release stage, simplified: one pole)."""
    rnd = random.Random(7)
    peaks = []
    for i in range(NCOL):
        t = i * STEP_S
        beat = (t % 0.5) / 0.5
        level = -11.4 + 1.2 * math.sin(t * 0.9) + (0.8 if 4 <= t / BAR_S < 8 else 0)
        level += 8.6 * math.exp(-beat * 1.7) if int(t / 0.5) % 2 == 0 else 6.4 * math.exp(-beat * 2.4)
        peaks.append(level + rnd.uniform(-0.7, 0.6))
    a = math.exp(-STEP_S * 1000 / RELEASE)
    gr, out = [], []
    g = 0.0
    for p in peaks:
        pushed = clip(p + GAIN)
        g = max(need(pushed), g * a)
        gr.append(g)
        out.append(min(pushed - g, CEIL))
    return peaks, gr, out


PEAKS, GR, OUT = song()
PER_BAR = [max(GR[int(b * BAR_S / STEP_S):int((b + 1) * BAR_S / STEP_S)]) for b in range(BARS)]
NOW = NCOL - 6
DEEPEST = max(GR)
CLIPPED = [clip(v + GAIN) for v in PEAKS]


def loudness():
    """The short-term loudness (3 s) of the made-up song's output, its shape from the output's
    energy, its level set so the last value is the telemetry's −10.3."""
    e = [10 ** (v / 10) for v in OUT]
    w = int(3.0 / STEP_S)
    out, acc = [], 0.0
    for i, v in enumerate(e):
        acc += v - (e[i - w] if i >= w else 0.0)
        out.append(10 * math.log10(max(acc, 1e-9) / min(i + 1, w)))
    mean = sum(out[w:]) / len(out[w:])
    shaped = [mean + (v - mean) * 2.2 for v in out]
    # the telemetry: now is also the highest short-term so far — the song rises to it
    tilt = 0.0
    while max(shaped[i] + tilt * i / NOW for i in range(w // 3, NOW + 1)) > shaped[NOW] + tilt + 0.01:
        tilt += 0.05
    off = SHORT - shaped[NOW] - tilt
    return [None if i < w // 3 else v + tilt * i / NOW + off for i, v in enumerate(shaped)]
# The loudness (from the telemetry): integrated, short-term, momentary; their maxima; range;
# true peak; the song as heard, the selection (bars 5–8).
INT, SHORT, MOM, MAX_M, MAX_S, LRA, TP = -11.2, -10.3, -10.9, -9.4, -10.3, 1.9, -1.1
LOUDNESS = loudness()
PLATFORMS = (("Spotify", -14.0), ("Apple Music", -16.0), ("YouTube", -14.0), ("EBU R128", -23.0), ("ATSC A/85", -24.0))


# ------------------------------------------------------------------ parts
def case(s):
    """Matte graphite with a red cast (Material::Matte)."""
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))


def panel(s, x, y, w, h, r=7):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.08))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.7)


def heading(s, x, y, text, size=12):
    """A section name with the unit's stripe (Plate::Stripe)."""
    s.rect(x, y - 9, 3, 11, 1.2, fill=STRIPE)
    s.text(x + 9, y, text, size, LABEL, SANS, 600)


def glass(s, x, y, w, h, r=5):
    s.rect(x - 2, y - 2, w + 4, h + 4, r + 2, fill=mix(CASE[1], "#000000", 0.45))
    s.rect(x, y, w, h, r, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))


def value(s, cx, y, val, unit, size=12.5, ink=None, dim=None, anchor="middle"):
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    tot = vw + (4 + uw if unit else 0)
    x0 = cx - tot / 2 if anchor == "middle" else (cx if anchor == "start" else cx - tot)
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, dim or DIM, SANS, 500)
    return tot


def vwell(s, cx, y, w, val, unit, h=22, size=12.5):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    value(s, cx, y + h / 2 + 4.5, val, unit, size)


def ring(s, cx, cy, R, v, default=0.0, sw=3.6):
    """A value ring (KnobShape::Arc, no body): the 270° track, the value from its default in
    the accent, a flat disc in the plate's tone with a hairline rim, a pointer."""
    s.path(arc(cx, cy, R, ang(0), ang(1)), stroke=TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=sw,
               extra=' stroke-linecap="round"')
    if 0.001 < default < 0.999:   # the kit's notch, where the default is not an end
        s.line(*pt(cx, cy, R + 4, ang(default)), *pt(cx, cy, R + 8.5, ang(default)), INK, 2.4)
    r = R - sw - 3
    s.circle(cx, cy, r, fill=DISC)
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.5, fill=DISC)
    x0, y0 = pt(cx, cy, r * 0.32, ang(v))
    x1, y1 = pt(cx, cy, r * 0.84, ang(v))
    s.line(x0, y0, x1, y1, POINTER, max(2.0, r * 0.1))


def cell(s, cx, top, label, v, val, unit, R=22, default=0.0):
    s.text(cx, top, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 10 + R
    ring(s, cx, cy, R, v, default)
    value(s, cx, cy + R + 13, val, unit, 12)


def lit():
    """A chosen pill's face: the bank's own tone tinted by the accent, its edge lit."""
    return mix(PILL, ACC, 0.24 if THEME != "paper" else 0.10)


def pill(s, x, y, w, h, label, on, size=11.5, switch=False):
    """A pill (SwitchShape::Pill): when on, a tinted face, a lit edge and the word at full ink;
    `switch` pills carry their knob."""
    s.rect(x, y, w, h, h / 2, fill=lit() if on else PILL, stroke=ACC if on else EDGE, sw=1.4 if on else 0.8)
    tx = x + w / 2
    if switch:
        s.rect(x + 5, y + h / 2 - 5, 18, 10, 5, fill=ACC if on else WELL)
        s.circle(x + (18 if on else 10), y + h / 2, 3.6, fill=WELL if on else DIM)
        tx = x + 26 + (w - 30) / 2
    s.text(tx, y + h / 2 + size * 0.36, label, size, INK if on else PILL_INK, SANS, 600 if on else 500, "middle")


def seg(s, x, y, w, h, labels, chosen, size=11.5):
    """A segmented pill: one choice tinted, its edge lit."""
    s.rect(x, y, w, h, h / 2, fill=PILL, stroke=EDGE, sw=0.8)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        on = i == chosen
        if on:
            s.rect(x + i * cw + 1.5, y + 1.5, cw - 3, h - 3, (h - 3) / 2, fill=lit(), stroke=ACC, sw=1.4)
        elif i and i != chosen + 1:
            s.line(x + i * cw, y + 6, x + i * cw, y + h - 6, RULE, 1)
        s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, INK if on else PILL_INK, SANS,
               600 if on else 500, "middle")


def menu(s, x, y, w, h, text, size=11.5, dim=False):
    """A menu field; `dim` = disabled (Shaping while Dither is off): no well, a dashed edge, its
    word and chevron faded — the kit's disabled state."""
    if dim:
        s.rect(x + 0.5, y + 0.5, w - 1, h - 1, h / 2, stroke=DIM, sw=0.8, op=0.45, extra=' stroke-dasharray="3 3"')
    else:
        well(s, x, y, w, h, h / 2 if h < 30 else 4, ground=WELL, edge=WELL_EDGE)
    s.text(x + 11, y + h / 2 + size * 0.36, text, size, DIM if dim else INK, SANS, 500, op=0.55 if dim else None)
    cx, cy = x + w - 13, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5, op=0.4 if dim else None)


def hatch(s, col, step=5, sw=1.2):
    i = s.uid("ht")
    s.defs.append(f'<pattern id="{i}" width="{step}" height="{step}" patternUnits="userSpaceOnUse" '
                  f'patternTransform="rotate(45)"><rect width="{step}" height="{step}" fill="{col}" opacity="0.18"/>'
                  f'<line x1="0" y1="0" x2="0" y2="{step}" stroke="{col}" stroke-width="{sw}" opacity="0.9"/></pattern>')
    return f"url(#{i})"


# ------------------------------------------------------------------ displays
def line_y(y, h):
    """The ceiling's height on a glass at `y`, `h` tall."""
    return y + 38 + (h - 128) * (7.5 - CEIL) / 21


def ceiling_glass(s, x, y, w, h):
    """The picture of the limiter's work. Above, on one dB scale: the output under the ceiling,
    over it hatched what the limiter cuts and, solid at each peak's top, what the clipper takes
    first; the ceiling the red horizon. Below, on its own LUFS scale: the short-term loudness
    along the song with the target dotted. The selection shaded through both; each bar's
    deepest cut in a row under them."""
    glass(s, x, y, w, h)
    px0, px1 = x + 66, x + w - 38
    py0, py1 = y + 38, y + h - 90
    ly0, ly1 = py1 + 9, y + h - 38
    top, bot = 7.5, -13.5

    def dy(db):
        return py0 + (py1 - py0) * (top - max(bot, min(top, db))) / (top - bot)

    def ldy(lufs):
        return ly0 + (ly1 - ly0) * (-8 - max(-16, min(-8, lufs))) / 8

    def tx(i):
        return px0 + (px1 - px0) * i / (NCOL - 1)

    bw = (px1 - px0) / BARS
    sx0, sx1 = px0 + 4 * bw, px0 + 8 * bw
    s.rect(sx0, py0, 4 * bw, ly1 - py0, fill=SEL, op=0.17)
    for db in (6, 0, -6, -12):
        s.line(px0, dy(db), px1, dy(db), GRID, 1)
        s.text(px0 - 7, dy(db) + 4, "0" if db == 0 else (f"+{db}" if db > 0 else f"−{-db}"), 11, G_DIM, MONO, 500, "end")
    s.text(x + 10, dy(-12) + 4, "dB", 11, G_DIM, SANS, 500)
    s.line(x + 6, py1 + 4.5, x + w - 6, py1 + 4.5, mix(GRID, "#ffffff", 0.18), 1)
    for b in range(1, BARS):
        s.line(px0 + b * bw, py0, px0 + b * bw, ly1, GRID, 1)
    data_open(s)
    outp = [(tx(i), dy(v)) for i, v in enumerate(OUT)]
    s.poly([(px0, py1)] + outp + [(px1, py1)], fill=s.lin([(0, WAVE, 0.75), (1, WAVE, 0.18)]), closed=True)
    fill_hatch = hatch(s, RED)
    run = []
    for i in range(NCOL + 1):
        v = PEAKS[i] + GAIN if i < NCOL else -99
        if v > CEIL:
            run.append(i)
        elif run:
            if len(run) > 1:
                edge = [(tx(j), dy(CLIPPED[j])) for j in run]
                s.poly([(tx(run[0]), dy(CEIL))] + edge + [(tx(run[-1]), dy(CEIL))], fill=fill_hatch, closed=True)
                if GLOW:
                    s.poly(edge, stroke=RED, sw=4 + GLOW, op=0.25)
                s.poly(edge, stroke=RED_HI, sw=1.0)
                took = [j for j in run if PEAKS[j] + GAIN - CLIPPED[j] > 0.05]
                if took:
                    s.poly([(tx(j), dy(PEAKS[j] + GAIN)) for j in took] + [(tx(j) + 0.6, dy(CLIPPED[j])) for j in took[::-1]],
                           fill=AMBER, stroke=AMBER, sw=1.2, closed=True)
            run = []
    lp = [(tx(i), ldy(v)) for i, v in enumerate(LOUDNESS) if v is not None and i <= NOW]
    if GLOW:
        s.poly(lp, stroke=LOUD, sw=5, op=0.2)
    s.poly(lp, stroke=LOUD, sw=1.8)
    data_close(s)
    for xx in (sx0, sx1):
        s.line(xx, py0, xx, ly1, SEL, 1, op=0.8)
    # the target, dotted, on the loudness lane's own scale
    s.line(px0, ldy(TARGET), px1, ldy(TARGET), LOUD, 1.4, dash="2 4")
    s.text(px1 + 6, ldy(TARGET) + 4, "−14", 11, LOUD, MONO, 500)
    s.text(px1 + 6, ldy(-10) + 4, "−10", 11, G_DIM, MONO, 500)
    s.text(x + 10, ldy(-10) + 4, "loudness", 11, G_DIM, SANS, 500)
    s.text(x + 10, ldy(TARGET) + 4, "target", 11, LOUD, SANS, 600)
    # the ceiling: the horizon and its grip
    cy = dy(CEIL)
    if GLOW:
        s.line(px0, cy, x + w, cy, RED, 6, op=0.25)
    s.line(px0, cy, x + w, cy, RED, 2.2)
    s.rect(px1 + 12, cy - 7, 10, 14, 3, fill=s.lin([(0, "#ffd9d5"), (1, "#c98480")]), stroke="#0c0607", sw=0.8)
    for k in range(3):
        s.line(px1 + 14.5, cy - 4 + k * 4, px1 + 19.5, cy - 4 + k * 4, "#5b2b29", 0.8)
    s.line(tx(NOW), py0 - 4, tx(NOW), ly1, "#ffffff", 1.2, op=0.75)
    s.text(px0 - 7, ly1 + 14, "bar", 11, G_DIM, SANS, 500, "end")
    s.text(px0 - 7, ly1 + 30, "cut", 11, G_DIM, SANS, 500, "end")
    for b in range(BARS):
        bx = px0 + (b + 0.5) * bw
        s.text(bx, ly1 + 14, str(b + 1), 11, G_DIM, MONO, 500, "middle")
        v = PER_BAR[b]
        s.text(bx, ly1 + 30, f"−{v:.1f}" if v > 0.05 else "0.0", 11, RED_HI if v >= DEEPEST - 0.05 else G_INK, MONO, 500, "middle")
    hx, hy = x + 8, y + 8
    seg(s, hx, hy, 98, 22, ["Live", "Song"], 1)
    pill(s, hx + 104, hy, 78, 22, "Follow", False, switch=True)
    pill(s, hx + 188, hy, 82, 22, "Whole song", False, size=11)
    pill(s, hx + 276, hy, 56, 22, "Forget", False, size=11)
    lx = x + w - 10
    for kind, word in (("clip", "clipped"), ("cut", "cut"), ("out", "output")):
        ww = tw(word, 11, SANS, 500)
        s.text(lx - ww, hy + 15, word, 11, G_INK, SANS, 500)
        if kind == "cut":
            s.rect(lx - ww - 18, hy + 6, 13, 10, 1.5, fill=hatch(s, RED), stroke=RED, sw=0.7)
        else:
            s.rect(lx - ww - 18, hy + 6, 13, 10, 1.5, fill=AMBER if kind == "clip" else WAVE, op=None if kind == "clip" else 0.75)
        lx -= ww + 27


def meters(s, x, y, w, h):
    """The reduction now per channel, hanging from 0, with the deepest held; the two output true
    peaks with their held marks under the ceiling. Each pair has its own scale beside it."""
    glass(s, x, y, w, h)
    my0, my1 = y + 32, y + h - 38
    gx = x + 28
    ry = lambda d: my0 + (my1 - my0) * d / 12
    s.text(gx + 11, y + 20, "GR", 11.5, G_INK, SANS, 600, "middle")
    for d in (0, 3, 6, 9, 12):
        s.line(gx - 4, ry(d), gx - 1, ry(d), G_DIM, 1)
        s.text(gx - 6, ry(d) + 4, "0" if d == 0 else f"−{d}", 11, G_DIM, MONO, 500, "end")
    ox = x + 62
    oy = lambda d: my0 + (my1 - my0) * d / 30
    s.text(ox + 13, y + 20, "Out", 11.5, G_INK, SANS, 600, "middle")
    data_open(s)
    for k, now in ((0, GR[NOW]), (1, GR[NOW] * 0.86)):
        bx = gx + k * 12
        s.rect(bx, my0, 10, my1 - my0, 2, fill="#070405")
        if GLOW:
            s.rect(bx - 1, my0 - 1, 12, ry(now) - my0 + 3, 2, fill=RED, op=0.25)
        s.rect(bx + 1, my0, 8, ry(now) - my0, 1, fill=s.lin([(0, RED), (1, mix(RED, "#000000", 0.25))]))
        s.line(bx, ry(DEEPEST), bx + 10, ry(DEEPEST), RED_HI, 1.6, cap="butt")
    for k, (lv, held) in enumerate(((-7.2, -1.1), (-8.2, -1.4))):
        bx = ox + k * 14
        s.rect(bx, my0, 12, my1 - my0, 2, fill="#070405")
        s.rect(bx + 1, oy(-lv), 10, my1 - oy(-lv), 1, fill=s.lin([(0, "#7fe39a"), (1, "#2f8f55")]))
        s.line(bx, oy(-held), bx + 12, oy(-held), "#ffffff", 1.6, cap="butt")
    data_close(s)
    s.line(ox - 3, oy(-CEIL) - 1.6, ox + 29, oy(-CEIL) - 1.6, RED, 1.6)
    for d in (0, 6, 12, 18, 24, 30):
        s.text(x + w - 4, oy(d) + 4, "0" if d == 0 else f"−{d}", 11, G_DIM, MONO, 500, "end")
    for lx, lab in ((gx + 5, "L"), (gx + 17, "R"), (ox + 6, "L"), (ox + 20, "R")):
        s.text(lx, my1 + 13, lab, 11, G_DIM, SANS, 500, "middle")
    s.text(gx + 11, my1 + 29, f"−{DEEPEST:.1f}", 11.5, RED_HI, MONO, 500, "middle")
    s.text(ox + 13, my1 + 29, "−1.1", 11.5, G_INK, MONO, 500, "middle")


def delivery(s, x, y, w):
    """The delivery as a loudness ruler: the platform's target a lit mark, the over in red up
    to the integrated loudness, short-term and momentary as small pointers."""
    glass(s, x, y, w, 54)
    r0, r1 = x + 20, x + w - 20
    lo, hi = -26.0, -5.0

    def tx(lufs):
        return r0 + (r1 - r0) * (lufs - lo) / (hi - lo)

    ry = y + 31
    s.line(r0, ry, r1, ry, GRID, 6, cap="butt")
    for lufs in range(-26, -4):
        s.line(tx(lufs), ry + 3, tx(lufs), ry + (9 if lufs % 2 == 0 else 6), G_DIM, 1)
    for lufs in (-26, -20, -18, -12, -10, -8, -6):
        s.text(tx(lufs), ry - 9 if lufs in (-26, -20) else ry - 9, f"−{-lufs}", 11, G_DIM, MONO, 500, "middle")
    data_open(s)
    s.line(tx(TARGET), ry, tx(INT), ry, RED, 6, cap="butt")
    data_close(s)
    for name, t in PLATFORMS:
        if name in ("YouTube",):
            continue
        lit = name == "Spotify"
        s.line(tx(t), ry - 8 if lit else ry - 6, tx(t), ry + 6, LOUD if lit else G_DIM, 2.4 if lit else 1.4)
        lab = {"Spotify": "Spotify −14", "Apple Music": "Apple −16", "EBU R128": "EBU −23", "ATSC A/85": "ATSC −24"}[name]
        s.text(tx(t) + (4 if name == "EBU R128" else -4 if name == "ATSC A/85" else 0), y + 13, lab, 11,
               LOUD if lit else G_DIM, SANS, 600 if lit else 500, {"EBU R128": "start", "ATSC A/85": "end"}.get(name, "middle"))
    ix = tx(INT)
    s.poly([(ix - 5.5, ry - 13), (ix + 5.5, ry - 13), (ix, ry - 4)], fill=G_INK, closed=True)
    s.text(ix + 9, ry - 5, "I", 11, G_INK, SANS, 600)
    for lab, v in (("M", MOM), ("S", SHORT)):
        vx = tx(v)
        s.poly([(vx - 4, ry + 13), (vx + 4, ry + 13), (vx, ry + 6)], fill=G_INK, closed=True)
        s.text(vx + (-6 if lab == "M" else 6), ry + 20, lab, 11, G_INK, SANS, 600, "end" if lab == "M" else "start")


def table(s, x, y):
    """The readings as one table: now, the highest, the song as heard, the selection."""
    cols = ((x + 192, "Integrated"), (x + 262, "Short-term"), (x + 334, "Momentary"), (x + 380, "Range"),
            (x + 442, "True peak"))
    for cx, lab in cols:
        s.text(cx, y, lab, 11, DIM, SANS, 500, "end")
    rows = (("Now", ("−11.2", "−10.3", "−10.9", "1.9", "−1.1")),
            ("Highest", ("", f"−{-MAX_S:.1f}", f"−{-MAX_M:.1f}", "", "")),
            ("The song", ("−11.1", "", "", "1.9", "−1.1")),
            ("Selection, bars 5–8", ("−11.2", "", "", "1.8", "−1.1")))
    for i, (lab, vals) in enumerate(rows):
        yy = y + 16 + i * 15
        s.text(x, yy, lab, 11.5, LABEL if i else INK, SANS, 600 if i == 0 else 500)
        for (cx, _), v in zip(cols, vals):
            if v:
                s.text(cx, yy, v, 12, INK, MONO, 500, "end")


# ------------------------------------------------------------------ the boards
def hero(s, x, y, w, h, cy, label, v, default, val, unit, ends, under, on):
    """A hero of the signal path: the name, the big ring, its value, and the switch that acts
    at that same point (DC filter before the gain, true peak at the ceiling)."""
    panel(s, x, y, w, h)
    cx = x + w / 2
    s.text(cx, y + 28, label, 14, LABEL, SANS, 600, "middle")
    ring(s, cx, cy, 46, v, default=default, sw=5)
    s.text(cx - 38, cy + 50, ends[0], 11, DIM, MONO, 500, "middle")
    s.text(cx + 38, cy + 50, ends[1], 11, DIM, MONO, 500, "middle")
    vwell(s, cx, cy + 58, 92, val, unit, 24, 13)
    pill(s, x + 9, y + h - 34, w - 18, 24, under, on, switch=True)


def side(s, x, cy, label, v, val, unit, R=28, default=0.0):
    """A setting: the ring, its name and its value at its right."""
    ring(s, x + R + 2, cy, R, v, default)
    s.text(x + 2 * R + 15, cy - 3, label, 11.5, LABEL, SANS, 500)
    value(s, x + 2 * R + 15, cy + 14, val, unit, 12.5, anchor="start")


def _log(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# name, value, default (0 … 1 of the parameter's own range in cantus-core), reading, unit
SETTINGS = (("Lookahead", 2 / 5, 2 / 5, "2.00", "ms"), ("Attack", _log(10, 0.1, 1e4), _log(10, 0.1, 1e4), "10.0", "ms"),
            ("Release", _log(200, 1, 1e4), _log(200, 1, 1e4), "200", "ms"), ("Knee", 1 / 12, 0.0, "1.0", "dB"),
            ("Clipper", CLIP, 0.0, "25", "%"), ("Link tr.", 0.75, 0.75, "75", "%"), ("Link rel.", 1.0, 1.0, "100", "%"))


def option_a(theme="slate"):
    """«El techo»: the song enters at Gain, meets the ceiling in the glass, and the ceiling's
    line lands in its ring; the delivery ruler and its table; the deck."""
    use(theme)
    s = frame(UNIT, CASE[1], theme=theme)
    case(s)
    ly = line_y(44, 250)
    hero(s, 16, 44, 120, 250, ly, "Gain", GAIN / 30, 0.0, "+7.5", "dB", ("0", "30"), "DC filter", False)
    ceiling_glass(s, 146, 44, 582, 250)
    cv = (CEIL + 30) / 30
    hero(s, 738, 44, 118, 250, ly, "Ceiling", cv, cv, "−1.0", "dBTP", ("−30", "0"), "True peak", True)
    if GLOW:
        s.line(728, ly, 749, ly, RED, 6, op=0.25)
    s.line(728, ly, 749, ly, RED, 2.2)
    meters(s, 866, 44, 118, 250)
    # delivery and loudness
    panel(s, 16, 302, 968, 150)
    delivery(s, 28, 308, 944)
    s.text(28, 387, "2.8 LU loud: it will be turned down by 2.8 dB", 12.5, ACC_T, SANS, 600)
    s.text(28, 408, "Spotify plays at −14 LUFS; louder masters", 11, DIM, SANS, 500)
    s.text(28, 423, "are turned down. Peaks under −1 dBTP.", 11, DIM, SANS, 500)
    menu(s, 312, 373, 108, 24, "Spotify")
    s.text(312, 423, "Target", 11.5, LABEL, SANS, 500)
    vwell(s, 389, 407, 62, "−14.0", None, 24, 12.5)
    table(s, 440, 380)
    for i, (lab, on) in enumerate((("Reset", False), ("Pause", False), ("On play", False))):
        pill(s, 894, 372 + i * 25, 78, 21, lab, on)
    # the deck
    panel(s, 16, 460, 968, 154)
    heading(s, 28, 477, "Style")
    seg(s, 28, 483, 390, 24, ["Clean", "Punch", "Loud", "Bus", "Safe"], 0)
    s.text(28, 527, "S-curve attack · transients let go in 40 ms · release slows to 2×", 11.5, DIM, SANS, 500)
    heading(s, 440, 477, "Output")
    pill(s, 440, 483, 88, 24, "Delta", False, switch=True)
    seg(s, 538, 483, 216, 24, ["Out", "1:1", "Match"], 0)
    menu(s, 764, 483, 208, 24, "Trigger: its own input")
    menu(s, 440, 512, 260, 24, "Dither: off")
    menu(s, 710, 512, 262, 24, "Noise shaping: flat", dim=True)
    for i, (lab, v, d, val, unit) in enumerate(SETTINGS):
        side(s, 30 + i * 136, 577, lab, v, val, unit, 27, d)
    return s


def dial(s, cx, cy, R):
    """The target dial (board B): a big round loudness gauge, the target mark lit, the over in
    red up to the integrated needle."""
    s.circle(cx, cy, R + 12, fill=mix(CASE[1], "#000000", 0.35))
    s.circle(cx, cy, R + 6, fill=s.rad([(0, GLASS_HI), (1, GLASS)]))
    a0, a1 = math.radians(140), math.radians(400)
    A = lambda v: a0 + (a1 - a0) * (v + 30) / 26
    s.path(arc(cx, cy, R - 14, a0, a1), stroke=GRID, sw=10)
    s.path(arc(cx, cy, R - 14, A(TARGET), A(INT)), stroke=RED, sw=10)
    for lufs in range(-30, -3, 2):
        x0, y0 = pt(cx, cy, R - 24, A(lufs))
        x1, y1 = pt(cx, cy, R - 30, A(lufs))
        s.line(x0, y0, x1, y1, G_DIM, 1.2)
        if lufs % 4 == 2:
            lx, ly = pt(cx, cy, R - 44, A(lufs))
            s.text(lx, ly + 4, f"−{-lufs}", 11.5, G_DIM, MONO, 500, "middle")
    data_open(s)
    x1, y1 = pt(cx, cy, R - 24, A(INT))
    s.line(cx, cy, x1, y1, G_INK, 3)
    data_close(s)
    x0, y0 = pt(cx, cy, R - 6, A(TARGET))
    x1, y1 = pt(cx, cy, R - 24, A(TARGET))
    s.line(x0, y0, x1, y1, LOUD, 3)
    s.circle(cx, cy, 12, fill="#2b1f21", stroke=G_DIM, sw=1)
    s.text(cx, cy + R * 0.45, "−11.2", 26, G_INK, MONO, 500, "middle")
    s.text(cx, cy + R * 0.45 + 18, "LUFS integrated", 11.5, G_DIM, SANS, 500, "middle")


def option_b():
    """«El objetivo»: the target dial in the middle, Gain and Ceiling beside it, a slim history
    strip, the settings under it."""
    use("slate")
    s = frame(UNIT, CASE[1])
    case(s)
    panel(s, 16, 46, 968, 316)
    dial(s, 500, 192, 132)
    s.text(500, 356, "2.8 LU loud: it will be turned down by 2.8 dB", 12.5, ACC_T, SANS, 600, "middle")
    for cx, lab, v, d, val, unit in ((170, "Gain", GAIN / 30, 0.0, "+7.5", "dB"), (830, "Ceiling", (CEIL + 30) / 30, (CEIL + 30) / 30, "−1.0", "dBTP")):
        s.text(cx, 96, lab, 14, LABEL, SANS, 600, "middle")
        ring(s, cx, 190, 68, v, d, sw=6)
        vwell(s, cx, 278, 110, val, unit, 28, 15)
    glass(s, 16, 372, 968, 92)
    data_open(s)
    n = NCOL
    pts = [(20 + 960 * i / (n - 1), 452 - (OUT[i] + 24) / 24 * 66) for i in range(n)]
    s.poly([(20, 456)] + pts + [(980, 456)], fill=WAVE, op=0.5, closed=True)
    gpts = [(20 + 960 * i / (n - 1), 376 + GR[i] / 12 * 40) for i in range(n)]
    s.poly([(20, 376)] + gpts + [(980, 376)], fill=RED, op=0.6, closed=True)
    data_close(s)
    panel(s, 16, 474, 968, 138)
    heading(s, 28, 494, "Style")
    seg(s, 28, 502, 330, 24, ["Clean", "Punch", "Loud", "Bus", "Safe"], 0)
    menu(s, 28, 540, 160, 24, "Spotify")
    pill(s, 196, 540, 90, 24, "True peak", True, switch=True)
    for cx, lab, v, val, unit in ((430, "Lookahead", 0.4, "2.00", "ms"), (520, "Attack", 0.4, "10.0", "ms"),
                                  (610, "Release", 0.58, "200", "ms"), (700, "Knee", 1 / 12, "1.0", "dB"),
                                  (790, "Clipper", 0.25, "25", "%"), (870, "Link tr.", 0.75, "75", "%"),
                                  (945, "Link rel.", 1.0, "100", "%")):
        cell(s, cx, 494, lab, v, val, unit, 26)
    return s


def spanish():
    """Every label of A in Spanish against its room on the board (px)."""
    out = []
    for st, size, w8, room in (
            ("En vivo", 11.5, 600, 49 - 4), ("Canción", 11.5, 600, 49 - 4), ("Seguir", 11.5, 600, 78 - 30),
            ("Canción entera", 11, 500, 82 - 6), ("Olvidar", 11, 500, 56 - 6), ("sonoridad", 11, 500, 56),
            ("objetivo", 11, 600, 56), ("salida", 11, 500, 44), ("corte", 11, 500, 40), ("recortado", 11, 500, 56),
            ("techo", 11.5, 600, 62), ("Limpio", 11.5, 600, 78 - 6), ("Pegada", 11.5, 600, 78 - 6),
            ("Fuerte", 11.5, 600, 66 - 6), ("Bus", 11.5, 600, 66 - 6), ("Seguro", 11.5, 600, 66 - 6),
            ("Pico real", 11.5, 600, 100 - 30), ("Filtro CC", 11.5, 600, 102 - 30), ("Delta", 11.5, 600, 88 - 30),
            ("Disparo: su propia entrada", 11.5, 500, 208 - 28), ("Salida", 11.5, 600, 72 - 6), ("1:1", 11.5, 600, 46 - 6),
            ("Igualar", 11.5, 600, 72 - 6), ("Dither: apagado", 11.5, 500, 150 - 28), ("Conformado: plano", 11.5, 500, 174 - 28),
            ("Ganancia", 14, 600, 110), ("Techo", 14, 600, 110), ("Anticipación", 11.5, 500, 66), ("Ataque", 11.5, 500, 66),
            ("Liberación", 11.5, 500, 66), ("Rodilla", 11.5, 500, 66), ("Recortador", 11.5, 500, 66),
            ("Enl. tr.", 11.5, 500, 66), ("Enl. li.", 11.5, 500, 66),
            ("Estilo", 12, 600, 330), ("Salida", 12, 600, 370), ("Reiniciar", 11.5, 500, 78 - 8),
            ("Pausa", 11.5, 500, 78 - 8), ("Al repr.", 11.5, 600, 78 - 8), ("Integrada", 11, 500, 72),
            ("C. plazo", 11, 500, 70), ("Momentánea", 11, 500, 70), ("Rango", 11, 500, 44), ("Pico real", 11, 500, 62),
            ("La canción", 11.5, 500, 130), ("Selección, comp. 5–8", 11.5, 500, 130), ("Máximo", 11.5, 500, 130),
            ("2,8 LU por encima: lo bajará 2,8 dB", 12.5, 600, 280),
            ("Spotify reproduce a −14 LUFS; los másteres", 11, 500, 280),
            ("más fuertes se bajan. Picos bajo −1 dBTP.", 11, 500, 280),
            ("Objetivo", 11.5, 500, 60),
            ("ataque en S · transitorios en 40 ms · la liberación se frena hasta 2×", 11.5, 500, 390)):
        out.append((st, round(tw(st, size, SANS, w8), 1), room))
    return out


def pairs():
    return [
        ("panel heading", LABEL, mix(PLATE, "#ffffff", 0.05), "text"), ("panel words", DIM, PLATE, "text"),
        ("panel words (dark end)", DIM, mix(PLATE, "#000000", 0.08), "text"),
        ("verdict", ACC_T, mix(PLATE, "#ffffff", 0.05), "text"),
        ("well value", INK, WELL, "text"), ("well unit", DIM, WELL, "text"),
        ("pill word off", PILL_INK, PILL, "text"), ("pill word on", INK, lit(), "text"),
        ("pill's lit edge on its face", ACC, lit(), "ui"), ("pill's lit edge on the bank", ACC, PILL, "ui"),
        ("switch knob on", WELL, ACC, "ui"), ("switch knob off", DIM, WELL, "ui"),
        ("ring track", TRACK, PLATE, "decor"), ("ring value", ACC, PLATE, "ui"), ("ring rim", RIM, PLATE, "ui"),
        ("ring pointer", POINTER, DISC, "ui"),
        ("glass words", G_INK, GLASS_HI, "text"), ("glass dim words", G_DIM, GLASS_HI, "text"),
        ("glass dim words (foot)", G_DIM, GLASS, "text"), ("glass red words", RED_HI, GLASS, "text"),
        ("ceiling line on the glass", RED, GLASS_HI, "ui"), ("clipped peak", AMBER, GLASS_HI, "ui"),
        ("selection edge", SEL, GLASS, "ui"), ("target word on the glass", LOUD, GLASS, "text"), ("held mark", RED_HI, "#070405", "ui"), ("cut's edge", RED_HI, GLASS_HI, "ui"),
        ("output's top edge", WAVE, GLASS_HI, "ui"), ("target mark", LOUD, GLASS_HI, "ui"),
        ("target words", LOUD, GLASS_HI, "text"), ("over on the ruler", RED, GLASS, "ui"),
        ("pointers on the ruler", G_INK, GLASS, "ui"), ("meter reduction", RED, "#070405", "ui"),
        ("meter output", "#7fe39a", "#070405", "ui"), ("ruler ticks", G_DIM, GLASS, "ui"),
        ("grid on the glass", GRID, GLASS, "decor"),
    ]


TEXT = dict(
    hoy_es="Correcta pero en tabla: la sonoridad son nueve lecturas en una columna de cajas, el historial es una "
           "forma de onda con recuadros de reducción encima, el objetivo es una perilla más, y ganancia y techo — lo "
           "que se toca en un limitador — son dos perillas del mismo tamaño que las otras siete.",
    piel_es="Se conserva: el grafito plano con tinte rojo de un limitador moderno, el techo como línea roja, la forma "
            "de onda y lo recortado tras cristal oscuro, anillos de valor sin cuerpo, píldoras, lecturas en "
            "monoespaciada y la franja del nombre.",
    A_es="El techo es el horizonte del dibujo y la señal lo recorre: la canción entra por Ganancia (a la izquierda, con "
         "el filtro CC), pasa por el cristal y la línea roja sale de él hasta el anillo de Techo (a la derecha, con el "
         "pico real) — los dos protagonistas, iguales. En el cristal, la salida bajo la línea y, por encima, rayado en "
         "rojo, exactamente lo que el limitador quita, con lo que se lleva antes el recortador en ámbar; "
         "debajo, en su propia escala LUFS, la sonoridad a lo largo de la canción con el objetivo punteado, la selección "
         "sombreada y el corte de cada compás; a su lado, la "
         "reducción ahora y los picos de salida. Debajo, la entrega como una regla de sonoridad: el objetivo de la "
         "plataforma es una marca encendida, el exceso en rojo hasta la integrada, con corto plazo y momentánea; el "
         "veredicto, la plataforma, el objetivo y una sola tabla (ahora, máximos, la canción, la selección). En la "
         "placa, el estilo con las palabras de su motor en una línea, la salida y siete anillos con su nombre y su "
         "valor al lado.",
    B_es="El objetivo como un gran medidor redondo de sonoridad (aguja integrada, marca del objetivo, exceso en rojo) "
         "entre Ganancia y Techo; debajo, una tira de historial y los ajustes.",
    why_es="A enseña el trabajo del limitador donde ocurre — en el techo — y la entrega de un vistazo; B da mucho "
           "espacio a un solo número y deja el historial en una tira.",
    fault_en="sound but tabular: loudness as nine boxed readouts in a column, the history a waveform with reduction "
             "boxes over it, the target one more knob, and Gain and Ceiling — what you touch in a limiter — the same "
             "size as the seven others",
    A_en="«The ceiling»: the ceiling is the horizon of the picture and the signal crosses it — the song enters at Gain "
         "(left, with the DC filter that acts before it), meets the red line in the glass, and the line lands in the "
         "Ceiling ring (right, with true peak): two equal heroes. In the glass the output under the line and, over it "
         "hatched red, exactly what the limiter takes, with what the clipper takes first in amber at each peak's top; "
         "under it, on its own LUFS scale, the short-term loudness along the song with the target dotted; the "
         "selection shaded through both and each bar's cut printed; the reduction now and the "
         "output peaks beside it. Under it the delivery as a loudness ruler (the platform's target a lit mark, the "
         "over in red up to the integrated, short-term and momentary as pointers) with the verdict, the platform, "
         "the target and one table (now, highest, the song, the selection). On the deck Style with its engine's words "
         "in one line, the output, and seven rings with their names and values beside them",
    B_en="«The target»: the target as a big round loudness dial (integrated needle, target mark, the over in red) "
         "between Gain and Ceiling, a slim history strip and the settings under it",
    why_en="A shows the limiter's work where it happens — at the ceiling — and the delivery at a glance; B gives a lot "
           "of room to one number and leaves the history a strip",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the ceiling as the horizon, the output under it and the cut over it, the delivery "
                  "ruler, Gain and Ceiling as the heroes"],
         still=["the cut was thin spikes: the made-up hits decayed too fast", "the readings table ran under the "
                "Reset / Pause pills", "the short-term and momentary pointers had no letters", "a caption repeated "
                "the legend", "Spanish: the trigger menu and the platform's rule did not fit"]),
    dict(n=2, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["The hits with their real decay: what is cut has body over the line; the dB scale zoomed to +8 … "
                  "−16, where the limiter works", "The table under the ruler clear of Reset / Pause / On play; M and S "
                  "named by their pointers", "The seven small rings grown (28.8 → 36.8 px of disc); the meter's scale "
                  "inside its glass", "Spanish measured: the platform's rule in two lines, wider menus"],
         still=["the glass, a column of meters at its right, a strip and a deck: Sibilus's silhouette in this same "
                "batch", "Gain and Ceiling sat apart from the picture they move"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Self-review — the 10 withdrawn for the silhouette and the heroes' place: the red ceiling line runs "
                  "out of the glass into the Ceiling ring, Gain under it driving the song into it; the deck full "
                  "width, its output in two rows, the seven rings in one",
                  "Units in the hero wells (dBTP, dB)",
                  "Every control and reading of today's face is on A: Live / Song, Follow, Whole song, Forget, each "
                  "bar's cut, the target and platform, Reset / Pause / On play, integrated / short-term / momentary "
                  "(now and highest), range, true peak, the song and the selection, style, true peak, DC filter, "
                  "delta, hear, dither, shaping, trigger and the nine settings",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Ceiling 68.8, Gain 52.8, "
                  "the seven rings 36.8 px; densest window 26 items at (680,318), the ruler and its table, against a "
                  "median of 14 — earned"],
         still=["nothing on the board I would change; for the code: the output, the cut and each bar's deepest cut "
                "from the unit's telemetry (the board's song is made up, its reduction one pole of the release), the "
                "ceiling's grip dragged on the glass, Night's bloom as the kit's glow rings",
                "new strings: «cut», «Highest», «The song»"]),
    dict(n=4, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the loudness table's last row touched "
                  "the panel's edge; Gain 52.8 px beside Ceiling's 68.8, though it is the control a limiter is played "
                  "with; the seven small rings at the floor (36.8 px); the style's two lines squeezed between the pills "
                  "and the knob names"],
         still=["the four above"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Gain and Ceiling two equal heroes on the signal path (76 px each, their ranges printed): Gain at the "
                  "glass's left where the song enters, Ceiling at its right where the red line lands; the DC filter "
                  "under Gain and true peak under Ceiling, where each acts",
                  "The table: its heading and four rows 15 px apart, the last 12 px clear of the panel's foot",
                  "The seven rings 42.8 px, each with its name and value at its right", "The style's words in one "
                  "line, 13 px under the pills and 23 px over the rings (the full words in its tooltip)",
                  "My own: chosen pills are the bank's tone tinted, with a lit edge and full-ink word — six solid "
                  "salmon plates had outshone the red line",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; densest window 25 items at "
                  "(740,238), the meters' foot, the ruler's end and the table, against a median of 12.5 — earned"],
         still=["nothing on the board I would change; for the code: the output, the cut and each bar's deepest cut "
                "from the unit's telemetry (the board's song is made up, its reduction one pole of the release), the "
                "ceiling's grip dragged on the glass, Night's bloom as the kit's glow rings",
                "new strings: «cut», «Highest», «The song», the style's one-line words"]),
    dict(n=6, lenses=(5, 5, 4, 4, 5), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) against today's 200 % shot, mark by mark — row 5's 10 "
                  "withdrawn: the loudness over time and its target line, the clipper's marks and the selection's shade "
                  "were lost; Follow and On play drawn on (today off); Shaping not reading as disabled; the defaults' "
                  "notches missing"],
         still=["the losses above"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The glass in two regions, one scale each: dB above, a loudness lane below on LUFS (short-term along "
                  "the song, the target dotted at −14), a rule between them",
                  "The clipper drawn from its law (25 %: its threshold 4.5 dB over the ceiling, straight to 70 % of it, "
                  "then a tanh knee): amber at each peak's top, the hatched cut under it is what is left to the limiter; "
                  "the bars' cuts recomputed after it",
                  "The selection, bars 5–8, shaded through both regions between two edges",
                  "The meters as today's: two reductions and two outputs with their held marks and the held numbers",
                  "Follow and On play off; Shaping disabled (no well, a dashed edge, faded word and chevron) while "
                  "Dither is off", "Every ring's arc from its default and the kit's notch where the default is not an "
                  "end (Ceiling, Lookahead, Attack, Release, Link transients); every turn from the range in cantus-core",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Gain and Ceiling 76, the seven "
                  "rings 40.8 px; densest window 27 items at (740,238), the meters' foot, the ruler's end and the table, "
                  "against a median of 13 — earned"],
         still=["nothing on the board I would change; still different from today, on purpose: Gain's bar on the glass "
                "is the Gain hero, the target's knob is its mark on the ruler and its well, the M / S / I bars are the "
                "ruler's pointers and the table, the five largest reductions' boxes are a figure for every bar (a click "
                "still moves the playhead), the reduction's own lane is the cut drawn over the ceiling",
                "for the code: every trace from the telemetry (the board's song is made up, its reduction one pole of "
                "the release; today's demo prints −5.7 dB, the board its own −4.9), Night's bloom as the kit's glow rings",
                "new strings: «cut», «clipped», «loudness», «Highest», «The song», the style's one-line words"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (16, 44, 476, 290), "Slate: el techo y lo que se recorta"),
                     ("slate", (476, 44, 984, 290), "Slate: el techo entra en su anillo"),
                     ("paper", (16, 296, 984, 612), "Paper: la entrega y la placa"),
                     ("night", (16, 44, 516, 290), "Night: el cristal")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")
