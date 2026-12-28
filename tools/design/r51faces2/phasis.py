"""Phasis (phaser) — round 51, second batch of faces (design only). Its skin kept: a 70s stomp
box's matte orange powder coat (Material::Matte, hue 24), the notches on a fluorescent display
(Display::Vfd) in teal over an amber glow, soft rubber knobs (KnobShape::Soft), pills, an
orange stripe under each name (Plate::Stripe), screws, capitals, mono values.

A «Barrido» (recommended): one linked picture — the sweep map (time across, frequency up,
    the level as an amber glow, the notches as teal lanes that sweep between Low and High),
    and beside it, on the same frequency axis, the response now (gain across); Low and High
    are bound lines through both, the playhead joins them. Under it one powder-coat plate:
    Rate and Feedback the two heroes, Stages a stepped rotary printed 2…12.
B «Pedal»: a big stomp box (screws, a VFD window with the response now, three big rubber
    knobs, a stages rotary, the circuit on a footswitch), the rest on a side panel.

Values drawn are today's default preset's (the shot): Rate 0.30 Hz, Feedback +50 %, Mix 50 %,
Stages 4, Low 100 Hz, High 3.5 kHz, sine, Edge 30 %, Stereo 90°, Output −3.8 dB, Classic.
"""
import math

import common2
from common2 import frame, standard_sheets, data_open, data_close
import common2 as _c2


def save(s, unit, tag, tries=3):
    """common2.save, tried again when Edge fails under load."""
    for k in range(tries):
        try:
            return _c2.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, led, screw, contrast  # noqa: F401

UNIT = "phasis"
NAME_ES = "Phasis (phaser)"
DIRS = {"A": "«Barrido»", "B": "«Pedal»"}
PICK = "A"
W, H = common2.SIZE[UNIT]

# Displays stay dark in every theme.
VFD = "#090807"
VFD_EDGE = "#000000"
GRID = "#2a1d14"
AXIS = "#c7a888"       # scale words on the glass
GLASS_INK = "#e9dccd"  # legend words on the glass
AMBER = "#f79e45"      # the level's glow at its brightest, the response curve
TEAL = "#42d7d2"       # the notches (left)
TEAL_R = "#9fe9e6"     # the notches (right), dashed
BOUND = "#ffd9a8"      # Low and High lines
PLAY = "#fff1de"

THEMES = {
    "slate": dict(RIM="#a89280", DECK="#221812", COAT=("#2c2019", "#3a2a20"), PLATE="#41291c", EDGE="#120d0a",
                  ACC="#f79e45", ACC_T="#f9a95a", INK="#f4ebe3", LABEL="#e7d6c8", DIM="#c4a994",
                  WELL="#120d0a", WELL_EDGE="#000000", BODY="#2b2420", SCALE="#cdb19a", RULE="#71503b",
                  PILL="#241b16", ON_INK="#1a120c", SHADE=0.4, SPECK="#6a432c", SCREW="#9a8b80"),
    "paper": dict(RIM="#2a211b", DECK="#d9c3a8", COAT=("#e7d3bb", "#dcc4a8"), PLATE="#ecdcc7", EDGE="#a58a6e",
                  ACC="#8f4a06", ACC_T="#874300", INK="#24170e", LABEL="#3b2a1d", DIM="#5e4a3a",
                  WELL="#faf4ec", WELL_EDGE="#9c8670", BODY="#2b2420", SCALE="#5e4a3a", RULE="#b99c7f",
                  PILL="#e2cdb4", ON_INK="#ffffff", SHADE=0.14, SPECK="#bfa384", SCREW="#8a7a6c"),
    "night": dict(RIM="#8f7b6b", DECK="#0d0907", COAT=("#110c0a", "#19120e"), PLATE="#1b1410", EDGE="#000000",
                  ACC="#f79e45", ACC_T="#f9a95a", INK="#efe4db", LABEL="#dccbbd", DIM="#ab9584",
                  WELL="#0a0706", WELL_EDGE="#000000", BODY="#211b18", SCALE="#b49b87", RULE="#4a3628",
                  PILL="#0f0b09", ON_INK="#1a120c", SHADE=0.7, SPECK="#36271f", SCREW="#7a6c60"),
}
THEME = "slate"


# Text floors: A lifts every word to >= 11 px and section names to 11.5 px; B keeps its sizes.
FLOOR, SECTION, MARK_FS = None, 11, 9.5


def use(theme):
    global THEME, FLOOR, SECTION, MARK_FS
    THEME = theme
    FLOOR, SECTION, MARK_FS = None, 11, 9.5
    globals().update(THEMES[theme])


def lift(s):
    """A's text rule on this drawing: nothing under FLOOR px."""
    orig = s.text

    def text(x, y, st, size=12, *a, **k):
        return orig(x, y, st, max(size, FLOOR) if FLOOR else size, *a, **k)
    s.text = text


use("slate")

# ------------------------------------------------------------------ the phaser's maths
RATE, FB, MIX, N, LO, HI, SPREAD = 0.30, 0.50, 0.50, 4, 100.0, 3500.0, 90.0
CYCLES = 2.0
T_NOW = 0.31  # the playhead, as a share of the map's width


def lfo(t, phase=0.0):
    """Sine LFO, 0…1, `t` in cycles."""
    return 0.5 + 0.5 * math.sin(2 * math.pi * t + math.radians(phase) - math.pi / 2)


def fc_at(t, phase=0.0):
    return LO * (HI / LO) ** lfo(t, phase)


def gain_db(f, fc, n=N, fb=FB, mx=MIX):
    """N first-order allpass stages at fc, feedback round them, mixed with the dry."""
    a = (1 - 1j * f / fc) / (1 + 1j * f / fc)
    h = a ** n
    w = h / (1 - fb * h)
    gd, gw = min(1.0, 2 * (1 - mx)), min(1.0, 2 * mx)  # equal gain: both full at 50 %
    y = (gd + gw * w) / (gd + gw)
    return 20 * math.log10(max(abs(y), 1e-4))


