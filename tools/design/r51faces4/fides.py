"""Fides (the resonator instrument, 1040 × 680) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/fides.rs FIDES, ADR 0150): a luthier's bench — rosewood
(Material::Wood), copper for the strings and the struck bars (accent 8°), teal for what rings
(accent2 176°), the instrument drawn on a plan's paper (Display::Paper: light in every theme,
a step dimmer at night), capped knobs (KnobShape::Cap), pills (SwitchShape::Pill), engraved
section names (Plate::Engraved), rules.

A «Plano» (pick): the plan is the unit. The chosen resonator drawn large on the paper as an
    elevation (Marimba: the undercut bar on its node cords, the tube under it, A driving B), the
    exciter at its strike point as a handle with a dimension line (exc.pos), the microphone at
    its own (a.listen); under it the partials as a mirrored ladder on one log axis — up, how
    loud each is struck and heard (|shape(pos)·shape(listen)|, the code's `ladder`) with the
    mallet's contact spectrum over it; down, how long each rings (T60 = decay · ratio^−p,
    p = 3(1 − material)², fides_voice::material_p). The exciters, resonators and bodies are
    drawn templates (pictograms with their words), not text segments. Contact and Decay the
    two heroes. The frame's bands (macros, modulation, keyboard) in the bench's dress.
B «Escalera»: the partials over time as the hero — each a copper line falling at its own
    T60 on a log-ratio ladder — with the settings in three columns at its right.
"""
import math

from common4 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "fides"
NAME_ES = "Fides (resonadores)"
DIRS = {"A": "«Plano»", "B": "«Escalera»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(CASE="#261c18", CASE_HI="#30241e", GRAIN="#4a3328", PLATE="#362923", PLATE_EDGE="#100a08",
                  LABEL="#f2e2d6", DIM="#d2b8a9", INK="#fff5ee", ACC="#ec9689", ACC_T="#f3a596", TEAL="#64d8d0",
                  WELL="#140d0b", WELL_EDGE="#000000", SKIRT="#1c1411", RIM="#a98473", TRACK="#5a4035",
                  SCALE="#c9ab9b", TILE="#2b201b", TILE_ON="#4a2d25", TILE_INK="#e6cfc1", SHADE=0.45,
                  PAPER="#f2ede1", PAPER_EDGE="#8d7a6c", KEY_W="#efe8dc", KEY_B="#1b1412", SLIP="#4a2a1f"),
    "paper": dict(CASE="#e6dcd4", CASE_HI="#efe7e1", GRAIN="#d4c3b7", PLATE="#f1e9e3", PLATE_EDGE="#b59c8c",
                  LABEL="#3a2118", DIM="#6a4c40", INK="#22120c", ACC="#842415", ACC_T="#842415", TEAL="#1c6e69",
                  WELL="#fdf9f6", WELL_EDGE="#a88f80", SKIRT="#3a2b25", RIM="#3a2b25", TRACK="#d6c1b4",
                  SCALE="#5e4337", TILE="#e9ded6", TILE_ON="#f6e0d9", TILE_INK="#4a2c20", SHADE=0.14,
                  PAPER="#f7f3ea", PAPER_EDGE="#a8968a", KEY_W="#fbf8f3", KEY_B="#2a1f1b", SLIP="#c9b2a5"),
    "night": dict(CASE="#140d0b", CASE_HI="#1c130f", GRAIN="#2e1f18", PLATE="#1f1612", PLATE_EDGE="#000000",
                  LABEL="#ead6c9", DIM="#c3a797", INK="#fbefe7", ACC="#ec9689", ACC_T="#f3a596", TEAL="#64d8d0",
                  WELL="#0b0706", WELL_EDGE="#000000", SKIRT="#140e0c", RIM="#94715f", TRACK="#46312a",
                  SCALE="#bb9c8b", TILE="#1a120f", TILE_ON="#3a221c", TILE_INK="#dcc3b4", SHADE=0.55,
                  PAPER="#e3dccd", PAPER_EDGE="#6e5e52", KEY_W="#d9d2c6", KEY_B="#120d0b", SLIP="#3a2118"),
}
# On the plan's paper (the same in every theme): a pencil ink, a dimmer one, the plan's blue
# grid, copper and teal deep enough to stand 3:1 (marks) and 4.5:1 (words) on the paper.
P_INK, P_DIM, P_GRID, P_GRID2 = "#33241d", "#5e4b40", "#d3dde6", "#b8c8d6"
P_COPPER, P_TEAL, P_WOOD = "#9a3a1c", "#0d6660", "#c99a6b"
THEME = "slate"


# Modulation's violet as today's rings show it (read off the shots); the plan's paper is light in
# every theme, so it takes the light theme's.
MODS = {"slate": "#ae91e2", "paper": "#7750c7", "night": "#ae90e2"}
MOD, P_MOD = MODS["slate"], MODS["paper"]


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])
    global MOD
    MOD = MODS[theme]


use("slate")

# The unit's state on the boards (today's shot): the Marimba preset — Mallet (contact 2.0 ms,
# velocity tone 60 %, strike noise 6 %, tone open, level 0 dB), struck at 40 %, velocity 80 %,
# noise 0 %, MPE slide 50 %; resonator A the marimba bar (decay 1.40 s, material 35 %,
# inharmonicity 0, listen 50 %, 8 modes), B the closed tube driven by A (serial); no body
# (mix 60 %, size 100 %, ring 100 %); release 60 s, width 50 %, gain −17 dB; a C4.
POS, LISTEN, DECAY, MATERIAL, CONTACT_MS, F0 = 0.40, 0.50, 1.40, 0.35, 2.0, 261.6
MARIMBA = [1.0, 3.99, 9.2, 15.3, 22.9, 31.8, 42.1, 53.7]
BETA = [4.7300407, 7.8532046, 10.9956078, 14.1371655, 17.2787596]


def beta_free(n):
    return BETA[n] if n < len(BETA) else (2 * n + 3) * math.pi / 2


def beam_free(k, x):
    """fides_tables::beam_free — a free–free beam's mode k at x ∈ [0, ½] from an end."""
    b = beta_free(k)
    bx = b * min(max(x, 0.0), 0.5)
    if b < 26.0:
        s = (math.cosh(b) - math.cos(b)) / (math.sinh(b) - math.sin(b))
        return math.cosh(bx) + math.cos(bx) - s * (math.sinh(bx) + math.sin(bx))
    return math.cos(bx) - math.sin(bx) + math.exp(-bx)


def ladder():
    """The code's `ladder` for the marimba: (ratio, |shape(pos)·shape(listen)| / peak), the
    contact's spectrum there (a half-sine pulse of CONTACT_MS), and each partial's T60."""
    w = [abs(0.5 * beam_free(k, POS) * 0.5 * beam_free(k, LISTEN)) for k in range(len(MARIMBA))]
    peak = max(w)
    p = 3.0 * (1.0 - MATERIAL) ** 2
    out = []
    for k, r in enumerate(MARIMBA):
        out.append(dict(r=r, w=w[k] / peak, strike=contact(r * F0), t60=DECAY * r ** -p))
    return out


def contact(f, tau=CONTACT_MS * 1e-3):
    """The envelope of a smooth force pulse's spectrum (the power-law spring's pulse is a
    rounded half-sine: flat below 1/2τ, falling 12 dB an octave above it), 1 at DC."""
    u = 2 * f * tau
    return 1.0 / (1.0 + 0.7 * u * u)


def db(v):
    return 20 * math.log10(max(v, 1e-9))


# ------------------------------------------------------------------ parts
def case(s):
    """Rosewood (Material::Wood): a dark ground with long, faint grain streaks."""
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))
    import random
    rnd = random.Random(41)
    op = 0.35 if THEME != "paper" else 0.55
    for _ in range(46):
        y = rnd.uniform(HEAD, H - FOOT)
        amp, ph, ln = rnd.uniform(1, 5), rnd.uniform(0, 6), rnd.uniform(160, 420)
        pts = [(x, y + amp * math.sin(x / ln * 6.28 + ph)) for x in range(0, W + 20, 20)]
        s.poly(pts, stroke=GRAIN, sw=rnd.uniform(0.5, 1.6), op=round(rnd.uniform(0.25, op), 2))


