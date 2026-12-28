"""Cedo (the ducker, 1340 × 900) — round 51 faces, seventh batch (design only).

Its skin kept (kit/skin/side_fxb.rs CEDO, «Workshop»): a machine tool's hammered grey-green
enamel bed (the same in every theme, as today: the engine's object), the beam engine in
painted iron with brass bearings and tan leather; the ducking shape a cyan trace on a dark
phosphor glass in a riveted frame, the cycle's starts (the key's hits) the yellow second
voice; arc knobs (KnobShape::Arc), rocker switches, a stripe plate, spaced capitals, screws.

A «Registrador» (pick): the engine keeps its stand at the left, as tall as the glass beside
    it, and now reads true — the cam's profile is the drawn shape at the phase now, the beam's
    lift the amount ducked, the bellows squeezed by it, the gauge's index on today's 0 / 3 / 6
    / 9 dB marks; the one-cycle shape on the glass to its right with its handles and the
    playhead; the last four seconds on a full-width recorder strip under both, at twice
    today's length per second; one deck with Cycle and Depth the two heroes.
B «Reloj»: the cycle as a clock — one turn of the dial a cycle, the duck as the dial's
    inward dip, the hand the playhead; the engine small beside it.

The state drawn is today's shot (preset «Classic pump»): Tempo, 1/4 at 120 BPM (500 ms),
swing 0, edge smoothing 1.0 ms; Whole band, crossover 120 Hz, minimum phase, the linear floor
Auto (60 Hz, 36.8 ms); depth 9 dB, link 100 %, mix 100 %, output +1.4 dB, listen Output;
reduction now −0.8 dB, latency 0.0 ms. Parameters from cantus-core/src/fx/cedo.rs; the shape is
the classic pump (cantus-core cedo::classic_pump: the full amount at 0 easing to none by 65 %
of the cycle, the automation editor's curve with tension −0.2, so the amount is
(1 − u/0.65)^2.4); the gain is G = 1 − a·mix·(1 − 10^(−depth/20)) (cantus-dsp/src/cedo.rs).
"""
import math

from common7 import frame, standard_sheets, data_open, data_close, tw
import common7 as _c7
from svgkit import MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "cedo"
NAME_ES = "Cedo (atenuador)"
DIRS = {"A": "«Registrador»", "B": "«Reloj»"}
PICK = "A"
W, H = 1340, 900
TOP, BOT = 38, 876


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c7.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The bed, the engine and the glass are the skin's objects: the same in every theme.
BED = ("#3a5a49", "#2c4639", "#203528")
BED_SPECK = "#5d8670"
IRON = ("#5b8a72", "#3d644f", "#24402f")
BRASS = ("#f3d98a", "#c69a45", "#7a5a1d")
LEATHER = ("#c58b57", "#9a6237", "#5e3a1e")
GLASS = "#081315"
GLASS_HI = "#0f2124"
GRID = "#163236"
GRID_HI = "#21474c"
CYAN = "#5ccad8"
CYAN_HI = "#b3f1f8"
YELLOW = "#ebe245"
G_INK = "#d9f3f6"
G_DIM = "#93bcc2"
ENGRAVE = "#dbe9df"     # words painted on the bed

THEMES = {
    "slate": dict(GLOW=0, DECK=("#2f4038", "#26352e"), PLATE="#34473e", EDGE="#121b17", LABEL="#e3eee8",
                  DIM="#b0c4ba", INK="#f4faf7", ACC="#5ccad8", WELL="#0f1714", WELL_EDGE="#000000",
                  BODY="#253129", TRACK="#46594f", RIM="#8eaa9c", KEY="#3d5248", KEY_ON="#5ccad8",
                  KEY_ON_INK="#062024", SHADE=0.42, NOTCH="#f4faf7"),
    "paper": dict(GLOW=0, DECK=("#d9ece2", "#c9e2d5"), PLATE="#e6f3ec", EDGE="#8fb2a1", LABEL="#173226",
                  DIM="#3c5c4d", INK="#0e231a", ACC="#13707d", WELL="#fbfefc", WELL_EDGE="#8fb2a1",
                  BODY="#33463d", TRACK="#a9c7b8", RIM="#33463d", KEY="#d3e7dc", KEY_ON="#13707d",
                  KEY_ON_INK="#ffffff", SHADE=0.12, NOTCH="#0e231a"),
    "night": dict(GLOW=2.2, DECK=("#1c2a23", "#141f19"), PLATE="#22322a", EDGE="#070c0a", LABEL="#dbe8e1",
                  DIM="#a6bbb0", INK="#eef7f2", ACC="#54c2d0", WELL="#09110d", WELL_EDGE="#000000",
                  BODY="#1c2721", TRACK="#3a4c43", RIM="#82a092", KEY="#2e4138", KEY_ON="#54c2d0",
                  KEY_ON_INK="#05191c", SHADE=0.55, NOTCH="#eef7f2"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
TRIG, CYCLE_LABEL, CYCLE_MS, SWING, EDGE_MS = 1, "1/4", 500.0, 0.0, 1.0
BAND, XHZ, XOVER, LFLOOR_TXT = 0, 120.0, 0, "Auto · 60 Hz · 36.8 ms"
DEPTH, LINK, MIXV, OUT, LISTEN = 9.0, 1.0, 1.0, 1.4, 0
LATENCY = 0.0
SHAPE_END = 0.65   # the classic pump lets go by 65 % of the cycle
POWER = 2.4        # the curve's bend: tension −0.2 → p = 1 + 7·0.2
FLOOR = 1.0 - 10 ** (-DEPTH / 20.0)  # how far the gain can fall (linear)


def amount(u):
    """The classic pump's amount at the cycle's phase u (0 … 1)."""
    if u >= SHAPE_END:
        return 0.0
    return (1.0 - u / SHAPE_END) ** POWER


def gain(u):
    return 1.0 - amount(u) * MIXV * FLOOR


def gain_db(u):
    return 20 * math.log10(max(gain(u), 1e-6))


def phase_for_db(db):
    """The phase at which the shape reads `db` (on the way back up)."""
    g = 10 ** (db / 20.0)
    a = (1.0 - g) / FLOOR
    return SHAPE_END * (1.0 - a ** (1.0 / POWER))


NOW_U = phase_for_db(-0.8)          # today's readout: −0.8 dB now
NOW_MS = NOW_U * CYCLE_MS


def amount_for_db(db):
    return (1.0 - 10 ** (-db / 20.0)) / FLOOR


# ------------------------------------------------------------------ parts
def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.14, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.14, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def bed(s, x, y, w, h):
    """Material::Hammered: the enamel's fine dimples, a chamfered edge, a bolt at each corner."""
    s.rect(x, y + 2, w, h, 8, fill="#000", op=0.35)
    s.rect(x, y, w, h, 8, fill=s.grain(BED[1], BED_SPECK, n=1400, size=120, seed=3, rmax=1.4, op=0.35))
    s.rect(x, y, w, h, 8, fill=s.lin([(0, "#ffffff", 0.06), (0.4, "#ffffff", 0), (1, "#000000", 0.25)]))
    s.rect(x + 1, y + 1, w - 2, h - 2, 7, fill="none", stroke=mix(BED[0], "#ffffff", 0.25), sw=1, op=0.6)
    for bx, by in ((x + 12, y + 12), (x + w - 12, y + 12), (x + 12, y + h - 12), (x + w - 12, y + h - 12)):
        screw(s, bx, by, 4.2, "#9aa79f")


def deck(s):
    s.rect(0, 640, W, BOT - 640, fill=s.lin([(0, DECK[0]), (1, DECK[1])]))


def card(s, x, y, w, h, r=6):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE * 0.7)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.08 if THEME != "paper" else 0.8)


