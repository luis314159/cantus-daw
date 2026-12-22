"""Arcus (the bowed strings, 1040 × 680) — round 51 faces, seventh batch (design only).

The scene stays: the cello, its chair, the mics and the stage are today's render, cropped from
today's 200 % shot in the same theme and placed at today's size and place; the app's scene
renderer paints it, and its read-out (note, string, dynamic, contact, force, bow speed) rides
on it as today. No figure is redrawn (the hands are measured, never eyeballed: the owner's
rule). There is no Section choice on Play to place: cantus-core inst/arcus.rs has no section
parameter yet (decision-arcus-sections is the next instrument round's).

Its skin kept (kit/skin/arcus.rs ARCUS): varnished maple (Material::Wood), the bow in a plum
garnet (312°), the rosin in amber (40°), skirted knobs, pills, engraved plates, rules.

A «Arco» (pick): the scene where it is; beside it the instrument as the player meets it —
    the four instruments as drawn silhouettes to their real sizes and the three ways of playing
    as keys with their marks; the bow on Schelleng's diagram (force against the contact's
    distance, the wedge where the string speaks from the voice's own limits, the bow now a
    rosin dot in it) with Dynamic the hero and Contact, Force and Bow speed beside it; the
    vibrato drawn as the pitch over the note's first second (delay, onset, rate, depth); the
    body and the output; Macros and Modulation with their menus; the keys.
B «Atril»: Schelleng's diagram the hero, large, the scene smaller beside it, every knob in
    one row.

Parameters from cantus-core/src/inst/arcus.rs; the wedge from cantus-dsp arcus_voice.rs
`limits` (the lower limit 0.21 of Schelleng's F_max at β 0.1 falling as β^−1.5, the upper 0.84
of it falling as β^−0.23), anchored on today's read-out (0.50–2.10 N at β 0.10); the vibrato
from arcus_tables.rs CELLO_VIB (5.1 Hz and ±13 ct at mf on the cello).
"""
import math

from PIL import Image

from common7 import frame, save, standard_sheets, data_open, data_close, tw, today, WORK
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "arcus"
NAME_ES = "Arcus (cuerdas frotadas)"
DIRS = {"A": "«Arco»", "B": "«Atril»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(CASE="#241f1a", CASE_HI="#2c2620", PLATE="#3f3529", PLATE_HI="#4a3f31", EDGE="#120e0a",
                  LABEL="#efe6dc", DIM="#cbbcaa", INK="#fbf5ee", ACC="#e694d5", ACC_T="#eca5de", AMBER="#e8b45a",
                  WELL="#150f0b", WELL_EDGE="#000000", SKIRT="#241c15", RIM="#968068", TRACK="#77644e",
                  GRAIN="#ffffff", GRAIN_OP=0.035, SHADE=0.45, SEG="#2a231c", SEG_ON="#5a4c3d",
                  KEY_W="#e7e3dc", KEY_B="#17120e", GLS="#140f0b", GLS_EDGE="#6b5844", GLS_INK="#f3ebe1",
                  GLS_DIM="#c9b8a4", GLS_GRID="#3a3026", SIL="#d99d5a", SIL_EDGE="#6b4520", GL_ACC="#eca5de", GL_AMB="#e8b45a"),
    "paper": dict(CASE="#ccbdae", CASE_HI="#d8cbbe", PLATE="#ece4db", PLATE_HI="#f6f1eb", EDGE="#a69482",
                  LABEL="#2e2419", DIM="#5c4e40", INK="#1f160e", ACC="#8c2177", ACC_T="#7d1d6a", AMBER="#7a5310",
                  WELL="#fffcf8", WELL_EDGE="#a69482", SKIRT="#f4f0ea", RIM="#7a6650", TRACK="#c2b09c",
                  GRAIN="#7a5c3a", GRAIN_OP=0.05, SHADE=0.14, SEG="#dcd1c4", SEG_ON="#ffffff",
                  KEY_W="#fbf9f5", KEY_B="#2a221b", GLS="#1a130e", GLS_EDGE="#8a7258", GLS_INK="#f3ebe1",
                  GLS_DIM="#c9b8a4", GLS_GRID="#3d3329", SIL="#8a4f1c", SIL_EDGE="#4a2b10", GL_ACC="#eca5de", GL_AMB="#e8b45a"),
    "night": dict(CASE="#171510", CASE_HI="#1d1a14", PLATE="#2d251c", PLATE_HI="#362c21", EDGE="#000000",
                  LABEL="#e9dfd3", DIM="#c5b6a3", INK="#f8f1e8", ACC="#e694d5", ACC_T="#eca5de", AMBER="#e2ae54",
                  WELL="#0c0907", WELL_EDGE="#000000", SKIRT="#19140f", RIM="#85715b", TRACK="#4e4134",
                  GRAIN="#ffffff", GRAIN_OP=0.03, SHADE=0.55, SEG="#201a14", SEG_ON="#4d4133",
                  KEY_W="#d8d3cb", KEY_B="#0f0c09", GLS="#0e0a07", GLS_EDGE="#4f4133", GLS_INK="#eee5da",
                  GLS_DIM="#c2b19d", GLS_GRID="#2e261e", SIL="#c98f50", SIL_EDGE="#5d3c1c", GL_ACC="#eca5de", GL_AMB="#e2ae54"),
}
MODS = {"slate": "#bea9e5", "paper": "#6846b0", "night": "#bea9e5"}
SRC = {"MW": "#a3d277", "AT": "#a3d277", "PB": "#a3d277", "EXPR": "#a3d277", "SUS": "#a3d277"}
SRC_PAPER = {"MW": "#456a1c", "AT": "#456a1c", "PB": "#456a1c", "EXPR": "#456a1c", "SUS": "#456a1c"}
THEME = "slate"
MOD = MODS["slate"]


