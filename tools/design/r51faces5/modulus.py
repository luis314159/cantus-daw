"""Modulus (the FM synth, 1040 × 680, Play view) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/instruments.rs MODULUS): a matte umber panel, an 80s digital synth's
(Material::Matte), its operators and spectrum on a liquid-crystal display (Display::Lcd), membrane
keys with a teal-green bar (SwitchShape::Custom(membrane)), soft knobs (KnobShape::Soft) with a lit
dot, condensed capitals, mono readouts, the name's stripe (Plate::Stripe).

A «Algoritmo» (pick): one tall liquid-crystal screen that is the patch — the operators as big rings
    wired in the algorithm (each with its letter and its ratio inside, the index on its wire, the
    carriers' level on the wire to OUT, the operators not in use on a shelf), and under them, on
    the same glass, the partials those wires make (each stack's own: solid from A, outlined from
    C), computed from the ratios and the indices by Bessel's law. At its right the Easy macros first
    and widest, Brightness and Harmonic the heroes; under them the morph square with its X and Y and
    the voice on one grid.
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
    "slate": dict(GLOW=0, DIM_OFF="#c0ada1", CARR=0.17, CASE="#231b17", PANEL="#43352e", PANEL_HI="#4c3d35", EDGE="#140e0b",
                  LABEL="#f0e5de", DIM="#cbb8ad", INK="#fff6ef", WELL="#150f0c", WELL_EDGE="#000000",
                  ACC="#37d99a", ACC_D="#1f9a6b", AMB="#f5b13d", BODY="#2b211c", RIM="#97806f",
                  TRACK="#2a201b", KEY="#31261f", KEY_ON="#4d3d34", SHADE=0.42,
                  LCD="#a9b696", LCD_LO="#98a685", LCD_INK="#1a2412", LCD_DIM="#2c3a1f",
                  LCD_GRID="#8c9a7a", OUT_INK="#dbe5cc", KEY_W="#e6ebef", KEY_B="#1b1511", BAND="#3c2f29"),
    "paper": dict(GLOW=0, DIM_OFF="#77645a", CARR=0.2, CASE="#ded0c7", PANEL="#efe4dd", PANEL_HI="#f7efea", EDGE="#b7a194",
                  LABEL="#2c201a", DIM="#5f4c41", INK="#1c130e", WELL="#fcf8f5", WELL_EDGE="#ad988b",
                  ACC="#0f8a5a", ACC_D="#0f8a5a", AMB="#9a6204", BODY="#e6d8cf", RIM="#8a7364",
                  TRACK="#d6c5ba", KEY="#e4d6cd", KEY_ON="#fdf9f6", SHADE=0.12,
                  LCD="#bcc7a6", LCD_LO="#adb996", LCD_INK="#1a2412", LCD_DIM="#34432a",
                  LCD_GRID="#9caa86", OUT_INK="#e6efd8", KEY_W="#f7f8fa", KEY_B="#2a201a", BAND="#e6d9d0"),
    "night": dict(GLOW=1, DIM_OFF="#a5938a", CARR=0.10, CASE="#120c0a", PANEL="#261d19", PANEL_HI="#2e2420", EDGE="#060403",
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
# Two live marks of today's graph (views/inst/fm_graph.rs): each operator's loudness in the newest
# voice (tel::AMP, an arc clockwise from the top) and the source that modulates a number (its frame
# in the source's hue): the preset's macros, Tine on B into A and Bark on D into C.
AMP = {"A": 0.82, "B": 0.35, "C": 0.74, "D": 0.50}
ROUTED = {"B": "Tine", "D": "Bark"}
LCD_BLUE, LCD_VIOLET, LCD_VIOLET_W = "#203f98", "#5a2396", "#3c0d70"  # the kit's highlight and modulation hues as LCD inks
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


# ------------------------------------------------------------------ the same board in Spanish
LANG = "en"
ES = {"Algorithm": "Algoritmo", "Free": "Libre", "Graph": "Grafo", "Grid": "Matriz", "Morph": "Transformación",
      "MORPH X": "TRANSF. X", "MORPH Y": "TRANSF. Y", "store a corner": "guarda una esquina",
      "to morph": "para transformar", "Easy": "Fácil", "Bake": "Fijar", "Brightness": "Brillo", "Harmonic": "Armón.",
      "Detune": "Desaf.", "Attack": "Ataque", "Decay": "Caída", "Sustain": "Sost.", "Release": "Lib.",
      "Voice": "Voz", "Poly": "Poli", "Glide": "Port.", "Transpose": "Transp.", "Tune": "Afin.", "Gain": "Gan.",
      "index": "índice", "selected": "elegido", "Morph X": "Transf. X", "Morph Y": "Transf. Y", "spare": "libres", "OUT": "SALIDA", "C4 at the strike": "C4 al ataque", "A from B": "A de B",
      "C from D": "C de D", "Carson 9.40 kHz": "Carson 9,40 kHz", "MODULATION": "MODULACIÓN",
      "Voice rate ×2 · Auto · Show · nothing folds back":
      "Frecuencia de la voz ×2 · Automática · Mostrar · nada se repliega",
      "loudness now": "volumen ahora", "B to A by Tine, D to C by Bark": "B a A por Tine, D a C por Bark", "by Tine": "por Tine", "by Bark": "por Bark"}


def T(w):
    return ES.get(w, w) if LANG == "es" else w


def spanish(theme="slate"):
    """The board with the locale's Spanish: T() in the parts, the loose words swapped at the end."""
    global LANG
    LANG = "es"
    try:
        s = option_a(theme)
    finally:
        LANG = "en"
    import re
    s.body = [re.sub(r">([^<]+)</text>", lambda m: ">" + (ES.get(m.group(1)) or ES.get(m.group(1).capitalize(), "").upper()
                                                          * m.group(1).isupper() or m.group(1)) + "</text>", b) for b in s.body]
    return s


