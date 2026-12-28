"""Purus (the repair bench, 1340 × 940) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side_fxc.rs PURUS, Champagne): a precision instrument in machined metal on
a restorer's green cutting mat — champagne enamel hammered over metal (Material::Hammered), its
screen a spectrogram (Display::Scope), what is taken out a cool blue residue falling out of a
warm picture, the hum's harmonics a comb of amber-yellow needles; dial knobs (KnobShape::Dial),
bat toggles (SwitchShape::Bat), an engraved plate (Plate::Engraved), condensed capitals, mono
values, screws, the mat's printed ruler.

A «Cajones» (pick): the spectrogram a wide window across the top of the bench (what is heard warm,
    what is taken out blue, the hum's harmonics marked), and under it three full-width drawers,
    one per repair, each the same instrument: its bat lever and lamp, its name and what it is
    doing now, its own picture drawn from its law (the hum's comb of notches with one magnified,
    the clicks' last six seconds and how a click is rebuilt, the room's tail before and after with
    the early reflections kept), its keys, and every knob at full size in one row. The tiny strip
    of cards under the bench is gone.
B «Una pantalla»: one big spectrogram with the three repairs drawn on it as overlays (the hum's
    lines, the clicks' ticks, the room's tail shaded), the knobs in a single deck.

Laws: the hum's notch H = 1 − (1 − g)·BP, a −3 dB width of `hwidth` Hz at every harmonic, depth g
from `hdepth` (purus_hum.rs); the room's late tail decays as e^{−2δt}, δ = 3·ln10/T60, the early
part kept (`vkeep`), taken down by up to `vamount` (purus_verb.rs, Habets/Lebart).
"""
import math
import random

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "purus"
NAME_ES = "Purus (restauración)"
DIRS = {"A": "«Cajones»", "B": "«Una pantalla»"}
PICK = "A"
W, H = 1340, 940
TOP, BOT = 38, 916


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# ---------------------------------------------------------------- the instrument's colours
GLASS = "#0b1013"
GLASS_HI = "#141b20"
GRID = "#24303a"
G_INK = "#e9eef2"
G_DIM = "#a9b6c0"
BLUE = "#5aa2ea"        # accent (212°, .70, .66): what is taken out
BLUE_HI = "#a9d0ff"
YEL = "#e6e94f"         # second (64°, .86, .62): the hum's needles
YEL_HI = "#f8fa9e"
WARM = "#e07a2a"        # what is heard
TAIL_AFTER = "#f0a83c"