def notches(fc, n=N):
    return [fc * math.tan(math.pi * (2 * k + 1) / (2 * n)) for k in range(n // 2)]


# ------------------------------------------------------------------ small parts
def glow(s, std=3.0):
    i = s.uid("gl")
    s.defs.append(f'<filter id="{i}" x="-60%" y="-60%" width="220%" height="220%">'
                  f'<feGaussianBlur stdDeviation="{std}"/></filter>')
    return f"url(#{i})"


def coat(s):
    """The matte powder coat: a fine speckle on the theme's coat colour."""
    return s.grain(COAT[0], SPECK, n=700, size=80, seed=24, rmax=0.8, op=0.45)


def knob_soft(s, cx, cy, r, v, default=0.0, ticks=11, marks=None, fs=None, dim=False, stepped=False):
    """A soft rubber knob (KnobShape::Soft): a matte body with moulded grip ribs, a smooth
    top, a light pointer; the value arc in the accent from the default (none on a stepped
    selector); minor ticks and printed `marks` [(v, text)] in the parameter's units."""
    fs = fs or MARK_FS
    acc = mix(ACC, PLATE, 0.55) if dim else ACC
    sc = mix(SCALE, PLATE, 0.35) if dim else SCALE
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + 8, a)
        s.line(x0, y0, x1, y1, sc, 1.0)
    for mv, text in marks or ():
        a = ang(mv)
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + 10, a)
        s.line(x0, y0, x1, y1, sc, 1.4)
        if text:
            lx, ly = pt(cx, cy, r + 13 + len(text) * 2.6 * fs / 9.5, a)
            s.text(lx, ly + fs * 0.36, text, fs, sc, COND, 500, "middle")
    if not stepped and abs(v - default) > 1e-3:
        d = arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default)))
        if THEME == "night" and not dim:  # Night: the arc glows like a lamp behind it
            s.path(d, stroke=acc, sw=6, op=0.5, filt=glow(s, 2.6), extra=' stroke-linecap="round"')
        s.path(d, stroke=acc, sw=2.6, extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.6, 0.55))
    b = BODY
    s.circle(cx, cy, r, fill=s.lin([(0, mix(b, "#ffffff", 0.14)), (0.6, b), (1, mix(b, "#000000", 0.4))]))
    nr = max(18, int(r * 1.1))
    for i in range(nr):  # moulded ribs on the skirt
        a = 2 * math.pi * i / nr
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 1.0, a)
        s.line(x0, y0, x1, y1, mix(b, "#000000", 0.45), max(1.0, r * 0.07), op=0.85)
    tr = r * 0.74
    s.circle(cx, cy, tr, fill=s.rad([(0, mix(b, "#ffffff", 0.16)), (0.7, b), (1, mix(b, "#000000", 0.25))],
                                    cx=0.4, cy=0.35, r=0.7))
    s.circle(cx, cy, tr, fill="none", stroke="#ffffff", sw=0.6, op=0.12)
    if FLOOR and not dim:  # A: a satin rim lit by the room, so the knob's whole size reads on any plate
        s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.30, a)
    x1, y1 = pt(cx, cy, r * 0.90, a)
    s.line(x0, y0, x1, y1, "#a89c92" if dim else "#f4eee8", max(2.0, r * 0.1))


def value_well(s, cx, y, text, unit, w=64, dim=False):
    well(s, cx - w / 2, y, w, 20, 3, ground=WELL, edge=WELL_EDGE)
    ink = DIM if dim else INK
    if unit:
        s.text(cx + 6, y + 14.5, text, 12, ink, MONO, 500, "end")
        s.text(cx + 9, y + 14.5, unit, 10, DIM, SANS, 500)
    else:
        s.text(cx, y + 14.5, text, 12, ink, MONO, 500, "middle")


def klabel(s, cx, y, text, size=11, dim=False):
    s.text(cx, y, text, size, DIM if dim else LABEL, SANS, 600, "middle", track=0.12, upper=True)


def pills(s, x, y, w, h, labels, chosen, size=10.5):
    """Pill switches (SwitchShape::Pill): a capsule trough, the chosen one lit in the accent."""
    s.rect(x, y, w, h, h / 2, fill=mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06),
           stroke=WELL_EDGE, sw=0.8)
    cw = w / len(labels)
    for i, lab in enumerate(labels):
        if i == chosen:
            if THEME == "night":
                s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, (h - 4) / 2, fill=ACC, op=0.55, filt=glow(s, 4))
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, (h - 4) / 2,
                   fill=s.lin([(0, mix(ACC, "#ffffff", 0.14)), (1, ACC)]))
        s.text(x + i * cw + cw / 2, y + h / 2 + size * 0.36, lab, size, ON_INK if i == chosen else LABEL,
               SANS, 600, "middle", track=0.04)


def vswitch(s, x, y, w, h, labels, chosen, size=10.5):
    """A vertical pill switch: one capsule trough, the chosen half lit."""
    s.rect(x, y, w, h, 11, fill=mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06), stroke=WELL_EDGE, sw=0.8)
    ch = h / len(labels)
    for i, lab in enumerate(labels):
        yy = y + i * ch
        if i == chosen:
            if THEME == "night":
                s.rect(x + 2, yy + 2, w - 4, ch - 4, 9, fill=ACC, op=0.55, filt=glow(s, 4))
            s.rect(x + 2, yy + 2, w - 4, ch - 4, 9, fill=s.lin([(0, mix(ACC, "#ffffff", 0.14)), (1, ACC)]))
        s.text(x + w / 2, yy + ch / 2 + size * 0.36, lab, size, ON_INK if i == chosen else LABEL, SANS, 600,
               "middle", track=0.04)


def stripe_title(s, x, y, text, w=None):
    """Plate::Stripe: an orange bar under the section's name, the name in tracked capitals."""
    s.text(x, y, text, SECTION, LABEL, SANS, 700, track=0.16, upper=True)
    tw = len(text) * 8.6 * SECTION / 11
    s.rect(x, y + 5, min(tw, 34), 2.4, 1, fill=ACC)
    if w:
        s.line(x + tw + 10, y - 4, x + w, y - 4, RULE, 1, op=0.8)


