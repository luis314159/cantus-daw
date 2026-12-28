"""Lamina (the modelled electric piano, 1040 × 680) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/instruments.rs LAMINA): a 70s keyboard's burgundy lacquer
(Material::Lacquer), rose (accent 325°) and the tone bars' brass (accent2 42°), skirted knobs
(KnobShape::Skirted), rockers (SwitchShape::Rocker), the tines and the pickup behind glass
(Display::Glass: dark in every theme), a badge (Plate::Badge, the shell's).

A «Púa y pastilla» (pick): one glass reads left to right as the sound travels — the tine for
    the key shown drawn to scale (the clamp, the brass tone bar, the tuning spring, the hammer
    at its strike point, the swing), then the pickup seen from the tip (the tip's travel, the
    pole piece `gap` mm away and `offset` mm off the rest line — the handle — and over it the
    flux law flux(x) = 1/(1 + u²)^(3/2), u = (x − offset)/gap, lamina_geometry::flux, the
    swing lit on it), then what the pickup makes of one cycle (the swing's sine through that
    law) and its harmonics: the bark, computed. Beside the glass, the dampers and pedal: the
    dampers' engagement across the pedal's travel (lamina::engagement, a smoothstep 0.2 wide
    round the lift point) over a sustain pedal drawn at its angle. Under them, one lacquered
    control rail as on the instrument: Tine, Preamp, Tremolo (its mode a three-way rocker),
    Output; Drive and Depth the heroes. The frame's bands in the keyboard's dress (red felt).
B «Riel»: the control rail as the hero — six big skirted knobs across a brass nameplate —
    with a slim pickup strip above it.
"""
import math

from common4 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "lamina"
NAME_ES = "Lamina (piano eléctrico)"
DIRS = {"A": "«Púa y pastilla»", "B": "«Riel»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24
KEYS_Y = 608

THEMES = {
    "slate": dict(CASE="#2a1b21", CASE_HI="#35232a", PLATE="#432c35", PLATE_EDGE="#12080c",
                  LABEL="#f6e0e9", DIM="#d6b5c3", INK="#fff4f8", ACC="#eeafd4", ACC_T="#f4bedd", BRASS="#e2b95a",
                  WELL="#14090d", WELL_EDGE="#000000", SKIRT="#140e10", RIM="#b0909d", TRACK="#674552",
                  SCALE="#d2b3c0", SHADE=0.45, RAIL_SHEEN=0.10, FELT="#8e1f2a", KEY_W="#f1ece4", KEY_B="#181214",
                  ROCK="#241519", ROCK_ON="#5a3443"),
    "paper": dict(CASE="#eadde2", CASE_HI="#f2e8ec", PLATE="#f4e9ed", PLATE_EDGE="#b8949f",
                  LABEL="#3c1526", DIM="#6e4456", INK="#230a15", ACC="#a82471", ACC_T="#a82471", BRASS="#795b15",
                  WELL="#fdf9fb", WELL_EDGE="#ad8a97", SKIRT="#2c2125", RIM="#2c2125", TRACK="#dcc2cc",
                  SCALE="#5e3747", SHADE=0.14, RAIL_SHEEN=0.5, FELT="#b2323e", KEY_W="#fbf9f5", KEY_B="#2a2023",
                  ROCK="#e3d2d9", ROCK_ON="#f6dbe8"),
    "night": dict(CASE="#150c10", CASE_HI="#1d1116", PLATE="#24161c", PLATE_EDGE="#000000",
                  LABEL="#efd6e1", DIM="#c9a6b5", INK="#fdf0f6", ACC="#eeafd4", ACC_T="#f4bedd", BRASS="#d9b052",
                  WELL="#0a0507", WELL_EDGE="#000000", SKIRT="#0f0a0c", RIM="#9a7a87", TRACK="#4f3440",
                  SCALE="#c8a7b5", SHADE=0.55, RAIL_SHEEN=0.07, FELT="#7a1a24", KEY_W="#ddd6cc", KEY_B="#100b0d",
                  ROCK="#1b0f13", ROCK_ON="#4a2a37"),
}
# The glass (dark in every theme, a step deeper at night): its ground, edge, words and marks.
GLASS_T = {
    "slate": dict(GL="#150b10", GL_EDGE="#6a4656", GL_INK="#f7e7ef", GL_DIM="#cdaebd", GL_GRID="#3a2631",
                  STEEL="#c9ced6", ROSE="#f2a7cf", GOLD="#e6bd5e"),
    "paper": dict(GL="#1b0f15", GL_EDGE="#8d6676", GL_INK="#f7e7ef", GL_DIM="#cdaebd", GL_GRID="#3d2a34",
                  STEEL="#c9ced6", ROSE="#f2a7cf", GOLD="#e6bd5e"),
    "night": dict(GL="#0c0609", GL_EDGE="#4e3240", GL_INK="#f3e1ea", GL_DIM="#c5a4b4", GL_GRID="#2e1d26",
                  STEEL="#bcc1c9", ROSE="#f6b2d6", GOLD="#e3ba5a"),
}
THEME = "slate"


# Modulation's violet as today's rings show it (read off the shots).
MODS = {"slate": "#bfa9e6", "paper": "#6946b0", "night": "#c0a9e6"}
MOD = MODS["slate"]


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])
    globals().update(GLASS_T[theme])
    global MOD
    MOD = MODS[theme]


use("slate")

# The unit's state on the boards (today's shot): the Init preset, the Tine engine; a C4 struck,
# its tip swinging ±1.6 mm; gap 1.60 mm, offset +0.60 mm; hardness 50 %, decay at C4 8.00 s,
# bell −12 dB; the pedal at 38 % with its lift point at 35 % (dampers 28 % on); drive 25 %,
# bass and treble 0 dB; tremolo Auto at 4.80 Hz, depth 55 %; dynamics 40 dB, gain +0.2 dB.
GAP, OFFSET, SWING, F0 = 1.6, 0.6, 1.6, 261.6
PEDAL, LIFT = 0.38, 0.35
TINE_D_MM, STEEL_C, BETA0 = 1.5, 5050.0, 1.875104
SIGMA0 = 0.734096


def flux(x, gap=GAP, align=OFFSET):
    """lamina_geometry::flux — the tine pickup's flux for a tip at x mm (1 at the closest)."""
    u = (x - align) / max(gap, 0.05)
    q = 1 + u * u
    return 1 / (q * math.sqrt(q))


def tine_length_mm(hz=F0):
    """lamina_geometry::tine_length_mm — the cantilever whose first mode is hz."""
    r = TINE_D_MM * 0.5e-3
    k = STEEL_C * r / 2
    return math.sqrt(BETA0 * BETA0 * k / (2 * math.pi * hz)) * 1000


