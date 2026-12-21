"""Sibilus (the de-esser, 1000 × 640) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/dynamics.rs SIBILUS): a broadcast rack's brushed silver with screws and
vents, the sibilance an ice-cyan glow on phosphor, machined caps (KnobShape::Cap), rockers
(SwitchShape::Rocker), a screen-printed legend (Plate::Legend), condensed capitals and mono
readouts.

A «Ventana de la ese» (pick): the band the detector hears is the hero — a lit window on the
    phosphor spectrum of the last "s", its two edges as grips on the glass, what the de-esser
    takes hatched between the input and the output (computed from the DSP: y = x + (g − 1)·band,
    the band a 24 dB/oct high- and low-pass, g from Comprimo's ∞:1 curve with a 6 dB knee capped
    at Range). Threshold and Range are the heroes on machined caps at its left; a meter bridge
    at its right (the band level against the threshold, the cut against Range, the sibilance
    lamp); under it one ribbon of the last 10 s (the detector's band level, the threshold, every
    "s" lit); a lower rack unit of rockers and small caps.
B «Puente»: a broadcast meter bridge — two big needle meters (band level with the threshold's
    red mark, cut with the Range mark) — over the rack's rockers and knobs; the band as a small
    strip.
"""
import math
import random

from common5 import frame, standard_sheets, data_open, data_close, tw
import common5 as _c5
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "sibilus"
NAME_ES = "Sibilus (de-esser)"
DIRS = {"A": "«Ventana de la ese»", "B": "«Puente»"}
PICK = "A"
W, H = 1000, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c5.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The phosphor glass is dark in every theme (Display::Phosphor).
GLASS = "#051312"
GLASS_HI = "#0a1f1d"
PGRID = "#11302d"
PGRID_HI = "#1b4541"
P_INK = "#d2f2ee"
P_DIM = "#8fc0b9"
CYAN = "#5fe3d6"
CYAN_HI = "#c4fff8"
IN_INK = "#3f7f78"
THR_INK = "#ffd166"

THEMES = {
    "slate": dict(GLOW=0, METAL=("#4a5157", "#353b40"), BRUSH="#ffffff", PLATE="#3b4146", EDGE="#16191c",
                  INK="#f1f5f7", LABEL="#e3e9ed", DIM="#c4cdd3", LEGEND="#e8eef2", WELL="#0c1012",
                  WELL_EDGE="#000000", SKIRT="#1b1f23", RIM="#9aa6af", SCALE="#c9d2d8", RULE="#5d666d",
                  SHADE=0.45, SCREW="#a9b2b9", ROCK="#2b3136", ROCK_ON="#e3eaee", ROCK_INK="#e3e9ed",
                  ROCK_ON_INK="#0f1417", VENT="#1c2125", ACC="#5fe3d6", ACC_T="#7aeee2"),
    "paper": dict(GLOW=0, METAL=("#e4e8eb", "#cfd5d9"), BRUSH="#ffffff", PLATE="#dde2e5", EDGE="#98a2a9",
                  INK="#141a1e", LABEL="#1d252b", DIM="#4b565e", LEGEND="#1a2227", WELL="#f8fafb",
                  WELL_EDGE="#8f9aa2", SKIRT="#2b3237", RIM="#2b3237", SCALE="#3d474e", RULE="#a7b0b6",
                  SHADE=0.14, SCREW="#7d878e", ROCK="#eef1f3", ROCK_ON="#1d252b", ROCK_INK="#1d252b",
                  ROCK_ON_INK="#f4f8fa", VENT="#b3bcc2", ACC="#0e7f76", ACC_T="#0b6c64"),
    "night": dict(GLOW=2.2, METAL=("#30363b", "#22272b"), BRUSH="#ffffff", PLATE="#272c30", EDGE="#080a0b",
                  INK="#eef3f5", LABEL="#dde4e8", DIM="#aeb9c0", LEGEND="#e2e9ed", WELL="#070a0b",
                  WELL_EDGE="#000000", SKIRT="#15191c", RIM="#8f9ba4", SCALE="#bcc6cd", RULE="#474f55",
                  SHADE=0.55, SCREW="#939da5", ROCK="#1e2327", ROCK_ON="#d9e1e6", ROCK_INK="#dde4e8",
                  ROCK_ON_INK="#0d1215", VENT="#121518", ACC="#5fe3d6", ACC_T="#7aeee2"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# Today's settings (the shot): Single vocal, Split band, L/R, threshold −38 dB, range 6 dB,
# band 4.5 – 11.0 kHz, attack 1.0 ms, release 40 ms, lookahead 5 ms, link 100 %, sens 50 %.
THR, RANGE, LO, HI = -38.0, 6.0, 4500.0, 11000.0
KNEE, RATIO = 6.0, 100.0          # cantus_dsp::sibilus::{KNEE_DB, RATIO}
LEVEL_NOW = -30.6                  # the band level of the "s" on the glass


def cut_db(level):
    """Comprimo's gain_reduction_db as Sibilus calls it: ∞:1 (100) over a 6 dB knee centred on
    the threshold, capped at Range."""
    over = level - THR
    k = 1 - 1 / RATIO
    if over <= -KNEE / 2:
        gr = 0.0
    elif over < KNEE / 2:
        gr = k * (over + KNEE / 2) ** 2 / (2 * KNEE)
    else:
        gr = k * over
    return min(gr, RANGE)


CUT_NOW = cut_db(LEVEL_NOW)


def band(f, lo=LO, hi=HI):
    """|H| of the detection band: 24 dB/oct high-pass at lo and low-pass at hi (4th order)."""
    return 1 / math.sqrt(1 + (lo / f) ** 8) / math.sqrt(1 + (f / hi) ** 8)


def gain(f, cut=CUT_NOW, split=True):
    """Split band: y = x + (g − 1)·band(x); the FIR is linear-phase, so |G| = 1 + (g − 1)|H|."""
    g = 10 ** (-cut / 20)
    return 1 + (g - 1) * band(f) if split else g


def voice_db(f):
    """The spectrum of the last "s": the vowel's body low (formants at 300, 1 100, 2 600 Hz)
    under a broad noise hump centred near 7 kHz — the sibilance."""
    def hump(fc, q, lvl):
        x = math.log2(f / fc)
        return 10 ** (lvl / 10) * math.exp(-(x * q) ** 2)
    p = hump(300, 1.6, -34) + hump(1100, 1.8, -40) + hump(2600, 2.2, -44) + hump(7100, 0.9, -24)
    p += 10 ** (-66 / 10) * (1000 / f) ** 0.5
    return 10 * math.log10(p)


def history():
    """The detector's band level over the last 10 s (one value per 20 ms, oldest first): eight
    sibilants among the words; seeded, so the boards are the same every time."""
    rnd = random.Random(51)
    n = 500
    lv = [-58.0 + rnd.uniform(-1.5, 1.5) for _ in range(n)]
    words = [(12, 70), (95, 160), (180, 260), (285, 360), (380, 470), (480, 498)]
    for a, b in words:
        for i in range(a, b):
            lv[i] = -47 + 5 * math.sin((i - a) / 5.0) + rnd.uniform(-2, 2)
    esses = [(40, 14, -30.5), (120, 10, -33.0), (150, 8, -36.5), (215, 16, -29.5), (300, 12, -31.5),
             (330, 9, -35.0), (420, 15, -30.0), (488, 10, -31.0)]
    for c, wdt, pk in esses:
        for i in range(c - wdt, c + wdt):
            t = (i - c) / wdt
            lv[i] = max(lv[i], pk - 10 * t ** 4 + rnd.uniform(-0.8, 0.8))
    return lv, esses


LEVELS, ESSES = history()
CUTS = [cut_db(pk) for _, _, pk in ESSES]
EVENTS = sum(1 for c in CUTS if c >= 1.0)          # EVENT_ON_DB
AVG_CUT = sum(CUTS) / len(CUTS)
DEEPEST = max(CUTS)


# ------------------------------------------------------------------ parts
def brushed(s, x, y, w, h, r=6, seed=5):
    """Brushed silver (Material::Brushed): a soft vertical light and fine horizontal strokes."""
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(METAL[0], "#ffffff", 0.04)), (0.5, METAL[0]), (1, METAL[1])]))
    rnd = random.Random(seed)
    cp = s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>')
    s.open(clip=cp)
    yy = y + 1.0
    while yy < y + h:
        x0 = x + rnd.uniform(-40, w * 0.4)
        s.line(x0, yy, x0 + rnd.uniform(w * 0.3, w), yy, BRUSH if rnd.random() < 0.6 else "#000000", 0.6,
               op=rnd.uniform(0.02, 0.06 if THEME != "paper" else 0.12), cap="butt")
        yy += rnd.uniform(1.4, 2.6)
    s.close()
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke=EDGE, sw=1)
    s.line(x + r, y + 1.2, x + w - r, y + 1.2, "#ffffff", 0.9, op=0.16 if THEME != "paper" else 0.7)


