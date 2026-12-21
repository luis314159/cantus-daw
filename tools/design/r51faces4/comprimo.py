"""Comprimo (the compressor, 1260 × 780) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/dynamics.rs COMPRIMO): a 70s FET rack unit's black anodised face
(Material::Anodised) with rack ears and screws, a backlit amber VU needle reading the gain
reduction, its level history and transfer drawn on cream chart paper (Display::Paper), black
skirted knobs (KnobShape::Skirted), bat toggles (SwitchShape::Bat), a badge (Plate::Badge),
wide upper-case lettering.

A «Papel y aguja» (pick): three rack units. The chart recorder on top: one strip of chart
    paper where the history runs into the transfer curve on the same dB scale — the output
    trace at the strip's right edge meets the curve at its height, the threshold one dashed line
    across both — with the IN / GR / OUT bars at its end. The FET face in the middle: Threshold
    the hero beside the backlit amber VU (the reduction), Ratio, Knee and Range beside it; Time
    with its own small paper (the response to a burst) beside Attack and Release. The third
    unit: Style and its engine (nine keys, the line that says what the style is, the five
    engine knobs), the Key (what the detector hears, its EQ on a small paper with the band's
    numbers), and Output with Hear.
B «Rack FET»: the classic face: the VU big in the middle, Input and Output the big knobs either
    side, the ratio as a bank of keys, Attack and Release small; the paper folded to a strip.

The state drawn is today's shot: Punch made Custom (peak detector, 40 % feedback, a second stage
holding 35 %), threshold −26 dB, 4:1, knee 9 dB, range 60 dB, attack 6 ms, release 140 ms,
hold 4 ms, lookahead 2 ms, 1×, make-up 0, dry off, mix 100 %, auto gain on (+6.0 dB).
"""
import math

from common4 import frame, standard_sheets, data_open, data_close, tw
import common4 as _c4
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "comprimo"
NAME_ES = "Comprimo (compresor)"
DIRS = {"A": "«Papel y aguja»", "B": "«Rack FET»"}
PICK = "A"
W, H = 1260, 780
TOP, BOT = 38, 756


def save(s, unit, tag, tries=3):
    """common4.save, tried again when Edge fails under load."""
    for k in range(tries):
        try:
            return _c4.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The chart paper and the VU's backlit face are the same in every theme (a step dimmer at night).
PAPER_INK = "#3d2c10"     # words printed on the paper
PAPER_DIM = "#5a4826"     # its scale words
TRACE = "#7a5410"         # the output (bold) and input (thin) traces
TRACE_IN = "#9c8150"
GRC = "#b0302a"           # the gain reduction (red, as today)
GRID = "#d6c9a4"
GRID_HI = "#c3b386"
THR = "#8a5a00"           # the threshold line (dark amber)
VU_FACE = ("#ffe9b0", "#f5c766")
VU_INK = "#3a2808"
VU_RED = "#9a1f18"

