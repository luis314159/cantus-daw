"""Lapsus (the time shaper, 1180 × 720) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side.rs LAPSUS, ADR 0129): a DJ mixer at midnight — a dark teal-petrol
body in matte rubberised paint, the time curve glowing amber on a vacuum-fluorescent screen
(Display::Vfd, dark in every theme), the level and the controls in ice blue, soft rubber knobs
(KnobShape::Soft), lamp keys (SwitchShape::Lamp), a painted stripe (Plate::Stripe), printed
rules, upper-case lettering and mono readouts.

A «La cinta» (pick): the banks are a pad deck down the left (36 drawn pads in six named rows,
    the bank switch over them, the keyboard with its two ranges under them). On the right one
    VFD reads top to bottom as the sound travels: the song as it comes, the slip — a line from
    every 32nd you hear to the moment of the song it is read from — and what you hear (the song
    re-read and faded, from the unit's own law), then the two curves you edit: the time lane
    (how far behind it reads, now at the top) and the level lane, with the playhead and the
    slip's speed through all of it. One deck under both: pattern, joins, notes, output.
B «Platos»: the time as a turntable seen from above — the platter turning slower as the tape
    stops, its lag drawn as an arc behind the reference mark — between the two banks as rows of
    big pads, the deck at the foot.

The state drawn is today's shot: time slot 4 «Tape stop ¼», volume slot 22 «Fade the last
beat», 1 bar at 120 BPM, the playhead at 0.85 of the bar (speed 0.60×, −0.08 beats), Hold,
Crossfade 2 ms, Smooth 1 ms, Time note C4, Volume note C1, Ahead 0 ms, Mix 100 %, Output
+3.1 dB. Curves follow cantus-core's banks (fx/lapsus_bank.rs) and the automation shapes.
"""
import math

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import MONO, SANS, mix, arc, ang, pt, well

UNIT = "lapsus"
NAME_ES = "Lapsus (formas de tiempo)"
DIRS = {"A": "«La cinta»", "B": "«Platos»"}
PICK = "A"
W, H = 1180, 720
TOP, BOT = 38, 696


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The VFD is dark in every theme.
VFD = "#05090b"
VFD_HI = "#0c1418"
VGRID = "#15232a"
VGRID_HI = "#24363f"
V_INK = "#e6f1f4"
V_DIM = "#9fb6be"
AMB = "#ffb347"          # the time: amber phosphor
AMB_HI = "#ffd59a"
ICEV = "#7cc4ff"         # the level on the screen: ice phosphor
ICEV_HI = "#c4e5ff"
SONG = "#6f8f97"         # the song as it comes, drawn plain
HEARD = "#d8e7ec"        # what you hear
KEY_LIT = "#2f7fd0"      # a lit white key: ice deep enough to stand 3:1 off the white keys