def unit_plate(s, x, y, w, h, seed=5, screws=True):
    s.rect(x, y + 2, w, h, 6, fill="#000", op=SHADE)
    brushed(s, x, y, w, h, 6, seed)
    if screws:
        for sx, sy in ((x + 10, y + 10), (x + w - 10, y + 10), (x + 10, y + h - 10), (x + w - 10, y + h - 10)):
            screw(s, sx, sy, 3.6, SCREW)


def vents(s, x, y, w, n=9):
    """The rack's vents: short slots, dark, a lit lower lip."""
    for k in range(n):
        xx = x + k * (w / n)
        s.rect(xx, y, w / n - 6, 5, 2.5, fill=VENT)
        s.line(xx + 2, y + 5.3, xx + w / n - 8, y + 5.3, "#ffffff", 0.7, op=0.12 if THEME != "paper" else 0.6)


def legend(s, x, y, text, size=11.5, ink=None, anchor="start", track=0.12):
    """A screen-printed legend word: condensed capitals."""
    s.text(x, y, text, size, ink or LEGEND, COND, 600, anchor, track=track, upper=True)


def legend_rule(s, x, y, w, text, size=11.5):
    """A legend word and a printed rule to the section's end."""
    legend(s, x, y, text, size)
    tx = x + tw(text.upper(), size, COND, 600, 0.12) + 8
    s.line(tx, y - 4, x + w, y - 4, RULE, 1)


def value(s, cx, y, val, unit, size=12.5, ink=None, anchor="middle"):
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    tot = vw + (4 + uw if unit else 0)
    x0 = cx - tot / 2 if anchor == "middle" else (cx if anchor == "start" else cx - tot)
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, DIM, SANS, 500)


def vwell(s, cx, y, w, val, unit, h=22, size=12.5):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    value(s, cx, y + h / 2 + 4.5, val, unit, size)


def cap(s, cx, cy, r, v, default=0.0, ticks=11, ends=None, fs=11):
    """A machined cap (KnobShape::Cap): a knurled dark skirt with a lit rim (it stands off the
    brushed plate), a silver cap, one pointer line from the cap's centre to the skirt; the value
    as an ice-cyan arc on the printed scale."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if i in (0, ticks - 1, ticks // 2) else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.1)
    if ends:
        for txt, a in ((ends[0], ang(0)), (ends[1], ang(1))):
            lx, ly = pt(cx, cy, r + 15, a)
            s.text(lx, ly + 10, txt, fs, DIM, MONO, 500, "middle")
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.2, 2.4, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.35))]))
    n = int(r * 1.7)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 1.2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.14), 0.7, op=0.8)
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    cr = r * 0.62
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#f6f8f9"), (0.55, "#aab3ba"), (1, "#66707a")], cx=0.38, cy=0.3, r=0.85))
    s.circle(cx, cy, cr, fill="none", stroke="#ffffff", sw=0.6, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.12, a)
    x1, y1 = pt(cx, cy, r - 1.6, a)
    s.line(x0, y0, x1, y1, "#0d1114", max(1.8, r * 0.085))


def cell(s, cx, top, label, v, val, unit, r=21, default=0.0, ends=None):
    """A small cap's cell: the legend word, the cap, the value in its well."""
    legend(s, cx, top, label, 11.5, LABEL, "middle", 0.08)
    cy = top + 18 + r
    cap(s, cx, cy, r, v, default, ends=ends)
    vwell(s, cx, cy + r + 13, 72, val, unit)


