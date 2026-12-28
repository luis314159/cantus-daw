"""Exemplar (multisample sampler, instrument, 1040 × 680) — round 51 faces, third batch (design only).

Its skin kept (kit/skin/instruments.rs EXEMPLAR): a grey-violet anodised case
(Material::Anodised), the zones and the waveform glowing violet on a phosphor screen
(Display::Phosphor — the first sampling workstations' green CRTs, in its own hue), the loop's
points in teal, value rings (KnobShape::Arc), pills (SwitchShape::Pill), mono values.

A «Estación» (pick): the key × velocity map is the hero, over a real keyboard — zones as lit
    violet plates with their names, the chosen one bright with its four edges and its root as
    handles, so range, velocity and root leave the knob grid; under it the chosen zone's sample
    (start, end, the teal loop and its fade) beside the seam magnified; at the right a calm
    inspector — Tune, Gain and Pan as rings, the rest as named rows in four groups (Range,
    Timing, Round robin, Trigger and fades); macros and the modulation sources at the foot.
B «Rack»: a 90s rack sampler — one wide backlit LCD (the map in pixels, the zone list), soft
    keys under it, a data wheel, the chosen zone's numbers as LCD pages.
"""
import math

from common3 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "exemplar"
NAME_ES = "Exemplar (sampler)"
DIRS = {"A": "«Estación»", "B": "«Rack»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

# The phosphor stays dark in every theme.
SCREEN, SCREEN_HI = "#0d0916", "#1a1228"
VIO, VIO_HI, VIO_DIM = "#a982ff", "#d9c6ff", "#6a4fb0"
TEAL = "#3fd6c4"
PH_INK, PH_DIM, GRID = "#ece3ff", "#b7a6dc", "#2c2142"
THEMES = {
    "slate": dict(GLOW=0, CASE="#2b2733", CASE_HI="#38333f", PLATE="#322d3b", PLATE_EDGE="#14111a",
                  LABEL="#ece6f5", DIM="#bcb2cc", INK="#f7f3ff", ACC="#b48cff", ACC_T="#c8a8ff",
                  WELL="#110e17", WELL_EDGE="#000000", DISC="#3e3849", RIM="#8a7fa0", TRACK="#4a4258",
                  KEY="#3b3546", KEY_INK="#ece6f5", KEY_ON="#b48cff", KEY_ON_INK="#160c2a", RULE="#4c445a",
                  SHADE=0.45, BEZEL="#0b0910"),
    "paper": dict(GLOW=0, CASE="#e2dee9", CASE_HI="#eeebf3", PLATE="#ece8f1", PLATE_EDGE="#aaa1b8",
                  LABEL="#2a2238", DIM="#5c5270", INK="#1a1428", ACC="#6c3fd1", ACC_T="#5a2fc0",
                  WELL="#fbfaff", WELL_EDGE="#a49bb3", DISC="#3b3448", RIM="#3b3448", TRACK="#cfc7dc",
                  KEY="#ddd7e6", KEY_INK="#2a2238", KEY_ON="#6c3fd1", KEY_ON_INK="#ffffff", RULE="#c3bad0",
                  SHADE=0.12, BEZEL="#5d566a"),
    "night": dict(GLOW=2.2, CASE="#15121b", CASE_HI="#1d1925", PLATE="#1b1722", PLATE_EDGE="#000000",
                  LABEL="#e2dbee", DIM="#b0a5c3", INK="#f3eefc", ACC="#b48cff", ACC_T="#c8a8ff",
                  WELL="#08060c", WELL_EDGE="#000000", DISC="#2c2735", RIM="#7c7192", TRACK="#3a3346",
                  KEY="#2a2533", KEY_INK="#e2dbee", KEY_ON="#b48cff", KEY_ON_INK="#160c2a", RULE="#3a3346",
                  SHADE=0.55, BEZEL="#050408"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The instrument on the boards (today's shot): an ensemble pad and nylon guitar zones and two
# bell layers; the chosen zone «Ensemble pad», #7: keys C0–B0, root C3, velocity 1–127,
# gain +5.5 dB, a 3-second sample looped from 1.00 to 2.97 s, the seam −27.5 dB.
NOTE = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
# (name, key lo, key hi (0 = C0), vel lo, vel hi)
ZONES = [("Ensemble pad", 0, 11, 1, 127), ("Nylon C2", 12, 27, 1, 127), ("Nylon C3", 28, 39, 1, 127),
         ("Nylon C4", 40, 51, 1, 127), ("Nylon C5", 52, 63, 1, 127), ("Nylon C6", 64, 71, 1, 127),
         ("Bell (hard)", 72, 96, 81, 127), ("Bell (soft)", 72, 96, 1, 80)]
# where each zone's sample was recorded (its root): the pad's lies outside its keys
ROOTS = [36, 24, 36, 48, 60, 72, 84, 84]
CHOSEN = 0
ROOT = 36  # C3


def nn(k):
    return f"{NOTE[k % 12]}{k // 12}"


# ------------------------------------------------------------------ parts
def anodised(s):
    """The case: grey-violet anodised aluminium, a fine horizontal grain."""
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))
    g = s.uid("an")
    lines = "".join(f'<line x1="0" y1="{y + 0.5}" x2="120" y2="{y + 0.5}" stroke="#ffffff" '
                    f'stroke-opacity="{0.03 + 0.03 * ((y * 7) % 3) / 2:.3f}" stroke-width="1"/>' for y in range(0, 6, 2))
    s.defs.append(f'<pattern id="{g}" width="120" height="6" patternUnits="userSpaceOnUse">{lines}</pattern>')
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=f"url(#{g})", op=1.0 if THEME != "paper" else 0.0)


def panel(s, x, y, w, h, r=6):
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.04)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.08)


