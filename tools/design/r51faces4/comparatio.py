"""Comparatio (reference comparator, 1400 × 900) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/side_fxc.rs COMPARATIO, kit/skin/comparator.rs WALNUT): walnut cheeks
round a smoked console (an object: it keeps its colours in every theme, the screen and the
meters stay dark), a VFD-dark glass, skirted knobs, lamp keys, a printed legend, screws, mono
values; your mix in rose, the reference in blue, the match EQ in orange.

A «La diferencia» (pick): two loudness towers face each other across the console — each its
    short-term number big, a level column on the loudness scale with *how long the song sat at
    each loudness* beside it (its dynamics, the short-term distribution), and its readings in
    one list; between them the hero glass on one frequency axis: the two tonal balances, then
    the difference itself (rose where your mix has more, blue where the reference has) with the
    match EQ's suggestion drawn on it in orange, then the stereo width band by band; under it
    the big chrome selector, the loudness match beside it, the match EQ and the blind test; the
    reference strip (memories, overview with the loop, playback) along the foot.
B «A ciegas»: the blind test as the hero — three big keys A, B, X, the trials as a row of
    lamps and the chance of guessing beside them — over a smaller difference and the decks.
"""
import colorsys
import math

from common4 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "comparatio"
NAME_ES = "Comparatio (referencia)"
DIRS = {"A": "«La diferencia»", "B": "«A ciegas»"}
PICK = "A"
W, H = 1400, 900
HEAD, FOOT = 32, 24


def hsl(h, s, l):
    r, g, b = colorsys.hls_to_rgb(h / 360, l, s)
    return "#" + "".join(f"{round(v * 255):02x}" for v in (r, g, b))


# The console's Walnut finish (comparator.rs): an object, the same in every theme.
CHEEK_L, CHEEK, CHEEK_D, CHEEK_G = hsl(26, .42, .40), hsl(22, .46, .26), hsl(18, .44, .13), hsl(20, .50, .10)
TOP, FACE_, FOOT_ = hsl(30, .08, .30), hsl(30, .07, .20), hsl(28, .08, .11)
GRAIN, EDGE, PRINT, ENGRAVE = hsl(30, .08, .36), hsl(34, .16, .52), hsl(38, .30, .82), hsl(28, .10, .06)
GLASS_T, GLASS_F = hsl(222, .24, .10), hsl(226, .30, .05)
GRAT, S_INK, S_DIM = hsl(220, .16, .28), hsl(210, .20, .84), hsl(216, .12, .62)
MIXC, REFC, MATCHC = hsl(338, .88, .62), hsl(214, .78, .70), hsl(26, .90, .62)
KEY_BODY, KEY_TOP, KEY_INK = hsl(30, .08, .16), hsl(30, .06, .28), hsl(40, .20, .88)
LAMP_OFF, LAMP_HOT = hsl(30, .16, .14), hsl(48, .90, .92)
WRONG, RIGHT = hsl(2, .70, .56), hsl(132, .56, .52)
CHROME_L, CHROME, CHROME_D, GLINT = hsl(210, .10, .90), hsl(212, .08, .64), hsl(216, .10, .26), hsl(200, .30, .99)

# Only the desk round the console follows the theme; at night the faceplate dims a step and
# the glass's inks bloom (the kit's glow rings in code).
THEMES = {
    "slate": dict(DESK=hsl(220, .10, .12), DESK2=hsl(220, .08, .17), FACE=FACE_, PANEL=FOOT_, GLOW=0, DIMF=0.0),
    "paper": dict(DESK=hsl(36, .14, .80), DESK2=hsl(36, .12, .86), FACE=FACE_, PANEL=FOOT_, GLOW=0, DIMF=0.0),
    "night": dict(DESK=hsl(222, .14, .05), DESK2=hsl(222, .12, .08), FACE=hsl(30, .08, .15),
                  PANEL=hsl(28, .09, .08), GLOW=2.6, DIMF=0.25),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the unit's state (today's demo)
# Third-octave centres 25 Hz … 20 kHz; the tonal balances (dB, the analyser's smoothed level)
# read off today's shot, your mix a little dull in the highs, the reference brighter.
CENTRES = [25 * 2 ** (i / 3) for i in range(30)]
MIXDB = [-42, -38, -33, -27, -21.5, -17.5, -14, -12, -10.5, -9.5, -12, -16, -19.5, -20.5, -21, -21.5, -25,
         -30, -23.5, -19, -24, -29, -24.5, -24, -25.5, -27, -28.5, -28.5, -29, -29.5]
REFDB = [-44.5, -41, -36, -29.5, -23.5, -19, -16, -14, -12.5, -11.5, -14.5, -18.5, -21.5, -22, -22, -22, -24.5,
         -28.5, -22.5, -18.5, -22.5, -26.5, -21.5, -20.5, -21.5, -22.5, -23, -23, -23.5, -24]
DIFF = [m - r for m, r in zip(MIXDB, REFDB)]
EQAMT, EQMAX = 0.5, 6.0
LISTEN = 0  # your mix heard


def suggest(diff=DIFF, amount=EQAMT, max_db=EQMAX, sigma=0.33, lo=30.0, hi=16000.0):
    """cantus_dsp::comparatio::match_eq::suggest: the wish (ref − mix) faded outside 30 Hz …
    16 kHz, Gaussian-smoothed over log frequency (σ 0.33 oct), scaled, softly limited."""
    def inside(hz):
        if lo <= hz <= hi:
            return 1.0
        d = abs(math.log2(hz / (lo if hz < lo else hi)))
        return max(0.0, 1.0 - d * 3.0)

    def limit(x, m):
        h = m / 2
        return x if abs(x) <= h else math.copysign(h + h * math.tanh((abs(x) - h) / h), x)

    wish = [-d * inside(c) for d, c in zip(diff, CENTRES)]
    out = []
    for c in CENTRES:
        num = den = 0.0
        for cj, wj in zip(CENTRES, wish):
            g = math.exp(-0.5 * (math.log2(cj / c) / sigma) ** 2)
            num += g * wj
            den += g
        out.append(limit(num / den * inside(c) * amount, max_db))
    return out


MATCH = suggest()

# Loudness (LUFS) and dynamics per side, the stereo (whole, lows < 200 Hz, mids, highs > 4 kHz).
# The stereo is today's demo: width = the numbers today's face prints, corr = its needles
# (read off the 200 % shot, -1..+1 over 393 px).
SIDES = {
    "mix": dict(short=-20.1, integ=-20.8, mom=-18.5, tp=-3.6, lra=2.4, crest=17.2, plr=17.2,
                corr=(0.99, 1.00, 0.98, 0.85), width=(0.01, 0.00, 0.11, 0.26), mu=-20.4, sd=1.1),
    "ref": dict(short=-12.9, integ=-13.7, mom=-13.3, tp=0.9, lra=3.8, crest=11.3, plr=14.7,
                corr=(0.79, 0.99, 0.81, -0.35), width=(0.22, 0.01, 0.50, 1.20), mu=-13.6, sd=1.7),
}
LUFS_TOP, LUFS_BOT = -6.0, -40.0


# ------------------------------------------------------------------ parts
def desk_and_console(s, x0=14, x1=1386, y0=40, y1=868):
    """The felt desk (the theme's), the walnut cheeks and the smoked faceplate with its grain."""
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, DESK2), (1, DESK)]))
    s.rect(x0 + 2, y0 + 4, x1 - x0 - 4, y1 - y0, 10, fill="#000", op=0.45 if THEME != "paper" else 0.22)
    g = s.grain(FACE, GRAIN, n=700, size=120, seed=11, rmax=0.7, op=0.22)
    s.rect(x0 + 26, y0 + 4, x1 - x0 - 52, y1 - y0 - 8, 4, fill=g)
    s.rect(x0 + 26, y0 + 4, x1 - x0 - 52, y1 - y0 - 8, 4,
           fill=s.lin([(0, "#ffffff", 0.05), (0.5, "#ffffff", 0), (1, "#000000", 0.18)]))
    s.line(x0 + 30, y0 + 5, x1 - 30, y0 + 5, TOP, 1.2, op=0.8)
    for cx in (x0, x1 - 30):
        s.rect(cx, y0, 30, y1 - y0, 9, fill=s.lin([(0, CHEEK_L), (0.45, CHEEK), (1, CHEEK_D)], x2=1, y2=0))
        for i in range(9):
            yy = y0 + 30 + i * 92
            s.path(f"M{cx + 6},{yy} C{cx + 14},{yy + 30} {cx + 20},{yy + 50} {cx + 24},{yy + 84}",
                   stroke=CHEEK_G, sw=1.0, op=0.55)
        s.rect(cx + 2, y0 + 2, 26, y1 - y0 - 4, 8, fill="none", stroke=CHEEK_L, sw=0.8, op=0.5)
    for sx in (x0 + 40, x1 - 40):
        for sy in (y0 + 16, y1 - 14):
            screw(s, sx, sy, 4.4, "#9a9086")


