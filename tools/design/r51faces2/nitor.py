"""Nitor (one-knob enhancer, 1320 × 690) — round 51 faces, second batch (design only).

Its skin kept (kit/skin/side_r41.rs NITOR): the morning star — a pearl lacquer with a rose
blush round a dark glass (the corona) where the one knob sits like a sun; its rays the
harmonics the exciter adds (sun gold), its ring the character's four bands (gold where it
lifts, dawn rose where it holds back); cap knobs, pills, wide-spaced light capitals, a badge.

A «Sol y espectro» (pick): round 41's sun kept and the empty dark filled with what it does —
    the corona over a spectrum strip on the same glass (the tone, the sub, the harmonics), the
    exciter's knobs under their own frequencies; the five characters as large facets with
    their one line each; the low end as a panel of its own (the key on a keyboard, the low
    band drawn with its crossover handle, four knobs); output under the characters.
B «Espectro»: the spectrum across the whole width on top; the sun under it in the middle,
    the characters at its left, the low end, exciter and output at its right.
"""
import math

from common2 import frame, save, standard_sheets, data_open, data_close
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, segmented, knob_cap, contrast, sector  # noqa: F401

UNIT = "nitor"
NAME_ES = "Nitor (realzador)"
DIRS = {"A": "«Sol y espectro»", "B": "«Espectro»"}
PICK = "A"
W, H = 1320, 690

# The displays (corona glass, strips) stay dark in every theme.
GLASS = "#0e070b"
GLASS_EDGE = "#3c2230"
G_GRID = "#2f1a25"
G_GRID_HI = "#4a2a3a"
ROSE = "#ef86b6"
GOLD = "#f6c64a"
G_INK = "#f8e9f0"
G_DIM = "#c79db1"
THEMES = {
    "slate": dict(GLOW=0.0, DECK="#24131b", LACQ=("#2c1822", "#3a1f2d"), PLATE="#36202c", PLATE_EDGE="#12080d",
                  INK="#fbeef4", LABEL="#efd6e2", DIM="#c8a2b5", ACC="#ef86b6", ACC_T="#f39cc3", GOLD_T="#f6c64a",
                  WELL="#120a0e", WELL_EDGE="#000000", SKIRT="#1e1419", SCALE="#c9a7b8", RULE="#6a4256",
                  FACET="#2e1a25", FACET_ON="#4a2636", ON_INK="#1c0d14", SHADE=0.45, RIM="#9c8090"),
    "paper": dict(GLOW=0.0, DECK="#eadde3", LACQ=("#f2e8ec", "#ecd2de"), PLATE="#f8f1f4", PLATE_EDGE="#b7a0ab",
                  INK="#2a121e", LABEL="#4a2838", DIM="#6c4a5a", ACC="#ad3474", ACC_T="#9c2a66", GOLD_T="#765400",
                  WELL="#ffffff", WELL_EDGE="#a38d98", SKIRT="#1e1419", SCALE="#5e4050", RULE="#c9aebb",
                  FACET="#f3e9ee", FACET_ON="#f9dbe8", ON_INK="#ffffff", SHADE=0.12, RIM="#4a3540"),
    "night": dict(GLOW=2.2, DECK="#150a10", LACQ=("#190c13", "#241019"), PLATE="#211219", PLATE_EDGE="#000000",
                  INK="#f6e8ef", LABEL="#e6cbd8", DIM="#bd97aa", ACC="#ef86b6", ACC_T="#f39cc3", GOLD_T="#f6c64a",
                  WELL="#0a0508", WELL_EDGE="#000000", SKIRT="#170e13", SCALE="#bc9aab", RULE="#55303f",
                  FACET="#1d1018", FACET_ON="#3b1c2b", ON_INK="#1c0d14", SHADE=0.55, RIM="#8c7080"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The unit on the boards: Clear at 35 %, a sub on the song's tonic (G, 49.0 Hz), some
# harmonics, tight and lift, the exciter on presence and air.
STATE = dict(amount=0.35, char=0, sub=0.40, harm=0.25, tight=0.20, lift=0.30, xover=100.0, body=0.15, pres=0.35,
             air=0.45, color=0.5, match=1, mix=1.0, out=0.0)
CHARS = [("Clear", "All-round polish: the lows held, the details lifted, a little air."),
         ("Punch", "For beats: the lows tightened, the hits let through, presence."),
         ("Warm", "Warmth: even harmonics in the body, the top smoothed."),
         ("Air", "Openness: the top lifted from underneath and excited."),
         ("Loud", "Density: every band squeezed from above and below.")]
BANDS = [("Lows", "+0.0 dB", 0.0), ("Low mids", "+0.0 dB", 0.0), ("Presence", "+3.3 dB", 3.3), ("Air", "+1.6 dB", 1.6)]


# ------------------------------------------------------------------ parts
def lacquer(s, x, y, w, h):
    """The pearl lacquer with its rose blush (Material::Lacquer): a soft radial bloom."""
    s.rect(x, y, w, h, 0, fill=s.lin([(0, LACQ[0]), (1, mix(LACQ[0], "#000000", 0.08))]))
    s.rect(x, y, w, h, 0, fill=s.rad([(0, LACQ[1], 0.95), (1, LACQ[1], 0)], cx=0.5, cy=0.42, r=0.62))


def plate(s, x, y, w, h, r=8):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10)


def heading(s, x, y, w, title, size=12):
    """Wide-spaced light capitals between printed rules (the skin's lettering)."""
    tw = len(title) * size * 0.86
    cx = x + w / 2
    s.text(cx, y + 4, title, size, LABEL, SANS, 500, "middle", track=0.22, upper=True)
    s.line(x, y, cx - tw / 2 - 10, y, RULE, 1)
    s.line(cx + tw / 2 + 10, y, x + w, y, RULE, 1)


def vwell(s, cx, y, w, value, unit, size=12.5, gold=False):
    well(s, cx - w / 2, y, w, 22, 3, ground=WELL, edge=WELL_EDGE)
    col = GOLD_T if gold else INK
    if unit:
        s.text(cx + 6, y + 15.5, value, size, col, MONO, 500, "end")
        s.text(cx + 9, y + 15.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + 15.5, value, size, col, MONO, 500, "middle")


def cap(s, cx, cy, r, v, default=0.0, acc=None):
    knob_cap(s, cx, cy, r, v, acc or ACC, skirt=SKIRT, scale_ink=SCALE, ticks=11, default=default)
    # a lit rim round the knurled skirt: the whole knob reads, not only its silver cap
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)