THEMES = {
    "slate": dict(GLOW=0, FACE=("#1b1f25", "#121519"), PLATE="#171a1f", EDGE="#050608", INK="#f3f5f7",
                  LABEL="#dfe3e8", DIM="#a9b1bc", ACC="#f5b83d", ACC_T="#ffc957", WELL="#0a0c0f",
                  WELL_EDGE="#000000", SKIRT="#121417", SCALE="#b4bcc7", RULE="#3a4049", RIM="#7f8893",
                  KEY="#262a31", KEY_ON="#3a3220", ON_INK="#1d1505", NUT="#9aa1aa", BAT="#e9ecef",
                  SHADE=0.45, EAR=("#20242a", "#14171b"), SCREW="#8d949c", PAPER="#f1ead6",
                  GRAIN=0.30, LED_OFF="#3a2f1c", BAR_BG="#07080a", BAR_IN="#5fc98a", BAR_GR="#e0453a",
                  BADGE=("#2b2f36", "#0f1114"), BADGE_INK="#f5b83d", HUE_T="#41c8a9", HUE_O="#71aef3",
                  OK="#5fc98a", OK_TICK="#5fc98a"),
    "paper": dict(GLOW=0, FACE=("#e4e6ea", "#d3d6db"), PLATE="#dcdfe3", EDGE="#a2a8b0", INK="#15181c",
                  LABEL="#1f242b", DIM="#4b535e", ACC="#8a6200", ACC_T="#6e4e00", WELL="#f7f8f9",
                  WELL_EDGE="#8d949d", SKIRT="#1c1f23", SCALE="#3f4650", RULE="#a9afb7", RIM="#5c636c",
                  KEY="#eef0f2", KEY_ON="#f6e2b0", ON_INK="#2b1d00", NUT="#8d949c", BAT="#4b525b",
                  SHADE=0.14, EAR=("#cfd2d7", "#bcc0c6"), SCREW="#7d848c", PAPER="#f4eedc",
                  GRAIN=0.18, LED_OFF="#c9bda0", BAR_BG="#2a2e33", BAR_IN="#3fae6e", BAR_GR="#e84a3c",
                  BADGE=("#2b2f36", "#0f1114"), BADGE_INK="#f5b83d", HUE_T="#1f8a70", HUE_O="#2f6fc0",
                  OK="#16663a", OK_TICK="#5fc98a"),
    "night": dict(GLOW=2.2, FACE=("#0c0d10", "#060708"), PLATE="#0e1013", EDGE="#000000", INK="#eef0f3",
                  LABEL="#d5d9df", DIM="#a0a8b3", ACC="#f0ad2f", ACC_T="#ffc24a", WELL="#050607",
                  WELL_EDGE="#000000", SKIRT="#0c0d10", SCALE="#a8b0bb", RULE="#2c3138", RIM="#737c87",
                  KEY="#1c1f24", KEY_ON="#33291a", ON_INK="#1d1505", NUT="#868d96", BAT="#d9dce0",
                  SHADE=0.55, EAR=("#16191d", "#0c0e10"), SCREW="#6f767e", PAPER="#d8caa8",
                  GRAIN=0.22, LED_OFF="#2e2616", BAR_BG="#040506", BAR_IN="#4fb87a", BAR_GR="#d9403a",
                  BADGE=("#22262c", "#0a0b0d"), BADGE_INK="#f0ad2f", HUE_T="#41c8a9", HUE_O="#71aef3",
                  OK="#5fc98a", OK_TICK="#5fc98a"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the unit's state
THR_DB, RATIO, KNEE, RANGE = -26.0, 4.0, 9.0, 60.0
FB = 0.40                      # Punch's feedback share
ATT_MS, REL_MS = 6.0, 140.0
SCALE_DB = 48.0                # the history's and the transfer's span


REALLY = 2.6                   # the transfer's «feedback: really», as the engine measures it (today's shot)
BURST = (4.9, 144.0, 7.3)      # the burst's attack, release, depth, as the engine measures them (today's shot)


def LOGT(x, lo, hi):
    """A log parameter's turn (0…1), as the kit maps it."""
    return math.log(x / lo) / math.log(hi / lo)


def RSTOP(x):
    """The ratio's turn: log 1 … 100 (∞ at the top)."""
    return LOGT(x, 1.0, 100.0)


def gr_static(level):
    """cantus_dsp::comprimo::gain_reduction_db: soft knee centred on the threshold, ≤ range."""
    over = level - THR_DB
    slope = 1.0 - 1.0 / RATIO
    k = KNEE
    if k > 0 and abs(over) <= k * 0.5:
        g = slope * (over + k * 0.5) ** 2 / (2 * k)
    elif over > 0:
        g = slope * over
    else:
        g = 0.0
    return max(0.0, min(RANGE, g))


def gr_effective(level):
    """effective_gain_reduction_db: the feedback detector hears the reduced signal (bisection)."""
    lo, hi = 0.0, gr_static(level)
    for _ in range(40):
        mid = (lo + hi) / 2
        if gr_static(level - FB * mid) > mid:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def effective_ratio():
    a, b = THR_DB + 12, THR_DB + 18
    oa, ob = a - gr_effective(a), b - gr_effective(b)
    return (b - a) / (ob - oa)


def music(n=820, secs=8.0, seed=11):
    """A drum loop's level (dB) across the history, its reduction through the curve with
    attack and release (one-pole, the detector's peak law), and the output."""
    import random
    rnd = random.Random(seed)
    lv, gr, out = [], [], []
    g = 0.0
    dt = secs / n
    a_att = 1 - math.exp(-dt / (ATT_MS / 1000))
    a_rel = 1 - math.exp(-dt / (REL_MS / 1000))
    for i in range(n):
        t = i * dt
        beat = (t % 0.5)
        hit = -9.0 + (2.0 if int(t / 0.5) % 2 == 0 else -1.5)
        env = hit - beat * 26 + rnd.uniform(-1.2, 1.2)
        snare = -14 - ((t - 0.25) % 0.5) * 34 if int(t / 0.25) % 2 == 1 else -60
        x = max(env, snare, -27 + rnd.uniform(-2, 2))
        target = gr_effective(x)
        g += (target - g) * (a_att if target > g else a_rel)
        lv.append(x)
        gr.append(g)
        out.append(x - g)
    return lv, gr, out


def burst(n=400, ms=1000.0):
    """The reduction for a step 12 dB over the threshold for 400 ms, then 20 dB under."""
    g, ys = 0.0, []
    dt = ms / n
    for i in range(n):
        t = i * dt
        lvl = THR_DB + 12 if t < 400 else THR_DB - 20
        target = gr_effective(lvl)
        a = 1 - math.exp(-dt / (ATT_MS if target > g else REL_MS))
        g += (target - g) * a
        ys.append(g)
    return ys


# ------------------------------------------------------------------ parts
def face(s, x, y, w, h):
    """The black anodised face (Material::Anodised): a fine matte grain, a soft top light."""
    s.rect(x, y, w, h, fill=s.lin([(0, FACE[0]), (1, FACE[1])]))
    g = s.grain(FACE[0], "#ffffff", n=900, size=110, seed=5, rmax=0.55, op=0.25)
    s.rect(x, y, w, h, fill=g, op=GRAIN)


def ears(s, y0, y1):
    """The rack ears, two slots on each."""
    for x in (0, W - 20):
        s.rect(x, y0, 20, y1 - y0, 0, fill=s.lin([(0, EAR[0]), (1, EAR[1])], x2=1, y2=0))
        s.line(x + (19.5 if x == 0 else 0.5), y0, x + (19.5 if x == 0 else 0.5), y1, "#000", 1, op=0.5)
        for yy in (y0 + 40, y1 - 40):
            s.rect(x + 5, yy - 10, 10, 20, 5, fill="#04060a", stroke="#000", sw=0.6)


def unit_plate(s, x, y, w, h, screws=True):
    """One rack unit: a plate a shade off the face, a lit top edge, four screws."""
    s.rect(x, y + 2, w, h, 5, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 5, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.08))]),
           stroke=EDGE, sw=1)
    s.line(x + 5, y + 1, x + w - 5, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)
    if screws:
        for sx, sy in ((x + 10, y + 10), (x + w - 10, y + 10), (x + 10, y + h - 10), (x + w - 10, y + h - 10)):
            screw(s, sx, sy, 3.6, SCREW)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.12, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.12, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w=None, size=12):
    """A section name in wide capitals with an amber tab before it and a printed rule after it."""
    s.rect(x, y - 10, 3, 12, 1, fill=ACC)
    caps(s, x + 9, y, text, size)
    if w:
        x0 = x + 9 + caps_w(text, size) + 10
        if x0 < x + w:
            s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def label(s, cx, y, text, size=11.5, anchor="middle", fill=None):
    s.text(cx, y, text, size, fill or LABEL, SANS, 500, anchor)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        uw = tw(unit, 11, SANS, 500)
        vw = tw(value, size, MONO, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def skirted(s, cx, cy, r, v, default=0.0, ticks=11, labels=None, fs=11, bipolar=False, hero=False,
            hue=None, stops=None):
    """A black skirted knob (KnobShape::Skirted): a wide skirt with a silver index, a lit rim so
    it stands off the anodised face, a fluted cap; a printed scale; the value arc in amber
    (from the top when bipolar)."""
    marks = stops if stops is not None else [i / (ticks - 1) for i in range(ticks)]
    for i, f in enumerate(marks):
        a = ang(f)
        big = labels is not None and labels[i] != ""
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if big else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.3 if big else 1)
        if big:
            hw = tw(labels[i], fs, SANS, 500) / 2
            lx, ly = pt(cx, cy, r + 14 + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.45, a)
            s.text(lx, ly + fs * 0.36, labels[i], fs, SCALE, SANS, 500, "middle")
    d = 0.5 if bipolar else default
    if abs(v - d) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, d)), ang(max(v, d))), stroke=hue or ACC, sw=3 if hero else 2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1, r, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.17)), (1, mix(SKIRT, "#000000", 0.4))]))
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.70, a)
    x1, y1 = pt(cx, cy, r - 2.2, a)
    hero_in = pt(cx, cy, r * 0.30, a)
    s.line(x0, y0, x1, y1, "#eef0f2", max(1.8, r * 0.07))
    cr = r * 0.66
    n = 22
    fl = [pt(cx, cy, cr if i % 2 == 0 else cr * 0.93, 2 * math.pi * i / (n * 2)) for i in range(n * 2)]
    s.poly(fl, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.28)), (1, mix(SKIRT, "#000000", 0.2))]), closed=True)
    s.circle(cx, cy, cr * 0.8, fill=s.rad([(0, mix(SKIRT, "#ffffff", 0.24)), (1, SKIRT)], cx=0.4, cy=0.3, r=0.8))
    if hero:
        # one pointer: the skirt's index carried in across the cap, on the same ray
        s.line(hero_in[0], hero_in[1], x0, y0, "#eef0f2", max(1.8, r * 0.07))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    if 0.01 < d < 0.99:
        # the kit's notch at the default (knob.rs paint_track), over the arc so it always shows
        n0, n1 = pt(cx, cy, r + 0.5, ang(d)), pt(cx, cy, r + 5.5, ang(d))
        s.line(*n0, *n1, INK, 1.8)


def knob_cell(s, cx, top, lab, v, val, unit, r=20, ww=64, bipolar=False, hero=False, labels=None, gap=None,
              lab_size=11.5, well_drop=0, default=0.0, hue=None, stops=None):
    """Label over the knob, the value in a well under it."""
    caps(s, cx, top + 11, lab, lab_size, anchor="middle", track=0.06, weight=600)
    g = gap if gap is not None else (14 if labels else 9)
    ky = top + 18 + g + r
    skirted(s, cx, ky, r, v, default=default, bipolar=bipolar, hero=hero, labels=labels, hue=hue, stops=stops)
    vwell(s, cx, ky + r + (16 if labels else 10) + well_drop, ww, val, unit, 13.5 if hero else 12.5, 23 if hero else 21)
    return ky


def lever_glyph(s, x, cy, on):
    """A small bat lever drawn on a key: tipped up when on."""
    s.circle(x, cy + 2, 3.2, fill=NUT, stroke="#000", sw=0.5)
    tx, ty = (x + 3, cy - 6) if on else (x - 3, cy + 8)
    s.line(x, cy + 2, tx, ty, BAT, 2.6)
    s.circle(tx, ty, 2, fill=BAT)


def toggle_key(s, x, y, w, h, text, on, size=11.5):
    """An on/off key with its bat lever drawn on it; the word lit amber when on."""
    s.rect(x, y, w, h, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.18))]),
           stroke=EDGE, sw=0.8)
    lever_glyph(s, x + 12, y + h / 2 - 1, on)
    caps(s, x + 24, y + h / 2 + size * 0.36, text, size, ACC_T if on else LABEL, track=0.06,
         weight=600 if on else 500)


def push_keys(s, x, y, w, h, labels, chosen, size=11.5, lamps=True, gap=4, rows=1, marks=()):
    """A bank of interlocking push keys (the rack's): the chosen one lit amber with its jewel."""
    n = len(labels)
    per = math.ceil(n / rows)
    kh = (h - gap * (rows - 1)) / rows
    kw = (w - gap * (per - 1)) / per
    for i, lab in enumerate(labels):
        rr, cc = divmod(i, per)
        kx, ky = x + cc * (kw + gap), y + rr * (kh + gap)
        on = i == chosen
        fill = s.lin([(0, mix(KEY_ON, "#ffffff", 0.10)), (1, KEY_ON)]) if on else \
            s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.18))])
        s.rect(kx, ky, kw, kh, 3, fill=fill, stroke=ACC if on else EDGE, sw=1 if on else 0.8)
        tx = kx + kw / 2
        if lamps:
            jx = kx + 10
            if on:
                s.circle(jx, ky + kh / 2, 6 + 4 * (GLOW > 0), fill=s.rad([(0, "#f5b83d", 0.5 + 0.2 * (GLOW > 0)),
                                                                        (1, "#f5b83d", 0)]))
                s.circle(jx, ky + kh / 2, 3, fill=s.rad([(0, "#fff3d0"), (0.5, "#f5b83d"), (1, "#a8700a")]))
            else:
                s.circle(jx, ky + kh / 2, 3, fill=LED_OFF, stroke="#000", sw=0.5)
            tx = kx + 10 + (kw - 10) / 2
        wt = 600 if on else 500
        if i in marks:
            # the kit's mark of an edited preset (kit/shell.rs): the name in italic, a gold dot after it
            lw = tw(lab, size, SANS, wt)
            s.text(tx - 4, ky + kh / 2 + size * 0.36, lab, size, INK if on else LABEL, SANS, wt, "middle", italic=True)
            s.circle(tx - 4 + lw / 2 + 5.5, ky + kh / 2 + size * 0.36 - size * 0.32, 2.4, fill="#f5b83d")
        else:
            s.text(tx, ky + kh / 2 + size * 0.36, lab, size, INK if on else LABEL, SANS, wt, "middle")


