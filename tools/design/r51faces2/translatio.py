"""Translatio (frequency shifter) — round 51's second batch of face boards (design only).

Its skin kept (kit/skin/modulation.rs TRANSLATIO): a lab instrument's black anodised rack
with ears and vents (Material::Anodised), the spectrum on a spectrum analyser's green
phosphor with the right sideband in coral (Display::Phosphor), chicken-head pointer knobs,
lamp keys, a stripe under each section's name (Plate::Stripe), wide light capitals, mono
values.

A «Receptor» (recommended): a 19" rack front. A wide phosphor screen shows what a shift
    does: the input's partials as a ghost ruler (220, 440, 660 …), each moved by the same
    173 Hz — up in green (left), down in coral (right) — with arrows, the feedback's next
    turn fainter, on a linear Hz scale; under it the shift is tuned like an old receiver:
    a slide-rule dial −2 k … 0 … +2 k Hz with a red needle (the LFO's swing a band round it),
    its readout and a big tuning knob; a rack row of the rest.
B «Antes y después»: two stacked spectra — in above, out below — with a line from each
    partial to where it went; every control in a column at the right.
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import common2  # noqa: E402
from common2 import frame, data_open, data_close  # noqa: E402
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, A0, A1, contrast  # noqa: E402
from anulus import glyph, save, text_w  # noqa: E402  (the family's wave glyphs; the patient save)

UNIT = "translatio"
NAME_ES = "Translatio (desplazador de frecuencia)"
DIRS = {"A": "«Receptor»", "B": "«Antes y después»"}
PICK = "A"
THEME = "slate"

# Displays stay dark in every theme.
PHOS_BG = "#070b06"
GRAT = "#152212"
GRAT_HI = "#24361f"
AXIS = "#8fb083"
P_INK = "#cfe6c4"
GHOST = "#7d8a79"
GREEN = "#86e05a"
CORAL = "#ff9a7e"
NEEDLE = "#ff4b3a"
DIAL_BG = "#0b0d0a"
DIAL_INK = "#c9dcc0"

THEMES = {
    "slate": dict(
        PANEL=("#222622", "#181a18"), EAR=("#2b2f2b", "#1c1f1c"), EDGE="#050605", LABEL="#e6ebe3",
        DIM="#a9b2a6", PRINT="#6f7a6b", INK="#f1f5ee", WELL="#060806", WELL_EDGE="#000000", ACC="#7ddb4a",
        ACC_T="#8fe25f", STRIPE="#7ddb4a", KEY=("#30352f", "#1d201c"), KEY_INK="#d4dbd0", LAMP_OFF="#2a3127", LAMP_ON="#86e05a",
        SKIRT=("#e4e7e8", "#9aa0a4", "#5f6569"), HEAD="#151716", SCALE="#aab4a6", TRACK="#353b34", SHADE=0.5,
        BEZEL="#0a0c0a", VENT="#050605", GLOW=False),
    "paper": dict(
        PANEL=("#e2e5e2", "#d3d7d3"), EAR=("#cfd3cf", "#bcc1bc"), EDGE="#868c86", LABEL="#1a1e19",
        DIM="#4b5348", PRINT="#7a8476", INK="#141812", WELL="#f9fbf8", WELL_EDGE="#8a9187", ACC="#2f6a12",
        ACC_T="#2b6110", STRIPE="#3c7f1a", KEY=("#f8faf7", "#dde1dc"), KEY_INK="#2a3027", LAMP_OFF="#c9cfc6", LAMP_ON="#2f7a10",
        SKIRT=("#f4f5f5", "#a9aeb2", "#5f6569"), HEAD="#151716", SCALE="#4b5348", TRACK="#b6bcb4", SHADE=0.18,
        BEZEL="#2c312b", VENT="#9aa097", GLOW=False),
    "night": dict(
        PANEL=("#111311", "#0a0b0a"), EAR=("#161816", "#0c0d0c"), EDGE="#000000", LABEL="#dfe5dc",
        DIM="#a0a99c", PRINT="#4c5648", INK="#eef2eb", WELL="#030403", WELL_EDGE="#000000", ACC="#76d243",
        ACC_T="#86da58", STRIPE="#76d243", KEY=("#1f231e", "#0f110e"), KEY_INK="#ccd3c8", LAMP_OFF="#1c211a",
        LAMP_ON="#86e05a", SKIRT=("#c9cdcf", "#868c90", "#4a5054"), HEAD="#121413", SCALE="#a0aa9c",
        TRACK="#252a24", SHADE=0.7, BEZEL="#030403", VENT="#000000", GLOW=True),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ materials and parts
def anodised(s, x, y, w, h):
    """The anodised front: a fine horizontal brushing on a flat dark (or light) ground."""
    top, bot = PANEL
    i = s.uid("an")
    s.defs.append(f'<pattern id="{i}" width="240" height="6" patternUnits="userSpaceOnUse">'
                  f'<rect width="240" height="6" fill="{top}"/>'
                  f'<rect y="1" width="240" height="0.6" fill="#ffffff" opacity="0.025"/>'
                  f'<rect y="4" width="240" height="0.5" fill="#000000" opacity="0.06"/></pattern>')
    s.rect(x, y, w, h, 0, fill=f"url(#{i})")
    s.rect(x, y, w, h, 0, fill=s.lin([(0, "#ffffff", 0.03), (1, bot, 0.5)]))


def ear(s, x, y, w, h):
    """A rack ear: two slotted holes and a column of vents between them."""
    s.rect(x, y, w, h, 0, fill=s.lin([(0, EAR[0]), (1, EAR[1])], x2=1, y2=0))
    s.line(x + (w if x < 500 else 0), y, x + (w if x < 500 else 0), y + h, EDGE, 1.2)
    for cy in (y + 26, y + h - 26):
        s.rect(x + w / 2 - 6, cy - 4.5, 12, 9, 4.5, fill="#000000", op=0.85)
        s.rect(x + w / 2 - 6, cy + 3.6, 12, 1, 0.5, fill="#ffffff", op=0.12)
    for k in range(16):
        vy = y + 64 + k * ((h - 128) / 16)
        s.rect(x + w / 2 - 7, vy, 14, 3.4, 1.7, fill=VENT, op=0.9)


def stripe_title(s, x, y, title, w=None):
    """Plate::Stripe: a short accent stripe, the section's name in wide light capitals."""
    s.rect(x, y - 10, 3, 12, 1, fill=STRIPE)
    s.text(x + 9, y, title, 11.5, LABEL, SANS, 400, track=0.2, upper=True)