def panel(s, x, y, w, h, r=7):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def title(s, x, y, w, text, size=12.5):
    """An engraved section name (Plate::Engraved, Case::AsIs) and the bench's rule to the end."""
    s.text(x, y + 1, text, size, "#000000" if THEME != "paper" else "#ffffff", SANS, 600, track=0.06,
           op=0.45 if THEME != "paper" else 0.8)
    s.text(x, y, text, size, LABEL, SANS, 600, track=0.06)
    tx = x + tw(text, size, SANS, 600, 0.06) + 10
    s.line(tx, y - 4, x + w, y - 4, ACC, 1, op=0.55)


def turn(v, lo, hi, log=False):
    """Where a value stands on its knob's travel (the parameter's own range and taper)."""
    return math.log(v / lo) / math.log(hi / lo) if log else (v - lo) / (hi - lo)


# Every knob at its real turn and default (cantus-core inst/fides.rs, the Marimba preset); the third is
# where today's modulation ring reaches (measured on the 200 % shot).
T = {"Contact": (turn(2.0, 0.05, 20, True), turn(0.6, 0.05, 20, True), turn(2.0, 0.05, 20, True) - 0.35),
     "Velocity tone": (0.6, 0.5), "Strike noise": (0.06, 0.0), "Tone": (1.0, 1.0),
     "Level": (turn(0, -24, 12), turn(0, -24, 12)), "Velocity": (0.8, 0.7), "Noise": (0.0, 0.0),
     "MPE slide": (0.5, 0.5), "Position": (turn(0.40, 0.01, 0.5), turn(0.13, 0.01, 0.5), 1.0),
     "Listen": (1.0, turn(0.37, 0.01, 0.5)),
     "Decay": (turn(1.4, 0.02, 60, True), turn(4.0, 0.02, 60, True), turn(1.4, 0.02, 60, True) + 0.30),
     "Material": (0.35, 0.45), "Inharmonicity": (0.5, 0.5), "Body mix": (0.6, 0.6, 1.0), "Size": (0.5, 0.5),
     "Ring": (0.5, 0.5), "Release": (1.0, turn(0.4, 0.02, 60, True)), "Width": (0.5, 0.4),
     "Gain": (turn(-17, -48, 12), turn(0, -48, 12))}


def knob(s, cx, cy, r, v, default=0.0, bipolar=False, ends=None, mod=None):
    """A capped knob (KnobShape::Cap): a dark knurled skirt with a lit rim that stands off the
    plate, a silver cap and its pointer; the value a copper arc on a track; `ends` prints the
    scale's two ends under the arc."""
    s.path(arc(cx, cy, r + 4.5, A0, A1), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    d0 = 0.5 if bipolar else default
    if abs(v - d0) > 1e-3:
        s.path(arc(cx, cy, r + 4.5, ang(min(v, d0)), ang(max(v, d0))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    notch = 0.5 if bipolar else default
    if 0.01 < notch < 0.99:  # the default's notch outside the track, as the kit's knob marks it
        a = ang(notch)
        s.line(*pt(cx, cy, r + 7, a), *pt(cx, cy, r + 9, a), DIM, 1.5, cap="butt")
    if mod is not None:  # the modulation ring (kit/knob.rs paint_rings): from the value to where it reaches
        s.path(arc(cx, cy, r + 9, ang(min(v, mod)), ang(max(v, mod))), stroke=MOD, sw=2)
    if ends:  # the scale's two words beside the arc's ends, clear of the well under it
        s.text(cx - r - 7, cy + r + 4, ends[0], 11, SCALE, SANS, 500, "end")
        s.text(cx + r + 7, cy + r + 4, ends[1], 11, SCALE, SANS, 500, "start")
    s.circle(cx, cy + 1, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.35))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.16), 0.7, op=0.8)
    cr = r * 0.6
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.5)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#f6f3ef"), (0.55, "#b1aaa3"), (1, "#6c645d")], cx=0.38, cy=0.3, r=0.85))
    s.circle(cx, cy, cr, fill="none", stroke="#ffffff", sw=0.6, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.2, a)
    x1, y1 = pt(cx, cy, r - 2.5, a)
    s.line(x0, y0, x1, y1, "#16100d", max(1.8, r * 0.09))
    x2, y2 = pt(cx, cy, r - 2.5, a)
    s.circle(x2, y2, 1.6, fill=ACC)


def vwell(s, cx, y, w, value, unit, size=12, h=20):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.3, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.3, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.3, value, size, INK, MONO, 500, "middle")