def shape_key(s, x, y, w, h, kind, on=False, dim=False):
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(ACC, "#ffffff", 0.12)), (1, ACC)]) if on else
           mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06), stroke=WELL_EDGE, sw=0.8)
    ink = ON_INK if on else LABEL
    x0, x1, ym, a = x + 6, x + w - 6, y + h / 2, h * 0.28
    pts = []
    for i in range(41):
        u = i / 40
        if kind == 0:
            v = math.sin(2 * math.pi * u)
        elif kind == 1:
            v = 1 - 4 * abs(u - 0.25) if u < 0.75 else -1 + 4 * (u - 0.75)
        elif kind == 2:
            v = 1 if u < 0.5 else -1
        elif kind == 3:
            v = -1 + 2 * u
        elif kind == 4:
            v = 1 - 2 * u
        else:
            v = [0.6, -0.4, 0.9, -0.8, 0.2][min(4, int(u * 5))]
        pts.append((x0 + (x1 - x0) * u, ym - v * a))
    if kind == 2:
        pts = [(x0, ym), (x0, ym - a), ((x0 + x1) / 2, ym - a), ((x0 + x1) / 2, ym + a), (x1, ym + a), (x1, ym)]
    if kind in (3, 4):
        pts = [(x0, ym + (a if kind == 3 else -a)), (x1, ym - (a if kind == 3 else -a))]
    s.poly(pts, stroke=ink, sw=1.6, op=0.5 if dim else None)


# ------------------------------------------------------------------ the linked display
F_LO, F_HI = 20.0, 20000.0
G_LO, G_HI = -30.0, 12.0


HEAT = [(0.0, (8, 7, 6)), (0.5, (30, 16, 8)), (0.714, (74, 38, 13)), (0.86, (168, 88, 30)),
        (1.0, (255, 204, 146))]


def heat(g):
    """Level (dB) → the glow's colour: black … deep amber … amber … pale."""
    u = min(1.0, max(0.0, (g - G_LO) / (G_HI - G_LO)))
    for (a, ca), (b, cb) in zip(HEAT, HEAT[1:]):
        if u <= b:
            k = (u - a) / (b - a)
            return "#%02x%02x%02x" % tuple(int(ca[i] + (cb[i] - ca[i]) * k) for i in range(3))
    return "#ffcc92"


def sweep_bands(s, x0, x1, y0, y1, step=1.0):
    """The sweep map's glow in vectors. The level depends only on u = log10(f / fc), and fc
    sweeps with the LFO, so every contour of the map is the fc curve shifted by a constant:
    each level band is a filled path between two shifted copies of it. Painted from the
    lowest level up (each band covers the one below), clipped to the map."""
    span = math.log10(F_HI / F_LO)
    ppu = (y1 - y0) / span
    us = [-2.6 + 5.2 * i / 5199 for i in range(5200)]
    gs = [gain_db(1000 * 10 ** u, 1000) for u in us]
    cols = 180
    base = [fy(fc_at(CYCLES * i / cols), y0, y1) for i in range(cols + 1)]
    xs = [x0 + (x1 - x0) * i / cols for i in range(cols + 1)]
    clip = s.clip(f'<rect x="{x0:.2f}" y="{y0:.2f}" width="{x1 - x0:.2f}" height="{y1 - y0:.2f}"/>')
    s.open(clip=clip)
    s.rect(x0, y0, x1 - x0, y1 - y0, 0, fill=heat(G_LO))
    th = G_LO
    while th <= max(gs):
        runs, start = [], None
        for u, g in zip(us, gs):
            if g >= th and start is None:
                start = u
            elif g < th and start is not None:
                runs.append((start, u))
                start = None
        if start is not None:
            runs.append((start, us[-1]))
        for ua, ub in runs:
            top = [(x, min(y1, max(y0, yb - ub * ppu))) for x, yb in zip(xs, base)]
            bot = [(x, min(y1, max(y0, yb - ua * ppu))) for x, yb in zip(xs, base)][::-1]
            s.poly(top + bot, fill=heat(th + step / 2), closed=True)
        th += step
    s.close()


def fy(f, y0, y1):
    return y1 - (math.log10(f / F_LO) / math.log10(F_HI / F_LO)) * (y1 - y0)