def name(s, x, y, text, size=12, ink=None):
    """A section name: a violet tick and the word (the house title)."""
    s.rect(x, y - 10, 3, 12, 1.2, fill=ACC)
    s.text(x + 9, y, text, size, ink or LABEL, SANS, 600, track=0.06)


def screen(s, x, y, w, h, r=5):
    """The phosphor tube's window: a black bezel, the glass, a faint reflection."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=BEZEL)
    s.rect(x, y, w, h, r, fill=s.rad([(0, SCREEN_HI), (1, SCREEN)], cx=0.5, cy=0.4, r=0.8))
    sl = s.uid("sl")
    s.defs.append(f'<pattern id="{sl}" width="8" height="3" patternUnits="userSpaceOnUse">'
                  f'<rect width="8" height="1" fill="#ffffff" fill-opacity="0.035"/></pattern>')
    s.rect(x, y, w, h, r, fill=f"url(#{sl})")
    s.rect(x + 4, y + 2, w - 8, min(30, h * 0.18), r, fill=s.lin([(0, "#ffffff", 0.05), (1, "#ffffff", 0)]))


def ring(s, cx, cy, r, v, default=0.0):
    """A value ring (KnobShape::Arc): the track, the value in violet, a disc with a satin rim
    that stands off the plate, a dot for the pointer."""
    s.path(arc(cx, cy, r, ang(0), ang(1)), stroke=TRACK, sw=3.4, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3.4,
               extra=' stroke-linecap="round"')
    d = r - 5.5
    s.circle(cx, cy + 1, d, fill="#000", op=0.5, filt=s.shadow(1.5, 2, 0.5))
    s.circle(cx, cy, d, fill=s.lin([(0, mix(DISC, "#ffffff", 0.12)), (1, mix(DISC, "#000000", 0.22))]))
    s.circle(cx, cy, d - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, d * 0.62, fill=s.lin([(0, mix(DISC, "#ffffff", 0.08)), (1, mix(DISC, "#000000", 0.1))]))
    px, py = pt(cx, cy, d * 0.78, ang(v))
    s.circle(px, py, 2.3, fill="#ffffff" if THEME != "paper" else "#f3eefc")


def vwell(s, cx, y, w, value, unit, size=12.5, h=22, anchor="middle"):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw = tw(value, size, MONO, 500)
        uw = tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.5, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.5, value, size, INK, MONO, 500, "middle")


def pill(s, x, y, w, h, label, on, size=11.5):
    """A pill (SwitchShape::Pill): lit violet when on."""
    if on:
        s.rect(x, y, w, h, h / 2, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.14)), (1, KEY_ON)]), stroke=PLATE_EDGE,
               sw=0.8)
        s.text(x + w / 2, y + h / 2 + 4, label, size, KEY_ON_INK, SANS, 600, "middle")
    else:
        s.rect(x, y, w, h, h / 2, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.15))]),
               stroke=PLATE_EDGE, sw=0.8)
        s.text(x + w / 2, y + h / 2 + 4, label, size, KEY_INK, SANS, 500, "middle")


def pills(s, x, y, labels, chosen, h=24, pad=14, gap=4, size=11.5):
    for i, lab in enumerate(labels):
        w = tw(lab, size, SANS, 600) + 2 * pad
        pill(s, x, y, w, h, lab, i == chosen, size)
        x += w + gap
    return x


def menu(s, x, y, w, value, h=24):
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 9, y + h / 2 + 4.5, value, 12, INK, SANS, 500)
    cx, cy = x + w - 12, y + h / 2
    s.poly([(cx - 4, cy - 2), (cx, cy + 2.5), (cx + 4, cy - 2)], stroke=DIM, sw=1.5)


def row(s, x, y, w, label, value, unit="", size=11.5):
    """A named row: the label at the left, the value in a small well at the right."""
    s.text(x, y + 15, label, size, LABEL, SANS, 500)
    vw = max(56, tw(value, 12.5, MONO, 500) + (tw(unit, 11, SANS, 500) + 6 if unit else 0) + 16)
    vwell(s, x + w - vw / 2, y, vw, value, unit, h=22)


# ------------------------------------------------------------------ the map
def keyboard(s, x, y, w, h, n=97, lit=(), root=None):
    """A real keyboard under the map: white keys, black keys on top; keys of the chosen zone
    tinted, its root marked teal."""
    kw = w / n
    whites = [k for k in range(n) if NOTE[k % 12].find("#") < 0]
    # white keys: each white spans from its key to the next white
    for k in whites:
        nxt = next((j for j in whites if j > k), n)
        x0, x1 = x + k * kw, x + min(nxt, n) * kw
        f = "#f4f1fa" if k not in lit else "#d6c4ff"
        s.rect(x0 + 0.3, y, x1 - x0 - 0.6, h, 1, fill=f, stroke="#3b3448", sw=0.5)
    for k in range(n):
        if "#" in NOTE[k % 12]:
            f = "#1d1924" if k not in lit else "#6a4fb0"
            s.rect(x + k * kw + 0.2, y, kw * 1.05, h * 0.6, 1, fill=f)
    if root is not None:
        rx = x + (root + 0.5) * kw
        s.circle(rx, y + h - 5, 3.2, fill=TEAL)


def zmap(s, x, y, w, h, labels=True, handles=True):
    """The key × velocity map: zones as violet plates, the chosen one lit, its edges and its
    root as handles. Keys C0 … C8 across, velocity up."""
    gut, kb = 30, 26
    mx0, mx1 = x + gut, x + w - 8
    my0, my1 = y + 10, y + h - kb - 22
    n = 97
    kw = (mx1 - mx0) / n
    X = lambda k: mx0 + k * kw
    V = lambda v: my1 - (my1 - my0) * (v - 1) / 126
    screen(s, x, y, w, h - kb - 6)
    # the velocity axis and the octave lines
    for v in (32, 64, 96, 127):
        s.line(mx0, V(v), mx1, V(v), GRID, 1, dash="2 4")
        s.text(mx0 - 6, V(v) + 4, str(v), 11, PH_DIM, MONO, 500, "end")
    for o in range(0, 9):
        s.line(X(o * 12), my0, X(o * 12), my1, GRID, 1)
        s.text(X(o * 12) + (2 if o < 8 else -2), my1 + 15, f"C{o}", 11, PH_DIM, MONO, 500, "start" if o < 8 else "end")
    s.text(x + 8, my0 + 2, "VEL", 11, PH_DIM, SANS, 600, track=0.04) if False else None
    data_open(s)
    for i, (nm, lo, hi, vlo, vhi) in enumerate(ZONES):
        if i == CHOSEN:
            continue
        x0, x1, y0, y1 = X(lo), X(hi + 1), V(vhi), V(vlo)
        s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, y1 - y0 - 2, 2, fill=VIO, op=0.20)
        s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, y1 - y0 - 2, 2, fill="none", stroke=VIO, sw=1.2, op=0.75)
    nm, lo, hi, vlo, vhi = ZONES[CHOSEN]
    x0, x1, y0, y1 = X(lo), X(hi + 1), V(vhi), V(vlo)
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-50%" y="-50%" width="200%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW + 2}"/></filter>')
        s.raw(f'<rect x="{x0:.1f}" y="{y0:.1f}" width="{x1 - x0:.1f}" height="{y1 - y0:.1f}" fill="{VIO}" '
              f'opacity="0.5" filter="url(#{gid})"/>')
    s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, y1 - y0 - 2, 2, fill=s.lin([(0, VIO_HI, 0.55), (1, VIO, 0.40)]))
    s.rect(x0 + 1, y0 + 1, x1 - x0 - 2, y1 - y0 - 2, 2, fill="none", stroke=VIO_HI, sw=2)
    data_close(s)
    # each zone's root: a teal mark on its plate's foot (outside the keys it plays: stretched)
    for i, (nm_, lo_, hi_, vlo_, vhi_) in enumerate(ZONES):
        rk = ROOTS[i]
        if lo_ <= rk <= hi_ and vlo_ == 1:
            rx = X(rk + 0.5)
            s.poly([(rx - 4.5, V(vlo_) - 2), (rx, V(vlo_) - 9), (rx + 4.5, V(vlo_) - 2)], fill=TEAL, closed=True)
    if labels:
        for i, (nm_, lo_, hi_, vlo_, vhi_) in enumerate(ZONES):
            zx, zw = X(lo_) + 6, X(hi_ + 1) - X(lo_) - 10
            ink = "#ffffff" if i == CHOSEN else PH_INK
            words = [nm_] if tw(nm_, 11.5, SANS, 600) <= zw else nm_.split(" ", 1)
            for j, wd in enumerate(words):
                s.text(zx, V(vhi_) + 17 + j * 14, wd, 11.5, ink, SANS, 600)
    if handles:
        # the chosen zone's edges (keys and velocity) and its root, as handles
        midy = (y0 + y1) / 2
        # grips drawn on the edge they move (as Delay's and Phasis's handles sit on their curves)
        def grip(cx, cy, w_, h_):
            r_ = min(w_, h_) / 2
            s.path(f"M{cx - w_ / 2 + r_:.1f},{cy - h_ / 2:.1f} h{w_ - 2 * r_:.1f} a{r_},{r_} 0 0 1 {r_},{r_} "
                   f"v{h_ - 2 * r_:.1f} a{r_},{r_} 0 0 1 -{r_},{r_} h-{w_ - 2 * r_:.1f} a{r_},{r_} 0 0 1 -{r_},-{r_} "
                   f"v-{h_ - 2 * r_:.1f} a{r_},{r_} 0 0 1 {r_},-{r_} Z", fill="#ffffff", stroke=VIO, sw=1)
        for hx in (x0 + 1, x1 - 1):
            grip(hx, midy, 6, 28)
        grip((x0 + x1) / 2, y0 + 0.5, 28, 6)
    keyboard(s, mx0, y + h - kb, mx1 - mx0, kb, n, lit=range(lo, hi + 1), root=ROOT)
    return X, V, (x0, y0, x1, y1)


# ------------------------------------------------------------------ the sample and the seam
LOOP = (1.00, 2.97)
LEN = 3.0


def pad_wave(t):
    """The pad's amplitude: a slow swell with a beating shimmer (0 … 1)."""
    env = min(1.0, t / 0.55) * (0.62 + 0.2 * math.sin(2 * math.pi * 0.42 * t + 0.6))
    return env * (0.78 + 0.22 * math.sin(2 * math.pi * 3.1 * t))


