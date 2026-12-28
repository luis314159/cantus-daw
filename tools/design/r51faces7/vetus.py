"""Vetus (lo-fi, 1120 × 800) — round 51 faces, seventh batch (design only).

Its skin kept (kit/skin/side.rs VETUS): lacquer in the theme's slate, the music in a signal
red on a dark phosphor glass, the medium's band a warm cream, dial knobs (KnobShape::Dial),
bat toggles on every module, a badge, screws; the cassette (the owner's default object,
views/fx/vetus.rs VIEWS) and the spectrum «What comes out» (vetus_spectrum.rs).

A «Pletina» (pick): the deck reads left to right as the sound goes. On top, three windows:
    the cassette (its reels, label dated by Character, the level window) with the **wow and
    flutter drawn as pitch** under it (the last two seconds, from the module's law); in the
    middle **Character as the hero**, a big dial whose scale is the year it dates the tape
    (2026 at 0, a century back at 100 %: vetus.rs year_text), with Mix and Output; on the
    right «What comes out» with the band, the Nyquist and the quantiser's floor and its words
    in the legend (round 44's default placement, Settings ▸ Appearance keeps the on-curve one).
    Under them the six modules stand as **six columns in the signal's order** (bits, rate,
    wobble, age, noise, tone), each with its bat toggle and name, arrows between.
B «Tocadiscos»: the other object, the LP on its turntable, as the hero; the spectrum a strip
    beside it; the modules as two dense rows.

The state is today's shot: Character 35 % (1991), every module on; Bits 8, Rounding, no
dither; Rate 11.0 kHz, Raw; Wow 18 ct 0.50 Hz, Drift 50 %, Flutter 5 ct 9.00 Hz, no sync;
Dropouts 35 %, Wear 30 %; Crackle 45 %, Hiss 30 % (tape), Hum 20 % (50 Hz), Follow 0 %;
Tape, Low edge 60 Hz, High edge 9.0 kHz, Resonance 20 %; Mix 100 %, Output −2.9 dB.
Aged by Character (cantus_dsp::vetus aged()): 6.6 bits, Nyquist 3.86 kHz, band 105 Hz –
6.47 kHz, wow 25.7 ct, flutter 8.2 ct — the readings today's face prints.
"""
import math
import random

from common7 import frame, standard_sheets, data_open, data_close, tw as _tw
import common7 as _c7


def tw(text, *a, **k):
    return _tw(T(text), *a, **k)
from svgkit import MONO, SANS, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "vetus"
NAME_ES = "Vetus (lo-fi)"
DIRS = {"A": "«Pletina»", "B": "«Tocadiscos»"}
PICK = "A"
W, H = 1120, 800
TOP, BOT = 38, 776


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c7.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The glass is dark in every theme (Display::Phosphor, as today).
GLASS = "#170a0c"
GLASS_HI = "#24100f"
GRID = "#3a1d20"
GRID_HI = "#57292e"
G_INK = "#f6dfe2"
G_DIM = "#c79aa1"
RED = "#ff5a6e"          # the music, the noise floor, the Nyquist (the skin's accent on glass)
CREAM = "#f1dfb8"        # the medium's band (accent2 dark)
CASS = ("#2a2c31", "#17181c")

