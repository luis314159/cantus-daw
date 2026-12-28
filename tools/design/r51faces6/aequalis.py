"""Aequalis (the parametric EQ, 1180 × 640) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/tone.rs AEQUALIS): a precision instrument — blue anodised aluminium
(Material::Anodised), the curve behind smoked glass (Display::Glass, light in Paper as today),
small capped knobs (KnobShape::Cap), pills (SwitchShape::Pill), mono values, the analyser's
second voice in amber.

A «La pestaña» (pick): today's display kept whole — the curve, every band's own curve and its
    handle, the analyser (in, out, key, collisions), the zones and both scales — and the rest
    lifted. Under the glass one band strip: the selected band's editor, joined to its handle
    by a tab that stands under the band's frequency (the eye goes from the dot straight down
    to its numbers): the band's head (power, name, shape menu, ‹ ›, •••), Freq, Gain and Q as
    the heroes, placement and the three switches, then its Dynamics in the same strip with the
    detector's last seconds and the threshold drawn where it is set. The analyser's toggles are
    its legend on the glass (In, Out, Key where they are drawn) and a short row at the tool
    bar (Freeze, Grab, Collisions, the settings menu); Output a small card at the end.
B «Consola»: a console EQ strip: the curve small across the top and four fixed sections
    (Low, Low mid, High mid, High) with their knobs in columns, as a desk channel's EQ.
"""
import math
import random

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, contrast  # noqa: F401

UNIT = "aequalis"
NAME_ES = "Aequalis (ecualizador)"
DIRS = {"A": "«La pestaña»", "B": "«Consola»"}
PICK = "A"
W, H = 1180, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# Band colours (today's), the sum's and the analyser's.
BAND_DARK = ["#f0a23a", "#4fb4e6", "#b36cf0", "#4fc07a", "#f25a5a", "#e6c23e"]
BAND_PAPER = ["#a14d00", "#1f6f9e", "#7a3fb8", "#2a7f4a", "#c0302d", "#7d6300"]
BAND_COL = list(BAND_DARK)
THEMES = {
    "slate": dict(GLOW=0, CASE="#19212e", PLATE="#2c3238", PLATE_HI="#353c43", EDGE="#0d1116", INK="#eef3f7",
                  LABEL="#d7e0e8", DIM="#a9b6c2", ACC="#56c8f0", ACC_T="#6fd2f4", WELL="#0d1216",
                  WELL_EDGE="#000000", KEY="#343b43", KEY_ON="#1d5f78", KEY_ON_INK="#eaf8ff",
                  GLASS="#182127", GLASS_HI="#1f2a31", GRID="#2b3840", G_INK="#e6eef4", G_DIM="#a8b8c4",
                  SUM="#5ac8f2", ZERO="#7d8f9c", IN_FILL="#6b6655", IN_EDGE="#8d8670", OUT="#f6c27a",
                  KEYC="#d9e2ea", HATCH="#e0524f", TRACK="#1c2228", CAP=("#f2f4f6", "#a3aab2", "#636a73"),
                  SKIRT="#22282e", NOTCH="#c9d3dc", SHADE=0.40, RIM="#7d858d", NOW="#ff8c86"),
    "paper": dict(GLOW=0, CASE="#dfe3ec", PLATE="#eef2f6", PLATE_HI="#f6f8fa", EDGE="#a9b4c0", INK="#0f1a24",
                  LABEL="#1d2b38", DIM="#4b5b6a", ACC="#1679a6", ACC_T="#0f6a93", WELL="#fbfcfd",
                  WELL_EDGE="#9aa7b4", KEY="#e3e8ee", KEY_ON="#bfe3f3", KEY_ON_INK="#0b3c52",
                  GLASS="#c3d8e8", GLASS_HI="#d2e2ee", GRID="#a6bccd", G_INK="#0f2230", G_DIM="#3a5163",
                  SUM="#0e5f86", ZERO="#5b7183", IN_FILL="#9e9a8c", IN_EDGE="#7c776a", OUT="#7a5418",
                  KEYC="#344656", HATCH="#c0302d", TRACK="#c3ccd6", CAP=("#ffffff", "#d3d9df", "#8d959e"),
                  SKIRT="#3a434c", NOTCH="#3a4a59", SHADE=0.14, RIM="#3a434c", NOW="#b3231f"),
    "night": dict(GLOW=1, CASE="#0e1d33", PLATE="#232a31", PLATE_HI="#2b333b", EDGE="#06090c", INK="#ecf3f8",
                  LABEL="#d2dde7", DIM="#a2b2bf", ACC="#4fc3ef", ACC_T="#6ad0f5", WELL="#080c10",
                  WELL_EDGE="#000000", KEY="#2c343c", KEY_ON="#17566e", KEY_ON_INK="#e6f7ff",
                  GLASS="#11202a", GLASS_HI="#172935", GRID="#22343f", G_INK="#e2edf4", G_DIM="#a2b6c4",
                  SUM="#5ac8f2", ZERO="#748896", IN_FILL="#5f5a4a", IN_EDGE="#857e68", OUT="#f6c27a",
                  KEYC="#d2dde6", HATCH="#e0524f", TRACK="#161c21", CAP=("#e9ecef", "#9aa2aa", "#5b626a"),
                  SKIRT="#1b2126", NOTCH="#c2ccd5", SHADE=0.5, RIM="#79828a", NOW="#ff8c86"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])
    BAND_COL[:] = BAND_PAPER if theme == "paper" else BAND_DARK


use("slate")

# ------------------------------------------------------------------ the laws (analog prototypes,
# what Natural phase follows up to Nyquist: cantus-dsp aequalis, eq_editor_display's curves)
# The bands of today's shot: 1 low cut 70 Hz 24 dB/oct, 2 bell 320 Hz −4.5 dB Q 1.2, 3 bell
# 2.8 kHz +5.5 dB Q 0.9, 4 high shelf 8.9 kHz +3 dB, 5 dynamic bell 6.2 kHz 0 dB Q 3 (thr −34,
# range −7, ratio 4, att 2 ms, rel 90 ms; −3.0 dB now), 6 high shelf 14 kHz −2.5 dB on the side.
BANDS = [
    dict(n=1, shape="lowcut", f=70.0, g=0.0, q=0.71, slope=24),
    dict(n=2, shape="bell", f=320.0, g=-4.5, q=1.2),
    dict(n=3, shape="bell", f=2800.0, g=5.5, q=0.9),
    dict(n=4, shape="hshelf", f=8900.0, g=3.0, q=0.71),
    dict(n=5, shape="bell", f=6200.0, g=0.0, q=3.0, dyn=True, rng=-7.0, now=-3.0),
    dict(n=6, shape="hshelf", f=14000.0, g=-2.5, q=0.71, side=True),
]
SEL = 4          # band 5 (index 4) selected, band 3 with it («Band 5 +1»)
SEL_MORE = [2]