THEMES = {
    "slate": dict(GLOW=0, MAT=("#2f5a44", "#244a37"), MAT_LINE="#4f7d63", MAT_INK="#d4e7dc",
                  PLATE=("#e9dfc6", "#d3c7aa"), EDGE="#8d8063", INK="#2a2315", LABEL="#33291a", DIM="#5a4d35",
                  RULE="#a89a78", SHADE=0.40, KNOB="#1c1b19", SCALE="#4a3f2b", WELL="#12100c", WELL_EDGE="#000000",
                  V_INK="#f1ece0", V_DIM="#bfb59f", KEY="#2c2a25", KEY_EDGE="#0d0c0a", KEY_INK="#ece6d8",
                  DRAWER=("#e2d7bb", "#cdc0a0"), LAMP_OFF="#2b2a26", ARC="#1d4f8f"),
    "paper": dict(GLOW=0, MAT=("#8fc4a6", "#7db595"), MAT_LINE="#5c9575", MAT_INK="#173527",
                  PLATE=("#ece3cc", "#d8cdb2"), EDGE="#8d8063", INK="#241e12", LABEL="#2e2517", DIM="#534731",
                  RULE="#a89a78", SHADE=0.18, KNOB="#1c1b19", SCALE="#463c29", WELL="#12100c", WELL_EDGE="#000000",
                  V_INK="#f1ece0", V_DIM="#bfb59f", KEY="#2c2a25", KEY_EDGE="#0d0c0a", KEY_INK="#ece6d8",
                  DRAWER=("#e6dcc2", "#d2c6a8"), LAMP_OFF="#2b2a26", ARC="#1d4f8f"),
    "night": dict(GLOW=2.0, MAT=("#1d2c1f", "#142015"), MAT_LINE="#34503a", MAT_INK="#b9d2c1",
                  PLATE=("#b7ad94", "#a1967b"), EDGE="#5c5440", INK="#17120a", LABEL="#1d170d", DIM="#251e12",
                  RULE="#7d7257", SHADE=0.55, KNOB="#151412", SCALE="#2d2619", WELL="#0a0907", WELL_EDGE="#000000",
                  V_INK="#ece5d6", V_DIM="#b6ab93", KEY="#22201c", KEY_EDGE="#070605", KEY_INK="#e4ddcc",
                  DRAWER=("#b1a78d", "#9c9177"), LAMP_OFF="#24231f", ARC="#123764"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ---------------------------------------------------------------- the state (preset «Mains hum 50 Hz»)
HON, HMODE, HHZ, HHARM, HDEPTH, HWIDTH, HGENTLE, HMIX, HOUT = 1, 1, 50.0, 8, 40.0, 2.0, 0, 1.0, 0.0
CON, CSENS, CRACKLE, CMIX, COUT = 0, 0.5, 0.0, 1.0, 0.0
VON, VAMOUNT, VDECAY, VT60, VDIRECT, VSMOOTH, VKEEP, VMIX, VOUT = 0, 12.0, 0, 0.8, 0.0, 0.5, 50.0, 1.0, 0.0
OUT = 0.0
HUM_NOW = 50.01
REBUILT = 0
MODES = ("Fixed", "Followed", "Found by itself")


def vlog(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def vlin(v, lo, hi):
    return (v - lo) / (hi - lo)


# ---------------------------------------------------------------- the laws
def notch_db(f, k_f0, width, depth_db):
    """One harmonic's notch: H = 1 − (1 − g)·BP, BP a band-pass of −3 dB width `width`."""
    g = 10 ** (-depth_db / 20)
    x = (f - k_f0) / (width / 2)
    bp = 1 / math.sqrt(1 + x * x)
    h = abs(1 - (1 - g) * bp)
    return 20 * math.log10(max(h, 1e-6))


def comb_db(f):
    return sum(notch_db(f, k * HUM_NOW, HWIDTH, HDEPTH) for k in range(1, HHARM + 1)) if HON else 0.0


def tail_db(t, t60, amount_db=0.0, keep_s=0.05):
    """The room's tail: −60 dB at T60; after the early part kept, taken down by `amount_db`."""
    d = -60.0 * t / t60
    if t > keep_s:
        d -= amount_db
    return max(d, -66.0)


HARM_LEVEL = [-32, -38, -35, -47, -44, -52, -50, -58, -60, -63, -61, -66, -68, -66, -70, -72]


# ---------------------------------------------------------------- parts
def word(s, x, y, text, size=11.5, ink=None, anchor="start", weight=600, track=0.10, upper=True):
    """Condensed capitals (the skin's lettering) printed on the enamel."""
    s.text(x, y, text.upper() if upper else text, size, ink or LABEL, COND, weight, anchor, track=track)


def mat(s):
    """The restorer's green cutting mat: a fine grid, the printed ruler along the top."""
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, MAT[0]), (1, MAT[1])]))
    for x in range(10, W, 26):
        s.line(x, TOP, x, BOT, MAT_LINE, 0.6, op=0.45)
    for y in range(TOP + 30, BOT, 26):
        s.line(0, y, W, y, MAT_LINE, 0.6, op=0.45)
    s.line(0, TOP + 26, W, TOP + 26, MAT_INK, 1, op=0.7)
    for i, x in enumerate(range(26, W - 10, 13)):
        big = i % 2 == 0
        s.line(x, TOP + 4, x, TOP + (14 if big else 9), MAT_INK, 1, op=0.75)
        if big and (i // 2) % 2 == 0:
            s.text(x, TOP + 24, str(i // 2 + 1), 11, MAT_INK, MONO, 500, "middle")


def hammered(s, x, y, w, h, base, r=12, seed=3):
    """Champagne enamel hammered over metal (Material::Hammered): the base, a fine dimpled grain
    and one soft sheen."""
    g = s.grain(base[0], mix(base[0], "#ffffff", 0.35), n=2200, size=140, seed=seed, rmax=0.9, op=0.16)
    s.rect(x, y, w, h, r, fill=g)
    s.rect(x, y, w, h, r, fill=s.lin([(0, "#ffffff", 0.18), (0.4, "#ffffff", 0.0), (1, "#000000", 0.12)]))


def plate(s, x, y, w, h):
    s.rect(x, y + 4, w, h, 14, fill="#000", op=SHADE)
    hammered(s, x, y, w, h, PLATE, 14)
    s.rect(x, y, w, h, 14, fill="none", stroke=EDGE, sw=1.4)
    s.line(x + 16, y + 1.2, x + w - 16, y + 1.2, "#ffffff", 1.2, op=0.55)
    for cx, cy in ((x + 18, y + 18), (x + w - 18, y + 18), (x + 18, y + h - 18), (x + w - 18, y + h - 18)):
        screw(s, cx, cy, 5, "#a99c7c")


def drawer(s, x, y, w, h):
    """A module's drawer: a raised enamel panel set in the plate, a darker lip and a lit top."""
    s.rect(x, y + 3, w, h, 8, fill="#000", op=SHADE * 0.6)
    hammered(s, x, y, w, h, DRAWER, 8, seed=int(y))
    s.rect(x, y, w, h, 8, fill="none", stroke=EDGE, sw=1.2)
    s.line(x + 10, y + 1, x + w - 10, y + 1, "#ffffff", 1, op=0.5)
    s.rect(x + 6, y + 8, 4, h - 16, 2, fill=mix(DRAWER[1], "#000000", 0.25))


def glass(s, x, y, w, h, r=6):
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=mix(EDGE, "#000000", 0.4))
    s.rect(x, y, w, h, r, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    s.rect(x, y, w, h, r, fill="none", stroke="#000", sw=1.2, op=0.8)


def notch(s, cx, cy, r, d):
    if 0.001 < d < 0.999:
        x0, y0 = pt(cx, cy, r + 4, ang(d))
        x1, y1 = pt(cx, cy, r + 11, ang(d))
        s.line(x0, y0, x1, y1, INK, 2.4)


def dial(s, cx, cy, r, v, default=0.0, ticks=11, arc_col=None):
    """A dial knob (KnobShape::Dial): a printed scale on the enamel, a black fluted bakelite knob
    with a bright rim, a white index line; the value a blue arc from the default."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if i in (0, ticks - 1) else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.2)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=arc_col or ARC,
               sw=3, extra=' stroke-linecap="round"')
    notch(s, cx, cy, r, default)
    s.circle(cx, cy + 2, r, fill="#000", op=0.5, filt=s.shadow(2.4, 2.6, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(KNOB, "#ffffff", 0.22)), (1, KNOB)]))
    n = 16
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.70, a)
        x1, y1 = pt(cx, cy, r - 1.5, a)
        s.line(x0, y0, x1, y1, mix(KNOB, "#ffffff", 0.16), 1.6, op=0.9)
    s.circle(cx, cy, r - 0.8, fill="none", stroke="#8d8676", sw=1.4)
    s.circle(cx, cy, r * 0.62, fill=s.rad([(0, mix(KNOB, "#ffffff", 0.2)), (1, KNOB)], cx=0.4, cy=0.3))
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.15, a)
    x1, y1 = pt(cx, cy, r - 2, a)
    s.line(x0, y0, x1, y1, "#f4efe2", max(2.2, r * 0.09))


def vwell(s, cx, y, w, val, unit, h=21, size=12.5):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y + h / 2 + 4.5, val, size, V_INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y + h / 2 + 4.5, unit, 11, V_DIM, SANS, 500)


def cell(s, cx, top, label, v, val, unit, r=25, default=0.0, ww=78, arc_col=None):
    word(s, cx, top, label, 11.5, LABEL, "middle", 600, 0.08)
    cy = top + 17 + r
    dial(s, cx, cy, r, v, default, arc_col=arc_col)
    vwell(s, cx, cy + r + 12, ww, val, unit)


def lever(s, x, y, on):
    """A bat toggle (SwitchShape::Bat): a chrome nut and its lever, up for on."""
    hexp = [pt(x, y, 13, math.radians(30 + 60 * i)) for i in range(6)]
    s.poly(hexp, fill=s.lin([(0, "#f5f3ee"), (1, "#7f786a")]), stroke="#3a352b", sw=0.8, closed=True)
    s.circle(x, y, 6, fill="#2a2721")
    tip = (x, y - 30) if on else (x, y + 30)
    s.line(x, y, *tip, "#cfc9bb", 6)
    s.line(x, y, *tip, "#f8f6f0", 2.4)
    s.circle(*tip, 5.5, fill=s.rad([(0, "#ffffff"), (1, "#9b9483")], cx=0.4, cy=0.35), stroke="#4a4437", sw=0.8)


def lamp(s, x, y, on, hue):
    if on:
        s.circle(x, y, 13, fill=hue, op=0.3 if GLOW else 0.22)
        s.circle(x, y, 7, fill=s.rad([(0, "#ffffff"), (0.45, hue), (1, mix(hue, "#000000", 0.35))], cx=0.4, cy=0.35))
    else:
        s.circle(x, y, 7, fill=s.rad([(0, "#5b574e"), (1, LAMP_OFF)], cx=0.4, cy=0.35), stroke="#000", sw=0.8)


def key(s, x, y, w, h, label, lit=False, hue=None):
    """A push key: a dark key with a lamp strip across its top, lit in the module's colour."""
    s.rect(x, y + 2, w, h, 4, fill="#000", op=0.4)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.12)), (1, KEY)]), stroke=KEY_EDGE, sw=1)
    s.rect(x + 6, y + 4, w - 12, 3.5, 1.5, fill=(hue or BLUE) if lit else "#4a473f")
    s.text(x + w / 2, y + h / 2 + 7, label.upper(), 11.5, KEY_INK, COND, 600, "middle", track=0.08)