def on_key():
    """The pressed paddle's face: a step off the bank's, tinted by the lamp."""
    return mix(mix(ROCK, "#000000", 0.28 if THEME != "paper" else 0.0), ACC, 0.14)


def rockers(s, x, y, w, h, labels, chosen, size=11.5):
    """A rocker bank (SwitchShape::Rocker): one paddle per choice; the chosen one is rocked in
    (shaded at its top), its lamp and its edge lit, its word at full ink."""
    n = len(labels)
    kw = (w - 3 * (n - 1)) / n
    for i, lab in enumerate(labels):
        kx = x + i * (kw + 3)
        on = i == chosen
        s.rect(kx, y + 1.5, kw, h, 3, fill="#000", op=0.35 if not on else 0.12)
        lx = kx + 10
        if on:
            face = on_key()
            s.rect(kx, y, kw, h, 3, fill=s.lin([(0, mix(face, "#000000", 0.22)), (0.45, face), (1, face)]))
            if GLOW:
                s.rect(kx - 1, y - 1, kw + 2, h + 2, 4, stroke=ACC, sw=4, op=0.20)
            s.rect(kx + 0.8, y + 0.8, kw - 1.6, h - 1.6, 2.6, stroke=ACC, sw=1.6)
            s.circle(lx, y + h / 2, 7, fill=s.rad([(0, ACC, 0.45), (1, ACC, 0)]))
            s.circle(lx, y + h / 2, 3.2, fill=ACC)
        else:
            s.rect(kx, y, kw, h, 3, fill=s.lin([(0, mix(ROCK, "#ffffff", 0.12)), (0.5, ROCK),
                                               (1, mix(ROCK, "#000000", 0.22))]), stroke=EDGE, sw=0.8)
            s.line(kx + 3, y + h / 2, kx + kw - 3, y + h / 2, "#000000", 0.7, op=0.22)
            s.circle(lx, y + h / 2, 2.6, fill=mix(ROCK, "#000000", 0.45))
        s.text(kx + 10 + (kw - 10) / 2, y + h / 2 + size * 0.36, lab, size, INK if on else ROCK_INK,
               SANS, 600 if on else 500, "middle")


def key(s, x, y, w, h, label, size=11.5):
    """A push key on the rack: brushed, a lit lower lip."""
    s.rect(x, y + 1.5, w, h, 3, fill="#000", op=0.35)
    s.rect(x, y, w, h, 3, fill=s.lin([(0, mix(ROCK, "#ffffff", 0.14)), (1, mix(ROCK, "#000000", 0.2))]),
           stroke=EDGE, sw=0.8)
    s.text(x + w / 2, y + h / 2 + size * 0.36, label, size, ROCK_INK, SANS, 600, "middle")


