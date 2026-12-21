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
from svgkit import SANS, MONO, COND, mix, ang, pt, well, A0, A1  # noqa: F401

UNIT = "gravis"
NAME_ES = "Gravis (bajo)"
DIRS = {"A": "«El bajo»", "B": "«Escalera»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(CASE="#18191c", CASE_HI="#222327", GRAIN="#0b0c0d", PLATE="#30343b", PLATE_EDGE="#08090a",
                  LABEL="#eef1f6", DIM="#bcc4cf", INK="#f6f8fb", ACC="#8fb0ff", ACC_T="#a9c3ff", RED_T="#ffa3ad",
                  WELL="#0c0d10", WELL_EDGE="#000000", SKIRT="#c8ccd2", SKIRT_LO="#8b9097", RIM="#e6e9ee",
                  HEADC="#15161a", LINE="#ffffff", SCALE="#cdd3dc", SEG="#1b1d21", SEG_ON="#2f4a86", SHADE=0.5,
                  KEY_W="#eef0f3", KEY_B="#141519", LIT="#7ea2ff"),
    "paper": dict(CASE="#d3d6da", CASE_HI="#dee0e4", GRAIN="#b7bbc1", PLATE="#eef0f3", PLATE_EDGE="#8e949c",
                  LABEL="#1a1d22", DIM="#4d5560", INK="#111318", ACC="#1c4bc4", ACC_T="#1c4bc4", RED_T="#b2152f",
                  WELL="#ffffff", WELL_EDGE="#8a9099", SKIRT="#dfe2e6", SKIRT_LO="#a9aeb5", RIM="#3b4047",
                  HEADC="#1b1d21", LINE="#ffffff", SCALE="#383e47", SEG="#dadde2", SEG_ON="#c9d6f6", SHADE=0.18,
                  KEY_W="#fbfbfc", KEY_B="#23262b", LIT="#4f7bea"),
    "night": dict(CASE="#0d0e10", CASE_HI="#15161a", GRAIN="#050506", PLATE="#1c1f25", PLATE_EDGE="#000000",
                  LABEL="#e4e8ee", DIM="#a9b1bc", INK="#f0f3f8", ACC="#8fb0ff", ACC_T="#a9c3ff", RED_T="#ff9aa5",
                  WELL="#060709", WELL_EDGE="#000000", SKIRT="#a4a9b1", SKIRT_LO="#6a6f77", RIM="#c6cbd2",
                  HEADC="#0c0d10", LINE="#ffffff", SCALE="#aab1bb", SEG="#101216", SEG_ON="#25407a", SHADE=0.6,
                  KEY_W="#d8dbe0", KEY_B="#0c0d10", LIT="#7ea2ff"),
}
# The scope: dark in every theme, a step deeper at night.
GLASS_T = {
    "slate": dict(GL="#0c1220", GL_EDGE="#465169", GL_INK="#eef3fc", GL_DIM="#aab8cf", GL_GRID="#1f2a3d",
                  WIRE="#7f8ca3", BODY="#1a2438", BODY_LINE="#5e6f8f", STEEL="#d3d8e0", BLUE="#8fb4ff", RED="#ff8d99"),
    "paper": dict(GL="#101827", GL_EDGE="#6b7790", GL_INK="#eef3fc", GL_DIM="#aab8cf", GL_GRID="#223049",
                  WIRE="#8592a9", BODY="#1d283d", BODY_LINE="#64759a", STEEL="#d3d8e0", BLUE="#8fb4ff", RED="#ff8d99"),
    "night": dict(GL="#070b14", GL_EDGE="#353f54", GL_INK="#e6ecf7", GL_DIM="#a1afc6", GL_GRID="#18212f",
                  WIRE="#76839a", BODY="#121a29", BODY_LINE="#4f5f7e", STEEL="#c6ccd5", BLUE="#93b6ff", RED="#ff8d99"),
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
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.grain(CASE, GRAIN, n=420, size=64, seed=11, rmax=1.1, op=0.55),
           op=0.55 if THEME != "paper" else 0.22)


def plate(s, x, y, w, h, r=6):
    """The amplifier's faceplate (Plate::Badge): anodised, a bright bevel, four screws' shadows."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.08)), (0.3, PLATE),
                                      (1, mix(PLATE, "#000000", 0.10))]), stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.18 if THEME != "paper" else 0.8)


def head(s, x, y, text, size=11.5, ink=None):
    """The skin's lettering: tracked capitals, semi-bold, condensed."""
    s.text(x, y, text.upper(), size, ink or LABEL, COND, 600, track=0.14)


def knob(s, cx, cy, r, v, tight=False):
    """A chicken-head (KnobShape::ChickenHead): a spun skirt, the bakelite head with its white
    line to the printed scale (eleven marks, the ends and the middle longer)."""
    for i in range(11):
        a = ang(i / 10)
        long = i in (0, 5, 10)
        x0, y0 = pt(cx, cy, r + (3 if not tight else 1.8), a)
        x1, y1 = pt(cx, cy, r + ((8.5 if long else 6) if not tight else (4 if long else 3)), a)
        s.line(x0, y0, x1, y1, SCALE, 1.6 if long else 1.1)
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