def section(s, x, y, w, h, title=None, r=6):
    """A recessed section of the faceplate (the drawer's well), its name printed in the legend."""
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PANEL, "#000000", 0.25)), (1, mix(PANEL, FACE, 0.35))]))
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke=EDGE, sw=0.9, op=0.55)
    if title:
        s.text(x + 14, y + 20, title, 12, PRINT, SANS, 600, track=0.14, upper=True)


def glass(s, x, y, w, h, r=6):
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, EDGE), (1, mix(EDGE, "#000000", 0.5))]))
    s.rect(x, y, w, h, r, fill=s.lin([(0, GLASS_T), (1, GLASS_F)]))
    s.rect(x, y, w, h * 0.35, r, fill=s.lin([(0, "#ffffff", 0.045), (1, "#ffffff", 0)]))


def lamp_key(s, x, y, w, h, label, on, hue=None, size=12):
    """SwitchShape::Lamp on the console: a keycap with its lamp at the left; lit, the lamp and
    a warm wash on the cap."""
    hue = hue or LAMP_HOT
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=0.5)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, KEY_TOP), (1, KEY_BODY)]), stroke=ENGRAVE, sw=0.8)
    s.line(x + 4, y + 1, x + w - 4, y + 1, "#ffffff", 0.8, op=0.14)
    lx, ly = x + 12, y + h / 2
    if on:
        s.circle(lx, ly, 7, fill=s.rad([(0, hue, 0.5), (1, hue, 0)]))
        s.circle(lx, ly, 3.6, fill=s.rad([(0, "#ffffff"), (0.5, hue), (1, mix(hue, "#000000", 0.3))], cx=0.4, cy=0.35))
    else:
        s.circle(lx, ly, 3.6, fill=LAMP_OFF, stroke="#000", sw=0.6)
    s.text(x + 22 + (w - 22) / 2, y + h / 2 + size * 0.36, label, size, KEY_INK if not on else "#fff6dc",
           SANS, 600 if on else 500, "middle")


