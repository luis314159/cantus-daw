"""Tonus (real-time auto-tuner, 1000 × 640) — round 51 faces, third batch (design only).

Its skin kept (kit/skin/tone.rs TONUS): a vocal booth's glass — magenta behind smoked glass
(Material::Glass), the pitch drawn on chart paper (Display::Paper: light in every theme, as
today), the sung pitch in teal, soft rubber knobs (KnobShape::Soft), lamps (SwitchShape::Lamp),
a stripe (Plate::Stripe).

A «Cabina» (pick): the chart is the unit — sung (teal) and out (magenta) over note lanes; the
    keyboard on its left edge *is* the per-note control (a lamp per key: target, removed, left
    alone), so the Notes card is gone; beside it the booth's window, a smoked-glass tuner with
    the note big, a needle arc (sung, out) and the reference pitch; below, one deck: Targets,
    Retune (Speed the hero, scale printed from «Hard» to natural, Amount), Expression
    (Humanise, Flex, Vibrato), Voice (Formants, Throat, Transpose).
B «Afinador»: a chromatic tuner circle as the hero (the twelve notes round it, the scale lit,
    removed notes crossed, the needle on the sung note), a short pitch strip under it, the
    controls in two side columns.
"""
import math

from common3 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "tonus"
NAME_ES = "Tonus (afinación)"
DIRS = {"A": "«Cabina»", "B": "«Afinador»"}
PICK = "A"
W, H = 1000, 640

# The chart paper is light in every theme (the skin's display), a step dimmer at night.
THEMES = {
    "slate": dict(GLOW=0, CASE=("#2c1626", "#3a1d32", "#1e0f1a"), PLATE="#2f1929", PLATE_EDGE="#12070f",
                  LABEL="#f3dcea", DIM="#d0a9c0", INK="#fff3f9", ACC="#f06bb0", ACC_T="#ff86c2",
                  TEAL="#4fd6cc", STRIPE="#f06bb0", WELL="#12070e", WELL_EDGE="#000000",
                  BODY="#2a1c25", RIM="#a57c93", SCALE="#d9b4c9", TRACK="#4a2c40", KEY="#3d2436",
                  KEY_INK="#f3dcea", KEY_ON_INK="#22091a", SHADE=0.45, PAPER="#f4f0e6",
                  GLASS="#1a0b16", GLASS_EDGE="#5c3a50"),
    "paper": dict(GLOW=0, CASE=("#e9d9e2", "#f3e6ed", "#dcc6d2"), PLATE="#f2e6ec", PLATE_EDGE="#b993a8",
                  LABEL="#3b1630", DIM="#6c4560", INK="#22091a", ACC="#b0246c", ACC_T="#9c1c5e",
                  TEAL="#4fd6cc", STRIPE="#b0246c", WELL="#fdf8fb", WELL_EDGE="#a98a9b",
                  BODY="#3d2a36", RIM="#3d2a36", SCALE="#5e3a52", TRACK="#d8bfcc", KEY="#e6d2dd",
                  KEY_INK="#3b1630", KEY_ON_INK="#ffffff", SHADE=0.14, PAPER="#f7f3ea",
                  GLASS="#1e0d19", GLASS_EDGE="#8f6a80"),
    "night": dict(GLOW=2.4, CASE=("#170910", "#22101b", "#0e0509"), PLATE="#1a0b15", PLATE_EDGE="#000000",
                  LABEL="#ebd2e0", DIM="#c19bb1", INK="#fbeef5", ACC="#f06bb0", ACC_T="#ff86c2",
                  TEAL="#4fd6cc", STRIPE="#d95a9c", WELL="#0a0308", WELL_EDGE="#000000",
                  BODY="#1f141b", RIM="#93697f", SCALE="#c9a3b9", TRACK="#3b2133", KEY="#2c1726",
                  KEY_INK="#ebd2e0", KEY_ON_INK="#22091a", SHADE=0.55, PAPER="#e4ded0",
                  GLASS="#12060f", GLASS_EDGE="#4a2c40"),
}
# On the paper: the out in a deep magenta, the sung in a deep teal (both ≥ 3:1 on the paper).
OUT_INK, SUNG_INK = "#b3175f", "#137a74"
PAPER_INK, PAPER_DIM = "#3a2230", "#6b5160"
LANE_TARGET, LANE_REMOVED, GRIDC = "#f3d5e2", "#e2dfdc", "#b9cfe0"
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The unit's state on the boards (today's shot): Scale, A minor, Speed 25 ms, Amount 100 %;
# by hand G removed and E left alone; the singer on B3, 10 ct flat, the shift +9 ct.
NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
# 1 target, 2 removed, 3 left alone (bypassed)
STATE = {0: 1, 1: 2, 2: 1, 3: 2, 4: 3, 5: 1, 6: 2, 7: 2, 8: 2, 9: 1, 10: 2, 11: 1}
LOW, NL = 48, 20  # the lanes in view: C3 … G4 (the sung range; the column scrolls for the rest)


