"""Modulus (the FM synth, 1040 × 680, Play view) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/instruments.rs MODULUS): a matte umber panel, an 80s digital synth's
(Material::Matte), its operators and spectrum on a liquid-crystal display (Display::Lcd), membrane
keys with a teal-green bar (SwitchShape::Custom(membrane)), soft knobs (KnobShape::Soft) with a lit
dot, condensed capitals, mono readouts, the name's stripe (Plate::Stripe).

A «Algoritmo» (pick): one tall liquid-crystal screen that is the patch — the operators as big rings
    wired in the algorithm (each with its letter and its ratio inside, the index on its wire, the
    carriers' level on the wire to OUT, the operators not in use on a shelf), and under them, on
    the same glass, the partials those wires make (each stack's own: solid from A, outlined from
    C), computed from the ratios and the indices by Bessel's law. At its right the morph square big
    enough to play (the second hero), the Easy macros with Brightness and Harmonic the heroes, and
    the voice in one inline row.
B «Tabla DX»: the operators as a table on the LCD (letter, ratio, index, level, envelope), the
    algorithm small beside it, the spectrum a strip.
"""
import math

from common5 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt  # noqa: F401

UNIT = "modulus"
NAME_ES = "Modulus (sintetizador FM)"
DIRS = {"A": "«Algoritmo»", "B": "«Tabla DX»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(GLOW=0, CARR=0.17, CASE="#231b17", PANEL="#43352e", PANEL_HI="#4c3d35", EDGE="#140e0b",
                  LABEL="#f0e5de", DIM="#cbb8ad", INK="#fff6ef", WELL="#150f0c", WELL_EDGE="#000000",
                  ACC="#37d99a", ACC_D="#1f9a6b", AMB="#f5b13d", BODY="#2b211c", RIM="#97806f",
                  TRACK="#2a201b", KEY="#31261f", KEY_ON="#4d3d34", SHADE=0.42,
                  LCD="#a9b696", LCD_LO="#98a685", LCD_INK="#1a2412", LCD_DIM="#2c3a1f",
                  LCD_GRID="#8c9a7a", OUT_INK="#dbe5cc", KEY_W="#e6ebef", KEY_B="#1b1511", BAND="#3c2f29"),
    "paper": dict(GLOW=0, CARR=0.2, CASE="#ded0c7", PANEL="#efe4dd", PANEL_HI="#f7efea", EDGE="#b7a194",
                  LABEL="#2c201a", DIM="#5f4c41", INK="#1c130e", WELL="#fcf8f5", WELL_EDGE="#ad988b",
                  ACC="#0f8a5a", ACC_D="#0f8a5a", AMB="#9a6204", BODY="#e6d8cf", RIM="#8a7364",
                  TRACK="#d6c5ba", KEY="#e4d6cd", KEY_ON="#fdf9f6", SHADE=0.12,
                  LCD="#bcc7a6", LCD_LO="#adb996", LCD_INK="#1a2412", LCD_DIM="#34432a",
                  LCD_GRID="#9caa86", OUT_INK="#e6efd8", KEY_W="#f7f8fa", KEY_B="#2a201a", BAND="#e6d9d0"),
    "night": dict(GLOW=1, CARR=0.10, CASE="#120c0a", PANEL="#261d19", PANEL_HI="#2e2420", EDGE="#060403",
                  LABEL="#e9dcd4", DIM="#bfaa9f", INK="#fff2ea", WELL="#0a0706", WELL_EDGE="#000000",
                  ACC="#37d99a", ACC_D="#1f9a6b", AMB="#f5b13d", BODY="#1d1512", RIM="#7f6b5d",
                  TRACK="#1c1512", KEY="#211813", KEY_ON="#3a2d26", SHADE=0.6,
                  LCD="#99a885", LCD_LO="#8a9876", LCD_INK="#121a0b", LCD_DIM="#1d2813",
                  LCD_GRID="#74825f", OUT_INK="#d3dfc1", KEY_W="#d7dce1", KEY_B="#0f0b09", BAND="#1e1714"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The unit's state on the boards (today's shot, the electric piano): A ← B (×14, index 1.40), C ← D
