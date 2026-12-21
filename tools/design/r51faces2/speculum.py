"""Speculum (analyser) — round 51's second batch of face mock-ups. Its skin kept: a bench
instrument's grey-green enamel (Material::Matte), the readings on a liquid-crystal panel
(Display::Lcd) in lime with the held peak in signal red, value rings (KnobShape::Arc), pills,
condensed capitals and mono values.

A «Puente de medida» (recommended): one hero — the spectrum, large, the average filled and the
    held peak a red line — with the spectrogram under it on the same frequency axis; at the
    right a meter bridge: integrated loudness as the big number, a LUFS column with the target,
    the other loudness readings, peak and RMS, the vectorscope and correlation; the view tabs
    on top, the settings in one strip at the foot. The LCD is backlit (dark olive glass, lime
    readings), so the panel no longer reads pale.
B «Instrumento de banco»: a vintage bench meter in a rack: a big round goniometer with the
    correlation as an arc over it, a needle loudness meter with the target, a smaller spectrum.

Three looks for A: Slate (the default), Paper (a light enamel, dark ink; the LCD stays dark)
and Night.
"""
import math
import random

from common2 import OUT, WORK, frame, save as _save1, standard_sheets, data_open, data_close
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, segmented, led, screw, A0, A1, knob_ring

UNIT = "speculum"
NAME_ES = "Speculum (analizador)"
DIRS = {"A": "«Puente de medida»", "B": "«Instrumento de banco»"}
PICK = "A"

# The LCD is dark (backlit) in every theme.
LCD = "#0d120a"
LCD_EDGE = "#040603"
LGRID = "#1e2916"
LGRID_HI = "#2d3c21"
LAXIS = "#9fb487"
LIME = "#abd449"
LIME_HI = "#d7f08a"
RED_D = "#ec5b51"
LINK = "#dfe9cc"     # bright words on the LCD
LDIM = "#a7b893"     # dim words on the LCD
def save(s, unit, tag):
    """common2.save with retries: Edge can time out while other renders run."""
    for k in range(3):
        try:
            return _save1(s, unit, tag)
        except Exception:
            if k == 2:
                raise


THEME = "slate"
THEMES = {
    "slate": dict(DECK="#1e221b", ENAMEL=("#30362b", "#2b3027"), EDGE="#0b0d09", ACC="#abd449", ACC2="#ec5b51",
                  INK="#eef3e6", LABEL="#d6dfca", DIM="#a8b49a", WELL="#0b0e09", WELL_EDGE="#000000",
                  TRACK="#465040", BODY="#262b22", ON_INK="#141a0c", SEG_GROUND="#262b22", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.35), SHADE=0.45, SPECK=0.05, RULE="#7d8a6e", SCREW="#8e978a", GLOW=False, RIM="#7d8970"),
    "paper": dict(DECK="#c4cabb", ENAMEL=("#dde2d5", "#d4d9cc"), EDGE="#8b9381", ACC="#507c0e", ACC2="#b61c16",
                  INK="#161b12", LABEL="#272e21", DIM="#4b5542", WELL="#f6f8f2", WELL_EDGE="#8b9381",
                  TRACK="#a9b29d", BODY="#2b3026", ON_INK="#ffffff", SEG_GROUND="#dde2d5", SEP="#272e21",
                  SEG_MIX=("#000000", 0.07), SHADE=0.12, SPECK=0.10, RULE="#66705a", SCREW="#7f8875", GLOW=False, RIM=None),
    "night": dict(DECK="#0b0e0a", ENAMEL=("#1b2018", "#171b14"), EDGE="#000000", ACC="#b4dc52", ACC2="#ec5b51",
                  INK="#ecf2e2", LABEL="#d0e0b2", DIM="#a3b093", WELL="#050704", WELL_EDGE="#000000",
                  TRACK="#38412f", BODY="#1a1e16", ON_INK="#121808", SEG_GROUND="#161a13", SEP="#ffffff",
                  SEG_MIX=("#000000", 0.4), SHADE=0.6, SPECK=0.035, RULE="#6a7a52", SCREW="#6f7868", GLOW=True, RIM="#6f7b5e"),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


# ------------------------------------------------------------------ parts
def enamel(s, x, y, w, h, r=6, shade=True):
    """Matte enamel (Material::Matte): a soft gradient and a fine speckle."""
    if shade:
        s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.grain(ENAMEL[1], "#ffffff", n=500, size=80, seed=3, rmax=0.7, op=SPECK * 4),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.lin([(0, "#ffffff", 0.05), (1, "#000000", 0.08)]))
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.12 if THEME != "paper" else 0.6)


def lcd(s, x, y, w, h):
    """The backlit LCD: dark olive glass, a recessed edge, a faint top sheen."""
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill=LCD_EDGE)
    s.rect(x, y, w, h, 4, fill=LCD)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, "#cfe8a0", 0.05), (0.4, "#cfe8a0", 0.0)]))


def lab(s, x, y, text, size=10, fill=None, anchor="start", weight=600, track=0.08):
    s.text(x, y, text, size, fill or LDIM, COND, weight, anchor, track=track, upper=True)


def ring(s, cx, cy, r, v, default=0.0):
    knob_ring(s, cx, cy, r, v, ACC, track=TRACK, body=BODY, default=default, sw=3.4)


def kcell(s, cx, top, label, value, unit, v, r=19, default=0.0):
    s.text(cx, top + 10, label, 10, LABEL, COND, 600, "middle", track=0.08, upper=True)
    cy = top + 22 + r
    ring(s, cx, cy, r, v, default)
    wy = cy + r + 8
    ww = 66
    well(s, cx - ww / 2, wy, ww, 19, 3, ground=WELL, edge=WELL_EDGE)
    s.text(cx + 6, wy + 14, value, 11.5, INK, MONO, 500, "end")
    s.text(cx + 9, wy + 14, unit, 10, DIM, COND, 500)


def pill(s, x, y, w, h, label, on):
    """A pill switch (SwitchShape::Pill): a lit slot with a dot."""
    s.rect(x, y, w, h, h / 2, fill=mix(SEG_GROUND, "#000000", 0.3) if THEME != "paper" else "#f6f8f2",
           stroke=WELL_EDGE, sw=0.8)
    s.rect(x + 3, y + 3, 26, h - 6, (h - 6) / 2, fill=ACC if on else TRACK)
    s.circle(x + (22 if on else 10), y + h / 2, (h - 10) / 2, fill="#ffffff" if on else "#cfd6c6")
    s.text(x + 38, y + h / 2 + 4, label, 10.5, LABEL, COND, 600, track=0.06, upper=True)


