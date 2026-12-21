"""Spatium (the reverb, 1040 × 640) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/tone.rs SPATIUM): a hall at night — deep blue lacquer, the room in a
blue phosphor glow, indigo for the late field and cold cyan for the early reflections, soft
knobs (KnobShape::Soft), lamp keys (SwitchShape::Lamp), the Stripe plate, words as they are.

A «Bóveda» (pick): the decay by frequency is the hero, drawn as a vault. Low to high runs
    across; time runs up from the strike at the floor. The late field fills it in six fading
    slices, 10 dB each, so the vault's roof is where every frequency has fallen 60 dB: the
    decay curve itself, with its bands as handles. The pre-delay is the dark floor the sound
    has not reached, the early reflections the cyan sill above it. Under it, on the same
    frequency axis, the octave table and the post EQ's lane. Space and Decay are the heroes
    in the left column (the room's own decay a mark on Decay's scale); one deck below.
B «Planta»: the room seen from above — the source, the listener and the first reflections off
    the walls — over a small decay table, the knobs in two side columns.

The state drawn is today's shot: Room, Space 0.62 (Concert), 2.40 s, pre-delay 1/16 = 125 ms,
Distance 45 %, Character 35 %, Brightness 40 %; decay band 1 a low shelf at 220 Hz ×1.45, band
2 (chosen) a bell at 2.6 kHz ×0.55; post EQ A a low cut at 140 Hz, B a high shelf at 7.5 kHz,
−4 dB; ducking 6 dB. Every curve is computed from cantus_dsp::spatium_model's law.
"""
import math

from common5 import frame, standard_sheets, data_open, data_close, tw
import common5 as _c5
from svgkit import MONO, SANS, mix, arc, ang, pt, well

UNIT = "spatium"
NAME_ES = "Spatium (reverberación)"
DIRS = {"A": "«Bóveda»", "B": "«Planta»"}
PICK = "A"
W, H = 1040, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c5.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The phosphor glass is dark in every theme.
GLASS = "#080a1c"
GLASS_HI = "#11153a"
PGRID = "#1d2350"
PGRID_HI = "#333c7a"
P_INK = "#dfe3ff"
P_DIM = "#a3abdc"
LATE = "#8a8ef0"
LATE_HI = "#c3c6ff"
EARLY = "#62d3dc"
EARLY_HI = "#b4f1f5"
TONE = "#e3a7e8"
METER = "#5fd193"
WARN = "#f0b04a"

THEMES = {
    "slate": dict(GLOW=0, DECK=("#2a2a50", "#17172f"), PLATE="#33335f", EDGE="#0d0d1e", INK="#f1f2ff",
                  LABEL="#dfe1fb", DIM="#b6b9e2", ACC="#9ea2f5", ACC_T="#c8cbff", TRACK="#1d1d3a",
                  WELL="#10102a", WELL_EDGE="#000000", BODY="#1e1e36", RIM="#a3a6d8", SCALE="#8f93c4",
                  RULE="#53548a", SHADE=0.45, KEY=("#474980", "#363767"), KEY_ON=("#b3b6ff", "#8a8df0"),
                  KEY_ON_INK="#10102a", LAMP_OFF="#15152e", CYAN="#62d3dc"),
    "paper": dict(GLOW=0, DECK=("#d5d6ef", "#b9bbdf"), PLATE="#e6e7f8", EDGE="#9396c6", INK="#14143a",
                  LABEL="#24245a", DIM="#4b4d85", ACC="#3f3bcb", ACC_T="#3f3bcb", TRACK="#b4b6da",
                  WELL="#f8f8fe", WELL_EDGE="#8b8ec2", BODY="#f1f1f8", RIM="#6a6899", SCALE="#565890",
                  RULE="#b0b2d8", SHADE=0.12, KEY=("#f4f4fd", "#d8d9f1"), KEY_ON=("#5d5be0", "#403ec4"),
                  KEY_ON_INK="#ffffff", LAMP_OFF="#a3a5cc", CYAN="#0f7480"),
    "night": dict(GLOW=2.2, DECK=("#1a1a3c", "#0b0b1c"), PLATE="#212148", EDGE="#050510", INK="#eceeff",
                  LABEL="#d3d6f7", DIM="#a6aad8", ACC="#9296f2", ACC_T="#bfc3ff", TRACK="#101024",
                  WELL="#090918", WELL_EDGE="#000000", BODY="#141428", RIM="#8f93ca", SCALE="#8287ba",
                  RULE="#3f4076", SHADE=0.55, KEY=("#33346a", "#25264f"), KEY_ON=("#a6aaff", "#7c80ea"),
                  KEY_ON_INK="#090918", LAMP_OFF="#0c0c1e", CYAN="#58c9d3"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# cantus_dsp::spatium_model: the room interpolated between Church and Concert at Space 0.62
# (position 6.82 of 11), its bass and air shape, the brightness and the decay bands.
_T = 0.62 * 11 - 6
_geo = lambda a, b: math.exp(math.log(a) * (1 - _T) + math.log(b) * _T)
_lin = lambda a, b: a + (b - a) * _T
ROOM = dict(decay=_geo(1.8, 2.3), bass=_lin(1.3, 1.25), air=_lin(0.6, 0.62), er0=_geo(8, 10), er1=_geo(50, 60),
            n=round(_lin(15, 16)), fall=_lin(12, 13), gap=_geo(14, 17))
DECAY, BRIGHT, CHARACTER, DISTANCE, PRE = 2.4, 0.40, 0.35, 0.45, 0.125


def above(hz, corner):
    r = (hz / corner) ** 2
    return r / (1 + r)


def base_t60(hz):
    sh = lambda f: math.log2(ROOM["bass"]) * (1 - above(f, 220)) + math.log2(ROOM["air"]) * above(f, 5500) * 1.35
    top = (BRIGHT - 0.5) * 4.0
    return DECAY * 2 ** (sh(hz) - sh(1000)) * 2 ** (top * (above(hz, 3000) - above(1000, 3000)))


def _mag(num, den, w):
    s = 1j * w
    f = lambda c: abs(c[0] * s * s + c[1] * s + c[2])
    return f(num) / f(den)


def bell(hz, fc, gain, q):
    A = math.sqrt(gain)
    return _mag((1, A / q, 1), (1, 1 / (A * q), 1), hz / fc)


def low_shelf(hz, fc, gain, q=0.7071):
    A = math.sqrt(gain)
    r = math.sqrt(A) / q
    return A * _mag((1, r, A), (A, r, 1), hz / fc)


def high_shelf(hz, fc, gain, q=0.7071):
    A = math.sqrt(gain)
    r = math.sqrt(A) / q
    return A * _mag((A, r, 1), (1, r, A), hz / fc)


def t60(hz):
    return base_t60(hz) * low_shelf(hz, 220, 1.45) * bell(hz, 2600, 0.55, 1.1)


def eq_db(hz):
    """The post EQ: A a low cut at 140 Hz, 24 dB/oct; B a high shelf at 7.5 kHz, −4 dB."""
    r = (hz / 140) ** 8
    cut = 10 * math.log10(r / (1 + r))
    return cut + 20 * math.log10(high_shelf(hz, 7500, 10 ** (-4 / 20)))


def hash01(i, salt):
    m = 0xFFFFFFFF
    x = ((i * 0x9E3779B9) & m) ^ 0
    x = (x + (salt * 0x85EBCA6B)) & m
    x ^= x >> 16
    x = (x * 0x7FEB352D) & m
    x ^= x >> 15
    x = (x * 0x846CA68B) & m
    x ^= x >> 16
    return (x >> 8) / (1 << 24)


def er_pattern():
    """er_pattern(): per side, (ms after the pre-delay, gain) for the sixteen reflections."""
    n, out = ROOM["n"], []
    jit = min(0.95, 0.35 + 0.6 * CHARACTER)
    for side in range(2):
        rows = []
        for k in range(n):
            seed = k * 2 + side
            u = min(1, max(0, (k + 0.5 + jit * (hash01(seed, 11) - 0.5)) / n))
            t = ROOM["er0"] + (ROOM["er1"] - ROOM["er0"]) * u ** 0.8
            fall = ROOM["fall"] * (t - ROOM["er0"]) / (ROOM["er1"] - ROOM["er0"])
            g = 10 ** (-(fall + (hash01(seed, 23) - 0.5) * 4 * (0.5 + CHARACTER)) / 20)
            if k >= 2 and hash01(seed, 37) < 0.45:
                g = -g
            rows.append((t, g))
        e = math.sqrt(sum(g * g for _, g in rows))
        out.append([(t, g / e) for t, g in rows])
    return out


OCT = (63, 125, 250, 500, 1000, 2000, 4000, 8000)
CURVE = (4.46, 4.14, 3.15, 2.54, 2.20, 1.37, 1.23, 1.18)       # today's table, for the check
ENGINE = (4.46, 4.16, 3.17, 2.49, 2.25, 1.37, 1.16, 1.20)
MEASURED = (4.64, 3.39, 3.24, 2.56, 2.25, 1.51, 1.20, 1.24)


# What the engine's fitted filters reach: today's Engine row, and 1.26 s at the bottom of band 2,
# read from today's dotted curve on the 200 % shot (it cannot follow a dip that narrow whole).
_ENG = sorted(list(zip(OCT, ENGINE)) + [(2600, 1.26)])


def engine_t60(hz):
    if hz <= _ENG[0][0]:
        return _ENG[0][1]
    for (a, x), (b, y) in zip(_ENG, _ENG[1:]):
        if hz <= b:
            k = math.log(hz / a) / math.log(b / a)
            return x * (y / x) ** k
    return _ENG[-1][1]


# ------------------------------------------------------------------ parts
def lacquer(s, x, y, w, h):
    s.rect(x, y, w, h, 0, fill=s.lin([(0, DECK[0]), (1, DECK[1])]))
    s.rect(x, y, w, h * 0.4, 0, fill=s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.35), (1, "#ffffff", 0)]))