def sample(s, x, y, w, h):
    """The chosen zone's sample: start and end, the teal loop and its fade, seconds below."""
    screen(s, x, y, w, h)
    ax0, ax1 = x + 12, x + w - 12
    top, bot = y + 28, y + h - 44
    mid = (top + bot) / 2
    T = lambda t: ax0 + (ax1 - ax0) * t / LEN
    for k in range(0, 7):
        s.line(T(k * 0.5), top, T(k * 0.5), bot, GRID, 1)
        lab = "0" if k == 0 else f"{k * 0.5:.1f} s"
        s.text(T(k * 0.5) + (3 if k == 0 else 0), bot + 35, lab, 11, PH_DIM, MONO, 500,
               "start" if k == 0 else ("end" if k == 6 else "middle"))
    s.line(ax0, mid, ax1, mid, GRID, 1)
    # the loop: a teal band between its points, its crossfade a ramp at the end
    l0, l1 = T(LOOP[0]), T(LOOP[1])
    s.rect(l0, top, l1 - l0, bot - top, fill=TEAL, op=0.07)
    data_open(s)
    up, dn = [], []
    n = int(ax1 - ax0)
    for i in range(n + 1):
        t = LEN * i / n
        a = pad_wave(t) * (bot - top) / 2 * 0.92
        jit = 0.82 + 0.18 * abs(math.sin(i * 1.7))
        up.append((ax0 + i, mid - a * jit))
        dn.append((ax0 + i, mid + a * jit))
    s.poly(up + dn[::-1], fill=VIO, op=0.55, closed=True)
    s.poly(up, stroke=VIO_HI, sw=1, op=0.9)
    s.poly(dn, stroke=VIO_HI, sw=1, op=0.9)
    data_close(s)
    # crossfade ramp before the loop end
    s.poly([(l1 - 46, bot), (l1, top), (l1, bot)], fill=TEAL, op=0.12)
    # the markers: S and E in violet at the ends, L and R in teal
    for mx, lab, col, at_top in ((T(0), "S", VIO_HI, True), (T(LEN), "E", VIO_HI, True), (l0, "L", TEAL, False),
                                 (l1, "R", TEAL, False)):
        s.line(mx, top - 4 if at_top else top, mx, bot + (0 if at_top else 4), col, 1.6)
        fx = mx if lab in ("S", "L") else mx - 16
        fy = top - 22 if at_top else bot + 2
        s.rect(fx, fy, 16, 16, 2, fill=col)
        s.text(fx + 8, fy + 12, lab, 11, "#120c1e", SANS, 600, "middle")
    return T