def mag_db(b, f, gain=None):
    """The band's magnitude in dB at f (analog prototype, RBJ forms; Butterworth cuts)."""
    g = b["g"] if gain is None else gain
    w = f / b["f"]
    q = b["q"]
    if b["shape"] == "bell":
        A = 10 ** (g / 40)
        re_n, im_n = 1 - w * w, w * A / q
        re_d, im_d = 1 - w * w, w / (A * q)
        return 10 * math.log10((re_n ** 2 + im_n ** 2) / (re_d ** 2 + im_d ** 2))
    if b["shape"] in ("hshelf", "lshelf"):
        A = 10 ** (g / 40)
        s = w if b["shape"] == "hshelf" else 1 / w
        # H(s) = A (A s² + √A/Q s + 1)/(s² + √A/Q s + A), s = jw
        k = math.sqrt(A) / q
        re_n, im_n = A * (1 - A * s * s), A * k * s
        re_d, im_d = A - s * s, k * s
        return 10 * math.log10((re_n ** 2 + im_n ** 2) / (re_d ** 2 + im_d ** 2))
    if b["shape"] == "lowcut":
        n = b["slope"] / 6
        return -10 * math.log10(1 + (1 / w) ** (2 * n))
    return 0.0


def total_db(f):
    return sum(mag_db(b, f, b["g"] + (b.get("now", 0.0) if b.get("dyn") else 0.0)) for b in BANDS)


# The glass: frequency 20 Hz … 20 kHz (log), gain ±18 dB, the analyser −20 … −92 dBFS.
GX0, GX1 = 18, 1162
GY0, GY1 = 72, 446
DB = 18.0


GUTTER = 40      # the right gutter: the analyser's dBFS scale, nothing drawn across it


def fx(f):
    return GX0 + (GX1 - GUTTER - GX0) * math.log10(f / 20.0) / 3.0


def gy(db):
    return GY0 + 8 + (GY1 - 4 - (GY0 + 8)) * (DB - db) / (2 * DB)


def ay(dbfs):
    return 148 + (-20.0 - dbfs) * 4.2


def spectra():
    """The demo's spectra: a voice on 220 Hz with sibilant air (in), the same after the bands
    (out), and the key strip's bass, kick and guitar chord (key), each on the analyser's
    4.5 dB/oct tilt."""
    rnd = random.Random(11)
    fs = [20 * 1000 ** (i / 239) for i in range(240)]
    pre, key = [], []
    for f in fs:
        tilt = 4.5 * math.log2(f / 1000.0)
        h = f / 220.0
        harm = math.exp(-((h - round(h)) ** 2) / 0.006) if 180 < f < 3000 else 0.0
        voice = -74 + 12 * math.exp(-((math.log2(f / 600)) ** 2) / 3.0) + 7 * harm
        air = -86 + 10 * math.exp(-((math.log2(f / 7000)) ** 2) / 1.2)
        lvl = 10 * math.log10(10 ** (voice / 10) + 10 ** (air / 10)) + tilt * 0.55 + rnd.uniform(-0.6, 0.6)
        if f < 110:
            lvl -= (110 - f) * 0.25
        pre.append(lvl)
        bass = -60 + 14 * math.exp(-((math.log2(f / 70)) ** 2) / 0.8)
        chord = -70 + 10 * math.exp(-((math.log2(f / 500)) ** 2) / 1.6)
        k = 10 * math.log10(10 ** (bass / 10) + 10 ** (chord / 10)) + tilt * 0.5 + rnd.uniform(-0.6, 0.6)
        key.append(k)
    post = [p + total_db(f) for p, f in zip(pre, fs)]
    return fs, pre, post, key


# ------------------------------------------------------------------ parts
def _log(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def _lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, mix(CASE, "#ffffff", 0.05)), (1, mix(CASE, "#000000", 0.10))]))
    # the anodised brush: fine horizontal lines, faint
    for y in range(TOP + 3, BOT, 3):
        s.line(0, y, W, y, "#ffffff" if THEME != "paper" else "#000000", 0.5, op=0.018)


def panel(s, x, y, w, h, r=6):
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PLATE_HI), (1, PLATE)]), stroke=EDGE, sw=1)
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def heading(s, x, y, text, w=None, size=12, dot=None):
    """A card's name (the engraved plate's semibold, as is) and its printed rule."""
    tx = x
    if dot is not None:
        s.rect(x, y - 10, 3, 12, 1.2, fill=dot)
        tx = x + 9
    s.text(tx, y, text, size, LABEL, SANS, 600)
    if w:
        rx = tx + tw(text, size, SANS, 600) + 10
        s.line(rx, y - 4, x + w, y - 4, DIM, 0.8, op=0.45)


def knob(s, cx, cy, r, v, default, col=None, sw=3.0):
    """KnobShape::Cap: a knurled skirt with a lit rim under a silver cap; the value as an arc
    from the parameter's default in the band's colour (or the accent); the kit's notch at the
    default when it is not an end (kit/knob.rs paint_track)."""
    col = col or ACC
    R = r + 5
    s.path(arc(cx, cy, R, ang(0), ang(1)), stroke=TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, R, ang(min(v, default)), ang(max(v, default))), stroke=col, sw=sw,
               extra=' stroke-linecap="round"')
    if 0.002 < default < 0.998:
        a = ang(default)
        x0, y0 = pt(cx, cy, R + 2.5, a)
        x1, y1 = pt(cx, cy, R + 6.5, a)
        s.line(x0, y0, x1, y1, NOTCH, 1.4)
    s.circle(cx, cy + 1.2, r, fill="#000", op=0.5, filt=s.shadow(2, 2, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.18)), (1, mix(SKIRT, "#000000", 0.35))]))
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.78, a)
        x1, y1 = pt(cx, cy, r - 0.9, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.14), 0.7, op=0.8)
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    cr = r * 0.62
    hi, mid, lo = CAP
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, hi), (0.55, mid), (1, lo)], cx=0.38, cy=0.3, r=0.85))
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.1, a)
    x1, y1 = pt(cx, cy, r - 1.6, a)
    s.line(x0, y0, x1, y1, "#14181c", max(1.8, r * 0.09))


def value(s, cx, y, val, unit, size=12.5, anchor="middle", ink=None):
    """A mono value with its unit dimmed (today's «6.2 kHz»)."""
    ink = ink or INK
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) + 3 if unit else 0
    x0 = cx - (vw + uw) / 2 if anchor == "middle" else (cx if anchor == "start" else cx - vw - uw)
    s.text(x0, y, val, size, ink, MONO, 500)
    if unit:
        s.text(x0 + vw + 3, y, unit, 11, DIM, SANS, 500)


