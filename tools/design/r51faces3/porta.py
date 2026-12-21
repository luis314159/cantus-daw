"""Porta (gate and expander, 1000 × 640) — round 51 faces, third batch (design only).

Its skin kept (kit/skin/dynamics.rs PORTA): a mahogany door in a wooden case (Material::Wood),
a green pilot for open and an amber one for shut, a liquid-crystal panel (Display::Lcd), soft
rubber knobs (KnobShape::Soft), bat toggles (SwitchShape::Bat), an engraved name, screws.

A «La puerta» (pick): one LCD, the hero — three lanes on one clock: the gain the door gives
    hanging from the top, the key's level with the open line (solid) and the close line
    (dashed) and the hysteresis between them, the door's phase at the foot (open, hold,
    release, shut — colour and pattern). The transfer and the key's filters are the LCD's other
    two views (tabs), not two more panels. Beside the glass, the door's two lamps — green OPEN,
    amber SHUT — over a gain meter. Below, raised mahogany door panels: Style (a stepped
    rotary and one line saying what it does), the door (Threshold and Range the heroes, Ratio
    and Knee), time (Attack, Hold, Release, Lookahead), the key (its source, what opens it,
    what you hear, its two filters).
B «La hoja»: a literal door in its frame, swung open by the gain now (shut is the range); the
    history a strip under it; the knobs in a column at the right.

The board's state is today's shot: Classic, threshold −30 dB, hysteresis 6 dB (closes at
−36), ratio ∞, range 40 dB, knee 0, attack 0.5 ms, hold 40 ms, release 160 ms, lookahead 2 ms,
key filters 150 Hz and 8 kHz at 24 dB/oct, its own input, opened by level, hearing the gate.
"""
import math
import random

from common3 import frame, save as _save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw, A0, A1  # noqa: F401

UNIT = "porta"
NAME_ES = "Porta (puerta)"
DIRS = {"A": "«La puerta»", "B": "«La hoja»"}
PICK = "A"
W, H = 1000, 640


def save(s, unit, tag):
    for k in range(3):
        try:
            return _save(s, unit, tag)
        except Exception:
            if k == 2:
                raise


# The LCD is the same in every theme (as in the app): a pale sage liquid-crystal glass.
LCD = "#c9d2b6"
LCD_HI = "#d5dcc3"
LCD_EDGE = "#4b5442"
LINK = "#16200f"       # the LCD's ink
LDIM = "#3b4733"       # the LCD's dim ink
LGRID = "#aeb99a"
L_OPEN = "#1f7a3a"
L_REL = "#8a6512"
L_GAIN = "#a8441c"
GREEN = "#3fd27a"      # the pilots
AMBER = "#f2a531"