def seam(s, x, y, w, h):
    """The seam magnified: the last cycles before the loop end and the first after the loop
    start, joined at the middle, with the error."""
    screen(s, x, y, w, h)
    cx = x + w / 2
    top, bot = y + 34, y + h - 36
    mid = (top + bot) / 2
    s.line(cx, top - 6, cx, bot + 4, TEAL, 1.2, op=0.8)
    s.line(x + 10, mid, x + w - 10, mid, GRID, 1)
    s.text(x + 10, y + 20, "LOOP END", 11, PH_DIM, SANS, 600, track=0.06)
    s.text(x + w - 10, y + 20, "LOOP START", 11, PH_DIM, SANS, 600, "end", track=0.06)
    data_open(s)
    pts = []
    for i in range(0, int(w - 20) + 1):
        u = i / (w - 20)
        ph = (u - 0.5) * 2.4 * 2 * math.pi
        amp = (bot - top) / 2 * 0.8
        yv = mid - amp * math.sin(ph) * (1.0 if u < 0.5 else 0.93) + (3 if u >= 0.5 else 0)
        pts.append((x + 10 + i, yv))
    s.poly(pts[: len(pts) // 2 + 1], stroke=VIO_HI, sw=1.8)
    s.poly(pts[len(pts) // 2:], stroke=TEAL, sw=1.8)
    data_close(s)
    t = "SEAM  −27.5 dB"
    s.text(cx, y + h - 12, "seam", 11, PH_DIM, SANS, 600, "end", track=0.06) if False else None
    s.text(x + 10, y + h - 14, "JOIN", 11, PH_DIM, SANS, 600, track=0.06)
    s.text(x + w - 10, y + h - 14, "−27.5 dB", 12, PH_INK, MONO, 500, "end")


# ------------------------------------------------------------------ the inspector
def inspector(s, x, y, w, h):
    """The chosen zone's numbers: the head (‹ name › and Remove), three rings, then named rows
    in two columns (the map's handles already carry keys, velocity and root)."""
    panel(s, x, y, w, h)
    nm = ZONES[CHOSEN][0]
    s.text(x + 14, y + 26, "ZONE", 11.5, DIM, SANS, 600, track=0.12)
    hx = x + 14 + tw("ZONE", 11.5, SANS, 600, 0.12) + 10
    rb = tw("Remove", 11.5, SANS, 600) + 26
    hw = w - (hx - x) - 14 - rb - 8
    well(s, hx, y + 11, hw, 24, 3, ground=WELL, edge=WELL_EDGE)
    s.text(hx + 11, y + 28, "‹", 14, DIM, SANS, 600, "middle")
    s.text(hx + hw - 11, y + 28, "›", 14, DIM, SANS, 600, "middle")
    s.text(hx + hw / 2, y + 27.5, f"{nm} · #7", 12.5, INK, SANS, 600, "middle")
    pill(s, x + w - 14 - rb, y + 10, rb, 26, "Remove", False)
    for i, (lab, v, val, unit, dflt) in enumerate((("Tune", 0.5, "+0", "ct", 0.5),
                                                  ("Gain", (5.5 + 48) / 72, "+5.5", "dB", 48 / 72),
                                                  ("Pan", 0.5, "C", "", 0.5))):
        cx = x + 66 + i * (w - 132) / 2
        s.text(cx, y + 64, lab.upper(), 11.5, LABEL, SANS, 600, "middle", track=0.10)
        ring(s, cx, y + 100, 25, v, dflt)
        vwell(s, cx, y + 132, 74, val, unit)
    s.line(x + 14, y + 168, x + w - 14, y + 168, RULE, 1)
    cw = (w - 46) / 2
    lx, rx = x + 14, x + 32 + cw
    W_ = lambda v, u="": (v, u)
    cols = [
        (lx, [("Range", [("w", "Keys", [W_("C0"), W_("B0")], "–"), ("w", "Velocity", [W_("1"), W_("127")], "–"),
                         ("w", "Root", [W_("C3")], ""), ("w", "Key track", [W_("+100", "ct")], ""),
                         ("w", "Group", [W_("0")], "")]),
              ("Loop", [("menu", "Mode", "Continuous"), ("menu", "Direction", "Forward"),
                        ("w", "Fade", [W_("340", "ms")], "")]),
              ("Fades in · out", [("fade", "Velocity", "0", "0"), ("fade", "Keys", "0", "0"),
                                  ("menu", "Curve", "Linear")])]),
        (rx, [("Timing", [("w", "Delay", [W_("0.0", "ms")], ""), ("w", "Release fall", [W_("0", "dB/s")], ""),
                          ("lamp", "Follows level", "Follow", False), ("w", "Low-pass", [W_("Off")], "")]),
              ("Round robin", [("w", "Step", [W_("1"), W_("1")], "of"), ("w", "Random", [W_("0.00"), W_("1.00")], "–")]),
              ("Trigger", [("menu", "On", "Note on"), ("w", "Exclusive", [W_("0")], ""),
                           ("w", "Silenced by", [W_("0")], ""), ("lamp", "When silenced", "Soft", False),
                           ("w", "Keyswitch", [W_("—")], "")])]),
    ]
    for gx, groups in cols:
        gy = y + 192
        for title, rows in groups:
            engraved(s, gx, gy, cw, title)
            for j, r_ in enumerate(rows):
                field(s, gx, gy + 10 + j * 26, cw, r_)
            gy += 10 + len(rows) * 26 + 22


def engraved(s, x, y, w, title):
    """A group's name engraved in the plate, a printed rule to the column's end."""
    s.text(x, y, title.upper(), 11.5, ACC_T, SANS, 600, track=0.12)
    tx = x + tw(title.upper(), 11.5, SANS, 600, 0.12) + 8
    s.line(tx, y - 4, x + w, y - 4, RULE, 1)


def field(s, x, y, w, r_):
    """One row on the inspector's rhythm (26 px): the label at the left; at the right one or two
    recessed wells (value bright, unit dimmed), a menu, a lamp key, or a fade's ramp and wells."""
    kind, label = r_[0], r_[1]
    s.text(x, y + 15, label, 11.5, LABEL, SANS, 500)
    right = x + w
    if kind == "w":
        vals, sep = r_[2], r_[3]
        ws = [max(40, tw(v, 12.5, MONO, 500) + (tw(u, 11, SANS, 500) + 5 if u else 0) + 16) for v, u in vals]
        sw_ = tw(sep, 11.5, SANS, 500) + 10 if sep else 0
        xx = right - sum(ws) - sw_ * (len(vals) - 1)
        for i, ((v, u), ww) in enumerate(zip(vals, ws)):
            vwell(s, xx + ww / 2, y, ww, v, u)
            xx += ww
            if i < len(vals) - 1:
                s.text(xx + sw_ / 2, y + 15, sep, 11.5, DIM, SANS, 500, "middle")
                xx += sw_
    elif kind == "menu":
        mw = max(84, tw(r_[2], 12, SANS, 500) + 32)
        menu(s, right - mw, y, mw, r_[2], h=22)
    elif kind == "lamp":
        word, on = r_[2], r_[3]
        kw = tw(word, 11.5, SANS, 600) + 34
        kx = right - kw
        s.rect(kx, y, kw, 22, 11, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.15))]),
               stroke=PLATE_EDGE, sw=0.8)
        if on:
            s.circle(kx + 11, y + 11, 3.4, fill=ACC_T)
        else:
            s.circle(kx + 11, y + 11, 3.4, fill=mix(KEY, "#000000", 0.45), stroke="#000", sw=0.5)
        s.text(kx + 20, y + 15.5, word, 11.5, KEY_INK, SANS, 600)
    elif kind == "fade":
        fin, fout = r_[2], r_[3]
        for i, v in enumerate((fout, fin)):
            ww = 34
            vwell(s, right - ww / 2 - i * (ww + 4), y, ww, v, "")
        # the ramp: the level across the range, fading in and out (both 0: flat, no fade)
        dx1 = right - 2 * 34 - 4 - 6
        dx0 = dx1 - 30
        s.rect(dx0, y + 1, 30, 20, 2, fill=SCREEN)
        ramp = [(dx0 + 4, y + 18), (dx0 + 4, y + 5), (dx1 - 4, y + 5), (dx1 - 4, y + 18)]
        s.poly(ramp, fill=VIO, op=0.35, closed=True)
        s.poly(ramp, stroke=VIO_HI, sw=1.4)
        s.line(dx0 + 3, y + 18, dx1 - 3, y + 18, PH_DIM, 0.8, op=0.6)