# (×1, index 2.20), A at 0 dB and C at −4 dB to OUT, E–H free, B selected; topology Free, the DX7
# menu, graph view; morph at the first corner, no corner stored; Easy macros all 0; Poly, glide
# 0 ms, transpose 0, tune 0, gain +4.5 dB; macros Tine and Bark 0; C4 played.
F0 = 261.63
STACKS = [("A", 1.0, 0.0, "B", 14.0, 1.40), ("C", 1.0, -4.0, "D", 1.0, 2.20)]  # carrier, ratio, dB, mod, ratio, index
CARSON, NYQ = 9400.0, 24000.0
EASY = [("Brightness", "0"), ("Harmonic", "0"), ("Detune", "0"), ("Attack", "0"), ("Decay", "0"),
        ("Sustain", "0"), ("Release", "0")]
SOURCES = [("ENV1", "#f5b13d"), ("LFO1", "#b48cf0"), ("LFO2", "#b48cf0"), ("VEL", "#6aa6f0"),
           ("RELVEL", "#6aa6f0"), ("KEY", "#6aa6f0"), ("RND", "#6aa6f0"), ("BEND", "#f07aa6"),
           ("PRESS", "#f07aa6"), ("SLIDE", "#f07aa6"), ("MW", "#9ccf5a"), ("AT", "#9ccf5a"),
           ("PB", "#9ccf5a"), ("EXPR", "#9ccf5a"), ("SUS", "#9ccf5a")]


# ------------------------------------------------------------------ the law
def bessel(n, x):
    """J_n(x), the integral (trapezoid): J_n = 1/π ∫0^π cos(nτ − x sin τ) dτ."""
    n_ = abs(n)
    m = 400
    tot = 0.0
    for i in range(m + 1):
        t = math.pi * i / m
        w = 0.5 if i in (0, m) else 1.0
        tot += w * math.cos(n_ * t - x * math.sin(t))
    j = tot / m
    return j if (n >= 0 or n_ % 2 == 0) else -j


def partials():
    """The two stacks' partials at the strike: carrier level × J_n(index) at |fc + n·fm| (a negative
    frequency folds back with its sign), summed where they meet. (stack, Hz, dB)."""
    out = []
    for k, (c, rc, db, m, rm, idx) in enumerate(STACKS):
        acc = {}
        for n in range(-12, 13):
            f = F0 * (rc + n * rm)
            a = bessel(n, idx)
            sg = 1.0
            if f < 0:
                f, sg = -f, -1.0
            key = round(f, 2)
            acc[key] = acc.get(key, 0.0) + sg * a
        lin = 10 ** (db / 20)
        for f, a in acc.items():
            v = 20 * math.log10(max(abs(a) * lin, 1e-6))
            if v > -72 and 30 < f < NYQ:
                out.append((k, f, v))
    return out


# ------------------------------------------------------------------ parts
def matte(s, x, y, w, h, r=6):
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PANEL, "#ffffff", 0.05)), (1, mix(PANEL, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.08)


def stripe(s, x, y, text, w=None, size=12):
    """A section name over the case's stripe (Plate::Stripe): a teal bar, condensed capitals."""
    s.rect(x, y - 9, 3, 11, 1, fill=ACC)
    s.text(x + 9, y, text, size, LABEL, COND, 600, track=0.10, upper=True)
    x1 = x + 9 + tw(text.upper(), size, COND, 600, 0.10)
    if w:
        s.line(x1 + 8, y - 4, x + w, y - 4, mix(PANEL, LABEL, 0.25), 1)
    return x1


def soft(s, cx, cy, r, v, default=0.5, ticks=0):
    """A soft rubber knob (KnobShape::Soft): a matte body with a satin rim, a lit dot; the value an
    arc in the teal round it, from its default."""
    s.path(arc(cx, cy, r + 4, ang(0), ang(1)), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 4, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2, 2.2, 0.5))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.16)), (0.8, BODY), (1, mix(BODY, "#000000", 0.25))],
                                   cx=0.42, cy=0.32, r=0.8))
    s.circle(cx, cy, r - 0.8, fill="none", stroke=RIM, sw=1.6)
    s.circle(cx, cy, r * 0.7, fill=s.rad([(0, mix(BODY, "#ffffff", 0.10)), (1, mix(BODY, "#000000", 0.1))],
                                         cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.52, ang(v))
    s.circle(px, py, max(2.4, r * 0.09), fill=ACC)


def well(s, x, y, w, h=20, r=3):
    s.rect(x, y, w, h, r, fill=WELL)
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke=WELL_EDGE, sw=1, op=0.6)