def menu_dots(s, x, y):
    """The band's ⋯ menu: three dots on a small key in the paper's free corner."""
    s.rect(x, y, 18, 14, 3, fill=mix(PAPER, "#000000", 0.08), stroke=PAPER_DIM, sw=0.8)
    for k in range(3):
        s.circle(x + 5 + k * 4, y + 7, 1.3, fill=PAPER_INK)


def menu(s, x, y, w, h, text, size=12):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 9, y + h / 2 + size * 0.36, text, size, INK, SANS, 500)
    cx, cy = x + w - 12, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def paper(s, x, y, w, h, r=3):
    """Cream chart paper: a faint fibre, a millimetre grid laid by the caller."""
    s.rect(x - 1, y - 1, w + 2, h + 2, r + 1, fill="#000", op=0.5)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PAPER, "#ffffff", 0.25)), (1, PAPER)]))
    fib = s.grain(PAPER, "#b8a77a", n=500, size=120, seed=9, rmax=0.6, op=0.35)
    s.rect(x, y, w, h, r, fill=fib, op=0.35)


def badge(s, x, y, w, h, text="COMPRIMO", sub="FET COMPRESSOR"):
    """The maker's badge: an enamel plate, its name in amber capitals."""
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=0.5)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, BADGE[0]), (1, BADGE[1])]), stroke="#5b6068", sw=1)
    s.text(x + w / 2, y + h / 2 + 1, text, 15, BADGE_INK, SANS, 600, "middle", track=0.28)
    s.text(x + w / 2, y + h / 2 + 15, sub, 11, "#c9ced6", SANS, 500, "middle", track=0.2)


# ------------------------------------------------------------------ the chart recorder
def ydb(db, y0, h):
    return y0 + (-db) / SCALE_DB * h


def chart(s, hx0, hx1, tx0, side, y0, h, ruler=True, readout=True):
    """The strip of chart paper: the history (x 8 s, y dB) then the ruler then the transfer
    (in across, out up) on the same dB scale; the threshold one dashed line across both."""
    paper(s, hx0, y0, tx0 + side - hx0, h)
    # the grid: every 6 dB, heavier every 12; the history's seconds
    for db in range(0, int(SCALE_DB) + 1, 6):
        yy = ydb(-db, y0, h)
        heavy = db % 12 == 0
        s.line(hx0 + 1, yy, hx1, yy, GRID_HI if heavy else GRID, 0.9 if heavy else 0.6)
        s.line(tx0, yy, tx0 + side - 1, yy, GRID_HI if heavy else GRID, 0.9 if heavy else 0.6)
    for k in range(1, 8):
        xx = hx0 + (hx1 - hx0) * k / 8
        s.line(xx, y0 + 1, xx, y0 + h - 1, GRID_HI if k % 2 == 0 else GRID, 0.9 if k % 2 == 0 else 0.6)
    for db in range(0, int(SCALE_DB) + 1, 6):
        xx = tx0 + (db / SCALE_DB) * side
        heavy = db % 12 == 0
        s.line(xx, y0 + 1, xx, y0 + h - 1, GRID_HI if heavy else GRID, 0.9 if heavy else 0.6)
    # the ruler between them, on the paper: the shared dB scale
    if ruler:
        s.rect(hx1, y0, tx0 - hx1, h, fill=mix(PAPER, "#b8a77a", 0.16))
        s.line(hx1, y0, hx1, y0 + h, GRID_HI, 1)
        s.line(tx0, y0, tx0, y0 + h, GRID_HI, 1)
        for db in (0, -12, -24, -36, -48):
            yy = ydb(db, y0, h)
            yy = min(max(yy, y0 + 9), y0 + h - 4)
            s.text((hx1 + tx0) / 2, yy + 4, "0" if db == 0 else f"−{-db}", 11, PAPER_DIM, MONO, 500, "middle")
    lv, gr, out = music(n=int(hx1 - hx0))
    n = len(lv)
    xs = [hx0 + i * (hx1 - hx0) / (n - 1) for i in range(n)]
    # the threshold: one dashed line across the history and through the curve's knee
    ty = ydb(THR_DB, y0, h)
    s.line(hx0 + 2, ty, hx1, ty, THR, 1.3, dash="6 4")
    tix = tx0 + (THR_DB + SCALE_DB) / SCALE_DB * side
    s.line(tx0, ty, tix, ty, THR, 1.3, dash="6 4")
    s.line(tix, y0 + h - 7, tix, y0 + h - 1, THR, 2.2)
    s.text(hx1 - 6, ty + 15, f"−{-THR_DB:.1f} dB", 11, PAPER_DIM, MONO, 600, "end")
    data_open(s)
    # the reduction hangs from the top in red, on the same dB scale
    top = [(x, y0 + g / SCALE_DB * h) for x, g in zip(xs, gr)]
    s.poly([(hx0, y0)] + top + [(hx1, y0)], fill=GRC, op=0.22, closed=True)
    s.poly(top, stroke=GRC, sw=1.5)
    s.poly([(x, ydb(v, y0, h)) for x, v in zip(xs, lv)], stroke=TRACE_IN, sw=0.9, op=0.9)
    s.poly([(x, ydb(v, y0, h)) for x, v in zip(xs, out)], stroke=TRACE, sw=1.8)
    # the transfer: 1:1, the curve as set (thin), the curve the feedback really gives (bold)
    def tp(i_db, o_db):
        return tx0 + (i_db + SCALE_DB) / SCALE_DB * side, ydb(o_db, y0, h)
    s.line(*tp(-SCALE_DB, -SCALE_DB), *tp(0, 0), GRID_HI, 1)
    st = [tp(-SCALE_DB + k * 0.25, -SCALE_DB + k * 0.25 - gr_static(-SCALE_DB + k * 0.25)) for k in range(193)]
    ef = [tp(-SCALE_DB + k * 0.25, -SCALE_DB + k * 0.25 - gr_effective(-SCALE_DB + k * 0.25)) for k in range(193)]
    s.poly(st, stroke=TRACE, sw=1.1, op=0.8)
    s.raw(f'<path d="M{" L".join(f"{x:.2f},{y:.2f}" for x, y in st)}" fill="none" stroke="{PAPER}" '
          f'stroke-width="1.4" stroke-dasharray="2 3"/>')
    s.poly(ef, stroke=TRACE, sw=2.4)
    # now: the last input level through the curve; the output meets the history's edge
    li, lo = lv[-1], out[-1]
    px, py = tp(li, li - gr_effective(li))
    data_close(s)
    s.line(hx1 - 2, ydb(lo, y0, h), px, py, GRC, 1, dash="2 3")
    s.circle(px, py, 4.5, fill=GRC, stroke=PAPER, sw=1.2)
    # the curve's handles: the threshold point, the knee's two rings
    kx0, ky0 = tp(THR_DB - KNEE / 2, THR_DB - KNEE / 2)
    kx1, ky1 = tp(THR_DB + KNEE / 2, THR_DB + KNEE / 2 - gr_effective(THR_DB + KNEE / 2))
    for kx, ky in ((kx0, ky0), (kx1, ky1)):
        s.circle(kx, ky, 4, fill=PAPER, stroke=TRACE, sw=1.4)
    tpx, tpy = tp(THR_DB, THR_DB - gr_effective(THR_DB))
    s.circle(tpx, tpy, 5.5, fill=TRACE, stroke=PAPER, sw=1.2)
    return xs, lv, gr, out