# ------------------------------------------------------------------ the foot
SOURCES = [("ENV1", "#e8a040"), ("ENV2", "#e8a040"), ("LFO1", "#5aa8f0"), ("LFO2", "#5aa8f0"), ("VEL", "#5aa8f0"),
           ("RELVEL", "#5aa8f0"), ("KEY", "#5aa8f0"), ("RND", "#5aa8f0"), ("MW", "#6cc070"), ("AT", "#6cc070"),
           ("PB", "#6cc070"), ("EXPR", "#6cc070"), ("SUS", "#6cc070")]


def toolbar(s, y):
    """The body's first row: files, drum rows, round-robin order, quality — each a unit."""
    x = 14
    menu(s, x, y, 104, "Import")
    x += 110
    x = pills(s, x, y, ["Export SFZ…"], -1) + 14
    x = pills(s, x, y, ["Drum rows"], -1) + 22
    s.text(x, y + 16, "ROUND ROBIN", 11.5, DIM, SANS, 600, track=0.12)
    x += tw("ROUND ROBIN", 11.5, SANS, 600, 0.12) + 10
    x = pills(s, x, y, ["By note", "In order"], 1) + 22
    s.text(x, y + 16, "QUALITY", 11.5, DIM, SANS, 600, track=0.12)
    x += tw("QUALITY", 11.5, SANS, 600, 0.12) + 10
    pills(s, x, y, ["Draft", "Standard", "High", "Best"], 2, pad=11)


