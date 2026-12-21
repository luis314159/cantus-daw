"""Multiplex (multiband dynamics, 1040 × 640) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/dynamics.rs MULTIPLEX): smoked violet glass (Material::Glass), the bands
glowing violet and cyan and the hues between on phosphor (Display::Phosphor; the bands' hues are
the face's FACE_STEPS: violet, cyan, blue, pink …), value rings (KnobShape::Arc), pills
(SwitchShape::Pill), engraved condensed capitals (Plate::Engraved), rules between the cards.

A «Cortinas» (pick): one glass, the spectrum in columns — each band a column of glass between its
    crossovers — in two regions with one scale each. On top the gain lane (dB, its scale at the
    right): a rail at 0 dB, what a band takes away hangs from it like a curtain, what it adds rises
    above; the curtain's hem is the device's real response (the bands' gains through the crossover
    slopes, Σ wᵢ·gᵢ). A dark separator, then the level region (dBFS, its scale at the left): the
    spectrum, each column's thresholds (solid above, dashed below) and the band's level now. The
    crossovers are the handles on the axis; a header row names each band and its gain now. Under
    the glass the selected band in one engraved card: who it is (on, solo, mute, place, key), its
    transfer, ABOVE (Threshold and Ratio the heroes, its Range beside them) behind a rule, then
    BELOW, KEY and RESPONSE in two calm rows of rings.
B «Consola»: four console strips, one per band, each with its own transfer, a reduction meter and
    its rings; a slim spectrum strip with the crossovers over them.

The state drawn is today's demo (views/fx/multiband.rs demo_setup): four bands from 20 / 150 /
2 600 / 9 000 Hz; band 1 −24 dB 3:1 range 9; band 2 −22 dB 2:1 range 6 gain +1.5; band 3 (picked)
−34 dB 4:1 range 10, below −60 dB 1:1, knee 6, attack 1 ms, release 70 ms, lookahead 2 ms, free
key 4.5–12 kHz; band 4 below −46 dB 2.5:1 range 8, side only. Dynamic mode, 24 dB/oct, Output.
Gains now from the law gain_db (dsp/multiplex.rs) at the bands' levels: −4.7, −3.6, −1.4, +8.0.
"""
import colorsys
import math

from common4 import frame, standard_sheets, data_open, data_close, tw
import common4 as _c4
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well  # noqa: F401

UNIT = "multiplex"
NAME_ES = "Multiplex (dinámica multibanda)"
DIRS = {"A": "«Cortinas»", "B": "«Consola»"}
PICK = "A"
W, H = 1040, 640


def save(s, unit, tag, tries=3):
    """common4.save, tried again when Edge fails under load."""
    for k in range(tries):
        try:
            return _c4.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


def hsl(h, s_, l_):
    r, g, b = colorsys.hls_to_rgb((h % 360) / 360, l_, s_)
    return "#%02x%02x%02x" % (round(r * 255), round(g * 255), round(b * 255))


# The bands' hues: FACE_STEPS along the face's violet (276°) and cyan (186°).
STEPS = [0.0, 1.0, 0.5, -0.55]
HUES = [(276 + (-90) * k) % 360 for k in STEPS]
BAND_GLASS = [hsl(h, 0.80, 0.79) for h in HUES]      # on the phosphor (dark in every theme)

# The glass stays dark in every theme (Display::Phosphor).
GLASS = "#120b1b"
GLASS_HI = "#1c1329"
GRID = "#2a2139"
GRID_HI = "#3b2f50"
PH_INK = "#ece6f6"
PH_DIM = "#b3a8c8"
SPEC_IN = "#7d7194"
SPEC_OUT = "#e9e2f5"
RAIL = "#cfc4e4"