def display(s, x0, y0, x1, y1, small=False):
    """The sweep map (x0…mx) and the response now (rx0…rx1) on one glass, one frequency axis."""
    s.rect(x0, y0, x1 - x0, y1 - y0, 5, fill=VFD, stroke=VFD_EDGE, sw=1)
    py0, py1 = y0 + 30, y1 - 26
    gx0 = x0 + 92                       # the bound tags, then the frequency labels
    mx1 = x0 + (x1 - x0) * 0.70         # the map's right edge
    rx0, rx1 = mx1 + 18, x1 - 74        # the response; its notch gutter after rx1
    # the glow
    data_open(s)
    sweep_bands(s, gx0, mx1, py0, py1)
    data_close(s)
    # frequency grid and labels (in the gutter)
    for f, lab in ((50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"),
                   (5000, "5k"), (10000, "10k")):
        yy = fy(f, py0, py1)
        s.line(gx0, yy, mx1, yy, "#ffffff", 0.6, op=0.07)
        s.line(rx0, yy, rx1, yy, "#ffffff", 0.6, op=0.07)
        if abs(f - LO) > 1 and abs(f - HI) > 1:  # Low's own value is on its tag
            s.text(gx0 - 7, yy + 4, lab, 11, AXIS, MONO, 400, "end")
    s.text(gx0 - 7, py0 - 8, "Hz", 11, AXIS, SANS, 500, "end")
    # time axis (two cycles at 0.30 Hz = 6.67 s)
    secs = CYCLES / RATE
    for k in range(0, 7):
        xx = gx0 + (mx1 - gx0) * k / secs
        s.line(xx, py1, xx, py1 + 4, AXIS, 1)
        s.text(xx, py1 + 17, f"{k} s", 11, AXIS, MONO, 400, "middle" if k else "start")
    # the notches: left solid, right (90° ahead) dashed
    def lane_paths(phase):
        out = []
        for k in range(N // 2):
            pts = []
            for i in range(241):
                t = CYCLES * i / 240
                f = notches(fc_at(t, phase))[k]
                if F_LO <= f <= F_HI:
                    pts.append((gx0 + (mx1 - gx0) * i / 240, fy(f, py0, py1)))
            out.append("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts))
        return out

    data_open(s)
    # the right channel (90° ahead, as Stereo sets it): a quiet ghost, 1 px; it passes under the left lanes
    for d in lane_paths(SPREAD):
        s.path(d, stroke=TEAL_R, sw=1.0, op=0.4, extra=' stroke-linecap="round"')
    # the left channel, the hero: a dark casing first (it cuts a gap in the ghost where they cross)
    left = lane_paths(0.0)
    for d in left:
        s.path(d, stroke="#0a0705", sw=6, op=0.9, extra=' stroke-linecap="round"')
    for d in left:
        if THEME == "night":  # Night: the phosphor blooms round each lane
            s.path(d, stroke=TEAL, sw=6, op=0.35, filt=glow(s, 2.2))
        s.path(d, stroke=TEAL, sw=1.9, extra=' stroke-linecap="round"')
    data_close(s)
    # Low and High: bound lines through both panes, handles in the notch gutter
    for f, lab, val in ((HI, "HIGH", "3.5 kHz"), (LO, "LOW", "100 Hz")):
        yy = fy(f, py0, py1)
        s.line(x0 + 62, yy, rx1 + 8, yy, BOUND, 1.1, dash="6 4", op=0.9)
        s.circle(rx1 + 12, yy, 4.5, fill=BOUND, stroke=VFD, sw=1.5)
        # its tag in the column left of the map, off the data, on the line it names
        tx0, ty0 = x0 + 6, yy - 16
        s.rect(tx0, ty0, 56, 32, 4, fill="#1d130c", stroke=mix("#1d130c", BOUND, 0.45), sw=0.8)
        s.text(tx0 + 28, ty0 + 13, lab, 11, "#e5c9a6", SANS, 600, "middle", track=0.08)
        s.text(tx0 + 28, ty0 + 27, val, 11, "#fff3e4", MONO, 500, "middle")
    # the playhead, and the response now
    tn = T_NOW
    xp = gx0 + (mx1 - gx0) * tn
    s.line(xp, py0 - 4, xp, py1, PLAY, 1.2, op=0.85)
    s.poly([(xp - 5, py0 - 10), (xp + 5, py0 - 10), (xp, py0 - 3)], fill=PLAY, closed=True)
    fc = fc_at(CYCLES * tn)
    for f in notches(fc):  # where the left lanes cross the playhead: the response's notches, same fc
        s.circle(xp, fy(f, py0, py1), 4.2, fill=VFD, stroke=TEAL, sw=1.8)
    s.rect(rx0, py0, rx1 - rx0, py1 - py0, 0, fill="#120c08")
    r_lo, r_hi = -30.0, 6.0  # the response pane's own gain range: the curve fills it
    for g in (-24, -12, 0):
        xx = rx0 + (g - r_lo) / (r_hi - r_lo) * (rx1 - rx0)
        s.line(xx, py0, xx, py1, "#ffffff", 0.7, op=0.16 if g == 0 else 0.07)
        s.text(xx, py1 + 17, f"{g:+d}" if g else "0 dB", 11, AXIS, MONO, 400, "middle")
    pts = []
    for j in range(301):
        f = F_LO * (F_HI / F_LO) ** (j / 300)
        g = max(r_lo, min(r_hi, gain_db(f, fc)))
        pts.append((rx0 + (g - r_lo) / (r_hi - r_lo) * (rx1 - rx0), fy(f, py0, py1)))
    data_open(s)
    s.poly([(rx0, py1)] + pts + [(rx0, py0)], fill=s.lin([(0, AMBER, 0.05), (1, AMBER, 0.30)], 0, 0, 1, 0),
           closed=True)
    if THEME == "night":
        s.path("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts), stroke=AMBER, sw=5, op=0.45,
               filt=glow(s, 2.5))
    s.poly(pts, stroke=AMBER, sw=1.7)
    data_close(s)
    for f in notches(fc):
        yy = fy(f, py0, py1)
        s.poly([(rx1 + 2, yy), (rx1 - 5, yy - 4), (rx1 - 5, yy + 4)], fill=TEAL, closed=True)
        lab = f"{f:.0f} Hz" if f < 1000 else f"{f / 1000:.1f} kHz"
        s.text(x1 - 8, yy + 4, lab, 11, TEAL, MONO, 500, "end")
    # the link: the playhead's own mark at the response's left edge
    s.poly([(rx0 - 9, py0 - 10), (rx0 - 1, py0 - 6.5), (rx0 - 9, py0 - 3)], fill=PLAY, closed=True)
    # headers on the glass
    s.text(rx0, y0 + 17, "RESPONSE NOW", 11.5, GLASS_INK, SANS, 600, track=0.1)
    s.text(x1 - 8, y0 + 17, "NOTCHES", 11.5, TEAL, SANS, 600, "end", track=0.08)
    lx = gx0
    s.text(lx, y0 + 17, "SWEEP", 11.5, GLASS_INK, SANS, 600, track=0.1)
    lx += 66
    s.line(lx, y0 + 12, lx + 16, y0 + 12, TEAL, 2)
    s.text(lx + 21, y0 + 17, "Left", 11, GLASS_INK, SANS, 500)
    lx += 84
    s.line(lx, y0 + 12, lx + 16, y0 + 12, TEAL_R, 1.0, op=0.55)
    s.text(lx + 21, y0 + 17, "Right: 90° ahead", 11, GLASS_INK, SANS, 500)
    lx += 150
    s.rect(lx, y0 + 7, 40, 9, 1, fill=s.lin([(0, "#100c08"), (0.5, "#1e1008"), (0.71, "#4a260d"), (0.86, "#a8581e"), (1, "#ffcc92")], 0, 0, 1, 0))
    s.text(lx + 46, y0 + 17, "Level −30 … +12 dB", 11, GLASS_INK, SANS, 500)
    lx += 180
    s.line(lx - 14, y0 + 7, lx - 14, y0 + 18, "#ffffff", 1, op=0.18)
    s.text(lx, y0 + 17, "0.30 Hz · 2 cycles shown", 11, "#ffd2a0", MONO, 500)
    return dict(gx0=gx0, mx1=mx1, rx0=rx0, rx1=rx1, py0=py0, py1=py1)


def logv(x, lo, hi):
    return math.log(x / lo) / math.log(hi / lo)


def screws(s, x0, y0, x1, y1, m=11):
    for x, y in ((x0 + m, y0 + m), (x1 - m, y0 + m), (x0 + m, y1 - m), (x1 - m, y1 - m)):
        screw(s, x, y, 4.2, SCREW)


def plate(s, x0, y0, x1, y1, speckle=False):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, 7, fill="#000", op=SHADE)
    if speckle:  # the plate in the same matte powder coat as the box (Material::Matte)
        s.rect(x0, y0, x1 - x0, y1 - y0, 7, fill=s.grain(PLATE, SPECK, n=900, size=90, seed=31, rmax=0.75, op=0.5))
    s.rect(x0, y0, x1 - x0, y1 - y0, 7, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.04), 0.55 if speckle else 1),
                                                    (1, mix(PLATE, "#000000", 0.06), 0.55 if speckle else 1)]),
           stroke=EDGE, sw=1)
    s.line(x0 + 7, y0 + 0.8, x1 - 7, y0 + 0.8, "#ffffff", 0.8, op=0.08)


