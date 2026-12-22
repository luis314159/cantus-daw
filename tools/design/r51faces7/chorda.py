"""Chorda (the modelled grand, 1119 × 680) — round 51 faces, seventh batch (design only).

The scene stays: the piano and its room are today's render (ADR 0126 projected vectors, the
Drawn default; Photographic the option), cropped from today's 200 % shot in the same theme and
placed at today's size — the app's scene renderer paints it. The owner approved the pianos
(«¡Van increíbles los pianos!», round 40); nothing on the piano is redrawn. Its own menus
(model, finish, room chip, Show mics) ride on the scene as today.

Its skin kept (kit/skin/instruments.rs CHORDA): piano black lacquer (white lacquer in a light
theme), the cast frame's gold, the hammers' felt red; skirted knobs with a gold line; the
name on a gold badge (the header's).

A «Atril» (pick): the scene where it is, everything round it made the piano's own —
    the source list as calm rows (name, then licence and size on one line), the piano's panel
    as drawings that are the controls (the lid's angle to scale, where you listen along the
    stage, the five mics as faders, the pedals and the dampers' curve from the voice's law),
    and one lacquered fallboard under the keys for Hammer · Resonance · Output with Hardness
    the hero and the velocity's law drawn beside its knob.
B «Sala»: the scene the hero across the top with the source as a strip of cards under it
    and the piano's settings in two lacquered columns.

Parameters from cantus-core/src/inst/chorda.rs; the lid (FULL_STICK 0.628 rad = 36°) from
views/inst/chorda_scene_piano.rs; the dampers' contact (pedal_contact) and the hammer speed
(0.35 … 5.5 m/s, shaped by vel.curve) from cantus-dsp/src/chorda_voice.rs.
"""
import math
import pathlib

from PIL import Image

from common7 import frame, save, standard_sheets, data_open, data_close, tw, today, WORK
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "chorda"
NAME_ES = "Chorda (piano de cola)"
DIRS = {"A": "«Atril»", "B": "«Sala»"}
PICK = "A"
W, H, HEAD, FOOT = 1119, 680, 28, 24

THEMES = {
    "slate": dict(CASE="#191818", CASE_HI="#211f1e", LAQ="#1c1b1a", LAQ_HI="#2e2c2a", EDGE="#050505",
                  LABEL="#ece9e4", DIM="#bdb8b1", INK="#fbf8f2", GOLD="#e6ba4d", GOLD_T="#ecc463", FELT="#d0584c",
                  WELL="#0a0909", WELL_EDGE="#000000", SKIRT="#161514", RIM="#8f8a82", TRACK="#4c4946",
                  SCALE="#b5b0a8", SHADE=0.5, SHEEN=0.07, KEY_W="#f1ede6", KEY_B="#151313", TAB="#2c2a28",
                  TAB_ON="#4b4741", ROW_ON="#33302d", LINK="#8fb0f5", PEDAL="#d9b45a", FOOT_SHADE=0.18),
    "paper": dict(CASE="#cbcac8", CASE_HI="#d9d8d6", LAQ="#f5f3ef", LAQ_HI="#ffffff", EDGE="#a39e95",
                  LABEL="#2b2721", DIM="#5c574f", INK="#1b1814", GOLD="#7a5c12", GOLD_T="#6b500f", FELT="#a8322a",
                  WELL="#fffdf9", WELL_EDGE="#a29d93", SKIRT="#efece6", RIM="#3e3a34", TRACK="#b5ada0",
                  SCALE="#5c574f", SHADE=0.14, SHEEN=0.6, KEY_W="#fbf9f5", KEY_B="#24211d", TAB="#e6e3dd",
                  TAB_ON="#ffffff", ROW_ON="#ebe6dc", LINK="#2443a8", PEDAL="#8a6a1c", FOOT_SHADE=0.06),
    "night": dict(CASE="#0d0c0c", CASE_HI="#141312", LAQ="#121110", LAQ_HI="#1e1c1b", EDGE="#000000",
                  LABEL="#e6e2dc", DIM="#b4afa8", INK="#f8f5ef", GOLD="#e2b648", GOLD_T="#e8be5c", FELT="#c4524a",
                  WELL="#050404", WELL_EDGE="#000000", SKIRT="#0f0e0d", RIM="#827d76", TRACK="#3b3836",
                  SCALE="#ada9a1", SHADE=0.6, SHEEN=0.05, KEY_W="#dcd7cf", KEY_B="#0c0b0a", TAB="#1f1d1c",
                  TAB_ON="#3d3934", ROW_ON="#262321", LINK="#8fb0f5", PEDAL="#d2ad55", FOOT_SHADE=0.18),
}
# Modulation's violet as today's rings show it (read off the shots).
MODS = {"slate": "#bea9e5", "paper": "#6846b0", "night": "#bea9e5"}
THEME = "slate"
MOD = MODS["slate"]


def use(theme):
    global THEME, MOD
    THEME = theme
    MOD = MODS[theme]
    globals().update(THEMES[theme])


use("slate")