THEMES = {
    "slate": dict(GLOW=0, DECK=("#2b2340", "#221b33"), CARD="#30283f", CARD_EDGE="#120d1a", INK="#f3eff9",
                  LABEL="#e2dcee", DIM="#b2a9c6", WELL="#120c1a", WELL_EDGE="#000000", TRACK="#51466a",
                  DISC="#1d1729", RIM="#a497bd", SEG="#1d1729", SEG_ON="#d9c6f5", SEG_ON_INK="#1a1027", POINTER="#f3eff9",
                  SEG_INK="#d7d0e6", RULE="#4d4264", SHADE=0.45, LAMP_OFF="#4a4060",
                  BAND_DECK=[hsl(h, 0.80, 0.79) for h in HUES], GLASS_EDGE="#4b3e66",
                  GROUPS=dict(above="#ed809f", below="#5cc6b4", response="#849ef6", key="#bd8aef"), NOTCH="#8e84a6"),
    "paper": dict(GLOW=0, DECK=("#eee9f4", "#e3dced"), CARD="#f8f5fb", CARD_EDGE="#b6abc8", INK="#1c1329",
                  LABEL="#2c2240", DIM="#5d536f", WELL="#ffffff", WELL_EDGE="#a99ebd", TRACK="#cfc6dc",
                  DISC="#ece7f2", RIM="#4b4160", SEG="#e9e3f0", SEG_ON="#5b2f99", SEG_ON_INK="#ffffff", POINTER="#1c1329",
                  SEG_INK="#2c2240", RULE="#cdc4da", SHADE=0.12, LAMP_OFF="#c6bdd3",
                  BAND_DECK=["#7a35c0", "#0f7480", "#3d55c4", "#b0287a"], GLASS_EDGE="#6e5f88",
                  GROUPS=dict(above="#b2335e", below="#137565", response="#3a55c0", key="#7a3cb8"), NOTCH="#857b98"),
    "night": dict(GLOW=2.6, DECK=("#110c1c", "#0a0712"), CARD="#171124", CARD_EDGE="#000000", INK="#f1ecf8",
                  LABEL="#ddd5ea", DIM="#aba1c0", WELL="#0b0712", WELL_EDGE="#000000",
                  TRACK="#41375a", DISC="#100c1a", RIM="#9688b2", SEG="#0f0b18", SEG_ON="#cdb7ef", POINTER="#f1ecf8",
                  SEG_ON_INK="#1a1027", SEG_INK="#d1c9e1", RULE="#352b4b", SHADE=0.6, LAMP_OFF="#3d3452",
                  BAND_DECK=[hsl(h, 0.80, 0.79) for h in HUES], GLASS_EDGE="#2f2545",
                  GROUPS=dict(above="#ed809f", below="#5cc6b4", response="#849ef6", key="#bd8aef"), NOTCH="#7d7398"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ the unit's state and its law
# from (Hz), thr, ratio, range, thr_lo, ratio_lo, range_lo, knee, gain, place (0 st, 1 mid, 2 side)
BANDS = [
    dict(n=1, lo=20.0, thr=-24, ratio=3.0, rng=9, thr_lo=-60, ratio_lo=1.0, rng_lo=12, knee=6, gain=0.0, place=0,
         att=12, rel=140, la=0, level=-16.95),
    dict(n=2, lo=150.0, thr=-22, ratio=2.0, rng=6, thr_lo=-60, ratio_lo=1.0, rng_lo=12, knee=6, gain=1.5, place=0,
         att=20, rel=200, la=0, level=-14.8),
    dict(n=3, lo=2600.0, thr=-34, ratio=4.0, rng=10, thr_lo=-60, ratio_lo=1.0, rng_lo=12, knee=6, gain=0.0, place=0,
         att=1, rel=70, la=2, level=-32.27, key=(4500, 12000)),
    dict(n=4, lo=9000.0, thr=-24, ratio=1.0, rng=12, thr_lo=-46, ratio_lo=2.5, rng_lo=8, knee=6, gain=0.0, place=2,
         att=10, rel=150, la=0, level=-62.0),
]
SEL = 2
SLOPE = 24
XO = [b["lo"] for b in BANDS[1:]]  # the crossovers


def soft(over, knee):
    if knee <= 0:
        return max(over, 0.0)
    if over <= -knee / 2:
        return 0.0
    if over >= knee / 2:
        return over
    return (over + knee / 2) ** 2 / (2 * knee)


def gain_db(level, b):
    """dsp/multiplex.rs gain_db: the upper section plus the lower one, each within its range."""
    g = 0.0
    if b["ratio"] != 1.0 and b["rng"] > 0:
        g += max(-b["rng"], min(b["rng"], (1 / b["ratio"] - 1) * soft(level - b["thr"], b["knee"])))
    if b["ratio_lo"] != 1.0 and b["rng_lo"] > 0:
        g += max(-b["rng_lo"], min(b["rng_lo"], (1 - 1 / b["ratio_lo"]) * soft(b["thr_lo"] - level, b["knee"])))
    return g


GR = [gain_db(b["level"], b) for b in BANDS]  # −4.7, −3.6, −1.4, +8.0
# the deepest each band went in the last two seconds (its gain and own gain): the hold line
HOLD = [-5.3, -4.4, -9.6, 8.0]     # today's ghost in the demo (read off the 200 % shot; band 4 its side)
LEVEL_LO = -60.0                    # under it a band's level bar is empty (today's LEVEL_LO)


def reach(b):
    """How far a band can cut and boost (views/fx/multiband.rs reach): its range lens."""
    cut = boost = 0.0
    if b["ratio"] > 1.0:
        cut += b["rng"]
    elif b["ratio"] < 1.0:
        boost += b["rng"]
    if b["ratio_lo"] > 1.0:
        boost += b["rng_lo"]
    elif b["ratio_lo"] < 1.0:
        cut += b["rng_lo"]
    return cut, boost


def upper_on(b):
    return b["ratio"] != 1.0 and b["rng"] > 0


def lower_on(b):
    return b["ratio_lo"] != 1.0 and b["rng_lo"] > 0
ES = False                                     # the boards' words in Spanish (a check of fit)


def T(en, es):
    return es if ES else en


def weights(f, slope=SLOPE):
    """Each band's share at f through Linkwitz–Riley crossovers (the magnitudes of the split:
    |LP| = 1/(1+(f/fc)^n), |HP| = (f/fc)^n/(1+(f/fc)^n), n = slope/6, which sum to one)."""
    n = slope / 6.0
    w = []
    for i in range(len(BANDS)):
        v = 1.0
        if i > 0:
            r = (f / XO[i - 1]) ** n
            v *= r / (1 + r)
        if i < len(XO):
            r = (f / XO[i]) ** n
            v *= 1 / (1 + r)
        w.append(v)
    t = sum(w)
    return [x / t for x in w]


def response(f, part="mid"):
    """The device's gain at f, dB: Σ wᵢ·gᵢ in amplitude; a side-only band moves only the side
    part, a mid-only one only the mid (dsp response_part_db)."""
    acc = 0.0
    for wi, b, g in zip(weights(f), BANDS, GR):
        on = b["place"] == 0 or (b["place"] == 1 and part == "mid") or (b["place"] == 2 and part == "side")
        acc += wi * 10 ** (((g + b["gain"]) if on else 0.0) / 20)
    return 20 * math.log10(acc)


SPEC_PTS = [(20, -62), (35, -34), (50, -19), (70, -17), (95, -24), (125, -45), (150, -56), (180, -40),
            (230, -25), (300, -22), (380, -24), (440, -21), (520, -27), (700, -30), (1000, -34), (1600, -38),
            (2600, -41), (4000, -42), (6000, -43), (9000, -46), (13000, -50), (17000, -58), (20000, -66)]


def spectrum_in(f):
    """The demo mix's long-term spectrum, dBFS (today's shot's shape): the kick and bass under
    150 Hz, the chord's body to 600 Hz, then hats and a sibilant hiss falling into the air; a
    small deterministic ripple, as a 1/6-octave analyser shows."""
    lf = math.log10(f)
    pts = [(math.log10(a), b) for a, b in SPEC_PTS]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= lf <= x1:
            u = (lf - x0) / (x1 - x0)
            u = u * u * (3 - 2 * u)
            v = y0 + (y1 - y0) * u
            break
    else:
        v = pts[-1][1]
    rip = min(1.0, max(0.0, (lf - 2.3) / 0.6))
    return v + rip * (1.3 * math.sin(lf * 41.0) + 0.8 * math.sin(lf * 97.0 + 1.0))


# ------------------------------------------------------------------ geometry of A
GX0, GX1, GY0, GY1 = 56, 916, 102, 338          # the glass
# two regions, one scale each: the gain lane on top (the curtains, dB, its scale at the right),
# a dark separator, then the level region (spectrum, thresholds, levels, dBFS, its scale at the left)
GPX = 4.0                                        # the gain lane: 4 px a dB, +9 … −13.5 dB
RAILY = GY0 + 6 + 9 * GPX                        # its rail: 0 dB of gain
GL1 = GY0 + 96                                   # the gain lane's floor
LY0 = GL1 + 4                                    # the level region's top
LV0 = LY0 + 4                                    # 0 dBFS
PXDB = (GY1 - 4 - LV0) / 66.0                    # the level scale (dBFS), left
F0, F1 = 20.0, 20000.0


def fx(f, x0=GX0, x1=GX1):
    return x0 + (x1 - x0) * math.log10(f / F0) / math.log10(F1 / F0)


def ylev(db):
    return LV0 - db * PXDB


def ygain(db):
    return RAILY - db * GPX


def col_span(i, x0=GX0, x1=GX1):
    lo = x0 if i == 0 else fx(XO[i - 1], x0, x1)
    hi = x1 if i == len(BANDS) - 1 else fx(XO[i], x0, x1)
    return lo, hi


# ------------------------------------------------------------------ parts (each a kit painter)
def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.10, weight=600, family=COND):
    """Engraved condensed capitals (Plate::Engraved, the skin's lettering)."""
    s.text(x, y, text, size, fill or LABEL, family, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.10, weight=600):
    return tw(text.upper(), size, COND, weight, track)


def deck(s):
    """Smoked violet glass (Material::Glass): a deep ground, one long diagonal sheen."""
    s.rect(0, 38, W, H - 62, fill=s.lin([(0, DECK[0]), (1, DECK[1])]))
    sheen = s.lin([(0, "#ffffff", 0.045 if THEME != "paper" else 0.35), (1, "#ffffff", 0)], x2=1, y2=0.4)
    s.rect(0, 38, W * 0.55, H - 62, fill=sheen)


def card(s, x, y, w, h, r=7):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(CARD, "#ffffff", 0.04)), (1, mix(CARD, "#000000", 0.06))]),
           stroke=CARD_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.8)


def group(s, x, y, w, text, col=None, tcol=None):
    """A group's engraved name and the rule that runs to the group's end (ornaments.rules)."""
    caps(s, x, y, text, 11.5, tcol or DIM)
    tx = x + caps_w(text) + 8
    s.line(tx, y - 4, x + w, y - 4, col or RULE, 1, op=0.9)


def ring(s, cx, cy, R, v, col, default=0.0, sw=3.4):
    """A value ring (KnobShape::Arc): the 270° track, the value from its default in the band's
    colour, a dark disc with a lit rim (it stands ≥ 3:1 off the card) and a pointer."""
    s.path(arc(cx, cy, R, ang(0), ang(1)), stroke=TRACK, sw=sw, extra=' stroke-linecap="round"')
    # the default's notch, just outside the track (today's: where a double-click returns it)
    nx0, ny0 = pt(cx, cy, R + sw / 2 + 1.5, ang(default))
    nx1, ny1 = pt(cx, cy, R + sw / 2 + 5.5, ang(default))
    s.line(nx0, ny0, nx1, ny1, NOTCH, 1.6)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, default)), ang(max(v, default))), stroke=col, sw=sw,
               extra=' stroke-linecap="round"')
    r = R - 5.5
    s.circle(cx, cy + 1, r, fill="#000", op=0.5, filt=s.shadow(1.6, 1.8, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(DISC, "#ffffff", 0.10)), (1, mix(DISC, "#000000", 0.25))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.62, fill=s.lin([(0, mix(DISC, "#ffffff", 0.07)), (1, DISC)]))
    x0, y0 = pt(cx, cy, r * 0.30, ang(v))
    x1, y1 = pt(cx, cy, r * 0.84, ang(v))
    s.line(x0, y0, x1, y1, POINTER, max(2.0, r * 0.1))


def value(s, cx, y, val, unit, size=12, ink=None):
    """A value with its unit dimmed, centred (mono values, the unit in the sans)."""
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, DIM, SANS, 500)


def vwell(s, cx, y, w, val, unit, h=22, size=13):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    value(s, cx, y + h / 2 + 4.6, val, unit, size)


def cell(s, cx, top, label, v, val, unit, col, R=25, default=0.0):
    """A small ring's cell: the name, the ring, the value under it."""
    s.text(cx, top, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 32
    ring(s, cx, cy, R, v, col, default)
    value(s, cx, cy + R + 15, val, unit)


def seg(s, x, y, w, h, labels, chosen, size=11.5):
    """Pills side by side (SwitchShape::Pill): a trough, the chosen one lit."""
    s.rect(x, y, w, h, h / 2, fill=SEG, stroke=CARD_EDGE, sw=0.8)
    cw = w / len(labels)
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, (h - 4) / 2, fill=SEG_ON)
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, SEG_ON_INK, SANS, 600, "middle")
        else:
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, SEG_INK, SANS, 500, "middle")