# ------------------------------------------------------------------ parts
def matte(s, x, y, w, h, r=6):
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PANEL, "#ffffff", 0.05)), (1, mix(PANEL, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.08)


def stripe(s, x, y, text, w=None, size=12):
    """A section name over the case's stripe (Plate::Stripe): a teal bar, condensed capitals."""
    text = T(text)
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
    s.line(*pt(cx, cy, r + 6.5, ang(default)), *pt(cx, cy, r + 9.5, ang(default)), LABEL, 2, cap="butt")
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
    label = T(label)
    s.text(cx, top, label, size, LABEL, COND, 600, "middle", track=0.05, upper=True)
    cy = top + 12 + r + 4
    soft(s, cx, cy, r, v, default)
    vtext(s, cx, cy + r + 19, value, unit)
    return cy


def dead_ink():
    """A disabled key's word: receded from the live ones, still 4.5:1 on its flat ground."""
    return DIM_OFF


def membrane_off(s, x, y, w, h, word, size=11.5):
    """A membrane key with nothing to do: flat on the panel, a faint edge, no bar, its word dim."""
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, 3, fill="none", stroke=mix(PANEL, LABEL, 0.22), sw=1)
    s.text(x + w / 2, y + h / 2 + size * 0.36, T(word), size, dead_ink(), COND, 500, "middle", track=0.04)


def membrane(s, x, y, w, h, word, on, size=11.5):
    """A membrane key (SwitchShape::Custom(membrane)): a flat key under a film, its bar lit teal when on."""
    s.rect(x, y, w, h, 3, fill=mix(KEY_ON if on else KEY, "#ffffff", 0.05), stroke=EDGE, sw=0.8)
    s.rect(x + 6, y + 4, w - 12, 2.6, 1, fill=ACC if on else mix(KEY, LABEL, 0.30))
    s.text(x + w / 2, y + h / 2 + size * 0.36 + 2, T(word), size, INK if on else LABEL, COND, 600, "middle",
           track=0.04)