def use(theme):
    global THEME, MOD
    THEME = theme
    MOD = MODS[theme]
    globals().update(THEMES[theme])


use("slate")

# Today's state (the shot): the cello, arco; Dynamic 60 %, Contact ×1.00, Force ×1.00, Bow speed
# 100 %; Vibrato 100 %, rate 100 %, delay 130 ms; Body 100 %, size 100 %, ring 100 %; Ring 800 ms,
# Gain +0.0 dB; the newest note A3 on the D string, mf, β 0.10, 1.60 N (0.50–2.10), 15 cm/s.
BETA, FORCE, F_LO, F_HI, SPEED = 0.10, 1.60, 0.50, 2.10, 15


def turn(v, lo, hi, log=False):
    return math.log(v / lo) / math.log(hi / lo) if log else (v - lo) / (hi - lo)


# Every knob at its real turn and default (cantus-core inst/arcus.rs); the third value is where
# today's violet modulation ring reaches (read off the 200 % shot: Dynamic, Contact, Vibrato and
# Body carry the macros).
T = {"Dynamic": (0.6, 0.6, 0.78), "Contact": (turn(1, 0.7, 1.4, True), turn(1, 0.7, 1.4, True), 0.72),
     "Force": (turn(1, 0.5, 2, True), turn(1, 0.5, 2, True)), "Bow speed": (turn(1, 0.5, 2, True), turn(1, 0.5, 2, True)),
     "Vibrato": (0.5, 0.5, 0.74), "Vib rate": (turn(1, 0.5, 2, True), turn(1, 0.5, 2, True)),
     "Vib delay": (turn(130, 0, 2000), turn(130, 0, 2000)), "Body": (1.0, 1.0, 0.8),
     "Body size": (turn(1, 0.8, 1.25, True), turn(1, 0.8, 1.25, True)),
     "Body ring": (turn(1, 0.25, 4, True), turn(1, 0.25, 4, True)),
     "Ring": (turn(0.8, 0.05, 5, True), turn(0.8, 0.05, 5, True)), "Gain": (turn(0, -48, 12), turn(0, -48, 12))}


def f_limits(beta):
    """The playable force (N) at a contact β, the voice's own law (arcus_voice.rs limits) through
    today's read-out at β 0.10."""
    b = beta / 0.1
    hi = F_HI * b ** -0.23
    lo = min(F_LO * b ** -1.5, hi)
    return lo, hi


def vib_pitch(t, depth_ct=13.0, hz=5.1, delay=0.13, onset=0.33):
    """The pitch's excursion (cents) t s into a note: none until the delay, then the vibrato
    growing over its onset to its depth (CELLO_VIB at mf)."""
    if t < delay:
        return 0.0
    g = min((t - delay) / onset, 1.0)
    g = g * g * (3 - 2 * g)
    return depth_ct * g * math.sin(2 * math.pi * hz * (t - delay))


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))


