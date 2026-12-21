"""Fractus (glitch sequencer and grain cloud, 1340 × 720) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/side_fxa.rs FRACTUS, the face): graphite (Material::Matte as shot), the
lanes and the cloud on today's scope (Display::Scope: a metal bezel with screws, dark teal glass,
a faint graticule, a diagonal sheen), the steps lit pink and the grains
green, cap knobs (KnobShape::Cap), lamps (SwitchShape::Lamp), condensed capitals with mono
values, a stripe (Plate::Stripe), rules between the cards.

A «Pistas» (pick): the lanes are the unit and its index. Ten lanes, one per module, in the DSP's
    order, each block as tall as its amount, its chance (when not certain) written over it; at each row's
    end the lane's main setting in a well (its note value, its interval, its bits …) so what each
    lane does reads at a glance. A lane's name opens its module: the deck's second row is the
    module of the lane picked (no pages to hunt through: the lanes are the tabs), beside the
    block picked (Amount, Chance) and the events' Joins and Seed; the first row is the whole
    (Grid, Playing, Output, Mix the hero). The cloud keeps its own column: the grains on a
    pitch × time scope, the scale's notes lit as rows, Freeze on its glass, and the cloud's and
    the grains' knobs under it, all in sight.
B «Anillo»: a ring sequencer — the ten lanes as concentric rings round a clock of steps, the
    playhead a hand; the modules' cards in a column beside it.

The state drawn is today's demo (views/fx/fractus.rs demo_pattern, DEMO_CLOUD): 1/16, one bar,
no swing; repeat 12–16; reverse 4–8 at 65 %; filter 0–8 at 40 %; gate 8–10 at 50 %, chance
75 %; throw at 6 (step 7) 80 %; cloud 10–12 at 90 %; the playhead on step 15; the cloud at 45 %,
700 ms back, spray 550 ms, grains 110 ms, 110 a second, +7 st, ±12 st on fifths.
"""
import math
import random

from common4 import frame, standard_sheets, data_open, data_close, tw
import common4 as _c4
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well  # noqa: F401

UNIT = "fractus"
NAME_ES = "Fractus (secuenciador de glitch)"
DIRS = {"A": "«Pistas»", "B": "«Anillo»"}
PICK = "A"
W, H = 1340, 720


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c4.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The scope stays dark in every theme.
SCOPE = "#0c1418"          # today's scope glass: a dark teal
SCOPE_HI = "#17242b"
CELL = "#151518"
CELL_EDGE = "#2b2f35"
BEAT = "#24242a"
PINK = "#ec5f9c"
PINK_HI = "#ff8cbd"
PINK_DIM = "#a8466f"
GREEN = "#b5ea8f"
GREEN_DIM = "#6f9a55"
SC_INK = "#ece9f1"
SC_DIM = "#a9a4b4"
SHEEN = 0.045              # the glass's diagonal sheen (white), over everything on it
GLASS_LIT = mix(SCOPE_HI, "#ffffff", SHEEN)

THEMES = {
    "slate": dict(GLOW=0, DECK=("#2b2838", "#211f2b"), CARD="#353147", CARD_EDGE="#141219", INK="#f2f0f6",
                  LABEL="#dcd9e4", DIM="#aaa6b8", WELL="#121117", WELL_EDGE="#000000", SKIRT="#1a181f",
                  RIM="#8f8aa0", SCALE="#a7a2b4", RULE="#4d4862", STRIPE=PINK, SHADE=0.45, KEY="#2a2735",
                  KEY_ON="#f27aae", KEY_ON_INK="#22101a", KEY_INK="#dcd9e4", LAMP_OFF="#4a4558",
                  ACC=PINK, ACC_T="#ff8cbd", BEZEL=("#44464e", "#1c1d21")),
    "paper": dict(GLOW=0, DECK=("#ebe8f6", "#dedaf0"), CARD="#f7f5fc", CARD_EDGE="#b4aec8", INK="#1a1724",
                  LABEL="#272334", DIM="#575269", WELL="#ffffff", WELL_EDGE="#a9a3bd", SKIRT="#1a181f",
                  RIM="#1a181f", SCALE="#575269", RULE="#cbc5dc", STRIPE="#c23472", SHADE=0.12, KEY="#e6e2f2",
                  KEY_ON="#c23472", KEY_ON_INK="#ffffff", KEY_INK="#272334", LAMP_OFF="#c4bed4",
                  ACC="#c23472", ACC_T="#a82a62", BEZEL=("#9e9bab", "#6c6979")),
    "night": dict(GLOW=2.6, DECK=("#17142a", "#0f0d1c"), CARD="#211d3a", CARD_EDGE="#000000", INK="#f0eef8",
                  LABEL="#d9d6e8", DIM="#a7a2c0", WELL="#0b0a14", WELL_EDGE="#000000", SKIRT="#141220",
                  RIM="#8a84a8", SCALE="#a29dbb", RULE="#3d3760", STRIPE=PINK, SHADE=0.6, KEY="#1c1932",
                  KEY_ON="#f27aae", KEY_ON_INK="#22101a", KEY_INK="#d9d6e8", LAMP_OFF="#3c3756",
                  ACC=PINK, ACC_T="#ff8cbd", BEZEL=("#35314d", "#141225")),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the unit's state
LANES = ["Repeat", "Reverse", "Tape stop", "Shuffle", "Pitch jump", "Crush", "Filter sweep", "Gate",
         "Delay throw", "Grain cloud"]
LANES_ES = ["Repetición", "Reverso", "Parada de cinta", "Barajado", "Salto de tono", "Trituración",
            "Barrido de filtro", "Puerta", "Lanzamiento de eco", "Nube de granos"]
# each lane's main setting (its card's first control) as the row's end shows it
MAIN = [("1/32", ""), ("Step", ""), ("Stop", ""), ("1/16", ""), ("+12", "st"), ("6", "bit"), ("Low", ""),
        ("1/32", ""), ("1/8D", ""), ("45", "%")]
MAIN_ES = {"Step": "Paso", "Stop": "Parada", "Low": "Bajo"}
KEYS = ["C3", "C#3", "D3", "D#3", "E3", "F3", "F#3", "G3", "G#3", "A3"]
# lane: [(start, length, amount, chance)]
BLOCKS = {0: [(12, 4, 1.0, 1.0)], 1: [(4, 4, 0.65, 1.0)], 6: [(0, 8, 0.4, 1.0)], 7: [(8, 2, 0.5, 0.75)],
          8: [(6, 1, 0.8, 1.0)], 9: [(10, 2, 0.9, 1.0)]}
STEPS, NOW, SEL = 16, 14, 8          # 16 steps; the playhead on step 15; the throw's lane picked

# the cloud (DEMO_CLOUD)
C_POS, C_SPRAY, C_SIZE, C_DENS, C_PITCH, C_RAND = 700.0, 550.0, 110.0, 110.0, 7, 12
FIFTHS = [-5, 0, 7, 12, 19]           # +7 ± 12 on fifths


def grains(n=12, seed=4):
    """The grains sounding now: times inside the spray round the position, pitches the
    transposition plus a random spread snapped to the scale (fifths)."""
    rnd = random.Random(seed)
    out = []
    for _ in range(n):
        t = C_POS + rnd.uniform(-C_SPRAY / 2, C_SPRAY / 2)
        p = C_PITCH + rnd.uniform(-C_RAND, C_RAND)
        p = min(FIFTHS, key=lambda q: abs(q - p))
        out.append((t, p, rnd.uniform(0.55, 1.0)))
    return out


# ------------------------------------------------------------------ parts (kit painters)
def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.08, weight=600):
    s.text(x, y, text, size, fill or LABEL, COND, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.08, weight=600):
    return tw(text.upper(), size, COND, weight, track)