THEMES = {
    "slate": dict(GLOW=0, CASE=("#16292a", "#0f1e1f"), PLATE="#1e3432", EDGE="#071110", LABEL="#d6ece8", DIM="#a3c3bd",
                  INK="#effaf8", ICE="#73b1e8", AMBER="#faac38", WELL="#091413", WELL_EDGE="#000000", KEY="#28423f",
                  KEY_ON="#73b1e8", KEY_ON_INK="#06131f", BODY="#1b2928", RIM="#8fb2ac", SCALE="#91b2ac",
                  TRACK="#0e1c1b", RULE="#3d5c58", SHADE=0.42, STRIPE="#73b1e8", OFF=0.30),
    "paper": dict(GLOW=0, CASE=("#d3e9e5", "#bfdcd7"), PLATE="#e4f3f0", EDGE="#86aca5", LABEL="#123430", DIM="#3c605a",
                  INK="#0a211e", ICE="#11529c", AMBER="#ae6109", WELL="#f8fcfb", WELL_EDGE="#86aca5", KEY="#d2e8e4",
                  KEY_ON="#11529c", KEY_ON_INK="#ffffff", BODY="#f3f9f8", RIM="#4e736c", SCALE="#4a6c66",
                  TRACK="#bcd7d2", RULE="#9ec2bb", SHADE=0.12, STRIPE="#11529c", OFF=0.30),
    "night": dict(GLOW=2.2, CASE=("#0c1919", "#061010"), PLATE="#132524", EDGE="#020606", LABEL="#c9e1dd", DIM="#97b7b1",
                  INK="#eaf7f5", ICE="#6aa8e0", AMBER="#f2a233", WELL="#040b0b", WELL_EDGE="#000000", KEY="#1b302e",
                  KEY_ON="#6aa8e0", KEY_ON_INK="#05111c", BODY="#111c1b", RIM="#7f9f99", SCALE="#82a19b",
                  TRACK="#081312", RULE="#2e4845", SHADE=0.55, STRIPE="#5f9bd2", OFF=0.30),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law (cantus-core banks)
TAPE, S_T = 1.0 / 7.0, 0.15
CURVE, SCURVE, HOLD = 0, 1, 2


def P(x, y, t=0.0, s=CURVE):
    return (x, y, t, s)


def Hd(x, y):
    return (x, y, 0.0, HOLD)


def Sc(x, y):
    return (x, y, S_T, SCURVE)


def steps(n, f):
    return [Hd(k / n, f(k)) for k in range(n)]


def bits(b):
    return steps(len(b), lambda k: float(b[k]))


def _time_bank():
    sc = [Sc(0, 0), Sc(0.25, 0.25), Sc(0.5, 0), Sc(0.75, 0.25)]
    roll = [Hd(0, 0), Hd(0.375, 0.125), Hd(0.5, 0)] + [Hd(0.5 + k / 16, k / 16) for k in range(1, 4)] + [Hd(0.75, 0)] \
        + [Hd(0.75 + k / 32, k / 32) for k in range(1, 8)]
    return [
        [], [P(0, 0, TAPE), P(1, 0.5)], [P(0, 0), P(0.5, 0, TAPE), P(1, 0.25)],
        [P(0, 0), P(0.75, 0, TAPE), P(1, 0.125)], [P(0, 0, -TAPE), P(0.25, 0.125), P(1, 0.125)],
        [P(0, 0, -TAPE), P(0.25, 0.125), P(0.75, 0.125, TAPE), P(1, 0.25)],
        [P(0, 0), P(1, 0.5)], [P(0, 0), P(1, 0.5)], [P(0, 0), P(1, 0.5)], [P(0, 0), P(1, 0.75)],
        [P(0, 0, TAPE), P(1, 0.25)], [Sc(0, 0), Sc(0.5, 0.004)],
        [Hd(0, 0), Hd(0.75, 0.25)], [Hd(0, 0), Hd(0.5, 0.5)], steps(4, lambda k: k / 4), steps(8, lambda k: k / 8),
        roll, [Hd(0, 0), Hd(0.5, 0.25), Hd(0.75, 0.5)],
        [P(0, 0), P(0.5, 0), P(1, 1)], [P(0, 0), P(0.5, 0), P(1, 1)], [P(0, 0), P(0.75, 0), P(1, 0.5)],
        [P(0, 0), P(0.5, 0), P(1, 1)], [P(0, 0), P(0.875, 0, TAPE), P(1, 0.25)], [P(0, 0), P(0.75, 0, -0.1), P(1, 0.75)],
        sc, sc, [Sc(0, 0), P(0.125, 0.15), Sc(0.25, 0.275), Sc(0.375, 0.425), P(0.75, 0)],
        [Sc(k / 8, 0.02 if k % 2 else 0.0) for k in range(8)], [Sc(0, 0), Sc(0.5, 0.2)],
        [P(0, 0), Sc(0.75, 0), Sc(0.875, 0.1)],
        [Hd(0, 0), Hd(0.5, 0.5)], [Hd(0, 0), Hd(0.25, 0.25), Hd(0.5, 0), Hd(0.75, 0.25)],
        [Hd(k * 0.1875, k * 0.1875) for k in range(6)], steps(3, lambda k: k / 3), steps(8, lambda k: k / 8),
        steps(16, lambda k: k / 16),
    ]


def _vol_bank():
    return [
        [], [Hd(0, 1), Hd(0.5, 0)], [Hd(0, 0), Hd(0.5, 1)], bits([1, 0, 1, 0]), bits([1, 0] * 4),
        bits([1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 0]),
        bits([1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1]), bits([1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 1, 0, 1, 0]),
        bits([1, 1, 0, 1, 1, 0, 1, 0]), steps(6, lambda k: 1.0 if k % 2 == 0 else 0.0), bits([1, 0, 0, 1, 0, 0, 1, 0]),
        bits([1, 0, 1, 1]),
        [P(0, 0, -0.6), Hd(0.5, 1)], [P(0, 0, -0.6), Hd(0.5, 1)], [P(0, 0, -0.85), Hd(0.35, 1)],
        [P(0, 0.45, -0.5), Hd(0.6, 1)], [P(0, 0, -0.6), Hd(0.25, 1), P(0.5, 0, -0.6), Hd(0.75, 1)],
        [P(0, 0.15, 0.5), P(1, 1)],
        [P(0, 0, 0.3), P(1, 1)], [P(0, 1, -0.3), P(1, 0)], [Sc(0, 0), Sc(0.5, 1)], [P(0, 1), P(0.75, 1), P(1, 0)],
        [P(0, 1), P(0.5, 1), P(1, 0)], [P(0, 1), P(1, 0)],
        [Sc(0, 1), Sc(0.5, 0.2)], [Sc(0, 1), Sc(0.25, 0.2), Sc(0.5, 1), Sc(0.75, 0.2)],
        [Sc(0, 1), Sc(0.25, 0.3), Sc(0.5, 1), Sc(0.75, 0.3)], [P(0, 1), P(1, 0.1)], [P(0, 0.1), P(1, 1)],
        steps(16, lambda k: 0.88 ** k),
        [Hd(0, 1), Hd(0.75, 0)], bits([1, 0, 1, 0]), [Hd(0, 1), Hd(0.75, 0)], bits([1, 0, 0, 1, 1, 0, 1, 0]),
        bits([1, 0, 1, 0, 1, 1, 1, 0]), [Hd(0, 0)],
    ]


TIME_BANK, VOL_BANK = _time_bank(), _vol_bank()
T_SLOT, V_SLOT = 3, 21          # today's: «Tape stop ¼» and «Fade the last beat»
HEAD = 0.85                     # the playhead, as a share of the bar
T_KEY, V_KEY = 60, 24           # Time note C4, Volume note C1


def _shape(s, t, u):
    if s == HOLD:
        return 0.0
    p = 1 + 7 * abs(t)
    if s == SCURVE:
        return 0.5 * (2 * u) ** p if u < 0.5 else 1 - 0.5 * (2 - 2 * u) ** p
    if t > 0:
        return u ** p
    if t < 0:
        return 1 - (1 - u) ** p
    return u


def at(pts, x, empty=0.0):
    """The curve's value at x (0 … 1), wrapping from the last point to the first a cycle on."""
    if not pts:
        return empty
    pts = sorted(pts)
    n = len(pts)
    i = sum(1 for q in pts if q[0] <= x)
    if i == 0:
        a, b, x0, x1 = pts[-1], pts[0], pts[-1][0] - 1, pts[0][0]
    elif i == n:
        a, b, x0, x1 = pts[-1], pts[0], pts[-1][0], pts[0][0] + 1
    else:
        a, b, x0, x1 = pts[i - 1], pts[i], pts[i - 1][0], pts[i][0]
    u = 0.0 if x1 <= x0 else (x - x0) / (x1 - x0)
    if b is pts[0] and i in (0, n) and a[3] != HOLD and n == 1:
        return a[1]
    return a[1] + (b[1] - a[1]) * _shape(a[3], a[2], u)


def delay_at(x):
    return at(TIME_BANK[T_SLOT], x)


def level_at(x):
    return at(VOL_BANK[V_SLOT], x, 1.0)


def song(t):
    """The drum loop's envelope (kick on 1 and 3, snare on 2 and 4, hats on the eighths) at t in
    beats, 0 … 4, with a fixed grain so the strips read as a waveform."""
    b = t % 4
    e = 0.0
    for k in range(4):
        d = b - k
        if 0 <= d < 1:
            e = max(e, (0.95 if k % 2 == 0 else 0.8) * math.exp(-d * (5 if k % 2 == 0 else 7)))
    for k in range(8):
        d = b - k * 0.5
        if 0 <= d < 0.5:
            e = max(e, 0.38 * math.exp(-d * 18))
    return max(0.05, e)


def grain(t):
    return 0.72 + 0.28 * math.sin(t * 157.3) * math.sin(t * 61.7 + 1.3)


# ------------------------------------------------------------------ parts
def case(s):
    """Matte rubberised paint (Material::Matte): a soft vertical gradient, a faint grain."""
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))
    g = s.grain(mix(CASE[0], CASE[1], 0.5), "#ffffff" if THEME != "paper" else "#2e5a54", n=420, size=90, seed=17,
                rmax=0.5, op=0.10 if THEME != "paper" else 0.12)
    s.rect(0, TOP, W, BOT - TOP, fill=g, op=0.55)


