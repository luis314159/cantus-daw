"""Fervor (the saturator, 1100 × 640) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/tone.rs FERVOR): a valve amplifier — warm vinyl amp covering
(Material::Tolex), the glowing in an amber vacuum-fluorescent window (Display::Vfd) with a pale
filament yellow for the harmonics' second voice, chicken-head knobs (KnobShape::ChickenHead),
bat toggles (SwitchShape::Bat), condensed capitals, screws.

A «Proyección» (pick): the transfer drawn as the textbook does it — the input sine under the
    curve (time running down), the curve, the output wave to its right (time running across),
    dashed projections from the input's peak through the curve into the output's: the drive
    swells the input, the curve bends it, the output shows what it becomes; the peaks the two
    balls on the curve (today's). The seven models as a row of keys, each its own transfer
    drawn; the harmonics in their own VFD at the right; Drive the hero, under the input it scales.
B «Cabezal»: an amp head's front — a row of big chicken heads under a small VFD with the curve
    and the harmonics side by side, the models as a rotary selector.
"""
import math
import random

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "fervor"
NAME_ES = "Fervor (saturador)"
DIRS = {"A": "«Proyección»", "B": "«Cabezal»"}
PICK = "A"
W, H = 1100, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The VFD window is dark in every theme (Display::Vfd), as today.
VFD = "#0b0806"
VFD_HI = "#16100b"
VGRID = "#2a1b10"
VGRID_HI = "#3d2816"
V_INK = "#ffd9b0"
V_DIM = "#c2915f"
ORANGE = "#ff9a3c"
ORANGE_HI = "#ffc58a"
YELLOW = "#f6da51"
DRY = "#8a6a4e"