def plate(s, x, y, w, h, r=7):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.07)), (0.25, PLATE), (1, mix(PLATE, "#000000", 0.14))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.16 if THEME != "paper" else 0.7)


def word(s, x, y, text, size=12, fill=None, anchor="start", weight=500, track=0.02):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track)


def title(s, x, y, text, w=None, size=13, mark=None):
    """The Stripe plate: a lit tab, the section's name as it is, a rule to its end."""
    s.rect(x, y - 11, 3, 13, 1, fill=mark or ACC)
    word(s, x + 9, y, text, size, weight=600, track=0.05)
    if w:
        x0 = x + 9 + tw(text, size, SANS, 600, 0.05) + 10
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21, ink=None):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    fam = MONO
    if unit:
        vw, uw = tw(value, size, fam, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, ink or INK, fam, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, ink or INK, fam, 500, "middle")


def soft(s, cx, cy, r, v, default=0.0, ticks=11, hue=None, mark=None):
    """A soft knob (KnobShape::Soft): a satin rim on a matte body, a lit dot, the value's arc.
    `mark`: a cyan notch on the scale (the room's own decay)."""
    hue = hue or ACC
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 6, a)
        x1, y1 = pt(cx, cy, r + 9, a)
        s.line(x0, y0, x1, y1, SCALE, 1.1)
    sw = 3 if r < 30 else 4.5
    s.path(arc(cx, cy, r + 2.5, ang(0), ang(1)), stroke=TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.5, ang(min(v, default)), ang(max(v, default))), stroke=hue, sw=sw,
               extra=' stroke-linecap="round"')
    light = THEME == "paper"
    a = ang(default)              # the parameter's default, the kit's small mark
    s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 9.5, a), INK, 2, cap="butt")
    s.circle(cx, cy + 1, r, fill="#000" if not light else RIM, op=0.5, filt=s.shadow(3, 3, 0.5 if not light else 0.28))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.18)), (0.7, BODY), (1, mix(BODY, "#000000", 0.3 if not light else 0.14))],
                                   cx=0.42, cy=0.32, r=0.75))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4 if r < 30 else 1.8)
    s.circle(cx, cy, r * 0.74, fill=s.rad([(0, mix(BODY, "#ffffff", 0.14 if not light else 0.9)), (1, mix(BODY, "#000000", 0.12 if not light else 0.03))],
                                          cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.54, ang(v))
    s.circle(px, py, max(2.6, r * 0.085), fill=ACC_T if hue == ACC else CYAN if light else EARLY_HI)
    if mark is not None:
        a = ang(mark)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 14, a), CYAN, 2.6)


def knob_cell(s, cx, top, lab, v, val, unit, r=20, ww=62, default=0.0, hue=None, mark=None):
    word(s, cx, top + 11, lab, 12, anchor="middle")
    ky = top + 27 + r
    soft(s, cx, ky, r, v, default, hue=hue, mark=mark)
    vwell(s, cx, ky + r + 9, ww, val, unit)
    return ky


def hero_cell(s, cx, top, lab, v, val, unit, default=0.0, mark=None):
    """The room's two heroes (Space, Decay): 76 px, the scale's mark clear of the word."""
    word(s, cx, top + 11, lab, 13, anchor="middle", weight=600)
    ky = top + 33 + 38
    soft(s, cx, ky, 38, v, default, mark=mark)
    vwell(s, cx, ky + 47, 88, val, unit, size=14, h=23)
    return ky


def lamp_key(s, x, y, w, h, label, on, size=12, anchor="middle"):
    """SwitchShape::Lamp: a lacquered key; lit, the whole key glows indigo."""
    s.rect(x, y + 1.5, w, h, 5, fill="#000", op=SHADE)
    g = KEY_ON if on else KEY
    if on and GLOW:
        s.rect(x - 3, y - 3, w + 6, h + 6, 8, fill=ACC, op=0.18)
    s.rect(x, y, w, h, 5, fill=s.lin([(0, g[0]), (1, g[1])]), stroke=EDGE, sw=0.9)
    s.line(x + 5, y + 1, x + w - 5, y + 1, "#ffffff", 0.9, op=0.25)
    s.text(x + w / 2, y + h / 2 + size * 0.36, label, size, KEY_ON_INK if on else INK, SANS, 600 if on else 500, "middle")


