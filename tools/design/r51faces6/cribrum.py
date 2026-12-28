"""Cribrum (the auto filter, 1120 × 800) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side.rs CRIBRUM, «Nocturne»): violet carbon weave (Material::Carbon),
the response ice-cyan on a dark phosphor screen over the music it sieves (Display::Phosphor),
the movement amber, caps (KnobShape::Cap: today's spun dark caps in a lilac track), lamps
(SwitchShape::Lamp), a screen-printed legend in condensed capitals, mono values, screws, rules.

A «Criba» (pick): the three movers stand in a column at the left — LFO, Follower, Curve —
    each a small phosphor strip with its own picture over one bar and its depth to the cutoff;
    a lead from each runs into the sieve's glass, where its reach is a row over the response
    (the LFO both ways round the cutoff as set, the follower and the curve up from it), the sum
    a brighter row: what moves the filter is seen next to where it moves it. The glass is today's
    «What passes» (the music lit where it passes, both filters as heard filled, as set dashed,
    the two handles); under it, the chosen mover's settings. The deck shows both filters at once
    with the routing between them (A → B in series, A ‖ B in parallel), Filter A's Cutoff and
    Resonance the heroes, then Output.
B «Bastidor»: a two-filter rack — two modules side by side, each its own small response window
    and its knobs, the movers as three tabs over one LFO window below.
"""
import cmath
import math
import random

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "cribrum"
NAME_ES = "Cribrum (filtro automático)"
DIRS = {"A": "«Criba»", "B": "«Bastidor»"}
PICK = "A"
W, H = 1120, 800
TOP, BOT = 38, 776


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The phosphor glass is dark in every theme (Display::Phosphor), as today.
GLASS = "#081517"
GLASS_HI = "#0e2125"
PGRID = "#15302f"
PGRID_HI = "#21474b"
P_INK = "#d6f4f8"
P_DIM = "#93bcc4"
CYAN = "#63d7ee"
CYAN_HI = "#c6f5ff"
AMBER = "#f2b649"
AMBER_HI = "#ffd98a"
AMBER_DIM = "#a7792f"
BARS_LIT = "#2c8ea3"
BARS_DIM = "#173a42"

THEMES = {
    "slate": dict(GLOW=0, WEAVE=("#1e1724", "#2a2133"), PLATE="#3f3050", PLATE2="#33273f", EDGE="#140f19",
                  INK="#f1ecf6", LABEL="#e6def0", DIM="#c3b6d2", LEGEND="#ece4f4", WELL="#130e18",
                  WELL_EDGE="#000000", TRACK="#8f7aa6", DISC="#3a3341", RIM="#a796ba", SCALE="#cdbfdc",
                  RULE="#5f4d72", SHADE=0.45, SCREW="#a89cb4", KEY="#2b2135", KEY_INK="#e6def0",
                  KEY_ON="#56d0e8", KEY_ON_INK="#0b1a1e", ACC="#63d7ee", ACC2="#f2b649", OFF="#aa9cba",
                  MOD_CARD="#3a2b49", MOD_SEL="#2e3d52"),
    "paper": dict(GLOW=0, WEAVE=("#bba8cc", "#c9b8d8"), PLATE="#efe8f4", PLATE2="#e3d8ec", EDGE="#a28fb4",
                  INK="#1d1426", LABEL="#2a1f36", DIM="#5b4c6b", LEGEND="#2a1f36", WELL="#fbf8fd",
                  WELL_EDGE="#9b88ad", TRACK="#8f7aa6", DISC="#4a4252", RIM="#3c3247", SCALE="#4a3d5a",
                  RULE="#b9a7ca", SHADE=0.14, SCREW="#8a7b98", KEY="#f7f2fa", KEY_INK="#2a1f36",
                  KEY_ON="#0d6f8a", KEY_ON_INK="#ffffff", ACC="#0d6f8a", ACC2="#8a5208", OFF="#665a74",
                  MOD_CARD="#e9e0f0", MOD_SEL="#cfe4ee"),
    "night": dict(GLOW=2.2, WEAVE=("#140e1a", "#1d1525"), PLATE="#44295e", PLATE2="#38214e", EDGE="#0a060e",
                  INK="#f3ecfa", LABEL="#ebdff6", DIM="#c8b5dc", LEGEND="#f0e4fa", WELL="#0c0711",
                  WELL_EDGE="#000000", TRACK="#9a7cbc", DISC="#352c3f", RIM="#b39ccc", SCALE="#d2c0e4",
                  RULE="#64457f", SHADE=0.55, SCREW="#a493b6", KEY="#2a1a38", KEY_INK="#ebdff6",
                  KEY_ON="#56d0e8", KEY_ON_INK="#0b1a1e", ACC="#63d7ee", ACC2="#f2b649", OFF="#ab9cc2",
                  MOD_CARD="#3d2453", MOD_SEL="#2f3b5a"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# Today's settings (the shot, cribrum.rs DEMO): mix 100 %, oversampling 2×, serial, spread 0.30 oct;
# A transistor ladder, low-pass 24, cutoff 900 Hz, resonance 62 %, drive +4 dB; B on, SVF, high-pass
# 12, 90 Hz, resonance 20 %, follows 0 %; LFO synced 1/4, sine, stereo phase 60°, depth to cutoff
# +1.6 oct; the follower +0.8 oct; the curve +1.0 oct to cutoff, +15 % to resonance. The moment
# drawn: the LFO at its trough (the playhead), the follower at 20 %, the curve at 20 % — the
# cutoff now 380 Hz in the left channel (spread −0.15 oct), B's 81 Hz, as today's corner words.
FS = 48_000.0
SPREAD = 0.30
A_SET, A_RES, A_DRIVE = 900.0, 0.62, 4.0
B_SET, B_RES = 90.0, 0.20
DEPTH = {"lfo": 1.6, "env": 0.8, "cur": 1.0}
NOW = {"lfo": -1.0, "env": 0.2, "cur": 0.2}
A_NOW, B_NOW = 380.0, 81.0
DIODE_K, DIODE_W, DRAW_RESO_MAX = 901.0 / 49.0, 1.1952286, 0.985
MODES = ["Low-pass", "Band-pass", "High-pass", "Notch", "Peak", "Vowel"]


def _jw(f, fc, warp=1.0):
    nyq = 0.4999 * FS
    g = math.tan(math.pi * min(max(fc, 1.0), nyq) / FS) * warp
    w = math.tan(math.pi * min(max(f, 0.0), nyq) / FS) / g
    return complex(0.0, w)


def response(model, mode, slope24, cut, res, drive_db=0.0, f=1000.0):
    """cantus_dsp::cribrum::response::response — the analog prototype at the warped frequency,
    the mode the model gives (cribrum_filter::effective), the drive's level in."""
    drive = 10 ** (drive_db / 20.0)
    level = drive * (1.0 if drive == 1.0 else 1.0 / math.sqrt(max(drive, 1e-3)))
    if model == "svf":
        if mode not in ("low", "high"):
            slope24 = False
    elif model == "diode":
        mode = "low"
    elif model == "sk":
        mode, slope24 = "low", False
    elif mode == "peak":
        mode = "band"
    r = min(res * 1.05, DRAW_RESO_MAX)
    if model == "svf":
        s = _jw(f, cut)
        s2 = s * s
        den = s2 + s * (2.0 - 2.0 * r) + 1
        lp, bp, hp = 1 / den, s / den, s2 / den
        bw = s2 + s * math.sqrt(2.0) + 1
        h = {"low": lp / bw if slope24 else lp, "high": hp * (s2 / bw) if slope24 else hp,
             "band": bp * 2.0, "notch": lp + hp}.get(mode, lp - hp)
    elif model in ("ladder", "ota"):
        s = _jw(f, cut)
        k = 4.0 * r
        st = 1 / (1 + s)
        comp = 1.0 + 0.5 * k if mode == "low" else 1.0
        u = (1 / (1 + st ** 4 * k)) * comp
        y = lambda i: u * st ** i  # noqa: E731
        mixc = lambda c: sum(y(i) * ci for i, ci in enumerate(c))  # noqa: E731
        h = {("low", True): y(4), ("low", False): y(2),
             ("high", True): mixc([1, -4, 6, -4, 1]), ("high", False): mixc([1, -2, 1]),
             ("notch", True): mixc([1, -4, 8, -8, 4]), ("notch", False): mixc([1, -2, 2])}.get(
            (mode, slope24), mixc([0, 0, 4, -8, 4]) if slope24 else mixc([0, 2, -2]))
    elif model == "diode":
        s = _jw(f, cut, 1.0 / DIODE_W)
        k = DIODE_K * r
        d = s ** 4 + 7 * s ** 3 + 15 * s ** 2 + 10 * s + (1 + k)
        n = 1 if slope24 else s * s + 3 * s + 1
        h = n / d * (1 + 0.5 * k)
    else:
        s = _jw(f, cut)
        h = 1 / (s * s + s * (2.0 - 2.0 * r) + 1)
    return h * level


def db(h):
    return 20 * math.log10(max(abs(h), 1e-6))


def chain_db(f, a_cut, b_cut=B_NOW, parallel=False):
    ha = response("ladder", "low", True, a_cut, A_RES, A_DRIVE, f)
    hb = response("svf", "high", False, b_cut, B_RES, 0.0, f)
    return db((ha + hb) * 0.5 if parallel else ha * hb)


def reach_oct():
    """cribrum_display::reach for filter A: the LFO both ways, the follower and the curve on the side
    their depth points, then ± half the spread."""
    lo = -abs(DEPTH["lfo"]) + min(DEPTH["env"], 0) + min(DEPTH["cur"], 0)
    hi = abs(DEPTH["lfo"]) + max(DEPTH["env"], 0) + max(DEPTH["cur"], 0)
    return lo - SPREAD / 2, hi + SPREAD / 2


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def logv(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# Every knob's turn and default from cantus-core/src/fx/cribrum.rs.
TURN = {
    "a.cut": (logv(A_SET, 20, 20000), logv(1000, 20, 20000)),
    "a.res": (A_RES, 0.25), "a.drive": (A_DRIVE / 24, 0.0), "a.vowel": (0.0, 0.0),
    "b.cut": (logv(B_SET, 20, 20000), logv(1000, 20, 20000)),
    "b.res": (B_RES, 0.25), "b.drive": (0.0, 0.0), "b.vowel": (0.0, 0.0), "b.track": (0.5, 1.0),
    "spread": (SPREAD / 2, 0.0), "mix": (1.0, 0.0), "out": (lin(3.0, -24, 24), 0.5),
    "lfo.div": (8 / 18, 8 / 18), "lfo.phase": (0.0, 0.0), "lfo.stereo": (60 / 180, 0.0), "lfo.edge": (0.3, 0.3),
    "lfo.cut": (lin(1.6, -6, 6), 0.5), "lfo.res": (0.5, 0.5), "lfo.vowel": (0.5, 0.5),
    "env.att": (logv(5, 0.1, 500), logv(5, 0.1, 500)), "env.rel": (logv(150, 1, 2000), logv(150, 1, 2000)),
    "env.gain": (0.5, 0.5), "env.range": (lin(48, 6, 60), lin(48, 6, 60)),
    "env.cut": (lin(0.8, -6, 6), 0.5), "env.res": (0.5, 0.5), "env.vowel": (0.5, 0.5),
    "cur.div": (3 / 18, 3 / 18), "cur.smooth": (2 / 50, 2 / 50),
    "cur.cut": (lin(1.0, -6, 6), 0.5), "cur.res": (lin(0.15, -1, 1), 0.5), "cur.vowel": (0.5, 0.5),
}


# ------------------------------------------------------------------ parts
def weave(s, x, y, w, h):
    """Violet carbon weave (Material::Carbon): two tones in a fine twill."""
    s.rect(x, y, w, h, fill=WEAVE[0])
    i = s.uid("tw")
    a, b = WEAVE
    s.defs.append(f'<pattern id="{i}" width="8" height="8" patternUnits="userSpaceOnUse">'
                  f'<rect width="8" height="8" fill="{a}"/><rect width="4" height="2" fill="{b}"/>'
                  f'<rect x="4" y="4" width="4" height="2" fill="{b}"/><rect y="2" width="2" height="4" fill="{b}" '
                  f'opacity="0.6"/><rect x="6" y="6" width="2" height="2" fill="{b}" opacity="0.6"/></pattern>')
    s.rect(x, y, w, h, fill=f"url(#{i})")


def plate(s, x, y, w, h, r=6, fill=None, screws=False):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    p = fill or PLATE
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(p, "#ffffff", 0.05)), (1, mix(p, "#000000", 0.06))]), stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)
    if screws:
        for sx, sy in ((x + 9, y + 9), (x + w - 9, y + 9), (x + 9, y + h - 9), (x + w - 9, y + h - 9)):
            screw(s, sx, sy, 3.4, SCREW)


