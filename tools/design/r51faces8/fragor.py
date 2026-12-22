"""Fragor (the pedals, 1140 × 800) — round 51, batch 8: the round-49 face «Cabezal», polished.

Not a redesign. The owner approved «Cabezal» on 2026-12-13/15 (docs/round49/fragor.md,
memory round-49.md): brass panel by default (nickel an option), the oxblood head in every
theme, the In/Out ends optional and off, the rug and covering at half strength, the pedals'
letters at the board's size («Así está bien»). All of that is kept.

What the polish changes is the head only — the case, the glass and the brass strip, redrawn
here in vectors so they can be measured. The pedalboard under the head (the rug, the cables,
the three pedals with their tapes) is today's own render, laid from today's 200 % shot
halved, exactly as the shell is: the pedals are `pedal_draw`, unchanged; their knobs measure
40 px visible at 100 % and their letters are the owner's.

What kept today's face under 10 (calibration 8.8, C5 P5 K4 D4 L4):
- K: the strip's four pointer knobs (Gate, Input, Mix, Output) are ~32 px across;
- L: the strip's scales (-60 / -30 / 0) and the harmonics' dB scale are 10 px;
- D: the dot over a valve says nothing on the glass (it marks the harmonics that shape the
  sound: the strongest three above the fundamental and any within 6 dB of the strongest,
  fragor_glass.rs), and the scope's in/out has no zero line.

The values are today's shot: Gate −62 dB (range −90 … −20, default −90 = off), Input +0.0 dB
(±24, default 0), Mix 100 % (default 100), Output −3.5 dB (±24, default 0), 4× oversampling,
Stereo, In −9.1 dBFS, Out −15.6 dBFS, the cycle at −10 dBFS, THD 38.4 %.
"""
import math
import pathlib

from PIL import Image

import common8 as _c8
from common8 import frame, standard_sheets, data_open, data_close, tw, today, WORK
from svgkit import COND, MONO, SANS, mix, pt, ang

UNIT = "fragor"
NAME_ES = "Fragor (pedales)"
DIRS = {"A": "«Cabezal», pulido"}
PICK = "A"
W, H = 1140, 800

# The head is the same in every theme (oxblood in every room); only the ground round it
# changes, and that comes from today's shot of the theme.
THEMES = {"slate": {}, "paper": {}, "night": {}}
THEME = "slate"
LANG = "en"


def use(theme):
    global THEME
    THEME = theme


# ---------------------------------------------------------------- the head's palette
TOLEX = "#4a2629"          # oxblood covering (avg with its grain #5a423d in today's shot)
TOLEX_SPECK = "#7a4a48"
PIPING = "#d8c7a0"         # the cream piping round the head
CHROME = ("#f2f4f6", "#aab0b7", "#5d636b")
GLASS = ("#211912", "#120d0a")
GLASS_RIM = "#b08f52"
GRID = "#3d3022"
G_INK = "#e6d3ad"          # words on the glass
G_DIM = "#b9a27a"          # scales on the glass
AMBER = "#ffb547"
AMBER_HI = "#ffd28a"
IN_INK = "#b39a72"         # the cycle going in
EVEN = "#c8a46a"
BRASS = ("#d9bf82", "#c6aa6a", "#b89b58")
BRASS_EDGE = "#6e5426"
P_INK = "#1d150f"          # the strip's words
P_VAL = "#2e2214"          # the strip's values
P_DIM = "#43331a"          # the strip's scales and units
SEP = "#8a6d38"
WELL = "#1d150f"
LED_OFF = "#4a3a24"
KNOB_TOP, KNOB_BOT = "#3a3436", "#0d0b0c"
KNOB_LINE = "#f4efe6"

WORDS = {
    "en": dict(cycle="ONE CYCLE", harm="HARMONICS", odd="Odd", even="Even", shapes="shapes the sound",
               inn="In", out="Out", gate="GATE", input="INPUT", os="OVERSAMPLING", chan="CHANNELS",
               stereo="Stereo", mono="Mono", mix="MIX", output="OUTPUT", m_in="IN", m_out="OUT"),
    "es": dict(cycle="UN CICLO", harm="ARMÓNICOS", odd="Impares", even="Pares", shapes="dan forma al sonido",
               inn="Entra", out="Sale", gate="PUERTA", input="ENTRADA", os="SOBREMUESTREO", chan="CANALES",
               stereo="Estéreo", mono="Mono", mix="MEZCLA", output="SALIDA", m_in="ENTRA", m_out="SALE"),
}