def menu(s, x, y, w, text, h=22, size=12):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 9, y + h / 2 + size * 0.36, text, size, INK, SANS, 500)
    cx, cy = x + w - 12, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def glass(s, x, y, w, h, r=6):
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, mix(PLATE, "#000000", 0.5)), (1, mix(PLATE, "#ffffff", 0.12))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.35, cy=0.75, r=0.9))


def bloom(s, pts, col):
    if not GLOW:
        return
    for sw, op in ((10, 0.10), (5.5, 0.18)):
        s.poly(pts, stroke=col, sw=sw, op=op)


# ------------------------------------------------------------------ the vault
F0, F1 = 20.0, 20000.0
T_TOP = 5.0
FS = [F0 * (F1 / F0) ** (k / 240) for k in range(241)]


def hz_text(f):
    return f"{f / 1000:g}k" if f >= 1000 else f"{f:g}"


def vault(s, x, y, w, h):
    """The late field by frequency (across, log) and time (up from the strike, a root scale so
    the first tenths open out): six slices of 10 dB, the roof at −60 dB with its handles; the
    pre-delay's dark floor, the early reflections' cyan sill; under it, on the same axis, the
    octave table and the post EQ."""
    glass(s, x, y, w, h)
    gx0, gx1 = x + 44, x + w - 120
    yf, yt = y + 206, y + 14
    fx = lambda f: gx0 + math.log(f / F0) / math.log(F1 / F0) * (gx1 - gx0)
    ty = lambda t: yf - math.sqrt(t / T_TOP) * (yf - yt)
    ey0, ey1 = y + h - 59, y + h - 7       # the post EQ's lane
    ec = (ey0 + ey1) / 2
    gy = lambda d: ec - d / 14 * (ey1 - ey0) / 2
    # the grid: seconds, octaves
    for t in (0.5, 1, 2, 3, 4, 5):
        s.line(gx0, ty(t), gx1, ty(t), PGRID_HI if t in (1, 5) else PGRID, 0.8)
        s.text(gx0 - 7, ty(t) + 4, f"{t:g}" + (" s" if t == 5 else ""), 11, P_DIM, MONO, 500, "end")
    for f in OCT:
        s.line(fx(f), yt, fx(f), yf, PGRID, 0.8)
        s.line(fx(f), ey0, fx(f), ey1, PGRID, 0.8)
    s.line(gx0, yf, gx1, yf, PGRID_HI, 1.2)
    s.text(gx0 - 7, yf + 4, "0", 11, P_DIM, MONO, 500, "end")
    # the pre-delay: the floor the sound has not reached yet
    cp = s.clip(f'<rect x="{gx0}" y="{ty(PRE):.1f}" width="{gx1 - gx0}" height="{yf - ty(PRE):.1f}"/>')
    s.open(clip=cp)
    for k in range(-4, int((gx1 - gx0) / 9) + 2):
        xx = gx0 + k * 9
        s.line(xx, yf, xx + 36, yf - 36, PGRID_HI, 1, op=0.75)
    s.close()
    # the slices
    t0 = PRE + ROOM["gap"] / 1000
    roof = [(fx(f), ty(t0 + t60(f))) for f in FS]
    base = [(fx(f), ty(t0 + base_t60(f))) for f in FS]
    con = [[(fx(f), ty(t0 + t60(f) * k / 6)) for f in FS] for k in range(7)]
    data_open(s)
    for k in range(6):
        s.poly(con[k] + con[k + 1][::-1], fill=mix(GLASS, LATE, (0.95, 0.76, 0.58, 0.42, 0.28, 0.16)[k]), closed=True)
    for k in range(1, 6):
        s.poly(con[k], stroke=mix(GLASS, LATE_HI, 0.75 - k * 0.09), sw=0.9)
    # the early reflections: every tap of the pattern is a line of the sill
    a, b = ty(PRE + ROOM["er0"] / 1000), ty(PRE + ROOM["er1"] / 1000)
    s.rect(gx0, b, gx1 - gx0, a - b, 0, fill=EARLY, op=0.9)
    s.raw('<path d="M' + " L".join(f"{p[0]:.1f},{p[1]:.1f}" for p in base)
          + f'" fill="none" stroke="{P_INK}" stroke-width="1.3" stroke-dasharray="5 4" opacity="0.75"/>')
    bloom(s, roof, LATE)
    s.poly(roof, stroke=LATE_HI, sw=2.6)
    s.raw('<path d="M' + " L".join(f"{fx(f):.1f},{ty(t0 + engine_t60(f)):.1f}" for f in FS if 40 <= f <= 17000)
          + f'" fill="none" stroke="{P_INK}" stroke-width="1.8" stroke-dasharray="1.8 4"/>')
    data_close(s)
    s.line(gx0, ty(PRE), gx1, ty(PRE), P_INK, 1.2)
    for f, m in zip(OCT, MEASURED):
        s.circle(fx(f), ty(t0 + m), 3.4, fill=GLASS, stroke=P_INK, sw=1.5)
    # the roof's handles: the two bands, each with its number on a badge clear of the curves
    for n, f, on, up in ((1, 220, False, 25), (2, 2600, True, 42)):
        hx, hy = fx(f), ty(t0 + t60(f))
        s.line(hx, hy, hx, hy - up, P_INK if on else LATE_HI, 1.2)
        if on:
            s.circle(hx, hy, 11, fill="none", stroke=P_INK, sw=1.8)
        s.circle(hx, hy, 6.5, fill=LATE_HI, stroke=GLASS, sw=1.5)
        s.circle(hx, hy - up, 9, fill=P_INK if on else LATE, stroke=GLASS, sw=1.2)
        s.text(hx, hy - up + 4.2, str(n), 12, "#0c0d24", SANS, 700, "middle")
    # the margin: what each height is, named at it
    mx = gx1 + 12

    def tag(yy, ly, txt, col, handle=0):
        if handle:   # half a diamond, above the line for the early sill, below it for the pre-delay
            s.poly([(gx1 - 7, yy), (gx1, yy + 8 * handle), (gx1 + 7, yy)], fill=col, stroke=GLASS, sw=1, closed=True)
        if abs(ly - yy) > 1:
            s.poly([(gx1 + 6, yy + 3 * handle), (mx + 1, ly)], stroke=col, sw=1, op=0.7)
        s.text(mx + 4, ly + 4, txt, 11.5, col, SANS, 500)

    tag(roof[-1][1], roof[-1][1] - 2, "−60 dB", LATE_HI)
    tag(con[3][-1][1], con[3][-1][1], "−30 dB", P_DIM)
    tag((a + b) / 2, (a + b) / 2 - 7, "early 58.1 ms", EARLY_HI, -1)
    tag(ty(PRE) + 1, ty(PRE) + 11, "pre 125 ms", P_INK, 1)
    # the legend, in the clear corner over the highs
    lx, ly = fx(2600) + 22, yt + 12
    s.line(lx, ly - 4, lx + 18, ly - 4, LATE_HI, 2.6)
    s.text(lx + 25, ly, "60 dB down", 11, P_INK, SANS, 500)
    ex = lx + 25 + 78
    s.line(ex, ly - 4, ex + 14, ly - 4, P_INK, 1.8, dash="1.8 4", cap="butt")
    s.text(ex + 19, ly, "engine", 11, P_INK, SANS, 500)
    s.line(lx, ly + 11, lx + 18, ly + 11, P_INK, 1.3, dash="5 4", op=0.85)
    s.text(lx + 25, ly + 15, "without the bands", 11, P_INK, SANS, 500)
    s.circle(lx + 9, ly + 26, 3.4, fill=GLASS, stroke=P_INK, sw=1.5)
    s.text(lx + 25, ly + 30, "measured 3.19 s", 11, P_INK, SANS, 500)
    for k in range(6):
        s.rect(lx + k * 3, ly + 36, 3, 9, 0, fill=mix(GLASS, LATE, (0.95, 0.76, 0.58, 0.42, 0.28, 0.16)[k]))
    s.text(lx + 25, ly + 45, "each slice, 10 dB", 11, P_INK, SANS, 500)
    # the octave table on the same axis
    ry = yf + 15
    s.text(x + 10, ry, "Hz", 11, P_DIM, SANS, 500)
    for f in OCT + (20000,):
        s.text(fx(f), ry, hz_text(f), 11, P_DIM, MONO, 500, "middle")
    for i, (nm, row, col, wt) in enumerate((("Curve (s)", CURVE, LATE_HI, 600), ("Engine (s)", ENGINE, P_DIM, 500),
                                           ("Measured (s)", MEASURED, P_INK, 500))):
        yy = ry + 14 + i * 14
        s.text(x + 10, yy, nm, 11, col, SANS, wt)
        for f, v in zip(OCT, row):
            s.text(fx(f), yy, f"{v:.2f}", 11.5, col, MONO, wt, "middle")
    # the post EQ
    s.line(gx0, gy(0), gx1, gy(0), PGRID_HI, 1)
    for d in (12, 0, -12):
        s.text(gx0 - 7, gy(d) + 4, f"{'+' if d > 0 else '−' if d < 0 else ''}{abs(d)}", 11, P_DIM, MONO, 500, "end")
        if d:
            s.line(gx0, gy(d), gx1, gy(d), PGRID, 0.8)
    pts = [(fx(f), gy(eq_db(f))) for f in FS if eq_db(f) > -14]
    data_open(s)
    s.poly([(gx0, gy(0)), (gx0, gy(-14))] + pts + [(gx1, gy(0))], fill=TONE, op=0.16, closed=True)
    bloom(s, pts, TONE)
    s.poly(pts, stroke=TONE, sw=2)
    data_close(s)
    for lab, f in (("A", 140), ("B", 7500)):
        hx, hy = fx(f), gy(eq_db(f))
        s.line(hx, hy, hx, gy(9.5), TONE, 1.2)
        s.circle(hx, hy, 5.5, fill=TONE, stroke=GLASS, sw=1.5)
        s.circle(hx, gy(9.5), 8.5, fill=TONE, stroke=GLASS, sw=1.2)
        s.text(hx, gy(9.5) + 4.2, lab, 12, "#2a0d2c", SANS, 700, "middle")
    s.text(mx + 5, gy(0) + 4, "Post EQ", 11, TONE, SANS, 500)
    return fx, ty