def title(s, x, y, w, text, size=12, acc=None):
    """A section's legend: the accent bar, condensed capitals, a printed rule to the end."""
    s.rect(x, y - 10, 3, 12, 1.2, fill=acc or ACC)
    s.text(x + 9, y, text, size, LEGEND, COND, 600, track=0.12, upper=True)
    tx = x + 9 + tw(text.upper(), size, COND, 600, 0.12) + 9
    if tx < x + w:
        s.line(tx, y - 4, x + w, y - 4, RULE, 1)


def legend(s, x, y, text, size=11.5, ink=None, anchor="start"):
    s.text(x, y, text, size, ink or LEGEND, COND, 600, anchor, track=0.10, upper=True)


def value(s, cx, y, val, unit, size=12.5, ink=None, anchor="middle", uink=None):
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    tot = vw + (4 + uw if unit else 0)
    x0 = cx - tot / 2 if anchor == "middle" else (cx if anchor == "start" else cx - tot)
    s.text(x0, y, val, size, ink or INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y, unit, 11, uink or DIM, SANS, 500)


def notch(s, cx, cy, R, d, ink=None):
    """The kit's default notch: only where the default is not an end."""
    if 0.001 < d < 0.999:
        x0, y0 = pt(cx, cy, R + 3.5, ang(d))
        x1, y1 = pt(cx, cy, R + 9, ang(d))
        s.line(x0, y0, x1, y1, ink or INK, 2.2)


def knob(s, cx, cy, R, v, d=0.0, acc=None, off=False):
    """Today's cap: a lilac track ring, the value an arc from the default over it, a spun dark
    cap with a knurled edge and a black pointer; a dimmed knob keeps its ring."""
    acc = acc or ACC
    tr = mix(TRACK, PLATE, 0.30) if off else TRACK
    L = 2 * math.pi * R   # the track: 270° of a circle, its gap at the foot
    s.circle(cx, cy, R, fill=None, stroke=tr, sw=3.6,
             extra=f' stroke-dasharray="{0.75 * L:.2f} {0.25 * L:.2f}" stroke-dashoffset="{0.625 * L:.2f}" '
                   f'stroke-linecap="round"')
    notch(s, cx, cy, R, d, OFF if off else INK)
    if not off and abs(v - d) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, d)), ang(max(v, d))), stroke=acc, sw=3.6, extra=' stroke-linecap="round"')
    r = R - 5.5
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2, 2.2, 0.5))
    disc = mix(DISC, PLATE, 0.4) if off else DISC
    s.circle(cx, cy, r, fill=s.rad([(0, mix(disc, "#ffffff", 0.18)), (0.75, disc), (1, mix(disc, "#000000", 0.4))],
                                   cx=0.4, cy=0.32, r=0.8))
    n = int(r * 2.2)
    for i in range(n):
        a = 2 * math.pi * i / n
        s.line(*pt(cx, cy, r * 0.86, a), *pt(cx, cy, r - 0.6, a), "#000000", 0.6, op=0.45)
    for k in range(1, 4):   # the spun cap's rings
        s.circle(cx, cy, r * (0.2 + 0.18 * k), fill="none", stroke="#ffffff", sw=0.5, op=0.07)
    s.circle(cx, cy, r, fill="none", stroke=RIM, sw=0.9, op=0.7)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.18, a), *pt(cx, cy, r * 0.88, a), "#08060a" if not off else "#2a2530", max(2.0, r * 0.13))