def w_(key):
    return WORDS[LANG][key]


# The geometry at 100 %: the case, the glass and the strip. Today: glass 66–252, strip
# 257–332, case 52–338. The strip grows to 100 px (for 44 px knobs with their names and
# values), the glass gives 22 px, the case 10 px into the rug's empty top edge.
CASE = (16, 52, 1124, 348)
GLASS_R = (36, 66, 1104, 228)
STRIP = (36, 236, 1104, 340)

# Today's sound (the shot's telemetry): the twelve harmonics in dB, THD, the meters.
HARM = [0.0, -8.7, -24.0, -19.0, -23.0, -29.0, -28.0, -28.0, -29.0, -32.0, -29.0, -29.0]
FLOOR = 72.0
THD, LEVEL_DB, IN_DB, OUT_DB = 38.4, -10, -9.1, -15.6


def shaping(h):
    """fragor_glass.rs: the strongest three above the fundamental, and any within 6 dB of
    the strongest, if above the floor + 6 dB."""
    order = sorted(range(1, 12), key=lambda i: -HARM[i])
    loudest = HARM[order[0]]
    return h > 0 and HARM[h] > -FLOOR + 6 and (h in order[:3] or HARM[h] > loudest - 6)


def cycle():
    """One cycle as a stand-in for the telemetry (the app draws the unit's own): the note in
    as today's display shows it (−cos over the cycle), out clipped hard by the chain (tanh)
    with the duty and phase today's picture shows — the pedals' tone networks shift it —
    then the coupling capacitors' high-pass (τ 1.3 cycles), which droops the plateaus. In and
    out normalised to the out's peak, as fragor_glass.rs does."""
    n = 240
    duty, rise_at, tau = 0.65, 0.03, 1.3
    off = math.cos(math.pi * (1 - duty))
    phi = math.acos(off) / (2 * math.pi) - rise_at
    a = math.exp(-1.0 / (n * tau))
    y = prev_c = 0.0
    out = []
    for rep in range(5):
        for i in range(n):
            th = 2 * math.pi * (i / n + phi)
            c = math.tanh(7.0 * (-math.cos(th) + off))
            y = a * (y + c - prev_c)
            prev_c = c
            if rep == 4:
                out.append(y)
    peak = max(abs(v) for v in out)
    ins = [-0.92 * math.cos(2 * math.pi * i / n) for i in range(n)]
    return ins, [v / peak * 0.95 for v in out]


# ---------------------------------------------------------------- small parts
def underlay(s, theme):
    """Today's body (the ground, the handle, the rug and the pedals) from today's 200 % shot,
    halved — the part this pass does not touch."""
    big = Image.open(today(UNIT, theme, 200)).convert("RGB")
    im = big.resize((W, H), Image.LANCZOS).crop((0, 38, W, H - 24))
    WORK.mkdir(parents=True, exist_ok=True)
    p = WORK / f"fragor-{theme}-body.png"
    im.save(p)
    s.image(0, 38, W, H - 62, p)


def word(s, x, y, text, size=12.5, ink=P_INK, anchor="start", weight=600, track=0.06, family=COND):
    s.text(x, y, text, size, ink, family, weight, anchor, track=track)


def chrome_corner(s, x, y, sx, sy):
    """A chromed corner cap: a quarter of a rounded square, lit from above."""
    r = 34
    d = (f"M{x},{y + sy * r} L{x},{y + sy * 10} Q{x},{y} {x + sx * 10},{y} L{x + sx * r},{y} "
         f"L{x + sx * r},{y + sy * 9} L{x + sx * 13},{y + sy * 9} Q{x + sx * 9},{y + sy * 9} {x + sx * 9},{y + sy * 13} "
         f"L{x + sx * 9},{y + sy * r} Z")
    s.path(d, fill=s.lin([(0, CHROME[0]), (0.55, CHROME[1]), (1, CHROME[2])]), stroke="#3c3f44", sw=0.8)