def engraved(s, x, y, w, h, name):
    """The engraved maker's plate: a raised champagne plaque, the name cut into it."""
    s.rect(x, y + 2, w, h, 6, fill="#000", op=0.35)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, "#f7f1e2"), (1, "#cfc3a3")]), stroke="#6f6550", sw=1)
    s.text(x + w / 2 + 0.8, y + h / 2 + 8.8, name, 22, "#ffffff", COND, 600, "middle", track=0.14, op=0.7)
    s.text(x + w / 2, y + h / 2 + 8, name, 22, "#2d2618", COND, 600, "middle", track=0.14)
    for sx in (x + 10, x + w - 10):
        s.circle(sx, y + h / 2, 3, fill="#8b8068", stroke="#4d4535", sw=0.6)


# ---------------------------------------------------------------- the spectrogram
SPEC_COLS, SPEC_ROWS = 110, 64
F_LO, F_HI = 35.0, 16000.0


def heard(ti, fi):
    """What is heard, 0 … 1: four phrases of a sung line over a pad (deterministic), the hum's
    harmonics under everything."""
    rnd = random.Random(ti * 1000 + fi)
    t = ti / SPEC_COLS * 6.0
    f = F_LO * (F_HI / F_LO) ** (fi / (SPEC_ROWS - 1))
    lvl = 0.10 + 0.05 * rnd.random()
    for t0, t1, f0 in ((0.4, 1.7, 196), (1.9, 3.1, 220), (3.3, 4.5, 175), (4.7, 5.8, 247)):
        if t0 <= t <= t1:
            env = min(1, (t - t0) / 0.15) * max(0.25, 1 - (t - t0) / (t1 - t0) * 0.6)
            for k in range(1, 26):
                if abs(math.log2(f / (k * f0))) < 0.06:
                    lvl = max(lvl, env * (0.95 - 0.028 * k))
            if 120 < f < 3000:
                lvl = max(lvl, env * (0.45 + 0.15 * rnd.random()) * (1 - abs(math.log2(f / 600)) / 3.5))
    return min(1.0, lvl)


def removed(fi):
    """What is taken out at this row: the hum's harmonics (the only module on)."""
    f = F_LO * (F_HI / F_LO) ** (fi / (SPEC_ROWS - 1))
    if not HON:
        return 0.0
    for k in range(1, HHARM + 1):
        if abs(math.log2(f / (k * HUM_NOW))) < 0.045:
            return max(0.0, 0.9 - 0.06 * k)
    return 0.0


def spectrogram(s, x, y, w, h):
    glass(s, x, y, w, h)
    lx = x + 16
    for kind, label in (("warm", "What is heard"), ("blue", "What is taken out"), ("yel", "Hum harmonics")):
        if kind == "warm":
            s.rect(lx, y + 12, 14, 9, 2, fill=WARM)
        elif kind == "blue":
            s.rect(lx, y + 12, 14, 9, 2, fill=BLUE)
        else:
            s.line(lx, y + 16.5, lx + 14, y + 16.5, YEL, 2)
            s.circle(lx + 3, y + 16.5, 3, fill=YEL)
        s.text(lx + 20, y + 21, label.upper(), 11, G_INK, COND, 600, track=0.08)
        lx += 20 + tw(label.upper(), 11, COND, 600, 0.08) + 18
    px0, px1, py0, py1 = x + 78, x + w - 14, y + 34, y + h - 26

    def fy(f):
        return py1 - (py1 - py0) * math.log(f / F_LO) / math.log(F_HI / F_LO)
    for f, lab in ((50, "50 Hz"), (100, "100 Hz"), (200, "200 Hz"), (500, "500 Hz"), (1000, "1 kHz"),
                   (2000, "2 kHz"), (5000, "5 kHz"), (10000, "10 kHz")):
        s.text(px0 - 22, fy(f) + 4, lab, 11, G_DIM, MONO, 500, "end")
    cw = (px1 - px0) / SPEC_COLS
    rh = (py1 - py0) / SPEC_ROWS
    data_open(s)
    for fi in range(SPEC_ROWS):
        rm = removed(fi)
        for ti in range(SPEC_COLS):
            v = heard(ti, fi)
            col = mix("#120b08", WARM, min(1.0, v * 1.1))
            if rm > 0:
                col = mix(col, BLUE, rm)
            s.rect(px0 + ti * cw, py1 - (fi + 1) * rh, cw + 0.4, rh + 0.4, 0, fill=col)
    data_close(s)
    for k in range(1, HHARM + 1):
        yy = fy(k * HUM_NOW)
        s.circle(px0 - 10, yy, 3, fill=YEL)
        s.line(px0 - 10, yy, px0 - 3, yy, YEL, 1.5)
    s.text(px0, y + h - 9, "Six seconds ago", 11, G_DIM, SANS, 500)
    s.text(px1, y + h - 9, "Now", 11, G_DIM, SANS, 500, "end")