def plate(s, x, y, w, h, r=6):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.04)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.08, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.08, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w, size=12):
    """Plate::Stripe: the ice stripe before the name, a printed rule to the card's end."""
    s.rect(x, y - 10, 3, 12, 1, fill=STRIPE)
    caps(s, x + 9, y, text, size, track=0.12)
    x0 = x + 9 + caps_w(text, size, 0.12) + 8
    if x0 < x + w - 6:
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def off_ink():
    """A disabled key's word: as dim as 4.5:1 on its key lets it be (the app's round-45 rule)."""
    from svgkit import contrast
    k = 0.0
    while k < 0.6 and contrast(mix(DIM, KEY, k + 0.02), KEY) >= 4.6:
        k += 0.02
    return mix(DIM, KEY, k)


def vwell(s, cx, y, w, value, unit, size=12, h=20):
    well(s, cx - w / 2, y, w, h, 2, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 2.5 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 2.5, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def soft(s, cx, cy, r, v, default=0.0, notch=True):
    """KnobShape::Soft: a matte rubber body with a satin rim, an ice dot for the pointer; the
    value's arc from the parameter's default on a dark track, the default's notch outside."""
    s.path(arc(cx, cy, r + 4, ang(0), ang(1)), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 4, ang(min(v, default)), ang(max(v, default))), stroke=ICE, sw=3,
               extra=' stroke-linecap="round"')
    if notch and 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 7, a), *pt(cx, cy, r + 10.5, a), INK, 1.8, cap="butt")
    light = THEME == "paper"
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5 if not light else 0.22, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.14 if not light else 0.6)), (0.7, BODY),
                                    (1, mix(BODY, "#000000", 0.28 if not light else 0.1))], cx=0.42, cy=0.32, r=0.78))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.5)
    s.circle(cx, cy, r * 0.72, fill=s.rad([(0, mix(BODY, "#ffffff", 0.10 if not light else 0.5)),
                                           (1, mix(BODY, "#000000", 0.10 if not light else 0.04))], cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.6, ang(v))
    s.circle(px, py, max(2.6, r * 0.11), fill=ICE)


def knob_cell(s, cx, top, lab, v, val, unit, r=20, ww=60, default=0.0):
    s.text(cx, top + 10, lab, 11.5, LABEL, SANS, 500, "middle")
    ky = top + 26 + r
    soft(s, cx, ky, r, v, default)
    vwell(s, cx, ky + r + 9, ww, val, unit)
    return ky


def lamp_keys(s, x, y, w, h, labels, chosen, size=11.5, gap=3, disabled=(), rows=1):
    """SwitchShape::Lamp: keys whose chosen one glows ice blue with dark words; a disabled key
    keeps its frame and dims its word."""
    cols = math.ceil(len(labels) / rows)
    kw, kh = (w - gap * (cols - 1)) / cols, (h - gap * (rows - 1)) / rows
    for i, lab in enumerate(labels):
        kx, ky = x + (i % cols) * (kw + gap), y + (i // cols) * (kh + gap)
        on = i in (chosen if isinstance(chosen, (set, tuple, list)) else (chosen,))
        if on:
            if GLOW:
                s.rect(kx - 2, ky - 2, kw + 4, kh + 4, 5, fill=KEY_ON, op=0.18)
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.18)), (1, KEY_ON)]))
            ink = KEY_ON_INK
        else:
            s.rect(kx, ky, kw, kh, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.07)), (1, mix(KEY, "#000000", 0.10))]),
                   stroke=EDGE, sw=0.8)
            ink = off_ink() if i in disabled else LABEL
        s.text(kx + kw / 2, ky + kh / 2 + size * 0.36, lab, size, ink, SANS, 600 if on else 500, "middle")