def vtext(s, cx, y, value, unit, size=12, ink=None):
    vw = tw(value, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (3 + uw if unit else 0)) / 2
    s.text(x0, y, value, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 3, y, unit, 11, DIM, SANS, 500)


def cell(s, cx, top, label, r, v, value, unit, default=0.5, size=11.5):
    s.text(cx, top, label, size, LABEL, COND, 600, "middle", track=0.05, upper=True)
    cy = top + 12 + r + 4
    soft(s, cx, cy, r, v, default)
    vtext(s, cx, cy + r + 21, value, unit)
    return cy


def membrane(s, x, y, w, h, word, on, size=11.5):
    """A membrane key (SwitchShape::Custom(membrane)): a flat key under a film, its bar lit teal when on."""
    s.rect(x, y, w, h, 3, fill=mix(KEY_ON if on else KEY, "#ffffff", 0.05), stroke=EDGE, sw=0.8)
    s.rect(x + 6, y + 4, w - 12, 2.6, 1, fill=ACC if on else mix(KEY, LABEL, 0.30))
    s.text(x + w / 2, y + h / 2 + size * 0.36 + 2, word, size, INK if on else LABEL, COND, 600, "middle",
           track=0.04)


def menu(s, x, y, w, text, h=24):
    s.rect(x, y, w, h, 3, fill=WELL, stroke=WELL_EDGE, sw=0.8)
    s.text(x + 9, y + h / 2 + 4, text, 12, INK, COND, 600)
    cx, cy = x + w - 13, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def chevron(s, cx, cy, d):
    s.poly([(cx + 3 * d, cy - 5), (cx - 3 * d, cy), (cx + 3 * d, cy + 5)], stroke=DIM, sw=1.6)


def lcd(s, x, y, w, h, r=5):
    """The liquid crystal (Display::Lcd): a bezel, the green ground, its film's soft light."""
    s.rect(x - 4, y - 4, w + 8, h + 8, r + 3, fill=mix(EDGE, "#000000", 0.2))
    s.rect(x, y, w, h, r, fill=s.lin([(0, LCD), (1, LCD_LO)]))
    s.rect(x + 1, y + 1, w - 2, h * 0.35, r, fill=s.lin([(0, "#ffffff", 0.16), (1, "#ffffff", 0)]))
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke="#000", sw=1, op=0.35)


# ------------------------------------------------------------------ the screen: the patch and its sound
LX, LY, LW, LH = 20, 74, 540, 446


def ring(s, cx, cy, r, letter, ratio, carrier=False, selected=False, spare=False):
    """An operator: a ring with its letter and its ratio inside; the carriers filled, the one
    selected ringed twice; a spare one small and dim, its letter only."""
    ink = LCD_DIM if spare else LCD_INK
    if selected:
        s.circle(cx, cy, r + 5, fill="none", stroke=LCD_INK, sw=1.4)
    s.circle(cx, cy, r, fill=mix(LCD_LO, LCD_INK, CARR) if carrier else mix(LCD, "#ffffff", 0.18),
             stroke=ink, sw=2.6 if not spare else 1.4)
    if spare:
        s.text(cx, cy + 4.5, letter, 12.5, ink, COND, 600, "middle")
        return
    s.text(cx, cy + 1, letter, 21, ink, COND, 600, "middle")
    s.text(cx, cy + 19, ratio, 12.5, ink, MONO, 600, "middle")


def wire(s, x, y0, y1, arrow=True):
    data_open(s)
    s.line(x, y0, x, y1 - (7 if arrow else 0), LCD_INK, 2.4)
    if arrow:
        s.poly([(x - 5, y1 - 8), (x + 5, y1 - 8), (x, y1)], fill=LCD_INK, closed=True)
    data_close(s)