THEMES = {
    "slate": dict(GLOW=0, CASE=("#3a3f4c", "#30343f"), PLATE="#2d313d", HEAD="#343947", EDGE="#14171d",
                  LABEL="#e4e7ee", DIM="#b9bec9", INK="#f4f6f9", ACC="#e8566a", ACC_T="#ff8a98",
                  WELL="#1a1d24", WELL_EDGE="#000000", KEY="#454b59", KEY_ON="#a83a4b", KEY_ON_INK="#ffffff",
                  BODY="#4c5360", RIM="#8f98a6", POINTER="#f6f7f9", SCALE="#a7afbc", RULE="#4b5262",
                  SHADE=0.40, SCREW="#9099a6", OFF=0.45, AGED="#f1dfb8"),
    "paper": dict(GLOW=0, CASE=("#dbe1ee", "#cdd4e3"), PLATE="#c9cfdb", HEAD="#dce2ee", EDGE="#8892a4",
                  LABEL="#1b2230", DIM="#3c4656", INK="#111722", ACC="#b2263a", ACC_T="#a3192e",
                  WELL="#f6f8fb", WELL_EDGE="#8892a4", KEY="#e6eaf2", KEY_ON="#a8283c", KEY_ON_INK="#ffffff",
                  BODY="#fbfcfd", RIM="#4b5565", POINTER="#1b2230", SCALE="#4a5466", RULE="#97a1b2",
                  SHADE=0.12, SCREW="#8a93a2", OFF=0.45, AGED="#7a4a08"),
    "night": dict(GLOW=2.2, CASE=("#2b3a5b", "#22304c"), PLATE="#25314e", HEAD="#2a3757", EDGE="#0b1120",
                  LABEL="#dde4f0", DIM="#b0bccf", INK="#f0f4fa", ACC="#e8566a", ACC_T="#ff8a98",
                  WELL="#121a2c", WELL_EDGE="#000000", KEY="#36456a", KEY_ON="#a83a4b", KEY_ON_INK="#ffffff",
                  BODY="#4a5266", RIM="#8d98ac", POINTER="#f6f7f9", SCALE="#a3afc4", RULE="#3f4d70",
                  SHADE=0.55, SCREW="#8a95a8", OFF=0.45, AGED="#f1dfb8"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
CHAR, MIX, OUT = 0.35, 1.0, -2.9
YEAR = 2026 - round(CHAR * 100)          # vetus.rs year_text: 1991
BITS, BITS_MODE, DITHER = 8, 0, False
RATE_HZ, RATE_FILTER = 11_000.0, 0
WOW, WOW_RATE, DRIFT, FLUT, FLUT_RATE, SYNC = 18.0, 0.5, 0.5, 5.0, 9.0, False
DROP, WEAR = 0.35, 0.30
CRACKLE, HISS, HUM, FOLLOW, HISS_KIND, HUM_HZ = 0.45, 0.30, 0.20, 0.0, 0, 0
MEDIUM, LO, HI, RES = 0, 60.0, 9_000.0, 0.20
ON = [True] * 6

# Aged by Character (cantus_dsp::vetus VetusSettings::aged, oldest::*).
def _down(v, old, c):
    return v + (old - v) * c if old < v else v


def _up(v, old, c):
    return v + (old - v) * c if old > v else v


def _dlog(v, old, c):
    return v * 2 ** (math.log2(old / v) * c) if old < v else v


def _ulog(v, old, c):
    return v * 2 ** (math.log2(old / v) * c) if old > v else v


A_BITS = _down(BITS, 4.0, CHAR)                 # 6.6
A_NYQ = _dlog(RATE_HZ, 4_000.0, CHAR) / 2       # 3.86 kHz
A_LO = _ulog(LO, 300.0, CHAR)                   # 105 Hz
A_HI = _dlog(HI, 3_500.0, CHAR)                 # 6.47 kHz
A_RES = _up(RES, 0.5, CHAR)
A_WOW = _up(WOW, 40.0, CHAR)                    # 25.7 ct
A_FLUT = _up(FLUT, 14.0, CHAR)                  # 8.2 ct
FLOOR_DB = -44.5                                # today's printed floor for 6.5 bits
SR = 48_000.0


def tone_db(hz, lo=A_LO, hi=A_HI, res=A_RES, sr=SR):
    """cantus_dsp::vetus::tone_db for the Tape medium: two resonant sections (the edges, the
    same Q from Resonance) and the head bump (100 Hz, Q 1, +2.5 dB), exact at pre-warped
    frequencies."""
    def w(f):
        return math.tan(math.pi * min(max(f, 1e-3), 0.4999 * sr) / sr)
    at = w(hz)

    def section(fc, q, num):
        o = at / w(fc)
        nr, ni = num[0] - num[2] * o * o, num[1] * o
        dr, di = 1 - o * o, o / q
        return (nr * nr + ni * ni) / (dr * dr + di * di)
    q = 1 / math.sqrt(2) + 2.3 * res
    p = section(lo, q, (0, 0, 1)) * section(hi, q, (1, 0, 0))
    a = 2 ** (2.5 / 40 * math.log2(10))
    k = 1 / (1.0 * a)
    p *= section(100.0, 1 / k, (1, k * a * a, 1))
    return 10 * math.log10(max(p, 1e-30))


def pitch_ct(t):
    """Wow and flutter as heard (vetus_age.rs's law, in cents): the wow a slow sine at its
    rate with a share Drift wandering, the flutter a fast one; both aged by Character."""
    drift = 0.5 * math.sin(2 * math.pi * 0.11 * t + 2.6) + 0.5 * math.sin(2 * math.pi * 0.23 * t + 4.1)
    wow = A_WOW * ((1 - DRIFT) * math.sin(2 * math.pi * WOW_RATE * t) + DRIFT * drift)
    flut = A_FLUT * math.sin(2 * math.pi * FLUT_RATE * t + 0.7)
    return wow + flut


def lnorm(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))


def plate(s, x, y, w, h, r=6):
    """Material::Lacquer: a deep, even coat with a soft top sheen and a lit upper edge."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.rect(x + 1, y + 1, w - 2, min(28, h * 0.25), r, fill=s.lin([(0, "#ffffff", 0.06 if THEME != "paper" else 0.4),
                                                                   (1, "#ffffff", 0)]))


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.12, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.12, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def bat(s, x, y, on=True):
    """SwitchShape::Bat, small: a hex nut and its lever, up (on) or down (off)."""
    s.circle(x, y, 5.6, fill=s.lin([(0, "#dfe3e8"), (1, "#7d8590")]), stroke="#000", sw=0.6)
    s.circle(x, y, 2.6, fill="#3a3f47")
    tip = (x, y - 9) if on else (x, y + 9)
    s.line(x, y, *tip, "#e9ecf0", 3.2)
    s.circle(*tip, 2.6, fill="#f4f6f8", stroke="#6a717b", sw=0.6)


def head(s, x, y, w, name, on=True, lever=True):
    """A module's head: its bat (the module's switch), the name, a rule to the end."""
    tx = x
    if lever:
        bat(s, x + 6, y - 3, on)
        tx = x + 18
    caps(s, tx, y, name, 12, LABEL if on else mix(LABEL, PLATE, OFF))
    x0 = tx + caps_w(name, 12) + 8
    if x0 < x + w - 4:
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def dial(s, cx, cy, r, v, default=0.0, ticks=11, aged=None):
    """KnobShape::Dial: a printed tick ring, the value's arc from the default in the accent,
    the default's notch (where it is not an end), a turned body with a lit rim, a white line."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = i in (0, ticks // 2, ticks - 1)
        s.line(*pt(cx, cy, r + 4, a), *pt(cx, cy, r + (8.5 if big else 6.5), a), SCALE, 1.2 if big else 0.9)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.4, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 3.5, a), *pt(cx, cy, r + 10, a), INK, 2, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.22)), (0.7, BODY), (1, mix(BODY, "#000000", 0.3))],
                                   cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.62, fill="none", stroke=mix(BODY, "#000000", 0.25), sw=0.8, op=0.7)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.18, a), *pt(cx, cy, r - 2.5, a), POINTER, max(2.0, r * 0.1))
    if aged is not None and abs(aged - v) > 1e-3:
        mx, my = pt(cx, cy, r + 6.5, ang(aged))
        s.circle(mx, my, 3.4, fill=PLATE, stroke=AGED, sw=1.6)


def knob_cell(s, cx, top, lab, v, val, unit, r=22, ww=70, default=0.0, on=True, aged=None):
    s.text(cx, top + 10, lab, 12, LABEL if on else mix(LABEL, PLATE, OFF), SANS, 500, "middle")
    ky = top + 27 + r
    dial(s, cx, ky, r, v, default, aged=aged)
    vwell(s, cx, ky + r + 12, ww, val, unit)
    return ky + r + 33