def skirted(s, cx, cy, r, v, accent=LAMP_HOT, default=0.0, ticks=11, ends=None):
    """KnobShape::Skirted: a black fluted skirt with a lit chamfer (it stands off the smoked
    plate), a dark cap, a white line; the value as an arc in the legend's ink."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if i in (0, ticks - 1) else 8), a)
        s.line(x0, y0, x1, y1, PRINT, 1.2 if i in (0, ticks - 1) else 0.9, op=0.85)
    if ends:
        for f, t_ in ((0.0, ends[0]), (1.0, ends[1])):
            lx, ly = pt(cx, cy, r + 16, ang(f))
            s.text(lx + (-4 if f == 0 else 4), ly + 12, t_, 11, PRINT, MONO, 500, "end" if f == 0 else "start")
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=accent, sw=2.4,
               extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:  # the default's notch, as the kit draws it
        x0, y0 = pt(cx, cy, r + 4.5, ang(default))
        x1, y1 = pt(cx, cy, r + 11, ang(default))
        s.line(x0, y0, x1, y1, "#ffffff", 2.0)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.6, filt=s.shadow(2.5, 2.6, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, "#3b3632"), (1, "#0d0b0a")]), stroke=mix(EDGE, "#ffffff", 0.15), sw=1.4)
    n = int(r * 1.4)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.74, a)
        x1, y1 = pt(cx, cy, r - 1.2, a)
        s.line(x0, y0, x1, y1, "#4c4540", 0.8, op=0.8)
    s.circle(cx, cy, r * 0.66, fill=s.rad([(0, "#3a3531"), (1, "#141110")], cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, r * 0.66, fill="none", stroke="#ffffff", sw=0.6, op=0.18)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.2, a)
    x1, y1 = pt(cx, cy, r - 2, a)
    s.line(x0, y0, x1, y1, "#f4efe6", max(2.0, r * 0.08))


def knob_cell(s, cx, top, label, v, value, unit, r=24, default=0.0, ends=None, well_w=84):
    """Label printed over the knob, its value in a recessed well under it."""
    s.text(cx, top + 11, label, 11.5, PRINT, SANS, 600, "middle", track=0.12, upper=True)
    ky = top + 26 + r
    skirted(s, cx, ky, r, v, default=default, ends=ends)
    vwell(s, cx, ky + r + 12, well_w, value, unit)


def vwell(s, cx, y, w, value, unit, h=22, size=13, ink=None):
    well(s, cx - w / 2, y, w, h, 3, ground=GLASS_F, edge="#000000")
    ink = ink or S_INK
    if unit:
        vw = tw(value, size, MONO, 500)
        uw = tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.6, value, size, ink, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.6, unit, 11, S_DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.6, value, size, ink, MONO, 500, "middle")


def jewel(s, cx, cy, r, hue, lit):
    s.circle(cx, cy, r + 2.5, fill=s.lin([(0, CHROME_L), (1, CHROME_D)]))
    if lit:
        s.circle(cx, cy, r * 2.6, fill=s.rad([(0, hue, 0.45), (1, hue, 0)]))
        s.circle(cx, cy, r, fill=s.rad([(0, "#ffffff"), (0.4, hue), (1, mix(hue, "#000000", 0.4))], cx=0.4, cy=0.35))
    else:
        s.circle(cx, cy, r, fill=s.rad([(0, mix(hue, "#000000", 0.55)), (1, mix(hue, "#000000", 0.8))], cx=0.4, cy=0.35))


def bloom(s):
    """Night: the glass's inks bloom a little (the kit's glow rings)."""
    if not GLOW:
        return None
    i = s.uid("bl")
    s.defs.append(f'<filter id="{i}" x="-5%" y="-20%" width="110%" height="140%"><feGaussianBlur stdDeviation="{GLOW}"/>'
                  f'</filter>')
    return f"url(#{i})"


def fx(hz, x0, x1):
    return x0 + (math.log10(hz / 20.0) / 3.0) * (x1 - x0)


def lufs_y(v, y0, y1):
    return y0 + (LUFS_TOP - v) / (LUFS_TOP - LUFS_BOT) * (y1 - y0)


def tower(s, x, y, w, h, side, words):
    """A side's loudness tower: its lamp and name, the short-term number big, the level column
    on the loudness scale with the short-term distribution beside it (how long the song sat at
    each loudness: its dynamics), the integrated as a line across both, the readings in a list."""
    d = SIDES[side]
    hue = MIXC if side == "mix" else REFC
    left = side == "mix"
    heard = (LISTEN == 0) == left
    jewel(s, x + 14, y + 12, 6, hue, heard)
    s.text(x + 30, y + 17, words["name"], 13, PRINT, SANS, 600, track=0.14, upper=True)
    gy = y + 32
    glass(s, x, gy, w, h - 32)
    flt = bloom(s)
    # the short-term number
    num = f"{d['short']:.1f}".replace("-", "−")
    if flt:
        s.raw(f'<g filter="{flt}" opacity="0.6">')
        s.text(x + w - 16, gy + 50, num, 38, hue, MONO, 500, "end")
        s.raw("</g>")
    s.text(x + w - 16, gy + 50, num, 38, hue, MONO, 500, "end")
    s.text(x + w - 16, gy + 70, words["short"], 11, S_DIM, SANS, 500, "end")
    # the column and its scale
    cy0, cy1 = gy + 88, gy + 206
    colx = x + 16 if left else x + w - 30
    for v in (-6, -14, -23, -36):
        yy = lufs_y(v, cy0, cy1)
        tx = colx + 24 if left else colx - 10
        s.text(tx, yy + 4, f"{v}".replace("-", "−"), 11, S_DIM, MONO, 500, "start" if left else "end")
        s.line(colx + (16 if left else -4), yy, colx + (20 if left else -8), yy, S_DIM, 1)
    segs = 34
    for i in range(segs):
        v0 = LUFS_TOP - (i + 1) * (LUFS_TOP - LUFS_BOT) / segs
        yy = lufs_y(v0, cy0, cy1)
        on = v0 <= d["short"]
        s.rect(colx, yy + 1, 14, (cy1 - cy0) / segs - 2, 1, fill=hue if on else mix(hue, GLASS_F, 0.82),
               op=1.0 if on else 0.9)
    # the distribution: a filled shape growing inward from the scale's edge
    bx = colx + 52 if left else colx - 38
    data_open(s)
    pts = []
    for i in range(61):
        v = LUFS_TOP - i * (LUFS_TOP - LUFS_BOT) / 60
        g = math.exp(-0.5 * ((v - d["mu"]) / d["sd"]) ** 2) + 0.35 * math.exp(-0.5 * ((v - d["mu"] - 3.2) / (d["sd"] * 1.6)) ** 2)
        ext = min(1.0, g) * 92
        pts.append(((bx + ext) if left else (bx - ext), lufs_y(v, cy0, cy1)))
    base = [(bx, lufs_y(LUFS_TOP, cy0, cy1))] + pts + [(bx, lufs_y(LUFS_BOT, cy0, cy1))]
    s.poly(base, fill=hue, op=0.28, closed=True)
    s.poly(pts, stroke=hue, sw=1.6)
    data_close(s)
    s.line(bx, cy0, bx, cy1, GRAT, 1)
    iy = lufs_y(d["integ"], cy0, cy1)
    s.line(bx, iy, bx + (100 if left else -100), iy, S_INK, 1.2, dash="4 3")
    s.line(colx - 4, iy, colx + 18, iy, S_INK, 1.6)
    tag = words["int_tag"]
    if left:
        s.text(bx + 104, iy + 4, tag, 11, S_INK, SANS, 600)
    else:
        s.text(bx - 104, iy + 4, tag, 11, S_INK, SANS, 600, "end")
    s.text(bx + (8 if left else -8), cy1 + 16, words["time"], 11, S_DIM, SANS, 500, "start" if left else "end")
    # the readings
    rows = [(words["integ"], f"{d['integ']:.1f}", "LUFS"), (words["mom"], f"{d['mom']:.1f}", "LUFS"),
            (words["tp"], f"{d['tp']:.1f}", "dBTP"),
            (words["lra"], f"{d['lra']:.1f}", "LU"), (words["crest"], f"{d['crest']:.1f}", "dB"),
            (words["plr"], f"{d['plr']:.1f}", "dB"),
            (words["st_width"], f"{d['width'][0]:.2f}", ""),
            (words["st_corr"], f"{d['corr'][0]:+.2f}".replace("-", "−"), "")]
    ry = cy1 + 40
    s.line(x + 12, ry - 12, x + w - 12, ry - 12, GRAT, 1)
    for i, (lab, val, unit) in enumerate(rows):
        yy = ry + i * 16.5
        s.text(x + 14, yy + 4, lab, 12, S_DIM, SANS, 500)
        uw = tw(unit, 11, SANS, 500)
        s.text(x + w - 14, yy + 4, unit, 11, S_DIM, SANS, 500, "end")
        s.text(x + w - (14 if not unit else 18 + uw), yy + 4, val.replace("-", "−"), 13, hue if i == 0 else S_INK, MONO, 500, "end")


def segmented(s, x, y, w, h, labels, chosen, hue=LAMP_HOT, size=11.5):
    s.rect(x, y, w, h, 4, fill=GLASS_F, stroke="#000", sw=0.8)
    cw = w / len(labels)
    for i, lab in enumerate(labels):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 3, fill=s.lin([(0, KEY_TOP), (1, KEY_BODY)]),
                   stroke=mix(hue, "#000000", 0.2), sw=1)
        s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, hue if i == chosen else S_DIM, SANS,
               600 if i == chosen else 500, "middle")


def hero(s, x, y, w, h, words):
    """The glass on one frequency axis: the two balances, the difference with the match EQ on
    it, the stereo width band by band."""
    glass(s, x, y, w, h)
    x0, x1 = x + 58, x + w - 22
    flt = bloom(s)
    # head
    s.text(x + 18, y + 24, words["tonal"], 12, S_INK, SANS, 600, track=0.12, upper=True)
    lx = x + 30 + tw(words["tonal"].upper(), 12, SANS, 600, 0.12)
    for lab, col in ((words["mix"], MIXC), (words["ref"], REFC)):
        s.line(lx, y + 20, lx + 16, y + 20, col, 2.4)
        s.text(lx + 22, y + 24, lab, 11.5, S_INK, SANS, 500)
        lx += 34 + tw(lab, 11.5, SANS, 500)
    s.text(x + w - 188, y + 25, words["res_t"], 11.5, S_DIM, SANS, 500, "end")  # today's Display card's legend
    segmented(s, x + w - 178, y + 10, 160, 22, words["res"], 0)
    # lane 1: the balances, dB
    l1a, l1b = y + 46, y + 128
    dbt, dbb = -5.0, -45.0
    yl1 = lambda v: l1a + (dbt - v) / (dbt - dbb) * (l1b - l1a)
    for v in (-10, -25, -40):
        s.line(x0, yl1(v), x1, yl1(v), GRAT, 0.8)
        s.text(x0 - 8, yl1(v) + 4, f"{v}".replace("-", "−") + (" dB" if v == -10 else ""), 11, S_DIM, MONO, 500, "end")
    grid_hz = (31.5, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000)
    l2a, l2b = y + 168, y + 264
    for hz in grid_hz:
        xx = fx(hz, x0, x1)
        s.line(xx, l1a, xx, l1b, GRAT, 0.8)
        s.line(xx, l2a, xx, l2b, GRAT, 0.8)
    pm = [(fx(c, x0, x1), yl1(v)) for c, v in zip(CENTRES, MIXDB)]
    pr = [(fx(c, x0, x1), yl1(v)) for c, v in zip(CENTRES, REFDB)]
    data_open(s)
    s.poly(pm + [(pm[-1][0], l1b), (pm[0][0], l1b)], fill=s.lin([(0, MIXC, 0.28), (1, MIXC, 0.02)]), closed=True)
    if flt:
        s.raw(f'<g filter="{flt}" opacity="0.7">')
        s.poly(pr, stroke=REFC, sw=2.4)
        s.poly(pm, stroke=MIXC, sw=2.4)
        s.raw("</g>")
    s.poly(pr, stroke=REFC, sw=2.0)
    s.poly(pm, stroke=MIXC, sw=2.0)
    data_close(s)
    # lane 2: the difference (your mix − the reference), ±6 dB, and the match EQ on it
    hy = y + 152
    s.text(x + 18, hy, words["diff"], 12, S_INK, SANS, 600, track=0.12, upper=True)
    lx = x + 30 + tw(words["diff"].upper(), 12, SANS, 600, 0.12)
    for lab, col, kind in ((words["more_mix"], MIXC, "up"), (words["more_ref"], REFC, "down"),
                           (words["match"], MATCHC, "line")):
        if kind == "line":
            s.line(lx, hy - 4, lx + 16, hy - 4, col, 2.6)
            lx += 22
        else:
            yy = hy - 4
            tri = [(lx, yy + 4), (lx + 10, yy + 4), (lx + 5, yy - 4)] if kind == "up" else \
                [(lx, yy - 4), (lx + 10, yy - 4), (lx + 5, yy + 4)]
            s.poly(tri, fill=col, closed=True)
            lx += 16
        s.text(lx, hy, lab, 11.5, S_INK, SANS, 500)
        lx += 20 + tw(lab, 11.5, SANS, 500)
    yl2 = lambda v: (l2a + l2b) / 2 - v / 6.0 * (l2b - l2a) / 2
    for v in (6, 3, -3, -6):
        s.line(x0, yl2(v), x1, yl2(v), GRAT, 0.6, dash="2 4")
        if abs(v) == 6:
            s.text(x0 - 8, yl2(v) + 4, f"{v:+d}".replace("-", "−") + (" dB" if v > 0 else ""), 11, S_DIM, MONO, 500, "end")
    s.line(x0, yl2(0), x1, yl2(0), S_DIM, 1)
    s.text(x0 - 8, yl2(0) + 4, "0", 11, S_DIM, MONO, 500, "end")
    s.text(x0 - 30, yl2(0) + 4, "dB", 11, S_DIM, SANS, 500, "end") if False else None
    data_open(s)
    pts = [(fx(c, x0, x1), yl2(max(-6.0, min(6.0, d)))) for c, d in zip(CENTRES, DIFF)]
    zero = yl2(0)
    up = [(px, min(py, zero)) for px, py in pts]
    dn = [(px, max(py, zero)) for px, py in pts]
    s.poly(up + [(pts[-1][0], zero), (pts[0][0], zero)], fill=MIXC, op=0.55, closed=True)
    s.poly(dn + [(pts[-1][0], zero), (pts[0][0], zero)], fill=REFC, op=0.55, closed=True)
    s.poly(pts, stroke="#f1ecf4", sw=1.2, op=0.75)
    mp = [(fx(c, x0, x1), yl2(v)) for c, v in zip(CENTRES, MATCH)]
    if flt:
        s.raw(f'<g filter="{flt}" opacity="0.7">')
        s.poly(mp, stroke=MATCHC, sw=3)
        s.raw("</g>")
    s.poly(mp, stroke=MATCHC, sw=2.6)
    data_close(s)
    # the frequency axis, once for every lane
    ay = l2b + 20
    for hz in grid_hz:
        lab = (f"{hz/1000:g} kHz" if hz == 16000 else f"{hz/1000:g}k") if hz >= 1000 else f"{hz:g}"
        if hz == 16000:
            s.text(x1 + 6, ay, lab, 11, S_DIM, MONO, 500, "end")
            continue
        s.text(fx(hz, x0, x1), ay, lab, 11, S_DIM, MONO, 500, "middle")
    stereo_lane(s, x, ay + 28, x1, words)
    return x0, x1, ay + 28


# Stereo, per band (comparatio_stereo.rs): width W = 1 - 2*sum(LR)/(sum(LL)+sum(RR)) on 0..2
# (0 mono, 1 two unrelated channels, 2 out of phase), drawn as a spread either side of the
# centre; correlation rho = sum(LR)/sqrt(sum(LL)*sum(RR)) on -1..+1 with a needle per side.
W_UNIT = 25.0          # px per width unit: 2 (out of phase) = 50 px each side
C_HALF = 50.0          # px from 0 to +1 correlation


def stereo_lane(s, x, sy, x1, words):
    s.text(x + 18, sy, words["stereo"], 12, S_INK, SANS, 600, track=0.12, upper=True)
    c0 = x + 112
    cw = (x1 - c0) / 3
    rw, rc = sy + 26, sy + 70         # the width row's and the correlation row's centre lines
    s.text(x + 18, rw + 4, words["width_row"], 12, S_INK, SANS, 600)
    s.text(x + 18, rc + 4, words["corr_row"], 12, S_INK, SANS, 600)
    s.text(x + 18, rw + 26, words["width_key"], 11, S_DIM, SANS, 500)
    s.text(x + 18, rc + 22, words["corr_key"], 11, S_DIM, SANS, 500)
    for b in range(3):
        cl = c0 + b * cw
        cx = cl + 8 + 2 * W_UNIT
        if b:
            s.line(cl - 4, sy - 10, cl - 4, sy + 86, GRAT, 1)
        s.text(cl + 8, sy, words["bands"][b], 11.5, S_INK, SANS, 600)
        s.text(cl + 14 + tw(words["bands"][b], 11.5, SANS, 600), sy, words["band_hz"][b], 11, S_DIM, SANS, 500)
        # width ticks: 0 at the centre, 1 and 2 either side
        for u in (-2, -1, 1, 2):
            s.line(cx + u * W_UNIT, rw - 12, cx + u * W_UNIT, rw + 12, GRAT, 1.2 if abs(u) == 1 else 1)
        s.line(cx, rw - 14, cx, rw + 14, S_DIM, 1)
        # correlation scale: -1, 0, +1
        s.line(cx - C_HALF, rc, cx + C_HALF, rc, GRAT, 1.2)
        for u in (-1, 0, 1):
            s.line(cx + u * C_HALF, rc - 6, cx + u * C_HALF, rc + 6, S_DIM if u == 0 else GRAT, 1.2)
        if b == 0:
            for u in (-2, -1, 0, 1, 2):
                s.text(cx + u * W_UNIT, rw + 26, str(abs(u)), 11, S_DIM, MONO, 500, "middle")
            for u, lab in ((-1, "−1"), (0, "0"), (1, "+1")):
                s.text(cx + u * C_HALF, rc + 22, lab, 11, S_DIM, MONO, 500, "middle")
    data_open(s)
    for b in range(3):
        cx = c0 + b * cw + 8 + 2 * W_UNIT
        for k, side in enumerate(("mix", "ref")):
            col = MIXC if side == "mix" else REFC
            half = max(2.0, SIDES[side]["width"][b + 1] * W_UNIT)
            s.rect(cx - half, rw - 8 + k * 9, half * 2, 7, 3.5, fill=col)
            nx = cx + max(-1.0, min(1.0, SIDES[side]["corr"][b + 1])) * C_HALF
            s.rect(nx - 1.5, rc - 11 + k * 12, 3, 10, 1.5, fill=col)
    data_close(s)
    for b in range(3):
        cr = c0 + (b + 1) * cw - 8
        for row, key, fmt in ((rw, "width", "{:.2f}"), (rc, "corr", "{:+.2f}")):
            vr = fmt.format(SIDES["ref"][key][b + 1]).replace("-", "\u2212")
            vm = fmt.format(SIDES["mix"][key][b + 1]).replace("-", "\u2212")
            s.text(cr, row + 4, vr, 11.5, REFC, MONO, 500, "end")
            s.text(cr - 46, row + 4, vm, 11.5, MIXC, MONO, 500, "end")


def selector(s, cx, cy, r, words, listen=0):
    """The big chrome selector (comparatio_art::selector): two detents, your mix and the
    reference, each with its jewel; the pointer on the one heard."""
    a_mix, a_ref = math.radians(240), math.radians(300)
    for a, lab, hue, on, anchor in ((a_mix, words["sel_mix"], MIXC, listen == 0, "end"),
                                    (a_ref, words["sel_ref"], REFC, listen == 1, "start")):
        jx, jy = pt(cx, cy, r + 24, a)
        jewel(s, jx, jy, 7, hue, on)
        tx = cx + (-14 if anchor == "end" else 14)
        s.text(tx, jy - 18, lab, 12.5, PRINT, SANS, 600, anchor, track=0.1, upper=True)
        x0, y0 = pt(cx, cy, r + 6, a)
        x1, y1 = pt(cx, cy, r + 13, a)
        s.line(x0, y0, x1, y1, PRINT, 2)
    s.circle(cx, cy + 3, r + 4, fill="#000", op=0.55, filt=s.shadow(4, 5, 0.6))
    s.circle(cx, cy, r + 4, fill=s.lin([(0, CHROME_D), (1, "#0e0d0c")]))
    s.circle(cx, cy, r, fill=s.lin([(0, CHROME_L), (0.5, CHROME), (1, CHROME_D)]), stroke=GLINT, sw=1.2)
    n = 48
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 1.5, a)
        s.line(x0, y0, x1, y1, CHROME_D, 1, op=0.55)
    s.circle(cx, cy, r * 0.72, fill=s.rad([(0, GLINT), (0.6, CHROME), (1, CHROME_D)], cx=0.38, cy=0.3, r=0.9))
    a = a_mix if listen == 0 else a_ref
    # the bar handle across the cap, its pointer end lit
    x0, y0 = pt(cx, cy, r * 0.62, a + math.pi)
    x1, y1 = pt(cx, cy, r * 0.86, a)
    s.line(x0, y0, x1, y1, "#1a1816", r * 0.22)
    s.line(x0, y0, x1, y1, "#4a4542", r * 0.12)
    tx, ty = pt(cx, cy, r * 0.70, a)
    s.circle(tx, ty, 3.6, fill=MIXC if listen == 0 else REFC)


def memory_key(s, x, y, w, h, label, on, loaded=True):
    s.rect(x, y + 1.5, w, h, 3, fill="#000", op=0.5)
    s.rect(x, y, w, h, 3, fill=s.lin([(0, KEY_TOP), (1, KEY_BODY)]) if loaded else mix(KEY_BODY, PANEL, 0.6),
           stroke=REFC if on else ENGRAVE, sw=1.4 if on else 0.8)
    s.text(x + w / 2, y + h / 2 + 4.6, label, 13, REFC if on else (KEY_INK if loaded else S_DIM), MONO, 500, "middle")


def overview(s, x, y, w, h, words):
    """The reference's overview (its whole file) with the loop dragged on it and the playhead."""
    glass(s, x, y, w, h, 4)
    mid = y + h / 2 - 6
    import random
    rnd = random.Random(5)
    data_open(s)
    cols = int(w - 16)
    pts_hi, pts_lo = [], []
    for i in range(cols):
        t = i / cols
        ph = (t * 28) % 1.0  # today's demo reference: a beat, 28 hits in 0:12, a quieter bar mid-way
        env = (0.42 + 0.58 * math.exp(-ph * 3.2)) * (0.72 if 0.38 < t < 0.62 else 1.0) + rnd.uniform(-0.04, 0.04)
        a = (h / 2 - 18) * max(0.15, min(1.0, env))
        pts_hi.append((x + 8 + i, mid - a))
        pts_lo.append((x + 8 + i, mid + a * 0.92))
    s.poly(pts_hi + pts_lo[::-1], fill=s.lin([(0, REFC, 0.9), (1, mix(REFC, GLASS_F, 0.5), 0.9)]), closed=True)
    data_close(s)
    # today's demo: the reference 0:12 long, no loop set (start = end = 0), the playhead at its end
    L = 12.0
    px = x + 8 + 11.8 / L * cols
    s.line(px, y + 4, px, y + h - 26, "#ffffff", 1.6)
    for t in (0, 3, 6, 9):
        tx = x + 8 + t / L * cols
        s.text(tx + 3, y + h - 9, f"0:{t:02d}", 11, S_DIM, MONO, 500)
    s.text(x + w - 8, y + h - 9, "0:12", 11, S_DIM, MONO, 500, "end")