def cell(s, cx, top, label, v, default, val, unit, r=20, col=None):
    """Name over the knob, its value under it."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 26 + r + 5
    knob(s, cx, cy, r, v, default, col)
    value(s, cx, cy + r + 20, val, unit)
    return cy


def pill(s, x, y, w, h, label, on, size=11.5, col=None):
    """SwitchShape::Pill: today's toggle — a small pill with its knob, the word after it."""
    col = col or ACC
    s.rect(x, y, w, h, h / 2 if h < 22 else 5, fill=s.lin([(0, mix(KEY, "#ffffff", 0.06)), (1, KEY)]),
           stroke=EDGE, sw=0.8)
    px, py, pw, ph = x + 8, y + h / 2 - 6, 24, 12
    s.rect(px, py, pw, ph, 6, fill=col if on else mix(KEY, "#000000", 0.35), stroke=EDGE, sw=0.6)
    kx = px + pw - 6 if on else px + 6
    s.circle(kx, py + 6, 4.6, fill="#ffffff" if on else mix(DIM, KEY, 0.2))
    s.text(px + pw + 8, y + h / 2 + size * 0.36, label.upper(), size - 0.5, INK if on else LABEL, SANS, 500,
           track=0.04)


def key_btn(s, x, y, w, h, label, on=False, size=12):
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY_ON if on else KEY, "#ffffff", 0.08)), (1, KEY_ON if on else KEY)]),
           stroke=ACC if on else EDGE, sw=1 if on else 0.8)
    s.text(x + w / 2, y + h / 2 + size * 0.36, label, size, KEY_ON_INK if on else INK, SANS, 500, "middle")


def seg(s, x, y, w, h, labels, chosen, size=12, widths=None):
    s.rect(x, y, w, h, 4, fill=mix(KEY, "#000000", 0.25), stroke=EDGE, sw=0.8)
    xs = [x]
    for k in (widths or [w / len(labels)] * len(labels)):
        xs.append(xs[-1] + k)
    for i, lab in enumerate(labels):
        a, b = xs[i], xs[i + 1]
        if i == chosen:
            s.rect(a + 2, y + 2, b - a - 4, h - 4, 3, fill=KEY_ON, stroke=ACC, sw=0.8)
        elif i and i != chosen + 1:
            s.line(a, y + 5, a, y + h - 5, DIM, 0.8, op=0.4)
        s.text((a + b) / 2, y + h / 2 + size * 0.36, lab, size, KEY_ON_INK if i == chosen else LABEL, SANS,
               600 if i == chosen else 500, "middle")


def menu(s, x, y, w, h, text, size=12, align="start"):
    well(s, x, y, w, h, 4, ground=WELL, edge=WELL_EDGE)
    tx = x + 10 if align == "start" else x + (w - 14) / 2
    s.text(tx, y + h / 2 + size * 0.36, text, size, INK, SANS, 500, "start" if align == "start" else "middle")
    cx, cy = x + w - 13, y + h / 2
    s.poly([(cx - 4.5, cy - 2), (cx, cy + 2.5), (cx + 4.5, cy - 2)], stroke=DIM, sw=1.5)


def chevrons(s, x0, x1, cy, col=None):
    col = col or DIM
    s.poly([(x0 + 4, cy - 5), (x0, cy), (x0 + 4, cy + 5)], stroke=col, sw=1.6)
    s.poly([(x1 - 4, cy - 5), (x1, cy), (x1 - 4, cy + 5)], stroke=col, sw=1.6)


def dots(s, x, y, col=None):
    """The ••• menu: three round dots."""
    for k in range(3):
        s.circle(x + k * 6, y, 1.9, fill=col or LABEL)


def power(s, x, cy, on, col):
    """The band's power: today's small red pill."""
    s.rect(x, cy - 6, 22, 12, 6, fill=col if on else mix(KEY, "#000000", 0.3), stroke=EDGE, sw=0.6)
    s.circle(x + 16 if on else x + 6, cy, 4.4, fill="#ffffff")


ZONES = [("Sub", 36), ("Bass", 122), ("Low mid", 350), ("Mid", 990), ("High mid", 2800), ("Presence", 4900),
         ("Treble", 10700)]
ZONES_ES = ["Sub", "Graves", "Medios bajos", "Medios", "Medios altos", "Presencia", "Agudos"]


def hatch_def(s, col, step=6, sw=1.1, op=0.55):
    i = s.uid("ht")
    s.defs.append(f'<pattern id="{i}" width="{step}" height="{step}" patternUnits="userSpaceOnUse" '
                  f'patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="{step}" stroke="{col}" '
                  f'stroke-width="{sw}" stroke-opacity="{op}"/></pattern>')
    return f"url(#{i})"