def keys(s, x, y, w, h, labels, chosen, size=12, gap=4, rows=1):
    """Lamp keys (the skin's choice keys): the chosen one lit in the accent."""
    cols = math.ceil(len(labels) / rows)
    kw, kh = (w - gap * (cols - 1)) / cols, (h - gap * (rows - 1)) / rows
    for i, lab in enumerate(labels):
        kx, ky = x + (i % cols) * (kw + gap), y + (i // cols) * (kh + gap)
        on = chosen is not None and i in (chosen if isinstance(chosen, (set, tuple, list)) else (chosen,))
        if on:
            if GLOW:
                s.rect(kx - 2, ky - 2, kw + 4, kh + 4, 5, fill=ACC, op=0.16)
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.14)), (1, KEY_ON)]),
                   stroke=mix(KEY_ON, "#000000", 0.4), sw=0.8)
            ink = KEY_ON_INK
        else:
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.10)), (1, mix(KEY, "#000000", 0.12))]),
                   stroke=EDGE, sw=0.8)
            ink = LABEL
        s.text(kx + kw / 2, ky + kh / 2 + size * 0.36, lab, size, ink, SANS, 600 if on else 500, "middle")


def lever_key(s, x, y, w, h, lab, on, size=12):
    """A latching key with a small bat (Dither, Sync): the lever up when on."""
    s.rect(x, y, w, h, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.10)), (1, mix(KEY, "#000000", 0.12))]),
           stroke=EDGE, sw=0.8)
    bat(s, x + 13, y + h / 2 + 2, on)
    s.text(x + 24 + (w - 24) / 2, y + h / 2 + size * 0.36, lab, size, LABEL, SANS, 600 if on else 500, "middle",
           upper=True, track=0.04)


def sublabel(s, x, y, text):
    caps(s, x, y, text, 11, DIM, track=0.06)


def glass(s, x, y, w, h, r=5):
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, "#050304"), (1, mix(PLATE, "#000000", 0.55))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.35, r=0.9))


def bloom(s, pts, col, sw=1.6):
    if not GLOW:
        return
    for k, op in ((9, 0.07), (5, 0.14)):
        s.poly(pts, stroke=col, sw=sw + k, op=op)


def arrow(s, x, y):
    """The signal's way between two modules."""
    s.poly([(x - 4, y - 6), (x + 3, y), (x - 4, y + 6)], stroke=DIM, sw=2)


# ------------------------------------------------------------------ the cassette
def cassette(s, x, y, w):
    """The tape (vetus_cassette.rs): the shell, the label dated by Character and printed with
    the medium, the reels' packs through the window, the level window of the last second
    stepped by the bits, the tape past the head and the capstan."""
    h = w / 1.567
    s.rect(x, y + 3, w, h, 14, fill="#000", op=0.45)
    s.rect(x, y, w, h, 14, fill=s.lin([(0, CASS[0]), (1, CASS[1])]), stroke="#000", sw=1)
    s.rect(x + 2, y + 2, w - 4, h * 0.3, 12, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0)]))
    for sx, sy in ((x + 14, y + 14), (x + w - 14, y + 14), (x + 14, y + h - 14), (x + w - 14, y + h - 14)):
        screw(s, sx, sy, 4.6, "#8e949c")
    # the label
    lx, ly, lw, lh = x + w * 0.09, y + h * 0.1, w * 0.82, h * 0.58
    paper = mix("#e6cfa2", "#b69a68", WEAR * 0.5)
    s.rect(lx, ly, lw, lh, 3, fill=paper)
    s.rect(lx, ly + lh * 0.24, lw, lh * 0.1, 0, fill="#e9a3ad")
    s.text(lx + 10, ly + 17, "VETUS", 11.5, "#3a2a1c", COND, 600, track=0.06)
    s.text(lx + lw - 10, ly + 17, "A", 11.5, "#3a2a1c", COND, 600, "end")
    # the window and the reels' packs
    wx, wy, ww, wh = lx + lw * 0.17, ly + lh * 0.38, lw * 0.66, lh * 0.40
    s.rect(wx, wy, ww, wh, 3, fill="#0b0b0d")
    cp = s.clip(f'<rect x="{wx:.1f}" y="{wy:.1f}" width="{ww:.1f}" height="{wh:.1f}" rx="3"/>')
    s.open(clip=cp)
    for k, (cx, pack) in enumerate(((wx + ww * 0.22, 0.78), (wx + ww * 0.78, 0.58))):
        cy = wy + wh * 0.5
        s.circle(cx, cy, wh * pack, fill="#6b4529", op=0.95)
        s.circle(cx, cy, wh * 0.28, fill="#f3f1ec")
        s.circle(cx, cy, wh * 0.17, fill="#141416")
        for j in range(6):
            a = j * math.pi / 3 + k * 0.4
            s.line(*pt(cx, cy, wh * 0.07, a), *pt(cx, cy, wh * 0.16, a), "#f3f1ec", 1.6)
    s.close()
    s.text(lx + lw / 2, ly + lh - 6, f"Tape · {YEAR}", 11, "#3a2a1c", SANS, 600, "middle")
    # the level window: the last second as the tape holds it, stepped by the bits
    bx, by, bw, bh = x + w * 0.2, y + h * 0.73, w * 0.6, h * 0.11
    s.rect(bx, by, bw, bh, 2, fill="#0b0b0d")
    rnd = random.Random(5)
    data_open(s)
    steps = 2 ** int(A_BITS)
    pts_u, pts_d = [], []
    for i in range(61):
        t = i / 60
        lv = 0.45 + 0.4 * abs(math.sin(t * 9.0)) * (0.6 + 0.4 * rnd.random())
        lv = round(lv * 6) / 6  # stepped by the quantiser (drawn at a visible scale)
        xx = bx + 4 + (bw - 8) * t
        pts_u.append((xx, by + bh / 2 - lv * bh * 0.42))
        pts_d.append((xx, by + bh / 2 + lv * bh * 0.42))
    s.poly(pts_u + pts_d[::-1], fill="#c45464", op=0.9, closed=True, join="miter")
    data_close(s)
    # the tape path: guides, head, capstan and roller
    ty = y + h * 0.9
    s.line(x + w * 0.12, ty, x + w * 0.88, ty, "#7a5a3a", 1.4)
    for gx in (x + w * 0.12, x + w * 0.88):
        s.circle(gx, ty, 6, fill="#d9dde2", stroke="#000", sw=0.6)
    s.rect(x + w * 0.46, ty - 9, w * 0.08, 14, 2, fill="#cfd3d8", stroke="#000", sw=0.6)
    s.circle(x + w * 0.7, ty, 9, fill="#1b1c1f", stroke="#4a4d52", sw=1)
    return h