def cell(s, cx, top, label, R, v, d, val, unit, acc=None, off=False, lsize=12):
    """A knob's cell: the word over it (sentence case, as today), the knob, the value under it."""
    s.text(cx, top + 11, label, lsize, OFF if off else LABEL, SANS, 500, "middle")
    cy = top + 28 + R
    knob(s, cx, cy, R, v, d, acc, off)
    value(s, cx, cy + R + 19, val, unit, 12.5, OFF if off else None)
    return cy + R + 19


def seg(s, x, y, w, h, labels, chosen, size=12, dis=()):
    """A segmented choice: lit lamp keys, today's cyan when chosen."""
    s.rect(x, y, w, h, 4, fill=mix(KEY, "#000000", 0.25 if THEME != "paper" else 0.02), stroke=EDGE, sw=0.8)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.15)), (1, KEY_ON)]))
            if GLOW:
                s.rect(x + i * cw + 1, y + 1, cw - 2, h - 2, 4, stroke=KEY_ON, sw=3, op=0.25)
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, KEY_ON_INK, SANS, 600, "middle")
        else:
            if i and i != chosen + 1:
                s.line(x + i * cw, y + 6, x + i * cw, y + h - 6, RULE, 0.8)
            s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, OFF if i in dis else KEY_INK, SANS, 500,
                   "middle")


def menu(s, x, y, w, h, text, size=12.5):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 9, y + h / 2 + size * 0.36, text, size, INK, SANS, 500)
    cx, cy = x + w - 12, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def lamp(s, cx, cy, on, col=None):
    col = col or ACC2
    if on:
        s.circle(cx, cy, 7, fill=s.rad([(0, col, 0.55), (1, col, 0)]))
        s.circle(cx, cy, 3.4, fill=s.rad([(0, "#ffffff"), (0.4, col), (1, mix(col, "#000000", 0.3))], cx=0.4, cy=0.35))
    else:
        s.circle(cx, cy, 3.2, fill=mix(PLATE, "#000000", 0.55), stroke="#000", sw=0.5)


def glyph(s, x, y, w, h, mode, ink, sw=1.6):
    """A response's shape drawn small (cribrum_display::mode_glyph): the SVF's at 1 kHz, the vowel's
    formants; the key's picture."""
    pts = []
    for i in range(41):
        f = 20 * 1000 ** (i / 40)
        if mode == "vowel":
            v = sum(a * math.exp(-((math.log2(f / fc)) / bw) ** 2) for fc, a, bw in
                    ((700, 1.0, 0.35), (1220, 0.7, 0.3), (2600, 0.45, 0.3)))
            d = 20 * math.log10(max(v, 1e-3))
        else:
            d = db(response("svf", mode, False, 1000.0, 0.55, 0.0, f))
        pts.append((x + 3 + (w - 6) * i / 40, y + h * 0.42 - max(-30, min(12, d)) * (h * 0.5 / 30)))
    s.poly(pts, stroke=ink, sw=sw)


def mode_keys(s, x, y, w, h, chosen, dis=()):
    """The six response keys, each its curve; the chosen lit; a mode the model does not give dimmed."""
    n = 6
    kw = (w - 4 * (n - 1)) / n
    for i, m in enumerate(("low", "band", "high", "notch", "peak", "vowel")):
        kx = x + i * (kw + 4)
        on = i == chosen
        face = mix(KEY_ON, PLATE, 0.55) if on else KEY
        s.rect(kx, y, kw, h, 3, fill=face, stroke=KEY_ON if on else EDGE, sw=1.2 if on else 0.8)
        glyph(s, kx + 2, y + 3, kw - 4, h - 6, m, OFF if i in dis else (INK if on else ACC), 1.5)