def glass(s, x0=GX0, y0=GY0, x1=GX1, y1=GY1, names=True, es=False):
    """The smoked glass, its grid, the zones' names (a row of their own, nothing drawn there),
    the gain scale left, the analyser's dBFS scale right."""
    s.rect(x0 - 2, y0 - 2, x1 - x0 + 4, y1 - y0 + 4, 6, fill=EDGE)
    s.rect(x0, y0, x1 - x0, y1 - y0, 4, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    for f in (30, 40, 50, 60, 70, 80, 90, 200, 300, 400, 600, 700, 800, 900, 2000, 3000, 4000, 6000, 7000, 8000,
              9000):
        s.line(fx(f), y0 + 24, fx(f), y1, GRID, 0.6, op=0.45)
    for f in (100, 1000, 10000):
        s.line(fx(f), y0 + 24, fx(f), y1, GRID, 1.0)
    for d in (12, 6, -6, -12):
        s.line(x0, gy(d), x1 - GUTTER, gy(d), GRID, 0.8, op=0.8)
    if names:
        for k, (nm, f) in enumerate(ZONES):
            s.text(fx(f), y0 + 16, ZONES_ES[k] if es else nm, 12, G_INK, SANS, 600, "middle")
    for d in (12, 6, 0, -6, -12):
        s.text(x0 + 6, gy(d) - 4, f"{d:+d}" if d else "0", 11.5, ACC if THEME != "paper" else ACC_T, MONO, 500)
    s.text(x0 + 6, gy(18) + 12, "+18", 11.5, ACC if THEME != "paper" else ACC_T, MONO, 500)
    s.text(x0 + 6 + tw("+18", 11.5, MONO, 500) + 3, gy(18) + 12, "dB", 11, G_DIM, SANS, 500)
    s.text(x0 + 6, y1 - 6, "−18", 11.5, ACC if THEME != "paper" else ACC_T, MONO, 500)
    gx = x1 - GUTTER
    s.line(gx, y0 + 24, gx, y1, GRID, 1.0)
    for d in (-20, -40, -60, -80):
        s.text(x1 - 5, ay(d) + 4, f"−{-d}", 11.5, G_DIM, MONO, 500, "end")
    s.text(x1 - 5, ay(-20) - 12, "dBFS", 11, G_DIM, SANS, 500, "end")


def band_path(b, gain=None, x0=GX0, x1=GX1):
    pts = []
    for i in range(0, 361):
        f = 20 * 1000 ** (i / 360)
        d = mag_db(b, f, gain)
        pts.append((fx(f), min(max(gy(d), GY0 + 24), GY1)))
    return pts


def draw_analyser(s, fs, pre, post, key, show_key=True):
    bottom = GY1
    top_clip = GY0 + 26
    poly = [(fx(fs[0]), bottom)] + [(fx(f), min(max(ay(v), top_clip), bottom)) for f, v in zip(fs, pre)] + \
        [(fx(fs[-1]), bottom)]
    s.poly(poly, fill=IN_FILL, op=0.55 if THEME != "paper" else 0.5, closed=True)
    s.poly([(fx(f), min(max(ay(v), top_clip), bottom)) for f, v in zip(fs, pre)], stroke=IN_EDGE, sw=1, op=0.8)
    # collisions: where this strip's out and the key's are both loud (both over −64 dBFS)
    hs = hatch_def(s, HATCH)
    runs, cur = [], []
    for f, p, k in zip(fs, post, key):
        if p > -64 and k > -64 and 150 < f < 4000:
            cur.append((f, min(p, k)))
        elif cur:
            runs.append(cur)
            cur = []
    if cur:
        runs.append(cur)
    for r in runs:
        if len(r) < 3:
            continue
        top = [(fx(f), min(max(ay(v), top_clip), bottom)) for f, v in r]
        s.poly([(top[0][0], bottom)] + top + [(top[-1][0], bottom)], fill=hs, closed=True)
        s.poly(top, stroke=HATCH, sw=1.6)
    s.poly([(fx(f), min(max(ay(v), top_clip), bottom)) for f, v in zip(fs, post) if ay(v) < bottom - 1],
           stroke=OUT, sw=1.4, op=0.95)
    if show_key:
        s.poly([(fx(f), min(max(ay(v), top_clip), bottom)) for f, v in zip(fs, key)], stroke=KEYC, sw=1.3,
               op=0.75, closed=False)
        s.body[-1] = s.body[-1].replace("/>", ' stroke-dasharray="6 5"/>')


def handle(s, x, y, n, col, sel=False, more=False):
    if sel:
        s.circle(x, y, 15, fill="none", stroke=col, sw=1.6, op=0.9)
    elif more:
        s.circle(x, y, 14, fill="none", stroke=col, sw=1.2, op=0.7)
    s.circle(x, y, 10, fill="#ffffff" if THEME != "paper" else "#ffffff")
    s.circle(x, y, 8.6, fill=col)
    s.text(x, y + 4, str(n), 11, "#101418", SANS, 600, "middle")


def curves(s, sel=SEL, more=SEL_MORE):
    """Every band's own curve (fill to 0 dB, its colour), the dynamic band's reach, the sum,
    the handles."""
    zero = gy(0)
    for k, b in enumerate(BANDS):
        col = BAND_COL[k]
        g = b["g"] + (b.get("now", 0.0) if b.get("dyn") else 0.0)
        pts = band_path(b, g)
        if b["shape"] != "lowcut":
            s.poly([(GX0, zero)] + pts + [(fx(20000), zero)], fill=col, op=0.16 if k in [sel] + more else 0.09,
                   closed=True)
        s.poly(pts, stroke=col, sw=1.5, op=0.9)
        if b.get("dyn"):
            s.poly(band_path(b, b["g"] + b["rng"]), stroke=col, sw=1.2, op=0.85)
            s.body[-1] = s.body[-1].replace("/>", ' stroke-dasharray="4 4"/>')
    pts = []
    for i in range(0, 481):
        f = 20 * 1000 ** (i / 480)
        pts.append((fx(f), min(max(gy(total_db(f)), GY0 + 24), GY1)))
    if GLOW:
        # Night: the sum blooms on the glass (the kit's glow rings in code)
        i = s.uid("bl")
        s.defs.append(f'<filter id="{i}" x="-5%" y="-20%" width="110%" height="140%">'
                      f'<feGaussianBlur stdDeviation="3.2"/></filter>')
        s.poly(pts, stroke=SUM, sw=6, op=0.55)
        s.body[-1] = s.body[-1].replace("/>", f' filter="url(#{i})"/>')
    s.poly(pts, stroke=SUM, sw=3.0)


def handles(s, sel=SEL, more=SEL_MORE):
    for k, b in enumerate(BANDS):
        col = BAND_COL[k]
        x = fx(b["f"])
        y = gy(0 if b["shape"] == "lowcut" else b["g"])
        if b.get("dyn"):
            # the reach: from the set gain down to the range, the arrow at its depth, «now» a bar
            y1 = gy(b["g"] + b["rng"])
            s.line(x, y + 11, x, y1 - 4, col, 1.3, dash="3 3")
            s.poly([(x - 5, y1 - 8), (x, y1), (x + 5, y1 - 8)], fill=col, closed=True)
            yn = gy(b["g"] + b["now"])
            s.line(x - 9, yn, x + 9, yn, col, 2.4)
        handle(s, x, y, b["n"], col, k == sel, k in more)
        if b.get("side"):
            s.rect(x + 12, y - 22, 15, 15, 3, fill="#3f8fd8")
            s.text(x + 19.5, y - 10.5, "S", 11, "#ffffff", SANS, 600, "middle")


def axis(s, sel=SEL):
    """The frequency row under the glass, each band's triangle in its colour."""
    for f, lab in AXIS_LABELS:
        s.text(fx(f), GY1 + 19, lab, 11.5, LABEL, MONO, 500, "middle")
    for k, b in enumerate(BANDS):
        if k == sel:
            continue
        x = fx(b["f"])
        s.poly([(x - 5, GY1 + 3), (x + 5, GY1 + 3), (x, GY1 + 10)], fill=BAND_COL[k], closed=True)


def tool_row(s, es=False):
    """Key strip, Match, Piano, the display's range, the processing mode; the analyser's Freeze,
    Grab, Collisions and its settings."""
    y, h = 44, 24
    menu(s, 18, y, 150, h, "Strip 2 · Kick", size=12)
    key_btn(s, 176, y, 70, h, "Igualar" if es else "Match")
    x = 176 + 70 + 8
    menu(s, x, y, 80, h, "±18 dB", size=12)
    x += 92
    labs = ["Lat. cero", "Natural", "Lineal"] if es else ["Zero lat.", "Natural", "Linear"]
    ws = [tw(l, 12, SANS, 600) + 22 for l in labs]
    seg(s, x, y, sum(ws), h, labs, 1, size=12, widths=ws)
    x += sum(ws) + 18
    for lab_en, lab_es, on in (("Freeze", "Congelar", False), ("Grab", "Agarrar", False),
                               ("Collisions", "Colisiones", True)):
        lab = lab_es if es else lab_en
        wdt = 48 + tw(lab.upper(), 11.5, SANS, 500, 0.04)
        pill(s, x, y, wdt, h, lab, on, 12)
        x += wdt + 6
    txt = "Alta · Media · 90 dB · 4.5 dB/oct" if es else "High · Medium · 90 dB · 4.5 dB/oct"
    mw = GX1 - x - 2
    size = 12 if tw(txt, 12, SANS, 500) + 34 <= mw else 11.5
    menu(s, x + 2, y, mw, h, txt, size=size)
    return x


def legend_keys(s, es=False):
    """The analyser's In, Out and Key: its legend is the toggle, in the glass's top-left corner
    (no data is drawn there: the curves stay under +6 dB and the spectra under −50 dBFS on the
    left), each lit when shown. Piano, which opens a keyboard under the axis, at that row's
    left end."""
    x, y, h = GX0 + 8, GY0 + 30, 20
    for lab_en, lab_es, kind in (("In", "Entrada", "fill"), ("Out", "Salida", "line"), ("Key", "Clave", "dash")):
        lab = lab_es if es else lab_en
        wdt = 23 + tw(lab, 11, SANS, 500) + 6
        s.rect(x, y, wdt, h, 4, fill=KEY_ON, stroke=ACC, sw=0.8)
        if kind == "fill":
            s.rect(x + 5, y + 5, 13, 10, 2, fill=IN_FILL, stroke=IN_EDGE, sw=0.8)
        elif kind == "line":
            s.line(x + 5, y + 10, x + 18, y + 10, OUT, 2.4)
        else:
            s.line(x + 5, y + 10, x + 18, y + 10, KEYC, 1.6, dash="3 2")
        s.text(x + 22, y + 14, lab, 11, KEY_ON_INK, SANS, 500)
        x += wdt + 4
    pill(s, GX0, GY1 + 5, 84, 20, "Piano", False, 11.5)
    return x


DECK_Y, DECK_B = 474, 610
OUT_X0, OUT_X1 = 18, 170
STRIP_X0, STRIP_X1 = 178, GX1


AXIS_LABELS = ((50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"), (5000, "5k"),
               (10000, "10k"))
EAR_W, EAR_TOP = 30, 466       # the tab: 30 px wide, rising from the strip to just under the axis words


def strip_outline(s, x0, y0, x1, y1, tab_x, col):
    """The strip, its top edge rising into the tab at the band's x."""
    e0, e1 = tab_x - EAR_W / 2, tab_x + EAR_W / 2
    d = (f"M{x0 + 6},{y0} L{e0 - 4},{y0} Q{e0},{y0} {e0},{y0 - 4} L{e0},{EAR_TOP + 4} Q{e0},{EAR_TOP} {e0 + 4},{EAR_TOP} "
         f"L{e1 - 4},{EAR_TOP} Q{e1},{EAR_TOP} {e1},{EAR_TOP + 4} L{e1},{y0 - 4} Q{e1},{y0} {e1 + 4},{y0} "
         f"L{x1 - 6},{y0} Q{x1},{y0} {x1},{y0 + 6} L{x1},{y1 - 6} Q{x1},{y1} {x1 - 6},{y1} L{x0 + 6},{y1} "
         f"Q{x0},{y1} {x0},{y1 - 6} L{x0},{y0 + 6} Q{x0},{y0} {x0 + 6},{y0} Z")
    s.path(d, fill="#000", op=SHADE, extra=' transform="translate(0,1.5)"')
    s.path(d, fill=s.lin([(0, PLATE_HI), (1, PLATE)]), stroke=EDGE, sw=1)


def band_tab(s, tx, tab_x, n, col, y0):
    """The link from the band's dot to its editor, unmistakable: the axis marker enlarged in the
    band's colour, a solid line down (broken round any axis word in its way) and the tab — an
    ear of the strip in the band's colour with the band's number on it."""
    s.poly([(tx - 7, GY1 + 2), (tx + 7, GY1 + 2), (tx, GY1 + 11)], fill=col, closed=True)
    # the line: from the marker to the ear's top, gapped where an axis word stands
    y_a, y_b = GY1 + 11, EAR_TOP
    gaps = []
    for f, lab in AXIS_LABELS:
        lx, w = fx(f), tw(lab, 11.5, MONO, 500)
        for x_line in (tx, tab_x):
            if lx - w / 2 - 3 < x_line < lx + w / 2 + 3:
                gaps.append((GY1 + 8, GY1 + 22))
    if abs(tab_x - tx) < 0.5:
        if gaps:
            s.line(tx, y_a, tx, GY1 + 8, col, 2)
            s.line(tx, GY1 + 22, tx, y_b, col, 2)
        else:
            s.line(tx, y_a, tx, y_b, col, 2)
    else:  # a band under ~80 Hz: the tab stops at the strip's start, the leader slants to it
        s.line(tx, y_a, tab_x, y_b, col, 2)
    s.rect(tab_x - EAR_W / 2 + 3, EAR_TOP + 3, EAR_W - 6, y0 + 8 - EAR_TOP - 3, 4, fill=col)
    ink = "#101418" if contrast("#101418", col) >= contrast("#ffffff", col) else "#ffffff"
    s.text(tab_x, EAR_TOP + 13, str(n), 12, ink, SANS, 600, "middle")


def history(s, x, y, w, h):
    """The detector's last seconds (fill), the threshold dashed where it is set (drag it) —
    today's mini display, at the strip's end."""
    s.rect(x, y, w, h, 4, fill=GLASS, stroke=EDGE, sw=1)
    data_open(s)
    rnd = random.Random(5)
    pts = []
    for i in range(0, int(w) - 6):
        t_ = i / (w - 7)
        burst = 1.0 if (int(t_ * 6) % 2 == 1 and (t_ * 6) % 1 < 0.45) else 0.0
        lvl = -46 + 16 * burst + rnd.uniform(-2.5, 2.5)
        yy = y + 8 + (h - 14) * (-lvl - 18) / 42
        pts.append((x + 3 + i, min(max(yy, y + 6), y + h - 4)))
    s.poly([(x + 3, y + h - 3)] + pts + [(x + w - 4, y + h - 3)], fill=ACC, op=0.22, closed=True)
    s.poly(pts, stroke=ACC, sw=1)
    data_close(s)
    ty = y + 8 + (h - 14) * (34 - 18) / 42
    s.line(x + 2, ty, x + w - 2, ty, ACC_T if THEME == "paper" else "#9fe2fa", 1.2, dash="4 3")


def band_strip(s, sel=SEL, es=False):
    """The selected band's editor, one strip, its tab under the band's frequency."""
    b = BANDS[sel]
    col = BAND_COL[sel]
    x0, x1 = STRIP_X0, STRIP_X1
    y0, y1 = DECK_Y, DECK_B
    tx = fx(b["f"])
    tab_x = min(max(tx, x0 + EAR_W / 2 + 4), x1 - EAR_W / 2 - 4)
    strip_outline(s, x0, y0, x1, y1, tab_x, col)
    band_tab(s, tx, tab_x, b["n"], col, y0)
    # head: power, name, •••; the shape menu with ‹ ›; placement; three switches
    hw = 278
    power(s, x0 + 12, y0 + 18, True, col)
    s.text(x0 + 42, y0 + 23, "Banda 5 +1" if es else "Band 5 +1", 13, INK, SANS, 600)
    dots(s, x0 + hw - 4, y0 + 19)
    chevrons(s, x0 + 12, x0 + 12 + hw, y0 + 47)
    menu(s, x0 + 26, y0 + 35, hw - 28, 24, "Campana" if es else "Bell", size=12.5)
    seg(s, x0 + 12, y0 + 68, hw, 24, ["St", "L", "R", "M", "S"], 0, size=12)
    pw = [("Solo", "Solo", False, None), ("Dynamic", "Dinámica", True, col), ("Gain–Q", "Gan.–Q", False, None)]
    ws = [44 + tw((es_ if es else en).upper(), 11.5, SANS, 500, 0.04) for en, es_, _, _ in pw]
    gap = (hw - sum(ws)) / 2
    px = x0 + 12
    for (en, es_, on, c), wd in zip(pw, ws):
        pill(s, px, y0 + 100, wd, 26, es_ if es else en, on, 12, col=c)
        px += wd + gap
    # the three heroes: Freq, Gain, Q (the band's colour on their arcs)
    hx = x0 + 12 + hw + 50
    for i, (lab_en, lab_es, v, dflt, val, unit) in enumerate((
            ("Freq", "Frec.", _log(b["f"], 10, 30000), _log(1000, 10, 30000), "6.2", "kHz"),
            ("Gain", "Ganancia", _lin(b["g"], -30, 30), 0.5, "+0.0", "dB"),
            ("Q", "Q", _log(b["q"], 0.025, 40), _log(1.0, 0.025, 40), "3.00", ""))):
        cell(s, hx + i * 82, y0 + 2, lab_es if es else lab_en, v, dflt, val, unit, r=27, col=col)
    # its dynamics, in the same strip: on is the Dynamic switch; above/below; the detector;
    # five knobs; the last seconds with the threshold
    dx = hx + 2 * 82 + 50
    s.line(dx - 12, y0 + 12, dx - 12, y1 - 12, DIM, 0.8, op=0.4)
    s.rect(dx, y0 + 13, 3, 12, 1.2, fill=col)
    s.text(dx + 9, y0 + 23, "Dinámica" if es else "Dynamics", 12.5, LABEL, SANS, 600)
    cx0 = dx + 9 + (tw("Dinámica" if es else "Dynamics", 12.5, SANS, 600) + 14)
    above = "Sobre el umbral" if es else "Above threshold"
    cw = tw(above, 12, SANS, 500) + 40
    chevrons(s, cx0, cx0 + cw, y0 + 18)
    s.text(cx0 + cw / 2, y0 + 23, above, 12, INK, SANS, 500, "middle")
    kx = dx + 24
    for i, (lab_en, lab_es, v, dflt, val, unit) in enumerate((
            ("Threshold", "Umbral", _lin(-34, -80, 0), _lin(-24, -80, 0), "−34", "dB"),
            ("Range", "Rango", _lin(-7, -30, 30), _lin(-6, -30, 30), "−7", "dB"),
            ("Ratio", "Relación", _log(4, 1, 20), _log(4, 1, 20), "4.0", ":1"),
            ("Attack", "Ataque", _log(2, 0.1, 300), _log(10, 0.1, 300), "2.0", "ms"),
            ("Release", "Liberación", _log(90, 5, 3000), _log(120, 5, 3000), "90", "ms"))):
        cell(s, kx + i * 60, y0 + 28, lab_es if es else lab_en, v, dflt, val, unit, r=19)
    hx2 = kx + 4 * 60 + 36
    hw2 = x1 - 12 - hx2
    pill(s, hx2, y0 + 8, hw2, 22, "Clave" if es else "Key", False, 12)
    history(s, hx2, y0 + 36, hw2, 66)
    s.text(hx2 + hw2 / 2, y1 - 13, "−3.0 dB " + ("ahora" if es else "now"), 11.5, NOW, MONO, 500, "middle")
    return dx


def output_card(s, es=False):
    x0, y0, x1, y1 = OUT_X0, DECK_Y, OUT_X1, DECK_B
    panel(s, x0, y0, x1 - x0, y1 - y0)
    heading(s, x0 + 12, y0 + 23, "Salida" if es else "Output", size=12.5, dot=ACC)
    pill(s, x1 - 80, y0 + 6, 70, 22, "Auto", False, 12)
    cell(s, x0 + 40, y0 + 28, "Ganancia" if es else "Gain", 0.5, 0.5, "+0.0", "dB", r=19)
    cell(s, x0 + 112, y0 + 28, "Escala" if es else "Scale", 0.5, 0.5, "100", "%", r=19)


def option_a(theme="slate", es=False):
    use(theme)
    s = frame(UNIT, CASE, theme=theme)
    case(s)
    panel(s, 10, 40, W - 20, 432, r=7)
    tool_row(s, es)
    glass(s, es=es)
    fs, pre, post, key = spectra()
    data_open(s)
    draw_analyser(s, fs, pre, post, key)
    curves(s)
    handles(s)          # the grips sit on the curves they move: part of the picture
    data_close(s)
    axis(s)
    legend_keys(s, es)
    band_strip(s, es=es)
    output_card(s, es)
    return s


def option_b():
    """«Consola»: the curve small across the top, then a desk channel's EQ: one column per band
    (its colour stripe, shape, Freq, Gain and Q stacked), Output at the end."""
    use("slate")
    s = frame(UNIT, CASE)
    case(s)
    global GY0, GY1
    gy0, gy1 = GY0, GY1
    GY0, GY1 = 46, 220
    try:
        s.rect(GX0 - 2, GY0 - 2, GX1 - GX0 + 4, GY1 - GY0 + 4, 6, fill=EDGE)
        s.rect(GX0, GY0, GX1 - GX0, GY1 - GY0, 4, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
        for f in (100, 1000, 10000):
            s.line(fx(f), GY0 + 4, fx(f), GY1, GRID, 1.0)
        data_open(s)
        curves(s)
        data_close(s)
        handles(s)
    finally:
        GY0, GY1 = gy0, gy1
    cw = (GX1 - GX0 - 5 * 8 - 150) / 6
    for k, b in enumerate(BANDS):
        x = GX0 + k * (cw + 8)
        panel(s, x, 232, cw, 378)
        s.rect(x + 1, 233, cw - 2, 5, 2, fill=BAND_COL[k])
        s.text(x + 12, 258, f"{b['n']}", 13, INK, SANS, 600)
        shape = {"lowcut": "Low cut", "bell": "Bell", "hshelf": "High shelf"}[b["shape"]]
        s.text(x + 28, 258, shape, 12, LABEL, SANS, 500)
        cy = 306
        for lab, v, dflt, val, unit in (("Freq", _log(b["f"], 10, 30000), _log(1000, 10, 30000),
                                         f"{b['f'] / 1000:.1f}" if b["f"] >= 1000 else f"{b['f']:.0f}",
                                         "kHz" if b["f"] >= 1000 else "Hz"),
                                        ("Gain", _lin(b["g"], -30, 30), 0.5, f"{b['g']:+.1f}", "dB"),
                                        ("Q", _log(b["q"], 0.025, 40), _log(1.0, 0.025, 40), f"{b['q']:.2f}", "")):
            s.text(x + cw / 2, cy - 40, lab, 11.5, LABEL, SANS, 500, "middle")
            knob(s, x + cw / 2, cy, 22, v, dflt, BAND_COL[k])
            value(s, x + cw / 2, cy + 44, val, unit)
            cy += 104
    x = GX1 - 150
    panel(s, x, 232, 150, 378)
    heading(s, x + 12, 258, "Output", size=12.5)
    cell(s, x + 75, 280, "Gain", 0.5, 0.5, "+0.0", "dB", r=24)
    cell(s, x + 75, 400, "Scale", 0.5, 0.5, "100", "%", r=24)
    return s


def option_es():
    """A in Spanish (Slate), to measure the locale's words at the board's sizes."""
    return option_a("slate", es=True)


def pairs():
    out = [
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"),
        ("value on well", INK, WELL, "text"), ("unit on well", DIM, WELL, "text"),
        ("key word", INK, KEY, "text"), ("key on word", KEY_ON_INK, KEY_ON, "text"),
        ("pill word off", LABEL, KEY, "text"),
        ("zone name on glass", G_INK, GLASS_HI, "text"), ("dBFS on glass", G_DIM, GLASS, "text"),
        ("dB scale on glass", ACC if THEME != "paper" else ACC_T, GLASS_HI, "text"),
        ("sum on glass", SUM, GLASS, "ui"), ("out line on glass", OUT, GLASS, "ui"),
        ("key dashes on glass", KEYC, GLASS, "ui"), ("collision edge on glass", HATCH, GLASS, "ui"),
        ("knob rim on plate", RIM, PLATE, "ui"),
        ("value arc on plate", ACC, PLATE, "ui"), ("band 5 arc on plate", BAND_COL[4], PLATE, "ui"),
        ("default notch on plate", NOTCH, PLATE, "ui"),
        ("pill on, accent", ACC, KEY, "ui"), ("tab line", BAND_COL[4], PLATE, "ui"),
        ("now in band colour", NOW, PLATE, "text"),
        ("legend chip word", KEY_ON_INK, KEY_ON, "text"),
        ("tab's number on the band's colour",
         "#101418" if contrast("#101418", BAND_COL[4]) >= contrast("#ffffff", BAND_COL[4]) else "#ffffff",
         BAND_COL[4], "text"),
        ("tab and line on the plate", BAND_COL[4], PLATE, "ui"), ("tab line on the case", BAND_COL[4], CASE, "ui"),
    ]
    for k, c in enumerate(BAND_COL):
        out.append((f"band {k + 1} curve on glass", c, GLASS, "ui"))
    return out


TEXT = dict(
    hoy_es="La mejor pantalla de la casa: la curva grande con cada banda, sus puntos y el analizador (entrada, "
           "salida, clave y choques). Debajo, cuatro tarjetas de perillas pequeñas: la banda elegida, su dinámica, "
           "el analizador (seis interruptores y un menú) y la salida; la banda y sus números quedan lejos de su "
           "punto, y la leyenda del analizador tapa el espectro en la esquina.",
    piel_es="Se conserva: un instrumento de precisión — aluminio anodizado azul, la curva tras cristal ahumado (claro "
            "en Paper, como hoy), perillas pequeñas con tapa, interruptores de píldora, valores en mono, el ámbar del "
            "analizador como segunda voz, y los colores de cada banda.",
    A_es="La pantalla de hoy, entera (cada curva, cada punto, el analizador, las zonas y las dos escalas), y lo demás "
         "levantado. Debajo del cristal, una tira: el editor de la banda elegida, unido a su punto por una pestaña "
         "que se coloca bajo la frecuencia de la banda — el ojo baja del punto a sus números. En la tira: la cabeza "
         "de la banda (encendido, nombre, forma con ‹ ›, •••, colocación St L R M S, Solo, Dinámica, Ganancia–Q), "
         "Frec., Ganancia y Q como protagonistas con el color de la banda, y su dinámica en la misma tira (sobre o "
         "bajo el umbral, la clave, cinco perillas y los últimos segundos con el umbral). La leyenda del "
         "analizador ES su interruptor (Entrada, Salida, Clave) en la esquina vacía del cristal; Congelar, Atrapar, "
         "Colisiones y el menú del analizador en la barra de arriba; Piano junto al eje que abre; Salida a la "
         "izquierda, para que la pestaña llegue a cualquier banda de 80 Hz a 20 kHz.",
    B_es="Una consola: la curva pequeña arriba y una columna por banda (su franja de color, la forma, Frec., Ganancia "
         "y Q apiladas), como el ecualizador de un canal de mesa; la salida al final.",
    why_es="A deja intacto lo que hace buena a Aequalis y pone los números de cada banda justo debajo de su punto; "
           "B es clara pero esconde el analizador y no escala a 24 bandas.",
    fault_en="the house's best display, but four cards of small knobs under it: the band, its dynamics, the analyser "
             "(six switches and a menu) and the output; a band's numbers sit far from its dot, and the analyser's "
             "legend covers the spectrum in its corner",
    A_en="«The tab»: today's display kept whole (every band's curve and dot, the analyser with in, out, key and "
         "collisions, the zones, both scales), the rest lifted: under the glass one strip, the selected band's "
         "editor, joined to its dot by a tab that stands under the band's frequency — the head (power, name, shape "
         "with ‹ ›, •••, St/L/R/M/S, Solo, Dynamic, Gain–Q), Freq, Gain and Q as heroes in the band's colour, its "
         "Dynamics in the same strip (above/below, Key, five knobs, the last seconds with the threshold); the "
         "analyser's legend is its toggle (In, Out, Key) in the glass's empty corner; Freeze, Grab, Collisions and "
         "the settings in the tool row; Piano by the axis it opens; Output at the left so the tab reaches any band "
         "from 80 Hz to 20 kHz",
    B_en="«Console»: the curve small across the top and a desk channel's EQ under it — one column per band (its "
         "colour stripe, shape, Freq, Gain and Q stacked), Output at the end",
    why_en="A keeps what makes Aequalis good and puts each band's numbers right under its dot; B is clear but hides "
           "the analyser and does not scale to 24 bands",
)
EXTRA = [("aequalis-A-es.png", "A en español (Slate)")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_es(), UNIT, "A-es")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (560, 40, 1170, 470), "Slate: la curva, la dinámica y las bandas"),
                     ("slate", (170, 440, 1170, 616), "Slate: la pestaña y la tira de la banda"),
                     ("paper", (0, 40, 560, 470), "Paper: el cristal claro, la leyenda que es interruptor"),
                     ("night", (0, 440, 600, 616), "Night: salida y cabeza de la banda")],
                    note="Misma ventana (1180 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5
# each, /10 = sum ÷ 2.5). Before any score, A was compared with today's 200 % shot control by
# control and mark by mark (batch 5's lesson).
PASSES = [
    dict(n=1, lenses=(4, 4, 5, 5, 4), score=8.8,
         changed=["First board, scored after the mark-by-mark comparison with today: today's display kept whole "
                  "(six band curves with their fills, the numbered handles, the selected two ringed, band 5's "
                  "dynamic reach dashed with its arrow and the bar at −3 dB now, band 6's S badge, the sum, the "
                  "zones, ±18 dB and dBFS scales, the analyser's in fill, out line, key dashes and the collisions "
                  "hatched with their edge); under it one strip for the selected band joined to its dot by a tab: "
                  "power, «Band 5 +1», ‹ Bell ›, •••, St/L/R/M/S, Solo, Dynamic, Gain–Q, Freq/Gain/Q heroes in the "
                  "band's colour, its Dynamics (‹ Above threshold ›, Threshold, Range, Ratio, Attack, Release, Key, "
                  "the last seconds with the threshold dashed, −3.0 dB now); the analyser's In/Out/Key as legend "
                  "toggles; Freeze, Grab, Collisions and its settings menu in the tool row; Output",
                  "Comparison findings fixed before the score: every arc from its parameter's default (Freq from "
                  "1 kHz, Q from 1.00, Threshold from −24, Range from −6, Attack from 10 ms, Release from 120 ms; "
                  "Gain, Ratio, Output and Scale at their defaults draw none), the kit's notch at each default that "
                  "is not an end, every turn from cantus-core's ranges (Freq 10 Hz–30 kHz log, Q 0.025–40 log, "
                  "Ratio 1–20 log, Attack 0.1–300 ms log, Release 5–3000 ms log), today's switch states (Solo off, "
                  "Dynamic on, Gain–Q off, Key off, Piano off, Freeze and Grab off, Collisions on, Auto off), the "
                  "band's ••• and power"],
         still=["band 5 at 6.2 kHz lay beyond the strip's end: its tab clamped and pointed at 5k",
                "Spanish: the analyser's settings menu 24 px short; the In/Out/Key chips covered the «50» label",
                "the dBFS «−40» crossed by the curves; small knobs 34 px visible"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Output moved to the deck's left: the strip runs 178…1162, so its tab stands under any band from "
                  "about 80 Hz to 20 kHz (only a band under 80 Hz sees its tab stop at the strip's start, the "
                  "leader then slanting)",
                  "In/Out/Key moved into the glass's top-left corner, where nothing is drawn (curves under +6 dB, "
                  "spectra under −50 dBFS there); Piano to the axis row's left end, by the keyboard it opens; the "
                  "tool row then holds «Collisions»/«Colisiones» in full and the settings menu whole in Spanish "
                  "(272 px for 206)",
                  "Pills print their words in capitals, as today's; band inks per theme (Paper's darker, every "
                  "curve ≥ 3:1 on the light glass); «now» in its own ink"],
         still=["the dBFS «−40» still crossed by band 4's curve and the sum", "small knobs 34 px visible"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The analyser's dBFS scale in a 40-px gutter of its own at the glass's right edge (20 kHz ends at "
                  "its rule): no curve crosses a scale word",
                  "Small knobs r 17 → 19: 38 px visible (Threshold … Release, Gain, Scale); heroes 48 px",
                  "Night its own: the sum blooms on the glass (SVG blur here, the kit's glow rings in code)",
                  "The out line a paler amber, told from band 1's orange at a glance (Paper a darker brown)"],
         still=["review pending"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["My review, trying to withdraw the 10: Freq, Gain and Q stood only a step over the small knobs "
                  "(48 against 38 px): r 24 → 27, 54 px visible, the strip re-spaced (heroes 82 apart, Dynamics 2 px "
                  "to the right); compared once more with today, mark by mark — nothing else missing; measured in "
                  "Slate, Paper and Night"],
         still=["the four handle numbers count as «over data» in measure2: each sits on its own grip, which hides "
                "the curve under it (today's too) — the grips are the curves' handles, earned",
                "on purpose, differing from today: the floating «Band 5 Bell · Dynamic 6.2 kHz…» readout over the "
                "curve is gone (the strip under the dot says the same, nothing covers the spectrum); the mini "
                "display's «Threshold −34.0 dB» word is gone (the Threshold knob beside the dashed line says it); "
                "the analyser's Pre/Post/Key switches are its legend (In/Out/Key), in the glass's empty corner; the "
                "phase modes in the short forms the locale has (Zero lat./Natural/Linear); Piano by the axis; "
                "Output at the deck's left so the tab reaches bands down to ~80 Hz; one Dynamic switch (today's "
                "card lamp sets the same fx.eq.dyn); the dBFS scale in its own gutter",
                "for code: the tab follows the selected band as it is dragged; under ~80 Hz it stops at the strip's "
                "start and the leader slants; Night's bloom with the kit's glow rings"]),
    dict(n=5, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — row 4's 10 withdrawn: the tab linking the strip to its "
                  "band was only a small triangle and a short dashed stub under the axis; the strip showed no tab, so "
                  "nothing said at a glance that the editor belonged to band 5 at 6.2 kHz — the whole point of A, "
                  "Pro-Q's speed"],
         still=["make the link unmistakable: a tab in the band's colour at its x, meeting the axis marker, its "
                "number on it; legible in the three themes; never over the axis words"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The strip's top edge rises into a tab at the band's x — an ear 30 px wide up to just under the "
                  "axis words (y 466, their baseline 465) — filled in the band's colour with its number (ink chosen "
                  "by contrast: dark on Slate's and Night's red, white on Paper's); the band's axis marker enlarged "
                  "in its colour and joined to the tab by a solid 2-px line, broken round any axis word it would "
                  "cross (checked on a band at exactly 1 kHz: the line stops above «1k» and resumes under it)",
                  "The ear ends 8 px into the strip, clear of the row under it (the dynamics' ‹ Above threshold › "
                  "5 px below); new contrast pairs: the number on the band's colour, the tab and line on the plate "
                  "and on the case — all pass in Slate, Paper and Night",
                  "Measured (measure2) in the three themes and viewed in full at 100 % and the tab at 2×"],
         still=["the four handle numbers count as «over data» in measure2: each sits on its own grip, which hides "
                "the curve under it (today's too) — the grips are the curves' handles, earned",
                "at the extremes: the tab stands under its band from about 61 Hz to 20 kHz (band 1 at 70 Hz included); "
                "a band under ~61 Hz sees its tab stop at the strip's start (x 197) and the line slant from its "
                "marker to it; a band above 20 kHz cannot be (the axis ends there)",
                "on purpose, differing from today: the floating «Band 5 Bell · Dynamic 6.2 kHz…» readout is gone (the "
                "strip under the dot says the same); the mini display's «Threshold −34.0 dB» word is gone (the knob "
                "beside it says it); Pre/Post/Key are the legend (In/Out/Key) in the glass's empty corner; the phase "
                "modes in the locale's short forms; Piano by the axis; Output at the deck's left; one Dynamic switch "
                "(today's card lamp sets the same fx.eq.dyn); the dBFS scale in its own gutter",
                "for code: the tab follows the selected band while it is dragged; Night's bloom with the kit's glow "
                "rings"]),
]