# ------------------------------------------------------------------ parts
def case(s):
    """Smoked magenta glass (Material::Glass): a deep ground, one diagonal sheen."""
    s.rect(0, 38, W, H - 62, fill=s.lin([(0, CASE[1]), (0.5, CASE[0]), (1, CASE[2])], x2=0.3, y2=1))
    sheen = s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.3), (1, "#ffffff", 0)], x2=1, y2=0.35)
    s.rect(0, 38, W * 0.45, H - 62, fill=sheen)


def panel(s, x, y, w, h, r=7):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.07))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10)


def title(s, x, y, w, text, size=12):
    """A section name over the booth's stripe (Plate::Stripe): the word, then a magenta
    light strip to the section's end."""
    s.text(x, y, text, size, LABEL, SANS, 600, track=0.14, upper=True)
    tx = x + tw(text.upper(), size, SANS, 600, 0.14) + 10
    s.rect(tx, y - 5, x + w - tx, 2, 1, fill=STRIPE, op=0.85)


def soft(s, cx, cy, r, v, default=0.0, ticks=11, labels=None, fs=11, words=None):
    """A soft rubber knob (KnobShape::Soft): a matte body with a satin rim that stands off the
    plate, a soft cap, a lit dot for the pointer; the value as a magenta arc on a track."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = labels is not None and labels[i] != ""
        x0, y0 = pt(cx, cy, r + 6, a)
        x1, y1 = pt(cx, cy, r + (11 if big else 9), a)
        s.line(x0, y0, x1, y1, SCALE, 1.3 if big else 1)
        if big:
            hw = tw(labels[i], fs, MONO, 500) / 2
            lx, ly = pt(cx, cy, r + 16 + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.4, a)
            s.text(lx, ly + fs * 0.36, labels[i], fs, SCALE, MONO, 500, "middle")
    s.path(arc(cx, cy, r + 3, ang(0), ang(1)), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 3, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.16)), (0.7, BODY), (1, mix(BODY, "#000000", 0.3))],
                                   cx=0.42, cy=0.32, r=0.75))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.74, fill=s.rad([(0, mix(BODY, "#ffffff", 0.12)), (1, mix(BODY, "#000000", 0.12))],
                                          cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.56, ang(v))
    s.circle(px, py, max(2.4, r * 0.075), fill=ACC_T)


def vwell(s, cx, y, w, value, unit, size=12.5, h=22):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw = tw(value, size, MONO, 500)
        uw = tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.5, value, size, INK, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.5, value, size, INK, MONO, 500, "middle")


def menu(s, x, y, w, value, h=26):
    """A menu field: a well with its value and a chevron."""
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    s.text(x + 10, y + h / 2 + 4.5, value, 12.5, INK, SANS, 500)
    cx, cy = x + w - 13, y + h / 2
    s.poly([(cx - 4.5, cy - 2), (cx, cy + 3), (cx + 4.5, cy - 2)], stroke=DIM, sw=1.5)


def lamp_key(s, x, y, w, h, label, on, size=11.5):
    """A lamp key (SwitchShape::Lamp): the key, a lamp in it, lit magenta when chosen."""
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.09)), (1, mix(KEY, "#000000", 0.18))]),
           stroke=PLATE_EDGE, sw=0.9)
    s.line(x + 4, y + 1.2, x + w - 4, y + 1.2, "#ffffff", 0.8, op=0.14)
    lx, ly = x + 12, y + h / 2
    if on:
        s.circle(lx, ly, 7, fill=ACC, op=0.25)
        s.circle(lx, ly, 3.6, fill=s.rad([(0, "#ffffff"), (0.4, ACC_T), (1, ACC)], cx=0.4, cy=0.35))
    else:
        s.circle(lx, ly, 3.6, fill=mix(KEY, "#000000", 0.45), stroke="#000", sw=0.6)
    s.text(x + 22 + (w - 22) / 2, y + h / 2 + 4, label, size, KEY_INK, SANS, 600 if on else 500, "middle")


def cell(s, cx, top, label, r, v, value, unit, default=0.0, ticks=11, labels=None, size=11.5):
    """Label over the knob, the value in a well under it: one unit."""
    s.text(cx, top, label, size, LABEL, SANS, 600, "middle", track=0.10, upper=True)
    ky = top + 22 + r
    soft(s, cx, ky, r, v, default, ticks, labels)
    vwell(s, cx, ky + r + 12, max(70, r * 1.9), value, unit)
    return ky


# ------------------------------------------------------------------ the chart
def lane_y(y1, lane, m):
    return y1 - (m - LOW + 0.5) * lane


def trace_points(X, Y):
    """Four phrases over the last three seconds: sung and out, in MIDI notes (float)."""
    sung, out = [], []

    def seg(t0, t1, f_s, f_o, n=90):
        ps, po = [], []
        for i in range(n + 1):
            t = t0 + (t1 - t0) * i / n
            ps.append((X(t), Y(f_s(t, i / n))))
            po.append((X(t), Y(f_o(t, i / n))))
        sung.append(ps)
        out.append(po)

    # A3 held, sung 15 ct flat; out on A3
    seg(-2.62, -2.05, lambda t, u: 57 - 0.15 + 0.03 * math.sin(14 * t), lambda t, u: 57 + 0.01 * math.sin(14 * t))
    # C4 with a wide vibrato; out keeps a little of it (25 ms)
    seg(-1.86, -1.24, lambda t, u: 60 + 0.38 * math.sin(2 * math.pi * 5.2 * t),
        lambda t, u: 60 + 0.16 * math.sin(2 * math.pi * 5.2 * t - 0.5))
    # D4 rising to E4 (E left alone: the out lets the sung through there)
    def glide(t, u):
        return 62 + 2 * (0.5 - 0.5 * math.cos(math.pi * min(1, max(0, (u - 0.2) / 0.5))))

    def glide_out(t, u):
        g = glide(t, u)
        return 62 if g < 63.0 else g
    seg(-1.10, -0.62, glide, glide_out)
    # B3 now, sung 10 ct flat with a vibrato; out on B3, a trace of it left
    seg(-0.50, 0.0, lambda t, u: 59 - 0.10 + 0.22 * math.sin(2 * math.pi * 5.6 * t),
        lambda t, u: 59 - 0.01 + 0.06 * math.sin(2 * math.pi * 5.6 * t - 0.6))
    return sung, out


def chart(s, x, y, w, h, keys_w=74, legend=True, low=None, nl=None, caps=0):
    """Chart paper: the note lanes B2 … B4, the keyboard on the left edge (each key's lamp is
    that pitch class's state), the time grid, sung and out."""
    global LOW
    keep = LOW
    LOW = low if low is not None else keep
    nl = nl or NL
    lane = h / nl
    x0 = x + keys_w
    # the sheet, its edge
    s.rect(x - 4, y - 4 - caps, w + 8, h + 8 + 2 * caps, 6, fill="#000", op=0.35, filt=s.shadow(2, 3, 0.5))
    s.rect(x - 4, y - 4 - caps, w + 8, h + 8 + 2 * caps, 6, fill=mix(PAPER, "#000000", 0.18))
    s.rect(x, y - caps, w, h + 2 * caps, 3, fill=PAPER)
    if caps:  # the key column scrolls: a cap at each end, ▲ more above, ▼ more below
        for cy0, up in ((y - caps, True), (y + h, False)):
            s.rect(x, cy0 + 0.5, keys_w - 2, caps - 1, 1.5, fill="#e7e1e5", stroke="#8f8088", sw=0.6)
            kc, m_ = x + keys_w / 2 - 1, cy0 + caps / 2
            d = -1 if up else 1
            s.poly([(kc - 5, m_ - 2.5 * d), (kc, m_ + 2.5 * d), (kc + 5, m_ - 2.5 * d)], fill=PAPER_INK, closed=True)
    for m in range(LOW, LOW + nl):
        st = STATE[m % 12]
        yy = lane_y(y + h, lane, m) - lane / 2
        if st == 1:
            s.rect(x0, yy, w - keys_w, lane, fill=LANE_TARGET)
        elif st == 2:
            s.rect(x0, yy, w - keys_w, lane, fill=LANE_REMOVED, op=0.75)
        else:  # left alone: plain paper between two dashed rules
            s.line(x0, yy + 0.5, x + w, yy + 0.5, PAPER_DIM, 1, dash="4 4", op=0.7)
            s.line(x0, yy + lane - 0.5, x + w, yy + lane - 0.5, PAPER_DIM, 1, dash="4 4", op=0.7)
        if m % 12 == 0:  # each C: an octave line
            s.line(x0, yy + lane, x + w, yy + lane, "#9db4c6", 1)
    # the time grid: 0.25 s minor, 1 s major
    X = lambda t: x0 + 8 + (x + w - 14 - x0 - 8) * (t + 3.0) / 3.0
    for k in range(0, 13):
        tt = -3.0 + k * 0.25
        s.line(X(tt), y, X(tt), y + h, GRIDC, 1.2 if k % 4 == 0 else 0.6, op=0.9 if k % 4 == 0 else 0.6)
    # the keyboard: one key per lane; black keys dark; the lamp at the key's right end
    for m in range(LOW, LOW + nl):
        pc = m % 12
        st = STATE[pc]
        yy = lane_y(y + h, lane, m) - lane / 2
        black = "#" in NOTES[pc]
        kf = "#2b2128" if black else "#fbfaf7"
        s.rect(x, yy + 0.5, keys_w - 2, lane - 1, 1.5, fill=kf, stroke="#8f8088", sw=0.6)
        name = f"{NOTES[pc]}{m // 12 - 1}"
        ink = "#f4eef1" if black else PAPER_INK
        big = lane >= 15
        if lane >= 12 or pc == 0:
            s.text(x + 8, yy + lane / 2 + 4.2, name, 11.5 if big else 11, ink, MONO, 500 if pc not in (0,) else 600)
        lx, ly = x + keys_w - 15, yy + lane / 2
        if lane < 12:
            continue
        rr = 4.4 if big else 3.4
        if st == 1:
            s.circle(lx, ly, rr, fill=OUT_INK if not black else "#ff7cbd")
        elif st == 2:
            c = "#c9bfc6" if black else "#6b5160"
            s.line(lx - rr, ly - rr, lx + rr, ly + rr, c, 1.6)
            s.line(lx - rr, ly + rr, lx + rr, ly - rr, c, 1.6)
        else:
            s.circle(lx, ly, rr, fill="none", stroke="#c9bfc6" if black else PAPER_INK, sw=1.5)
    s.line(x0, y, x0, y + h, "#8f8088", 1)
    Y = (lambda base: (lambda m: lane_y(y + h, lane, m - LOW + base)))(LOW) if False else None
    lo_now = LOW
    Y = lambda m: y + h - (m - lo_now + 0.5) * lane
    LOW = keep
    # the note now: its lane marked at the right edge
    yb = Y(59)
    s.rect(x + w - 6, yb - lane / 2, 6, lane, fill=OUT_INK)
    sung, out = trace_points(X, Y)
    data_open(s)
    for ps in sung:
        s.poly(ps, stroke=SUNG_INK, sw=1.6)
    for po in out:
        s.poly(po, stroke=OUT_INK, sw=2.4)
    data_close(s)
    return X, Y, lane


def tuner(s, x, y, w, h):
    """The booth's window: smoked glass, the note lit magenta, the needle arc."""
    s.rect(x - 4, y - 4, w + 8, h + 8, 8, fill=GLASS_EDGE)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, mix(GLASS, "#ffffff", 0.05)), (1, GLASS)]))
    s.rect(x + 3, y + 3, w - 6, h * 0.4, 5, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0)]))
    s.rect(x + 1.5, y + 1.5, w - 3, h - 3, 5, fill="none", stroke=ACC, sw=1, op=0.45)
    cx = x + w / 2
    s.text(cx, y + 24, "NOTE SUNG", 11.5, "#d6aec5", SANS, 600, "middle", track=0.14)
    if True:  # the lit note's glow (the kit's light recipe), stronger at night
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-50%" y="-50%" width="200%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW + 3}"/></filter>')
        s.raw(f'<text x="{cx:.2f}" y="{y + 82:.2f}" font-family="{SANS}" font-size="56" font-weight="600" '
              f'fill="{ACC}" text-anchor="middle" filter="url(#{gid})" opacity="{0.9 if GLOW else 0.55}">B3</text>')
    s.text(cx, y + 82, "B3", 56, "#ff9fd0", SANS, 600, "middle")
    # the needle arc: −50 … +50 ct
    acx, acy, ar = cx, y + 196, 84
    a0, a1 = math.radians(-150), math.radians(-30)
    A = lambda ct: a0 + (a1 - a0) * (ct + 50) / 100
    s.path(arc(acx, acy, ar, a0, a1), stroke="#5a3a50", sw=8, extra=' stroke-linecap="butt"')
    s.path(arc(acx, acy, ar, A(-5), A(5)), stroke="#3fbf8a", sw=8, extra=' stroke-linecap="butt"', op=0.75)
    for ct in range(-50, 51, 10):
        p0 = pt(acx, acy, ar + 6, A(ct))
        p1 = pt(acx, acy, ar + (13 if ct % 25 == 0 else 10), A(ct))
        s.line(*p0, *p1, "#d6aec5", 1.3 if ct % 25 == 0 else 1)
        if abs(ct) == 50:
            lx, ly = pt(acx, acy, ar + 24, A(ct))
            s.text(lx, ly + 4, "0" if ct == 0 else f"{ct:+d}", 11, "#d6aec5", MONO, 500, "middle")
    data_open(s)
    for ct, col, sw_, r0 in ((-10, TEAL, 2.2, 0.18), (-1, "#ff7cbd", 3.2, 0.12)):
        p0 = pt(acx, acy, ar * r0, A(ct))
        p1 = pt(acx, acy, ar + 3, A(ct))
        s.line(*p0, *p1, col, sw_)
    data_close(s)
    s.circle(acx, acy, 6, fill="#3a2433", stroke="#7a5a6e", sw=1)
    s.text(acx, acy + 22, "cents from B3", 11, "#d6aec5", SANS, 500, "middle")
    # the readings: one row each, label left, value right
    ry = y + h - 140
    rows = (("SUNG", "−10 ct", TEAL), ("OUT", "−1 ct", "#ff7cbd"), ("SHIFT", "+9 ct", None))
    for i, (k, v, col) in enumerate(rows):
        yy = ry + i * 22
        if col:
            s.rect(x + 16, yy - 5, 14, 3, 1, fill=col)
        s.text(x + 36, yy, k, 11.5, "#e3c3d5", SANS, 600, track=0.1)
        s.text(x + w - 16, yy, v, 12.5, "#fff1f8", MONO, 500, "end")
    s.line(x + 14, y + h - 72, x + w - 14, y + h - 72, "#4a2c40", 1)
    for i, (k, v, u) in enumerate((("REFERENCE A4", "440", "Hz"), ("TRANSPOSE", "0", "st"))):
        yy = y + h - 60 + i * 28
        s.text(x + 16, yy + 15.5, k, 11.5, "#e3c3d5", SANS, 600, track=0.08)
        wx = x + w - 14 - 74
        well(s, wx, yy, 74, 22, 3, ground="#07020a", edge="#000000")
        s.line(wx + 3, yy + 0.8, wx + 71, yy + 0.8, "#000000", 1, op=0.6)
        s.text(wx + 74 - 26, yy + 15.5, v, 12.5, "#fff1f8", MONO, 500, "end")
        s.text(wx + 74 - 22, yy + 15.5, u, 11, "#d6aec5", SANS, 500)