# Today's state (the shot): Concert grand, black lacquer, room Stage; Chorda 2 picked; lid full
# stick; where you listen 35 %; the five mics 0.0 dB; the sustain pedal down 40 %, soft 100 %,
# dampers 100 %; Hardness 0 %, Dynamics 100 %, Velocity curve 1.00; Sympathy, Soundboard, Decay
# 100 %; Tilt +0.0 dB, Gain +4.8 dB.
LID, PERSP, PEDAL_NOW, UNA, DAMPER = 1.0, 0.35, 0.40, 1.0, 1.0
FULL_STICK = 0.628  # rad (36°)
V_MIN, V_MAX = 0.35, 5.5  # the hammer's speed, m/s


def turn(v, lo, hi, log=False):
    return math.log(v / lo) / math.log(hi / lo) if log else (v - lo) / (hi - lo)


# Every knob at its real turn and default (cantus-core inst/chorda.rs); the third value is where
# today's violet modulation ring reaches (read off the 200 % shot).
T = {"Hardness": (0.5, 0.5, 0.78), "Dynamics": (0.5, 0.5), "Velocity curve": (0.5, 0.5),
     "Sympathy": (0.5, 0.5, 0.9), "Soundboard": (0.5, 0.5, 0.72), "Decay": (0.5, 0.5, 0.68),
     "Tilt": (0.5, 0.5), "Gain": (turn(4.8, -48, 12), turn(0, -48, 12))}


def pedal_contact(p):
    """The dampers on the strings against the pedal (cantus-dsp chorda_voice.rs)."""
    t = min(max((p - 0.15) / 0.5, 0.0), 1.0)
    return 1.0 - t * t * (3.0 - 2.0 * t)


def hammer_speed(vel, curve=1.0):
    """The hammer's speed at a velocity (chorda_voice.rs: v_min · (v_max/v_min)^(x^curve))."""
    x = min(max((vel - 1 / 127) / (1 - 1 / 127), 0.0), 1.0)
    return V_MIN * (V_MAX / V_MIN) ** (x ** max(curve, 0.1))


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))


def lacquer(s, x, y, w, h, r=8):
    """A lacquered panel (Material::Lacquer): deep, one long soft highlight along its top third,
    a hairline of gold engraved under its title."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, LAQ_HI), (0.35, LAQ), (1, mix(LAQ, "#000000", FOOT_SHADE))]), stroke=EDGE, sw=1)
    s.rect(x + 2, y + 2, w - 4, h * 0.3, r, fill=s.lin([(0, "#ffffff", SHEEN), (1, "#ffffff", 0)]))
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.12 if THEME != "paper" else 0.8)


def heading(s, x, y, w, text, note=None, size=13):
    """A panel's name in the skin's lettering, a gold hairline to the panel's end."""
    s.text(x, y, text, size, LABEL, SANS, 600, track=0.03)
    tx = x + tw(text, size, SANS, 600, 0.03) + 10
    nx = x + w
    if note:
        nw = tw(note, 11, SANS, 400)
        s.text(x + w, y, note, 11, DIM, SANS, 400, "end")
        nx = x + w - nw - 10
    if nx - tx > 12:
        s.line(tx, y - 4, nx, y - 4, GOLD, 0.9, op=0.75)


def track(s, cx, cy, rr):
    """The knob's 270° track, drawn as a circle dashed to three quarters from 7 o'clock (it
    renders as today's arc; measure2 sees it as the knob's outer ring)."""
    c = 2 * math.pi * rr
    s.circle(cx, cy, rr, fill="none", stroke=TRACK, sw=3,
             extra=f' stroke-dasharray="{0.75 * c:.2f} {0.25 * c:.2f}" stroke-dashoffset="{0.625 * c:.2f}" stroke-linecap="round"')


def knob(s, cx, cy, r, v, default=0.5, mod=None):
    """A black skirted knob with a gold line (KnobShape::Skirted, CHORDA): the value a gold arc
    from the default; the default's notch; today's violet modulation ring outside."""
    track(s, cx, cy, r + 5)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, default)), ang(max(v, default))), stroke=GOLD, sw=3,
               extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:
        a = ang(default)
        s.line(*pt(cx, cy, r + 7.5, a), *pt(cx, cy, r + 10, a), DIM, 1.5, cap="butt")
    if mod is not None:
        s.path(arc(cx, cy, r + 10, ang(min(v, mod)), ang(max(v, mod))), stroke=MOD, sw=2.2)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(3, 3, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.25))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    for i in range(28):
        a = 2 * math.pi * i / 28
        s.line(*pt(cx, cy, r * 0.76, a), *pt(cx, cy, r - 2.2, a), mix(SKIRT, "#ffffff", 0.22), 1.0, op=0.65)
    tr = r * 0.64
    top = mix(SKIRT, "#ffffff", 0.08) if THEME != "paper" else "#fbfaf7"
    s.circle(cx, cy, tr, fill=s.rad([(0, mix(top, "#ffffff", 0.12)), (1, mix(top, "#000000", 0.18))],
                                     cx=0.4, cy=0.32, r=0.9))
    s.circle(cx, cy, tr, fill="none", stroke="#ffffff", sw=0.6, op=0.18 if THEME != "paper" else 0.5)
    a = ang(v)
    s.line(*pt(cx, cy, tr * 0.2, a), *pt(cx, cy, r - 2, a), GOLD_T, max(2.0, r * 0.1))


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
    s.text(cx, top + 11, label, 11.5 if tw(label, 11.5, SANS, 600) < 70 else 11, LABEL, SANS, 600, "middle")
    cy = top + 22 + r + 6
    t = T[label]
    knob(s, cx, cy, r, t[0], t[1], mod=t[2] if len(t) > 2 else None)
    vwell(s, cx, cy + r + 12, ww or max(60, tw(value + " " + unit, 12, MONO, 500) + 18), value, unit)
    return cy