def taps(s, x, y, w, h):
    """The early reflections after the pre-delay, over their window (er_pattern): left up,
    right down; the axis ends where the window does, 58.1 ms — the number of Size."""
    glass(s, x, y, w, h, 4)
    end = tw("58.1 ms", 11, MONO, 500)
    x0, x1, yc = x + 20, x + w - end - 11, y + h / 2
    tx = lambda t: x0 + t / ROOM["er1"] * (x1 - x0)
    s.line(x0, yc, x1, yc, PGRID_HI, 1)
    data_open(s)
    for side, rows in enumerate(er_pattern()):
        for t, g in rows:
            ln = abs(g) / 0.45 * (h / 2 - 4)
            s.line(tx(t), yc, tx(t), yc - ln if side == 0 else yc + ln, EARLY if side == 0 else mix(EARLY, GLASS, 0.25), 2, cap="butt")
    data_close(s)
    s.text(x + 11, yc - 5, "L", 11, P_DIM, SANS, 600, "middle")
    s.text(x + 11, yc + 13, "R", 11, P_DIM, SANS, 600, "middle")
    s.text(x + w - 6, yc + 4, "58.1 ms", 11, P_DIM, MONO, 500, "end")


EARLY_DB = 1.0 - 12.0 * DISTANCE           # er_level_db(), Early level at +0.0 dB
LATE_DB = -3.0 + 3.0 * DISTANCE            # late_level_db()


def balance(s, x, y, w, h):
    """What Distance does: the early reflections' level as heard and the late field's, on one
    scale from −12 to +2 dB (er_level_db, late_level_db)."""
    glass(s, x, y, w, h, 4)
    x0, x1 = x + 66, x + w - 58
    lx = lambda d: x0 + (d + 12) / 14 * (x1 - x0)
    s.line(lx(0), y + 4, lx(0), y + h - 4, PGRID_HI, 1)
    for i, (nm, v, col, hi) in enumerate((("early", EARLY_DB, EARLY, EARLY_HI), ("late", LATE_DB, LATE, LATE_HI))):
        yy = y + h / 2 + (-9 if i == 0 else 9)
        s.text(x + 7, yy + 4, nm, 11, hi, SANS, 500)
        s.rect(x0, yy - 3.5, x1 - x0, 7, 2, fill=PGRID)
        s.rect(x0, yy - 3.5, lx(v) - x0, 7, 2, fill=col)
        s.text(x + w - 6, yy + 4, f"−{abs(v):.1f} dB", 11, P_INK, MONO, 500, "end")


def duck_trace(s, x, y, w, h):
    """The last half second of ducking: 6 dB range, 10 ms down, 150 ms back; 1.8 dB now."""
    glass(s, x, y, w, h, 4)
    x1 = x + w - 4
    now = 0.25 + 0.15 * math.log(6.0 / 1.8)
    g = lambda t: 0 if t < 0.05 else 6 * (1 - math.exp(-(t - 0.05) / 0.010)) if t < 0.25 else 6 * math.exp(-(t - 0.25) / 0.15)
    tx = lambda t: x + 4 + (t / now) * (x1 - x - 4)
    dy = lambda d: y + 5 + d / 6 * (h - 11)
    pts = [(tx(now * k / 120), dy(g(now * k / 120))) for k in range(121)]
    data_open(s)
    s.poly([(x + 4, dy(0))] + pts + [(x1, dy(0))], fill=WARN, op=0.35, closed=True)
    s.poly(pts, stroke=WARN, sw=1.8)
    data_close(s)