def legend(s, x, y):
    """Under the paper: what each line is."""
    items = (("Output", TRACE, 2.2, None), ("Input", TRACE_IN, 1.2, None), ("Reduction", GRC, 1.6, None),
             ("Threshold", THR, 1.4, "5 3"))
    for name, col, sw, dash in items:
        ink = mix(col, "#ffffff", 0.45) if THEME != "paper" else col
        s.line(x, y - 4, x + 18, y - 4, ink, sw + 0.6, dash=dash)
        s.text(x + 24, y, name, 11, DIM, SANS, 500)
        x += 24 + tw(name, 11, SANS, 500) + 18


def bars_meters(s, x, y0, h, vals):
    """IN, GR and OUT as bars on the chart's dB scale; GR hangs from the top."""
    names = ("IN", "GR", "OUT")
    for i, (nm, (now, peak)) in enumerate(zip(names, vals)):
        cx = x + i * 40
        s.rect(cx - 7, y0, 14, h, 2, fill=BAR_BG, stroke=EDGE, sw=0.8)
        if nm == "GR":
            gh = now / SCALE_DB * h
            s.rect(cx - 5, y0 + 2, 10, gh, 1, fill=s.lin([(0, BAR_GR), (1, mix(BAR_GR, "#000000", 0.3))]))
            s.rect(cx - 5, y0 + 2 + peak / SCALE_DB * h, 10, 2, 0, fill=BAR_GR)
        else:
            yy = ydb(now, y0, h)
            s.rect(cx - 5, yy, 10, y0 + h - 2 - yy, 1,
                   fill=s.lin([(0, mix(BAR_IN, "#ffffff", 0.2)), (1, mix(BAR_IN, "#000000", 0.25))]))
            s.rect(cx - 5, ydb(peak, y0, h), 10, 2, 0, fill="#f5b83d")
            if nm == "OUT":
                s.rect(cx - 10, ydb(-14.7, y0, h) - 1, 20, 2.4, 0, fill=OK_TICK)
        caps(s, cx, y0 - 6, nm, 11, anchor="middle", track=0.04)


# ------------------------------------------------------------------ the VU (gain reduction)
VU_MARKS = [(0, 1.0), (1, 0.86), (2, 0.74), (3, 0.63), (5, 0.46), (7, 0.33), (10, 0.18), (20, 0.0)]


def vu_t(gr):
    """Where a reduction sits on the dial (0 at the right, 20 at the left), between marks."""
    for (a, ta), (b, tb) in zip(VU_MARKS, VU_MARKS[1:]):
        if a <= gr <= b:
            return ta + (tb - ta) * (gr - a) / (b - a)
    return 0.0


def vu(s, x, y, w, h, gr=4.0, peak=10.1):
    """The backlit amber VU (the skin's own): a cream-gold face lit from behind, its arc printed
    in dB of reduction, 0 at the right where it rests, the needle swinging left."""
    if GLOW:
        s.rect(x - 40, y - 30, w + 80, h + 60, 50, fill=s.rad([(0, "#f5b83d", 0.26), (0.55, "#f5b83d", 0.08),
                                                              (1, "#f5b83d", 0)]))
    s.rect(x - 4, y - 4, w + 8, h + 8, 6, fill=s.lin([(0, "#3b3f46"), (1, "#0b0c0e")]), stroke="#000", sw=1)
    s.rect(x, y, w, h, 3, fill=s.rad([(0, VU_FACE[0]), (1, VU_FACE[1])], cx=0.5, cy=0.85, r=0.9))
    if THEME == "night":
        s.rect(x, y, w, h, 3, fill="#000", op=0.16)
    cx, cy = x + w / 2, y + h + h * 0.38
    R = h * 1.02
    a0, a1 = math.radians(-90 - 42), math.radians(-90 + 42)
    s.path(arc(cx, cy, R, a0, a1), stroke=VU_INK, sw=1.4)
    s.path(arc(cx, cy, R + 4, a0 + (a1 - a0) * 0.0, a0 + (a1 - a0) * vu_t(10)), stroke=VU_RED, sw=4)
    for k in range(0, 21):
        if k in (0, 1, 2, 3, 5, 7, 10, 20) or k in (4, 6, 8, 9, 15):
            t = vu_t(k)
            a = a0 + (a1 - a0) * t
            major = k in (0, 1, 2, 3, 5, 7, 10, 20)
            x0, y0 = pt(cx, cy, R, a)
            x1, y1 = pt(cx, cy, R - (11 if major else 6), a)
            s.line(x0, y0, x1, y1, VU_INK, 1.4 if major else 1)
            if major:
                lx, ly = pt(cx, cy, R + 13, a)
                s.text(lx, ly + 4, str(k), 12, VU_RED if k >= 10 else VU_INK, SANS, 600, "middle")
    s.text(x + 14, y + h - 12, "VU", 15, VU_INK, SANS, 600, track=0.1)
    s.text(x + w - 12, y + h - 12, "GAIN REDUCTION dB", 11, VU_INK, SANS, 600, "end", track=0.08)
    # the needle at the reduction now, its shadow on the face
    a = a0 + (a1 - a0) * vu_t(gr)
    x1, y1 = pt(cx, cy, R + 6, a)
    xs, ys = pt(cx, cy, h * 0.46, a)
    s.line(xs + 2, ys + 3, x1 + 2, y1 + 3, "#000", 1.6, op=0.18)
    s.line(xs, ys, x1, y1, "#1a1206", 1.6)
    # the peak hold: a small red tick where the needle has been
    a = a0 + (a1 - a0) * vu_t(peak)
    p0, p1 = pt(cx, cy, R - 2, a), pt(cx, cy, R - 14, a)
    s.line(*p0, *p1, VU_RED, 2.2)
    s.rect(x, y + h - 22, w, 22, 0, fill="#1a1206", op=0.10)
    # the glass and its sheen
    s.path(f"M{x},{y} L{x + w * 0.55},{y} L{x + w * 0.3},{y + h} L{x},{y + h} Z",
           fill=s.lin([(0, "#ffffff", 0.22), (1, "#ffffff", 0)], x2=1, y2=1))
    s.rect(x, y, w, h, 3, fill="none", stroke="#000", sw=1, op=0.5)
    lx, ly = x + w - 14, y + 14
    s.circle(lx, ly, 5.2, fill="#1a1206", op=0.35)
    s.circle(lx, ly, 4.2, fill=s.rad([(0, "#7a1d16"), (1, "#3a0c08")], cx=0.4, cy=0.35, r=0.8),
             stroke="#1a1206", sw=0.8)


# ------------------------------------------------------------------ the burst and the key's EQ
def burst_graph(s, x, y, w, h):
    """The reduction a 12-dB step earns, held 400 ms, then 20 dB under: run through this
    compressor as set (the one-pole detector, the feedback), the 63 % rings in and out."""
    paper(s, x, y, w, h)
    hd = 18
    gy0, gy1 = y + hd + 4, y + h - 16
    for k in range(0, 5):
        xx = x + w * k / 4
        s.line(xx, gy0, xx, gy1, GRID_HI if k % 2 == 0 else GRID, 0.7)
    for k in range(0, 3):
        yy = gy0 + (gy1 - gy0) * k / 2
        s.line(x, yy, x + w, yy, GRID, 0.7)
    ys = burst()
    ys = [g * BURST[2] / max(ys) for g in ys]   # the depth the engine measures
    n = len(ys)
    gmax = max(ys)
    span = 10.0
    data_open(s)
    pts = [(x + i * w / (n - 1), gy0 + g / span * (gy1 - gy0)) for i, g in enumerate(ys)]
    s.poly([(x, gy0)] + pts + [(x + w, gy0)], fill=GRC, op=0.18, closed=True)
    s.poly(pts, stroke=GRC, sw=1.8)
    data_close(s)
    # the 63 % points
    i_in = next(i for i, g in enumerate(ys) if g >= 0.632 * gmax)
    i_out = next(i for i, g in enumerate(ys) if i > n * 0.4 and g <= gmax * 0.368)
    t_in, t_out = BURST[0], BURST[1]
    for i in (i_in, i_out):
        s.circle(*pts[i], 3.6, fill=PAPER, stroke=GRC, sw=1.4)
    s.text(x + 8, y + 14, f"attack {t_in:.1f} ms · release {t_out:.0f} ms · {gmax:.1f} dB", 11, "#8e2620",
           SANS, 600)
    for k, lab in ((0, "0"), (2, "500"), (4, "1000 ms")):
        s.text(x + w * k / 4 + (4 if k == 0 else -4 if k == 4 else 0), y + h - 4, lab, 11, PAPER_DIM, MONO, 500,
               "start" if k == 0 else "end" if k == 4 else "middle")
    return t_in, t_out, gmax