# ---------------------------------------------------------------- the drawers' pictures
def hum_picture(s, x, y, w, h):
    """The hum's comb: the notches the unit sets (top lane, dB of gain) over the hum's
    harmonics as heard (bottom lane, amber needles), on one frequency axis; the first notch
    magnified at the right with its width and depth."""
    glass(s, x, y, w, h)
    mx = x + w - 116
    ax0, ax1 = x + 34, mx - 14
    fmax = 50 * (HHARM + 1)

    def fx(f):
        return ax0 + (ax1 - ax0) * f / fmax
    ty0, ty1 = y + 32, y + 66          # notches: 0 … −40 dB
    by0, by1 = y + 80, y + h - 24      # harmonics: −20 … −80 dBFS
    s.text(x + 8, y + 16, "THE NOTCHES", 11, G_DIM, COND, 600, track=0.08)
    s.text(ax0 - 6, ty0 + 4, "0", 11, G_DIM, MONO, 500, "end")
    s.text(ax0 - 6, ty1 + 4, "−40", 11, G_DIM, MONO, 500, "end")
    s.line(ax0, ty0, ax1, ty0, GRID, 1)
    s.line(ax0, ty1, ax1, ty1, GRID, 1)
    s.line(ax0, by1, ax1, by1, GRID, 1)
    data_open(s)
    fs_ = sorted(set([fmax * i / 900 for i in range(901)] + [k * HUM_NOW + d for k in range(1, HHARM + 1)
                                                            for d in (-1.0, -0.5, 0.0, 0.5, 1.0)]))
    pts = [(fx(f), ty0 + (ty1 - ty0) * min(40.0, -comb_db(f)) / 40.0) for f in fs_ if 0 <= f <= fmax]
    s.poly(pts, stroke=G_INK, sw=1.4)
    for k in range(1, HHARM + 1):
        lv = HARM_LEVEL[k - 1]
        top = by0 + (by1 - by0) * (-20 - lv) / 60.0
        s.line(fx(k * HUM_NOW), by1, fx(k * HUM_NOW), top, YEL, 3)
        s.circle(fx(k * HUM_NOW), top, 2.6, fill=YEL_HI)
    data_close(s)
    for k in range(1, HHARM + 1):
        s.text(fx(k * HUM_NOW), y + h - 8, f"×{k}", 11, G_DIM, MONO, 500, "middle")
    s.text(x + 8, by0 + 10, "AS", 11, G_DIM, COND, 600, track=0.08)
    s.text(x + 8, by0 + 24, "HEARD", 11, G_DIM, COND, 600, track=0.08)
    # the magnifier: the first notch, ±8 Hz
    s.rect(mx, y + 8, 108, h - 16, 4, fill="#05080a", stroke=G_DIM, sw=0.8)
    zx0, zx1, zy0, zy1 = mx + 10, mx + 98, y + 34, y + h - 44
    zoom = ((zx1 - zx0) / 16) / ((ax1 - ax0) / fmax)
    s.text(mx + 54, y + 22, f"50 Hz ×{zoom:.0f}", 11, G_DIM, MONO, 500, "middle")
    data_open(s)
    zp = []
    for i in range(81):
        f = HUM_NOW - 8 + 16 * i / 80
        zp.append((zx0 + (zx1 - zx0) * i / 80, zy0 + (zy1 - zy0) * min(40.0, -notch_db(f, HUM_NOW, HWIDTH, HDEPTH)) / 40.0))
    s.poly(zp, stroke=G_INK, sw=1.6)
    data_close(s)
    hw = (zx1 - zx0) * (HWIDTH / 2) / 16
    cxm = (zx0 + zx1) / 2
    y3 = zy0 + (zy1 - zy0) * 3 / 40
    s.line(cxm - hw, y3, cxm + hw, y3, BLUE_HI, 1.4)
    for ex in (cxm - hw, cxm + hw):
        s.line(ex, y3 - 4, ex, y3 + 4, BLUE_HI, 1.2)
    s.text(cxm, zy1 + 16, f"width {HWIDTH:.1f} Hz", 11, BLUE_HI, SANS, 500, "middle")
    s.text(cxm, zy1 + 30, f"depth {HDEPTH:.0f} dB", 11, BLUE_HI, SANS, 500, "middle")