# ------------------------------------------------------------------ A
def head(s, x, y):
    """The chart's head: where the targets come from, the key and the scale — the choices
    about *which* notes sit on the chart they choose."""
    s.text(x, y + 18, "TARGETS", 11.5, LABEL, SANS, 600, track=0.12)
    kx = x + tw("TARGETS", 11.5, SANS, 600, 0.12) + 12
    for k, on in (("Scale", True), ("MIDI notes", False), ("MIDI melody", False)):
        kw = 22 + tw(k, 11.5, SANS, 600) + 14
        lamp_key(s, kx, y, kw, 26, k, on)
        kx += kw + 5
    kx += 16
    s.text(kx, y + 18, "KEY", 11.5, LABEL, SANS, 600, track=0.12)
    kx += tw("KEY", 11.5, SANS, 600, 0.12) + 10
    menu(s, kx, y, 54, "A")
    kx += 54 + 16
    s.text(kx, y + 18, "SCALE", 11.5, LABEL, SANS, 600, track=0.12)
    kx += tw("SCALE", 11.5, SANS, 600, 0.12) + 10
    menu(s, kx, y, 744 - kx, "Minor")


def legend(s, x, y):
    """The lane states, under the keyboard's column (the traces are named in the tuner)."""
    lx = x
    for kind, word in (("dot", "Target"), ("x", "Removed"), ("ring", "Left alone")):
        if kind == "dot":
            s.circle(lx + 4, y - 4, 3.6, fill=ACC_T)
        elif kind == "x":
            s.line(lx + 1, y - 7, lx + 7, y - 1, LABEL, 1.5)
            s.line(lx + 1, y - 1, lx + 7, y - 7, LABEL, 1.5)
        else:
            s.circle(lx + 4, y - 4, 3.6, fill="none", stroke=LABEL, sw=1.4)
        s.text(lx + 14, y, word, 11.5, LABEL, SANS, 500)
        lx += 14 + tw(word, 11.5, SANS, 500) + 20
    return lx