def menu(s, x, y, w, text, h=24):
    s.rect(x, y, w, h, 3, fill=WELL, stroke=WELL_EDGE, sw=0.8)
    s.text(x + 9, y + h / 2 + 4, T(text), 12, INK, COND, 600)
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
        s.circle(cx, cy, r + 9.5, fill="none", stroke=LCD_INK, sw=1.4)
    if letter in AMP:
        a0 = -math.pi / 2
        s.path(arc(cx, cy, r + 4.6, a0, a0 + 2 * math.pi * AMP[letter]), stroke=LCD_BLUE, sw=4)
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


def pill(s, cx, cy, text, w=50, source=None):
    """A number to drag, on its wire; framed in the hue of the source that modulates it."""
    s.rect(cx - w / 2, cy - 10, w, 20, 3, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_VIOLET if source else LCD_INK,
           sw=2.2 if source else 1.2)
    s.text(cx, cy + 4.6, text, 13, LCD_INK, MONO, 600, "middle")


def graph(s):
    x, y = LX, LY
    R = 32
    y_mod, y_car, y_out = y + 50, y + 170, y + 244
    s.rect(x + 16, y_out, 420, 14, 2, fill=mix(LCD_LO, LCD_INK, 0.78))
    s.text(x + 24, y_out + 11, "OUT", 11, OUT_INK, COND, 600, track=0.1)
    for k, (c, rc, db, m, rm, idx) in enumerate(STACKS):
        cx = x + 128 + k * 196
        y0, yp = y_mod + R + (11 if m == "B" else 7), y_mod + 57
        wire(s, cx, y0, yp - 11, arrow=False)
        wire(s, cx, yp + 11, y_car - R - 7)
        pill(s, cx, yp, f"{idx:.2f}", source=ROUTED[m])
        s.text(cx + 35, yp - 3, "index", 11.5, LCD_DIM, SANS, 500)
        s.text(cx + 35, yp + 11, f"by {ROUTED[m]}", 11.5, LCD_VIOLET_W, SANS, 600)
        wire(s, cx, y_car + R + 7, y_car + R + 11, arrow=False)
        wire(s, cx, y_car + R + 32, y_out)
        pill(s, cx, y_car + R + 21.5, f"{db:+.1f} dB".replace("-", "−"), w=72)
        ring(s, cx, y_mod, R, m, f"×{rm:.2f}", selected=(m == "B"))
        ring(s, cx, y_car, R, c, f"×{rc:.2f}", carrier=True)
        if m == "B":
            s.text(cx - R - 18, y_mod + 4, "selected", 11.5, LCD_INK, SANS, 500, "end")
    s.text(x + 498, y + 22, "spare", 11.5, LCD_DIM, SANS, 500, "middle")
    for i, op in enumerate("EFGH"):
        ring(s, x + 498, y + 44 + i * 37, 14, op, "", spare=True)
    # the blue arcs' key
    kx = x + 526 - tw(T("loudness now"), 11.5, SANS, 500)
    s.path(arc(kx - 13, y + 199, 6, -math.pi / 2, math.pi * 0.7), stroke=LCD_BLUE, sw=3.4)
    s.text(kx, y + 203, "loudness now", 11.5, LCD_INK, SANS, 500)


FMIN = 60.0


def sx(f):
    return LX + 46 + (LW - 62) * math.log(f / FMIN) / math.log(NYQ / FMIN)


def sy(db):
    y0, y1 = LY + 293, LY + 404
    return y0 + (y1 - y0) * (0.0 - max(-72.0, min(0.0, db))) / 72.0