def kcell(s, cx, top, label, value, unit, v, r=24, default=0.0, gold=False, ww=78, slot=None):
    """A labelled knob over its value; `slot` (the row's largest radius) centres it on the row
    and lines its well up with the hero's."""
    slot = slot or r
    s.text(cx, top + 10, label, 11, LABEL, SANS, 500, "middle", track=0.14, upper=True)
    cy = top + 26 + slot
    cap(s, cx, cy, r, v, default, acc=GOLD if gold and THEME != "paper" else None)
    vwell(s, cx, cy + slot + 13, ww, value, unit, gold=gold)


def pills(s, x, y, w, h, labels, chosen, size=11.5):
    segmented(s, x, y, w, h, labels, chosen, ACC, ground=PLATE, ink=LABEL, size=size, on_ink=ON_INK,
              sep="#ffffff" if THEME != "paper" else LABEL, well_mix=("#000000", 0.35 if THEME != "paper" else 0.08),
              edge=PLATE_EDGE)


def wrap(text, n):
    out, line = [], ""
    for w_ in text.split():
        if len(line) + len(w_) + 1 > n:
            out.append(line)
            line = w_
        else:
            line = (line + " " + w_).strip()
    out.append(line)
    return out


def facet(s, x, y, w, h, name, what, on):
    """A character facet: a plate with chamfered ends (round 41's facets), a lamp, the name and
    its one line; the chosen one edged and lit in rose."""
    c = 12
    pts = [(x + c, y), (x + w - c, y), (x + w, y + h / 2), (x + w - c, y + h), (x + c, y + h), (x, y + h / 2)]
    s.poly(pts, fill=FACET_ON if on else FACET, stroke=ACC if on else PLATE_EDGE, sw=1.6 if on else 1, closed=True)
    lx = x + 26
    if on:
        s.circle(lx, y + 21, 7, fill=ACC, op=0.25)
        s.circle(lx, y + 21, 4.2, fill=ACC)
    else:
        s.circle(lx, y + 21, 4.2, fill="none", stroke=DIM, sw=1.2)
    s.text(lx + 16, y + 25.5, name, 13.5, ACC_T if on else INK, SANS, 600)
    for i, ln in enumerate(wrap(what, 41)):
        s.text(lx + 16, y + 42 + i * 13.5, ln, 11, LABEL if on else DIM, SANS, 400)