def pitch_trace(s, x, y, w, h):
    """Wow and flutter drawn as what they do: the pitch over the last two seconds, cents."""
    s.text(x, y + 11, "WOW AND FLUTTER · LAST 2 S", 11, G_DIM, SANS, 600, track=0.06)
    s.text(x, y + 27, f"aged: wow {A_WOW:.1f} · flutter {A_FLUT:.1f} ct", 11, G_INK, MONO, 500)
    py0, py1 = y + 38, y + h - 6
    mid = (py0 + py1) / 2
    k = (py1 - py0) / 2 / 40.0
    px0 = x + 30
    for c in (40, 0, -40):
        yy = mid - c * k
        s.line(px0, yy, x + w, yy, GRID_HI if c == 0 else GRID, 1)
        s.text(px0 - 5, yy + 4, f"{c:+d}" if c else "0", 11, G_DIM, MONO, 500, "end")
    pts = [(px0 + (x + w - px0) * i / 400, mid - pitch_ct(2.0 * i / 400) * k) for i in range(401)]
    data_open(s)
    bloom(s, pts, RED, 1.4)
    s.poly(pts, stroke=RED, sw=1.4)
    data_close(s)


# ------------------------------------------------------------------ what comes out
def spectrum(s, x, y, w, h, titled=True):
    """«What comes out» (vetus_spectrum.rs): the input faint, the output filled, the medium's
    band on its own scale with its edges' rings, the converter's Nyquist with the fold-back
    hatched past it (Raw), the quantiser's floor dashed. The tags sit in the legend (round 44's
    default; the on-curve placement stays a setting)."""
    glass(s, x, y, w, h)
    if titled:
        s.text(x + 12, y + 18, "WHAT COMES OUT", 11, G_DIM, SANS, 600, track=0.08)
    # legend: the band, the floor (the Nyquist's words sit at its marker)
    ly = y + (38 if titled else 20)
    s.line(x + 12, ly - 4, x + 28, ly - 4, CREAM, 2)
    s.text(x + 33, ly, f"Tape {A_LO:.0f} Hz – {A_HI / 1000:.1f} kHz · aged by Character", 11, G_INK, SANS, 500)
    s.line(x + 12, ly + 13, x + 28, ly + 13, RED, 1.6, dash="4 3")
    s.text(x + 33, ly + 17, "Noise 6.5 bits", 11, G_INK, SANS, 500)
    px0, px1 = x + 40, x + w - 12
    py0, py1 = y + (76 if titled else 58), y + h - 24

    def fx(f):
        return px0 + (px1 - px0) * math.log(f / 20) / math.log(1000)

    def dy(db):
        return py0 + (py1 - py0) * (-db) / 96.0

    def ry(db):  # the band's own scale: 0 dB near the top
        return min(py1, py0 + 22 - db * 2.6)
    for f in (100, 1000, 10000):
        s.line(fx(f), py0, fx(f), py1, GRID_HI, 0.9)
        s.text(fx(f), py1 + 15, {100: "100", 1000: "1k", 10000: "10k"}[f], 11, G_DIM, MONO, 500, "middle")
    for f in (50, 200, 500, 2000, 5000):
        s.line(fx(f), py0, fx(f), py1, GRID, 0.7)
    for db in (0, -24, -48, -72, -96):
        s.line(px0, dy(db), px1, dy(db), GRID, 0.7)
        s.text(px0 - 5, dy(db) + 4, "0" if db == 0 else f"−{-db}", 11, G_DIM, MONO, 500, "end")
    # past the Nyquist: hatched where it folds back (Raw)
    nx = fx(A_NYQ)
    cp = s.clip(f'<rect x="{nx:.1f}" y="{py0}" width="{px1 - nx:.1f}" height="{py1 - py0}"/>')
    s.open(clip=cp)
    for i in range(-40, 60):
        x0 = nx + i * 7
        s.line(x0, py1, x0 + (py1 - py0), py0, RED, 0.7, op=0.22)
    s.close()
    # the spectra
    rnd = random.Random(11)
    fs = [20 * 1000 ** (i / 220) for i in range(221)]
    base = []
    for f in fs:
        lv = -28 - 7.5 * max(0.0, math.log2(f / 220)) - 10 * max(0.0, math.log2(70 / f))
        lv += 4 * math.sin(math.log(f) * 7.3) + rnd.uniform(-4, 4)
        base.append(lv)
    out = []
    for f, lv in zip(fs, base):
        o = lv + tone_db(f) - 2.9
        if f > A_NYQ:
            o -= 10 * math.log2(f / A_NYQ) + 3
        out.append(max(o, -96))
    data_open(s)
    s.poly([(fx(f), dy(v)) for f, v in zip(fs, base)], stroke=G_INK, sw=0.8, op=0.32)
    pts = [(fx(f), dy(v)) for f, v in zip(fs, out)]
    s.poly(pts + [(pts[-1][0], py1), (pts[0][0], py1)], fill=RED, op=0.24, closed=True)
    bloom(s, pts, RED, 1.3)
    s.poly(pts, stroke=RED, sw=1.3)
    band = [(fx(f), ry(tone_db(f))) for f in fs]
    s.poly(band, stroke=CREAM, sw=1.5, op=0.95)
    for f in (A_LO, A_HI):
        bx, by = fx(f), ry(tone_db(f))
        s.circle(bx, by, 5, fill="none", stroke=CREAM, sw=1.3)
        s.circle(bx, by, 1.8, fill=CREAM)
    s.line(px0, dy(FLOOR_DB), px1, dy(FLOOR_DB), RED, 1.3, dash="5 4")
    s.line(nx, py0, nx, py1, RED, 1.4)
    data_close(s)
    s.circle(nx, py0, 3.4, fill=RED)
    s.text(px0 - 5, dy(FLOOR_DB) - 5, "−44.5", 11, ACC_T if THEME != "paper" else "#ff8a98", MONO, 500, "end")
    s.text(nx - 6, py0 - 6, f"Nyquist {A_NYQ / 1000:.1f} kHz · aged by Character", 11, G_INK, SANS, 500, "end")