def menu(s, x, y, w, h, text, size=12):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 9, y + h / 2 + size * 0.36, text, size, INK, SANS, 500)
    cx, cy = x + w - 12, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def glass(s, x, y, w, h, r=4):
    """The phosphor window: a bezel, the dark glass, a faint scan texture, one sheen."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=mix(METAL[1], "#000000", 0.45))
    s.rect(x, y, w, h, r, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    s.rect(x, y, w, h * 0.4, r, fill=s.lin([(0, "#ffffff", 0.035), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ displays
def hatch(s, col, op=0.85, step=5, sw=1.1):
    """A diagonal hatch fill (the kit's stripe tile) for what the de-esser takes."""
    i = s.uid("ht")
    s.defs.append(f'<pattern id="{i}" width="{step}" height="{step}" patternUnits="userSpaceOnUse" '
                  f'patternTransform="rotate(45)"><rect width="{step}" height="{step}" fill="{col}" '
                  f'opacity="0.10"/><line x1="0" y1="0" x2="0" y2="{step}" stroke="{col}" stroke-width="{sw}" '
                  f'opacity="{op}"/></pattern>')
    return f"url(#{i})"


def bloom(s, pts, col, w=5):
    """Night's phosphor bloom: a soft wide stroke under the lit line (the kit's glow rings)."""
    if GLOW:
        s.poly(pts, stroke=col, sw=w + GLOW, op=0.22)


F0, F1 = 300.0, 20000.0


def spectrum(s, x, y, w, h):
    """The band window: input and output spectra of the last "s", the band the detector hears
    as a lit window with its edges as grips, what is taken hatched between the two curves."""
    glass(s, x, y, w, h)
    px0, px1 = x + 40, x + w - 12
    py0, py1 = y + 46, y + h - 46
    db0, db1 = -12.0, -66.0

    def fx(f):
        return px0 + (px1 - px0) * math.log(f / F0) / math.log(F1 / F0)

    def dy(db):
        return py0 + (py1 - py0) * (db - db0) / (db1 - db0)

    for db in (-24, -36, -48, -60):
        s.line(px0, dy(db), px1, dy(db), PGRID, 1)
        s.text(px0 - 6, dy(db) + 4, f"−{-db}", 11, P_DIM, MONO, 500, "end")
    s.text(px0 - 6, py1 + 14, "dB", 11, P_DIM, SANS, 500, "end")
    for f, lab in ((500, "500"), (1000, "1k"), (2000, "2k"), (5000, "5k"), (10000, "10k"), (20000, "20k")):
        s.line(fx(f), py0, fx(f), py1, PGRID_HI if lab in ("1k", "10k") else PGRID, 1)
        s.text(fx(f), py1 + 14, lab, 11, P_DIM, MONO, 500, "middle")
    # the window: the band's own response, 24 dB/oct each side
    fs = [F0 * (F1 / F0) ** (k / 240) for k in range(241)]
    win = [(fx(f), py1 - (py1 - py0) * band(f)) for f in fs]
    s.poly([(px0, py1)] + win + [(px1, py1)], fill=CYAN, op=0.13, closed=True)
    data_open(s)
    inp = [(fx(f), dy(max(db1, voice_db(f)))) for f in fs]
    out = [(fx(f), dy(max(db1, voice_db(f) + 20 * math.log10(gain(f))))) for f in fs]
    s.poly([(px0, py1)] + out + [(px1, py1)], fill=s.lin([(0, CYAN, 0.30), (1, CYAN, 0.03)]), closed=True)
    s.poly(inp + out[::-1], fill=hatch(s, CYAN), closed=True)
    s.poly(inp, stroke=IN_INK, sw=1.3)
    bloom(s, out, CYAN)
    s.poly(out, stroke=CYAN, sw=2)
    data_close(s)
    # the edges: grips on the glass, their values in wells on the axis
    for f in (LO, HI):
        gx = fx(f)
        s.line(gx, py0 - 4, gx, py1, CYAN_HI, 1.5)
        s.rect(gx - 6, py0 - 16, 12, 22, 3, fill=s.lin([(0, "#f3f6f7"), (1, "#8d979e")]), stroke="#0a1211", sw=0.8)
        for k in range(3):
            s.line(gx - 3.5, py0 - 10 + k * 4, gx + 3.5, py0 - 10 + k * 4, "#4c565c", 0.8)
    for f, val in ((LO, "4.5"), (HI, "11.0")):
        gx = fx(f)
        well(s, gx - 34, py1 + 20, 68, 20, 3, ground="#020807", edge="#000000")
        value_glass(s, gx, py1 + 34, val, "kHz")
    # the head: what each mark is, and the band's centre
    hx, hy = x + 12, y + 20
    for kind, word in (("in", "input"), ("out", "output"), ("cut", "taken"), ("win", "what the detector hears")):
        if kind == "in":
            s.line(hx, hy - 4, hx + 16, hy - 4, IN_INK, 1.6)
        elif kind == "out":
            s.line(hx, hy - 4, hx + 16, hy - 4, CYAN, 2.2)
        elif kind == "cut":
            s.rect(hx, hy - 9, 16, 10, 1.5, fill=hatch(s, CYAN), stroke=CYAN, sw=0.7)
        else:
            s.rect(hx, hy - 9, 16, 10, 1.5, fill=CYAN, op=0.30)
        s.text(hx + 21, hy, word, 11, P_INK if kind in ("out", "cut") else P_DIM, SANS, 500)
        hx += 21 + tw(word, 11, SANS, 500) + 14
    s.text(x + w - 12, hy, "7.1 kHz", 11.5, P_INK, MONO, 500, "end")
    s.text(x + w - 12 - tw("7.1 kHz", 11.5, MONO, 500) - 5, hy, "centre", 11, P_DIM, SANS, 500, "end")
    return fx


def value_glass(s, cx, y, val, unit):
    vw, uw = tw(val, 12, MONO, 500), tw(unit, 11, SANS, 500)
    x0 = cx - (vw + 4 + uw) / 2
    s.text(x0, y, val, 12, P_INK, MONO, 500)
    s.text(x0 + vw + 4, y, unit, 11, P_DIM, SANS, 500)


def bridge(s, x, y, w, h):
    """The broadcast meter bridge, across the rack: the band's level against the threshold, and
    the cut against Range — two bars, each on its own scale, its number at its end."""
    glass(s, x, y, w, h)
    mid = x + w * 0.56
    for name, x0, x1, vmin, vmax, ticks, val, mark, mark_ink, words in (
            ("Band", x + 74, mid - 96, -60.0, 0.0, (-60, -48, -36, -24, -12, 0), LEVEL_NOW, THR, THR_INK, "threshold"),
            ("Cut", mid + 60, x + w - 96, 0.0, 12.0, (0, 3, 6, 9, 12), CUT_NOW, RANGE, CYAN_HI, "range")):
        tx = lambda v: x0 + (x1 - x0) * (v - vmin) / (vmax - vmin)
        s.text(x0 - 58, y + 25, name, 12, P_INK, COND, 600, track=0.1, upper=True)
        s.rect(x0, y + 14, x1 - x0, 13, 2, fill="#020807")
        data_open(s)
        if name == "Band":
            s.rect(x0, y + 15, tx(mark) - x0, 11, 1, fill=IN_INK)
            if GLOW:
                s.rect(tx(mark) - 2, y + 11, tx(val) - tx(mark) + 4, 19, 3, fill=CYAN, op=0.22)
            s.rect(tx(mark), y + 15, tx(val) - tx(mark), 11, 1, fill=CYAN)
        else:
            if GLOW:
                s.rect(x0 - 2, y + 11, tx(val) - x0 + 4, 19, 3, fill=CYAN, op=0.22)
            s.rect(x0, y + 15, tx(val) - x0, 11, 1, fill=CYAN)
        data_close(s)
        for v in ticks:
            s.line(tx(v), y + 28, tx(v), y + 31, P_DIM, 1)
            lab = "0" if v == 0 else f"−{abs(v)}"
            s.text(tx(v), y + 43, lab, 11, P_DIM, MONO, 500, "middle")
        mx = tx(mark)
        s.line(mx, y + 9, mx, y + 29, mark_ink, 1.8)
        s.poly([(mx - 4.5, y + 6), (mx + 4.5, y + 6), (mx, y + 11)], fill=mark_ink, closed=True)
        value_glass(s, x1 + 50, y + 26, f"−{abs(val):.1f}", "dB")


def ribbon(s, x, y, w, h):
    """The last 10 s: the detector's band level, the threshold (dragged here, as today), every
    "s" that passed it lit."""
    glass(s, x, y, w, h)
    gx0, gx1 = x + 118, x + w - 34
    gy0, gy1 = y + 26, y + h - 8

    def dy(db):
        return gy0 + (gy1 - gy0) * (-20 - max(-60, min(-20, db))) / 40

    for db in (-20, -40, -60):
        s.line(gx0, dy(db), gx1, dy(db), PGRID, 1)
        s.text(x + w - 8, dy(db) + 4, f"−{-db}", 11, P_DIM, MONO, 500, "end")
    n = len(LEVELS)
    tx = lambda i: gx0 + (gx1 - gx0) * i / (n - 1)
    pts = [(tx(i), dy(v)) for i, v in enumerate(LEVELS)]
    data_open(s)
    s.poly([(gx0, gy1)] + pts + [(gx1, gy1)], fill=IN_INK, op=0.35, closed=True)
    ty = dy(THR)
    run = []
    for i, v in enumerate(LEVELS + [-99]):
        if v > THR:
            run.append((tx(min(i, n - 1)), dy(v)))
        elif run:
            if len(run) > 2:
                s.poly([(run[0][0], ty)] + run + [(run[-1][0], ty)], fill=CYAN, op=0.80, closed=True)
                bloom(s, run, CYAN, 4)
                s.poly(run, stroke=CYAN_HI, sw=1.2)
            run = []
    data_close(s)
    s.line(gx0, ty, gx1, ty, THR_INK, 1.4, dash="6 4")
    s.poly([(gx0 - 10, ty - 5), (gx0, ty), (gx0 - 10, ty + 5)], fill=THR_INK, closed=True)
    s.text(x + 12, ty - 4, "threshold", 11, THR_INK, SANS, 500)
    s.text(x + 12, ty + 10, "−38.0 dB", 11.5, P_INK, MONO, 500)
    s.text(x + 12, y + 17, "The last 10 s", 11.5, P_INK, SANS, 600)
    hx = gx0
    for lab, val in (("events", str(EVENTS)), ("average cut", f"{AVG_CUT:.1f} dB"),
                     ("deepest", f"{DEEPEST:.1f} dB")):
        s.text(hx, y + 17, lab, 11, P_DIM, SANS, 500)
        hx += tw(lab, 11, SANS, 500) + 6
        s.text(hx, y + 17, val, 11.5, P_INK, MONO, 500)
        hx += tw(val, 11.5, MONO, 500) + 22
    s.circle(x + w - 62, y + 13, 3.2, fill=CYAN)
    if GLOW:
        s.circle(x + w - 62, y + 13, 7, fill=s.rad([(0, CYAN, 0.5), (1, CYAN, 0)]))
    s.text(x + w - 54, y + 17, "Live", 11.5, P_INK, SANS, 600)


# ------------------------------------------------------------------ the boards
def option_a(theme="slate"):
    """«Ventana de la ese»: Threshold and Range at the left, the band window in the middle, the
    meter bridge at the right, the last 10 s under them, a lower unit of rockers and caps."""
    use(theme)
    s = frame(UNIT, METAL[1], theme=theme)
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, mix(METAL[1], "#000000", 0.35 if THEME != "paper" else 0.10)), (1, mix(METAL[1], "#000000", 0.5 if THEME != "paper" else 0.16))]))
    # the meter bridge across the top, then the upper unit
    bridge(s, 20, 48, 960, 50)
    unit_plate(s, 16, 106, 968, 236, seed=5)
    legend_rule(s, 34, 126, 196, "De-essing")
    legend(s, 86, 146, "Threshold", 12, LABEL, "middle", 0.10)
    cap(s, 86, 200, 42, (THR + 60) / 60, ends=("−60", "0"))
    vwell(s, 86, 256, 92, "−38.0", "dB", 24, 14)
    legend(s, 186, 146, "Range", 12, LABEL, "middle", 0.10)
    cap(s, 186, 200, 32, RANGE / 30, ends=("0", "30"))
    vwell(s, 186, 256, 78, "6.0", "dB", 24, 13)
    legend(s, 34, 298, "Key", 11.5, LABEL)
    menu(s, 76, 284, 154, 22, "Its own input")
    key(s, 34, 312, 196, 22, "Learn threshold")
    spectrum(s, 252, 116, 724, 216)
    # the ribbon
    ribbon(s, 20, 350, 960, 86)
    # lower unit
    unit_plate(s, 16, 444, 968, 164, seed=9)
    vents(s, 430, 452, 120, 8)
    legend(s, 34, 478, "Detection", 11.5, LABEL)
    rockers(s, 34, 485, 190, 28, ["Single vocal", "Allround"], 0)
    legend(s, 236, 478, "Stereo", 11.5, LABEL)
    rockers(s, 236, 485, 230, 28, ["L/R", "M/S", "Mid", "Side"], 0)
    legend(s, 34, 540, "What is turned down", 11.5, LABEL)
    rockers(s, 34, 547, 314, 28, ["Wide band", "Split high", "Split band"], 2)
    legend(s, 360, 540, "Hear", 11.5, LABEL)
    rockers(s, 360, 547, 212, 28, ["Output", "Trigger", "Removed"], 0)
    s.line(582, 464, 582, 592, RULE, 1)
    for cx, lab, v, val, unit, ends in ((624, "Attack", math.log(1.0 / 0.1) / math.log(500), "1.0", "ms", ("0.1", "50")),
                                        (703, "Release", math.log(40 / 5) / math.log(100), "40", "ms", ("5", "500")),
                                        (782, "Lookahead", 5 / 15, "5", "ms", ("0", "15")),
                                        (861, "Link", 1.0, "100", "%", ("0", "100")),
                                        (940, "Sensitivity", 0.5, "50", "%", ("0", "100"))):
        cell(s, cx, 478, lab, v, val, unit, 24)
    return s