def small(s, cx, top, label, v, value, unit, default=0.0, r=20):
    s.text(cx, top, label, 11.5, LABEL, SANS, 600, "middle", track=0.08, upper=True)
    soft(s, cx, top + 38, r, v, default=default, ticks=0)
    vwell(s, cx, top + 38 + r + 10, 68, value, unit)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[0], theme=theme)
    case(s)
    head(s, 24, 48)
    cx_, cy_, cw, ch = 24, 94, 720, 320
    X, Y, lane = chart(s, cx_, cy_, cw, ch, caps=12)
    lx = legend(s, cx_, cy_ + ch + 34)
    for t, lab in ((-2, "−2 s"), (-1, "−1 s"), (0, "now")):
        s.text(X(t), cy_ + ch + 34, lab, 11, DIM, MONO, 500, "middle" if t else "end")
    # the note now points into the booth's window
    yb = Y(59)
    s.poly([(cx_ + cw + 5, yb - 5), (cx_ + cw + 12, yb), (cx_ + cw + 5, yb + 5)], fill=ACC_T, closed=True)
    tuner(s, 762, 48, 214, 382)
    # the deck: how the correction sounds
    py, ph = 452, 160
    panel(s, 14, py, 972, ph)
    # RETUNE: Speed the hero, its scale from Hard (0 ms) to natural; Amount beside it
    title(s, 30, py + 24, 268, "Retune")
    scx, scy = 104, py + 92
    s.text(scx, py + 44, "SPEED", 11.5, LABEL, SANS, 600, "middle", track=0.10)
    soft(s, scx, scy - 2, 38, math.sqrt(25 / 400), ticks=0, labels=None)
    for v, word, anchor in ((0.0, "Hard", "end"), (1.0, "Natural", "start")):
        ex, ey = pt(scx, scy - 2, 38 + 12, ang(v))
        s.text(ex + (2 if anchor == "end" else -2), ey + 12, word, 11, SCALE, SANS, 500, anchor)
    vwell(s, scx, scy + 44, 70, "25", "ms")
    acx = 238
    s.text(acx, py + 44, "AMOUNT", 11.5, LABEL, SANS, 600, "middle", track=0.10)
    soft(s, acx, scy, 26, 1.0, ticks=5, labels=None)
    vwell(s, acx, scy + 44, 70, "100", "%")
    s.line(314, py + 36, 314, py + ph - 14, "#000", 1, op=0.35)
    # EXPRESSION: what of the singer is kept
    title(s, 330, py + 24, 176, "Expression")
    small(s, 374, py + 50, "Humanise", 0.0, "0", "%")
    small(s, 464, py + 50, "Flex", 0.0, "0", "ct")
    s.line(520, py + 36, 520, py + ph - 14, "#000", 1, op=0.35)
    # VIBRATO: the singer's, and one made
    title(s, 536, py + 24, 226, "Vibrato")
    small(s, 576, py + 50, "Singer's", 0.5, "0", "%", default=0.5)
    small(s, 652, py + 50, "Depth", 0.0, "0", "ct")
    small(s, 728, py + 50, "Rate", 3 / 8, "5.0", "Hz", default=3 / 8)
    s.line(776, py + 36, 776, py + ph - 14, "#000", 1, op=0.35)
    # VOICE
    title(s, 790, py + 24, 180, "Voice")
    s.text(790, py + 50, "FORMANTS", 11.5, LABEL, SANS, 600, track=0.10)
    lamp_key(s, 790, py + 60, 84, 28, "Keep", True)
    lamp_key(s, 790, py + 94, 84, 28, "Follow", False)
    small(s, 926, py + 50, "Throat", 0.5, "0.0", "st", default=0.5)
    return s