# ------------------------------------------------------------------ the corona
def sun(s, cx, cy, r, v):
    """The one knob: a dark glass sun with a fine guilloché, a rose index; the amount as a ring
    of ticks round it lit in rose up to the value."""
    # the amount: one calm arc (the rays outside are the harmonics; two tick rings were busy)
    for i in range(11):
        x0, y0 = pt(cx, cy, r + 17, ang(i / 10))
        x1, y1 = pt(cx, cy, r + 21, ang(i / 10))
        s.line(x0, y0, x1, y1, "#7a4a60", 1.2)
    s.path(arc(cx, cy, r + 11, ang(0), ang(1)), stroke="#3e2230", sw=6, extra=' stroke-linecap="round"')
    if v > 0:
        s.path(arc(cx, cy, r + 11, ang(0), ang(v)), stroke=ROSE, sw=6, extra=' stroke-linecap="round"')
    s.circle(cx, cy, r + 3, fill="#000", op=0.7, filt=s.shadow(4, 5, 0.7))
    s.circle(cx, cy, r, fill=s.rad([(0, "#3a2430"), (0.7, "#1a0f15"), (1, "#0d070a")], cx=0.42, cy=0.32, r=0.8))
    for k in range(1, 9):
        s.circle(cx, cy, r * k / 9, fill="none", stroke="#ffffff", sw=0.5, op=0.035 + 0.006 * k)
    s.circle(cx, cy, r - 1, fill="none", stroke="#7a4a60", sw=1.2, op=0.8)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.25, a)
    x1, y1 = pt(cx, cy, r * 0.86, a)
    s.line(x0, y0, x1, y1, ROSE, 4)
    s.circle(x1, y1, 3, fill="#ffffff")


def corona(s, cx, cy):
    """The sun, its rays (the harmonics the exciter adds, by band) and its ring (the
    character's four bands: gold where it lifts, rose where it holds back)."""
    s.circle(cx, cy, 180, fill=s.rad([(0, "#5a2240" if GLOW else "#4a1d33", 0.9 if GLOW else 0.85),
                                      (0.6, "#2a0f1d", 0.5), (1, GLASS, 0)]))
    # the rays: low mids ← body, presence ← pres, air ← air (angles of the ring's sectors)
    ring_r = 134
    secs = [(math.radians(140), math.radians(215)), (math.radians(222), math.radians(268)),
            (math.radians(272), math.radians(318)), (math.radians(325), math.radians(400))]
    ex = [0.0, STATE["body"], STATE["pres"], STATE["air"]]
    for (a0, a1), e in zip(secs, ex):
        n = 9
        for k in range(n):
            a = a0 + (a1 - a0) * (k + 0.5) / n
            ln = 9 + 23 * e * (0.7 + 0.3 * math.sin(k * 1.7))
            x0, y0 = pt(cx, cy, 99, a)
            x1, y1 = pt(cx, cy, 99 + ln, a)
            s.line(x0, y0, x1, y1, GOLD if e > 0 else "#5a3a2a", 2 if e > 0 else 1.2, op=0.95 if e > 0 else 0.7)
    for (a0, a1), (name, val, g) in zip(secs, BANDS):
        s.path(arc(cx, cy, ring_r, a0, a1), stroke="#4a2a3a", sw=7, extra=' stroke-linecap="round"')
        if g > 0:
            s.path(arc(cx, cy, ring_r, a0, a0 + (a1 - a0) * min(1, g / 6)), stroke=GOLD, sw=7,
                   extra=' stroke-linecap="round"')
        am = (a0 + a1) / 2
        lx, ly = pt(cx, cy, ring_r + 30, am)
        anchor = "end" if math.cos(am) < -0.3 else "start" if math.cos(am) > 0.3 else "middle"
        s.text(lx, ly - 2, name, 11.5, G_DIM, SANS, 600, anchor, track=0.12, upper=True)
        s.text(lx, ly + 13, val, 12, GOLD if g > 0 else G_INK, MONO, 500, anchor)
    sun(s, cx, cy, 74, STATE["amount"])
    s.text(cx, cy + 112, "35 %", 22, G_INK, SANS, 500, "middle")
    s.text(cx, cy + 130, "AMOUNT", 11.5, G_DIM, SANS, 600, "middle", track=0.22)


def lx_(f, x0, w):
    return x0 + w * math.log10(f / 20) / 3