def needle(s, x, y, w, h, title_, vmin, vmax, val, labels, mark=None, red_from=None, unit="dB"):
    """A needle meter (board B): a silver housing, a phosphor card, a scale arc, the needle."""
    s.rect(x - 8, y - 8, w + 16, h + 16, 10, fill=s.lin([(0, "#f0f3f5"), (0.5, "#9aa4ab"), (1, "#5c656c")]))
    glass(s, x, y, w, h, 6)
    cx, cy, R = x + w / 2, y + h * 1.05, h * 0.82
    a0, a1 = math.radians(212), math.radians(328)
    A = lambda v: a0 + (a1 - a0) * (v - vmin) / (vmax - vmin)
    s.path(arc(cx, cy, R, a0, a1), stroke=P_INK, sw=1.6)
    if red_from is not None:
        s.path(arc(cx, cy, R + 5, A(red_from), a1), stroke="#ff7b6b", sw=5)
    for v in labels:
        x0, y0 = pt(cx, cy, R, A(v))
        x1, y1 = pt(cx, cy, R + 10, A(v))
        s.line(x0, y0, x1, y1, P_INK, 1.4)
        lx, ly = pt(cx, cy, R + 22, A(v))
        s.text(lx, ly + 4, f"−{-v}" if v < 0 else str(v), 11, P_DIM, MONO, 500, "middle")
    if mark is not None:
        x0, y0 = pt(cx, cy, R - 12, A(mark))
        x1, y1 = pt(cx, cy, R + 2, A(mark))
        s.line(x0, y0, x1, y1, THR_INK, 3)
    data_open(s)
    x0, y0 = pt(cx, cy, 14, A(val))
    x1, y1 = pt(cx, cy, R + 4, A(val))
    s.line(x0, y0, x1, y1, CYAN, 2.4)
    data_close(s)
    s.circle(cx, y + h + 4, 16, fill="#1b2226")
    s.text(x + 14, y + 22, title_, 12, P_INK, COND, 600, track=0.12, upper=True)
    s.text(x + w - 14, y + 22, f"−{-val:.1f} {unit}" if val < 0 else f"{val:.1f} {unit}", 12.5, P_INK, MONO, 500, "end")