def wood(s, x, y, w, h, r=7):
    """A varnished maple plate (Material::Wood): its ground, a faint long grain, a lit top lip."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PLATE_HI), (1, mix(PLATE, "#000000", 0.06))]), stroke=EDGE, sw=1)
    for k in range(int(h // 7)):
        yy = y + 4 + k * 7 + 2.5 * math.sin(k * 1.7)
        s.path(f"M{x + 6},{yy:.1f} C{x + w * 0.3},{yy + 2:.1f} {x + w * 0.6},{yy - 2:.1f} {x + w - 6},{yy + 1:.1f}",
               stroke=GRAIN, sw=0.8, op=GRAIN_OP)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.12 if THEME != "paper" else 0.7)


def heading(s, x, y, w, text, note=None, size=12.5):
    """A plate's name behind a plum mark, an engraved rule to the plate's end."""
    s.rect(x, y - 10, 3, 12, 1, fill=ACC)
    s.text(x + 9, y, text, size, LABEL, SANS, 600, track=0.05)
    tx = x + 9 + tw(text, size, SANS, 600, 0.05) + 10
    nx = x + w
    if note:
        s.text(x + w, y, note, 11, DIM, SANS, 400, "end")
        nx = x + w - tw(note, 11, SANS, 400) - 10
    if nx - tx > 12:
        s.line(tx, y - 4, nx, y - 4, DIM, 0.8, op=0.5)


def track(s, cx, cy, rr):
    c = 2 * math.pi * rr
    s.circle(cx, cy, rr, fill="none", stroke=TRACK, sw=3,
             extra=f' stroke-dasharray="{0.75 * c:.2f} {0.25 * c:.2f}" stroke-dashoffset="{0.625 * c:.2f}" stroke-linecap="round"')


def knob(s, cx, cy, r, v, default=0.0, mod=None):
    """A skirted knob (KnobShape::Skirted): a walnut skirt with a lit lip, a varnished top, an
    ivory line; the value a plum arc from the default; the default's notch; today's violet ring."""
    track(s, cx, cy, r + 5)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:
        a = ang(default)
        s.line(*pt(cx, cy, r + 7.5, a), *pt(cx, cy, r + 10, a), DIM, 1.5, cap="butt")
    if mod is not None:
        s.path(arc(cx, cy, r + 10, ang(min(v, mod)), ang(max(v, mod))), stroke=MOD, sw=2.2)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(3, 3, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.3))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    for i in range(26):
        a = 2 * math.pi * i / 26
        s.line(*pt(cx, cy, r * 0.76, a), *pt(cx, cy, r - 2.2, a), mix(SKIRT, "#ffffff", 0.22), 1.0, op=0.6)
    tr = r * 0.64
    top = "#5a4632" if THEME != "paper" else "#fbf8f3"
    s.circle(cx, cy, tr, fill=s.rad([(0, mix(top, "#ffffff", 0.18)), (1, mix(top, "#000000", 0.2))], cx=0.4, cy=0.3, r=0.9))
    a = ang(v)
    s.line(*pt(cx, cy, tr * 0.2, a), *pt(cx, cy, r - 2, a), "#f6ead6" if THEME != "paper" else "#2e2419", max(2.0, r * 0.1))


def vwell(s, cx, y, w, value, unit, size=12, h=20, anchor="middle"):
    x0 = cx - w / 2 if anchor == "middle" else cx
    well(s, x0, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw, uw = tw(value, size, MONO, 500), (tw(unit, 11, SANS, 500) if unit else 0)
    tx = x0 + (w - (vw + (4 + uw if unit else 0))) / 2
    s.text(tx, y + h / 2 + 4.3, value, size, INK, MONO, 500)
    if unit:
        s.text(tx + vw + 4, y + h / 2 + 4.3, unit, 11, DIM, SANS, 500)


def cell(s, cx, top, label, r, value, unit, ww=None):
    """Name over the knob, value in its well under it."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.02)
    cy = top + 20 + r + 6
    t = T[label]
    knob(s, cx, cy, r, t[0], t[1], mod=t[2] if len(t) > 2 else None)
    vwell(s, cx, cy + r + 11, ww or max(58, tw(value + " " + unit, 12, MONO, 500) + 18), value, unit)


def side_cell(s, cx, cy, label, r, value, unit, ww=66):
    """The knob with its name and its well beside it (the bow's 2 × 2)."""
    t = T[label]
    knob(s, cx, cy, r, t[0], t[1], mod=t[2] if len(t) > 2 else None)
    x = cx + r + 14
    s.text(x, cy - 5, label, 11.5, LABEL, SANS, 600, track=0.02)
    vwell(s, x, cy + 2, ww, value, unit, anchor="start")


def keys(s, x, y, w, h, words, chosen, marks=None):
    """Pills (SwitchShape::Pill) in one bar; the chosen one lifted, a plum line under it."""
    s.rect(x, y, w, h, h / 2, fill=mix(SEG, "#000000", 0.25) if THEME != "paper" else mix(SEG, "#000000", 0.04),
           stroke=EDGE, sw=1)
    cw = w / len(words)
    for i, wd in enumerate(words):
        on = i == chosen
        if on:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, (h - 4) / 2, fill=s.lin([(0, mix(SEG_ON, "#ffffff", 0.1)), (1, SEG_ON)]))
            s.rect(x + i * cw + cw / 2 - 14, y + h - 4, 28, 2, 1, fill=ACC)
        tx = x + i * cw + cw / 2
        if marks:
            marks[i](s, tx - tw(wd, 12, SANS, 600) / 2 - 12, y + h / 2, INK if on else DIM)
            tx += 8
        s.text(tx, y + h / 2 + 4.3, wd, 12, INK if on else DIM, SANS, 600 if on else 500, "middle")


def mark_arco(s, x, y, ink):  # a bow stroke: the stick over its hair
    s.line(x - 7, y - 2, x + 7, y - 2, ink, 1.4)
    s.line(x - 7, y + 2, x + 7, y + 2, ink, 0.8)


def mark_pizz(s, x, y, ink):  # a plucked string: a dot and its flick
    s.circle(x - 3, y + 2, 2.2, fill=ink)
    s.path(f"M{x - 1},{y} Q{x + 4},{y - 6} {x + 7},{y - 4}", stroke=ink, sw=1.3)


def mark_trem(s, x, y, ink):  # tremolo: the three slashes
    for k in range(3):
        s.line(x - 6 + k * 4, y + 4, x - 2 + k * 4, y - 4, ink, 1.4)