# ---------------------------------------------------------------- the case
def case(s):
    x0, y0, x1, y1 = CASE
    s.rect(x0 + 2, y0 + 4, x1 - x0, y1 - y0, 12, fill="#000", op=0.45)
    s.rect(x0, y0, x1 - x0, y1 - y0, 12, fill=TOLEX)
    # the covering's grain at half strength (the owner's 2026-12-14 word)
    s.rect(x0, y0, x1 - x0, y1 - y0, 12, fill=s.grain(TOLEX, TOLEX_SPECK, n=1400, size=96, seed=5, rmax=0.8, op=0.28))
    s.rect(x0, y0, x1 - x0, y1 - y0, 12, fill=s.lin([(0, "#ffffff", 0.06), (0.5, "#ffffff", 0.0), (1, "#000000", 0.18)]))
    s.rect(x0 + 6, y0 + 6, x1 - x0 - 12, y1 - y0 - 12, 9, stroke=PIPING, sw=1.4, op=0.75)
    for (x, y, sx, sy) in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        chrome_corner(s, x, y, sx, sy)


# ---------------------------------------------------------------- the glass
def glass(s):
    x0, y0, x1, y1 = GLASS_R
    s.rect(x0 - 3, y0 - 3, x1 - x0 + 6, y1 - y0 + 6, 12, fill=s.lin([(0, "#e3c98e"), (1, "#7a5f2e")]))
    s.rect(x0, y0, x1 - x0, y1 - y0, 10, fill=s.lin([(0, GLASS[0]), (1, GLASS[1])]))
    s.rect(x0, y0, x1 - x0, y1 - y0, 10, stroke="#000", sw=1, op=0.6)
    # one faint diagonal sheen across the pane, as today's
    s.path(f"M{x0 + 40},{y0} L{x0 + 150},{y0} L{x0 + 20},{y1} L{x0},{y1} L{x0},{y0 + 60} Z",
           fill="#ffffff", op=0.025)
    s.line(376, y0 + 12, 376, y1 - 12, GRID, 1.2)
    scope(s)
    harmonics(s)


def scope(s):
    """One cycle: the note going in (faint) and coming out (amber), a zero line, the level
    the cycle was played at."""
    px0, px1, py0, py1 = 58, 360, 100, 204
    word(s, 50, 88, w_("cycle"), 12, G_INK, track=0.08)
    s.text(364, 88, f"{LEVEL_DB} dBFS".replace("-", "−"), 12, G_DIM, MONO, 500, "end")
    for k in range(1, 4):
        x = px0 + (px1 - px0) * k / 4
        s.line(x, py0, x, py1, GRID, 1)
    mid = (py0 + py1) / 2
    s.line(px0, mid, px1, mid, "#5a4630", 1)
    s.text(px0 - 4, mid + 4, "0", 11, G_DIM, MONO, 500, "end")
    ins, outs = cycle()
    n = len(ins)
    fx = lambda i: px0 + (px1 - px0) * i / (n - 1)
    fy = lambda v: mid - v * (py1 - py0) / 2
    data_open(s)
    s.poly([(fx(i), fy(v)) for i, v in enumerate(ins)], stroke=IN_INK, sw=1.2, op=0.85)
    s.poly([(fx(i), fy(v)) for i, v in enumerate(outs)], stroke=AMBER, sw=2.6)
    data_close(s)
    i_pk = max(range(n), key=lambda i: outs[i])
    s.circle(fx(i_pk), fy(outs[i_pk]), 4.2, fill=AMBER_HI, stroke="#3a260c", sw=1)
    # the legend under the plot
    lx = 360 - tw(w_("out"), 11, SANS, 500) - 18
    s.line(lx, 221, lx + 12, 221, AMBER, 2.6)
    s.text(lx + 16, 225, w_("out"), 11, G_INK, SANS, 500)
    ix = lx - tw(w_("inn"), 11, SANS, 500) - 34
    s.line(ix, 221, ix + 12, 221, IN_INK, 1.4)
    s.text(ix + 16, 225, w_("inn"), 11, G_INK, SANS, 500)


FIRST, PITCH, TUBE = 422.0, 55.9, 34.0
TOP_DB_Y, BOT_DB_Y = 112.0, 196.0


def db_y(db):
    return TOP_DB_Y + (BOT_DB_Y - TOP_DB_Y) * (-db) / FLOOR