def cell(s, cx, top, label, r, value, unit, ww=None, ends=None, gap=9):
    """Label over the knob, the value in its well under it."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.02)
    cy = top + 20 + r + 5
    knob(s, cx, cy, r, *T[label][:2], ends=ends, mod=T[label][2] if len(T[label]) > 2 else None)
    vwell(s, cx, cy + r + gap, ww or max(60, tw(value + " " + unit, 12, MONO, 500) + 16), value, unit)
    return cy


def tile(s, x, y, w, h, word, on, draw):
    """A pill switch holding a template: the drawing over its word; the chosen one copper."""
    fill = TILE_ON if on else TILE
    s.rect(x, y, w, h, 7, fill=s.lin([(0, mix(fill, "#ffffff", 0.06)), (1, mix(fill, "#000000", 0.08))]),
           stroke=ACC if on else PLATE_EDGE, sw=1.4 if on else 1)
    ink = ACC_T if on else TILE_INK
    draw(s, x + w / 2, y + (h - 16) / 2 + 1.5, ink)
    s.text(x + w / 2, y + h - 5, word, 11, INK if on else TILE_INK, SANS, 600 if on else 500, "middle")


# ------------------------------------------------------------------ templates (pictograms)
# Each draws in a box about 36 × 18 centred on (cx, cy), in strokes the kit's brush paints.
def p_pluck(s, cx, cy, ink):
    s.line(cx - 18, cy + 4, cx + 18, cy + 4, ink, 1.3)
    s.path(f"M{cx - 4},{cy - 9} C{cx - 6},{cy - 1} {cx + 4},{cy + 3} {cx + 7},{cy - 4} "
           f"C{cx + 6},{cy - 9} {cx + 1},{cy - 11} {cx - 4},{cy - 9} Z", fill=ink, op=0.85)


def p_pick(s, cx, cy, ink):
    s.line(cx - 18, cy + 4, cx + 18, cy + 4, ink, 1.3)
    s.path(f"M{cx - 7},{cy - 10} Q{cx},{cy - 13} {cx + 7},{cy - 10} Q{cx + 4},{cy - 1} {cx},{cy + 3} "
           f"Q{cx - 4},{cy - 1} {cx - 7},{cy - 10} Z", fill=ink, op=0.85)


def p_bow(s, cx, cy, ink):
    s.line(cx - 18, cy + 6, cx + 18, cy + 6, ink, 1.3)
    s.path(f"M{cx - 18},{cy - 6} Q{cx},{cy - 11} {cx + 18},{cy - 6}", stroke=ink, sw=1.6)
    s.line(cx - 17, cy - 3, cx + 17, cy - 3, ink, 1)
    s.line(cx - 18, cy - 6, cx - 17, cy - 3, ink, 1.2)


def p_mallet(s, cx, cy, ink):
    s.line(cx - 16, cy + 6, cx + 16, cy + 6, ink, 2.6)
    s.line(cx - 2, cy - 1, cx + 13, cy - 11, ink, 1.4)
    s.circle(cx - 4, cy + 0.5, 4.2, fill=ink)


def p_noise(s, cx, cy, ink):
    import random
    rnd = random.Random(3)
    for _ in range(26):
        s.circle(cx + rnd.uniform(-17, 17), cy + rnd.uniform(-9, 7), rnd.uniform(0.7, 1.4), fill=ink)


def p_input(s, cx, cy, ink):
    s.rect(cx - 16, cy - 4, 14, 8, 2, fill=ink)
    s.line(cx - 2, cy, cx + 10, cy, ink, 2.2)
    s.circle(cx + 12, cy, 2, fill=ink)
    s.path(f"M{cx - 16},{cy} Q{cx - 22},{cy} {cx - 22},{cy + 7}", stroke=ink, sw=1.4)


def p_string(s, cx, cy, ink):
    s.rect(cx - 18, cy - 6, 3, 12, 1, fill=ink)
    s.rect(cx + 15, cy - 6, 3, 12, 1, fill=ink)
    s.line(cx - 15, cy - 2, cx + 15, cy - 2, ink, 1.3)


def p_bar(s, cx, cy, ink):
    s.rect(cx - 18, cy - 5, 36, 8, 1.5, stroke=ink, sw=1.3)
    for f in (0.224, 0.776):
        s.circle(cx - 18 + 36 * f, cy - 1, 1.3, fill=ink)


def p_marimba(s, cx, cy, ink):
    s.path(f"M{cx - 18},{cy - 5} L{cx + 18},{cy - 5} L{cx + 18},{cy + 4} L{cx + 10},{cy + 4} "
           f"Q{cx},{cy - 2} {cx - 10},{cy + 4} L{cx - 18},{cy + 4} Z", stroke=ink, sw=1.3)


def p_tine(s, cx, cy, ink):
    s.rect(cx - 18, cy - 7, 7, 13, 1, fill=ink)
    s.line(cx - 11, cy - 1, cx + 18, cy - 1, ink, 1.6)
    s.path(f"M{cx - 11},{cy - 1} Q{cx + 4},{cy - 2} {cx + 17},{cy - 6}", stroke=ink, sw=0.9, op=0.6)


def p_plate(s, cx, cy, ink):
    s.rect(cx - 15, cy - 7, 30, 14, 1, stroke=ink, sw=1.3)
    s.line(cx - 5, cy - 7, cx - 5, cy + 7, ink, 0.8, op=0.7)
    s.line(cx + 5, cy - 7, cx + 5, cy + 7, ink, 0.8, op=0.7)
    s.line(cx - 15, cy, cx + 15, cy, ink, 0.8, op=0.7)


def p_membrane(s, cx, cy, ink):
    s.raw(f'<ellipse cx="{cx}" cy="{cy}" rx="16" ry="6" fill="none" stroke="{ink}" stroke-width="1.3"/>')
    s.raw(f'<ellipse cx="{cx}" cy="{cy}" rx="8" ry="3" fill="none" stroke="{ink}" stroke-width="0.8" opacity="0.7"/>')


def p_drumhead(s, cx, cy, ink):
    s.raw(f'<ellipse cx="{cx}" cy="{cy - 4}" rx="15" ry="4.5" fill="none" stroke="{ink}" stroke-width="1.3"/>')
    s.path(f"M{cx - 15},{cy - 4} Q{cx - 12},{cy + 8} {cx},{cy + 8} Q{cx + 12},{cy + 8} {cx + 15},{cy - 4}",
           stroke=ink, sw=1.3)


def p_tube(s, cx, cy, ink):
    s.rect(cx - 17, cy - 5, 34, 10, 2, stroke=ink, sw=1.3)
    s.rect(cx + 13, cy - 5, 4, 10, 1, fill=ink)


def p_pipe(s, cx, cy, ink):
    s.line(cx - 17, cy - 5, cx + 17, cy - 5, ink, 1.3)
    s.line(cx - 17, cy + 5, cx + 17, cy + 5, ink, 1.3)
    s.raw(f'<ellipse cx="{cx - 17}" cy="{cy}" rx="2" ry="5" fill="none" stroke="{ink}" stroke-width="1.1"/>')
    s.raw(f'<ellipse cx="{cx + 17}" cy="{cy}" rx="2" ry="5" fill="none" stroke="{ink}" stroke-width="1.1"/>')


def p_bell(s, cx, cy, ink):
    s.path(f"M{cx - 3},{cy - 9} Q{cx - 8},{cy - 8} {cx - 8},{cy - 1} Q{cx - 9},{cy + 4} {cx - 13},{cy + 6} "
           f"L{cx + 13},{cy + 6} Q{cx + 9},{cy + 4} {cx + 8},{cy - 1} Q{cx + 8},{cy - 8} {cx + 3},{cy - 9} Z",
           stroke=ink, sw=1.3)


def p_glass(s, cx, cy, ink):
    s.path(f"M{cx - 7},{cy - 9} Q{cx - 7},{cy + 1} {cx},{cy + 1} Q{cx + 7},{cy + 1} {cx + 7},{cy - 9}",
           stroke=ink, sw=1.3)
    s.line(cx, cy + 1, cx, cy + 6, ink, 1.2)
    s.line(cx - 5, cy + 7, cx + 5, cy + 7, ink, 1.3)


def p_pan(s, cx, cy, ink):
    s.path(f"M{cx - 17},{cy - 4} Q{cx},{cy + 9} {cx + 17},{cy - 4}", stroke=ink, sw=1.3)
    s.line(cx - 17, cy - 4, cx + 17, cy - 4, ink, 1.1)
    for dx in (-8, 0, 8):
        s.raw(f'<ellipse cx="{cx + dx}" cy="{cy - 1}" rx="3" ry="1.4" fill="none" stroke="{ink}" stroke-width="0.9"/>')


def p_none(s, cx, cy, ink):
    s.circle(cx, cy, 7, stroke=ink, sw=1.3)
    s.line(cx - 5, cy + 5, cx + 5, cy - 5, ink, 1.3)


def p_guitar(s, cx, cy, ink):
    s.path(f"M{cx - 14},{cy} Q{cx - 14},{cy - 8} {cx - 7},{cy - 8} Q{cx - 3},{cy - 8} {cx - 1},{cy - 5} "
           f"Q{cx + 2},{cy - 7} {cx + 7},{cy - 6} Q{cx + 12},{cy - 5} {cx + 12},{cy} Q{cx + 12},{cy + 5} "
           f"{cx + 7},{cy + 6} Q{cx + 2},{cy + 7} {cx - 1},{cy + 5} Q{cx - 3},{cy + 8} {cx - 7},{cy + 8} "
           f"Q{cx - 14},{cy + 8} {cx - 14},{cy} Z", stroke=ink, sw=1.3)
    s.circle(cx - 3, cy, 2.4, stroke=ink, sw=1)
    s.line(cx + 12, cy, cx + 20, cy, ink, 1.6)


def p_violin(s, cx, cy, ink, k=1.0, kh=None):
    w, h = 11 * k, 8 * (kh or k)
    s.path(f"M{cx - w},{cy} Q{cx - w},{cy - h} {cx - w * 0.45},{cy - h} Q{cx - w * 0.1},{cy - h * 0.45} "
           f"{cx + w * 0.1},{cy - h * 0.45} Q{cx + w * 0.45},{cy - h} {cx + w},{cy - h * 0.7} "
           f"Q{cx + w * 1.1},{cy} {cx + w},{cy + h * 0.7} Q{cx + w * 0.45},{cy + h} {cx + w * 0.1},{cy + h * 0.45} "
           f"Q{cx - w * 0.1},{cy + h * 0.45} {cx - w * 0.45},{cy + h} Q{cx - w},{cy + h} {cx - w},{cy} Z",
           stroke=ink, sw=1.3)
    s.line(cx + w, cy, cx + w + 7 * k, cy, ink, 1.5)


def p_cello(s, cx, cy, ink):
    p_violin(s, cx - 3, cy + 0.5, ink, 1.35, 1.08)  # longer, not taller: it stays inside its tile


def p_harp(s, cx, cy, ink):
    s.path(f"M{cx - 12},{cy + 8} L{cx - 12},{cy - 9} Q{cx},{cy - 10} {cx + 12},{cy + 4} L{cx - 12},{cy + 8}",
           stroke=ink, sw=1.3)
    for i in range(1, 5):
        x = cx - 12 + i * 4.5
        s.line(x, cy - 9 + i * 2.6, x, cy + 7 - i * 0.6, ink, 0.8, op=0.8)


def p_box(s, cx, cy, ink):
    s.rect(cx - 13, cy - 7, 26, 14, 1.5, stroke=ink, sw=1.3)
    s.circle(cx, cy, 3.2, stroke=ink, sw=1.1)


def p_shell(s, cx, cy, ink):
    s.path(f"M{cx - 14},{cy - 4} Q{cx - 13},{cy + 9} {cx},{cy + 9} Q{cx + 13},{cy + 9} {cx + 14},{cy - 4} Z",
           stroke=ink, sw=1.3)
    s.path(f"M{cx - 9},{cy - 4} Q{cx},{cy + 4} {cx + 9},{cy - 4}", stroke=ink, sw=0.8, op=0.7)


EXCITERS = [("Pluck", p_pluck), ("Pick", p_pick), ("Bow", p_bow), ("Mallet", p_mallet), ("Noise", p_noise),
            ("Input", p_input)]
RESONATORS = [("String", p_string), ("Bar", p_bar), ("Marimba bar", p_marimba), ("Tine", p_tine), ("Plate", p_plate),
              ("Membrane", p_membrane), ("Drumhead", p_drumhead), ("Tube", p_tube), ("Pipe", p_pipe),
              ("Bell", p_bell), ("Glass", p_glass), ("Pan", p_pan)]
BODIES = [("None", p_none), ("Guitar", p_guitar), ("Violin", p_violin), ("Cello", p_cello), ("Harp", p_harp),
          ("Box", p_box), ("Shell", p_shell)]
# Their Spanish words (crates/cantus-ui/locales/areas/fides.es.txt), measured against the tiles.
ES = {"Pluck": "Pulsar", "Pick": "Púa", "Bow": "Arco", "Mallet": "Baqueta", "Noise": "Ruido", "Input": "Entrada",
      "String": "Cuerda", "Bar": "Barra", "Marimba bar": "Marimba", "Tine": "Lengüeta", "Plate": "Placa",
      "Membrane": "Membrana", "Drumhead": "Parche", "Tube": "Tubo", "Pipe": "Caño", "Bell": "Campana",
      "Glass": "Cristal", "Pan": "Steel pan", "None": "Ninguno", "Guitar": "Guitarra", "Violin": "Violín",
      "Cello": "Chelo", "Harp": "Arpa", "Box": "Caja", "Shell": "Casco"}


# ------------------------------------------------------------------ the frame's bands, in the bench's dress
SOURCES = [("ENV1", "#c9d34a"), ("LFO1", "#b07ce8"), ("VEL", "#5aa0e6"), ("KEY", "#5aa0e6"), ("RND", "#5aa0e6"),
           ("BEND", "#d777c4"), ("PRESS", "#d777c4"), ("SLIDE", "#d777c4"), ("MW", "#8cc04a"), ("AT", "#8cc04a"),
           ("PB", "#8cc04a"), ("EXPR", "#8cc04a"), ("SUS", "#8cc04a")]
MACROS = [("Hardness", "Dureza"), ("Decay", "Caída"), ("Body", "Cuerpo"), ("Position", "Posición")]


# The sources' colours on Paper, as today's chips wear them (read off the shot): the dark themes'
# are only 1.5–2.8:1 on a white chip.
PAPER_SRC = {"#c9d34a": "#747c00", "#b07ce8": "#6a40c4", "#5aa0e6": "#275bac", "#d777c4": "#a83390", "#8cc04a": "#456a1c"}


def src(hue):
    return PAPER_SRC[hue] if THEME == "paper" else hue


def chip_ground():
    return mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.6)


def menu_key(s, x, y):
    """The band's own ••• menu (today's, at its card's corner): three round dots on a small key,
    under the band's name."""
    s.rect(x, y, 26, 14, 4, fill=s.lin([(0, mix(TILE, "#ffffff", 0.06)), (1, mix(TILE, "#000000", 0.08))]),
           stroke=PLATE_EDGE, sw=1)
    for i in range(3):
        s.circle(x + 7 + i * 6, y + 7, 1.7, fill=TILE_INK)