def title(s, x, y, text, w, size=12.5):
    """Plate::Stripe: a cyan bar, the name in spaced capitals, a rule to the end."""
    s.rect(x, y - 11, 3, 13, 1, fill=ACC)
    caps(s, x + 10, y, text, size)
    x0 = x + 10 + caps_w(text, size) + 10
    if x0 < x + w:
        s.line(x0, y - 4, x + w, y - 4, mix(PLATE, LABEL, 0.25), 1)


def sub(s, x, y, text, fill=None):
    caps(s, x, y, text, 11, fill or DIM, weight=600, track=0.12)


def num(v):
    """A printed number: the true minus, as the kit prints it."""
    return v.replace("-", "\u2212") if isinstance(v, str) else v


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    value = num(value)
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def arc_knob(s, cx, cy, r, v, default=0.0):
    """KnobShape::Arc: a value ring round a dark disc — the track a full faint ring, the value's
    arc from the default in cyan, the default's notch; a lit index on the disc."""
    s.circle(cx, cy, r + 5, fill="none", stroke=TRACK, sw=3.2)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3.2,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 1.5, a), *pt(cx, cy, r + 9, a), NOTCH, 1.8, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2.2, 2.2, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(BODY, "#ffffff", 0.14)), (1, mix(BODY, "#000000", 0.3))]))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.3)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.25, a), *pt(cx, cy, r * 0.82, a), "#f4faf7" if THEME != "paper" else "#ffffff", 2.4)


def knob_cell(s, cx, top, lab, v, val, unit, r=22, ww=70, default=0.0, size=12):
    s.text(cx, top + 10, lab, size, LABEL, SANS, 500, "middle")
    ky = top + 30 + r
    arc_knob(s, cx, ky, r, v, default)
    vwell(s, cx, ky + r + 13, ww, val, unit)
    return ky


def rocker(s, x, y, w, h, labels, chosen, size=12):
    """SwitchShape::Rocker: a row of rocking keys, the chosen one pressed and lit."""
    n = len(labels)
    kw = w / n
    s.rect(x - 2, y - 2, w + 4, h + 4, 5, fill=WELL, stroke=WELL_EDGE, sw=0.8)
    for i, lab in enumerate(labels):
        kx = x + i * kw
        on = i == chosen
        if on:
            s.rect(kx + 1, y + 1, kw - 2, h - 2, 3, fill=s.lin([(0, mix(KEY_ON, "#000000", 0.12)), (1, KEY_ON)]))
            ink = KEY_ON_INK
        else:
            s.rect(kx + 1, y + 1, kw - 2, h - 2, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.12)), (1, mix(KEY, "#000000", 0.15))]))
            s.line(kx + 4, y + 2, kx + kw - 4, y + 2, "#ffffff", 0.8, op=0.15)
            ink = LABEL
        s.text(kx + kw / 2, y + h / 2 + size * 0.36, lab, size, ink, SANS, 600 if on else 500, "middle")