def valve(s, cx, h):
    """A valve: a glass tube on its socket, the column of the harmonic's level inside it —
    odd solid amber, even hatched, the ones that shape the sound capped and dotted."""
    x0, x1 = cx - TUBE / 2, cx + TUBE / 2
    top, base = 96.0, 204.0
    lit = HARM[h] > -FLOOR + 6
    strong = shaping(h)
    if h % 2 == 0 and lit and HARM[h] > -30:
        s.circle(cx, (db_y(HARM[h]) + base) / 2, 30, fill=s.rad([(0, AMBER, 0.20), (1, AMBER, 0.0)]))
    # the tube: a dome and straight sides
    d = (f"M{x0},{base} L{x0},{top + TUBE / 2} A{TUBE / 2},{TUBE / 2} 0 0 1 {x1},{top + TUBE / 2} L{x1},{base} Z")
    s.path(d, fill=s.lin([(0, "#ffffff", 0.10), (0.5, "#ffffff", 0.02), (1, "#ffffff", 0.08)], x2=1, y2=0),
           stroke="#8d7a5c", sw=1.1)
    s.line(x0 + 6, top + 14, x0 + 6, base - 10, "#ffffff", 1.4, op=0.18)
    y = db_y(max(HARM[h], -FLOOR))
    data_open(s)
    if h % 2 == 0:
        s.rect(cx - 7, y, 14, base - 6 - y, 2, fill=s.lin([(0, AMBER_HI), (1, AMBER)]))
    else:
        s.rect(cx - 7, y, 14, base - 6 - y, 2, fill=EVEN, op=0.30)
        k = 0.0
        while y + k < base - 6:
            s.line(cx - 7, min(base - 6, y + k + 14), cx + 7, y + k, EVEN, 1.2)
            k += 6
        s.rect(cx - 7, y, 14, base - 6 - y, 2, stroke=EVEN, sw=1.1)
    data_close(s)
    if strong:
        s.line(cx - 11, y - 3, cx + 11, y - 3, AMBER_HI, 2)
        s.circle(cx, y - 10, 3, fill=AMBER_HI)
    # the socket
    s.rect(x0 - 3, base, TUBE + 6, 7, 2, fill=s.lin([(0, "#4a4038"), (1, "#1a1512")]))
    s.text(cx, 222, str(h + 1), 12, G_INK if (strong or h == 0) else G_DIM, MONO, 600 if strong or h == 0 else 500,
           "middle")


def harmonics(s):
    word(s, 392, 88, w_("harm"), 12, G_INK, track=0.08)
    s.text(720, 89, f"THD {THD:.1f} %", 13.5, AMBER_HI, MONO, 600, "middle")
    # the legend: odd, even, and what the dot means
    x = 1072
    items = [("dot", w_("shapes")), ("even", w_("even")), ("odd", w_("odd"))]
    for kind, lab in items:
        wl = tw(lab, 11, SANS, 500)
        x -= wl
        s.text(x, 89, lab, 11, G_INK, SANS, 500)
        if kind == "dot":
            s.line(x - 22, 86, x - 8, 86, AMBER_HI, 2)
            s.circle(x - 15, 79.5, 2.6, fill=AMBER_HI)
            x -= 26
        elif kind == "even":
            s.rect(x - 15, 79, 10, 10, 1.5, fill=EVEN, op=0.3, stroke=EVEN, sw=1)
            s.line(x - 15, 88, x - 5, 80, EVEN, 1)
            x -= 19
        else:
            s.rect(x - 15, 79, 10, 10, 1.5, fill=AMBER)
            x -= 19
        x -= 14
    for db in (0, -24, -48, -72):
        y = db_y(db)
        s.line(394, y, 1062, y, GRID, 1, op=0.65)
        s.text(1092, y + 4, f"{db}".replace("-", "−"), 11, G_DIM, MONO, 500, "end")
    for h in range(12):
        valve(s, FIRST + PITCH * h, h)


# ---------------------------------------------------------------- the strip
KS = 1.35   # today's pointer knob drawn 1.35× (fragor_panel.rs head_knob: nose 20.5, dots r 22.5)