def cell(s, cx, top, label, r, v, value, unit, size=11.5, ink=None):
    """Label, knob, value — the value's baseline the same for every size of knob in a row."""
    big = r > 20
    s.text(cx, top + (7 if big else 11), label, size, ink or LABEL, SANS, 600, "middle")
    cy = top + (49 if big else 47)
    knob(s, cx, cy, r, v)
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
    facts = f"5 strings · 864 mm · 21 frets · 10th partial {stretch_ct(10):+.0f} ct"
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
    yb = YC + half_span(PU1) + 30
    s.text(xm(PU1) - 11, yb, f"Bridge {PU1:.0f} mm", 11.5, BLUE, SANS, 600, "end")
    s.text(xm(PU2) + 11, YC + half_span(PU2) + 30, f"Neck {PU2:.0f} mm", 11.5, BLUE, SANS, 600)
    for k in (3, 5, 7, 9, 12, 15):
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
        cell(s, cx, top, lab, 18, lv, val, "%")
        gx = cx - tw(lab, 11.5, SANS, 600) / 2 - 12
        s.poly([(gx - 4.5, top + 3), (gx + 4.5, top + 3), (gx, top + 10.5)], fill=fill, stroke=ACC_T, sw=1.2, closed=True)
    cell(s, x0 + 312, top, "Tone", 26, 1.0, "100", "%", size=12.5)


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
    cell(s, 566, y0 + 24, "Brightness", 18, 0.6, "60", "%")
    cell(s, 637, y0 + 24, "Fret buzz", 18, 0.3, "30", "%")
    pilots(s, COL2, y0 + 30, 98, ["Finger", "Pick", "Slap", "Palm mute"], 0)
    for cx, (lab, v, val) in zip((830, 905, 980), (("Hardness", 0.65, "65"), ("Mute", 0.0, "0"), ("Noises", 0.3, "30"))):
        cell(s, cx, y0 + 24, lab, 18, v, val, "%")
    decay_scope(s, COL1, ym + 30, 82)
    cell(s, 566, ym + 24, "Sustain", 26, 0.713, "6.00", "s", size=12.5)
    cell(s, 637, ym + 24, "Let go", 18, 0.4375, "150", "ms")
    pilots(s, COL2, ym + 30, 98, ["Tube", "Tape", "Fold", "Hard"], 0)
    for cx, (lab, v, val, u) in zip((830, 905, 980), (("Drive", 0.0, "0", "%"), ("Sub", 0.0, "0", "%"),
                                                      ("Glide", 0.45, "60.0", "ms"))):
        cell(s, cx, ym + 24, lab, 18, v, val, u)


def selectors(s, y=35):
    """On the Tolex over the glass: the engine (it re-lays the glass and the plate), the voice mode
    and what sounds now."""
    s.circle(24, y + 13, 7, fill="#05070b")
    s.circle(24, y + 13, 5.4, fill=ACC)
    s.circle(22.4, y + 11, 1.6, fill="#ffffff", op=0.85)
    head(s, 40, y + 17, "Engine", 11.5, LABEL)
    switch(s, 104, y, ["808", "Synth", "String"], 2, 88, marks=[m_808, m_saw, m_string])
    head(s, 392, y + 17, "Mode", 11.5, LABEL)
    switch(s, 442, y, ["Legato", "Mono", "Strings"], 0, 78)
    well(s, 836, y + 2, 192, 22, 3, ground=WELL, edge=WELL_EDGE)
    s.text(932, y + 17.4, "D2 · 73.42 Hz · fret 5", 12, INK, MONO, 500, "middle")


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


def bands(s, y=562, h=44, split=262):
    plate(s, 12, y, split - 18, h, r=5)
    head(s, 24, y + 21, "Macros")
    more(s, 24 + 0, y + 33)
    knob(s, 120, y + h / 2, 18, 0.0, tight=True)
    s.text(150, y + h / 2 - 3, "Neck pickup", 11.5, LABEL, SANS, 600)
    s.text(150, y + h / 2 + 13, "0 %", 12, INK, MONO, 500)
    plate(s, split, y, W - 12 - split, h, r=5)
    head(s, split + 12, y + 21, "Modulation")
    more(s, split + 12 + 0, y + 33)
    cx = split + 118
    cw = (W - 18 - cx) / len(SOURCES)
    for i, (name, hue) in enumerate(SOURCES):
        x, yy = cx + i * cw, y + (h - 22) / 2
        s.rect(x, yy, cw - 6, 22, 3, fill=SEG, stroke=PLATE_EDGE, sw=0.8)
        s.rect(x + 4, yy + 4, 2.6, 14, 1, fill=src(hue))
        s.text(x + 13, yy + 15, name, 11, INK, COND, 600, track=0.03)


def keyboard(s, y=612, h=40, lit=(38,), lo=24, n_white=36, x0=12, x1=1028):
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
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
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
         "con 808 el cristal enseña el golpe — la caída de tono y el decaimiento — y el panel pasa a Tono, Timbre y "
         "Envolvente; con Sinte, la onda y el filtro de 303 con Osc, Filtro y Acento; Salida, Macros y teclado no se mueven.",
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
         "808 (the pitch drop and decay; Pitch, Tone, Envelope) and Synth (the wave and the 303 filter; Osc, Filter, "
         "Accent); Output, Macros and the keyboard stay put",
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
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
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