def meters(s, x, y, w):
    """The output: left, right, and the correlation (centre zero)."""
    for i, (nm, v, val) in enumerate((("L", (60 - 9.6) / 60, "−9.6"), ("R", (60 - 9.9) / 60, "−9.9"), ("Corr", None, "−0.46"))):
        yy = y + i * 14
        word(s, x, yy + 9, nm, 11, DIM)
        bx, bw = x + 28, w - 28 - 41
        s.rect(bx, yy + 1, bw, 8, 2, fill=GLASS)
        if v is not None:
            s.rect(bx + 1, yy + 2, (bw - 2) * v, 6, 1, fill=METER)
        else:
            c = bx + bw / 2
            s.rect(c - 0.46 * bw / 2, yy + 2, 0.46 * bw / 2, 6, 1, fill=WARN)
            s.line(c, yy, c, yy + 10, P_INK, 1)
        s.text(x + w, yy + 9, val, 11, INK, MONO, 500, "end")


# ------------------------------------------------------------------ A «Bóveda»
def lv(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK[1], theme=theme)
    lacquer(s, 0, TOP, W, BOT - TOP)
    # the left column: the room and its two heroes, the pre-delay
    plate(s, 14, 46, 232, 374)
    title(s, 26, 68, "Room", 208)
    for i, st in enumerate(("Room", "Plate", "Vintage", "Spring")):
        lamp_key(s, 24 + i * 53.5, 78, 51, 26, st, i == 0, size=11.5)
    hero_cell(s, 76, 108, "Space", 0.62, "Concert", None, default=0.5)
    hero_cell(s, 184, 108, "Decay", lv(2.4, 0.1, 30), "2.40", "s", default=lv(1.6, 0.1, 30), mark=lv(ROOM["decay"], 0.1, 30))
    s.line(28, 261, 28, 269, CYAN, 2.6)
    word(s, 36, 269, "room: 2.20 s", 11.5, DIM)
    lamp_key(s, 143, 253, 82, 24, "Freeze", False)
    title(s, 26, 303, "Pre-delay", 208)
    knob_cell(s, 76, 307, "Time", 0.25, "125", "ms", r=24, ww=82, default=8 / 500)
    word(s, 184, 339, "Sync", 12, anchor="middle")
    menu(s, 143, 347, 82, "1/16")
    # the vault
    plate(s, 254, 46, 772, 374)
    title(s, 266, 68, "Decay by frequency", 386)
    lamp_key(s, 664, 53, 62, 22, "Curve", True)
    lamp_key(s, 732, 53, 86, 22, "Post EQ", True)
    lamp_key(s, 824, 53, 88, 22, "Auto gain", True)
    vwell(s, 966, 53, 92, "+2.2", "dB", h=22)
    vault(s, 264, 82, 752, 330)
    # the deck
    plate(s, 14, 428, 214, 180)
    title(s, 26, 449, "Decay band", 164)
    s.circle(208, 444.5, 8.5, fill=INK if THEME != "paper" else ACC, stroke=EDGE, sw=0.8)
    s.text(208, 448.7, "2", 12, "#0c0d24" if THEME != "paper" else "#ffffff", SANS, 700, "middle")
    menu(s, 24, 459, 106, "Bell", h=20)
    lamp_key(s, 136, 459, 82, 20, "Remove", False)
    s.text(121, 497, "1.97 s → 1.08 s", 12, INK, MONO, 500, "middle")
    for cx, lab, v, val, u, d in ((56, "Frequency", lv(2600, 20, 20000), "2.6", "kHz", lv(1000, 20, 20000)),
                                  (121, "Decay", lv(0.55, 0.25, 4), "×0.55", None, 0.5),
                                  (186, "Width", lv(1.1, 0.1, 10), "1.10", None, lv(0.7, 0.1, 10))):
        knob_cell(s, cx, 506, lab, v, val, u, r=20, ww=58, default=d)
    plate(s, 236, 428, 376, 180)
    title(s, 248, 449, "Early reflections", 158, mark=CYAN)
    title(s, 424, 449, "Character", 176)
    taps(s, 249, 460, 156, 38)
    balance(s, 425, 460, 174, 38)
    s.line(415, 440, 415, 600, RULE, 1)
    for cx, lab, v, val, u, d, hue in ((289, "Level", 30 / 42, "+0.0", "dB", 30 / 42, CYAN),
                                       (365, "Size", 2 / 3, "58.1", "ms", 2 / 3, CYAN),
                                       (451, "Distance", DISTANCE, "45", "%", 0.35, None),
                                       (512, "Character", CHARACTER, "35", "%", 0.30, None),
                                       (574, "Brightness", BRIGHT, "40", "%", 0.45, None)):
        knob_cell(s, cx, 506, lab, v, val, u, r=20, ww=58, default=d, hue=hue)
    plate(s, 620, 428, 268, 180)
    title(s, 632, 449, "Ducking", 244)
    menu(s, 630, 468, 128, "Its own input")
    duck_trace(s, 768, 461, 56, 36)
    s.text(879, 483, "1.8 dB", 12, INK, MONO, 500, "end")
    for i, (lab, v, val, u, d) in enumerate((("Range", 6 / 48, "6.0", "dB", 0), ("Threshold", 0.6, "−24.0", "dB", 0.5),
                                            ("Attack", lv(10, 0.5, 200), "10.0", "ms", lv(10, 0.5, 200)),
                                            ("Release", lv(150, 20, 3000), "150", "ms", lv(400, 20, 3000)))):
        knob_cell(s, 659 + i * 63.5, 506, lab, v, val, u, r=20, ww=62 if i == 1 else 58, default=d)
    plate(s, 896, 428, 130, 180)
    title(s, 908, 449, "Output", 106)
    meters(s, 906, 459, 111)
    knob_cell(s, 930, 506, "Width", 1 / 1.2, "100", "%", r=20, ww=54, default=1 / 1.2)
    knob_cell(s, 992, 506, "Mix", 0.30, "30", "%", r=20, ww=54, default=0.25)
    return s