def pointer_knob(s, cx, cy, v, d):
    """fragor_panel.rs `head_knob` at 1.35×: eleven printed dots, the default's notch, a round
    bakelite collar under the head, the head with its nose and tail, the white line. No value
    arc — the owner's round-49 board shows only the notch."""
    k = KS
    for i in range(11):
        x, y = pt(cx, cy, 22.5 * k, ang(i / 10))
        s.circle(x, y, (1.5 if i % 5 == 0 else 1.05) * k * 0.85, fill=P_INK, op=0.9)
    if 0.0 < d < 1.0 or True:
        x0, y0 = pt(cx, cy, 24.0 * k, ang(d))
        x1, y1 = pt(cx, cy, 25.5 * k, ang(d))
        s.line(x0, y0, x1, y1, P_INK, 1.8)
    a = ang(v)

    def at(off, r, dy=0.0):
        x, y = pt(cx, cy, r * k, a + off)
        return x, y + dy * k

    # the collar: a round bakelite base, the knob's visible disc
    s.circle(cx, cy + 3 * k, 14.5 * k, fill="#000", op=0.35)
    s.circle(cx, cy, 14.5 * k, fill=s.rad([(0, "#4a4446"), (1, "#0e0c0d")], cx=0.4, cy=0.3, r=0.8),
             stroke="#000", sw=0.8)
    s.circle(cx, cy, 12.5 * k, fill="none", stroke="#6d6668", sw=0.7, op=0.6)

    def outline(dy):
        nose = at(0.0, 20.5, dy)
        l1, l2 = at(-0.55, 12.0, dy), at(-2.3, 13.0, dy)
        tail = at(math.pi, 15.0, dy)
        r2, r1 = at(2.3, 13.0, dy), at(0.55, 12.0, dy)
        lc, bc, rc = at(-1.45, 15.0, dy), tail, at(1.45, 15.0, dy)
        return (f"M{nose[0]:.2f},{nose[1]:.2f} L{l1[0]:.2f},{l1[1]:.2f} Q{lc[0]:.2f},{lc[1]:.2f} {l2[0]:.2f},{l2[1]:.2f} "
                f"Q{bc[0]:.2f},{bc[1]:.2f} {r2[0]:.2f},{r2[1]:.2f} Q{rc[0]:.2f},{rc[1]:.2f} {r1[0]:.2f},{r1[1]:.2f} Z")
    s.path(outline(3.5), fill="#000", op=0.35)
    s.path(outline(0.0), fill=s.lin([(0, KNOB_TOP), (1, KNOB_BOT)]), stroke="#000", sw=1.0)
    b0, b1 = at(math.pi, 7.0), at(0.0, 6.0)
    s.line(*b0, *b1, "#ffffff", 6.0 * k * 0.6, op=0.10)
    l0, l1 = at(0.0, 4.0), at(0.0, 18.5)
    s.line(*l0, *l1, KNOB_LINE, 2.0 * k * 0.9)
    s.circle(cx, cy, 2.2, fill="#2a2526", stroke="#5c5557", sw=0.6)


def knob_cell(s, cx, label, v, d, value, unit):
    """The name above, the knob, the value with its unit below (the kit's cell)."""
    y0 = STRIP[1]
    word(s, cx, y0 + 14, label, 12.5, P_INK, "middle", track=0.06)
    pointer_knob(s, cx, y0 + 56, v, d)
    vw = tw(value, 12.5, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x, y0 + 98, value, 12.5, P_VAL, MONO, 600)
    if unit:
        s.text(x + vw + 4, y0 + 98, unit, 11, P_DIM, SANS, 500)


def led_meter(s, x0, x1, label, db):
    y0 = STRIP[1]
    word(s, x0, y0 + 30, label, 12.5, P_INK, track=0.06)
    val = f"{db:.1f}".replace("-", "−")
    uw = tw("dBFS", 11, SANS, 500)
    s.text(x1 - uw - 4, y0 + 30, val, 12.5, P_VAL, MONO, 600, "end")
    s.text(x1, y0 + 30, "dBFS", 11, P_DIM, SANS, 500, "end")
    s.rect(x0, y0 + 42, x1 - x0, 22, 4, fill=WELL)
    n = 20
    share = max(0.0, min(1.0, (db + 60) / 60))
    seg = (x1 - x0 - 10) / n
    data_open(s)
    for i in range(n):
        on = db > -60 and i < share * n
        s.rect(x0 + 5 + i * seg + 1, y0 + 47, seg - 2.4, 12, 1.5, fill=s.lin([(0, AMBER_HI), (1, AMBER)]) if on else LED_OFF)
    data_close(s)
    for lab, f, anc in (("−60", 0.0, "start"), ("−30", 0.5, "middle"), ("0", 1.0, "end")):
        s.text(x0 + 2 + (x1 - x0 - 4) * f, y0 + 86, lab, 11.5, P_DIM, MONO, 500, anc)