# ------------------------------------------------------------------ the scene (kept)
def scene(s, theme, x, y, box=(8, 62, 600, 490)):
    """Today's scene, cropped from today's 100 % shot in this theme, pixel for pixel, its read-out
    on it as today: the renderer frames the cello by the window's pixel size, so only the 100 %
    shot shows what a user sees. No 2× detail crop includes the scene."""
    WORK.mkdir(parents=True, exist_ok=True)
    out = WORK / f"arcus-scene100-{theme}-{box[0]}-{box[1]}.png"
    Image.open(today(UNIT, theme, 100)).convert("RGB").crop(box).save(out)
    s.image(x, y, box[2] - box[0], box[3] - box[1], out)


def scene_card(s, theme, x=8, y=36, w=595, h=460):
    wood(s, x, y, w, h)
    heading(s, x + 12, y + 18, w - 24, "Arcus")
    s.rect(x + 1, y + 25, w - 2, h - 27, 3, fill="#000000")
    scene(s, theme, x + 1, y + 26)


# ------------------------------------------------------------------ the instrument
INSTRUMENTS = (("Cello", 1.23), ("Double bass", 1.80), ("Violin", 0.60), ("Viola", 0.67))  # name, length (m)


def silhouette(s, cx, foot, hh, fill, edge):
    """A bowed instrument upright, to its real length (body 0.58 of it, two bouts and a waist,
    the neck, the scroll, the endpin)."""
    body = hh * 0.58
    bw = hh * 0.30
    top = foot - hh
    by0, by1 = foot - body - hh * 0.05, foot - hh * 0.05
    p = (f"M{cx},{by0} C{cx + bw * 0.55},{by0} {cx + bw * 0.42},{by0 + body * 0.32} {cx + bw * 0.28},{by0 + body * 0.42} "
         f"C{cx + bw * 0.62},{by0 + body * 0.55} {cx + bw * 0.6},{by1} {cx},{by1} "
         f"C{cx - bw * 0.6},{by1} {cx - bw * 0.62},{by0 + body * 0.55} {cx - bw * 0.28},{by0 + body * 0.42} "
         f"C{cx - bw * 0.42},{by0 + body * 0.32} {cx - bw * 0.55},{by0} {cx},{by0} Z")
    s.path(p, fill=fill, stroke=edge, sw=0.9)
    s.line(cx, by0, cx, top + 3, edge, max(1.2, hh * 0.035))
    s.circle(cx, top + 2.5, max(1.4, hh * 0.04), fill=edge)
    s.line(cx, by1, cx, foot, edge, 1)


def instrument(s, x=611, y=36, w=421, h=96):
    wood(s, x, y, w, h)
    heading(s, x + 12, y + 18, w - 24, "Instrument")
    tw_ = (w - 24 - 18) / 4
    for i, (name, length) in enumerate(INSTRUMENTS):
        tx = x + 12 + i * (tw_ + 6)
        on = i == 0
        s.rect(tx, y + 26, tw_, 36, 5, fill=s.lin([(0, mix(SEG_ON, "#ffffff", 0.08)), (1, SEG_ON)]) if on
               else (mix(SEG, "#000000", 0.2) if THEME != "paper" else SEG), stroke=ACC if on else EDGE, sw=1)
        # every silhouette the tile's height (readable at 100 %); the real size in words under the name
        silhouette(s, tx + 11, y + 59, 31, SIL, SIL_EDGE)
        s.text(tx + 22, y + 42, name, 12, INK if on else DIM, SANS, 600 if on else 500)
        s.text(tx + 22, y + 56, f"{length:.2f} m", 11, LABEL if on else DIM, MONO, 500)
    keys(s, x + 12, y + 68, w - 24, 22, ["Arco", "Pizzicato", "Tremolo"], 0, marks=(mark_arco, mark_pizz, mark_trem))


# ------------------------------------------------------------------ the bow on Schelleng's diagram
def glass(s, x, y, w, h):
    s.rect(x, y, w, h, 5, fill=GLS_EDGE)
    s.rect(x + 2, y + 2, w - 4, h - 4, 4, fill=s.lin([(0, mix(GLS, "#ffffff", 0.05)), (1, GLS)]))