def mode_shape(xi):
    """lamina_geometry::mode_shape(0, xi), 0 at the clamp, over its value at the tip."""
    def f(x):
        b = BETA0 * x
        return math.cosh(b) - math.cos(b) - SIGMA0 * (math.sinh(b) - math.sin(b))
    return f(xi) / f(1.0)


def engagement(pedal, lift=LIFT):
    """lamina::engagement — how far the dampers rest on the tines (1 pedal up)."""
    x = min(max((pedal - (lift - 0.1)) / 0.2, 0.0), 1.0)
    return 1 - x * x * (3 - 2 * x)


def out_cycle(n=128):
    """One cycle of what the pickup makes of the swing's sine, its mean taken out."""
    y = [flux(SWING * math.sin(2 * math.pi * i / n)) for i in range(n)]
    m = sum(y) / n
    return [v - m for v in y]


def harmonics(k_max=6):
    y = out_cycle(256)
    n = len(y)
    hs = []
    for k in range(1, k_max + 1):
        re = sum(y[i] * math.cos(2 * math.pi * k * i / n) for i in range(n))
        im = sum(y[i] * math.sin(2 * math.pi * k * i / n) for i in range(n))
        hs.append(math.hypot(re, im))
    return [20 * math.log10(max(h / hs[0], 1e-9)) for h in hs]


# ------------------------------------------------------------------ parts
def case(s):
    """Burgundy lacquer (Material::Lacquer): a deep ground with one long soft sheen."""
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))
    s.rect(0, HEAD, W, (H - HEAD - FOOT) * 0.4, fill=s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.35),
                                                            (1, "#ffffff", 0)]))


def panel(s, x, y, w, h, r=8):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.07)), (0.5, PLATE),
                                      (1, mix(PLATE, "#000000", 0.08))]), stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.14 if THEME != "paper" else 0.7)


def title(s, x, y, text, size=12.5, ink=None):
    s.text(x, y, text, size, ink or LABEL, SANS, 600, track=0.04)


def turn(v, lo, hi, log=False):
    """Where a value stands on its knob's travel (the parameter's own range and taper)."""
    return math.log(v / lo) / math.log(hi / lo) if log else (v - lo) / (hi - lo)


# Every knob at its real turn and default (cantus-core inst/epiano.rs); the third is where today's
# modulation ring reaches (measured on the 200 % shot).
T = {"Hardness": (0.5, 0.5, 0.9), "Decay at C4": (turn(8, 0.5, 30, True),) * 2, "Bell": (turn(-12, -40, 0),) * 2,
     "Drive": (0.25, 0.2, 0.75), "Bass": (0.5, 0.5), "Treble": (0.5, 0.5),
     "Rate": (turn(4.8, 0.5, 12, True), turn(5.5, 0.5, 12, True)), "Depth": (0.55, 0.0, 1.0),
     "Dynamics": (turn(40, 20, 60),) * 2, "Gain": (turn(0.2, -48, 12), turn(0, -48, 12))}


def knob(s, cx, cy, r, v, default=0.0, bipolar=False, mod=None):
    """A skirted knob (KnobShape::Skirted): a fluted black skirt with a lit lip, a brushed
    aluminium top and its white line; the value a rose arc on a track round it."""
    s.path(arc(cx, cy, r + 5, A0, A1), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    d0 = 0.5 if bipolar else default
    if abs(v - d0) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, d0)), ang(max(v, d0))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    notch = 0.5 if bipolar else default
    if 0.01 < notch < 0.99:  # the default's notch outside the track, as the kit's knob marks it
        a = ang(notch)
        s.line(*pt(cx, cy, r + 7, a), *pt(cx, cy, r + 9, a), DIM, 1.5, cap="butt")
    if mod is not None:  # the modulation ring (kit/knob.rs paint_rings): from the value to where it reaches
        s.path(arc(cx, cy, r + 9.5, ang(min(v, mod)), ang(max(v, mod))), stroke=MOD, sw=2)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.14)), (1, mix(SKIRT, "#000000", 0.3))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    for i in range(24):
        a = 2 * math.pi * i / 24
        x0, y0 = pt(cx, cy, r * 0.74, a)
        x1, y1 = pt(cx, cy, r - 2.2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.2), 1.1, op=0.7)
    tr = r * 0.66
    s.circle(cx, cy, tr + 0.8, fill="#000", op=0.55)
    s.circle(cx, cy, tr, fill=s.rad([(0, "#f3f3f4"), (0.6, "#b9b9be"), (1, "#7d7c83")], cx=0.4, cy=0.32, r=0.9))
    for k in range(3):
        s.circle(cx, cy, tr * (0.35 + 0.2 * k), fill="none", stroke="#ffffff", sw=0.5, op=0.25)
    a = ang(v)
    x0, y0 = pt(cx, cy, tr * 0.15, a)
    x1, y1 = pt(cx, cy, r - 2, a)
    s.line(x0, y0, x1, y1, "#ffffff", max(1.8, r * 0.09))
    s.line(x0, y0, pt(cx, cy, tr, a)[0], pt(cx, cy, tr, a)[1], "#1a1013", max(1.6, r * 0.08))


def vwell(s, cx, y, w, value, unit, size=12, h=20):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.3, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.3, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.3, value, size, INK, MONO, 500, "middle")


def cell(s, cx, top, label, r, value, unit, ww=None):
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.02)
    cy = top + 20 + r + 6
    knob(s, cx, cy, r, *T[label][:2], mod=T[label][2] if len(T[label]) > 2 else None)
    vwell(s, cx, cy + r + 10, ww or max(62, tw(value + " " + unit, 12, MONO, 500) + 18), value, unit)
    return cy


def rocker(s, x, y, w, h, words, chosen):
    """A rocker (SwitchShape::Rocker): one bar of segments, the chosen one pressed and lit."""
    s.rect(x, y, w, h, 5, fill=mix(ROCK, "#000000", 0.25), stroke=PLATE_EDGE, sw=1)
    cw = w / len(words)
    for i, word in enumerate(words):
        on = i == chosen
        sx = x + i * cw
        if on:
            s.rect(sx + 2, y + 2, cw - 4, h - 4, 4, fill=s.lin([(0, mix(ROCK_ON, "#000000", 0.15)),
                                                                 (1, mix(ROCK_ON, "#ffffff", 0.08))]))
            s.circle(sx + 11, y + h / 2, 2.6, fill=ACC)
        else:
            s.rect(sx + 2, y + 2, cw - 4, h - 4, 4, fill=s.lin([(0, mix(ROCK, "#ffffff", 0.10)),
                                                                 (1, mix(ROCK, "#000000", 0.12))]))
        s.text(sx + cw / 2 + (5 if on else 0), y + h / 2 + 4.3, word, 11.5, INK if on else DIM, SANS,
               600 if on else 500, "middle")