def spectrum(s, x, y, w, h, big=False):
    """What it does to the sound, on a log axis: the tone the character draws (rose), the sub
    under the bass and the lift on the tonic (gold), the harmonics added by band (gold rays)."""
    s.rect(x, y, w, h, 4, fill="#0a0508", op=0.6)
    gx, gw = x + 40, w - 52
    top, bot = y + 28, y + h - 24
    zero = (top + bot) / 2
    k = (bot - top) / 2 / 6  # px per dB, ±6 dB
    for f, lab in ((50, "50"), (100, "100"), (200, ""), (500, "500"), (1000, "1k"), (2000, ""), (5000, "5k"),
                   (10000, "10k"), (20000, "20k")):
        xx = lx_(f, gx, gw)
        s.line(xx, top, xx, bot, G_GRID_HI if lab in ("100", "1k", "10k") else G_GRID, 1)
        if lab:
            s.text(xx, bot + 15, lab, 11, G_DIM, MONO, 400, "middle")
    s.text(gx + gw, bot + 15, "Hz", 9.5, G_DIM, SANS, 500, "start") if False else None
    for db in (6, 0, -6):
        yy = zero - db * k
        s.line(gx, yy, gx + gw, yy, G_GRID_HI if db == 0 else G_GRID, 1)
        s.text(gx - 6, yy + 3.5, f"+{db}" if db > 0 else ("0 dB" if db == 0 else f"−{-db}"), 11, G_DIM, MONO, 400,
               "end")
    data_open(s)
    # the harmonics added: gold rays standing on the zero line in each exciter band
    for f0, f1, e in ((250, 700, STATE["body"]), (1500, 4500, STATE["pres"]), (7000, 20000, STATE["air"])):
        n = 18
        for i in range(n):
            f = f0 * (f1 / f0) ** ((i + 0.5) / n)
            hh = (2 + 6 * e) * k * (0.55 + 0.45 * abs(math.sin(i * 2.3)))
            xx = lx_(f, gx, gw)
            s.line(xx, zero, xx, zero - hh * 0.5, GOLD, 1.1, op=0.75)
    # the sub (gold body) at the tonic an octave under the bass, and the lift on the tonic
    sub = []
    for i in range(0, 61):
        f = 20 * (200 / 20) ** (i / 60)
        g = 5.2 * STATE["sub"] / 0.4 * math.exp(-((math.log2(f / 49)) / 0.22) ** 2)
        sub.append((lx_(f, gx, gw), zero - g * k * 0.8))
    s.poly([(lx_(20, gx, gw), zero)] + sub + [(lx_(200, gx, gw), zero)], fill=GOLD, op=0.35, closed=True)
    s.poly(sub, stroke=GOLD, sw=1.4)
    # the tone: before (flat, dashed), after (rose)
    s.line(gx, zero, gx + gw, zero, G_INK, 1, op=0.5, dash="4 4")
    pts = []
    for i in range(0, 241):
        f = 20 * 1000 ** (i / 240)
        g = 3.3 * math.exp(-((math.log2(f / 2800)) / 1.1) ** 2)
        g += 1.6 / (1 + (9000 / f) ** 2)
        g += 1.8 * STATE["lift"] / 0.3 * (math.exp(-((math.log2(f / 98)) / 0.12) ** 2))
        pts.append((lx_(f, gx, gw), zero - g * k))
    if GLOW:  # Night: the traces bloom on the glass
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-20%" y="-50%" width="140%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        s.raw(f'<g filter="url(#{gid})" opacity="0.9">')
        s.poly(pts, stroke=ROSE, sw=3)
        s.poly(sub, stroke=GOLD, sw=2.4)
        s.raw("</g>")
    s.poly(pts, stroke=ROSE, sw=2.2)
    data_close(s)
    # legend
    lx, ly = gx + 4, y + 16
    s.line(lx, ly - 4, lx + 16, ly - 4, ROSE, 2.2)
    s.text(lx + 22, ly, "Tone", 11, G_INK, SANS, 500)
    s.rect(lx + 64, ly - 9, 14, 9, 1.5, fill=GOLD, op=0.6)
    s.text(lx + 84, ly, "Sub on G1 · 49 Hz", 11, G_INK, SANS, 500)
    for i in range(4):
        s.line(lx + 204 + i * 3.5, ly, lx + 204 + i * 3.5, ly - 9, GOLD, 1.1)
    s.text(lx + 222, ly, "Harmonics added", 11, G_INK, SANS, 500)
    s.text(x + w - 10, ly, "WHAT IT DOES", 11, G_DIM, SANS, 600, "end", track=0.14)
    return gx, gw