# ------------------------------------------------------------------ A
def range_scale(s, x0, x1, y):
    """The sweep's range printed on the plate: a 20 Hz … 20 kHz log rule with the Low–High
    span lit, the same span the bound lines mark on the glass."""
    fx = lambda f: x0 + math.log10(f / 20) / 3 * (x1 - x0)
    s.text(x0, y - 9, "RANGE", 11, DIM, SANS, 600, track=0.1)
    s.text(x1, y - 9, "20 Hz … 20 kHz", 11, DIM, SANS, 500, "end")
    s.rect(x0, y, x1 - x0, 5, 2.5, fill=mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06),
           stroke=WELL_EDGE, sw=0.6)
    s.rect(fx(LO), y, fx(HI) - fx(LO), 5, 2.5, fill=ACC)
    for f in (20, 100, 1000, 10000, 20000):
        s.line(fx(f), y + 7, fx(f), y + 10, SCALE, 1)


WB = 566  # the wells' baseline on the plate


def cell(s, cx, r, v, label, val, unit, default=0.0, marks=None, ticks=11, dim=False, hero=False, ww=60,
         stepped=False):
    cy = WB - 16 - r
    if dim:  # a control that does nothing now: the knob itself recedes, its words stay legible
        s.open(op=0.55)
    knob_soft(s, cx, cy, r, v, default, ticks=ticks, marks=marks, dim=dim, stepped=stepped)
    if dim:
        s.close()
        if FLOOR:  # the off knob's rim stays lit: faded, but its size still reads
            s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    lift = 26 if marks else 18
    klabel(s, cx, cy - r - lift, label, 11.5 if hero else 11, dim=dim)
    value_well(s, cx, WB, val, unit, w=ww + (12 if hero else 0), dim=dim)
    return cy


def option_a(theme="slate"):
    global FLOOR, SECTION, MARK_FS
    use(theme)
    FLOOR, SECTION, MARK_FS = 11.0, 11.5, 11.0
    s = frame(UNIT, DECK, theme=theme)
    lift(s)
    s.rect(0, 38, W, H - 62, fill=coat(s))
    # the glass in its bezel
    if THEME == "night":  # Night: the tube's amber light spills round the bezel
        s.rect(8, 40, W - 16, 332, 10, fill=AMBER, op=0.30, filt=glow(s, 7))
    s.rect(14, 46, W - 28, 320, 7, fill=mix(DECK, "#000000", 0.35), stroke=EDGE, sw=1)
    display(s, 22, 54, W - 22, 358)
    # the plate
    plate(s, 14, 376, W - 14, 610, speckle=True)
    if THEME == "night":  # and falls on the plate's top edge
        s.rect(15, 377, W - 30, 70, 6, fill=s.lin([(0, AMBER, 0.10), (1, AMBER, 0.0)]))
    screws(s, 14, 376, W - 14, 610)
    secs = [(34, 466, "Sweep"), (484, 766, "Notches"), (784, 902, "Circuit"), (920, 1206, "Depth")]
    for x0, x1, title in secs:
        stripe_title(s, x0 + 8, 402, title, x1 - x0 - 8)
    for x in (475, 775, 911):
        s.line(x, 396, x, 598, RULE, 1, op=0.8)
    # SWEEP: Rate the hero; clock, shape, edge, stereo beside it
    cell(s, 106, 42, logv(RATE, 0.02, 10), "Rate", "0.30", "Hz", default=logv(0.5, 0.02, 10), hero=True,
         marks=[(0, "0.02"), (logv(0.1, 0.02, 10), "0.1"), (logv(1, 0.02, 10), "1"), (1, "10")], ticks=13)
    s.text(198, 426, "CLOCK", 11, LABEL, SANS, 600, track=0.12)
    pills(s, 300, 411, 162, 22, ["Free", "Sync"], 0)
    s.text(198, 458, "SHAPE", 11, LABEL, SANS, 600, track=0.12)
    for i in range(6):
        shape_key(s, 300 + i * 27.6, 443, 24.5, 22, i, on=i == 0)
    cell(s, 262, 20, 0.30, "Edge", "30", "%", dim=True, ww=56)
    s.text(262, WB + 36, "Stepped shapes only", 10, DIM, SANS, 500, "middle")
    cell(s, 392, 20, 0.5, "Stereo", "90", "°", ww=56)
    # STAGES: the stepped rotary, Low, High
    marks = [((n - 2) / 10, str(n) if n % 2 == 0 else "") for n in range(2, 13)]
    cell(s, 546, 32, 0.2, "Stages", "4", "", marks=marks, ticks=0, stepped=True, ww=46)
    s.text(546, WB + 36, "2 notches", 10, DIM, SANS, 500, "middle")
    cell(s, 654, 22, logv(LO, 20, 2000), "Low", "100", "Hz", default=logv(200, 20, 2000), ww=58)
    cell(s, 730, 22, logv(HI, 500, 16000), "High", "3.5", "kHz", default=logv(2000, 500, 16000), ww=58)
    range_scale(s, 622, 762, 438)
    # CIRCUIT: Classic / Lamp vibe, Intensity (Lamp vibe only)
    vswitch(s, 789, 414, 108, 48, ["Classic", "Lamp vibe"], 0)
    cell(s, 843, 20, 1.0, "Intensity", "100", "%", dim=True, ww=56)
    s.text(843, WB + 36, "Lamp vibe only", 10, DIM, SANS, 500, "middle")
    # TONE: Feedback the hero, Mix, Output
    cell(s, 992, 42, 0.5 + 0.5 * FB / 0.95, "Feedback", "+50", "%", default=0.5, hero=True,
         marks=[(0, "−95"), (0.5, ""), (1, "+95")], ticks=13)
    cell(s, 1100, 28, 0.5, "Mix", "50", "%", ww=56)
    cell(s, 1176, 20, 0.5 - 3.8 / 48, "Output", "−3.8", "dB", default=0.5, ww=58)
    return s