def pairs():
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("knob scale on plate", SCALE, PLATE, "text"), ("knob arc on plate", ACC, PLATE, "ui"),
        ("knob rim on plate", RIM, PLATE, "ui"), ("key word", KEY_INK, KEY, "text"),
        ("lamp lit on key", ACC, KEY, "ui"),
        ("chart lane name", PAPER_INK, PAPER, "text"), ("lane name on target lane", PAPER_INK, LANE_TARGET, "text"),
        ("black key name", "#f4eef1", "#2b2128", "text"),
        ("out trace on paper", OUT_INK, PAPER, "ui"), ("sung trace on paper", SUNG_INK, PAPER, "ui"),
        ("out trace on target lane", OUT_INK, LANE_TARGET, "ui"), ("sung on removed lane", SUNG_INK, LANE_REMOVED, "ui"),
        ("tuner note", "#ff9fd0", GLASS, "text"), ("tuner words", "#e3c3d5", GLASS, "text"),
        ("tuner values", "#fff1f8", GLASS, "text"), ("tuner scale", "#d6aec5", GLASS, "text"),
        ("sung needle", TEAL, GLASS, "ui"), ("out needle", "#ff7cbd", GLASS, "ui"),
        ("stripe on case", STRIPE, CASE[0], "decor"),
        ("legend word on case", LABEL, CASE[0], "text"),
    ]