def toggle(s, x, cy, on, col, w=20, h=11):
    """Today's switch: a track with a thumb, lit in the colour and to the right when on."""
    s.rect(x, cy - h / 2, w, h, h / 2, fill=col if on else WELL, stroke=CARD_EDGE if on else RIM, sw=0.9)
    tx = x + w - h / 2 if on else x + h / 2
    s.circle(tx, cy, h / 2 - 1.8, fill=SEG_ON_INK if on else RIM)


def pill(s, x, y, w, h, label, on, col, size=11.5):
    """A button with today's switch in it, then its word."""
    s.rect(x, y, w, h, h / 2 if h < 24 else 5, fill=SEG, stroke=CARD_EDGE, sw=0.8)
    toggle(s, x + 7, y + h / 2, on, col)
    s.text(x + 31, y + h / 2 + size * 0.36, label, size, SEG_INK, SANS, 600, track=0.04)


def pill_w(label, size=11.5):
    return 31 + tw(label, size, SANS, 600, 0.04) + 7


def menu(s, x, y, w, h, label):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 10, y + h / 2 + 4.3, label, 12, INK, SANS, 500)
    cx, cy = x + w - 13, y + h / 2
    s.poly([(cx - 4.5, cy - 2), (cx, cy + 3), (cx + 4.5, cy - 2)], stroke=DIM, sw=1.5)


def badge(s, cx, cy, n, col, sel):
    """A band's number in a disc of its colour (filled when it is the band picked)."""
    s.circle(cx, cy, 9, fill=col if sel else GLASS, stroke=col, sw=1.6)
    s.text(cx, cy + 4.2, str(n), 11.5, GLASS if sel else col, SANS, 700, "middle")


def fmt_hz(f):
    return f"{f / 1000:.1f} kHz" if f >= 1000 else f"{f:.0f} Hz"


def fmt_db(v, plus=True):
    sgn = "+" if v > 0.05 and plus else ("−" if v < -0.05 else "")
    return f"{sgn}{abs(v):.1f}"


