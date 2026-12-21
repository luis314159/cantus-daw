"""Saltus (pitch: shift, harmony, octave, pedal; 1260 × 800) — round 51 faces, third batch
(design only).

Its skin kept (kit/skin/side.rs SALTUS): a stage harmoniser at night — graphite anodised
aluminium (Material::Anodised), the note heard and voice 1 a chartreuse light on a
vacuum-fluorescent screen (Display::Vfd, dark in every theme), voice 2 lilac; value rings
without bodies (KnobShape::Arc, fine strokes), sliding pills, a printed legend and rules,
spaced capitals, mono readouts.

A «El salto» (pick): the leap is the face. A big keyboard across the middle of the screen; the
    chord heard lit on it; voice 1's leap arcs OVER the keyboard to the notes it lands on, voice
    2's hangs UNDER it — up is up, down is down — each arc as thick as the voice is loud and
    named on the screen. At the left, a strip per voice in its colour beside its half of the
    picture (Interval the hero ring of each, Fine, Level and Balance under it). The modes are
    the screen's pills; the sound and the mix one calm row at the foot.
B «El pedal»: the pedal mode's treadle as the hero, seen from the side, rocking heel to toe
    over a printed interval scale; the keyboard and its one swept arc smaller beside it; the
    rest in a column.

The board's state is the factory preset «Octaves both ways» (Shift, Poly: voice 1 +12 st at
45 % left 40, voice 2 −12 st at 50 % right 40, dry 100 %, out −1.3 dB) — today's shot wears
«Octave up, twelve-string», whose voice 2 is silent; this one shows both voices.
"""
import math

from common3 import frame, save as _save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, A0, A1  # noqa: F401

UNIT = "saltus"
NAME_ES = "Saltus (tono)"
DIRS = {"A": "«El salto»", "B": "«El pedal»"}
PICK = "A"
W, H = 1260, 800


def save(s, unit, tag):
    """common3.save with retries: Edge can time out while other renders run."""
    for k in range(3):
        try:
            return _save(s, unit, tag)
        except Exception:
            if k == 2:
                raise


# The VFD stays dark in every theme.
VFD = "#060807"
VFD_EDGE = "#000000"
VGRID = "#141a12"
CHART = "#c9ec3c"      # the note heard and voice 1
CHART_HI = "#e6ff8a"
LILAC = "#c894e6"      # voice 2
LILAC_HI = "#e4c6f6"
VINK = "#e9f2d2"       # bright words on the screen
VDIM = "#9aa58a"       # dim words on the screen
KEY_W = "#1c211b"      # an unlit white key (the screen's dark glass)
KEY_W_EDGE = "#38412f"
KEY_B = "#050605"