def click_picture(s, x, y, w, h, on):
    """The last six seconds as heard (the amplitude), the clicks rebuilt on its lane (none yet),
    and at the right how a click is rebuilt: the click cut out, the music round it continued."""
    glass(s, x, y, w, h)
    lw = w - 190
    s.text(x + 10, y + 18, "THE LAST SIX SECONDS", 11, G_DIM, COND, 600, track=0.08)
    mid = y + 62
    data_open(s)
    pts_t, pts_b = [], []
    for i in range(481):
        t = i / 480 * 6
        a = 0.08
        for t0, t1 in ((0.4, 1.7), (1.9, 3.1), (3.3, 4.5), (4.7, 5.8)):
            if t0 <= t <= t1:
                a = max(a, min(1, (t - t0) / 0.1) * (0.9 - 0.5 * (t - t0) / (t1 - t0)))
        a *= 0.55 + 0.45 * abs(math.sin(i * 1.7) * math.sin(i * 0.53 + 1.1))
        xx = x + 10 + (lw - 20) * i / 480
        pts_t.append((xx, mid - 30 * a))
        pts_b.append((xx, mid + 30 * a))
    s.poly(pts_t + pts_b[::-1], fill=WARM if on else mix(WARM, GLASS, 0.45), op=0.85, closed=True)
    data_close(s)
    ly = y + h - 34
    s.rect(x + 10, ly, lw - 20, 18, 3, fill="#05080a", stroke=GRID, sw=1)
    s.text(x + 18, ly + 13, "CLICKS REBUILT", 11, G_DIM, COND, 600, track=0.08)
    s.text(x + 10, y + h - 6, "Six seconds ago", 11, G_DIM, SANS, 500)
    s.text(x + lw - 10, y + h - 6, "Now", 11, G_DIM, SANS, 500, "end")
    # the loupe
    cx, cy, r = x + w - 96, y + h / 2 - 14, 50
    s.circle(cx, cy, r + 4, fill="#2a2621")
    s.circle(cx, cy, r, fill="#05080a", stroke="#cfc6b0", sw=2)
    s.line(cx + r * 0.72, cy + r * 0.72, cx + r * 1.12, cy + r * 1.12, "#2a2621", 9)
    data_open(s)
    wp, rp = [], []
    for i in range(61):
        u = i / 60
        xx = cx - r * 0.8 + 1.6 * r * u
        yy = cy + r * 0.38 * math.sin(u * 2 * math.pi * 1.5)
        rp.append((xx, yy))
        if 0.44 < u < 0.56:
            yy += (-r * 0.6) * math.exp(-((u - 0.5) / 0.02) ** 2)
        wp.append((xx, yy))
    s.poly(wp, stroke=mix(WARM, GLASS, 0.2), sw=1.6)
    s.poly(rp[25:37], stroke=BLUE_HI, sw=2.4)
    data_close(s)
    s.text(cx, y + h - 20, "Each click rebuilt", 11, G_DIM, SANS, 500, "middle")
    s.text(cx, y + h - 6, "from the music around it", 11, G_DIM, SANS, 500, "middle")


def room_picture(s, x, y, w, h, on):
    """The room's tail: before (white) and after (amber), on dB against time, the early
    reflections kept shaded; with the module off the two are one."""
    glass(s, x, y, w, h)
    s.text(x + 10, y + 18, "THE ROOM'S TAIL", 11, G_DIM, COND, 600, track=0.08)
    px0, px1, py0, py1 = x + 44, x + w - 12, y + 30, y + h - 26
    tmax = 1.2

    def tx(t):
        return px0 + (px1 - px0) * t / tmax

    def dy(db):
        return py0 + (py1 - py0) * (-db) / 66.0
    for db in (0, -20, -40, -60):
        s.line(px0, dy(db), px1, dy(db), GRID, 1)
        s.text(px0 - 6, dy(db) + 4, str(db) if db else "0", 11, G_DIM, MONO, 500, "end")
    for t in (0.4, 0.8, 1.2):
        s.text(tx(t), y + h - 8, f"{t:.1f} s", 11, G_DIM, MONO, 500, "end" if t == 1.2 else "middle")
    s.rect(px0, py0, tx(VKEEP / 1000) - px0, py1 - py0, 0, fill=BLUE, op=0.18)
    s.line(tx(VKEEP / 1000), py0, tx(VKEEP / 1000), py1, BLUE_HI, 1, dash="2 2")
    data_open(s)
    before = [(tx(t / 100), dy(tail_db(t / 100, VT60))) for t in range(0, 121)]
    # the after-tail always shows the Reduction that is set; with the module off it is dashed
    # (what switching it on would do), so the knob and the picture never disagree
    after = [(tx(t / 100), dy(tail_db(t / 100, VT60, VAMOUNT, VKEEP / 1000))) for t in range(0, 121)]
    s.poly(before, stroke="#f2f2f2", sw=1.6)
    if on:
        s.poly(after, stroke=TAIL_AFTER, sw=2.2, op=0.9)
    else:
        d = "M" + " L".join(f"{a:.2f},{b:.2f}" for a, b in after)
        s.path(d, stroke=TAIL_AFTER, sw=2.0, extra=' stroke-dasharray="6 4" stroke-linejoin="round"')
    data_close(s)
    lx = x + 122
    for kind, col, lab in (("line", "#f2f2f2", "before"), ("line", TAIL_AFTER, "after" if on else "when on"),
                           ("box", BLUE, "early kept")):
        if kind == "line":
            s.line(lx, y + 14, lx + 14, y + 14, col, 2, dash=None if (on or col != TAIL_AFTER) else "4 3")
        else:
            s.rect(lx, y + 9, 14, 10, 2, fill=col, op=0.5)
        s.text(lx + 18, y + 18, lab, 11, G_INK, SANS, 500)
        lx += 18 + tw(lab, 11, SANS, 500) + 9
    s.text(px1 - 4, dy(-24), f"The tail taken down {VAMOUNT:.1f} dB" if on
           else f"Off: would take the tail down {VAMOUNT:.1f} dB", 11, TAIL_AFTER, SANS, 500, "end")