# ------------------------------------------------------------------ the glass (the hero)
GX0, GY0, GX1, GY1 = 12, 34, 736, 376
NIGHT_BLOOM = 0.10  # the brightest the bloom gets; the contrast pairs check the glass at this mix


def glass(s, x0, y0, x1, y1):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, 8, fill="#000", op=SHADE)
    s.rect(x0, y0, x1 - x0, y1 - y0, 8, fill=GL_EDGE)
    s.rect(x0 + 3, y0 + 3, x1 - x0 - 6, y1 - y0 - 6, 6, fill=s.lin([(0, mix(GL, "#ffffff", 0.05)), (1, GL)]))
    s.path(f"M{x0 + 3},{y0 + 3} L{x0 + (x1 - x0) * 0.42},{y0 + 3} L{x0 + (x1 - x0) * 0.28},{y1 - 3} L{x0 + 3},{y1 - 3} Z",
           fill=s.lin([(0, "#ffffff", 0.045), (1, "#ffffff", 0.0)], x2=1, y2=0))
    if THEME == "night":  # the stage dark: the glass lit from within, a rose bloom behind the drawing
        s.rect(x0 + 3, y0 + 3, x1 - x0 - 6, y1 - y0 - 6, 6,
               fill=s.rad([(0, ROSE, NIGHT_BLOOM), (0.6, ROSE, 0.03), (1, ROSE, 0)], cx=0.55, cy=0.5, r=0.65))
        s.rect(x0 + 3.5, y0 + 3.5, x1 - x0 - 7, y1 - y0 - 7, 5.5, fill="none", stroke=ROSE, sw=0.8, op=0.22)


E = 1.25  # the elevation's size: 5.5 px a mm, so the tine fills the glass's left half


def elevation(s, x0=28, ry=206):
    """The tine for the key shown, to scale (5.5 px a mm): the clamp, the brass tone bar, the tine
    with its tuning spring, the hammer at its strike point, the swing (×5), the pickup at the tip."""
    k = 4.4 * E
    L = tine_length_mm()
    tip = x0 + 24 * E + L * k
    e = lambda v: v * E
    # tone bar and its clamp block
    s.rect(x0, ry - e(44), e(28), e(66), 2, fill=s.lin([(0, "#9aa0a8"), (1, "#5d636b")]), stroke="#2a2d31", sw=0.8)
    s.circle(x0 + e(14), ry - e(30), e(4), fill="#3a3f45", stroke="#c9ced6", sw=0.8)
    s.circle(x0 + e(14), ry + e(8), e(4), fill="#3a3f45", stroke="#c9ced6", sw=0.8)
    s.path(f"M{x0 + e(28)},{ry - e(46)} L{tip - e(30)},{ry - e(40)} L{tip - e(30)},{ry - e(26)} "
           f"L{x0 + e(28)},{ry - e(30)} Z",
           fill=s.lin([(0, mix(GOLD, "#ffffff", 0.25)), (0.5, GOLD), (1, mix(GOLD, "#000000", 0.4))]))
    s.text(x0 + e(40), ry - e(46) - 8, "tone bar", 11, GL_DIM, SANS, 500)
    # the swing, ×5: the first mode's shape either side of the rest line
    t0 = x0 + 24 * E
    data_open(s)
    up = [(t0 + u / 40 * L * k, ry - SWING * k * 5 * mode_shape(u / 40)) for u in range(41)]
    dn = [(x, 2 * ry - y) for x, y in up]
    s.poly(up + dn[::-1], fill=ROSE, op=0.16, closed=True)
    s.poly(up, stroke=ROSE, sw=1, op=0.7)
    s.poly(dn, stroke=ROSE, sw=1, op=0.7)
    s.line(t0, ry, tip, ry, STEEL, 2.4 * E)
    data_close(s)
    s.text(tip, ry - e(46) - 8, f"swing ±{SWING:.2f} mm, drawn ×5", 11, ROSE, SANS, 500, "end")
    # the tuning spring
    sx = t0 + 0.72 * L * k
    for i in range(6):
        s.raw(f'<ellipse cx="{sx + i * 2.6 * E:.1f}" cy="{ry}" rx="{1.6 * E:.1f}" ry="{4.2 * E:.1f}" fill="none" '
              f'stroke="#e7e9ee" stroke-width="1.2"/>')
    # the hammer at 8 % of the length
    hx = t0 + 0.08 * L * k
    s.line(hx - e(28), ry + e(64), hx, ry + e(12), "#7b6a60", e(5))
    s.rect(hx - e(6), ry + e(4), e(12), e(9), 3,
           fill=s.lin([(0, mix(ROSE, "#ffffff", 0.3)), (1, mix(ROSE, "#000000", 0.25))]))
    s.text(hx + e(12), ry + e(32), "hammer · 5.1 mm (8 %)", 11, GL_DIM, SANS, 500)
    # the pickup at the tip: the pole's face `gap` away, `offset` off the rest line, its coil
    py = ry - OFFSET * k
    s.rect(tip + GAP * k, py - e(5), e(6), e(10), 1, fill=STEEL)
    s.rect(tip + GAP * k + e(6), py - e(13), e(20), e(26), 3, fill=s.lin([(0, "#c07a4a"), (1, "#6a3a22")]))
    for i in range(7):
        xx = tip + GAP * k + e(8) + i * e(2.6)
        s.line(xx, py - e(12), xx, py + e(12), "#3a1d10", 0.8, op=0.7)
    s.circle(tip + e(6), ry, e(24), stroke=GL_DIM, sw=1, extra=' stroke-dasharray="3 3"')
    s.text(sx + e(7), ry + e(48), "tuning spring", 11, GL_DIM, SANS, 500, "middle")
    s.text(tip + e(6) + 11, ry + max(e(24), SWING * k * 5) + 18, "pickup", 11, GL_DIM, SANS, 500, "end")
    # scale and caption
    s.line(x0, ry + e(96), x0 + 10 * k, ry + e(96), GL_INK, 1.4)
    s.text(x0 + 10 * k + 6, ry + e(96) + 4, "10 mm", 11, GL_DIM, MONO, 500)
    s.text(GX0 + 18, GY0 + 46, f"C4 (261.6 Hz), the key last played: a {L:.0f} mm tine", 11.5, GL_DIM, SANS, 500)
    return tip, ry