def foot(s, x, y, w, h):
    """Macros (each a ring with its name over it and its value beside), then the modulation
    sources as pills, coloured by family (envelopes, internal, played)."""
    mw = 232
    panel(s, x, y, mw, h)
    name(s, x + 14, y + 22, "Macros")
    for i, (lab, val) in enumerate((("Brightness", "0"), ("Vibrato", "0"))):
        cx = x + 38 + i * 112
        s.text(cx + 30, y + 44, lab.upper(), 11.5, LABEL, SANS, 600, "middle", track=0.06)
        ring(s, cx, y + 76, 25, 0.0)
        vwell(s, cx + 56, y + 66, 46, val, "%")
    mx = x + mw + 12
    panel(s, mx, y, w - mw - 12, h)
    name(s, mx + 14, y + 22, "Modulation sources")
    px, py = mx + 14, y + 36
    for lab, col in SOURCES:
        pw = tw(lab, 11, SANS, 600) + 22
        if px + pw > x + w - 10:
            px, py = mx + 14, py + 31
        s.rect(px, py, pw, 24, 12, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.15))]),
               stroke=PLATE_EDGE, sw=0.8)
        s.circle(px + 9.5, py + 12, 3.2, fill=col)
        s.text(px + 16, py + 16, lab, 11, KEY_INK, SANS, 600)
        px += pw + 4


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    anodised(s)
    toolbar(s, HEAD + 8)
    name(s, 20, 82, "Key × velocity")
    fw = tw("Fit", 11.5, SANS, 600) + 28
    pill(s, 626 - fw, 68, fw, 22, "Fit", False)
    s.text(626 - fw - 12, 82, "8 zones · 6.4 MiB", 11.5, DIM, SANS, 500, "end")
    lw_ = tw("8 zones · 6.4 MiB", 11.5, SANS, 500) + fw + 12
    rx = 626 - lw_ - 22 - tw("Root", 11.5, SANS, 500)
    s.poly([(rx - 4.5, 82), (rx, 75), (rx + 4.5, 82)], fill=TEAL, closed=True)
    s.text(rx + 9, 82, "Root", 11.5, LABEL, SANS, 500)
    zmap(s, 14, 92, 612, 250)
    name(s, 20, 364, "Ensemble pad")
    s.text(434, 364, "3.000 s · loop 1.00 – 2.97 s", 11.5, DIM, SANS, 500, "end")
    sample(s, 14, 374, 420, 152)
    name(s, 452, 364, "Seam")
    seam(s, 452, 374, 174, 152)
    inspector(s, 640, 68, 388, 578)
    foot(s, 14, 540, 612, 106)
    return s