def riveted(s, x, y, w, h, t=10):
    """The screen's riveted frame on the bed."""
    s.rect(x - t, y - t, w + 2 * t, h + 2 * t, 5, fill=s.lin([(0, IRON[0]), (1, IRON[2])]), stroke="#0d1a13", sw=1)
    n = int(w // 26)
    for i in range(n + 1):
        for yy in (y - t / 2, y + h + t / 2):
            s.circle(x + i * w / n, yy, 1.8, fill="#c9d6cf", op=0.85)
    m = int(h // 26)
    for j in range(m + 1):
        for xx in (x - t / 2, x + w + t / 2):
            s.circle(xx, y + j * h / m, 1.8, fill="#c9d6cf", op=0.85)


def glass(s, x, y, w, h):
    s.rect(x, y, w, h, 3, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.4, r=0.9))
    s.path(f"M{x + w * 0.62},{y} L{x + w * 0.78},{y} L{x + w * 0.52},{y + h} L{x + w * 0.36},{y + h} Z",
           fill="#ffffff", op=0.025)


def bloom(s, pts, col, sw=1.6):
    if not GLOW:
        return
    for k, op in ((9, 0.08), (5, 0.15)):
        s.poly(pts, stroke=col, sw=sw + k, op=op)


def nameplate(s, x, y):
    """The cast brass nameplate with its beaded border and raised letters."""
    w, h = 272, 42
    s.rect(x, y, w, h, h / 2, fill=s.lin([(0, BRASS[0]), (0.5, BRASS[1]), (1, BRASS[2])]), stroke="#3b2a08", sw=1.2)
    s.rect(x + 5, y + 5, w - 10, h - 10, (h - 10) / 2, fill="#1d2a23", stroke="#3b2a08", sw=1)
    for i in range(48):
        bx = x + 14 + i * (w - 28) / 47
        s.circle(bx, y + 2.6, 1.1, fill="#fff1bd", op=0.8)
        s.circle(bx, y + h - 2.6, 1.1, fill="#7a5a1d", op=0.8)
    s.text(x + 22, y + 28, "CEDO", 20, BRASS[0], SANS, 600, track=0.06)
    s.line(x + 92, y + 12, x + 92, y + 30, BRASS[1], 1)
    s.text(x + 102, y + 25, "DUCKING ENGINE", 11, BRASS[0], SANS, 600, track=0.08)


def flag(s, x, y, name, word, w):
    """A readout flag: the name painted on the bed, the word lit on a dark drum in a window."""
    nw = caps_w(name, 11, 0.12)
    s.text(x, y + 16, name.upper(), 11, ENGRAVE, SANS, 600, track=0.12)
    wx = x + nw + 8
    s.rect(wx, y, w, 24, 3, fill="#0b1310", stroke=BRASS[1], sw=1.4)
    s.text(wx + w / 2, y + 16.5, num(word), 12.5, CYAN_HI, MONO, 500, "middle")
    return wx + w


def beat_lamp(s, x, y, on=False):
    s.text(x, y + 16, "BEAT", 11, ENGRAVE, SANS, 600, track=0.12)
    cx = x + caps_w("Beat", 11, 0.12) + 16
    s.circle(cx, y + 12, 9, fill=s.rad([(0, BRASS[0]), (1, BRASS[2])]), stroke="#3b2a08", sw=1)
    s.circle(cx, y + 12, 5.5, fill=YELLOW if on else "#4b4a1c")


# ------------------------------------------------------------------ the engine (cedo_engine.rs's geometry)
E_TOP, GROUND = 90.0, 560.0
SHAFT, PIVOT = (100.0, 462.0), (230.0, 150.0)
FLY, CAM_BASE, CAM_LIFT, ROLLER = 84.0, 30.0, 40.0, 9.0
ARM_L, ARM_R, SPREAD, STAND, ROD = 130.0, 170.0, 46.0, 420.0, 120.0
BELLOWS_X, BELLOWS_W, GAUGE_X = 400.0, 104.0, 296.0


def engine(s, ox, oy, sc, u_now=None):
    """The beam pump: the cam's profile is the drawn shape (its radius at each angle the
    amount there), turned to the phase now so the roller rides it; the beam's left end lifted
    by the amount, the right arm down on the bellows; the gauge's index on the bellows' top
    board, marked in the dB the depth makes of each height."""
    u_now = NOW_U if u_now is None else u_now

    def P(u, v):
        return ox + u * sc, oy + (v - E_TOP) * sc

    def L(a, b, col, w):
        s.line(*P(*a), *P(*b), col, w * sc)
    a_now = amount(u_now)
    lift = CAM_LIFT * a_now
    tilt = math.asin(lift / ARM_L)
    lx, ly = PIVOT[0] - ARM_L * math.cos(tilt), PIVOT[1] - ARM_L * math.sin(tilt)
    rx, ry = PIVOT[0] + ARM_R * math.cos(tilt), PIVOT[1] + ARM_R * math.sin(tilt)
    top_board = ry + ROD
    # baseplate
    gx0, gy0 = P(10, GROUND)
    gx1, _ = P(470, GROUND)
    s.rect(gx0, gy0, gx1 - gx0, 16 * sc, 3, fill=s.lin([(0, IRON[0]), (1, IRON[2])]), stroke="#0d1a13", sw=1)
    for i in range(9):
        bx = gx0 + 14 + i * (gx1 - gx0 - 28) / 8
        s.circle(bx, gy0 + 8 * sc, 3.2, fill="#a9b8af", stroke="#2a3a31", sw=0.6)
    # A-frame and its cross ties
    for sgn in (-1, 1):
        L(PIVOT, (PIVOT[0] + sgn * SPREAD, GROUND), IRON[2], 12)
        L(PIVOT, (PIVOT[0] + sgn * SPREAD, GROUND), IRON[1], 8)
        L((PIVOT[0] - 2, PIVOT[1] + 6), (PIVOT[0] + sgn * SPREAD - 2, GROUND), "#8fc3a7", 1.6)
    for v in (300, 420):
        dx = SPREAD * (v - PIVOT[1]) / (GROUND - PIVOT[1])
        L((PIVOT[0] - dx, v), (PIVOT[0] + dx, v), IRON[1], 5)
        s.circle(*P(PIVOT[0], v), 5 * sc, fill=BRASS[1], stroke="#3b2a08", sw=0.8)
    # the bellows' stand
    sx0, sx1 = BELLOWS_X - 66, BELLOWS_X + 66
    for xx in (sx0 + 8, sx1 - 8):
        L((xx, STAND), (xx, GROUND), IRON[2], 8)
        L((xx, STAND), (xx, GROUND), IRON[0], 4.5)
    L((sx0 + 8, 500), (sx1 - 8, 500), IRON[1], 4)
    s.rect(*P(sx0, STAND - 8), 132 * sc, 12 * sc, 2, fill=s.lin([(0, IRON[0]), (1, IRON[2])]), stroke="#0d1a13", sw=1)
    # the flywheel and the cam on its shaft
    cx, cy = P(*SHAFT)
    s.circle(cx, cy, FLY * sc, fill="none", stroke=IRON[2], sw=15 * sc)
    s.circle(cx, cy, FLY * sc, fill="none", stroke=IRON[1], sw=10 * sc)
    s.circle(cx, cy, (FLY - 3) * sc, fill="none", stroke="#8fc3a7", sw=1.4, op=0.9)
    for k in range(6):
        a = math.radians(k * 60) + u_now * 2 * math.pi
        s.line(cx, cy, *pt(cx, cy, FLY * sc, a), IRON[1], 4 * sc)
    data_open(s)
    prof = []
    for i in range(121):
        u = i / 120.0
        a = -math.pi / 2 + (u - u_now) * 2 * math.pi   # the phase now at the top, under the roller
        prof.append(pt(cx, cy, (CAM_BASE + CAM_LIFT * amount(u)) * sc, a))
    s.poly(prof, fill=s.rad([(0, "#eef1f2"), (1, "#8e979f")], cx=0.4, cy=0.35, r=0.8), stroke="#2b3238", sw=1,
           closed=True)
    data_close(s)
    s.circle(cx, cy, 7 * sc, fill=BRASS[1], stroke="#3b2a08", sw=1)
    # follower roller and push rod
    r_now = (CAM_BASE + lift) * sc
    rcx, rcy = cx, cy - r_now - ROLLER * sc
    s.circle(rcx, rcy, ROLLER * sc, fill=s.rad([(0, BRASS[0]), (1, BRASS[2])]), stroke="#3b2a08", sw=1)
    bx, by = P(lx, ly)
    s.line(rcx, rcy, bx, by, "#c9d1d6", 4 * sc)
    for v in (250, 340):
        gx_, gy_ = P(SHAFT[0], v)
        s.rect(gx_ - 9 * sc, gy_ - 5 * sc, 18 * sc, 10 * sc, 2, fill=BRASS[1], stroke="#3b2a08", sw=0.8)
        s.line(gx_ + 9 * sc, gy_, *P(PIVOT[0] - SPREAD * (v - PIVOT[1]) / (GROUND - PIVOT[1]), v), IRON[1], 3 * sc)
    # the walking beam
    L((lx, ly), (rx, ry), IRON[2], 15)
    L((lx, ly), (rx, ry), IRON[1], 10)
    L((lx + 4, ly - 3.2), (rx - 4, ry - 3.2), "#8fc3a7", 2.2)
    for f in (0.25, 0.5, 0.75):
        L((lx + (rx - lx) * f - 10, ly + (ry - ly) * f), (lx + (rx - lx) * f + 10, ly + (ry - ly) * f), IRON[2], 3)
    px, py = P(*PIVOT)
    s.circle(px, py, 13 * sc, fill=s.rad([(0, BRASS[0]), (1, BRASS[2])]), stroke="#3b2a08", sw=1)
    s.circle(px, py, 4 * sc, fill="#3b2a08")
    s.rect(px - 5 * sc, py - 34 * sc, 10 * sc, 20 * sc, 2, fill=BRASS[1], stroke="#3b2a08", sw=0.8)  # the oil cup
    s.circle(*P(lx, ly), 6 * sc, fill=BRASS[1], stroke="#3b2a08", sw=0.8)
    s.circle(*P(rx, ry), 6 * sc, fill=BRASS[1], stroke="#3b2a08", sw=0.8)
    # the link down to the bellows' top board
    L((rx, ry), (BELLOWS_X, top_board), "#c9d1d6", 4)
    # the bellows: leather folds between the top board and the stand
    tb_x0, tb_y = P(BELLOWS_X - BELLOWS_W / 2 - 6, top_board)
    folds = 8
    hgt = STAND - 8 - top_board
    pts_l, pts_r = [], []
    for i in range(folds * 2 + 1):
        v = top_board + 8 + hgt * i / (folds * 2) * 0.98
        inset = 0 if i % 2 == 0 else 12
        pts_l.append(P(BELLOWS_X - BELLOWS_W / 2 + inset, v))
        pts_r.append(P(BELLOWS_X + BELLOWS_W / 2 - inset, v))
    s.poly(pts_l + pts_r[::-1], fill=s.lin([(0, LEATHER[0]), (0.5, LEATHER[1]), (1, LEATHER[2])], x2=1, y2=0),
           stroke="#3a220f", sw=1, closed=True)
    for i in range(0, folds * 2 + 1, 2):
        s.line(*pts_l[i], *pts_r[i], "#f0c08a", 1, op=0.6)
    s.rect(tb_x0, tb_y, (BELLOWS_W + 12) * sc, 9 * sc, 2, fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]),
           stroke="#3b2a08", sw=0.8)
    for bx_ in (tb_x0 + 6, tb_x0 + (BELLOWS_W + 12) * sc - 6):
        s.circle(bx_, tb_y + 4.5 * sc, 2, fill="#fff1bd", stroke="#3b2a08", sw=0.5)
    bb_x0, bb_y = P(BELLOWS_X - BELLOWS_W / 2 - 6, STAND - 16)
    s.rect(bb_x0, bb_y, (BELLOWS_W + 12) * sc, 9 * sc, 2, fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]),
           stroke="#3b2a08", sw=0.8)
    # the gauge: an enamel card on its post, marked where the top board stands at each dB
    gxc = GAUGE_X
    s.line(*P(gxc, 300), *P(gxc, GROUND), IRON[1], 5 * sc)
    card_top, card_bot = 300 - 74, 300 + 20
    gx0_, gy0_ = P(gxc - 24, card_top)
    gx1_, gy1_ = P(gxc + 24, card_bot)
    s.rect(gx0_ - 3, gy0_ - 3, gx1_ - gx0_ + 6, gy1_ - gy0_ + 6, 4, fill=BRASS[1], stroke="#3b2a08", sw=1)
    s.rect(gx0_, gy0_, gx1_ - gx0_, gy1_ - gy0_, 3, fill="#f2ecd9")
    rest_board = PIVOT[1] + ROD
    full_board = PIVOT[1] + ARM_R * math.sin(math.asin(CAM_LIFT / ARM_L)) + ROD

    def gauge_y(db):
        a = amount_for_db(db)
        t = PIVOT[1] + ARM_R * math.sin(math.asin(CAM_LIFT * a / ARM_L)) + ROD
        return card_top + 10 + (t - rest_board) / (full_board - rest_board) * (card_bot - card_top - 22)
    for db in (0, 3, 6, 9):
        yy = gauge_y(db)
        s.line(*P(gxc + 2, yy), *P(gxc + 16, yy), "#a3261c" if db == 9 else "#2b2b2b", 1.3)
        s.text(P(gxc - 6, yy)[0], P(gxc, yy)[1] + 4, str(db), 11, "#a3261c" if db == 9 else "#2b2b2b", SANS, 600, "middle")
    data_open(s)
    iy = card_top + 10 + (top_board - rest_board) / (full_board - rest_board) * (card_bot - card_top - 22)
    s.poly([P(gxc + 22, iy), P(gxc + 12, iy - 3), P(gxc + 12, iy + 3)], fill="#d8281c", closed=True)
    data_close(s)
    s.line(*P(gxc + 22, iy), *P(BELLOWS_X - BELLOWS_W / 2 - 6, top_board + 4), "#d8281c", 1.2)