def vfd(s, x, y, w, h, r=5):
    """Display::Vfd: a black bezel, the screen's deep blue-black, a faint mesh and a sheen."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, "#020404"), (1, mix(PLATE, "#000000", 0.55))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, VFD_HI), (1, VFD)], cx=0.5, cy=0.35, r=0.9))
    s.rect(x, y, w, h * 0.35, r, fill=s.lin([(0, "#ffffff", 0.035), (1, "#ffffff", 0)]))


def bloom(s, pts, col, sw=1.6):
    if not GLOW:
        return
    for k, op in ((9, 0.08), (5, 0.15)):
        s.poly(pts, stroke=col, sw=sw + k, op=op)


NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def note_name(n):
    return f"{NOTE_NAMES[n % 12]}{n // 12 - 1}"


# ------------------------------------------------------------------ the banks
T_ROWS = ["Stop", "Speed", "Repeat", "Reverse", "Scratch", "Juggle"]
V_ROWS = ["Gate", "Rhythm", "Pump", "Fade", "Tremolo", "Cut"]


def pad(s, x, y, size, k, pts, lit, time=True):
    """One pad: a small screen with its curve (the time read downwards from now, the level
    upwards), its number in the corner; the playing one lit with an amber frame."""
    col, hi = (AMB, AMB_HI) if time else (ICEV, ICEV_HI)
    s.rect(x, y, size, size, 3, fill=VFD if not lit else mix(VFD, col, 0.12), stroke=col if lit else VGRID_HI,
           sw=1.6 if lit else 1)
    if lit and GLOW:
        s.rect(x - 2, y - 2, size + 4, size + 4, 4, fill="none", stroke=col, sw=3, op=0.25)
    s.text(x + 4, y + 12, str(k + 1), 11, hi if lit else V_DIM, MONO, 500)
    m, top, bot = 5, y + 16, y + size - 5
    xs = [x + m + (size - 2 * m) * i / 40 for i in range(41)]
    if time:
        ys = [top + (bot - top) * min(1.0, max(0.0, at(pts, i / 40))) for i in range(41)]
    else:
        ys = [bot - (bot - top) * min(1.0, max(0.0, at(pts, i / 40, 1.0))) for i in range(41)]
    s.poly(list(zip(xs, ys)), stroke=hi if lit else col, sw=1.4, op=1 if lit else 0.85)


def keyboard(s, x, y, w, h, lo=24, hi=95):
    """The keyboard that plays both banks, C1 … B6: the volume range ice, the time range amber,
    the two playing keys lit."""
    whites = [n for n in range(lo, hi + 1) if NOTE_NAMES[n % 12].find("#") < 0]
    kw = w / len(whites)
    play = {V_KEY + V_SLOT: KEY_LIT, T_KEY + T_SLOT: AMB}
    xs = {}
    for i, n in enumerate(whites):
        kx = x + i * kw
        xs[n] = kx
        c = play.get(n)
        s.rect(kx, y, kw - 0.8, h, 1.5, fill=c if c else "#e9eef0", stroke="#0b1213", sw=0.6)
    for n in range(lo, hi + 1):
        if "#" in NOTE_NAMES[n % 12]:
            kx = xs[n - 1] + kw * 0.66
            c = play.get(n)
            s.rect(kx, y, kw * 0.62, h * 0.62, 1, fill=c if c else "#111819")
    # the two ranges under it
    for (a, b, c, lab) in ((V_KEY, V_KEY + 35, ICE, f"Volume {note_name(V_KEY)}–{note_name(V_KEY + 35)}"),
                           (T_KEY, T_KEY + 35, AMBER, f"Time {note_name(T_KEY)}–{note_name(T_KEY + 35)}")):
        xa, xb = xs[a], xs[b] + kw
        s.rect(xa, y + h + 4, xb - xa - 1, 4, 1, fill=c)
        s.circle(xa + 5, y + h + 21, 3.5, fill=c)
        s.text(xa + 13, y + h + 25, lab, 11.5, LABEL, SANS, 500)


def banks(s, x, y, w, h):
    plate(s, x, y, w, h)
    title(s, x + 12, y + 22, "Banks", w - 24)
    # the bank shown: a switch that names what each bank plays
    lamp_keys(s, x + 12, y + 34, w - 24, 26, ["Time", "Volume"], 0, size=12)
    s.circle(x + 18, y + 76, 3.5, fill=AMBER)
    s.text(x + 26, y + 80, "4 Tape stop ¼", 11.5, LABEL, SANS, 500)
    s.circle(x + w / 2 + 6, y + 76, 3.5, fill=ICE)
    s.text(x + w / 2 + 14, y + 80, "22 Fade the last beat", 11.5, LABEL, SANS, 500)
    size, gap = 44, 4
    px0 = x + w - 12 - 6 * size - 5 * gap
    py0 = y + 92
    rg = 7                       # the rows breathe a little more than the columns
    for r in range(6):
        ry = py0 + r * (size + rg)
        caps(s, px0 - 8, ry + size / 2 + 4, T_ROWS[r], 11, DIM, "end", 0.06)
        for c in range(6):
            k = r * 6 + c
            pad(s, px0 + c * (size + gap), ry, size, k, TIME_BANK[k], k == T_SLOT)
    ky = py0 + 6 * (size + rg) + 6
    keyboard(s, x + 12, ky, w - 24, 58)


# ------------------------------------------------------------------ the screen
def strip(s, x0, x1, y0, y1, fn, col, n=640, op=1.0):
    """A waveform strip: the envelope fn(x in 0…1) mirrored about the middle, with its grain."""
    mid, half = (y0 + y1) / 2, (y1 - y0) / 2 - 2
    top, bot = [], []
    for i in range(n + 1):
        u = i / n
        e = fn(u)
        xx = x0 + (x1 - x0) * u
        top.append((xx, mid - half * e))
        bot.append((xx, mid + half * e))
    s.poly(top + bot[::-1], fill=col, op=0.35 * op, closed=True)
    s.poly(top, stroke=col, sw=1, op=0.9 * op)
    s.poly(bot, stroke=col, sw=1, op=0.9 * op)


def screen(s, x, y, w, h, big=True):
    """The VFD: the song as it comes, the slip, what you hear; the time lane and the level lane;
    the playhead through all of it. Every curve from the unit's law."""
    vfd(s, x, y, w, h)
    lx, x0, x1 = x + 12, x + 76, x + w - 14
    X = lambda u: x0 + (x1 - x0) * u
    # the head: what each bank plays
    s.circle(lx + 2, y + 19, 3.5, fill=AMB)
    s.text(lx + 10, y + 23, "TIME", 11, AMB, SANS, 600, track=0.08)
    s.text(lx + 48, y + 23, "4 Tape stop ¼ · 1 bar", 12, V_INK, SANS, 500)
    s.circle(x + w * 0.46, y + 19, 3.5, fill=ICEV)
    s.text(x + w * 0.46 + 8, y + 23, "LEVEL", 11, ICEV, SANS, 600, track=0.08)
    s.text(x + w * 0.46 + 54, y + 23, "22 Fade the last beat · 1 bar", 12, V_INK, SANS, 500)
    s.text(x1, y + 23, "120 BPM", 12, V_DIM, MONO, 500, "end")
    # the ruler and the beat lines
    ry = y + 42
    y_in0, y_in1 = y + 48, y + 110
    y_out0, y_out1 = y + 150, y + 212
    t0, t1 = y + 232, y + 334
    l0, l1 = y + 350, y + h - 16
    for k in range(17):
        xx = X(k / 16)
        beat = k % 4 == 0
        s.line(xx, y_in0, xx, l1, VGRID_HI if beat else VGRID, 1 if beat else 0.6)
        if beat and k < 16:
            s.text(xx + 4, ry, str(k // 4 + 1), 11.5, V_DIM, MONO, 500)
    # the slip on the ruler: from where the song is to where it is read from
    d = delay_at(HEAD)
    s.rect(X(HEAD - d), ry + 2, X(HEAD) - X(HEAD - d), 3, 1, fill=AMB)
    # the row names
    for yy, lab in ((y_in0 + 30, "IN"), (y_out0 + 30, "OUT"), (t0 + 10, "NOW"), (t1, "1 BAR"), (l0 + 10, "100%"),
                    (l1, "0%")):
        s.text(lx, yy, lab, 11, V_DIM, SANS, 600, track=0.06)
    s.text(lx, (y_in1 + y_out0) / 2 + 4, "SLIP", 11, AMB, SANS, 600, track=0.06)
    data_open(s)
    # the song as it comes: one bar of the drum loop
    strip(s, x0, x1, y_in0, y_in1, lambda u: song(4 * u) * grain(4 * u), SONG)
    # what you hear: the song read d behind, at its level
    strip(s, x0, x1, y_out0, y_out1, lambda u: song(4 * (u - delay_at(u))) * grain(4 * (u - delay_at(u))) * level_at(u),
          HEARD)
    # the slip: from every 32nd you hear up to where in the song it is read from
    # the two words of the slip, and the room their joins leave them
    ym = (y_in1 + y_out0) / 2
    w_as = tw("Read as it comes", 11.5, SANS, 500)
    w_late = tw("Read late: the tape slows", 11.5, SANS, 500)
    gaps = [(X(0) + 8 - 4, X(0) + 8 + w_as + 4), (X(0.75) - 12 - w_late - 4, X(0.75) - 12 + 4)]
    for k in range(33):
        u = k / 32
        src = u - delay_at(min(u, 1.0))
        lv_ = level_at(min(u, 0.9999))
        if delay_at(min(u, 1.0)) > 1e-4:     # read late: a line from where it is read to where it sounds
            s.line(X(src), y_in1 + 2, X(u), y_out0 - 2, AMB, 1.3, op=0.35 + 0.65 * lv_)
        else:                                # read as it comes: the same join, straight and dimmer
            xx = X(u)
            if any(a <= xx <= b for a, b in gaps):   # parted round the word it passes
                s.line(xx, y_in1 + 2, xx, ym - 11, AMB, 1.1, op=0.5)
                s.line(xx, ym + 7, xx, y_out0 - 2, AMB, 1.1, op=0.5)
            else:
                s.line(xx, y_in1 + 2, xx, y_out0 - 2, AMB, 1.1, op=0.5)
    # the time lane: how far behind it reads, now at the top, a cycle at the bottom
    TY = lambda v: t0 + (t1 - t0) * v
    s.poly([(X(0), t0), (X(1), t1), (X(0), t1)], fill="#ffffff", op=0.035, closed=True)
    data_close(s)                    # a grid, not data
    for q in (1, 2, 3):              # how far behind, beat by beat: the room you draw in
        s.line(X(0), TY(q / 4), X(1), TY(q / 4), VGRID_HI, 0.8, dash="2 5")
    data_open(s)
    s.line(X(0), t0, X(1), t1, VGRID_HI, 1, dash="4 4")
    pts = [(X(i / 400), TY(delay_at(i / 400))) for i in range(401)]
    s.poly([(X(0), t0)] + pts + [(X(1), t0)], fill=AMB, op=0.12, closed=True)
    bloom(s, pts, AMB)
    s.poly(pts, stroke=AMB, sw=1.8)
    # the level lane
    LY = lambda v: l1 - (l1 - l0) * v
    lpts = [(X(i / 400), LY(level_at(min(i / 400, 0.9999)))) for i in range(401)]
    s.poly(lpts + [(X(1), l1), (X(0), l1)], fill=ICEV, op=0.14, closed=True)
    bloom(s, lpts, ICEV)
    s.poly(lpts, stroke=ICEV, sw=1.8)
    # the curves' points: hollow handles, drawn on the curves they move (part of the curve)
    for (px, py) in ((0, 0), (0.75, 0), (1, 0.125)):
        s.rect(X(px) - 4, TY(py) - 4, 8, 8, 1, fill=VFD, stroke=AMB_HI, sw=1.4)
    for (px, py) in ((0, 1), (0.75, 1), (1, 0)):
        s.circle(X(px), LY(py), 4.2, fill=VFD, stroke=ICEV_HI, sw=1.4)
    data_close(s)
    # the playhead through everything, its dots on the curves
    hx = X(HEAD)
    s.line(hx, y_in0 - 2, hx, l1, V_INK, 1, op=0.85)
    s.poly([(hx - 5, ry - 9), (hx + 5, ry - 9), (hx, ry - 2)], fill=AMB, closed=True)
    s.circle(hx, TY(delay_at(HEAD)), 5, fill="none", stroke=AMB_HI, sw=1.6)
    s.circle(hx, LY(level_at(HEAD)), 5, fill="none", stroke=ICEV_HI, sw=1.6)
    # the slip's speed, in the silence under the curve
    vw = tw("0.60×  −0.08 beats", 12, MONO, 500)
    s.text(hx - 10, t0 + 44, "0.60×  −0.08 beats", 12, AMB_HI, MONO, 500, "end")
    s.text(hx - 18 - vw, t0 + 44, "SPEED", 11, V_DIM, SANS, 600, "end", track=0.06)
    s.text(X(0) + 8, t1 - 10, "Before the cycle: silence", 11, V_DIM, SANS, 500)
    s.text(X(0) + 8, (y_in1 + y_out0) / 2 + 4, "Read as it comes", 11.5, V_DIM, SANS, 500)
    s.text(X(0.75) - 12, (y_in1 + y_out0) / 2 + 4, "Read late: the tape slows", 11.5, AMB_HI, SANS, 500, "end")
    s.text(hx + 10, LY(level_at(HEAD)) + 4, "60 %", 12, ICEV_HI, MONO, 500)


# ------------------------------------------------------------------ the deck
def deck(s, y, h):
    # Pattern: the shown pattern's length, the pencil, its grid, copy and paste
    x, w = 12, 392
    plate(s, x, y, w, h)
    title(s, x + 12, y + 22, "Pattern", w - 24)
    caps(s, x + 14, y + 44, "Length in bars", 11, DIM)
    lamp_keys(s, x + 12, y + 50, 186, 24, ["¼", "½", "1", "2", "4"], 2, size=12)
    caps(s, x + 210, y + 44, "Draw", 11, DIM)
    lamp_keys(s, x + 208, y + 50, 172, 24, ["Points", "Pencil"], 0)
    caps(s, x + 14, y + 92, "Grid", 11, DIM)
    lamp_keys(s, x + 12, y + 98, 186, 24, ["1/4", "1/8", "1/16", "1/32"], 2)
    caps(s, x + 210, y + 92, "Edit", 11, DIM)
    lamp_keys(s, x + 208, y + 98, 172, 24, ["Copy", "Paste"], -1, disabled=(1,))
    # Joins
    x, w = 414, 190
    plate(s, x, y, w, h)
    title(s, x + 12, y + 22, "Joins", w - 24)
    knob_cell(s, x + 52, y + 30, "Crossfade", 0.10, "2.0", "ms", default=0.10)
    knob_cell(s, x + 140, y + 30, "Smooth", 0.05, "1.0", "ms", default=0.05)
    # Notes
    x, w = 614, 310
    plate(s, x, y, w, h)
    title(s, x + 12, y + 22, "Notes", w - 24)
    caps(s, x + 14, y + 44, "Each note", 11, DIM)
    lamp_keys(s, x + 12, y + 50, 136, 24, ["Off", "Switch", "Hold"], 2)
    lamp_keys(s, x + 12, y + 98, 136, 24, ["Restart on note"], -1)
    knob_cell(s, x + 190, y + 30, "Time note", 60 / 92, "C4", "", ww=48, default=60 / 92)
    knob_cell(s, x + 268, y + 30, "Volume note", 24 / 92, "C1", "", ww=48, default=24 / 92)
    # Output
    x, w = 934, 234
    plate(s, x, y, w, h)
    title(s, x + 12, y + 22, "Output", w - 24)
    knob_cell(s, x + 44, y + 30, "Ahead", 0.0, "0.0", "ms", ww=56)
    knob_cell(s, x + 117, y + 30, "Mix", 1.0, "100", "%", ww=56, default=1.0)
    knob_cell(s, x + 190, y + 30, "Output", (3.1 + 24) / 48, "+3.1", "dB", ww=56, default=0.5)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[0], theme)
    case(s)
    banks(s, 12, 46, 392, 510)
    plate(s, 414, 46, 754, 510)
    title(s, 426, 68, "Time and level", 730)
    screen(s, 426, 80, 730, 466)
    deck(s, 566, 124)
    return s


# ------------------------------------------------------------------ B «Platos»
def option_b():
    """The time as a turntable from above: the platter slows as the tape stops, its lag behind
    the reference mark an arc; the two banks as rows of big pads; the deck at the foot."""
    use("slate")
    s = frame(UNIT, CASE[0])
    case(s)
    plate(s, 12, 46, 430, 510)
    title(s, 24, 68, "The platter", 406)
    vfd(s, 24, 80, 406, 466)
    cx, cy, R = 227, 300, 170
    s.circle(cx, cy, R + 6, fill="#0b0f12", stroke=VGRID_HI, sw=1.5)
    for k in range(1, 9):
        s.circle(cx, cy, R * k / 9, fill="none", stroke=VGRID, sw=0.8)
    lag = delay_at(HEAD) * 360
    s.path(arc(cx, cy, R - 10, math.radians(-90 - lag * 4), math.radians(-90)), stroke=AMB, sw=6)
    s.line(cx, cy - R - 8, cx, cy - R + 14, V_INK, 2)
    a = math.radians(-90 - lag * 4)
    s.line(cx, cy, *pt(cx, cy, R - 4, a), AMB, 2.4)
    s.circle(cx, cy, 14, fill="#1a2126", stroke=V_DIM, sw=1)
    s.text(cx, cy + R + 34, "0.60×  −0.08 beats", 14, AMB_HI, MONO, 500, "middle")
    s.text(40, 104, "4 Tape stop ¼", 12, AMB, SANS, 600)
    s.text(410, 104, "22 Fade the last beat", 12, ICEV, SANS, 600, "end")
    plate(s, 452, 46, 716, 510)
    title(s, 464, 68, "Banks", 692)
    for b, (bank, slot, col_time) in enumerate(((TIME_BANK, T_SLOT, True), (VOL_BANK, V_SLOT, False))):
        caps(s, 466, 96 + b * 230, "Time" if b == 0 else "Volume", 11.5, DIM)
        for k in range(36):
            r_, c_ = divmod(k, 12)
            pad(s, 466 + c_ * 57, 104 + b * 230 + r_ * 57, 53, k, bank[k], k == slot, col_time)
    deck(s, 566, 124)
    return s


def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("caption on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit key word", KEY_ON_INK, KEY_ON, "text"), ("key word", LABEL, KEY, "text"),
        ("disabled key word (Paste)", off_ink(), KEY, "text"),
        ("screen words", V_INK, VFD, "text"), ("screen captions", V_DIM, VFD, "text"),
        ("time words", AMB, VFD, "text"), ("time readout", AMB_HI, VFD, "text"),
        ("level words", ICEV, VFD, "text"), ("level readout", ICEV_HI, VFD, "text"),
        ("pad number", V_DIM, VFD, "text"),
        ("time curve", AMB, VFD, "ui"), ("level curve", ICEV, VFD, "ui"), ("the song", SONG, VFD, "ui"),
        ("what you hear", HEARD, VFD, "ui"), ("playhead", V_INK, VFD, "ui"),
        ("value arc on plate", ICE, PLATE, "ui"), ("knob rim on plate", RIM, PLATE, "ui"),
        ("default notch on plate", INK, PLATE, "ui"), ("lit key on plate", KEY_ON, PLATE, "ui"),
        ("stripe", STRIPE, PLATE, "ui"), ("lit white key", KEY_LIT, "#e9eef0", "ui"),
        ("lit black key", AMB, "#111819", "ui"), ("range bar, volume", ICE, PLATE, "ui"),
        ("range bar, time", AMBER, PLATE, "ui"), ("knob dot on body", ICE, BODY, "ui"),
        ("straight join (read as it comes)", mix(VFD, AMB, 0.5), VFD, "ui"),
        ("grid, the lane's beats behind", VGRID_HI, VFD, "decor"), ("key on plate", KEY, PLATE, "decor"),
    ]