def print_rule(s, x0, y0, x1, y1):
    s.line(x0, y0, x1, y1, PRINT, 1)


def label(s, cx, y, txt, size=11, ink=None):
    s.text(cx, y, txt, size, ink or LABEL, SANS, 400, "middle", track=0.16, upper=True)


def value_well(s, cx, y, w, val, unit, h=22, size=12.5):
    s.rect(cx - w / 2, y, w, h, 3, fill=WELL)
    s.rect(cx - w / 2 + 0.5, y + 0.5, w - 1, h - 1, 3, stroke=WELL_EDGE, sw=1, op=0.7)
    s.line(cx - w / 2 + 3, y + h - 0.4, cx + w / 2 - 3, y + h - 0.4, "#ffffff", 0.8, op=0.1)
    base = y + h / 2 + size * 0.36
    s.text(cx + 3, base, val, size, INK, MONO, 500, "end")
    s.text(cx + 6, base, unit, max(11, size * 0.8), DIM, SANS, 400, "start")


def chicken(s, cx, cy, r, v, default=0.0, ticks=11, scale=None, arc_on=True):
    """ChickenHead (the kit's KnobShape::ChickenHead): a printed tick ring (numbers when given),
    the value arc from the default, an aluminium washer, a black bakelite skirt and on it the
    head — a rounded back lobe and a long pointer past the skirt's edge, a white inlay to its
    tip."""
    tr = r + 7
    if arc_on:
        s.path(arc(cx, cy, tr, A0, A1), stroke=TRACK, sw=2.2, extra=' stroke-linecap="round"')
        if abs(v - default) > 1e-3:
            s.path(arc(cx, cy, tr, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=2.4,
                   extra=' stroke-linecap="round"')
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        major = i in (0, ticks - 1, ticks // 2)
        x0, y0 = pt(cx, cy, tr + 3.5, a)
        x1, y1 = pt(cx, cy, tr + (9 if major else 6.5), a)
        s.line(x0, y0, x1, y1, SCALE, 1.2 if major else 1)
    if scale:
        for sv, txt in scale:
            lx, ly = pt(cx, cy, tr + 19, ang(sv))
            s.text(lx, ly + 3.6, txt, 10, SCALE, MONO, 400, "middle")
    # an aluminium washer under the knob, so a black knob stands off any plate
    hi, mid, lo = SKIRT
    s.circle(cx, cy, r + 2.6, fill=s.lin([(0, hi), (1, lo)]))
    s.circle(cx, cy, r, fill="#000", op=0.6, filt=s.shadow(2.5, 2.5, 0.6))
    # the black bakelite skirt, lit from the top left, a fine rim
    s.circle(cx, cy, r, fill=s.rad([(0, "#3b3e40"), (0.55, "#1a1c1d"), (1, "#0b0c0c")], cx=0.38, cy=0.3, r=0.85))
    s.circle(cx, cy, r - 0.7, stroke="#ffffff", sw=0.7, op=0.16)
    # the head: a rounded back lobe tapering to a long pointer that reaches past the skirt
    a = ang(v)
    cb = pt(cx, cy, -0.10 * r, a)
    rb = 0.50 * r
    tip = pt(cx, cy, 1.04 * r, a)
    d = math.hypot(tip[0] - cb[0], tip[1] - cb[1])
    th = math.acos(rb / d)
    p1 = (cb[0] + rb * math.cos(a + th), cb[1] + rb * math.sin(a + th))
    p2 = (cb[0] + rb * math.cos(a - th), cb[1] + rb * math.sin(a - th))
    head = (f"M{tip[0]:.2f},{tip[1]:.2f} L{p1[0]:.2f},{p1[1]:.2f} "
            f"A{rb:.2f},{rb:.2f} 0 1 1 {p2[0]:.2f},{p2[1]:.2f} Z")
    s.path(head, fill="#000", op=0.55, extra=f' transform="translate(1.2,2.2)"')
    s.path(head, fill=s.lin([(0, "#45484a"), (0.5, HEAD), (1, "#060707")]), stroke="#000000", sw=0.8,
           extra=' stroke-linejoin="round"')
    # the ridge's light, then the white inlay to the tip
    r0 = pt(cx, cy, 0.05 * r, a)
    r1 = pt(cx, cy, 0.86 * r, a)
    off = (math.cos(a - math.pi / 2) * r * 0.12, math.sin(a - math.pi / 2) * r * 0.12)
    s.line(r0[0] + off[0], r0[1] + off[1], r1[0] + off[0] * 0.3, r1[1] + off[1] * 0.3, "#ffffff", 0.9, op=0.22)
    i0 = pt(cx, cy, 0.12 * r, a)
    i1 = pt(cx, cy, 0.90 * r, a)
    s.line(i0[0], i0[1], i1[0], i1[1], "#f4f2ea", max(1.6, r * 0.065))


def knob_cell(s, cx, top, name, val, unit, r, v, default=0.0, well_w=72):
    label(s, cx, top + 11, name)
    cy = top + 26 + r + 10
    chicken(s, cx, cy, r, v, default)
    wy = cy + r + 15
    value_well(s, cx, wy, well_w, val, unit)
    return wy + 22


def lamp_key(s, x, y, w, h, word, on, dot=None, size=11):
    """SwitchShape::Lamp: a key with a lamp window along its top, lit in the accent."""
    k0, k1 = KEY
    s.rect(x, y, w, h, 3, fill=s.lin([(0, k0), (1, k1)]), stroke=EDGE, sw=0.8)
    s.line(x + 3, y + 1, x + w - 3, y + 1, "#ffffff", 0.8, op=0.10)
    lw = w - 12
    if on:
        s.rect(x + 6, y + 4, lw, 4, 2, fill=LAMP_ON)
        s.rect(x + 6, y + 2, lw, 8, 3, fill=LAMP_ON, op=0.25)
    else:
        s.rect(x + 6, y + 4, lw, 4, 2, fill=LAMP_OFF)
    tx = x + w / 2
    if dot:
        s.circle(x + 14, y + h / 2 + 3, 3.4, fill=dot)
        tx += 6
    if word:
        s.text(tx, y + h / 2 + 7, word, size, ACC_T if on else KEY_INK, SANS, 600 if on else 400, "middle",
               track=0.08, upper=True)


def glyph_key(s, x, y, w, h, kind, on):
    k0, k1 = KEY
    s.rect(x, y, w, h, 3, fill=s.lin([(0, k0), (1, k1)]), stroke=EDGE, sw=0.8)
    if on:
        s.rect(x + 5, y + 3, w - 10, 3, 1.5, fill=LAMP_ON)
    else:
        s.rect(x + 5, y + 3, w - 10, 3, 1.5, fill=LAMP_OFF)
    glyph(s, kind, x + w / 2, y + h / 2 + 2.5, w * 0.5, h * 0.36, ACC_T if on else KEY_INK, 1.5)


# ------------------------------------------------------------------ what the unit does
ROOT_F = 220.0
AMPS = [1.0, 0.7, 0.52, 0.4, 0.3, 0.24, 0.19]
PARTIALS = [ROOT_F * (k + 1) for k in range(len(AMPS))]
SHIFT = 173.0
FB = 0.40
SWING = 40.0
SHAPES = ["sine", "tri", "square", "up", "down", "random"]


def spectrum(s, x, y, w, h, fmax=2000.0, arrows=True, caption=True, grid_top=0):
    """The shifted spectrum on a linear Hz axis: the input a ghost ruler, each partial moved
    by the same SHIFT — up (left, green), down (right, coral) — and the feedback's next turn
    fainter; arrows from where each partial was. Returns X()."""
    X = lambda f: x + w * f / fmax
    yb = y + h
    hm = h * 0.72
    for k in range(0, int(fmax / 250) + 1):
        s.line(X(k * 250), y + grid_top, X(k * 250), yb, GRAT if k % 2 else GRAT_HI, 1)
    for k in range(1, 4):
        s.line(x, yb - hm * k / 3, x + w, yb - hm * k / 3, GRAT, 1)
    # the input: a ghost ruler — the harmonic marks on the base line, faint stems
    data_open(s)
    for f, a in zip(PARTIALS, AMPS):
        s.line(X(f), yb, X(f), yb - hm * a, GHOST, 1.3, dash="3 2")
        s.circle(X(f), yb - hm * a, 2.2, fill=GHOST)
        s.line(X(f), yb + 2, X(f), yb + 9, GHOST, 1.4)
    # the feedback's next turn, fainter
    for f, a in zip(PARTIALS, AMPS):
        for g, col in ((f + 2 * SHIFT, GREEN), (f - 2 * SHIFT, CORAL)):
            if 0 < g < fmax:
                s.line(X(g), yb, X(g), yb - hm * a * FB, col, 1.6, op=0.55, cap="butt")
    # where a harmonic series on the new fundamental would put them: hollow marks under the
    # base line — only the first partial lands on one
    f0 = PARTIALS[0] + SHIFT
    k = 1
    while f0 * k < fmax:
        xx = X(f0 * k)
        s.poly([(xx, yb + 3), (xx - 4, yb + 11), (xx + 4, yb + 11)], stroke=GREEN, sw=1.1, closed=True)
        k += 1
    # the shifted partials (Night: the phosphor's bloom under them)
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-50%" y="-20%" width="200%" height="140%">'
                      f'<feGaussianBlur stdDeviation="3.5"/></filter>')
        s.body.append(f'<g filter="url(#{gid})" opacity="0.6">')
        for f, a in zip(PARTIALS, AMPS):
            s.line(X(f + SHIFT), yb, X(f + SHIFT), yb - hm * a, GREEN, 5, cap="butt")
            if f - SHIFT > 0:
                s.line(X(f - SHIFT), yb, X(f - SHIFT), yb - hm * a * 0.94, CORAL, 5, cap="butt")
        s.body.append("</g>")
    for f, a in zip(PARTIALS, AMPS):
        s.line(X(f + SHIFT), yb, X(f + SHIFT), yb - hm * a, GREEN, 2.2, cap="butt")
        s.circle(X(f + SHIFT), yb - hm * a, 3, fill=GREEN)
        if f - SHIFT > 0:
            hh = hm * a * 0.94
            s.line(X(f - SHIFT), yb, X(f - SHIFT), yb - hh, CORAL, 2.2, cap="butt")
            s.circle(X(f - SHIFT), yb - hh, 3, fill=CORAL)
    if arrows:  # each partial moved by the same number of hertz
        for k, (f, a) in enumerate(zip(PARTIALS, AMPS)):
            ay = yb - hm * a - 12
            x0, x1 = X(f) + 3, X(f + SHIFT) - 4
            s.line(x0, ay, x1, ay, P_INK, 1, op=0.8)
            s.poly([(x1 + 3, ay), (x1 - 3, ay - 3), (x1 - 3, ay + 3)], fill=P_INK, closed=True, op=0.8)
            if k == 0:
                chip = ((x0 + x1) / 2, ay)
    data_close(s)
    if arrows:
        cx_, ay = chip
        s.rect(cx_ - 22, ay - 20, 44, 15, 2, fill=PHOS_BG)
        s.text(cx_, ay - 8, "+173", 11, P_INK, MONO, 400, "middle")
    s.line(x, yb, x + w, yb, GRAT_HI, 1.2)
    last = int(fmax / 250)
    for k in range(0, last + 1, 2):
        t_ = "0" if k == 0 else (f"{k * 250 / 1000:g} k" if k < last else f"{fmax / 1000:g} kHz")
        s.text(X(k * 250), yb + 22, t_, 11, AXIS, MONO, 400, "start" if k == 0 else "end" if k == last else "middle")
    return X


def p_legend(s, x, y, items):
    for kind, col, txt in items:
        if kind == "tri":
            s.poly([(x + 7, y - 9), (x + 3, y - 1), (x + 11, y - 1)], stroke=col, sw=1.1, closed=True)
        elif kind == "dash":
            s.line(x, y - 4, x + 14, y - 4, col, 1.4, dash="3 2")
        else:
            s.line(x, y - 4, x + 14, y - 4, col, 2.4, op=0.55 if kind == "faint" else None)
        s.text(x + 19, y, txt, 11, P_INK, SANS, 400)
        x += 19 + text_w(txt, 11) + 20
    return x


def tuning_dial(s, x, y, w, h, value, swing):
    """The shift tuned like an old receiver: a slide-rule scale −2 k … +2 k Hz on dark glass,
    the LFO's swing a band round a red needle."""
    s.rect(x - 4, y - 4, w + 8, h + 8, 5, fill=BEZEL)
    s.rect(x, y, w, h, 3, fill=s.lin([(0, "#10140e"), (1, DIAL_BG)]))
    m = 22
    X = lambda f: x + m + (w - 2 * m) * (f + 2000) / 4000
    base = y + h * 0.56
    s.line(X(-2000), base, X(2000), base, DIAL_INK, 1, op=0.6)
    for f in range(-2000, 2001, 100):
        big = f % 500 == 0
        s.line(X(f), base - (11 if big else 6), X(f), base, DIAL_INK, 1.2 if big else 0.8, op=1 if big else 0.6)
    for f in range(-2000, 2001, 500):
        t_ = "0" if f == 0 else (f"{f / 1000:+g} k" if abs(f) >= 1000 else f"{f:+d}")
        if f == 2000:
            t_ = "+2 kHz"
        t_ = t_.replace("-", "−")
        s.text(X(f), base + 20, t_, 11, DIAL_INK, MONO, 400, "end" if f == 2000 else "start" if f == -2000
               else "middle")
    s.text(X(-2000), y + 16, "← DOWN", 11, CORAL, SANS, 600, "start", track=0.12)
    s.text(X(2000), y + 16, "UP →", 11, GREEN, SANS, 600, "end", track=0.12)
    data_open(s)
    s.rect(X(value - swing), y + 4, X(value + swing) - X(value - swing), h - 8, 2, fill=GREEN, op=0.16)
    nx = X(value)
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-300%" y="-20%" width="700%" height="140%">'
                      f'<feGaussianBlur stdDeviation="4"/></filter>')
        s.line(nx, y + 4, nx, y + h - 4, NEEDLE, 6, op=0.7, cap="butt")
        s.body[-1] = s.body[-1].replace("<line ", f'<line filter="url(#{gid})" ')
    s.rect(nx - 6, y, 12, h, 0, fill=NEEDLE, op=0.10)
    s.line(nx, y + 2, nx, y + h - 2, NEEDLE, 2.2, cap="butt")
    data_close(s)
    return X


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, PANEL[1], theme=theme)
    anodised(s, 30, 38, 1040, 578)
    ear(s, 0, 38, 30, 578)
    ear(s, 1070, 38, 30, 578)
    # the screen
    s.rect(46, 48, 1008, 248, 6, fill=BEZEL)
    s.rect(51, 53, 998, 238, 3, fill=PHOS_BG)
    if GLOW:
        s.rect(51, 53, 998, 238, 3, fill=s.rad([(0, GREEN, 0.07), (1, GREEN, 0)], cx=0.45, cy=0.7, r=0.7))
    s.line(54, 54, 1046, 54, "#ffffff", 0.8, op=0.06)
    p_legend(s, 66, 75, [("dash", GHOST, "In"), ("line", GREEN, "Left · up"), ("line", CORAL, "Right · down"),
                         ("faint", GREEN, "Feedback, next turn"), ("tri", GREEN, "Where 393 Hz's harmonics would be")])
    s.text(992, 75, "SIDEBAND REJECTION", 11, AXIS, SANS, 600, "end", track=0.1)
    s.text(1034, 75, "69 dB", 11, P_INK, MONO, 500, "end")
    X = spectrum(s, 96, 96, 920, 160, grid_top=16)  # the grid starts under the caption: no plate
    s.text(1034, 103, "Each partial moves the same 173 Hz: no longer harmonic", 11, P_INK, SANS, 400, "end")
    # the tuning strip
    tuning_dial(s, 52, 318, 736, 74, SHIFT, SWING)
    label(s, 866, 331, "Shift")
    value_well(s, 866, 340, 120, "+173", "Hz", h=30, size=17)
    s.rect(808, 380, 14, 10, 1, fill=GREEN, op=0.35, stroke=GREEN, sw=0.8)
    s.text(828, 389.5, "LFO swing ±40 Hz", 11, DIM, SANS, 400, "start")
    chicken(s, 988, 358, 38, (SHIFT + 2000) / 4000, (10 + 2000) / 4000, ticks=21)
    # the rack row
    print_rule(s, 46, 414, 1054, 414)
    stripe_title(s, 54, 440, "Sideband")
    for i, (wd, dot) in enumerate((("Up", GREEN), ("Down", CORAL), ("Both", None))):
        lamp_key(s, 54, 456 + i * 36, 132, 28, wd, i == 2, dot)
    s.circle(54 + 14, 456 + 72 + 17, 3.2, fill=GREEN)
    s.circle(54 + 22, 456 + 72 + 17, 3.2, fill=CORAL)
    print_rule(s, 194, 426, 194, 600)
    stripe_title(s, 202, 440, "Feedback")
    chicken(s, 274, 507, 32, FB / 0.95)
    value_well(s, 274, 556, 72, "40", "%")
    print_rule(s, 352, 426, 352, 600)
    stripe_title(s, 363, 440, "LFO")
    knob_cell(s, 414, 451, "Swing", "±40", "Hz", 26, SWING / 1000, well_w=76)
    knob_cell(s, 506, 451, "Rate", "0.30", "Hz", 26, 0.436, 0.4361, well_w=76)
    label(s, 633, 462, "Clock")
    lamp_key(s, 564, 472, 68, 28, "Free", True)
    lamp_key(s, 634, 472, 68, 28, "Sync", False)
    label(s, 633, 524, "Shape")
    for i, g in enumerate(SHAPES):
        glyph_key(s, 575 + (i % 3) * 42, 532 + (i // 3) * 33, 38, 28, g, i == 0)
    print_rule(s, 720, 426, 720, 600)
    stripe_title(s, 731, 440, "Mix")
    chicken(s, 803, 507, 32, 0.8)
    value_well(s, 803, 556, 72, "80", "%")
    print_rule(s, 886, 426, 886, 600)
    stripe_title(s, 897, 440, "Output")
    chicken(s, 970, 507, 32, (24 - 3.2) / 48, 0.5)
    value_well(s, 970, 556, 80, "−3.2", "dB")
    return s



# ------------------------------------------------------------------ B
def option_b():
    use("slate")
    s = frame(UNIT, PANEL[1], theme="slate")
    anodised(s, 30, 38, 1040, 578)
    ear(s, 0, 38, 30, 578)
    ear(s, 1070, 38, 30, 578)
    s.rect(42, 46, 720, 562, 6, fill=BEZEL)
    s.rect(47, 51, 710, 552, 3, fill=PHOS_BG)
    fmax = 1500.0
    x, w = 84, 650
    X = lambda f: x + w * f / fmax
    p_legend(s, 62, 72, [("dash", GHOST, "In"), ("line", GREEN, "Left · up"), ("line", CORAL, "Right · down")])
    for (y0, h, title) in ((90, 170, "IN"), (366, 170, "OUT")):
        yb = y0 + h
        for k in range(0, 7):
            s.line(X(k * 250), y0, X(k * 250), yb, GRAT if k % 2 else GRAT_HI, 1)
        s.line(x, yb, x + w, yb, GRAT_HI, 1.2)
        s.text(62, y0 + 12, title, 10.5, P_INK, SANS, 600, track=0.14)
    hm = 170 * 0.8
    for f, a in zip(PARTIALS[:5], AMPS[:5]):  # in
        s.line(X(f), 260, X(f), 260 - hm * a, GREEN if False else "#b8c9b0", 2.2, cap="butt")
        s.circle(X(f), 260 - hm * a, 3, fill="#b8c9b0")
    for f, a in zip(PARTIALS[:5], AMPS[:5]):  # where each went: joined across the gap
        s.line(X(f), 266, X(f + SHIFT), 360, GREEN, 1, op=0.7)
        if f - SHIFT > 0:
            s.line(X(f), 266, X(f - SHIFT), 360, CORAL, 1, op=0.7)
        s.line(X(f), 536, X(f), 536 - hm * a, GHOST, 1.2, dash="3 2")
        s.line(X(f + SHIFT), 536, X(f + SHIFT), 536 - hm * a, GREEN, 2.2, cap="butt")
        s.circle(X(f + SHIFT), 536 - hm * a, 3, fill=GREEN)
        if f - SHIFT > 0:
            s.line(X(f - SHIFT), 536, X(f - SHIFT), 536 - hm * a * 0.94, CORAL, 2.2, cap="butt")
            s.circle(X(f - SHIFT), 536 - hm * a * 0.94, 3, fill=CORAL)
    s.rect(560, 300, 190, 34, 2, fill=PHOS_BG)
    s.text(748, 313, "each moved by +173 Hz", 10.5, P_INK, SANS, 400, "end")
    s.text(748, 328, "(and −173 Hz on the right)", 10.5, P_INK, SANS, 400, "end")
    for k in range(0, 7, 2):
        t_ = "0" if k == 0 else (f"{k * 250 / 1000:g} k" if k < 6 else "1.5 kHz")
        s.text(X(k * 250), 560, t_, 10, AXIS, MONO, 400, "start" if k == 0 else "end" if k == 6 else "middle")
    # the column
    cx = 916
    stripe_title(s, 778, 70, "Shift")
    chicken(s, cx, 158, 50, (SHIFT + 2000) / 4000, (10 + 2000) / 4000, ticks=21,
            scale=[(0, "−2 k"), (0.5, "0"), (1, "+2 k")])
    value_well(s, cx, 232, 120, "+173", "Hz", h=28, size=16)
    print_rule(s, 778, 276, 1054, 276)
    stripe_title(s, 778, 298, "Sideband")
    for i, wd in enumerate(("Up", "Down", "Both")):
        lamp_key(s, 778 + i * 92, 310, 86, 28, wd, i == 2, size=10)
    print_rule(s, 778, 354, 1054, 354)
    knob_cell(s, 824, 360, "Feedback", "40", "%", 22, FB / 0.95, well_w=64)
    knob_cell(s, 916, 360, "Mix", "80", "%", 22, 0.8, well_w=64)
    knob_cell(s, 1008, 360, "Output", "−3.2", "dB", 22, (24 - 3.2) / 48, 0.5, well_w=70)
    print_rule(s, 778, 482, 1054, 482)
    stripe_title(s, 778, 502, "LFO")
    for i, (wd, on) in enumerate((("Free", True), ("Sync", False))):
        lamp_key(s, 840 + i * 52, 488, 48, 24, wd, on, size=9.5)
    for cx_, name, val, v, d in ((812, "Swing", "±40 Hz", SWING / 1000, 0.0), (880, "Rate", "0.30 Hz", 0.436, 0.4361)):
        label(s, cx_, 530, name, size=10)
        chicken(s, cx_, 556, 16, v, d, ticks=9)
        s.text(cx_, 596, val, 10.5, INK, MONO, 500, "middle")
    for i, g in enumerate(SHAPES):
        glyph_key(s, 918 + (i % 3) * 46, 526 + (i // 3) * 34, 42, 28, g, i == 0)
    return s


# ------------------------------------------------------------------ contrast, words, main
def pairs():
    return [
        ("section title on panel", LABEL, PANEL[0], "text"), ("label on panel", LABEL, PANEL[1], "text"),
        ("dim word on panel", DIM, PANEL[1], "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("lamp key word, lit", ACC_T, KEY[1], "text"),
        ("lamp key word, other", KEY_INK, KEY[1], "text"), ("glyph on key, lit", ACC_T, KEY[1], "ui"),
        ("glyph on key", KEY_INK, KEY[0], "ui"), ("lit lamp on key", LAMP_ON, KEY[0], "ui"),
        ("stripe on panel", STRIPE, PANEL[0], "ui"), ("value arc on panel", ACC, PANEL[1], "ui"),
        ("arc against its track", ACC, TRACK, "ui"), ("tick ring on panel", SCALE, PANEL[1], "ui"),
        ("printed rule", PRINT, PANEL[1], "decor"),
        ("knob against the plate", "#1a1c1d" if THEME == "paper" else SKIRT[1], PANEL[0], "ui"),
        ("white inlay on the head", "#f4f2ea", HEAD, "ui"), ("head on skirt", HEAD, "#1a1c1d", "decor"),
        ("harmonic marks (hollow)", GREEN, PHOS_BG, "ui"),
        ("screen text", P_INK, PHOS_BG, "text"), ("screen axis", AXIS, PHOS_BG, "text"),
        ("dial print", DIAL_INK, DIAL_BG, "text"), ("dial ← down (coral)", CORAL, DIAL_BG, "text"),
        ("dial up → (green)", GREEN, DIAL_BG, "text"), ("needle on dial", NEEDLE, DIAL_BG, "ui"),
        ("up partial (green)", GREEN, PHOS_BG, "ui"), ("down partial (coral)", CORAL, PHOS_BG, "ui"),
        ("input ghost", GHOST, PHOS_BG, "ui"), ("feedback turn", mix(PHOS_BG, GREEN, 0.55), PHOS_BG, "ui"),
    ]


# The passes towards 10 (the owner, 20/12: «buscamos un 10»). Lenses 1–5: C composition,
# P personality, K controls, D display, L legibility and space; score = sum / 2.5.
PASSES = [
    dict(n=1, lenses=(4, 4, 3, 4, 4), score=7.6, changed=["the approved A as first drawn"],
         still=["pointer heads are kites, not chicken heads",
                "Night is Slate a step darker, nothing of its own",
                "only a caption says the series stops being harmonic",
                "the screen's right third is sparse"]),
    dict(n=2, lenses=(4, 5, 5, 5, 4), score=9.2,
         changed=["real chicken heads: rounded back lobe, long pointer past a black bakelite skirt, white "
                  "inlay, on an aluminium washer (reads on Paper too)",
                  "hollow marks where the new fundamental's harmonics would fall: only the first partial "
                  "lands on one",
                  "Night of its own: a darker plate and ears, the phosphor's bloom under the partials, a "
                  "faint glow on the glass, the needle glowing"],
         still=["the screen's right third still sparse (axis stopped at 1.5 kHz)",
                "a two-line caption sits on the plot"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["seven partials on a 0–2 kHz axis: the screen is full, the misfit visible on five marks",
                  "the caption is one line"],
         still=["the marks' legend («Harmonics of 393 Hz») does not say they are where they would be",
                "200 % crops cut the legend at their edges"]),
    dict(n=4, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["legend: «Where 393 Hz's harmonics would be»", "200 % crops reframed on clear edges"],
         still=["L: the swing note under the readout and the screen's axis are 10 px (the house minimum) — "
                "fine at 200 %, small at 100 %",
                "seven arrows repeat one idea; three would say it, but fewer weakens the «every partial» point "
                "(I cannot pick one as better)",
                "Night's bloom is an SVG blur here; the kit must draw it with its glow rings and be diffed"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word, number and unit at 11 px or more (labels, lamp-key words, dial numbers, "
                  "← DOWN / UP →, SIDEBAND REJECTION 69 dB, legend, caption, +173 chip, screen axis, the "
                  "swing note, well units); stripe titles 11 → 11.5 px",
                  "the caption's plate dropped — the screen's grid now starts under the caption row, so "
                  "Night shows no dark box; Clock keys widened to 68 px (AL TEMPO fits) and Shape keys "
                  "re-centred under them; the Feedback rule moved 2 px so REALIMENTACIÓN fits at 11.5 px",
                  "legend spaced by the real font's widths; the Spanish legend is laid out and measured "
                  "against the Spanish rejection readout (no overlap)"],
         still=["nothing on the board I would change; for the kit: Night's bloom must be drawn with its "
                "glow rings and diffed"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["measured (measure2), data wrapped (ghost ruler, feedback turn, harmonic marks, shifted "
                  "partials, arrows, the dial's swing band and needle): covered data none in all three "
                  "themes — the +173 chip is now drawn after the data and sits on clear glass, the caption "
                  "over the grid only",
                  "knobs: chicken heads measured by the tool through their aluminium washer — Shift 81 px "
                  "(the hero with the tuning dial), Feedback/Mix/Output 69, Swing/Rate 57; none under 36",
                  "density: densest window 25 items at (480,398) against a median of 5.0 — the LFO's Clock "
                  "and Shape keys (8 keys, each counted twice with its lamp window); the real 17 are three "
                  "choices of one LFO in their standard sizes, 4 px apart or more: earned"],
         still=["nothing on the board I would change; for the kit: Night's bloom must be drawn with its "
                "glow rings and diffed"]),
]


SPANISH = [  # (the board's word, its Spanish string, px size, tracking, slot width) — Plex Sans Regular
    ("Sideband", "BANDA LATERAL", 11.5, 0.2, 127), ("Feedback", "REALIMENTACIÓN", 11.5, 0.2, 134),
    ("Mix", "MEZCLA", 11.5, 0.2, 150), ("Output", "SALIDA", 11.5, 0.2, 150), ("Shift", "DESPLAZAMIENTO", 11, 0.16, 128),
    ("Swing", "VAIVÉN", 11, 0.16, 88), ("Rate", "VELOCIDAD", 11, 0.16, 88), ("Clock", "SINCRONÍA", 11, 0.16, 136),
    ("Shape", "FORMA", 11, 0.16, 136), ("Up", "ARRIBA", 11, 0.08, 100), ("Down", "ABAJO", 11, 0.08, 100),
    ("Both", "AMBAS", 11, 0.08, 100), ("Free", "LIBRE", 11, 0.08, 62), ("Sync", "AL TEMPO", 11, 0.08, 62),
    ("← Down", "← ABAJO", 11, 0.12, 300), ("Up →", "ARRIBA →", 11, 0.12, 300),
    ("LFO swing ±40 Hz", "Vaivén del LFO ±40 Hz", 11, 0, 122),
    ("Sideband rejection", "RECHAZO DE BANDA LATERAL", 11, 0.1, 190),
    ("Caption", "Cada parcial se mueve los mismos 173 Hz: ya no es armónico", 11, 0, 326),
]


def spanish_fit():
    from PIL import ImageFont
    bad = []
    for en, es, size, track, slot in SPANISH:
        f = ImageFont.truetype(str(common2.FONT / "IBMPlexSans-Regular.ttf"), round(size * 4))
        wpx = f.getlength(es) / 4 + track * size * len(es)
        if wpx > slot:
            bad.append((en, es, round(wpx), slot))
    # the screen's legend in Spanish, laid out as p_legend sets it, must end 12 px before the
    # Spanish «RECHAZO DE BANDA LATERAL  69 dB» block that ends at 1034
    es_leg = ("Entrada", "Izquierda arriba", "Derecha abajo", "Realimentación, siguiente vuelta",
              "Donde caerían los armónicos de 393 Hz")
    end = 66 + sum(19 + text_w(w_, 11) + 20 for w_ in es_leg) - 20
    rej = 992 - (text_w("RECHAZO DE BANDA LATERAL", 11, "IBMPlexSans-SemiBold.ttf") + 0.1 * 11 * 24)
    if end > rej - 12:
        bad.append(("Screen legend", "…", round(end), round(rej - 12)))
    return bad


TEXT = dict(
    hoy_es="La misma silueta que Anulus («dos ciclos de LFO» + «en qué se convierte un tono» + tres tarjetas) y un "
           "espectro sin escala clara: no se ve que cada parcial se mueve el mismo número de hercios, que es lo que "
           "lo distingue de un cambio de tono.",
    piel_es="Se conserva: un instrumento de laboratorio en rack de 19\" anodizado negro con orejas y rejillas, el "
            "fósforo verde con la banda derecha en coral, perillas de puntero, teclas con lámpara, franja bajo cada "
            "nombre, mayúsculas finas y espaciadas, cifras mono.",
    A_es="Un frontal de rack: arriba la pantalla de fósforo con una escala en Hz clara (0 … 1.5 kHz): los parciales "
         "de la entrada como una regla fantasma (220, 440, 660…), cada uno movido los mismos 173 Hz — hacia arriba en "
         "verde (izquierda), hacia abajo en coral (derecha) — con flechas, y la siguiente vuelta de la "
         "realimentación más tenue. Debajo, el desplazamiento se sintoniza como un receptor antiguo: un dial "
         "lineal −2 k … 0 … +2 k Hz con aguja roja (el vaivén del LFO, una banda alrededor), su lectura y una "
         "perilla grande. Abajo, en fila de rack: Banda lateral (Arriba / Abajo / Ambas), Realimentación, LFO "
         "(Vaivén, Velocidad, Libre/Al tempo, forma), Mezcla y Salida.",
    B_es="Dos espectros apilados — la entrada arriba, la salida abajo — con una línea de cada parcial a donde fue; "
         "todos los controles en una columna a la derecha.",
    why_es="A cuenta en una imagen qué hace un desplazador (el mismo salto en Hz rompe la serie armónica) y le da la "
           "silueta de un rack de laboratorio con un dial de radio que ninguna otra unidad tiene. B explica bien "
           "pero su columna de controles queda apretada.",
    fault_en="Anulus's silhouette (two LFO cycles + partials + three cards) and a spectrum without a clear scale.",
    A_en="«Receiver»: a 19\" rack front — the phosphor spectrum on a clear linear Hz scale (a ghost ruler of the "
         "input, every partial moved by the same 173 Hz, up green, down coral, feedback's next turn faint), the "
         "shift tuned on a slide-rule dial with a red needle and a big pointer knob, the rest in a rack row.",
    B_en="«Before and after»: two stacked spectra joined partial to partial; the controls in a column at the right.",
    why_en="One picture of what a frequency shifter does, and a silhouette (a lab rack with a radio dial) no other "
           "unit has; B's column is cramped.",
)


def main():
    save(option_a("slate"), UNIT, "A")
    if not (common2.OUT / f"{UNIT}-B.png").exists():
        save(option_b(), UNIT, "B")
    save(option_a("paper"), UNIT, "A-paper")
    save(option_a("night"), UNIT, "A-night")
    use("slate")
    common2.standard_sheets(
        UNIT, NAME_ES, PICK, None, DIRS,
        details=[("slate", (46, 48, 700, 300), "Slate: la regla movida y las marcas armónicas"),
                 ("slate", (46, 300, 560, 610), "Slate: el dial y la fila"),
                 ("paper", (560, 300, 1070, 610), "Paper: el dial y las perillas"),
                 ("night", (700, 48, 1054, 300), "Night: la pantalla con su brillo")],
        note="Misma ventana (1100 × 640) y mismo marco real (cabecera y pie); solo se redibuja el cuerpo. "
             "A en Paper y Night: las pantallas siguen oscuras.")
    for th in common2.THEMES:
        use(th)
        for what, ink, ground, kind in pairs():
            c = contrast(ink, ground)
            need = {"text": 4.5, "ui": 3.0, "decor": 0}[kind]
            if c < need:
                print(f"  LOW {th} {what}: {c:.2f}")
    use("slate")
    print("Spanish misfits:", spanish_fit())


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "try":
        for th in sys.argv[2:] or ["slate"]:
            if th == "b":
                print(save(option_b(), UNIT, "B"))
            else:
                print(save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}"))
    else:
        main()