def bell_db(f, f0, g, q):
    """A peaking band's magnitude (dB), the RBJ bell evaluated on the unit circle (approx.)."""
    x = math.log2(f / f0)
    bw = 1.0 / q
    return g / (1 + (x / (bw * 0.5)) ** 2)


def hp_db(f, fc, order=2):
    r = (f / fc) ** (2 * order)
    return 10 * math.log10(r / (1 + r))


def key_eq(s, x, y, w, h):
    """The key's EQ: what the detector hears (the key's spectrum, grey) and the EQ's curve;
    band 1 a low cut at 90 Hz, band 2 a bell at 2.5 kHz, +4 dB, Q 1.20 (selected)."""
    paper(s, x, y, w, h)
    fx = lambda f: x + (math.log10(f) - math.log10(20)) / 3 * w
    span = 18.0
    yc = y + h * 0.42
    gy = lambda d: yc - d / span * (h * 0.5)
    for f, lab in ((50, "50"), (100, "100"), (500, "500"), (1000, "1k"), (5000, "5k"), (10000, "10k")):
        s.line(fx(f), y + 1, fx(f), y + h - 14, GRID_HI if lab in ("100", "1k", "10k") else GRID, 0.7)
        s.text(fx(f), y + h - 3, lab, 11, PAPER_DIM, MONO, 500, "middle")
    s.line(x, yc, x + w, yc, GRID_HI, 0.8)
    data_open(s)
    spec = []
    for k in range(121):
        f = 20 * 10 ** (3 * k / 120)
        lvl = -6 - 9 * abs(math.log10(f / 120)) + 3 * math.sin(k * 1.7) - (8 if f < 45 else 0)
        spec.append((fx(f), y + h - 14 - max(0, (lvl + 40)) / 40 * (h * 0.55)))
    s.poly([(x, y + h - 14)] + spec + [(x + w, y + h - 14)], fill="#8c8270", op=0.28, closed=True)
    curve = [(fx(f), gy(hp_db(f, 90) + bell_db(f, 2500, 4.0, 1.2)))
             for f in (20 * 10 ** (3 * k / 160) for k in range(161))]
    cp = s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h - 14}"/>')
    s.open(clip=cp)
    s.poly(curve, stroke=TRACE, sw=2)
    s.close()
    data_close(s)
    for n, f, g, sel in ((1, 90, -3.0, False), (2, 2500, 4.0, True)):
        cx, cy = fx(f), gy(g)
        s.circle(cx, cy, 7 if sel else 6, fill=TRACE if sel else PAPER, stroke=TRACE, sw=1.6)
        s.text(cx, y + 13, str(n), 11.5, PAPER_INK, SANS, 600, "middle")
        s.line(cx, y + 16, cx, cy - 9, PAPER_DIM, 0.8, dash="2 2")


# ------------------------------------------------------------------ A «Papel y aguja»
STYLES = ["Clean", "Punch", "Opto", "Bus", "Vocal", "Mastering", "Smooth", "Pumping", "Classic"]
HX0, HX1, TX0, SIDE = 40, 856, 888, 180
PY0, PH = 84, 180


def unit1(s):
    """The chart recorder: the head row (history speed, bars, freeze, scale; what to hear),
    the paper, the bars."""
    unit_plate(s, 28, 46, 1204, 252)
    title(s, 40, 70, "History")
    push_keys(s, 138, 56, 190, 22, ["Fast", "Slow", "Whole take"], 0, size=11, lamps=False, gap=3)
    toggle_key(s, 334, 56, 98, 22, "Bars", True, 11)
    toggle_key(s, 438, 56, 96, 22, "Freeze", False, 11)
    caps(s, 588, 71, "Scale", 11, fill=DIM, anchor="end", track=0.08)
    menu(s, 594, 55, 72, 24, "48 dB")
    caps(s, 680, 71, "Hear", 11.5, track=0.1)
    push_keys(s, 720, 56, 364, 22, ["Output", "Wet", "Key", "Delta", "Compare"], 0, size=11,
              lamps=False, gap=3)
    xs, lv, gr, out = chart(s, HX0, HX1, TX0, SIDE, PY0, PH)
    # the transfer's readings in its empty corner (in low, out high: the curve never goes there)
    s.text(TX0 + 8, PY0 + 16, f"{RATIO:.1f}:1 · knee {KNEE:.1f} dB", 11.5, PAPER_INK, SANS, 600)
    s.text(TX0 + 8, PY0 + 31, f"feedback: really {REALLY:.1f}:1", 11, PAPER_DIM, SANS, 500)
    # under the paper: the bars from the transport, the curve's input axis, the threshold
    for k, b in ((2, "3"), (4, "4"), (6, "5")):
        s.text(HX0 + (HX1 - HX0) * k / 8 + 4, PY0 + PH - 5, b, 11, PAPER_DIM, MONO, 600)
    legend(s, HX0, PY0 + PH + 15)
    ty = ydb(THR_DB, PY0, PH)
    for db in (-36, -24, -12):
        s.text(TX0 + (db + SCALE_DB) / SCALE_DB * SIDE, PY0 + PH + 15, f"−{-db}", 11, DIM, MONO, 500, "middle")
    s.text(TX0 + SIDE, PY0 + PH + 15, "in →", 11, DIM, SANS, 500, "end")
    _ = ty
    # the bars on the same scale; values under them
    bx = 1112
    bars_meters(s, bx, PY0, PH, [(-2.0, -1.2), (gr[-1], 10.1), (-1.0, -0.4)])
    for i, v in enumerate(("−2.0", f"−{gr[-1]:.1f}", "−1.0")):
        s.text(bx + i * 40, PY0 + PH + 15, v, 11, INK, MONO, 500, "middle")
    return gr


def unit2(s, gr_now):
    """The FET face: Dynamics (Threshold the hero), the VU, Time beside its burst."""
    unit_plate(s, 28, 304, 1204, 212)
    for xx in (368, 692):
        s.line(xx, 318, xx, 502, RULE, 1)
    title(s, 40, 324, "Dynamics", 320)
    knob_cell(s, 100, 332, "Threshold", 0.675, "−26.0", "dB", r=42, ww=84, hero=True, default=0.775,
              labels=["−80", "", "", "", "", "", "", "", "", "", "0"])
    knob_cell(s, 198, 332, "Ratio", RSTOP(4), "4.0", ":1", r=26, ww=54, well_drop=6, default=RSTOP(4),
              stops=[RSTOP(x) for x in (1, 1.5, 2, 3, 4, 6, 8, 10, 20, 100)],
              labels=["1", "", "", "", "", "", "", "", "", "∞"])
    knob_cell(s, 268, 332, "Knee", 9 / 72, "9.0", "dB", r=21, ww=54, default=6 / 72)
    knob_cell(s, 332, 332, "Range", 1.0, "60", "dB", r=21, ww=52, default=1.0)
    caps(s, 266, 474, "Oversampling", 11, fill=DIM, anchor="middle", track=0.06)
    push_keys(s, 200, 482, 136, 22, ["1×", "2×", "4×"], 0, size=11.5, lamps=False, gap=3)
    # the VU between the sections
    vu(s, 386, 320, 292, 140, gr=gr_now, peak=10.1)
    caps(s, 384, 484, "GR", 11, fill=DIM, track=0.06)
    s.text(408, 484, f"now {gr_now:.1f} · 10 s avg 5.0 · peak 10.1 dB", 11.5, INK, SANS, 500)
    caps(s, 384, 502, "Crest", 11, fill=DIM, track=0.06)
    s.text(432, 502, "in → out 15.1 → 16.1 dB", 11.5, INK, SANS, 500)
    # time, beside the burst it shapes
    title(s, 704, 324, "Time", 520)
    burst_graph(s, 704, 334, 212, 168)
    knob_cell(s, 960, 332, "Attack", LOGT(6, 0.005, 250), "6.0", "ms", r=26, ww=64,
              default=LOGT(10, 0.005, 250), hue=HUE_T)
    knob_cell(s, 1040, 332, "Release", LOGT(140, 5, 5000), "140", "ms", r=26, ww=64,
              default=LOGT(120, 5, 5000), hue=HUE_T)
    knob_cell(s, 1120, 332, "Hold", 4 / 500, "4.0", "ms", r=21, ww=54, hue=HUE_T)
    knob_cell(s, 1184, 332, "Lookahead", 2 / 20, "2.0", "ms", r=21, ww=54, hue=HUE_T)
    toggle_key(s, 930, 470, 146, 24, "Auto release", False, 11)
    menu(s, 1084, 470, 138, 24, "Note")