# ------------------------------------------------------------------ the signal
def spectrum_db(f, held=False):
    """A mix's average spectrum as the analyser shows it (4.5 dB/oct slope applied): the bass
    and kick round 60–120 Hz, a gentle fall above, the air rolling off over 14 kHz; a smooth
    ripple and a few tonal peaks. The held line rides a few dB over it."""
    lf = math.log2(f / 100.0)
    if f < 100:
        base = -17 - 7.5 * (-lf) ** 1.35
    else:
        base = -17 - 2.1 * lf
    base += 2.2 * math.sin(lf * 3.1 + 0.4) + 1.3 * math.sin(lf * 7.3 + 1.1) + 0.7 * math.sin(lf * 17.0)
    for p, a in ((62, 4), (110, 6), (220, 5), (440, 4), (2400, 3)):
        base += a * math.exp(-((math.log2(f / p)) / 0.06) ** 2)
    if f > 13000:
        base -= 26 * math.log2(f / 13000)
    return base + (4.5 + 1.2 * math.sin(lf * 5) if held else 0)


LO, HI = math.log10(20), math.log10(20000)


def heat(v):
    """The spectrogram's ramp on the backlit LCD: dark olive, lime, pale lime, white."""
    stops = [(0.0, LCD), (0.45, "#2a4212"), (0.75, LIME), (0.92, LIME_HI), (1.0, "#ffffff")]
    v = max(0.0, min(1.0, v))
    for (a, ca), (b, cb) in zip(stops, stops[1:]):
        if v <= b:
            return mix(ca, cb, (v - a) / (b - a))
    return stops[-1][1]