def spectrum(s):
    x, y = LX, LY
    s.line(x + 14, y + 266, x + LW - 14, y + 266, LCD_DIM, 1, op=0.55, dash="2 4")
    ty = y + 282
    s.text(x + 16, ty, "C4 at the strike", 12, LCD_INK, SANS, 600)
    kx = x + 134
    s.rect(kx, ty - 9, 5, 10, 0.5, fill=LCD_INK)
    s.text(kx + 11, ty, "A from B", 11.5, LCD_INK, SANS, 500)
    kx += 78
    s.rect(kx, ty - 9, 5, 10, 0.5, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_INK, sw=1.3)
    s.text(kx + 12, ty, "C from D", 11.5, LCD_INK, SANS, 500)
    y0, y1 = LY + 293, LY + 404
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
    s.text(cxx + 4, ty, "Carson 9.40 kHz", 11.5, LCD_INK, SANS, 500, "end")
    # the host's Nyquist: the plot's right edge
    s.line(sx(NYQ), y0, sx(NYQ), y1, LCD_DIM, 1.4)
    s.text(sx(NYQ) + 2, ty, "Nyquist", 11.5, LCD_DIM, SANS, 500, "end")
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
    s.text(x + 16, y + LH - 9, "Voice rate ×2 · Auto · Show · nothing folds back", 11.5, LCD_DIM, SANS, 500)


# ------------------------------------------------------------------ the right side
def easy(s):
    """The seven Easy macros first and widest: Brightness and Harmonic the heroes, Detune beside them,
    the envelope's four under them."""
    stripe(s, 588, 58, "Easy", 340)
    membrane_off(s, 944, 42, 76, 24, "Bake")
    for cx, r, (lab, v) in ((660, 35, EASY[0]), (816, 35, EASY[1]), (972, 20, EASY[2])):
        s.text(cx, 84 if r > 30 else 100, T(lab), 12.5 if r > 30 else 11.5, LABEL, COND, 600, "middle", track=0.05, upper=True)
        soft(s, cx, 131 if r > 30 else 136, r, 0.5, 0.5)
        vtext(s, cx, (131 if r > 30 else 136) + r + 20, v, "%", 13 if r > 30 else 12)
    for cx, (lab, v) in zip((636, 748, 860, 972), EASY[3:]):
        cell(s, cx, 206, lab, 20, 0.5, v, "%", 0.5)


# the lower half's grid: Morph X/Y and the voice's four share its two rows
ROWS, MX, VX = (347, 441), 836, (912, 988)


def morph(s):
    s.line(588, 287, 1020, 287, mix(PANEL, LABEL, 0.22), 1)
    stripe(s, 588, 305, "Morph", 280)
    x, y, w = 592, 317, 200
    lcd(s, x, y, w, w)
    m = 32
    gx0, gy0, gx1, gy1 = x + m, y + m, x + w - m, y + w - m
    for i in range(5):
        a = i / 4
        s.line(gx0 + (gx1 - gx0) * a, gy0, gx0 + (gx1 - gx0) * a, gy1, LCD_GRID, 0.9)
        s.line(gx0, gy0 + (gy1 - gy0) * a, gx1, gy0 + (gy1 - gy0) * a, LCD_GRID, 0.9)
    for n, (cx, cy) in {1: (gx0, gy1), 2: (gx1, gy1), 3: (gx0, gy0), 4: (gx1, gy0)}.items():
        ox = -1 if cx == gx0 else 1
        oy = -1 if cy == gy0 else 1
        s.rect(cx + ox * 20 - 9, cy + oy * 20 - 9, 18, 18, 3, fill=mix(LCD, "#ffffff", 0.18), stroke=LCD_INK, sw=1.4)
        s.text(cx + ox * 20, cy + oy * 20 + 4.5, str(n), 12, LCD_INK, MONO, 600, "middle")
    s.text(x + w / 2, y + w / 2 - 6, "store a corner", 12.5, LCD_INK, SANS, 600, "middle")
    s.text(x + w / 2, y + w / 2 + 10, "to morph", 12.5, LCD_INK, SANS, 600, "middle")
    s.circle(gx0, gy1, 11, fill="none", stroke=LCD_INK, sw=1.8)
    s.circle(gx0, gy1, 5.5, fill=LCD_INK)
    for top, lab in zip(ROWS, ("Morph X", "Morph Y")):
        cell(s, MX, top, lab, 20, 0.0, "0", "%", 0.0)