def bands(s, y, macros=MACROS, sources=SOURCES, split=548, h=48):
    """The frame's macro and modulation bands (one row) in the unit's dress: the four macros as
    capped knobs with their names beside; the sources as chips with their family's lamp."""
    panel(s, 12, y, split - 18, h)
    s.text(24, y + 19, "Macros", 12.5, LABEL, SANS, 600, track=0.06)
    menu_key(s, 24, y + 25)
    step = (split - 100) / len(macros)
    for i, (en, _es) in enumerate(macros):
        x = 104 + i * step
        knob(s, x + 20, y + h / 2, 18, 0.0)
        s.text(x + 48, y + h / 2 - 3, en, 11.5, LABEL, SANS, 600)
        s.text(x + 48, y + h / 2 + 13, "0 %", 12, INK, MONO, 500)
    x0 = split
    panel(s, x0, y, W - 12 - x0, h)
    s.text(x0 + 12, y + 19, "Modulation", 12.5, LABEL, SANS, 600, track=0.06)
    menu_key(s, x0 + 12, y + 25)
    cx, cy = x0 + 106, y + 6
    per = (len(sources) + 1) // 2
    cw = (W - 24 - cx) / per
    for i, (name, hue) in enumerate(sources):
        r, c = divmod(i, per)
        x, yy = cx + c * cw, cy + r * 19
        s.rect(x, yy, cw - 5, 17, 3, fill=mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.6),
               stroke=PLATE_EDGE, sw=0.8)
        s.rect(x + 3, yy + 3, 2.4, 11, 1, fill=src(hue))
        s.text(x + 10, yy + 12.6, name, 11, INK, COND, 600, track=0.02)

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


def keyboard(s, y, h, lit=(60,), lo=36, n_white=36, x0=12, x1=1028, slip=None):
    """The docked keyboard: a key slip in the unit's wood, ivory whites, the keys sounding lit."""
    s.rect(x0, y, x1 - x0, h, 5, fill=slip or SLIP)
    ky, kh = y + 6, h - 8
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    note = lo
    xs = {}
    for i in range(n_white):
        x = x0 + 4 + i * wk
        oc, d = divmod(i, 7)
        k = lo + oc * 12 + whites[d]
        xs[k] = x
        on = k in lit
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
               if not on else s.lin([(0, mix(ACC, "#ffffff", 0.45)), (1, ACC)]))
    for i in range(n_white - 1):
        oc, d = divmod(i, 7)
        if d in (2, 6):
            continue
        k = lo + oc * 12 + whites[d] + 1
        x = x0 + 4 + (i + 1) * wk - wk * 0.3
        on = k in lit
        s.rect(x, ky, wk * 0.6, kh * 0.6, 1.5, fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.18)), (1, KEY_B)])
               if not on else ACC)
    for i in range(0, n_white, 7):
        s.text(x0 + 4 + i * wk + 4, ky + kh - 4, f"C{(lo + i // 7 * 12) // 12 - 1}", 11,
               ink_on(mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "#33241d") if lo + i // 7 * 12 in lit else "#5b4a40", SANS, 500)
    return xs


# ------------------------------------------------------------------ the plan (the hero)
PX0, PY0, PX1, PY1 = 12, 34, 560, 346          # the paper sheet
BX0, BX1, BY, BH = 66, 506, 106, 22            # the bar: ends, top, thickness
LX0, LX1, LAX = 92, 546, 284                   # the ladder: x of ×0.8 … ×64, the mirror axis


def bar_x(u):
    return BX0 + (BX1 - BX0) * u


def lad_x(r):
    return LX0 + (math.log(r) - math.log(0.8)) / (math.log(64) - math.log(0.8)) * (LX1 - LX0)


def paper(s, x0, y0, x1, y1):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, 4, fill="#000", op=SHADE)
    s.rect(x0, y0, x1 - x0, y1 - y0, 4, fill=PAPER, stroke=PAPER_EDGE, sw=1)
    for x in range(int(x0) + 8, int(x1), 12):
        s.line(x, y0 + 1, x, y1 - 1, P_GRID if (x - x0 - 8) % 60 else P_GRID2, 0.6)
    for y in range(int(y0) + 8, int(y1), 12):
        s.line(x0 + 1, y, x1 - 1, y, P_GRID if (y - y0 - 8) % 60 else P_GRID2, 0.6)
    if THEME == "night":  # the bench lamp's pool on the plan: the paper warms toward its middle
        s.rect(x0, y0, x1 - x0, y1 - y0, 4, fill=s.rad([(0, "#fff3d6", 0.38), (0.7, "#fff3d6", 0.08),
                                                       (1, "#fff3d6", 0)], cx=0.42, cy=0.38, r=0.7))