TEXT = dict(
    hoy_es="Una línea de tiempo correcta y un banco de 36 pads, pero la ventana es genérica: la línea de tiempo enseña "
           "las curvas y no lo que le pasa al sonido, los pads son pequeños y el resto son tarjetas con perillas chicas.",
    piel_es="Se conserva: una mesa de DJ a medianoche — cuerpo azul petróleo en pintura mate de goma, la curva del "
            "tiempo en ámbar sobre una pantalla fluorescente (oscura en todos los temas), el nivel y los controles en "
            "azul hielo, perillas de goma blanda, teclas con piloto, una franja pintada y reglas impresas.",
    A_es="«La cinta»: a la izquierda, los bancos como una mesa de pads — los 36 dibujados en seis filas con nombre, el "
         "interruptor del banco encima y el teclado con sus dos rangos debajo. A la derecha una sola pantalla que se lee "
         "de arriba abajo como viaja el sonido: la canción tal como llega, el desliz (una línea desde cada fusa que "
         "oyes hasta el momento de la canción del que se lee) y lo que oyes (la canción releída y apagada, calculada "
         "con la ley de la unidad); debajo, las dos curvas que editas: el tiempo (cuánto va detrás, «ahora» arriba) y "
         "el nivel, con el cabezal y la velocidad del desliz a través de todo. Una sola placa abajo: patrón, uniones, "
         "notas y salida.",
    B_es="«Platos»: el tiempo como un tocadiscos visto desde arriba — el plato gira más lento cuando la cinta se "
         "para, su retraso dibujado como un arco detrás de la marca — junto a los dos bancos en filas de pads grandes, "
         "con la placa abajo.",
    why_es="A enseña lo que Lapsus le hace al sonido (de dónde se lee cada instante y cómo suena) y deja las curvas a "
           "mano; B es vistosa pero el plato dice menos que el desliz y no deja editar.",
    fault_en="a sound timeline and a bank of 36 pads, but a generic window: the timeline shows the curves, not what "
             "happens to the sound; small pads; the rest cards of small knobs",
    A_en="«The tape»: the banks as a pad deck down the left (the 36 drawn in six named rows, the bank switch over "
         "them, the keyboard with its two ranges under them); on the right one VFD read top to bottom as the sound "
         "travels — the song as it comes, the slip (a line from every 32nd you hear to the moment of the song it is "
         "read from), what you hear (re-read and faded, from the unit's law) — over the two curves you edit, time "
         "(how far behind, now at the top) and level, the playhead and the slip's speed through all of it; one deck "
         "under both: pattern, joins, notes, output",
    B_en="«Decks»: the time as a turntable from above, the platter slowing as the tape stops, its lag an arc behind "
         "the mark, beside both banks as rows of big pads; the deck at the foot",
    why_en="A shows what Lapsus does to the sound (where each moment is read from, and how it sounds) and keeps the "
           "curves at hand; B's platter says less than the slip and edits nothing",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the pad deck of drawn banks down the left; on the right the VFD with the song (IN), "
                  "the slip and what you hear (OUT) over the time and level lanes; one deck under both"],
         still=["measure2: the curves' square handles counted as boxes over data; the soft knobs not found (two "
                "circles only)", "the slip's readout ran off the screen", "«First notes» collided with «Time»",
                "the time lane 130 px tall with its curve in the top 16 px"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the handles drawn as part of the curves they move (measure2 had counted them as boxes)",
                  "the soft knobs with their cap: 40 px visible", "the speed readout inside the screen, left of the "
                  "playhead, in the reading area above the diagonal", "the notes' knobs named «Time note» and «Volume "
                  "note» (today's labels) instead of a caption over «Time» / «Volume»",
                  "the time lane 128 → 102 px, the strips 52 → 62 px each",
                  "the slip explained: «Read as it comes» where nothing slips (ticks at the edges, no grey lines) and "
                  "«Read late: the tape slows» over the fan"],
         still=["compare with today mark by mark", "Spanish not yet measured"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Compared with today's 200 % shot control by control: the banks' switch, the two playing names, "
                  "the 36 pads with the playing one lit, the six row names, the keyboard with its two ranges and "
                  "the two playing keys (A2 = volume note C1 + 21, D#4 = time note C4 + 3); TIME and LEVEL with "
                  "their names and lengths, 120 BPM, the ruler, NOW / 1 BAR, «Before the cycle: silence», the "
                  "playhead's marker and its dots, the speed and the beats, 100 % / 0 %; Length ¼ … 4 (1), Points / "
                  "Pencil, Grid 1/4 … 1/32 (1/16), Copy, Paste dimmed; Crossfade, Smooth; Off / Switch / Hold "
                  "(Hold), Restart on note (off), Time note C4, Volume note C1; Ahead, Mix, Output — all on A",
                  "arcs from each default (only Output moves, +3.1 dB from 0); the default notch on Crossfade (2 ms), "
                  "Smooth (1 ms), Time note (C4), Volume note (C1) and Output (0 dB), none on Ahead and Mix (their "
                  "defaults are ends); turns from cantus-core (Crossfade 0.10, Smooth 0.05, Time note 0.65, Volume "
                  "note 0.26, Output 0.565)",
                  "the volume bank's lit pad in ice, not amber (B)",
                  "Spanish measured: the row names' column 76 px (pads 46 → 44) so «Malabares» (70) and «Velocidad» "
                  "(67) fit; the lane labels' column 64 px for «1 compás» (59); the level head «22 Apaga el último "
                  "tiempo · 1 compás» (204 px) ends before «120 BPM»; «Nota volumen» (72) and «Nota tiempo» (64) "
                  "78 px apart; «Reinicio con nota» (89) in its 136-px key"],
         still=["review the board once more"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["My review: the lit white key (A2) was ice on white at 1.7:1 — now a deeper ice (#2f7fd0), 3.6:1 "
                  "off the white keys; the banks card had 40 empty px at its foot — the pad rows breathe (7 px) and "
                  "the keyboard is 58 px tall",
                  "the disabled Paste's word held at 4.5:1 on its key (the app's round-45 rule; it read 2.9:1 on "
                  "Paper)",
                  "Measured in Slate, Paper and Night: covered none; smallest text 11 px; the seven knobs 40.1 px "
                  "visible; densest 200 × 200 the keyboard (33 items against a median of 8: its keys count as "
                  "boxes) — the control itself, earned; every contrast pair in pairs() at its bar (text ≥ 4.69:1, "
                  "marks ≥ 3.54:1)"],
         still=["for code: «IN», «OUT», «SLIP», «Read as it comes», «Read late: the tape slows» and the level's "
                "percentage are new strings; the IN strip is the cycle's input the unit already keeps, OUT is it read "
                "through the curves; Night's bloom with the kit's glow rings",
                "differs from today on purpose: the banks moved to the left as a pad deck; the cycle's input is the "
                "IN strip instead of a hatch inside the time lane; the time lane is shorter (the strips took its "
                "height); the knobs' labels say «Time note» / «Volume note» without the «First notes» caption"]),
    dict(n=5, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — row 4's 10 withdrawn: in the SLIP lane «Read as it comes» "
                  "sat over an almost empty band (only faint ticks at its edges), so the bend at the tape stop had "
                  "nothing straight to read against; the NOW lane's dark room above the diagonal read as empty, not "
                  "as space to draw in"],
         still=["draw the straight joins as the same mark as the slanted ones", "give the editing room a faint cue"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["SLIP: every 32nd of the first three bars and a quarter is joined straight down, in the same amber "
                  "as the slanted joins and dimmer (50 %: 3.4:1 on the screen), so the eye sees straight lines turn "
                  "into a fan at the tape stop; the joins part round the two words they pass (measure2: none over "
                  "a word)",
                  "NOW lane: a faint dashed line at one, two and three beats behind (a grid, outside the data), so "
                  "the room above the diagonal reads as depth you draw in — it is where a reverse or a repeat goes",
                  "Measured in Slate, Paper and Night and viewed in full: covered none; smallest text 11 px; the "
                  "seven knobs 40.1 px visible; densest 200 × 200 the keyboard (33 against a median of 8, earned); "
                  "every contrast pair at its bar"],
         still=["for code: «IN», «OUT», «SLIP», «Read as it comes», «Read late: the tape slows» and the level's "
                "percentage are new strings; the IN strip is the cycle's input the unit already keeps, OUT is it read "
                "through the curves; Night's bloom with the kit's glow rings",
                "differs from today on purpose: the banks moved to the left as a pad deck; the cycle's input is the "
                "IN strip instead of a hatch inside the time lane; the time lane is shorter (the strips took its "
                "height); the knobs' labels say «Time note» / «Volume note» without the «First notes» caption"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (414, 70, 1170, 330), "Slate: la canción, el desliz y lo que oyes"),
                     ("slate", (0, 40, 410, 560), "Slate: los bancos"),
                     ("paper", (414, 290, 1170, 560), "Paper: tiempo y nivel"),
                     ("night", (400, 560, 1180, 700), "Night: notas y salida")],
                    note="Misma ventana (1180 × 720) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