def graph(s):
    x, y = LX, LY
    R = 36
    y_mod, y_car, y_out = y + 58, y + 176, y + 236
    s.rect(x + 16, y_out, 420, 14, 2, fill=mix(LCD_LO, LCD_INK, 0.78))
    s.text(x + 24, y_out + 11, "OUT", 11, OUT_INK, COND, 600, track=0.1)
    for k, (c, rc, db, m, rm, idx) in enumerate(STACKS):
        cx = x + 128 + k * 196
        # the wire from the modulator to the carrier, parted round its index
        wire(s, cx, y_mod + R + (5 if m == "B" else 0), y_mod + 50, arrow=False)
        wire(s, cx, y_mod + 71, y_car - R - 1)
        s.rect(cx - 25, y_mod + 50, 50, 21, 3, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_INK, sw=1.2)
        s.text(cx, y_mod + 65, f"{idx:.2f}", 13, LCD_INK, MONO, 600, "middle")
        s.text(cx + 34, y_mod + 65, "index", 11.5, LCD_DIM, SANS, 500)
        wire(s, cx, y_car + R + 1, y_out)
        s.text(cx + 12, y_out - 5, f"{db:+.1f} dB".replace("-", "−"), 11.5, LCD_INK, MONO, 500)
        ring(s, cx, y_mod, R, m, f"×{rm:.2f}", selected=(m == "B"))
        ring(s, cx, y_car, R, c, f"×{rc:.2f}", carrier=True)
    s.text(x + 498, y + 22, "spare", 11.5, LCD_DIM, SANS, 500, "middle")
    for i, op in enumerate("EFGH"):
        ring(s, x + 498, y + 46 + i * 40, 14, op, "", spare=True)


FMIN = 60.0


def sx(f):
    return LX + 46 + (LW - 62) * math.log(f / FMIN) / math.log(NYQ / FMIN)


def sy(db):
    y0, y1 = LY + 288, LY + 402
    return y0 + (y1 - y0) * (0.0 - max(-72.0, min(0.0, db))) / 72.0


def spectrum(s):
    x, y = LX, LY
    s.line(x + 14, y + 258, x + LW - 14, y + 258, LCD_DIM, 1, op=0.55, dash="2 4")
    ty = y + 276
    s.text(x + 16, ty, "C4 at the strike", 12, LCD_INK, SANS, 600)
    kx = x + 134
    s.rect(kx, ty - 9, 5, 10, 0.5, fill=LCD_INK)
    s.text(kx + 11, ty, "A from B", 11.5, LCD_INK, SANS, 500)
    kx += 78
    s.rect(kx, ty - 9, 5, 10, 0.5, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_INK, sw=1.3)
    s.text(kx + 12, ty, "C from D", 11.5, LCD_INK, SANS, 500)
    y0, y1 = LY + 288, LY + 402
    for db in (0, -24, -48, -72):
        s.line(sx(FMIN), sy(db), sx(NYQ), sy(db), LCD_GRID, 0.9)
        s.text(sx(FMIN) - 6, sy(db) + 4, str(db).replace("-", "−"), 11, LCD_DIM, MONO, 500, "end")
    for f in (100, 200, 500, 1000, 2000, 5000, 10000, 20000):
        s.line(sx(f), y0, sx(f), y1, LCD_GRID, 0.8)
        lab = f"{f // 1000}k" if f >= 1000 else str(f)
        s.text(sx(f), y1 + 15, lab, 11, LCD_DIM, MONO, 500, "middle")
    s.text(sx(FMIN) - 6, y1 + 15, "Hz", 11, LCD_DIM, SANS, 500, "end")
    # Carson's edge: the highest band the voice makes
    cxx = sx(CARSON)
    s.line(cxx, y0, cxx, y1, LCD_INK, 1.4, dash="4 3")
    s.text(cxx - 6, ty, "Carson 9.40 kHz", 11.5, LCD_INK, SANS, 500, "end")
    data_open(s)
    for k, f, db in sorted(partials()):
        xx, yy = sx(f) + (-3.4 if k == 0 else 3.4), sy(db)
        hh = y1 - yy
        if hh < 1:
            continue
        if k == 0:
            s.rect(xx - 2.6, yy, 5.2, hh, 0.6, fill=LCD_INK)
        else:
            s.rect(xx - 2.6, yy, 5.2, hh, 0.6, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_INK, sw=1.3)
    data_close(s)
    s.text(x + 16, y + LH - 9, "Voice rate ×2 · guard: show · nothing folds back", 11.5, LCD_DIM, SANS, 500)