def schelleng(s, x, y, w, h):
    """Force against the contact's distance from the bridge (both log), the wedge where the
    string speaks from the voice's limits; above it raucous, under it the surface sound; the bow
    now a rosin dot with its numbers."""
    glass(s, x, y, w, h)
    px0, px1, py0, py1 = x + 34, x + w - 8, y + 10, y + h - 22
    b0, b1, f0, f1 = 0.02, 0.35, 0.1, 10.0
    X = lambda b: px0 + (px1 - px0) * math.log(b / b0) / math.log(b1 / b0)
    Y = lambda f: py1 - (py1 - py0) * math.log(f / f0) / math.log(f1 / f0)
    for b in (0.02, 0.05, 0.1, 0.2):
        s.line(X(b), py0, X(b), py1, GLS_GRID, 1)
        s.text(X(b), py1 + 14, f"{b:g}", 11, GLS_DIM, MONO, 500, "middle")
    for f in (0.2, 0.5, 1, 2, 5):
        s.line(px0, Y(f), px1, Y(f), GLS_GRID, 1)
        s.text(px0 - 4, Y(f) + 4, f"{f:g}", 11, GLS_DIM, MONO, 500, "end")
    s.text(px1, py1 + 14, "β", 11, GLS_DIM, SANS, 600, "end")
    s.text(x + 8, py0 + 4, "N", 11, GLS_DIM, SANS, 600)
    bs = [b0 * (b1 / b0) ** (i / 60) for i in range(61)]
    up = [(X(b), Y(f_limits(b)[1])) for b in bs]
    lo = [(X(b), Y(f_limits(b)[0])) for b in bs]
    s.open(clip=s.clip(f'<rect x="{px0}" y="{py0}" width="{px1 - px0}" height="{py1 - py0}"/>'))
    data_open(s)
    s.path("M" + " L".join(f"{a:.1f},{c:.1f}" for a, c in up) + " L" +
           " L".join(f"{a:.1f},{c:.1f}" for a, c in reversed(lo)) + " Z", fill=GL_ACC, op=0.22)
    s.poly(up, stroke=GL_ACC, sw=1.6)
    s.poly(lo, stroke=GL_ACC, sw=1.6)
    data_close(s)
    s.close()
    s.text(X(0.05), Y(6.0), "raucous", 11, GLS_DIM, SANS, 500, "middle")
    s.text(X(0.2), Y(0.55), "it speaks", 11, GLS_INK, SANS, 600, "middle")
    s.text(X(0.04), Y(0.3), "surface", 11, GLS_DIM, SANS, 500, "middle")
    bx, fy = X(BETA), Y(FORCE)
    s.line(bx, fy, bx, py1, GL_AMB, 1, dash="2 2")
    s.line(px0, fy, bx, fy, GL_AMB, 1, dash="2 2")
    s.circle(bx, fy, 9, fill=GL_AMB, op=0.25)
    s.circle(bx, fy, 5, fill=GL_AMB, stroke=GLS, sw=1.2)


def vibrato_view(s, x, y, w, h):
    """The pitch over a note's first second: none until the delay, then the vibrato growing to
    its depth (the cello's at mf, 5.1 Hz and ±13 ct, × today's 100 %)."""
    glass(s, x, y, w, h)
    px0, px1, cy = x + 10, x + w - 10, y + h / 2 + 2
    ys = (h - 18) / 2 / 16.0
    s.line(px0, cy, px1, cy, GLS_GRID, 1)
    dx = px0 + (px1 - px0) * 0.13 / 1.0
    s.line(dx, y + 6, dx, y + h - 6, GL_AMB, 1, dash="2 2")
    s.text(dx + 4, y + 16, "130 ms", 11, GLS_DIM, MONO, 500)
    data_open(s)
    s.poly([(px0 + (px1 - px0) * i / 200, cy - vib_pitch(i / 200) * ys) for i in range(201)], stroke=GL_ACC, sw=1.6)
    data_close(s)
    s.text(px1, y + h - 6, "1 s", 11, GLS_DIM, MONO, 500, "end")


# ------------------------------------------------------------------ the right column
def bow(s, x=611, y=138, w=421, h=158):
    wood(s, x, y, w, h)
    heading(s, x + 12, y + 18, w - 24, "The bow")
    schelleng(s, x + 10, y + 26, 172, h - 34)
    side_cell(s, x + 218, y + 62, "Dynamic", 18, "60", "%", ww=52)
    side_cell(s, x + 218, y + 124, "Contact", 15, "1.00", "×", ww=52)
    side_cell(s, x + 324, y + 62, "Force", 15, "1.00", "×", ww=52)
    side_cell(s, x + 324, y + 124, "Bow speed", 15, "100", "%", ww=52)


def vibrato(s, x=611, y=302, w=421, h=90):
    wood(s, x, y, w, h)
    heading(s, x + 12, y + 18, w - 24, "Vibrato")
    vibrato_view(s, x + 10, y + 26, 196, h - 34)
    for i, (lab, v, u) in enumerate((("Vibrato", "100", "%"), ("Vib rate", "100", "%"), ("Vib delay", "130", "ms"))):
        cell(s, x + 250 + i * 66, y + 4, lab, 13, v, u, ww=56)


def body_output(s, x=611, y=398, w=421, h=98):
    wood(s, x, y, w, h)
    heading(s, x + 12, y + 18, 236, "Body and string")
    heading(s, x + 270, y + 18, w - 282, "Output")
    s.line(x + 262, y + 10, x + 262, y + h - 10, DIM, 0.8, op=0.4)
    for i, (lab, v, u) in enumerate((("Body", "100", "%"), ("Body size", "100", "%"), ("Body ring", "100", "%"))):
        cell(s, x + 44 + i * 84, y + 22, lab, 14, v, u, ww=58)
    for i, (lab, v, u) in enumerate((("Ring", "800", "ms"), ("Gain", "+0.0", "dB"))):
        cell(s, x + 306 + i * 76, y + 22, lab, 14, v, u, ww=62)