# ------------------------------------------------------------------ the shape glass (one cycle)
def shape_glass(s, x, y, w, h):
    riveted(s, x, y, w, h)
    glass(s, x, y, w, h)
    caps(s, x + 16, y + 24, "Ducking shape, one cycle", 11.5, G_INK, track=0.10)
    # legend
    lx = x + w - 16 - tw("ducked now", 11.5, SANS, 500)
    s.rect(lx - 20, y + 15, 14, 10, 2, fill=CYAN, op=0.45)
    s.text(lx, y + 24, "ducked now", 11.5, G_DIM, SANS, 500)
    lx2 = lx - 32 - tw("drawn shape", 11.5, SANS, 500)
    s.circle(lx2 - 12, y + 20, 4.5, fill=GLASS, stroke=CYAN_HI, sw=1.6)
    s.text(lx2, y + 24, "drawn shape", 11.5, G_DIM, SANS, 500)
    gx0, gx1, gy0, gy1 = x + 70, x + w - 22, y + 46, y + h - 40
    gfloor = 10 ** (-DEPTH / 20.0)

    def ty(g):
        return gy0 + (gy1 - gy0) * (1 - g) / (1 - gfloor)

    def tx(u):
        return gx0 + (gx1 - gx0) * u
    for db in (0, -3, -6, -9):
        yy = ty(10 ** (db / 20))
        s.line(gx0, yy, gx1, yy, GRID_HI if db in (0, -9) else GRID, 1)
        s.text(gx0 - 14, yy + 4, num(f"{db} dB") if db else "0 dB", 11, G_DIM, MONO, 500, "end")
    for i, ms in enumerate((0, 125, 250, 375, 500)):
        xx = tx(ms / CYCLE_MS)
        s.line(xx, gy0, xx, gy1, GRID, 1)
        s.text(xx, gy1 + 18, f"{ms} ms" if ms in (0, 500) else str(ms), 11, G_DIM, MONO, 500,
               "start" if ms == 0 else ("end" if ms == 500 else "middle"))
    us = [i / 400 for i in range(401)]
    curve = [(tx(u), ty(gain(u))) for u in us]
    data_open(s)
    s.poly([(tx(0), gy0)] + curve + [(tx(1), gy0)], fill=CYAN, op=0.12, closed=True)
    now = [(tx(u), ty(gain(u))) for u in us if u <= NOW_U] + [(tx(NOW_U), ty(gain(NOW_U)))]
    s.poly([(tx(0), gy0)] + now + [(tx(NOW_U), gy0)], fill=CYAN, op=0.30, closed=True)
    bloom(s, curve, CYAN, 2)
    s.poly(curve, stroke=CYAN_HI, sw=2.2)
    data_close(s)
    # the playhead
    px = tx(NOW_U)
    s.line(px, gy0 - 6, px, gy1, "#e9f6f8", 1.2)
    s.poly([(px - 6, gy0 - 14), (px + 6, gy0 - 14), (px, gy0 - 6)], fill="#e9f6f8", closed=True)
    s.circle(px, ty(gain(NOW_U)), 4.5, fill=CYAN_HI, stroke=GLASS, sw=1.2)
    s.text(px + 10, ty(gain(NOW_U)) + 22, num(f"{gain_db(NOW_U):.1f} dB now, {NOW_MS:.0f} ms"), 12, G_INK, MONO, 500)
    # the shape's points (rings) and the segment's bend (diamond)
    for u in (0.0, SHAPE_END):
        s.circle(tx(u), ty(gain(u)), 6.5, fill=GLASS, stroke=CYAN_HI, sw=2)
    bu = SHAPE_END / 2
    bxx, byy = tx(bu), ty(gain(bu))
    s.poly([(bxx, byy - 6), (bxx + 6, byy), (bxx, byy + 6), (bxx - 6, byy)], fill=CYAN_HI, stroke=GLASS, sw=1,
           closed=True)
    s.text(gx1 - 4, gy1 - 10, f"CYCLE {CYCLE_LABEL} · {CYCLE_MS:.0f} ms", 12, G_INK, MONO, 500, "end")