# ------------------------------------------------------------------ A «Pletina»
COLS = [("Bits", 130), ("Sample rate", 148), ("Wow and flutter", 224), ("Age", 90), ("Noise", 220),
        ("Tone", 214)]
# Where Character takes each setting it ages (VetusSettings::aged), on the knob's own law.
AGED_V = dict(bits=lin(A_BITS, 1, 24), rate=lnorm(2 * A_NYQ, 1000, 48000), wow=A_WOW / 100, flut=A_FLUT / 30,
              drop=_up(DROP, 0.8, CHAR), wear=_up(WEAR, 0.8, CHAR), crackle=_up(CRACKLE, 0.8, CHAR),
              hiss=_up(HISS, 0.6, CHAR), lo=lnorm(A_LO, 20, 2000), hi=lnorm(A_HI, 500, 20000), res=A_RES)


def modules(s, top, bot, xs_out=None):
    """The six modules as six columns in the signal's order, an arrow between each."""
    x = 12
    xs = []
    for i, (name, w) in enumerate(COLS):
        plate(s, x, top, w, bot - top)
        head(s, x + 10, top + 22, w - 20, name, ON[i])
        xs.append((x, w))
        if i < len(COLS) - 1:
            arrow(s, x + w + 7, top + 18)
        x += w + 14
    A = AGED_V
    # Bits
    x, w = xs[0]
    knob_cell(s, x + w / 2, top + 34, "Bits", lin(BITS, 1, 24), "8", "bits", default=lin(8, 1, 24), aged=A["bits"])
    sublabel(s, x + 12, top + 156, "Quantiser")
    keys(s, x + 12, top + 162, w - 24, 80, ["Rounding", "Truncation", "μ-law"], BITS_MODE, rows=3)
    lever_key(s, x + 12, top + 250, w - 24, 26, "Dither", DITHER)
    # Sample rate
    x, w = xs[1]
    knob_cell(s, x + w / 2, top + 34, "Rate", lnorm(RATE_HZ, 1000, 48000), "11.0", "kHz",
              default=lnorm(12000, 1000, 48000), aged=A["rate"])
    sublabel(s, x + 12, top + 156, "Converter")
    sublabel(s, x + 12, top + 169, "filters")
    keys(s, x + 12, top + 175, w - 24, 80, ["Raw", "Filtered", "Smoothed"], RATE_FILTER, rows=3)
    # Wow and flutter: the wow's three over the flutter's two and Sync
    x, w = xs[2]
    c = [x + 38, x + 108, x + w - 40]
    knob_cell(s, c[0], top + 34, "Wow", WOW / 100, "18", "ct", r=21, ww=62, default=0.12, aged=A["wow"])
    knob_cell(s, c[1], top + 34, "Wow rate", lnorm(WOW_RATE, 0.05, 5), "0.50", "Hz", r=21, ww=62, default=0.5)
    knob_cell(s, c[2], top + 34, "Drift", DRIFT, "50", "%", r=21, ww=62, default=0.5)
    knob_cell(s, c[0], top + 146, "Flutter", FLUT / 30, "5", "ct", r=21, ww=62, default=4 / 30, aged=A["flut"])
    knob_cell(s, c[1], top + 146, "Flutter rate", lnorm(FLUT_RATE, 2, 30), "9.00", "Hz", r=21, ww=62,
              default=lnorm(9, 2, 30))
    lever_key(s, c[2] - 38, top + 196, 76, 26, "Sync", SYNC, size=11)
    # Age
    x, w = xs[3]
    knob_cell(s, x + w / 2, top + 34, "Dropouts", DROP, "35", "%", r=21, ww=62, default=0.3, aged=A["drop"])
    knob_cell(s, x + w / 2, top + 146, "Wear", WEAR, "30", "%", r=21, ww=62, default=0.3, aged=A["wear"])
    # Noise
    x, w = xs[4]
    c1, c2 = x + 52, x + w - 52
    knob_cell(s, c1, top + 34, "Crackle", CRACKLE, "45", "%", r=21, ww=62, default=0.35, aged=A["crackle"])
    knob_cell(s, c2, top + 34, "Hiss", HISS, "30", "%", r=21, ww=62, default=0.25, aged=A["hiss"])
    knob_cell(s, c1, top + 146, "Hum", HUM, "20", "%", r=21, ww=62, default=0.0)
    knob_cell(s, c2, top + 146, "Follow", FOLLOW, "0", "%", r=21, ww=62, default=0.0)
    hw = (w - 24 - 10) / 2
    sublabel(s, x + 12, top + 262, "Hiss of")
    keys(s, x + 12, top + 268, hw, 24, ["Tape", "Vinyl"], HISS_KIND, size=11, gap=3)
    sublabel(s, x + 22 + hw, top + 262, "Mains")
    keys(s, x + 22 + hw, top + 268, hw, 24, ["50 Hz", "60 Hz"], HUM_HZ, size=11, gap=3)
    # Tone: the medium's keys beside Resonance, the two edges under them
    x, w = xs[5]
    sublabel(s, x + 12, top + 44, "Medium")
    keys(s, x + 12, top + 50, 124, 56, ["Tape", "Radio", "Telephone", "Gramophone"], MEDIUM, rows=2, size=11)
    knob_cell(s, x + w - 38, top + 34, "Resonance", RES, "20", "%", r=21, ww=62, default=0.2, aged=A["res"])
    knob_cell(s, x + 55, top + 146, "Low edge", lnorm(LO, 20, 2000), "60", "Hz", r=21, ww=62,
              default=lnorm(50, 20, 2000), aged=A["lo"])
    knob_cell(s, x + w - 55, top + 146, "High edge", lnorm(HI, 500, 20000), "9.0", "kHz", r=21, ww=62,
              default=lnorm(12000, 500, 20000), aged=A["hi"])
    return xs


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[0], theme=theme)
    case(s)
    y0, y1 = 46, 466
    # the cassette
    plate(s, 12, y0, 440, y1 - y0)
    head(s, 24, y0 + 22, 416, "The cassette", lever=False)
    glass(s, 22, y0 + 34, 420, y1 - y0 - 42)
    s.text(34, y0 + 56, "4.76 cm/s · speed −20 ct", 12, "#ff8a98", SANS, 500)
    cassette(s, 67, y0 + 70, 330)
    pitch_trace(s, 34, y0 + 302, 396, 108)
    # Character, the hero
    plate(s, 462, y0, 196, y1 - y0)
    head(s, 474, y0 + 22, 172, "Character", lever=False)
    cx, cy, r = 560, 166, 52
    dial(s, cx, cy, r, CHAR, 0.0)
    for v, lab in ((0.0, "2026"), (0.5, "1976"), (1.0, "1926")):
        lx, ly = pt(cx, cy, r + 21, ang(v))
        s.text(lx + (-8 if v == 0 else 8 if v == 1 else 0), ly + (8 if v != 0.5 else 0), lab, 11, DIM, MONO, 500,
               "middle")
    vwell(s, cx, 240, 76, "35", "%", size=13)
    s.text(cx, 292, str(YEAR), 22, INK, MONO, 500, "middle")
    s.text(cx, 309, "the tape's year", 11, DIM, SANS, 500, "middle")
    s.circle(cx - 66, 329, 3.4, fill=PLATE, stroke=AGED, sw=1.6)
    s.text(cx - 58, 333, "where it takes", 11, DIM, SANS, 500)
    s.text(cx - 58, 347, "each setting", 11, DIM, SANS, 500)
    knob_cell(s, cx - 46, 360, "Mix", 1.0, "100", "%", r=20, ww=64, default=1.0)
    knob_cell(s, cx + 46, 360, "Output", lin(OUT, -24, 24), "−2.9", "dB", r=20, ww=64, default=0.5)
    # what comes out
    plate(s, 668, y0, 440, y1 - y0)
    head(s, 680, y0 + 22, 416, "What comes out", lever=False)
    spectrum(s, 678, y0 + 34, 420, y1 - y0 - 42, titled=False)
    modules(s, 476, 770)
    return s