# ---------------------------------------------------------------- A «Cajones»
def head(s, x, y, title, status, on, hue, keys):
    """A drawer's head: the bat lever (up = on), the module's name and its lamp, what it is doing
    now, its keys."""
    lever(s, x + 20, y + 62, on)
    word(s, x + 44, y + 32, title, 13, INK, "start", 600, 0.10)
    lamp(s, x + 186, y + 27, on, hue)
    s.text(x + 44, y + 52, status, 12, DIM, SANS, 500)
    ky = y + 70
    for row in keys:
        kx = x + 44
        kw = (150 - 6 * (len(row) - 1)) / len(row)
        for label, lit, hk in row:
            key(s, kx, ky, kw, 28, label, lit, hk)
            kx += kw + 6
        ky += 34


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, MAT[1], theme=theme)
    mat(s)
    plate(s, 14, 74, 1312, 834)
    # --- the top: the spectrogram and, at its right, the maker's plate and the bench's Output
    spectrogram(s, 34, 94, 966, 236)
    engraved(s, 1030, 98, 150, 44, "PURUS")
    s.text(1030, 166, "Restoration bench for hum,", 12.5, LABEL, SANS, 500)
    s.text(1030, 184, "clicks and rooms", 12.5, LABEL, SANS, 500)
    s.text(1306, 134, "Latency 0.0 ms", 12, DIM, SANS, 500, "end")
    word(s, 1166, 220, "Output", 12, INK, "middle", 600, 0.10)
    dial(s, 1166, 266, 32, vlin(OUT, -24, 24), 0.5)
    vwell(s, 1166, 308, 84, "+0.0", "dB")
    # --- the three drawers
    rows = ((346, "hum"), (532, "click"), (718, "room"))
    for y, kind in rows:
        drawer(s, 34, y, 1272, 176)
        if kind == "hum":
            head(s, 44, y, "Hum removal", f"Hum {HUM_NOW:.2f} Hz, {MODES[HMODE]}", HON, YEL,
                 [[("50 Hz", HHZ == 50, YEL), ("60 Hz", HHZ == 60, YEL)], [("Gentle", HGENTLE == 1, YEL)],
                  [("Hear what is removed", False, YEL)]])
            hum_picture(s, 252, y + 14, 330, 148)
            cells = [("Frequency", HMODE / 2, MODES[HMODE], "", 0.0),
                     ("Fundamental", vlin(HHZ, 40, 70), f"{HHZ:.2f}", "Hz", vlin(50, 40, 70)),
                     ("Harmonics", (HHARM - 1) / 15, str(HHARM), "", 7 / 15),
                     ("Depth", vlin(HDEPTH, 0, 80), f"+{HDEPTH:.1f}", "dB", 0.5),
                     ("Notch width", vlog(HWIDTH, 0.5, 20), f"{HWIDTH:.2f}", "Hz", vlog(2, 0.5, 20)),
                     ("Mix", HMIX, "100", "%", 1.0),
                     ("Output", vlin(HOUT, -24, 24), "+0.0", "dB", 0.5)]
            x0, step = 644, 102
        elif kind == "click":
            head(s, 44, y, "Click removal", f"{REBUILT} rebuilt in all", CON, BLUE,
                 [[("Hear what is removed", False, BLUE)]])
            click_picture(s, 252, y + 14, 600, 148, CON)
            cells = [("Sensitivity", vlin(CSENS, 0, 0.7), f"{CSENS:.2f}", "", vlin(0.5, 0, 0.7)),
                     ("Crackle", CRACKLE, "0", "%", 0.0),
                     ("Mix", CMIX, "100", "%", 1.0),
                     ("Output", vlin(COUT, -24, 24), "+0.0", "dB", 0.5)]
            x0, step = 930, 102
        else:
            head(s, 44, y, "Room removal", f"Decay {VT60:.2f} s, set by hand", VON, BLUE,
                 [[("Set by hand", VDECAY == 0, BLUE)], [("Estimated", VDECAY == 1, BLUE)],
                  [("Hear what is removed", False, BLUE)]])
            room_picture(s, 252, y + 14, 330, 148, VON)
            cells = [("Reduction", vlin(VAMOUNT, 0, 30), f"+{VAMOUNT:.1f}", "dB", 0.4),
                     ("Decay time", vlog(VT60, 0.1, 10), f"{VT60 * 1000:.0f}", "ms", vlog(0.8, 0.1, 10)),
                     ("Direct sound", vlin(VDIRECT, -10, 20), "+0.0", "dB", vlin(0, -10, 20)),
                     ("Smoothing", VSMOOTH, "50", "%", 0.5),
                     ("Early", vlog(VKEEP, 5, 200), f"{VKEEP:.1f}", "ms", vlog(50, 5, 200)),
                     ("Mix", VMIX, "100", "%", 1.0),
                     ("Output", vlin(VOUT, -24, 24), "+0.0", "dB", 0.5)]
            x0, step = 644, 102
        for k, (lab, v, val, unit, d) in enumerate(cells):
            cell(s, x0 + k * step, y + 40, lab, v, val, unit, default=d, ww=84)
    return s