DX0, DX1, DCX = 464, 602, 533           # the detail's travel axis (−3 … +3 mm) and its zero
DK = (DX1 - DX0) / 6.0                   # px a mm in the detail (true scale, ×36 the elevation's mm)
CURVE_T, CURVE_B, REST_Y = 104, 182, 280


def detail(s, tip, ry):
    """The pickup seen from the tip, at true scale: the flux law over the tip's travel, the
    swing lit on it; under it the tip, its swing and the pole piece (the handle)."""
    xm = lambda mm: DCX + mm * DK
    yc = lambda v: CURVE_B - v * (CURVE_B - CURVE_T)
    s.line(tip + 6 + 24 * E * 0.7, ry - 24 * E * 0.7, DX0 - 8, CURVE_T - 8, GL_DIM, 0.8, dash="3 3")
    s.line(tip + 6 + 24 * E * 0.7, ry + 24 * E * 0.7, DX0 - 25, GY1 - 8, GL_DIM, 0.8, dash="3 3")
    s.text(DX0, 86, "At the tip, turned ¼", 12, GL_INK, SANS, 600)
    for mm in range(-3, 4):
        x = xm(mm)
        s.line(x, CURVE_T - 4, x, CURVE_B, GL_GRID, 0.8)
        lab = ("+" if mm > 0 else "") + str(mm).replace("-", "−")
        s.text(x, CURVE_B + 16, "mm" if mm == 3 else lab, 11, GL_DIM, MONO if mm != 3 else SANS, 500, "middle")
    s.line(DX0, CURVE_B, DX1, CURVE_B, GL_DIM, 1)
    data_open(s)
    pts = [(xm(-3 + i / 60 * 6), yc(flux(-3 + i / 60 * 6))) for i in range(61)]
    s.poly(pts + [(xm(3), CURVE_B), (xm(-3), CURVE_B)], fill=ROSE, op=0.10, closed=True)
    s.poly(pts, stroke=GL_DIM, sw=1.2)
    lit = [(xm(-SWING + i / 40 * 2 * SWING), yc(flux(-SWING + i / 40 * 2 * SWING))) for i in range(41)]
    s.poly(lit, stroke=ROSE, sw=3.2)
    s.circle(xm(OFFSET), yc(1.0), 3.6, fill=GL_INK)
    data_close(s)
    s.text(DX0 + 2, CURVE_T + 6, "flux", 11, GL_DIM, SANS, 500)
    # the geometry, turned a quarter (the tine comes down, the pole under its end): the tip's
    # end on the rest line, the rod 1.5 mm across, its swing either side; the pole `gap` below
    r_tip = 0.75 * DK
    rod_top = CURVE_B + 32
    s.line(DX0, REST_Y, DX1, REST_Y, GL_GRID, 1, dash="4 3")
    for mm in (-SWING, SWING):
        x = xm(mm)
        s.path(f"M{x - r_tip},{rod_top} L{x - r_tip},{REST_Y - r_tip} A{r_tip},{r_tip} 0 0 0 {x + r_tip},{REST_Y - r_tip} "
               f"L{x + r_tip},{rod_top}", stroke=ROSE, sw=1, op=0.6, extra=' stroke-dasharray="3 3"')
    s.path(f"M{DCX - r_tip},{rod_top} L{DCX - r_tip},{REST_Y - r_tip} A{r_tip},{r_tip} 0 0 0 {DCX + r_tip},{REST_Y - r_tip} "
           f"L{DCX + r_tip},{rod_top} Z", fill=s.lin([(0, "#8a9099"), (0.45, "#f4f6f9"), (1, "#7a8089")], x2=1, y2=0))
    s.line(xm(-SWING), rod_top - 6, xm(SWING), rod_top - 6, ROSE, 1.2)
    for x, d in ((xm(-SWING), 1), (xm(SWING), -1)):
        s.poly([(x + d * 6, rod_top - 8.6), (x, rod_top - 6), (x + d * 6, rod_top - 3.4)], fill=ROSE, closed=True)
    pole_top = REST_Y + GAP * DK
    pw = 2.4 * DK
    s.rect(xm(OFFSET) - pw / 2, pole_top, pw, GY1 - 8 - pole_top, 2,
           fill=s.lin([(0, "#d5d9df"), (1, "#7d838b")], x2=1, y2=0), stroke="#2a2d31", sw=0.8)
    for dx in (-8, 0, 8):
        s.line(xm(OFFSET) + dx, pole_top + 8, xm(OFFSET) + dx, pole_top + 20, "#40454c", 1.4)
    # dimensions: the gap (from the tip's centre line, as the code measures it) and the offset
    gx = xm(OFFSET) - pw / 2 - 10
    s.line(gx, REST_Y, gx, pole_top, GOLD, 1)
    s.line(gx - 4, REST_Y, gx + 4, REST_Y, GOLD, 1)
    s.line(gx - 4, pole_top, gx + 4, pole_top, GOLD, 1)
    s.text(gx - 6, pole_top - 18, "gap", 11, GOLD, SANS, 600, "end")
    s.text(gx - 6, pole_top - 3, "1.60 mm", 12, GL_INK, MONO, 500, "end")
    s.text(gx - 6, pole_top + 13, "offset", 11, GOLD, SANS, 600, "end")
    s.text(gx - 6, pole_top + 28, "+0.60 mm", 12, GL_INK, MONO, 500, "end")
    s.line(DCX, REST_Y + 8, xm(OFFSET), REST_Y + 8, GOLD, 1.2)
    s.line(DCX, REST_Y + 3, DCX, REST_Y + 13, GOLD, 1)
    s.line(xm(OFFSET), REST_Y + 3, xm(OFFSET), pole_top, GOLD, 0.8, dash="2 2")


OX0, OX1 = 618, 722