# ------------------------------------------------------------------ B «Tocadiscos»
def turntable(s, x, y, w, h):
    """The other object (vetus_record.rs): the LP on its platter, off its spindle by the wow,
    the groove the music, the label yellowed and dated, the arm on the record."""
    s.rect(x, y, w, h, 8, fill=s.lin([(0, "#2a2320"), (1, "#15110f")]), stroke="#000", sw=1)
    cx, cy, R = x + w * 0.44, y + h * 0.52, min(w, h) * 0.42
    s.circle(cx, cy, R + 8, fill="#3b3d42")
    for i in range(72):
        a = 2 * math.pi * i / 72
        s.circle(*pt(cx, cy, R + 4, a), 1.1, fill="#8e939a")
    ox, oy = cx + 3, cy - 2  # off its spindle by the wow
    s.circle(ox, oy, R, fill="#0b0b0c")
    data_open(s)
    rnd = random.Random(3)
    for k in range(26):
        rr = R * (0.38 + 0.6 * k / 26)
        s.circle(ox, oy, rr, fill="none", stroke="#2c2c30", sw=0.8 + rnd.random() * 0.9, op=0.9)
    s.path(arc(ox, oy, R * 0.8, -1.2, 0.9), stroke="#c45464", sw=2.2, op=0.8)
    data_close(s)
    s.circle(ox, oy, R * 0.32, fill=mix("#e6cfa2", "#b69a68", 0.3))
    s.circle(ox, oy, R * 0.32 - 4, fill="none", stroke="#e9a3ad", sw=3)
    s.text(ox, oy - 6, "VETUS", 12, "#3a2a1c", COND, 600, "middle", track=0.06)
    s.text(ox, oy + 12, f"Tape · {YEAR}", 11, "#3a2a1c", SANS, 600, "middle")
    s.circle(ox, oy, 4, fill="#cfd3d8")
    px, py = x + w - 36, y + 40
    s.circle(px, py, 16, fill="#55595f", stroke="#000", sw=1)
    s.line(px, py, ox + R * 0.62, oy - R * 0.38, "#c9ced4", 5)
    s.rect(ox + R * 0.62 - 9, oy - R * 0.38 - 5, 18, 12, 2, fill="#d9dde2")


def option_b():
    use("slate")
    s = frame(UNIT, CASE[0])
    case(s)
    plate(s, 12, 46, 520, 420)
    head(s, 24, 68, 496, "The record", lever=False)
    turntable(s, 22, 82, 500, 376)
    plate(s, 542, 46, 566, 250)
    head(s, 554, 68, 542, "What comes out", lever=False)
    spectrum(s, 552, 80, 546, 208, titled=False)
    plate(s, 542, 306, 566, 160)
    head(s, 554, 328, 542, "Character", lever=False)
    knob_cell(s, 626, 336, "Character", CHAR, "35", "%", r=24, default=0.0)
    s.text(704, 392, str(YEAR), 22, INK, MONO, 500)
    s.text(704, 410, "the tape's year", 11, DIM, SANS, 500)
    knob_cell(s, 900, 336, "Mix", 1.0, "100", "%", r=20, default=1.0)
    knob_cell(s, 1020, 336, "Output", lin(OUT, -24, 24), "−2.9", "dB", r=20, default=0.5)
    modules(s, 476, 770)
    return s