def unit3(s):
    """Style and its engine; the key; output."""
    unit_plate(s, 28, 522, 1204, 230)
    for xx in (520, 884):
        s.line(xx, 536, xx, 738, RULE, 1)
    title(s, 40, 542, "Style", 468)
    push_keys(s, 40, 552, 468, 66, STYLES, 1, size=11.5, rows=3, gap=3, marks=(1,))
    lever_glyph(s, 46, 636, True)
    ex = 58 + caps_w("Engine", 11.5, 0.08)
    caps(s, 58, 641, "Engine", 11.5, fill=ACC_T, track=0.08, weight=600)
    s.text(ex + 8, 641, "· Custom (from Punch)", 12, ACC_T, SANS, 600)
    rx = ex + 8 + tw("· Custom (from Punch)", 12, SANS, 600) + 10
    s.line(rx, 637, 352, 637, RULE, 1)
    toggle_key(s, 362, 625, 146, 24, "Back to Punch", False, 11)
    for cx, lab, v, val, unit in ((76, "Detector", 0.0, "Peak", ""), (168, "Feedback", 0.4, "40", "%"),
                                  (262, "Program", 0.0, "×0.0", ""), (362, "Second stage", 0.35, "35", "%"),
                                  (466, "Release curve", 0.0, "Exp", "")):
        knob_cell(s, cx, 650, lab, v, val, unit, r=22, ww=52, lab_size=11, gap=6)
    # the key
    title(s, 532, 542, "Key", 206)
    toggle_key(s, 752, 530, 124, 22, "Key EQ", True, 11)
    caps(s, 532, 566, "Listens to", 11, fill=DIM, track=0.06)
    menu(s, 532, 574, 140, 24, "Its own input")
    knob_cell(s, 710, 550, "Level", 0.5, "+0.0", "dB", r=20, ww=54, bipolar=True)
    knob_cell(s, 772, 550, "HPF", 0.0, "Off", "", r=20, ww=46)
    knob_cell(s, 836, 550, "Link", 1.0, "100", "%", r=20, ww=54, default=1.0)
    key_eq(s, 532, 652, 340, 62)
    menu_dots(s, 852, 655)
    y = 722
    s.text(538, y + 16, "‹", 15, LABEL, SANS, 600, "middle")
    s.text(553, y + 16, "2", 12.5, INK, MONO, 600, "middle")
    s.text(568, y + 16, "›", 15, LABEL, SANS, 600, "middle")
    menu(s, 574, y, 82, 22, "Bell", 11.5)
    for x0, w0, v, u in ((659, 54, "2.5", "kHz"), (716, 50, "+4.0", "dB"), (769, 41, "1.20", "Q")):
        vwell(s, x0 + w0 / 2, y, w0, v, u, 12, 22)
    toggle_key(s, 813, y, 60, 22, "On", True, 11)
    # output
    title(s, 896, 542, "Output", 326)
    for cx, lab, v, val, unit, bip in ((928, "Make-up", 0.5, "+0.0", "dB", True), (990, "Dry", 0.0, "Off", "", False),
                                       (1052, "Mix", 0.5, "100", "%", False), (1122, "Input", 0.5, "+0.0", "dB", True),
                                       (1190, "Output", 0.5, "+0.0", "dB", True)):
        big = lab == "Make-up"
        knob_cell(s, cx, 550, lab, v, val, unit, r=23 if big else 20, ww=56, bipolar=bip, gap=6 if big else 12,
                  default=0.5 if lab == "Mix" else 0.0, hue=HUE_O)
    toggle_key(s, 896, 658, 112, 24, "Auto gain", True, 11)
    s.text(1016, 675, "+6.0 dB measured", 12, INK, SANS, 500)
    caps(s, 896, 702, "Loudness out", 11, fill=DIM, track=0.06)
    for i, (k, v) in enumerate((("M", "−15.7"), ("S", "−14.7"), ("I", "−15.2"))):
        s.text(896 + i * 64, 726, k, 11.5, OK if k == "S" else DIM, SANS, 600)
        s.text(910 + i * 64, 726, v, 12.5, OK if k == "S" else INK, MONO, 500)
    toggle_key(s, 1100, 708, 122, 24, "Reset I", False, 11)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, FACE[1], theme=theme)
    face(s, 0, TOP, W, BOT - TOP)
    ears(s, TOP, BOT)
    gr = unit1(s)
    unit2(s, gr[-1])
    unit3(s)
    return s


# ------------------------------------------------------------------ Spanish, measured
def spanish():
    """Every label of the A board in Spanish (crates/cantus-ui/locales, short forms where the
    locale has them), measured with the real fonts against its slot. Returns the failures."""
    out = []

    def pair(a, b, sp, size=11.5, track=0.06):
        need = (caps_w(a, size, track) + caps_w(b, size, track)) / 2 + 6
        out.append((f"{a} | {b}", need, sp))

    def key(txt, w, size=11, lever=True, caps_=True):
        need = (caps_w(txt, size, 0.06) if caps_ else tw(txt, size, SANS, 500)) + (32 if lever else 16)
        out.append((txt, need, w))

    pair("Ratio", "Trans.", 70); pair("Trans.", "Rango", 64)
    pair("Ataque", "Liberación", 80); pair("Liberación", "Retención", 80); pair("Retención", "Antic.", 64)
    for a, b, sp in (("Detector", "Realiment.", 92), ("Realiment.", "Programa", 94), ("Programa", "2.ª etapa", 100),
                     ("2.ª etapa", "Curva lib.", 104)):
        pair(a, b, sp, 11)
    pair("Nivel", "P. alto", 62); pair("P. alto", "Enlace", 64)
    pair("Comp.", "Seca", 62); pair("Seca", "Mezcla", 62); pair("Mezcla", "Entrada", 70); pair("Entrada", "Salida", 68)
    for st in ("Limpio", "Pegada", "Opto", "Bus", "Voz", "Masterización", "Suave", "Bombeo", "Clásico"):
        out.append((st, tw(st, 11.5, SANS, 600) + 26 + (11 if st == "Pegada" else 0), (468 - 8) / 3))
    for st in ("Rápido", "Lento", "Entera"):
        out.append((st, tw(st, 11, SANS, 500) + 10, (190 - 6) / 3))
    for st in ("Salida", "Húmeda", "Clave", "Delta", "Comparar"):
        out.append((st, tw(st, 11, SANS, 500) + 10, (364 - 12) / 5))
    key("Compases", 98); key("Congelar", 96); key("Liberación auto.", 146); key("Gan. auto.", 112)
    key("EQ de la clave", 124); key("Reiniciar Int", 122); key("Volver a Pegada", 146)
    out.append(("Motor · Propio (desde Pegada) + its rule", caps_w("Motor", 11.5, 0.08) + 8
                + tw("· Propio (desde Pegada)", 12, SANS, 600) + 10 + 24, 352 - 58))
    out.append(("Campana (the band's shape menu)", tw("Campana", 11.5, SANS, 500) + 31, 82))
    key("Act.", 60)
    out.append(("Sobremuestreo", caps_w("Sobremuestreo", 11, 0.06), 136))
    out.append(("realimentación: en realidad 2.6:1", tw("realimentación: en realidad 2.6:1", 11, SANS, 500), SIDE - 12))
    out.append(("ataque 4.9 ms · lib. 144 ms · 7.3 dB", tw("ataque 4.9 ms · lib. 144 ms · 7.3 dB", 11, SANS, 600), 212 - 12))
    out.append(("ahora 4.4 · 10 s media 5.0 · pico 10.1 dB", tw("ahora 4.4 · 10 s media 5.0 · pico 10.1 dB", 11.5, SANS, 500),
                684 - 408))
    out.append(("Escucha (menú) Su propia entrada", tw("Su propia entrada", 12, SANS, 500) + 30, 140))
    return out