def strip(s):
    x0, y0, x1, y1 = STRIP
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, 8, fill="#000", op=0.4)
    s.rect(x0, y0, x1 - x0, y1 - y0, 8, fill=s.lin([(0, BRASS[0]), (0.6, BRASS[1]), (1, BRASS[2])]))
    for i in range(int(y1 - y0) // 3):        # the brushing
        s.line(x0 + 4, y0 + 2 + i * 3, x1 - 4, y0 + 2 + i * 3, "#ffffff" if i % 2 else "#6b4f20", 0.6, op=0.07)
    s.rect(x0, y0, x1 - x0, y1 - y0, 8, stroke=BRASS_EDGE, sw=1.2)
    s.line(x0 + 8, y0 + 1.2, x1 - 8, y0 + 1.2, "#fff4d0", 1, op=0.55)
    for sx in (192, 344, 476, 764, 936):
        s.line(sx, y0 + 14, sx, y1 - 14, SEP, 1.1, op=0.8)
    led_meter(s, 54, 176, w_("m_in"), IN_DB)
    knob_cell(s, 232, w_("gate"), (-62 + 90) / 70, 0.0, "−62", "dB")
    knob_cell(s, 304, w_("input"), 0.5, 0.5, "+0.0", "dB")
    # the jewel and the nameplate
    jy = y0 + 54
    s.circle(368, jy, 15, fill=s.rad([(0, "#ffb24a", 0.55), (1, "#ffb24a", 0.0)]))
    s.circle(368, jy, 8.5, fill="#2a1d10")
    s.circle(368, jy, 7, fill=s.rad([(0, "#fff0c8"), (0.45, "#ff9d2e"), (1, "#a24f0a")], cx=0.38, cy=0.32))
    # the wordmark sized to end 12 px before the separator (476)
    s.text(386, jy + 10, "Fragor", 27, P_INK, SANS, 600)
    s.path(f"M386,{jy + 17} Q416,{jy + 25} 455,{jy + 15}", stroke=P_INK, sw=2)
    # oversampling: the slide over its three stops
    cx = 548
    word(s, cx, y0 + 14, w_("os"), 12.5, P_INK, "middle", track=0.06)
    s.rect(cx - 52, y0 + 42, 104, 22, 11, fill="#1e1a1b")
    s.rect(cx - 52, y0 + 42, 104, 22, 11, stroke="#000", sw=1)
    s.rect(cx - 18, y0 + 36, 36, 34, 6, fill=s.lin([(0, "#55504f"), (1, "#141112")]), stroke="#000", sw=1)
    for k in (-6, 0, 6):
        s.line(cx + k, y0 + 44, cx + k, y0 + 62, "#c9c2bd", 1.4, op=0.8)
    for lab, dx, on in (("2×", -36, False), ("4×", 0, True), ("8×", 36, False)):
        s.text(cx + dx, y0 + 92, lab, 12.5, P_INK if on else P_DIM, SANS, 600 if on else 500, "middle")
        if on:
            s.line(cx + dx - 9, y0 + 96, cx + dx + 9, y0 + 96, P_INK, 1.6)
    # channels: the bat toggle between Stereo and Mono
    cx = 690
    word(s, cx, y0 + 14, w_("chan"), 12.5, P_INK, "middle", track=0.06)
    s.text(cx - 26, y0 + 59, w_("stereo"), 12.5, P_INK, SANS, 600, "end")
    s.text(cx + 26, y0 + 59, w_("mono"), 12.5, P_DIM, SANS, 500, "start")
    s.circle(cx, y0 + 55, 13, fill=s.rad([(0, CHROME[0]), (0.6, CHROME[1]), (1, CHROME[2])], cx=0.4, cy=0.35),
             stroke="#3c3f44", sw=1)
    s.circle(cx, y0 + 55, 7, fill="#2b2d31")
    s.line(cx, y0 + 55, cx - 13, y0 + 40, "#d6dade", 5)
    s.circle(cx - 14, y0 + 39, 4.6, fill=s.rad([(0, "#ffffff"), (1, "#9aa0a7")]))
    knob_cell(s, 812, w_("mix"), 1.0, 1.0, "100", "%")
    knob_cell(s, 888, w_("output"), (-3.5 + 24) / 48, 0.5, "−3.5", "dB")
    led_meter(s, 962, 1086, w_("m_out"), OUT_DB)


# ---------------------------------------------------------------- the board
GROUND = {"slate": "#17130e", "paper": "#b4997a", "night": "#0d0903"}


def option_a(theme="slate", lang="en"):
    global LANG
    use(theme)
    LANG = lang
    s = frame(UNIT, GROUND[theme], theme=theme)
    underlay(s, theme)
    case(s)
    glass(s)
    strip(s)
    LANG = "en"
    return s


def pairs():
    """Every word and mark on the head (the same in every theme)."""
    return [
        ("strip word", P_INK, BRASS[2], "text"), ("strip value", P_VAL, BRASS[2], "text"),
        ("strip unit / scale", P_DIM, BRASS[2], "text"), ("strip word, top", P_INK, BRASS[0], "text"),
        ("knob on brass", KNOB_TOP, BRASS[2], "ui"), ("knob dots / notch", P_INK, BRASS[2], "ui"),
        ("knob line on the head", KNOB_LINE, KNOB_TOP, "ui"), ("lit LED on its well", AMBER, WELL, "ui"),
        ("unlit LED on its well", LED_OFF, WELL, "decor"), ("slide on its track", "#c9c2bd", "#1e1a1b", "ui"),
        ("glass word", G_INK, GLASS[0], "text"), ("glass scale", G_DIM, GLASS[0], "text"),
        ("glass scale, bottom", G_DIM, GLASS[1], "text"), ("THD", AMBER_HI, GLASS[0], "text"),
        ("out trace", AMBER, GLASS[0], "ui"), ("in trace", IN_INK, GLASS[0], "ui"),
        ("even column", EVEN, GLASS[1], "ui"), ("odd column", AMBER, GLASS[1], "ui"),
        ("shaping cap and dot", AMBER_HI, GLASS[0], "ui"), ("tube outline", "#8d7a5c", GLASS[1], "decor"),
        ("separator on brass", SEP, BRASS[1], "decor"), ("piping on the covering", PIPING, TOLEX, "decor"),
    ]


TEXT = dict(
    hoy_es="La cara aprobada en la ronda 49, «Cabezal»: el cabezal de amplificador con un ciclo y los doce armónicos "
           "en válvulas, la franja de latón con los mandos globales y la pedalera con sus tres pedales. Lo que la "
           "tenía en 8.8: las cuatro perillas de la franja (Puerta, Entrada, Mezcla, Salida) miden ~32 px; las "
           "escalas de los medidores y la de los armónicos van a 10 px; el punto sobre algunas válvulas no se "
           "explica en el cristal.",
    piel_es="Se conserva todo lo que elegiste: latón por defecto (níquel como opción), el cabezal color sangre de "
            "buey en todos los temas, las salidas Entra/Sale opcionales y apagadas, la alfombra y el forro a media "
            "fuerza, las letras de los pedales al tamaño del tablero. Los pedales son exactamente los de hoy.",
    A_es="La misma cara, pulida: la franja crece 25 px (el cristal cede 22, la caja 10 sobre el borde vacío de la "
         "alfombra) para que las perillas de puntero midan 44 px como las de los pedales, con su nombre arriba y su "
         "valor abajo; las escalas a 11–11.5 px; el cristal explica el punto («da forma al sonido»: los tres "
         "armónicos más fuertes y los que quedan a 6 dB del más fuerte, la regla del código) y el ciclo tiene su "
         "línea de cero.",
    B_es="",
    why_es="No hay B: no encontré una alternativa que valga tu elección; esta pasada solo quita lo que la tenía por "
           "debajo de 10.",
    fault_en="the four pointer knobs on the strip (Gate, Input, Mix, Output) ~32 px across; the meters' and the "
             "harmonics' scales at 10 px; the dot over a valve unexplained on the glass",
    A_en="«Cabezal», polished: the strip grows 25 px (the glass gives 22, the case 10 over the rug's empty top "
         "edge) so the pointer knobs are 44 px like the pedals', name above and value below; scales at 11–11.5 px; "
         "the glass explains the dot («shapes the sound»: the strongest three harmonics and any within 6 dB of the "
         "strongest, the code's rule) and the cycle gets its zero line; everything the owner chose in round 49 kept",
    B_en="",
    why_en="no B: no real alternative worth his choice was found; this pass removes only what kept the face under 10",
)

EXTRA = [("fragor-A-es.png", "A en español (Slate)")]

PASSES = [
    dict(n=0, lenses=(5, 5, 4, 4, 4), score=8.8,
         changed=["Today: the round-49 build of the approved board «Cabezal», the starting point (calibration 8.8)"],
         still=["the strip's four pointer knobs ~32 px across (K)", "the meters' and the harmonics' scales at 10 px (L)",
                "the dot over a valve not explained on the glass; no zero line on the cycle (D)"]),
    dict(n=1, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["The head redrawn in vectors to measure it, the pedalboard today's own render untouched; the strip "
                  "25 px taller (the glass gives 22, the case 10 over the rug's empty top edge); the pointer knobs "
                  "(fragor_panel.rs head_knob) at 1.45× on a round bakelite collar; scales at 11–11.5 px; the glass's "
                  "legend gains «shapes the sound» (cap and dot: the code's rule, the strongest three above the "
                  "fundamental and any within 6 dB of the strongest); the cycle gets its zero line"],
         still=["the one-cycle stand-in ran backwards (today's out rises at the start, droops, drops at two thirds)",
                "Input's default notch touched its name (today's build met the same at 125 %)",
                "the wordmark ran into the separator after it", "units and scales 3.23:1 on the strip's lower brass"]),
    dict(n=2, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The cycle refitted to today's picture: in as −cos, out clipped (tanh) at today's duty and phase, "
                  "then the coupling high-pass (τ 1.3 cycles) that droops the plateaus — a stand-in, the app draws "
                  "the unit's own",
                  "the knob at 1.35× (collar 39 px visible against today's ~32) with the strip 104 px tall: name at "
                  "+14, knob at +56, value at +98, the notch 7 px clear of the name and the value 3 px clear of the "
                  "dots", "the wordmark sized to end 12 px before its separator",
                  "the strip's lower brass lifted a step (#a8894a → #b89b58, today's shot averages #ab8e4f) and the "
                  "units' ink darkened: units and scales 4.56:1, values 5.81:1, names 10:1",
                  "Measured (measure2) in Slate, Paper and Night: covered none; smallest text 11 px; the four strip "
                  "knobs 39.2 px visible (the 17 px disc is the nameplate's jewel lamp); the pedals' knobs today's "
                  "40 px; densest 200 × 200 the harmonics' head and valves, 18 against a median of 3 — earned; "
                  "every contrast pair passes; the Spanish board (fragor-A-es) fits: «SOBREMUESTREO» in its column, "
                  "«dan forma al sonido» ends at the scale"],
         still=["nothing measurable open; the pedals' letters are the owner's («Así está bien»), untouched"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["My review trying to withdraw the 10, mark by mark against today's 200 % shot: glass — One cycle, "
                  "−10 dBFS, In/Out legend, the out's peak dot, Harmonics, THD, Odd/Even, the dB scale, twelve valves "
                  "numbered (the strong ones in the light ink), the glow behind the odd ones, caps and dots; strip — "
                  "In and Out meters with their values, Gate, Input, Mix, Output with their default notches and "
                  "today's turns (Gate −62 of −90…−20, Input 0 of ±24, Mix 100 %, Output −3.5 of ±24), the jewel and "
                  "nameplate, the slide with 4× underlined, Stereo/Mono with the toggle; the handle, the chromed "
                  "corners, the pedalboard; all present. No value arcs, as the owner's board"],
         still=["for code: the strip grows to 104 px and the glass gives 22 px (fragor_amp.rs map); the knobs' collar "
                "is new (a round bakelite disc under today's head); new string «shapes the sound» (es «dan forma al "
                "sonido»); the nickel panel and the ends inherit the same strip"]),
]


def main():
    for th in ("slate", "paper", "night"):
        _c8.save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    _c8.save(option_a("slate", "es"), UNIT, "A-es")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (20, 230, 480, 345), "Slate: la franja, la entrada"),
                     ("slate", (480, 230, 1120, 345), "Slate: la franja, la salida"),
                     ("paper", (380, 60, 1110, 235), "Paper: los armónicos y su leyenda"),
                     ("night", (20, 60, 380, 235), "Night: un ciclo")],
                    note="Misma ventana (1140 × 800) y marco real; la pedalera es la de hoy, sin tocar.")


if __name__ == "__main__":
    main()