def dim_line(s, x0, x1, y, ink, label, value, side_up=True):
    """A plan's dimension line: arrows at both ends, the word and value over its middle."""
    s.line(x0, y, x1, y, ink, 1)
    for x, d in ((x0, 1), (x1, -1)):
        s.poly([(x + d * 6, y - 2.6), (x, y), (x + d * 6, y + 2.6)], fill=ink, closed=True)
    mx = (x0 + x1) / 2
    lw = tw(label, 11.5, SANS, 600)
    vw = tw(value, 12, MONO, 500)
    x = mx - (lw + 6 + vw) / 2
    s.text(x, y - 5, label, 11.5, ink, SANS, 600)
    s.rect(x + lw + 2, y - 18, vw + 9, 15, 2.5, fill="#fffdf8", stroke=P_DIM, sw=0.8)
    s.text(x + lw + 6.5, y - 6.5, value, 12, P_INK, MONO, 500)


def mallet(s, x, y, ink):
    """The mallet at its strike point (the handle that moves exc.pos): yarn head, rattan stick."""
    s.line(x + 4, y - 6, x + 44, y - 56, "#8a6a4a", 3)
    s.line(x + 4, y - 6, x + 44, y - 56, "#c8a77f", 1.2, op=0.8)
    s.circle(x, y, 9, fill=s.rad([(0, mix(ink, "#ffffff", 0.35)), (1, ink)], cx=0.4, cy=0.35))
    s.circle(x, y, 9, stroke="#3a1a10", sw=0.8, op=0.6)
    # the handle's grip marks
    s.line(x - 13, y, x - 17, y, P_COPPER, 1.4)
    s.line(x + 13, y, x + 17, y, P_COPPER, 1.4)


def plan(s):
    paper(s, PX0, PY0, PX1, PY1)
    # the two dimension lines: where it is struck (copper, from the left end), where it is
    # heard (teal, from the right end: ½ reads the same from either)
    xs, xm = bar_x(POS), bar_x(LISTEN)
    s.line(BX0, BY - 4, BX0, 82, P_DIM, 0.8)
    s.line(BX1, BY - 4, BX1, 66, P_DIM, 0.8)
    s.line(xm, BY - 14, xm, 66, P_TEAL, 0.8, dash="2 2")
    dim_line(s, BX0, xs - 10, 88, P_COPPER, "Position", "40 %")
    dim_line(s, xm, BX1, 72, P_TEAL, "Listen", "50 %")
    # Position's modulation ring, laid along its own line: from the strike to where it reaches (50 %)
    s.line(xs, 88, xm, 88, P_COPPER, 1, op=0.45)
    s.line(xs, 84, bar_x(0.50), 84, P_MOD, 2, cap="butt")
    # the bar (A): the marimba's undercut, its node holes, its first mode faint along it
    top, bot = BY, BY + BH
    a, b = bar_x(0.3), bar_x(0.7)
    s.path(f"M{BX0},{top} L{BX1},{top} L{BX1},{bot} L{b},{bot} Q{(a + b) / 2},{bot - 16} {a},{bot} L{BX0},{bot} Z",
           fill=s.lin([(0, "#d9b48c"), (1, P_WOOD)]), stroke=P_INK, sw=1.2)
    for i in range(1, 9):
        y = top + 2 + i * 2.2
        s.line(BX0 + 4, y, BX1 - 4, y + (i % 3 - 1) * 0.6, "#a87a52", 0.5, op=0.5)
    for u in (0.224, 0.776):
        x = bar_x(u)
        s.circle(x, top + 7, 2.8, fill=PAPER, stroke=P_INK, sw=1)
        s.line(x, bot + 2, x, bot + 12, P_DIM, 0.9)
    s.text(bar_x(0.224), bot + 24, "node", 11, P_DIM, SANS, 500, "middle")
    s.text(bar_x(0.776), bot + 24, "node", 11, P_DIM, SANS, 500, "middle")
    data_open(s)
    pts = [(bar_x(u / 60), top + BH / 2 - 9 * beam_free(0, min(u / 60, 1 - u / 60)) / 2.0) for u in range(61)]
    s.poly(pts, stroke=P_TEAL, sw=1.1, op=0.85)
    data_close(s)
    # the tube (B) under the bar's middle, closed at its foot; A drives it
    tx = bar_x(0.5)
    s.rect(tx - 20, bot + 8, 40, 52, 3, fill=s.lin([(0, "#e9e2d4"), (0.5, "#fbf8f1"), (1, "#cfc6b6")], x2=1, y2=0),
           stroke=P_INK, sw=1.2)
    s.rect(tx - 20, bot + 54, 40, 6, 2, fill=P_INK)
    s.poly([(tx, bot + 1), (tx, bot + 7)], stroke=P_DIM, sw=1)
    # letters A and B, and what they are
    s.circle(BX0 + 14, top + BH / 2, 8, fill=PAPER, stroke=P_INK, sw=1)
    s.text(BX0 + 14, top + BH / 2 + 4, "A", 11, P_INK, SANS, 600, "middle")
    s.circle(tx, bot + 32, 8, fill=PAPER, stroke=P_INK, sw=1)
    s.text(tx, bot + 36, "B", 11, P_INK, SANS, 600, "middle")
    s.text(BX0 + 4, bot + 44, "A  Marimba bar · 8 partials", 12, P_INK, SANS, 500)
    s.text(BX0 + 4, bot + 60, "B  Tube, closed · A drives it", 12, P_INK, SANS, 500)
    s.text(BX1, bot + 44, "C4 · 261.6 Hz", 12, P_INK, MONO, 500, "end")
    # the microphone at its point, the mallet at its own
    s.circle(xm, top - 8, 5, fill=P_TEAL)
    s.line(xm - 9, top - 8, xm - 13, top - 8, P_TEAL, 1.4)
    s.line(xm + 9, top - 8, xm + 13, top - 8, P_TEAL, 1.4)
    s.rect(xm - 1, top - 3, 2, 3, 0, fill=P_TEAL)
    mallet(s, xs, top - 9, "#c4563c")


UP_TOP, DB_LO = 218, -54.0


def legend(s, x, y):
    """The ladder's key in one row: each mark beside its word."""
    items = [("fill", "this mallet"), ("outline", "a hard strike"), ("dash", "its contact"),
             ("x", "a node at the mic"), ("teal", "rings for")]
    for kind, word in items:
        if kind == "fill":
            s.rect(x, y - 9, 7, 10, 1, fill=P_COPPER)
        elif kind == "outline":
            s.rect(x, y - 9, 7, 10, 1, fill="none", stroke=P_COPPER, sw=1)
        elif kind == "dash":
            s.line(x - 2, y - 4, x + 12, y - 4, P_COPPER, 1.3, dash="5 3")
            x += 6
        elif kind == "x":
            s.line(x, y - 8, x + 6, y - 2, P_DIM, 1.1)
            s.line(x, y - 2, x + 6, y - 8, P_DIM, 1.1)
        else:
            s.rect(x, y - 9, 6, 10, 1, fill=P_TEAL)
        s.text(x + 11, y, word, 11, P_TEAL if kind == "teal" else P_INK, SANS, 500)
        x += 11 + tw(word, 11, SANS, 500) + 14     # the upper lane's top (0 dB) and its floor
DN_PX = 14.0                   # px per decade of T60 below the mirror, from 0.01 s


def db_y(v):
    return LAX - (min(v, 3.0) - DB_LO) / (0 - DB_LO) * (LAX - UP_TOP)