def tabs(s, x, y, w, h, words, chosen):
    s.rect(x, y, w, h, 5, fill=mix(TAB, "#000000", 0.25) if THEME != "paper" else mix(TAB, "#000000", 0.06),
           stroke=EDGE, sw=1)
    cw = w / len(words)
    for i, wd in enumerate(words):
        on = i == chosen
        if on:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 4, fill=s.lin([(0, mix(TAB_ON, "#ffffff", 0.1)), (1, TAB_ON)]))
            s.rect(x + i * cw + 10, y + h - 4, cw - 20, 2, 1, fill=GOLD)
        s.text(x + i * cw + cw / 2, y + h / 2 + 4.3, wd, 12, INK if on else DIM, SANS, 600 if on else 500, "middle")


def pill(s, x, y, w, h, text, icon=True):
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(TAB, "#ffffff", 0.08)), (1, mix(TAB, "#000000", 0.1))]), stroke=EDGE, sw=1)
    tx = x + w / 2
    if icon:  # a download arrow into a tray
        ix = x + 10
        s.line(ix, y + h / 2 - 5, ix, y + h / 2 + 2, LABEL, 1.4)
        s.poly([(ix - 3.5, y + h / 2 - 1), (ix, y + h / 2 + 2.5), (ix + 3.5, y + h / 2 - 1)], stroke=LABEL, sw=1.4)
        s.line(ix - 5, y + h / 2 + 5, ix + 5, y + h / 2 + 5, LABEL, 1.4)
        tx = x + 17 + (w - 17) / 2
    s.text(tx, y + h / 2 + 4.2, text, 11.5, INK, SANS, 600, "middle")


def scene(s, theme, x, y, w=597, h=397):
    """Today's scene, cropped from today's 100 % shot in this theme, pixel for pixel: the
    renderer frames the piano by the window's pixel size, so only the 100 % shot shows what a
    user sees (a halved 200 % crop frames it closer). No 2× detail crop includes the scene."""
    src = today(UNIT, theme, 100)
    WORK.mkdir(parents=True, exist_ok=True)
    out = WORK / f"chorda-scene100-{theme}.png"
    Image.open(src).convert("RGB").crop((245, 62, 842, 459)).save(out)
    s.image(x, y, 597, 397, out)


# ------------------------------------------------------------------ the source (left)
RECORDED = [("Salamander Grand Piano", "Alexander Holm · CC BY 3.0", "742 MB", True),
            ("Accurate-Salamander Grand Piano", "CC BY 3.0", "785 MB", True),
            ("bitKlavier Grand", "CC BY 4.0", "Get · 2.8 GB", True),
            ("Old Piano FB", "CC0", "Get · 40 MB", True),
            ("Upright Piano KW", "CC0", "Get · 32 MB", True),
            ("Piano in 162", "Ivy Audio · Steinway B", "Open page", False),
            ("Helsinki 1967 Pro", "Pianobook · upright", "Open page", False)]


def grand_icon(s, x, y, ink, sc=1.0):
    """A grand seen from above, the list's mark for the modelled pianos."""
    p = [(0, 0), (14, 0), (14, 5), (11, 12), (6, 16), (0, 16)]
    s.poly([(x + a * sc, y + b * sc) for a, b in p], fill="none", stroke=ink, sw=1.3, closed=True)
    s.line(x, y + 3 * sc, x + 14 * sc, y + 3 * sc, ink, 1.0)


def wave_icon(s, x, y, ink):
    """The recorded pianos' mark: a sampled wave."""
    for i, hgt in enumerate((4, 9, 14, 8, 11, 5, 2)):
        s.line(x + i * 2.4, y + 8 - hgt / 2, x + i * 2.4, y + 8 + hgt / 2, ink, 1.3)