# ------------------------------------------------------------------ A: the glass of columns
def glass_a(s):
    sel = SEL
    s.rect(GX0 - 2, GY0 - 2, GX1 - GX0 + 4, GY1 - GY0 + 4, 5, fill=GLASS_EDGE)
    s.rect(GX0, GY0, GX1 - GX0, GY1 - GY0, 4, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    clip = s.clip(f'<rect x="{GX0}" y="{GY0}" width="{GX1 - GX0}" height="{GY1 - GY0}" rx="4"/>')
    s.open(clip=clip)
    # each band a column of glass, tinted by its hue from the rail down (the picked one brighter)
    for i, b in enumerate(BANDS):
        x0, x1 = col_span(i)
        col = BAND_GLASS[i]
        s.rect(x0, GY0, x1 - x0, GY1 - GY0, fill=s.lin([(0, col, 0.16 if i == sel else 0.07), (0.5, col, 0.04),
                                                          (1, col, 0.10 if i == sel else 0.03)]))
    # the grid: 12 dB rows in the level region, 6 dB rows in the gain lane, decades (and 2, 5) across
    for db in range(-60, 1, 12):
        s.line(GX0, ylev(db), GX1, ylev(db), GRID if db else GRID_HI, 1)
    for g in (6, -6, -12):
        s.line(GX0, ygain(g), GX1, ygain(g), GRID, 1, op=0.8)
    for dec in (20, 50, 100, 200, 500, 1000, 2000, 5000, 10000):
        s.line(fx(dec), GY0, fx(dec), GY1, GRID if str(dec)[0] != "1" else GRID_HI, 1)
    # the input's spectrum (a faint body) — background, not data
    xs = [GX0 + k * 2 for k in range(int((GX1 - GX0) / 2) + 1)]
    fs = [F0 * (F1 / F0) ** ((x - GX0) / (GX1 - GX0)) for x in xs]
    yin = [ylev(spectrum_in(f)) for f in fs]
    s.poly([(GX0, GY1)] + list(zip(xs, yin)) + [(GX1, GY1)], fill="#8f80ad", op=0.16, closed=True)
    data_open(s)
    s.poly(list(zip(xs, yin)), stroke=SPEC_IN, sw=1.1, op=0.9)
    yout = [ylev(spectrum_in(f) + response(f)) for f in fs]
    s.poly(list(zip(xs, yout)), stroke=SPEC_OUT, sw=1.5)
    data_close(s)
    # each band's range lens: how far it can cut and boost from its own gain, ends as brackets
    for i, b in enumerate(BANDS):
        x0, x1 = col_span(i)
        cut, boost = reach(b)
        if cut > 0 or boost > 0:
            top, bot = ygain(b["gain"] + boost), ygain(b["gain"] - cut)
            s.rect(x0 + 2, top, x1 - x0 - 4, bot - top, fill=BAND_GLASS[i], op=0.10)
            for yy in (top, bot):
                s.line(x0 + 2, yy, x0 + 8, yy, BAND_GLASS[i], 1.2)
                s.line(x1 - 8, yy, x1 - 2, yy, BAND_GLASS[i], 1.2)
    # the curtains: what each band takes now hangs from the rail; its hem is the response
    rm = [response(f, "mid") for f in fs]
    rs = [response(f, "side") for f in fs]
    for i, b in enumerate(BANDS):
        x0, x1 = col_span(i)
        col = BAND_GLASS[i]
        pts = [(x, ygain(r)) for x, r in zip(xs, rm) if x0 - 1 <= x <= x1 + 1]
        if not pts:
            continue
        cut = [p for p in pts if p[1] > RAILY + 0.3]
        if cut:
            g = s.lin([(0, col, 0.30), (1, col, 0.62)])
            s.poly([(pts[0][0], RAILY)] + pts + [(pts[-1][0], RAILY)], fill=g, closed=True)
            # pleats: the curtain's folds, every 10 px, a lit edge and a shade
            for x, y in pts[1::5]:
                if y > RAILY + 4:
                    s.line(x, RAILY + 2, x, y - 1.5, "#ffffff", 1.0, op=0.16)
                    s.line(x + 3, RAILY + 2, x + 3, y - 1.5, "#000000", 1.4, op=0.16)
    hem = [(x, ygain(r)) for x, r in zip(xs, rm)]
    if GLOW:   # Night: the phosphor blooms on the hem and the band's lines
        blur = s.uid("bl")
        s.defs.append(f'<filter id="{blur}" x="-5%" y="-50%" width="110%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        s.path("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in hem), stroke=PH_INK, sw=3.4, op=0.6,
               filt=f"url(#{blur})")
        for i, b in enumerate(BANDS):
            x0, x1 = col_span(i)
            if b["ratio"] != 1.0:
                s.line(x0 + 10, ylev(b["thr"]), x1 - 14, ylev(b["thr"]), BAND_GLASS[i], 3.4, op=0.45)
    data_open(s)
    s.poly(hem, stroke=PH_INK, sw=1.6)          # the mid hem
    for i, b in enumerate(BANDS):               # the deepest in the last 2 s: a dotted hold
        x0, x1 = col_span(i)
        s.line(x0 + 10, ygain(HOLD[i]), x1 - 10, ygain(HOLD[i]), BAND_GLASS[i], 1.4, op=0.9, dash="1.5 3")
    side_pts = [(x, ygain(r)) for x, r, q in zip(xs, rs, rm) if abs(r - q) > 0.05]
    if side_pts:
        x0, _ = col_span(3)
        s.poly([(x, RAILY) for x, _ in side_pts[:1]] + side_pts + [(GX1, RAILY)],
               fill=s.lin([(0, BAND_GLASS[3], 0.18), (1, BAND_GLASS[3], 0.42)]), closed=True)
        s.poly(side_pts, stroke=BAND_GLASS[3], sw=1.6)
        s.raw("")
    data_close(s)
    # the rail (0 dB)
    s.line(GX0, RAILY, GX1, RAILY, RAIL, 1.4)
    for x in range(int(GX0) + 4, int(GX1), 18):
        s.circle(x, RAILY, 1.3, fill=RAIL)
    # per band in the level region (today's rules): its level as a bar at the column's left
    # edge, lit where it is past a threshold that works; the upper threshold a solid line with
    # a notch down at its right end, the lower a dashed one with the notch up; a section that
    # is off (1:1) faint, the lower drawn only when it is on or the band is the one picked;
    # and the thresholds' readings at the column's top, where the spectrum never reaches
    for i, b in enumerate(BANDS):
        x0, x1 = col_span(i)
        col = BAND_GLASS[i]
        bx0, bx1, btop, bbot = x0 + 3, x0 + 8, LV0 + 4, GY1 - 2
        s.rect(bx0, btop, bx1 - bx0, bbot - btop, 1, fill=GRID_HI, op=0.6)
        if b["level"] > LEVEL_LO:
            ly = max(ylev(b["level"]), btop)
            s.rect(bx0, ly, bx1 - bx0, bbot - ly, 1, fill=col, op=0.4)
            if upper_on(b) and b["level"] > b["thr"]:
                s.rect(bx0 - 1, ly, bx1 - bx0 + 2, ylev(b["thr"]) - ly, 1, fill=col)
            if lower_on(b) and b["level"] < b["thr_lo"]:
                s.rect(bx0 - 1, ylev(b["thr_lo"]), bx1 - bx0 + 2, ly - ylev(b["thr_lo"]), 1, fill=col)
        lines = [(False, b["thr"], b["ratio"], upper_on(b))]
        if lower_on(b) or i == sel:
            lines.append((True, b["thr_lo"], b["ratio_lo"], lower_on(b)))
        for k, (lower, thr, ratio, on) in enumerate(lines):
            y = ylev(thr)
            op = 1.0 if on else 0.4
            s.line(x0 + 12, y, x1 - 4, y, col, 1.6, op=op, dash="5 3" if lower else None)
            nx = x1 - 11
            tip = y - 7 if lower else y + 7
            s.poly([(nx - 5, y), (nx + 5, y), (nx, tip)], fill=col, op=op, closed=True)
            # its reading at the column's top: a swatch of its line, then threshold · ratio
            ry = LV0 + 14 + k * 13
            s.line(x0 + 12, ry - 4, x0 + 22, ry - 4, col, 1.6, op=op, dash="3 2" if lower else None)
            s.text(x0 + 26, ry, f"{'−' if thr < 0 else ''}{abs(thr):.0f} · {ratio:.1f}:1", 11,
                   col if on else PH_DIM, SANS, 500)
    # the free key of band 3: a bar along the foot with a handle at each end (today's), its word before it
    k0, k1 = BANDS[2]["key"]
    ky = GY1 - 8
    kx0, kx1 = fx(k0), fx(k1)
    s.line(kx0, ky, kx1, ky, BAND_GLASS[2], 3, op=0.8)
    s.poly([(kx0, ky - 6), (kx0, ky + 6), (kx0 + 6, ky)], fill=BAND_GLASS[2], closed=True)
    s.poly([(kx1, ky - 6), (kx1, ky + 6), (kx1 - 6, ky)], fill=BAND_GLASS[2], closed=True)
    s.text(kx0 - 6, ky + 4, T("key", "llave"), 11, BAND_GLASS[2], SANS, 600, "end")
    # the separator: the gain lane above, the level region below, never one scale over the other
    s.rect(GX0, GL1, GX1 - GX0, LY0 - GL1, fill=GLASS_EDGE)
    s.line(GX0, LY0 + 0.5, GX1, LY0 + 0.5, "#ffffff", 1, op=0.06)
    # the crossovers
    for f in XO:
        x = fx(f)
        s.line(x, GY0, x, GY1, "#e6defa", 1, op=0.55, dash="2 3")
    legend(s, GX0 + 12, GY0 + 18)
    # each band's own gain: today's dot, at its own gain at the column's middle, the one picked ringed
    for i, b in enumerate(BANDS):
        fm = math.sqrt(max(b["lo"], 20) * (XO[i] if i < len(XO) else 20000))
        hx, hy = fx(fm), ygain(b["gain"])
        s.circle(hx, hy, 5.5, fill=BAND_GLASS[i], stroke=GLASS, sw=1.2)
        if i == sel:
            s.circle(hx, hy, 8.5, stroke=PH_INK, sw=1.5)
    # the picked column's frame
    x0, x1 = col_span(sel)
    s.rect(x0 + 0.8, GY0 + 0.8, x1 - x0 - 1.6, GY1 - GY0 - 1.6, 3, stroke=BAND_GLASS[sel], sw=1.6)
    if GLOW:
        s.rect(x0 + 0.8, GY0 + 0.8, x1 - x0 - 1.6, GY1 - GY0 - 1.6, 3, stroke=BAND_GLASS[sel], sw=4, op=0.25)
    s.close()


def legend(s, x, y):
    """What the marks are, in the valance over the rail where nothing of bands 1–3 rises."""
    items = [("curtain", T("curtain: gain now", "cortina: ganancia ahora")),
             ("dot", T("deepest, last 2 s", "lo más hondo, 2 s")), ("lens", T("range", "rango")),
             ("own", T("own gain", "ganancia propia")), ("side", T("side", "lados"))]
    c = PH_DIM
    for kind, word in items:
        if kind == "curtain":
            s.rect(x, y - 10, 14, 11, 1.5, fill=c, op=0.45)
            x += 19
        elif kind == "lens":
            s.rect(x, y - 10, 14, 11, fill=c, op=0.18)
            for yy in (y - 10, y + 1):
                s.line(x, yy, x + 4, yy, c, 1.2)
                s.line(x + 10, yy, x + 14, yy, c, 1.2)
            x += 19
        elif kind == "own":
            s.circle(x + 5, y - 4, 4.5, fill=c)
            x += 15
        elif kind == "side":
            s.rect(x, y - 9, 14, 9, 1.5, fill=BAND_GLASS[3], op=0.4)
            s.line(x, y - 9, x + 14, y - 9, BAND_GLASS[3], 1.6)
            x += 19
        else:
            s.line(x, y - 4, x + 16, y - 4, c, 1.6, dash={"line": None, "dash": "5 3", "dot": "1.5 3"}[kind])
            x += 21
        s.text(x, y, word, 11, c, SANS, 500)
        x += tw(word, 11, SANS, 500) + 14
    return x


def glass_frame_a(s):
    """Around the glass: the level/gain axis, the band names over the columns, the crossovers
    and frequencies under them."""
    for db in range(-60, 1, 12):
        s.text(GX0 - 6, ylev(db) + 4, ("−" if db < 0 else "") + f"{abs(db)}", 11,
               LABEL if db == 0 else DIM, MONO, 500, "end")
    s.text(GX0 - 6, ylev(0) - 10, "dBFS", 11, DIM, SANS, 500, "end")
    for g in (6, 0, -6, -12):
        s.line(GX1 - 5, ygain(g), GX1, ygain(g), PH_DIM, 1)
        s.text(GX1 + 30, ygain(g) + 4, ("+" if g > 0 else "−" if g < 0 else "") + f"{abs(g)}", 11,
               LABEL if g == 0 else DIM, MONO, 500, "end")
    s.text(GX1 + 30, GY0 - 9, "dB", 11, DIM, SANS, 500, "end")
    # band names and their gain now
    for i, b in enumerate(BANDS):
        x0, x1 = col_span(i)
        col = BAND_DECK[i]
        cx = (x0 + x1) / 2
        g = GR[i]                      # what the band's dynamics do now (today's lane reading)
        val = fmt_db(g)
        flag = {1: "mid", 2: "side"}.get(b["place"])
        vw = tw(val, 12, MONO, 600)
        fw = (tw(flag, 11, SANS, 600) + 14) if flag else 0
        tot = 20 + 6 + vw + (6 + fw if flag else 0)
        xl = max(x0 + 2, min(cx - tot / 2, x1 - 2 - tot))
        badge(s, xl + 9, GY0 - 13, b["n"], col, i == SEL)
        s.text(xl + 26, GY0 - 9, val, 12, col, MONO, 600)
        if flag:
            fx0 = xl + 26 + vw + 6
            s.rect(fx0, GY0 - 21, fw, 16, 8, fill="none", stroke=col, sw=1)
            s.text(fx0 + fw / 2, GY0 - 9, flag, 11, col, SANS, 600, "middle")
    # frequencies; the crossovers are handles (a diamond on the edge, the value under it)
    taken = []
    for f in XO:
        x = fx(f)
        lab = fmt_hz(f)
        w_ = tw(lab, 11.5, MONO, 600) + 14
        s.poly([(x, GY1 - 6), (x + 6, GY1), (x, GY1 + 6), (x - 6, GY1)], fill="#efe9fb", closed=True)
        well(s, x - w_ / 2, GY1 + 8, w_, 18, 3, ground=WELL, edge=WELL_EDGE)
        s.text(x, GY1 + 21, lab, 11.5, INK, MONO, 600, "middle")
        taken.append((x - w_ / 2 - 6, x + w_ / 2 + 6))
    for f, lab in ((50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"),
                   (5000, "5k"), (10000, "10k"), (20000, "20k")):
        x = fx(f)
        lw = tw(lab, 11, MONO, 500)
        anchor = "end" if f == 20000 else "middle"
        xa, xb = (x - lw, x) if anchor == "end" else (x - lw / 2, x + lw / 2)
        if any(a < xb and xa < b for a, b in taken):
            continue
        s.text(x, GY1 + 21, lab, 11, DIM, MONO, 500, anchor)
    s.text(GX0, GY1 + 21, "Hz", 11, DIM, SANS, 500)


# ------------------------------------------------------------------ A: head, meters, the band
IN_DB, OUT_DB = -7.3, -9.2


def head_a(s):
    y, h = 46, 26
    seg(s, 16, y, 204, h, ["Dynamic", "Split", "Linear"], 0)
    seg(s, 232, y, 150, h, ["6", "12", "24", "48"], 2)
    s.text(388, y + 17.5, "dB/oct", 11, DIM, SANS, 500)
    seg(s, 446, y, 204, h, ["Output", "Delta", T("Key", "Clave")], 0)
    menu(s, 662, y, 168, h, "No sidechain")
    s.text(1024, y + 17.5, "4 of 8 bands", 11.5, DIM, SANS, 500, "end")


def meters_a(s):
    """In and out on the glass's own scale: the rail is 0 dBFS for them too."""
    for k, (lab, db) in enumerate((("IN", IN_DB), ("OUT", OUT_DB))):
        cx = 972 + k * 34
        caps(s, cx, GY1 + 21, lab, 11.5, DIM, "middle")
        s.text(cx, ylev(0) - 8, fmt_db(db), 11.5, INK, MONO, 500, "middle")
        y0, y1 = ylev(0), ylev(-60)
        s.rect(cx - 8, y0, 16, y1 - y0, 2, fill=GLASS, stroke=GLASS_EDGE, sw=1)
        for ch, dch in ((-1, db), (1, db - 0.4)):          # left and right, today's two bars
            bx = cx + (ch - 1) * 3.25 + (3.5 if ch > 0 else 0) - 0.5
            s.rect(bx, y0 + 1, 5, y1 - y0 - 2, 1, fill="#333144")
            ly = ylev(dch)
            s.rect(bx, ly, 5, y1 - 1 - ly, 1, fill=s.lin([(0, "#cdd067"), (0.12, "#acd273"), (0.3, "#5dce8a"),
                                                         (1, "#5dce8a")]))
    # the device's output, beside the gain lane (the meters keep the level region's scale)
    cx, top = 989, GY0 - 9
    s.text(cx, top, "Output", 11.5, LABEL, SANS, 500, "middle")
    ring(s, cx, top + 39, 25, 0.5, BAND_DECK[0], default=0.5)
    value(s, cx, top + 39 + 25 + 16, "+0.0", "dB")


def editor_a(s):
    b = BANDS[SEL]
    col = BAND_DECK[SEL]
    x, y, w, h = 16, 372, 1008, 238
    card(s, x, y, w, h)
    # who it is, and where it listens
    ix, iw = x + 12, 168
    G = GROUPS
    # the band's on switch before its name (today's), its colour stripe after it
    toggle(s, ix, y + 20, True, col, 24, 13)
    caps(s, ix + 32, y + 25, f"Band {b['n']}", 13, LABEL, track=0.12)
    s.line(ix + 32 + caps_w(T(f"Band {b['n']}", f"Banda {b['n']}"), 13, 0.12) + 10, y + 20, ix + iw, y + 20, col, 1,
           op=0.7)
    s.text(ix, y + 50, f"{fmt_hz(b['lo'])} – {fmt_hz(XO[SEL])}", 11.5, DIM, MONO, 500)
    sw_ = pill_w("SOLO")
    pill(s, ix, y + 62, sw_, 24, "SOLO", False, col)
    pill(s, ix + sw_ + 4, y + 62, iw - sw_ - 4, 24, "MUTE", False, col)
    assert iw - sw_ - 4 >= pill_w(T("MUTE", "SILENCIO")) - 2, "MUTE's word does not fit"
    seg(s, ix, y + 96, iw, 24, ["Stereo", "Mid", "Side"], b["place"])
    seg(s, ix, y + 130, iw, 24, ["Own input", "Sidechain"], 0)
    pill(s, ix, y + 164, iw, 24, "FREE KEY", True, G["key"])
    btn_y = y + h - 34
    s.rect(ix, btn_y, iw, 24, 4, fill=s.lin([(0, mix(SEG, "#ffffff", 0.08)), (1, SEG)]), stroke=CARD_EDGE, sw=0.8)
    s.text(ix + iw / 2, btn_y + 16, "Remove band", 11.5, SEG_INK, SANS, 600, "middle")
    s.line(ix + iw + 10, y + 12, ix + iw + 10, y + h - 12, RULE, 1, op=0.7)
    # the transfer of the band (its static curve, gain_db)
    ts = 164
    tx, ty = ix + iw + 20, y + (h - ts) / 2
    transfer(s, tx, ty, ts, b, BAND_GLASS[SEL])
    # ABOVE owns three controls on one line: Threshold and Ratio the heroes, its Range beside them
    hx = tx + ts + 16
    above = (("Threshold", (b["thr"] + 80) / 80, fmt_db(b["thr"]), "dB", (-24 + 80) / 80, 43, 86),
             ("Ratio", math.log(b["ratio"] / 0.1) / math.log(1000), "4.0", ":1", math.log(20) / math.log(1000), 43, 86),
             ("Range", 10 / 60, "+10.0", "dB", 12 / 60, 25, 66))
    xs_ = (hx + 46, hx + 146, hx + 230)
    ax1 = xs_[2] + 35
    group(s, hx, y + 24, ax1 - hx, "Above", tcol=G["above"])
    for cx, (lab, v, val, unit, d, R, ww) in zip(xs_, above):
        s.text(cx, y + 62, lab, 12 if R > 30 else 11.5, LABEL, SANS, 600 if R > 30 else 500, "middle")
        ring(s, cx, y + 120, R, v, G["above"], default=d, sw=4 if R > 30 else 3.4)
        vwell(s, cx, y + 174, ww, val, unit)
    # a rule: what is right of it is not ABOVE's
    s.line(ax1 + 10, y + 12, ax1 + 10, y + h - 12, RULE, 1, op=0.7)
    rx = ax1 + 20
    cw = (x + w - 12 - rx) / 5
    # the calm rows: Below and Key, each heading over its own knobs; then Response
    cells1 = [("Threshold", (b["thr_lo"] + 90) / 90, fmt_db(b["thr_lo"]), "dB", 30 / 90),
              ("Ratio", math.log(10) / math.log(1000), "1.0", ":1", math.log(10) / math.log(1000)),
              ("Range", 12 / 60, "+12.0", "dB", 12 / 60),
              ("From", math.log(4500 / 20) / math.log(1000), "4.5", "kHz", math.log(10) / math.log(1000)),
              ("To", math.log(12000 / 20) / math.log(1000), "12.0", "kHz", math.log(200) / math.log(1000))]
    group(s, rx, y + 24, cw * 3 - 10, "Below", tcol=G["below"])
    group(s, rx + cw * 3, y + 24, cw * 2, "Key", tcol=G["key"])
    for k, (lab, v, val, unit, d) in enumerate(cells1):
        cell(s, rx + cw * (k + 0.5), y + 44, lab, v, val, unit, G["below"] if k < 3 else G["key"], default=d)
    cw2 = cw
    group(s, rx, y + 138, x + w - 12 - rx, "Response", tcol=G["response"])
    cells2 = [("Knee", 6 / 24, "6.0", "dB", 6 / 24),
              ("Attack", math.log(1 / 0.02) / math.log(12500), "1.0", "ms", math.log(10 / 0.02) / math.log(12500)),
              ("Release", math.log(70 / 5) / math.log(1000), "70", "ms", math.log(30) / math.log(1000)),
              ("Lookahead", 2 / 20, "2.0", "ms", 0.0), ("Gain", 0.5, "+0.0", "dB", 0.5)]
    for k, (lab, v, val, unit, d) in enumerate(cells2):
        cell(s, rx + cw2 * (k + 0.5), y + 158, lab, v, val, unit, G["response"], default=d)


def transfer(s, x, y, size, b, col, captions=True):
    """The band's static curve, in against out, −72 … 0 dB (dsp transfer_db)."""
    s.rect(x - 1.5, y - 1.5, size + 3, size + 3, 5, fill=GLASS_EDGE)
    s.rect(x, y, size, size, 4, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    lo = -72.0
    P = lambda i, o: (x + (i - lo) / -lo * size, y + size - (o - lo) / -lo * size)
    for db in (-60, -48, -36, -24, -12):
        a, _ = P(db, 0)
        _, c = P(0, db)
        s.line(a, y, a, y + size, GRID, 1)
        s.line(x, c, x + size, c, GRID, 1)
    s.line(*P(lo, lo), *P(0, 0), GRID_HI, 1, dash="3 3")
    data_open(s)
    pts = [P(i, max(lo, i + gain_db(i, b))) for i in [lo + k * 0.5 for k in range(145)]]
    s.poly(pts, stroke=col, sw=2.2)
    data_close(s)
    tx_, ty_ = P(b["thr"], b["thr"] + gain_db(b["thr"], b))
    s.circle(tx_, ty_, 5, fill=col)
    lx, ly = P(b["thr_lo"], b["thr_lo"] + gain_db(b["thr_lo"], b))
    s.circle(lx, ly, 4.6, fill=GLASS, stroke=col, sw=1.6)
    nx, ny = P(b["level"], b["level"] + gain_db(b["level"], b))
    s.circle(nx, ny, 3.6, fill="#ffffff")
    if captions:
        caps(s, x + 9, y + 17, "Transfer", 11, PH_DIM)
        # today's reading: the two ratios, above and below
        s.text(x + 9, y + 32, f"{b['ratio']:.1f}:1 · {b['ratio_lo']:.1f}:1", 11, PH_INK, MONO, 500)
        s.text(x + size - 8, y + size - 9, "in →", 11, PH_DIM, SANS, 500, "end")


ES_MAP = {"Dynamic": "Dinámico", "Split": "División", "Linear": "Lineal", "Output": "Salida",
          "No sidechain": "Sin cadena lateral", "4 of 8 bands": "4 de 8 bandas", "IN": "ENT", "OUT": "SAL",
          "Band 3": "Banda 3", "On": "Activa", "MUTE": "SILENCIO", "Stereo": "Estéreo", "Mid": "Medio",
          "Side": "Lados", "Own input": "Su entrada", "Sidechain": "Cad. lateral", "FREE KEY": "LLAVE LIBRE",
          "Remove band": "Quitar banda", "Transfer": "Transferencia", "in →": "ent. →", "Above": "Por encima",
          "Below": "Por debajo", "Response": "Respuesta", "Key": "Llave", "Threshold": "Umbral", "Range": "Rango",
          "From": "Desde", "To": "Hasta", "Knee": "Transición", "Attack": "Ataque", "Release": "Liberación",
          "Lookahead": "Anticipación", "Gain": "Ganancia", "side": "lados", "mid": "medio"}


def option_a(theme="slate", es=False):
    global ES
    ES = es
    use(theme)
    s = frame(UNIT, DECK[1], theme=theme)
    if es:
        _text = s.text
        s.text = lambda x, y, st, *a, **k: _text(x, y, ES_MAP.get(st, st), *a, **k)
    deck(s)
    head_a(s)
    glass_a(s)
    glass_frame_a(s)
    meters_a(s)
    editor_a(s)
    return s


# ------------------------------------------------------------------ B: the console
def option_b():
    """«Consola»: a slim spectrum with its crossovers over four console strips, one per band,
    each with its own transfer, a reduction meter and its rings."""
    use("slate")
    s = frame(UNIT, DECK[1])
    deck(s)
    head_a(s)
    gx0, gx1, gy0, gy1 = 16, 1024, 82, 168
    s.rect(gx0 - 2, gy0 - 2, gx1 - gx0 + 4, gy1 - gy0 + 4, 5, fill=GLASS_EDGE)
    s.rect(gx0, gy0, gx1 - gx0, gy1 - gy0, 4, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    yl = lambda db: gy0 + 8 + (-db) / 66 * (gy1 - gy0 - 12)
    for i in range(4):
        x0, x1 = col_span(i, gx0, gx1)
        s.rect(x0, gy0, x1 - x0, gy1 - gy0, fill=BAND_GLASS[i], op=0.08)
    xs = [gx0 + k * 3 for k in range(int((gx1 - gx0) / 3) + 1)]
    fs = [F0 * (F1 / F0) ** ((x - gx0) / (gx1 - gx0)) for x in xs]
    data_open(s)
    s.poly([(x, yl(spectrum_in(f) + response(f))) for x, f in zip(xs, fs)], stroke=SPEC_OUT, sw=1.3)
    data_close(s)
    for f in XO:
        x = fx(f, gx0, gx1)
        s.line(x, gy0, x, gy1, "#e6defa", 1, op=0.6, dash="2 3")
        s.poly([(x, gy1 - 6), (x + 6, gy1), (x, gy1 + 6), (x - 6, gy1)], fill="#efe9fb", closed=True)
    sw_, gap = 246, 8
    for i, b in enumerate(BANDS):
        x = 16 + i * (sw_ + gap)
        y = 184
        col = BAND_DECK[i]
        card(s, x, y, sw_, 426)
        s.rect(x, y, sw_, 4, 2, fill=col)
        badge(s, x + 20, y + 24, b["n"], col, i == SEL)
        hi = XO[i] if i < len(XO) else 20000
        s.text(x + 36, y + 29, f"{fmt_hz(b['lo'])} – {fmt_hz(hi)}", 12, LABEL, MONO, 500)
        pill(s, x + 12, y + 44, 70, 22, "SOLO", False, col, 11)
        pill(s, x + 88, y + 44, 70, 22, "MUTE", False, col, 11)
        pill(s, x + 164, y + 44, 70, 22, "On", True, col, 11)
        transfer(s, x + 14, y + 78, 150, b, BAND_GLASS[i], captions=False)
        # the reduction meter
        mx_, my0, my1 = x + 186, y + 78, y + 208
        s.rect(mx_, my0, 18, my1 - my0, 3, fill=GLASS, stroke=GLASS_EDGE, sw=1)
        g = GR[i] + b["gain"]
        zero = my0 + 50
        yy = zero - g * 5
        s.rect(mx_ + 3, min(zero, yy), 12, abs(yy - zero), 2, fill=BAND_GLASS[i])
        s.line(mx_ - 3, zero, mx_ + 21, zero, PH_INK, 1)
        s.text(mx_ + 9 + 22, zero + 4, "0", 11, DIM, MONO, 500, "middle")
        value(s, mx_ + 9, my1 + 18, fmt_db(g), "dB", 11.5)
        up = b["ratio"] != 1.0 or b["ratio_lo"] == 1.0      # the section that works (band 4: the lower)
        thr, ratio, rng = (b["thr"], b["ratio"], b["rng"]) if up else (b["thr_lo"], b["ratio_lo"], b["rng_lo"])
        rows = ((("Threshold", (thr + 80) / 80, (-24 + 80) / 80) if up else
                 ("Threshold", (thr + 90) / 90, 30 / 90)) + (fmt_db(thr), "dB"),
                ("Ratio", math.log(ratio / 0.1) / math.log(1000), math.log((2.0 if up else 1.0) / 0.1) / math.log(1000),
                 f"{ratio:.1f}", ":1"),
                ("Range", rng / 60, 12 / 60, f"+{rng:.1f}", "dB"))
        for k, (lab, v, d, val, unit) in enumerate(rows):
            cell(s, x + 42 + k * 81, y + 256, lab, v, val, unit, col, default=d)
        for k, (lab, v, d, val, unit) in enumerate((
                ("Attack", math.log(b["att"] / 0.02) / math.log(12500), math.log(500) / math.log(12500), f"{b['att']}",
                 "ms"),
                ("Release", math.log(b["rel"] / 5) / math.log(1000), math.log(30) / math.log(1000), f"{b['rel']}", "ms"),
                ("Gain", 0.5 + b["gain"] / 48, 0.5, fmt_db(b["gain"]), "dB"))):
            cell(s, x + 42 + k * 81, y + 346, lab, v, val, unit, col, default=d)
    return s


def pairs():
    out = [("label on card", LABEL, CARD, "text"), ("dim words on card", DIM, CARD, "text"),
           ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
           ("value on card", INK, CARD, "text"), ("unit on card", DIM, CARD, "text"),
           ("group name", DIM, CARD, "text"), ("axis words on deck", DIM, DECK[0], "text"),
           ("head words on deck", DIM, DECK[0], "text"),
           ("seg word", SEG_INK, SEG, "text"), ("seg word lit", SEG_ON_INK, SEG_ON, "text"),
           ("seg lit on trough", SEG_ON, SEG, "ui"),
           ("ring rim on its track", RIM, TRACK, "ui"), ("ring rim on card", RIM, CARD, "ui"),
           ("pointer on disc", POINTER, DISC, "ui"), ("value ring on card", BAND_DECK[SEL], CARD, "ui"),
           ("track on card", TRACK, CARD, "decor"), ("rule on card", RULE, CARD, "decor"),
           ("phosphor words", PH_INK, GLASS, "text"), ("phosphor dim words", PH_DIM, GLASS, "text"),
           ("spectrum out on glass", SPEC_OUT, GLASS, "ui"), ("spectrum in on glass", SPEC_IN, GLASS, "ui"),
           ("rail on glass", RAIL, GLASS, "ui"), ("glass edge on deck", GLASS_EDGE, DECK[0], "decor")]
    for i in range(4):
        out.append((f"band {i + 1} on glass", BAND_GLASS[i], GLASS, "ui"))
        out.append((f"band {i + 1} name on deck", BAND_DECK[i], DECK[0], "text"))
        out.append((f"band {i + 1} lamp on pill", BAND_DECK[i], SEG, "ui"))
    out.append(("crossover value in well", INK, WELL, "text"))
    for g, c in GROUPS.items():
        out.append((f"{g} heading on card", c, CARD, "text"))
        out.append((f"{g} arc on its track", c, TRACK, "ui"))
        out.append((f"{g} arc on card", c, CARD, "ui"))
    out += [("default notch on card", NOTCH, CARD, "ui"),
            ("switch off: thumb in its well", RIM, WELL, "ui"), ("switch off: well on its button", RIM, SEG, "ui"),
            ("switch on: thumb on band 3", SEG_ON_INK, BAND_DECK[SEL], "ui"),
            ("switch on: band 3 on its button", BAND_DECK[SEL], SEG, "ui"),
            ("switch on: key colour on its button", GROUPS["key"], SEG, "ui"),
            ("switch on: thumb on key colour", SEG_ON_INK, GROUPS["key"], "ui"),
            ("meter green on its track", "#5dce8a", "#333144", "ui"), ("meter track on glass", "#333144", GLASS, "decor"),
            ("threshold reading off on glass", PH_DIM, GLASS_HI, "text")]
    for i in range(4):
        out.append((f"band {i + 1} reading on glass top", BAND_GLASS[i], GLASS_HI, "text"))
    return out


TEXT = dict(
    hoy_es="Una pantalla rica (espectro con umbrales, una franja de ganancia y cuatro carriles de historia) pero "
           "los controles de la banda son trece perillas pequeñas iguales en una tira apretada; nada manda y los "
           "números de los umbrales van en fichas encima de la curva.",
    piel_es="Se conserva: cristal violeta ahumado, las bandas brillando en violeta, cian y los tonos entre ellos "
            "sobre fósforo, anillos de valor, mayúsculas condensadas grabadas y reglas entre las tarjetas.",
    A_es="Un solo cristal partido en columnas: cada banda es una columna de vidrio entre sus cruces. Arriba, su "
         "propio carril de ganancia (con su escala en dB a la derecha): desde un riel en 0 dB lo que la banda quita "
         "ahora cuelga como una cortina (con pliegues), lo que añade sube por encima; el borde de la cortina es la "
         "respuesta real del aparato (las ganancias de las bandas pasadas por las pendientes de los cruces), con lo "
         "más hondo de los últimos 2 s punteado, su rango como una lente con corchetes y un punto en su ganancia "
         "propia. Una franja oscura lo separa del nivel (en dBFS, escala a la izquierda): el espectro, y en cada "
         "columna su nivel como una barra (encendida donde pasa un umbral que trabaja), sus umbrales (continuo "
         "arriba con la muesca hacia abajo, discontinuo abajo con la muesca hacia arriba, tenues si están en 1:1) "
         "y, en lo alto de la columna, cada umbral con su ratio. Cada región, una sola escala. Los cruces son las asas del eje con "
         "su frecuencia; arriba de cada columna, la banda y su ganancia ahora. Debajo, la banda elegida en una "
         "tarjeta grabada: quién es (activa, solo, silencio, estéreo/medio/lados, su llave), su transferencia; "
         "POR ENCIMA con sus tres controles en una línea (Umbral y Ratio protagonistas, su Rango al lado) y una "
         "regla; a su derecha POR DEBAJO y LLAVE, cada título sobre sus perillas, y RESPUESTA.",
    B_es="Una consola: cuatro tiras, una por banda, cada una con su transferencia, un medidor de reducción y sus "
         "anillos; encima, una franja de espectro con los cruces.",
    why_es="A enseña en un vistazo cuánto toma cada banda y por qué (su nivel frente a su umbral), y deja a mano "
           "lo que más se toca; B repite doce perillas por banda y el espectro queda en una tira sin umbrales.",
    fault_en="a rich display (spectrum with thresholds, a gain lane, four history lanes) but the band's controls "
             "are thirteen equal small knobs in a tight strip; nothing leads; the thresholds' numbers ride on "
             "chips over the curve",
    A_en="«Curtains»: one glass in columns, each band a column of glass between its crossovers; on top the gain "
         "lane with its own dB scale (right): from a 0 dB rail what a band takes now hangs as a pleated curtain, "
         "what it adds rises above; the hem is the device's real response (Σ wᵢ·gᵢ through Linkwitz–Riley "
         "magnitudes at the slope), with the deepest of the last 2 s dotted, its range as a bracketed lens and a "
         "dot at its own gain; a dark separator, then the level region in dBFS (scale left): the spectrum, each "
         "column's level as a bar lit past a working threshold, its thresholds (solid with the notch down, dashed "
         "with the notch up, faint at 1:1) and each threshold · ratio read at the column's top — one scale per "
         "region; the crossovers are handles on the "
         "axis with their frequency; each column headed by its band and gain now; below, the band picked in one "
         "engraved card: on, solo, mute, place, key, its transfer (gain_db); ABOVE owns its three controls on one "
         "line (Threshold and Ratio the heroes, its Range beside them) behind a rule; right of it BELOW and KEY, "
         "each heading over its own knobs, and RESPONSE",
    B_en="«Console»: four strips, one per band, each with its transfer, a reduction meter and its rings, under a "
         "slim spectrum strip with the crossovers",
    why_en="A shows at a glance how much each band takes and why (its level against its threshold) and keeps "
           "what is touched most to hand; B repeats twelve knobs per band and leaves the spectrum a strip without "
           "thresholds",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 5, 4, 4), score=8.4,
         changed=["First board: the glass in band columns with the curtains hanging from a 0 dB rail on the level "
                  "scale, thresholds and the level now per column, crossovers as handles under it; the band card "
                  "with its transfer, Threshold and Ratio heroes (75 px) and two rows of rings"],
         still=["on the level scale a −4.7 dB curtain is 14 px: it does not read", "the marks (notch, dashes) are "
                "unexplained", "today's history lanes have no successor", "Night is Slate a step darker",
                "small rings 37 px, Output 33 px", "Spanish untested"]),
    dict(n=2, lenses=(5, 4, 5, 4, 5), score=9.2,
         changed=["the curtains on their own gain scale, 5 dB a step of 25 px, printed at the glass's right "
                  "(+6 … −18); the level keeps the left (dBFS); both meet at the rail", "a legend in the valance "
                  "over bands 1–3 where nothing rises: level now, threshold, lower threshold, deepest in 2 s, the "
                  "curtain", "each column's deepest reach in the last two seconds as a dotted hold line in its "
                  "colour (today's lanes said how deep, now said where)", "Night its own: deeper glass and deck "
                  "(#110c1c), the phosphor blooming on the hem and the thresholds",
                  "small rings r 24 → 25 (39 px visible), heroes 75 px", "Spanish drawn: SOLO and SILENCIO pills "
                  "60 / 86 px, «Cad. lateral» (the locale's short form), «Activa» pill 64 px; the legend ends at "
                  "597 px in Spanish, 65 px short of band 3's column"],
         still=["today's display drags a point for each band's own gain: not on the glass yet",
                "Output 37 px, the smallest ring"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["each band's own gain a handle on the hem at its column's middle (today's point; it drags the "
                  "Gain knob)", "Output r 25: 39 px like the rest", "B: the meters' value clear of «Range»",
                  "inventory against multiband.rs and today's face: mode, slope, listen, sidechain, band count; per "
                  "band used/from (the crossovers), on, solo, mute, place, key, free key, from/to, thr, ratio, "
                  "range, thr_lo, ratio_lo, range_lo, knee, att, rel, la, gain; out; remove band — all on A",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; rings 75 / 75 heroes, "
                  "eleven at 39, Output 39; densest 200 × 200 the band card's two rows (24 items against a median "
                  "of 7.5): the band's whole editor, earned", "contrast: 111 pairs in three themes, none under"],
         still=["PREGUNTA: today's four history lanes (each band's gain over ~10 s) give way to the curtains and a "
                "hold line of the deepest in 2 s — FabFilter's Pro-MB shows no lanes either; I recommend the "
                "face as drawn, the lanes could come back as a view if you miss them",
                "in code: the curtains' pleats as the kit's stripes, the bloom as its glow rings and diffed"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine) — tried to withdraw row 3's 10: the free key's dashed range at the glass's foot "
                  "was the one mark nothing named; it now carries its word in a gap of its line («key», "
                  "«llave»), in band 3's colour, inside band 3's own column (clear of the 9 kHz crossover), under the spectrum; band 4's level now, under the scale at −62 dBFS, sits on the scale's floor and clear of the key's line",
                  "the card's «2.6 kHz – 9.0 kHz» kept: the band's span where its editor is (Pro-MB's panel "
                  "says the same), the chips below the glass being where it is dragged",
                  "re-measured in Slate, Paper and Night: covered none, smallest text 11 px, rings 75 / 39, "
                  "densest unchanged (24 against 7.5, earned)"],
         still=["PREGUNTA: today's four history lanes (each band's gain over ~10 s) give way to the curtains and a "
                "hold line of the deepest in 2 s — FabFilter's Pro-MB shows no lanes either; I recommend the "
                "face as drawn, the lanes could come back as a view if you miss them",
                "in code: the curtains' pleats as the kit's stripes, the bloom as its glow rings and diffed"]),
    dict(n=5, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-21) withdrew the 10: two y-scales shared one glass — dBFS at "
                  "12 dB a line on the left, the curtains' gain at 6 dB a line on the right, meeting only at 0 — so "
                  "the curtain zone (+6 … −18 dB) lay over the spectrum's 0 … −36 dBFS and band 1's «deepest, last "
                  "2 s» line read −12 dBFS on the left when it meant −6 dB of gain", "and in the band card ABOVE's "
                  "Range (10.0 dB) stood in the small row right beside BELOW's heading, so it read as BELOW's"],
         still=["one scale per region of the glass", "each group's heading over exactly the knobs it owns"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the glass in two regions, one scale each: on top the gain lane (+9 … −13.5 dB at 4 px a dB, "
                  "the rail at 0, its scale +6 / 0 / −6 / −12 at the right only, «dB» over it) with the curtains, "
                  "the hem, the hold lines and the gain handles; a 4 px dark separator; under it the level region "
                  "(0 … −66 dBFS at 1.9 px a dB, its scale at the left only, «dBFS» at its top) with the spectrum, "
                  "the thresholds and the levels now; nothing of one region is drawn on the other's scale",
                  "band 1's −4.7 dB curtain is 19 px deep (14 px failed in pass 1, 23 px in pass 2)",
                  "the IN/OUT meters on the level region's own scale (0 … −60 dBFS, their names under them); "
                  "Output moved beside the gain lane, still 39 px",
                  "the band card: ABOVE owns Threshold and Ratio (75 px) and its Range (39 px) on one line, each "
                  "with its value in a well, under one heading; a vertical rule; then BELOW (Threshold, Ratio, "
                  "Range) and KEY (From, To) each headed over its own knobs, RESPONSE under them; the transfer "
                  "206 → 176 px to make room, the five columns 68 px apart (Spanish «Anticipación» and "
                  "«Liberación» 9 px apart)",
                  "re-measured in Slate, Paper and Night: covered none; smallest text 11 px; heroes 75 / 75, the "
                  "twelve other rings 39; densest 200 × 200 22 items at (660, 338) against a median of 8 (the band "
                  "card, earned); contrast 111 pairs, none under; the Spanish board fits"],
         still=["PREGUNTA: today's four history lanes (each band's gain over ~10 s) give way to the curtains and a "
                "hold line of the deepest in 2 s — FabFilter's Pro-MB shows no lanes either; I recommend the "
                "face as drawn, the lanes could come back as a view if you miss them",
                "in code: the curtains' pleats as the kit's stripes, the bloom as its glow rings and diffed"]),
    dict(n=7, lenses=(5, 4, 4, 4, 5), score=8.8,
         changed=["Review (the coordinator, 2026-12-21): A against today's 200 % shot, mark by mark. Missing: the "
                  "kit's default notch on every ring; today's group colours (ABOVE coral, BELOW teal, RESPONSE "
                  "blue, KEY violet) on headings and arcs; today's switches (band on before its name, SOLO, MUTE, "
                  "FREE KEY) drawn as lamps; each band's range lens in the gain strip; the own-gain dot put on the "
                  "hem instead of at the band's gain; the level as a bar lit past its threshold; each threshold's "
                  "«thr · ratio» reading; a section at 1:1 drawn faint (band 4's upper was gone) and the lower "
                  "only when on or picked (bands 1–2 drew it); the notches down for the upper, up for the lower; "
                  "the meters' two channels and today's green-to-yellow; the transfer's two ratios; the range "
                  "values' «+»; the key bar's handles; the ghost's depths (band 3's −9.6 dB drawn −3.2); the header "
                  "showed the band's gain with its own gain where today's lanes read the dynamics alone (−3.6)"],
         still=["each missing mark back, each misread value read as today"]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every ring has the kit's default notch just outside its track (Output, the heroes, the cells; B "
                  "too); the turns and arcs re-checked against cantus-core's ranges and defaults (thr −80…0 from "
                  "−24, ratio 0.1…100 log from 2, range 0…60 from 12, thr_lo −90…0 from −60, ratio_lo from 1, "
                  "knee 0…24 from 6, att 0.02…250 log from 10, rel 5…5000 log from 150, la 0…20 from 0, gain ±24 "
                  "from 0, key_lo/hi log from 200 / 4000 Hz, out ±24 from 0) — all from the default; B's "
                  "Threshold/Ratio/Range/Attack/Release were from the minimum, now from the default with the log laws",
                  "today's group colours: headings and arcs ABOVE #ed809f, BELOW #5cc6b4, RESPONSE #849ef6, KEY "
                  "#bd8aef (sampled), Paper's darkened to 4.5:1",
                  "today's switches: the band's on switch before «BAND 3», SOLO and MUTE off, FREE KEY on in the "
                  "key's violet; the lit thumb dark on the light track (white is 2.2:1 there)",
                  "the gain lane: each band's range lens (today's reach: band 1 0…−9, band 2 +1.5…−4.5, band 3 "
                  "0…−10, band 4 0…+8) with bracket ends; the own-gain dot at the band's gain (band 2 at +1.5), the "
                  "picked one ringed; the hold depths read off today's ghost (−5.3, −4.4, −9.6; band 4 its side "
                  "+8); legend: curtain, deepest, range, own gain, side",
                  "the level region: each band's level a bar at its column's edge, lit past a working threshold "
                  "(bands 1–3), empty under −60 (band 4); thresholds with today's notches (down upper, up lower), "
                  "1:1 faint, the lower only when on or picked; each threshold · ratio read at its column's top, "
                  "above the spectrum's reach (no word on data)",
                  "the meters L and R in today's green to yellow; the transfer reads «4.0:1 · 1.0:1»; the ranges "
                  "«+10.0» / «+12.0»; the key bar solid with a handle at each end, «key» before it; the headers "
                  "read the dynamics alone (−4.7, −3.6, −1.4, +8.0) as today's lanes",
                  "re-measured in Slate, Paper and Night: covered none; smallest text 11 px; 14 rings 39…75 px; "
                  "densest 200 × 200 25 items at (780, 398) against a median of 8.5 (the band card's BELOW and KEY "
                  "row, earned); contrast 189 pairs, none under; the Spanish board fits"],
         still=["kept on purpose, the approved direction: the history lanes give way to the curtains and the hold "
                "lines (owner-approved 2026-12-21); today's ghost (one dashed curve) is the per-band hold line; "
                "today's tick of the gain now is the curtain's hem",
                "kept on purpose: the threshold readings sit at the column's top, not on chips over the lines (no "
                "word on data), and without «dB» (the region's scale is dBFS; band 4's column is 100 px)",
                "kept on purpose: the band numbers head the columns above the glass (with the gain now), not "
                "chips inside the level pane; the crossovers' frequencies in wells under the glass, not on "
                "handles between the panes; Output beside the gain lane, not in its own card",
                "kept on purpose: the side lift filled in band 4's colour where it parts from the mid, not a thin "
                "line across the whole glass; the switches' lit thumb dark (today's white fails 3:1)",
                "in code: the curtains' pleats as the kit's stripes, the bloom as its glow rings and diffed"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (40, 74, 500, 350), "Slate: las cortinas de las bandas 1 y 2"),
                     ("slate", (560, 74, 1036, 366), "Slate: la banda 3 elegida, su llave, la salida y los medidores"),
                     ("paper", (16, 372, 664, 612), "Paper: quién es la banda, su transferencia y lo de por encima"),
                     ("night", (656, 372, 1026, 612), "Night: por debajo, llave y respuesta")],
                    note="Misma ventana (1040 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