THEMES = {
    "slate": dict(GLOW=0, TOLEX=("#3d2c25", "#2c1f1a"), PLATE="#523d35", PLATE2="#47342d", EDGE="#1c120e",
                  INK="#f6ede6", LABEL="#ecdcd2", DIM="#cdb3a5", LEGEND="#f1e2d8", WELL="#1a110d",
                  WELL_EDGE="#000000", TRACK="#b08a77", SKIN="#43302a", HEAD="#5a3f35", SCALE="#d9c2b4",
                  RULE="#6e5448", SHADE=0.45, SCREW="#b19f94", KEY="#5a3e34", KEY_INK="#ecdcd2",
                  KEY_ON="#965a33", KEY_ON_INK="#fff6ee", ACC="#f68b3a", OFF="#b49b8e", BAT="#c9c3bd",
                  BAT_ON="#ffae6b"),
    "paper": dict(GLOW=0, TOLEX=("#e3cfc6", "#d6bfb5"), PLATE="#f2e4de", PLATE2="#ead9d2", EDGE="#b8968a",
                  INK="#2a1912", LABEL="#3a241b", DIM="#6d5145", LEGEND="#3a241b", WELL="#fdf9f7",
                  WELL_EDGE="#ad8f83", TRACK="#8b6a5c", SKIN="#6a4c40", HEAD="#7b594b", SCALE="#5d4337",
                  RULE="#cdb1a6", SHADE=0.14, SCREW="#957e73", KEY="#faf2ee", KEY_INK="#3a241b",
                  KEY_ON="#b25a24", KEY_ON_INK="#ffffff", ACC="#b24a0c", OFF="#7a6157", BAT="#8a827c",
                  BAT_ON="#b24a0c"),
    "night": dict(GLOW=2.2, TOLEX=("#2c1a12", "#1f120c"), PLATE="#4a2e23", PLATE2="#3f261d", EDGE="#120a07",
                  INK="#f8ece3", LABEL="#eedbce", DIM="#d0b1a2", LEGEND="#f3e1d4", WELL="#140b08",
                  WELL_EDGE="#000000", TRACK="#b5876f", SKIN="#3b261f", HEAD="#56372b", SCALE="#dcc0b0",
                  RULE="#6a4637", SHADE=0.55, SCREW="#ad978b", KEY="#5a3325", KEY_INK="#eedbce",
                  KEY_ON="#965a33", KEY_ON_INK="#fff6ee", ACC="#f68b3a", OFF="#b8998b", BAT="#c3bcb5",
                  BAT_ON="#ffae6b"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# Today's settings (the shot, saturator.rs demo_setup): Tape, drive +16 dB, character (Emphasis)
# 60 %, bias +15 %, low cut 30 Hz, tone +1.5 dB, oversampling 4×, mix 85 %, level match on
# (−14.4 dB), L+R, linear-phase filters, the test at −18 dBFS; peak in −7.8 dBFS.
MODELS = ["Tape", "Tube", "Overdrive", "Fuzz", "Clip", "Fold", "Curve"]
WORDS = {"Tape": ("Soft, odd harmonics", "Highs saturate first", "Emphasis", "Highs into the curve first")}
DRIVE, CHAR, BIAS = 16.0, 0.6, 0.15
PEAK_IN = 10 ** (-7.8 / 20)
# Today's measured harmonics (dB re the fundamental, the whole unit at −18 dBFS: saturator_harm::measure);
# the static curve alone gives −29.7, −30.1, −53.1, −58.3, −78, −87, −104, −115 (emphasis and the
# filters out) — the board prints today's measure, the bars follow it.
HARM = [0.0, -30.5, -32.4, -56.0, -63.0, -84.0, -92.5, -110.0, -122.0, -136.0]
THD, EVEN_ODD, ALIAS = "3.88", "+1.3", "−140"


def sig(model, u, ch=CHAR):
    """cantus_dsp::fervor_shape::sig — each model's sigmoid, slope 1 at the origin."""
    if model == "Tape":
        return math.tanh(u)
    if model == "Tube":
        if u >= 0:
            return math.tanh(u)
        k = 1 + 2 * ch
        return math.tanh(k * u) / k
    if model == "Overdrive":
        return u / (1 + u ** 4) ** 0.25
    if model == "Fuzz":
        h = u / (1 + u ** 8) ** 0.125
        return h if u >= 0 else h * (1 - 1.25 * ch)
    if model == "Clip":
        k = min(max(ch, 0.0), 1.0)
        m = abs(u)
        if m <= 1 - k:
            y = m
        elif m >= 1 + k:
            y = 1.0
        else:
            d = m - (1 - k)
            y = m - d * d / (4 * k)
        return math.copysign(y, u)
    if model == "Fold":
        s = math.sin(u)
        p = (u + 1) % 4
        t = p - 1 if p < 2 else 3 - p
        return s + (t - s) * ch
    return u


def shaper(x, model="Tape", drive=DRIVE, bias=BIAS, ch=CHAR):
    """Shaper::apply — y = (S(a·x + β) − S(β)) · g / (a · S'(β)), g the drive's gain, a = g − 1."""
    g = 10 ** (drive / 20)
    a = g - 1
    beta = bias * 0.8
    e = 1e-4
    s1 = max((sig(model, beta + e, ch) - sig(model, beta - e, ch)) / (2 * e), 1e-3)
    return (sig(model, a * x + beta, ch) - sig(model, beta, ch)) * g / (a * s1)


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def logv(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# Every knob's turn and default from cantus-core/src/fx/saturator.rs.
TURN = {
    "drive": (DRIVE / 36, 0.0), "char": (CHAR, 0.5), "bias": (lin(BIAS, -1, 1), 0.5),
    "lo_cut": (logv(30, 20, 2000), 0.0), "tone": (lin(1.5, -12, 12), 0.5), "hi_cut": (1.0, 1.0),
    "bits": (1.0, 1.0), "rate": (1.0, 1.0), "mix": (0.85, 1.0), "out": (0.5, 0.5),
}


# ------------------------------------------------------------------ parts
def tolex(s, x, y, w, h, seed=3):
    """Vinyl amp covering (Material::Tolex): a fine pebble grain."""
    s.rect(x, y, w, h, fill=TOLEX[0])
    s.rect(x, y, w, h, fill=s.grain(TOLEX[0], mix(TOLEX[0], "#ffffff", 0.18), n=1500, size=120, seed=seed,
                                    rmax=1.1, op=0.45))


def plate(s, x, y, w, h, r=7, screws=True):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.grain(PLATE, mix(PLATE, "#000000", 0.25), n=900, size=110, seed=int(x + y) % 97,
                                       rmax=0.9, op=0.35), stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)
    if screws:
        for sx, sy in ((x + 9, y + 9), (x + w - 9, y + 9), (x + 9, y + h - 9), (x + w - 9, y + h - 9)):
            screw(s, sx, sy, 3.4, SCREW)


def title(s, x, y, w, text, size=12):
    s.rect(x, y - 10, 3, 12, 1.2, fill=ACC)
    s.text(x + 9, y, text, size, LEGEND, COND, 600, track=0.12, upper=True)
    tx = x + 9 + tw(text.upper(), size, COND, 600, 0.12) + 9
    if tx < x + w:
        s.line(tx, y - 4, x + w, y - 4, RULE, 1)


def value(s, cx, y, val, unit, size=12.5, ink=None, anchor="middle", uink=None):
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    tot = vw + (4 + uw if unit else 0)
    x0 = cx - tot / 2 if anchor == "middle" else (cx if anchor == "start" else cx - tot)
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, uink or DIM, SANS, 500)


def chicken(s, cx, cy, R, v, d=0.0, ticks=11):
    """A chicken-head (KnobShape::ChickenHead): a tan track ring with its scale, the value an orange arc
    from the default, the default's notch, a dark skirt and the tapered head with its cream line."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        s.line(*pt(cx, cy, R + 5, a), *pt(cx, cy, R + (10 if i in (0, ticks - 1) else 8), a), SCALE, 1.1)
    L = 2 * math.pi * R
    s.circle(cx, cy, R, fill=None, stroke=TRACK, sw=3.4,
             extra=f' stroke-dasharray="{0.75 * L:.2f} {0.25 * L:.2f}" stroke-dashoffset="{0.625 * L:.2f}" '
                   f'stroke-linecap="round"')
    if 0.001 < d < 0.999:
        s.line(*pt(cx, cy, R + 3, ang(d)), *pt(cx, cy, R + 11, ang(d)), INK, 2.2)
    if abs(v - d) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, d)), ang(max(v, d))), stroke=ACC, sw=3.4, extra=' stroke-linecap="round"')
    r = R * 0.62
    s.circle(cx, cy + 2, r, fill="#000", op=0.5, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(SKIN, "#ffffff", 0.18)), (1, mix(SKIN, "#000000", 0.35))], cx=0.4, cy=0.3))
    s.circle(cx, cy, r - 0.6, fill=None, stroke=mix(SKIN, "#ffffff", 0.3), sw=1, op=0.8)
    a = ang(v)
    tip = pt(cx, cy, R - 3, a)
    l1, l2 = pt(cx, cy, r * 0.55, a + math.pi / 2), pt(cx, cy, r * 0.55, a - math.pi / 2)
    tail = pt(cx, cy, r * 0.75, a + math.pi)
    s.poly([tip, l1, tail, l2], fill=s.lin([(0, mix(HEAD, "#ffffff", 0.22)), (1, mix(HEAD, "#000000", 0.25))]),
           stroke=mix(HEAD, "#000000", 0.4), sw=0.8, closed=True)
    s.line(*pt(cx, cy, r * 0.1, a), tip[0] - 2.5 * math.cos(a), tip[1] - 2.5 * math.sin(a), "#f3e7d6", max(1.8, R * 0.07))


def cell(s, cx, top, label, R, v, d, val, unit, lsize=12, off=False):
    s.text(cx, top + 11, label, lsize, OFF if off else LABEL, SANS, 500, "middle")
    cy = top + 30 + R
    chicken(s, cx, cy, R, v, d)
    value(s, cx, cy + R + 21, val, unit, 13 if R > 30 else 12.5, OFF if off else None)


def seg(s, x, y, w, h, labels, chosen, size=12):
    s.rect(x, y, w, h, 4, fill=mix(KEY, "#000000", 0.3 if THEME != "paper" else 0.04), stroke=EDGE, sw=0.8)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.15)), (1, KEY_ON)]))
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, KEY_ON_INK, SANS, 600, "middle")
        else:
            if i and i != chosen + 1:
                s.line(x + i * cw, y + 6, x + i * cw, y + h - 6, RULE, 0.8)
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, KEY_INK, SANS, 500, "middle")


def bat(s, x, y, w, h, label, on, sub=None):
    """A bat toggle on its plate (SwitchShape::Bat): the lever up when on, its word beside it."""
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=0.35)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.1)), (1, mix(KEY, "#000000", 0.2))]), stroke=EDGE, sw=0.8)
    bx, by = x + 15, y + h / 2
    s.circle(bx, by, 6, fill=mix(BAT, "#000000", 0.5))
    s.circle(bx, by, 4.2, fill=s.rad([(0, "#ffffff"), (1, BAT)], cx=0.4, cy=0.35))
    tip = (bx + (2 if on else -2), by - 10 if on else by + 10)
    s.line(bx, by, *tip, BAT, 3.2)
    s.circle(*tip, 2.4, fill=BAT)
    s.text(x + 30, y + h / 2 + 4.5, label, 12, BAT_ON if on else KEY_INK, SANS, 600)
    if sub:
        s.text(x + w + 8, y + h / 2 + 4.5, sub, 11.5, DIM, SANS, 500)


def model_icon(s, x, y, w, h, model, ink, sw=1.6):
    """A model's own transfer, drawn small on its key (at a fixed middle drive)."""
    pts = []
    for i in range(41):
        xx = -1 + 2 * i / 40
        yv = xx if model == "Curve" and False else shaper(xx, model, 14.0, 0.0, 0.5)
        if model == "Curve":
            yv = math.copysign(abs(xx) ** 0.6, xx)
        pts.append((x + w * i / 40, y + h / 2 - (h / 2) * max(-1.0, min(1.0, yv / 1.15))))
    s.poly(pts, stroke=ink, sw=sw)


def model_keys(s, x, y, w, h, chosen):
    n = 7
    kw = (w - 4 * (n - 1)) / n
    for i, m in enumerate(MODELS):
        kx = x + i * (kw + 4)
        on = i == chosen
        s.rect(kx, y + 1.5, kw, h, 4, fill="#000", op=0.35)
        face = KEY_ON if on else KEY
        s.rect(kx, y, kw, h, 4, fill=s.lin([(0, mix(face, "#ffffff", 0.10)), (1, mix(face, "#000000", 0.12))]),
               stroke=ACC if on else EDGE, sw=1.4 if on else 0.8)
        model_icon(s, kx + 6, y + 9, 18, h - 18, m, KEY_ON_INK if on else ACC, 1.5)
        s.text(kx + 29, y + h / 2 + 4.5, m, 12.5, KEY_ON_INK if on else KEY_INK, COND, 600 if on else 500)


def vfd(s, x, y, w, h, r=4):
    """The amber VFD window: a dark bezel, the glass, a faint mesh, one sheen."""
    s.rect(x - 4, y - 4, w + 8, h + 8, r + 3, fill=mix(PLATE, "#000000", 0.6))
    s.rect(x, y, w, h, r, fill=s.lin([(0, VFD_HI), (1, VFD)]))
    i = s.uid("ms")
    s.defs.append(f'<pattern id="{i}" width="3" height="3" patternUnits="userSpaceOnUse">'
                  f'<circle cx="1.5" cy="1.5" r="0.5" fill="#ffffff" opacity="0.025"/></pattern>')
    s.rect(x, y, w, h, r, fill=f"url(#{i})")
    s.rect(x, y, w, h * 0.3, r, fill=s.lin([(0, "#ffffff", 0.03), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ the projection
def projection(s, x, y, w, h):
    """The input sine under the curve (time running down), the curve, the output to its right (time
    running across), dashed projections from each peak through the curve; the peaks the two balls."""
    vfd(s, x, y, w, h)
    S = 200
    cx0, cy0 = x + 46, y + 20
    ox0, ox1 = cx0 + S + 16, x + w - 14
    iy0, iy1 = cy0 + S + 14, y + h - 10
    XR, YR = 0.6, 1.35
    X = lambda v: cx0 + S * (v + XR) / (2 * XR)  # noqa: E731
    Y = lambda v: cy0 + S * (YR - v) / (2 * YR)  # noqa: E731
    # the curve's frame and grid
    for v in (-0.4, -0.2, 0.2, 0.4):
        s.line(X(v), cy0, X(v), cy0 + S, VGRID, 1)
    for v in (-1.0, -0.5, 0.5, 1.0):
        s.line(cx0, Y(v), cx0 + S, Y(v), VGRID, 1)
        s.line(ox0, Y(v), ox1, Y(v), VGRID, 1)
    s.line(X(0), cy0, X(0), iy1, VGRID_HI, 1)
    s.line(cx0, Y(0), ox1, Y(0), VGRID_HI, 1)
    s.rect(cx0, cy0, S, S, 2, fill="none", stroke=VGRID_HI, sw=1)
    s.text(x + 10, y + 16, "CURVE", 11.5, V_DIM, COND, 600, track=0.12)
    # each axis named once, at its own end: out where the vertical axis meets the output wave, in where the
    # horizontal axis meets the input sine
    s.text(ox0 + 4, cy0 + 12, "OUT  →", 11, V_DIM, COND, 600, track=0.08)
    s.text(x + 10, iy0 + 10, "IN  ↓", 11, V_DIM, COND, 600, track=0.08)
    # the wire (no curve), faint, for scale
    s.line(X(-XR), Y(-XR), X(XR), Y(XR), DRY, 1, dash="3 4")
    data_open(s)
    # the curve
    pts = [(X(-XR + 2 * XR * i / 240), Y(max(-YR, min(YR, shaper(-XR + 2 * XR * i / 240))))) for i in range(241)]
    if GLOW:
        s.poly(pts, stroke=ORANGE, sw=7, op=0.18)
    s.poly(pts, stroke=ORANGE, sw=2.4)
    # the input, time running down: one cycle at the peak the input reaches
    n = 120
    ipts = [(X(PEAK_IN * math.sin(2 * math.pi * k / n)), iy0 + (iy1 - iy0) * k / n) for k in range(n + 1)]
    s.poly(ipts, stroke=YELLOW, sw=2)
    # the output, time running across: two cycles
    opts = [(ox0 + (ox1 - ox0) * k / 240, Y(max(-YR, min(YR, shaper(PEAK_IN * math.sin(2 * math.pi * 2 * k / 240))))))
            for k in range(241)]
    s.poly(opts, stroke=ORANGE, sw=2.2)
    data_close(s)
    # projections from each peak: up from the input, onto the curve, across to the output
    for sign, tq in ((1, 0.25), (-1, 0.75)):
        px = X(sign * PEAK_IN)
        py = iy0 + (iy1 - iy0) * tq
        cyp = Y(max(-YR, min(YR, shaper(sign * PEAK_IN))))
        ox = ox0 + (ox1 - ox0) * (tq / 2)
        s.path(f"M{px:.1f},{py:.1f} L{px:.1f},{cyp:.1f} L{ox:.1f},{cyp:.1f}", stroke=V_INK, sw=1, op=0.6,
               extra=' stroke-dasharray="3 3"')
        s.circle(px, cyp, 5.5, fill=VFD, stroke=V_INK, sw=1.8)
    # the readings (today's) in the quadrant under the output
    rx, ry = ox0 + 4, iy0 + 14
    for i, (lab, val, unit) in enumerate((("Drive", "+16.0", "dB"), ("Match", "−14.4", "dB"), ("Peak in", "−7.8", "dBFS"))):
        xx = rx + i * 132
        s.text(xx, ry, lab.upper(), 11, V_DIM, COND, 600, track=0.08)
        value(s, xx, ry + 18, val, unit, 13, V_INK, "start", V_DIM)
    s.text(rx, ry + 44, "Tape: soft, odd harmonics · highs saturate first", 11.5, ORANGE_HI, SANS, 500)
    s.text(rx, ry + 61, "Emphasis 60 %: the highs go into the curve first", 11.5, V_DIM, SANS, 500)


def harmonics(s, x, y, w, h):
    plate(s, x, y, w, h, screws=False)
    title(s, x + 12, y + 20, w - 24, "Harmonics")
    gx, gy, gw, gh = x + 12, y + 32, w - 24, h - 108
    vfd(s, gx, gy, gw, gh)
    hx = gx + 10
    for lab, val, unit in (("THD", THD, "%"), ("EVEN/ODD", EVEN_ODD, "dB"), ("ALIASING", ALIAS, "dB")):
        s.text(hx, gy + 18, lab, 11, V_DIM, COND, 600, track=0.08)
        hx += tw(lab, 11, COND, 600, 0.08) + 6
        value(s, hx, gy + 18, val, unit, 12, V_INK, "start", V_DIM)
        hx += tw(val, 12, MONO, 500) + 4 + tw(unit, 11, SANS, 500) + 16
    s.text(gx + gw - 10, gy + 36, "test 721 Hz at −18 dBFS", 11, V_DIM, SANS, 500, "end")
    px0, px1, py0, py1 = gx + 40, gx + gw - 10, gy + 48, gy + gh - 22
    Yd = lambda d: py0 + (py1 - py0) * (-d) / 140  # noqa: E731
    Xf = lambda f: px0 + (px1 - px0) * math.log10(f / 50) / math.log10(20000 / 50)  # noqa: E731
    for d in (0, -20, -40, -60, -80, -100, -120, -140):
        s.line(px0, Yd(d), px1, Yd(d), VGRID, 1)
        if d % 40 == 0 or d == -140:
            s.text(px0 - 5, Yd(d) + 4, f"{d}".replace("-", "−"), 11, V_DIM, MONO, 500, "end")
    for f, lab in ((100, "100"), (1000, "1k"), (10000, "10k")):
        s.line(Xf(f), py0, Xf(f), py1, VGRID, 1)
        s.text(Xf(f), gy + gh - 7, lab, 11, V_DIM, MONO, 500, "middle")
    data_open(s)
    for n, d in enumerate(HARM, 1):
        f = 721 * n
        col = "#ffe7c4" if n == 1 else (ORANGE if n % 2 == 0 else YELLOW)
        xx = Xf(f)
        s.rect(xx - 2.5, Yd(d), 5, py1 - Yd(d), 1, fill=col)
    data_close(s)
    for n, d in enumerate(HARM, 1):
        if n <= 8:
            s.text(Xf(721 * n), Yd(d) - 5, str(n), 11, V_INK, MONO, 500, "middle")
    # the measure's settings (today's row): oversampling, the filters' phase, the test's level
    seg(s, x + 12, y + h - 66, 176, 26, ["1×", "2×", "4×", "8×"], 2)
    seg(s, x + 196, y + h - 66, w - 208, 26, ["Linear", "Minimum"], 0)
    s.text(x + 12, y + h - 18, "Test", 11.5, DIM, SANS, 500)
    seg(s, x + 52, y + h - 34, w - 64, 26, ["−18", "−12", "−6", "0 dB"], 0)


def deck(s, y, h):
    T = TURN
    plate(s, 14, y, 368, h)
    title(s, 26, y + 22, 340, "Drive")
    cell(s, 92, y + 28, "Drive", 40, *T["drive"], "+16.0", "dB", lsize=13)
    cell(s, 214, y + 30, "Emphasis", 21, *T["char"], "60", "%")
    cell(s, 306, y + 30, "Bias", 21, *T["bias"], "+15", "%")
    bat(s, 178, y + h - 36, 92, 26, "×100", False, "+40 dB")
    plate(s, 390, y, 252, h)
    title(s, 402, y + 22, 228, "Tone")
    for i, (lab, k, val, unit) in enumerate((("Low cut", "lo_cut", "30", "Hz"), ("Tone", "tone", "+1.5", "dB"),
                                             ("High cut", "hi_cut", "Off", ""))):
        cell(s, 436 + i * 82, y + 30, lab, 21, *T[k], val, unit)
    plate(s, 650, y, 146, h)
    title(s, 662, y + 22, 122, "Crush")
    for i, (lab, k) in enumerate((("Bits", "bits"), ("Rate", "rate"))):
        cell(s, 688 + i * 70, y + 30, lab, 21, *T[k], "Off", "")
    plate(s, 804, y, 282, h)
    title(s, 816, y + 22, 258, "Output")
    cell(s, 846, y + 30, "Mix", 21, *T["mix"], "85", "%")
    cell(s, 922, y + 30, "Output", 21, *T["out"], "+0.0", "dB")
    bat(s, 962, y + 40, 112, 26, "Match", True)
    well(s, 962, y + 76, 112, 24, 3, ground=WELL, edge=WELL_EDGE)
    value(s, 1018, y + 93, "−14.4", "dB", 12.5)
    seg(s, 962, y + 116, 112, 26, ["L+R", "Mid", "Side"], 0, 11.5)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, TOLEX[0], theme=theme)
    tolex(s, 0, TOP, W, BOT - TOP)
    s.text(16, 71, "MODEL", 12, LEGEND, COND, 600, track=0.12)
    model_keys(s, 70, 46, 628, 40, 0)
    projection(s, 18, 98, 676, 318)
    harmonics(s, 706, 46, 380, 374)
    deck(s, 428, 182)
    return s


# ------------------------------------------------------------------ B «Cabezal»
def option_b():
    use("slate")
    s = frame(UNIT, TOLEX[0])
    tolex(s, 0, TOP, W, BOT - TOP)
    # a small VFD: the curve and the harmonics side by side
    vfd(s, 300, 52, 500, 190)
    data_open(s)
    X = lambda v: 320 + 170 * (v + 0.6) / 1.2  # noqa: E731
    Y = lambda v: 62 + 170 * (1.35 - v) / 2.7  # noqa: E731
    s.poly([(X(-0.6 + 1.2 * i / 120), Y(max(-1.35, min(1.35, shaper(-0.6 + 1.2 * i / 120))))) for i in range(121)],
           stroke=ORANGE, sw=2.2)
    for n, d in enumerate(HARM, 1):
        xx = 540 + n * 22
        s.rect(xx, 72 + 150 * (-d) / 140, 8, 150 - 150 * (-d) / 140, 1, fill=ORANGE if n % 2 == 0 else YELLOW)
    data_close(s)
    s.text(520, 72, "THD 3.88 %", 12, V_INK, MONO, 500)
    # the model as a rotary selector
    cx, cy = 150, 150
    for i, m in enumerate(MODELS):
        a = math.radians(-150 + i * 50)
        lx, ly = cx + 96 * math.cos(a - math.pi / 2), cy + 96 * math.sin(a - math.pi / 2)
        s.text(lx, ly + 4, m, 12, ACC if i == 0 else LABEL, SANS, 600 if i == 0 else 500, "middle")
    chicken(s, cx, cy, 44, (-150 + 150) / 300, 0.0, ticks=0)
    T = TURN
    plate(s, 14, 280, 1072, 330)
    for i, (lab, k, val, unit) in enumerate((("Drive", "drive", "+16.0", "dB"), ("Emphasis", "char", "60", "%"),
                                             ("Bias", "bias", "+15", "%"), ("Low cut", "lo_cut", "30", "Hz"),
                                             ("Tone", "tone", "+1.5", "dB"), ("High cut", "hi_cut", "Off", ""),
                                             ("Mix", "mix", "85", "%"), ("Output", "out", "+0.0", "dB"))):
        cell(s, 84 + i * 132, 300, lab, 34, *T[k], val, unit, lsize=13)
    bat(s, 40, 470, 100, 28, "×100", False, "+40 dB")
    bat(s, 260, 470, 100, 28, "Match", True, "−14.4 dB")
    for i, (lab, k) in enumerate((("Bits", "bits"), ("Rate", "rate"))):
        cell(s, 520 + i * 90, 452, lab, 22, *T[k], "Off", "")
    seg(s, 760, 476, 140, 28, ["L+R", "Mid", "Side"], 0)
    seg(s, 760, 530, 160, 28, ["1×", "2×", "4×", "8×"], 2)
    seg(s, 930, 530, 140, 28, ["Linear", "Minimum"], 0)
    for x0 in (860, 900, 940, 980, 1020):
        s.rect(x0, 70, 26, 6, 3, fill=mix(TOLEX[0], "#000000", 0.5))
    return s


def spanish():
    """The Spanish words (locales/fx/saturator.es.txt) measured against their room."""
    return [
        ("MODELO", tw("MODELO", 12, COND, 600, 0.12), 52),
        ("Válvula / Recorte / Pliegue / Overdrive (keys)", max(tw(m, 12.5, COND, 600) for m in
                                                               ("Válvula", "Recorte", "Pliegue", "Overdrive", "Cinta")), 52),
        ("CURVA", tw("CURVA", 11.5, COND, 600, 0.12), 140),
        ("ENTRA ↓ (left of the sine)", tw("ENTRA  ↓", 11, COND, 600, 0.08), 70),
        ("SALE →", tw("SALE  →", 11, COND, 600, 0.08), 380),
        ("PICO DE ENTRADA", tw("PICO DE ENTRADA", 11, COND, 600, 0.08), 126),
        ("Cinta: suave, armónicos impares · los agudos saturan antes",
         tw("Cinta: suave, armónicos impares · los agudos saturan antes", 11.5, SANS, 500), 396),
        ("Énfasis 60 %: agudos a la curva primero", tw("Énfasis 60 %: agudos a la curva primero", 11.5, SANS, 500), 396),
        ("PAR/IMPAR head", tw("THD", 11, COND, 600, 0.08) + tw("PAR/IMPAR", 11, COND, 600, 0.08) +
         tw("ALIASING", 11, COND, 600, 0.08) + 3 * 6 + tw("3.88", 12, MONO, 500) + tw("+1.3", 12, MONO, 500) +
         tw("−140", 12, MONO, 500) + 3 * 4 + tw("%", 11, SANS, 500) + 2 * tw("dB", 11, SANS, 500) + 2 * 16, 336),
        ("prueba 721 Hz a −18 dBFS", tw("prueba 721 Hz a −18 dBFS", 11, SANS, 500), 336),
        ("Lineal | Mínima", tw("Mínima", 12, SANS, 600), 80),
        ("Prueba", tw("Prueba", 11.5, SANS, 500), 38),
        ("Empuje (hero)", tw("Empuje", 13, SANS, 500), 120),
        ("Énfasis / Sesgo", tw("Énfasis", 12, SANS, 500), 86),
        ("Corte grave / Tono / Corte agudo", tw("Corte agudo", 12, SANS, 500), 76),
        ("Bits / Frecuencia", tw("Frecuencia", 12, SANS, 500) / 2 + tw("Bits", 12, SANS, 500) / 2 + 6, 70),
        ("Mezcla / Salida", tw("Mezcla", 12, SANS, 500), 70),
        ("Igualar (bat)", tw("Igualar", 12, SANS, 600) + 30, 112),
        ("I+D | Medio | Lados", tw("Medio", 11.5, SANS, 500), 37),
        ("DEGRADAR / ARMÓNICOS (titles)", tw("ARMÓNICOS", 12, COND, 600, 0.12), 300),
    ]


def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim words on plate", DIM, PLATE, "text"),
        ("value on plate", INK, PLATE, "text"), ("legend on plate", LEGEND, PLATE, "text"),
        ("legend on the tolex", LEGEND, TOLEX[0], "text"),
        ("key word", KEY_INK, KEY, "text"), ("chosen key word", KEY_ON_INK, KEY_ON, "text"),
        ("value in its well", INK, WELL, "text"), ("bat's word, on", BAT_ON, KEY, "text"),
        ("VFD words", V_DIM, VFD, "text"), ("VFD ink", V_INK, VFD, "text"), ("VFD model words", ORANGE_HI, VFD, "text"),
        ("curve", ORANGE, VFD, "ui"), ("input wave", YELLOW, VFD, "ui"), ("even harmonics", ORANGE, VFD, "ui"),
        ("odd harmonics", YELLOW, VFD, "ui"), ("the wire, faint", DRY, VFD, "decor"),
        ("knob track on plate", TRACK, PLATE, "ui"), ("value arc on plate", ACC, PLATE, "ui"),
        ("default notch", INK, PLATE, "ui"), ("chosen key's edge", ACC, KEY, "ui"),
    ]


TEXT = dict(
    hoy_es="La curva y los armónicos se leen bien, pero el empuje es una perilla más en la placa y nada une lo que "
           "entra con lo que sale; los modelos en una lista vertical; perillas pequeñas.",
    piel_es="Se conserva: un amplificador de válvulas — vinilo de amplificador, el brillo en una ventana ámbar de "
            "fluorescencia (VFD) con el amarillo de filamento para la segunda voz de los armónicos, perillas de "
            "cabeza de pollo, palancas de bate, versales condensadas, tornillos.",
    A_es="La curva dibujada como en el libro: el seno que entra debajo (el tiempo baja), la curva, y la onda que sale a "
         "su derecha (el tiempo avanza), con proyecciones punteadas desde cada pico a través de la curva: el Empuje "
         "agranda la entrada, la curva la dobla y la salida enseña en qué se convierte (los picos son las dos bolas "
         "de hoy). Los siete modelos en una fila, cada uno con su curva; los armónicos en su propio VFD; Empuje "
         "protagonista, debajo de la entrada que escala.",
    B_es="El frente de un cabezal de amplificador: una fila de cabezas de pollo grandes bajo un VFD pequeño con la "
         "curva y los armónicos lado a lado; el modelo como selector giratorio.",
    why_es="A explica la saturación de un vistazo —lo que entra, la curva y lo que sale, unidos— y deja todo a la "
           "vista; B tiene carácter pero vuelve a separar la curva de lo que hace.",
    fault_en="the curve and harmonics read well, but Drive is one more knob on the plate and nothing ties what goes "
             "in to what comes out; the models a vertical list; small knobs",
    A_en="«Projection»: the transfer drawn as the textbook does — the input sine under the curve (time running down), "
         "the curve, the output wave to its right (time running across), dashed projections from each peak through "
         "the curve (the peaks today's two balls); the seven models a row of keys, each its own transfer; the "
         "harmonics in their own VFD; Drive the hero, under the input it scales",
    B_en="«Amp head»: a row of big chicken heads under a small VFD with the curve and the harmonics side by side; the "
         "model a rotary selector",
    why_en="A explains saturation at a glance — what goes in, the curve and what comes out, joined — and keeps "
           "everything in sight; B has character but parts the curve from what it does again",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the projection (input under the curve, output to its right, the peaks projected), "
                  "the models a row of drawn keys, the harmonics' VFD, the deck"],
         still=["the deck's section names sat on the knobs' words", "the harmonics' head crowded («EVEN/ODD+1.3»)",
                "the curve spent half its square flat: the input's range is ±0.41"]),
    dict(n=2, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["the curve's IN axis spans ±0.6 (the input's range), OUT ±1.35: the knee fills the square, the "
                  "output's asymmetry from the +15 % bias reads (+1.04 against −1.31)",
                  "the deck under the names (knobs' words 8 px below each title); Drive 84 px visible",
                  "the harmonics' head spaced by its words' widths"],
         still=["Before scoring, the comparison with today's 200 % shot, mark by mark: the «Model» and «Curve» "
                "names were lost; today's loop of the signal over the curve read here as glare"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["«MODEL» before the keys (the keys' names in condensed, as the legend); «CURVE» on the window's "
                  "corner",
                  "the loop dropped: the input and output waves show the signal through the curve, with its peaks",
                  "Spanish measured: every word fits («Válvula», «Pliegue», «PICO DE ENTRADA», «Igualar», «Medio»)",
                  "measure2 and the contrast pairs in Slate, Paper and Night (numbers in the report)"],
         still=["Differs from today on purpose: the models a row (today a column); the loop of the signal over the "
                "curve is gone (the waves show it); the harmonics' bars and readings are today's measure (the "
                "static curve alone gives THD 4.5 % and bars within 4 dB: emphasis and the filters are in the unit, "
                "not in the curve); the dB scale labelled every 40",
                "New strings: «OUT, as it plays», «Peak in» exists; «Tape: …» joins sat.words and sat.how",
                "For code: the input and output waves from the peak meter (a sine at the peak, not the music); the "
                "projections follow the drive; Night's bloom with the kit's glow"]),
    dict(n=4, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the transfer's axes were named in "
                  "confusing places: an «IN» at mid-height on the box's right edge beside a projection, a second «IN ↓» "
                  "under it, «OUT» both in the box and as «OUT, as it plays»"],
         still=["name each axis once, at its own end; keep the projections unlabelled"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["each axis named once at its own end: «OUT →» where the vertical axis meets the output wave (top), "
                  "«IN ↓» where the horizontal axis meets the input sine (left, beside it); the box's «OUT», the "
                  "mid-height «IN» and its tick gone; the projections unlabelled",
                  "read at 2× in the three themes: no word on a line, nothing names two things",
                  "Spanish: «SALE →», «ENTRA ↓» fit; measure2 and the contrast pairs re-run (numbers in the report)"],
         still=["Differs from today on purpose: the models a row (today a column); the loop of the signal over the "
                "curve is gone (the waves show it); the harmonics' bars and readings are today's measure (the static "
                "curve alone gives THD 4.5 % and bars within 4 dB: emphasis and the filters are in the unit, not in "
                "the curve); the dB scale labelled every 40",
                "New strings: «OUT →» / «IN ↓» use sat.axis.*; «Tape: …» joins sat.words and sat.how",
                "For code: the input and output waves from the peak meter (a sine at the peak, not the music); the "
                "projections follow the drive; Night's bloom with the kit's glow"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 40, 700, 420), "Slate: lo que entra, la curva y lo que sale"),
                     ("slate", (706, 46, 1086, 420), "Slate: los armónicos"),
                     ("paper", (14, 428, 640, 610), "Paper: el empuje y el tono"),
                     ("night", (640, 428, 1086, 610), "Night: degradar y salida")],
                    note="Misma ventana (1100 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