def source(s, x=8, y=36, w=244, h=611):
    lacquer(s, x, y, w, h)
    heading(s, x + 14, y + 26, w - 28, "Source")
    tabs(s, x + 12, y + 38, w - 24, 26, ["All", "Recorded", "Modelled"], 0)
    gy = y + 86
    grand_icon(s, x + 14, gy - 12, DIM, 0.85)
    s.text(x + 34, gy, "Modelled", 12.5, LABEL, SANS, 600)
    s.text(x + w - 14, gy, "instant · no download", 11, DIM, SANS, 400, "end")  # fits beside it in both tongues
    ry = gy + 10
    s.rect(x + 8, ry, w - 16, 42, 5, fill=ROW_ON, stroke=mix(GOLD, LAQ, 0.5), sw=1)
    s.rect(x + 8, ry + 6, 3, 30, 1.5, fill=GOLD)
    s.text(x + 20, ry + 18, "Chorda 2", 12.5, INK, SANS, 600)
    s.text(x + 20, ry + 34, "The modelled grand · today's model", 11, DIM, SANS, 400)
    py = ry + 62
    s.poly([(x + 16, py - 9), (x + 20, py - 5), (x + 16, py - 1)], stroke=DIM, sw=1.4)
    s.text(x + 28, py, "Previous models", 12, LABEL, SANS, 500)
    s.text(x + w - 14, py, "Chorda 1", 11, DIM, SANS, 400, "end")
    gy = py + 32
    wave_icon(s, x + 14, gy - 13, DIM)
    s.text(x + 34, gy, "Recorded", 12.5, LABEL, SANS, 600)
    s.text(x + 34, gy + 15, "real pianos · free packs", 11, DIM, SANS, 400)  # its own line: Spanish needs 151 px
    ry = gy + 24
    limit = y + h - 40  # the list's foot: the rows scroll under it
    s.open(clip=s.clip(f'<rect x="{x}" y="{ry - 2}" width="{w}" height="{limit - ry + 2}"/>'))
    for name, sub, size, dl in RECORDED:
        if ry > limit:
            break
        s.line(x + 14, ry, x + w - 14, ry, EDGE if THEME != "paper" else "#ddd8cf", 1)
        s.text(x + 16, ry + 18, name, 12, INK, SANS, 600)
        s.text(x + 16, ry + 36, sub, 11, DIM, SANS, 400)
        pw = tw(size, 11.5, SANS, 600) + (24 if dl else 18)
        pill(s, x + w - 12 - pw, ry + 24, pw, 20, size, icon=dl)
        ry += 52
    s.close()
    # the list scrolls (Helsinki 1967 Pro under the fold): a fade and a thin bar, as the kit's scroll areas
    s.rect(x + 4, limit - 22, w - 8, 22, 0, fill=s.lin([(0, LAQ, 0), (1, mix(LAQ, "#000000", FOOT_SHADE), 1.0)]))
    s.rect(x + w - 8, gy + 14, 3, 120, 1.5, fill=DIM, op=0.45)
    fy = y + h - 18
    s.line(x + 14, fy - 18, x + w - 14, fy - 18, EDGE if THEME != "paper" else "#ddd8cf", 1)
    s.text(x + 16, fy, "Pianos on disk: 1 MB", 11.5, DIM, SANS, 500)
    s.text(x + w - 14, fy, "Manage…", 12, INK, SANS, 600, "end")


# ------------------------------------------------------------------ the piano (right)
def lid_view(s, x, y, w, h):
    """The lid to scale from the side: the case's rim, the lid at LID × 36° on its stick, the
    three stops (closed, short stick 18°, full stick 36°) named where its tip passes; the tip
    is the handle."""
    L = 96
    hx, hy = x + 16, y + h - 10  # the hinge (the spine side)
    s.rect(hx - 6, hy, L + 8, 8, 2, fill=mix(LAQ, "#000000", 0.45) if THEME != "paper" else "#2a2622")
    for f, word in ((0.0, "closed"), (0.5, "short stick"), (1.0, "full stick")):
        a = -f * FULL_STICK
        tx, ty = hx + L * math.cos(a), hy + L * math.sin(a)
        if f != LID:
            s.circle(tx, ty, 2.4, fill=DIM)
        s.text(tx + 12, ty + 4, word, 11.5 if f == LID else 11, INK if f == LID else DIM, SANS,
               600 if f == LID else 400)
    a = -LID * FULL_STICK
    tx, ty = hx + L * math.cos(a), hy + L * math.sin(a)
    data_open(s)
    s.line(hx, hy, tx, ty, "#0e0d0c" if THEME != "paper" else "#1d1a17", 5)
    s.line(hx, hy - 1.6, tx, ty - 1.6, mix(GOLD, "#ffffff", 0.2), 1, op=0.7)
    s.line(hx + L * 0.62, hy, hx + L * 0.62 * math.cos(a), hy + L * 0.62 * math.sin(a), DIM, 1.6)  # the stick
    data_close(s)
    s.path(arc(hx, hy, 26, a, 0), stroke=GOLD, sw=1.2)
    s.text(hx + 30, hy - 4, f"{math.degrees(LID * FULL_STICK):.0f}°", 11, GOLD_T, MONO, 500)
    s.circle(tx, ty, 6, fill=GOLD, stroke=EDGE, sw=1)