def spectrum_pane(s, x0, x1, ytop, ybot, sg_top, sg_bot, axis_y, floor=-96):
    """The hero: the spectrum (average filled, held line red) and the spectrogram under it on
    the same frequency axis; the axis labels once, under both."""
    X = lambda f: x0 + (math.log10(f) - LO) / (HI - LO) * (x1 - x0)
    pdb = (ybot - ytop) / -floor
    Y = lambda db: ytop + min(-floor, max(0.0, -db)) * pdb
    for f in (50, 100, 200, 500, 1000, 2000, 5000, 10000):
        s.line(X(f), ytop, X(f), sg_bot, LGRID_HI if f in (100, 1000, 10000) else LGRID, 1)
    for db in range(0, floor - 1, -12):
        s.line(x0, Y(db), x1, Y(db), LGRID_HI if db % 24 == 0 else LGRID, 1)
    for db in [d for d in (0, -24, -48, -72, -96) if d > floor]:  # the floor is named in the summary line
        s.text(x0 - 6, Y(db) + 3.5, "0 dB" if db == 0 else f"−{-db}", 11, LAXIS, MONO, 400, "end")
    fs = [20 * 1000 ** (k / 260) for k in range(261)]
    avg = [(X(f), Y(spectrum_db(f))) for f in fs]
    data_open(s)
    s.poly([(x0, ybot)] + avg + [(x1, ybot)], fill=s.lin([(0, LIME, 0.42), (1, LIME, 0.06)]), closed=True)
    s.poly(avg, stroke=LIME, sw=1.6)
    held = [(X(f), Y(spectrum_db(f, held=True))) for f in fs]
    s.poly(held, stroke=RED_D, sw=1.3)
    # the spectrogram: newest at the top, six seconds down
    rnd = random.Random(8)
    rows, cols = 18, 96
    rh = (sg_bot - sg_top) / rows
    for r in range(rows):
        kick = math.exp(-((r % 3) * 1.4))                # a hit every half second
        snare = math.exp(-(((r + 1.5) % 6) * 1.2))
        stops = []
        for c in range(cols + 1):
            f = 10 ** (LO + c / cols * (HI - LO))
            db = spectrum_db(f) - 10 + rnd.uniform(-5, 5)
            db += (12 * kick if f < 140 else 0) + (8 * snare if 180 < f < 6000 else 0)
            stops.append((round(c / cols, 4), heat((db + 64) / 74)))
        # one row is one rect filled with a gradient of its bins (few elements, same picture)
        s.rect(x0, sg_top + r * rh, x1 - x0, rh + 0.4, 0, fill=s.lin(stops, x2=1, y2=0))
    data_close(s)
    s.line(x0, sg_top - 0.5, x1, sg_top - 0.5, LCD_EDGE, 2)
    for f, t in ((20, "20"), (50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"),
                 (5000, "5k"), (10000, "10k"), (20000, "20k Hz")):
        s.text(X(f), axis_y, t, 11, LAXIS, MONO, 400, "start" if f == 20 else "end" if f == 20000 else "middle")
    return X, Y


def vectorscope(s, cx, cy, r, pts=900, lim=True):
    """The goniometer: L and R diagonals, M and S axes, the stereo cloud (correlation +0.82)."""
    s.circle(cx, cy, r, fill="none", stroke=LGRID_HI, sw=1)
    s.circle(cx, cy, r * 0.5, fill="none", stroke=LGRID, sw=1)
    for a in (-90, -45, -135, 0):
        x0, y0 = pt(cx, cy, r, math.radians(a))
        x1, y1 = pt(cx, cy, r, math.radians(a + 180))
        s.line(x0, y0, x1, y1, LGRID_HI if a in (-45, -135) else LGRID, 1)
    rnd = random.Random(2)
    dots = []
    for _ in range(pts):
        m = rnd.gauss(0, 0.32)
        sd = rnd.gauss(0, 0.07)
        x, y = sd * r, -m * r
        if x * x + y * y < (r * 0.96) ** 2:
            dots.append(f'<circle cx="{cx + x:.1f}" cy="{cy + y:.1f}" r="0.9"/>')
    data_open(s)
    s.raw(f'<g fill="{LIME}" opacity="0.55">{"".join(dots)}</g>')
    data_close(s)


def bar(s, x, y, w, h, frac, col, ground=None):
    s.rect(x, y, w, h, 2, fill=ground or "#1a2412")
    s.rect(x, y, w * frac, h, 2, fill=col)


# ------------------------------------------------------------------ A
def printed(s, x, y, w, title):
    """A printed section name on the enamel, a rule running on after it (a bench instrument's
    silk-screen)."""
    s.text(x, y, title, 11.5, LABEL, COND, 600, track=0.14, upper=True)
    from PIL import ImageFont
    from common2 import FONT
    f = ImageFont.truetype(str(FONT / "IBMPlexSansCondensed-SemiBold.ttf"), 42)
    tw = f.getlength(title.upper()) / 4 * 11.5 / 10.5 + 0.14 * 11.5 * len(title) + 8
    s.line(x + tw, y - 3.5, x + w, y - 3.5, RULE, 1, op=0.7)


def hcell(s, x, label, value, unit, v, default=0.0, ww=64, row=572, top=544):
    """A strip cell on one row: the label over it, the ring at the left, the value well beside."""
    s.text(x, top, label, 10, LABEL, COND, 600, track=0.08, upper=True)
    ring(s, x + 18, row, 18, v, default)
    well(s, x + 42, row - 10, ww, 20, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 42 + ww - 30, row + 4.5, value, 11.5, INK, MONO, 500, "end")
    s.text(x + 42 + ww - 27, row + 4.5, unit, 10, DIM, COND, 500)


def option_a3(theme="slate"):
    """Pass 3's A (9.2), kept for the record; not rendered."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    # the views
    segmented(s, 14, 45, 972, 26, ["Overview", "Spectrum", "Spectrogram", "Scope", "Vector", "Loudness"], 0, ACC,
              ground=SEG_GROUND, ink=LABEL, size=11, family=COND, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX,
              edge=WELL_EDGE)
    enamel(s, 14, 78, 972, 440)
    for sx, sy in ((22, 86), (978, 86), (22, 510), (978, 510)):
        screw(s, sx, sy, 3.4, SCREW)
    printed(s, 34, 96, 662, "Spectrum over spectrogram")
    printed(s, 720, 96, 254, "Loudness and stereo")
    # the hero: spectrum over spectrogram, one axis
    if GLOW:
        for gx, gw in ((20, 684), (706, 274)):
            s.rect(gx, 100, gw, 408, 8, fill="none", stroke=LIME, sw=6, op=0.09)
            s.rect(gx + 2, 102, gw - 4, 404, 6, fill="none", stroke=LIME, sw=1.2, op=0.4)
    lcd(s, 24, 104, 676, 400)
    s.text(36, 122, "MID · FFT 8k · AVERAGE 250 ms · SLOPE 4.5 dB/OCT · FLOOR −72 dB", 10, LDIM, COND, 500, track=0.06)
    s.rect(546, 113, 14, 9, 1.5, fill=LIME, op=0.55, stroke=LIME, sw=1)
    lab(s, 565, 121, "Average", 10, LINK, weight=500, track=0.04)
    s.line(626, 117, 642, 117, RED_D, 2)
    lab(s, 647, 121, "Held", 10, LINK, weight=500, track=0.04)
    spectrum_pane(s, 66, 690, 134, 366, 374, 476, 494, floor=-72)
    s.rect(72, 379, 164, 16, 3, fill=LCD, op=0.85)
    s.text(78, 391, "SPECTROGRAM · LAST 6 s", 9.5, LINK, COND, 600, track=0.06)
    # the meter bridge
    lcd(s, 710, 104, 266, 400)
    lab(s, 722, 122, "Integrated", 10.5, LINK, track=0.1)
    s.text(722, 166, "−15.6", 40, LIME, MONO, 500)
    s.text(860, 166, "LUFS", 13, LDIM, COND, 600, track=0.06)
    s.text(722, 186, "1.6 LU under the target", 10.5, LDIM, SANS, 400)
    bx, b0, b1 = 946, 116, 340
    Yl = lambda l: b0 + (-5 - l) / 25 * (b1 - b0)
    s.rect(bx, b0, 16, b1 - b0, 2, fill="#1a2412")
    s.rect(bx, Yl(-15.6), 16, b1 - Yl(-15.6), 2, fill=s.lin([(0, LIME_HI), (1, "#4f7a1c")]))
    s.line(bx - 3, Yl(-15.0), bx + 19, Yl(-15.0), "#ffffff", 1.6)
    for l in (-5, -10, -20, -30):
        s.line(bx - 4, Yl(l), bx, Yl(l), LAXIS, 1)
        s.text(bx - 7, Yl(l) + 3.5, f"−{-l}", 9.5, LAXIS, MONO, 400, "end")
    ty = Yl(-14)
    s.poly([(bx - 9, ty - 5), (bx - 1, ty), (bx - 9, ty + 5)], fill=RED_D, closed=True)
    s.text(bx - 12, ty + 3.5, "−14", 9.5, RED_D, MONO, 500, "end")
    rows = (("Momentary", "−15.0", "LUFS"), ("Short-term", "−15.6", "LUFS"), ("True peak max", "−1.7", "dBTP"),
            ("Range", "6.8", "LU"), ("Target", "−14.0", "LUFS"))
    for i, (k, v, u) in enumerate(rows):
        yy = 214 + i * 24
        lab(s, 722, yy, k, 10, LDIM, weight=500, track=0.06)
        s.text(870, yy, v, 11.5, LINK if k != "Target" else RED_D, MONO, 500, "end")
        s.text(874, yy, u, 9.5, LDIM, COND, 500)
        s.line(722, yy + 8, 912, yy + 8, LGRID_HI, 1)
    s.line(722, 348, 966, 348, LGRID_HI, 1)
    vectorscope(s, 790, 424, 64)
    lab(s, 730, 370, "L", 9.5, LDIM)
    lab(s, 844, 370, "R", 9.5, LDIM)
    s.text(868, 370, "PEAK / RMS · dBFS", 9.5, LDIM, COND, 600, track=0.04)
    for i, (ch, pk, rms) in enumerate((("L", 0.78, 0.46), ("R", 0.76, 0.45))):
        yy = 380 + i * 30
        lab(s, 868, yy + 7, ch, 9.5, LDIM)
        bar(s, 880, yy, 86, 7, rms, LIME)
        s.rect(880 + 86 * pk - 1, yy, 2, 7, 0, fill=LIME_HI)
        s.text(966, yy + 20, "−2.3 / −14.9" if i == 0 else "−2.5 / −15.2", 10, LINK, MONO, 400, "end")
    lab(s, 868, 448, "Correlation", 9.5, LDIM, track=0.06)
    s.rect(868, 456, 98, 7, 2, fill="#1a2412")
    s.line(917, 454, 917, 465, LAXIS, 1)
    s.rect(917, 456, 98 * 0.41, 7, 1, fill=LIME)
    s.text(868, 480, "−1", 9.5, LAXIS, MONO, 400)
    s.text(917, 480, "+0.82", 11, LIME, MONO, 500, "middle")
    s.text(966, 480, "+1", 9.5, LAXIS, MONO, 400, "end")
    # the settings, one row
    enamel(s, 14, 526, 972, 82)
    seg = dict(ground=SEG_GROUND, ink=LABEL, size=10.5, family=COND, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX,
               edge=WELL_EDGE)
    s.text(28, 544, "FFT", 10, LABEL, COND, 600, track=0.08)
    segmented(s, 28, 560, 160, 24, ["1k", "2k", "4k", "8k", "16k"], 3, ACC, **seg)
    hcell(s, 202, "Average", "250", "ms", 0.25, ww=58)
    hcell(s, 314, "Slope/oct", "4.5", "dB", 0.75, ww=54)
    s.text(426, 544, "CHANNEL", 10, LABEL, COND, 600, track=0.08)
    segmented(s, 426, 560, 200, 24, ["Mid", "Side", "Left", "Right", "L/R"], 0, ACC, **seg)
    s.text(640, 544, "FLOOR", 10, LABEL, COND, 600, track=0.08)
    segmented(s, 640, 560, 140, 24, ["−72 dB", "−96 dB", "−120 dB"], 0, ACC, **seg)
    s.text(794, 544, "PEAK HOLD", 10, LABEL, COND, 600, track=0.08)
    pill(s, 794, 560, 70, 24, "On", True)
    hcell(s, 878, "Target", "−14", "LUFS", 0.64, default=0.64, ww=56)
    return s


# ------------------------------------------------------------------ A, pass 4
def tw(text, size, face="IBMPlexSansCondensed-Medium.ttf", track=0.0):
    """A string's width at `size` px (measured, not guessed)."""
    from PIL import ImageFont
    from common2 import FONT
    return ImageFont.truetype(str(FONT / face), round(size * 4)).getlength(text) / 4 + track * size * len(text)


def bezel(s, x, y, w, h, t=6):
    """The instrument's bezel round an LCD: the display's own frame, moulded in the enamel's colour,
    lit from above, with a chamfer lit from below where it meets the glass (Tremor's chart window,
    in this skin's material)."""
    hi = mix(ENAMEL[0], "#ffffff", 0.16 if THEME != "paper" else 0.55)
    lo = mix(ENAMEL[1], "#000000", 0.38 if THEME != "paper" else 0.16)
    s.rect(x - t, y - t + 2, w + 2 * t, h + 2 * t, 8, fill="#000", op=SHADE * 0.7)
    s.rect(x - t, y - t, w + 2 * t, h + 2 * t, 8, fill=s.lin([(0, hi), (1, lo)]), stroke=EDGE, sw=1)
    s.rect(x - 2.5, y - 2.5, w + 5, h + 5, 6, fill=s.lin([(0, lo), (1, hi)]))
    lcd(s, x, y, w, h)
    if GLOW:  # Night: the backlight bleeding inside the glass's edge, not over the bezel
        s.rect(x + 3, y + 3, w - 6, h - 6, 3, fill="none", stroke=LIME, sw=6, op=0.06)
        s.rect(x + 0.8, y + 0.8, w - 1.6, h - 1.6, 4, fill="none", stroke=LIME, sw=1.1, op=0.38)


def push(s, x, y, w, h, label, on):
    """The bench's pill push-button (the skin's switch, as a view key): lit lime when chosen."""
    r = h / 2
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE * 0.6)
    if on:
        s.rect(x, y, w, h, r, fill=s.lin([(0, mix(ACC, "#ffffff", 0.16)), (1, ACC)]),
               stroke=mix(ACC, "#000000", 0.45), sw=0.8)
        s.text(x + w / 2, y + h / 2 + 4.2, label, 11.5, ON_INK, COND, 600, "middle", track=0.03)
    else:
        g = mix(SEG_GROUND, SEG_MIX[0], SEG_MIX[1])
        s.rect(x, y, w, h, r, fill=s.lin([(0, mix(g, "#ffffff", 0.05)), (1, mix(g, "#000000", 0.05))]),
               stroke=WELL_EDGE, sw=0.8)
        s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.07 if THEME != "paper" else 0.5)
        s.text(x + w / 2, y + h / 2 + 4.2, label, 11.5, LABEL, COND, 500, "middle", track=0.03)