# ------------------------------------------------------------------ A
def low_end(s, x, y, w, h):
    """The low end: the key on a keyboard, the low band drawn with its crossover handle,
    the sub's mode, four knobs."""
    plate(s, x, y, w, h)
    heading(s, x + 16, y + 22, w - 32, "Low end")
    s.text(x + 18, y + 52, "TUNED TO", 11, LABEL, SANS, 500, track=0.14)
    s.text(x + 18, y + 84, "G1", 30, GOLD_T, SANS, 500)
    s.text(x + 64, y + 84, "49.0 Hz", 13, INK, MONO, 500)
    # the key field (a drawn field with a chevron)
    fx, fy, fw = x + w - 146, y + 62, 128
    s.text(fx, y + 52, "KEY", 11, LABEL, SANS, 500, track=0.14)
    well(s, fx, fy, fw, 26, 4, ground=WELL, edge=WELL_EDGE)
    s.text(fx + 10, fy + 17.5, "The song's · G", 11, INK, SANS, 500)
    s.path(f"M{fx + fw - 16},{fy + 11} l4,4 l4,-4", stroke=DIM, sw=1.4)
    # one octave, G lit
    kx, ky, kw, kh = x + 18, y + 104, (w - 36) / 7, 46
    whites = ["C", "D", "E", "F", "G", "A", "B"]
    for i, n in enumerate(whites):
        on = n == "G"
        s.rect(kx + i * kw, ky, kw - 2, kh, 2, fill=GOLD if on else ("#efe7ea" if THEME != "paper" else "#ffffff"),
               stroke=PLATE_EDGE, sw=1)
        if n in ("C", "G"):  # a keyboard needs no letters on every key: C to find it, G for the tonic
            s.text(kx + i * kw + kw / 2 - 1, ky + kh - 7, n, 11.5, "#3a2210", SANS, 600, "middle")
    for i in (0, 1, 3, 4, 5):
        bx = kx + (i + 1) * kw - kw * 0.3 - 1
        s.rect(bx, ky, kw * 0.6, kh * 0.6, 1.5, fill="#1a1016")
    # sub follows
    s.text(x + 18, y + 183, "SUB FOLLOWS", 11, LABEL, SANS, 500, track=0.14)
    pills(s, x + 116, y + 166, w - 134, 26, ["Octave down", "Tonic"], 1)
    # the low band: 20–250 Hz, the sub, the lift, the crossover handle
    gx, gy, gw, gh = x + 18, y + 204, w - 36, 84
    s.rect(gx, gy, gw, gh, 4, fill=GLASS, stroke=GLASS_EDGE, sw=1)
    X = lambda f: gx + 8 + (gw - 16) * math.log(f / 20) / math.log(250 / 20)
    base = gy + gh - 20
    for f, lab in ((20, "20"), (49, "49"), (100, "100"), (250, "250 Hz")):
        s.line(X(f), gy + 6, X(f), base, G_GRID, 1)
        s.text(X(f), gy + gh - 6, lab, 11, G_DIM, MONO, 400, "end" if f == 250 else "middle" if f != 20 else "start")
    s.line(gx + 6, base, gx + gw - 6, base, G_GRID_HI, 1)
    bass, subc = [], []
    for i in range(61):
        f = 20 * (250 / 20) ** (i / 60)
        bass.append((X(f), base - 44 * math.exp(-((math.log2(f / 98)) / 0.35) ** 2)))
        subc.append((X(f), base - 36 * math.exp(-((math.log2(f / 49)) / 0.16) ** 2)))
    data_open(s)
    s.poly([(X(20), base)] + subc + [(X(250), base)], fill=GOLD, op=0.4, closed=True)
    s.poly(subc, stroke=GOLD, sw=1.4)
    s.poly(bass, stroke=G_INK, sw=1.2, op=0.7)
    data_close(s)
    xo = X(STATE["xover"])
    s.rect(xo, gy + 4, X(250) - xo, base - gy - 4, 0, fill="#ffffff", op=0.04)
    s.line(xo, gy + 4, xo, base, ROSE, 1.4, dash="3 3")
    s.circle(xo, gy + 14, 5, fill=GLASS, stroke=ROSE, sw=2)
    # the crossover's reading: two lines, out where the bass has already fallen away, a rose
    # leader from the handle (one line of 11 px words no longer fits beside the handle)
    cx0, cw = X(132), 62
    s.line(xo + 5, gy + 14, cx0, gy + 14, ROSE, 1.2)
    s.rect(cx0, gy + 5, cw, 36, 3, fill="#24101a", stroke=G_GRID_HI, sw=1)
    s.text(cx0 + cw / 2, gy + 19, "UP TO", 11, G_DIM, SANS, 600, "middle", track=0.06)
    s.text(cx0 + cw / 2, gy + 35, "100 Hz", 11.5, G_INK, MONO, 500, "middle")
    s.text(gx + 10, gy + 18, "Bass", 11, G_INK, SANS, 500, op=0.85)
    s.text(X(49) - 10, gy + 32, "Sub", 11, GOLD, SANS, 600, "end")
    # four knobs
    c1, c2 = x + w * 0.27, x + w * 0.73
    kcell(s, c1, y + 298, "Sub", "40", "%", STATE["sub"], gold=True, r=28)
    kcell(s, c2, y + 298, "Lift on the tonic", "30", "%", STATE["lift"], gold=True, r=24, slot=28)
    kcell(s, c1, y + 426, "Bass harmonics", "25", "%", STATE["harm"])
    kcell(s, c2, y + 426, "Tight", "20", "%", STATE["tight"])
    # what the low end does now
    ry = y + h - 52
    s.line(x + 18, ry - 12, x + w - 18, ry - 12, RULE, 1)
    s.text(x + 18, ry + 4, "TIGHT NOW", 11, LABEL, SANS, 500, track=0.14)
    s.text(x + w - 18, ry + 4, "−1.4 dB", 12, INK, MONO, 500, "end")
    s.text(x + 18, ry + 26, "SUB NOW", 11, LABEL, SANS, 500, track=0.14)
    s.text(x + w - 18, ry + 26, "−9.6 dBFS", 12, GOLD_T, MONO, 500, "end")


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    lacquer(s, 0, 38, W, 628)
    # characters
    plate(s, 14, 48, 290, 380)
    heading(s, 30, 70, 258, "Character")
    for i, (name, what) in enumerate(CHARS):
        facet(s, 26, 86 + i * 66, 266, 60, name, what, i == STATE["char"])
    # output, under the characters
    plate(s, 14, 438, 290, 220)
    heading(s, 30, 460, 258, "Output")
    s.text(30, 488, "LEVEL MATCH", 11, LABEL, SANS, 500, track=0.14)
    pills(s, 30, 496, 258, 26, ["Off", "On"], 1)
    s.text(30, 538, "Heard as colour, not loudness: +0.2 dB", 11, DIM, SANS, 400)
    kcell(s, 98, 550, "Mix", "100", "%", 1.0, ww=70, r=26)
    kcell(s, 224, 550, "Output", "+0.0", "dB", 0.5, default=0.5, ww=74, r=26)
    # the corona and what it does, one glass
    gx, gy, gw, gh = 314, 48, 680, 500
    s.rect(gx - 1, gy - 1, gw + 2, gh + 2, 10, fill=GLASS_EDGE)
    s.rect(gx, gy, gw, gh, 9, fill=s.rad([(0, "#1c0c14"), (1, GLASS)], cx=0.5, cy=0.4, r=0.7))
    if GLOW:
        s.rect(gx, gy, gw, gh, 9, fill="none", stroke=ROSE, sw=1, op=0.35)
    corona(s, gx + gw / 2, gy + 174)
    sx, sw_ = spectrum(s, gx + 12, gy + 322, gw - 24, 170)
    # the exciter, its knobs under their own frequencies on the strip above
    plate(s, 314, 558, 680, 100)
    s.text(334, 612, "EXCITER", 12, LABEL, SANS, 500, track=0.22)
    ccx = 500
    s.text(ccx, 576, "COLOUR", 11, LABEL, SANS, 500, "middle", track=0.14)
    cap(s, ccx - 26, 616, 24, 0.5, default=0.5)
    vwell(s, ccx + 26, 605, 50, "50", "%", 12)
    s.text(ccx - 56, 652, "EVEN", 11, SCALE, SANS, 600, "end", track=0.06)
    s.text(ccx + 4, 652, "ODD", 11, SCALE, SANS, 600, "start", track=0.06)
    for f, lab, val, v in ((400, "Body", "15", STATE["body"]), (2500, "Presence", "35", STATE["pres"]),
                           (11000, "Air", "45", STATE["air"])):
        cx = lx_(f, sx, sw_)
        s.poly([(cx - 6, 558), (cx + 6, 558), (cx, 551)], fill=GOLD if THEME != "paper" else GOLD_T, closed=True)
        s.text(cx, 576, lab, 11, LABEL, SANS, 500, "middle", track=0.14, upper=True)
        cap(s, cx - 26, 616, 24, v, acc=GOLD if THEME != "paper" else None)
        vwell(s, cx + 26, 605, 50, val, "%", 12)
    low_end(s, 1004, 48, 302, 610)
    return s


