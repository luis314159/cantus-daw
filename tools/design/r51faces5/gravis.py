"""Gravis (the bass, 1040 × 680) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/instruments.rs GRAVIS): a bass amplifier — black Tolex
(Material::Tolex), a deep blue pilot light (accent 222°) and a red second voice (accent2 356°),
chicken-head pointers over printed scales (KnobShape::ChickenHead), the string on a scope
(Display::Scope: dark in every theme), lettering in tracked capitals.

A «El bajo» (pick): the bass itself from above across the whole window, its length to scale —
    bridge, the two pickups, the pluck, neck, frets and nut — with the string that sounds lit
    from the bridge to the finger and drawn in the shape the pluck gives it; the pluck and the
    pickups are its handles. Under it, left, what the pickups hear: the 24 partials as a comb
    (gravis_string's law: comb(n, pluck)/n · |Σ level · sin(nπ·pickup)|) with the pluck's and
    each pickup's notches marked, and the pickups' own knobs (Bridge, Neck, Tone — the hero);
    right, the amplifier's faceplate: Playing, Strings, Sustain (the second hero), Output.
    The engine is the first switch on the Tolex: 808 and Synth change the glass and the plate.
B «Escalera»: the partials as a ladder over the whole window — 24 rungs with their notches —
    and every control in a column beside it; the bass only as a thin line.
"""
import math

from common5 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "gravis"
NAME_ES = "Gravis (bajo)"
DIRS = {"A": "«El bajo»", "B": "«Escalera»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(CASE_GRAIN=0.72, PLATE_GRAIN=0.17, TRACK="#5b626d",
                  CASE="#18191c", CASE_HI="#222327", GRAIN="#0b0c0d", PLATE="#30343b", PLATE_EDGE="#08090a",
                  LABEL="#eef1f6", DIM="#bcc4cf", INK="#f6f8fb", ACC="#8fb0ff", ACC_T="#a9c3ff", RED_T="#ffa3ad",
                  WELL="#0c0d10", WELL_EDGE="#000000", SKIRT="#c8ccd2", SKIRT_LO="#8b9097", RIM="#e6e9ee",
                  HEADC="#15161a", LINE="#ffffff", SCALE="#cdd3dc", SEG="#1b1d21", SEG_ON="#2f4a86", SHADE=0.5,
                  KEY_W="#eef0f3", KEY_B="#141519", LIT="#7ea2ff"),
    "paper": dict(CASE_GRAIN=0.84, PLATE_GRAIN=0.45, TRACK="#a9afb8",
                  CASE="#d3d6da", CASE_HI="#dee0e4", GRAIN="#b7bbc1", PLATE="#eef0f3", PLATE_EDGE="#8e949c",
                  LABEL="#1a1d22", DIM="#4d5560", INK="#111318", ACC="#1c4bc4", ACC_T="#1c4bc4", RED_T="#b2152f",
                  WELL="#ffffff", WELL_EDGE="#8a9099", SKIRT="#dfe2e6", SKIRT_LO="#a9aeb5", RIM="#3b4047",
                  HEADC="#1b1d21", LINE="#ffffff", SCALE="#383e47", SEG="#dadde2", SEG_ON="#c9d6f6", SHADE=0.18,
                  KEY_W="#fbfbfc", KEY_B="#23262b", LIT="#4f7bea"),
    "night": dict(CASE_GRAIN=1.0, PLATE_GRAIN=0.28, TRACK="#4a515c",
                  CASE="#0d0e10", CASE_HI="#15161a", GRAIN="#050506", PLATE="#1c1f25", PLATE_EDGE="#000000",
                  LABEL="#e4e8ee", DIM="#a9b1bc", INK="#f0f3f8", ACC="#8fb0ff", ACC_T="#a9c3ff", RED_T="#ff9aa5",
                  WELL="#060709", WELL_EDGE="#000000", SKIRT="#a4a9b1", SKIRT_LO="#6a6f77", RIM="#c6cbd2",
                  HEADC="#0c0d10", LINE="#ffffff", SCALE="#aab1bb", SEG="#101216", SEG_ON="#25407a", SHADE=0.6,
                  KEY_W="#d8dbe0", KEY_B="#0c0d10", LIT="#7ea2ff"),
}
# The scope: dark in every theme, a step deeper at night.
GLASS_T = {
    "slate": dict(GL="#0c1220", GL_EDGE="#465169", GL_INK="#eef3fc", GL_DIM="#aab8cf", GL_GRID="#1f2a3d",
                  WIRE="#7f8ca3", BODY="#1a2438", BODY_LINE="#5e6f8f", STEEL="#d3d8e0", BLUE="#8fb4ff", RED="#ff8d99", KNOCK="#ffd3a6"),
    "paper": dict(GL="#101827", GL_EDGE="#6b7790", GL_INK="#eef3fc", GL_DIM="#aab8cf", GL_GRID="#223049",
                  WIRE="#8592a9", BODY="#1d283d", BODY_LINE="#64759a", STEEL="#d3d8e0", BLUE="#8fb4ff", RED="#ff8d99", KNOCK="#ffd3a6"),
    "night": dict(GL="#070b14", GL_EDGE="#353f54", GL_INK="#e6ecf7", GL_DIM="#a1afc6", GL_GRID="#18212f",
                  WIRE="#76839a", BODY="#121a29", BODY_LINE="#4f5f7e", STEEL="#c6ccd5", BLUE="#93b6ff", RED="#ff8d99", KNOCK="#ffd3a6"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])
    globals().update(GLASS_T[theme])


use("slate")

# The unit's state on the boards (today's shot, bass.preset.j_bridge): the String engine, five
# strings in standard tuning on an 864 mm scale with 21 frets; a D2 (73.42 Hz) at fret 5 of the
# A string; the pluck 95 mm from the bridge, single coils at 60 mm (100 %) and 159 mm (35 %);
# hardness 65 %, mute 0 %, noises 30 %, brightness 60 %, tone 100 %, fret buzz 30 %, sustain
# 6.00 s, let go 150 ms, drive 0 %, sub 0 %, glide 60 ms.
SCALE_MM, FRETS, FRET, PLUCK, PU1, PU2, L1, L2 = 864.0, 21, 5, 95.0, 60.0, 159.0, 1.0, 0.35
STRINGS = [("G2", 43, 1.1), ("D2", 38, 1.6), ("A1", 33, 2.0), ("E1", 28, 2.6), ("B0", 23, 3.3)]  # top to bottom
NOTE_HZ = 73.42


def fret_mm(k, scale=SCALE_MM):
    """The vibrating length when fret k is held (gravis_string::fret_mm)."""
    return scale * 2 ** (-k / 12)


VIB = fret_mm(FRET)


def b_stiff():
    """The stiffness of the note played: b_open(A1) at the open string, over the shorter length."""
    return 4.4e-4 * 2 ** (-(33 - 28) / 5.2) * (SCALE_MM / VIB) ** 2


def partial_db(n, pluck=PLUCK, l1=L1, l2=L2):
    """The display's law (gravis_string): what the pickups hear of partial n, before the 0 dB."""
    bp = pluck / VIB
    a = abs(math.sin(n * math.pi * bp)) / n
    p = abs(sum(lv * math.sin(n * math.pi * u / VIB) for lv, u in ((l1, PU1), (l2, PU2)) if u < VIB))
    return 20 * math.log10(max(a * p, 1e-9))


def ladder(n_max=24, floor=-48.0):
    """24 partials, the loudest at 0 dB, floored at −48."""
    lv = [partial_db(n) for n in range(1, n_max + 1)]
    top = max(lv)
    return [max(v - top, floor) for v in lv]


def notches(mm, n_max=24.5):
    """Where sin(nπβ) is zero: the partials a point of the string cannot sound or hear."""
    b = mm / VIB
    k, out = 1, []
    while k / b < n_max:
        out.append(k / b)
        k += 1
    return out


def stretch_ct(n):
    b = b_stiff()
    return 1200 * math.log2(math.sqrt(1 + b * n * n) / math.sqrt(1 + b))


# ------------------------------------------------------------------ parts
def case(s):
    """Black Tolex (Material::Tolex): a pebbled ground with one soft sheen from above."""
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (0.5, CASE), (1, CASE)]))
    vinyl(s, 0, HEAD, W, H - HEAD - FOOT, 0, CASE_GRAIN)


def vinyl(s, x, y, w, h, r, op):
    """Material::Tolex: the pebbled vinyl of today's face, lit from the upper left. It only shades what is
    under it; `op` is how strongly (measured to today's own spread of greys)."""
    f = s.uid("vy")
    s.defs.append(f'<filter id="{f}" x="0" y="0" width="1" height="1" color-interpolation-filters="sRGB">'
                  '<feTurbulence type="fractalNoise" baseFrequency="0.26 0.32" numOctaves="2" seed="8" result="n"/>'
                  '<feDiffuseLighting in="n" surfaceScale="2.6" diffuseConstant="1" lighting-color="#ffffff" result="l">'
                  '<feDistantLight azimuth="235" elevation="30"/></feDiffuseLighting>'
                  '<feComposite in="l" in2="SourceAlpha" operator="in"/></filter>')
    s.raw(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="#808080" filter="url(#{f})" '
          f'opacity="{op}" style="mix-blend-mode:overlay"/>')


def plate(s, x, y, w, h, r=6):
    """The amplifier's faceplate (Plate::Badge): anodised, a bright bevel, four screws' shadows."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.08)), (0.3, PLATE),
                                      (1, mix(PLATE, "#000000", 0.10))]), stroke=PLATE_EDGE, sw=1)
    vinyl(s, x + 1, y + 1, w - 2, h - 2, r - 1, PLATE_GRAIN)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.18 if THEME != "paper" else 0.8)


def head(s, x, y, text, size=11.5, ink=None):
    """The skin's lettering: tracked capitals, semi-bold, condensed."""
    s.text(x, y, text.upper(), size, ink or LABEL, COND, 600, track=0.14)