# ------------------------------------------------------------------ the right side
def morph(s):
    stripe(s, 588, 58, "Morph", 432)
    x, y, w = 590, 72, 216
    lcd(s, x, y, w, w)
    m = 26
    gx0, gy0, gx1, gy1 = x + m, y + m, x + w - m, y + w - m
    for i in range(5):
        a = i / 4
        s.line(gx0 + (gx1 - gx0) * a, gy0, gx0 + (gx1 - gx0) * a, gy1, LCD_GRID, 0.9)
        s.line(gx0, gy0 + (gy1 - gy0) * a, gx1, gy0 + (gy1 - gy0) * a, LCD_GRID, 0.9)
    for n, (cx, cy) in {1: (gx0, gy1), 2: (gx1, gy1), 3: (gx0, gy0), 4: (gx1, gy0)}.items():
        ox = -1 if cx == gx0 else 1
        oy = -1 if cy == gy0 else 1
        s.rect(cx + ox * 13 - 9, cy + oy * 13 - 9, 18, 18, 3, fill=mix(LCD, "#ffffff", 0.18), stroke=LCD_INK, sw=1.4)
        s.text(cx + ox * 13, cy + oy * 13 + 4.5, str(n), 12, LCD_INK, MONO, 600, "middle")
    s.text(x + w / 2, y + w / 2 - 6, "store a corner", 12.5, LCD_INK, SANS, 600, "middle")
    s.text(x + w / 2, y + w / 2 + 10, "to morph", 12.5, LCD_INK, SANS, 600, "middle")
    px, py = gx0, gy1
    s.circle(px, py, 12, fill="none", stroke=LCD_INK, sw=1.8)
    s.circle(px, py, 6, fill=LCD_INK)
    for cy, lab in ((116, "X"), (226, "Y")):
        s.text(914, cy - 30, f"MORPH {lab}", 11.5, LABEL, COND, 600, "middle", track=0.05)
        soft(s, 914, cy, 26, 0.0, 0.0)
        vtext(s, 914, cy + 45, "0", "%")


def easy(s):
    y = 300
    s.line(588, y - 4, 1020, y - 4, mix(PANEL, LABEL, 0.22), 1)
    stripe(s, 588, y + 16, "Easy", 340)
    membrane(s, 944, y + 2, 76, 22, "Bake", False)
    cells = [(618, 27), (696, 27), (766, 20), (826, 20), (886, 20), (944, 20), (1000, 20)]
    for (cx, r), (lab, v) in zip(cells, EASY):
        cell(s, cx, y + 40, lab, r, 0.5, v, "%", 0.5, 11.5)


def voice(s):
    y = 448
    s.line(588, y - 4, 1020, y - 4, mix(PANEL, LABEL, 0.22), 1)
    stripe(s, 588, y + 16, "Voice", 240)
    for i, wd in enumerate(("Poly", "Mono", "Legato")):
        membrane(s, 838 + i * 62, y + 2, 58, 22, wd, i == 0)
    for i, (lab, v, val, unit, dflt) in enumerate((("Glide", 0.0, "0", "ms", 0.0), ("Transpose", 0.5, "0", "st", 0.5),
                                                   ("Tune", 0.5, "0", "ct", 0.5), ("Gain", 0.62, "+4.5", "dB", 0.5))):
        cx = (610, 704, 834, 932)[i]
        soft(s, cx, y + 56, 20, v, dflt)
        s.text(cx + 30, y + 52, lab, 11.5, LABEL, COND, 600, track=0.05, upper=True)
        vw = tw(val, 12, MONO, 500)
        s.text(cx + 30, y + 68, val, 12, INK, MONO, 500)
        s.text(cx + 33 + vw, y + 68, unit, 11, DIM, SANS, 500)