def voice(s):
    s.line(874, 296, 874, 520, mix(PANEL, LABEL, 0.22), 1)
    stripe(s, 886, 305, "Voice", 134)
    for i, wd in enumerate(("Poly", "Mono", "Legato")):
        membrane(s, 886 + i * 46, 312, 43, 22, wd, i == 0, size=11)
    for i, (lab, v, val, unit, dflt) in enumerate((("Glide", 0.0, "0.0", "ms", 0.0), ("Transpose", 0.5, "+0", "st", 0.5),
                                                   ("Tune", 0.5, "+0", "ct", 0.5), ("Gain", 0.875, "+4.5", "dB", 0.8))):
        cell(s, VX[i % 2], ROWS[i // 2], lab, 20, v, val, unit, dflt)


def dots(s, x, y):
    """The section's ⋯ menu: three round dots (the font's glyph read as dashes)."""
    for k in range(3):
        s.circle(x + 2 + k * 6, y, 1.8, fill=DIM)


def bottom(s):
    """The instrument's own band: the two macros and the fifteen Modulation sources, each
    section's menu under its name."""
    for x0, x1 in ((8, 300), (306, 1032)):
        s.rect(x0, 535.5, x1 - x0, 56, 5, fill="#000", op=SHADE)
        s.rect(x0, 534, x1 - x0, 56, 5, fill=s.lin([(0, mix(BAND, "#ffffff", 0.05)), (1, BAND)]), stroke=EDGE, sw=0.8)
    stripe(s, 18, 556, "Macros", size=12)
    dots(s, 19, 573)
    for i, lab in enumerate(("Tine", "Bark")):
        cx = 128 + i * 92
        soft(s, cx, 562, 20, 0.0, 0.0)
        s.text(cx + 28, 558, lab, 11.5, LABEL, COND, 600, track=0.05, upper=True)
        s.text(cx + 28, 574, "0 %", 12, INK, MONO, 500)
    stripe(s, 316, 556, "Modulation", size=11.5)
    dots(s, 317, 573)
    x0, cw = 414, (1028 - 414) / 8
    for i, (name, hue) in enumerate(SOURCES):
        cx, cy = x0 + (i % 8) * cw, 540 + (i // 8) * 25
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
def grid(s):
    """The matrix in the graph's place (Grid): from the row's operator to the column's, the same wires
    as numbers — an index into an operator, a level into OUT."""
    x0, y0, cw, ch = LX + 58, LY + 34, 51, 25
    to = list("ABCDEFGH") + ["OUT"]
    vals = {("B", "A"): "1.40", ("D", "C"): "2.20", ("A", "OUT"): "0.0", ("C", "OUT"): "−4.0"}
    s.text(LX + 16, y0 - 8, "from ↓ to →", 11, LCD_DIM, SANS, 500)
    for j, c in enumerate(to):
        s.text(x0 + (j + 0.5) * cw + 4, y0 - 8, c if c != "OUT" else T("OUT"), 12.5, LCD_INK if c in "ABCDOUT" else LCD_DIM, COND, 600, "middle")
    for i, r in enumerate("ABCDEFGH"):
        s.text(LX + 38, y0 + (i + 0.5) * ch + 4.5, r, 13, LCD_INK if r in "ABCD" else LCD_DIM, COND, 600, "middle")
        for j, c in enumerate(to):
            v = vals.get((r, c))
            cx, cy = x0 + j * cw + 5, y0 + i * ch
            s.rect(cx, cy, cw - 4, ch - 4, 2, fill=mix(LCD, "#ffffff", 0.35) if v else mix(LCD_LO, LCD_INK, 0.06),
                   stroke=LCD_VIOLET if c != "OUT" and v else LCD_INK if v else LCD_GRID, sw=2.2 if c != "OUT" and v else 1.3 if v else 0.8)
            if v:
                s.text(cx + (cw - 4) / 2, cy + 15, v, 12.5, LCD_INK, MONO, 600, "middle")
    ky = y0 + 8 * ch + 14  # who moves the framed numbers
    s.rect(x0 + 5, ky - 10, 18, 12, 2, fill=mix(LCD, "#ffffff", 0.35), stroke=LCD_VIOLET, sw=2.2)
    s.text(x0 + 30, ky, "B to A by Tine, D to C by Bark", 11.5, LCD_VIOLET_W, SANS, 600)


def option_a(theme="slate", view="graph"):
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
    membrane(s, 436, 42, 60, 24, "Graph", view == "graph")
    membrane(s, 500, 42, 60, 24, "Grid", view == "grid")
    lcd(s, LX, LY, LW, LH)
    (graph if view == "graph" else grid)(s)
    spectrum(s)
    easy(s)
    morph(s)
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
    lcd(s, 20, 74, 720, 250)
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
    LX, LY, LW, LH = 20, 78, 720, 443
    lcd(s, 20, 338, 720, 184)
    spectrum(s)
    LX, LY, LW, LH = keep
    stripe(s, 762, 58, "Easy", 180)
    membrane_off(s, 944, 42, 76, 22, "Bake")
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
        ("loudness arc, dark end", LCD_BLUE, LCD_LO, "ui"), ("modulated frame, dark end", LCD_VIOLET, LCD_LO, "ui"),
        ("source word", LCD_VIOLET_W, LCD_LO, "text"), ("disabled key's word", DIM_OFF, p_hi, "text"),
        ("default notch", LABEL, PANEL, "ui"),
        ("LCD grid", LCD_GRID, LCD, "decor"), ("membrane bar off", mix(KEY, LABEL, 0.30), key_g, "decor"),
        ("lit key label", "#0d2017", mix(ACC, "#ffffff", 0.1), "text"),
        ("white key label", "#5a4a40", mix(KEY_W, "#000000", 0.05), "text"),
    ]
    for name, hue in (SOURCES[0], SOURCES[1], SOURCES[3], SOURCES[7], SOURCES[10]):
        out.append((f"source hue {name}", hue if THEME != "paper" else mix(hue, "#000000", 0.4), key_g, "ui"))
    return out


TEXT = dict(
    hoy_es="El grafo, el espectro y el cuadrado de transformación van en tres tarjetas separadas: los operadores son "
           "pequeños en un mar de verde, el espectro no dice qué operador hace qué, y el cuadrado es diminuto.",
    piel_es="Se conserva: el panel mate color tierra de un sinte digital de los ochenta, la pantalla de cristal líquido "
            "verde, las teclas de membrana con su barra verde, las perillas de goma con punto iluminado, las "
            "mayúsculas condensadas y los valores en monoespaciada.",
    A_es="Una sola pantalla alta que ES el sonido: arriba los operadores en anillos grandes con su letra y su "
         "relación dentro, conectados según el algoritmo, el índice sobre cada cable y el nivel hacia SALIDA; abajo, "
         "en el mismo cristal, los parciales que esos cables producen (macizos los de A, huecos los de C), calculados "
         "con las relaciones y los índices. A la derecha, primero y con más sitio, las macros "
         "fáciles con Brillo y Armónico protagonistas; debajo, el cuadrado de transformación con su X y su Y, y la voz.",
    B_es="Los operadores en una tabla sobre la pantalla (relación, destino, índice, nivel, envolvente), el espectro en "
         "una tira y las macros a la derecha.",
    why_es="A enseña en un vistazo quién modula a quién y qué suena por ello; B es exacta pero hay que leerla, repite "
           "lo que ya hace la vista Editar y deja fuera la voz y el cuadrado.",
    fault_en="the graph, the spectrum and the morph pad sit in three separate cards: small operators in a sea of green, "
             "a spectrum that does not say which operator makes what, a tiny morph pad",
    A_en="«Algorithm»: one tall liquid-crystal screen that is the patch — the operators as big rings (letter and ratio "
         "inside) wired in the algorithm, each wire's index on it, the carriers' levels into OUT, the spare ones on a "
         "shelf — and under them on the same glass the partials those wires make (solid from A, hollow from C, by "
         "Bessel's law); beside it Easy first and widest, Brightness and Harmonic the heroes, then the morph square with "
         "its X and Y and the voice on one grid; Grid puts the matrix in the graph's place",
    B_en="«DX table»: the operators as a table on the LCD (ratio, into, index, level, envelope), the spectrum a strip, "
         "Easy and Morph beside it",
    why_en="A shows at a glance who modulates whom and what is heard for it; B is exact but must be read, repeats the "
           "Edit view and leaves out the voice and the square",
)

PASSES = [
    dict(n=1, lenses=(5, 4, 4, 5, 3), score=8.4,
         changed=["First board: the graph over its partials on one screen, the morph square, Easy and the voice"],
         still=["Easy's values sat on the voice's rule; TRANSPOSE ran under the next knob; the Modulation title was cut",
                "OUT unreadable on its bar"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the right side re-spaced; the section's name is the first cell of the Modulation grid, so its "
                  "fifteen sources close two rows of eight; OUT light on a dark bar",
                  "LCD inks darkened and the night screen lifted (ratio on a carrier 3.4 → over 4.5:1)"],
         still=["the morph puck covered the corner's 1", "small knobs 36 px", "the Grid view and Spanish not drawn"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the corner keys stand outside the pad's travel: the puck covers none; small knobs 40 px; Gain at "
                  "its real turn (−48…12 dB)",
                  "Grid drawn (modulus-A-grid): the matrix in the graph's place, from ↓ to →, the same four numbers",
                  "the whole board drawn in Spanish with the locale's short forms (modulus-A-es)",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs Brightness and "
                  "Harmonic 54, Morph X/Y 52, the rest 40; densest 200 × 200: 37 items at (800,378), Easy and the "
                  "voice, against a median of 11 — all today's controls, earned"],
         still=["nothing measurable"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Own review, trying to withdraw the 10: inventory against fm.rs play() — algorithm menu and its "
                  "steps, DX7, Graph/Grid, the graph with its spares, the spectrum with Carson's edge, the voice rate "
                  "and the guard, the pad and X/Y, seven Easy macros and Bake, Poly/Mono/Legato, glide, transpose, "
                  "tune, gain, two macros, fifteen sources, the keyboard: all on A",
                  "the partials against the law: A at 262 Hz with J0(1.40) = −4.9 dB and pairs round 3.66 kHz, C's "
                  "harmonics from J_n(2.20), 4 dB lower"],
         still=["the Nyquist line is the plot's right edge (24 kHz); today prints its word",
                "for the code: the partials are drawn at the strike (full indices); today's analysis of the sounding "
                "patch can feed the same bars, coloured by carrier only while the stacks do not share a modulator; "
                "«C4 at the strike», «A from B», «index» and «spare» are new strings"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["From the 200 % crops: MORPH X and Y lifted 6 px off their rings; re-measured in three themes, the "
                  "numbers of pass 3"],
         still=["nothing more known on the board; for the code: the bars are drawn at the strike (full indices); "
                "today's analysis of the sounding patch can feed them, told apart by carrier only while the stacks "
                "share no modulator; the Nyquist line is the plot's right edge (today prints its word); «C4 at the "
                "strike», «A from B», «index» and «spare» are new strings"]),
    dict(n=6, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) — pass 5's 10 withdrawn: Morph took 260 px with empty space "
                  "round its knobs while the seven Easy knobs were crammed; the heroes (54 px) did not lead Morph X/Y "
                  "(52); B's double ring unexplained; the voice's names at the side, Easy's above; the menus drawn as "
                  "dashes; on B the voice-rate line over the frequency axis"],
         still=["Easy first", "a clear step to the heroes", "name the ring", "one way to name a knob"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Easy leads the right side: Brightness and Harmonic 54 → 70 px, Detune beside them, the envelope's "
                  "four on a 112 px pitch",
                  "Morph X/Y, Glide, Transpose, Tune and Gain at 40 px on one grid of two rows, every name above; the "
                  "square 216 → 200 px beside its X and Y",
                  "B's double ring named on the glass: «selected» (the operator whose pages Edit shows)",
                  "round dots; Modulation's menu is the grid's sixteenth place, which closes its two rows",
                  "B: the spectrum strip taller, its words clear of the axis",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 70 heroes, the rest "
                  "40; densest 200 × 200: 36 items at (800,378), the voice and the morph knobs, against a median of 13; the Grid and Spanish "
                  "boards re-drawn, nothing collides"],
         still=["nothing more known on the board; for the code: the bars are drawn at the strike (full indices); "
                "today's analysis of the sounding patch can feed them, told apart by carrier only while the stacks "
                "share no modulator; the Nyquist line is the plot's right edge (today prints its word); «C4 at the "
                "strike», «A from B», «index», «selected» and «spare» are new strings"]),
    dict(n=8, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21), mark by mark against today's 200 % shot — pass 7's 10 "
                  "withdrawn: no loudness arc on the operators, no frame on the two indices, Bake drawn live with "
                  "nothing to bake, «Auto» lost from the line under the spectrum, Modulation's menu posing as a "
                  "sixteenth source"],
         still=["bring back every live mark of today's face"]),
    dict(n=9, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Each operator's blue arc, as fm_graph.rs draws it: how loud it is in the newest voice, clockwise "
                  "from the top (A 82, B 35, C 74, D 50 %), keyed «loudness now»",
                  "the two indices framed in the modulation's violet, as today where a source reaches a number, and "
                  "the source named beside it (by Tine, by Bark: the preset's macros); Grid the same, its sources named under it",
                  "Bake disabled while the seven are at 0: flat, no bar, its word dim at 4.5:1; the line reads «Voice "
                  "rate ×2 · Auto · Show · nothing folds back»; Modulation's menu under its heading, the sources 8 + "
                  "7, the real count",
                  "found besides: the carriers' levels are numbers to drag, so they are boxes on their wires again; "
                  "Nyquist's word and line; the default's notch on every knob; +0 st, +0 ct, 0.0 ms as today prints",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 70 heroes, the rest "
                  "40; densest 200 × 200: 35 items at (800,378) against a median of 12; blue and violet marks over "
                  "3:1 and their words over 4.5:1 on the LCD's dark end; Grid and Spanish re-drawn, nothing collides"],
         still=["nothing more known on the board; for the code: the bars are drawn at the strike (full indices) — "
                "today's analysis of the sounding patch can feed them, told apart by carrier only while the stacks "
                "share no modulator; the default's notch and the loudness arc are the kit's and the graph's own; new "
                "strings: «C4 at the strike», «A from B», «index», «by …», «selected», «spare», «loudness now»"]),
]
EXTRA = [("modulus-A-grid.png", "A con la vista Matriz"), ("modulus-A-es.png", "A en español (Slate)")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    save(spanish(), UNIT, "A-es")
    save(option_a(view="grid"), UNIT, "A-grid")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 70, 566, 330), "Slate: el algoritmo en la pantalla"),
                     ("slate", (14, 326, 566, 526), "Slate: los parciales que hace"),
                     ("paper", (576, 34, 1032, 290), "Paper: fácil, con sus dos protagonistas"),
                     ("night", (576, 286, 1032, 530), "Night: transformación y voz")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