def knob(s, cx, cy, r, v, d=0.0, tight=False):
    """A chicken-head (KnobShape::ChickenHead) as the kit paints it: the track with the value's arc from the
    default, the default's notch where it is not an end, the printed scale, a spun skirt, the bakelite head
    with its white line. `tight` leaves out the track and shortens the scale (the macros' band)."""
    for i in range(11):
        a = ang(i / 10)
        long = i in (0, 5, 10)
        x0, y0 = pt(cx, cy, r + (6.4 if not tight else 1.2), a)
        x1, y1 = pt(cx, cy, r + ((9.2 if long else 8) if not tight else (2.8 if long else 2.2)), a)
        s.line(x0, y0, x1, y1, SCALE, 1.5 if long else 1.0, op=1 if long else 0.75)
    if not tight:
        s.path(arc(cx, cy, r + 3.6, A0, A1), stroke=TRACK, sw=2.6, extra=' stroke-linecap="round"')
        if 0.01 < d < 0.99:
            x0, y0 = pt(cx, cy, r + 5.6, ang(d))
            x1, y1 = pt(cx, cy, r + 10.6, ang(d))
            s.line(x0, y0, x1, y1, LABEL, 2.6)
        if abs(v - d) > 0.002:
            s.path(arc(cx, cy, r + 3.6, ang(min(v, d)), ang(max(v, d))), stroke=ACC, sw=3.0,
                   extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.6, r, fill="#000", op=0.55, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r, fill=SKIRT_LO)
    s.circle(cx, cy, r - 1.2, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.35)), (0.55, SKIRT), (1, SKIRT_LO)]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    a = ang(v)
    n = a + math.pi / 2
    w, tail = r * 0.36, r * 0.62
    tip = pt(cx, cy, r - 1.5, a)
    b = [pt(cx, cy, w, n), pt(cx, cy, w, n + math.pi)]
    t0 = (cx + tail * math.cos(a + math.pi) + w * 0.72 * math.cos(n), cy + tail * math.sin(a + math.pi) + w * 0.72 * math.sin(n))
    t1 = (cx + tail * math.cos(a + math.pi) - w * 0.72 * math.cos(n), cy + tail * math.sin(a + math.pi) - w * 0.72 * math.sin(n))
    s.poly([tip, b[0], t0, t1, b[1]], fill=s.lin([(0, mix(HEADC, "#ffffff", 0.18)), (1, HEADC)]), closed=True,
           stroke=mix(HEADC, "#000000", 0.5), sw=0.8)
    x0, y0 = pt(cx, cy, r * 0.10, a)
    s.line(x0, y0, tip[0], tip[1], LINE, max(1.8, r * 0.08))
    s.circle(cx, cy, r * 0.10, fill=mix(HEADC, "#ffffff", 0.3))


def vwell(s, cx, y, w, value, unit, size=12, h=20):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
    x0 = cx - (vw + 4 + uw) / 2
    s.text(x0, y + h / 2 + 4.3, value, size, INK, MONO, 500)
    s.text(x0 + vw + 4, y + h / 2 + 4.3, unit, 11, DIM, SANS, 500)


def turn(v, lo, hi):
    """Where a logarithmic parameter stands on its knob."""
    return math.log(v / lo) / math.log(hi / lo)


def cell(s, cx, top, label, r, v, value, unit, size=11.5, d=0.0):
    """Label, knob, value — the value's baseline the same for every size of knob in a row."""
    s.text(cx, top + 8, label, size, LABEL, SANS, 600, "middle")
    cy = top + 49
    knob(s, cx, cy, r, v, d)
    ww = max(58, tw(value, 12, MONO, 500) + tw(unit, 11, SANS, 500) + 18)
    vwell(s, cx, top + 84, ww, value, unit)
    return cy


def pilots(s, x, y, w, words, chosen, row=19):
    """A choice of four as an amplifier's channel lamps: one lit in the pilot's blue."""
    s.rect(x, y, w, row * len(words) + 6, 5, fill=SEG, stroke=PLATE_EDGE, sw=0.9)
    for i, word in enumerate(words):
        on = i == chosen
        yy = y + 3 + i * row
        if on:
            s.rect(x + 3, yy, w - 6, row, 3, fill=SEG_ON)
        lamp(s, x + 12, yy + row / 2, on)
        s.text(x + 21, yy + row / 2 + 4.2, word, 11.5, INK if on else DIM, SANS, 600 if on else 500)


def lamp(s, cx, cy, on, r=3.4):
    if on:
        s.circle(cx, cy, r + 3, fill=ACC, op=0.28)
    s.circle(cx, cy, r, fill=ACC if on else mix(SEG, "#7b8796", 0.35), stroke="#05070b", sw=0.7)
    if on:
        s.circle(cx - r * 0.3, cy - r * 0.35, r * 0.35, fill="#ffffff", op=0.9)


def switch(s, x, y, words, chosen, cw, h=26, marks=None):
    """A row of positions, the chosen one lit with its lamp; `marks` draws a small picture first."""
    s.rect(x, y, cw * len(words), h, 5, fill=SEG, stroke=PLATE_EDGE, sw=0.9)
    for i, word in enumerate(words):
        on = i == chosen
        sx = x + i * cw
        if on:
            s.rect(sx + 2, y + 2, cw - 4, h - 4, 3.5, fill=SEG_ON)
            s.rect(sx + 2, y + 2, cw - 4, 2.2, 1, fill=ACC)
        off = 0
        if marks:
            marks[i](s, sx + 17, y + h / 2, INK if on else DIM)
            off = 12
        s.text(sx + cw / 2 + off, y + h / 2 + 4.3, word, 11.5, INK if on else DIM, SANS, 600 if on else 500, "middle")


def m_808(s, x, y, c):
    pts = [(x - 9 + i * 0.75, y - 6 * math.exp(-i / 9) * math.cos(i * 0.95 / (1 + i * 0.03))) for i in range(25)]
    s.poly(pts, stroke=c, sw=1.4)


def m_saw(s, x, y, c):
    s.path(f"M{x - 9},{y + 5} L{x - 1},{y - 5} L{x - 1},{y + 5} L{x + 8},{y - 5} L{x + 8},{y + 5}", stroke=c, sw=1.4)


def m_string(s, x, y, c):
    s.line(x - 10, y - 4, x - 10, y + 6, c, 1.4)
    s.path(f"M{x - 10},{y + 2} L{x - 4},{y - 5} L{x + 10},{y + 2}", stroke=c, sw=1.4)


# ------------------------------------------------------------------ the bass (the glass across the window)
GX0, GY0, GX1, GY1 = 12, 68, 1028, 276
NIGHT_BLOOM = 0.10
XB, K, KW, YC = 166, 0.862, 1.50, 180      # the bridge, px a mm along the string, across it (×1.74), the axis
xm = lambda mm: XB + mm * K                # a point mm from the bridge


def half_span(mm):
    """Half the strings' spread at mm from the bridge: 19 mm a string at the bridge, 9 at the nut."""
    return (19.0 + (9.0 - 19.0) * mm / SCALE_MM) * 2 * KW


def string_y(i, mm):
    return YC + (i - 2) / 2 * half_span(mm)


def neck_half(mm):
    return half_span(mm) + 8.0


def glass(s, x0, y0, x1, y1, bloom=(0.4, 0.5, 0.6)):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, 8, fill="#000", op=SHADE)
    s.rect(x0, y0, x1 - x0, y1 - y0, 8, fill=GL_EDGE)
    s.rect(x0 + 2.5, y0 + 2.5, x1 - x0 - 5, y1 - y0 - 5, 6, fill=s.lin([(0, mix(GL, "#ffffff", 0.05)), (1, GL)]))
    if THEME == "night":
        cx, cy, r = bloom
        s.rect(x0 + 2.5, y0 + 2.5, x1 - x0 - 5, y1 - y0 - 5, 6,
               fill=s.rad([(0, BLUE, NIGHT_BLOOM), (0.6, BLUE, 0.03), (1, BLUE, 0)], cx=cx, cy=cy, r=r))
        s.rect(x0 + 3, y0 + 3, x1 - x0 - 6, y1 - y0 - 6, 5.5, fill="none", stroke=BLUE, sw=0.8, op=0.22)