def made(s):
    """What the pickup makes of one cycle (the swing's sine through the flux law) and its
    harmonics: the bark, computed."""
    s.text(OX0, 86, "What it makes", 12, GL_INK, SANS, 600)
    yt, yb = CURVE_T, CURVE_B
    mid = (yt + yb) / 2
    cyc = out_cycle(96)
    amp = max(abs(v) for v in cyc)
    s.line(OX0, mid, OX1, mid, GL_GRID, 0.8)
    data_open(s)
    sine = [(OX0 + i / 95 * (OX1 - OX0), mid - math.sin(2 * math.pi * i / 95) * (yb - yt) * 0.36) for i in range(96)]
    s.path("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in sine), stroke=GL_DIM, sw=1.1,
           extra=' stroke-dasharray="4 3"')
    outp = [(OX0 + i / 95 * (OX1 - OX0), mid - cyc[i] / amp * (yb - yt) * 0.46) for i in range(96)]
    s.poly(outp, stroke=ROSE, sw=2.2)
    data_close(s)
    s.text(OX0 + 28, yb + 16, "swing", 11, GL_DIM, SANS, 500)
    s.text(OX1, yb + 16, "out", 11, ROSE, SANS, 600, "end")
    # harmonics
    hs = harmonics(5)
    s.text(OX0, 246, "Harmonics", 12, GL_INK, SANS, 600)
    b0, b1 = 262, 334
    for i, h in enumerate(hs):
        x = OX0 + 4 + i * 21
        hgt = max(2.0, (h + 48) / 48 * (b1 - b0))
        data_open(s)
        s.rect(x, b1 - hgt, 13, hgt, 1.5, fill=ROSE if i else GL_INK, op=1.0 if i else 0.85)
        data_close(s)
        s.text(x + 6.5, b1 + 15, str(i + 1), 11, GL_DIM, MONO, 500, "middle")
    s.text(OX0, b1 + 34, f"2nd {hs[1]:+.0f} dB: the bark".replace("-", "−"), 11, ROSE, SANS, 600)


# ------------------------------------------------------------------ dampers and pedal
def dampers(s, x0=744, y0=34, x1=1028, y1=376):
    """The dampers' engagement across the pedal's travel (lamina::engagement), the half-pedal
    zone round the lift point (its handle), the pedal now; under it the pedal at its angle."""
    panel(s, x0, y0, x1 - x0, y1 - y0)
    title(s, x0 + 14, y0 + 22, "Dampers and pedal")
    gx0, gx1, gt, gb = x0 + 22, x1 - 18, y0 + 58, y0 + 158
    s.rect(gx0 - 8, gt - 14, gx1 - gx0 + 16, gb - gt + 34, 5, fill=GL, stroke=GL_EDGE, sw=1)
    xp = lambda p: gx0 + p * (gx1 - gx0)
    ye = lambda e: gb - e * (gb - gt)
    s.rect(xp(LIFT - 0.1), gt - 6, xp(LIFT + 0.1) - xp(LIFT - 0.1), gb - gt + 6, 0, fill=GOLD, op=0.14)
    for e in (0, 1):
        s.line(gx0, ye(e), gx1, ye(e), GL_GRID, 0.8)
    data_open(s)
    pts = [(xp(i / 80), ye(engagement(i / 80))) for i in range(81)]
    s.poly(pts, stroke=ROSE, sw=2.4)
    data_close(s)
    s.line(xp(PEDAL), gt - 6, xp(PEDAL), gb, ROSE, 1.2, dash="3 2")
    s.circle(xp(PEDAL), ye(engagement(PEDAL)), 4.5, fill=GL_INK, stroke=ROSE, sw=1.6)
    s.poly([(xp(LIFT) - 6, gt - 14), (xp(LIFT) + 6, gt - 14), (xp(LIFT), gt - 5)], fill=GOLD, closed=True)
    s.text(gx0, gb + 14, "up", 11, GL_DIM, SANS, 500)
    s.text(gx1, gb + 14, "down", 11, GL_DIM, SANS, 500, "end")
    s.text(gx1 - 4, gt + 10, "dampers on", 11, GL_DIM, SANS, 500, "end")
    # the readings, one row each, word and value
    rows = [("Pedal", "38 %", ACC_T), ("Dampers on", "28 %", LABEL), ("Lift point", "35 %", BRASS)]
    for i, (w_, v, col) in enumerate(rows):
        cx = x0 + 52 + i * 90
        s.text(cx, y0 + 214, w_, 11.5, col, SANS, 600, "middle")
        if w_ == "Lift point":
            vwell(s, cx, y0 + 222, 60, v.split()[0], "%")
        else:
            s.text(cx, y0 + 238, v, 13, INK, MONO, 500, "middle")
    # the sustain pedal from the side: hinged at the heel, the toe at its angle; the travel arc
    hx, hy = x0 + 40, y1 - 26
    L = 196
    a_up, a_dn = math.radians(15), math.radians(1)
    arc_pts = lambda p: (hx + L * math.cos(a_up + (a_dn - a_up) * p), hy - L * math.sin(a_up + (a_dn - a_up) * p))
    s.rect(hx - 18, hy + 4, L + 34, 8, 3, fill=mix(SKIRT, "#ffffff", 0.16))
    pts = [arc_pts(i / 30) for i in range(31)]
    s.poly(pts, stroke=DIM, sw=1.2)
    for p, col in ((LIFT, BRASS), (PEDAL, ACC)):
        x, y = arc_pts(p)
        s.circle(x, y, 3.6, fill=col)
    a = a_up + (a_dn - a_up) * PEDAL
    tx, ty = hx + (L - 8) * math.cos(a), hy - (L - 8) * math.sin(a)
    s.path(f"M{hx},{hy} L{tx},{ty} L{tx + 5 * math.sin(a)},{ty + 11 * math.cos(a)} L{hx},{hy + 11} Z",
           fill=s.lin([(0, "#e2e3e7"), (1, "#7e7f86")]), stroke="#2a2a2e", sw=0.8)
    for k in range(9):
        u = 0.35 + k * 0.07
        s.line(hx + (L - 8) * u * math.cos(a), hy - (L - 8) * u * math.sin(a),
               hx + (L - 8) * u * math.cos(a) + 4 * math.sin(a), hy - (L - 8) * u * math.sin(a) + 9 * math.cos(a),
               "#5b5c62", 1)
    s.circle(hx, hy + 5, 5, fill="#3a3a40", stroke="#c9cbd0", sw=0.8)
    s.text(arc_pts(0)[0] + 8, arc_pts(0)[1] + 4, "up", 11, DIM, SANS, 500)
    s.text(arc_pts(1)[0] + 8, arc_pts(1)[1] + 4, "down", 11, DIM, SANS, 500)