def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("gold value in well", GOLD_T, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("facet name", INK, FACET, "text"),
        ("facet line", DIM, FACET, "text"), ("chosen facet name", ACC_T, FACET_ON, "text"),
        ("chosen facet line", LABEL, FACET_ON, "text"), ("chosen facet edge", ACC, PLATE, "ui"),
        ("heading on plate", LABEL, PLATE, "text"), ("pill chosen", ON_INK, ACC, "text"),
        ("pill other", LABEL, mix(PLATE, "#000000", 0.35 if THEME != "paper" else 0.08), "text"),
        ("knob arc", ACC, PLATE, "ui"), ("knob scale", SCALE, PLATE, "ui"), ("cap on skirt", "#9aa1aa", SKIRT, "ui"), ("knob rim on plate", RIM, PLATE, "ui"),
        ("tuned note", GOLD_T, PLATE, "text"), ("glass ink", G_INK, GLASS, "text"), ("glass dim", G_DIM, GLASS, "text"),
        ("tone trace", ROSE, GLASS, "ui"), ("sub trace", GOLD, GLASS, "ui"), ("amount ticks lit", ROSE, GLASS, "ui"),
        ("amount track", "#3e2230", GLASS, "decor"), ("scale ticks", "#7a4a60", GLASS, "decor"), ("chip ink", G_INK, "#24101a", "text"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    use("slate")
    s = frame(UNIT, DECK)
    lacquer(s, 0, 38, W, 628)
    gx, gy, gw, gh = 14, 48, 1292, 270
    s.rect(gx, gy, gw, gh, 9, fill=s.rad([(0, "#1c0c14"), (1, GLASS)], cx=0.5, cy=0.4, r=0.7), stroke=GLASS_EDGE, sw=1)
    spectrum(s, gx + 14, gy + 10, gw - 28, gh - 20)
    # characters, left
    plate(s, 14, 330, 380, 328)
    heading(s, 30, 352, 348, "Character")
    for i, (name, what) in enumerate(CHARS):
        on = i == 0
        kx, ky = 30 + (i % 3) * 116, 370 + (i // 3) * 52
        s.rect(kx, ky, 108, 42, 5, fill=FACET_ON if on else FACET, stroke=ACC if on else PLATE_EDGE, sw=1.4)
        s.text(kx + 54, ky + 26, name, 13, ACC_T if on else INK, SANS, 600, "middle")
    for i, ln in enumerate(wrap(CHARS[0][1], 50)):
        s.text(30, 504 + i * 16, ln, 11, LABEL, SANS, 400)
    s.text(30, 560, "LEVEL MATCH", 10, LABEL, SANS, 500, track=0.14)
    pills(s, 30, 568, 160, 26, ["Off", "On"], 1)
    kcell(s, 252, 552, "Mix", "100", "%", 1.0, ww=68)
    kcell(s, 340, 552, "Output", "+0.0", "dB", 0.5, default=0.5, ww=70)
    # the sun, centre
    cx, cy = 560, 486
    s.rect(404, 330, 312, 328, 9, fill=s.rad([(0, "#2a1020"), (1, GLASS)]), stroke=GLASS_EDGE, sw=1)
    sun(s, cx, cy - 10, 90, STATE["amount"])
    s.text(cx, cy + 116, "AMOUNT  35 %", 12, G_INK, SANS, 500, "middle", track=0.16)
    # low end + exciter, right
    plate(s, 726, 330, 580, 328)
    heading(s, 742, 352, 260, "Low end")
    heading(s, 1030, 352, 260, "Exciter")
    s.text(742, 382, "SUB FOLLOWS", 10, LABEL, SANS, 500, track=0.14)
    pills(s, 742, 390, 260, 26, ["Octave down", "Tonic"], 1)
    s.text(742, 440, "TUNED TO  G1 · 49.0 Hz · the song's key", 10.5, GOLD_T, SANS, 500)
    for i, (lab, v, val) in enumerate((("Sub", 0.4, "40"), ("Harmonics", 0.25, "25"), ("Tight", 0.2, "20"),
                                        ("Lift", 0.3, "30"))):
        kcell(s, 774 + i * 66, 456, lab, val, "%", v, r=19, ww=56)
    for i, (lab, v, val) in enumerate((("Body", 0.15, "15"), ("Presence", 0.35, "35"), ("Air", 0.45, "45"),
                                        ("Colour", 0.5, "50"))):
        kcell(s, 1062 + i * 66, 380, lab, val, "%", v, r=19, ww=56)
    kcell(s, 1160, 520, "Low band up to", "100", "Hz", 0.3, r=19, ww=70)
    return s


TEXT = dict(
    hoy_es="Su sol (la perilla única) ya era propio, pero la mitad de la ventana es oscuridad vacía: los cinco "
           "caracteres son placas casi negras con palabras diminutas, la columna derecha son lecturas sueltas y "
           "barritas, y abajo una fila de tarjetas con doce perillas pequeñas. No se ve qué le hace al sonido.",
    piel_es="Se conserva: laca perla con rubor rosa alrededor de un cristal oscuro (la corona), el sol con sus "
            "rayos dorados (los armónicos) y su anillo de cuatro bandas, tapas plateadas, píldoras, capitales "
            "espaciadas; rosa amanecer y oro.",
    A_es="El sol se queda en el centro y el vacío se llena con lo que hace: bajo la corona, en el mismo cristal, "
         "una franja de espectro (el tono que dibuja el carácter en rosa, el sub y el realce en la tónica en oro, "
         "los armónicos añadidos como rayitos dorados por banda); las perillas del excitador debajo, cada una bajo "
         "su frecuencia. A la izquierda, los cinco caracteres como facetas grandes con su línea; debajo, la salida "
         "(igualar nivel, Mezcla, Salida). A la derecha, el panel de graves: la tonalidad en un teclado (Sol "
         "encendido, 49.0 Hz), qué sigue el sub, la banda grave dibujada con su corte arrastrable «hasta 100 Hz», "
         "cuatro perillas y lo que hace ahora.",
    B_es="El espectro a lo ancho arriba; abajo el sol en el centro, los caracteres a la izquierda y graves, "
         "excitador y salida a la derecha en filas de perillas pequeñas.",
    why_es="Conserva la identidad aprobada en la ronda 41 (el sol) y responde a la falta: ya no hay oscuridad vacía "
           "y se ve el efecto. B pierde el sol como protagonista y vuelve a las perillas pequeñas.",
    fault_en="a large empty dark area; tiny words; twelve small knobs in a strip; nothing shows what it does",
    A_en="«Sun and spectrum»: the sun kept, a spectrum strip on the same glass (tone, sub, lift, harmonics), the "
         "exciter's knobs under their frequencies, large character facets, a low-end panel with keyboard, low "
         "band and crossover handle",
    B_en="«Spectrum»: the spectrum across the top, the sun in the lower middle, small knob rows at the sides",
    why_en="keeps the approved sun and fills the void with the effect; B demotes the sun",
)


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, "A", None, DIRS,
                    [("slate", (314, 44, 994, 660), "Slate: el sol y lo que hace"),
                     ("paper", (10, 44, 314, 660), "Paper: caracteres y salida"),
                     ("night", (1000, 44, 1312, 660), "Night: los graves")],
                    note="Misma ventana (1320 × 690) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 3), score=8.0,
         changed=["First drawing: the sun kept, a spectrum strip on its glass, facets, a low-end panel"],
         still=["Sub now collides with its value", "Exciter knobs crowd each other", "Low-end rows cramped",
                "G and its octave read as «G 1»"]),
    dict(n=2, lenses=(4, 5, 4, 5, 4), score=8.8,
         changed=["Readouts stacked under a rule", "«G1 49.0 Hz»", "Frequency notches as small triangles on the "
                  "exciter plate's edge", "Colour gets its value well", "Night: the traces and the corona bloom"],
         still=["Up-to chip spills past its display at 200 %", "Presence and Air knobs touch"]),
    dict(n=3, lenses=(4, 5, 5, 5, 4), score=9.2,
         changed=["Up-to chip narrower, inside its display", "Air under 11 kHz (the middle of its band)",
                  "Exciter's two helper lines removed (the triangles say it)"],
         still=["Two radial patterns round the sun (amount ticks and harmonic rays) are busy"]),
    dict(n=4, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Amount as one calm rose arc with eleven scale marks; the rays alone are the harmonics"],
         still=["L: axis numbers 9.5 px and the facets' lines 10.5 px dim, the house minimum",
                "The kit must draw the Night bloom with its glow rings and be compared"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Every word at 11 px or more (Speculum showed the 10 px floor is not a wall): the spectrum's Hz "
                  "and dB axes, its legend and «WHAT IT DOES», the band names (11.5), the facets' lines (wrapped "
                  "at 41), the low band's axis, the keyboard's letters, every caption and unit; headings 12 px",
                  "The crossover reading as a two-line chip «UP TO / 100 Hz» out where the bass has fallen "
                  "away, a rose leader from the handle; «Sub» set left of its crest",
                  "Checked at 100 % and 200 % in Slate, Paper and Night: nothing touches"],
         still=["Nothing more known to change in the design; in code, the kit's Night bloom is diffed against "
                "this board"]),
    dict(n=6, lenses=(4, 5, 3, 4, 5), score=8.4,
         changed=["Review (the coordinator, 2026-12-20) — row 5's 10 withdrawn, measured with measure2: the "
                  "exciter's knobs show 25 px (a dark skirt on a dark plate leaves only the silver cap), the "
                  "low-end and output knobs 27 px; the low-end column is the densest region (21 items per "
                  "200 × 200 against a median of 6.5); «What it does» is a 108 px strip for the face's main "
                  "explanation"],
         still=["Knobs that read at their size", "Room or hierarchy in the low end", "A larger strip"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["A lit rim on every knob's skirt (4.2:1 Slate, 4.1:1 Night against the plate; Paper's dark "
                  "skirt already stands 16:1): visible diameters now exciter 48 px (was 25), low end 48 px with "
                  "Sub the hero at 56 px in gold (was 27), Mix and Output 52 px (was 27); the sun stays the "
                  "face's hero at 148 px (measured by hand: the tool sees its glow)",
                  "The corona drawn 12 % smaller (sun 74, ring 134) so «What it does» grows from 108 to 170 px "
                  "tall: the sub, the lift, the tone and the harmonics now read at a glance",
                  "Low end: «Sub follows» inline with its pills; the keyboard prints only C and the tuned G; Sub "
                  "and Lift on the tonic (gold) on the first row, wells aligned; Bass harmonics and Tight below; "
                  "densest window now 18 items (was 21)",
                  "measure2: no word or box over data in Slate, Paper or Night"],
         still=["The low end stays the densest region (18 against a median of 6.5); earned — it is a second "
                "instrument (key, mode, the band and its crossover, four knobs, two live readings). Folding the "
                "Key menu into the keyboard was weighed and kept apart: the menu says where the key comes from",
                "In code, the kit's Night bloom is diffed against this board"]),
]