def stage_view(s, x, y, w):
    """Where you listen, along the stage: the hammers inside the case, the player on the bench,
    the audience's seats; the handle at PERSP (0 hammers … 0.5 player … 1 audience)."""
    ty = y + 30
    s.line(x, ty, x + w, ty, TRACK, 4, cap="round")
    s.line(x, ty, x + w * PERSP, ty, GOLD, 4, cap="round")
    marks = (("Hammers", 0.0), ("Player", 0.5), ("Audience", 1.0))
    for word, f in marks:
        mx = x + w * f
        s.line(mx, ty - 7, mx, ty + 7, DIM, 1.2)
        s.text(mx, ty + 22, word, 11, DIM, SANS, 500, "start" if f == 0 else "end" if f == 1 else "middle")
    # the three places drawn small over the track
    hx = x + 4
    for k in range(4):
        s.rect(hx + k * 5, ty - 21, 3, 9, 1, fill=DIM)
    bx = x + w * 0.5
    s.circle(bx, ty - 19, 3.2, fill=DIM)
    s.rect(bx - 6, ty - 15, 12, 4, 1.5, fill=DIM)
    ax = x + w - 22
    for k in range(3):
        s.rect(ax + k * 8, ty - 17, 6, 6, 1.5, fill="none", stroke=DIM, sw=1.1)
    s.circle(x + w * PERSP, ty, 7, fill=GOLD, stroke=EDGE, sw=1)


def mic_faders(s, x, y, w):
    """The five mics as the mixer's faders lying down (Hammers, Player, Audience, Room,
    Mechanics), each at 0.0 dB: a slot, the gold level to the cap, the cap on the 0 dB mark."""
    names = ("Hammers", "Player", "Audience", "Room", "Mechanics")
    x0, x1 = x + 78, x + w - 44
    z = x0 + (x1 - x0) * 0.84  # 0 dB on the mixer's own law (views/mixer_look.rs: +6 dB at the end)
    for i, n in enumerate(names):
        cy = y + 9 + i * 19
        s.text(x, cy + 4, n, 11.5, LABEL, SANS, 500)
        s.rect(x0, cy - 2, x1 - x0, 4, 2, fill=mix(TRACK, "#000000", 0.2))
        s.rect(x0, cy - 2, z - x0, 4, 2, fill=GOLD, op=0.85)
        s.line(z, cy - 7, z, cy + 7, DIM, 1)
        s.rect(z - 4.5, cy - 7, 9, 14, 2.5, fill=s.lin([(0, "#f2efe9"), (1, "#a9a49b")], x2=1, y2=0), stroke=EDGE, sw=1)
        s.line(z, cy - 4, z, cy + 4, "#2a2622", 1.2)
        s.text(x + w, cy + 4, "0.0 dB", 11.5, INK, MONO, 500, "end")


def dampers_curve(s, x, y, w, h):
    """The dampers on the strings against the pedal, from the voice's law (pedal_contact × the
    dampers' grip); the half-pedal band shaded; the dot where the pedal is now."""
    s.rect(x, y, w, h, 4, fill=WELL, stroke=EDGE, sw=1)
    s.rect(x + w * 0.15, y + 1, w * 0.5, h - 2, 0, fill=GOLD, op=0.08)
    pad = 8
    data_open(s)
    pts = [(x + w * i / 60, y + h - pad - (h - 2 * pad) * pedal_contact(i / 60) * DAMPER) for i in range(61)]
    s.poly(pts, stroke=INK if THEME != "paper" else "#2b2721", sw=1.8)
    data_close(s)
    c = pedal_contact(PEDAL_NOW) * DAMPER
    s.circle(x + w * PEDAL_NOW, y + h - pad - (h - 2 * pad) * c, 5, fill=GOLD, stroke=EDGE, sw=1)
    s.text(x + w - 6, y + 15, "on the strings", 11, DIM, SANS, 400, "end")
    for f, word, anc in ((0.0, "up", "start"), (0.4, "half pedal", "middle"), (1.0, "down", "end")):
        s.text(x + w * f + (4 if f == 0 else -4 if f == 1 else 0), y + h + 15, word, 11, DIM, SANS, 400, anc)


def slider(s, x, y, w, label, v, value):
    s.text(x, y, label, 12, LABEL, SANS, 500)
    s.text(x + w, y, value, 12, INK, MONO, 500, "end")
    ty = y + 13
    s.line(x, ty, x + w, ty, TRACK, 4, cap="round")
    s.line(x, ty, x + w * v, ty, GOLD, 4, cap="round")
    s.circle(x + w * v, ty, 6, fill=s.lin([(0, "#f2efe9"), (1, "#b5b0a7")]), stroke=EDGE, sw=1)