# ------------------------------------------------------------------ the recorder (the last four seconds)
def recorder(s, x, y, w, h, secs=4.0):
    riveted(s, x, y, w, h, t=8)
    glass(s, x, y, w, h)
    caps(s, x + 16, y + 20, "The last four seconds" if secs == 4 else "The last two seconds", 11.5, G_INK,
         track=0.10)
    lx = x + w - 60 - tw("cycle starts", 11.5, SANS, 500)
    s.line(lx - 12, y + 11, lx - 12, y + 23, YELLOW, 2.4)
    s.text(lx, y + 21, "cycle starts", 11.5, G_DIM, SANS, 500)
    gx0, gx1, gy0, gy1 = x + 16, x + w - 54, y + 30, y + h - 26

    def ty(db):
        return gy0 + (gy1 - gy0) * (-db / DEPTH)

    def tx(t):  # t seconds, −secs … 0
        return gx0 + (gx1 - gx0) * (t + secs) / secs
    for db in (0, -3, -6, -9):
        s.line(gx0, ty(db), gx1, ty(db), GRID_HI if db in (0, -9) else GRID, 1)
        s.text(gx1 + 8, ty(db) + 4, num(f"{db} dB") if db else "0 dB", 11, G_DIM, MONO, 500)
    for k in range(int(secs) + 1):
        t = -secs + k
        s.line(tx(t), gy0, tx(t), gy1, GRID, 1)
        s.text(tx(t), gy1 + 17, "now" if t == 0 else num(f"{t:.0f} s"), 11, G_DIM, MONO, 500,
               "end" if t == 0 else ("start" if k == 0 else "middle"))
    pts = []
    n = 1600
    for i in range(n + 1):
        t = -secs + secs * i / n
        u = ((t * 1000 + NOW_MS) % CYCLE_MS) / CYCLE_MS
        pts.append((tx(t), ty(gain_db(u))))
    data_open(s)
    s.poly([(gx0, gy0)] + pts + [(gx1, gy0)], fill=CYAN, op=0.20, closed=True)
    bloom(s, pts, CYAN, 1.4)
    s.poly(pts, stroke=CYAN_HI, sw=1.6)
    data_close(s)
    k = 0
    while True:
        t = -NOW_MS / 1000 - k * CYCLE_MS / 1000
        if t < -secs:
            break
        s.line(tx(t), gy1 - 8, tx(t), gy1, YELLOW, 2.4)
        k += 1