# ------------------------------------------------------------------ B «Rack FET»
def option_b():
    """The classic FET face: the VU big in the middle between Input and Output, Threshold and
    the ratio keys under it, Attack and Release small; the paper folded to a strip."""
    use("slate")
    s = frame(UNIT, FACE[1])
    face(s, 0, TOP, W, BOT - TOP)
    ears(s, TOP, BOT)
    unit_plate(s, 28, 46, 1204, 440)
    badge(s, 52, 64, 190, 44)
    vu(s, 430, 76, 400, 190, gr=4.4, peak=10.1)
    knob_cell(s, 250, 120, "Input", 0.5, "+0.0", "dB", r=56, ww=84, bipolar=True, hero=True,
              labels=["−24", "", "", "", "", "", "", "", "", "", "+24"])
    knob_cell(s, 1010, 120, "Output", 0.5, "+0.0", "dB", r=56, ww=84, bipolar=True, hero=True,
              labels=["−24", "", "", "", "", "", "", "", "", "", "+24"])
    caps(s, 630, 312, "Ratio", 11.5, anchor="middle")
    push_keys(s, 430, 322, 400, 30, ["1.5", "2", "4", "8", "20", "∞"], 2, size=12.5, lamps=False, gap=4)
    caps(s, 630, 384, "Style", 11.5, anchor="middle")
    push_keys(s, 430, 394, 400, 52, STYLES, 1, size=11, rows=2, gap=4, lamps=False, marks=(1,))
    knob_cell(s, 1140, 300, "Release", LOGT(140, 5, 5000), "140", "ms", r=26, ww=64, default=LOGT(120, 5, 5000))
    knob_cell(s, 120, 300, "Threshold", 0.675, "−26.0", "dB", r=30, ww=72, default=0.775)
    knob_cell(s, 250, 300, "Attack", LOGT(6, 0.005, 250), "6.0", "ms", r=26, ww=64, default=LOGT(10, 0.005, 250))
    knob_cell(s, 1010, 300, "Make-up", 0.5, "+0.0", "dB", r=26, ww=64, bipolar=True)
    # the folded paper: the history as a strip
    unit_plate(s, 28, 494, 1204, 256)
    title(s, 40, 516, "History", 1180)
    chart(s, 40, 980, 1012, 200, 530, 200)
    return s


def pairs():
    """Every ink on its ground the A board uses (text 4.5:1, marks 3:1)."""
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim label on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("scale on plate", SCALE, PLATE, "text"), ("knob rim on plate", RIM, PLATE, "ui"),
        ("value arc on plate", ACC, PLATE, "ui"), ("lit word on key", ACC_T, KEY, "text"),
        ("word on key", LABEL, KEY, "text"), ("chosen word on key", INK, KEY_ON, "text"),
        ("chosen key's edge", ACC, KEY, "ui"),
        ("paper words", PAPER_INK, PAPER, "text"), ("paper scale", PAPER_DIM, PAPER, "text"),
        ("output trace on paper", TRACE, PAPER, "ui"), ("input trace on paper", TRACE_IN, PAPER, "decor"),
        ("reduction on paper", GRC, PAPER, "ui"), ("threshold on paper", THR, PAPER, "ui"),
        ("burst words on paper", "#8e2620", PAPER, "text"),
        ("VU ink on its face", VU_INK, VU_FACE[1], "text"), ("VU red on its face", VU_RED, VU_FACE[1], "text"),
        ("GR bar on its ground", BAR_GR, BAR_BG, "ui"), ("IN bar on its ground", BAR_IN, BAR_BG, "ui"),
        ("title tab on plate", ACC, PLATE, "ui"), ("rule on plate", RULE, PLATE, "decor"),
        ("time arc on plate", HUE_T, PLATE, "ui"), ("output arc on plate", HUE_O, PLATE, "ui"),
        ("S loudness on plate", OK, PLATE, "text"), ("S tick on the meter well", OK_TICK, BAR_BG, "ui"),
        ("default notch on plate", INK, PLATE, "ui"), ("ENGINE (lit) on plate", ACC_T, PLATE, "text"),
        ("threshold tick on paper", THR, PAPER, "ui"), ("threshold value on paper", PAPER_DIM, PAPER, "text"),
    ]