def piano_panel(s, x=871, y=36, w=240, h=611):
    lacquer(s, x, y, w, h)
    ix, iw = x + 14, w - 28
    heading(s, ix, y + 26, iw, "The piano")
    s.text(ix, y + 44, "Finishes: black, white, walnut,", 11, DIM, SANS, 400)
    s.text(ix, y + 58, "rosewood, maple", 11, DIM, SANS, 400)
    s.text(ix, y + 82, "Lid", 12, LABEL, SANS, 600)
    lid_view(s, ix + 24, y + 76, iw - 24, 76)
    heading(s, ix, y + 168, iw, "Perspective", note="the mics", size=12.5)
    s.text(ix, y + 188, "Where you listen", 12, LABEL, SANS, 500)
    s.text(ix + iw, y + 188, "35 %", 12, INK, MONO, 500, "end")
    stage_view(s, ix + 4, y + 188, iw - 8)
    s.text(ix, y + 266, "The mics in the mixer", 11.5, LABEL, SANS, 600)
    mic_faders(s, ix, y + 276, iw)
    s.text(ix, y + 384, "Room and Mechanics are their own faders.", 11, DIM, SANS, 400)
    s.text(ix + iw, y + 410, "Open the mixer ›", 12, LINK, SANS, 600, "end")
    heading(s, ix, y + 442, iw, "Pedals", note="controllers 64 · 67", size=12.5)
    slider(s, ix, y + 464, iw, "Sustain", PEDAL_NOW, "40 %")
    slider(s, ix + 0, y + 494, iw / 2 - 8, "Soft", UNA, "100 %")
    slider(s, ix + iw / 2 + 8, y + 494, iw / 2 - 8, "Dampers", DAMPER, "100 %")
    if h >= 600:  # the full column (A); B's shorter column leaves the curve to its pedals' words
        s.text(ix, y + 530, "Dampers against the pedal", 11, DIM, SANS, 400)
        dampers_curve(s, ix, y + 536, iw, 50)


# ------------------------------------------------------------------ the scene card, the keys, the fallboard
def scene_card(s, theme, x=256, y=36, w=607, h=430):
    """The scene in a lacquered frame with a gold hairline round the picture; the title above."""
    lacquer(s, x, y, w, h)
    heading(s, x + 14, y + 19, w - 28, "The piano and its room", size=12.5)
    s.rect(x + 3, y + 25, w - 6, 401, 3, fill="#000000")
    scene(s, theme, x + 5, y + 26)
    s.rect(x + 3.5, y + 25.5, w - 7, 398, 3, fill="none", stroke=GOLD, sw=1, op=0.55)


def keyboard(s, x0, y, x1, h, lo=36, n_white=36):
    """The docked keyboard as the piano's: the lacquer cheeks, the red key-slip felt, the keys."""
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(LAQ, "#000000", 0.35) if THEME != "paper" else "#d9d4cb")
    s.rect(x0 + 4, y + 2, x1 - x0 - 8, 3, 1, fill=FELT)
    ky, kh = y + 5, h - 7
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        s.rect(x0 + 4 + i * wk + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))]))
    for i in range(n_white - 1):
        if i % 7 in (2, 6):
            continue
        s.rect(x0 + 4 + (i + 1) * wk - wk * 0.3, ky, wk * 0.6, kh * 0.6, 1.5,
               fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.2)), (1, KEY_B)]))


def fallboard(s, x=256, y=520, w=607, h=127):
    """Hammer · Resonance · Output on one lacquered fallboard, gold rules between; Hardness the
    hero; every knob at its real turn, default notch and today's modulation ring."""
    lacquer(s, x, y, w, h)
    secs = (("Hammer", x, 250), ("Resonance", x + 250, 222), ("Output", x + 472, 135))
    for name, sx, sw_ in secs:
        s.text(sx + 14, y + 18, name, 12.5, GOLD_T, SANS, 600, track=0.03)
        if sx > x:
            s.line(sx, y + 10, sx, y + h - 10, GOLD, 0.9, op=0.55)
    top = y + 24
    cell(s, x + 48, top, "Hardness", 20, "0", "%")
    cell(s, x + 132, top + 4, "Dynamics", 15, "100", "%")
    cell(s, x + 208, top + 4, "Velocity curve", 15, "1.00", "", ww=56)
    for cx, lab, v, u in ((x + 290, "Sympathy", "100", "%"), (x + 368, "Soundboard", "100", "%"), (x + 440, "Decay", "100", "%")):
        cell(s, cx, top + 4, lab, 15, v, u)
    for cx, lab, v, u in ((x + 508, "Tilt", "+0.0", "dB"), (x + 574, "Gain", "+4.8", "dB")):
        cell(s, cx, top + 4, lab, 15, v, u)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    source(s, 8, 36, 244, 611)
    scene_card(s, theme, 256, 36)
    keyboard(s, 256, 472, 863, 42)
    fallboard(s)
    piano_panel(s, 871, 36, 240, 611)
    return s