def glass(s, x, y, w, h, r=4):
    """The phosphor window: a dark bezel, the glass, faint scan lines, one sheen."""
    s.rect(x - 4, y - 4, w + 8, h + 8, r + 3, fill=mix(PLATE, "#000000", 0.55))
    s.rect(x, y, w, h, r, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    i = s.uid("sc")
    s.defs.append(f'<pattern id="{i}" width="4" height="3" patternUnits="userSpaceOnUse">'
                  f'<rect width="4" height="1" fill="#ffffff" opacity="0.018"/></pattern>')
    s.rect(x, y, w, h, r, fill=f"url(#{i})")
    s.rect(x, y, w, h * 0.35, r, fill=s.lin([(0, "#ffffff", 0.03), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ the sieve's glass
class Map:
    def __init__(s, x0, x1, y0, y1, dtop=18.0, dbot=-36.0):
        s.x0, s.x1, s.y0, s.y1, s.dtop, s.dbot = x0, x1, y0, y1, dtop, dbot

    def x(s, f):
        return s.x0 + (s.x1 - s.x0) * math.log10(max(f, 20.0) / 20.0) / 3.0

    def y(s, d):
        d = max(s.dbot, min(s.dtop, d))
        return s.y0 + (s.y1 - s.y0) * (s.dtop - d) / (s.dtop - s.dbot)


def music(f):
    """The demo chord and the hat on the eighths, as an analyser's third-octave levels (dBFS)."""
    chord = -16 - 9.0 * (math.log2(f / 240.0) / 1.7) ** 2
    hat = -36 - 4.0 * (math.log2(f / 9000.0) / 0.9) ** 2
    floor = -62 + 6 * math.sin(f * 0.0007)
    return max(chord, hat, floor)


def spectrum_bars(s, m, a_cut):
    """The music sieved: each third of an octave, dim to what comes in, lit to what passes."""
    k = 0
    f = 25.0
    while f < 19000:
        x = m.x(f)
        w = max(3.0, m.x(f * 2 ** (1 / 6)) - x - 2)
        lvl = music(f)
        out = lvl + chain_db(f, a_cut)
        ytop = m.y(lvl + 6)
        ybot = m.y(m.dbot)
        s.rect(x, ytop, w, ybot - ytop, 1, fill=BARS_DIM)
        yo = m.y(min(out + 6, lvl + 6))
        if yo < ybot:
            s.rect(x, yo, w, ybot - yo, 1, fill=BARS_LIT, op=0.9)
        f *= 2 ** (1 / 6)
        k += 1


def curve_pts(m, a_cut, b_cut=B_NOW, parallel=False, n=220):
    return [(m.x(20 * 1000 ** (i / n)), m.y(chain_db(20 * 1000 ** (i / n), a_cut, b_cut, parallel))) for i in range(n + 1)]


def sieve(s, x, y, w, h, rows=True, leads_from=None):
    """«What passes»: the corner words, the movers' reach rows, the response over the music, the
    handles; the frequency axis."""
    glass(s, x, y, w, h)
    px0, px1 = x + 62, x + w - 14
    ry = y + 52 if rows else None
    top = y + (132 if rows else 34)
    m = Map(px0, px1, top, y + h - 26)
    # grid
    for d in (12, 0, -12, -24):
        yy = m.y(d)
        s.line(px0, yy, px1, yy, PGRID_HI if d == 0 else PGRID, 1)
        lab = f"{d:+d}".replace("+0", "0").replace("-", "−") + (" dB" if d == 12 else "")
        s.text(px0 - 8, yy + 4, lab, 11, P_DIM, MONO, 500, "end")
    for f in (50, 100, 200, 500, 1000, 2000, 5000, 10000):
        xx = m.x(f)
        s.line(xx, top - 4, xx, m.y1, PGRID, 1)
        lab = f"{f // 1000}k" if f >= 1000 else f"{f}"
        s.text(xx, y + h - 9, lab, 11, P_DIM, MONO, 500, "middle")
    s.text(px1, y + h - 9, "Hz", 11, P_DIM, SANS, 500, "end")
    # corner words (today's): each filter's model, response, cutoff and resonance as heard now
    s.text(x + 14, y + 22, "A", 12.5, CYAN, SANS, 700)
    s.text(x + 28, y + 22, "Ladder · Low-pass 24 · 380 Hz · 62 %", 12, CYAN, SANS, 500)
    s.text(x + w - 14, y + 22, "B  SVF · High-pass 12 · 81 Hz · 20 %", 12, AMBER, SANS, 500, "end")
    s.text(x + w / 2 + 20, y + 22, "WHAT PASSES", 11.5, P_DIM, COND, 600, "middle", track=0.12)
    data_open(s)
    spectrum_bars(s, m, A_NOW)
    # as set (dashed, faint), as heard now (filled)
    cp = curve_pts(m, A_SET, B_SET)
    s.path("M" + " L".join(f"{a:.1f},{b:.1f}" for a, b in cp), stroke=CYAN, sw=1.4, op=0.7,
           extra=' stroke-dasharray="5 4"')
    # B's own response, faint, as today
    s.poly([(m.x(20 * 1000 ** (i / 120)), m.y(db(response("svf", "high", False, B_NOW, B_RES, 0.0,
                                                           20 * 1000 ** (i / 120))))) for i in range(121)],
           stroke=AMBER, sw=1.2, op=0.6)
    s.raw(f'<g opacity="1">')
    pts = curve_pts(m, A_NOW)
    s.poly(pts + [(px1, m.y1), (px0, m.y1)], fill=CYAN, op=0.13, closed=True)
    if GLOW:
        s.poly(pts, stroke=CYAN, sw=6, op=0.18)
    s.poly(pts, stroke=CYAN, sw=2.2)
    s.raw("</g>")
    data_close(s)
    # the dashed «as set» marked
    s.text(m.x(1500) + 4, m.y(chain_db(1500, A_SET, B_SET)) - 6, "as set", 11, P_DIM, SANS, 500)
    lx = px1 - 172
    s.rect(lx, m.y(12) - 8, 9, 9, 1, fill=BARS_LIT)
    s.text(lx + 14, m.y(12), "passes", 11, P_DIM, SANS, 500)
    s.rect(lx + 70, m.y(12) - 8, 9, 9, 1, fill=BARS_DIM, stroke=P_DIM, sw=0.6)
    s.text(lx + 84, m.y(12), "held back", 11, P_DIM, SANS, 500)
    # handles: A at its cutoff now, B at its own
    for f, col, lab in ((A_NOW, CYAN, "A"), (B_NOW, AMBER, "B")):
        hx, hy = m.x(f), m.y(chain_db(f, A_NOW))
        s.circle(hx, hy, 7, fill=GLASS, stroke=col, sw=2.2)
        s.text(hx, hy - 12, lab, 11.5, col, SANS, 700, "middle")
    if rows:
        reach_rows(s, m, x, ry, w)
    return m


def reach_rows(s, m, x, ry, w):
    """Each mover's reach on the cutoff as a row over the response (the set cutoff the tick, where it
    is now the dot); the sum the brighter row, a thread down to A's handle."""
    set_x = m.x(A_SET)
    rows = [("LFO", -DEPTH["lfo"], DEPTH["lfo"], NOW["lfo"] * DEPTH["lfo"], "297 Hz – 2.7 kHz"),
            ("FOLLOWER", 0.0, DEPTH["env"], NOW["env"] * DEPTH["env"], "900 Hz – 1.6 kHz"),
            ("CURVE", 0.0, DEPTH["cur"], NOW["cur"] * DEPTH["cur"], "900 Hz – 1.8 kHz")]
    for i, (name, lo, hi, now, words) in enumerate(rows):
        yy = ry + i * 15
        s.text(x + 16, yy + 4, name, 11, AMBER_DIM if i else AMBER, COND, 600, track=0.08)
        x0, x1 = m.x(A_SET * 2 ** lo), m.x(A_SET * 2 ** hi)
        s.line(x0, yy, x1, yy, AMBER_DIM if i else AMBER, 3, cap="round")
        s.circle(m.x(A_SET * 2 ** now), yy, 3.6, fill=AMBER_HI, stroke=GLASS, sw=1)
        s.text(x + 92, yy + 4, words, 11, AMBER_DIM if i else AMBER, SANS, 500)
    lo, hi = reach_oct()
    yy = ry + 3 * 15 + 4
    x0, x1 = m.x(A_SET * 2 ** lo), m.x(A_SET * 2 ** hi)
    s.text(x + 16, yy + 4, "ALL", 11, AMBER_HI, COND, 700, track=0.08)
    s.line(x0, yy, x1, yy, AMBER_HI, 4.5, cap="round")
    s.line(set_x, ry - 6, set_x, yy + 6, P_INK, 1.2, op=0.7)
    s.text(set_x, ry - 10, "set 900 Hz", 11, P_DIM, SANS, 500, "middle")
    s.text(x + 14, ry - 10, "CUTOFF REACH", 11, P_DIM, COND, 600, track=0.08)
    nx = m.x(A_NOW)
    s.circle(nx, yy, 5, fill=AMBER_HI, stroke=GLASS, sw=1.2)
    s.line(nx, yy + 6, nx, m.y(chain_db(A_NOW, A_NOW)) - 22, AMBER_HI, 1, op=0.55, dash="2 3")
    s.text(x + 92, yy + 4, "268 Hz – 10.5 kHz", 11, AMBER_HI, SANS, 600)


# ------------------------------------------------------------------ the movers
def lfo_vals(t, stereo=False):
    return math.sin(2 * math.pi * (4 * t) + (math.radians(60) if stereo else 0.0))


def follower_vals(n=240):
    """The follower over one bar: the chord's level with the hat on the eighths, through 5 ms / 150 ms
    (one-pole attack and release, as cantus_dsp::cribrum_mod's follower)."""
    lv, out = [], []
    e = 0.0
    dt = 2.0 / n   # a bar at 120 BPM is 2 s
    a = 1 - math.exp(-dt / 0.005)
    r = 1 - math.exp(-dt / 0.150)
    for i in range(n):
        tb = (i * dt) % 0.25
        x = 0.25 + 0.55 * math.exp(-tb * 14) + 0.1 * math.exp(-((i * dt + 0.125) % 0.25) * 60)
        lv.append(min(1.0, x))
        e += (x - e) * (a if x > e else r)
        out.append(min(1.0, max(0.0, (e - 0.25) / 0.7)))
    return lv, out


def curve_vals(u):
    """The default curve (two points: 0 → 1 with tension −0.6, 0.9 → 0, then back): the automation
    editor's tension law, warp(u, t) = u^(2^(-3t))."""
    if u < 0.9:
        p = (u / 0.9) ** (2 ** (3 * -0.6))
        return 1.0 - p
    return (u - 0.9) / 0.1


def module(s, x, y, w, h, kind, chosen):
    """A mover: lamp and name, its depth to the cutoff, its picture over one bar on a phosphor strip
    with the playhead, what it adds now."""
    plate(s, x, y, w, h, fill=MOD_SEL if chosen else MOD_CARD, screws=False)
    if chosen:
        s.rect(x + 0.8, y + 0.8, w - 1.6, h - 1.6, 5, stroke=AMBER if THEME != "paper" else ACC2, sw=1.6)
    name, sub, depth, now = {
        "lfo": ("LFO", "Sine · 1/4 · 120 BPM", "±1.6", "−1.60"),
        "env": ("Follower", "Input · 5 ms / 150 ms", "+0.8", "+0.16"),
        "cur": ("Curve", "1/1 · 2 points", "+1.0", "+0.20")}[kind]
    lamp(s, x + 16, y + 18, chosen, AMBER)
    s.text(x + 28, y + 23, name, 13, INK, SANS, 600)
    value(s, x + w - 12, y + 23, depth, "oct", 13, ink=AMBER if THEME != "paper" else ACC2, anchor="end")
    s.text(x + 28, y + 40, sub, 11.5, DIM, SANS, 500)
    gx, gy, gw, gh = x + 12, y + 50, w - 24, h - 80
    s.rect(gx - 2, gy - 2, gw + 4, gh + 4, 4, fill=mix(PLATE, "#000000", 0.5))
    s.rect(gx, gy, gw, gh, 3, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    for q in range(1, 4):
        s.line(gx + gw * q / 4, gy + 3, gx + gw * q / 4, gy + gh - 3, PGRID, 1)
    data_open(s)
    if kind == "lfo":
        for st, col, sw, op in ((True, AMBER_DIM, 1.4, 0.9), (False, AMBER, 2.0, 1.0)):
            s.poly([(gx + gw * i / 160, gy + gh / 2 - (gh / 2 - 6) * lfo_vals(i / 160, st)) for i in range(161)],
                   stroke=col, sw=sw, op=op)
        tnow = 0.1875
    elif kind == "env":
        lv, out = follower_vals()
        n = len(lv)
        s.poly([(gx + gw * i / (n - 1), gy + gh - 4 - (gh - 8) * lv[i]) for i in range(n)]
               + [(gx + gw, gy + gh - 4), (gx, gy + gh - 4)], fill=P_DIM, op=0.22, closed=True)
        s.poly([(gx + gw * i / (n - 1), gy + gh - 4 - (gh - 8) * out[i]) for i in range(n)], stroke=AMBER, sw=2.0)
        tnow = 0.2
    else:
        s.poly([(gx + gw * i / 160, gy + gh - 5 - (gh - 10) * curve_vals(i / 160)) for i in range(161)],
               stroke=AMBER, sw=2.0)
        for u, v in ((0.0, 1.0), (0.9, 0.0)):
            s.circle(gx + gw * u + (3 if u == 0 else 0), gy + gh - 5 - (gh - 10) * v, 3.4, fill=AMBER_HI)
        tnow = 0.72
    data_close(s)
    s.line(gx + gw * tnow, gy + 2, gx + gw * tnow, gy + gh - 2, P_INK, 1.2, op=0.85)
    s.text(x + 12, y + h - 10, "adds now", 11, DIM, SANS, 500)
    value(s, x + w - 12, y + h - 10, now, "oct", 12, anchor="end")
    return (x + w, gy + gh / 2)


# ------------------------------------------------------------------ the chosen mover's settings
def seg_glyph(s, x, y, w, h, i, ink):
    """A segment shape on its key: from low left to high right."""
    f = [lambda u: u, lambda u: 0.5 - 0.5 * math.cos(math.pi * u), lambda u: u ** 2.6,
         lambda u: 1 - (1 - u) ** 2.6, lambda u: 0.0 if u < 0.98 else 1.0, lambda u: min(1.0, 2 * u)][i]
    s.poly([(x + w * k / 20, y + h - h * f(k / 20)) for k in range(21)], stroke=ink, sw=1.4)


SHAPES = ["sine", "tri", "square", "saw_up", "saw_dn", "sh", "drift"]


def shape_glyph(s, x, y, w, h, kind, ink):
    pts = []
    for i in range(33):
        u = i / 32
        p = u * 2 % 1
        v = {"sine": math.sin(2 * math.pi * u * 2), "tri": 1 - 4 * abs(p - 0.5),
             "square": 1 if p < 0.5 else -1, "saw_up": 2 * p - 1, "saw_dn": 1 - 2 * p,
             "sh": [0.6, -0.3, 0.9, -0.7][int(u * 4) % 4], "drift": 0.6 * math.sin(5 * u) - 0.3 * math.sin(11 * u)}[kind]
        pts.append((x + 3 + (w - 6) * u, y + h / 2 - (h / 2 - 3) * v))
    s.poly(pts, stroke=ink, sw=1.4)


def settings(s, x, y, w, h, kind):
    """The chosen mover's own settings (today's right half of Movement), and its depth onto the
    filter's cutoff, resonance and vowel."""
    plate(s, x, y, w, h, fill=PLATE2)
    T = TURN
    name = {"lfo": "LFO", "env": "Follower", "cur": "Curve"}[kind]
    title(s, x + 12, y + 20, 470, name, acc=AMBER if THEME != "paper" else ACC2)
    top = y + 26
    if kind == "lfo":
        seg(s, x + 16, top + 4, 176, 28, ["Free", "Sync"], 1)
        for i, k in enumerate(SHAPES):
            kx = x + 16 + i * 25.4
            on = i == 0
            s.rect(kx, top + 40, 22.4, 24, 3, fill=mix(KEY_ON, PLATE, 0.55) if on else KEY,
                   stroke=KEY_ON if on else EDGE, sw=1.2 if on else 0.8)
            shape_glyph(s, kx + 1, top + 43, 20.4, 18, k, INK if on else ACC)
        cells = [("Note value", "lfo.div", "1/4", "", False), ("Phase", "lfo.phase", "0", "°", False),
                 ("Stereo phase", "lfo.stereo", "60", "°", False), ("Edge", "lfo.edge", "30", "%", True)]
    elif kind == "env":
        legend(s, x + 16, top + 14, "Listens to", 11.5, DIM)
        seg(s, x + 16, top + 22, 176, 28, ["Input", "Sidechain"], 0)
        # its level now, against the range it moves over
        s.text(x + 16, top + 70, "In", 11.5, DIM, SANS, 500)
        well(s, x + 56, top + 60, 136, 12, 3, ground=WELL, edge=WELL_EDGE)
        s.rect(x + 57, top + 61, 136 * 0.62, 10, 2, fill=AMBER if THEME != "paper" else ACC2)
        cells = [("Attack", "env.att", "5.0", "ms", False), ("Release", "env.rel", "150", "ms", False),
                 ("Sensitivity", "env.gain", "+0.0", "dB", False), ("Range", "env.range", "48", "dB", False)]
    else:
        # the curve's lane, large enough to drag a point (today's lane, here on the panel)
        gx, gy, gw, gh = x + 16, top + 6, 330, 58
        s.rect(gx - 2, gy - 2, gw + 4, gh + 4, 4, fill=mix(PLATE, "#000000", 0.5))
        s.rect(gx, gy, gw, gh, 3, fill=GLASS)
        for q in range(1, 16):
            s.line(gx + gw * q / 16, gy + 2, gx + gw * q / 16, gy + gh - 2, PGRID if q % 4 else PGRID_HI, 1)
        data_open(s)
        s.poly([(gx + gw * i / 160, gy + gh - 4 - (gh - 8) * curve_vals(i / 160)) for i in range(161)],
               stroke=AMBER, sw=2)
        data_close(s)
        for u, v in ((0.0, 1.0), (0.9, 0.0)):
            s.circle(gx + gw * u + (4 if u == 0 else 0), gy + gh - 4 - (gh - 8) * v, 4, fill=AMBER_HI,
                     stroke=GLASS, sw=1)
        s.text(gx, gy + gh + 19, "Segment from point 1", 11.5, DIM, SANS, 500)
        for i in range(6):   # fluctus's six segment shapes: line, smooth, ease in, ease out, hold, half
            kx = gx + 150 + i * 30
            on = i == 0
            s.rect(kx, gy + gh + 5, 26, 20, 3, fill=mix(KEY_ON, PLATE, 0.55) if on else KEY,
                   stroke=KEY_ON if on else EDGE, sw=1.2 if on else 0.8)
            seg_glyph(s, kx + 4, gy + gh + 8, 18, 14, i, INK if on else ACC)
        cells = [("Length", "cur.div", "1/1", "", False), ("Smoothing", "cur.smooth", "2.0", "ms", False)]
    kx0 = x + (392 if kind == "cur" else 252)
    for i, (lab, key, val, unit, off) in enumerate(cells):
        v, d = T[key]
        cell(s, kx0 + i * 76, top - 2, lab, 20, v, d, val, unit, acc=ACC, off=off)
    # depth onto
    dx = x + w - 250
    s.line(dx - 14, y + 12, dx - 14, y + h - 12, RULE, 1)
    legend(s, dx, y + 20, "Depth onto", 11.5, LEGEND)
    pre = {"lfo": "lfo", "env": "env", "cur": "cur"}[kind]
    vals = {"lfo": ("1.60", "0", "0.00"), "env": ("0.80", "0", "0.00"), "cur": ("1.00", "15", "0.00")}[kind]
    for i, (lab, k, unit) in enumerate((("Cutoff", "cut", "oct"), ("Resonance", "res", "%"), ("Vowel", "vowel", ""))):
        v, d = T[f"{pre}.{k}"]
        cell(s, dx + 32 + i * 78, top - 2, lab, 20, v, d, vals[i], unit, acc=AMBER if THEME != "paper" else ACC2)


# ------------------------------------------------------------------ the deck
def strip(s, x, y, w, h, which):
    """A filter's strip: its name (B with its on lamp), model and slope, the six responses, then its
    knobs — A's Cutoff and Resonance the heroes."""
    plate(s, x, y, w, h, screws=True)
    a = which == "A"
    title(s, x + 14, y + 24, 230, "Filter A" if a else "Filter B")
    if not a:
        # the second filter's switch: a lamp key, on
        s.rect(x + 118, y + 10, 94, 22, 3, fill=mix(KEY_ON, PLATE, 0.6), stroke=KEY_ON, sw=1.2)
        lamp(s, x + 130, y + 21, True, ACC)
        s.text(x + 172, y + 25, "On", 12, INK, SANS, 600, "middle")
    menu(s, x + 16, y + 40, 150, 28, "Ladder" if a else "SVF")
    seg(s, x + 174, y + 40, 112, 28, ["12 dB", "24 dB"], 1 if a else 0)
    mode_keys(s, x + 16, y + 78, 270, 34, 0 if a else 2, dis=(4,) if a else ())
    T = TURN
    if a:
        cell(s, x + 380, y + 2, "Cutoff", 42, *T["a.cut"], "900", "Hz", lsize=13)
        cell(s, x + 510, y + 10, "Resonance", 34, *T["a.res"], "62", "%", lsize=13)
        cell(s, x + 630, y + 30, "Drive", 22, *T["a.drive"], "+4.0", "dB")
        cell(s, x + 724, y + 30, "Vowel", 22, *T["a.vowel"], "A", "", off=True)
    else:
        cell(s, x + 364, y + 30, "Cutoff", 22, *T["b.cut"], "90", "Hz")
        cell(s, x + 454, y + 30, "Resonance", 22, *T["b.res"], "20", "%")
        cell(s, x + 544, y + 30, "Drive", 22, *T["b.drive"], "+0.0", "dB")
        cell(s, x + 634, y + 30, "Vowel", 22, *T["b.vowel"], "A", "", off=True)
        cell(s, x + 724, y + 30, "Follows", 22, *T["b.track"], "0", "%")


def output(s, x, y, w, h):
    plate(s, x, y, w, h, screws=True)
    title(s, x + 14, y + 24, w - 28, "Output")
    legend(s, x + 16, y + 52, "Routing", 11.5, DIM)
    seg(s, x + 16, y + 60, 156, 28, ["Serial", "Parallel"], 0)
    # the routing drawn: A then B
    cx = x + 94
    s.text(cx - 40, y + 112, "A", 12.5, CYAN if THEME != "paper" else ACC, SANS, 700, "middle")
    s.line(cx - 28, y + 108, cx + 22, y + 108, LABEL, 1.4)
    s.poly([(cx + 18, y + 104), (cx + 25, y + 108), (cx + 18, y + 112)], fill=LABEL, closed=True)
    s.text(cx + 38, y + 112, "B", 12.5, AMBER if THEME != "paper" else ACC2, SANS, 700, "middle")
    legend(s, x + 16, y + 140, "Oversampling", 11.5, DIM)
    seg(s, x + 16, y + 148, 156, 28, ["1×", "2×", "4×"], 1)
    T = TURN
    cell(s, x + w - 62, y + 40, "Mix", 21, *T["mix"], "100", "%")
    cell(s, x + 64, y + 186, "Spread", 21, *T["spread"], "0.30", "oct")
    cell(s, x + w - 62, y + 186, "Output", 21, *T["out"], "+3.0", "dB")


def leads(s, ends, rows_y, gx):
    """The movers' leads: from each module's jack into the glass, to its row."""
    for i, ((ex, ey), ry) in enumerate(zip(ends, rows_y)):
        col = (AMBER if i == 0 else AMBER_DIM) if THEME != "paper" else ("#6e4205" if i == 0 else "#7a4a07")
        s.circle(ex - 2, ey, 4.2, fill=mix(PLATE, "#000000", 0.6), stroke=col, sw=1.4)
        c1 = ex + 30
        s.path(f"M{ex + 2:.1f},{ey:.1f} C{c1:.1f},{ey:.1f} {gx - 34:.1f},{ry:.1f} {gx + 6:.1f},{ry:.1f}",
               stroke=col, sw=1.8)


def option_a(theme="slate", src="lfo"):
    use(theme)
    s = frame(UNIT, WEAVE[0], theme=theme)
    weave(s, 0, TOP, W, BOT - TOP)
    # the movers, left
    ends = []
    title(s, 16, 62, 248, "Movement", acc=AMBER if THEME != "paper" else ACC2)
    for i, k in enumerate(("lfo", "env", "cur")):
        ends.append(module(s, 14, 72 + i * 130, 252, 124, k, k == src))
    gx, gy, gw, gh = 312, 48, 794, 274
    m = sieve(s, gx, gy, gw, gh, rows=True)
    leads(s, ends, [gy + 52 + i * 15 for i in range(3)], gx)
    settings(s, 312, 334, 794, 124, src)
    strip(s, 14, 472, 786, 146, "A")
    strip(s, 14, 624, 786, 146, "B")
    output(s, 808, 472, 298, 298)
    return s


# ------------------------------------------------------------------ B «Bastidor»
def rack_module(s, x, y, w, h, which):
    """One filter as a rack module: its own response window, its choices, its knobs."""
    plate(s, x, y, w, h, screws=True)
    a = which == "A"
    col = CYAN if a else AMBER
    title(s, x + 14, y + 24, w - 28, "Filter A" if a else "Filter B")
    gx, gy, gw, gh = x + 16, y + 38, w - 32, 170
    glass(s, gx, gy, gw, gh)
    m = Map(gx + 40, gx + gw - 10, gy + 14, gy + gh - 24, 18, -36)
    for d in (12, 0, -12, -24):
        s.line(m.x0, m.y(d), m.x1, m.y(d), PGRID, 1)
        s.text(m.x0 - 6, m.y(d) + 4, f"{d:+d}".replace("+0", "0").replace("-", "−"), 11, P_DIM, MONO, 500, "end")
    for f in (100, 1000, 10000):
        s.text(m.x(f), gy + gh - 8, f"{f // 1000}k" if f >= 1000 else f"{f}", 11, P_DIM, MONO, 500, "middle")
    data_open(s)
    if a:
        pts = [(m.x(20 * 1000 ** (i / 160)), m.y(db(response("ladder", "low", True, A_NOW, A_RES, A_DRIVE,
                                                              20 * 1000 ** (i / 160))))) for i in range(161)]
    else:
        pts = [(m.x(20 * 1000 ** (i / 160)), m.y(db(response("svf", "high", False, B_NOW, B_RES, 0.0,
                                                              20 * 1000 ** (i / 160))))) for i in range(161)]
    s.poly(pts + [(m.x1, m.y1), (m.x0, m.y1)], fill=col, op=0.14, closed=True)
    s.poly(pts, stroke=col, sw=2.2)
    data_close(s)
    s.text(gx + 12, gy + 18, ("Ladder · Low-pass 24 · 380 Hz" if a else "SVF · High-pass 12 · 81 Hz"), 12, col, SANS, 500)
    menu(s, x + 16, y + 220, 150, 28, "Ladder" if a else "SVF")
    seg(s, x + 174, y + 220, 112, 28, ["12 dB", "24 dB"], 1 if a else 0)
    mode_keys(s, x + 296, y + 218, w - 312, 32, 0 if a else 2, dis=(4,) if a else ())
    T = TURN
    keys = (("Cutoff", "a.cut", "900", "Hz"), ("Resonance", "a.res", "62", "%"), ("Drive", "a.drive", "+4.0", "dB"),
            ("Vowel", "a.vowel", "A", "")) if a else \
        (("Cutoff", "b.cut", "90", "Hz"), ("Resonance", "b.res", "20", "%"), ("Drive", "b.drive", "+0.0", "dB"),
         ("Vowel", "b.vowel", "A", ""), ("Follows", "b.track", "0", "%"))
    for i, (lab, k, val, unit) in enumerate(keys):
        cell(s, x + 60 + i * (w - 100) / (len(keys) - 1), y + 258, lab, 24, *T[k], val, unit, off=(lab == "Vowel"))


def option_b():
    use("slate")
    s = frame(UNIT, WEAVE[0])
    weave(s, 0, TOP, W, BOT - TOP)
    rack_module(s, 14, 48, 542, 384, "A")
    rack_module(s, 564, 48, 542, 384, "B")
    # the movers as three tabs over one window
    plate(s, 14, 440, 786, 330, screws=True)
    seg(s, 30, 454, 360, 30, ["LFO", "Follower", "Curve"], 0)
    gx, gy, gw, gh = 30, 496, 360, 160
    glass(s, gx, gy, gw, gh)
    data_open(s)
    s.poly([(gx + gw * i / 200, gy + gh / 2 - (gh / 2 - 10) * lfo_vals(i / 200 / 2)) for i in range(201)],
           stroke=AMBER, sw=2)
    data_close(s)
    s.text(gx, gy + gh + 18, "1/4 · 120 BPM", 12, DIM, SANS, 500)
    T = TURN
    for i, (lab, k, val, unit, off) in enumerate((("Note value", "lfo.div", "1/4", "", False),
                                                  ("Phase", "lfo.phase", "0", "°", False),
                                                  ("Stereo phase", "lfo.stereo", "60", "°", False),
                                                  ("Edge", "lfo.edge", "30", "%", True))):
        cell(s, 460 + (i % 2) * 120, 456 + (i // 2) * 120, lab, 22, *T[k], val, unit, off=off)
    for i, (lab, k, val, unit) in enumerate((("To cutoff", "lfo.cut", "1.60", "oct"), ("To reso", "lfo.res", "0", "%"),
                                             ("To vowel", "lfo.vowel", "0.00", ""))):
        cell(s, 712, 456 + i * 100, lab, 20, *T[k], val, unit, acc=AMBER)
    seg(s, 30, 690, 176, 28, ["Free", "Sync"], 1)
    for i, k in enumerate(SHAPES):
        kx = 30 + i * 25.4
        s.rect(kx, 728, 22.4, 24, 3, fill=KEY, stroke=KEY_ON if i == 0 else EDGE, sw=1)
        shape_glyph(s, kx + 1, 731, 20.4, 18, k, ACC)
    output(s, 808, 440, 298, 330)
    return s


EXTRA = [("cribrum-A-follower.png", "A con el Seguidor elegido (sus ajustes en el panel)"),
         ("cribrum-A-curve.png", "A con la Curva elegida (su carril en el panel)")]


def spanish():
    """The Spanish words (crates/cantus-ui/locales/fx/cribrum.es.txt, modfx) measured against their room."""
    rows = [
        ("Movimiento (title)", tw("MOVIMIENTO", 12, COND, 600, 0.12), 230),
        ("ALCANCE DEL CORTE", tw("ALCANCE DEL CORTE", 11, COND, 600, 0.08), 270),
        ("SEGUIDOR + its range", tw("SEGUIDOR", 11, COND, 600, 0.08), 74),
        ("LO QUE PASA", tw("LO QUE PASA", 11.5, COND, 600, 0.12), 300),
        ("Seno · 1/4 · 120 BPM", tw("Seno · 1/4 · 120 BPM", 11.5, SANS, 500), 220),
        ("Entrada · 5 ms / 150 ms", tw("Entrada · 5 ms / 150 ms", 11.5, SANS, 500), 220),
        ("suma ahora (new)", tw("suma ahora", 11, SANS, 500), 150),
        ("fijado 900 Hz (new)", tw("fijado 900 Hz", 11, SANS, 500), 110),
        ("pasa / se retiene (new)", tw("pasa", 11, SANS, 500) + tw("se retiene", 11, SANS, 500) + 84, 172),
        ("Profundidad hacia", tw("PROFUNDIDAD HACIA", 11.5, COND, 600, 0.10), 230),
        ("Libre | Al tempo", max(tw("Libre", 12, SANS, 600), tw("Al tempo", 12, SANS, 600)), 80),
        ("Entrada | Cadena lateral", tw("Cadena lateral", 12, SANS, 600), 84),
        ("Figura / Fase / Fase estéreo / Borde", tw("Fase estéreo", 12, SANS, 500), 72),
        ("Sensibilidad", tw("Sensibilidad", 12, SANS, 500), 72),
        ("Ataque / Liberación / Rango", tw("Liberación", 12, SANS, 500), 72),
        ("Duración / Suavizado", tw("Suavizado", 12, SANS, 500), 72),
        ("Tramo desde el punto 1", tw("Tramo desde el punto 1", 11.5, SANS, 500), 146),
        ("Corte / Resonancia / Vocal (depth)", tw("Resonancia", 12, SANS, 500), 74),
        ("Saturación (strip)", tw("Saturación", 12, SANS, 500), 78),
        ("Resonancia (hero)", tw("Resonancia", 13, SANS, 500), 110),
        ("Sigue", tw("Sigue", 12, SANS, 500), 78),
        ("En serie | En paralelo", tw("En paralelo", 12, SANS, 600), 74),
        ("CONEXIÓN / SOBREMUESTREO", tw("SOBREMUESTREO", 11.5, COND, 600, 0.10), 160),
        ("Apertura / Mezcla / Salida", tw("Apertura", 12, SANS, 500), 120),
        ("Encendido (B's key)", tw("Encendido", 12, SANS, 600), 94 - 24),
    ]
    return rows


def pairs():
    am = AMBER if THEME != "paper" else ACC2
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim words on plate", DIM, PLATE, "text"),
        ("dim words on the settings plate", DIM, PLATE2, "text"), ("label on the settings plate", LABEL, PLATE2, "text"),
        ("legend on plate", LEGEND, PLATE, "text"), ("value on plate", INK, PLATE, "text"),
        ("title on the weave", LEGEND, WEAVE[0], "text"),
        ("an off knob's word on plate", OFF, PLATE, "text"),
        ("key word", KEY_INK, KEY, "text"), ("chosen key word", KEY_ON_INK, KEY_ON, "text"),
        ("menu word in its well", INK, WELL, "text"),
        ("mover's name, chosen", INK, MOD_SEL, "text"), ("mover's line, chosen", DIM, MOD_SEL, "text"),
        ("mover's name", INK, MOD_CARD, "text"), ("mover's line", DIM, MOD_CARD, "text"),
        ("mover's depth, chosen", am, MOD_SEL, "text"), ("mover's depth", am, MOD_CARD, "text"),
        ("glass words", P_DIM, GLASS, "text"), ("glass ink", P_INK, GLASS, "text"),
        ("A's words", CYAN, GLASS, "text"), ("B's words", AMBER, GLASS, "text"),
        ("a row's words", AMBER_DIM, GLASS, "text"), ("the sum's words", AMBER_HI, GLASS, "text"),
        ("response", CYAN, GLASS, "ui"), ("bars that pass", BARS_LIT, GLASS, "ui"),
        ("bars held back", BARS_DIM, GLASS, "decor"), ("a row", AMBER_DIM, GLASS, "ui"),
        ("knob track on plate", TRACK, PLATE, "ui"), ("value arc on plate", ACC, PLATE, "ui"),
        ("depth arc on the settings plate", am, PLATE2, "ui"), ("default notch", INK, PLATE, "ui"),
        ("chosen mover's edge", am, MOD_SEL, "ui"), ("chosen key's face", KEY_ON, KEY, "ui"),
        ("lead on the weave", AMBER_DIM if THEME != "paper" else "#7a4a07", WEAVE[0], "ui"),
    ]


TEXT = dict(
    hoy_es="La pantalla «Lo que pasa» es buena (la música iluminada donde pasa, los dos filtros y sus tiradores), pero "
           "el movimiento vive en tres tarjetas con una barra y en un panel aparte: no se ve qué mueve el corte ni "
           "hasta dónde; los filtros A y B se turnan en pestañas; perillas pequeñas en tarjetas genéricas.",
    piel_es="Se conserva: «Nocturne», tejido de carbono violeta, la respuesta en cian helado sobre fósforo oscuro y el "
            "movimiento en ámbar; tapas giradas oscuras en su pista lila, interruptores con piloto, leyenda en "
            "versales condensadas, valores en mono, tornillos y reglas.",
    A_es="Los tres que mueven el filtro (LFO, Seguidor, Curva) en una columna a la izquierda, cada uno con su dibujo "
         "en un compás y lo que aporta ahora; de cada uno sale un cable hasta su fila sobre la respuesta: el alcance "
         "del corte que da (el LFO hacia los dos lados, el seguidor y la curva hacia arriba) y, más brillante, la "
         "suma, con un hilo hasta el tirador A. Debajo, los ajustes del elegido y su profundidad hacia el corte, la "
         "resonancia y la vocal. Abajo, los dos filtros a la vez (Corte y Resonancia de A protagonistas) y la salida "
         "con la conexión dibujada A → B.",
    B_es="Un bastidor de dos filtros: dos módulos lado a lado, cada uno con su pequeña ventana de respuesta y sus "
         "perillas; los tres que mueven el filtro como pestañas sobre una sola ventana del LFO.",
    why_es="A enseña de un vistazo qué mueve el filtro y hasta dónde, junto a lo que suena; B es ordenado pero "
           "separa el movimiento de su efecto y repite la pantalla.",
    fault_en="«What passes» is good, but the movement lives in three cards with a bar and a separate panel: nothing "
             "shows what moves the cutoff or how far; Filter A and B take turns behind tabs; small knobs in generic cards",
    A_en="«Sieve»: the three movers (LFO, Follower, Curve) in a column at the left, each its picture over one bar and "
         "what it adds now; a lead from each to its row over the response — the cutoff reach it gives (the LFO both "
         "ways, the follower and the curve upward) — and the sum brighter, a thread down to A's handle; under the "
         "glass the chosen mover's settings and its depth onto cutoff, resonance and vowel; the deck shows both "
         "filters at once (A's Cutoff and Resonance the heroes) and Output with the routing drawn A → B",
    B_en="«Rack»: a two-filter rack — two modules side by side, each its own small response window and knobs; the "
         "movers as three tabs over one LFO window",
    why_en="A shows at a glance what moves the filter and how far, beside what sounds; B is tidy but parts the "
           "movement from its effect and repeats the display",
)

# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each, /10 = sum ÷ 2.5).
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the movers in a column with leads into the glass, their reach as rows over the "
                  "response, the chosen mover's settings under the glass, both filters at once in the deck"],
         still=["the depth knobs ran into Edge; the rows' words ran past the glass's edge; «dB» sat on the ALL row",
                "«as set» was drawn solid, not dashed; two loose notes under the filters; the deck's Output cramped"]),
    dict(n=2, lenses=(5, 5, 4, 4, 4), score=8.8,
         changed=["each row's range printed at its left, after its name (LFO 297 Hz – 2.7 kHz, Follower and Curve "
                  "900 Hz – 1.6 / 1.8 kHz, All 268 Hz – 10.5 kHz); the axis's unit on its top label («+12 dB»)",
                  "«as set» dashed and named; B's own response faint in amber, as today; a «passes / held back» key "
                  "for the bars",
                  "the settings' knobs at 76 px steps, «Depth onto» clear of Edge; the filters' loose notes dropped "
                  "(the dimmed keys and knobs say it); Output 298 px wide with Mix the larger knob"],
         still=["Before scoring, the comparison with today's 200 % shot, mark by mark: the «What passes» and "
                "«Movement» names were lost; the segment keys of the curve were empty; an unexplained line on the "
                "follower's level",
                "measure2 could not see the knobs' tracks (drawn as arcs): every knob read as its cap",
                "the default notches touched the words over the knobs",
                "Spanish: «Encendido» did not fit B's key; «pasa / se retiene» 6 px long",
                "contrast: the chosen mover's plate under 4.5:1 for its amber and lines; off words 3.3:1; Paper's "
                "leads and amber edge too pale"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["«WHAT PASSES» back on the glass's head, «MOVEMENT» over the movers' column (today's card names)",
                  "the curve's lane 330 px wide with today's six segment shapes drawn on their keys («Segment from "
                  "point 1»); the follower's In meter without the unexplained line",
                  "the knobs' tracks are circles dashed to 270° (they render as before; measure2 sees them): every "
                  "knob ≥ 43.6 px visible, Cutoff 87.6, Resonance 71.6, Mix 67.6",
                  "words over knobs 6 px higher: the notches clear them",
                  "the chosen mover's plate a deeper steel (amber 6.1:1, its line 5.7:1); off words 4.5:1 and up; "
                  "Paper's leads, edge and amber the dark amber (≥ 3:1 on the weave)",
                  "B's key 94 px for «Encendido»; the bars' key moved 22 px left",
                  "the strips' knobs spread to their ends (no empty right quarter)",
                  "Measured in Slate, Paper and Night: covered none, smallest text 11 px, 19 knobs 43.6–87.6 px, "
                  "densest 200 × 200 21 items against a median of 9 (the depth knobs over the filter's head), earned"],
         still=["Differs from today on purpose: both filters at once instead of the A | B tabs; the movers' depth arcs "
                "in the skin's movement amber (today cyan); the reach as rows per mover (today one bar through A's "
                "handle and «Cutoff reach» in the LFO's panel); «Spread» is the locale's short form",
                "New strings: «adds now», «set 900 Hz», «passes», «held back», «All»",
                "For code: the rows and dots from the telemetry's moved cutoff; the leads are drawing only (a click on "
                "a mover chooses it, as today's cards); Night's bloom with the kit's glow rings"]),
    dict(n=4, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: Mix in Output was drawn about as "
                  "large as Resonance (68 px): three heroes, the hierarchy blurred"],
         still=["Cutoff and Resonance should lead alone; Mix at the secondary size, the Output card balanced"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Mix at the secondary size (R 21: 45.6 px visible, as Spread and Output), top right of Output, over "
                  "Output's knob: the card's three knobs one size, Cutoff (87.6) and Resonance (71.6) the only heroes",
                  "measure2 and the contrast pairs re-run in Slate, Paper and Night (numbers in the report)"],
         still=["Differs from today on purpose: both filters at once instead of the A | B tabs; the movers' depth arcs "
                "in the skin's movement amber (today cyan); the reach as rows per mover (today one bar through A's "
                "handle and «Cutoff reach» in the LFO's panel); «Spread» is the locale's short form",
                "New strings: «adds now», «set 900 Hz», «passes», «held back», «All»",
                "For code: the rows and dots from the telemetry's moved cutoff; the leads are drawing only (a click on "
                "a mover chooses it, as today's cards); Night's bloom with the kit's glow rings"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", "env"), UNIT, "A-follower")
    save(option_a("slate", "cur"), UNIT, "A-curve")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 48, 560, 330), "Slate: los que mueven y sus filas"),
                     ("slate", (560, 48, 1106, 330), "Slate: lo que pasa"),
                     ("paper", (312, 334, 1106, 460), "Paper: el LFO y su profundidad"),
                     ("night", (14, 472, 800, 770), "Night: los dos filtros")],
                    note="Misma ventana (1120 × 800) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