# ------------------------------------------------------------------ the control rail
def rail(s, x0=12, y0=384, x1=1028, y1=556):
    """One lacquered rail as on the instrument: Tine, Preamp, Tremolo, Output, with brass rules
    between them; Drive and Depth the heroes."""
    panel(s, x0, y0, x1 - x0, y1 - y0, r=9)
    s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, 6, 4, fill=BRASS, op=0.55)
    cuts = [290, 580, 870]
    for c in cuts:
        s.line(c, y0 + 18, c, y1 - 14, BRASS, 1, op=0.6)
    top = y0 + 36
    title(s, x0 + 18, y0 + 30, "Tine")
    for cx, (lab, val, unit) in zip((70, 160, 248), (("Hardness", "50", "%"),
                                                          ("Decay at C4", "8.00", "s"),
                                                          ("Bell", "−12.0", "dB"))):
        cell(s, cx, top + 8, lab, 20, val, unit)
    title(s, 306, y0 + 30, "Preamp")
    cell(s, 372, top, "Drive", 28, "25", "%", ww=70)
    cell(s, 458, top + 8, "Bass", 20, "+0.0", "dB")
    cell(s, 530, top + 8, "Treble", 20, "+0.0", "dB")
    title(s, 596, y0 + 30, "Tremolo")
    rocker_v(s, 596, top + 4, 92, 30, ["Auto", "Pan", "Amplitude"], 0)
    cell(s, 740, top + 8, "Rate", 20, "4.80", "Hz")
    cell(s, 822, top, "Depth", 28, "55", "%", ww=70)
    title(s, 886, y0 + 30, "Output")
    cell(s, 922, top + 8, "Dynamics", 20, "40", "dB")
    cell(s, 990, top + 8, "Gain", 20, "+0.2", "dB")


def rocker_v(s, x, y, w, hseg, words, chosen):
    """The tremolo's mode as a vertical three-way rocker: each position a pressed bar."""
    h = hseg * len(words)
    s.rect(x, y, w, h, 5, fill=mix(ROCK, "#000000", 0.25), stroke=PLATE_EDGE, sw=1)
    for i, word in enumerate(words):
        on = i == chosen
        yy = y + i * hseg
        g = ROCK_ON if on else ROCK
        s.rect(x + 2, yy + 2, w - 4, hseg - 4, 4, fill=s.lin([(0, mix(g, "#ffffff", 0.10)), (1, mix(g, "#000000", 0.12))]))
        if on:
            s.circle(x + 12, yy + hseg / 2, 2.8, fill=ACC)
        s.text(x + 22, yy + hseg / 2 + 4.3, word, 11.5, INK if on else DIM, SANS, 600 if on else 500)


# ------------------------------------------------------------------ the frame's bands, in the keyboard's dress
SOURCES = [("VEL", "#5aa0e6"), ("KEY", "#5aa0e6"), ("MW", "#8cc04a"), ("AT", "#8cc04a"), ("PB", "#8cc04a"),
           ("EXPR", "#8cc04a"), ("SUS", "#8cc04a")]
MACROS = [("Bark", "Ladrido"), ("Drive", "Saturación"), ("Tremolo", "Trémolo"), ("Hardness", "Dureza")]


# The sources' colours on Paper, as today's chips wear them (read off the shot): the dark themes'
# are only 1.5–2.8:1 on a white chip.
PAPER_SRC = {"#5aa0e6": "#275bac", "#8cc04a": "#456a1c"}


def src(hue):
    return PAPER_SRC[hue] if THEME == "paper" else hue


def chip_ground():
    return mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.6)


def menu_key(s, x, y):
    """The band's own ••• menu (today's, at its card's corner): three round dots on a small key,
    under the band's name."""
    s.rect(x, y, 26, 14, 4, fill=s.lin([(0, mix(ROCK, "#ffffff", 0.06)), (1, mix(ROCK, "#000000", 0.08))]),
           stroke=PLATE_EDGE, sw=1)
    for i in range(3):
        s.circle(x + 7 + i * 6, y + 7, 1.7, fill=DIM)


def bands(s, y, h=44, split=560):
    panel(s, 12, y, split - 18, h)
    title(s, 24, y + 19, "Macros")
    menu_key(s, 24, y + 25)
    step = (split - 100) / len(MACROS)
    for i, (en, _es) in enumerate(MACROS):
        x = 100 + i * step
        knob(s, x + 20, y + h / 2, 18, 0.0)
        s.text(x + 48, y + h / 2 - 3, en, 11.5, LABEL, SANS, 600)
        s.text(x + 48, y + h / 2 + 13, "0 %", 12, INK, MONO, 500)
    panel(s, split, y, W - 12 - split, h)
    title(s, split + 12, y + 19, "Modulation")
    menu_key(s, split + 12, y + 25)
    cx = split + 110
    cw = (W - 18 - cx) / len(SOURCES)  # the seven in one row: no hole; 20 px tall (the two rows were 16)
    for i, (name, hue) in enumerate(SOURCES):
        x, yy = cx + i * cw, y + (h - 20) / 2
        s.rect(x, yy, cw - 6, 20, 3, fill=mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.6),
               stroke=PLATE_EDGE, sw=0.8)
        s.rect(x + 4, yy + 4, 2.4, 12, 1, fill=src(hue))
        s.text(x + 11, yy + 14, name, 11, INK, COND, 600, track=0.02)