# ------------------------------------------------------------------ the values as the knobs read them
def lognorm(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def V():
    return dict(div=(8 / 16, 8 / 16), swing=(SWING, 0.0), edge=(EDGE_MS / 10, 0.1), band=(BAND / 2, 0.0),
                xhz=(lognorm(XHZ, 40, 2000), lognorm(120, 40, 2000)), xover=(XOVER, 0.0), lfloor=(0.0, 0.0),
                depth=(DEPTH / 80, 0.0), link=(LINK, 1.0), mix=(MIXV, 1.0), out=((OUT + 60) / 84, 60 / 84),
                listen=(LISTEN / 2, 0.0))


def cell(s, key, cx, top, lab, val, unit, r=22, ww=70, size=12):
    v, d = V()[key]
    return knob_cell(s, cx, top, lab, v, val, unit, r=r, ww=ww, default=d, size=size)


def header_row(s, y):
    nameplate(s, 40, y)
    widths = [("Trigger", 70), ("Cycle", 46), ("Reduction", 84), ("Latency", 72)]
    total = sum(caps_w(n, 11, 0.12) + 8 + w + 18 for n, w in widths) + caps_w("Beat", 11, 0.12) + 26
    x = 1312 - total
    x = flag(s, x, y + 9, "Trigger", "Tempo", 70) + 18
    x = flag(s, x, y + 9, "Cycle", CYCLE_LABEL, 46) + 18
    x = flag(s, x, y + 9, "Reduction", f"{gain_db(NOW_U):.1f} dB", 84) + 18
    x = flag(s, x, y + 9, "Latency", f"{LATENCY:.1f} ms", 72) + 18
    beat_lamp(s, x, y + 9)


def the_deck(s):
    deck(s)
    card(s, 16, 650, 504, 216)
    title(s, 32, 674, "Trigger", 472)
    sub(s, 32, 700, "Trigger")
    rocker(s, 32, 708, 252, 28, ["Sidechain", "Tempo", "MIDI"], TRIG)
    sub(s, 32, 766, "Timing")
    s.text(32, 788, "Follows the song's tempo", 12.5, LABEL, SANS, 400)
    cell(s, "div", 332, 692, "Cycle", CYCLE_LABEL, "", r=32, ww=76)
    cell(s, "swing", 412, 692, "Swing", f"{SWING * 100:.0f}", "%", ww=58)
    cell(s, "edge", 479, 692, "Smoothing", f"{EDGE_MS:.1f}", "ms", ww=60)
    card(s, 528, 650, 372, 216)
    title(s, 544, 674, "Band", 340)
    cell(s, "band", 572, 692, "Band", "Whole", "", ww=66)
    cell(s, "xhz", 650, 692, "Crossover", f"{XHZ:.0f}", "Hz", ww=68)
    cell(s, "xover", 740, 692, "Split", "Minimum phase", "", ww=104, size=12)
    cell(s, "lfloor", 846, 692, "Lin. floor", "Auto", "", ww=66)
    s.text(846, 830, "60 Hz · 36.8 ms", 11, DIM, MONO, 500, "middle")
    card(s, 908, 650, 416, 216)
    title(s, 924, 674, "Output", 384)
    cell(s, "depth", 964, 692, "Depth", f"{DEPTH:.1f}", "dB", r=32, ww=76)
    cell(s, "link", 1052, 692, "Stereo link", f"{LINK * 100:.0f}", "%")
    cell(s, "mix", 1124, 692, "Mix", f"{MIXV * 100:.0f}", "%", ww=62)
    cell(s, "out", 1196, 692, "Output", f"{OUT:+.1f}", "dB", ww=66)
    cell(s, "listen", 1272, 692, "Listen", "Output", "", ww=70)


# ------------------------------------------------------------------ A «Registrador»
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK[1], theme=theme)
    bed(s, 8, 42, 1324, 592)
    header_row(s, 52)
    engine(s, 92, 96, 0.80)
    shape_glass(s, 592, 112, 718, 362)
    recorder(s, 32, 502, 1276, 116)
    the_deck(s)
    return s