def ladder_view(s):
    """The partials on one log axis: up, how loud each is struck and heard; down, how long it
    rings. Outline: what the strike point and the mic allow; filled: what is heard once the
    mallet's contact has filtered it; dashed: the contact's spectrum."""
    ps = ladder()
    ref = contact(F0)
    # gutter scales
    for v in (0, -24, -48):
        y = db_y(v)
        s.line(LX0 - 6, y, LX1, y, P_GRID2, 0.7, dash="3 3")
        s.text(LX0 - 10, y + 4, f"{v:+d} dB".replace("+0", "0").replace("-", "−"), 11, P_DIM, MONO, 500, "end")
    for t, lab in ((0.1, "0.1 s"), (1.0, "1 s")):
        y = LAX + 2 + math.log10(t / 0.01) * DN_PX
        gx = lad_x(3.99) + 4 if lab == "0.1 s" else lad_x(1.0) + 5  # the line breaks round the label on it
        gw = tw("0.24 s" if lab == "0.1 s" else "1.4 s", 11, MONO, 500) + 8
        s.line(LX0 - 6, y, gx, y, P_GRID2, 0.7, dash="3 3")
        s.line(gx + gw, y, LX1, y, P_GRID2, 0.7, dash="3 3")
        s.text(LX0 - 10, y + 4, lab, 11, P_DIM, MONO, 500, "end")
    s.line(LX0 - 6, LAX, LX1, LAX, P_INK, 1.1)
    for r, lab in ((1, "×1"), (2, "×2"), (4, "×4"), (8, "×8"), (16, "×16"), (32, "×32"), (64, "×64")):
        x = lad_x(r)
        s.line(x, LAX + 38, x, LAX + 42, P_DIM, 1)
        s.text(x, PY1 - 8, lab, 11, P_DIM, MONO, 500, "middle")
    legend(s, LX0 - 40, UP_TOP - 15)
    data_open(s)
    pts = []
    for i in range(181):
        r = 0.8 * (80.0) ** (i / 180)
        v = db(contact(r * F0) / ref)
        if v >= DB_LO:
            pts.append((lad_x(r), db_y(v)))
        else:
            break
    d = "M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts)
    s.path(d, stroke=P_COPPER, sw=1.3, op=0.95, extra=' stroke-dasharray="5 3"')
    for p in ps:
        x = lad_x(p["r"])
        allow = db(p["w"] / ps[0]["w"])
        heard = allow + db(p["strike"] / ref)
        if allow > DB_LO:
            s.rect(x - 4, db_y(allow), 8, LAX - db_y(allow), 1, fill="none", stroke=P_COPPER, sw=1)
            if heard > DB_LO:
                s.rect(x - 4, db_y(heard), 8, LAX - db_y(heard), 1, fill=P_COPPER)
        else:
            s.line(x - 3, LAX - 6, x + 3, LAX - 12, P_DIM, 1.1)
            s.line(x - 3, LAX - 12, x + 3, LAX - 6, P_DIM, 1.1)
        dn = max(1.0, math.log10(max(p["t60"], 0.0101) / 0.01) * DN_PX)
        s.rect(x - 3, LAX + 2, 6, dn, 1, fill=P_TEAL)
    data_close(s)
    s.text(lad_x(1.0) + 8, LAX + 2 + math.log10(1.4 / 0.01) * DN_PX - 1, "1.4 s", 11, P_TEAL, MONO, 500)
    s.text(lad_x(3.99) + 7, LAX + 2 + math.log10(0.2423 / 0.01) * DN_PX - 1, "0.24 s", 11, P_TEAL, MONO, 500)


# ------------------------------------------------------------------ A
def exciter(s, x0=568, y0=34, x1=1028, y1=346):
    """The exciter: its six kinds as drawn templates; Contact the hero (how hard it lands),
    the strike's tone beside it; level, velocity, noise and MPE under it."""
    panel(s, x0, y0, x1 - x0, y1 - y0)
    title(s, x0 + 14, y0 + 22, x1 - x0 - 28, "Exciter")
    tw_ = (x1 - x0 - 28 - 5 * 4) / 6
    for i, (word, fn) in enumerate(EXCITERS):
        tile(s, x0 + 14 + i * (tw_ + 4), y0 + 32, tw_, 46, word, word == "Mallet", fn)
    hx = x0 + 78
    cell(s, hx, y0 + 90, "Contact", 30, "2.0", "ms", ww=74, ends=("hard", "soft"))
    cols = [x0 + 196, x0 + 296, x0 + 396]
    for cx, (lab, val, unit) in zip(cols, (("Velocity tone", "60", "%"),
                                                ("Strike noise", "6", "%"),
                                                ("Tone", "20.0", "kHz"))):
        cell(s, cx, y0 + 96, lab, 19, val, unit)
    for cx, (lab, val, unit) in zip([hx] + cols, (("Level", "+0.0", "dB"),
                                                       ("Velocity", "80", "%"),
                                                       ("Noise", "0", "%"),
                                                       ("MPE slide", "50", "%"))):
        cell(s, cx, y0 + 206, lab, 19, val, unit)


def resonator(s, x0=12, y0=354, x1=560, y1=556):
    """Resonator A: the twelve kinds as templates (three a row), Decay the hero, Material and
    Inharmonicity; Listen is the mic on the plan."""
    panel(s, x0, y0, x1 - x0, y1 - y0)
    title(s, x0 + 14, y0 + 22, x1 - x0 - 28, "Resonator")
    tw_, th = 76, 35
    for i, (word, fn) in enumerate(RESONATORS):
        r, c = divmod(i, 3)
        tile(s, x0 + 14 + c * (tw_ + 4), y0 + 32 + r * (th + 4), tw_, th, word, word == "Marimba bar", fn)
    kx = x0 + 14 + 3 * (tw_ + 4) + 8
    cell(s, kx + 50, y0 + 40, "Decay", 32, "1.40", "s", ww=76)
    cell(s, kx + 150, y0 + 52, "Material", 19, "35", "%", ends=("wood", "metal"))
    cell(s, kx + 238, y0 + 52, "Inharmonicity", 19, "0", "%")


def lamp(s, xr, y, on, word):
    """The section's on/off switch in its heading: a pill with a lamp and its word, right-aligned at
    xr; lit copper when on. Returns its left edge (the heading's rule stops short of it)."""
    w = 26 + tw(word, 11, SANS, 600)
    x = xr - w
    fill = TILE_ON if on else TILE
    s.rect(x, y, w, 18, 9, fill=s.lin([(0, mix(fill, "#ffffff", 0.06)), (1, mix(fill, "#000000", 0.08))]),
           stroke=ACC if on else PLATE_EDGE, sw=1.2 if on else 1)
    if on:
        s.circle(x + 10, y + 9, 5, fill=ACC, op=0.25)
    s.circle(x + 10, y + 9, 3.2, fill=ACC if on else mix(TILE, "#000000", 0.35),
             stroke=ACC if on else TILE_INK, sw=0.9)
    s.text(x + 19, y + 13, word, 11, INK if on else TILE_INK, SANS, 600)
    return x


BODY_ON = False  # the Marimba preset plays without a body (BodyKind::None)


def body(s, x0=568, y0=354, x1=848, y1=556):
    """The body: off is its lamp in the heading (today's «None» tile), so the six bodies sit in a
    clean 3 × 2 grid; Body mix, Size and Ring under them."""
    panel(s, x0, y0, x1 - x0, y1 - y0)
    lx = lamp(s, x1 - 14, y0 + 8, BODY_ON, "On" if BODY_ON else "Off")
    title(s, x0 + 14, y0 + 22, lx - 10 - (x0 + 14), "Body")
    tw_, th = (x1 - x0 - 28 - 8) / 3, 35
    for i, (word, fn) in enumerate(BODIES[1:]):
        r, c = divmod(i, 3)
        tile(s, x0 + 14 + c * (tw_ + 4), y0 + 30 + r * (th + 4), tw_, th, word, BODY_ON and word == "Guitar", fn)
    for i, (lab, val, unit) in enumerate((("Body mix", "60", "%"), ("Size", "100", "%"),
                                                ("Ring", "100", "%"))):
        cell(s, x0 + 56 + i * 84, y0 + 106, lab, 19, val, unit, ww=60, gap=6)