def deck(s):
    s.rect(0, 38, W, H - 62, fill=s.lin([(0, DECK[0]), (1, DECK[1])]))


def card(s, x, y, w, h, r=6):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(CARD, "#ffffff", 0.04)), (1, mix(CARD, "#000000", 0.05))]),
           stroke=CARD_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.8)


def group(s, x, y, w, text, col=None):
    """A card's name over the stripe (Plate::Stripe): a pink tick, the name, a rule to its end."""
    s.rect(x, y - 10, 3, 11, 1.2, fill=col or STRIPE)
    caps(s, x + 8, y, text, 11.5, LABEL)
    tx = x + 8 + caps_w(text) + 8
    s.line(tx, y - 4, x + w, y - 4, RULE, 1)


BZ = 10   # the bezel's width


def screw(s, cx, cy, a=0.6):
    s.circle(cx, cy + 0.6, 3.6, fill="#000", op=0.55)
    s.circle(cx, cy, 3.2, fill=s.rad([(0, "#d4d6dc"), (0.6, "#8a8c94"), (1, "#4c4e55")], cx=0.35, cy=0.3, r=0.9))
    dx, dy = 2.4 * math.cos(a), 2.4 * math.sin(a)
    s.line(cx - dx, cy - dy, cx + dx, cy + dy, "#26272b", 1.1)


def bezel(s, x, y, w, h):
    """The scope as today's face has it (Display::Scope): a metal bezel with a screw in each
    corner, the dark teal glass inside, a faint graticule and the edge's ticks."""
    s.rect(x, y + 2, w, h, 8, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 8, fill=s.lin([(0, BEZEL[0]), (1, BEZEL[1])]), stroke="#000", sw=1)
    s.line(x + 8, y + 1, x + w - 8, y + 1, "#ffffff", 1, op=0.22)
    for k, (sx, sy) in enumerate(((x + 5.5, y + 5.5), (x + w - 5.5, y + 5.5), (x + 5.5, y + h - 5.5),
                                  (x + w - 5.5, y + h - 5.5))):
        screw(s, sx, sy, 0.5 + k * 0.9)
    gx, gy, gw, gh = x + BZ, y + BZ, w - 2 * BZ, h - 2 * BZ
    s.rect(gx, gy, gw, gh, 4, fill=s.lin([(0, SCOPE_HI), (1, SCOPE)]), stroke="#000", sw=1)
    # the graticule: faint major lines every 24 px, the minor ticks along the glass's edges
    for xx in range(int(gx) + 24, int(gx + gw), 24):
        s.line(xx, gy + 1, xx, gy + gh - 1, "#bfe6ee", 1, op=0.035)
    for yy in range(int(gy) + 24, int(gy + gh), 24):
        s.line(gx + 1, yy, gx + gw - 1, yy, "#bfe6ee", 1, op=0.035)
    for xx in range(int(gx) + 6, int(gx + gw), 6):
        ln = 4 if (xx - int(gx)) % 24 == 0 else 2
        s.line(xx, gy + 1, xx, gy + 1 + ln, "#bfe6ee", 1, op=0.16)
        s.line(xx, gy + gh - 1, xx, gy + gh - 1 - ln, "#bfe6ee", 1, op=0.16)
    s.line(gx + 4, gy + 1.5, gx + gw - 4, gy + 1.5, "#000000", 1.5, op=0.5)


def sheen(s, x, y, w, h):
    """The glass's sheen as today's: two diagonal streaks of light across it, over what it shows."""
    gx, gy, gw, gh = x + BZ, y + BZ, w - 2 * BZ, h - 2 * BZ
    clip = s.clip(f'<rect x="{gx}" y="{gy}" width="{gw}" height="{gh}" rx="4"/>')
    s.open(clip=clip)
    for a0, a1, op in ((0.30, 0.44, SHEEN), (0.48, 0.52, SHEEN * 0.7)):
        sk = gh * 0.35
        s.poly([(gx + gw * a0 + sk, gy), (gx + gw * a1 + sk, gy), (gx + gw * a1 - sk, gy + gh),
                (gx + gw * a0 - sk, gy + gh)], fill="#ffffff", op=op, closed=True)
    s.close()


def cap(s, cx, cy, r, v, default=0.0, col=None, ticks=True):
    """A cap knob (KnobShape::Cap): a dark knurled skirt with a lit rim (so it stands off the
    card in every theme), a silver cap, the pointer through both; the value as an arc."""
    col = col or ACC
    if ticks:
        for i in range(11):
            a = ang(i / 10)
            x0, y0 = pt(cx, cy, r + 4, a)
            x1, y1 = pt(cx, cy, r + (8 if i in (0, 5, 10) else 6.5), a)
            s.line(x0, y0, x1, y1, SCALE, 1.1)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.2, ang(min(v, default)), ang(max(v, default))), stroke=col, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1, r, fill="#000", op=0.55, filt=s.shadow(2, 2.2, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.35))]))
    s.circle(cx, cy, r - 0.8, fill="none", stroke=RIM, sw=1.5)
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.74, a)
        x1, y1 = pt(cx, cy, r - 2.2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.14), 0.7, op=0.8)
    cr = r * 0.6
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.5)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#f4f5f7"), (0.55, "#a5a9b2"), (1, "#5f636c")], cx=0.38, cy=0.3, r=0.85))
    x0, y0 = pt(cx, cy, cr * 0.1, ang(v))
    x1, y1 = pt(cx, cy, r - 1.8, ang(v))
    s.line(x0, y0, x1, y1, "#121216", max(1.8, r * 0.09))