# ------------------------------------------------------------------ B «Reloj»
def clock(s, cx, cy, R):
    """One cycle as a dial: a turn of the hand a cycle, the duck an inward dip of the rim
    (its depth the gain lost, linear), the hand at the phase now."""
    s.circle(cx, cy, R + 14, fill=s.lin([(0, IRON[0]), (1, IRON[2])]), stroke="#0d1a13", sw=1)
    s.circle(cx, cy, R + 4, fill=GLASS)
    gfloor = 10 ** (-DEPTH / 20.0)
    for ms in range(0, 500, 125):
        a = -math.pi / 2 + 2 * math.pi * ms / CYCLE_MS
        s.line(*pt(cx, cy, R, a), *pt(cx, cy, R - 10, a), G_DIM, 1.4)
        s.text(*pt(cx, cy, R + 26, a), f"{ms}", 11, ENGRAVE, MONO, 500, "middle")
    pts = []
    for i in range(361):
        u = i / 360
        a = -math.pi / 2 + 2 * math.pi * u
        rr = R - 8 - (R * 0.55) * (1 - gain(u)) / (1 - gfloor)
        pts.append(pt(cx, cy, rr, a))
    data_open(s)
    s.poly(pts, fill=CYAN, op=0.14, stroke=CYAN_HI, sw=2, closed=True)
    data_close(s)
    a = -math.pi / 2 + 2 * math.pi * NOW_U
    s.line(cx, cy, *pt(cx, cy, R - 4, a), "#e9f6f8", 2.4)
    s.circle(cx, cy, 6, fill=BRASS[1], stroke="#3b2a08", sw=1)
    s.text(cx, cy + 40, num(f"{gain_db(NOW_U):.1f} dB"), 16, G_INK, MONO, 500, "middle")
    s.text(cx, cy + 58, f"{CYCLE_LABEL} · {CYCLE_MS:.0f} ms", 11.5, G_DIM, MONO, 500, "middle")


def option_b():
    use("slate")
    s = frame(UNIT, DECK[1])
    bed(s, 8, 42, 1324, 592)
    header_row(s, 52)
    engine(s, 40, 130, 0.62)
    clock(s, 640, 330, 200)
    recorder(s, 900, 140, 400, 300, secs=2.0)
    the_deck(s)
    return s