def bass(s):
    """The instrument from above: body, pickguard, bridge, pickups, fingerboard with its frets and
    dots, the nut; the strings by gauge; the string that sounds lit to the finger, in the shape the
    pluck gives it; the pluck and the pickups are handles (their marks on the board's edges)."""
    x0, x1, y0, y1 = GX0 + 2.5, GX1 - 2.5, GY0 + 2.5, GY1 - 2.5
    clip = s.clip(f'<rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{y1 - y0}" rx="6"/>')
    s.open(clip=clip)
    # the body: its tail bulge at the left, the two horns either side of the neck, off the glass above and below
    t, b = y0 - 30, y1 + 30
    joint = xm(fret_mm(17))
    nh = neck_half(fret_mm(17))
    body = (f"M{xm(-150)},{YC} C{xm(-150)},{YC - 70} {xm(-120)},{t} {xm(-60)},{t} L{xm(180)},{t} "
            f"C{xm(260)},{t} {xm(330)},{y0 + 2} {xm(392)},{y0 + 8} C{xm(412)},{y0 + 12} {xm(400)},{YC - nh - 14} {joint},{YC - nh} "
            f"L{joint},{YC + nh} C{xm(350)},{YC + nh + 10} {xm(368)},{y1 - 6} {xm(330)},{y1 - 4} "
            f"C{xm(260)},{y1 + 2} {xm(220)},{b} {xm(140)},{b} L{xm(-60)},{b} C{xm(-120)},{b} {xm(-150)},{YC + 70} {xm(-150)},{YC} Z")
    s.path(body, fill=s.lin([(0, mix(BODY, "#ffffff", 0.05)), (1, BODY)]), stroke=BODY_LINE, sw=1.4)
    # bridge
    bw = half_span(0) + 16
    s.rect(xm(-46), YC - bw, 46 * K + 4, 2 * bw, 3, fill=s.lin([(0, "#8a929e"), (1, "#4b525d")], x2=1, y2=0),
           stroke="#20252d", sw=0.8)
    for i in range(5):
        y = string_y(i, 0)
        s.rect(xm(-26), y - 5, 26 * K, 10, 1.5, fill="#b9c0ca", stroke="#3a414b", sw=0.7)
    # the fingerboard, over the body to its end past the last fret
    e = fret_mm(FRETS) - 14
    s.path(f"M{xm(e)},{YC - neck_half(e)} L{xm(SCALE_MM)},{YC - neck_half(SCALE_MM)} L{xm(SCALE_MM)},{YC + neck_half(SCALE_MM)} "
           f"L{xm(e)},{YC + neck_half(e)} Z", fill=mix(GL, "#6a7a95", 0.20), stroke=BODY_LINE, sw=1.1)
    # the headstock runs off the glass
    s.path(f"M{xm(SCALE_MM)},{YC - neck_half(SCALE_MM)} C{xm(890)},{YC - neck_half(SCALE_MM)} {xm(900)},{YC - 52} {xm(940)},{YC - 58} "
           f"L{x1 + 10},{YC - 62} L{x1 + 10},{YC + 40} L{xm(940)},{YC + 36} C{xm(905)},{YC + 34} {xm(890)},{YC + neck_half(SCALE_MM)} "
           f"{xm(SCALE_MM)},{YC + neck_half(SCALE_MM)} Z", fill=BODY, stroke=BODY_LINE, sw=1.1)
    s.rect(xm(SCALE_MM) - 1.5, YC - neck_half(SCALE_MM), 4, 2 * neck_half(SCALE_MM), 1, fill="#e9edf4")
    for k in range(1, FRETS + 1):
        x = xm(fret_mm(k))
        h_ = neck_half(fret_mm(k))
        s.line(x, YC - h_ + 1, x, YC + h_ - 1, WIRE, 1.5)
    for k in (3, 5, 7, 9, 12, 15, 17, 19, 21):
        mid = (fret_mm(k) + fret_mm(k - 1)) / 2
        for dy in ((-0.5, 0.5) if k == 12 else (0,)):
            s.circle(xm(mid), YC + dy * half_span(mid) * 1.1 + (half_span(mid) * 0.25 if k != 12 else 0), 2.6,
                     fill=mix(WIRE, GL, 0.3))
    # the pickups' covers (single coils, 18 mm wide), lit as the handles they are, each at its level
    for mm, lv in ((PU1, L1), (PU2, L2)):
        h_ = half_span(mm) + 18
        s.rect(xm(mm) - 9 * K - 2, YC - h_, 18 * K + 4, 2 * h_, 6, fill="#0a0e16", stroke=BLUE, sw=1.6)
        s.rect(xm(mm) - 9 * K + 0.5, YC - h_ + 2.5, 18 * K - 1, 2 * h_ - 5, 4, fill=BLUE, op=0.10 + 0.34 * lv)
        for i in range(5):
            for d in (-0.22, 0.22):
                s.circle(xm(mm), string_y(i, mm) + d * 19 * KW, 1.9, fill=STEEL)
    # strings, by gauge; the played one lit from the finger to the bridge
    for i, (_n, _m, g) in enumerate(STRINGS):
        a, z = (xm(0), string_y(i, 0)), (xm(SCALE_MM), string_y(i, SCALE_MM))
        s.line(a[0], a[1], z[0], z[1], STEEL if i != 2 else mix(STEEL, GL, 0.35), max(1.1, g * 0.95), op=0.9)
    s.close()
    return x0, x1


AMP = 15.0      # the shape's height at the pluck, px (its height is not to scale; its corner is)


def sounding(s):
    """The string that sounds, from the bridge to the finger at fret 5, pulled into a corner at the
    pluck; the pluck's handle over the strings, the pickups' under them, the finger on the board."""
    i = 2
    ys = string_y(i, 0)
    xp, xf = xm(PLUCK), xm(VIB)
    yp, yf = string_y(i, PLUCK), string_y(i, VIB)
    data_open(s)
    s.poly([(xm(0), ys), (xp, yp - AMP), (xf, yf), (xp, yp + AMP)], fill=BLUE, op=0.16, closed=True)
    s.path(f"M{xm(0)},{ys} L{xp},{yp + AMP} L{xf},{yf}", stroke=BLUE, sw=1, op=0.65,
           extra=' stroke-dasharray="4 3"')
    s.poly([(xm(0), ys), (xp, yp - AMP), (xf, yf)], stroke=BLUE, sw=2.6)
    data_close(s)
    s.circle(xf, yf, 8, fill=BLUE, op=0.25)
    s.circle(xf, yf, 5, fill=BLUE, stroke="#ffffff", sw=1.2)


def marks(s):
    """The handles' words and marks: the pluck in red above the strings, the pickups in blue below
    them; the finger's fret; the strings' names past the nut; the board's facts, right."""
    tw_ = tw("THE BASS FROM ABOVE", 12, COND, 600, track=0.14)
    head(s, GX1 - 14 - tw_, GY0 + 21, "The bass from above", 12, GL_INK)
    facts = f"5 strings · 864 mm · 21 frets · B {b_stiff() * 1e4:.1f}e-4 · 10th partial {stretch_ct(10):+.0f} ct"
    s.text(GX1 - 14, GY0 + 38, facts, 11, GL_DIM, SANS, 500, "end")
    xp = xm(PLUCK)
    top = YC - half_span(PLUCK) - 20
    s.line(xp, top + 1, xp, string_y(2, PLUCK) - AMP - 4, RED, 1.3, dash="3 2.5")
    s.poly([(xp - 7, top - 11), (xp + 7, top - 11), (xp, top)], fill=RED, closed=True)
    s.text(xp, top - 16, f"Pluck {PLUCK:.0f} mm", 11.5, RED, SANS, 600, "middle")
    for fill, mm in ((BLUE, PU1), (None, PU2)):
        x = xm(mm)
        y = YC + half_span(mm) + 18
        s.poly([(x - 6, y + 12), (x + 6, y + 12), (x, y + 3)], fill=fill, stroke=BLUE, sw=1.2, closed=True)
    # their words beside the marks: the bridge pickup's to the left, the neck pickup's to the right
    yb = YC + half_span(PU1) + 33
    s.text(xm(PU1) - 11, yb, f"Bridge {PU1:.0f} mm", 11.5, BLUE, SANS, 600, "end")
    s.text(xm(PU2) + 11, yb, f"Neck {PU2:.0f} mm", 11.5, BLUE, SANS, 600)
    for k in (3, 5, 7, 9, 12, 15, 17, 19, 21):
        mid = (fret_mm(k) + fret_mm(k - 1)) / 2
        on = k == FRET
        s.text(xm(mid), YC + neck_half(mid) + 15, str(k), 11, BLUE if on else GL_DIM, MONO, 600 if on else 500, "middle")
    s.text(GX1 - 14, GY1 - 12, "Length to scale: drag the pluck and the pickups along it", 11, GL_DIM, SANS, 500, "end")
    for i, (name, _m, _g) in enumerate(STRINGS):
        y = string_y(i, SCALE_MM)
        s.text(xm(SCALE_MM) + 11, y + 4, name, 11, BLUE if i == 2 else GL_INK, MONO, 600 if i == 2 else 500)


# ------------------------------------------------------------------ what the pickups hear (the comb)
def comb_glass(s, x0, y0, x1, y1):
    """The 24 partials as a comb over −48 dB … 0; over it the pluck's notches (red) and each
    pickup's (blue, the neck's dimmed to its 35 %), where a point of the string has no motion."""
    glass(s, x0, y0, x1, y1, bloom=(0.35, 0.6, 0.6))
    head(s, x0 + 14, y0 + 20, "What the pickups hear", 11.5, GL_INK)
    px0, px1 = x0 + 34, x1 - 16
    pt_, pb = y0 + 54, y1 - 24
    xn = lambda n: px0 + (n - 0.4) / 24.2 * (px1 - px0)
    yd = lambda d: pt_ - d / 48 * (pb - pt_)
    for d in (0, -24, -48):
        s.line(px0, yd(d), px1, yd(d), GL_GRID, 1)
        s.text(px0 - 6, yd(d) + 4, "0 dB" if d == 0 else f"{d}".replace("-", "−"), 11, GL_DIM, SANS, 500, "end")
    ny = pt_ - 12
    for n in notches(PLUCK):
        s.poly([(xn(n) - 4.5, ny - 7), (xn(n) + 4.5, ny - 7), (xn(n), ny)], fill=RED, closed=True)
        s.line(xn(n), ny + 1, xn(n), pb, RED, 0.8, op=0.45, dash="2 3")
    for mm, lv in ((PU1, L1), (PU2, L2)):
        for n in notches(mm):
            s.poly([(xn(n) - 4, ny - 6.5), (xn(n) + 4, ny - 6.5), (xn(n), ny)],
                   fill=BLUE if lv > 0.5 else None, stroke=BLUE, sw=1.2, closed=True)
    data_open(s)
    lv = ladder()
    for i, d in enumerate(lv):
        x = xn(i + 1)
        s.line(x, yd(d), x, pb, BLUE, 3.2, cap="butt")
        s.circle(x, yd(d), 3.4, fill=BLUE)
    data_close(s)
    for n in (1, 4, 8, 12, 16, 20, 24):
        s.text(xn(n), pb + 15, str(n), 11, GL_DIM, MONO, 500, "middle")
    # the legend, on the title's line
    ly = y0 + 20
    x = x1 - 12 - tw("neck", 11, SANS, 500)
    items = [("neck", None), ("bridge", BLUE), ("pluck", RED)]
    for word, fill in items:
        s.text(x, ly, word, 11, GL_DIM, SANS, 500)
        c = RED if word == "pluck" else BLUE
        s.poly([(x - 13, ly - 8), (x - 4, ly - 8), (x - 8.5, ly - 1)], fill=fill, stroke=c, sw=1.2, closed=True)
        x -= 22 + tw({"neck": "bridge", "bridge": "pluck"}.get(word, ""), 11, SANS, 500)
    s.text(x + 22 - 13 - 6, ly, "notches:", 11, GL_DIM, SANS, 500, "end")