def output(s, x0=856, y0=354, x1=1028, y1=556):
    """The output as three rows, each knob with its word and value beside it."""
    panel(s, x0, y0, x1 - x0, y1 - y0)
    title(s, x0 + 14, y0 + 22, x1 - x0 - 28, "Output")
    for i, (lab, val, unit) in enumerate((("Release", "60.00", "s"), ("Width", "50", "%"),
                                                ("Gain", "−17.0", "dB"))):
        cy = y0 + 62 + i * 52
        knob(s, x0 + 38, cy, 19, *T[lab])
        s.text(x0 + 72, cy - 5, lab, 11.5, LABEL, SANS, 600)
        w_ = tw(val + " " + unit, 12, MONO, 500) + 14
        vwell(s, x0 + 72 + w_ / 2, cy + 1, w_, val, unit)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    plan(s)
    ladder_view(s)
    exciter(s)
    resonator(s)
    body(s)
    output(s)
    bands(s, 562, h=44)
    keyboard(s, 612, 40, lit=(60,))
    return s


# ------------------------------------------------------------------ B
def option_b():
    """«Escalera»: each partial a copper line from the strike, as loud as it is heard and as
    long as it rings, on a log-ratio ladder; the settings in three columns at its right."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    x0, y0, x1, y1 = 12, 34, 620, 556
    paper(s, x0, y0, x1, y1)
    s.text(x0 + 18, y0 + 24, "Marimba bar, struck at 40 % with a 2.0 ms mallet — C4", 12.5, P_INK, SANS, 600)
    gx0, gx1, gy0, gy1 = x0 + 64, x1 - 20, y0 + 48, y1 - 40
    ry = lambda r: gy1 - (math.log(r) - math.log(0.8)) / (math.log(64) - math.log(0.8)) * (gy1 - gy0)
    tx = lambda t: gx0 + t / 1.6 * (gx1 - gx0)
    for r in (1, 2, 4, 8, 16, 32, 64):
        s.line(gx0, ry(r), gx1, ry(r), P_GRID2, 0.7, dash="3 3")
        s.text(gx0 - 8, ry(r) + 4, f"×{r}", 11, P_DIM, MONO, 500, "end")
    for t in (0, 0.4, 0.8, 1.2, 1.6):
        s.text(tx(t), gy1 + 18, f"{t:.1f} s", 11, P_DIM, MONO, 500, "middle")
    ref = contact(F0)
    data_open(s)
    for p in ladder():
        lvl = p["w"] / ladder()[0]["w"] * p["strike"] / ref
        if lvl < 1e-4:
            continue
        a = max(0.15, min(1, (db(lvl) + 60) / 60))
        y = ry(p["r"])
        n = 40
        for i in range(n):
            t0, t1 = i / n * min(1.6, p["t60"]), (i + 1) / n * min(1.6, p["t60"])
            s.line(tx(t0), y, tx(t1), y, P_COPPER, 1 + 5 * a * (1 - i / n), op=round(a * (1 - i / n) + 0.05, 2))
    data_close(s)
    xr = 632
    panel(s, xr, 34, W - 12 - xr, 522)
    title(s, xr + 14, 56, W - 40 - xr, "Exciter")
    for i, (word, _) in enumerate(EXCITERS):
        r, c = divmod(i, 3)
        tile(s, xr + 14 + c * 126, 66 + r * 32, 122, 28, word, word == "Mallet", lambda *a: None)
    title(s, xr + 14, 152, W - 40 - xr, "Resonator")
    for i, (word, _) in enumerate(RESONATORS):
        r, c = divmod(i, 3)
        tile(s, xr + 14 + c * 126, 162 + r * 30, 122, 26, word, word == "Marimba bar", lambda *a: None)
    title(s, xr + 14, 300, W - 40 - xr, "Sound")
    for i, (lab, val, unit) in enumerate((("Contact", "2.0", "ms"), ("Decay", "1.40", "s"),
                                             ("Material", "35", "%"), ("Position", "40", "%"))):
        cell(s, xr + 52 + i * 94, 312, lab, 20, val, unit)
    for i, (lab, val, unit) in enumerate((("Listen", "50", "%"), ("Body mix", "60", "%"),
                                             ("Release", "60.00", "s"), ("Gain", "−17.0", "dB"))):
        cell(s, xr + 52 + i * 94, 432, lab, 20, val, unit)
    bands(s, 562, h=44)
    keyboard(s, 612, 40, lit=(60,))
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast4.py."""
    return [
        ("C label on the lit key", ink_on(mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "#33241d"), mix(ACC, "#ffffff", LIT_KEY_LABEL_GROUND), "text"),
        ("modulation ring on plate", MOD, PLATE, "ui"), ("Position's ring on paper", P_MOD, PAPER, "ui"),
        *((f"source {n} on its chip", src(c), chip_ground(), "ui") for n, c in SOURCES),
        ("menu dots on their key", TILE_INK, TILE, "ui"),
        ("C label on a white key", "#5b4a40", KEY_W, "text"),
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("copper words on plate", ACC_T, PLATE, "text"), ("knob scale words", SCALE, PLATE, "text"),
        ("value arc on plate", ACC, PLATE, "ui"), ("knob rim on plate", RIM, PLATE, "ui"),
        ("tile word", TILE_INK, TILE, "text"), ("chosen tile word", INK, TILE_ON, "text"),
        ("chosen tile drawing", ACC_T, TILE_ON, "ui"), ("tile drawing", TILE_INK, TILE, "ui"),
        ("chosen tile edge", ACC, PLATE, "ui"),
        ("pencil on paper", P_INK, PAPER, "text"), ("dim pencil on paper", P_DIM, PAPER, "text"),
        ("copper words on paper", P_COPPER, PAPER, "text"), ("teal words on paper", P_TEAL, PAPER, "text"),
        ("copper stems on paper", P_COPPER, PAPER, "ui"), ("teal bars on paper", P_TEAL, PAPER, "ui"),
        ("grid on paper", P_GRID2, PAPER, "decor"), ("track on plate", TRACK, PLATE, "decor"),
        ("chip word", INK, mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.6), "text"),
        ("key names", "#5b4a40", KEY_W, "text"), ("label on case", LABEL, CASE, "text"),
    ]