# ------------------------------------------------------------------ Spanish, measured
def spanish():
    """The A board's words in Spanish (locales/fx/space.es.txt), measured with the real fonts
    against their slots: (what, needed px, slot px)."""
    out = []
    w12 = lambda t_: tw(t_, 12, SANS, 500, 0.02)

    def pair(a, b, sp):
        out.append((f"{a} | {b}", (w12(a) + w12(b)) / 2 + 5, sp))

    for a in ("Sala", "Placa", "Vintage", "Muelle"):
        out.append((a + " (key)", tw(a, 11.5, SANS, 600) + 5, 51))
    out.append(("Congelar (key)", tw("Congelar", 12, SANS, 600) + 12, 82))
    out.append(("Concierto (well)", tw("Concierto", 14, MONO, 500) + 6, 88))
    out.append(("sala: 2.20 s", tw("sala: 2.20 s", 11.5, SANS, 500, 0.02) + 8, 113))
    pair("Frecuencia", "Caída", 65); pair("Caída", "Anchura", 65)
    pair("Nivel", "Tamaño", 76); pair("Tamaño", "Distancia", 86); pair("Distancia", "Carácter", 61)
    pair("Carácter", "Brillo", 62)
    pair("Rango", "Umbral", 63); pair("Umbral", "Ataque", 63); pair("Ataque", "Liberación", 63)
    pair("Anchura", "Mezcla", 62)
    out.append(("Estante grave (menu)", tw("Estante grave", 12, SANS, 500) + 28, 106))
    out.append(("Quitar (key)", tw("Quitar", 12, SANS, 500) + 12, 82))
    out.append(("Su propia entrada (menu)", tw("Su propia entrada", 12, SANS, 500) + 26, 128))
    out.append(("Curva (key)", tw("Curva", 12, SANS, 600) + 12, 62))
    out.append(("EQ posterior (key)", tw("EQ posterior", 12, SANS, 600) + 8, 86))
    out.append(("AUTO (key, space.curve.auto.short)", tw("AUTO", 12, SANS, 600) + 10, 88))
    out.append(("Caída por frecuencia (title)", tw("Caída por frecuencia", 13, SANS, 600, 0.05) + 9, 386))
    out.append(("Reflexiones tempranas (title)", tw("Reflexiones tempranas", 13, SANS, 600, 0.05) + 9, 166))
    out.append(("Banda de caída (title)", tw("Banda de caída", 13, SANS, 600, 0.05) + 9, 170))
    for x_ in ("tempranas 58.1 ms", "pre 125 ms", "−60 dB"):
        out.append((x_ + " (margin)", tw(x_, 11.5, SANS, 500), 102))
    out.append(("EQ posterior (margin)", tw("EQ posterior", 11, SANS, 500), 102))
    for x_ in ("60 dB menos", "sin las bandas", "medido 3.19 s", "cada franja, 10 dB"):
        out.append((x_ + " (legend)", tw(x_, 11, SANS, 500), 896 - 769 - 4))
    out.append(("tempranas | tardía (balance)", max(tw("tempranas", 11, SANS, 500), tw("tardía", 11, SANS, 500)) + 3, 59))
    out.append(("60 dB menos (legend, before «motor»)", tw("60 dB menos", 11, SANS, 500) + 4, 78))
    out.append(("motor (legend)", tw("motor", 11, SANS, 500), 1016 - 769 - 78 - 19))
    out.append(("Al tempo (sync)", tw("Al tempo", 12, SANS, 500), 82))
    out.append(("Medido (s) (table)", tw("Medido (s)", 11, SANS, 500), 110))
    return out


# ------------------------------------------------------------------ B «Planta»
def floor_plan(s, x, y, w, h):
    """The room from above: the walls, the source and the listener, the four first reflections
    by the image-source method, the direct sound; rings of the sound going out."""
    glass(s, x, y, w, h)
    rx, ry, rw, rh = x + 40, y + 34, w - 80, h - 74
    sx, sy = rx + rw * 0.24, ry + rh * 0.62
    mx, my = rx + rw * 0.72, ry + rh * 0.44
    cp = s.clip(f'<rect x="{rx}" y="{ry}" width="{rw}" height="{rh}"/>')
    s.open(clip=cp)
    for k in range(1, 9):
        s.circle(sx, sy, 38 * k, fill="none", stroke=LATE, sw=2.4 - k * 0.22, op=0.75 * 0.78 ** k)
    s.close()
    s.rect(rx, ry, rw, rh, 2, fill="none", stroke=LATE_HI, sw=2.6)
    data_open(s)
    for img, wall in (((sx, 2 * ry - sy), "t"), ((sx, 2 * (ry + rh) - sy), "b"), ((2 * rx - sx, sy), "l"),
                      ((2 * (rx + rw) - sx, sy), "r")):
        dx, dy = mx - img[0], my - img[1]
        if wall in "tb":
            yy = ry if wall == "t" else ry + rh
            k = (yy - img[1]) / dy
        else:
            xx = rx if wall == "l" else rx + rw
            k = (xx - img[0]) / dx
        hx, hy = img[0] + dx * k, img[1] + dy * k
        s.poly([(sx, sy), (hx, hy), (mx, my)], stroke=EARLY, sw=1.6, op=0.9)
    s.line(sx, sy, mx, my, P_INK, 2.4)
    data_close(s)
    s.circle(sx, sy, 11, fill=LATE_HI, stroke=GLASS, sw=2)
    s.circle(mx, my, 11, fill=GLASS, stroke=P_INK, sw=2.4)
    s.circle(mx, my, 4, fill=P_INK)
    s.text(sx, sy + 28, "source", 12, P_INK, SANS, 500, "middle")
    s.text(mx + 18, my - 12, "listener", 12, P_INK, SANS, 500)
    s.text(x + 14, y + 22, "Concert", 13, P_INK, SANS, 600)
    s.text(x + w - 14, y + 22, "decay 2.40 s", 12, LATE_HI, MONO, 500, "end")
    s.line(x + 40, y + h - 22, x + 58, y + h - 22, P_INK, 2.4)
    s.text(x + 64, y + h - 18, "direct", 11, P_DIM, SANS, 500)
    s.line(x + 130, y + h - 22, x + 148, y + h - 22, EARLY, 1.6)
    s.text(x + 154, y + h - 18, "early, 58.1 ms, −4.4 dB", 11, P_DIM, SANS, 500)