WORDS = {
    "en": dict(legend="Reference comparator", mix_side=dict(name="Your mix"), ref_side=dict(name="Reference"),
               short="Short-term loudness, LUFS", int_tag="Integrated", time="time at each loudness",
               integ="Integrated", mom="Momentary", tp="True peak", lra="Loudness range", crest="Crest factor",
               plr="Peak to loudness", mix_foot="Never changed by Comparatio",
               ref_foot="Lowered 7.1 dB to match your mix", tonal="Tonal balance", mix="Your mix", ref="Reference",
               res=["Thirds", "Sixths"], res_t="Tonal resolution", diff="Your mix against the reference", more_mix="More in your mix",
               more_ref="More in the reference", match="Match EQ", stereo="Stereo",
               bands=["Lows", "Mids", "Highs"], band_hz=["below 200 Hz", "200 Hz – 4 kHz", "above 4 kHz"],
               width_row="Width", corr_row="Correlation", width_key="0 = mono", corr_key="+1 = mono", st_width="Stereo width", st_corr="Correlation",
               sel_mix="Your mix", sel_ref="Reference", m_title="Loudness match", m_match="Match",
               m_modes=["Integrated", "Short-term", "By hand"], m_over="Measured over",
               m_overs=["What has played", "Whole file"], offset="Offset", fade="Crossfade",
               eq_title="Match EQ", eqamt="Amount", eqmax="Most change", send="Send to Aequalis",
               b_title="Blind test", b_new="New test", b_caps=["Your mix", "Reference", "Hidden"],
               b_ans=["X is your mix", "X is the reference"], b_score="7 of 10 right", b_chance="chance of guessing: 17 %",
               b_start="Listen to A, B and X, then say which X is",
               r_title="Reference tracks", r_name="Finished master · 0:12 · −13.8 LUFS", r_load="Load reference…",
               r_remove="Remove", p_title="Reference playback",
               p_modes=["Its own playhead", "Locked to song", "Loop"], ahead="Ahead by", lstart="Loop start",
               lend="Loop end"),
    "es": dict(legend="Comparador con referencia", mix_side=dict(name="Tu mezcla"), ref_side=dict(name="Referencia"),
               short="Sonoridad a corto plazo, LUFS", int_tag="Integrada", time="tiempo en cada sonoridad",
               integ="Integrada", mom="Momentánea", tp="Pico real", lra="Rango de sonoridad",
               crest="Factor de cresta", plr="Pico frente a sonoridad", mix_foot="Comparatio nunca la cambia",
               ref_foot="Bajada 7.1 dB para igualar tu mezcla", tonal="Equilibrio tonal", mix="Tu mezcla",
               ref="Referencia", res=["Tercios", "Sextos"], res_t="Resolución tonal", diff="Tu mezcla frente a la referencia",
               more_mix="Más en tu mezcla", more_ref="Más en la referencia", match="Igualación tonal",
               stereo="Estéreo", bands=["Graves", "Medios", "Agudos"],
               band_hz=["bajo 200 Hz", "200 Hz – 4 kHz", "sobre 4 kHz"], width_row="Anchura", width_key="0 = mono", corr_key="+1 = mono",
               corr_row="Correlación", st_width="Anchura estéreo", st_corr="Correlación",
               sel_mix="Tu mezcla", sel_ref="Referencia", m_title="Igualar sonoridad", m_match="Igualar",
               m_modes=["Integrada", "A corto plazo", "A mano"], m_over="Medida sobre",
               m_overs=["Lo que ha sonado", "El archivo entero"], offset="Desfase", fade="Fundido",
               eq_title="Igualación tonal", eqamt="Cantidad", eqmax="Mayor cambio", send="Enviar a Aequalis",
               b_title="Prueba a ciegas", b_new="Nueva prueba", b_caps=["Tu mezcla", "Referencia", "Oculta"],
               b_ans=["X es tu mezcla", "X es la referencia"], b_score="7 de 10 acertadas",
               b_chance="al azar: 17 %", b_start="Escucha A, B y X, y di cuál es X", r_title="Pistas de referencia",
               r_name="Finished master · 0:12 · −13.8 LUFS", r_load="Cargar referencia…", r_remove="Quitar",
               p_title="Reproducción de la referencia",
               p_modes=["Su propio cabezal", "Unida a la canción", "En bucle"], ahead="Adelantada",
               lstart="Inicio del bucle", lend="Fin del bucle"),
}