# ------------------------------------------------------------------ B
def response_window(s, x0, y0, x1, y1):
    """B's VFD window: the response now, frequency across, the sweep's travel bracketed."""
    s.rect(x0, y0, x1 - x0, y1 - y0, 6, fill=VFD, stroke="#000", sw=2)
    gx0, gx1, gy0, gy1 = x0 + 40, x1 - 14, y0 + 28, y1 - 26

    def fx(f):
        return gx0 + math.log10(f / F_LO) / math.log10(F_HI / F_LO) * (gx1 - gx0)

    def gy(g):
        return gy0 + (G_HI - g) / (G_HI - G_LO) * (gy1 - gy0)

    for g in (-24, -12, 0, 12):
        s.line(gx0, gy(g), gx1, gy(g), "#ffffff", 0.6, op=0.16 if g == 0 else 0.07)
        s.text(gx0 - 6, gy(g) + 3.5, f"{g:+d}" if g else "0", 9.5, AXIS, MONO, 400, "end")
    for f, lab in ((50, "50"), (100, "100"), (500, "500"), (1000, "1k"), (5000, "5k"), (10000, "10k")):
        s.line(fx(f), gy0, fx(f), gy1, "#ffffff", 0.6, op=0.07)
        s.text(fx(f), gy1 + 15, lab, 9.5, AXIS, MONO, 400, "middle")
    # the notches' travel (Low to High) as a band
    s.rect(fx(LO), gy0, fx(HI) - fx(LO), gy1 - gy0, 0, fill=TEAL, op=0.07)
    for f in (LO, HI):
        s.line(fx(f), gy0, fx(f), gy1, BOUND, 1, dash="5 4", op=0.9)
    fc = fc_at(CYCLES * T_NOW)
    pts = []
    for j in range(301):
        f = F_LO * (F_HI / F_LO) ** (j / 300)
        g = max(G_LO, min(G_HI, gain_db(f, fc)))
        pts.append((fx(f), gy(g)))
    s.poly([(gx0, gy1)] + pts + [(gx1, gy1)], fill=s.lin([(0, AMBER, 0.32), (1, AMBER, 0.04)]), closed=True)
    s.poly(pts, stroke=AMBER, sw=1.8)
    for f in notches(fc):
        s.poly([(fx(f), gy1 - 2), (fx(f) - 4, gy1 + 5), (fx(f) + 4, gy1 + 5)], fill=TEAL, closed=True)
    s.text(gx0, y0 + 17, "RESPONSE NOW", 10, GLASS_INK, SANS, 600, track=0.1)
    s.text(gx1, y0 + 17, "LOW 100 Hz · HIGH 3.5 kHz", 10, "#ffd2a0", MONO, 500, "end")


def footswitch(s, cx, cy, on_left=True):
    s.circle(cx, cy + 2, 30, fill="#000", op=0.5, filt=s.shadow(3, 3, 0.5))
    s.circle(cx, cy, 30, fill=s.lin([(0, "#e9ecef"), (1, "#5f646b")]))
    s.circle(cx, cy, 24, fill=s.rad([(0, "#ffffff"), (0.5, "#bfc4ca"), (1, "#6d737a")], cx=0.4, cy=0.35))
    for i in range(10):
        a = 2 * math.pi * i / 10
        s.line(*pt(cx, cy, 16, a), *pt(cx, cy, 22, a), "#7a8088", 1, op=0.7)


def option_b():
    use("slate")
    s = frame(UNIT, DECK, theme="slate")
    s.rect(0, 38, W, H - 62, fill=coat(s))
    # the pedal: a real orange powder-coated box
    ex0, ey0, ex1, ey1 = 34, 50, 784, 604
    s.rect(ex0, ey0 + 4, ex1 - ex0, ey1 - ey0, 20, fill="#000", op=0.5, filt=s.shadow(4, 6, 0.6))
    box = s.grain("#c4621f", "#e08a45", n=900, size=80, seed=5, rmax=0.8, op=0.35)
    s.rect(ex0, ey0, ex1 - ex0, ey1 - ey0, 20, fill=box, stroke="#5a2a0c", sw=1.5)
    s.rect(ex0, ey0, ex1 - ex0, ey1 - ey0, 20, fill=s.lin([(0, "#ffffff", 0.10), (0.4, "#ffffff", 0.0),
                                                            (1, "#000000", 0.18)]))
    for x, y in ((ex0 + 18, ey0 + 18), (ex1 - 18, ey0 + 18), (ex0 + 18, ey1 - 18), (ex1 - 18, ey1 - 18)):
        screw(s, x, y, 5, "#9aa0a6")
    response_window(s, 70, 76, 748, 262)
    INKO, DIMO = "#1c0f07", "#3a1c08"
    for cx, lab, v, val, unit, d, marks in (
            (178, "RATE", logv(RATE, 0.02, 10), "0.30", "Hz", logv(0.5, 0.02, 10),
             [(0, "0.02"), (logv(1, 0.02, 10), "1"), (1, "10")]),
            (409, "FEEDBACK", 0.5 + 0.5 * FB / 0.95, "+50", "%", 0.5, [(0, "−95"), (0.5, ""), (1, "+95")]),
            (640, "MIX", 0.5, "50", "%", 0.0, [(0, "0"), (0.5, ""), (1, "100")])):
        s.text(cx, 298, lab, 13, INKO, SANS, 700, "middle", track=0.16)
        old = (ACC, SCALE, PLATE)
        globals().update(ACC="#2a1206", SCALE=DIMO, PLATE="#c4621f")
        knob_soft(s, cx, 358, 46, v, d, ticks=13, marks=marks)
        globals().update(ACC=old[0], SCALE=old[1], PLATE=old[2])
        value_well(s, cx, 424, val, unit, w=76)
    # bottom: stages rotary, the wordmark, the circuit footswitch
    s.text(150, 478, "STAGES", 11.5, INKO, SANS, 700, "middle", track=0.14)
    globals().update(SCALE=DIMO, PLATE="#c4621f")
    knob_soft(s, 150, 528, 28, 0.2, ticks=0, stepped=True,
              marks=[((n - 2) / 10, str(n) if n % 2 == 0 else "") for n in range(2, 13)])
    use("slate")
    s.text(409, 528, "PHASIS", 40, INKO, SANS, 300, "middle", track=0.32)
    s.rect(319, 540, 180, 2.5, 1, fill=INKO)
    s.text(409, 560, "PHASE SHIFTER · 2–12 STAGES", 10, DIMO, SANS, 600, "middle", track=0.14)
    led(s, 640, 474, 4.5, True, hue="#ffcf6a")
    s.text(624, 478, "CLASSIC", 10.5, INKO, SANS, 700, "end", track=0.1)
    s.text(656, 478, "LAMP VIBE", 10.5, DIMO, SANS, 600, "start", track=0.1)
    footswitch(s, 640, 532)
    # the side panel
    px0, px1 = 800, 1216
    plate(s, px0, 50, px1, 604)
    screws(s, px0, 50, px1, 604)
    stripe_title(s, px0 + 20, 86, "Sweep", 370)
    s.text(px0 + 20, 126, "CLOCK", 11, LABEL, SANS, 600, track=0.12)
    pills(s, px0 + 120, 111, 160, 22, ["Free", "Sync"], 0)
    s.text(px0 + 20, 166, "SHAPE", 11, LABEL, SANS, 600, track=0.12)
    for i in range(6):
        shape_key(s, px0 + 120 + i * 32, 151, 28, 22, i, on=i == 0)
    global WB
    WB = 318
    cell(s, px0 + 74, 26, logv(LO, 20, 2000), "Low", "100", "Hz", default=logv(200, 20, 2000), ww=62)
    cell(s, px0 + 208, 26, logv(HI, 500, 16000), "High", "3.5", "kHz", default=logv(2000, 500, 16000), ww=62)
    cell(s, px0 + 342, 26, 0.3, "Edge", "30", "%", dim=True, ww=62)
    stripe_title(s, px0 + 20, 384, "Stereo and lamp", 370)
    WB = 540
    cell(s, px0 + 74, 26, 0.5, "Stereo", "90", "°", ww=62)
    cell(s, px0 + 208, 26, 1.0, "Intensity", "100", "%", dim=True, ww=62)
    cell(s, px0 + 342, 26, 0.5 - 3.8 / 48, "Output", "−3.8", "dB", default=0.5, ww=62)
    s.text(px0 + 208, WB + 36, "Lamp vibe only", 10, DIM, SANS, 500, "middle")
    WB = 566
    return s