def option_b():
    """«Afinador»: the twelve notes round a dial, the needle on the sung note; a pitch strip
    and the controls in two columns."""
    use("slate")
    s = frame(UNIT, CASE[0])
    case(s)
    cx, cy, R = 250, 318, 196
    s.circle(cx, cy, R + 14, fill=GLASS_EDGE)
    s.circle(cx, cy, R + 8, fill=s.rad([(0, mix(GLASS, "#ffffff", 0.06)), (1, GLASS)]))
    for pc in range(12):
        a = math.radians(-90 + pc * 30)
        st = STATE[pc]
        x0, y0 = pt(cx, cy, R - 34, a)
        col = "#ff7cbd" if st == 1 else "#8a6a7d"
        s.circle(x0, y0, 22, fill=mix(GLASS, col, 0.22 if st == 1 else 0.08), stroke=col, sw=1.5)
        s.text(x0, y0 + 5, NOTES[pc], 15, "#fff1f8" if st == 1 else "#b996aa", SANS, 600, "middle")
        mx, my = pt(cx, cy, R - 4, a)
        if st == 2:
            s.line(mx - 4, my - 4, mx + 4, my + 4, "#b996aa", 1.5)
            s.line(mx - 4, my + 4, mx + 4, my - 4, "#b996aa", 1.5)
        elif st == 3:
            s.circle(mx, my, 4, fill="none", stroke="#e3c3d5", sw=1.4)
        else:
            s.circle(mx, my, 4, fill="#ff7cbd")
    data_open(s)
    a = math.radians(-90 + 11 * 30 - 3)
    x1, y1 = pt(cx, cy, R - 62, a)
    s.line(cx, cy, x1, y1, TEAL, 3)
    a = math.radians(-90 + 11 * 30 - 0.3)
    x1, y1 = pt(cx, cy, R - 62, a)
    s.line(cx, cy, x1, y1, "#ff7cbd", 4)
    data_close(s)
    s.circle(cx, cy, 62, fill=GLASS, stroke=GLASS_EDGE, sw=2)
    s.text(cx, cy + 6, "B3", 40, "#ff9fd0", SANS, 600, "middle")
    s.text(cx, cy + 30, "−10 ct", 12.5, TEAL, MONO, 500, "middle")
    # the strip: one octave, the last two seconds
    chart(s, 488, 60, 488, 220, keys_w=60, low=47, nl=25)
    panel(s, 488, 300, 488, 306)
    title(s, 504, 326, 456, "Correction")
    for i, (k, on) in enumerate((("Scale", True), ("MIDI notes", False), ("MIDI melody", False))):
        lamp_key(s, 504 + i * 150, 340, 144, 28, k, on)
    menu(s, 504, 380, 120, "A")
    menu(s, 634, 380, 326, "Minor")
    s.text(580, 440, "SPEED", 11.5, LABEL, SANS, 600, "middle", track=0.1)
    soft(s, 580, 490, 34, 0.25, ticks=0)
    vwell(s, 580, 536, 70, "25", "ms")
    for i, (lab, val, unit) in enumerate((("Amount", "100", "%"), ("Humanise", "0", "%"), ("Flex", "0", "ct"),
                                          ("Vibrato", "0", "%"))):
        small(s, 690 + i * 72, 440, lab, 1.0 if i == 0 else 0.0, val, unit)
    return s


