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
KEY_W = "#20261f"      # an unlit white key (the screen's dark glass)
KEY_W_EDGE = "#4c573f"
KEY_B = "#050605"

THEME = "slate"
THEMES = {
    "slate": dict(DECK="#1d2026", PLATE=("#30343c", "#272a31"), EDGE="#0b0c0f", LABEL="#dfe3ea", DIM="#a4abb7",
                  INK="#f3f5f8", RULE="#59606c", WELL="#0c0d10", WELL_EDGE="#000000", TRACK="#7f8794",
                  HUB="#353a43", C1="#c9ec3c", C2="#c894e6", ON_INK="#151a06", PILL="#22252b",
                  PILL_EDGE="#0b0c0f", SHADE=0.45, BRUSH=0.035, GLOW=0),
    "paper": dict(DECK="#cfd3da", PLATE=("#e9ebef", "#dfe2e7"), EDGE="#9aa1ac", LABEL="#1e232b", DIM="#4d5460",
                  INK="#11151b", RULE="#9ea5b0", WELL="#fafbfc", WELL_EDGE="#9aa1ac", TRACK="#737a86",
                  HUB="#d6d9df", C1="#557a0b", C2="#7a36a6", ON_INK="#ffffff", PILL="#dde0e5",
                  PILL_EDGE="#9aa1ac", SHADE=0.12, BRUSH=0.06, GLOW=0),
    "night": dict(DECK="#0c0d10", PLATE=("#1a1c21", "#15171b"), EDGE="#000000", LABEL="#d4d8df", DIM="#99a0ac",
                  INK="#eef1f5", RULE="#434852", WELL="#060708", WELL_EDGE="#000000", TRACK="#6e7582",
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


def cell(s, cx, top, label, value, unit, v, col, r=20, default=0.0, ww=None, gap=22):
    """Label above, the ring, the value in a well: one unit."""
    s.text(cx, top + 11, label, 11.5, LABEL, SANS, 600, "middle", track=0.10, upper=True)
    cy = top + gap + r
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
    mid = s.uid("mesh")
    s.defs.append(f'<pattern id="{mid}" width="6" height="6" patternUnits="userSpaceOnUse">'
                  f'<path d="M0,3 L3,0 L6,3 L3,6 Z" fill="none" stroke="#9ab07a" stroke-width="0.5"/></pattern>')
    s.rect(x, y, w, h, r, fill=f"url(#{mid})", op=0.07)
    s.rect(x + 6, y + 3, w - 12, 26, 6, fill=s.lin([(0, "#ffffff", 0.045), (1, "#ffffff", 0)]))


class Keys:
    """A keyboard from `lo` to `hi` (white keys at both ends) laid across x0..x1, its top at kt."""

    def __init__(self, lo, hi, x0, x1, kt, kh):
        self.whites = [m for m in range(lo, hi + 1) if NAMES[m % 12].find("#") < 0]
        self.kw = (x1 - x0) / len(self.whites)
        self.x0, self.kt, self.kh = x0, kt, kh
        self.lo, self.hi = lo, hi

    def black(self, m):
        return "#" in NAMES[int(m) % 12]

    def cx(self, m):
        if m != int(m):   # a pitch between keys (the pedal's glide): between their centres
            lo = int(math.floor(m))
            return self.cx(lo) + (self.cx(lo + 1) - self.cx(lo)) * (m - lo)
        m = int(m)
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
            if m not in lit:
                s.line(x + 2.5, k.kt + k.kh * 0.62 - 3, x + bw - 2.5, k.kt + k.kh * 0.62 - 3, KEY_W_EDGE, 1.2)


def leap(s, k, a, b, col, lvl, up=True, base=40, per=13.0):  # noqa: D401
    """One voice's arc from note a to note b: over the keys if `up`, under them if not."""
    h = base + per * abs(b - a)
    x0, x1 = k.cx(a), k.cx(b)
    y0 = k.kt - 3 if up else k.kt + k.kh + 3
    sg = -1 if up else 1
    # the cubic (x0,y0) (x0,y0±h) (x1,y0±h) (x1,y0), sampled so the measure sees the real curve
    pts = []
    for i in range(61):
        u = i / 60
        bx = (1 - u) ** 3 * x0 + 3 * (1 - u) ** 2 * u * x0 + 3 * (1 - u) * u ** 2 * x1 + u ** 3 * x1
        by = y0 + sg * h * 3 * (1 - u) * u
        pts.append((bx, by))
    s.poly(pts, stroke=col, sw=1.6 + 4.0 * lvl)
    s.circle(x0, y0, 3.2, fill=col)
    s.circle(x1, y0, 3.2, fill=VFD, stroke=col, sw=2)
    return 0.75 * h


def leaps(s, k, voices, room, big=0):
    """voices: dicts with col, lvl and moves [(from, to)]. A leap up arcs over the keys, a leap
    down under them, whichever voice it is (colour says whose); the largest leap on each side
    fills its half of the glass (`room`: the apex's room in px), so a third reads as well as an
    octave. Bloomed on Night."""
    def per(up):
        big_ = max([abs(b - a) for v in voices for a, b in v["moves"] if (b > a) == up] + [big if up else 0, 1])
        return min(24.0, (room / 0.75 - 40) / big_)
    passes = [False]
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-20%" y="-50%" width="140%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        passes = [gid, False]
    for g in passes:
        if g:
            s.raw(f'<g filter="url(#{g})" opacity="0.85">')
        for v in voices:
            for a_, b_ in v["moves"]:
                up = b_ > a_
                leap(s, k, a_, b_, v["col"], v["lvl"], up, per=per(up))
        if g:
            s.raw("</g>")


def voice_note(s, x, y, title, name, value_line, col, anchor="start"):
    """A voice named on the screen, beside its arcs: whose, what interval, how loud and where."""
    s.text(x, y, title, 12, col, SANS, 600, anchor, track=0.16, upper=True)
    s.text(x, y + 24, name, 19, col, SANS, 600, anchor)
    s.text(x, y + 44, value_line, 12, VINK, MONO, 500, anchor)


def screen_a(s, x, y, w, h, st):
    glass(s, x, y, w, h)
    # the modes, on the glass's top row, what the chosen one does; the notes heard at the right
    mx = x + 16
    for i, lab in enumerate(("Shift", "Harmony", "Octave", "Pedal")):
        pw = tw(lab, 12, SANS, 600) + 30
        on = i == st["mode"]
        if on:
            s.rect(mx, y + 12, pw, 26, 13, fill=CHART, op=0.16)
            s.rect(mx, y + 12, pw, 26, 13, fill="none", stroke=CHART, sw=1.3)
        s.text(mx + pw / 2, y + 30, lab, 12, CHART_HI if on else VDIM, SANS, 600, "middle")
        mx += pw + 8
    s.text(mx + 10, y + 30, st["explain"], 11.5, VDIM, SANS, 500)
    hx = x + w - 18
    s.text(hx, y + 30, st["heard_txt"], 13, CHART_HI, MONO, 600, "end")
    s.text(hx - tw(st["heard_txt"], 13, MONO, 600) - 10, y + 30, "HEARD", 11, VDIM, SANS, 600, "end", track=0.12)
    s.line(x + 12, y + 48, x + w - 12, y + 48, VGRID, 1)
    # the keyboard across the middle; G2 … A5
    kt, kh = y + 254, 112
    k = Keys(*st.get("range", (43, 81)), x + 20, x + w - 20, kt, kh)
    lit = {}
    for v in st["voices"]:
        for a_, b_ in v["moves"]:
            lit[round(b_)] = (mix(KEY_W, v["col"], 0.32), v["col"], v["hi"])
    for m in st["heard"]:
        lit[m] = (CHART, CHART_HI, "#141a04")
    keyboard(s, k, lit)
    if st.get("scale"):   # Harmony: the key's scale dotted on its keys, the tonic named
        for m in range(k.lo, k.hi + 1):
            if m % 12 in st["scale"] and m not in lit:
                s.circle(k.cx(m), k.bottom(m) - (26 if not k.black(m) else 10), 2.6, fill=VDIM)
    if st.get("scale"):   # the degrees counted from the note heard, under the keys
        h0 = st["heard"][0]
        steps = [m for m in range(k.lo, k.hi + 1) if m % 12 in st["scale"]]
        i0 = steps.index(h0)
        lands = {b_: v for v in st["voices"] for a_, b_ in v["moves"]}
        s.text(x + 26, kt + kh + 30, "DEGREES", 11, VDIM, SANS, 600, track=0.12)
        for j, m in enumerate(steps):
            d = j - i0
            if abs(d) > 7 or k.cx(m) < x + 110:
                continue
            col = lands[m]["col"] if m in lands else (CHART if d == 0 else VDIM)
            s.text(k.cx(m), kt + kh + 30, "0" if d == 0 else f"{d:+d}".replace("-", "−"), 12 if m in lands or d == 0 else 11,
                   col, MONO, 600 if m in lands or d == 0 else 500, "middle")
    data_open(s)
    room = kt - (y + 130)
    gbig = max([abs(b_ - a_) for a_, b_, _ in st.get("ghosts", ())] or [0])
    leaps(s, k, st["voices"], room=room, big=gbig)
    for a_, b_, col in st.get("ghosts", ()):   # the pedal's whole travel, faint
        x0, x1, y0 = k.cx(a_), k.cx(b_), kt - 3
        hh = 40 + min(24.0, (room / 0.75 - 40) / gbig) * abs(b_ - a_)
        pts = [((1 - u) ** 3 * x0 + 3 * (1 - u) ** 2 * u * x0 + 3 * (1 - u) * u ** 2 * x1 + u ** 3 * x1,
                y0 - hh * 3 * (1 - u) * u) for u in (i / 60 for i in range(61))]
        d = "M" + " L".join(f"{px:.2f},{py:.2f}" for px, py in pts)
        s.path(d, None, col, 1.2, 0.45, extra=' stroke-dasharray="3 5" stroke-linecap="round"')
    data_close(s)
    for m, lab in st.get("marks", ()):   # words on the ends of the pedal's travel
        s.text(k.cx(m), kt + kh + 26, lab, 11, VDIM, SANS, 600, "middle", track=0.12)
    # each voice named on the screen, beside its arcs
    for v in st["voices"]:
        if v.get("hide"):
            continue
        at = v["at"]
        xx = x + 26 if at[1] == "l" else x + w - 26
        yy = y + 94 if at[0] == "t" else y + h - 92
        voice_note(s, xx, yy, v["title"], v["name"], v["line"], v.get("ink", v["col"]),
                   "start" if at[1] == "l" else "end")
    # the legend: heard, lands
    ly = y + h - 22
    lx = x + 26
    for col, fill, lab in [(CHART, CHART, "Heard")] + [(v["col"], mix(KEY_W, v["col"], 0.32), v["title"] + " lands")
                                                       for v in st["voices"] if v["moves"] and not v.get("hide")]:
        s.rect(lx, ly - 10, 14, 12, 2, fill=fill, stroke=col, sw=1.2)
        s.text(lx + 20, ly, lab, 11.5, VINK, SANS, 500)
        lx += 20 + tw(lab, 11.5, SANS, 500) + 22
    if st["tail"]:
        s.text(x + w - 26, ly, st["tail"], 11.5, VDIM, SANS, 500, "end")
    cx_ = x + w - 26
    for lab, val, cw in reversed(st.get("chips", ())):   # Harmony's own choices, as menus on the glass
        cx_ -= cw
        s.text(cx_, ly - 40, lab, 11, VDIM, SANS, 600, track=0.10, upper=True)
        s.rect(cx_, ly - 32, cw, 28, 14, fill=mix(VFD, CHART, 0.08), stroke=VDIM, sw=1)
        s.text(cx_ + 14, ly - 13, val, 12, VINK, SANS, 600)
        ax, ay = cx_ + cw - 16, ly - 18
        s.poly([(ax - 4.5, ay - 2), (ax + 4.5, ay - 2), (ax, ay + 3.5)], fill=VINK, closed=True)
        cx_ -= 12
    return k


def states():
    """The two states drawn: the board's («Octaves both ways», Shift) and Harmony's
    («Third and fifth»: E4 sung in C major)."""
    return {
        "shift": dict(mode=0, explain="Each voice moves every note heard by its interval", heard=HEARD,
                      heard_txt="A3 · C4 · E4", tail="Poly: the chord moves whole, 85.3 ms", scale=None,
                      voices=[dict(col=CHART, hi=CHART_HI, lvl=LVL1, moves=[(m, m + ST1) for m in HEARD],
                                   title="Voice 1", name=interval_name(ST1), line="+12 st", at="tl"),
                              dict(col=LILAC, hi=LILAC_HI, lvl=LVL2, moves=[(m, m + ST2) for m in HEARD],
                                   title="Voice 2", name=interval_name(ST2), line="−12 st", at="br")]),
        "harmony": dict(mode=1, explain="Each voice sings a degree of the key's scale", heard=(64,),
                        heard_txt="E4", tail="", scale={0, 2, 4, 5, 7, 9, 11},
                        chips=[("Counts in", "Key and scale", 160), ("Key", "C", 76), ("Scale", "Major", 104)],
                        voices=[dict(col=CHART, hi=CHART_HI, lvl=0.55, moves=[(64, 67)], title="Voice 1",
                                     name="Third up", line="+2 degrees · G4", at="tl"),
                                dict(col=LILAC, hi=LILAC_HI, lvl=0.45, moves=[(64, 71)], title="Voice 2",
                                     name="Fifth up", line="+4 degrees · B4", at="tr")]),
        "octave": dict(mode=2, explain="Octaves below and above, from a divider", heard=(52,), heard_txt="E3",
                       tail="Analog: the divider's growl, no latency", scale=None, range=(24, 62),
                       voices=[dict(col=CHART, hi=CHART_HI, lvl=0.0, moves=[], title="Up", name="Off",
                                    line="+12 st", at="tl", ink=VDIM),
                               dict(col=LILAC, hi=LILAC_HI, lvl=0.7, moves=[(52, 40)], title="Down",
                                    name="Octaves down", line="−12 and −24 st", at="br"),
                               dict(col=LILAC, hi=LILAC_HI, lvl=0.5, moves=[(52, 28)], title="Two down",
                                    name="", line="", at="br", hide=True)]),
        "pedal": dict(mode=3, explain="The pedal bends the note from heel to toe", heard=(57,), heard_txt="A3",
                      tail="Mono: one note at a time, 2.7 ms", scale=None, range=(43, 81),
                      ghosts=[(57, 69, CHART)],
                      voices=[dict(col=CHART, hi=CHART_HI, lvl=1.0, moves=[(57, 64.8)], title="Pedal",
                                   name="+7.8 st", line="F4 −20 ct", at="tl")]),
    }


# ------------------------------------------------------------------ A
# The strips' small rings (Fine, Level, Balance; the modes' smalls): 46 px across, so they read
# beside the 94-px hero (pass 7); the row starts 6 px higher to hold them.
SMALL_R, SMALL_TOP = 23, 190


def voice_strip(s, x, y, w, h, title, col, st, ct, lvl, pan, hero=("Interval", "st", 24)):
    """A voice's strip: the hero ring (Interval in Shift, Degrees in Harmony), Fine, Level, Balance."""
    anodised(s, x, y, w, h)
    legend(s, x + 14, y + 26, w - 28, title, col)
    s.rect(x + w - 4, y + 10, 2.5, h - 20, 1, fill=col, op=0.85)
    hx = x + w / 2
    hl, hu, hr = hero
    sv = (st + hr) / (2 * hr)
    cy = cell(s, hx, y + 32, hl, f"{st:+d}".replace("-", "−"), hu, sv, col, r=46, default=0.5, ww=88 if hu == "st" else 118,
              gap=30)
    for k in range(5):   # the printed scale: every octave (or every 7 degrees), from −max to +max
        a = ang(k / 4)
        x0, y0 = pt(hx, cy, 46 + 4, a)
        x1, y1 = pt(hx, cy, 46 + (9 if k in (0, 2, 4) else 7), a)
        s.line(x0, y0, x1, y1, DIM, 1.2)
    for v, lab in ((0, f"−{hr}"), (1, f"+{hr}")):
        a = ang(v)
        lx, ly = pt(hx, cy, 46 + 10, a)
        s.text(lx + (-4 if v == 0 else 4), ly + 9, lab, 11, DIM, MONO, 500, "end" if v == 0 else "start")
    top = y + SMALL_TOP
    if hu != "st":   # the well is wider for «degrees»: its scale numbers sit higher
        pass
    cw = (w - 20) / 3
    pan_s = "C" if abs(pan) < 0.005 else f"{'L' if pan < 0 else 'R'} {abs(pan) * 100:.0f}"
    for i, (lab, val, unit, v, d) in enumerate((("Fine", f"{ct:+d}", "ct", (ct + 100) / 200, 0.5),
                                                ("Level", f"{lvl * 100:.0f}", "%", lvl, 0.0),
                                                ("Balance", pan_s, "", (pan + 1) / 2, 0.5))):
        cell(s, x + 10 + cw * (i + 0.5), top, lab, val, unit, v, col, r=SMALL_R, default=d, ww=66, gap=20)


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


def latency(s, theme, text):
    """The footer's latency field (the shot's says Poly's 85.3 ms) set to the board's engine."""
    from PIL import Image
    from common3 import WORK
    im = Image.open(WORK / f"{UNIT}-{theme}-footer.png").convert("RGB")
    bg = im.getpixel((1168, 12))
    far = max((im.getpixel((x, y)) for x in range(1171, 1236) for y in range(13, 21)),
              key=lambda c: sum(abs(a - b) for a, b in zip(c, bg)))
    hexc = lambda c: "#%02x%02x%02x" % c
    y0 = H - 24
    s.rect(1166, y0 + 9, 78, 14, 0, fill=hexc(bg))
    s.text(1171, y0 + 20, text, 11, hexc(far), SANS, 500)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    preset_name(s, theme)
    s.rect(0, 38, W, H - 62, fill=DECK)
    voice_strip(s, 16, 46, 276, 292, "Voice 1", C1, ST1, 0, LVL1, PAN1)
    voice_strip(s, 16, 348, 276, 292, "Voice 2", C2, ST2, 0, LVL2, PAN2)
    screen_a(s, 309, 51, 930, 584, states()["shift"])
    foot(s, 1, 1.0, -1.3)
    return s


def strip(s, x, y, w, h, title, col, hero, smalls=(), ends=None, choice=None):
    """A strip for the modes whose controls are not two voices: a hero ring (label, value, unit,
    v, default), up to three small rings, or a choice as pills (label, words, chosen)."""
    anodised(s, x, y, w, h)
    legend(s, x + 14, y + 26, w - 28, title, col)
    s.rect(x + w - 4, y + 10, 2.5, h - 20, 1, fill=col, op=0.85)
    hx = x + w / 2
    hl, hv, hu, v, d = hero
    cy = cell(s, hx, y + 32, hl, hv, hu, v, col, r=46, default=d, ww=88, gap=30)
    if ends:
        for vv, lab in zip((0, 1), ends):
            lx, ly = pt(hx, cy, 46 + 10, ang(vv))
            s.text(lx + (-4 if vv == 0 else 4), ly + 9, lab, 11, DIM, MONO, 500, "end" if vv == 0 else "start")
    top = y + SMALL_TOP
    if choice:
        lab, words, chosen = choice
        s.text(x + 16, top + 14, lab.upper(), 11.5, LABEL, SANS, 600, track=0.10)
        pills(s, x + 16, top + 26, w - 36, 32, words, chosen, col)
        return
    cw = (w - 20) / max(1, len(smalls))
    for i, (lab, val, unit, vv, dd) in enumerate(smalls):
        cell(s, x + 10 + cw * (i + 0.5), top, lab, val, unit, vv, col, r=SMALL_R, default=dd, ww=66, gap=20)


def foot(s, engine, dry, out):
    """Sound and Mix, one calm row, the same on every mode's board: Engine, Formants, Throat and
    the reference A4; Dry and Output."""
    y = 652
    anodised(s, 16, y, 876, 116)
    legend(s, 30, y + 24, 848, "Sound")
    s.text(32, y + 52, "ENGINE", 11.5, LABEL, SANS, 600, track=0.10)
    pills(s, 32, y + 62, 280, 32, ["Mono", "Poly"], engine, C1, subs=["2.7 ms", "85.3 ms"])
    s.text(336, y + 52, "FORMANTS", 11.5, LABEL, SANS, 600, track=0.10)
    pills(s, 336, y + 62, 170, 32, ["Keep", "Move"], 0, C1)
    s.text(530, y + 52, "THROAT", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 556, y + 80, 19, 0.5, C1, default=0.5)
    vwell(s, 632, y + 68, 80, "+0.0", "st")
    s.text(700, y + 52, "REFERENCE A4", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 726, y + 80, 19, (440 - 415) / 51, C1, default=(440 - 415) / 51)
    vwell(s, 820, y + 68, 96, "440.0", "Hz")
    anodised(s, 904, y, 340, 116)
    legend(s, 918, y + 24, 312, "Mix")
    s.text(920, y + 52, "DRY", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 944, y + 80, 19, dry, C1)
    vwell(s, 1012, y + 68, 72, f"{dry * 100:.0f}", "%")
    s.text(1072, y + 52, "OUTPUT", 11.5, LABEL, SANS, 600, track=0.10)
    ring(s, 1096, y + 80, 19, (out + 24) / 48, C1, default=0.5)
    vwell(s, 1180, y + 68, 88, f"{out:+.1f}".replace("-", "−") if out else "0.0", "dB")


def option_a_octave(theme="slate"):
    """A in Octave («Sub octaves»): both leaps hang under the keys, the strips become the three
    octave levels and the octave's style."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    preset_name(s, theme, "Sub octaves")
    s.rect(0, 38, W, H - 62, fill=DECK)
    strip(s, 16, 46, 276, 292, "Below", C2, ("One down", "70", "%", 0.7, 0.0),
          smalls=[("Two down", "50", "%", 0.5, 0.0)])
    strip(s, 16, 348, 276, 292, "Above", C1, ("One up", "0", "%", 0.0, 0.0),
          choice=("Octave style", ["Analog", "Clean"], 0))
    screen_a(s, 309, 51, 930, 584, states()["octave"])
    foot(s, 0, 1.0, -0.4)
    latency(s, theme, "Latency 0 ms")
    return s


def option_a_pedal(theme="slate"):
    """A in Pedal («Pedal to the octave»): one leap, as far as the pedal is pressed, the whole
    travel dashed; the strips become the pedal and what plays it."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    preset_name(s, theme, "Pedal to the octave")
    s.rect(0, 38, W, H - 62, fill=DECK)
    strip(s, 16, 46, 276, 292, "Pedal", C1, ("Position", "65", "%", 0.65, 0.0), ends=("heel", "toe"),
          smalls=[("Heel", "0", "st", 0.5, 0.5), ("Toe", "+12", "st", 0.75, 0.5)])
    # what plays the pedal: the choice, what it means, the notes' track (used by MIDI notes), the glide
    x, y, w = 16, 348, 276
    anodised(s, x, y, w, 292)
    legend(s, x + 14, y + 26, w - 28, "Played by", C1)
    s.rect(x + w - 4, y + 10, 2.5, 272, 1, fill=C1, op=0.85)
    pills(s, x + 16, y + 44, w - 36, 32, ["Pedal", "MIDI notes"], 0, C1)
    s.text(x + 16, y + 100, "Rock the pedal from heel to toe.", 11.5, DIM, SANS, 500)
    s.text(x + 16, y + 132, "NOTES FROM", 11.5, LABEL, SANS, 600, track=0.10, op=0.6)
    s.rect(x + 16, y + 142, w - 36, 30, 15, fill=PILL, stroke=PILL_EDGE, sw=1, op=0.6)
    s.text(x + 30, y + 162, "With MIDI notes", 12, DIM, SANS, 500)
    cell(s, x + w / 2, y + 196, "Glide", "40", "ms", 0.08, C1, r=19, default=0.0, ww=66)
    k = screen_a(s, 309, 51, 930, 584, states()["pedal"])
    # the pedal's travel under the keys: heel at the note heard, toe at +12, the pedal at 65 %
    ty = k.kt + k.kh + 40
    xa, xb, xp = k.cx(57), k.cx(69), k.cx(64.8)
    s.line(xa, ty, xb, ty, VDIM, 2)
    data_open(s)
    s.line(xa, ty, xp, ty, CHART, 4)
    s.circle(xp, ty, 6, fill=CHART_HI)
    data_close(s)
    for m, lab in ((57, "HEEL · 0 st"), (69, "TOE · +12 st")):
        s.line(k.cx(m), ty - 6, k.cx(m), ty + 6, VDIM, 1.4)
        s.text(k.cx(m), ty + 24, lab, 11, VDIM, SANS, 600, "middle", track=0.08)
    s.text(xp, ty + 24, "65 %", 12, CHART_HI, MONO, 600, "middle")
    foot(s, 0, 0.0, 3.9)
    latency(s, theme, "Latency 2.7 ms")
    return s


def menu(s, x, y, w, h, text):
    s.rect(x, y, w, h, h / 2, fill=PILL, stroke=PILL_EDGE, sw=1)
    s.text(x + 14, y + h / 2 + 4, text, 12, LABEL, SANS, 500)
    cx, cy = x + w - 16, y + h / 2
    s.poly([(cx - 4.5, cy - 2), (cx + 4.5, cy - 2), (cx, cy + 3.5)], fill=LABEL, closed=True)


def option_a_harmony(theme="slate"):
    """A in Harmony («Third and fifth»): both voices leap up, so both arcs go over the keys; the
    hero rings count degrees; the foot gains the harmony's source, key and scale."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    preset_name(s, theme, "Third and fifth")
    s.rect(0, 38, W, H - 62, fill=DECK)
    voice_strip(s, 16, 46, 276, 292, "Voice 1", C1, 2, 0, 0.55, -0.35, hero=("Degrees", "degrees", 14))
    voice_strip(s, 16, 348, 276, 292, "Voice 2", C2, 4, 0, 0.45, 0.35, hero=("Degrees", "degrees", 14))
    screen_a(s, 309, 51, 930, 584, states()["harmony"])
    foot(s, 0, 1.0, -0.9)
    latency(s, theme, "Latency 2.7 ms")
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
    A_es="El salto es la cara: un teclado grande cruza la pantalla, lo oído encendido; cada voz dibuja su salto "
         "desde cada nota oída hasta donde cae — POR ENCIMA del teclado si sube, POR DEBAJO si baja —, en su color "
         "(voz 1 chartreuse, voz 2 lila), tan grueso como suena y nombrado en la pantalla (Octava arriba · +12 st · "
         "45 % · I 40). La altura se ajusta: el salto mayor de cada lado llena su mitad, así una tercera se lee como "
         "una octava. A la izquierda, una franja por voz en su color: el Intervalo como anillo protagonista con su "
         "escala impresa, debajo Fino, Nivel y Balance. Cada modo reorganiza la misma cara: Armonía cuenta grados "
         "(escala punteada en las teclas, regla de grados), Octava pone los tres niveles y el estilo, Pedal enseña "
         "el recorrido talón-punta bajo el teclado; la tonalidad, la escala y en qué cuenta la armonía son menús "
         "sobre el propio cristal. Los modos son píldoras de la pantalla; Sonido (Motor, Formantes, Garganta, A4 de "
         "referencia) y Mezcla, la misma fila tranquila al pie en los cuatro modos.",
    B_es="El pedal de tono como protagonista, visto de lado, meciéndose del talón a la punta sobre una escala de "
         "intervalos impresa; el teclado con su arco barrido más pequeño al lado; el resto en un panel.",
    why_es="A enseña lo que hace Saltus en cualquier modo (qué nota oye, adónde salta cada voz y cuánto suena) y pone "
           "cada voz junto a su dibujo; B es vistosa pero solo sirve al modo Pedal.",
    fault_en="a vast, mostly empty display (a floating staff, arcs high above a dim keyboard); small knobs in four "
             "cards at the foot",
    A_en="«The leap»: a big keyboard across the screen, the notes heard lit; each voice's leap arcs from every "
         "note heard to where it lands — over the keys going up, under them going down — in the voice's colour, as "
         "thick as it is loud and named on the glass; heights adapt so a third reads like an octave; a strip per "
         "voice (Interval the hero ring with its printed scale; Fine, Level, Balance); each mode re-lays the same "
         "face (Harmony: scale dots and a degree ruler; Octave: three levels and the style; Pedal: heel-to-toe "
         "travel under the keys); Harmony's key, scale and source as menus on the glass; modes as the screen's "
         "pills; Sound (Engine, Formants, Throat, Reference A4) and Mix the same calm row on every mode",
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
    dict(n=2, lenses=(5, 4, 4, 5, 4), score=8.8,
         changed=["Foot re-balanced: Engine with each latency in its pill, Formants, Throat; Mix holds Dry and "
                  "Output only", "Each strip carries its voice's colour stripe; each voice named in the glass's "
                  "corner beside its arcs", "The chosen mode explained on the glass's top row; HEARD readout",
                  "Arcs taller; Interval ring gets its printed ±24 scale"],
         still=["Keys too dark to read the landing notes", "Glass flat (no VFD texture)",
                "Scale labels crowd the ring's ends; an ASCII hyphen in −12 st",
                "Ring tracks below 3:1 on the plate"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Lit keys carry their note names; C named on every octave; black keys lit by their lower edge",
                  "Faint VFD mesh and a reflection on the glass", "Octave ticks on the hero ring; ±24 set outside "
                  "the ends; label air (gap 30)", "True minus everywhere", "Ring tracks lifted to 3.4–3.8:1 in "
                  "the three themes"],
         still=["«Voice 1 over, voice 2 under» breaks when both voices go up (Harmony): the picture would lie",
                "Only Shift drawn: the other modes' faces are guesses"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["A leap's side follows its direction, its colour says whose; each side's largest leap fills "
                  "its half (a third reads like an octave)", "Harmony board: both leaps over the keys, the scale "
                  "dotted on its keys, a DEGREES ruler counted from the note heard, heroes in degrees ±14, foot "
                  "with Counts in / Key / Scale", "Octave board: both leaps under the keys weighted by level, "
                  "strips Below (One down hero, Two down) and Above (One up, Octave style)", "Pedal board: the "
                  "leap as far as the pedal is pressed, the whole travel dashed, a heel-to-toe ruler under the "
                  "keys; strips Pedal (Position hero, Heel, Toe) and Played by (choice, its line, Notes from, "
                  "Glide)", "Footer latency follows the board's engine (Octave 0 ms, Pedal 2.7 ms)"],
         still=[]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Re-checked at 100 % and 200 % in Slate, Paper, Night: nothing over data, no text under 11 px, "
                  "every knob visible (heroes 94, small 40), densest spot (a strip's Fine/Level/Balance row) earned"],
         still=[]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review pass: the glass's voice captions keep only name and interval («Octave up · +12 st»); "
                  "level and balance live in the strips alone", "Inventory against fx/saltus.rs, every one of its 29 "
                  "parameters on a board: Reference A4 added to Sound (ring and well, 415–466 Hz); Harmony's "
                  "Counts in / Key / Scale moved onto the glass as menus so Sound and Mix are the same row in every "
                  "mode (Engine now reachable in Harmony too)", "Harmony and Pedal footers show 2.7 ms (Mono)",
                  "Measured again: all four boards × three themes, nothing over data, smallest text 11, knobs ≥ 40.4"],
         still=["PREGUNTA: en Octava la mitad de arriba queda vacía cuando «Una arriba» está a 0 % (se lee «Off» "
                "en gris). Recomiendo dejarlo así — el vacío dice la verdad — en vez de dibujar un salto fantasma."]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The owner approved A on 2026-12-20 and kept Octave's upper half empty at «One up» 0 %",
                  "The strips' small rings (Fine, Level, Balance; Octave's Two down, Pedal's Heel and Toe) r 19 → 23: "
                  "visible 40.4 → 48.4 px in Slate, Paper and Night (rim ≥ 1.4:1), so they read beside the 94-px hero; "
                  "the small row starts 6 px higher and its label sits 20 px over the ring (was 22) — the wells end 5 px "
                  "inside the strip",
                  "Measured: all four boards × three themes, nothing over data, smallest text 11, densest window "
                  "unchanged (21 against a median of 2.5, a strip's three cells: earned)"],
         still=["Nothing more known to change on the board; in code, Night's glow drawn with the kit's rings and "
                "diffed"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    save(option_a_harmony("slate"), UNIT, "A-harmony")
    save(option_a_octave("slate"), UNIT, "A-octave")
    save(option_a_pedal("slate"), UNIT, "A-pedal")
    use("slate")
    standard_sheets(UNIT, NAME_ES, "A", DIRS,
                    [("slate", (300, 44, 900, 420), "Slate: el salto de la voz 1"),
                     ("slate", (10, 340, 420, 646), "Slate: la franja de la voz 2"),
                     ("harmony", (560, 51, 1250, 470), "Armonía: dos saltos hacia arriba y los grados"),
                     ("night", (700, 300, 1250, 646), "Night: la voz 2 bajo el teclado")],
                    note="Misma ventana (1260 × 800) y marco real; el preset del dibujo es «Octaves both ways» "
                         "(de fábrica), para que suenen las dos voces. Los otros modos, en saltus-A-harmony.png, "
                         "saltus-A-octave.png y saltus-A-pedal.png.")


if __name__ == "__main__":
    main()