# ------------------------------------------------------------------ checks, words, sheets
def pairs():
    trough = mix(PILL, "#000000", 0.25 if THEME != "paper" else 0.06)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim note on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("lit pill word", ON_INK, ACC, "text"), ("unlit pill word", LABEL, trough, "text"),
        ("section name on plate", LABEL, PLATE, "text"),
        ("knob arc on plate", ACC, PLATE, "ui"), ("knob scale on plate", SCALE, PLATE, "ui"),
        ("pointer on rubber", "#f4eee8", BODY, "ui"), ("rubber body on plate", BODY, PLATE, "decor"),
        ("stripe on plate", ACC, PLATE, "ui"), ("chosen shape glyph", ON_INK, ACC, "ui"),
        ("shape glyph", LABEL, trough, "ui"), ("printed rule", RULE, PLATE, "decor"),
        ("plate on coat", PLATE, COAT[0], "decor"),
        ("glass scale words", AXIS, VFD, "text"), ("glass legend words", GLASS_INK, VFD, "text"),
        ("bound tag words", "#e5c9a6", "#1d130c", "text"), ("bound tag value", "#fff3e4", "#1d130c", "text"),
        ("notch label", TEAL, VFD, "text"), ("rate readout on glass", "#ffd2a0", VFD, "text"),
        ("left notch on the 0 dB glow", TEAL, "#4a260d", "ui"), ("right notch ghost (decor: Stereo printed in the legend)",
                                                                 mix("#4a260d", TEAL_R, 0.4), "#4a260d", "decor"),
        ("bound line on the glow", mix("#4a260d", BOUND, 0.9), "#4a260d", "ui"),
        ("range span on its trough", ACC, trough, "ui"), ("knob's lit rim on the plate", RIM, PLATE, "ui"), ("range value on plate", LABEL, PLATE, "text"),
        ("off knob's words (Edge, Intensity)", DIM, PLATE, "text"),
        ("response curve on its pane", AMBER, "#120c08", "ui"), ("playhead on the glow", mix("#4a260d", PLAY, 0.85),
                                                                 "#4a260d", "ui"),
    ]


TEXT = dict(
    hoy_es="La silueta de la familia: «frecuencia de las etapas en dos ciclos» (dos senos) arriba, la respuesta "
           "aparte, y tres tarjetas con perillas pequeñas; la tarjeta «Etapas y barrido» medio vacía. No se ve "
           "lo que hace un phaser: muescas que suben y bajan por el espectro.",
    piel_es="Se conserva: pintura en polvo naranja mate de pedal de los 70, pantalla fluorescente (VFD), perillas "
            "de goma blanda, interruptores de píldora, franja naranja bajo cada nombre, tornillos; acento naranja, "
            "muescas en turquesa.",
    A_es="Una sola imagen enlazada: el mapa del barrido (tiempo → , frecuencia ↑; el nivel como un brillo ámbar "
         "dibujado en vectores, bandas de nivel que siguen el barrido, y las muescas como carriles turquesa que suben y bajan entre Low y High; el canal derecho punteado, 90° "
         "adelante) y, a su lado y sobre el MISMO eje de frecuencia, la respuesta ahora (ganancia →) con sus "
         "muescas nombradas (895 Hz, 5.2 kHz). Low y High son líneas que cruzan las dos y se arrastran. Debajo, una "
         "sola placa de pedal: Rate y Feedback como protagonistas; Stages como selector de pasos impreso 2…12 (con "
         "«2 notches»); Low, High; Classic / Lamp vibe e Intensity (apagada en Classic: «Lamp vibe only»); Mix y "
         "Output. Placa de pintura en polvo naranja tostado con su moteado; Range impreso con el tramo Low–High; "
         "Classic / Lamp vibe en un solo interruptor; las perillas que no actúan se apagan («Stepped shapes only», "
         "«Lamp vibe only»). Night con luz propia: el tubo derrama ámbar sobre el bisel y la placa, las muescas y "
         "los arcos brillan.",
    B_es="Un pedal de verdad: una caja naranja con tornillos, ventana VFD con la respuesta ahora, tres perillas de "
         "goma enormes (Rate, Feedback, Mix), el selector de etapas, el nombre grabado y el circuito en un "
         "pulsador de pie con su piloto; lo demás en un panel lateral.",
    why_es="A enseña el phaser en una imagen (las muescas que barren y dónde están ahora) y usa todo el ancho; B "
           "tiene muchísima personalidad pero la pantalla cuenta menos y deja medio frontal a la decoración.",
    fault_en="the family silhouette (two LFO cycles + cards), a half-empty Stages card; the sweep and the notches "
             "never meet in one picture",
    A_en="«Barrido» — a sweep map (time across, frequency up, notches as teal lanes on an amber glow) linked on one "
         "frequency axis to the response now; Low/High bound lines through both; one stomp plate with Rate and "
         "Feedback as heroes and a stepped Stages rotary",
    B_en="«Pedal» — a literal orange stomp box: VFD response window, three huge rubber knobs, stages rotary, a "
         "footswitch for Classic/Lamp vibe; the rest on a side panel",
    why_en="A shows what a phaser does (notches sweeping, and where they are now) in one linked picture; B is "
           "charming but its display says less and half its face is decoration",
)


PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["the approved A as first drawn: sweep map linked to the response now, one plate"],
         still=["sweep map is a raster picture", "Night only a step from Slate",
                "Classic / Lamp vibe as two loose pills", "Edge dimmed with no reason given",
                "rate readout crowds RESPONSE NOW", "notch tags run off the glass",
                "empty band above Low / High", "response pane's right third empty", "plate flat"]),
    dict(n=2, lenses=(4, 4, 5, 5, 4), score=8.8,
         changed=["sweep map in vectors: each level band is the fc curve shifted (exact, not traced)",
                  "Night: amber spill round the bezel, phosphor bloom on notches and curve, glowing arcs and "
                  "lit pills, darker plate", "one vertical Classic / Lamp vibe switch",
                  "«Stepped shapes only» under Edge"],
         still=["rate readout crowds RESPONSE NOW", "notch tags off the glass", "empty band in Notches",
                "plate flat", "response pane half empty"]),
    dict(n=3, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["readout joins the legend («0.30 Hz · 2 cycles shown»)", "notch tags inside the glass",
                  "Range rule printed in Notches, Low–High span lit", "response pane −30 … +6 dB: the curve fills it",
                  "burnt-orange speckled powder-coat plate (Slate)", "Mix larger, Edge / Stereo r 20",
                  "bands at 1 dB"],
         still=["Edge and Intensity barely read as off in Paper"]),
    dict(n=4, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["off controls' knobs recede to 55 % in every theme, their words stay at full contrast",
                  "200 % crops no longer cut the readout or Range"],
         still=["the map is busy where the solid left and dashed right notch lanes cross (four times a "
                "cycle); the only cure found drops the right channel, which hides Stereo, so it stays"]),
    dict(n=5, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["checked the map against the response: lanes and response share one fc(t) and "
                  "notches = fc·tan((2k−1)·90°/N); measured on the board, the left lanes cross the playhead at "
                  "y 132 / 195 = 5.2 kHz / 895 Hz, the response notches at y 132.2 / 195.5 (within a pixel)",
                  "rings on the left lanes where they cross the playhead, so the match reads at a glance",
                  "integrator's rescore of L on the house text rule"],
         still=["axis numbers, knob scales and glass captions at 9.5–10 px (house minimum): L 4",
                "the map is busy where the solid left and dashed right lanes cross; the cure hides Stereo"]),
    dict(n=6, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["right lanes a quiet ghost (1 px, 40 %, no dash) passing under the left lanes",
                  "left lanes cased in near-black, so the ghost breaks where they cross and the eye "
                  "follows the left", "legend «Left» · «Right: 90° ahead» (the right lane peaks a quarter "
                  "cycle earlier)", "judged calm at 100 % and 200 % in Slate, Paper and Night"],
         still=["axis numbers, knob scales and glass captions at 9.5–10 px (house minimum): L 4"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every word, number and unit at >= 11 px (A only; B keeps its sizes): Hz and time axes, the "
                  "response's dB axis, the legend, notch tags, Low/High tags, knob scale numbers, units, pills, "
                  "captions under values; section names and glass headers at 11.5 px",
                  "re-spaced: legend steps from measured widths (Spanish «Derecha: 90° adelante» fits), notch "
                  "gutter 74 px, knob numbers set further out for their size",
                  "Range's «100 Hz – 3.5 kHz» dropped (the Low and High wells say it); the rule's span "
                  "«20 Hz … 20 kHz» printed instead",
                  "checked in the SVGs: no font-size under 11 in any theme; 200 % crops cut nothing"],
         still=[]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["measured with measure2 in all three themes. Covered data: the HIGH/LOW tags sat on the glow "
                  "and lanes (4 words, 2 boxes); they are now in a tag column left of the frequency labels, on "
                  "the lines they name -> none. The glow bands now end at the map's edge (before, their shapes "
                  "ran outside it under the clip)",
                  "knobs: visible 0 px on every knob (dark rubber on the dark plate) -> a 1.4 px lit rim "
                  "(4.5:1 on the plate, in pairs()); visible now 84 Rate, 84 Feedback, 64 Stages, 56 Mix, "
                  "44 Low, 44 High, 40 Edge, 40 Stereo, 40 Output, 40 Intensity (36 before: r 18 -> 20); "
                  "off knobs keep their lit rim",
                  "density: 20 items in the Sweep cluster (Clock, six shape keys, Edge, Stereo) against a "
                  "median of 3.5: earned (one selector and its two modifiers), left as is"],
         still=[]),
]


def main():
    for th in ("slate", "paper", "night"):
        tag = "A" if th == "slate" else f"A-{th}"
        print(save(option_a(th), UNIT, tag))
    print(save(option_b(), UNIT, "B"))
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, None, DIRS, details=[
        ("slate", (14, 46, 800, 366), "Slate: el mapa del barrido, Low y High"),
        ("slate", (796, 46, 1236, 366), "Slate: la respuesta ahora, sobre el mismo eje"),
        ("paper", (14, 376, 620, 610), "Paper: Rate, reloj, formas, Stages"),
        ("night", (606, 376, 1226, 610), "Night: Range, circuito, Feedback, Mix, Output"),
    ], note="Misma ventana (1240 × 640) y mismo marco real; solo se redibuja el cuerpo. B se muestra en Slate.")


if __name__ == "__main__":
    main()