TEXT = dict(
    hoy_es="La pantalla de afinación ocupa la ventana, pero el panel de la nota a su derecha flota (palabras "
           "sueltas, un medidor diminuto); abajo, un teclado de notas apretado en su tarjeta y solo dos perillas "
           "pequeñas; humanizar, tolerancia, vibrato, formantes, transposición y A4 escondidos tras «Más».",
    piel_es="Se conserva: el cristal de una cabina de voz — magenta tras cristal ahumado, la afinación dibujada en "
            "papel milimetrado, la voz cantada en turquesa, perillas de goma blanda, teclas con piloto, una franja.",
    A_es="El papel es la unidad: lo cantado (turquesa) y lo que sale (magenta) sobre los carriles de nota; el teclado "
         "del borde izquierdo ES el control de cada nota (un piloto por tecla: objetivo, quitada, sin corregir), así "
         "desaparece la tarjeta Notas. Encima, de dónde salen los objetivos, la tónica y la escala. A su lado la "
         "ventana de la cabina: un afinador de cristal ahumado con la nota grande, una aguja (cantada y corregida) en "
         "cents, el desplazamiento, la referencia A4 y la transposición. Abajo, una placa: Reafinación (Velocidad "
         "protagonista, de «Dura» a natural, y Cantidad), Expresión, Vibrato (el del cantante y uno creado) y Voz "
         "(formantes, garganta). Nada queda escondido.",
    B_es="Un afinador cromático como protagonista: las doce notas en círculo (la escala encendida, las quitadas "
         "tachadas), la aguja en la nota cantada; una tira de afinación pequeña y los controles en una tarjeta.",
    why_es="A enseña la corrección en el tiempo y deja cada nota a un clic sobre su carril; B es vistosa pero el "
           "círculo dice menos que el papel y deja fuera la mitad de los controles.",
    fault_en="the chart fills the window but the note panel beside it floats; a cramped keyboard card and two small "
             "knobs; humanise, flex, vibrato, formants, transpose and A4 hidden behind More",
    A_en="«Booth»: the chart is the unit (sung teal, out magenta over note lanes); its left-edge keyboard is the "
         "per-note control (a lamp per key: target, removed, left alone) so the Notes card goes; targets, key and "
         "scale on the chart's head; a smoked-glass tuner window (the note big, a cents needle for sung and out, the "
         "shift, A4 and transpose); one deck: Retune (Speed the hero, Hard to natural; Amount), Expression, Vibrato "
         "(singer's and made), Voice; nothing hidden",
    B_en="«Tuner»: a chromatic circle as the hero (scale lit, removed crossed, the needle on the sung note), a "
         "short pitch strip, the controls in one card",
    why_en="the correction seen in time with every note one click away on its lane; B says less and leaves half "
           "the controls out",
)

# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the chart with its keyboard as the per-note control, a tuner window, one deck"],
         still=["Speed's scale labels ran into its title and the lamp keys out of their section",
                "Targets, key and scale belong to the chart, not the deck", "the tuner's 0 label sat on the needles",
                "Transpose missing"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["Targets (lamp keys), Key and Scale moved to the chart's head: what chooses the notes sits over "
                  "the notes; the lane legend under the keyboard; the traces named by the tuner's swatches",
                  "The deck is only how it sounds: Retune (Speed hero 76 px, «Hard» … «Natural» printed at its "
                  "ends; Amount 52 px), Expression, Vibrato (singer's, depth, rate), Voice (Formants keys, Throat)",
                  "Tuner: ±50 at the ends only (the in-tune band marks 0); A4 and Transpose as its last rows",
                  "the note now points from its lane into the tuner"],
         still=["P: the booth's glass reads flat — the window wants its lit edge and the note its glow",
                "Spanish: Humaniz­ar beside Tolerancia 4 px apart; the Scale menu 5 px short for «Menor armónica»"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["The tuner window lit: a magenta inner edge, the note's glow in every theme (stronger at night)",
                  "Sheens as gradients (the hard-edged polygons showed at 200 %)",
                  "Expression's knobs 90 px apart, Vibrato's 76 (Spanish short forms Prof., Velocidad fit); the "
                  "head's gaps 16 px so «Menor armónica» fits"],
         still=["at 200 %: Speed's top tick touched its title"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Speed's scale is its two printed ends (Hard, Natural) on the track: no tick under the title; "
                  "titles of the two heroes up 4 px",
                  "Measured (measure2) in Slate, Paper and Night: no word or box over data; knobs visible Speed 76, "
                  "Amount 52, the seven others 40 px (satin rim 1.4 px on the rubber); smallest text 11 px; the "
                  "densest 200 × 200 is the chart's keyboard column (32 items against a median of 4): one key, "
                  "its name and its lamp per lane — the per-note control itself, earned"],
         still=["Nothing more known to change on the board; in code: the keys' lamps take a click (target / "
                "removed) and a right-click (left alone) as today's Notes card does, and the tuner's needle "
                "stops at rest (ADR 0106)"]),
    dict(n=5, lenses=(5, 5, 4, 4, 5), score=9.2,
         changed=["Review (the coordinator, 2026-12-20) — row 4's 10 withdrawn: two octaves at 13 px a lane left "
                  "much empty paper and drew the traces small; each key's lamp a small target; A4 and Transpose "
                  "printed in the tuner, not fields"],
         still=["fit the chart to the sung range with a scroll cue", "lamps as comfortable targets",
                "A4 and Transpose as wells"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The chart shows C3 … G4 (the sung range, every pitch class in view) at 16 px a lane: the "
                  "traces read a third larger, the lane names 11.5 px, the lamps 8.8 px across in a 72 × 15 key",
                  "The key column scrolls for the notes out of view: a cap at each end with ▲ / ▼ (the paper "
                  "sheet grows 12 px either side to hold them, the time grid stays on the lanes)",
                  "A4 and Transpose are recessed wells in the tuner (value bright, unit dimmed), the readings "
                  "moved up to make room; legend, time row and deck re-laid 8 px lower",
                  "Inventory checked against tonus.rs: src, key, scale, speed, amount, human, flex, vib, vdepth, "
                  "vrate, formant, throat, trans, a4 and n0–n11 are all controls on the face",
                  "Measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs visible Speed 76, "
                  "Amount 52, seven at 40; densest 200 × 200 the key column, 26 items against a median of 4 (the "
                  "per-note control, earned; was 32)"],
         still=["Nothing more known to change on the board; in code: the lamps' click / right-click as today's "
                "Notes card, the column's scroll (and it follows the sung note), the needle stops at rest "
                "(ADR 0106)"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 40, 400, 440), "Slate: el teclado de notas y lo cantado"),
                     ("slate", (600, 40, 990, 440), "Slate: la ventana de la cabina"),
                     ("paper", (14, 440, 520, 612), "Paper: reafinación y expresión"),
                     ("night", (500, 440, 990, 612), "Night: vibrato y voz")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