# ---------------------------------------------------------------- B «Una pantalla»
def option_b():
    """One big spectrogram with the three repairs drawn on it as overlays, the knobs in one deck."""
    use("slate")
    s = frame(UNIT, MAT[1])
    mat(s)
    plate(s, 14, 74, 1312, 834)
    spectrogram(s, 34, 94, 1272, 470)
    # the room's tail shaded after each phrase, the clicks' lane
    engraved(s, 40, 590, 150, 44, "PURUS")
    for k, (lab, v, d) in enumerate((("Frequency", 0.5, 0.0), ("Fundamental", 1 / 3, 1 / 3), ("Harmonics", 7 / 15, 7 / 15),
                                     ("Depth", 0.5, 0.5), ("Width", vlog(2, 0.5, 20), vlog(2, 0.5, 20)),
                                     ("Sensitivity", 0.714, 0.714), ("Crackle", 0.0, 0.0),
                                     ("Reduction", 0.4, 0.4), ("Decay", vlog(0.8, 0.1, 10), vlog(0.8, 0.1, 10)),
                                     ("Direct", 1 / 3, 1 / 3), ("Smoothing", 0.5, 0.5), ("Early", vlog(50, 5, 200), vlog(50, 5, 200)))):
        val, unit = (("Followed", ""), ("50.00", "Hz"), ("8", ""), ("+40.0", "dB"), ("2.00", "Hz"), ("0.50", ""),
                     ("0", "%"), ("+12.0", "dB"), ("800", "ms"), ("+0.0", "dB"), ("50", "%"), ("50.0", "ms"))[k]
        cell(s, 260 + (k % 6) * 172, 600 + (k // 6) * 140, lab, v, val, unit, default=d, ww=84)
    for k, (lab, on) in enumerate((("Hum", 1), ("Clicks", 0), ("Room", 0))):
        lever(s, 70 + k * 46, 780, on)
        word(s, 70 + k * 46, 830, lab, 11, LABEL, "middle")
    return s


TEXT = dict(
    hoy_es="Un banco de restauración precioso — el esmalte champán sobre la alfombra de corte, el espectrograma y "
           "tres placas de módulo — pero las placas solo traen dibujos y teclas, y los dieciocho controles viven en "
           "una tira de tarjetas con perillas diminutas debajo del banco.",
    piel_es="Se conserva: el instrumento de precisión en metal sobre la alfombra verde de un restaurador, con su regla "
            "impresa; el esmalte champán martillado, el espectrograma (lo que se oye cálido, lo que se quita en azul "
            "frío), los armónicos del zumbido como agujas amarillas, perillas de dial, palancas, placa grabada, "
            "versalitas condensadas y valores en mono.",
    A_es="El espectrograma es una ventana ancha arriba (lo que se oye, lo que se quita, los armónicos del zumbido "
         "marcados), y debajo tres cajones a todo lo ancho, uno por reparación, cada uno el mismo instrumento: su "
         "palanca y su piloto, su nombre y lo que hace ahora, su propio dibujo según su ley (el peine de muescas del "
         "zumbido con la primera ampliada —anchura y profundidad—; los últimos seis segundos de los clics y cómo se "
         "rehace un clic; la cola de la sala antes y después con las primeras reflexiones conservadas), sus teclas, y "
         "todas sus perillas a tamaño completo en una fila. La salida del banco, junto a la placa grabada. La tira "
         "de tarjetas diminutas desaparece.",
    B_es="Un solo espectrograma grande con las tres reparaciones dibujadas encima, y las perillas en una placa.",
    why_es="A pone cada control junto a lo que hace y le da a cada reparación su propio dibujo y sus perillas a buen "
           "tamaño; B amontona las tres en una imagen y deja los controles lejos de lo que hacen.",
    fault_en="a fine bench whose module plates hold only pictures and keys, its eighteen controls in a strip of tiny "
             "knobs under it",
    A_en="«Drawers»: the spectrogram a wide window across the top (heard warm, taken out blue, the hum's harmonics "
         "marked); under it three full-width drawers, one per repair, each the same instrument — its bat lever and "
         "lamp, its name and what it does now, its own picture from its law (the hum's comb of notches with the "
         "first magnified, its width and depth; the clicks' last six seconds and how a click is rebuilt; the room's "
         "tail before and after with the early reflections kept), its keys, and every knob at full size in one row; "
         "the bench's Output by the engraved plate",
    B_en="«One screen»: one big spectrogram with the three repairs as overlays, the knobs in one deck",
    why_en="A puts every control beside what it does, each repair with its own picture and full-size knobs; B "
           "crowds the three into one picture and leaves the knobs far from it",
)


def pairs():
    p_ = PLATE[1]
    d_ = DRAWER[1]
    return [
        ("printed word on plate", LABEL, p_, "text"), ("printed word on drawer", LABEL, d_, "text"),
        ("module name on drawer", INK, d_, "text"), ("status on drawer", DIM, d_, "text"),
        ("model line on plate", LABEL, p_, "text"), ("latency on plate", DIM, p_, "text"),
        ("value in well", V_INK, WELL, "text"), ("unit in well", V_DIM, WELL, "text"),
        ("key word", KEY_INK, KEY, "text"),
        ("glass words", G_INK, GLASS_HI, "text"), ("glass scale", G_DIM, GLASS, "text"),
        ("magnifier words", BLUE_HI, "#05080a", "text"), ("tail note", TAIL_AFTER, GLASS, "text"),
        ("knob on drawer", KNOB, d_, "ui"), ("knob scale on drawer", SCALE, d_, "ui"),
        ("value arc on drawer", ARC, d_, "ui"), ("default notch", INK, d_, "ui"),
        ("knob index", "#f4efe2", KNOB, "ui"),
        ("lit key strip (hum)", YEL, KEY, "ui"), ("lit key strip (room)", BLUE, KEY, "ui"),
        ("key on drawer", KEY, d_, "ui"), ("lit lamp on drawer", YEL, d_, "decor"),
        ("hum needles", YEL, GLASS, "ui"), ("notch curve", G_INK, GLASS, "ui"),
        ("taken out", BLUE, "#120b08", "ui"), ("heard", WARM, "#120b08", "ui"),
        ("tail after", TAIL_AFTER, GLASS, "ui"), ("tail before", "#f2f2f2", GLASS, "ui"),
        ("mat ruler", MAT_INK, MAT[0], "text"),
        ("printed rule", RULE, p_, "decor"),
    ]


def spanish():
    out = []
    for st, size, room in (("Quitar zumbido", 13, 180 - 44 - 18), ("Quitar clics", 13, 120),
                           ("Quitar sala", 13, 120), ("Oír lo que se quita", 11.5, 150 - 8),
                           ("A mano", 11.5, 142), ("Estimado", 11.5, 142), ("Suave", 11.5, 142),
                           ("Frecuencia", 11.5, 98), ("Fundamental", 11.5, 98), ("Armónicos", 11.5, 98),
                           ("Profundidad", 11.5, 98), ("Anchura", 11.5, 98), ("Mezcla", 11.5, 98), ("Salida", 11.5, 98),
                           ("Sensibilidad", 11.5, 98), ("Crepitación", 11.5, 98), ("Reducción", 11.5, 98),
                           ("Caída", 11.5, 98), ("Sonido directo", 11.5, 120), ("Suavizado", 11.5, 98),
                           ("Tempranas", 11.5, 98)):
        out.append((st, round(tw(st.upper(), size, COND, 600, 0.10), 1), room))
    for st, size, room in (("Zumbido 50.01 Hz, Automática", 12, 196), ("0 reconstruidos en total", 12, 196),
                           ("Caída 0.80 s, puesta a mano", 12, 196),
                           ("Banco de restauración para zumbidos,", 12.5, 280), ("clics y salas", 12.5, 280),
                           ("Latencia 0.0 ms", 12, 120), ("La cola bajada 0.0 dB", 11, 240),
                           ("anchura 2.0 Hz", 11, 100), ("profundidad 40 dB", 11, 100),
                           ("Cada clic rehecho", 11, 180), ("con la música vecina", 11, 180),
                           ("Hace seis segundos", 11, 200)):
        out.append((st, round(tw(st, size, SANS, 500), 1), room))
    for st, room in (("LO QUE SE OYE", 300), ("LO QUE SE QUITA", 300), ("ARMÓNICOS DEL ZUMBIDO", 300),
                     ("LAS MUESCAS", 200), ("LOS ÚLTIMOS SEIS SEGUNDOS", 400), ("LA COLA DE LA SALA", 122),
                     ("CLICS RECONSTRUIDOS", 300)):
        out.append((st, round(tw(st, 11, COND, 600, 0.08), 1), room))
    return out


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (34, 340, 600, 530), "Slate: el cajón del zumbido y su peine"),
                     ("slate", (580, 340, 1310, 530), "Slate: sus perillas a tamaño completo"),
                     ("paper", (34, 526, 860, 716), "Paper: el cajón de los clics"),
                     ("night", (34, 712, 1310, 910), "Night: el cajón de la sala")],
                    note="Misma ventana (1340 × 940) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the spectrogram across the top, three full-width drawers (hum, clicks, room) each "
                  "with its bat lever, lamp, name, what it does now, its own picture, its keys and its knobs at 50 px "
                  "in one row; the bench's Output (64 px) by the engraved plate"],
         still=["the hammered grain read as speckle", "«Set by hand» overflowed its key",
                "the magnifier's words overflowed their box", "«0 rebuilt in all» printed twice",
                "the room's tail had no «taken down» words nor an early-kept key"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the hammered enamel a fine dimpled grain (was speckle); the bat levers on hex nuts, 30 px",
                  "the room's keys stacked (Set by hand, Estimated, Hear) so every word sits in its key",
                  "the hum's picture in two lanes with one scale each (the notches 0 … −40 dB over the hum as heard), "
                  "the harmonics ×1 … ×8; the first notch magnified with its width and depth in words",
                  "the room's tail: before, after and the early part kept in its legend, today's «The tail taken "
                  "down 0.0 dB» on the glass", "«Early» (the locale's short form) so Smoothing and it keep apart",
                  "the spectrogram's rows finer, the hum's rows thin lines"],
         still=["the Output knobs' scales crossed the drawers' right edge", "a stray dash in the magnifier",
                "the six-second waveform drawn as trapezoids", "the hum's reading printed twice"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["knob rows 102 px apart, every scale inside its drawer", "the magnifier's width a bracket at −3 dB "
                  "across the notch, its zoom computed (×15), the stray line gone", "the waveform irregular, from the "
                  "four phrases", "the spectrogram's duplicate hum reading dropped (the hum drawer says it)",
                  "value arcs in a darker blue per theme (3:1 on the drawers: 2.66 before); Night's status words "
                  "darker (4.1 → 4.5:1 and over)",
                  "Compared with today's 200 % shot, mark by mark: the three modules' levers (hum on, clicks and room "
                  "off), lamps, names and statuses; 50 Hz lit, 60 Hz, Gentle, Set by hand lit, Estimated, the three "
                  "Hear keys; the spectrogram's legend, scale, hum markers and «Six seconds ago / Now»; «Clicks rebuilt» "
                  "and «0 rebuilt in all»; the room's tail, «Decay 0.80 s, set by hand», before / after / early "
                  "reflections kept, «The tail taken down 0.0 dB»; today's loupe words «Each click rebuilt from the "
                  "music around it»; the plate, the model, «Latency 0.0 ms», the ruler, the screws; all 19 knobs "
                  "with their values, turns from cantus-core's ranges, arcs from their defaults (only Frequency moves: "
                  "Followed), the default notch wherever the default is not an end"],
         still=["the clicks lane's «none yet» repeated «0 rebuilt in all»"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine): «none yet» dropped; viewed in full at 100 % in Slate, Paper and Night, the drawers "
                  "and the comb at 2×: no line through a word, nothing touching",
                  "Measured (measure2) in the three themes: nothing over data; smallest text 11 px; 18 knobs at 50 px "
                  "visible and the bench's Output at 64; densest 200 × 200 the spectrogram's scale and legend corner "
                  "(21 items against a median of 6), earned"],
         still=["What differs from today on purpose: the tuning fork and the room's sound-wave pictures give way to "
                "the hum's comb (with its magnified notch) and the tail plot; the spectrogram is shorter (236 px) and "
                "wider, the tail moved into the room's drawer; the hum's «Hum 50.01 Hz, Followed» is printed once, in "
                "its drawer; the cards' «Early reflections» reads «Early» (the locale's short form)",
                "New strings for the code: «The notches», «As heard», «The last six seconds», «early kept», «width … "
                "Hz», «depth … dB»; the magnifier's zoom is computed from the two scales",
                "In code: the spectrogram, the needles and the tail come from the meters; Night's glow with the kit's "
                "rings"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the coordinator's look (2026-12-21): Room removal is off in today's state (its lamp dark) with Reduction set to +12.0 dB, so the glass said «taken down 0.0 dB» with the after-line on the before-line while the knob read 12 — true but contradictory at a glance; the after-tail now always shows the Reduction that is set (dashed while the module is off, solid when on), its legend «when on», the caption «Off: would take the tail down 12.0 dB»; measure2 re-run in Slate, Paper and Night"],
         still=["What differs from today on purpose: the tuning fork and the room's sound-wave pictures give way to the hum's comb (with its magnified notch) and the tail plot; the spectrogram is shorter (236 px) and wider, the tail moved into the room's drawer; the hum's «Hum 50.01 Hz, Followed» is printed once, in its drawer; the cards' «Early reflections» reads «Early» (the locale's short form)", "New strings for the code: «The notches», «As heard», «The last six seconds», «early kept», «width … Hz», «depth … dB»; the magnifier's zoom is computed from the two scales", "In code: the spectrogram, the needles and the tail come from the meters; Night's glow with the kit's rings", 'new strings: «when on» and «Off: would take the tail down … dB» (Spanish «al encender», «Apagado: bajaría la cola … dB»)']),
]