THEME = "slate"
THEMES = {
    "slate": dict(WOOD=("#4a281d", "#5a3324", "#3a1f16"), PANEL=("#5d3627", "#4c2b1f"), MOULD="#2a160f",
                  MOULD_HI="#7a4a36", INK="#fbeee2", LABEL="#f1dfcf", DIM="#cdb3a1", ENGRAVE="#f0d9c4",
                  RULE="#8e5d48", WELL="#1a0e0a", WELL_EDGE="#000000", RUBBER="#1e1714", RIM="#b08a74",
                  ACC="#4fd383", ACC_T="#4fd383", KEY="#3a2219", KEY_EDGE="#160b07", SHADE=0.5, SCREW="#a89a8e",
                  BEZEL=("#2a1a14", "#0c0705")),
    "paper": dict(WOOD=("#c89a80", "#d6ad94", "#b98a70"), PANEL=("#f3e6dc", "#e9d8cb"), MOULD="#a98471",
                  MOULD_HI="#fffaf6", INK="#1e120c", LABEL="#2b1a12", DIM="#5c4235", ENGRAVE="#4a2a1d",
                  RULE="#b9998a", WELL="#fdf9f6", WELL_EDGE="#a98471", RUBBER="#231a16", RIM="#231a16",
                  ACC="#1d7a40", ACC_T="#18693a", KEY="#ead9cd", KEY_EDGE="#a98471", SHADE=0.15, SCREW="#8a7d73",
                  BEZEL=("#7a5a4a", "#3a2a22")),
    "night": dict(WOOD=("#24130d", "#2e1810", "#1a0d08"), PANEL=("#2e1912", "#25140e"), MOULD="#120805",
                  MOULD_HI="#4a2c20", INK="#f4e6da", LABEL="#e8d6c6", DIM="#bfa594", ENGRAVE="#e2cbb6",
                  RULE="#6a4434", WELL="#0c0604", WELL_EDGE="#000000", RUBBER="#17110f", RIM="#9c7a66",
                  ACC="#4fd383", ACC_T="#4fd383", KEY="#2a1810", KEY_EDGE="#080403", SHADE=0.6, SCREW="#8a7e74",
                  BEZEL=("#1c110c", "#050302")),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

THR, HYST, RANGE = -30.0, 6.0, 40.0
ATT, HOLD, REL = 0.5, 40.0, 160.0


# ------------------------------------------------------------------ parts
def wood(s, x, y, w, h, seed=5):
    """Mahogany (Material::Wood): a ground and long, gently waving grain lines."""
    s.rect(x, y, w, h, fill=WOOD[0])
    rnd = random.Random(seed)
    for k in range(int(h / 3)):
        yy = y + rnd.uniform(0, h)
        amp, ph, per = rnd.uniform(1, 4), rnd.uniform(0, 6.3), rnd.uniform(160, 420)
        pts = [(x + i * 20, yy + amp * math.sin(ph + (i * 20) / per * 6.3)) for i in range(int(w / 20) + 2)]
        s.poly(pts, stroke=WOOD[1] if k % 2 else WOOD[2], sw=rnd.uniform(0.6, 1.6), op=rnd.uniform(0.35, 0.8))


def door_panel(s, x, y, w, h, title=None):
    """A raised door panel: the moulding's shadow and lit edge, the field inside, four screws."""
    s.rect(x, y + 2, w, h, 5, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 5, fill=s.lin([(0, PANEL[0]), (1, PANEL[1])]), stroke=MOULD, sw=1.2)
    s.rect(x + 5, y + 5, w - 10, h - 10, 3, fill="none", stroke=MOULD, sw=1, op=0.8)
    s.line(x + 6, y + 6.2, x + w - 6, y + 6.2, MOULD_HI, 0.8, op=0.7)
    s.line(x + 6.2, y + 6, x + 6.2, y + h - 6, MOULD_HI, 0.8, op=0.5)
    if title:
        engraved(s, x + 14, y + 27, w - 28, title)


def engraved(s, x, y, w, title, size=12):
    tw_ = tw(title.upper(), size, SANS, 600, 0.16)
    cx = x + w / 2
    s.text(cx, y + 4, title, size, ENGRAVE, SANS, 600, "middle", track=0.16, upper=True)
    s.line(x, y, cx - tw_ / 2 - 10, y, RULE, 1)
    s.line(cx + tw_ / 2 + 10, y, x + w, y, RULE, 1)


def soft(s, cx, cy, r, v, default=0.0, ticks=11, hero=False):
    """A soft rubber knob (KnobShape::Soft): a matte body, a cream pointer, a satin rim so it
    stands off the dark mahogany (≥ 3:1), the value arc in the pilot's green."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if i in (0, ticks - 1) else 8), a)
        s.line(x0, y0, x1, y1, DIM, 1.1)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(RUBBER, "#ffffff", 0.14)), (1, mix(RUBBER, "#000000", 0.35))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.78, fill=s.rad([(0, mix(RUBBER, "#ffffff", 0.12)), (1, RUBBER)], cx=0.4, cy=0.3, r=0.9))
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.30, a)
    x1, y1 = pt(cx, cy, r * 0.88, a)
    s.line(x0, y0, x1, y1, "#f1e4d4", max(2.0, r * 0.08))


def vwell(s, cx, y, w, value, unit, size=12.5, hh=22):
    well(s, cx - w / 2, y, w, hh, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        uw = tw(unit, 11, SANS, 500)
        vw = tw(value, size, MONO, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + hh / 2 + 4.5, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + hh / 2 + 4.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + hh / 2 + 4.5, value, size, INK, MONO, 500, "middle")


def cell(s, cx, top, label, value, unit, v, r=19, default=0.0, ww=None, hero=False):
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.10, upper=True)
    cy = top + 24 + r
    soft(s, cx, cy, r, v, default, hero=hero)
    vwell(s, cx, cy + r + 11, ww or max(70, r * 2 + 14), value, unit)
    return cy


def bat(s, cx, cy, labels, chosen, label=None):
    """A bat toggle (SwitchShape::Bat): a hex nut on a round bushing, the lever leaning to the
    chosen word; two or three positions, the words printed round it."""
    n = len(labels)
    angs = {2: (-55, 55), 3: (-60, 0, 60)}[n]
    if label:
        s.text(cx, cy - 34, label, 11.5, LABEL, SANS, 600, "middle", track=0.10, upper=True)
    for i, lab in enumerate(labels):
        a = math.radians(angs[i] - 90)
        lx, ly = cx + 30 * math.cos(a), cy + 30 * math.sin(a)
        anchor = "end" if angs[i] < 0 else "start" if angs[i] > 0 else "middle"
        if n == 3 and angs[i] == 0:
            ly -= 2
        on = i == chosen
        s.text(lx + (-2 if anchor == "end" else 2 if anchor == "start" else 0), ly + 4, lab, 11.5,
               ACC_T if on else DIM, SANS, 600 if on else 500, anchor)
    hexp = [pt(cx, cy, 11, math.radians(30 + 60 * k)) for k in range(6)]
    s.poly(hexp, fill=s.lin([(0, "#e8e2dc"), (1, "#6e6660")]), stroke="#000", sw=0.8, closed=True)
    s.circle(cx, cy, 7.5, fill=s.rad([(0, "#f4f0ec"), (1, "#7a726c")], cx=0.4, cy=0.35))
    a = math.radians(angs[chosen] - 90)
    tipx, tipy = cx + 19 * math.cos(a), cy + 19 * math.sin(a)
    s.line(cx, cy, tipx, tipy, "#cfc8c2", 4.5)
    s.circle(tipx, tipy, 3.6, fill=s.rad([(0, "#ffffff"), (1, "#8a827c")], cx=0.4, cy=0.35))


def lamp(s, cx, cy, r, hue, on, word):
    """A pilot jewel in a chrome bezel; lit, it glows."""
    s.circle(cx, cy, r + 3.5, fill=s.lin([(0, "#e9e4e0"), (1, "#5d5752")]))
    s.circle(cx, cy, r + 1, fill="#0b0705")
    if on:
        s.circle(cx, cy, r * 2.4, fill=s.rad([(0, hue, 0.5), (1, hue, 0)]))
        s.circle(cx, cy, r, fill=s.rad([(0, "#ffffff"), (0.35, hue), (1, mix(hue, "#000000", 0.35))], cx=0.4, cy=0.35))
    else:
        s.circle(cx, cy, r, fill=s.rad([(0, mix(hue, "#000000", 0.45)), (1, mix(hue, "#000000", 0.8))], cx=0.4, cy=0.35))
    s.text(cx, cy + r + 20, word, 11.5, LABEL if on else DIM, SANS, 600, "middle", track=0.14, upper=True)


# ------------------------------------------------------------------ the history
def simulate(n, secs=4.0):
    """The key's level (dB) over the last `secs` seconds at n points, the gate's gain and phase
    (0 open, 1 hold, 2 release, 3 shut) — a kick with snare bleed, the gate as set."""
    rnd = random.Random(3)
    dt = secs / n
    hits = [(0.30, -9), (0.86, -12), (1.42, -8), (1.70, -14), (2.30, -9), (2.86, -11), (3.42, -8)]
    bleed = [(0.58, -41), (1.14, -43), (2.02, -40), (2.58, -44), (3.14, -42), (3.70, -41)]
    lvl, gain, phase = [], [], []
    g, ph, tt = -RANGE, 3, 0.0
    for i in range(n):
        t = i * dt
        x = -54 + 3.5 * math.sin(t * 37) + rnd.uniform(-2.5, 2.5)
        for t0, pk in hits:
            if t >= t0:
                x = max(x, pk - 92 * (t - t0))
        for t0, pk in bleed:
            if t >= t0:
                x = max(x, pk - 120 * (t - t0))
        lvl.append(x)
        if x > THR:
            g, ph, tt = 0.0, 0, 0.0
        elif ph == 0 and x < THR - HYST:
            ph, tt = 1, 0.0
        elif ph == 1:
            tt += dt
            if tt * 1000 > HOLD:
                ph, tt = 2, 0.0
        elif ph == 2:
            tt += dt
            g = -RANGE * min(1.0, tt * 1000 / REL)
            if tt * 1000 >= REL:
                ph, g = 3, -RANGE
        gain.append(g)
        phase.append(ph)
    return lvl, gain, phase


def lcd_glass(s, x, y, w, h):
    s.rect(x - 7, y - 7, w + 14, h + 14, 8, fill="#000", op=0.5, filt=s.shadow(2, 3, 0.6))
    s.rect(x - 7, y - 7, w + 14, h + 14, 8, fill=s.lin([(0, BEZEL[0]), (1, BEZEL[1])]))
    s.rect(x - 1.5, y - 1.5, w + 3, h + 3, 5, fill=LCD_EDGE)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, LCD_HI), (1, LCD)]))


def history(s, x, y, w, h):
    """The LCD, Level view: gain lane, level lane with the two lines, phase lane, the clock."""
    lcd_glass(s, x, y, w, h)
    # the views (tabs on the glass) and what the history drives (soft keys)
    tx = x + 12
    for i, lab in enumerate(("Level", "Transfer", "Key filter")):
        pw = tw(lab, 12, SANS, 600) + 26
        if i == 0:
            s.rect(tx, y + 9, pw, 24, 3, fill=LINK)
        else:
            s.rect(tx, y + 9, pw, 24, 3, fill="none", stroke=LDIM, sw=1)
        s.text(tx + pw / 2, y + 25.5, lab, 12, LCD if i == 0 else LINK, SANS, 600, "middle")
        tx += pw + 6
    kx = x + w - 12
    for lab in ("To MIDI clip", "Hits 6", "Learn"):
        pw = tw(lab, 12, SANS, 600) + 24
        kx -= pw
        s.rect(kx, y + 9, pw, 24, 3, fill="none", stroke=LINK, sw=1.2)
        s.text(kx + pw / 2, y + 25.5, lab, 12, LINK, SANS, 600, "middle")
        kx -= 6
    s.text(kx - 14, y + 25.5, "KEY −9.4 dB", 12, LINK, MONO, 600, "end")
    s.line(x + 10, y + 41, x + w - 10, y + 41, LGRID, 1)
    gx0, gx1 = x + 58, x + w - 128
    # the lanes
    ga0, ga1 = y + 52, y + 86            # gain: 0 dB at the top, −40 at the foot
    lv0, lv1 = y + 96, y + h - 52        # level: 0 … −72 dB
    pz0, pz1 = y + h - 44, y + h - 30    # phase
    Y = lambda db: lv0 + (lv1 - lv0) * (-db) / 72
    s.text(x + 12, ga0 + 11, "GAIN", 11, LDIM, SANS, 600, track=0.08)
    s.text(gx0 - 6, ga0 + 4, "0", 11, LDIM, MONO, 500, "end")
    s.text(gx0 - 6, ga1 + 2, "−40", 11, LDIM, MONO, 500, "end")
    s.line(gx0, ga1, gx1, ga1, LGRID, 1, dash="2 3")
    for db in (-12, -24, -36, -48, -60):
        s.line(gx0, Y(db), gx1, Y(db), LGRID, 1)
        s.text(gx0 - 6, Y(db) + 4, f"−{-db}", 11, LDIM, MONO, 500, "end")
    s.text(x + 12, lv0 + 11, "dB", 11, LDIM, SANS, 600)
    n = int(gx1 - gx0)
    lvl, gain, phase = simulate(n)
    X = lambda i: gx0 + i
    # the hysteresis band between the lines
    s.rect(gx0, Y(THR), gx1 - gx0, Y(THR - HYST) - Y(THR), 0, fill=L_OPEN, op=0.10)
    data_open(s)
    key = [(gx0, lv1)] + [(X(i), Y(max(-72, v))) for i, v in enumerate(lvl)] + [(gx1, lv1)]
    s.poly(key, fill=LINK, op=0.16, closed=True)
    out = [(X(i), Y(max(-72, v + g))) for i, (v, g) in enumerate(zip(lvl, gain))]
    s.poly(out, stroke=LINK, sw=1.3)
    gpts = [(X(i), ga0 + (ga1 - ga0) * (-g) / RANGE) for i, g in enumerate(gain)]
    s.poly(gpts, stroke=L_GAIN, sw=2)
    # the phase lane
    cols = {0: L_OPEN, 1: L_OPEN, 2: L_REL}
    i = 0
    while i < n:
        j = i
        while j < n and phase[j] == phase[i]:
            j += 1
        if phase[i] in cols:
            s.rect(X(i), pz0, j - i, pz1 - pz0, 0, fill=cols[phase[i]], op=0.55 if phase[i] == 1 else 1)
            if phase[i] == 1:
                for hx in range(i, j, 4):
                    s.line(X(hx), pz1, X(hx) + 4, pz0, "#f4f7ee", 1.2)
        i = j
    data_close(s)
    s.line(gx0, pz1, gx1, pz1, LDIM, 1)
    # the open line (solid) and the close line (dashed), named in the right gutter
    s.line(gx0, Y(THR), gx1 + 6, Y(THR), LINK, 1.8)
    s.line(gx0, Y(THR - HYST), gx1 + 6, Y(THR - HYST), LINK, 1.5, dash="5 4")
    s.circle(gx1 + 6, Y(THR), 4.5, fill=LINK)
    s.circle(gx1 + 6, Y(THR - HYST), 4.5, fill=LCD, stroke=LINK, sw=1.5)
    s.text(gx1 + 16, Y(THR) - 2, "OPENS", 11, LDIM, SANS, 600, track=0.08)
    s.text(gx1 + 16, Y(THR) + 12, "−30.0 dB", 12, LINK, MONO, 600)
    s.text(gx1 + 16, Y(THR - HYST) + 16, "CLOSES", 11, LDIM, SANS, 600, track=0.08)
    s.text(gx1 + 16, Y(THR - HYST) + 30, "−36.0 dB", 12, LINK, MONO, 600)
    s.text(gx1 + 16, ga0 + 11, "RANGE", 11, LDIM, SANS, 600, track=0.08)
    s.text(gx1 + 16, ga0 + 25, "40 dB", 12, LINK, MONO, 600)
    # the clock and the phase legend
    for k in range(5):
        xx = gx0 + (gx1 - gx0) * k / 4
        s.line(xx, pz1, xx, pz1 + 4, LDIM, 1)
        s.text(xx, y + h - 10, "now" if k == 4 else f"−{4 - k} s", 11, LDIM, MONO, 500, "middle")
    return gx0, gx1


def phase_legend(s, x, y):
    for col, lab, hatch in ((L_OPEN, "Open", False), (L_OPEN, "Hold", True), (L_REL, "Release", False),
                            (None, "Shut", False)):
        if col:
            s.rect(x, y - 9, 18, 10, 1, fill=col, op=0.55 if hatch else 1)
            if hatch:
                for hx in range(0, 18, 4):
                    s.line(x + hx, y + 1, x + hx + 4, y - 9, "#f4f7ee", 1.2)
        else:
            s.rect(x, y - 9, 18, 10, 1, fill="none", stroke=LDIM, sw=1)
        s.text(x + 24, y, lab, 11, LINK, SANS, 500)
        x += 24 + tw(lab, 11, SANS, 500) + 16
    return x


# ------------------------------------------------------------------ the deck
STYLES = ("Classic", "Clean", "Vocal", "Guitar", "Upward", "Ducking")


def rotary(s, cx, cy, r, chosen, labels):
    """A stepped rotary (Soft knob with detents): one printed word per position."""
    n = len(labels)
    for i, lab in enumerate(labels):
        a = ang(i / (n - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + 10, a)
        on = i == chosen
        s.line(x0, y0, x1, y1, ACC if on else DIM, 1.6 if on else 1.1)
        lx, ly = pt(cx, cy, r + 15, a)
        c = math.cos(a)
        anchor = "end" if c < -0.25 else "start" if c > 0.25 else "middle"
        s.text(lx, ly + 4 + (2 if math.sin(a) > 0.5 else -2 if math.sin(a) < -0.5 else 0), lab, 11.5,
               ACC_T if on else LABEL, SANS, 600 if on else 500, anchor)
    soft(s, cx, cy, r, chosen / (n - 1), default=chosen / (n - 1), ticks=0)


def inline_cell(s, x, cy, label, value, unit, v, r=19, default=0.0):
    """A compact unit: the knob at the left, its label above its value well at the right."""
    soft(s, x + r, cy, r, v, default, ticks=0)
    s.text(x + 2 * r + 12, cy - 7, label, 11.5, LABEL, SANS, 600, track=0.10, upper=True)
    ww = 76
    well(s, x + 2 * r + 12, cy - 1, ww, 21, 3, ground=WELL, edge=WELL_EDGE)
    vw = tw(value, 12.5, MONO, 500)
    s.text(x + 2 * r + 12 + 8, cy + 14, value, 12.5, INK, MONO, 500)
    if unit:
        s.text(x + 2 * r + 12 + 8 + vw + 4, cy + 14, unit, 11, DIM, SANS, 500)


def menu(s, x, y, w, h, text):
    s.rect(x, y, w, h, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.06)), (1, mix(KEY, "#000000", 0.15))]),
           stroke=KEY_EDGE, sw=1)
    s.text(x + 10, y + h / 2 + 4.2, text, 12, LABEL, SANS, 500)
    cx, cy = x + w - 14, y + h / 2
    s.poly([(cx - 4.5, cy - 2), (cx + 4.5, cy - 2), (cx, cy + 3.5)], fill=LABEL, closed=True)


def segmented(s, x, y, w, h, labels, chosen):
    s.rect(x, y, w, h, 4, fill=mix(KEY, "#000000", 0.25), stroke=KEY_EDGE, sw=1)
    cw = w / len(labels)
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, mix(ACC, "#ffffff", 0.15)), (1, ACC)]))
        s.text(x + i * cw + cw / 2, y + h / 2 + 4.2, lab, 11.5, ("#0c1a10" if THEME != "paper" else "#ffffff")
               if i == chosen else LABEL, SANS, 600 if i == chosen else 500, "middle")


def pilots(s, x, y, w, h):
    """The door's two lamps over its gain meter (what the door lets through now)."""
    door_panel(s, x, y, w, h)
    cx = x + w / 2
    lamp(s, cx, y + 34, 12, GREEN, True, "Open")
    lamp(s, cx, y + 104, 12, AMBER, False, "Shut")
    my0, my1 = y + 158, y + h - 30
    well(s, cx - 9, my0, 18, my1 - my0, 3, ground=WELL, edge=WELL_EDGE)
    s.rect(cx - 6, my0 + 3, 12, 4, 1, fill=GREEN)
    s.text(cx, my0 - 6, "0", 11, DIM, MONO, 500, "middle")
    s.text(cx, my1 + 15, "−40", 11, DIM, MONO, 500, "middle")


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, WOOD[0], theme=theme)
    wood(s, 0, 38, W, H - 62)
    history(s, 24, 54, 880, 262)
    pilots(s, 920, 46, 66, 278)
    y, h = 334, 274
    # STYLE
    door_panel(s, 14, y, 196, h, "Style")
    rotary(s, 112, y + 96, 24, 0, STYLES)
    s.text(112, y + 160, "Lowers what is under", 11.5, LABEL, SANS, 500, "middle")
    s.text(112, y + 176, "the threshold; peak, dB lines", 11.5, DIM, SANS, 500, "middle")
    bat(s, 112, y + 236, ["Level", "Notes"], 0, "Opens on")
    # THE DOOR
    door_panel(s, 218, y, 382, h, "The door")
    tv = (THR + 80) / 80
    cell(s, 290, y + 40, "Threshold", "−30.0", "dB", tv, r=46, default=0.5, ww=96, hero=True)
    cell(s, 410, y + 48, "Range", "40", "dB", RANGE / 100, r=38, ww=84, hero=True)
    for i, (lab, val, unit, v) in enumerate((("Hysteresis", "6.0", "dB", HYST / 24), ("Ratio", "∞:1", "", 1.0),
                                             ("Knee", "0.0", "dB", 0.0))):
        inline_cell(s, 470, y + 78 + i * 64, lab, val, unit, v)
    # TIME
    door_panel(s, 608, y, 168, h, "Time")
    for i, (lab, val, unit, v) in enumerate((("Attack", "0.50", "ms", 0.25), ("Hold", "40", "ms", 0.08),
                                             ("Release", "160", "ms", 0.55), ("Lookahead", "2.0", "ms", 0.2))):
        cx = 608 + 46 + (i % 2) * 78
        cell(s, cx, y + 40 + (i // 2) * 114, lab, val, unit, v, r=19, ww=70)
    # KEY
    door_panel(s, 784, y, 202, h, "Key")
    menu(s, 798, y + 42, 174, 26, "Its own input")
    s.text(885, y + 92, "HEAR", 11.5, LABEL, SANS, 600, "middle", track=0.10)
    segmented(s, 798, y + 100, 174, 26, ["Gate", "Key", "Removed"], 0)
    cell(s, 836, y + 142, "HP", "150", "Hz", 0.36, r=19, ww=72)
    cell(s, 934, y + 142, "LP", "8.0", "kHz", 0.8, r=19, default=1.0, ww=72)
    return s


# ------------------------------------------------------------------ B
def door(s, x, y, w, h, swing):
    """A door in its frame, seen straight on, swung open by `swing` (0 shut … 1 wide open):
    the leaf narrows as it turns on its hinge (left), the dark room shows behind it."""
    s.rect(x - 14, y - 14, w + 28, h + 14, 4, fill=s.lin([(0, "#6a3d2c"), (1, "#3a1f16")]), stroke="#1a0c07", sw=1.5)
    s.rect(x, y, w, h, 2, fill="#0c0806")
    s.rect(x, y, w, h, 2, fill=s.lin([(0, GREEN, 0.05), (1, GREEN, 0.22)]))
    lw = w * math.cos(swing * math.radians(72))
    skew = 26 * math.sin(swing * math.radians(72))
    pts = [(x, y), (x + lw, y - skew * 0.4), (x + lw, y + h + skew * 0.4), (x, y + h)]
    s.poly(pts, fill=s.lin([(0, PANEL[0]), (1, mix(PANEL[1], "#000000", 0.3))], x2=1, y2=0), stroke=MOULD, sw=1.4,
           closed=True)
    for fy0, fy1 in ((0.08, 0.46), (0.54, 0.92)):
        a = (x + lw * 0.16, y + h * fy0 - skew * 0.06)
        b = (x + lw * 0.84, y + h * fy0 - skew * 0.33)
        c = (x + lw * 0.84, y + h * fy1 + skew * 0.33)
        d = (x + lw * 0.16, y + h * fy1 + skew * 0.06)
        s.poly([a, b, c, d], fill="none", stroke=MOULD, sw=1.4, closed=True)
    s.circle(x + lw * 0.9, y + h * 0.5, 5, fill=s.rad([(0, "#f4e2b0"), (1, "#8a6a2a")]))


def option_b():
    use("slate")
    s = frame(UNIT, WOOD[0])
    wood(s, 0, 38, W, H - 62)
    door_panel(s, 14, 46, 360, 408)
    door(s, 66, 92, 250, 330, 0.85)
    lamp(s, 44, 80, 9, GREEN, True, "")
    s.text(194, 444, "Open: the door lets 0 dB through", 11.5, LABEL, SANS, 500, "middle")
    door_panel(s, 384, 46, 602, 408, "The door")
    rotary(s, 478, 176, 24, 0, STYLES)
    cell(s, 660, 90, "Threshold", "−30.0", "dB", 0.625, r=42, default=0.5, ww=96)
    cell(s, 840, 96, "Range", "40", "dB", 0.4, r=36, ww=84)
    for i, (lab, val, unit, v) in enumerate((("Hysteresis", "6.0", "dB", 0.25), ("Attack", "0.50", "ms", 0.25),
                                             ("Hold", "40", "ms", 0.08), ("Release", "160", "ms", 0.55),
                                             ("Ratio", "∞:1", "", 1.0), ("Knee", "0.0", "dB", 0.0))):
        cell(s, 440 + i * 92, 312, lab, val, unit, v, r=19, ww=72)
    lcd_glass(s, 24, 474, 952, 132)
    lvl, gain, phase = simulate(900)
    data_open(s)
    Y = lambda db: 484 + 112 * (-db) / 72
    s.poly([(36 + i, Y(max(-72, v))) for i, v in enumerate(lvl)], stroke=LINK, sw=1, op=0.5)
    s.poly([(36 + i, Y(max(-72, v + g))) for i, (v, g) in enumerate(zip(lvl, gain))], stroke=LINK, sw=1.3)
    data_close(s)
    s.line(36, Y(THR), 936, Y(THR), LINK, 1.6)
    return s


def pairs():
    p0 = mix(PANEL[0], PANEL[1], 0.5)
    return [
        ("label on panel", LABEL, p0, "text"), ("dim word on panel", DIM, p0, "text"),
        ("engraved name", ENGRAVE, p0, "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("chosen word", ACC_T, p0, "text"),
        ("knob rim on panel", RIM, p0, "ui"), ("value arc on panel", ACC, p0, "ui"),
        ("menu word", LABEL, KEY, "text"), ("moulding", MOULD, p0, "decor"),
        ("segment word, chosen", "#0c1a10" if THEME != "paper" else "#ffffff", ACC, "text"),
        ("LCD ink", LINK, LCD, "text"), ("LCD dim ink", LDIM, LCD, "text"),
        ("open line", LINK, LCD, "ui"), ("open phase", L_OPEN, LCD, "ui"), ("release phase", L_REL, LCD, "ui"),
        ("gain trace", L_GAIN, LCD, "ui"), ("LCD grid", LGRID, LCD, "decor"),
        ("lit tab word", LCD, LINK, "text"),
    ]


TEXT = dict(
    hoy_es="Muy densa: tres pantallas LCD (nivel, filtro de clave, transferencia) compiten con la madera, doce "
           "perillas pequeñas en tres tarjetas, dos líneas de texto bajo los estilos y tres tarjetas arriba (Estilo, "
           "Se abre con, Aprender y golpes).",
    piel_es="Se conserva: una puerta de caoba en una caja de madera, el piloto verde de abierta y el ámbar de cerrada, "
            "un panel de cristal líquido, perillas de goma blanda, palancas (bat), nombre grabado, tornillos.",
    A_es="Un solo LCD protagonista con tres carriles sobre el mismo reloj: arriba la ganancia que deja pasar la "
         "puerta, en medio el nivel de la clave con la línea de apertura (continua) y la de cierre (discontinua) y la "
         "histéresis entre ellas, abajo la fase (abierta, retención, liberación, cerrada; color y trama). La "
         "transferencia y los filtros de la clave son las otras dos vistas del LCD (pestañas), no dos paneles más. "
         "Junto al cristal, las dos luces de la puerta —ABIERTA verde, CERRADA ámbar— sobre su medidor de ganancia. "
         "Abajo, cuarterones de caoba: Estilo (un selector por pasos y una línea que dice qué hace), la puerta "
         "(Umbral y Rango protagonistas, Histéresis, Ratio, Transición), tiempo (Ataque, Retención, Liberación, "
         "Anticipación) y la clave (de dónde viene, qué se oye, sus dos filtros).",
    B_es="Una puerta literal en su marco, abierta según la ganancia de ahora (cerrada = el rango); la historia en una "
         "tira debajo; las perillas en un panel a la derecha.",
    why_es="A deja una sola imagen que se lee de un vistazo (cuándo abre, cuánto deja, por qué cierra) y quita dos "
           "pantallas sin perder nada; B es simpática pero la puerta dice poco y la historia queda pequeña.",
    fault_en="very dense: three LCD graphs compete with the wood, twelve small knobs in three cards, two lines of "
             "style text and three cards on top",
    A_en="«The door»: one LCD, three lanes on one clock (the gain the door gives, the key's level with the open and "
         "close lines and the hysteresis between, the door's phase), the transfer and key filter as its other two "
         "views; the door's lamps (green OPEN, amber SHUT) over a gain meter; raised mahogany panels: Style (a "
         "stepped rotary and one line), the door (Threshold and Range heroes, Hysteresis, Ratio, Knee), Time, Key",
    B_en="«The leaf»: a literal door swung open by the gain now, a history strip under it, the knobs at the right",
    why_en="one picture read at a glance and two displays fewer with nothing lost; B's door says little",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: one LCD with gain, level and phase lanes, view tabs and soft keys; the door's lamps "
                  "over a gain meter; four raised mahogany panels"],
         still=["The phase lane has no legend", "Style's second line reads as a fragment",
                "TIME and KEY are the densest window (26 items against a median of 6)", "The bat toggle is small"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, "A", DIRS,
                    [("slate", (14, 44, 560, 330), "Slate: los tres carriles"),
                     ("slate", (560, 44, 990, 330), "Slate: líneas y luces"),
                     ("paper", (10, 330, 604, 612), "Paper: estilo y la puerta"),
                     ("night", (600, 330, 990, 612), "Night: tiempo y clave")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