def pairs():
    return [
        ("card label", LABEL, PLATE, "text"), ("dim words on card", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("rocker on", KEY_ON_INK, KEY_ON, "text"), ("rocker off", LABEL, KEY, "text"),
        ("rocker on mark", KEY_ON, WELL, "ui"), ("value arc", ACC, PLATE, "ui"), ("knob rim", RIM, PLATE, "ui"),
        ("default notch", NOTCH, PLATE, "ui"), ("knob index", "#f4faf7" if THEME != "paper" else "#ffffff", BODY, "ui"),
        ("track", TRACK, PLATE, "decor"), ("stripe", ACC, PLATE, "ui"),
        ("glass words", G_INK, GLASS, "text"), ("glass dim words", G_DIM, GLASS, "text"),
        ("shape trace", CYAN_HI, GLASS, "ui"), ("ducked fill edge", CYAN, GLASS, "ui"), ("cycle starts", YELLOW, GLASS, "ui"),
        ("words on the bed", ENGRAVE, BED[1], "text"), ("flag word", CYAN_HI, "#0b1310", "text"),
        ("nameplate letters", BRASS[0], "#1d2a23", "text"), ("gauge marks", "#2b2b2b", "#f2ecd9", "text"),
        ("gauge 9 dB", "#a3261c", "#f2ecd9", "text"), ("gauge index", "#d8281c", "#f2ecd9", "ui"),
        ("iron on the bed", IRON[0], BED[2], "decor"),
    ]


TEXT = dict(
    hoy_es="Ya tenía carácter: la máquina de balancín que bombea con la atenuación, el cristal con la forma de un "
           "ciclo y los últimos cuatro segundos. Le faltaba lectura: los cuatro segundos apretados bajo la forma, y "
           "abajo perillas pequeñas sin ninguna que mande.",
    piel_es="Se conserva: la bancada de esmalte martillado gris verdoso (la misma en los tres temas, como hoy), la "
            "máquina de hierro pintado con cojinetes de latón y fuelle de cuero, la placa de latón con su cordón, "
            "las banderas de lectura, el cristal de fósforo en su marco remachado con la forma en cian y los inicios "
            "de ciclo en amarillo; perillas de anillo, interruptores basculantes, franja, mayúsculas espaciadas.",
    A_es="La máquina conserva su sitio y ahora dice la verdad: el perfil de la leva es la forma dibujada girada a la "
         "fase de este instante, el balancín se levanta lo que atenúa, el fuelle se aprieta con ello y el índice "
         "del manómetro marca sobre 0 / 3 / 6 / 9 dB. A su derecha, el cristal con la forma de un ciclo (sus puntos, "
         "su curva, el cabezal a 183 ms y −0,8 dB ahora, calculados con la ley del atenuador). Debajo de ambos, un "
         "registrador a todo lo ancho con los últimos cuatro segundos, al doble de longitud por segundo que hoy. "
         "Abajo una sola placa: Ciclo y Profundidad como protagonistas.",
    B_es="«Reloj»: el ciclo como un cuadrante —una vuelta de la aguja es un ciclo, la atenuación una mella hacia "
         "dentro del borde—, con la máquina pequeña al lado y dos segundos de registro (un boceto).",
    why_es="A deja la máquina (la personalidad) y hace que cada pieza diga un número real, y da a la historia el "
           "ancho que necesita para leerse; B es una idea bonita pero la forma en círculo se lee peor que en el "
           "tiempo y la máquina queda de adorno.",
    fault_en="strong character (the beam engine that pumps with the duck, the shape on a glass) but cramped "
             "reading: the last four seconds squeezed under the shape, small knobs with none leading",
    A_en="«Recorder»: the engine keeps its stand and reads true — the cam's profile is the drawn shape turned to "
         "the phase now, the beam lifted by the amount, the bellows squeezed by it, the gauge's index on 0 / 3 / 6 / "
         "9 dB; the one-cycle shape on the glass beside it (its points, its curve, the playhead at 183 ms and −0.8 "
         "dB now, from the ducker's law); the last four seconds on a full-width recorder under both, twice today's "
         "length per second; one deck with Cycle and Depth the heroes",
    B_en="«Clock»: the cycle as a dial — a turn of the hand a cycle, the duck an inward dip of the rim — with the "
         "engine small beside it and two seconds of record (a sketch)",
    why_en="A keeps the machine (the personality), makes every part of it read a real number and gives the history "
           "the width it needs; B is a pretty idea but the shape reads worse round a dial than over time and the "
           "machine becomes decoration",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the engine on the bed at the left reading the shape now, the one-cycle shape on the "
                  "glass beside it, the last four seconds on a full-width recorder, one deck with Cycle and Depth "
                  "the heroes",
                  "Compared with today's 200 % shot before scoring: the nameplate, the Trigger / Cycle / Reduction / "
                  "Latency flags and the Beat lamp; the glass's title, its legend (drawn shape, ducked now), 0 / −3 / "
                  "−6 / −9 dB, 0 … 500 ms, the points and the bend's diamond, the playhead, «CYCLE 1/4 · 500 ms»; "
                  "the last four seconds with its cycle starts; Trigger (Sidechain / Tempo / MIDI), Timing «Follows "
                  "the song's tempo», Cycle, Swing, Edge smoothing; Band, Crossover, Split, Lin. floor «Auto · 60 Hz "
                  "· 36.8 ms»; Depth, Stereo link, Mix, Output, Listen — all on A"],
         still=["the flags' spacing was doubled and ran off the bed; the nameplate's words ran off the plate",
                "a name clash drew Stereo link as 12000 %", "the −9 dB label touched the first point's ring"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["The flags' spacing fixed and the row set from the right edge (Trigger, Cycle, Reduction, Latency, "
                  "Beat all on the bed); the nameplate widened for «DUCKING ENGINE» (Spanish «MÁQUINA ATENUADORA» "
                  "143 px in 156)",
                  "The engine's rod renamed (it had overwritten Stereo link: «12000 %»); the engine 0.80 × its "
                  "design, shaded (a lit edge on the beam, the A-frame and the flywheel's rim; brass boards and "
                  "bolts on the bellows); the gauge's marks where the top board stands at 0 / 3 / 6 / 9 dB "
                  "(the amount for each dB through the gain law)",
                  "The shape's dB labels moved 12 px left, clear of the first point's ring; the true minus on every "
                  "printed number (flags, wells, axes, «−0.8 dB now, 183 ms»)",
                  "Spanish measured with the real font: the rocker widened to 84 px a key for «Cadena lateral» "
                  "(81.5 px); the locale's short forms «Smoothing / Suavizado» and «Lin. floor / Suelo lineal»; "
                  "Cycle moved right of the rocker",
                  "Measured (measure2) in Slate, Paper and Night: covered none, smallest text 11 px, knobs 44 px, "
                  "Cycle and Depth 64 px; contrast: every pair passes"],
         still=["Swing's and Smoothing's wells touched", "the engine on the board is a simplified drawing of today's"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Swing's and Smoothing's wells 58 / 60 px with 8 px between",
                  "Review (mine, trying to withdraw the 10): compared again with today's 200 % shot — every flag, "
                  "every glass mark and every deck control is on A; the readings agree with each other and with "
                  "the law (the gauge's index, the beam, the bellows, the playhead and the flag all say −0.8 dB at "
                  "183 ms); nothing over data; text ≥ 11 px; knobs ≥ 44 px; the densest window 16 items against a "
                  "median of 3 (the recorder's axis and the deck's Trigger), earned",
                  "P: the engine on the board is drawn simplified; in code it stays today's painter "
                  "(cedo_engine.rs, the cam the shape, the beam the amount) — the board keeps its place and size"],
         still=["for code: the engine is today's painter, unchanged, at its new place; the recorder is today's "
                "trace (cedo_trace.rs) at full width; Night's bloom with the kit's glow rings",
                "new strings: «−0.8 dB now, 183 ms» (cedo.d.now's reading)"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (8, 42, 580, 490), "Slate: la máquina, que dice la verdad"),
                     ("slate", (580, 96, 1330, 490), "Slate: la forma de un ciclo"),
                     ("paper", (8, 490, 1332, 640), "Paper: el registrador de cuatro segundos"),
                     ("night", (8, 640, 1332, 876), "Night: la placa, Ciclo y Profundidad")],
                    note="Misma ventana (1340 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