def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("group name on plate", ACC_T, PLATE, "text"), ("label on case", LABEL, CASE, "text"),
        ("dim word on case", DIM, CASE, "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("pill word", KEY_INK, KEY, "text"),
        ("pill word, chosen", KEY_ON_INK, KEY_ON, "text"), ("ring arc on plate", ACC, PLATE, "ui"),
        ("ring rim on plate", RIM, PLATE, "ui"), ("ring track on plate", TRACK, PLATE, "decor"),
        ("screen word", PH_INK, SCREEN, "text"), ("screen axis", PH_DIM, SCREEN, "text"),
        ("zone name on its plate", PH_INK, mix(SCREEN, VIO, 0.22), "text"),
        ("chosen zone name", "#ffffff", mix(SCREEN, VIO_HI, 0.5), "text"),
        ("zone edge", VIO, SCREEN, "ui"), ("chosen zone edge", VIO_HI, SCREEN, "ui"),
        ("waveform", VIO_HI, SCREEN, "ui"), ("loop marker", TEAL, SCREEN, "ui"),
        ("marker letter", "#120c1e", TEAL, "text"), ("marker letter S/E", "#120c1e", VIO_HI, "text"),
        ("fade ramp", VIO_HI, SCREEN, "ui"), ("lamp key word", KEY_INK, KEY, "text"),
        ("separator word", DIM, PLATE, "text"),
        ("root on keyboard", TEAL, "#f4f1fa", "decor"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    """«Rack»: a 90s rack sampler — one wide LCD, soft keys under it, a data wheel."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    anodised(s)
    # rack ears
    for ex in (8, W - 38):
        s.rect(ex, 40, 30, 600, 4, fill=mix(CASE, "#ffffff", 0.06), stroke=PLATE_EDGE, sw=1)
        for ey in (70, 600):
            s.rect(ex + 8, ey, 14, 22, 7, fill="#0b0910")
    panel(s, 46, 40, 948, 600)
    s.text(70, 74, "EXEMPLAR", 20, LABEL, SANS, 600, track=0.3)
    s.text(70, 94, "MULTISAMPLE WORKSTATION", 11.5, DIM, SANS, 600, track=0.2)
    # the LCD
    lx, ly, lw, lh = 70, 112, 640, 300
    screen(s, lx, ly, lw, lh)
    s.text(lx + 14, ly + 26, "ZONE 07  ENSEMBLE PAD", 13, PH_INK, MONO, 500)
    s.text(lx + lw - 14, ly + 26, "EDIT  1/4", 13, PH_DIM, MONO, 500, "end")
    zmap(s, lx + 14, ly + 40, lw - 28, 200, labels=False, handles=False)
    for i, (k, v) in enumerate((("KEYS", "C0-B0"), ("VEL", "1-127"), ("ROOT", "C3"), ("TUNE", "+0"),
                                ("GAIN", "+5.5"), ("PAN", "C"))):
        s.text(lx + 14 + i * 104, ly + lh - 14, f"{k} {v}", 12, PH_INK, MONO, 500)
    # soft keys under it
    for i, k in enumerate(("ZONE", "SAMPLE", "LOOP", "AMP", "FILTER", "MOD")):
        kx = lx + i * 108
        s.rect(kx, ly + lh + 18, 96, 30, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.1)), (1, KEY)]),
               stroke=PLATE_EDGE, sw=1)
        s.text(kx + 48, ly + lh + 38, k, 11.5, KEY_INK, SANS, 600, "middle", track=0.08)
    # the data wheel
    wx, wy = 852, 250
    s.circle(wx, wy, 96, fill="#000", op=0.5, filt=s.shadow(3, 4, 0.6))
    s.circle(wx, wy, 96, fill=s.lin([(0, "#4a4456"), (1, "#16131c")]))
    for i in range(48):
        a = 2 * math.pi * i / 48
        s.line(*pt(wx, wy, 86, a), *pt(wx, wy, 95, a), "#000", 1.2, op=0.6)
    s.circle(wx, wy, 78, fill=s.rad([(0, "#5b5468"), (1, "#2a2533")], cx=0.4, cy=0.3))
    s.circle(*pt(wx, wy, 56, math.radians(-60)), 9, fill="#1b1722", stroke="#000", sw=1)
    s.text(wx, wy + 122, "DATA", 11.5, LABEL, SANS, 600, "middle", track=0.2)
    keyboard(s, 70, 520, 900, 90, 61, lit=range(0, 12), root=36)
    return s


TEXT = dict(
    hoy_es="Edición: una rejilla de 24 perillas pequeñas iguales para la zona (raíz, teclas, velocidades, "
           "afinación, ganancia, fundidos, round robin…), un mapa tecla × velocidad apretado, la muestra y la "
           "unión del bucle estrechas, y todo en letra pequeña; nada manda.",
    piel_es="Se conserva: caja de aluminio anodizado gris violeta, las zonas y la onda brillando en violeta en una "
            "pantalla de fósforo (los primeros samplers, en su propio tono), los puntos del bucle en turquesa, "
            "anillos de valor, pastillas, valores en mono.",
    A_es="El mapa tecla × velocidad es el protagonista, sobre un teclado de verdad: las zonas como placas violetas "
         "con su nombre, la elegida encendida con sus bordes (teclas y velocidad) como tiradores y su raíz marcada "
         "en el teclado — así rango, velocidad y raíz salen de la rejilla de perillas. Debajo, la muestra de la zona "
         "(inicio y final, el bucle turquesa y su fundido) junto a la unión ampliada con su error en dB. A la "
         "derecha, un inspector tranquilo: Afinación, Ganancia y Panorama como anillos y el resto en filas con "
         "nombre, en cinco grupos (Rango, Tiempo, Fundidos, Round robin, Disparo). Abajo, macros y fuentes de "
         "modulación por familia.",
    B_es="Un sampler de rack de los 90: una LCD ancha (el mapa en píxeles, las páginas de la zona), teclas de "
         "función bajo ella, una rueda de datos y un teclado.",
    why_es="A pone cada número donde se ve su efecto (el rango en el mapa, el bucle en la onda) y deja el resto "
           "en filas legibles; B tiene encanto pero esconde la zona en páginas y obliga a navegar.",
    fault_en="a dense grid of 24 equal small knobs for the zone, a cramped map, a narrow sample and seam, small "
             "type everywhere; nothing leads",
    A_en="«Station»: the key × velocity map the hero over a real keyboard — zones as lit violet plates, the chosen "
         "one's key and velocity edges as handles and its root marked on the keys; under it the zone's sample "
         "(S/E, the teal loop and its fade) beside the seam magnified with its error; a calm inspector — Tune, "
         "Gain, Pan as rings, the rest as named rows in five groups; macros and modulation sources at the foot",
    B_en="«Rack»: a 90s rack sampler — a wide LCD with the map in pixels and the zone as pages, soft keys, a data "
         "wheel, a keyboard",
    why_en="every number sits where its effect is seen and the rest reads as rows; B hides the zone in pages",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the map the hero with handles, the sample and seam under it, an inspector of rings "
                  "and named rows, macros and sources at the foot"],
         still=["the E flag lay on the R flag (loop end 2.97 s beside the end 3.0 s)",
                "the seam's reading collided with a loose word", "macros without values",
                "the sources wrapped to a third row out of their panel"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["S and E flags over the sample, L and R under it on the loop band: no flag on another; the axis "
                  "below them", "the seam's reading one unit: JOIN … −27.5 dB",
                  "Macros: each ring (39 px visible) with its name over it and its value beside it",
                  "Sources at 11 px in two rows inside their panel, coloured by family",
                  "Grips drawn on the zone edges they move, as Delay's and Phasis's handles sit on their curves "
                  "(measure2 had counted them as boxes over the edge)"],
         still=["P: the case reads as plain grey; the phosphor wants its CRT's lines",
                "Spanish: the toolbar ran 50 px past the window («Filas de batería», «Borrador … Máxima»)",
                "Spanish rows: «Seguimiento de tecla» and «Entrada por velocidad» need the short forms"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The phosphor windows carry faint scanlines (the workstations' CRTs) and the case a finer, "
                  "visible grain: the skin reads at 100 %",
                  "The toolbar without its loose «Files» word (Import and Export say it): Spanish now ends at "
                  "1 002 px of 1 040",
                  "Each zone's root a teal mark on its plate's foot (the pad's, outside its keys, on the keyboard): "
                  "how far each sample is stretched, at a glance; «▲ Root» in the map's head",
                  "The zone's loop settings (Mode, Direction, Fade) joined the inspector; fades as in · out pairs "
                  "— the columns now balance (10 rows | 11 rows)",
                  "Spanish rows measured: with the locale's short forms (Seguim., Ent. vel.) every row fits its "
                  "171-px column"],
         still=["to measure in three themes and judge at 200 %"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Measured (measure2) in Slate, Paper and Night: no word or box over data (12 837 data points; "
                  "the grips sit on the edges they move); smallest text 11 px; every ring's disc 39 px visible "
                  "(Tune, Gain, Pan, both macros; the value ring round it 50 px); densest 200 × 200: the tool "
                  "counts the keyboard's 99 keys as boxes (46 items); without them 26 items in the inspector's "
                  "rows against a median of 12 — the zone's exact numbers, the table the map's shapes pair with "
                  "(TX16Wx's way, today's behaviour), earned",
                  "Judged at 100 % and 200 % in the three themes beside Delay and Translatio: nothing touches, "
                  "the map leads, the sample and its seam read as one instrument"],
         still=["Nothing more known to change on the board; in code: the grips are the map's existing drags, "
                "the root marks need each zone's root from the model (already there), Spanish uses the locale's "
                "short forms in the inspector rows (Seguim., Ent. vel.), and Night's bloom is drawn with the "
                "kit's glow rings and diffed"]),
    dict(n=5, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["Review (the coordinator, 2026-12-20) — row 4's 10 withdrawn: against today's Edit view, SOFT "
                  "(silence softly) and FIT were missing; Follow was a printed Off; ranges (keys, velocity, "
                  "random, round robin) read as one printed span, not their two controls; the inspector read a "
                  "little like a form"],
         still=["every control of today's Edit view on the face", "two wells for each range",
                "engraved group names, one rhythm", "a picture where a group can be one"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Inventory checked against today's Edit view, all on A: Root, Low/High key, Low/High velocity, "
                  "Key track, Group, Delay, Tune, Gain, Pan; VF in/out, Key fade in/out, RT decay; Round robin and "
                  "its length, Random from/to, Exclusive, Silenced by, Keyswitch, Low-pass; the trigger menu "
                  "(Note on), Follow and Soft as lamp keys, Remove; Fit (new, in the map's head), Drum rows, "
                  "Export SFZ, Import, By note / In order, Draft … Best, and Play / Edit / Matrix in the shell; "
                  "plus the loop's Mode, Direction and Fade",
                  "Every range is two wells with its word between (C0 – B0, 1 – 127, 0.00 – 1.00, 1 of 1); menus "
                  "carry their chevron; every value a recessed well, its unit dimmed",
                  "Group names engraved in the accent with a printed rule to the column's end; one 26-px rhythm, "
                  "11 rows a column, 22 px between groups",
                  "Fades show a small ramp beside their in / out wells (the level across velocity, across keys; "
                  "flat at 0, no fade), the way the map pairs shape and number",
                  "Spanish measured: the tightest row, Velocidad with its ramp and two wells, 168 of 171 px",
                  "Measured in Slate, Paper and Night: covered none; smallest text 11 px; every ring's disc 39 px "
                  "visible; densest 200 × 200 without the keyboard's keys 35 items in the inspector against a "
                  "median of 13 (was 26): the zone's whole inventory, which the review asked to keep on the face "
                  "— earned"],
         still=["Nothing more known to change on the board; in code: Fit is today's FIT, Follow and Soft today's "
                "lamps (rt_follow, offmode), the grips the map's drags; Spanish uses the locale's short forms in two "
                "rows; Night's bloom drawn with the kit's glow rings and diffed"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (10, 64, 630, 350), "Slate: el mapa y sus tiradores"),
                     ("slate", (10, 352, 630, 650), "Slate: la muestra, la unión y la base"),
                     ("paper", (636, 64, 1032, 650), "Paper: el inspector de la zona"),
                     ("night", (10, 64, 630, 530), "Night: mapa y muestra")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