THEME = "slate"
THEMES = {
    "slate": dict(DECK="#1d2026", PLATE=("#30343c", "#272a31"), EDGE="#0b0c0f", LABEL="#dfe3ea", DIM="#a4abb7",
                  INK="#f3f5f8", RULE="#59606c", WELL="#0c0d10", WELL_EDGE="#000000", TRACK="#6a717d",
                  HUB="#353a43", C1="#c9ec3c", C2="#c894e6", ON_INK="#151a06", PILL="#22252b",
                  PILL_EDGE="#0b0c0f", SHADE=0.45, BRUSH=0.035, GLOW=0),
    "paper": dict(DECK="#cfd3da", PLATE=("#e9ebef", "#dfe2e7"), EDGE="#9aa1ac", LABEL="#1e232b", DIM="#4d5460",
                  INK="#11151b", RULE="#9ea5b0", WELL="#fafbfc", WELL_EDGE="#9aa1ac", TRACK="#8f96a2",
                  HUB="#d6d9df", C1="#557a0b", C2="#7a36a6", ON_INK="#ffffff", PILL="#dde0e5",
                  PILL_EDGE="#9aa1ac", SHADE=0.12, BRUSH=0.06, GLOW=0),
    "night": dict(DECK="#0c0d10", PLATE=("#1a1c21", "#15171b"), EDGE="#000000", LABEL="#d4d8df", DIM="#99a0ac",
                  INK="#eef1f5", RULE="#434852", WELL="#060708", WELL_EDGE="#000000", TRACK="#5c636e",
                  HUB="#24272d", C1="#c9ec3c", C2="#c894e6", ON_INK="#151a06", PILL="#16181c",
                  PILL_EDGE="#000000", SHADE=0.6, BRUSH=0.025, GLOW=2.4),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The board's state («Octaves both ways», Shift, Poly).
HEARD = (57, 60, 64)        # A3 C4 E4
ST1, LVL1, PAN1 = 12, 0.45, -0.40
ST2, LVL2, PAN2 = -12, 0.50, 0.40
NAMES = "C C# D D# E F F# G G# A A# B".split()


def nname(m):
    return f"{NAMES[m % 12]}{m // 12 - 1}"


def interval_name(st):
    base = {0: "Unison", 3: "Minor third", 4: "Major third", 5: "Fourth", 7: "Fifth", 12: "Octave",
            24: "Two octaves"}.get(abs(st), f"{abs(st)} st")
    return base if st == 0 else f"{base} {'up' if st > 0 else 'down'}"


# ------------------------------------------------------------------ parts
def anodised(s, x, y, w, h, r=6):
    """An anodised plate: a soft vertical gradient, a fine horizontal brushing, a lit top edge."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PLATE[0]), (1, PLATE[1])]), stroke=EDGE, sw=1)
    ink = "#ffffff" if THEME != "paper" else "#000000"
    for k in range(int(h // 3)):
        yy = y + 3 + k * 3
        s.line(x + 4, yy, x + w - 4, yy, ink, 0.5, op=BRUSH * (0.6 + 0.4 * ((k * 7) % 5) / 4))
    s.line(x + r, y + 0.8, x + w - r, y + 0.8, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def legend(s, x, y, w, title, col=None, size=12):
    """A printed section name in spaced capitals with a rule after it (Plate::Legend)."""
    if col:
        s.rect(x, y - 10, 3, 12, 1, fill=col)
        x += 9
    s.text(x, y, title, size, LABEL, SANS, 600, track=0.16, upper=True)
    tx = x + tw(title.upper(), size, SANS, 600, 0.16) + 10
    s.line(tx, y - 4, x + w - (9 if col else 0), y - 4, RULE, 1)


def ring(s, cx, cy, r, v, col, default=0.0, sw=2.4):
    """A value ring without a body (KnobShape::Arc, fine strokes): the track ring, the value
    arc from the default in the voice's colour, a faint hub, a short pointer."""
    s.circle(cx, cy, r, fill="none", stroke=TRACK, sw=sw)
    a0, a1 = ang(min(v, default)), ang(max(v, default))
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r, a0, a1), stroke=col, sw=sw + 1.2, extra=' stroke-linecap="round"')
    # the gap at the bottom of the travel, cut in the plate's colour
    s.path(arc(cx, cy, r, math.radians(45 + 4), math.radians(135 - 4)), stroke=PLATE[1], sw=sw + 2)
    s.circle(cx, cy, r - 7, fill=HUB, op=0.55)
    s.circle(cx, cy, 2.2, fill=col)
    a = ang(v)
    x0, y0 = pt(cx, cy, r - 12, a)
    x1, y1 = pt(cx, cy, r - 3, a)
    s.line(x0, y0, x1, y1, col, 2.2)