def side_words(w, side):
    d = dict(w)
    d.update(w["mix_side" if side == "mix" else "ref_side"])
    return d


def option_a(theme="slate", lang="en"):
    use(theme)
    w = WORDS[lang]
    s = frame(UNIT, DESK, theme=theme, header=HEAD, footer=FOOT)
    desk_and_console(s)
    s.text(W / 2, 62, w["legend"], 11.5, PRINT, SANS, 600, "middle", track=0.3, upper=True)
    # row 1: the towers either side of the hero glass
    tower(s, 60, 72, 240, 416, "mix", side_words(w, "mix"))
    tower(s, 1100, 72, 240, 416, "ref", side_words(w, "ref"))
    s.text(180, 507, w["mix_foot"], 11.5, PRINT, SANS, 500, "middle")
    s.text(1220, 507, w["ref_foot"], 11.5, PRINT, SANS, 500, "middle")
    x0, x1, cy = hero(s, 314, 72, 772, 416, w)
    # row 2: the loudness match, the selector, the match EQ, the blind test
    r2, r2h = 520, 188
    section(s, 60, r2, 498, r2h, w["m_title"])
    s.text(74, r2 + 46, w["m_match"], 11, PRINT, SANS, 600, track=0.12, upper=True)
    xs = 74
    for i, (lab, ww) in enumerate(zip(w["m_modes"], (108, 118, 90))):
        lamp_key(s, xs, r2 + 54, ww, 28, lab, i == 0)
        xs += ww + 6
    s.text(74, r2 + 110, w["m_over"], 11, PRINT, SANS, 600, track=0.12, upper=True)
    xs = 74
    for i, (lab, ww) in enumerate(zip(w["m_overs"], (150, 140))):
        lamp_key(s, xs, r2 + 118, ww, 28, lab, i == 0)
        xs += ww + 6
    knob_cell(s, 436, r2 + 30, w["offset"], 0.5, "+0.0", "dB", r=24, default=0.5, well_w=72)
    fade = math.log(30.0) / math.log(500.0)  # fx::comparatio fade: 1 … 500 ms, logarithmic
    knob_cell(s, 516, r2 + 30, w["fade"], fade, "30.0", "ms", r=24, default=fade, well_w=72)
    selector(s, 700, r2 + 118, 54, w, LISTEN)
    section(s, 842, r2, 218, r2h, w["eq_title"])
    knob_cell(s, 894, r2 + 30, w["eqamt"], EQAMT, "50", "%", r=24, default=0.5, well_w=76)
    knob_cell(s, 994, r2 + 30, w["eqmax"], (EQMAX - 1) / 11, "+6.0", "dB", r=24, default=5 / 11, well_w=76)
    lamp_key(s, 856, r2 + 148, 190, 28, w["send"], False, hue=MATCHC)
    section(s, 1072, r2, 268, r2h, w["b_title"])
    bx = 1086
    for i, (letter, hue) in enumerate((("A", MIXC), ("B", REFC), ("X", LAMP_HOT))):
        kx = bx + i * 62
        on = i == LISTEN  # the key heard lit, as today (the mix: A)
        s.rect(kx, r2 + 34 + 2, 52, 50, 5, fill="#000", op=0.5)
        face = s.lin([(0, mix(KEY_TOP, hue, 0.30)), (1, mix(KEY_BODY, hue, 0.22))]) if on else \
            s.lin([(0, KEY_TOP), (1, KEY_BODY)])
        s.rect(kx, r2 + 34, 52, 50, 5, fill=face, stroke=hue if on else mix(hue, "#000000", 0.35), sw=1.4)
        s.rect(kx + 6, r2 + 38, 40, 4, 2, fill=hue if on else mix(hue, KEY_BODY, 0.55))
        s.text(kx + 26, r2 + 72, letter, 20, KEY_INK, SANS, 600, "middle")
        s.text(kx + 26, r2 + 100, w["b_caps"][i], 11, PRINT, SANS, 500, "middle")
    lamp_key(s, 1224, r2 + 8, 104, 24, w["b_new"], False, size=11)
    for i, lab in enumerate(w["b_ans"]):
        kx = 1086 + i * 124
        s.rect(kx, r2 + 112 + 1.5, 118, 26, 4, fill="#000", op=0.5)
        s.rect(kx, r2 + 112, 118, 26, 4, fill=s.lin([(0, KEY_TOP), (1, KEY_BODY)]), stroke=ENGRAVE, sw=0.8)
        s.text(kx + 59, r2 + 129, lab, 11.5, KEY_INK, SANS, 500, "middle")
    s.text(1086, r2 + 168, w["b_start"], 11.5, KEY_INK, SANS, 500)
    # row 3: the references, the overview, the playback
    r3, r3h = 720, 138
    section(s, 60, r3, 312, r3h, w["r_title"])
    for i in range(3):  # today's demo: three references listed (up to MAX_REFERENCES, 8)
        memory_key(s, 74 + i * 36, r3 + 32, 30, 26, str(i + 1), i == 0)
    s.text(74, r3 + 82, w["r_name"], 12.5, KEY_INK, SANS, 500)
    lamp_key(s, 74, r3 + 96, 150, 28, w["r_load"], False)
    lamp_key(s, 230, r3 + 96, 128, 28, w["r_remove"], False)
    overview(s, 386, r3 + 6, 512, r3h - 12, w)
    section(s, 912, r3, 428, r3h, w["p_title"])
    xs = 926
    for i, (lab, ww) in enumerate(zip(w["p_modes"], (134, 140, 118))):
        lamp_key(s, xs, r3 + 32, ww, 28, lab, i == 0)
        xs += ww + 6
    for i, (lab, val) in enumerate(((w["ahead"], "0.0"), (w["lstart"], "0.0"), (w["lend"], "0.0"))):
        cx = 990 + i * 136
        s.text(cx, r3 + 84, lab, 11, PRINT, SANS, 600, "middle", track=0.12, upper=True)
        vwell(s, cx, r3 + 92, 104, val, "s", h=24)
    return s