# ------------------------------------------------------------------ contrast pairs
def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit key word", KEY_ON_INK, KEY_ON, "text"), ("key word", LABEL, KEY, "text"),
        ("accent arc on plate", ACC, PLATE, "ui"), ("knob rim on plate", RIM, PLATE, "ui"),
        ("default notch on plate", INK, PLATE, "ui"), ("aged mark on plate", AGED, PLATE, "ui"),
        ("scale ticks on plate", SCALE, PLATE, "ui"), ("arrow on case", DIM, CASE[0], "ui"),
        ("glass words", G_INK, GLASS, "text"), ("glass scale", G_DIM, GLASS, "text"),
        ("readout on glass", "#ff8a98", GLASS, "text"), ("music on glass", RED, GLASS, "ui"),
        ("band on glass", CREAM, GLASS, "ui"), ("grid on glass", GRID_HI, GLASS, "decor"),
        ("off module name", mix(LABEL, PLATE, OFF), PLATE, "decor"),
    ]


TEXT = dict(
    hoy_es="Una casete con carácter y su espectro «Lo que sale» arriba, Carácter en una columna casi vacía a la "
           "derecha y los seis módulos en dos filas de tarjetas de anchos desiguales, con perillas pequeñas y huecos.",
    piel_es="Se conserva: laca en el pizarra del tema, la música en rojo señal sobre un cristal de fósforo oscuro, la "
            "banda del medio en crema, perillas de dial, palancas en cada módulo, tornillos; la casete (el objeto que "
            "elegiste por defecto) y las etiquetas en la leyenda (tu elección de la ronda 44, configurable).",
    A_es="La pletina se lee de izquierda a derecha como va el sonido. Arriba tres ventanas: la casete con el lloro y "
         "el trémolo dibujados como afinación (los dos últimos segundos, de la ley del módulo); en medio Carácter "
         "como protagonista, un dial grande cuya escala es el año que fecha la cinta (2026 en 0, un siglo atrás en "
         "100 %), con Mezcla y Salida; a la derecha «Lo que sale» con la banda, el Nyquist y el suelo del "
         "cuantizador y sus palabras en la leyenda. Debajo, los seis módulos como seis columnas en el orden de la "
         "señal, cada una con su palanca y una flecha a la siguiente; en cada perilla que Carácter envejece, un "
         "círculo hueco marca adónde la lleva.",
    B_es="El otro objeto, el disco en su tornamesa, como protagonista; el espectro en una franja al lado; Carácter, "
         "Mezcla y Salida en una placa; los módulos debajo.",
    why_es="A enseña qué hace Carácter a cada ajuste (el año grande, la marca en cada perilla) y ordena los módulos "
           "como va la señal; B se luce con el disco pero el espectro queda pequeño.",
    fault_en="a cassette with character and its spectrum on top, Character in an almost empty column at the right, "
             "the six modules in two rows of unequal cards with small knobs and gaps",
    A_en="«Deck»: read left to right as the sound goes — the cassette with wow and flutter drawn as pitch (the last "
         "two seconds, from the module's law); Character the hero in the middle, a big dial whose scale is the year "
         "it dates the tape (2026 at 0, a century back at 100 %), Mix and Output under it; «What comes out» with the "
         "band, the Nyquist and the floor, their words in the legend (round 44's default); below, the six modules as "
         "six columns in the signal's order, each with its bat and an arrow to the next; on every knob Character "
         "ages, a hollow mark shows where it takes the setting",
    B_en="«Turntable»: the other object, the LP on its platter, as the hero; the spectrum a strip beside it; "
         "Character, Mix and Output on a plate; the modules below",
    why_en="A shows what Character does to each setting (the year large, the mark on each knob) and orders the "
           "modules as the signal goes; B shows off the record but leaves the spectrum small",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: three windows on top (the cassette with the pitch of wow and flutter, Character as "
                  "a year dial, What comes out), the six modules as columns in the signal's order"],
         still=["the reels' packs spilled out of the cassette's window", "the pitch scale's −40 cut by the glass",
                "uneven columns: Age and Rate half empty while Wow and Noise were crammed in three rows"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the reels' packs clipped to the cassette's window; the pitch trace's scale inside its glass, its "
                  "head printing the aged wow and flutter (25.7 · 8.2 ct)",
                  "columns re-laid: Wow's five knobs and Sync in two rows of three, Tone's three knobs in one row, "
                  "Noise's Hiss of and Mains side by side; the module row 294 px tall, the windows 420",
                  "on every knob Character ages, a hollow mark where it takes the setting (VetusSettings::aged): "
                  "Bits 6.6, Rate 7.7 kHz, Wow 25.7 ct, Flutter 8.2 ct, Dropouts 51 %, Wear 48 %, Crackle 57 %, Hiss "
                  "41 %, Low edge 105 Hz, High edge 6.5 kHz, Resonance 31 %; its key under the year",
                  "today's words kept: «Converter filters», «50 Hz» / «60 Hz»",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 40–44 px, Character "
                  "104 px (the two 57–76 px «knobs» are the cassette's reels); densest 200 × 200 28 items against "
                  "a median of 5 (Age and Noise side by side: their knobs, wells and aged marks) — earned"],
         still=["compare with today mark by mark before scoring 10"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["compared with today's 200 % shot, mark by mark: «4.76 cm/s · speed −20 ct»; the cassette dated "
                  "«Tape · 1991» with its level window; What comes out — the input faint, the output filled, the "
                  "band with its two rings, the Nyquist with its dot and its fold-back hatched (Raw), the floor "
                  "dashed with «−44.5», the decades and every 24 dB, the tags in the legend (round 44's default); "
                  "Character 35 % with its red arc, Mix 100 % at its default (no arc), Output −2.9 dB (the notch at "
                  "0 dB); the six modules' bats (all on); Bits 8 at its default, Rounding lit, Dither off; Rate "
                  "11.0 kHz, Raw lit; Wow 18 ct, Wow rate, Drift, Flutter 5 ct, Flutter rate, Sync off; Dropouts, "
                  "Wear; Crackle, Hiss, Hum, Follow, Hiss of Tape, Mains 50 Hz; Medium Tape, Low edge 60 Hz, High edge "
                  "9.0 kHz, Resonance 20 % — every arc from its default, every notch where the default is not an end, "
                  "every turn from cantus-core's range (log for Rate, Wow rate, Flutter rate and the edges)",
                  "Spanish drawn and measured as the app lays it out (vetus-A-es.png): «Converter filters» on two "
                  "lines in both languages; Noise wider (220 px) so «Red eléctrica» fits over its keys; Sync a 76 px "
                  "key («Al tempo»); the trace's aged values on a line of their own; Tone re-laid — the medium's keys "
                  "beside Resonance, Low edge and High edge under them (they touched at 67 px in Spanish); the band's "
                  "own scale 8 px lower so the Nyquist's longer words clear it",
                  "the pitch trace's drift re-phased so the wow swings through 0 in the two seconds shown (it had "
                  "ridden above 0 the whole window and read as an offset)",
                  "measure2 in Slate, Paper, Night and Spanish: covered none; smallest text 11 px; knobs 40–44 px, "
                  "Character 104 px; densest 28 against a median of 5 (Age and Noise side by side) — earned; 57 "
                  "contrast pairs, none below the bar"],
         still=["differs from today on purpose: Character moved from a right column to the middle as a year dial; "
                "the modules are six columns in the signal's order instead of two rows of cards; the aged marks and "
                "the pitch trace are new readings from the module's own laws (VetusSettings::aged, the wobble)",
                "the legend prints today's «Noise 6.5 bits»; the aged law gives 6.6 — code prints what the engine "
                "reports",
                "Age's column keeps about 60 px of air at its foot (two knobs; the row's height is Noise's)",
                "for code: the trace from the wobble's own state (its drift is a seeded wander here); Night's bloom "
                "with the kit's glow rings; «the tape's year», «where it takes each setting», «aged» are new "
                "strings"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    save(spanish(), UNIT, "A-es")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (12, 40, 460, 470), "Slate: la casete y su afinación"),
                     ("slate", (456, 40, 666, 470), "Slate: Carácter, el año"),
                     ("paper", (12, 470, 560, 776), "Paper: bits, frecuencia, lloro"),
                     ("night", (560, 470, 1110, 776), "Night: edad, ruido, tono")],
                    note="Misma ventana (1120 × 800) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()


# ------------------------------------------------------------------ the Spanish board
ES = {
    "Bits": "Bits", "bits": "bits", "THE CASSETTE": "EL CASETE", "CHARACTER": "CARÁCTER", "WHAT COMES OUT": "LO QUE SALE", "BITS": "BITS",
    "SAMPLE RATE": "MUESTREO", "WOW AND FLUTTER": "WOW Y FLUTTER", "AGE": "EDAD", "NOISE": "RUIDO", "TONE": "TONO",
    "Rate": "Muestreo", "Wow rate": "Velocidad wow", "Drift": "Deriva", "Flutter rate": "Velocidad flutter",
    "Dropouts": "Cortes", "Wear": "Desgaste", "Crackle": "Crujido", "Hiss": "Siseo", "Hum": "Zumbido",
    "Follow": "Seguir", "Low edge": "Borde grave", "High edge": "Borde agudo", "Resonance": "Resonancia",
    "Mix": "Mezcla", "Output": "Salida", "QUANTISER": "CUANTIZADOR", "CONVERTER": "FILTROS DEL",
    "FILTERS": "CONVERSOR", "HISS OF": "SISEO DE", "MAINS": "RED ELÉCTRICA", "MEDIUM": "MEDIO",
    "Rounding": "Redondeo", "Truncation": "Truncado", "μ-law": "Ley μ", "Raw": "Crudo", "Filtered": "Filtrado",
    "Smoothed": "Suavizado", "Tape": "Cinta", "Vinyl": "Vinilo", "Telephone": "Teléfono", "Gramophone": "Gramófono",
    "SYNC": "AL TEMPO", "the tape's year": "el año de la cinta", "where it takes": "dónde lleva",
    "each setting": "cada ajuste", f"Tape · {YEAR}": f"Cinta · {YEAR}",
    "4.76 cm/s · speed −20 ct": "4.76 cm/s · velocidad −20 ct",
    "WOW AND FLUTTER · LAST 2 S": "WOW Y FLUTTER · ÚLTIMOS 2 S",
    "Noise 6.5 bits": "Ruido 6.5 bits",
}


PARTS = [("aged by Character", "envejecido por el Carácter"), ("aged: ", "envejecidos: ")]
LANG = "en"


def T(text):
    """The word in the board's language: the locale's Spanish (crates/cantus-ui/locales) when
    the board is drawn in Spanish, measured and laid out as the app does."""
    if LANG != "es":
        return text
    if text in ES:
        return ES[text]
    if text.upper() in ES:
        return ES[text.upper()]
    out = text
    for en, es in PARTS:
        out = out.replace(en, es)
    if out.startswith("Tape ") and "Hz" in out:
        out = "Cinta " + out[5:]
    return out


def spanish(_unused=None):
    """A drawn in Spanish: every word through T, at draw and at measure time."""
    global LANG
    import svgkit
    orig = svgkit.Svg.text

    def text(self, x, y, s, *a, **k):
        return orig(self, x, y, T(s), *a, **k)
    LANG = "es"
    svgkit.Svg.text = text
    try:
        return option_a("slate")
    finally:
        svgkit.Svg.text = orig
        LANG = "en"


EXTRA = [("vetus-A-es.png", "A en español (Slate): cada palabra del locale en su sitio")]