def vwell(s, cx, y, w, value, unit, size=12.5, hh=22):
    well(s, cx - w / 2, y, w, hh, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        uw = tw(unit, 11, SANS, 500)
        vw = tw(value, size, MONO, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + hh / 2 + 4.5, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + hh / 2 + 4.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + hh / 2 + 4.5, value, size, INK, MONO, 500, "middle")


def cell(s, cx, top, label, value, unit, v, col, r=20, default=0.0, ww=None):
    """Label above, the ring, the value in a well: one unit."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.10, upper=True)
    cy = top + 22 + r
    ring(s, cx, cy, r, v, col, default)
    vwell(s, cx, cy + r + 9, ww or max(64, r * 2 + 16), value, unit)
    return cy


def pills(s, x, y, w, h, labels, chosen, col=None, size=11.5, subs=None):
    """Sliding pills (SwitchShape::Pill): a trough, the chosen pill lit."""
    col = col or C1
    s.rect(x, y, w, h, h / 2, fill=PILL, stroke=PILL_EDGE, sw=1)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        px = x + i * cw
        if i == chosen:
            s.rect(px + 2.5, y + 2.5, cw - 5, h - 5, (h - 5) / 2, fill=s.lin([(0, mix(col, "#ffffff", 0.18)), (1, col)]))
        ink = ON_INK if i == chosen else LABEL
        if subs:
            s.text(px + 14, y + h / 2 + 4, lab, size, ink, SANS, 600)
            s.text(px + cw - 14, y + h / 2 + 4, subs[i], 11, ink, MONO, 500, "end")
        else:
            s.text(px + cw / 2, y + h / 2 + 4, lab, size, ink, SANS, 600 if i == chosen else 500, "middle")


# ------------------------------------------------------------------ the screen
def glass(s, x, y, w, h, r=8):
    """The VFD's window: a dark bezel, the glass, one faint reflection across its top."""
    s.rect(x - 5, y - 5, w + 10, h + 10, r + 3, fill="#000", op=0.45, filt=s.shadow(2, 3, 0.55))
    s.rect(x - 5, y - 5, w + 10, h + 10, r + 3, fill=s.lin([(0, "#2a2e35"), (1, "#0a0b0d")]))
    s.rect(x, y, w, h, r, fill=s.rad([(0, "#0b0f0b"), (1, VFD)], cx=0.5, cy=0.45, r=0.8))
    s.rect(x + 6, y + 3, w - 12, 26, 6, fill=s.lin([(0, "#ffffff", 0.045), (1, "#ffffff", 0)]))


class Keys:
    """A keyboard from `lo` to `hi` (white keys at both ends) laid across x0..x1, its top at kt."""

    def __init__(self, lo, hi, x0, x1, kt, kh):
        self.whites = [m for m in range(lo, hi + 1) if NAMES[m % 12].find("#") < 0]
        self.kw = (x1 - x0) / len(self.whites)
        self.x0, self.kt, self.kh = x0, kt, kh
        self.lo, self.hi = lo, hi

    def black(self, m):
        return "#" in NAMES[m % 12]

    def cx(self, m):
        if not self.black(m):
            return self.x0 + (self.whites.index(m) + 0.5) * self.kw
        return self.x0 + (self.whites.index(m - 1) + 1) * self.kw

    def top(self, m):
        return self.kt

    def bottom(self, m):
        return self.kt + (self.kh * 0.62 if self.black(m) else self.kh)


def keyboard(s, k, lit):
    """`lit` maps a note to (fill, edge, ink) for the heard and landing notes."""
    for i, m in enumerate(k.whites):
        x = k.x0 + i * k.kw
        f, e, ink = lit.get(m, (KEY_W, KEY_W_EDGE, None))
        s.rect(x + 1, k.kt, k.kw - 2, k.kh, 3, fill=f, stroke=e, sw=1.2 if m in lit else 1)
        if m in lit:
            s.text(x + k.kw / 2, k.kt + k.kh - 10, nname(m), 11.5, ink, MONO, 600, "middle")
        elif m % 12 == 0:
            s.text(x + k.kw / 2, k.kt + k.kh - 10, nname(m), 11, VDIM, MONO, 500, "middle")
    bw = k.kw * 0.6
    for m in range(k.lo, k.hi + 1):
        if k.black(m):
            x = k.cx(m) - bw / 2
            f, e, ink = lit.get(m, (KEY_B, "#000000", None))
            s.rect(x, k.kt - 0.5, bw, k.kh * 0.62, 2.5, fill=f, stroke=e, sw=1)


def leap(s, k, a, b, col, lvl, up=True, base=34, per=11.0):
    """One voice's arc from note a to note b: over the keys if `up`, under them if not."""
    h = base + per * abs(b - a)
    x0, x1 = k.cx(a), k.cx(b)
    if up:
        y0 = k.kt - 3
        d = f"M{x0:.1f},{y0:.1f} C{x0:.1f},{y0 - h:.1f} {x1:.1f},{y0 - h:.1f} {x1:.1f},{y0:.1f}"
    else:
        y0 = k.kt + k.kh + 3
        d = f"M{x0:.1f},{y0:.1f} C{x0:.1f},{y0 + h:.1f} {x1:.1f},{y0 + h:.1f} {x1:.1f},{y0:.1f}"
    s.path(d, stroke=col, sw=1.6 + 4.0 * lvl, extra=' stroke-linecap="round"')
    s.circle(x0, y0, 3.2, fill=col)
    s.circle(x1, y0, 3.2, fill=VFD, stroke=col, sw=2)
    return 0.75 * h


def leaps(s, k, voices):
    """voices: list of (interval, level, colour, up). Bloomed on Night."""
    passes = [False]
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-20%" y="-50%" width="140%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        passes = [gid, False]
    for g in passes:
        if g:
            s.raw(f'<g filter="url(#{g})" opacity="0.85">')
        for st, lvl, col, up in voices:
            for m in HEARD:
                leap(s, k, m, m + st, col, lvl, up)
        if g:
            s.raw("</g>")


def voice_note(s, x, y, title, name, value_line, col, anchor="start"):
    """A voice named on the screen, beside its arcs: whose, what interval, how loud and where."""
    s.text(x, y, title, 12, col, SANS, 600, anchor, track=0.16, upper=True)
    s.text(x, y + 24, name, 19, col, SANS, 600, anchor)
    s.text(x, y + 44, value_line, 12, VINK, MONO, 500, anchor)


def screen_a(s, x, y, w, h):
    glass(s, x, y, w, h)
    # the modes, on the glass's top row; the chord heard at the right
    mx = x + 16
    for i, (lab, sub) in enumerate((("Shift", ""), ("Harmony", ""), ("Octave", ""), ("Pedal", ""))):
        pw = tw(lab, 12, SANS, 600) + 30
        on = i == 0
        if on:
            s.rect(mx, y + 12, pw, 26, 13, fill=CHART, op=0.16)
            s.rect(mx, y + 12, pw, 26, 13, fill="none", stroke=CHART, sw=1.3)
        s.text(mx + pw / 2, y + 30, lab, 12, CHART_HI if on else VDIM, SANS, 600, "middle")
        mx += pw + 8
    hx = x + w - 18
    s.text(hx, y + 30, "A3 · C4 · E4", 13, CHART_HI, MONO, 600, "end")
    s.text(hx - tw("A3 · C4 · E4", 13, MONO, 600) - 10, y + 30, "HEARD", 11, VDIM, SANS, 600, "end", track=0.12)
    s.line(x + 12, y + 48, x + w - 12, y + 48, VGRID, 1)
    # the keyboard across the middle; G2 … A5
    kt, kh = y + 254, 112
    k = Keys(43, 81, x + 20, x + w - 20, kt, kh)
    lit = {}
    for m in HEARD:
        lit[m] = (CHART, CHART_HI, "#141a04")
        lit[m + ST1] = (mix(KEY_W, CHART, 0.30), CHART, CHART_HI)
        lit[m + ST2] = (mix(KEY_W, LILAC, 0.34), LILAC, LILAC_HI)
    keyboard(s, k, lit)
    data_open(s)
    leaps(s, k, [(ST1, LVL1, CHART, True), (ST2, LVL2, LILAC, False)])
    data_close(s)
    # each voice named on the screen, where its arcs are not
    voice_note(s, x + 26, y + 94, "Voice 1", interval_name(ST1), "+12 st · 45 % · L 40", CHART)
    voice_note(s, x + w - 26, y + h - 92, "Voice 2", interval_name(ST2), "−12 st · 50 % · R 40", LILAC, "end")
    # the legend: heard, lands
    ly = y + h - 22
    lx = x + 26
    for col, fill, lab in ((CHART, CHART, "Heard"), (CHART, mix(KEY_W, CHART, 0.30), "Voice 1 lands"),
                           (LILAC, mix(KEY_W, LILAC, 0.34), "Voice 2 lands")):
        s.rect(lx, ly - 10, 14, 12, 2, fill=fill, stroke=col, sw=1.2)
        s.text(lx + 20, ly, lab, 11.5, VINK, SANS, 500)
        lx += 20 + tw(lab, 11.5, SANS, 500) + 22
    s.text(lx + 4, ly, "Poly: the chord moves whole", 11.5, VDIM, SANS, 500)
    return k


# ------------------------------------------------------------------ A
def voice_strip(s, x, y, w, h, title, col, st, ct, lvl, pan):
    anodised(s, x, y, w, h)
    legend(s, x + 14, y + 26, w - 28, title, col)
    hx = x + w / 2
    sv = (st + 24) / 48
    cell(s, hx, y + 38, "Interval", f"{st:+d}", "st", sv, col, r=46, default=0.5, ww=96)
    top = y + 196
    cw = (w - 20) / 3
    pan_s = "C" if abs(pan) < 0.005 else f"{'L' if pan < 0 else 'R'} {abs(pan) * 100:.0f}"
    for i, (lab, val, unit, v, d) in enumerate((("Fine", f"{ct:+d}", "ct", (ct + 100) / 200, 0.5),
                                                ("Level", f"{lvl * 100:.0f}", "%", lvl, 0.0),
                                                ("Balance", pan_s, "", (pan + 1) / 2, 0.5))):
        cell(s, x + 10 + cw * (i + 0.5), top, lab, val, unit, v, col, r=19, default=d, ww=66)


def preset_name(s, theme, name="Octaves both ways"):
    """The header's preset field shows the board's preset (the shell is today's, whose preset is
    «Octave up, twelve-string»): the old name painted out in the field's own colour."""
    from PIL import Image
    from common3 import WORK
    im = Image.open(WORK / f"{UNIT}-{theme}-header.png").convert("RGB")
    bg = im.getpixel((560, 19))
    far = max((im.getpixel((x, y)) for x in range(578, 700) for y in range(12, 26)),
              key=lambda c: sum(abs(a - b) for a, b in zip(c, bg)))
    hexc = lambda c: "#%02x%02x%02x" % c
    s.rect(566, 11, 172, 17, 0, fill=hexc(bg))
    s.text(636, 23.5, name, 11.5, hexc(far), SANS, 500, "middle")


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    preset_name(s, theme)
    s.rect(0, 38, W, H - 62, fill=DECK)
    voice_strip(s, 16, 46, 276, 292, "Voice 1", C1, ST1, 0, LVL1, PAN1)
    voice_strip(s, 16, 348, 276, 292, "Voice 2", C2, ST2, 0, LVL2, PAN2)
    screen_a(s, 309, 51, 930, 584)
    # the foot: the sound and the mix, one calm row
    y = 652
    anodised(s, 16, y, 812, 116)
    legend(s, 30, y + 24, 784, "Sound")
    s.text(32, y + 52, "ENGINE", 11.5, LABEL, SANS, 600, track=0.10)
    pills(s, 32, y + 62, 300, 32, ["Mono", "Poly"], 1, C1, subs=["2.7 ms", "85.3 ms"])
    s.text(352, y + 52, "FORMANTS", 11.5, LABEL, SANS, 600, track=0.10)
    pills(s, 352, y + 62, 200, 32, ["Keep", "Move"], 0, C1)
    s.text(572, y + 52, "THROAT", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 600, y + 80, 19, 0.5, C1, default=0.5)
    vwell(s, 684, y + 68, 84, "+0.0", "st")
    anodised(s, 840, y, 404, 116)
    legend(s, 854, y + 24, 376, "Mix")
    s.text(856, y + 52, "DRY", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 884, y + 80, 19, 1.0, C1)
    vwell(s, 964, y + 68, 76, "100", "%")
    s.text(1032, y + 52, "OUTPUT", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 1060, y + 80, 19, (-1.3 + 24) / 48, C1, default=0.5)
    vwell(s, 1150, y + 68, 96, "−1.3", "dB")
    return s


# ------------------------------------------------------------------ B
def treadle(s, x, y, w, h, pos):
    """The pedal from the side: a base, the hinge at the heel, the footplate tipped by `pos`
    (0 heel … 1 toe), a printed interval scale round the toe's travel."""
    hx, hy = x + 60, y + h - 40           # the hinge
    L = w - 170
    a_heel, a_toe = math.radians(-30), math.radians(-3)   # the toe raised at the heel, down at the toe
    # the scale: heel 0 st … toe +12 st, round the toe's path
    for i in range(13):
        a = a_heel + (a_toe - a_heel) * i / 12
        x0, y0 = hx + (L + 14) * math.cos(a), hy + (L + 14) * math.sin(a)
        x1, y1 = hx + (L + (26 if i % 12 == 0 or i == 7 else 20)) * math.cos(a), hy + (L + (26 if i % 12 == 0 or i == 7 else 20)) * math.sin(a)
        s.line(x0, y0, x1, y1, LABEL, 1.3)
        if i in (0, 7, 12):
            lx, ly = hx + (L + 44) * math.cos(a), hy + (L + 44) * math.sin(a)
            s.text(lx - 8, ly + 4, {0: "0  heel", 7: "+7", 12: "+12  toe"}[i], 12, LABEL, MONO, 500)
    # the base
    s.rect(x + 20, hy + 8, L + 30, 34, 8, fill=s.lin([(0, "#3a3e46"), (1, "#16181c")]), stroke=EDGE, sw=1)
    s.circle(hx, hy, 12, fill=s.rad([(0, "#9aa1ab"), (1, "#3a3e46")]))
    a = a_heel + (a_toe - a_heel) * pos
    tip = (hx + L * math.cos(a), hy + L * math.sin(a))
    nrm = (-math.sin(a), math.cos(a))
    th = 26
    plate_pts = [(hx - 30 * math.cos(a), hy - 30 * math.sin(a)), tip,
                 (tip[0] + nrm[0] * th, tip[1] + nrm[1] * th),
                 (hx - 30 * math.cos(a) + nrm[0] * th, hy - 30 * math.sin(a) + nrm[1] * th)]
    s.poly(plate_pts, fill=s.lin([(0, "#4a4f58"), (1, "#1c1e23")]), stroke="#000", sw=1, closed=True)
    # the rubber tread
    for k in range(14):
        t = 0.08 + k * 0.065
        px, py = hx + L * t * math.cos(a), hy + L * t * math.sin(a)
        s.line(px, py, px + nrm[0] * 5, py + nrm[1] * 5, "#0b0c0e", 3)
    s.line(hx - 30 * math.cos(a), hy - 30 * math.sin(a), tip[0], tip[1], C1, 2.4)


def option_b():
    use("slate")
    s = frame(UNIT, DECK)
    preset_name(s, "slate", "Pedal to the octave")
    s.rect(0, 38, W, H - 62, fill=DECK)
    anodised(s, 16, 46, 560, 594)
    legend(s, 30, 72, 532, "Pedal", C1)
    treadle(s, 30, 100, 520, 430, 0.65)
    vwell(s, 296, 120, 150, "+7.8", "st", 16, 30)
    s.text(296, 172, "65 % of the way to the toe", 11.5, DIM, SANS, 500, "middle")
    glass(s, 592, 51, 647, 330)
    k = Keys(55, 72, 612, 1219, 51 + 190, 110)
    lit = {57: (CHART, CHART_HI, "#141a04")}
    keyboard(s, k, lit)
    data_open(s)
    x0 = k.cx(57)
    x1 = k.cx(64) + (k.cx(65) - k.cx(64)) * 0.8
    yy = k.kt - 3
    s.path(f"M{x0:.1f},{yy} C{x0:.1f},{yy - 120} {x1:.1f},{yy - 120} {x1:.1f},{yy}", stroke=CHART, sw=3.4)
    s.path(f"M{x0:.1f},{yy} C{x0:.1f},{yy - 170} {k.cx(69):.1f},{yy - 170} {k.cx(69):.1f},{yy}", stroke=CHART,
           sw=1.2, op=0.35, extra=' stroke-dasharray="3 5"')
    data_close(s)
    s.text(612, 84, "PEDAL · A3 → F4 −20 ct", 12, CHART, SANS, 600, track=0.1)
    anodised(s, 592, 398, 652, 242)
    legend(s, 606, 424, 624, "Intervals and glide")
    for i, (lab, val, unit, v, d) in enumerate((("Heel", "0", "st", 0.5, 0.5), ("Toe", "+12", "st", 0.75, 0.5),
                                                ("Glide", "40", "ms", 0.08, 0.0), ("Dry", "100", "%", 1.0, 0.0),
                                                ("Output", "0.0", "dB", 0.5, 0.5))):
        cell(s, 650 + i * 124, 440, lab, val, unit, v, C1, r=24, default=d)
    s.text(606, 590, "PLAYED BY", 11.5, LABEL, SANS, 600, track=0.1)
    pills(s, 700, 572, 300, 30, ["The pedal", "MIDI notes"], 0, C1)
    anodised(s, 16, 652, 1228, 116)
    legend(s, 30, 676, 1200, "Mode")
    pills(s, 32, 700, 520, 34, ["Shift", "Harmony", "Octave", "Pedal"], 3, C1)
    pills(s, 580, 700, 300, 34, ["Mono", "Poly"], 0, C1, subs=["2.7 ms", "85.3 ms"])
    return s


def pairs():
    p0 = mix(PLATE[0], PLATE[1], 0.5)
    return [
        ("label on plate", LABEL, p0, "text"), ("dim word on plate", DIM, p0, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("pill word, chosen", ON_INK, C1, "text"), ("pill word, other", LABEL, PILL, "text"),
        ("ring track on plate", TRACK, p0, "ui"), ("voice 1 ring on plate", C1, p0, "ui"),
        ("voice 2 ring on plate", C2, p0, "ui"), ("rule", RULE, p0, "decor"),
        ("screen word", VINK, VFD, "text"), ("screen dim word", VDIM, VFD, "text"),
        ("voice 1 on screen", CHART, VFD, "text"), ("voice 2 on screen", LILAC, VFD, "text"),
        ("note on heard key", "#141a04", CHART, "text"), ("note on voice 1 key", CHART_HI, mix(KEY_W, CHART, 0.30), "text"),
        ("note on voice 2 key", LILAC_HI, mix(KEY_W, LILAC, 0.34), "text"),
        ("C name on dark key", VDIM, KEY_W, "text"), ("unlit key edge", KEY_W_EDGE, VFD, "decor"),
        ("mode, chosen", CHART_HI, mix(VFD, CHART, 0.16), "text"),
    ]


TEXT = dict(
    hoy_es="Una pantalla enorme casi vacía: un pentagrama flotando arriba, los arcos muy por encima de un teclado "
           "oscuro, y abajo cuatro tarjetas con perillas pequeñas (Voz 1, Voz 2, Sonido, Mezcla). La idea del salto "
           "está, pero no manda.",
    piel_es="Se conserva: un armonizador de escenario de noche — aluminio anodizado grafito, la nota oída y la voz 1 "
            "en luz chartreuse sobre una pantalla fluorescente (oscura en todos los temas), la voz 2 lila, anillos de "
            "valor sin cuerpo (trazo fino), píldoras deslizantes, leyenda impresa con reglas, mayúsculas espaciadas y "
            "lecturas mono.",
    A_es="El salto es la cara: un teclado grande cruza la pantalla, el acorde oído encendido; el salto de la voz 1 "
         "pasa POR ENCIMA del teclado hasta las notas donde cae, el de la voz 2 cuelga POR DEBAJO — subir es arriba, "
         "bajar es abajo —, cada arco tan grueso como suena la voz y nombrado en la pantalla (Octava arriba · +12 st · "
         "45 % · I 40). A la izquierda, una franja por voz en su color junto a su mitad del dibujo: el Intervalo como "
         "anillo protagonista, debajo Fino, Nivel y Balance. Los modos son píldoras de la pantalla; Sonido y Mezcla, "
         "una fila tranquila al pie.",
    B_es="El pedal de tono como protagonista, visto de lado, meciéndose del talón a la punta sobre una escala de "
         "intervalos impresa; el teclado con su arco barrido más pequeño al lado; el resto en un panel.",
    why_es="A enseña lo que hace Saltus en cualquier modo (qué nota oye, adónde salta cada voz y cuánto suena) y pone "
           "cada voz junto a su dibujo; B es vistosa pero solo sirve al modo Pedal.",
    fault_en="a vast, mostly empty display (a floating staff, arcs high above a dim keyboard); small knobs in four "
             "cards at the foot",
    A_en="«The leap»: a big keyboard across the screen, the chord heard lit; voice 1's leap arcs over the keys to "
         "where it lands, voice 2's hangs under them, each as thick as the voice is loud and named on the glass; a "
         "strip per voice in its colour beside its half (Interval the hero ring; Fine, Level, Balance); modes as the "
         "screen's pills; Sound and Mix one calm row",
    B_en="«The pedal»: the pedal mode's treadle from the side as the hero over a printed interval scale; a smaller "
         "keyboard with its swept arc; the rest in a panel",
    why_en="A shows what Saltus does in every mode and sets each voice beside its picture; B serves the pedal mode only",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 5, 4), score=8.4,
         changed=["First board: the keyboard across the screen, voice 1 over it and voice 2 under it, a strip per "
                  "voice beside its half, Sound and Mix at the foot; the board shows «Octaves both ways» (both "
                  "voices sound), the header's preset field painted to match"],
         still=["Mix panel half empty", "The voice strips are generic panels: nothing ties them to their arcs",
                "Up-right and down-left corners of the glass empty", "The legend line reads as a footnote"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, "A", DIRS,
                    [("slate", (300, 44, 900, 420), "Slate: el salto de la voz 1"),
                     ("slate", (10, 340, 420, 646), "Slate: la franja de la voz 2"),
                     ("paper", (10, 646, 840, 776), "Paper: sonido"),
                     ("night", (700, 300, 1250, 646), "Night: la voz 2 bajo el teclado")],
                    note="Misma ventana (1260 × 800) y marco real; el preset del dibujo es «Octaves both ways» "
                         "(de fábrica), para que suenen las dos voces.")


if __name__ == "__main__":
    main()