def option_b():
    """«A ciegas»: the blind test as the hero — three big keys, the trials as lamps, the chance
    of guessing — the difference and the two loudness readings smaller under it."""
    use("slate")
    w = WORDS["en"]
    s = frame(UNIT, DESK, header=HEAD, footer=FOOT)
    desk_and_console(s)
    s.text(W / 2, 62, w["legend"], 11.5, PRINT, SANS, 600, "middle", track=0.3, upper=True)
    section(s, 60, 76, 1280, 380, w["b_title"])
    for i, (letter, hue, cap) in enumerate((("A", MIXC, w["b_caps"][0]), ("B", REFC, w["b_caps"][1]),
                                            ("X", LAMP_HOT, w["b_caps"][2]))):
        kx = 300 + i * 290
        s.rect(kx, 130 + 4, 220, 180, 12, fill="#000", op=0.5)
        s.rect(kx, 130, 220, 180, 12, fill=s.lin([(0, KEY_TOP), (1, KEY_BODY)]), stroke=mix(hue, "#000000", 0.3), sw=2)
        s.rect(kx + 20, 144, 180, 8, 4, fill=hue, op=0.8 if i == 2 else 0.5)
        s.text(kx + 110, 262, letter, 84, KEY_INK, SANS, 600, "middle")
        s.text(kx + 110, 338, cap, 16, PRINT, SANS, 500, "middle")
    answers = [1, 1, 0, 1, 1, 1, 0, 1, 0, 1]
    for i, a in enumerate(answers):
        s.circle(320 + i * 30, 392, 9, fill=RIGHT if a else WRONG)
    s.text(320, 436, w["b_score"] + " · " + w["b_chance"], 15, KEY_INK, SANS, 600)
    for i, lab in enumerate(w["b_ans"]):
        lamp_key(s, 650 + i * 240, 374, 228, 36, lab, False, size=14)
    # the difference, small
    glass(s, 314, 476, 772, 236)
    x0, x1 = 372, 1064
    l2a, l2b = 500, 690
    yl2 = lambda v: (l2a + l2b) / 2 - v / 6.0 * (l2b - l2a) / 2
    s.line(x0, yl2(0), x1, yl2(0), S_DIM, 1)
    data_open(s)
    pts = [(fx(c, x0, x1), yl2(max(-6.0, min(6.0, d)))) for c, d in zip(CENTRES, DIFF)]
    zero = yl2(0)
    s.poly([(px, min(py, zero)) for px, py in pts] + [(pts[-1][0], zero), (pts[0][0], zero)], fill=MIXC, op=0.55,
           closed=True)
    s.poly([(px, max(py, zero)) for px, py in pts] + [(pts[-1][0], zero), (pts[0][0], zero)], fill=REFC, op=0.55,
           closed=True)
    data_close(s)
    for side, x in (("mix", 60), ("ref", 1100)):
        d = SIDES[side]
        hue = MIXC if side == "mix" else REFC
        glass(s, x, 476, 240, 236)
        s.text(x + 120, 600, f"{d['short']:.1f}".replace("-", "−"), 44, hue, MONO, 500, "middle")
        s.text(x + 120, 630, w["short"], 11, S_DIM, SANS, 500, "middle")
    selector(s, 700, 800, 44, w, 0)
    return s