def pickups(s, x0=12, y0=284, x1=412, y1=556):
    """The comb and, under it, what weighs it: the two pickups' levels and the passive Tone (hero)."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    comb_glass(s, x0 + 8, y0 + 8, x1 - 8, y0 + 152)
    top = y0 + 160
    for cx, lab, lv, val, fill in ((x0 + 80, "Bridge level", L1, "100", ACC_T), (x0 + 194, "Neck level", L2, "35", None)):
        cell(s, cx, top, lab, 21, lv, val, "%", d=1.0)
        gx = cx - tw(lab, 11.5, SANS, 600) / 2 - 12
        s.poly([(gx - 4.5, top), (gx + 4.5, top), (gx, top + 7.5)], fill=fill, stroke=ACC_T, sw=1.2, closed=True)
    cell(s, x0 + 312, top, "Tone", 28, 1.0, "100", "%", size=12.5, d=1.0)


COL1, COL2, DIV = 434, 684, 670


SUSTAIN_S, RELEASE_S = 6.0, 0.150


def decay_scope(s, x, y, w):
    """How long the note lasts (gravis_string's T60): held, −60 dB in Sustain; let go at a third of
    it, −60 dB in Let go. A straight line in dB."""
    h = 82
    s.rect(x, y, w, h, 5, fill=GL, stroke=GL_EDGE, sw=1)
    x0, x1, y0, y1 = x + 8, x + w - 8, y + 9, y + h - 20
    xt = lambda sec: x0 + sec / SUSTAIN_S * (x1 - x0)
    yd = lambda d: y0 + min(-d, 60) / 60 * (y1 - y0)
    s.line(x0, y1, x1, y1, GL_GRID, 1)
    t0 = SUSTAIN_S / 3
    d0 = -60 * t0 / SUSTAIN_S
    data_open(s)
    s.poly([(xt(0), yd(0)), (xt(SUSTAIN_S), yd(-60)), (x0, y1)], fill=BLUE, op=0.16, closed=True)
    s.poly([(xt(0), yd(0)), (xt(SUSTAIN_S), yd(-60))], stroke=BLUE, sw=2.2)
    s.poly([(xt(t0), yd(d0)), (xt(t0 + RELEASE_S * (60 + d0) / 60), yd(-60))], stroke=GL_INK, sw=1.4)
    data_close(s)
    s.text(x1, y0 + 6, "held", 11, BLUE, SANS, 600, "end")
    s.text(x1, y0 + 19, "let go", 11, GL_INK, SANS, 600, "end")
    s.text(x0, y + h - 6, "0", 11, GL_DIM, MONO, 500)
    s.text(x1, y + h - 6, "6 s", 11, GL_DIM, MONO, 500, "end")


def faceplate(s, x0=420, y0=284, x1=1028, y1=556):
    """The amplifier's faceplate, four groups on one grid: Strings and Sustain (the hero), Playing
    and Output; each choice of four a column of channel lamps."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    ym = (y0 + y1) / 2
    for a, b in (((x0 + 14, ym), (DIV - 14, ym)), ((DIV + 14, ym), (x1 - 14, ym)),
                 ((DIV, y0 + 14), (DIV, ym - 10)), ((DIV, ym + 10), (DIV, y1 - 14))):
        s.line(a[0], a[1], b[0], b[1], mix(PLATE, "#000000", 0.45), 1)
        s.line(a[0] + (0 if a[1] == b[1] else 1), a[1] + (1 if a[1] == b[1] else 0),
               b[0] + (0 if a[1] == b[1] else 1), b[1] + (1 if a[1] == b[1] else 0), "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.8)
    for y, (hd1, hd2) in ((y0, ("Strings", "Playing")), (ym, ("Length", "Output"))):
        head(s, COL1, y + 20, hd1)
        head(s, COL2, y + 20, hd2)
    pilots(s, COL1, y0 + 30, 98, ["Round", "Halfwound", "Flatwound", "Tape"], 0)
    cell(s, 566, y0 + 24, "Brightness", 21, 0.6, "60", "%", d=0.45)
    cell(s, 637, y0 + 24, "Fret buzz", 21, 0.3, "30", "%", d=0.3)
    pilots(s, COL2, y0 + 30, 98, ["Finger", "Pick", "Slap", "Palm mute"], 0)
    for cx, (lab, v, val, d) in zip((830, 905, 980), (("Hardness", 0.65, "65", 0.5), ("Mute", 0.0, "0", 0.0), ("Noises", 0.3, "30", 0.3))):
        cell(s, cx, y0 + 24, lab, 21, v, val, "%", d=d)
    decay_scope(s, COL1, ym + 30, 82)
    cell(s, 566, ym + 24, "Sustain", 28, 0.713, "6.00", "s", size=12.5, d=0.713)
    cell(s, 637, ym + 24, "Let go", 21, 0.4375, "150", "ms", d=0.4375)
    output(s, ym)


def output(s, ym, drive=(0.0, "0"), glide=60.0):
    """Drive's character, Drive, Sub, Glide: the same for every engine, always here."""
    pilots(s, COL2, ym + 30, 98, ["Tube", "Tape", "Fold", "Hard"], 0)
    for cx, (lab, v, val, u) in zip((830, 905, 980), (("Drive", *drive, "%"), ("Sub", 0.0, "0", "%"),
                                                      ("Glide", turn(glide, 1, 2000), f"{glide:.1f}", "ms"))):
        cell(s, cx, ym + 24, lab, 21, v, val, u, d=turn(60, 1, 2000) if lab == "Glide" else 0.0)


def selectors(s, y=35, engine=2, now="D2 · 73.42 Hz · fret 5"):
    """On the Tolex over the glass: the engine (it re-lays the glass and the plate), the voice mode
    and what sounds now."""
    s.circle(24, y + 13, 7, fill="#05070b")
    s.circle(24, y + 13, 5.4, fill=ACC)
    s.circle(22.4, y + 11, 1.6, fill="#ffffff", op=0.85)
    head(s, 40, y + 17, "Engine", 11.5, LABEL)
    switch(s, 104, y, ["808", "Synth", "String"], engine, 88, marks=[m_808, m_saw, m_string])
    head(s, 392, y + 17, "Mode", 11.5, LABEL)
    switch(s, 442, y, ["Legato", "Mono", "Strings"][:3 if engine == 2 else 2], 0, 78)
    well(s, 836, y + 2, 192, 22, 3, ground=WELL, edge=WELL_EDGE)
    s.text(932, y + 17.4, now, 12, INK, MONO, 500, "middle")


SOURCES = [("ENV1", "#e0a03a"), ("ENV2", "#e0a03a"), ("LFO1", "#b07be0"), ("VEL", "#5fb6d8"), ("KEY", "#5fb6d8"),
           ("RND", "#5fb6d8"), ("MW", "#8cc04a"), ("AT", "#8cc04a"), ("PB", "#8cc04a"), ("EXPR", "#8cc04a")]


PAPER_SRC = {"#e0a03a": "#8f5a00", "#b07be0": "#6a3fc4", "#5fb6d8": "#1f6f93", "#8cc04a": "#4a7512"}


def src(c):
    """A source's colour, darker on Paper."""
    return PAPER_SRC[c] if THEME == "paper" else c


def more(s, x, y):
    """The band's own menu (•••), kept from today."""
    for i in range(3):
        s.rect(x + i * 6.5, y - 1.7, 3.6, 3.6, 1.8, fill=DIM)


def bands(s, y=561, h=51, macros=(("Neck pickup", "0 %"),)):
    split = 262 if len(macros) == 1 else 354
    plate(s, 12, y, split - 18, h, r=5)
    head(s, 24, y + 21, "Macros")
    more(s, 24 + 0, y + 33)
    for i, (name, value) in enumerate(macros):
        x = 122 + i * 118
        knob(s, x, y + h / 2, 20, 0.0, tight=True)
        s.text(x + 30, y + h / 2 - 3, name, 11.5, LABEL, SANS, 600)
        s.text(x + 30, y + h / 2 + 13, value, 12, INK, MONO, 500)
    plate(s, split, y, W - 12 - split, h, r=5)
    head(s, split + 12, y + 21, "Modulation")
    more(s, split + 12 + 0, y + 33)
    cx = split + 114
    cw = (W - 18 - cx) / len(SOURCES)
    for i, (name, hue) in enumerate(SOURCES):
        x, yy = cx + i * cw, y + (h - 22) / 2
        s.rect(x, yy, cw - 6, 22, 3, fill=SEG, stroke=PLATE_EDGE, sw=0.8)
        s.rect(x + 4, yy + 4, 2.6, 14, 1, fill=src(hue))
        s.text(x + 13, yy + 15, name, 11, INK, COND, 600, track=0.03)


def keyboard(s, y=616, h=37, lit=(38,), lo=24, n_white=36, x0=12, x1=1028):
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(CASE, "#000000", 0.35) if THEME != "paper" else mix(CASE, "#000000", 0.12))
    ky, kh = y + 3, h - 6
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        x = x0 + 4 + i * wk
        oc, d = divmod(i, 7)
        k = lo + oc * 12 + whites[d]
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
               if k not in lit else s.lin([(0, mix(LIT, "#ffffff", 0.35)), (1, LIT)]))
    for i in range(n_white - 1):
        oc, d = divmod(i, 7)
        if d in (2, 6):
            continue
        k = lo + oc * 12 + whites[d] + 1
        s.rect(x0 + 4 + (i + 1) * wk - wk * 0.3, ky, wk * 0.6, kh * 0.6, 1.5,
               fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.18)), (1, KEY_B)]) if k not in lit else LIT)
    for i in range(0, n_white, 7):
        s.text(x0 + 4 + i * wk + 4, ky + kh - 4, f"C{(lo + i // 7 * 12) // 12 - 1}", 11, "#4b525c", SANS, 500)