def option_b():
    """«Sala»: the scene the hero at the top left, the source as a strip of cards under it,
    the piano's settings in a lacquered column, the knobs along the keys."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    lacquer(s, 8, 34, 615, 410)
    scene(s, "slate", 17, 40)
    lacquer(s, 8, 450, 615, 88)
    heading(s, 20, 468, 590, "Source", note="All · Recorded · Modelled")
    cards = [("Chorda 2", "modelled"), ("Salamander", "742 MB"), ("Accurate-Sal.", "785 MB"),
             ("bitKlavier", "2.8 GB"), ("Old Piano FB", "40 MB")]
    for i, (n, sub) in enumerate(cards):
        cx = 20 + i * 119
        on = i == 0
        s.rect(cx, 478, 111, 50, 5, fill=ROW_ON if on else mix(LAQ, "#000000", 0.25), stroke=GOLD if on else EDGE, sw=1)
        s.text(cx + 10, 498, n, 12, INK, SANS, 600)
        s.text(cx + 10, 516, sub, 11, DIM, SANS, 400)
    piano_panel(s, 631, 34, 480, 504)
    lacquer(s, 8, 544, 1103, 58)
    for i, (lab, v, u) in enumerate((("Hardness", "0", "%"), ("Dynamics", "100", "%"), ("Velocity curve", "1.00", ""),
                                     ("Sympathy", "100", "%"), ("Soundboard", "100", "%"), ("Decay", "100", "%"),
                                     ("Tilt", "+0.0", "dB"), ("Gain", "+4.8", "dB"))):
        cx = 60 + i * 136
        t = T[lab]
        knob(s, cx, 573, 13, t[0], t[1], mod=t[2] if len(t) > 2 else None)
        s.text(cx + 24, 569, lab, 11.5, LABEL, SANS, 600)
        s.text(cx + 24, 586, f"{v} {u}".strip(), 11.5, INK, MONO, 500)
    keyboard(s, 8, 608, 1111, 42, n_white=52, lo=24)
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast7.py."""
    return [
        ("label on lacquer", LABEL, LAQ, "text"), ("dim words on lacquer", DIM, LAQ, "text"),
        ("dim words on lacquer's foot", DIM, mix(LAQ, "#000000", FOOT_SHADE), "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("gold rule / arc on lacquer", GOLD, LAQ, "ui"), ("gold value arc on lacquer", GOLD, mix(LAQ, "#000000", 0.1), "ui"),
        ("violet modulation ring", MOD, LAQ, "ui"), ("track on lacquer", TRACK, LAQ, "decor"),
        ("knob rim on skirt", RIM, SKIRT, "ui"), ("gold pointer on the knob's top", GOLD_T,
                                                  mix(SKIRT, "#ffffff", 0.08) if THEME != "paper" else "#fbfaf7", "ui"),
        ("chosen tab word", INK, TAB_ON, "text"), ("tab word", DIM, mix(TAB, "#000000", 0.25) if THEME != "paper"
                                                   else mix(TAB, "#000000", 0.06), "text"),
        ("chosen row title", INK, ROW_ON, "text"), ("chosen row note", DIM, ROW_ON, "text"),
        ("pill word", INK, TAB, "text"), ("mixer link", LINK, LAQ, "text"),
        ("dampers' curve on its well", INK if THEME != "paper" else "#2b2721", WELL, "ui"),
        ("the pedal's dot on its well", GOLD, WELL, "ui"), ("the gold degrees", GOLD_T, LAQ, "text"),
        ("fader word", LABEL, LAQ, "text"),
        ("felt on the cheek", FELT, mix(LAQ, "#000000", 0.35) if THEME != "paper" else "#d9d4cb", "decor"),
    ]


TEXT = dict(
    hoy_es="La escena del piano en el centro (aprobada en la ronda 40) entre una lista de fuentes con nombres que se "
           "parten en dos renglones y un panel de deslizadores finos (tapa, perspectiva, cinco barras de micrófonos, "
           "pedales); abajo tres tarjetas con perillas chicas. Correcto, pero sin la personalidad del piano.",
    piel_es="Se conserva: la laca negra del piano (blanca en el tema claro), el oro del arpa de hierro, el fieltro "
            "rojo de los martillos, perillas negras con línea dorada, el nombre en placa dorada. La escena del piano y "
            "su sala es la de hoy, sin tocar: se dibuja con el mismo motor.",
    A_es="La escena queda donde está y del mismo tamaño, en un marco de laca con un filete de oro. Todo lo de alrededor "
         "se vuelve del piano: la lista de fuentes en filas tranquilas (el nombre entero, debajo la licencia y el "
         "tamaño en una sola línea); el panel del piano con dibujos que son los controles — la tapa vista de lado a "
         "escala (36° con el palo largo) con su punta como tirador, dónde escuchas a lo largo del escenario "
         "(martillos, pianista, público), los cinco micrófonos como faders, los pedales y la curva de los apagadores "
         "con la ley de la voz; abajo, una tapa de teclado de laca con Martillo · Resonancia · Salida y Dureza como "
         "protagonista.",
    B_es="La escena arriba a la izquierda, la fuente como una tira de tarjetas debajo, el panel del piano en una "
         "columna ancha y las perillas en fila sobre el teclado.",
    why_es="A respeta lo que aprobaste (la escena, su tamaño y sus menús) y le da al resto el carácter del piano con "
           "controles más grandes y dibujos que dicen lo que hacen; B pierde la lista completa de fuentes.",
    fault_en="the scene (approved in round 40) between a source list whose names wrap onto two lines and a panel of "
             "thin sliders (lid, perspective, five mic bars, pedals); three cards of small knobs below — sound, but "
             "without the piano's personality",
    A_en="«Music desk»: the scene where it is, at today's size, in a lacquered frame with a gold hairline; round it "
         "everything made the piano's own — the source list as calm rows (the whole name, then licence and size on "
         "one line); the piano's panel as drawings that are the controls (the lid from the side to scale, 36° on the "
         "full stick, its tip the handle; where you listen along the stage — hammers, player, audience; the five mics "
         "as faders; the pedals and the dampers' curve from the voice's law); under the keys one lacquered fallboard "
         "with Hammer · Resonance · Output and Hardness the hero",
    B_en="«Hall»: the scene top left, the source as a strip of cards under it, the piano's panel in one wide column, "
         "the knobs in a row over the keys",
    why_en="A keeps what the owner approved (the scene, its size and its menus) and gives the rest the piano's "
           "character with larger controls and drawings that show what they do; B loses the full source list",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the scene in place in a lacquered frame; the source rows; the lid, the stage and the "
                  "mic faders drawn; the pedals and the dampers' curve; one fallboard for the knobs"],
         still=["the lid drawing ran over the panel's heading", "the size pills cut «CC BY 3.0»",
                "the fallboard's section names sat on the knobs' names", "the mic names collided"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the lid drawn to scale in its own box (96 px, 36° at full stick, 18° short, closed) with its three "
                  "stops named where the tip passes, the tip the handle",
                  "the source column 228 → 244 px (the piano's panel 256 → 240): a licence and its size pill on one "
                  "line, no name wraps",
                  "the fallboard re-laid on one grid: section names in gold over their own knobs, Hardness the hero",
                  "the five mics as the mixer's faders lying down, one row each (name, slot, cap, value)",
                  "the finishes on two lines inside the panel"],
         still=["measure2 saw only the knobs' bodies (30 px): the track is a path"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the knobs' 270° track drawn as a dashed circle (renders the same; measure2 counts it): every knob "
                  "43 px visible, Hardness 53; Paper's track darkened to stand 1.9:1 off the white lacquer",
                  "the mic faders' 0 dB on the mixer's own law (views/mixer_look.rs: 0 dB at 84 % of the travel, +6 at "
                  "the end)",
                  "contrast: Paper's lacquer shades 6 % to its foot (was 18 %, the dim words fell to 4.25:1)",
                  "Spanish measured: «pianos reales · paquetes libres» needs 151 px — the group's note on its own "
                  "line; long knob names use the locale's short forms (Curva, Tabla)",
                  "the list scrolls as today's: the rows clipped under a fade at the foot, Helsinki 1967 Pro showing "
                  "under the fold",
                  "compared with today's 200 % shot control by control: the source (tabs, both groups, Chorda 2, "
                  "previous models, five packs with their sizes, two pages, on disk, Manage…), the scene with its "
                  "four menus untouched, the keys, the lid and its stops, where you listen with its three places, "
                  "the five mics and their note, Open the mixer, the pedals (Sustain 40 %, Soft, Dampers) and the "
                  "dampers' curve with up / half pedal / down, Hammer · Resonance · Output with every value, today's "
                  "violet rings on Hardness, Sympathy, Soundboard and Decay, Gain's arc from 0 dB, every default's "
                  "notch; the keyboard's octave names dropped (today's docked keys have none)",
                  "measure2 in Slate, Paper and Night: nothing over data; smallest text 11 px; knobs 43 px, Hardness "
                  "53; densest 200 × 200 the keyboard under the scene's menus (37 items against a median of 10), "
                  "earned"],
         still=["the scene is today's render, cropped from today's 200 % shot in the same theme and placed at its "
                "size: nothing on the piano or its menus changed; in code it is the scene renderer itself",
                "differs from today on purpose: the lid, where you listen and the mics are drawings that are the "
                "controls (today thin sliders and bars); the mics' faders follow the mixer's law (today's bar was "
                "full at 0 dB); the Recorded note sits on its own line; Soft and Dampers share a row",
                "new strings: «on the strings» (the dampers' curve) and the lid's degrees",
                "for code: the lid's tip and the stage's dot drag their parameters; the faders are the instrument "
                "mixer's own levels"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the coordinator, 2026-12-21: «scene now from the 100 % shot, as a user sees it» — the renderer frames "
                  "the piano by pixel size, so the halved 200 % crop showed it larger and closer than a 100 % window "
                  "does; the scene is now today's 100 % shot cropped pixel for pixel (597 × 397) in each theme, in the "
                  "same frame; no 2× detail crop includes it",
                  "measure2 re-run in Slate, Paper and Night"],
         still=[]),
]
PASSES[-1]['still'] = PASSES[-2]['still']


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (855, 36, 1111, 400), "Slate: la tapa, dónde escuchas, los micrófonos"),
                     ("slate", (8, 36, 236, 400), "Slate: la fuente"),
                     ("paper", (855, 400, 1111, 650), "Paper: los pedales"),
                     ("night", (240, 466, 847, 650), "Night: el teclado y la tapa del teclado")],
                    note="Misma ventana (1119 × 680) y marco real; la escena del piano es la de hoy, tomada píxel a píxel de la captura al 100 % (los detalles al 200 % no la incluyen).")


if __name__ == "__main__":
    main()