# ------------------------------------------------------------------ the bands and the keys
MACROS = ("Expression", "Contact", "Body", "Vibrato")
SOURCES = ("MW", "AT", "PB", "EXPR", "SUS")


def menu_key(s, x, y):
    """A card's ••• menu, as today's: three round dots at the end of its heading's rule."""
    for i in range(3):
        s.circle(x + i * 6, y, 1.9, fill=LABEL)


def bands(s, y=502, h=86, split=700):
    wood(s, 8, y, split - 14, h)
    heading(s, 20, y + 18, split - 54, "Macros")
    menu_key(s, split - 32, y + 14)
    step = (split - 40) / 4
    for i, name in enumerate(MACROS):
        x = 26 + i * step
        knob(s, x + 26, y + 54, 20, 0.0)
        s.text(x + 58, y + 51, name.upper(), 11.5, LABEL, SANS, 600, track=0.04)
        s.text(x + 58, y + 67, "0 %", 12, INK, MONO, 500)
    wood(s, split, y, W - 8 - split, h)
    heading(s, split + 12, y + 18, W - 8 - split - 50, "Modulation")
    menu_key(s, W - 30, y + 14)
    cw = (W - 8 - split - 24) / 5
    for i, n in enumerate(SOURCES):
        cx = split + 12 + i * cw
        s.rect(cx, y + 42, cw - 6, 24, 3, fill=mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.5),
               stroke=EDGE, sw=0.8)
        s.rect(cx + 4, y + 46, 2.6, 16, 1, fill=(SRC_PAPER if THEME == "paper" else SRC)[n])
        s.text(cx + 12, y + 59, n, 11.5, INK, COND, 600, track=0.02)


def keyboard(s, x0=8, y=594, x1=1032, h=54, lo=36, n_white=36):
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(PLATE, "#000000", 0.35) if THEME != "paper" else "#d8cbbd")
    ky, kh = y + 4, h - 6
    wk = (x1 - x0 - 8) / n_white
    for i in range(n_white):
        s.rect(x0 + 4 + i * wk + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))]))
    for i in range(n_white - 1):
        if i % 7 in (2, 6):
            continue
        s.rect(x0 + 4 + (i + 1) * wk - wk * 0.3, ky, wk * 0.6, kh * 0.6, 1.5,
               fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.2)), (1, KEY_B)]))


# ------------------------------------------------------------------ A and B
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    scene_card(s, theme)
    instrument(s)
    bow(s)
    vibrato(s)
    body_output(s)
    bands(s)
    keyboard(s)
    return s


def option_b():
    """«Atril»: Schelleng's diagram the hero, the scene smaller beside it (its own pixels, the
    cello's half, above its read-out, which is printed under it), every knob in one row."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    wood(s, 8, 36, 330, 460)
    heading(s, 20, 54, 306, "Arcus")
    s.rect(9, 61, 328, 380, 3, fill="#000000")
    scene(s, "slate", 10, 62, box=(165, 62, 491, 440))
    s.text(22, 456, "Note A3 · String D · Dynamic mf", 11.5, LABEL, SANS, 500)
    s.text(22, 472, "Contact ×1.00 · β 0.10 · Force ×1.00 · 1.60 N", 11, DIM, SANS, 400)
    s.text(22, 487, "(0.50–2.10) · Bow speed ×1.00 · 15 cm/s", 11, DIM, SANS, 400)
    wood(s, 346, 36, 686, 330)
    heading(s, 358, 54, 662, "The bow")
    schelleng(s, 358, 64, 440, 294)
    keys(s, 808, 64, 214, 22, ["Cello", "Double bass"], 0)
    keys(s, 808, 92, 214, 22, ["Violin", "Viola"], -1)
    keys(s, 808, 120, 214, 22, ["Arco", "Pizzicato", "Tremolo"], 0)
    for i, (lab, v, u) in enumerate((("Dynamic", "60", "%"), ("Contact", "1.00", "×"))):
        side_cell(s, 836, 196 + i * 70, lab, 18 if i == 0 else 15, v, u)
    wood(s, 346, 372, 686, 124)
    for i, (lab, v, u) in enumerate((("Force", "1.00", "×"), ("Bow speed", "100", "%"), ("Vibrato", "100", "%"),
                                     ("Vib rate", "100", "%"), ("Vib delay", "130", "ms"), ("Body", "100", "%"),
                                     ("Body size", "100", "%"), ("Body ring", "100", "%"), ("Ring", "800", "ms"),
                                     ("Gain", "+0.0", "dB"))):
        cell(s, 380 + i * 66, 382, lab, 13, v, u, ww=58)
    bands(s)
    keyboard(s)
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast7.py."""
    sg = mix(SEG, "#000000", 0.2) if THEME != "paper" else SEG
    return [
        ("label on maple", LABEL, PLATE, "text"), ("dim words on maple", DIM, PLATE, "text"),
        ("label on maple's top", LABEL, PLATE_HI, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("plum value arc on maple", ACC, PLATE, "ui"), ("plum mark", ACC, PLATE_HI, "ui"),
        ("violet modulation ring", MOD, PLATE, "ui"), ("knob track on maple", TRACK, PLATE, "decor"),
        ("knob rim on skirt", RIM, SKIRT, "ui"),
        ("chosen instrument word", INK, SEG_ON, "text"), ("instrument word", DIM, sg, "text"),
        ("instrument silhouette on its tile", SIL, sg, "ui"), ("silhouette on the chosen tile", SIL, SEG_ON, "ui"),
        ("length words on a tile", DIM, sg, "text"), ("length words on the chosen tile", LABEL, SEG_ON, "text"),
        ("chosen pill word", INK, SEG_ON, "text"),
        ("pill word", DIM, mix(SEG, "#000000", 0.25) if THEME != "paper" else mix(SEG, "#000000", 0.04), "text"),
        ("glass words", GLS_INK, GLS, "text"), ("glass scale", GLS_DIM, GLS, "text"),
        ("the wedge's edge on glass", GL_ACC, GLS, "ui"), ("the bow's dot on glass", GL_AMB, GLS, "ui"),
        ("the vibrato on glass", GL_ACC, GLS, "ui"), ("glass grid", GLS_GRID, GLS, "decor"),
        ("source chip word", INK, mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.5), "text"),
        ("source colour bar", (SRC_PAPER if THEME == "paper" else SRC)["MW"],
         mix(PLATE, "#000000", 0.25) if THEME != "paper" else mix(PLATE, "#ffffff", 0.5), "ui"),
        ("menu dots on maple", LABEL, PLATE, "ui"),
    ]