TEXT = dict(
    hoy_es="Papel de plano y barras correctas, pero el dibujo es pequeño y las barras de parciales engañan (los altos "
           "parecen fuertes aunque la baqueta blanda los apaga); el resto son tarjetas genéricas: doce resonadores y "
           "siete cuerpos como texto en segmentos, perillas pequeñas iguales, nada protagonista.",
    piel_es="Se conserva: el banco del luthier — palisandro con su veta, cobre para cuerdas y barras, turquesa para lo "
            "que suena, el instrumento dibujado en papel de plano, perillas con tapa plateada, píldoras, nombres "
            "grabados y filetes.",
    A_es="El plano es la unidad: el resonador elegido dibujado en grande como alzado (la barra de marimba con su "
         "rebaje y sus nodos, el tubo debajo, A excitando a B); la baqueta en su punto de golpe es un tirador con su "
         "cota (Posición) y el micrófono en el suyo (Escucha). Debajo, los parciales en espejo sobre un solo eje: "
         "arriba cuánto suena cada uno (lo que permiten el punto de golpe y el micro, y lo que deja pasar el contacto "
         "de la baqueta, su espectro en trazos); abajo cuánto dura (T60, que el Material inclina). Excitadores, "
         "resonadores y cuerpos como plantillas dibujadas con su nombre, no texto; «Ninguno» pasa a ser la lámpara del Cuerpo en su cabecera, y los seis cuerpos quedan en una rejilla de 3 × 2. Contacto y Caída protagonistas. "
         "Las bandas del marco (macros, modulación, teclado) vestidas de banco.",
    B_es="«Escalera»: cada parcial una línea de cobre que nace en el golpe, tan gruesa como suena y tan larga como "
         "dura, sobre una escala logarítmica; los ajustes en tres columnas a la derecha.",
    why_es="A enseña por qué suena así — dónde se golpea, dónde se escucha, qué apaga la baqueta y cuánto dura cada "
           "parcial — y cada control queda junto a lo que mueve; B es bonita pero con una marimba casi vacía (la "
           "baqueta blanda apaga los altos) y deja fuera la mitad de los controles.",
    fault_en="paper and bars fine but the drawing is small and the partial bars mislead (the highs look loud though "
             "the soft mallet kills them); generic cards: twelve resonators and seven bodies as text segments, equal "
             "small knobs, nothing leads",
    A_en="«Plan»: the chosen resonator drawn large on the plan paper as an elevation (the undercut marimba bar on its "
         "nodes, the tube under it, A driving B); the mallet at its strike point is a handle with its dimension line "
         "(Position), the mic at its own (Listen); under it the partials mirrored on one log axis — up, how loud "
         "each is struck and heard (what the strike point and mic allow, outlined; what the mallet's contact lets "
         "through, filled; its spectrum dashed), down, how long each rings (T60 = decay · ratio^−p, which Material "
         "tilts); exciters, resonators and bodies as drawn templates with their words («None» becomes the Body's lamp in its heading, the six bodies a 3 × 2 grid); Contact and Decay the heroes; "
         "the frame's bands (macros, modulation, keyboard) in the bench's dress",
    B_en="«Ladder»: each partial a copper line from the strike, as thick as it is heard and as long as it rings, on "
         "a log-ratio ladder; the settings in three columns at its right",
    why_en="A shows why it sounds as it does — where it is struck and heard, what the mallet takes away, how long "
           "each partial rings — with every control beside what it moves; B is handsome but nearly empty for a "
           "marimba (the soft mallet removes the highs) and leaves half the controls out",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the plan with the bar, tube, mallet and mic, the mirrored ladder, the exciter card "
                  "with its templates, the resonator, body and output cards, the bands"],
         still=["the cards overflowed (Inharmonicity cut, Gain over Release's well)", "body templates touched their "
                "words", "the ladder's captions sat on its stems"]),
    dict(n=2, lenses=(4, 5, 5, 4, 4), score=8.8,
         changed=["re-laid the body: the paper 12–560, the exciter card beside it, one row of resonator, body and "
                  "output below; the output as rows (knob, label, well) so Gain no longer meets Release",
                  "a legend row under the plan so no caption sits on a stem; the contact drawn as its smooth "
                  "envelope 1/(1+0.7u²), dashed, instead of a lobed half-sine",
                  "Material and Contact carry their scale ends (wood/metal, hard/soft); template icons centred "
                  "above their words"],
         still=["the night paper's teal words 4.33:1", "Position and Listen values were loose text on the grid",
                "a hint sentence («drag the mallet or the mic») said what the handles already show",
                "Night looked like Slate with a darker case — no light of its own"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the teal on paper darkened to #0d6660 (night 4.33 → passes 4.5 in all themes; 72 pairs green)",
                  "Position and Listen read in small paper wells at their dimension lines",
                  "the hint sentence removed; the mic got grip ticks so it reads as a handle like the mallet",
                  "Night: a warm lamp pool over the drawing paper, so the plan reads as lit paper on a dark desk",
                  "the seconds lane under the ladder tightened (14 px per decade) and the ratio ticks moved clear "
                  "of its labels"],
         still=["the Body templates are 4 + 3, leaving one empty slot right of Shell — the real count, kept "
                "rather than invent a tile",
                "the mirrored ladder (heard up, rings-for down) asks one look at the legend the first time; "
                "nothing simpler shows both laws at once"]),
    dict(n=4, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["self-review to withdraw the 10s: inventory against views/inst/fides.rs (every exciter, "
                  "resonator, body and output control, Position and Listen as handles with wells, 4 Macros, 13 "
                  "sources, the keyboard) — complete; measure2 in three themes: covered 0, smallest text 11, 21 "
                  "knobs ≥36 (heroes 60/64), densest 51 (keyboard) / 44 without it (the Body templates and "
                  "knobs: controls, earned); Spanish widths all fit"],
         still=["the self-review found one: the lit C4's label was #5b4a40 on the copper key — never in the "
                "pairs; checked, 4.13:1 in Slate and Night and ~2:1 on Paper"]),
    dict(n=5, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the lit key's C label picks white or the dark ink by contrast (ink_on); both the lit and the "
                  "white key labels are now contrast pairs — 78 pairs green in three themes"],
         still=["nothing measurable open; L stays 4 for two judged points (the Body templates 4 + 3 with one "
                "empty slot, the real count; the mirrored ladder asks one look at its legend) — 9.6, not 10"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["(coordinator's review) «None» is the body switched off, so it became the Body section's lamp "
                  "in its heading (Off here: the Marimba preset has no body); the six bodies sit in a clean 3 × 2 "
                  "grid of tiles 81 px wide (they were 60) — no hole",
                  "the cello's template made longer, not taller, so it stays inside its tile",
                  "the legend row re-checked word by word: five marks, five words, each mark a distinct thing in "
                  "the data (filled, hollow, dashed, ×, teal); dropping «a hard strike» would leave the hollow "
                  "bars unexplained, so all five stay"],
         still=["the 13 sources stay 7 + 6: one row would need chips 27 px wide, too narrow for «PRESS» at 11 px — "
                "the real count, not a change I know how to make",
                "for code: turning the lamp on picks the last body (Guitar if none); BodyKind::None is the lamp off"]),
    dict(n=7, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["the review missed it (the coordinator, 2026-12-21): today's Macros and Modulation cards each "
                  "have a ••• menu in their heading and neither board drew it, though pass 4 called the inventory "
                  "complete; both are back as three round dots on a small key under each band's name (the name "
                  "raised to make room), on A in the three themes and on B; the dots are a contrast pair"],
         still=["found comparing with today's shot, not fixed (this pass was the menus only): the knobs' violet "
                "modulation rings (Contact, Position, Decay, Body mix) are not drawn, and Position, now a handle, "
                "needs a place for its own; so pass 6's 10 is withdrawn",
                "the 13 sources stay 7 + 6: one row would need chips 27 px wide, too narrow for «PRESS» at 11 px",
                "for code: turning the lamp on picks the last body (Guitar if none); BodyKind::None is the lamp off"]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the modulation rings back (coordinator, 2026-12-21), today's violet at today's extents: Contact, "
                  "Decay, Body mix, and Position along its own dimension line, from the strike to 50 %; on the plan's "
                  "light paper it takes the light theme's violet (≥ 4.1:1; on the plate ≥ 4.6:1)",
                  "every knob at its real turn and default from inst/fides.rs: Contact and Decay had their value arcs "
                  "drawn from zero, Contact and Release pointed wrong; the kit's default notches back; Release reads "
                  "60.00 s as today",
                  "the sources' colours on Paper are today's darker ones: ours were 1.5–2.8:1 on the white chips and "
                  "were not in the pairs; now they are",
                  "at 2×: the grid lines broken round «0.24 s» and «1.4 s», which they ran through; the Body wells "
                  "lifted off the card's bottom edge"],
         still=["the 13 sources stay 7 + 6: one row would need chips 27 px wide, too narrow for «PRESS» at 11 px",
                "the mallet's stick crosses the start of Position's ring: the ring starts at the strike, where the "
                "stick leaves",
                "for code: turning the lamp on picks the last body (Guitar if none); BodyKind::None is the lamp off; "
                "a ring on Position must follow the strike as it is dragged"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (12, 34, 560, 346), "Slate: el plano — golpe, escucha y parciales"),
                     ("slate", (568, 34, 1028, 346), "Slate: el excitador"),
                     ("paper", (12, 354, 560, 556), "Paper: el resonador"),
                     ("night", (568, 354, 1028, 610), "Night: cuerpo, salida y bandas")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


KEYS_Y = 608

if __name__ == "__main__":
    main()