def option_b():
    """«Puente»: a broadcast meter bridge — the band's level and the cut on two needle meters —
    a slim band strip and the rack's rockers and caps."""
    use("slate")
    s = frame(UNIT, METAL[1])
    s.rect(0, TOP, W, BOT - TOP, fill=mix(METAL[1], "#000000", 0.4))
    unit_plate(s, 16, 46, 968, 250, seed=5)
    needle(s, 52, 76, 400, 190, "Band level", -60, 0, LEVEL_NOW, (-60, -50, -40, -30, -20, -10, 0), mark=THR, red_from=THR)
    needle(s, 548, 76, 400, 190, "Cut", -12, 0, -CUT_NOW, (-12, -9, -6, -3, 0), mark=-RANGE)
    unit_plate(s, 16, 304, 968, 124, seed=7)
    spectrum_strip(s, 34, 320, 640, 92)
    legend(s, 760, 332, "Threshold", 11.5, LABEL, "middle", 0.08)
    cap(s, 760, 372, 28, (THR + 60) / 60)
    vwell(s, 760, 404, 80, "−38.0", "dB")
    legend(s, 890, 332, "Range", 11.5, LABEL, "middle", 0.08)
    cap(s, 890, 372, 28, RANGE / 30)
    vwell(s, 890, 404, 80, "6.0", "dB")
    unit_plate(s, 16, 436, 968, 172, seed=9)
    legend(s, 34, 460, "Detection", 11.5, LABEL)
    rockers(s, 34, 466, 190, 28, ["Single vocal", "Allround"], 0)
    legend(s, 34, 516, "What is turned down", 11.5, LABEL)
    rockers(s, 34, 522, 260, 28, ["Wide band", "Split high", "Split band"], 2)
    legend(s, 34, 572, "Hear", 11.5, LABEL)
    rockers(s, 34, 578, 190, 22, ["Output", "Trigger", "Removed"], 0)
    for cx, lab, v, val, unit in ((420, "Attack", 0.37, "1.0", "ms"), (530, "Release", 0.45, "40", "ms"),
                                  (640, "Lookahead", 0.33, "5", "ms"), (750, "Link", 1.0, "100", "%"),
                                  (860, "Sensitivity", 0.5, "50", "%")):
        cell(s, cx, 466, lab, v, val, unit, 24)
    return s


def spectrum_strip(s, x, y, w, h):
    """Board B's slim band strip: the window's shape and the edges."""
    glass(s, x, y, w, h)
    fx = lambda f: x + 20 + (w - 40) * math.log(f / 1000) / math.log(20)
    fs = [1000 * 20 ** (k / 200) for k in range(201)]
    data_open(s)
    s.poly([(fx(1000), y + h - 24)] + [(fx(f), y + h - 24 - (h - 44) * band(f)) for f in fs] + [(fx(20000), y + h - 24)],
           fill=CYAN, op=0.35, closed=True)
    data_close(s)
    for f, lab in ((LO, "4.5 kHz"), (HI, "11.0 kHz")):
        s.line(fx(f), y + 10, fx(f), y + h - 24, CYAN_HI, 1.4)
        s.text(fx(f), y + h - 8, lab, 11.5, P_INK, MONO, 500, "middle")
    s.text(x + 14, y + 20, "Band", 11.5, P_INK, SANS, 600)