def pill11(s, x, y, w, h, label, on):
    """pill() with its word at 11 px."""
    s.rect(x, y, w, h, h / 2, fill=mix(SEG_GROUND, "#000000", 0.3) if THEME != "paper" else "#f6f8f2",
           stroke=WELL_EDGE, sw=0.8)
    s.rect(x + 3, y + 3, 26, h - 6, (h - 6) / 2, fill=ACC if on else TRACK)
    s.circle(x + (22 if on else 10), y + h / 2, (h - 10) / 2, fill="#ffffff" if on else "#cfd6c6")
    s.text(x + 37, y + h / 2 + 4, label, 11, LABEL, COND, 600, track=0.06, upper=True)


def scell(s, x, label, value, unit, v, r=22, ww=56, default=0.0, row=576, top=541):
    """A strip cell in the one rhythm: the label on the strip's label line, the ring centred on its
    control line, the value well beside it on the same line."""
    s.text(x, top, label, 11, LABEL, COND, 600, track=0.08, upper=True)
    # the disc a step lighter than the enamel on the dark themes, so the knob reads as a knob, not a hole
    body = BODY if THEME == "paper" else mix(BODY, "#ffffff", 0.12)
    knob_ring(s, x + r, row, r, v, ACC, track=TRACK, body=body, default=default, sw=3.4)
    if RIM:  # the disc's satin edge (≥ 3:1 on the enamel): the dark disc alone is 1.25–1.48:1
        s.circle(x + r, row, r - 3.4 - 2.5 - 0.7, fill="none", stroke=RIM, sw=1.4)
    wx = x + 2 * r + 8
    well(s, wx, row - 11, ww, 22, 3, ground=WELL, edge=WELL_EDGE)
    uw = tw(unit, 11)
    s.text(wx + ww - uw - 9, row + 4.5, value, 12, INK, MONO, 500, "end")
    s.text(wx + ww - uw - 5, row + 4.5, unit, 11, DIM, COND, 500)
    return wx + ww


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    # the views: the bench's pill push-buttons
    names = ["Overview", "Spectrum", "Spectrogram", "Scope", "Vector", "Loudness"]
    gap = 10
    pw = (972 - gap * 5) / 6
    for i, n in enumerate(names):
        push(s, 14 + i * (pw + gap), 46, pw, 25, n, i == 0)
    enamel(s, 14, 78, 972, 438)
    for sx, sy in ((21, 86), (979, 86), (21, 508), (979, 508)):
        screw(s, sx, sy, 3.4, SCREW)
    printed(s, 34, 97, 662, "Spectrum over spectrogram")
    printed(s, 718, 97, 250, "Loudness and stereo")
    # the hero: spectrum over spectrogram, one axis, in its bezel
    L0, L1 = 34, 696
    bezel(s, L0, 108, L1 - L0, 392)
    s.text(L0 + 12, 127, "MID · FFT 8k · AVERAGE 250 ms · SLOPE 4.5 dB/OCT · FLOOR −72 dB", 11, LDIM, COND, 500,
           track=0.06)
    hx = L1 - 12 - tw("HELD", 11, "IBMPlexSansCondensed-Medium.ttf", 0.04)
    s.line(hx - 22, 122.5, hx - 6, 122.5, RED_D, 2)
    ax = hx - 36 - tw("AVERAGE", 11, "IBMPlexSansCondensed-Medium.ttf", 0.04)
    s.rect(ax - 19, 118, 14, 9, 1.5, fill=LIME, op=0.55, stroke=LIME, sw=1)
    lab(s, ax, 127, "Average", 11, LINK, weight=500, track=0.04)
    lab(s, hx, 127, "Held", 11, LINK, weight=500, track=0.04)
    spectrum_pane(s, 80, 686, 142, 370, 378, 474, 492, floor=-72)
    s.text(74, 389, "now", 11, LAXIS, MONO, 400, "end")
    s.text(74, 473, "−6 s", 11, LAXIS, MONO, 400, "end")
    # the meter bridge, in the same bezel
    B0, B1 = 718, 966
    bezel(s, B0, 108, B1 - B0, 392)
    lab(s, 730, 128, "Integrated", 11.5, LINK, track=0.1)
    s.text(730, 172, "−15.6", 40, LIME, MONO, 500)
    s.text(856, 172, "LUFS", 13, LDIM, COND, 600, track=0.06)
    s.text(730, 193, "1.6 LU under the target", 11, LDIM, SANS, 400)
    bx, b0, b1 = 938, 120, 344
    Yl = lambda l: b0 + (-5 - l) / 25 * (b1 - b0)
    s.rect(bx, b0, 16, b1 - b0, 2, fill="#1a2412")
    data_open(s)
    s.rect(bx, Yl(-15.6), 16, b1 - Yl(-15.6), 2, fill=s.lin([(0, LIME_HI), (1, "#4f7a1c")]))
    data_close(s)
    s.line(bx - 3, Yl(-15.0), bx + 19, Yl(-15.0), "#ffffff", 1.6)
    for l in (-5, -10, -20, -30):
        s.line(bx - 4, Yl(l), bx, Yl(l), LAXIS, 1)
        s.text(bx - 7, Yl(l) + 4, f"−{-l}", 11, LAXIS, MONO, 400, "end")
    ty = Yl(-14)
    s.poly([(bx - 9, ty - 5), (bx - 1, ty), (bx - 9, ty + 5)], fill=RED_D, closed=True)
    s.text(bx - 12, ty + 4, "−14", 11, RED_D, MONO, 500, "end")
    # the target is said by the red mark, the strip's Target knob and «under the target»: no row of its own
    rows = (("Momentary", "−15.0", "LUFS"), ("Short-term", "−15.6", "LUFS"), ("True peak max", "−1.7", "dBTP"),
            ("Range", "6.8", "LU"))
    for i, (k, v, u) in enumerate(rows):
        yy = 228 + i * 32
        lab(s, 730, yy, k, 11, LDIM, weight=500, track=0.06)
        s.text(868, yy, v, 12, LINK, MONO, 500, "end")
        s.text(872, yy, u, 11, LDIM, COND, 500)
        s.line(730, yy + 8, 900, yy + 8, LGRID_HI, 1)
    s.line(730, 354, 954, 354, LGRID_HI, 1)
    vectorscope(s, 790, 432, 56)
    lab(s, 736, 378, "L", 11, LDIM)
    lab(s, 836, 378, "R", 11, LDIM)
    s.text(856, 376, "PEAK / RMS · dBFS", 11, LDIM, COND, 600, track=0.04)
    for i, (ch, pk, rms) in enumerate((("L", 0.78, 0.46), ("R", 0.76, 0.45))):
        yy = 386 + i * 30
        lab(s, 856, yy + 8, ch, 11, LDIM)
        s.rect(869, yy, 87, 8, 2, fill="#1a2412")
        data_open(s)
        s.rect(869, yy, 87 * rms, 8, 2, fill=LIME)
        s.rect(869 + 87 * pk - 1, yy, 2, 8, 0, fill=LIME_HI)
        data_close(s)
        s.text(956, yy + 22, "−2.3 / −14.9" if i == 0 else "−2.5 / −15.2", 11, LINK, MONO, 400, "end")
    lab(s, 856, 456, "Correlation", 11, LDIM, track=0.06)
    s.rect(856, 464, 100, 7, 2, fill="#1a2412")
    s.line(906, 462, 906, 473, LAXIS, 1)
    data_open(s)
    s.rect(906, 464, 100 * 0.41, 7, 1, fill=LIME)
    data_close(s)
    s.text(856, 489, "−1", 11, LAXIS, MONO, 400)
    s.text(906, 489, "+0.82", 12, LIME, MONO, 500, "middle")
    s.text(956, 489, "+1", 11, LAXIS, MONO, 400, "end")
    # the settings: one row, one rhythm (label line 541, control line 576), Target the hero
    enamel(s, 14, 522, 972, 88)
    seg = dict(ground=SEG_GROUND, ink=LABEL, size=11, family=COND, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX,
               edge=WELL_EDGE)
    head = lambda x, t: s.text(x, 541, t, 11, LABEL, COND, 600, track=0.08, upper=True)
    head(28, "FFT")
    segmented(s, 28, 564, 116, 24, ["2k", "4k", "8k", "16k"], 2, ACC, **seg)
    scell(s, 158, "Average", "250", "ms", 0.25, ww=54)
    scell(s, 278, "Slope/oct", "4.5", "dB", 0.75, ww=50)
    head(394, "Channel")
    segmented(s, 394, 564, 176, 24, ["Mid", "Side", "Left", "Right", "L/R"], 0, ACC, **seg)
    head(584, "Floor")
    segmented(s, 584, 564, 150, 24, ["−72 dB", "−96 dB", "−120 dB"], 0, ACC, **seg)
    head(748, "Peak hold")
    pill11(s, 748, 564, 60, 24, "On", True)
    # the hero sets apart by its gap, not by a frame: the loudness the bridge marks in red
    # a level, not a bipolar trim: its arc runs from the minimum, so the hero reads lit
    scell(s, 846, "Target", "−14", "LUFS", 0.64, r=27, ww=64, default=0.0)
    return s