def option_b():
    use("slate")
    s = frame(UNIT, DECK[1])
    lacquer(s, 0, TOP, W, BOT - TOP)
    plate(s, 14, 46, 232, 562)
    title(s, 26, 68, "Room", 208)
    for i, st in enumerate(("Room", "Plate", "Vintage", "Spring")):
        lamp_key(s, 24 + i * 53.5, 78, 51, 26, st, i == 0, size=11.5)
    knob_cell(s, 76, 116, "Space", 0.62, "Concert", None, r=30, ww=78)
    knob_cell(s, 184, 116, "Decay", lv(2.4, 0.1, 30), "2.40", "s", r=30, ww=78)
    lamp_key(s, 143, 250, 82, 24, "Freeze", False)
    knob_cell(s, 76, 262, "Pre-delay", 0.25, "125", "ms", r=24, ww=74)
    menu(s, 143, 310, 82, "1/16")
    title(s, 26, 404, "Character", 208)
    for i, (lab, v, val) in enumerate((("Distance", 0.45, "45"), ("Character", 0.35, "35"), ("Brightness", 0.4, "40"))):
        knob_cell(s, 58 + i * 72, 416, lab, v, val, "%", r=20, ww=60)
    plate(s, 254, 46, 532, 562)
    title(s, 266, 68, "The room from above", 508)
    floor_plan(s, 266, 82, 508, 330)
    glass(s, 266, 424, 508, 74)
    for i, (nm, row, col) in enumerate((("Hz", [hz_text(f) for f in OCT], P_DIM), ("Curve (s)", CURVE, LATE_HI),
                                       ("Engine (s)", ENGINE, P_DIM), ("Measured (s)", MEASURED, P_INK))):
        s.text(276, 441 + i * 16, nm, 11, col, SANS, 500)
        for k, v in enumerate(row):
            s.text(376 + k * 54, 441 + i * 16, v if i == 0 else f"{v:.2f}", 11.5, col, MONO, 500, "middle")
    menu(s, 266, 508, 100, "Bell", h=20)
    lamp_key(s, 266, 536, 100, 20, "Remove", False)
    s.text(316, 580, "1.97 → 1.08 s", 12, INK, MONO, 500, "middle")
    for i, (lab, v, val, u, d) in enumerate((("Frequency", 0.705, "2.6", "kHz", 0), ("Decay", 0.284, "×0.55", None, 0.5),
                                            ("Width", 0.52, "1.10", None, 0), ("Early level", 0.714, "+0.0", "dB", 0.714),
                                            ("Early size", 0.667, "58.1", "ms", 0.667))):
        knob_cell(s, 412 + i * 78, 504, lab, v, val, u, r=20, ww=62, default=d)
    plate(s, 794, 46, 232, 562)
    title(s, 806, 68, "Ducking", 208)
    menu(s, 806, 80, 130, "Its own input")
    s.text(1014, 95, "1.8 dB", 12, INK, MONO, 500, "end")
    duck_trace(s, 806, 112, 208, 60)
    for i, (lab, v, val, u) in enumerate((("Range", 0.125, "6.0", "dB"), ("Threshold", 0.6, "−24.0", "dB"),
                                         ("Attack", 0.5, "10.0", "ms"), ("Release", 0.4, "150", "ms"))):
        knob_cell(s, 856 + (i % 2) * 108, 184 + (i // 2) * 104, lab, v, val, u, r=20, ww=66)
    title(s, 806, 412, "Output", 208)
    knob_cell(s, 856, 420, "Width", 1 / 1.2, "100", "%", r=24, ww=62, default=1 / 1.2)
    knob_cell(s, 964, 420, "Mix", 0.30, "30", "%", r=24, ww=62)
    meters(s, 806, 552, 208)
    return s


def pairs():
    """Every ink on its ground the A board uses (text 4.5:1, marks 3:1)."""
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim label on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("knob rim on plate", RIM, PLATE, "ui"), ("knob dot on body", ACC_T, BODY, "ui"),
        ("early knobs' dot on body", CYAN if THEME == "paper" else EARLY_HI, BODY, "ui"),
        ("late level on glass", LATE, GLASS, "ui"), ("value arc on its track", ACC, TRACK, "ui"),
        ("scale ticks on plate", SCALE, PLATE, "ui"),
        ("own-decay mark on plate", CYAN, PLATE, "ui"), ("key word", INK, KEY[0], "text"),
        ("lit key word", KEY_ON_INK, KEY_ON[1], "text"), ("lit key on plate", KEY_ON[1], PLATE, "ui"),
        ("glass words", P_INK, GLASS_HI, "text"), ("glass scale", P_DIM, GLASS_HI, "text"),
        ("roof line on glass", LATE_HI, GLASS_HI, "ui"), ("first slice on glass", mix(GLASS, LATE, 0.95), GLASS, "ui"),
        ("early sill on glass", EARLY, GLASS_HI, "ui"), ("early tag", EARLY_HI, GLASS_HI, "text"),
        ("engine curve on glass", P_INK, GLASS_HI, "ui"), ("post EQ on glass", TONE, GLASS_HI, "ui"), ("post EQ word", TONE, GLASS_HI, "text"),
        ("band number on its badge", "#0c0d24", LATE, "text"), ("EQ letter on its badge", "#2a0d2c", TONE, "text"),
        ("meter on glass", METER, GLASS, "ui"), ("correlation on glass", WARN, GLASS, "ui"),
        ("slice edge on slice", mix(GLASS, LATE_HI, 0.66), mix(GLASS, LATE, 0.95), "decor"),
    ]


TEXT = dict(
    hoy_es="Una buena tabla de caída por octavas, pero el resto son tarjetas genéricas: diez cajas iguales, la curva "
           "de caída comparte vidrio y dos escalas con el EQ, y la cola va aparte, en otra ventana con otra escala.",
    piel_es="Se conserva: laca azul noche, el cuarto en fósforo azul, añil para la cola y cian frío para las "
            "reflexiones tempranas, perillas suaves, teclas que se encienden enteras, títulos con su pestaña.",
    A_es="La caída por frecuencia es la protagonista, dibujada como una bóveda: los graves a la izquierda, los "
         "agudos a la derecha, y el tiempo sube desde el golpe, que es el piso. La cola la llena en seis franjas que "
         "se apagan, 10 dB cada una, así que el techo es donde cada frecuencia ya bajó 60 dB: la propia curva de "
         "caída, con sus bandas 1 y 2 como asas. El piso rayado es el pre-retardo y la repisa cian, las reflexiones "
         "tempranas. Debajo, sobre el mismo eje, la tabla por octavas (curva, motor, medido) y el EQ posterior en su "
         "propio carril. A la izquierda, Espacio y Caída como las dos perillas grandes; la caída propia de la sala "
         "es una marca cian en la escala de Caída. Abajo, una sola fila: banda, reflexiones, carácter, atenuación y "
         "salida.",
    B_es="El cuarto visto desde arriba: la fuente, el oyente y las cuatro primeras reflexiones en las paredes, con "
         "la tabla de caída debajo y las perillas en dos columnas.",
    why_es="A enseña de una vez lo que Spatium hace mejor que otras: moldear cuánto dura cada frecuencia, y pone "
           "tiempo, pre-retardo, tempranas y curva en una sola imagen. B es bonito y dice «sala», pero no enseña la "
           "caída por frecuencia ni cambia casi nada al mover las bandas.",
    fault_en="a good octave table, but ten equal generic cards; the decay curve shares one glass and two scales with "
             "the post EQ, and the tail sits in another glass with another axis",
    A_en="«The vault»: the decay by frequency the hero — lows to highs across, time rising from the strike at the "
         "floor; the late field fills it in six fading slices of 10 dB, so the roof (−60 dB) is the decay curve "
         "itself, its bands 1 and 2 as handles with their numbers on badges, the room without the bands dashed, the "
         "measured octaves as rings; the pre-delay a hatched floor, the early reflections a cyan sill, both named "
         "and dragged at the right edge; under it on the same axis the octave table and the post EQ's own lane; "
         "Space and Decay the two 76 px heroes at the left (the room's own decay a cyan mark on Decay's scale), "
         "Pre-delay under them; one deck — Decay band, Early reflections under its taps, Character under early against late, Ducking, Output",
    B_en="«Floor plan»: the room from above — source, listener, the four first reflections by the image-source "
         "method, the sound going out in rings — over the octave table, the knobs in two side columns",
    why_en="A shows at once what Spatium does best (how long each frequency lasts) and puts pre-delay, early "
           "reflections, decay and measurement in one picture; B says «room» but not the decay by frequency, and "
           "hardly moves when the bands do",
)

# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 5, 4, 5, 4), score=8.8,
         changed=["First board: the vault over the octave table and the post EQ on one frequency axis; Space and "
                  "Decay the heroes; one deck of fifteen knobs. The curves are the model's own law "
                  "(cantus_dsp::spatium_model ported: room interpolation, brightness, bands), checked against "
                  "today's table: 4.46 4.14 3.14 2.54 2.20 1.37 1.23 1.18 s, equal within 0.01"],
         still=["the bands' and the EQ's letters lay on their own curves (measure2: six covered)",
                "the cyan mark of the room's own decay hit the word Decay", "the deck's display row crowded its "
                "labels (Corr on Width)", "deck knobs 37 px"]),
    dict(n=2, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["handles are now a dot on the curve and a numbered badge on a stem clear of it: covered none",
                  "the early and pre-delay handles split into a half diamond above and one below their line, each "
                  "named in the margin", "the legend in the clear corner over the highs, four rows",
                  "the deck 12 px taller, its knobs 37 → 40 px; the heroes' words clear of their scales"],
         still=["Spanish not measured", "what is heard (−4.4 dB) had gone", "the deck's band not tied to its handle"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the chosen band's badge (2) repeated on its deck card",
                  "Spanish measured with the real fonts (spanish()): «Estante grave» needed 102 px of a 94 px menu "
                  "→ 106; «Concierto» filled its well → 88 px; every other word fits",
                  "measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs 40, 48 and 76 px; "
                  "contrast pairs: none below"],
         still=[]),
    dict(n=4, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["Review (mine) — the 10 withdrawn"],
         still=["«Level» and «Size» under «Reflections and character» did not say whose level: an ambiguous group"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["two headings on that card, Early reflections (Level, Size, cyan) and Character (Distance, "
                  "Character, Brightness), a rule between; the taps' glass spans both because both shape it "
                  "(Distance its level, Character its spacing) and prints what is heard, −4.4 dB over 60 ms",
                  "Sync level with the pre-delay knob; the room's own decay named in full",
                  "inventory against today's face: Style ×4, Freeze, the room's decay, Space, Decay, Pre-delay and "
                  "its sync, Distance, Character, Brightness, Width, Mix, L / R / Corr, Curve, EQ, Auto gain and its "
                  "gain, both curves and their handles, the octave table's three rows, the measured decay, the band's "
                  "shape, readout, Remove and three knobs, Early level and size and what is heard, the key, the "
                  "reduction and four ducking knobs — all on A",
                  "measure2 in Slate, Paper, Night re-run: covered none; smallest text 11 px; densest 200 × 200 the "
                  "corner of the EQ lane, the ducking card and the output (30 against a median of 11)"
                  ""],
         still=["nothing on the board I would change; for the code: dragging the roof between handles moves Decay, "
                "the time axis steps to 10 or 30 s for long halls, clicking the EQ lane chooses an EQ band and the "
                "Decay band card becomes that band's (as today's tab does), Plate and Spring hide the cyan sill "
                "(their early reflections are 40 dB down)"]),
    dict(n=6, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) — the 10 withdrawn"],
         still=["the taps' glass ran under Early reflections and Character both, so it read as Character's too",
                "it said 60 ms where Size says 58.1 ms and the vault 58 ms",
                "Paper's knobs were drawn dark where the skin's Paper knobs are light"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the taps' glass kept inside Early reflections (156 px); Character has its own: the early level as "
                  "heard (−4.4 dB) against the late field's (−1.6 dB), which is what Distance moves "
                  "(er_level_db, late_level_db)",
                  "one number for the early window: 58.1 ms, what today's face prints under What is heard "
                  "(er_end_ms × size), in the taps, on Size and at the vault's edge",
                  "Paper's knobs are the kit's own: a near-white body, the indigo dot (cyan on the early pair), a slate "
                  "rim that holds the visible size (40, 48 and 76 px) and 3:1 on the plate",
                  "found on the way: every arc now starts at the parameter's default, as the app's do (Space 0.50, "
                  "Decay 1.6 s, Distance 35 %, Mix 25 %…) — Decay's no longer runs from its foot",
                  "the words taken from the locales where they exist (Reflexiones tempranas, EQ posterior, "
                  "tempranas, medido, sala: {s}, Al tempo, AUTO): the card 24 px wider and the vault's margin 16 px, "
                  "so that they fit whole",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 17 knobs at 40, 48 and 76 px; "
                  "densest 200 × 200 30 against a median of 11; contrast pairs: none below"],
         still=[]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["accepted by the coordinator (2026-12-21); then compared mark by mark with today's 200 % shot, "
                  "two marks had gone and are back: what the engine's filters reach, dotted (they stop at 1.26 s where "
                  "band 2 asks for 1.08 — the one place it says something the table does not), named in the legend; "
                  "and the kit's small mark at every knob's default",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 17 knobs at 40, 48 and 76 px; "
                  "densest 200 × 200 30 against a median of 11.5; contrast pairs: none below"],
         still=["nothing on the board I would change; for the code: dragging the roof between handles moves Decay, "
                "the time axis steps to 10 or 30 s for long halls, clicking the EQ lane chooses an EQ band and the "
                "Decay band card becomes that band's (as today's tab does), Plate and Spring hide the cyan sill "
                "(their early reflections are 40 dB down)",
                "new strings for the code: Decay by frequency / Caída por frecuencia; Decay band / Banda de caída "
                "(today's has the number in it, here the badge says it); 60 dB down / 60 dB menos; without the bands "
                "/ sin las bandas; each slice, 10 dB / cada franja, 10 dB; Time / Tiempo; late / tardía",
                "PREGUNTA: today's Tail glass (the envelope over time and its Spectrum view) and the Decay curve / "
                "Post EQ tabs give way to the vault, which draws the tail by frequency and time with both curves "
                "always in sight. Recommended: yes; the measured decay stays as the rings, the table row and 3.19 s."]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (254, 46, 1026, 420), "Slate: la bóveda, la tabla y el EQ posterior"),
                     ("paper", (14, 46, 246, 420), "Paper: la sala y el pre-retardo"),
                     ("night", (14, 428, 588, 608), "Night: banda, reflexiones y carácter"),
                     ("slate", (596, 428, 1026, 608), "Slate: atenuación y salida")],
                    note="Misma ventana (1040 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