# ------------------------------------------------------------------ A
def option_a(theme="slate", engine=2):
    """The face for an engine: 2 String (the board), 0 808 and 1 Synth (the EXTRA boards)."""
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    if engine != 2:
        return lay(s, engine)
    selectors(s)
    glass(s, GX0, GY0, GX1, GY1)
    bass(s)
    sounding(s)
    marks(s)
    pickups(s)
    faceplate(s)
    bands(s)
    keyboard(s)
    return s


# ------------------------------------------------------------------ the other two engines (EXTRA boards)
# 808: bass.preset.trap_long, an A1 as the display plays it. Synth: bass.preset.acid, an accented A1.
P8 = dict(pitch=12.0, time=40.0, knock=0.2, sigh=0.0, decay=3000.0, sustain=0.7, release=400.0, harm=0.3, tilt=-3.0,
          even=0.3, shape=0.0, click=0.15)
AC = dict(cutoff=280.0, reso=0.75, env=3.5, key=0.5, f_decay=260.0, accent=0.85, decay=600.0, comp=0.5)
A1_HZ = 55.0
LN1000 = math.log(1000)


def drop_808(ms):
    """The drop alone, in semitones: `pitch` falling 60 dB in `time`."""
    return P8["pitch"] * math.exp(-LN1000 * ms / P8["time"])


def pitch_808(ms):
    """gravis_808::pitch_offset: the drop and the knock (24 st × Knock, falling 60 dB in 8 ms)."""
    return drop_808(ms) + 24 * P8["knock"] * math.exp(-LN1000 * ms / 8)


def harmonic_levels():
    """gravis_808::harmonic_levels, 2…8 re the fundamental."""
    return {n: 0.5 * P8["harm"] * 10 ** (P8["tilt"] * math.log2(n / 2) / 20) * (1 + P8["even"] if n % 2 == 0 else 1 - P8["even"])
            for n in range(2, 9)}


def env_808(ms):
    s = P8["sustain"]
    return ms if ms < 1 else s + (1 - s) * math.exp(-LN1000 * (ms - 1) / P8["decay"])


def wave_808(ms_end=800.0, sr=12000):
    """The voice's own recurrence without its click (noise): (ms, level) at sr / 4."""
    ph, out, lv = 0.0, [], harmonic_levels()
    for i in range(int(ms_end * sr / 1000)):
        ms = i * 1000 / sr
        if i % 4 == 0:
            th = 2 * math.pi * ph
            out.append((ms, env_808(ms) * (math.sin(th) + sum(a * math.sin(n * th) for n, a in lv.items()))))
        ph += A1_HZ * 2 ** (pitch_808(ms) / 12) / sr
    return out


def right_title(s, title, facts):
    head(s, GX1 - 14 - tw(title.upper(), 12, COND, 600, track=0.14), GY0 + 21, title, 12, GL_INK)
    s.text(GX1 - 14, GY0 + 38, facts, 11, GL_DIM, SANS, 500, "end")


def handle(s, x, y):
    s.circle(x, y, 8.5, fill=RED, op=0.25)
    s.circle(x, y, 5.5, fill=RED, stroke="#ffffff", sw=1.2)


def glass_808(s):
    """The hit as it plays, on a square-root clock so its first 50 ms get a quarter of the width: the body in
    blue, the pitch falling onto the note in red, its two handles."""
    glass(s, GX0, GY0, GX1, GY1)
    right_title(s, "The hit as it plays", "A1 · 55.00 Hz · before the click and the drive")
    x0, x1, y0, y1 = 34, 962, GY0 + 50, GY1 - 24
    xt = lambda ms: x0 + math.sqrt(ms / 800) * (x1 - x0)
    ys = lambda st: y1 - st / 24 * (y1 - y0)
    for ms in (5, 20, 50, 100, 200, 400, 800):
        s.line(xt(ms), y0, xt(ms), y1, GL_GRID, 1)
        s.text(xt(ms), y1 + 16, f"{ms} ms", 11, GL_DIM, MONO, 500, "middle")
    for st, lab in ((0, "A1"), (12, "+12 st"), (24, "+24 st")):
        s.line(x0, ys(st), x1, ys(st), GL_GRID, 1)
        s.text(x1 + 8, ys(st) + 4, lab, 11, GL_DIM, MONO, 500)
    w = wave_808()
    peak = max(abs(v) for _, v in w)
    mid, amp = (y0 + y1) / 2, (y1 - y0) / 2 * 0.92 / peak
    data_open(s)
    pts = [(xt(ms), mid - v * amp) for ms, v in w]
    s.poly(pts + [(x1, mid), (x0, mid)], fill=BLUE, op=0.22, closed=True)
    s.poly(pts, stroke=BLUE, sw=1.5)
    ts = [800 * (i / 600) ** 2 for i in range(601)]
    kn = [m for m in ts if m <= 8]
    s.poly([(xt(m), ys(pitch_808(m))) for m in kn] + [(xt(m), ys(drop_808(m))) for m in kn[::-1]], fill=KNOCK, op=0.55, closed=True)
    s.poly([(xt(m), ys(pitch_808(m))) for m in kn], stroke=KNOCK, sw=1.6)
    s.poly([(xt(m), ys(drop_808(m))) for m in ts], stroke=RED, sw=2.6)
    data_close(s)
    handle(s, xt(0), ys(P8["pitch"]))
    handle(s, xt(P8["time"]), ys(0))
    x = x0
    for col, word in ((RED, "Drop: +12.0 st, on the note in 40 ms"), (KNOCK, "Knock: +4.8 st more, gone in 8 ms")):
        s.line(x, GY0 + 17, x + 14, GY0 + 17, col, 3)
        s.text(x + 20, GY0 + 21, word, 11.5, GL_INK, SANS, 600)
        x += 38 + tw(word, 11.5, SANS, 600)
    s.text(x0, GY0 + 38, "Drag the start for the drop, the landing for its time", 11, GL_DIM, SANS, 500)


def panel_808(s, x0=12, y0=284, x1=412, y1=556):
    """Tone, where the pickups are on the String: the harmonics it adds, then Shape, Click, Harmonics."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    gx0, gx1, gy0, gy1 = x0 + 8, x1 - 8, y0 + 8, y0 + 152
    glass(s, gx0, gy0, gx1, gy1, bloom=(0.35, 0.6, 0.6))
    head(s, gx0 + 14, gy0 + 20, "Tone", 11.5, GL_INK)
    s.text(gx1 - 12, gy0 + 20, "harmonics, re the fundamental", 11, GL_DIM, SANS, 500, "end")
    px0, px1, pt_, pb = gx0 + 40, gx1 - 16, gy0 + 38, gy1 - 24
    yd = lambda d: pt_ - d / 48 * (pb - pt_)
    for d in (0, -24, -48):
        s.line(px0, yd(d), px1, yd(d), GL_GRID, 1)
        s.text(px0 - 6, yd(d) + 4, "0 dB" if d == 0 else f"−{-d}", 11, GL_DIM, SANS, 500, "end")
    step = (px1 - px0) / 8
    for n, a in {1: 1.0, **harmonic_levels()}.items():
        x, d = px0 + (n - 0.5) * step, 20 * math.log10(a)
        data_open(s)
        s.line(x, yd(d), x, pb, STEEL if n == 1 else BLUE, 5, cap="butt")
        s.circle(x, yd(d), 4.2, fill=STEEL if n == 1 else BLUE)
        data_close(s)
        s.text(x, pb + 15, str(n), 11, GL_DIM, MONO, 500, "middle")
    top = y0 + 160
    cell(s, x0 + 80, top, "Shape", 21, P8["shape"], "0", "%")
    cell(s, x0 + 194, top, "Click", 21, P8["click"], "15", "%", d=0.15)
    cell(s, x0 + 312, top, "Harmonics", 28, P8["harm"], "30", "%", size=12.5)


def rules(s, segs):
    """The plate's engraved lines."""
    for x0, y0, x1, y1 in segs:
        s.line(x0, y0, x1, y1, mix(PLATE, "#000000", 0.45), 1)
        dx, dy = (0, 1) if y0 == y1 else (1, 0)
        s.line(x0 + dx, y0 + dy, x1 + dx, y1 + dy, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.8)