def spanish():
    """Every label of A in Spanish against the room it has on the board (px): the string, its
    width with the real font, the room."""
    out = []
    for st, size, w8, room, fam, tr in (
            ("Umbral", 12, 600, 110, COND, .10), ("Rango", 12, 600, 90, COND, .10), ("Banda", 12, 600, 58, COND, .1), ("Corte", 12, 600, 58, COND, .1),
            ("Su propia entrada", 12, 500, 154 - 26, SANS, 0), ("Clave", 11.5, 600, 40, COND, .12), ("Aprender umbral", 11.5, 600, 196 - 16, SANS, 0),
            ("Detección", 11.5, 600, 190, COND, .12), ("Voz sola", 11.5, 600, 93 - 14, SANS, 0),
            ("General", 11.5, 600, 93 - 14, SANS, 0), ("Estéreo", 11.5, 600, 230, COND, .12),
            ("I/D", 11.5, 600, 55 - 14, SANS, 0), ("Centro", 11.5, 600, 55 - 14, SANS, 0), ("Lados", 11.5, 600, 55 - 14, SANS, 0),
            ("Qué se baja", 11.5, 600, 290, COND, .12), ("Banda completa", 11.5, 600, 102.7 - 14, SANS, 0),
            ("Dividir agudos", 11.5, 600, 102.7 - 14, SANS, 0), ("Dividir banda", 11.5, 600, 102.7 - 14, SANS, 0),
            ("Escuchar", 11.5, 600, 190, COND, .12), ("Salida", 11.5, 600, 68.7 - 14, SANS, 0),
            ("Disparo", 11.5, 600, 68.7 - 14, SANS, 0), ("Quitado", 11.5, 600, 68.7 - 14, SANS, 0),
            ("Ataque", 11.5, 600, 88, COND, .08), ("Liberación", 11.5, 600, 88, COND, .08),
            ("Anticipación", 11.5, 600, 88, COND, .08), ("Enlace", 11.5, 600, 88, COND, .08),
            ("Sensibilidad", 11.5, 600, 88, COND, .08), ("Los últimos 10 s", 11.5, 600, 110, SANS, 0),
            ("umbral", 11, 500, 80, SANS, 0)):
        up = fam == COND
        out.append((st, round(tw(st.upper() if up else st, size, fam, w8, tr), 1), room))
    head = sum(21 + tw(w_, 11, SANS, 500) + 14 for w_ in ("entrada", "salida", "quitado", "lo que oye el detector"))
    out.append(("glass legend (4 marks)", round(head, 1), 576 - 24 - 80))
    rib = tw("eventos", 11, SANS, 500) + tw("corte medio", 11, SANS, 500) + tw("más hondo", 11, SANS, 500) + 180
    out.append(("ribbon head", round(rib, 1), 960 - 118 - 110))
    return out



def pairs():
    return [
        ("legend word on the brushed plate (light)", LEGEND, mix(METAL[0], "#ffffff", 0.04), "text"),
        ("legend word on the brushed plate (dark)", LEGEND, METAL[1], "text"),
        ("section legend on plate", LABEL, METAL[0], "text"),
        ("readings on plate", DIM, METAL[0], "text"), ("readings on plate (dark)", DIM, METAL[1], "text"),
        ("reading values on plate", INK, METAL[0], "text"),
        ("well value", INK, WELL, "text"), ("well unit", DIM, WELL, "text"),
        ("rocker word off", ROCK_INK, mix(ROCK, "#ffffff", 0.12), "text"),
        ("rocker word off (dark)", ROCK_INK, mix(ROCK, "#000000", 0.22), "text"),
        ("rocker word on", INK, on_key(), "text"),
        ("rocker word on (shaded top)", INK, mix(on_key(), "#000000", 0.22), "text"),
        ("on lamp and edge on the pressed paddle", ACC, on_key(), "ui"),
        ("on edge against the plate", ACC, METAL[0], "ui"), ("on edge against the plate (dark)", ACC, METAL[1], "ui"),
        ("menu word", INK, WELL, "text"),
        ("knob scale ticks", SCALE, METAL[0], "ui"), ("knob value arc", ACC, METAL[0], "ui"),
        ("knob value arc (dark)", ACC, METAL[1], "ui"), ("knob rim", RIM, METAL[0], "ui"),
        ("cap pointer on the silver cap", "#0d1114", "#aab3ba", "ui"),
        ("glass words", P_INK, GLASS_HI, "text"), ("glass dim words", P_DIM, GLASS_HI, "text"),
        ("glass axis words", P_DIM, GLASS, "text"),
        ("output curve", CYAN, GLASS_HI, "ui"), ("input curve", IN_INK, GLASS, "ui"),
        ("what is taken (hatch)", CYAN, GLASS, "ui"), ("edge line", CYAN_HI, GLASS, "ui"),
        ("threshold on the glass", THR_INK, GLASS_HI, "ui"), ("threshold word", THR_INK, GLASS_HI, "text"),
        ("ribbon: an s over the threshold", CYAN, GLASS_HI, "ui"), ("ribbon trace", IN_INK, GLASS, "decor"),
        ("ribbon trace against glass (its outline is the lit part)", mix(GLASS, IN_INK, 0.35), GLASS, "decor"),
        ("divider rule", RULE, METAL[1], "decor"),
    ]