TEXT = dict(
    hoy_es="Mucho carácter pero muy densa: nueve tarjetas (estilo, motor, historial, transferencia, reducción, "
           "medidores, dinámica, tiempo, salida, clave, EQ de la clave, respuesta a una ráfaga), una veintena de "
           "perillas pequeñas iguales, el historial y la curva separados aunque cuentan lo mismo, y el VU "
           "arrinconado en una tarjeta pequeña.",
    piel_es="Se conserva: un rack FET de los 70 en aluminio anodizado negro, orejas de rack y tornillos, el VU "
            "ámbar retroiluminado que lee la reducción, el historial y la curva sobre papel milimetrado crema, "
            "perillas negras con faldón, palancas de murciélago y mayúsculas anchas.",
    A_es="Tres unidades de rack. Arriba, el registrador: una sola tira de papel donde el historial desemboca en la "
         "curva de transferencia con la MISMA escala de dB — la salida en el borde derecho del historial toca la "
         "curva a su altura, y el umbral es una sola línea discontinua que cruza las dos —; al final, las barras "
         "ENT / RG / SAL en esa misma escala, y en la cabecera qué se oye. En medio, la cara FET: Umbral (el "
         "protagonista) con Ratio, Transición y Rango; el VU ámbar grande leyendo la reducción; y Tiempo junto a su "
         "propio papel (la respuesta a una ráfaga), para ver lo que hacen Ataque y Liberación. Abajo: el Estilo con "
         "sus nueve teclas y su motor (cinco perillas), la Clave con su EQ en un papel pequeño y los números de la "
         "banda, y la Salida con la sonoridad. Están todos los controles de hoy.",
    B_es="La cara clásica de un FET: el VU grande en el centro entre Entrada y Salida, el ratio como un banco de "
         "teclas, los estilos debajo, Ataque y Liberación pequeños; el papel plegado a una tira abajo.",
    why_es="A cuenta en un solo dibujo lo que hoy se reparte en tres tarjetas (el nivel en el tiempo, la curva y "
           "la reducción), pone cada perilla junto a lo que mueve y no pierde nada; B es muy reconocible pero "
           "esconde el motor, la clave y la salida, y obliga a leer la compresión solo en una aguja.",
    fault_en="strong character but very dense: twelve cards, some twenty equal small knobs, the history and the "
             "curve apart though they tell one story, the VU cornered in a small card",
    A_en="«Paper and needle»: three rack units — the chart recorder (one strip of paper where the history runs "
         "into the transfer on the same dB scale: the output at the history's edge meets the curve at its height, "
         "the threshold one dashed line across both; IN / GR / OUT bars on that scale; Hear on the head row); the "
         "FET face (Threshold the hero with Ratio, Knee, Range and oversampling; the backlit amber VU big; Time "
         "beside its own paper, the response to a burst); and Style with its engine, the Key with its EQ and the "
         "band's numbers, Output with the loudness — every control of today's face",
    B_en="«FET rack»: the classic face — the VU big between Input and Output, the ratio as a bank of keys, the "
         "styles under it, Attack and Release small; the paper folded to a strip",
    why_en="A draws in one picture what today spreads over three cards and sets each knob beside what it moves, "
           "losing nothing; B is recognisable but hides the engine, the key and the output and reads compression "
           "from a needle only",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 3), score=8.0,
         changed=["First board: the chart recorder (the history running into the transfer on one paper), the FET "
                  "face (Threshold, the VU, Time beside its burst), Style and its engine, the Key with its EQ, "
                  "Output"],
         still=["Hear's keys ran into the meters' names", "the engine's long names collided",
                "the style's sentence restated the engine's five knobs", "Remove missing from the band row",
                "a caption under the paper collided with a bar number"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["Hear moved to the head row beside the history's own keys; the IN / GR / OUT bars 40 px apart "
                  "with their names over them and their values under them, on the paper's dB scale",
                  "the style's sentence dropped (it restated the engine's five knobs); the engine's state "
                  "(«Custom (from Punch)») and Back to Punch beside the style keys",
                  "a legend under the paper (output, input, reduction, threshold) instead of a caption; the bar "
                  "numbers moved onto the paper's empty foot",
                  "the key EQ band row complete: ‹ 2 ›, shape, Freq, Gain, Q, On, Remove (✕)",
                  "measure2: the band numbers 1 and 2 lay on the curve — now at the paper's top with a leader to "
                  "their dots; knobs grown: engine 36 → 44 px, key 36 → 40, output 38 → 40 (Make-up 46), Knee "
                  "and Range 38 → 42, Hold and Lookahead 38 → 42; the VU 6 px right so Range's scale clears the rule"],
         still=["Spanish not measured yet", "the key EQ's ⋯ menu missing", "Night is Slate a step darker"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Spanish measured with the real fonts against every slot (comprimo.spanish()): Liberación | "
                  "Retención needed 80 px — Time's knobs 80 apart; «Masterización» needed 101 — the style keys "
                  "312 px wide; «Compases», «Liberación auto.», «Reiniciar Int» — their keys 98, 146, 122 px; every "
                  "one of 44 labels now fits",
                  "the burst paper 212 px so Lookahead's word ends 13 px inside the plate",
                  "inventory checked against today's face (every control found, see What is left): the key EQ's "
                  "⋯ menu added in the paper's free corner",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs Threshold 84, Ratio "
                  "52, Attack and Release 52, Make-up 46, the rest 40–44; densest 200 × 200 the Key section (32 "
                  "against a median of 10): what the detector hears, every control of today's Key and Key EQ — "
                  "earned"],
         still=["Night still reads as Slate a step darker"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine) — the 10 held only after Night got its own: the anodised face nearly black "
                  "(#0c0d10 → #060708), the VU's backlight spilling amber on the face round its bezel, the chosen "
                  "style's jewel glowing wider, the papers a warmer, dimmer cream (#d8caa8) as if lit by the VU",
                  "words checked: «measured» after the auto gain's +6.0 dB says why it is a reading, not a "
                  "setting; «in →» names the curve's axis; nothing restates a knob",
                  "measure2 and the contrast pairs re-run in Slate, Paper and Night"],
         still=["nothing on the board I would change; for the code: the transfer's «feedback: really» prints the "
                "unit's own figure (today's shot 2.6:1; the board computes 2.4:1 from the law over +12 … +18 dB), "
                "the bar numbers come from the transport (Bars on), the history's speed keys use the locale's "
                "short «Entera» in Spanish"]),
    dict(n=5, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) — the 10 withdrawn"],
         still=["Threshold showed two pointers at different angles: the skirt's white index at the value "
                "(about −43°) and an amber dot on the cap about 20° off it",
                "the five engine knobs sat under STYLE with no name of their own; «ENGINE» floated top right "
                "beside the style keys",
                "Output: Make-up's well sat about 10 px under the Dry / Mix / Input / Output wells (its knob is "
                "bigger)",
                "Ratio's «1» scale label nearly touched its 4.0:1 well at 2×"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["one pointer on Threshold: the amber dot gone; the skirt's index carried in across the cap on "
                  "the same ray (0.30 R → R), so the hero reads by size and its wider arc, not by a second mark",
                  "the engine its own group: a printed sub-heading «ENGINE · Custom (from Punch)» with its rule "
                  "over the five knobs, Back to Punch at the rule's end; the style keys take the column's full "
                  "width (312 → 468 px, rows 25 → 20 px) to make the room",
                  "Output's five wells on one baseline (y 630): Make-up's knob sits 6 px higher than the four "
                  "smaller ones instead of its well sitting lower; Auto gain 4 px down to keep its gap",
                  "Ratio's well narrower (60 → 54 px) and 6 px lower; Oversampling 6 px down with it — the «1» "
                  "now 12 px clear of the well",
                  "Spanish re-measured: «MOTOR · Propio (desde Pegada)» and its rule fit the 312 px row; the "
                  "style keys' words fit their wider keys; every label fits",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–84 px; densest "
                  "200 × 200 the Key section (33 against a median of 9) — earned; contrast pairs re-run"],
         still=["nothing on the board I would change; for the code: «feedback: really» prints the unit's own "
                "figure (today's shot 2.6:1; the board computes 2.4:1 from the law over +12 … +18 dB), the bar "
                "numbers come from the transport, the history's speed keys use the short «Entera»"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the coordinator's look (2026-12-21): the edited style marked as the kit marks an edited preset (kit/shell.rs) — «Punch» in italic with a gold dot after it, not a bare asterisk (Spanish «Pegada» + dot measured: fits); measure2 re-run in Slate, Paper and Night: covered none, smallest text 11 px, knobs 40–84 px"],
         still=["nothing on the board I would change; for the code: «feedback: really» prints the unit's own figure (today's shot 2.6:1; the board computes 2.4:1 from the law over +12 … +18 dB), the bar numbers come from the transport, the history's speed keys use the short «Entera»"]),
    dict(n=8, lenses=(5, 5, 3, 4, 5), score=8.8,
         changed=["Review (the coordinator, 2026-12-21): A against today's 200 % shot, control by control and mark "
                  "by mark — the 10 withdrawn"],
         still=["value arcs from the minimum, not the default: Range (60 dB is its default) and Link (100 %) drew "
                "full arcs, Mix (100 % of 0–200 %) half of one, Knee from 0 not from 6 dB, Threshold from −80 not "
                "from −18",
                "no default notches (the kit's tick at a default that is not an end)",
                "wrong turns: Attack 0.38 and Release 0.42 of travel where the log ranges put 6 ms at 0.655 and "
                "140 ms at 0.482",
                "every knob amber: today's knobs go by section (Settings ▸ Comprimo's knobs, the owner's default, "
                "r45) — Time sea-green, Output blue",
                "Ratio's ticks evenly spaced, not its click stops (1.5 2 3 4 6 8 10 20 ∞)",
                "the engine's switch (custom: on) not drawn; the band's On a push key, not the bat switch",
                "lost readings: the VU's peak lamp, OUT's short-term loudness tick in the ok green (and S in it), "
                "GR's hold in red, the threshold's value on its line, its tick on the transfer's input axis",
                "the burst's and the transfer's figures from my law, not the engine's (today 4.9 / 144 ms / 7.3 dB, "
                "really 2.6:1)"]),
    dict(n=9, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every turn and default from cantus-core/src/fx/compressor.rs: Threshold −26 of −80…0 (default "
                  "−18), Ratio log 1…100 at 4 (= default), Knee 9 of 0…72 (6), Range 60 (= default), Attack log "
                  "0.005…250 ms at 6 (10), Release log 5…5000 at 140 (120), Hold 4 of 0…500, Lookahead 2 of 0…20, "
                  "Make-up / Input / Output / Level at 0 of ±, Mix 100 % of 0…200 (= default), Dry Off, Link 100 % "
                  "(= default), the engine's Feedback 40 % and Second stage 35 % from 0",
                  "arcs only away from the default; the kit's notch at every default that is not an end, over the "
                  "arc so it always shows",
                  "knobs by section as today: Dynamics and the engine amber, Time sea-green (#41c8a9; Paper "
                  "#1f8a70), Output blue (#71aef3; Paper #2f6fc0) — all ≥ 3:1 on the plate",
                  "Ratio's ticks at its click stops, «1» and «∞» at the ends",
                  "the engine's bat lever lit on its sub-heading (custom on), «ENGINE» lit; the band's On a bat "
                  "switch lit; the band row re-spaced so «Campana» and «Act.» fit (Remove goes in the band's ⋯ "
                  "menu)",
                  "the VU's peak lamp (dark: no over now); OUT's short-term loudness tick in the ok green and S "
                  "printed in it (Paper's text green #16663a, the tick #5fc98a on the dark well); GR's hold red",
                  "the threshold's value «−26.0 dB» under its line at the history's right end; its tick on the "
                  "transfer's input axis",
                  "the readings the engine printed today: «feedback: really 2.6:1»; the burst «attack 4.9 ms · "
                  "release 144 ms · 7.3 dB», its curve scaled to that depth",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–84 px; densest "
                  "200 × 200 the Key section (32 against a median of 9.5) — earned; contrast 96 pairs, none under; "
                  "Spanish all fit"],
         still=["kept on purpose: today's history readout «GR 4.0 dB · max 10.1 dB» lives under the VU («now 4.4 · "
                "10 s avg 5.0 · peak 10.1 dB»), the reading the needle shows; the board's moment is one instant, "
                "so GR reads 4.4 on the VU, the bar and the line (today's shot mixes 4.0 and 8.5)",
                "kept on purpose: today's style line («Custom (from Punch) · peak detector · 40 % feedback · …») "
                "restates the five engine knobs under it; the sub-heading keeps «Custom (from Punch)»",
                "kept on purpose: «Remove» in the band's ⋯ menu — the row has no room for it beside «Act.»",
                "the transfer's bold curve is drawn from the law (2.4:1 over +12…+18 dB) under the engine's "
                "printed 2.6:1; in code both come from the engine"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (28, 46, 640, 300), "Slate: el historial y su escala"),
                     ("slate", (640, 46, 1232, 300), "Slate: la curva y las barras en la misma escala"),
                     ("paper", (28, 304, 700, 516), "Paper: Umbral y el VU"),
                     ("night", (520, 522, 1232, 752), "Night: la clave y la salida")],
                    note="Misma ventana (1260 × 780) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