def bottom(s):
    """The instrument's own band: the two macros and the fifteen Modulation sources; the section's
    name is the grid's first cell, so its two rows close."""
    for x0, x1 in ((8, 300), (306, 1032)):
        s.rect(x0, 535.5, x1 - x0, 56, 5, fill="#000", op=SHADE)
        s.rect(x0, 534, x1 - x0, 56, 5, fill=s.lin([(0, mix(BAND, "#ffffff", 0.05)), (1, BAND)]), stroke=EDGE, sw=0.8)
    stripe(s, 18, 556, "Macros", size=12)
    s.text(18, 577, "⋯", 13, DIM, SANS, 600)
    for i, lab in enumerate(("Tine", "Bark")):
        cx = 128 + i * 92
        soft(s, cx, 562, 20, 0.0, 0.0)
        s.text(cx + 28, 558, lab, 11.5, LABEL, COND, 600, track=0.05, upper=True)
        s.text(cx + 28, 574, "0 %", 12, INK, MONO, 500)
    x0, cw = 316, (1026 - 316) / 8
    s.rect(x0 + 2, 547, 3, 11, 1, fill=ACC)
    s.text(x0 + 9, 556, "MODULATION", 11.5, LABEL, COND, 600, track=0.03)
    s.text(x0 + 9, 575, "⋯", 13, DIM, SANS, 600)
    for i, (name, hue) in enumerate(SOURCES):
        cx, cy = x0 + ((i + 1) % 8) * cw, 540 + ((i + 1) // 8) * 25
        s.rect(cx, cy, cw - 6, 21, 3, fill=mix(KEY, "#ffffff", 0.05), stroke=EDGE, sw=0.8)
        s.rect(cx + 4, cy + 4, 2.6, 13, 1, fill=hue if THEME != "paper" else mix(hue, "#000000", 0.4))
        s.text(cx + 12, cy + 15, name, 11.5, INK, COND, 600, track=0.02)


def keyboard(s, y=600, h=52, lo=36, n_white=36, x0=8, x1=1032, lit=(60,)):
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(CASE, "#000000", 0.25) if THEME != "paper" else "#cfbfb5")
    s.rect(x0 + 4, y + 2, x1 - x0 - 8, 3, 1, fill=ACC_D)
    ky, kh = y + 5, h - 8
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        x = x0 + 4 + i * wk
        k = lo + i // 7 * 12 + whites[i % 7]
        on = k in lit
        fill = s.lin([(0, mix(ACC, "#ffffff", 0.3)), (1, ACC)]) if on else \
            s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=fill)
    for i in range(n_white - 1):
        if i % 7 in (2, 6):
            continue
        x = x0 + 4 + (i + 1) * wk - wk * 0.3
        s.rect(x, ky, wk * 0.6, kh * 0.6, 1.5, fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.2)), (1, KEY_B)]))
    for i in range(0, n_white, 7):
        k = lo + i // 7 * 12
        s.text(x0 + 8 + i * wk, ky + kh - 5, f"C{k // 12 - 1}", 11, "#0d2017" if k in lit else "#5a4a40",
               SANS, 600 if k in lit else 500)


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=CASE)
    matte(s, 8, 34, 562, 494)
    matte(s, 576, 34, 456, 494)
    # the algorithm's controls over the screen
    stripe(s, 20, 58, "Algorithm")
    chevron(s, 196, 54, 1)
    menu(s, 206, 42, 104, "Free")
    chevron(s, 320, 54, -1)
    menu(s, 334, 42, 86, "DX7")
    membrane(s, 436, 42, 60, 24, "Graph", True)
    membrane(s, 500, 42, 60, 24, "Grid", False)
    lcd(s, LX, LY, LW, LH)
    graph(s)
    spectrum(s)
    morph(s)
    easy(s)
    voice(s)
    bottom(s)
    keyboard(s)
    return s