TEXT = dict(
    hoy_es="Una historia clara en tres carriles (señal, reducción, detector), pero el resto es genérico: el "
           "espectro de la banda es pequeño y está abajo a la izquierda; umbral y rango son dos perillas más en "
           "una fila de nueve iguales; detección, estéreo, clave y escucha son tarjetas de botones sin jerarquía.",
    piel_es="Se conserva: el rack de radio en plata cepillada, tornillos y rejillas, la sibilancia un brillo "
            "cian hielo sobre fósforo, tapas de metal maquinado, teclas basculantes, leyenda serigrafiada en "
            "mayúsculas condensadas, lecturas en monoespaciada.",
    A_es="La banda que oye el detector es la protagonista: una ventana encendida sobre el espectro de la última "
         "«s», con sus dos bordes como agarraderas y sus valores debajo, y rayado lo que el de-esser le quita (la "
         "ley real: la banda de 24 dB/oct, la curva con rodilla de 6 dB hasta el Rango). Arriba, un puente de medidores de "
         "radio: la banda contra el umbral y el corte contra el rango, con sus números. A la izquierda del cristal, "
         "Umbral y Rango como grandes tapas, la clave y «Aprender umbral». Debajo, una cinta con los últimos 10 s: el "
         "nivel de la banda, el umbral para arrastrar y cada «s» encendida. Abajo, una unidad de teclas "
         "(detección, estéreo, qué se baja, escuchar) y cinco tapas pequeñas.",
    B_es="Un puente de medidores de radio: dos medidores grandes de aguja (nivel de la banda con el umbral en "
         "rojo, y el corte con el rango marcado), una tira con la banda y, debajo, el rack de teclas y tapas.",
    why_es="A enseña en un solo dibujo dónde oye el detector y qué quita, y deja el umbral a la vista en la "
           "cinta; B es vistosa, pero dos agujas dicen menos que el espectro y la banda queda en una tira.",
    fault_en="a clear history in three lanes, but the rest is generic: the band's spectrum is a small card at the "
             "lower left, Threshold and Range are two knobs in a row of nine equals, detection, stereo, key and "
             "listen are cards of buttons without hierarchy",
    A_en="«The s-window»: the band the detector hears is the hero — a lit window (its real 24 dB/oct response) on the "
         "phosphor spectrum of the last \"s\", its edges as grips with their values under them, what the de-esser "
         "takes hatched between input and output (the DSP's law: y = x + (g − 1)·band, g from the ∞:1 curve with a "
         "6 dB knee, capped at Range). Across the top a broadcast meter bridge (the band's level against the threshold, the cut against "
         "Range); at the glass's left Threshold and Range as big machined caps, the key and Learn threshold; under "
         "them one ribbon of the last 10 s with the threshold dragged on it and every \"s\" lit; below, a "
         "rack unit of rockers (detection, stereo, what is turned down, hear) and five small caps",
    B_en="«Bridge»: a broadcast meter bridge — two needle meters (the band's level with the threshold's red mark, "
         "the cut with Range marked) over a band strip and the rack's rockers and caps",
    why_en="A shows in one picture where the detector listens and what it takes, with the threshold to drag on the "
           "last 10 s; B is showy, but two needles say less than the spectrum",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 5, 4), score=8.4,
         changed=["First board: the band window as the hero, the heroes at its left, the meter bridge at its right, "
                  "the ribbon and the lower unit of rockers and caps"],
         still=["the dB label lay on the legend's first swatch", "the ribbon's scale labels crowded and its bumps "
                "were low", "the small caps' range words ran into their wells", "a caption under the rockers "
                "repeated what the glass shows"]),
    dict(n=2, lenses=(4, 5, 5, 5, 4), score=9.2,
         changed=["The glass's axis, the ribbon on its own range (−20 … −60 dB, two labels), the small caps without "
                  "end words over their wells, the caption under the rockers dropped (the spectrum shows it)",
                  "«centre 7.1 kHz» back on the glass, clear of the edge grips; the edge values in wells under their "
                  "grips", "Paper's shell in Paper; the dim ink on the brushed plate 5.0:1",
                  "Spanish measured with the real fonts: the processing bank widened for «Banda completa»"],
         still=["the glass, a column of meters at its right, a strip and a deck: Terminus's silhouette in this same "
                "batch", "«Removed» tight to its lamp"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Self-review — the 10 withdrawn for the silhouette: the meters became a broadcast meter bridge "
                  "across the top (the band's level against the threshold, the cut against Range — two bars, each on "
                  "its own scale, its mark over it), Threshold and Range beside a wider glass, the key named and "
                  "Learn threshold full width", "«Hear» widened, its words 3 px clear of their lamps",
                  "Every control of today's face is on A: detection, processing (as «What is turned down»), stereo, "
                  "listen, key, learn, threshold, range, both edges (grips and wells), attack, release, lookahead, "
                  "link, sensitivity; events, average, deepest, cut now, centre",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Threshold 84, Range 64, the "
                  "five caps 48 px; densest window 22 items at (40,198), the heroes column, against a median of 7 — "
                  "earned"],
         still=["nothing on the board I would change; for the code: the band's lit window and the cut's hatch from "
                "the unit's own band and curve, the events' lights from the classifier, the grips dragged as today's "
                "band card, Night's bloom as the kit's glow rings",
                "new strings: «What is turned down» (today «Processing»), «taken», «what the detector hears», «The "
                "last 10 s»"]),
    dict(n=4, lenses=(4, 5, 5, 5, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the four «on» rockers were near-white "
                  "plates in Slate (near-black in Paper), the brightest things on the face, seen before Threshold and "
                  "the lit window"],
         still=["say «on» with the pressed key, its lamp and a lit edge"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["An «on» rocker is the bank's own metal pressed in (shaded at its top, a trace of cyan), its lamp and "
                  "its edge lit, its word at full ink; the brightest things are now the glass, the bridge and the caps",
                  "The lamp and edge against the pressed key ≥ 3:1 and its word ≥ 4.5:1 in Slate, Paper and Night; "
                  "measure2 re-run: covered none, smallest text 11 px, knobs 84 / 64 / 48 px, densest 22 against 7"],
         still=["nothing on the board I would change; for the code: the band's lit window and the cut's hatch from "
                "the unit's own band and curve, the events' lights from the classifier, the grips dragged as today's "
                "band card, Night's bloom as the kit's glow rings",
                "new strings: «What is turned down» (today «Processing»), «taken», «what the detector hears», «The "
                "last 10 s»"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (16, 46, 520, 342), "Slate: el puente, umbral y rango"),
                     ("slate", (520, 46, 984, 342), "Slate: la ventana de la ese"),
                     ("paper", (16, 338, 984, 608), "Paper: la cinta y el rack"),
                     ("night", (250, 46, 984, 436), "Night: el fósforo")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")

if __name__ == "__main__":
    for st, w_, room in spanish():
        print(f"{'  ' if w_ <= room else '!!'} {st:26s} {w_:6.1f} / {room}")