def plate_808(s, x0=420, y0=284, x1=1028, y1=556):
    """Envelope down the left with its shape over its knobs; Pitch where Playing is, Output where it always is."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    ym = (y0 + y1) / 2
    rules(s, ((DIV + 14, ym, x1 - 14, ym), (DIV, y0 + 14, DIV, y1 - 14)))
    head(s, COL1, y0 + 20, "Envelope")
    head(s, COL2, y0 + 20, "Pitch")
    head(s, COL2, ym + 20, "Output")
    gx0, gx1, gy0, gy1 = COL1, DIV - 12, y0 + 30, y0 + 144
    s.rect(gx0, gy0, gx1 - gx0, gy1 - gy0, 5, fill=GL, stroke=GL_EDGE, sw=1)
    a0, a1, b0, b1, off, span = gx0 + 10, gx1 - 10, gy0 + 12, gy1 - 20, 3000.0, 4000.0
    xt = lambda ms: a0 + ms / span * (a1 - a0)
    yl = lambda v: b1 - v * (b1 - b0)
    held = [(xt(span * i / 120), yl(env_808(span * i / 120))) for i in range(121)]
    v0 = env_808(off)
    let = [(xt(off + 400 * i / 40), yl(v0 * math.exp(-LN1000 * i / 40))) for i in range(41)]
    s.line(a0, b1, a1, b1, GL_GRID, 1)
    data_open(s)
    s.poly(held + [(a1, b1), (a0, b1)], fill=BLUE, op=0.16, closed=True)
    s.poly(held, stroke=BLUE, sw=2.2)
    s.poly(let, stroke=GL_INK, sw=1.4)
    data_close(s)
    s.text(a0, gy1 - 6, "0", 11, GL_DIM, MONO, 500)
    s.text(a1, gy1 - 6, "4 s", 11, GL_DIM, MONO, 500, "end")
    s.text(a1, b0 + 4, "held", 11, BLUE, SANS, 600, "end")
    s.text(xt(off) + 10, b1 - 5, "let go", 11, GL_INK, SANS, 600)
    cell(s, 472, ym + 24, "Decay", 28, turn(P8["decay"], 10, 10000), "3.00", "s", size=12.5, d=turn(1200, 10, 10000))
    cell(s, 549, ym + 24, "Sustain", 21, P8["sustain"], "70", "%", d=0.6)
    cell(s, 626, ym + 24, "Release", 21, turn(P8["release"], 5, 4000), "400", "ms", d=turn(250, 5, 4000))
    for cx, (lab, v, val, u, d) in zip((746, 824, 902, 980), (
            ("Drop", P8["pitch"] / 48, "+12.0", "st", 0.25), ("Time", turn(P8["time"], 1, 500), "40.0", "ms", turn(45, 1, 500)),
            ("Knock", P8["knock"], "20", "%", 0.2), ("Sigh", P8["sigh"], "0", "%", 0.0))):
        cell(s, cx, y0 + 24, lab, 21, v, val, u, d=d)
    output(s, ym, drive=(0.35, "35"), glide=90.0)


def lay(s, engine):
    """The same places for every engine: selectors, the glass, the panel under its left, the plate, the bands."""
    if engine == 0:
        selectors(s, engine=0, now="A1 · 55.00 Hz")
        glass_808(s)
        panel_808(s)
        plate_808(s)
        bands(s, macros=(("Drive", "0 %"), ("Length", "0 %")))
    else:
        selectors(s, engine=1, now="A1 · 55.00 Hz · accent")
        glass_synth(s)
        panel_synth(s)
        plate_synth(s)
        bands(s, macros=(("Cutoff", "0 %"), ("Resonance", "0 %")))
    keyboard(s, lit=(33,))
    return s


DIODE_A = ((-2.0, 1.0, 0.0, 0.0), (1.0, -2.0, 1.0, 0.0), (0.0, 1.0, -2.0, 1.0), (0.0, 0.0, 1.0, -1.0))


def diode_open(w):
    """gravis_filter::diode_response: (jωI − A) v = b, the last cell, by elimination."""
    m = [[(-DIODE_A[i][j]) + (1j * w if i == j else 0) for j in range(4)] + [1.0 + 0j if i == 0 else 0j] for i in range(4)]
    for p in range(4):
        for i in range(p + 1, 4):
            f = m[i][p] / m[p][p]
            m[i] = [a - f * b for a, b in zip(m[i], m[p])]
    v = [0j] * 4
    for i in (3, 2, 1, 0):
        v[i] = (m[i][4] - sum(m[i][c] * v[c] for c in range(i + 1, 4))) / m[i][i]
    return v[3]


def _w180():
    lo, hi = 1e-3, 100.0
    for _ in range(100):
        mid = math.sqrt(lo * hi)
        lo, hi = (mid, hi) if diode_open(mid).imag < 0 else (lo, mid)
    return math.sqrt(lo * hi)


W180 = _w180()
K_MAX = 1 / abs(diode_open(W180))


def diode_db(hz, cutoff, reso, comp=AC["comp"]):
    """bass_synth::response_db for the diode: the bass compensation applied."""
    h, k = diode_open(hz / cutoff * W180), min(reso, 1.0) * K_MAX * 1.02
    return 20 * math.log10(max(abs(h * (1 + comp * k) / (1 + k * h)), 1e-9))


def accent_now(ms=60.0, sr=8000):
    """gravis_synth::Accent, one accented note `ms` after its start: (octaves of cutoff, the sweep's charge)."""
    env, sweep = 1.0, 0.0
    ch, dis, dec = 1 - math.exp(-1 / (0.030 * sr)), 1 - math.exp(-1 / (0.350 * sr)), math.exp(-LN1000 / (0.300 * sr))
    for _ in range(int(ms * sr / 1000)):
        sweep += (env - sweep) * (ch if env > sweep else dis)
        env *= dec
    return AC["accent"] * (1.5 * env + 2.5 * sweep), sweep


def live_cutoff(ms=60.0):
    fenv = math.exp(-LN1000 * (ms - 1) / 200.0)       # an accent shortens the filter's decay to 200 ms at most
    return AC["cutoff"] * 2 ** (AC["env"] * fenv + AC["key"] * (33 - 60) / 12 + accent_now(ms)[0])


def glass_synth(s):
    """What you hear, on one axis of hertz and one of dB: the saw's harmonics through the filter as it stands
    60 ms into an accented note (red), the filter as set (blue) with its handle, the accent's charge."""
    glass(s, GX0, GY0, GX1, GY1)
    fc, sweep = live_cutoff(), accent_now()[1]
    reso = min(AC["reso"] + 0.15 * AC["accent"], 1.0)
    right_title(s, "The filter and the wave through it", f"60 ms into an accented A1: {fc:.0f} Hz")
    x0, x1, y0, y1 = 48, 1010, GY0 + 50, GY1 - 24
    xh = lambda hz: x0 + math.log(hz / 20) / LN1000 * (x1 - x0)
    yd = lambda d: y0 + (24 - max(min(d, 24), -48)) / 72 * (y1 - y0)
    for hz, lab in ((50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"), (5000, "5k"),
                    (10000, "10k"), (20000, "20 kHz")):
        s.line(xh(hz), y0, xh(hz), y1, GL_GRID, 1)
        s.text(xh(hz), y1 + 16, lab, 11, GL_DIM, MONO, 500, "end" if hz == 20000 else "middle")
    for d in (24, 0, -24, -48):
        s.line(x0, yd(d), x1, yd(d), GL_GRID, 1)
        s.text(x0 - 6, yd(d) + 4, "0 dB" if d == 0 else f"{d:+d}".replace("-", "−"), 11, GL_DIM, SANS, 500, "end")
    data_open(s)
    for n in range(1, 364):
        d = -20 * math.log10(n) + diode_db(n * A1_HZ, fc, reso)
        if d > -47.5:
            s.line(xh(n * A1_HZ), yd(d), xh(n * A1_HZ), y1, BLUE, 3.0 if n < 12 else 1.8, op=0.8, cap="butt")
    hs = [20 * 1000 ** (i / 1000) for i in range(1001)]
    for c, q, col, w in ((AC["cutoff"], AC["reso"], BLUE, 2.4), (fc, reso, RED, 2.4)):
        s.poly([(xh(h), yd(diode_db(h, c, q))) for h in hs if diode_db(h, c, q) > -48], stroke=col, sw=w)
    data_close(s)
    hx, hy = xh(AC["cutoff"]), yd(diode_db(AC["cutoff"], AC["cutoff"], AC["reso"]))
    s.circle(hx, hy, 8.5, fill=BLUE, op=0.25)
    s.circle(hx, hy, 5.5, fill=BLUE, stroke="#ffffff", sw=1.2)
    x = x0
    for col, word in ((BLUE, "set: 280 Hz · 75 %"), (RED, "now, with the envelope and the accent")):
        s.line(x, GY0 + 17, x + 14, GY0 + 17, col, 3)
        s.text(x + 20, GY0 + 21, word, 11.5, GL_INK, SANS, 500)
        x += 38 + tw(word, 11.5, SANS, 500)
    s.text(x0, GY0 + 38, "Accent sweep", 11, GL_DIM, SANS, 500)
    # its switch (a bat laid over, lit), then its charge now
    x = x0 + tw("Accent sweep", 11, SANS, 500) + 9
    s.rect(x, GY0 + 27.5, 26, 14, 7, fill=mix(GL, BLUE, 0.35), stroke=BLUE, sw=1.2)
    s.circle(x + 19, GY0 + 34.5, 4.8, fill=GL_INK)
    s.rect(x + 36, GY0 + 31, 110, 7, 3.5, fill=GL_GRID)
    s.rect(x + 36, GY0 + 31, 110 * sweep, 7, 3.5, fill=RED)
    s.text(x + 154, GY0 + 38.5, f"{sweep * 100:.0f} %", 11, GL_INK, MONO, 500)


def panel_synth(s, x0=12, y0=284, x1=412, y1=556):
    """The oscillators: the wave's choice beside two cycles of it and its unison voices; Unison, Detune, Osc 2."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    head(s, x0 + 14, y0 + 20, "Oscillators")
    pilots(s, x0 + 14, y0 + 30, 98, ["Saw", "Square", "Pulse", "Triangle"], 0)
    gx0, gx1, gy0, gy1 = x0 + 122, x1 - 8, y0 + 8, y0 + 152
    glass(s, gx0, gy0, gx1, gy1, bloom=(0.5, 0.5, 0.6))
    a0, a1 = gx0 + 14, gx1 - 14
    s.text(a0, gy0 + 20, "Two cycles", 11, GL_DIM, SANS, 500)
    mid, amp = gy0 + 56, 24
    s.line(a0, mid, a1, mid, GL_GRID, 1)
    hw = (a1 - a0) / 2
    data_open(s)
    pts = [p for c in (0, 1) for p in ((a0 + c * hw, mid + amp), (a0 + (c + 1) * hw, mid - amp))] + [(a1, mid + amp)]
    s.poly(pts, stroke=BLUE, sw=2.2)
    data_close(s)
    cx, yb = (a0 + a1) / 2, gy1 - 24
    s.text(a0, yb - 27, "Unison 1 · outer ±0 ct", 11, GL_DIM, SANS, 500)
    s.line(a0, yb, a1, yb, GL_DIM, 1)
    for c in (-10, 0, 10):
        x = cx + c / 10 * (a1 - a0) * 0.45
        s.line(x, yb, x, yb + 4, GL_DIM, 1)
        s.text(x, yb + 17, f"{c:+d} ct".replace("-", "−") if c else "0", 11, GL_DIM, MONO, 500, "middle")
    s.line(cx, yb, cx, yb - 21, BLUE, 3.2, cap="butt")
    top = y0 + 160
    cell(s, x0 + 80, top, "Unison", 21, 0.0, "1", "voice")
    cell(s, x0 + 200, top, "Detune", 21, 0.3, "±0", "ct", d=0.3)
    cell(s, x0 + 320, top, "Osc 2", 21, 0.0, "0", "%")


def plate_synth(s, x0=420, y0=284, x1=1028, y1=556):
    """The filter over the whole width, Cutoff its hero; under it Accent and Output, where they always are."""
    plate(s, x0, y0, x1 - x0, y1 - y0)
    ym = (y0 + y1) / 2
    rules(s, ((x0 + 14, ym, DIV - 14, ym), (DIV + 14, ym, x1 - 14, ym), (DIV, ym + 10, DIV, y1 - 14)))
    head(s, COL1, y0 + 20, "Filter")
    head(s, COL1, ym + 20, "Accent")
    head(s, COL2, ym + 20, "Output")
    pilots(s, COL1, y0 + 30, 122, ["Ladder 24 dB", "Diode (303)", "SVF low-pass", "SVF band-pass"], 1)
    for cx, r_, sz, lab, v, val, u, d in ((640, 28, 12.5, "Cutoff", turn(AC["cutoff"], 20, 20000), "280", "Hz", turn(400, 20, 20000)),
                                       (755, 21, 11.5, "Resonance", AC["reso"], "75", "%", 0.2),
                                       (868, 21, 11.5, "Env amount", (AC["env"] + 6) / 12, "+3.5", "oct", 8 / 12),
                                       (980, 21, 11.5, "Key track", AC["key"], "50", "%", 0.5)):
        cell(s, cx, y0 + 24, lab, r_, v, val, u, size=sz, d=d)
    for cx, (lab, v, val, u, d) in zip((508, 571, 633), (("F decay", turn(AC["f_decay"], 5, 5000), "260", "ms", turn(300, 5, 5000)),
                                                      ("Accent", AC["accent"], "85", "%", 0.5), ("Decay", turn(AC["decay"], 5, 5000), "600", "ms", turn(600, 5, 5000)))):
        cell(s, cx, ym + 24, lab, 21, v, val, u, d=d)
    output(s, ym)


# ------------------------------------------------------------------ B
def option_b():
    """«Escalera»: the 24 partials as a ladder over the window, rung by rung with their notches,
    the bass only a line under them, the controls in one column of small knobs beside it."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    selectors(s)
    glass(s, 12, 68, 736, 556)
    head(s, 28, 90, "Partials the pickups hear", 12, GL_INK)
    x0, x1, yb = 70, 716, 496
    step = 16.4
    lv = ladder()
    pl, p1, p2 = notches(PLUCK), notches(PU1), notches(PU2)
    near = lambda ns, n: any(abs(v - n) < 0.5 for v in ns)
    for n in range(1, 25):
        y = yb - (n - 1) * step
        s.line(x0, y, x1, y, GL_GRID, 1)
        if n in (1, 4, 8, 12, 16, 20, 24):
            s.text(x0 - 10, y + 4, str(n), 11, GL_DIM, MONO, 500, "end")
        data_open(s)
        w = (lv[n - 1] + 48) / 48 * (x1 - x0 - 60)
        s.rect(x0, y - 4.5, max(w, 2), 9, 2, fill=BLUE, op=0.9)
        data_close(s)
        mx = x1 - 10
        for ns, c, fill in ((pl, RED, RED), (p1, BLUE, BLUE), (p2, BLUE, None)):
            if near(ns, n):
                s.poly([(mx - 5, y - 4), (mx - 5, y + 4), (mx + 3, y)], fill=fill, stroke=c, sw=1.1, closed=True)
                mx -= 14
    s.line(x0, 530, x0 + 640, 530, STEEL, 2)
    for mm, c in ((PU1, BLUE), (PLUCK, RED), (PU2, BLUE)):
        s.circle(x0 + mm / SCALE_MM * 640, 530, 5, fill=c)
    s.text(x0, 516, "bridge", 11, GL_DIM, SANS, 500)
    s.text(x0 + 640, 516, "nut", 11, GL_DIM, SANS, 500, "end")
    plate(s, 744, 68, 284, 488)
    rows = [("Technique", None), ("Hardness", 0.65, "65", "%"), ("Mute", 0.0, "0", "%"), ("Noises", 0.3, "30", "%"),
            ("Brightness", 0.6, "60", "%"), ("Tone", 1.0, "100", "%"), ("Fret buzz", 0.3, "30", "%"),
            ("Sustain", 0.713, "6.00", "s"), ("Let go", 0.4375, "150", "ms"), ("Drive", 0.0, "0", "%"),
            ("Sub", 0.0, "0", "%"), ("Glide", 0.45, "60.0", "ms")]
    head(s, 758, 88, "Playing")
    s.text(1014, 88, "Finger", 11.5, INK, SANS, 600, "end")
    for i, row in enumerate(rows[1:]):
        c, k = i % 3, i // 3
        cx, y = 792 + c * 94, 104 + k * 110
        s.text(cx, y, row[0], 11.5, LABEL, SANS, 600, "middle")
        knob(s, cx, y + 36, 16, row[1])
        vwell(s, cx, y + 66, 66, row[2], row[3])
    bands(s)
    keyboard(s)
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast5.py."""
    bloom = mix(GL, BLUE, NIGHT_BLOOM)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"),
        ("label on Tolex", LABEL, CASE, "text"), ("label on Tolex, light", LABEL, CASE_HI, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("chosen word", INK, SEG_ON, "text"), ("other words", DIM, SEG, "text"),
        ("source word", INK, SEG, "text"), ("C label on a white key", "#4b525c", KEY_W, "text"),
        ("lamp lit on its ground", ACC, SEG_ON, "ui"), ("top mark of the chosen", ACC, SEG, "ui"),
        ("knob rim on plate", RIM, PLATE, "ui"), ("pointer line on the head", LINE, HEADC, "ui"),
        ("the head on the skirt", HEADC, SKIRT, "ui"), ("the head on the skirt's low edge", HEADC, SKIRT_LO, "ui"),
        ("printed scale on plate", SCALE, PLATE, "ui"), ("lit key against white", LIT, KEY_W, "decor"),
        ("glass words", GL_INK, GL, "text"), ("glass dim words", GL_DIM, GL, "text"),
        ("glass words on the body", GL_INK, BODY, "text"), ("glass dim words on the body", GL_DIM, BODY, "text"),
        ("pluck words", RED, GL, "text"), ("pluck words on the body", RED, BODY, "text"),
        ("pickup words", BLUE, GL, "text"), ("pickup words on the body", BLUE, BODY, "text"),
        ("value arc on plate", ACC, PLATE, "ui"), ("default's notch on plate", LABEL, PLATE, "ui"),
        ("track on plate", TRACK, PLATE, "decor"), ("the knock's share on glass", KNOCK, GL, "ui"),
        ("teeth on glass", BLUE, GL, "ui"), ("the lit string on the board", BLUE, mix(GL, "#6a7a95", 0.20), "ui"),
        ("frets on the board", WIRE, mix(GL, "#6a7a95", 0.20), "ui"), ("strings on glass", STEEL, GL, "ui"),
        ] + [(f"source colour {c}", src(c), SEG, "ui") for c in PAPER_SRC] + [
        ("body's edge", BODY_LINE, GL, "decor"), ("grid on glass", GL_GRID, GL, "decor"),
        ("plate edge", PLATE_EDGE, CASE, "decor"),
    ] + ([("glass dim words at the bloom", GL_DIM, bloom, "text"), ("pluck words at the bloom", RED, bloom, "text"),
          ("pickup words at the bloom", BLUE, bloom, "text")] if THEME == "night" else [])


TEXT = dict(
    hoy_es="La mejor idea de la ventana — la cuerda desde arriba a escala — ocupa un tercio y se queda en un esquema de "
           "líneas; los parciales van en un gráfico de barras aparte sin decir qué los apaga, y debajo hay cuatro "
           "tarjetas con once perillas iguales, ninguna protagonista.",
    piel_es="Se conserva: el amplificador de bajo — Tolex negro, el piloto azul profundo, el rojo como segunda voz, "
            "perillas «chicken-head» sobre escala impresa, la cuerda en un osciloscopio, letras en mayúsculas "
            "espaciadas y la insignia del nombre.",
    A_es="El bajo entero visto desde arriba, de lado a lado de la ventana y con su largo a escala: cuerpo, puente, las "
         "dos pastillas, el punto de pulsación, el mástil con sus trastes y la cejuela. La cuerda que suena se enciende "
         "desde el puente hasta el dedo, con la forma que le da la pulsación; la pulsación (rojo) y las pastillas (azul) "
         "son tiradores. Debajo, «lo que oyen las pastillas»: los 24 parciales calculados, con los nulos de la pulsación "
         "y de cada pastilla marcados, y las perillas de las pastillas (Nivel puente, Nivel mástil, Tono, protagonista). "
         "A la derecha, el panel del amplificador: Cuerdas, Ejecución, Duración (la caída de la nota y Sostenido, la otra "
         "protagonista) y Salida; cada elección de cuatro es una columna de pilotos. El motor es el primer interruptor: "
         "con 808 el cristal enseña el golpe tal como suena y la bajada de tono con sus dos tiradores, sobre Timbre, Envolvente y "
         "Tono; con Sinte, el filtro puesto, el filtro en el instante del acento y los armónicos de la onda que lo atraviesan, "
         "sobre Osciladores, Filtro y Acento. Selectores, Salida, Macros y teclado no se mueven de sitio en ninguno.",
    B_es="«Escalera»: los 24 parciales como una escalera a toda la ventana y los controles en una columna; el bajo queda en "
         "una línea fina.",
    why_es="A dice de un vistazo dónde se pulsa, dónde escucha cada pastilla y qué parciales se apagan por eso, con un "
           "instrumento que cualquiera reconoce; B enseña los parciales más grandes, pero pierde el bajo, junta once "
           "perillas pequeñas y no tiene protagonista.",
    fault_en="the window's best idea — the string from above, to scale — gets a third of it as a wire diagram; the "
             "partials sit in a separate bar chart that does not say what silences them; four cards of eleven equal knobs",
    A_en="«The bass»: the whole instrument from above across the window, its length to scale — body, bridge, both "
         "pickups, the pluck, the frets and the nut — with the sounding string lit from the bridge to the finger in the "
         "shape the pluck gives it; the pluck (red) and the pickups (blue) are handles. Under it what the pickups hear: "
         "the 24 partials computed, the pluck's and each pickup's notches marked, over Bridge level, Neck level and Tone "
         "(a hero); right, the amplifier's plate: Strings, Playing, Length (the note's decay and Sustain, the other hero), "
         "Output, every choice of four a column of pilot lamps. The engine switch re-lays the glass and the plate for "
         "808 (the hit as it plays with the pitch falling onto the note, two handles; Tone, Envelope, Pitch) and Synth (the "
         "filter as set and as it stands in the accent, with the wave's harmonics through it; Oscillators, Filter, "
         "Accent), both drawn as extra boards; the selectors, Output, Macros and the keyboard never move",
    B_en="«Ladder»: the 24 partials as a ladder over the whole window, the controls in a column; the bass a thin line",
    why_en="A shows at a glance where it is plucked, where each pickup listens and which partials that silences, on an "
           "instrument anyone recognises; B shows the partials larger but loses the bass, crowds eleven small knobs and "
           "has no hero",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the instrument from above across the window (length 0.862 px a mm, width ×1.74), the "
                  "sounding string cornered at the pluck, the 24 partials from gravis_string's law, the amplifier's "
                  "plate on one grid, the engine as the first switch"],
         still=["the comb's dB axis ran upside down", "a pickguard's edge ran under «Neck 159 mm»", "the body's edge "
                "crossed the glass's title", "«Length» met «Sustain»; the heroes' scale touched their labels",
                "the macro knob's scale stuck out of its panel; «Neck» for a macro named «Neck pickup»"]),
    dict(n=2, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["the axis righted and the plot 42 → 66 px tall (its legend moved to the title's line)", "the "
                  "pickguard dropped; title and facts to the free corner over the neck", "a tight scale for the macro; "
                  "the hero cells' labels raised 4 px", "Paper's Tolex grain at 22 %"],
         still=["«Length» left a hole where the other three groups have their lamps", "the bridge and neck pickups "
                "were told apart in the comb but not on the bass or by their knobs"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the hole became the note's decay to scale (T60: held 6.00 s, let go 150 ms), so all four groups "
                  "start with one 98-px block", "filled triangle = bridge, outlined = neck, on the bass, in the comb "
                  "and by the two level knobs", "the top tick names its unit (0 dB)",
                  "the Macros and Modulation menus (•••), dropped by mistake, are back under their titles",
                  "Paper's source colours darkened to pass 3:1 (they were not in the pairs)",
                  "own review: inventory against views/inst/bass.rs and bass_edit.rs complete (engine, mode, now "
                  "playing, technique, hardness, mute, noises, type, brightness, tone, buzz, sustain, let go, drive "
                  "type, drive, sub, glide, macro, ten sources, keyboard) plus the two pickup levels brought from "
                  "Edit; B 4.0e-4 and +34 ct match today's readout; measure2: covered 0, smallest text 11, 14 knobs "
                  "36–52 px; every pair of ink and ground passes in three themes; Spanish measured to fit (comb title "
                  "«LO QUE SE OYE»)"],
         still=["nothing measurable open"]),
    dict(n=4, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["the coordinator's review, 2026-12-21: both 10s withdrawn"],
         still=["808 and Synth described, not drawn: the engine is the face's first switch, so the direction is only "
                "proven if it holds in all three", "eleven knobs at the 36 px floor with room round them"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["808 drawn (trap_long): the voice's own recurrence on today's square-root clock, the pitch law with its "
                  "two handles, harmonics 2–8 re the fundamental, the envelope held and let go; every Play control of "
                  "that engine", "Synth drawn (acid): the diode ladder's response as set and 60 ms into an accented "
                  "note (280 → 415 Hz), a saw's harmonics through it, the accent sweep's switch and charge, the wave and "
                  "its unison voices; every Play control of that engine", "Strings leaves the Mode switch when the engine "
                  "is not String, as today", "knobs 36 → 42 px, macros 40, heroes 52 → 56; labels of every size on one "
                  "baseline; Glide at its real turn (0.54, was 0.45)"],
         still=["the 808's start handle sat at +12 st while its curve began at +16.8 (the knock)"]),
    dict(n=6, lenses=(5, 4, 4, 4, 5), score=8.8,
         changed=["the coordinator's review against today's 200 % shots, 2026-12-21"],
         still=["808: the start handle off its own curve; «in 40 ms» over a handle at 13 ms", "the macro knobs' top tick "
                "crossed the band's edge", "smooth plates where today has the skin's pebbled vinyl", "no value arcs from "
                "the default, no default notches", "«B 4.0e-4» and the frets 17, 19, 21 gone from the readout"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["808: the drop drawn alone in red with its handle on it; the knock's share apart, a light wedge over "
                  "it, named in the legend (+4.8 st, gone in 8 ms); the time handle where the drop lands, at 40 ms, as "
                  "the words say (today's stands at the −20 dB knee, 13 ms, labelled 40 ms)",
                  "macro knobs without the track and with a 2.8 px scale inside a 51 px band",
                  "Material::Tolex back: a pebbled vinyl lit from the upper left, measured against today's shots — "
                  "plates σ 4.4 / 4.6 / 4.4 grey levels in Slate / Paper / Night (today 4.4 / 4.6 / 4.4), the case "
                  "σ 13.2 / 13.4 / 11.7 (today 13.1 / 13.5 / 13.3); it only shades, contrast pairs unchanged",
                  "every knob as the kit paints it: the track, the value's arc from the default in the pilot's blue, "
                  "the default's notch where it is not an end (Hardness 50 %, Brightness 45 %, Sustain 6 s, …), on the "
                  "three engines", "the facts line has «B 4.0e-4» again, the board its frets 17, 19 and 21",
                  "compared once more with today: what still differs is listed in the coordinator's reply"],
         still=["nothing I know to change: three engines measured in Slate, Paper and Night"]),
]
EXTRA = [("gravis-A-808.png", "El motor 808: el golpe tal como suena, la bajada de tono y sus dos tiradores"),
         ("gravis-A-synth.png", "El motor Sinte: el filtro de diodos puesto (azul) y en pleno acento (rojo), con los armónicos "
                                "de la sierra que lo atraviesan")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", 0), UNIT, "A-808")
    save(option_a("slate", 1), UNIT, "A-synth")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (12, 68, 530, 276), "Slate: cuerpo, pastillas y pulsación a escala"),
                     ("slate", (12, 284, 412, 556), "Slate: lo que oyen las pastillas"),
                     ("paper", (420, 284, 1028, 556), "Paper: el panel del amplificador"),
                     ("night", (500, 30, 1028, 276), "Night: el mástil y lo que suena")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