# ------------------------------------------------------------------ B
def option_b():
    """«Tabla DX»: the operators as a table on the LCD, the algorithm small, the spectrum a strip."""
    use("slate")
    s = frame(UNIT, CASE, theme="slate", header=HEAD, footer=FOOT)
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=CASE)
    matte(s, 8, 34, 1024, 494)
    stripe(s, 20, 58, "Algorithm")
    chevron(s, 196, 54, 1)
    menu(s, 206, 42, 104, "Free")
    chevron(s, 320, 54, -1)
    menu(s, 334, 42, 86, "DX7")
    membrane(s, 436, 42, 60, 24, "Graph", False)
    membrane(s, 500, 42, 60, 24, "Grid", True)
    lcd(s, 20, 74, 720, 262)
    cols = [(44, "Op"), (110, "Ratio"), (220, "Into"), (300, "Index"), (400, "Level"), (520, "Envelope")]
    for x, wd in cols:
        s.text(x, 94, wd, 11.5, LCD_DIM, COND, 600, track=0.06, upper=True)
    s.line(30, 101, 730, 101, LCD_INK, 1.2)
    rows = [("A", "×1.00", "OUT", "—", "0.0 dB", True), ("B", "×14.00", "A", "1.40", "—", True),
            ("C", "×1.00", "OUT", "—", "−4.0 dB", True), ("D", "×1.00", "C", "2.20", "—", True)] + \
        [(c, "×1.00", "—", "—", "—", False) for c in "EFGH"]
    for i, (op, ratio, into, idx, lev, used) in enumerate(rows):
        yy = 122 + i * 26
        ink = LCD_INK if used else LCD_DIM
        if op == "B":
            s.rect(28, yy - 16, 704, 23, 3, fill=mix(LCD_LO, LCD_INK, 0.18))
        for (x, _), v in zip(cols, (op, ratio, into, idx, lev)):
            s.text(x, yy, v, 14 if x == 44 else 13, ink, COND if x == 44 else MONO, 600 if x == 44 else 500)
        data_open(s)
        if used:
            pts = [(520, yy + 2), (524, yy - 11), (560, yy - 7), (640, yy - 6), (700, yy + 2)]
            s.poly(pts, stroke=ink, sw=1.6)
        data_close(s)
    # the spectrum, a strip under the table
    global LX, LY, LW, LH
    keep = (LX, LY, LW, LH)
    LX, LY, LW, LH = 20, 80, 720, 440
    lcd(s, 20, 348, 720, 172)
    spectrum(s)
    LX, LY, LW, LH = keep
    stripe(s, 762, 58, "Easy", 180)
    membrane(s, 944, 42, 76, 22, "Bake", False)
    for i, (lab, v) in enumerate(EASY):
        cell(s, 794 + (i % 3) * 92, 82 + (i // 3) * 92, lab, 20, 0.5, v, "%")
    stripe(s, 762, 382, "Morph", 180)
    for cx, lab in ((816, "Morph X"), (932, "Morph Y")):
        cell(s, cx, 402, lab, 22, 0.0, "0", "%", 0.0)
    bottom(s)
    keyboard(s)
    return s


def pairs():
    p_hi, p_lo = mix(PANEL, "#ffffff", 0.05), mix(PANEL, "#000000", 0.06)
    key_g = mix(KEY, "#ffffff", 0.05)
    lit = mix(LCD, "#ffffff", 0.18)
    dark = mix(LCD_LO, LCD_INK, CARR)
    out = [
        ("label on panel", LABEL, p_hi, "text"), ("label on panel, dark end", LABEL, p_lo, "text"),
        ("unit on panel", DIM, p_hi, "text"), ("value on panel", INK, p_hi, "text"),
        ("value in well", INK, WELL, "text"),
        ("membrane word on", INK, mix(KEY_ON, "#ffffff", 0.05), "text"),
        ("membrane word off", LABEL, key_g, "text"), ("source name", INK, key_g, "text"),
        ("macro word on band", LABEL, mix(BAND, "#ffffff", 0.05), "text"),
        ("LCD ink", LCD_INK, LCD_LO, "text"), ("LCD dim ink, light end", LCD_DIM, LCD, "text"),
        ("LCD dim ink, dark end", LCD_DIM, LCD_LO, "text"), ("ring ratio on carrier", LCD_INK, dark, "text"),
        ("ring letter on modulator", LCD_INK, lit, "text"),
        ("OUT word", OUT_INK, mix(LCD_LO, LCD_INK, 0.78), "text"),
        ("wire and rings", LCD_INK, LCD_LO, "ui"), ("partials", LCD_INK, LCD, "ui"),
        ("knob rim on panel", RIM, PANEL, "ui"), ("dot on knob", ACC, BODY, "ui"),
        ("arc on panel", ACC, PANEL, "ui"), ("membrane bar on", ACC, mix(KEY_ON, "#ffffff", 0.05), "ui"),
        ("stripe on panel", ACC, PANEL, "ui"),
        ("LCD grid", LCD_GRID, LCD, "decor"), ("membrane bar off", mix(KEY, LABEL, 0.30), key_g, "decor"),
        ("lit key label", "#0d2017", mix(ACC, "#ffffff", 0.1), "text"),
        ("white key label", "#5a4a40", mix(KEY_W, "#000000", 0.05), "text"),
    ]
    for name, hue in (SOURCES[0], SOURCES[1], SOURCES[3], SOURCES[7], SOURCES[10]):
        out.append((f"source hue {name}", hue if THEME != "paper" else mix(hue, "#000000", 0.4), key_g, "ui"))
    return out


TEXT = dict(hoy_es="", piel_es="", A_es="", B_es="", why_es="", fault_en="", A_en="", B_en="", why_en="")
PASSES = [dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0, changed=["First board"], still=[])]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 70, 566, 330), "Slate: el algoritmo en la pantalla"),
                     ("slate", (14, 326, 566, 526), "Slate: los parciales que hace"),
                     ("paper", (576, 34, 1032, 300), "Paper: el cuadrado de transformación"),
                     ("night", (576, 300, 1032, 530), "Night: fácil y voz")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