# ------------------------------------------------------------------ B
def rack_ear(s, x, y, w, h):
    s.rect(x, y, w, h, 3, fill=s.lin([(0, "#5b6355"), (0.5, "#3a4136"), (1, "#2a3026")], x2=1, y2=0), stroke=EDGE, sw=1)
    for cy in (y + 34, y + h - 34):
        s.rect(x + w / 2 - 5, cy - 9, 10, 18, 5, fill="#0a0c08")
        screw(s, x + w / 2, cy, 4.2, SCREW)


def option_b():
    use("slate")
    s = frame(UNIT, DECK, theme="slate")
    rack_ear(s, 14, 46, 30, 562)
    rack_ear(s, 956, 46, 30, 562)
    enamel(s, 44, 46, 912, 562, r=2)
    # the goniometer under a round bezel, the correlation as an arc over it
    cx, cy = 252, 330
    s.circle(cx, cy, 178, fill=s.lin([(0, "#5d6657"), (1, "#1a1e17")]), filt=s.shadow(3, 4, 0.6))
    s.circle(cx, cy, 168, fill=LCD_EDGE)
    s.circle(cx, cy, 164, fill=LCD)
    vectorscope(s, cx, cy, 150, pts=1600)
    for a, t in ((-135, "L"), (-45, "R"), (-90, "M")):
        x, y = pt(cx, cy, 140, math.radians(a))
        lab(s, x + (-14 if a == -135 else 6), y + 4, t, 10, LDIM)
    r = 196
    s.path(arc(cx, cy, r, math.radians(-160), math.radians(-20)), stroke=TRACK, sw=6, extra=' stroke-linecap="round"')
    val = math.radians(-90 + 0.82 * 70)
    s.path(arc(cx, cy, r, math.radians(-90), val), stroke=LIME, sw=6, extra=' stroke-linecap="round"')
    for v, t in ((-1, "−1"), (0, "0"), (1, "+1")):
        a = math.radians(-90 + v * 70)
        x, y = pt(cx, cy, r + 16, a)
        s.text(x, y + 4, t, 10, LABEL, MONO, 500, "middle")
    x, y = pt(cx, cy, r, val)
    s.circle(x, y, 6, fill="#ffffff", stroke=LCD, sw=1.5)
    s.text(cx, 548, "CORRELATION", 10.5, LABEL, COND, 600, "middle", track=0.1)
    s.text(cx, 578, "+0.82", 22, ACC, MONO, 500, "middle")
    # the needle loudness meter, the target in red
    lcd(s, 478, 58, 462, 252)
    mx, my, mr = 709, 336, 206
    a0, a1 = math.radians(-152), math.radians(-28)
    L = lambda l: a0 + (l + 30) / 25 * (a1 - a0)
    s.path(arc(mx, my, mr, a0, a1), stroke=LAXIS, sw=1.5)
    s.path(arc(mx, my, mr - 4, L(-14), L(-5)), stroke=RED_D, sw=5)
    for l in range(-30, -4):
        big = l % 5 == 0
        x0, y0 = pt(mx, my, mr, L(l))
        x1, y1 = pt(mx, my, mr + (12 if big else 6), L(l))
        s.line(x0, y0, x1, y1, LAXIS, 1.4 if big else 1)
        if big:
            x2, y2 = pt(mx, my, mr + 24, L(l))
            s.text(x2, y2 + 4, f"−{-l}", 10, LINK, MONO, 500, "middle")
    x0, y0 = pt(mx, my, mr - 30, L(-11))
    s.text(x0, y0 + 4, "TARGET −14", 9.5, RED_D, COND, 600, "middle", track=0.06)
    xn, yn = pt(mx, my, mr - 8, L(-15.0))
    k = (296 - my) / (yn - my)
    s.line(mx + (xn - mx) * k, 296, xn, yn, "#f3f7ea", 2.2)
    s.rect(478, 296, 462, 14, 0, fill=LCD)
    s.circle(mx, 296, 9, fill="#2b3226", stroke="#0a0c08", sw=1)
    lab(s, 492, 78, "Loudness, LUFS · momentary", 10.5, LINK, track=0.08)
    lab(s, 492, 288, "Integrated", 9.5, LDIM)
    s.text(492, 304, "−15.6 LUFS", 13, LIME, MONO, 500)
    lab(s, 926, 288, "Short-term", 9.5, LDIM, anchor="end")
    s.text(926, 304, "−15.6 LUFS", 13, LINK, MONO, 500, "end")
    # a smaller spectrum
    lcd(s, 478, 322, 462, 196)
    lab(s, 492, 340, "Spectrum · mid", 10, LINK, track=0.08)
    X = lambda f: 520 + (math.log10(f) - LO) / (HI - LO) * 404
    Y = lambda db: 352 + min(96, max(0, -db)) * 1.42
    for f in (100, 1000, 10000):
        s.line(X(f), 352, X(f), 488, LGRID_HI, 1)
    for db in (-24, -48, -72):
        s.line(520, Y(db), 924, Y(db), LGRID, 1)
        s.text(514, Y(db) + 3.5, f"−{-db}", 9.5, LAXIS, MONO, 400, "end")
    fs = [20 * 1000 ** (k / 200) for k in range(201)]
    pts = [(X(f), Y(spectrum_db(f))) for f in fs]
    s.poly([(520, 488)] + pts + [(924, 488)], fill=LIME, op=0.25, closed=True)
    s.poly(pts, stroke=LIME, sw=1.4)
    s.poly([(X(f), Y(spectrum_db(f, True))) for f in fs], stroke=RED_D, sw=1.1)
    for f, t in ((100, "100"), (1000, "1k"), (10000, "10k Hz")):
        s.text(X(f), 506, t, 9.5, LAXIS, MONO, 400, "middle")
    # the bench's few controls
    s.text(478, 540, "CHANNEL", 10, LABEL, COND, 600, track=0.08)
    segmented(s, 478, 550, 200, 24, ["Mid", "Side", "Left", "Right", "L/R"], 0, ACC, ground=SEG_GROUND, ink=LABEL,
              size=10.5, family=COND, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    s.text(694, 540, "FFT", 10, LABEL, COND, 600, track=0.08)
    segmented(s, 694, 550, 160, 24, ["2k", "4k", "8k", "16k"], 2, ACC, ground=SEG_GROUND, ink=LABEL, size=10.5,
              family=COND, on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    s.text(902, 540, "TARGET", 10, LABEL, COND, 600, "middle", track=0.08)
    ring(s, 902, 572, 18, 0.64, 0.64)
    s.text(902, 603, "−14 LUFS", 10, INK, MONO, 500, "middle")
    return s


# ------------------------------------------------------------------ checks and text
def pairs():
    """The contrast pairs of the current theme (what, ink, ground, kind): text 4.5:1, ui 3:1."""
    en = ENAMEL[1]
    seg_ground = mix(SEG_GROUND, SEG_MIX[0], SEG_MIX[1])
    return [
        ("label on enamel", LABEL, en, "text"), ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("tab, chosen", ON_INK, ACC, "text"), ("tab or segment, other", LABEL, seg_ground, "text"),
        ("pill word", LABEL, en, "text"), ("ring arc on enamel", ACC, en, "ui"),
        ("ring track on enamel", TRACK, en, "decor"),
        ("knob disc's rim on enamel", RIM or BODY, en, "ui"), ("knob disc's rim, light stop", RIM or BODY, ENAMEL[0], "ui"), ("ring pointer on body", "#ffffff", BODY, "ui"),
        ("pill lit slot on its ground", ACC, mix(SEG_GROUND, "#000000", 0.3) if THEME != "paper" else "#f6f8f2", "ui"),
        ("LCD on enamel", LCD, en, "decor"),
        ("LCD title", LINK, LCD, "text"), ("LCD dim words", LDIM, LCD, "text"), ("LCD axis", LAXIS, LCD, "text"),
        ("big loudness figure", LIME, LCD, "text"), ("target in red", RED_D, LCD, "text"),
        ("average trace", LIME, LCD, "ui"), ("held trace", RED_D, LCD, "ui"),
        ("spectrogram mid level", heat(0.65), LCD, "ui"), ("grid", LGRID_HI, LCD, "decor"),
        ("plate under spectrogram label", LINK, LCD, "text"),
    ]


TEXT = dict(
    hoy_es="Un LCD verde salvia pálido llena toda la ventana: espectro, vectorscopio, osciloscopio y sonoridad en "
           "cuatro paneles iguales, todo el mismo peso, trazos negros finos. No hay protagonista; la sonoridad "
           "—lo que más se mira al mezclar— es una tabla de texto pequeño.",
    piel_es="Se conserva: esmalte verde gris de instrumento de banco, LCD, anillos de valor, interruptores de "
            "píldora, mayúsculas condensadas y cifras mono; acento lima y el pico retenido en rojo señal.",
    A_es="Una protagonista: el espectro grande (promedio relleno en lima, pico retenido en rojo) con el "
         "espectrograma debajo en el mismo eje de frecuencia. A la derecha un puente de medida: la sonoridad "
         "integrada como cifra grande (−15.6 LUFS, «1.6 LU bajo el objetivo»), una columna LUFS con el objetivo "
         "marcado, momentánea, corto plazo, pico real y rango; pico/RMS, vectorscopio y correlación. Las vistas son "
         "los pulsadores de píldora del instrumento, y cada LCD va en su bisel moldeado en el esmalte (el marco "
         "del visor, no un adorno). Los ajustes en una sola franja con un mismo ritmo: anillos de 44 px y Objetivo "
         "como protagonista (54 px), porque es la sonoridad que el puente marca en rojo. El LCD es retroiluminado "
         "(cristal oliva oscuro, lecturas en lima); nombres serigrafiados y tornillos en el esmalte; suelo a −72 dB "
         "para que el espectro llene su panel; ninguna palabra por debajo de 11 px; en Night los LCD brillan por "
         "dentro del cristal.",
    B_es="Un medidor de banco en rack: un goniómetro redondo grande con la correlación como arco encima, un "
         "medidor de aguja de sonoridad con el objetivo en rojo y un espectro más pequeño; pocos controles abajo.",
    why_es="A da jerarquía de verdad (espectro y sonoridad mandan) y conserva todas las medidas a la vista; B "
           "tiene mucho carácter pero gasta media ventana en el vectorscopio, que es lo que menos se mira.",
    fault_en="a pale sage LCD fills the window: four equal panes, thin black traces, no hierarchy; loudness is a "
             "table of small text",
    A_en="«Meter bridge»: the spectrum is the hero (average filled, held peak red) over a spectrogram on the same "
         "axis; a right-hand bridge with integrated loudness as the big number, a LUFS column with the target, the "
         "other readings, peak/RMS, vectorscope and correlation; the views as the bench's pill push-buttons, each LCD "
         "in its moulded bezel; one settings row in one rhythm (44-px rings, Target the 54-px hero); a backlit dark "
         "LCD, silk-screened names; no word under 11 px; Night's LCDs glowing inside the glass",
    B_en="«Bench instrument»: a racked bench meter — a big round goniometer under a correlation arc, a needle "
         "loudness meter with the target, a smaller spectrum",
    why_en="real hierarchy with every reading kept in sight; B spends half the window on the vectorscope",
)

# The owner approved A (20/12) and asked for 10/10. Each pass judged at 100 % and 200 % in the
# three themes beside SPAN, Insight, Pro-Q, FL's Wave Candy and the approved Tonsor/Tremor/Vibrans
# boards; lenses C, P, K, D, L (1–5); score = sum ÷ 2.5.
PASSES = [
    dict(n=1, lenses=(4, 3, 4, 3, 4), score=7.2,
         changed=["first board: spectrum hero over a spectrogram on one axis, a loudness bridge, a backlit LCD"],
         still=["the spectrogram is brighter than the spectrum it should serve",
                "floor at −96 dB leaves the pane's lower third empty",
                "the bench character is gone: enamel shows only as a thin margin",
                "the strip mixes three layouts (segments, knob over well, knob with value below)",
                "Night only a step from Slate"]),
    dict(n=2, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["silk-screened section names with rules and four screws on the enamel (a bench instrument)",
                  "displays taller; the strip one row", "spectrogram darker: olive ground, lime only on the hits",
                  "Night: its own near-black green enamel, lime-tinted printing, a glow line round the LCDs"],
         still=["floor still −96 dB: the empty third", "strip rings at 32 px (under 36) and Target unlike the rest",
                "Night's glow hardly visible", "the printed rule's start is guessed and can touch the words"]),
    dict(n=3, lenses=(5, 4, 4, 5, 5), score=9.2,
         changed=["floor −72 dB chosen: the spectrum fills its pane, the summary line says so",
                  "strip rings at 36 px, labels clear above, Target a cell like Average and Slope",
                  "Night's LCDs glow (a soft lime halo and a line)", "the printed rule starts where the words end, measured"],
         still=["the character lives in the enamel margins and the silk-screen; on a par with SPAN and Insight, "
                "not beyond; every stronger bench detail I can think of (a nameplate, a meter-bridge bezel) adds "
                "detail against the restraint rule",
                "the strip's rings are at the 36-px minimum (an analyser's settings need no hero)"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word ≥ 11 px: the pane's axes, the meter scale, the bridge's rows, chips, legend, summary "
                  "line and the strip (was 9.5–10, the house minimum, which held L at 4)",
                  "the strip in one rhythm (label line, control line): rings 36 → 44 px, discs a step lighter "
                  "than the enamel on Slate and Night; Target the one hero at 54 px, set apart by its gap; FFT "
                  "trimmed to 2k–16k and Floor widened so no segment word touches its edge",
                  "the view tabs became the bench's pill push-buttons (one lit lime): calmer than the segmented bar",
                  "both LCDs sit in a moulded bezel in the enamel's colour (the display's frame); Night's glow "
                  "moved inside the glass so it does not paint the bezel. Both kept: they read calmer, not busier"],
         still=["nothing I know how to change; the closest is the vectorscope at r56, small beside the spectrum "
                "by intent (it is the least-read panel), and the B board's rack bench meter is untouched"]),
    # Pass 5: measured with measure2 after the review found other boards' 10s overstated; it found
    # row 4 overstated here too (a chip on the spectrogram, dim knob discs, an unlit hero).
    dict(n=5, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["covered data: the «SPECTROGRAM · LAST 6 s» chip (149 × 18 px) sat on the spectrogram's cells; "
                  "it left them for a time axis in the gutter («now» / «−6 s», like the dB axis); the −72 label, "
                  "crowding it, went (the floor is named in the summary line); now none",
                  "knobs: the measuring tool does not see a ring knob (two concentric shapes), so measured by "
                  "hand: the track ring stands 1.47–1.67:1 off the enamel (visible 47.4 px, Target 57.4 px), but "
                  "the disc only 1.25–1.48:1 on Slate and Night; a satin rim on the disc (Slate #7d8970 "
                  "3.4–3.7:1, Night #6f7b5e 3.7–3.9:1, in pairs() as ui). Target's arc now runs from the "
                  "minimum (a level, not a trim), so the one hero reads lit instead of a bare track",
                  "density: the densest 200 × 200 was the bridge's readings (22 items, median 5); the Target "
                  "row went (the red mark, the strip's Target and «under the target» already say it) and the "
                  "rows re-spaced 25 → 32 px: now 19 items at the bridge's head, median 4.5 — the readings "
                  "are the instrument's output, earned"],
         still=["the bridge is still the densest place (19 items, 4.2× the median) and its peak/RMS column is "
                "tight at 102 px; a wider bridge would give it air at the spectrum's cost"]),
]

SPANISH = [  # (string, size, face, tracking, slot px) — the A board's labels in Spanish, pass 4 (all ≥ 11 px)
    ("Resumen", 11.5, "IBMPlexSansCondensed-Medium.ttf", 0.03, 150), ("Espectrograma", 11.5, "IBMPlexSansCondensed-Medium.ttf", 0.03, 150), ("Osciloscopio", 11.5, "IBMPlexSansCondensed-Medium.ttf", 0.03, 150),
    ("ESPECTRO SOBRE ESPECTROGRAMA", 11.5, "IBMPlexSansCondensed-SemiBold.ttf", 0.14, 560), ("SONORIDAD Y ESTÉREO", 11.5, "IBMPlexSansCondensed-SemiBold.ttf", 0.14, 230),
    ("MEDIO · FFT 8k · PROMEDIO 250 ms · PENDIENTE 4.5 dB/OCT · SUELO −72 dB", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 500),
    ("PROMEDIO", 11, "IBMPlexSansCondensed-Medium.ttf", 0.04, 70), ("RETENIDO", 11, "IBMPlexSansCondensed-Medium.ttf", 0.04, 60),
    ("ESPECTROGRAMA · ÚLTIMOS 6 s", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.06, 200),
    ("INTEGRADA", 11.5, "IBMPlexSansCondensed-SemiBold.ttf", 0.1, 200), ("1.6 LU bajo el objetivo", 11, "IBMPlexSans-Regular.ttf", 0, 200),
    ("MOMENTÁNEA", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 100), ("CORTO PLAZO", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 100), ("PICO REAL MÁX.", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 100),
    ("RANGO", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 100), ("OBJETIVO", 11, "IBMPlexSansCondensed-Medium.ttf", 0.06, 100),
    ("PICO / RMS · dBFS", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.04, 102), ("CORRELACIÓN", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.06, 102),
    ("PROMEDIO", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 106), ("PEND./OCT", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 102), ("CANAL", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 176),
    ("SUELO", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 150), ("RETENER PICOS", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 88), ("OBJETIVO", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.08, 126),
    ("Medio", 11, "IBMPlexSansCondensed-Medium.ttf", 0, 32), ("Lados", 11, "IBMPlexSansCondensed-Medium.ttf", 0, 32), ("Izq.", 11, "IBMPlexSansCondensed-Medium.ttf", 0, 32), ("Der.", 11, "IBMPlexSansCondensed-Medium.ttf", 0, 32),
    ("SÍ", 11, "IBMPlexSansCondensed-SemiBold.ttf", 0.06, 20),
]


def spanish_fit():
    from PIL import ImageFont
    from common2 import FONT
    bad = []
    for st, size, face, tr, slot in SPANISH:
        w = ImageFont.truetype(str(FONT / face), round(size * 4)).getlength(st) / 4 + tr * size * len(st)
        if w > slot:
            bad.append((st, round(w, 1), slot))
    return bad


def main():
    for th in ("slate", "paper", "night"):
        tag = "A" if th == "slate" else f"A-{th}"
        save(option_a(th), UNIT, tag)
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, None, DIRS, [
        ("slate", (14, 40, 500, 512), "Slate: pulsadores, bisel, espectro y espectrograma"),
        ("slate", (704, 78, 986, 512), "Slate: el puente de medida"),
        ("paper", (14, 518, 986, 612), "Paper: la franja de ajustes, un ritmo"),
        ("night", (500, 40, 986, 512), "Night: bisel y sonoridad"),
    ], note="Misma ventana (1000 × 640) y mismo marco (cabecera y pie reales); solo se redibuja el cuerpo.")
    print("spanish that does not fit:", spanish_fit() or "none")


if __name__ == "__main__":
    main()