TEXT = dict(
    hoy_es="La escena del violonchelo (la que aprobaste, con su lectura de nota, cuerda, dinámica, contacto, fuerza y "
           "velocidad) a la izquierda; a la derecha tarjetas de perillas pequeñas con mucho aire vacío entre ellas "
           "(Instrumento, Vibrato, Cuerpo y cuerda, Salida) y ningún dibujo de lo que hace el arco.",
    piel_es="Se conserva: el arce barnizado, el arco en granate ciruela, la colofonia en ámbar, perillas con faldón, "
            "píldoras, placas grabadas. La escena es la de hoy, sin tocar (las manos se miden, no se dibujan a ojo).",
    A_es="La escena queda donde está, del mismo tamaño y con su lectura. A su lado, el instrumento como lo encuentra "
         "quien toca: los cuatro instrumentos como siluetas a su tamaño real y las tres maneras de tocar como teclas "
         "con su marca; el arco sobre el diagrama de Schelleng (la fuerza contra la distancia al puente, la cuña donde "
         "la cuerda suena según los límites de la propia voz, y el arco de ahora como un punto de colofonia), con "
         "Dinámica como protagonista y Contacto, Fuerza y Velocidad del arco al lado; el vibrato dibujado como la "
         "altura en el primer segundo de la nota (retardo, entrada, velocidad, profundidad); cuerpo y salida; Macros "
         "y Modulación con sus menús; el teclado.",
    B_es="El diagrama de Schelleng como protagonista grande, la escena más pequeña a su lado (recortada, sin volver a "
         "dibujarla) y todas las perillas en una fila.",
    why_es="A conserva la escena entera y por fin enseña lo que hacen los controles del arco y del vibrato; B achica "
           "la escena que aprobaste.",
    fault_en="the cello's scene (approved, with its read-out) on the left; on the right cards of small knobs with "
             "much empty air between them (Instrument, Vibrato, Body and string, Output) and no picture of what the "
             "bow does",
    A_en="«Bow»: the scene where it is, at today's size, with its read-out; beside it the instrument as the player "
         "meets it — the four instruments as silhouettes to their real lengths and the three ways of playing as keys "
         "with their marks; the bow on Schelleng's diagram (force against the contact's distance from the bridge, the "
         "wedge where the string speaks from the voice's own limits, the bow now a rosin dot) with Dynamic the hero "
         "and Contact, Force and Bow speed beside it; the vibrato drawn as the pitch over the note's first second "
         "(delay, onset, rate, depth); body and output; Macros and Modulation with their menus; the keys",
    B_en="«Music stand»: Schelleng's diagram the large hero, the scene smaller beside it (cropped, never redrawn), "
         "every knob in one row",
    why_en="A keeps the whole scene and at last shows what the bow's and the vibrato's controls do; B shrinks the "
           "scene the owner approved",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the scene kept in place; the instrument tiles; Schelleng's diagram from the voice's "
                  "limits; the vibrato's first second; body and output; the bands and keys"],
         still=["the diagram's region names sat on its curves and dot; «N» on «5»",
                "Force's and Bow speed's wells ran past the plate", "«A3 on the D string · mf» repeated the scene's "
                "read-out"]),
    dict(n=2, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["the bow plate re-laid: the diagram 172 px, the four knobs a 2 × 2 with name and well beside "
                  "each (Dynamic the hero), every well inside",
                  "the region names where nothing is drawn: «raucous» over the upper limit, «surface» under the "
                  "lower, «it speaks» inside the wedge; «N» in the corner; the force axis 0.1 … 10 N",
                  "the read-out's repeat dropped (the scene prints it)",
                  "the vibrato's knobs named with the locale's short forms (Vib rate, Vib delay; Spanish Vel. vib., "
                  "Demora)", "Slate's knob track lighter: Dynamic and Contact measured 30 / 36 px, now 49 / 43"],
         still=["Paper: the glass is dark in every theme, but its plum and amber were Paper's dark inks (1.97:1)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the glass's inks its own in every theme (plum #eca5de, rosin #e8b45a): Paper's marks 4.3:1; "
                  "Paper's silhouettes darker (#8a4f1c)",
                  "the wedge drawn unclamped and clipped to its frame (the lower limit no longer pretends to flatten "
                  "at the axis' floor)",
                  "compared with today's 200 % shot control by control: the four instruments and the three ways to "
                  "play, Dynamic 60 %, Contact ×1.00, Force ×1.00, Bow speed 100 %, Vibrato, its rate and delay, "
                  "Body, its size and ring, Ring 800 ms, Gain +0.0 dB, today's violet rings on Dynamic, Contact, "
                  "Vibrato and Body, every default's notch, Macros (Expression, Contact, Body, Vibrato) and "
                  "Modulation (MW, AT, PB, EXPR, SUS) with their ••• menus, the keys, and the scene with its read-out "
                  "untouched",
                  "measure2 in Slate, Paper and Night: nothing over data; smallest text 11 px; knobs 39–49 px, the "
                  "macros 53; densest 200 × 200 the bow's 2 × 2 and the vibrato's head (34 items against a median of "
                  "9), earned",
                  "Spanish measured: every word fits (Violonchelo 65 of 66 px in its tile)",
                  "read at 2×: «Bow speed» ran 3 px past the bow plate's edge — the second column 10 px left, "
                  "the longest name (Bow speed) now ends 3 px inside"],
         still=["the scene is today's render, cropped from today's 200 % shot in the same theme at its size and "
                "place, its read-out on it: no figure or hand redrawn; in code it is the scene renderer itself",
                "no Section choice to place: cantus-core inst/arcus.rs has no section parameter yet "
                "(decision-arcus-sections is the next instrument round's)",
                "differs from today on purpose: Dynamic, Contact, Force and Bow speed sit on their own «The bow» "
                "plate beside the diagram (today under Instrument); the instrument choice shows each instrument's "
                "silhouette at the tile's height with its real length in words under its name",
                "for code: the diagram reads tel::BETA, FORCE, FMIN and FMAX (already sent) and draws the voice's "
                "own `limits`; the vibrato picture reads the instrument's VibSpec; new strings «The bow», "
                "«raucous», «it speaks», «surface»"]),
    dict(n=4, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21): drawn at real length the violin and the viola stood 12–15 px "
                  "tall and the bass small too — at 100 % the four choices read as specks in half-empty tiles, the "
                  "hardest thing on the plate to read"],
         still=["each silhouette the tile's height; the size relation, if kept, as a secondary sign"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every silhouette the tile's height (31 px): the four instruments recognisable at 100 %; the real "
                  "length in words under each name (1.23 m, 1.80 m, 0.60 m, 0.67 m), the size relation kept without "
                  "shrinking the icon",
                  "the words 4 px nearer the silhouette: «Double bass» 68 of 70 px; Spanish «Violonchelo» 65, "
                  "«Contrabajo» 62",
                  "new contrast pairs: the silhouette and the length words on the chosen and the other tiles",
                  "checked at 100 % and 2× in Slate, Paper and Night; measure2 re-run in the three themes"],
         still=[]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the coordinator, 2026-12-21: «scene now from the 100 % shot, as a user sees it» — the renderer frames "
                  "the cello by pixel size, so the halved 200 % crop showed a closer framing and other light than a "
                  "100 % window; the scene is now today's 100 % shot cropped pixel for pixel (592 × 428) in each "
                  "theme, its read-out on it, in the same frame (B's crop too); no 2× detail crop includes it",
                  "measure2 re-run in Slate, Paper and Night"],
         still=[]),
]
PASSES[-2]['still'] = PASSES[-4]['still'] + ["the lengths are numbers: no new string"]
PASSES[-1]['still'] = PASSES[-2]['still']


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (611, 36, 1032, 300), "Slate: el instrumento y el arco"),
                     ("slate", (611, 296, 1032, 500), "Slate: vibrato, cuerpo y salida"),
                     ("paper", (611, 36, 1032, 300), "Paper: el arco"),
                     ("night", (8, 496, 1032, 650), "Night: macros, modulación y teclado")],
                    note="Misma ventana (1040 × 680) y marco real; la escena es la de hoy, tomada píxel a píxel de la captura al 100 % (los detalles al 200 % no la incluyen).")


if __name__ == "__main__":
    main()