TEXT = dict(
    hoy_es="Una consola completa pero llena de letra pequeña: cuatro pantallas en un cristal (tono, diferencia, "
           "dinámica como histograma, estéreo como tabla), dos columnas de lecturas, y abajo cuatro tarjetas con "
           "perillas pequeñas; nada manda.",
    piel_es="Se conserva: la consola de dos platinas entre mejillas de nogal, el frontal ahumado con su leyenda "
            "impresa y sus tornillos, el cristal oscuro, el gran selector cromado con sus joyas, las teclas con "
            "piloto, las perillas de faldón, los valores en mono; tu mezcla en rosa, la referencia en azul, la "
            "igualación tonal en naranja. La consola es el objeto de la piel: conserva sus colores oscuros en "
            "todos los temas, también en Paper, a propósito (como hoy); la consola clara es el acabado Ivory.",
    A_es="Dos torres de sonoridad se miran a través de la consola: cada una con su sonoridad a corto plazo en grande, "
         "su columna de nivel sobre la escala LUFS y, al lado, cuánto tiempo pasó la canción en cada sonoridad (su "
         "dinámica, la que hoy es un histograma suelto), la integrada como una línea, y sus lecturas en una lista "
         "(con la anchura estéreo y la correlación de la señal entera). "
         "Entre ellas, el cristal protagonista sobre un solo eje de frecuencia: los dos equilibrios tonales, luego la "
         "diferencia misma (rosa donde tu mezcla tiene más, azul donde la referencia tiene más) con la sugerencia de "
         "la igualación tonal dibujada encima en naranja, y el estéreo banda a banda en dos filas con su escala "
         "impresa: la anchura (0 mono, 1, 2) como una franja abierta a ambos lados y la correlación (−1 … +1) como "
         "una aguja por lado, cada número en su fila. Debajo, el gran "
         "selector cromado con la igualación de sonoridad a su lado, la igualación tonal y la prueba a ciegas; a lo "
         "largo del pie, las pistas de referencia (memorias, la vista general con el bucle, la reproducción).",
    B_es="La prueba a ciegas como protagonista: tres teclas enormes A, B y X, los ensayos como pilotos y la "
         "probabilidad de acertar al azar; la diferencia y las dos sonoridades más pequeñas debajo.",
    why_es="A pone delante lo que se compara de verdad (la diferencia de tono, con su corrección encima) y deja cada "
           "control a mano y grande; B luce, pero la prueba a ciegas es un uso ocasional y esconde el resto.",
    fault_en="a lot of small text: four sub-displays in one glass (tonal, difference, dynamics as a loose histogram, "
             "stereo as a table), two columns of readings and four cards of small knobs; nothing leads",
    A_en="«The difference»: two loudness towers face each other across the console — each its short-term number "
         "big, the level column on the LUFS scale with the time the song sat at each loudness beside it (its "
         "dynamics), the integrated as a line, the readings in one list (the whole signal's stereo width and "
         "correlation among them); between them the hero glass on one "
         "frequency axis: both tonal balances, then the difference itself (rose where your mix has more, blue where "
         "the reference has) with the match EQ's suggestion drawn on it in orange, then the stereo band by band "
         "in two rows with printed scales — width (0 mono · 1 · 2) as a spread either side of the centre, "
         "correlation (−1 … +1) as a needle per side, each number in its own row; under it the big chrome selector with the loudness match beside it, the match EQ and the blind "
         "test; the reference strip (memories, overview with the loop, playback) along the foot. Paper keeps the "
         "dark console on purpose (as today): the console is the skin's object; the light console is the Ivory "
         "colourway",
    B_en="«Blind»: the blind test as the hero — three big keys, the trials as lamps, the chance of guessing — over "
         "a smaller difference and the two loudness readings",
    why_en="A leads with what is really compared (the tonal difference, its correction on it) and gives every "
           "control room; B is showy but the blind test is occasional and hides the rest",
)


def pairs():
    """Contrast pairs of the A board in the theme in use (the console is an object: the same in
    every theme but Night's dimmer faceplate)."""
    glass_mid = mix(GLASS_T, GLASS_F, 0.5)
    sect = mix(mix(PANEL, "#000000", 0.25), mix(PANEL, FACE, 0.35), 0.5)
    key_mid = mix(KEY_TOP, KEY_BODY, 0.5)
    return [
        ("legend on faceplate", PRINT, FACE, "text"), ("section title on its well", PRINT, sect, "text"),
        ("glass words", S_INK, GLASS_T, "text"), ("glass dim words (top)", S_DIM, GLASS_T, "text"),
        ("glass dim words (foot)", S_DIM, GLASS_F, "text"), ("big mix number", MIXC, glass_mid, "text"),
        ("big reference number", REFC, glass_mid, "text"), ("mix value on glass", MIXC, GLASS_F, "text"),
        ("reference value on glass", REFC, GLASS_F, "text"), ("well value", S_INK, GLASS_F, "text"),
        ("well unit", S_DIM, GLASS_F, "text"), ("key words", KEY_INK, key_mid, "text"),
        ("lit key words", "#fff6dc", key_mid, "text"), ("chosen segment", LAMP_HOT, key_mid, "text"),
        ("memory number lit", REFC, key_mid, "text"), ("blind caption on well", PRINT, sect, "text"),
        ("chance words", S_DIM, sect, "text"),
        ("mix curve on glass", MIXC, glass_mid, "ui"), ("reference curve on glass", REFC, glass_mid, "ui"),
        ("match EQ curve on glass", MATCHC, glass_mid, "ui"), ("zero line on glass", S_DIM, glass_mid, "ui"),
        ("knob chamfer on faceplate", mix(EDGE, "#ffffff", 0.15), FACE, "ui"),
        ("knob chamfer on its well", mix(EDGE, "#ffffff", 0.15), sect, "ui"),
        ("knob scale ticks", PRINT, sect, "ui"), ("knob pointer on cap", "#f4efe6", "#1c1917", "ui"),
        ("value arc", LAMP_HOT, sect, "ui"), ("selector on faceplate", CHROME, FACE, "ui"),
        ("lit lamp on key", LAMP_HOT, key_mid, "ui"), ("mix jewel lit", MIXC, FACE, "ui"),
        ("level column lit (mix)", MIXC, GLASS_F, "ui"), ("level column lit (ref)", REFC, GLASS_F, "ui"),
        ("right answer lamp", RIGHT, sect, "ui"), ("wrong answer lamp", WRONG, sect, "ui"),
        ("loop edges on overview", MATCHC, glass_mid, "ui"), ("playhead", "#ffffff", glass_mid, "ui"),
        ("default notch on its well", "#ffffff", sect, "ui"), ("blind start line", KEY_INK, sect, "text"),
        ("lit A key letter", KEY_INK, mix(mix(KEY_TOP, MIXC, 0.30), mix(KEY_BODY, MIXC, 0.22), 0.5), "text"),
        ("lit A key frame on its well", MIXC, sect, "ui"),
        ("stereo centre and 0 ticks", S_DIM, GLASS_F, "ui"), ("stereo needles (mix)", MIXC, GLASS_F, "ui"),
        ("graticule", GRAT, glass_mid, "decor"), ("section edge", EDGE, FACE, "decor"),
        ("key on its well", KEY_TOP, sect, "decor"), ("cheek on desk", CHEEK, DESK, "decor"),
    ]


PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: two loudness towers (the short-term number big, the column with the time spent at "
                  "each loudness beside it, the readings in a list) either side of a hero glass on one frequency "
                  "axis (both balances, the difference with the match EQ on it, the stereo by band); the selector "
                  "under it between the loudness match and the match EQ and blind test; the reference strip along "
                  "the foot"],
         still=["curves ran past 20 kHz out of the glass", "the selector's words collided with both neighbours",
                "the stereo lane cramped, its numbers on the glass's foot",
                "the reference tower's integrated line crossed its −14", "New test sat on the X key"]),
    dict(n=2, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["the balances drawn 25 Hz … 20 kHz inside the glass, 16 kHz written as «16 kHz» (no loose Hz row)",
                  "the selector's two words over its jewels, right and left of its axis; its detents 240° and 300°",
                  "the glass re-laid: balances 82 px, the difference 120 px (±6 dB, 10 px a dB), the frequency row "
                  "once, the stereo lane with its band bars and, under them, each band's correlation (mix rose, "
                  "reference blue); the whole's width and correlation on the lane's head",
                  "the integrated a dashed line across the distribution only, a tick on the column",
                  "Offset / Crossfade and Amount / Most change wells 72–76 px, 8 px apart; New test in the blind "
                  "test's title row; the score and the chance on two lines",
                  "dB named on both lanes' top marks (−10 dB, +6 dB)",
                  "Spanish measured: «MAYOR CAMBIO», «Nueva prueba», «Pico frente a sonoridad», «Unida a la canción» "
                  "fit their cells",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 49 px visible, the "
                  "selector 109; contrast: every text pair ≥ 4.5:1, every mark ≥ 3:1"],
         still=["the densest 200 × 200 is the mix tower (44 items against a median of 8): scale, readings, units",
                "the stereo lane's lows show a dot (width 0.01): honest but reads as a glitch",
                "Paper looks like Slate (the console is an object)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine) — inventory against today's face, every control and reading on A: the two decks' "
                  "lamps, short-term, integrated, momentary, true peak, loudness range and level column; the "
                  "tonal balance with Thirds / Sixths; the difference with its legend and the match EQ, Send to "
                  "Aequalis; dynamics (the short-term distribution, crest factor, peak to loudness, both sides); "
                  "stereo correlation and width for the whole, lows, mids, highs; the references' memories 1–8, "
                  "name, length and loudness, Load reference…, Remove, the overview with the playhead and the "
                  "dragged loop; the selector and its jewels; the blind test's A, B, X, both answers, New test, the "
                  "score; the cards' Match, Offset, Measured over, Crossfade, Playback, Ahead by, Loop start, Loop "
                  "end, Amount, Most change. Nothing lost; the blind test's start line («Listen to A, B and X…») is "
                  "its empty state, shown in the score's place before the first answer",
                  "the stereo lane drawn to a scale: each band's mono a centre tick and the full width (1.0) two "
                  "faint brackets, so the lows' near-mono point reads as narrow, not as a glitch",
                  "the 200 % sheet's crops re-framed (the glass with its legend, the blind test whole)",
                  "measure2 in Slate, Paper and Night: covered none (14 022 data points); smallest text 11 px; "
                  "knobs 49.4 px visible, the selector 109 px (the 31 and 36 px rings measure2 lists are the two "
                  "jewels, not knobs); densest 200 × 200 the mix tower, 44 items against a median of 8 — its "
                  "loudness scale and its six readings, today's own (the deck's four, the dynamics card's crest "
                  "and PLR) in one 17.5-px list: earned; contrast 39 pairs × 3 themes, none below the bar"],
         still=["nothing on the board I would change; for the code: the distribution is the short-term loudness "
                "histogram today's dynamics display already keeps (now drawn on the tower's scale), the bands' "
                "width brackets at 1.0, Night's bloom with the kit's glow rings; Paper and Slate look alike because "
                "the console is an object (ADR 0143's sheet) — the Ivory colourway is the light console"]),
    dict(n=4, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review by the coordinator, 2026-12-21: the 10 withdrawn"],
         still=["the stereo lane has no scale: nothing says what a bar's length means (mono … wide) or what the "
                "grey ticks are",
                "«Correlation» at the left reads like a row heading for numbers whose meaning is unclear; the "
                "numbers under the bars were the demo's widths filed as correlations (today prints the widths, the "
                "needles are the correlations)",
                "the Whole's «width 0.22 0.40 corr. 0.01 0.22» on the lane's head is dense",
                "say in TEXT that Paper keeping the dark console is intended"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the demo's stereo set to today's: the widths are the numbers today's face prints (mix 0.01 / "
                  "0.00 / 0.11 / 0.26, reference 0.22 / 0.01 / 0.50 / 1.20 for whole / lows / mids / highs), the "
                  "correlations are its needles read off the 200 % shot (mix +0.99 / +1.00 / +0.98 / +0.85, "
                  "reference +0.79 / +0.99 / +0.81 / −0.35), each pair checked against ρ ≥ 1 − W, which holds for "
                  "any levels",
                  "the stereo lane re-drawn as two named rows over three band columns («Lows below 200 Hz», «Mids "
                  "200 Hz – 4 kHz», «Highs above 4 kHz»): Width — a spread either side of the centre, 25 px a unit, "
                  "ticks at 0, 1, 2 printed under the lows (2 1 0 1 2) and «0 = mono» under the row's name; "
                  "Correlation — a −1 … +1 rule with the mix's needle above and the reference's below, «−1 0 +1» "
                  "printed under the lows and «+1 = mono» under the row's name. Each number sits at its own row's "
                  "end, mix then reference, so every number is a width or a correlation by where it is",
                  "the whole signal's width and correlation moved off the lane's head into each tower's readings "
                  "(«Stereo width 0.01», «Correlation +0.99»; the reference's 0.22 / +0.79) — per side, like the "
                  "loudness readings; the tower's column 30 px shorter, the list at 16.5 px",
                  "the difference lane 96 px (±6 dB, 8 px a dB) to give the stereo its two rows",
                  "TEXT says Paper keeps the dark console on purpose: the console is the skin's object, the Ivory "
                  "colourway is the light one",
                  "Spanish rendered (Paper): «Graves bajo 200 Hz», «Agudos sobre 4 kHz», «Anchura estéreo», "
                  "«Correlación» fit their places",
                  "measure2 in Slate, Paper and Night: covered none (13 369 data points; Night 15 509 with its "
                  "bloom); smallest text 11 px; knobs 49.4 px visible, the selector 109.2 (31.2 and 36.4 are the "
                  "jewels); densest 200 × 200 the mix tower, 48 items against a median of 8; contrast 41 pairs × "
                  "3 themes, text ≥ 4.89:1, marks ≥ 3.65:1, none below the bar"],
         still=["the mix tower is the densest window (48 items, 44 before): its scale and eight readings, all "
                "today's, now with the whole's stereo; earned, not open"]),
    dict(n=6, lenses=(5, 5, 4, 4, 5), score=9.2,
         changed=["Review by the coordinator, 2026-12-21: A against today's 200 % shot, mark by mark"],
         still=["Crossfade at the wrong turn: drawn 30/500 of the way (0.06) though fade is 1 … 500 ms "
                "logarithmic — today's pointer sits just past the top (0.55)",
                "value arcs from the minimum on Amount and Most change, whose defaults are 50 % and 6 dB: at "
                "their defaults today draws no arc",
                "the kit's default notches missing on Offset, Crossfade, Amount and Most change",
                "Most change printed «6.0 dB»; today «+6.0 dB»",
                "Reference playback in the wrong state: Loop lit with a 0:45 … 1:15 loop and Loop start 45.0 / "
                "end 75.0 s; today Its own playhead, no loop, both 0.0 s",
                "the reference a «3:40» file with eight memory keys; today's demo lists three and the file is "
                "0:12 long (its overview a beat, the playhead at its end)",
                "the blind test showing a 7-of-10 score; today no trial has run: A (your mix, heard) lit and "
                "the start line «Listen to A, B and X, then say which X is» — lost",
                "today's Display card's legend «Tonal resolution» lost beside Thirds / Sixths",
                "true peak printed «+0.9»; today «0.9»"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["turns from cantus-core's ranges (fx/comparatio.rs PARAMS): Offset −24 … +24 dB at 0 (0.5), "
                  "Crossfade 1 … 500 ms log at 30 ms (0.547), Amount 0 … 1 at 0.5, Most change 1 … 12 dB at 6 "
                  "(0.455); each at its default, so no value arc, as today",
                  "the kit's default notch (kit/knob.rs paint_track: at a default that is not an end) on all four "
                  "knobs, white over the skirt's scale",
                  "Most change «+6.0 dB»; true peak «0.9 dBTP» as today",
                  "Reference playback as today: Its own playhead lit, Ahead by, Loop start and Loop end 0.0 s; "
                  "the overview with no loop, the playhead at the end of a 0:12 reference, its beat drawn as "
                  "today's overview shows it (28 hits, a quieter bar mid-way), the axis 0:00 … 0:12",
                  "three reference keys (1 lit), «Finished master · 0:12 · −13.8 LUFS»",
                  "the blind test in today's state: A lit (the mix heard), B and X unlit, both answers, New test, "
                  "and the start line (en and es from the locale); the score and its lamps stay on B",
                  "«Tonal resolution» / «Resolución tonal» printed before Thirds / Sixths",
                  "viewed whole in Slate, Paper and Night; measure2 in the three: covered none (12 766 data "
                  "points; Night 14 906); smallest text 11 px; knobs 48 / 49.4 px visible, the selector 109.2; "
                  "densest 200 × 200 the mix tower, 48 items against a median of 8; contrast 45 pairs × 3 themes, "
                  "text ≥ 4.89:1, marks ≥ 3.65:1, none below the bar"],
         still=["kept from the approved direction, on purpose: Match, Measured over and Playback as lamp keys "
                "(today stepped knobs) — every choice in view; Ahead by, Loop start and Loop end as value fields "
                "(today knobs) — seconds over ±600 s and 0 … 3 600 s read better typed or dragged, the loop also "
                "dragged on the overview",
                "the balances' scale −10 / −25 / −40 dB (today 0 … −40 by 10) and the difference ±6 dB (today "
                "±12): the match EQ's most change is 6 dB and the demo's difference stays within ±5.5; the "
                "dynamics drawn on each tower's scale instead of today's histogram (approved)",
                "the demo's spectra are drawn from the DSP's laws, not today's demo file: the shapes differ "
                "from today's curves, the readings are today's"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (40, 60, 420, 520), "Slate: la torre de tu mezcla"),
                     ("slate", (310, 66, 1090, 494), "Slate: el cristal — la diferencia y su corrección"),
                     ("paper", (540, 510, 1080, 712), "Paper: el selector y la igualación"),
                     ("night", (1064, 512, 1346, 862), "Night: la prueba a ciegas y la reproducción")],
                    note="Misma ventana (1400 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo. "
                         "La consola es un objeto: conserva sus colores en todos los temas (como hoy).")


if __name__ == "__main__":
    main()