def _lum(c):
    c = c.lstrip("#")
    ch = [int(c[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    ch = [v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4 for v in ch]
    return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2]


def ink_on(bg, dark):
    """White or the given dark ink, whichever reads better on bg (the lit key's C label)."""
    def cr(a, b):
        la, lb = sorted((_lum(a), _lum(b)), reverse=True)
        return (la + 0.05) / (lb + 0.05)
    return "#ffffff" if cr("#ffffff", bg) >= cr(dark, bg) else dark


LIT_KEY_LABEL_GROUND = 0.12  # the lit key's gradient where its C label sits (mix of ACC toward white)


def keyboard(s, y, h, lit=(60,), lo=36, n_white=36, x0=12, x1=1028):
    """The docked keyboard as the instrument's: lacquer cheeks, the red felt strip, the keys."""
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(CASE, "#000000", 0.3) if THEME != "paper" else "#d6c3cb")
    s.rect(x0 + 4, y + 2, x1 - x0 - 8, 4, 1, fill=FELT)
    ky, kh = y + 6, h - 8
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        x = x0 + 4 + i * wk
        oc, d = divmod(i, 7)
        k = lo + oc * 12 + whites[d]
        on = k in lit
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
               if not on else s.lin([(0, mix(ACC, "#ffffff", 0.4)), (1, ACC)]))
    for i in range(n_white - 1):
        oc, d = divmod(i, 7)
        if d in (2, 6):
            continue
        k = lo + oc * 12 + whites[d] + 1
        x = x0 + 4 + (i + 1) * wk - wk * 0.3
        s.rect(x, ky, wk * 0.6, kh * 0.6, 1.5, fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.18)), (1, KEY_B)])
               if k not in lit else ACC)
    for i in range(0, n_white, 7):
        s.text(x0 + 4 + i * wk + 4, ky + kh - 4, f"C{(lo + i // 7 * 12) // 12 - 1}", 11,
               ink_on(mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "#3a2430") if lo + i // 7 * 12 in lit else "#5b4a50", SANS, 500)


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    glass(s, GX0, GY0, GX1, GY1)
    s.text(GX0 + 18, GY0 + 24, "Tine, tone bar and pickup", 12.5, GL_INK, SANS, 600, track=0.04)
    rocker(s, GX1 - 150, GY0 + 9, 134, 24, ["Tine", "Reed"], 0)
    tip, ry = elevation(s)
    detail(s, tip, ry)
    made(s)
    dampers(s)
    rail(s)
    bands(s, 562)
    keyboard(s, 612, 40, lit=(60,))
    return s


# ------------------------------------------------------------------ B
def option_b():
    """«Riel»: the control rail as the hero — six big skirted knobs on a brass nameplate — with
    a slim pickup strip above it and the rest in a row of small knobs."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    glass(s, 12, 34, 1028, 196)
    s.text(30, 58, "Pickup", 12.5, GL_INK, SANS, 600)
    rocker(s, 878, 43, 134, 24, ["Tine", "Reed"], 0)
    xm = lambda mm: 520 + mm * 150
    data_open(s)
    pts = [(xm(-3 + i / 60 * 6), 180 - flux(-3 + i / 60 * 6) * 100) for i in range(61)]
    s.poly(pts, stroke=GL_DIM, sw=1.2)
    s.poly([(xm(-SWING + i / 30 * 2 * SWING), 180 - flux(-SWING + i / 30 * 2 * SWING) * 100) for i in range(31)],
           stroke=ROSE, sw=3)
    data_close(s)
    s.text(30, 78, "gap 1.60 mm · offset +0.60 mm · swinging ±1.60 mm", 11.5, GL_DIM, SANS, 500)
    panel(s, 12, 204, 1016, 352, r=10)
    s.rect(30, 220, 980, 34, 4, fill=s.lin([(0, mix(BRASS, "#ffffff", 0.3)), (1, mix(BRASS, "#000000", 0.25))]))
    s.text(520, 243, "L A M I N A", 15, "#3a2410", SANS, 600, "middle")
    for i, (lab, val, unit) in enumerate((("Hardness", "50", "%"), ("Drive", "25", "%"),
                                             ("Bass", "+0.0", "dB"), ("Treble", "+0.0", "dB"),
                                             ("Rate", "4.80", "Hz"), ("Depth", "55", "%"))):
        cell(s, 100 + i * 164, 268, lab, 38, val, unit)
    for i, (lab, val, unit) in enumerate((("Decay at C4", "8.00", "s"), ("Bell", "−12.0", "dB"),
                                             ("Dynamics", "40", "dB"), ("Gain", "+0.2", "dB"))):
        cell(s, 100 + i * 120, 420, lab, 20, val, unit)
    rocker(s, 600, 452, 260, 26, ["Auto", "Pan", "Amplitude"], 0)
    s.text(600, 440, "Tremolo", 11.5, LABEL, SANS, 600)
    bands(s, 562)
    keyboard(s, 612, 40, lit=(60,))
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast4.py."""
    return [
        ("C label on the lit key", ink_on(mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "#3a2430"), mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "text"),
        ("modulation ring on rail", MOD, PLATE, "ui"),
        *((f"source {n} on its chip", src(c), chip_ground(), "ui") for n, c in SOURCES),
        ("menu dots on their key", DIM, ROCK, "ui"),
        ("C label on a white key", "#5b4a50", KEY_W, "text"),
        ("label on rail", LABEL, PLATE, "text"), ("dim on rail", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("rose words on rail", ACC_T, PLATE, "text"), ("brass words on rail", BRASS, PLATE, "text"),
        ("value arc on rail", ACC, PLATE, "ui"), ("knob lip on rail", RIM, PLATE, "ui"),
        ("rocker word on", INK, ROCK_ON, "text"), ("rocker word off", DIM, ROCK, "text"),
        ("glass words", GL_INK, GL, "text"), ("glass dim words", GL_DIM, GL, "text"),
        ("rose on glass", ROSE, GL, "text"), ("brass on glass", GOLD, GL, "text"),
        ("flux curve on glass", GL_DIM, GL, "ui"), ("swing lit on glass", ROSE, GL, "ui"),
        ("tine on glass", STEEL, GL, "ui"), ("grid on glass", GL_GRID, GL, "decor"),
        ("track on rail", TRACK, PLATE, "decor"), ("rail edge", PLATE_EDGE, CASE, "decor"),
        ("label on case", LABEL, CASE, "text"),
    ] + ([("glass dim words at the bloom", GL_DIM, mix(GL, ROSE, NIGHT_BLOOM), "text"),
          ("rose on the bloom", ROSE, mix(GL, ROSE, NIGHT_BLOOM), "text")] if THEME == "night" else [])


TEXT = dict(
    hoy_es="Pantallas grandes con poco dentro: la curva de la pastilla ocupa media ventana con su geometría "
           "pequeña debajo, la púa y la barra tonal en una franja casi vacía, el pedal como una barra; abajo tres "
           "tarjetas genéricas de perillas pequeñas.",
    piel_es="Se conserva: un teclado de los 70 — laca burdeos, rosa y el latón de las barras tonales, perillas de "
            "faldón, balancines, púas y pastilla tras el cristal, la insignia del nombre; el fieltro rojo sobre las "
            "teclas.",
    A_es="Un solo cristal que se lee de izquierda a derecha como viaja el sonido: la púa de la tecla tocada a escala "
         "(la pinza, la barra tonal de latón, el muelle de afinación, el martillo en su punto de golpe, la "
         "oscilación), luego la pastilla vista desde la punta, a escala real (el recorrido de la punta, la pieza "
         "polar a «distancia» mm y desplazada «desplazamiento» mm — el tirador — y sobre ella la ley del flujo con "
         "la oscilación encendida), y lo que la pastilla hace de un ciclo con sus armónicos: el «ladrido», "
         "calculado. Al lado, apagadores y pedal: cuánto apoyan los apagadores a lo largo del recorrido del pedal "
         "(la zona de medio pedal alrededor del punto de alzado, su tirador) sobre un pedal dibujado en su ángulo. "
         "Abajo, un solo riel lacado como el del instrumento: Púa, Preamplificador, Trémolo (su modo un balancín de "
         "tres posiciones), Salida; Saturación y Profundidad protagonistas.",
    B_es="«Riel»: el riel de controles como protagonista — seis perillas grandes bajo una placa de latón — con una "
         "franja fina de la pastilla encima; sin dibujo de la púa ni del pedal.",
    why_es="A enseña por qué suena así — dónde golpea el martillo, cuánto se separa la punta del imán y qué "
           "armónicos nacen de ahí — y deja cada control junto a lo que mueve; B tiene perillas grandes pero dice "
           "poco y pierde el pedal.",
    fault_en="large displays with little in them: the pickup curve fills half the window over a small geometry, "
             "the tine in a mostly empty strip, the pedal as a bar; three generic cards of small knobs",
    A_en="«Tine and pickup»: one glass read left to right as the sound travels — the tine for the key played, to "
         "scale (clamp, brass tone bar, tuning spring, the hammer at its strike point, the swing), then the pickup "
         "seen from the tip at true scale (the tip's travel, the pole piece gap mm below and offset mm across — the "
         "handle — and over it the flux law with the swing lit), then what the pickup makes of one cycle and its "
         "harmonics: the bark, computed; beside it the dampers' engagement across the pedal's travel (the "
         "half-pedal zone round the lift point, its handle) over a sustain pedal drawn at its angle; under them one "
         "lacquered rail as on the instrument: Tine, Preamp, Tremolo (its mode a three-way rocker), Output; Drive "
         "and Depth the heroes",
    B_en="«Rail»: the control rail as the hero — six big knobs under a brass nameplate — with a slim pickup strip "
         "above; no tine and no pedal",
    why_en="A shows why it sounds as it does — where the hammer lands, how far the tip sits from the magnet and the "
           "harmonics that come of it — with every control beside what it moves; B has big knobs but says little "
           "and loses the pedal",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the glass with the tine to scale, the pickup from the tip and what it makes; the "
                  "dampers' curve and the pedal; one rail; the bands in the keyboard's dress"],
         still=["the detail drew the tip end-on beside an elevation seen from the side", "labels on the swing",
                "macro knobs 34 px", "the offset's words ran into the harmonics' caption"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the detail redrawn as the same rod turned ¼: it comes down from the elevation's tip, its "
                  "ghosts at ±1.6 mm and the swing arrow, the pole piece (with grips, the handle) at the gap below",
                  "«pickup» and «tuning spring» moved off the swing; «clamp» dropped (it met the hammer's stick)",
                  "macro knobs r17 → r18 (36 px visible)", "gap and offset words moved left of the pole; «mm» "
                  "sits at the +3 tick instead of crowding +2"],
         still=["Night was Slate with a darker case — no light of its own",
                "the lit C4's label was a dark ink on the rose key — ~2:1 on Paper, and not in the pairs"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Night: the glass lit from within — a rose bloom behind the drawing (at most 10 %) and a rose "
                  "hairline inside its edge; the glass's words checked on the bloom",
                  "the lit key's C label picks white or a dark ink by contrast; lit and white key labels added to "
                  "the pairs — 71 pairs green in three themes"],
         still=["the glass's top-left keeps air between the caption and the tone bar: the elevation is centred "
                "in the glass and lines up with the detail's callout, so it stays",
                "the sources are 4 + 3 chips with one empty slot — the real count"]),
    dict(n=4, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["self-review to withdraw the 10s: inventory against views/inst/epiano.rs and epiano_pickup.rs "
                  "(engine, gap/offset as the pole's handle, hardness, decay, bell, the pedal with its lift point, "
                  "drive/bass/treble, tremolo mode/rate/depth, dynamics, gain; 4 Macros, 7 sources, the keyboard) "
                  "— complete; displays recomputed from the DSP laws (flux, 64 mm tine at C4, clamped shape, "
                  "engagement 28 % at pedal 38 % and lift 35 %, H2 −3 dB / H3 −8 dB); measure2 in three themes: "
                  "covered 0, smallest text 11, 14 knobs (macros 36, small 40, heroes 56), densest 36 (keyboard) / "
                  "27 without it; Spanish fits («Alzado» as the short form of «Punto de alzado»)"],
         still=["nothing measurable open; L stays 4 for the two judged points above — 9.6, not 10"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["(coordinator's review) the elevation drawn 1.25× (5.5 px a mm): clamp, tone bar, tine, spring, "
                  "hammer and pickup now fill the glass's left half; the caption and the 10 mm bar moved to suit; "
                  "the close-up narrowed to 464–602 (23 px a mm, still to scale) and the dashed circle still leads "
                  "into it; «pickup» moved under its coil, clear of the swing (measure2 had caught it)",
                  "the seven sources in one row, 20 px tall — no hole"],
         still=["nothing I know to change: judged at 100 % in three themes, measure2 clean"]),
    dict(n=6, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the review missed it (the coordinator, 2026-12-21): today's Macros and Modulation cards each "
                  "have a ••• menu in their heading and neither board drew it, though pass 4 called the inventory "
                  "complete; both are back as three round dots on a small key under each band's name (the name "
                  "raised to make room), on A in the three themes and on B; the dots are a contrast pair"],
         still=["found comparing with today's shot, not fixed (this pass was the menus only): the knobs' violet "
                "modulation rings (Hardness, Drive, Depth) are not drawn",
                "pass 5's larger tine left the close-up's lower dashed lead line crossing «pickup» and «+0.60 mm» "
                "(measure2 counts labels over data, not a line over a label); pass 5 had judged only Slate's glass "
                "and the chips, not the whole board in three themes; so its 10 is withdrawn"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the modulation rings back (coordinator, 2026-12-21), today's violet at today's extents: Hardness, "
                  "Drive, Depth (≥ 5.7:1 on the rail)",
                  "every knob at its real turn and default from inst/epiano.rs: Decay, Rate, Dynamics and Gain pointed "
                  "wrong; the kit's default notches back",
                  "the close-up's lower lead line clear of «pickup» and «+0.60 mm»; «swing» moved off the axis's «mm»",
                  "the sources' colours on Paper are today's darker ones: ours were 1.5–2.8:1 on the white chips and "
                  "were not in the pairs; now they are",
                  "B: the pickup's readout moved off the curve that ran through it",
                  "two of today's readouts were missing and are back: 261.6 Hz beside C4, and the swing's ±1.60 mm"],
         still=["nothing I know to change: both full boards read at 100 % in three themes and every label at 2×"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (12, 34, 380, 376), "Slate: la púa a escala"),
                     ("slate", (370, 34, 736, 376), "Slate: la pastilla y lo que hace"),
                     ("paper", (744, 34, 1028, 376), "Paper: apagadores y pedal"),
                     ("night", (12, 384, 600, 610), "Night: el riel")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