def value(s, cx, y, val, unit, size=12, ink=None, uink=None):
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, uink or DIM, SANS, 500)


def cell(s, cx, top, label, v, val, unit, R=21, default=0.0, col=None):
    """A knob's cell: the name, the cap knob, the value under it."""
    s.text(cx, top, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 18 + R
    cap(s, cx, cy, R, v, default, col)
    value(s, cx, cy + R + 17, val, unit)


def keys(s, x, y, w, h, labels, chosen, size=11.5):
    """Lamp keys side by side (SwitchShape::Lamp): a key, a lamp line over the chosen one."""
    kw = w / len(labels)
    for i, lab in enumerate(labels):
        on = i == chosen
        kx = x + i * kw
        s.rect(kx + 1, y, kw - 2, h, 3, fill=KEY_ON if on else KEY, stroke=CARD_EDGE, sw=0.8)
        if not on:
            s.line(kx + 4, y + 1, kx + kw - 4, y + 1, "#ffffff", 0.8, op=0.08 if THEME != "paper" else 0.6)
        s.text(kx + kw / 2, y + h / 2 + size * 0.36, lab, size, KEY_ON_INK if on else KEY_INK, SANS,
               600 if on else 500, "middle")


def lamp(s, cx, cy, on, col=None, r=3.4, off=None):
    col = col or ACC
    if on and THEME != "paper":
        s.circle(cx, cy, r * 2.6, fill=s.rad([(0, col, 0.5), (1, col, 0)]))
    s.circle(cx, cy, r, fill=col if on else (off or LAMP_OFF))


def vwell(s, x, y, w, h, val, unit="", size=12, ink=None, ground=None):
    well(s, x, y, w, h, 3, ground=ground or WELL, edge=WELL_EDGE if ground is None else "#000000")
    value(s, x + w / 2, y + h / 2 + 4.4, val, unit, size, ink, None if ground is None else SC_DIM)


# ------------------------------------------------------------------ A: the lanes
GX, GY, GW, GH = 16, 46, 892, 402        # the lanes' bezel
NX0, NX1 = 34, 198                        # the lanes' names
SX0, SX1 = 204, 830                       # the steps
CX0, CX1 = 838, 892                       # each lane's main setting
RY0, RH = 90, 34                          # the rows


def step_x(i):
    return SX0 + (SX1 - SX0) * i / STEPS


def lanes_a(s, es=False):
    bezel(s, GX, GY, GW, GH)
    # the counter and the beats
    s.text(NX0, 76, f"{NOW + 1}", 20, PINK_HI, MONO, 600)
    s.text(NX0 + tw(f"{NOW + 1}", 20, MONO, 600) + 5, 76, "/ 16", 12, SC_DIM, MONO, 500)
    for b in range(4):
        s.text(step_x(b * 4) + 3, 78, str(b + 1), 12, SC_INK if b == 3 else SC_DIM, MONO, 600)
    for i, name in enumerate(LANES_ES if es else LANES):
        y = RY0 + i * RH
        sel = i == SEL
        live = any(a <= NOW < a + n for a, n, _, _ in BLOCKS.get(i, []))
        if sel:
            s.rect(GX + 10, y + 1, GW - 20, RH - 2, 3, fill="#ffffff", op=0.06)
            s.rect(GX + 10, y + 1, 3, RH - 2, 1.5, fill=PINK)
        caps(s, NX0, y + RH / 2 + 4, name, 11.5, PINK_HI if sel else SC_INK, track=0.06)
        s.text(NX1 - 4, y + RH / 2 + 4, KEYS[i], 11, SC_DIM, MONO, 500, "end")
        # the steps' cells, a beat's in a lighter ground
        for k in range(STEPS):
            x0, x1 = step_x(k) + 1.5, step_x(k + 1) - 1.5
            s.rect(x0, y + 2, x1 - x0, RH - 4, 3, fill=CELL if (k // 4) % 2 == 0 else BEAT, stroke=CELL_EDGE, sw=0.8)
        # the lane's main setting, in a well at the row's end
        val, unit = MAIN[i]
        val = MAIN_ES.get(val, val) if es else val
        vwell(s, CX0, y + 6, CX1 - CX0, RH - 12, val, unit, 11.5, SC_INK, ground="#08070a")
    if GLOW:   # Night: the lit steps bloom on the scope
        blur = s.uid("bl")
        s.defs.append(f'<filter id="{blur}" x="-20%" y="-50%" width="140%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        for i, blocks in BLOCKS.items():
            y = RY0 + i * RH
            for a, n, amt, ch in blocks:
                top = y + 2 + (RH - 4) * (1 - amt)
                s.rect(step_x(a) + 1.5, top, step_x(a + n) - step_x(a) - 3, y + RH - 2 - top, 3,
                       fill=GREEN if i == 9 else PINK, op=0.45, filt=f"url(#{blur})")
    data_open(s)
    for i, blocks in BLOCKS.items():
        y = RY0 + i * RH
        col, hi = (GREEN, "#d9ffc0") if i == 9 else (PINK, PINK_HI)
        for a, n, amt, ch in blocks:
            x0, x1 = step_x(a) + 1.5, step_x(a + n) - 1.5
            top = y + 2 + (RH - 4) * (1 - amt)
            live = a <= NOW < a + n
            s.rect(x0, top, x1 - x0, y + RH - 2 - top, 3, fill=s.lin([(0, hi if live else col), (1, mix(col, "#000000", 0.25))]))
            if i == SEL:   # the block picked: the deck's Block card is its
                s.rect(x0 - 2, y, x1 - x0 + 4, RH, 4, stroke="#ffffff", sw=1.4)
            # the steps inside a block are joined: one block, not cells
            for k in range(a + 1, a + n):
                s.line(step_x(k), top + 3, step_x(k), y + RH - 5, "#000000", 1, op=0.25)
    data_close(s)
    # a block's chance, when it is not certain: its words in the cell's empty top, over the block
    for i, blocks in BLOCKS.items():
        y = RY0 + i * RH
        for a, n, amt, ch in blocks:
            if ch < 1.0:
                top = y + 2 + (RH - 4) * (1 - amt)
                s.text(step_x(a) + 5, top - 3, f"{ch * 100:.0f} % " + ("prob." if es else "chance"), 11,
                       PINK_HI, SANS, 600)
    # the playhead
    px = (step_x(NOW) + step_x(NOW + 1)) / 2
    s.line(px, RY0 - 4, px, RY0 + 10 * RH + 2, "#ffffff", 1.2, op=0.85)
    s.poly([(px - 5, RY0 - 10), (px + 5, RY0 - 10), (px, RY0 - 4)], fill="#ffffff", closed=True)


# ------------------------------------------------------------------ A: the cloud's column
KX, KY, KW, KH = 920, 46, 404, 272       # the cloud's scope


def cloud_scope(s, x=KX, y=KY, w=KW, h=KH, es=False):
    bezel(s, x, y, w, h)
    caps(s, x + 18, y + 28, "La nube de granos" if es else "The grain cloud", 11.5, SC_INK)
    # Freeze, on the glass (a lamp key)
    fw = 86
    s.rect(x + w - 18 - fw, y + 14, fw, 22, 3, fill="#1d1b22", stroke="#000", sw=0.8)
    lamp(s, x + w - 18 - fw + 12, y + 25, False, GREEN, off="#6a6578")
    s.text(x + w - 18 - fw / 2 + 7, y + 29.5, "Congelar" if es else "Freeze", 11.5, SC_INK, SANS, 600, "middle")
    px0, px1, py0, py1 = x + 52, x + w - 18, y + 48, y + h - 36
    P = lambda ms, st: (px1 - (px1 - px0) * ms / 2000.0, py0 + (py1 - py0) * (24 - st) / 48.0)
    # the scale's notes as lit rows, the others faint
    for st in range(-24, 25, 12):
        _, yy = P(0, st)
        s.line(px0, yy, px1, yy, "#2a2830", 1)
        s.text(px0 - 8, yy + 4, ("+" if st > 0 else "−" if st < 0 else "") + f"{abs(st)}", 11, SC_DIM, MONO, 500, "end")
    for st in FIFTHS:
        _, yy = P(0, st)
        s.line(px0, yy, px1, yy, GREEN_DIM, 1, op=0.55, dash="2 3")
    # the spray round the position, the position a line
    xa, _ = P(C_POS + C_SPRAY / 2, 0)
    xb, _ = P(C_POS - C_SPRAY / 2, 0)
    s.rect(xa, py0, xb - xa, py1 - py0, fill=GREEN, op=0.07)
    xp, _ = P(C_POS, 0)
    s.line(xp, py0, xp, py1, GREEN, 1, op=0.6, dash="4 3")
    gw = (px1 - px0) * C_SIZE / 2000.0
    if GLOW:
        blur = s.uid("bl")
        s.defs.append(f'<filter id="{blur}" x="-50%" y="-50%" width="200%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        for t_, p_, lv in grains():
            gx, gy = P(t_, p_)
            s.rect(gx - gw / 2, gy - 9 * lv, gw, 9 * lv, 3, fill=GREEN, op=0.5, filt=f"url(#{blur})")
    data_open(s)
    for t, p, lv in grains():
        gx, gy = P(t, p)
        pts = [(gx - gw / 2 + gw * k / 12, gy - 13 * lv * math.sin(math.pi * k / 12) ** 2) for k in range(13)]
        s.poly(pts + [(gx + gw / 2, gy)], fill=GREEN, op=0.35 + 0.4 * lv, closed=True)
        s.line(gx - gw / 2, gy, gx + gw / 2, gy, "#e4ffd2", 1.2)
    data_close(s)
    # the axes' words, under the glass's plot
    s.text(px0, py1 + 20, "2 s atrás" if es else "2 s back", 11, SC_DIM, SANS, 500)
    s.text(px1, py1 + 20, "ahora" if es else "now", 11, SC_DIM, SANS, 500, "end")
    s.text((px0 + px1) / 2, py1 + 20, "12 granos sonando" if es else "12 grains sounding", 11, GREEN, SANS, 600, "middle")


def cloud_card(s, x=KX, y=KY + KH + 10, w=KW, h=None, es=False):
    h = h or (694 - y)
    card(s, x, y, w, h)
    g = GREEN if THEME != "paper" else "#3f7a1c"
    # CLOUD: its five knobs in one row, under its own heading
    c5 = (w - 24) / 5
    group(s, x + 12, y + 24, w - 24, "Nube" if es else "Cloud", g)
    row = [("Level", 0.45, "45", "%", 0.0), ("Position", 700 / 2000, "700", "ms", 0.0),
           ("Spray", 550 / 2000, "550", "ms", 0.0), ("Size", math.log(110 / 5) / math.log(100), "110", "ms", 0.0),
           ("Density", math.log(110) / math.log(200), "110", "/s", math.log(24) / math.log(200))]
    row_es = ["Nivel", "Posición", "Dispersión", "Tamaño", "Densidad"]
    for k, (lab, v, val, unit, d) in enumerate(row):
        cell(s, x + 12 + c5 * (k + 0.5), y + 44, row_es[k] if es else lab, v, val, unit, R=20, col=g, default=d)
    # GRAINS: its own heading over the panel's whole width, two rows of three (pitch; the grain)
    c3 = (w - 24) / 3
    group(s, x + 12, y + 150, w - 24, "Granos" if es else "Grains", g)
    row2 = [("Pitch", 0.5 + 7 / 48, "+7", "st", 0.5), ("Pitch spread", 12 / 24, "±12", "st", 0.0),
            ("Scale", 5 / 6, "Fifths", "", 1 / 6)]
    row2_es = ["Tono", "Dispersión de tono", "Escala"]
    for k, (lab, v, val, unit, d) in enumerate(row2):
        cell(s, x + 12 + c3 * (k + 0.5), y + 170, row2_es[k] if es else lab, v,
             ("Quintas" if es and lab == "Scale" else val), unit, R=20, col=g, default=d)
    row3 = [("Spread", 0.5, "50", "%", 0.5), ("Reversed", 0.0, "0", "%", 0.0), ("Shape", 0.0, "Smooth", "", 0.0)]
    row3_es = ["Apertura", "Al revés", "Forma"]
    for k, (lab, v, val, unit, d) in enumerate(row3):
        cell(s, x + 12 + c3 * (k + 0.5), y + 270, row3_es[k] if es else lab, v,
             ("Suave" if es and lab == "Shape" else val), unit, R=20, col=g, default=d)


# ------------------------------------------------------------------ A: each lane's module
# ("k", en, es, value 0…1, shown, unit, default) a knob; ("s", en, es, [choices en], [choices es], chosen) keys
MODULES = {
    0: [("k", "Size", "Tamaño", 10 / 13, "1/32", "", 10 / 13), ("k", "Build", "Aceleración", 0.0, "0", "", 0.0),
        ("k", "Pitch", "Tono", 0.5, "0", "st", 0.5), ("k", "Decay", "Caída", 1.0, "0.0", "dB", 1.0),
        ("k", "Length", "Duración", 1.0, "100", "%", 1.0)],
    1: [("k", "Slice", "Porción", 0.0, "Step", "", 0.0)],
    2: [("s", "Tape", "Cinta", ["Stop", "Start"], ["Parada", "Arranque"], 0),
        ("k", "Time", "Tiempo", 0.0, "Event", "", 0.0), ("k", "Curve", "Curva", 0.5, "50", "%", 0.5)],
    3: [("k", "Slice", "Porción", 8 / 13, "1/16", "", 8 / 13), ("k", "Range", "Alcance", 3 / 7, "4", "", 3 / 7),
        ("k", "Reversed", "Al revés", 0.0, "0", "%", 0.0)],
    4: [("k", "Jump", "Intervalo", 0.75, "+12", "st", 0.75), ("k", "Window", "Ventana", 0.375, "50", "ms", 0.375),
        ("s", "Style", "Estilo", ["Warble", "Clean"], ["Vaivén clásico", "Limpio"], 0)],
    5: [("k", "Bits", "Bits", 5 / 23, "6", "", 5 / 23), ("k", "Rate", "Velocidad", 0.6, "6.0", "kHz", 0.6)],
    6: [("v", "Filter", "Filtro", ["Low pass", "High pass", "Band pass"], ["Paso bajo", "Paso alto", "Paso banda"], 0),
        ("k", "Sweep from", "Barrido desde", math.log(16000 / 20) / math.log(1000), "16.0", "kHz",
         math.log(800) / math.log(1000)),
        ("k", "Sweep to", "Barrido hasta", math.log(300 / 20) / math.log(1000), "300", "Hz",
         math.log(15) / math.log(1000)),
        ("k", "Resonance", "Resonancia", 0.4, "40", "%", 0.4),
        ("k", "Sweep curve", "Curva del barrido", 0.5, "0", "", 0.5)],
    7: [("k", "Rate", "Velocidad", 11 / 14, "1/32", "", 11 / 14), ("k", "Open", "Abierta", 0.47, "50", "%", 0.47),
        ("k", "Depth", "Profundidad", 1.0, "100", "%", 1.0)],
    8: [("k", "Time", "Tiempo", 3 / 13, "1/8D", "", 3 / 13), ("k", "Feedback", "Realimentación", 0.45 / 0.95, "45", "%",
                                                              0.45 / 0.95),
        ("k", "Tone", "Tono", math.log(25) / math.log(100), "5.0", "kHz", math.log(25) / math.log(100)),
        ("k", "Level", "Nivel", 0.8, "80", "%", 0.8), ("k", "Ping-pong", "Ping-pong", 1.0, "On", "", 1.0)],
}


def module_row(s, x, t2, c2, lane, es=False, width=438):
    """The picked lane's module, under its name in the lane's pink: today's card for it."""
    group(s, x, t2, width, LANES_ES[lane] if es else LANES[lane], PINK)
    items = MODULES[lane]
    kws = {}
    for j, it in enumerate(items):
        if it[0] in ("s", "v"):
            labels = it[4] if es else it[3]
            kws[j] = (max(tw(c, 11.5, SANS, 600) for c in labels) + 16) * (len(labels) if it[0] == "s" else 1)
    nk = sum(1 for it in items if it[0] == "k")
    step = min(88, (width - sum(kws.values()) - 16 * len(kws)) / max(nk, 1))
    cx = x
    for j, it in enumerate(items):
        if it[0] == "k":
            _, en, sp, v, val, unit, d = it
            if val in ("On", "Step", "Event") and es:
                val = {"On": "Sí", "Step": "Paso", "Event": "Evento"}[val]
            cell(s, cx + step / 2, c2, sp if es else en, v, val, unit, R=20, default=d)
            cx += step
        else:
            kind, en, sp, ch_en, ch_es, k = it
            labels = ch_es if es else ch_en
            kw = kws[j]
            s.text(cx + kw / 2 + 6, c2, sp if es else en, 11.5, LABEL, SANS, 500, "middle")
            if kind == "s":
                keys(s, cx + 6, c2 + 22, kw, 28, labels, k)
            else:   # a column of keys (the filter's three kinds), so its knobs keep their room
                for q, lab in enumerate(labels):
                    keys(s, cx + 6 - 1, c2 + 9 + q * 21.5, kw + 2, 19.5, [lab], 0 if q == k else -1)
            cx += kw + 16


# ------------------------------------------------------------------ A: the deck under the lanes
def deck_a(s, es=False):
    x, y, w, h = 16, 458, 892, 236
    card(s, x, y, w, h)
    T = (lambda en, sp: sp if es else en)
    # row 1: the whole
    t1, c1 = y + 24, y + 40
    gx = x + 14
    group(s, gx, t1, 236, T("Grid", "Rejilla"))
    for k, (lab, labes, v, val, unit, d) in enumerate((("Step", "Paso", 3 / 6, "1/16", "", 3 / 6),
                                                       ("Bars", "Compases", 0.0, "1", "", 0.0),
                                                       ("Swing", "Swing", 0.0, "0", "%", 0.0))):
        cell(s, gx + 40 + k * 78, c1, labes if es else lab, v, val, unit, R=20, default=d)
    px = gx + 252
    group(s, px, t1, 404, T("Playing", "Interpretación"))
    s.text(px + 78, c1, T("Played by", "Tocado por"), 11.5, LABEL, SANS, 500, "middle")
    keys(s, px, c1 + 22, 156, 28, [T("Steps", "Pasos"), T("Notes", "Notas"), T("Both", "Ambos")], 0)
    s.text(px + 168 + 84, c1, T("Notes start", "Las notas"), 11.5, LABEL, SANS, 500, "middle")
    keys(s, px + 168, c1 + 22, 168, 28, [T("At once", "Enseguida"), T("On the step", "En el paso")], 1)
    s.text(px + 348 + 28, c1, T("First key", "Primera tecla"), 11.5, LABEL, SANS, 500, "middle")
    vwell(s, px + 348, c1 + 22, 58, 28, "C3", "", 13)
    ox = px + 420
    group(s, ox, t1, x + w - 14 - ox, T("Output", "Salida"))
    cell(s, ox + 60, c1, T("Mix", "Mezcla"), 1.0, "100", "%", R=24, default=1.0)
    cell(s, ox + 160, c1, T("Output", "Salida"), 0.5, "+0.0", "dB", R=20, default=0.5)
    # row 2: the lane picked, its block, the events
    t2, c2 = y + 138, y + 154
    mx = x + 14
    module_row(s, mx, t2, c2, SEL, es)
    bx = mx + 456
    if SEL in BLOCKS:
        a0, n0, amt, ch = BLOCKS[SEL][0]
        span = f"{a0 + 1}" if n0 == 1 else f"{a0 + 1}–{a0 + n0}"
        group(s, bx, t2, 186, (T("Block · step ", "Bloque · paso ") if n0 == 1 else
                               T("Block · steps ", "Bloque · pasos ")) + span)
        cell(s, bx + 46, c2, T("Amount", "Cantidad"), amt, f"{amt * 100:.0f}", "%", R=20, default=1.0)
        cell(s, bx + 140, c2, T("Chance", "Probabilidad"), ch, f"{ch * 100:.0f}", "%", R=20, default=1.0)
    else:   # a lane with nothing painted: the card says how to paint
        group(s, bx, t2, 186, T("Block", "Bloque"))
        for k, line in enumerate((T("Press a step on the lane", "Pulsa un paso del carril"),
                                  T("and drag to paint a block", "y arrastra para pintar"))):
            s.text(bx + 93, c2 + 38 + k * 17, line, 11.5, DIM, SANS, 500, "middle")
    ex = bx + 204
    group(s, ex, t2, x + w - 14 - ex, T("Events", "Eventos"))
    cell(s, ex + 46, c2, T("Joins", "Uniones"), (2.0 - 0.5) / 9.5, "2.0", "ms", R=20, default=(2.0 - 0.5) / 9.5)
    cell(s, ex + 140, c2, T("Seed", "Semilla"), 0.0, "1", "", R=20, default=0.0)


def option_a(theme="slate", es=False, lane=8):
    global SEL
    SEL = lane
    use(theme)
    s = frame(UNIT, DECK[1], theme=theme)
    deck(s)
    lanes_a(s, es)
    sheen(s, GX, GY, GW, GH)
    cloud_scope(s, es=es)
    sheen(s, KX, KY, KW, KH)
    cloud_card(s, es=es)
    deck_a(s, es)
    return s


# ------------------------------------------------------------------ B: the ring
def option_b():
    """«Anillo»: the lanes as concentric rings round a clock of steps, the playhead a hand;
    the cloud and the modules' cards beside it."""
    use("slate")
    s = frame(UNIT, DECK[1])
    deck(s)
    cx, cy, ro, ri = 318, 368, 296, 96
    s.circle(cx, cy, ro + 14, fill=s.lin([(0, BEZEL[0]), (1, BEZEL[1])]), stroke="#000", sw=1)
    s.circle(cx, cy, ro + 6, fill=SCOPE)
    gap = math.radians(56)
    a0 = -math.pi / 2 + gap / 2
    span = 2 * math.pi - gap
    dr = (ro - ri) / 10
    from svgkit import sector
    for i in range(10):
        r1 = ro - i * dr
        r0 = r1 - dr + 2
        for k in range(STEPS):
            b0 = a0 + span * k / STEPS + 0.012
            b1 = a0 + span * (k + 1) / STEPS - 0.012
            s.path(sector(cx, cy, r0, r1, b0, b1), fill=CELL if (k // 4) % 2 == 0 else BEAT)
        nm = LANES[i].upper()
        s.text(cx, cy - (r0 + r1) / 2 + 4, nm, 11, PINK_HI if i == SEL else SC_INK, COND, 600, "middle", track=0.05)
    data_open(s)
    for i, blocks in BLOCKS.items():
        r1 = ro - i * dr
        for a, n, amt, ch in blocks:
            r0 = r1 - dr + 2
            b0 = a0 + span * a / STEPS + 0.012
            b1 = a0 + span * (a + n) / STEPS - 0.012
            col = GREEN if i == 9 else PINK
            s.path(sector(cx, cy, r0, r0 + (r1 - r0) * amt, b0, b1), fill=col)
    data_close(s)
    ah = a0 + span * (NOW + 0.5) / STEPS
    x1, y1 = pt(cx, cy, ro + 4, ah)
    s.line(cx, cy, x1, y1, "#ffffff", 1.6, op=0.9)
    s.circle(cx, cy, ri - 12, fill=SCOPE_HI, stroke="#000", sw=1)
    s.text(cx, cy + 8, f"{NOW + 1}", 30, PINK_HI, MONO, 600, "middle")
    s.text(cx, cy + 30, "/ 16", 12, SC_DIM, MONO, 500, "middle")
    cloud_scope(s, 664, 46, 660, 250)
    sheen(s, 664, 46, 660, 250)
    card(s, 664, 306, 660, 388)
    for r_, (title, items) in enumerate((("Delay throw", [("Time", "1/8D", ""), ("Feedback", "45", "%"),
                                                          ("Tone", "5.0", "kHz"), ("Level", "80", "%"),
                                                          ("Ping-pong", "On", "")]),
                                         ("Grid", [("Step", "1/16", ""), ("Bars", "1", ""), ("Swing", "0", "%"),
                                                   ("Mix", "100", "%"), ("Output", "+0.0", "dB")]),
                                         ("Cloud", [("Level", "45", "%"), ("Position", "700", "ms"),
                                                    ("Spray", "550", "ms"), ("Size", "110", "ms"),
                                                    ("Density", "110", "/s")]))):
        yy = 330 + r_ * 122
        group(s, 680, yy, 628, title, GREEN if title == "Cloud" else None)
        for k, (lab, val, unit) in enumerate(items):
            cell(s, 742 + k * 124, yy + 18, lab, 0.5, val, unit, R=20, default=0.5)
    return s


def pairs():
    return [("label on card", LABEL, CARD, "text"), ("dim words on card", DIM, CARD, "text"),
            ("value on card", INK, CARD, "text"), ("unit on card", DIM, CARD, "text"),
            ("value in well", INK, WELL, "text"), ("setting in scope well", SC_INK, "#08070a", "text"),
            ("unit in scope well", SC_DIM, "#08070a", "text"),
            ("Freeze word on its key", SC_INK, "#1d1b22", "text"), ("Freeze lamp off on its key", "#6a6578", "#1d1b22", "ui"), ("group name", LABEL, CARD, "text"),
            ("stripe tick on card", STRIPE, CARD, "ui"), ("value arc on card", ACC, CARD, "ui"),
            ("skirt rim on card", RIM, CARD, "ui"), ("knob scale on card", SCALE, CARD, "ui"),
            ("key word", KEY_INK, KEY, "text"), ("key word lit", KEY_ON_INK, KEY_ON, "text"),
            ("lit key on card", KEY_ON, CARD, "ui"), ("rule on card", RULE, CARD, "decor"),
            ("lane name on scope", SC_INK, CELL, "text"), ("lane name picked", PINK_HI, SCOPE, "text"),
            ("key note on scope", SC_DIM, SCOPE, "text"), ("counter on scope", PINK_HI, SCOPE, "text"),
            ("beat number on scope", SC_DIM, SCOPE, "text"),
            ("block on empty cell", PINK, CELL, "ui"), ("block on beat cell", PINK, BEAT, "ui"),
            ("cloud block on cell", GREEN, CELL, "ui"), ("empty cell on scope", CELL_EDGE, SCOPE, "decor"),
            ("grain on scope", GREEN, SCOPE, "ui"), ("grain words", GREEN, SCOPE, "text"),
            ("axis words on scope", SC_DIM, SCOPE, "text"), ("playhead on cell", "#ffffff", CELL, "ui"),
            ("cloud arc on card", GREEN if THEME != "paper" else "#3f7a1c", CARD, "ui"),
            # the glass at its lightest: the gradient's top under the sheen
            ("lane name on lit glass", SC_INK, GLASS_LIT, "text"), ("lane name picked on lit glass", PINK_HI,
                                                                    mix(GLASS_LIT, "#ffffff", 0.06), "text"),
            ("key note on lit glass", SC_DIM, GLASS_LIT, "text"), ("counter on lit glass", PINK_HI, GLASS_LIT, "text"),
            ("axis words on lit glass", SC_DIM, GLASS_LIT, "text"), ("grain words on lit glass", GREEN, GLASS_LIT, "text"),
            ("chance words on a lit beat cell", PINK_HI, mix(BEAT, "#ffffff", SHEEN), "text"),
            ("block on a lit beat cell", PINK, mix(BEAT, "#ffffff", SHEEN), "ui"),
            ("grain on lit glass", GREEN, GLASS_LIT, "ui")]


TEXT = dict(
    hoy_es="Un secuenciador claro (diez carriles, uno por módulo) y una nube de granos a su lado, pero los "
           "controles son diminutos y viven en cuatro páginas de tarjetas: para tocar el eco o la puerta hay que "
           "buscar su página; la nube esconde la mitad de sus perillas.",
    piel_es="Se conserva: grafito, los carriles y la nube en el cristal oscuro de un osciloscopio, los pasos rosa "
            "y los granos verdes, perillas con tapa plateada, teclas con piloto, mayúsculas condensadas con "
            "valores en mono, la franja y las reglas.",
    A_es="Los carriles son la unidad y su índice, en el cristal del osciloscopio de hoy (bisel de metal con "
         "un tornillo en cada esquina, vidrio verdoso oscuro, una retícula tenue y el brillo en diagonal). Diez "
         "carriles en el orden del sonido, cada bloque tan alto como "
         "su cantidad y, si no es seguro, su probabilidad escrita encima; al final de cada fila, en un pozo, el "
         "ajuste principal del carril (su figura, su intervalo, sus bits…), así se lee de un vistazo qué hace cada "
         "uno. El nombre de un carril abre su módulo: la segunda fila de la placa es el módulo del carril elegido "
         "(se acabaron las páginas: los carriles son las pestañas), junto al bloque elegido (Cantidad, "
         "Probabilidad) y Uniones y Semilla; la primera fila es el conjunto (Rejilla, Interpretación, Salida, con "
         "Mezcla de protagonista). La nube conserva su columna: los granos en un osciloscopio de tono × tiempo, "
         "las notas de la escala encendidas como filas, Congelar en su cristal, y debajo NUBE (sus cinco perillas "
         "en una fila) y GRANOS (dos filas de tres: el tono y el grano), todo a la vista.",
    B_es="Un secuenciador en anillo: los diez carriles como anillos concéntricos alrededor de un reloj de pasos, el "
         "cursor una manecilla; al lado, la nube y tres tarjetas (el carril elegido, la rejilla, la nube).",
    why_es="A se lee como una partitura: de izquierda a derecha el tiempo, de arriba abajo los módulos, y cada fila "
           "dice qué hace sin abrir nada; todo control real está a un clic (el nombre del carril). B es bonito pero "
           "los anillos interiores quedan cortos para pintar bloques, los nombres no tocan sus anillos, y "
           "Interpretación y los Granos se esconden.",
    fault_en="a clear sequencer (ten lanes, one per module) with a grain cloud beside it, but the controls are tiny "
             "and live on four pages of cards: to touch the throw or the gate you hunt for its page; the cloud "
             "hides half its knobs",
    A_en="«Lanes»: the lanes are the unit and its index, on today's scope glass (a metal bezel with a screw in "
         "each corner, the dark teal glass, a faint graticule, the diagonal sheen); ten lanes in the DSP's order, each block as tall as its "
         "amount, its chance (when not certain) written over it; at each row's end the lane's main setting in a "
         "well (note value, interval, bits …) so each lane says what it does; a lane's name opens its module: the "
         "deck's second row is the picked lane's module (no pages: the lanes are the tabs) beside the picked "
         "block (Amount, Chance) and Joins and Seed; the first row is the whole (Grid, Playing, Output, Mix the "
         "hero); the cloud keeps its column: grains on a pitch × time scope, the scale's notes lit as rows, Freeze "
         "on its glass, and under it CLOUD (its five knobs in one row) and GRAINS (two rows of three: pitch, the "
         "grain), all in sight",
    B_en="«Ring»: a ring sequencer, the ten lanes as concentric rings round a clock of steps, the playhead a hand; "
         "beside it the cloud's scope and three cards (the lane picked, the grid, the cloud)",
    why_en="A reads like a score: time left to right, modules top to bottom, each row saying what it does without "
           "opening anything, and every real control one click away (the lane's name); B is handsome but its inner "
           "rings are too short to paint blocks on, the names do not touch their rings, and Playing and the "
           "grains' knobs go hidden",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the ten lanes on the scope with each row's main setting in a well at its end, the "
                  "deck in two rows (the whole; the throw's module, the block picked, the events), the cloud's "
                  "scope with every cloud and grain knob under it (cap knobs 40 px, Mix 48 px)"],
         still=["a block's chance drawn as a broken top: it does not say 75 %", "the block picked is not marked on "
                "its lane", "the module row is the throw's alone: the other lanes have no card",
                "Night is Slate a step darker", "Paper's scope wells turn white with light words", "Spanish untested"]),
    dict(n=2, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["the chance in words over its block («75 % chance» / «75 % prob.») in the cell's empty top",
                  "the block picked outlined in white on its lane; the Block card names its steps",
                  "the module row drawn for every lane from today's cards (MODULES: knobs and lamp keys, widths "
                  "from the words), a lane without a block shows how to paint one in the Block card",
                  "Night its own: the lit steps bloom on the scope", "the scope's wells keep their dark glass in "
                  "Paper", "Spanish drawn: the names' column 164 px (LANZAMIENTO DE ECO clear of its key), the row "
                  "ends translated (Paso, Parada, Bajo), «Vaivén clásico» fits its key",
                  "two extra boards: the filter lane picked, and Spanish"],
         still=["the filter module misses its sweep curve (fcurve) and packs its knobs 52 px apart",
                "in Paper the units in the row-end wells (st, bit, %) use the card's grey on dark glass",
                "Freeze's off lamp shows pale on its key in Paper"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the filter's three kinds stacked as a column of keys, so its four knobs (Sweep from, Sweep to, "
                  "Resonance, Sweep curve) keep 88 px apart in English, 86 in Spanish; the locale's full words in both languages",
                  "the row-end wells' units in the scope's own dim ink; the Freeze lamp off in the glass's grey; "
                  "both pairs added to the contrast list (96 pairs, all pass in Slate, Paper and Night)",
                  "inventory against fractus.rs: step, bars, swing, xfade, trig, quant, key, seed, mix, out; "
                  "every lane module (rsize … wlvl, fcurve now too); block amount and chance; clevel, cpos, "
                  "cspray, csize, cdens, cpitch, crand, cscale, cspread, crev, cwin; cfreeze on the scope — "
                  "nothing missing, nothing invented", "today's displays carried over: its keyboard of the lanes' "
                  "keys becomes each lane's key beside its name (C3 … A3, from First key); the amounts it prints on "
                  "the blocks become the blocks' height, with the picked one's number in the Block card"],
         still=[]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["self-review trying to withdraw each 5: C — every row reads its job from its end well and the "
                  "deck names the lane it shows; P — graphite, the scope's glass, pink steps and green grains, cap "
                  "knobs, lamps and the stripe all kept; K — 40 px caps everywhere, Mix 48 px the one hero, no "
                  "ring under 39.9 px visible; D — the grains are DEMO_CLOUD's law (position ± spray/2, pitch "
                  "+7 ± 12 snapped to fifths), blocks are demo_pattern's; L — covered none, smallest text 11 px, "
                  "densest window 39 items at (680, 218) is the step grid itself (median 15). Nothing measurable "
                  "left open"],
         still=["PREGUNTA: today's four pages (Sequencer, Slicing, Colour, Cloud) go away: a lane's name opens "
                "its module in the deck, the cloud's knobs are always in sight. Recommended as drawn.",
                "code: the cards' labels are the locale's names without the group's word (Level under CLOUD = "
                "«Cloud level»); the long names stay for tooltips and automation lanes",
                "code: «Barrido desde» and «Barrido hasta» stand 9 px apart in Spanish: keep the 86 px step",
                "code: the Night bloom as the kit's glow under lit cells, not a blur"]),
    dict(n=5, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) withdrew the 10: today's face puts the lanes in the Scope "
                  "display — a bezel, a graticule, a sheen — and A's grid sat on a plain dark card, so the skin read "
                  "weaker than today's", "and the grain panel's GRAINS heading began mid-row, leaving Density (a "
                  "Cloud knob) outside it with an empty hole under it"],
         still=["the lanes and the cloud on the scope glass, legible", "the grain panel on a clean grid: no heading "
                "mid-row, no hole"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["both scopes (the lanes, the cloud; B's cloud too) in today's Display::Scope: a 10 px metal "
                  "bezel (its own metal in each theme) with a lit top edge and a slotted screw in each corner; the "
                  "glass the shot's dark teal (#17242b → #0c1418, sampled from today's 200 % shot); a graticule "
                  "every 24 px at 3.5 % and the minor ticks along its top and bottom edges; two diagonal streaks of "
                  "sheen at 4.5 % laid over the cells as today's", "legibility kept: the cells neutral graphite "
                  "(#151518, the beats #24242a) so pink and green stand on them as before; contrast checked at the "
                  "glass's lightest (its top under the sheen) for every word and mark on it — 123 pairs, none under",
                  "the grain panel re-laid: CLOUD's five knobs (Level, Position, Spray, Size, Density) in one row "
                  "under its heading; GRAINS a heading across the panel's whole width, then two rows of three "
                  "(Pitch, Pitch spread, Scale; Spread, Reversed, Shape) on a three-column grid; no hole",
                  "re-measured in Slate, Paper and Night: covered none; smallest text 11 px; 24 cap knobs 40 px, "
                  "Mix 48 px; densest 200 × 200 39 items at (680, 218) against a median of 13.5 (the step grid "
                  "itself, earned); the Spanish and filter boards fit"],
         still=["PREGUNTA: today's four pages (Sequencer, Slicing, Colour, Cloud) go away: a lane's name opens "
                "its module in the deck, the cloud's knobs are always in sight. Recommended as drawn.",
                "code: the cards' labels are the locale's names without the group's word (Level under CLOUD = "
                "«Cloud level»); the long names stay for tooltips and automation lanes",
                "code: «Barrido desde» and «Barrido hasta» stand 9 px apart in Spanish: keep the 86 px step",
                "code: the sheen and graticule as the kit's Display::Scope painter (today's), not new art",
                "code: the Night bloom as the kit's glow under lit cells, not a blur"]),
]


EXTRA = [("fractus-A-filter.png", "A con el carril Barrido de filtro elegido (su módulo en la placa)"),
         ("fractus-A-es.png", "A en español (Slate)")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", lane=6), UNIT, "A-filter")
    save(option_a("slate", es=True), UNIT, "A-es")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (16, 46, 520, 450), "Slate: los carriles y su ajuste"),
                     ("slate", (912, 46, 1332, 696), "Slate: la nube y sus perillas"),
                     ("paper", (16, 456, 520, 696), "Paper: el todo"),
                     ("night", (440, 456, 912, 696), "Night: el bloque y los eventos")],
                    note="Misma ventana (1340 × 720) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
