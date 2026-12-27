"""Rota (the rotary speaker, 1260 × 700) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/side.rs ROTA, the Walnut colourway): a walnut cabinet (Material::Wood),
the rotors drawn in phosphor on dark glass (Display::Phosphor), the horn in steel blue and the
drum in coral, numbered dial knobs (KnobShape::Dial), rockers (SwitchShape::Rocker), a badge
(Plate::Badge), screws, wide tracked capitals.

A «Media luna» (pick): the organist's half-moon switch is the hero — a black half disc on the
    walnut cheek, its lever tipped to Slow, Stop or Fast, the notes' rocker beside it. Under it
    two rev counters, horn and drum, each needle at its speed now (computed from the ramps'
    law) between the slow and fast marks its two knobs set. In the middle the cabinet seen from
    above: the horn and the drum turning, each with the arc it swept in the last tenth of a
    second (so slow and fast read at a glance, and the drum lagging after a switch), the two
    microphones as handles on the distance rings with their angle printed. At the right the
    ramps — speed against time since the switch, from the law — with the ramp knob and the
    times; under them the cabinet and the mix.
B «Mueble»: the cut-away cabinet kept as the hero, larger: the horn and the drum inside, the
    speeds on its plinth, the switch as three rockers above, the knobs in two columns.

The state drawn: Slow thrown 1.5 s ago from Fast (the horn already down to 44 rpm, the drum
still at 143 and falling), ramp 1.00 ×, notes switch on, microphones 120° at 60 cm, balance
0 dB, back closed, drive 0 %, mix 100 %, output +3.6 dB (the shot's Chorale).
"""
import math

from common4 import frame, standard_sheets, data_open, data_close, tw
import common4 as _c4
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "rota"
NAME_ES = "Rota (altavoz rotatorio)"
DIRS = {"A": "«Media luna»", "B": "«Mueble»"}
PICK = "A"
W, H = 1260, 700
TOP, BOT = 38, 676


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c4.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The phosphor glass is dark in every theme.
GLASS = "#081219"
GLASS_HI = "#0e1d28"
PGRID = "#16303f"
PGRID_HI = "#21465a"
P_INK = "#d4e6f0"
P_DIM = "#93b0c2"
HORN = "#a9c8de"
DRUM = "#f07a68"
HORN_HI = "#e4f1fb"
DRUM_HI = "#ffc2b6"

THEMES = {
    "slate": dict(GLOW=0, WOOD=("#6a4429", "#3f2715"), GRAIN="#2a170a", PLATE="#4a3222", EDGE="#1a0e06",
                  INK="#fbf1e6", LABEL="#f2e2cf", DIM="#d4bba1", ACC="#a9c8de", ACC_T="#cfe2f0",
                  WELL="#1a0f08", WELL_EDGE="#000000", BODY="#1d1510", RIM="#b59a80", SCALE="#e2cdb5",
                  RULE="#7a5a40", SHADE=0.45, SCREW="#b7a089", ROCK="#2a1d14", ROCK_ON="#d8c3a8",
                  MOON=("#2a2420", "#0d0a08"), MOON_INK="#efe3d2", CASE="#2b1c10"),
    "paper": dict(GLOW=0, WOOD=("#e9d3bb", "#d6b896"), GRAIN="#b48e68", PLATE="#f1e2d0", EDGE="#a88566",
                  INK="#2a1608", LABEL="#3a2414", DIM="#6a4a30", ACC="#2f5d80", ACC_T="#244b69",
                  WELL="#fbf4ec", WELL_EDGE="#a8876a", BODY="#2a1d14", RIM="#2a1d14", SCALE="#5a3d26",
                  RULE="#c4a283", SHADE=0.14, SCREW="#8d7660", ROCK="#e6d2bc", ROCK_ON="#3a2414",
                  MOON=("#2a2420", "#0d0a08"), MOON_INK="#efe3d2", CASE="#e3cbb0"),
    "night": dict(GLOW=2.2, WOOD=("#4a2e1b", "#25160b"), GRAIN="#160b04", PLATE="#33221a", EDGE="#0a0502",
                  INK="#f6ebdf", LABEL="#ead8c4", DIM="#c9ae93", ACC="#a0c0d8", ACC_T="#c6dcec",
                  WELL="#0f0805", WELL_EDGE="#000000", BODY="#160f0b", RIM="#a3876d", SCALE="#d8c1a7",
                  RULE="#5e432f", SHADE=0.55, SCREW="#9c8670", ROCK="#21160f", ROCK_ON="#cdb79c",
                  MOON=("#211c19", "#080605"), MOON_INK="#e6d9c7", CASE="#1c1209"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
# cantus_dsp::rota: each rotor's speed glides to its target, a first-order lag with its own
# time constants up and down (Herrera, Hanson & Abel), scaled by the ramp knob.
HSLOW, HFAST, DSLOW, DFAST = 40.32, 423.36, 36.0, 357.3
H_UP, H_DOWN, D_UP, D_DOWN = 0.161, 0.321, 4.127, 1.371
RAMP = 1.0
SINCE = 1.5   # seconds since Slow was thrown


def speed(t, start, target, tau):
    return target + (start - target) * math.exp(-t / (tau * RAMP))


HORN_NOW = speed(SINCE, HFAST, HSLOW, H_DOWN)
DRUM_NOW = speed(SINCE, DFAST, DSLOW, D_DOWN)


# ------------------------------------------------------------------ parts
def wood(s, x, y, w, h, r=0, seed=3, vertical=False):
    """Walnut (Material::Wood): a warm gradient and its grain, long wavy lines."""
    s.rect(x, y, w, h, r, fill=s.lin([(0, WOOD[0]), (1, WOOD[1])], x2=1 if not vertical else 0, y2=0 if not vertical else 1))
    import random
    rnd = random.Random(seed)
    cp = s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>')
    s.open(clip=cp)
    n = int((w if vertical else h) / 7)
    for i in range(n):
        if vertical:
            x0 = x + (i + rnd.random()) * w / n
            amp, per, ph = rnd.uniform(1, 4), rnd.uniform(90, 200), rnd.uniform(0, 6.3)
            pts = [(x0 + amp * math.sin(ph + yy / per * 6.28), yy) for yy in range(int(y), int(y + h) + 8, 8)]
        else:
            y0 = y + (i + rnd.random()) * h / n
            amp, per, ph = rnd.uniform(1, 4), rnd.uniform(90, 220), rnd.uniform(0, 6.3)
            pts = [(xx, y0 + amp * math.sin(ph + xx / per * 6.28)) for xx in range(int(x), int(x + w) + 8, 8)]
        s.poly(pts, stroke=GRAIN, sw=rnd.uniform(0.5, 1.6), op=rnd.uniform(0.15, 0.4))
    s.close()
    s.rect(x, y, w, h * 0.3, r, fill=s.lin([(0, "#ffffff", 0.06 if THEME != "paper" else 0.25), (1, "#ffffff", 0)]))


def panel(s, x, y, w, h, r=6, screws=True):
    """A walnut-framed plate (the cabinet's control board)."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.08))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.5)
    if screws:
        for sx, sy in ((x + 10, y + 10), (x + w - 10, y + 10), (x + 10, y + h - 10), (x + w - 10, y + h - 10)):
            screw(s, sx, sy, 3.4, SCREW)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.14, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.14, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w=None, size=12):
    """A section name: a steel-blue tab, wide capitals, a printed rule to the section's end."""
    s.rect(x, y - 10, 3, 12, 1, fill=ACC)
    caps(s, x + 9, y, text, size)
    if w:
        x0 = x + 9 + caps_w(text, size) + 10
        if x0 < x + w:
            s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        uw = tw(unit, 11, SANS, 500)
        vw = tw(value, size, MONO, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def dial(s, cx, cy, r, v, default=0.0, bipolar=False, numbers=("0", "10")):
    d = 0.5 if bipolar else default
    """A numbered dial knob (KnobShape::Dial): a bakelite body with a lit rim and a cream index
    line, the numbers 0–10 printed round it (the organ's), the value arc in steel blue."""
    for i in range(11):
        a = ang(i / 10)
        x0, y0 = pt(cx, cy, r + 4, a)
        x1, y1 = pt(cx, cy, r + (8 if i % 5 == 0 else 6.5), a)
        s.line(x0, y0, x1, y1, SCALE, 1.2 if i % 5 == 0 else 0.9)
        if numbers and i in (0, 10):
            lab = numbers[0] if i == 0 else numbers[1]
            hw = tw(lab, 11, SANS, 500) / 2
            lx, ly = pt(cx, cy, r + 10 + hw * 0.75, a)
            s.text(lx, ly + 12, lab, 11, SCALE, SANS, 500, "middle")
    if abs(v - d) > 1e-3:
        s.path(arc(cx, cy, r + 2, ang(min(v, d)), ang(max(v, d))), stroke=ACC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.2)), (0.7, BODY), (1, mix(BODY, "#000000", 0.3))],
                                   cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.62, fill="none", stroke="#000", sw=1, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.25, a)
    x1, y1 = pt(cx, cy, r - 3, a)
    s.line(x0, y0, x1, y1, "#f4e9d8", max(2.0, r * 0.09))
    if 0.01 < d < 0.99:
        # the kit's notch at the default (knob.rs paint_track), drawn over the arc
        n0, n1 = pt(cx, cy, r + 0.5, ang(d)), pt(cx, cy, r + 5, ang(d))
        s.line(*n0, *n1, INK, 1.8)


def knob_cell(s, cx, top, lab, v, val, unit, r=22, ww=64, bipolar=False, numbers=("0", "10"), default=None):
    caps(s, cx, top + 11, lab, 11, anchor="middle", track=0.08)
    ky = top + 18 + 10 + r
    # the default from cantus-core/src/fx/rota.rs; a knob at its default by default
    dial(s, cx, ky, r, v, default=v if default is None else default, bipolar=bipolar, numbers=numbers)
    vwell(s, cx, ky + r + 19, ww, val, unit)
    return ky


def rocker(s, x, y, w, h, labels, chosen, size=11.5):
    """A rocker (SwitchShape::Rocker): one bar pressed in on the chosen side, its word lit."""
    s.rect(x, y, w, h, 4, fill=mix(ROCK, "#000000", 0.35), stroke=EDGE, sw=1)
    half = w / len(labels)
    for i, lab in enumerate(labels):
        bx = x + i * half
        on = i == chosen
        g = s.lin([(0, mix(ROCK, "#000000", 0.25)), (1, mix(ROCK, "#ffffff", 0.10))]) if on else \
            s.lin([(0, mix(ROCK, "#ffffff", 0.14)), (1, mix(ROCK, "#000000", 0.15))])
        s.rect(bx + 2, y + 2, half - 4, h - 4, 3, fill=g)
        if on:
            s.rect(bx + 8, y + h - 6, half - 16, 2, 1, fill=ACC)
        s.text(bx + half / 2, y + h / 2 + size * 0.36 - (1 if on else 0), lab, size,
               INK if on else DIM, SANS, 600 if on else 500, "middle")


def bloom(s, pts, col):
    """Night only: the phosphor blooms — two wide, faint strokes under a trace (the kit's glow
    rings)."""
    if not GLOW:
        return
    for sw, op in ((10, 0.10), (5.5, 0.18)):
        s.poly(pts, stroke=col, sw=sw, op=op)


# ------------------------------------------------------------------ the half-moon switch
MOON_A = {0: -90.0, 1: -150.0, 2: -30.0}   # Stop up, Slow to the left, Fast to the right


def half_moon(s, cx, cy, R, chosen=1, words=("Stop", "Slow", "Fast")):
    """The organist's half-moon switch: a black half disc on a chrome rail, its paddle tipped
    to the chosen speed, the three words printed round it, the chosen one lit with a lamp."""
    # the chrome rail it pivots on
    s.rect(cx - R - 14, cy - 2, 2 * R + 28, 14, 5, fill=s.lin([(0, "#f1f2f3"), (0.5, "#9aa0a6"), (1, "#4c5157")]),
           stroke="#000", sw=0.6)
    # the half disc: glossy bakelite, its rim lit
    d = f"M{cx - R},{cy} A{R},{R} 0 0 1 {cx + R},{cy} Z"
    s.path(d, fill="#000", op=0.5, filt=s.shadow(4, 4, 0.6))
    s.path(d, fill=s.lin([(0, MOON[0]), (1, MOON[1])]))
    s.path(f"M{cx - R + 3},{cy - 1} A{R - 3},{R - 3} 0 0 1 {cx + R - 3},{cy - 1}", stroke="#ffffff", sw=1.2, op=0.18)
    s.path(f"M{cx - R * 0.8},{cy - R * 0.45} A{R * 0.9},{R * 0.9} 0 0 1 {cx + R * 0.1},{cy - R * 0.9}",
           stroke="#ffffff", sw=8, op=0.06)
    # the three positions as engraved notches on the rim
    for k, w in enumerate(words):
        a = math.radians(MOON_A[k])
        on = k == chosen
        lx, ly = pt(cx, cy, R - 40, a)
        s.text(lx, ly + 5, w.upper(), 14 if on else 13, HORN_HI if on else MOON_INK, SANS, 600, "middle", track=0.12,
               op=1 if on else 0.78)
    # the paddle: a cream lever from the pivot towards the chosen word
    a = math.radians(MOON_A[chosen])
    tip = pt(cx, cy, R * 0.34, a)
    s.line(cx, cy, *tip, "#000", 15, op=0.35)
    s.line(cx, cy, *tip, s.lin([(0, "#fbf3e4"), (1, "#bfae94")], x2=1, y2=1), 12)
    s.circle(*tip, 7, fill=s.rad([(0, "#ffffff"), (1, "#bfae94")], cx=0.35, cy=0.3))
    s.circle(cx, cy, 9, fill=s.rad([(0, "#f1f2f3"), (1, "#4c5157")], cx=0.35, cy=0.3), stroke="#000", sw=0.6)
    # the lamp of the chosen speed
    lx, ly = pt(cx, cy, R + 12, a)
    s.circle(lx, ly, 9, fill=s.rad([(0, HORN, 0.55), (1, HORN, 0)]))
    s.circle(lx, ly, 4, fill=s.rad([(0, "#ffffff"), (0.5, HORN), (1, "#4a6a82")]))


# ------------------------------------------------------------------ the rev counters
def rpm_t(rpm):
    return (math.log10(max(rpm, 20)) - math.log10(20)) / (math.log10(500) - math.log10(20))


def tach(s, cx, cy, R, name, now, slow, fast, col, hi):
    """A rev counter on the phosphor glass: log 20–500 rpm, the slow and fast marks the knobs
    set, the needle at the speed now; the number big under the pivot."""
    s.circle(cx, cy, R + 6, fill=s.lin([(0, mix(CASE, "#ffffff", 0.12)), (1, mix(CASE, "#000000", 0.4))]),
             stroke=EDGE, sw=1)
    s.circle(cx, cy, R, fill=s.rad([(0, GLASS_HI), (1, GLASS)]))
    a0, a1 = math.radians(150), math.radians(390)
    s.path(arc(cx, cy, R - 12, a0, a1), stroke=PGRID_HI, sw=1.2)
    for rpm in (20, 30, 50, 70, 100, 200, 300, 500):
        a = a0 + (a1 - a0) * rpm_t(rpm)
        major = rpm in (20, 50, 100, 200, 500)
        x0, y0 = pt(cx, cy, R - 12, a)
        x1, y1 = pt(cx, cy, R - (22 if major else 18), a)
        s.line(x0, y0, x1, y1, P_DIM, 1.3 if major else 0.9)
        if major:
            lx, ly = pt(cx, cy, R - 33, a)
            s.text(lx, ly + 4, str(rpm), 11, P_DIM, MONO, 500, "middle")
    # the slow and fast marks
    for v in (slow, fast):
        a = a0 + (a1 - a0) * rpm_t(v)
        p0, p1, p2 = pt(cx, cy, R - 4, a), pt(cx, cy, R - 11, a - 0.07), pt(cx, cy, R - 11, a + 0.07)
        s.poly([p0, p1, p2], fill=col, closed=True)
    # the swing between them, faint
    s.path(arc(cx, cy, R - 7, a0 + (a1 - a0) * rpm_t(slow), a0 + (a1 - a0) * rpm_t(fast)), stroke=col, sw=1.6,
           op=0.35)
    data_open(s)
    a0, a1 = math.radians(150), math.radians(390)
    a = a0 + (a1 - a0) * rpm_t(now)
    tip = pt(cx, cy, R - 10, a)
    bloom(s, [(cx, cy), tip], col)
    s.line(cx, cy, *tip, col, 2.6)
    data_close(s)
    s.circle(cx, cy, 6, fill=s.rad([(0, hi), (1, col)]))
    s.text(cx, cy + R * 0.42, name.upper(), 11.5, col, SANS, 600, "middle", track=0.16)
    nw = tw(f"{now:.0f}", 22, MONO, 500)
    s.text(cx - 12, cy + R * 0.42 + 24, f"{now:.0f}", 22, hi, MONO, 500, "middle")
    s.text(cx - 12 + nw / 2 + 4, cy + R * 0.42 + 24, "rpm", 11, P_DIM, SANS, 500)


# ------------------------------------------------------------------ the cabinet from above
SPREAD, DIST = 120.0, 60.0
H_ANG, D_ANG = 205.0, -35.0     # where the horn's mouth and the drum's scoop point now (screen °)


def ring_r(d, rc=96, rmax=178):
    return rc + 12 + (rmax - rc - 12) * math.log10(d / 10) / math.log10(30)


def glass(s, x, y, w, h, r=6):
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=s.lin([(0, mix(CASE, "#ffffff", 0.10)), (1, mix(CASE, "#000000", 0.4))]),
           stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.45, r=0.75))


def from_above(s, x, y, w, h):
    """The cabinet seen from above: the distance rings (log, 10 cm – 3 m), the cabinet, the drum
    and its scoop, the horn and its two bells, each with the arc it swept in the last 0.1 s
    (its speed now), the two microphones on their ring at their angle."""
    glass(s, x, y, w, h)
    cx, cy = x + w / 2, y + h / 2 - 6
    # each ring named on itself, up and to the right (clear of the cabinet), the ring parted round its word
    la = math.radians(-58)
    for d in (10, 30, 100, 300):
        rr = ring_r(d)
        lab = f"{d} cm"          # in the distance knob's unit, as today
        half = (tw(lab, 11, MONO, 500) / 2 + 5) / rr
        s.path(arc(cx, cy, rr, la + half, la - half + 2 * math.pi), stroke=PGRID_HI if d in (30, 100) else PGRID,
               sw=1, op=0.9)
        lx, ly = pt(cx, cy, rr, la)
        s.text(lx, ly + 4, lab, 11, P_DIM, MONO, 500, "middle")
    # the cabinet: walnut seen from above, its louvred front facing down
    cw, ch = 176, 150
    s.rect(cx - cw / 2, cy - ch / 2, cw, ch, 4, fill=mix(GLASS, "#6a4429", 0.35), stroke="#8a6448", sw=1.4)
    for k in range(9):
        xx = cx - cw / 2 + 14 + k * (cw - 28) / 8
        s.line(xx, cy + ch / 2 - 10, xx, cy + ch / 2 - 3, "#8a6448", 1.4)
    s.text(cx, cy + ch / 2 + 16, "FRONT", 11, P_DIM, SANS, 600, "middle", track=0.16)
    # the trails: the angle each rotor swept in the last 0.1 s
    h_sw = HORN_NOW / 60 * 360 * 0.1
    d_sw = DRUM_NOW / 60 * 360 * 0.1
    data_open(s)
    # the drum: a disc with its scoop's opening, a sector fan behind it
    dr = 58
    a1 = math.radians(D_ANG)
    a0 = math.radians(D_ANG - d_sw)
    s.path(f"M{cx},{cy} L{pt(cx, cy, dr, a0)[0]:.1f},{pt(cx, cy, dr, a0)[1]:.1f} "
           + arc(cx, cy, dr, a0, a1).replace("M", "L", 1) + " Z", fill=DRUM, op=0.22)
    s.circle(cx, cy, dr, fill="none", stroke=DRUM, sw=1.8)
    s.path(arc(cx, cy, dr - 6, a1 - 0.5, a1 + 0.5), stroke=DRUM_HI, sw=6)
    # the horn: one bell that speaks, a dummy on the other side; ghosts behind it
    hr = 84
    for k, op in ((3, 0.12), (2, 0.22), (1, 0.36)):
        a = math.radians(H_ANG - h_sw * k / 3)
        s.line(*pt(cx, cy, hr, a), *pt(cx, cy, -hr * 0.55, a), HORN, 3, op=op)
    a = math.radians(H_ANG)
    tip, back = pt(cx, cy, hr, a), pt(cx, cy, -hr * 0.55, a)
    bloom(s, [back, tip], HORN)
    bloom(s, [pt(cx, cy, dr, a1 + k * 0.1) for k in range(-6, 7)], DRUM)
    s.line(*back, *tip, HORN_HI, 4)
    bl, br = pt(tip[0], tip[1], 14, a + math.pi / 2), pt(tip[0], tip[1], 14, a - math.pi / 2)
    s.poly([pt(cx, cy, hr - 26, a), bl, br], fill=HORN_HI, closed=True)
    bl2, br2 = pt(back[0], back[1], 7, a + math.pi / 2), pt(back[0], back[1], 7, a - math.pi / 2)
    s.poly([pt(cx, cy, -hr * 0.55 + 14, a), bl2, br2], fill=HORN, closed=True, op=0.8)
    data_close(s)
    s.circle(cx, cy, 6, fill=GLASS, stroke=HORN_HI, sw=1.6)
    # the swept arcs named on the glass's top row
    # the microphones: on their ring at ±spread/2 from the front (down)
    rm = ring_r(DIST)
    ma = [math.radians(90 - SPREAD / 2), math.radians(90 + SPREAD / 2)]
    s.path(arc(cx, cy, rm, ma[0], ma[1]), stroke=P_DIM, sw=1.2, op=0.8, extra=' stroke-dasharray="4 4"')
    for k, a in enumerate(ma):
        mx, my = pt(cx, cy, rm, a)
        s.line(cx, cy, mx, my, P_DIM, 1, op=0.45)
        s.circle(mx, my, 12, fill=GLASS, stroke=P_INK, sw=1.6)
        s.circle(mx, my, 6.5, fill=s.rad([(0, "#ffffff"), (1, P_DIM)], cx=0.4, cy=0.35))
        s.text(mx + (18 if k == 0 else -18), my + 4, "R" if k == 0 else "L", 11.5, P_INK, SANS, 600,
               "start" if k == 0 else "end")
    # the two readings, named as today (rota.d.angle, rota.d.distance)
    parts = (("Angle", f"{SPREAD:.0f}°"), ("Distance", f"{DIST:.0f} cm"))
    ws = [caps_w(n_, 11, 0.08) + 6 + tw(v_, 12.5, MONO, 500) for n_, v_ in parts]
    xx = cx - (sum(ws) + 22) / 2
    for (n_, v_), w_ in zip(parts, ws):
        caps(s, xx, cy + rm + 20, n_, 11, fill=P_DIM, track=0.08)
        s.text(xx + caps_w(n_, 11, 0.08) + 6, cy + rm + 20, v_, 12.5, P_INK, MONO, 500)
        xx += w_ + 22
    s.text(x + 12, y + h - 12, "Trails: where each rotor was in the last 0.1 s", 11, P_DIM, SANS, 500)
    return cx, cy


# ------------------------------------------------------------------ the ramps
def ramps(s, x, y, w, h):
    """Speed against time since the switch (log both ways), from the law: the horn and the drum
    coming down to Slow (bold), going up to Fast (dashed, faint); a line at now."""
    glass(s, x, y, w, h)
    gx0, gx1, gy0, gy1 = x + 44, x + w - 14, y + 30, y + h - 32
    tx = lambda t: gx0 + (math.log10(t) + 2) / 3 * (gx1 - gx0)
    ry = lambda r: gy1 - (math.log10(r) - math.log10(25)) / (math.log10(500) - math.log10(25)) * (gy1 - gy0)
    for r in (30, 50, 100, 200, 400):
        s.line(gx0, ry(r), gx1, ry(r), PGRID_HI if r in (50, 100, 400) else PGRID, 0.8)
        s.text(gx0 - 6, ry(r) + 4, str(r), 11, P_DIM, MONO, 500, "end")
    for t, lab in ((0.01, "0.01"), (0.1, "0.1"), (1, "1"), (10, "10 s")):
        s.line(tx(t), gy0, tx(t), gy1, PGRID_HI, 0.8)
        s.text(tx(t), gy1 + 16, lab, 11, P_DIM, MONO, 500, "middle" if t not in (0.01, 10) else
               ("start" if t == 0.01 else "end"))
    s.text(gx0 - 6, gy0 - 12, "rpm", 11, P_DIM, SANS, 500, "end")
    # the legend, in the clear band above 500 rpm: solid = the ramp now, dashed = the other way
    lx, ly = gx0 + 6, gy0 - 10
    s.line(lx, ly - 4, lx + 14, ly - 4, P_INK, 2.4)
    s.text(lx + 19, ly, "down to Slow", 11, P_INK, SANS, 500)
    lx2 = lx + 19 + tw("down to Slow", 11, SANS, 500) + 12
    s.line(lx2, ly - 4, lx2 + 14, ly - 4, P_INK, 1.4, dash="4 3", op=0.7)
    s.text(lx2 + 19, ly, "up to Fast", 11, P_DIM, SANS, 500)
    ts = [10 ** (-2 + 3 * k / 160) for k in range(161)]
    data_open(s)
    for start, target, tau, col in ((HSLOW, HFAST, H_UP, HORN), (DSLOW, DFAST, D_UP, DRUM)):
        pts = [(tx(t), ry(speed(t, start, target, tau))) for t in ts]
        s.raw(f'<path d="M{" L".join(f"{a:.1f},{b:.1f}" for a, b in pts)}" fill="none" stroke="{col}" '
              f'stroke-width="1.4" stroke-dasharray="5 4" opacity="0.55"/>')
    for start, target, tau, col in ((HFAST, HSLOW, H_DOWN, HORN), (DFAST, DSLOW, D_DOWN, DRUM)):
        pts = [(tx(t), ry(speed(t, start, target, tau))) for t in ts]
        bloom(s, pts, col)
        s.poly(pts, stroke=col, sw=2.4)
    data_close(s)
    s.line(tx(SINCE), gy0, tx(SINCE), gy1, P_INK, 1, op=0.6, dash="2 3")
    for v, col, hi in ((HORN_NOW, HORN, HORN_HI), (DRUM_NOW, DRUM, DRUM_HI)):
        s.circle(tx(SINCE), ry(v), 5, fill=hi, stroke=col, sw=1.5)
    s.text(tx(SINCE) + 6, gy0 - 8, f"now · {SINCE:.1f} s", 11, P_INK, SANS, 500)
    return gx0, gx1


# ------------------------------------------------------------------ A «Media luna»
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, WOOD[1], theme=theme)
    wood(s, 0, TOP, W, BOT - TOP, seed=4)
    # the left cheek: the switch and the two rev counters
    panel(s, 14, 46, 386, 444)
    title(s, 28, 68, "Speed", 358)
    half_moon(s, 207, 208, 128, chosen=1)
    caps(s, 207, 240, "Switched by notes", 11, fill=DIM, anchor="middle", track=0.08)
    rocker(s, 157, 246, 100, 24, ["Off", "On"], 1, size=11)
    tach(s, 112, 368, 80, "Horn", HORN_NOW, HSLOW, HFAST, HORN, HORN_HI)
    tach(s, 302, 368, 80, "Drum", DRUM_NOW, DSLOW, DFAST, DRUM, DRUM_HI)
    # the middle: the cabinet from above
    panel(s, 408, 46, 460, 444)
    title(s, 422, 68, "From above", 432)
    from_above(s, 422, 80, 432, 398)
    # the right: the ramps
    panel(s, 876, 46, 370, 444)
    title(s, 890, 68, "Ramps: speed since the switch", 342)
    ramps(s, 890, 80, 342, 284)
    ky = knob_cell(s, 936, 376, "Ramp", 0.5, "1.00", "×", r=20, ww=58, numbers=("0.25", "4"))
    caps(s, 1112, 404, "Up", 11, fill=DIM, anchor="end", track=0.06)
    caps(s, 1200, 404, "Down", 11, fill=DIM, anchor="end", track=0.06)
    for i, (nm, col, pcol, up, dn) in enumerate((("Horn", HORN, "#244b69", H_UP, H_DOWN),
                                                  ("Drum", DRUM, "#a63a2a", D_UP, D_DOWN))):
        yy = 430 + i * 24
        s.text(1000, yy, nm.upper(), 11.5, col if THEME != "paper" else pcol, SANS, 600, track=0.1)
        s.text(1112, yy, f"{up * RAMP:.2f} s", 12, INK, MONO, 500, "end")
        s.text(1200, yy, f"{dn * RAMP:.2f} s", 12, INK, MONO, 500, "end")
    _ = ky
    # the deck
    panel(s, 14, 498, 386, 170)
    title(s, 28, 520, "Horn", 168)
    title(s, 214, 520, "Drum", 172)
    knob_cell(s, 70, 532, "Slow", (HSLOW - 20) / 60, "40", "rpm", r=24, ww=60, numbers=("20", "80"))
    knob_cell(s, 154, 532, "Fast", (HFAST - 300) / 200, "423", "rpm", r=24, ww=60, numbers=("300", "500"))
    knob_cell(s, 256, 532, "Slow", (DSLOW - 20) / 60, "36", "rpm", r=24, ww=60, numbers=("20", "80"))
    knob_cell(s, 340, 532, "Fast", (DFAST - 250) / 200, "357", "rpm", r=24, ww=60, numbers=("250", "450"))
    panel(s, 408, 498, 460, 170)
    title(s, 422, 520, "Microphones", 432)
    knob_cell(s, 498, 532, "Angle", SPREAD / 180, "120", "°", r=28, ww=60, numbers=("0°", "180°"))
    knob_cell(s, 638, 532, "Distance", math.log(DIST / 10) / math.log(30), "60", "cm", r=28, ww=60,
              numbers=("10", "300"))
    knob_cell(s, 778, 532, "Balance", 0.5, "+0.0", "dB", r=24, ww=64, bipolar=True, numbers=("−12", "+12"))
    panel(s, 876, 498, 370, 170)
    title(s, 890, 520, "Cabinet", 162)
    title(s, 1070, 520, "Mix", 162)
    caps(s, 890, 556, "Back", 11, fill=DIM, track=0.08)
    rocker(s, 890, 564, 100, 26, ["Closed", "Open"], 0, size=11)
    knob_cell(s, 1030, 532, "Drive", 0.0, "0", "%", r=22, ww=52, numbers=("0", "100"), default=0.0)
    knob_cell(s, 1118, 532, "Mix", 1.0, "100", "%", r=26, ww=60, numbers=("0", "100"), default=0.0)
    knob_cell(s, 1198, 532, "Output", (3.6 + 24) / 48, "+3.6", "dB", r=22, ww=60, bipolar=True,
              numbers=("−24", "+24"))
    return s


# ------------------------------------------------------------------ Spanish, measured
def spanish():
    """The A board's labels in Spanish (crates/cantus-ui/locales/fx/rota.es.txt), measured with the
    real fonts against their slots: (what, needed px, slot px)."""
    out = []

    def pair(a, b, sp):
        out.append((f"{a} | {b}", (caps_w(a, 11, 0.08) + caps_w(b, 11, 0.08)) / 2 + 6, sp))

    pair("Lento", "Rápido", 84); pair("Rápido", "Lento", 102); pair("Lento", "Rápido", 84)
    pair("Ángulo", "Distancia", 140); pair("Distancia", "Balance", 140)
    pair("Saturación", "Mezcla", 88); pair("Mezcla", "Salida", 80)
    out.append(("Cambio por notas", caps_w("Cambio por notas", 11, 0.08), 386 - 40))
    out.append(("Cerrada (rocker half)", tw("Cerrada", 11, SANS, 600) + 8, 50))
    out.append(("Abierta (rocker half)", tw("Abierta", 11, SANS, 600) + 8, 50))
    out.append(("Sí (rocker half)", tw("Sí", 11, SANS, 600) + 8, 50))
    for w_, R_ in (("RÁPIDO", 128), ("LENTO", 128), ("PARADO", 128)):
        xc, yc = (R_ - 40) * math.cos(math.radians(30)), (R_ - 40) * 0.5
        if w_ == "PARADO":
            xc, yc = 0.0, R_ - 40
        half = math.sqrt(R_ ** 2 - (yc + 10) ** 2) - xc
        out.append((f"{w_} on the half disc", tw(w_, 14, SANS, 600, 0.12) / 2 + 4, half))
    out.append(("Estelas: dónde estuvo cada rotor en la última décima de segundo",
                tw("Estelas: dónde estuvo cada rotor en la última décima de segundo", 11, SANS, 500), 432 - 24))
    out.append(("Velocidad (title)", caps_w("Velocidad", 12) + 9, 358))
    out.append(("Rampas: velocidad desde el cambio (title)", caps_w("Rampas: velocidad desde el cambio", 12) + 9
                + 24, 342))
    rd = (caps_w("Ángulo", 11, 0.08) + 6 + tw("120°", 12.5, MONO, 500) + 22 + caps_w("Distancia", 11, 0.08) + 6
          + tw("60 cm", 12.5, MONO, 500))
    out.append(("ÁNGULO 120° · DISTANCIA 60 cm (under the glass's front)", rd, 2 * 150))
    out.append(("Sube | Baja", caps_w("Baja", 11, 0.06), 88 - 40))
    # the ramps' legend, between «rpm» and «ahora · 1.5 s»
    leg = 19 + tw("baja a Lento", 11, SANS, 500) + 12 + 19 + tw("sube a Rápido", 11, SANS, 500)
    out.append(("Ramps legend «baja a Lento» «sube a Rápido»", leg + 6,
                (math.log10(SINCE) + 2) / 3 * (342 - 58) - 6 - 8))
    return out


# ------------------------------------------------------------------ B «Mueble»
def cabinet(s, x, y, w, h):
    """The cut-away cabinet: walnut sides and louvres, the horn chamber above (the horn on its
    shaft, seen from the front), the drum below (a cylinder and its scoop), the amp between."""
    s.rect(x - 8, y - 10, w + 16, 14, 4, fill=s.lin([(0, "#8a5a34"), (1, "#4a2c16")]))
    wood(s, x, y, w, h, r=4, seed=8, vertical=True)
    inner = (x + 34, y + 16, w - 68, h - 70)
    ix, iy, iw, ih = inner
    s.rect(ix, iy, iw, ih, 3, fill=GLASS)
    for side in (x + 8, x + w - 30):
        for k in range(14):
            s.rect(side, y + 30 + k * 12, 22, 6, 2, fill="#1a0e06", op=0.8)
    # horn chamber
    hy = iy + ih * 0.26
    s.text(ix + 10, iy + 20, "HORN", 11.5, HORN, SANS, 600, track=0.16)
    s.line(ix + iw / 2, hy, ix + iw / 2, iy + ih * 0.48, P_DIM, 2)
    hw = iw * 0.40
    s.line(ix + iw / 2 - hw, hy, ix + iw / 2 + hw, hy, HORN_HI, 5)
    s.poly([(ix + iw / 2 + hw - 10, hy), (ix + iw / 2 + hw + 18, hy - 22), (ix + iw / 2 + hw + 18, hy + 22)],
           fill=HORN_HI, closed=True)
    s.poly([(ix + iw / 2 - hw + 8, hy), (ix + iw / 2 - hw - 8, hy - 11), (ix + iw / 2 - hw - 8, hy + 11)],
           fill=HORN, closed=True, op=0.7)
    s.text(ix + iw - 10, iy + 20, f"{HORN_NOW:.0f} rpm", 12.5, HORN_HI, MONO, 500, "end")
    # the shelf and the amp
    sy = iy + ih * 0.5
    s.rect(ix, sy - 6, iw, 12, 0, fill="#3a2414")
    # drum chamber: a cylinder with its scoop
    dy = iy + ih * 0.76
    rx, ry = iw * 0.36, 18
    s.text(ix + 10, sy + 26, "DRUM", 11.5, DRUM, SANS, 600, track=0.16)
    s.text(ix + iw - 10, sy + 26, f"{DRUM_NOW:.0f} rpm", 12.5, DRUM_HI, MONO, 500, "end")
    s.path(f"M{ix + iw / 2 - rx},{dy - 40} L{ix + iw / 2 - rx},{dy + 30} A{rx},{ry} 0 0 0 {ix + iw / 2 + rx},{dy + 30} "
           f"L{ix + iw / 2 + rx},{dy - 40}", fill=mix(GLASS, DRUM, 0.18), stroke=DRUM, sw=1.6)
    s.raw(f'<ellipse cx="{ix + iw / 2}" cy="{dy - 40}" rx="{rx}" ry="{ry}" fill="{mix(GLASS, DRUM, 0.3)}" '
          f'stroke="{DRUM}" stroke-width="1.6"/>')
    s.path(f"M{ix + iw / 2 - rx * 0.2},{dy + 28} Q{ix + iw / 2 + rx * 0.3},{dy - 30} {ix + iw / 2 + rx * 0.7},{dy + 22}",
           stroke=DRUM_HI, sw=3)
    s.text(x + w / 2, y + h - 20, "CUT AWAY", 11, LABEL, SANS, 600, "middle", track=0.16)


def option_b():
    use("slate")
    s = frame(UNIT, WOOD[1])
    wood(s, 0, TOP, W, BOT - TOP, seed=4)
    panel(s, 440, 46, 380, 46, screws=False)
    rocker(s, 456, 56, 348, 26, ["Stop", "Slow", "Fast"], 1)
    cabinet(s, 470, 108, 320, 556)
    panel(s, 14, 46, 412, 622)
    title(s, 28, 68, "Horn", 180)
    knob_cell(s, 80, 80, "Slow", (HSLOW - 20) / 60, "40", "rpm", r=26, ww=60)
    knob_cell(s, 180, 80, "Fast", (HFAST - 300) / 200, "423", "rpm", r=26, ww=60)
    title(s, 228, 68, "Drum", 184)
    knob_cell(s, 270, 80, "Slow", (DSLOW - 20) / 60, "36", "rpm", r=26, ww=60)
    knob_cell(s, 370, 80, "Fast", (DFAST - 250) / 200, "357", "rpm", r=26, ww=60)
    title(s, 28, 250, "Ramp and switch", 384)
    knob_cell(s, 80, 262, "Ramp", 0.5, "1.00", "×", r=26, ww=60)
    caps(s, 170, 300, "Switched by notes", 11, fill=DIM, track=0.08)
    rocker(s, 170, 310, 120, 26, ["Off", "On"], 1)
    ramps(s, 28, 420, 384, 236)
    panel(s, 834, 46, 412, 622)
    title(s, 848, 68, "Microphones", 384)
    knob_cell(s, 900, 80, "Angle", SPREAD / 180, "120", "°", r=26, ww=60)
    knob_cell(s, 1030, 80, "Distance", math.log(DIST / 10) / math.log(30), "60", "cm", r=26, ww=60)
    knob_cell(s, 1160, 80, "Balance", 0.5, "+0.0", "dB", r=26, ww=64, bipolar=True)
    title(s, 848, 250, "Cabinet", 384)
    caps(s, 848, 290, "Back", 11, fill=DIM, track=0.08)
    rocker(s, 848, 300, 120, 26, ["Closed", "Open"], 0, size=11)
    knob_cell(s, 1030, 262, "Drive", 0.0, "0", "%", r=26, ww=52)
    title(s, 848, 430, "Mix", 384)
    knob_cell(s, 940, 442, "Mix", 1.0, "100", "%", r=30, ww=60, default=0.0)
    knob_cell(s, 1120, 442, "Output", (3.6 + 24) / 48, "+3.6", "dB", r=30, ww=60, bipolar=True)
    return s


def pairs():
    """Every ink on its ground the A board uses (text 4.5:1, marks 3:1)."""
    return [
        ("label on panel", LABEL, PLATE, "text"), ("dim label on panel", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("dial numbers on panel", SCALE, PLATE, "text"), ("dial rim on panel", RIM, PLATE, "ui"),
        ("value arc on panel", ACC, PLATE, "ui"), ("rocker word lit", INK, mix(ROCK, "#000000", 0.25), "text"),
        ("rocker word off", DIM, ROCK, "text"),
        ("moon word lit", HORN_HI, MOON[1], "text"), ("moon word", MOON_INK, MOON[0], "text"),
        ("glass words", P_INK, GLASS, "text"), ("glass scale", P_DIM, GLASS, "text"),
        ("horn on glass", HORN, GLASS, "ui"), ("drum on glass", DRUM, GLASS, "ui"),
        ("horn number", HORN_HI, GLASS, "text"), ("drum number", DRUM_HI, GLASS, "text"),
        ("ring grid", PGRID_HI, GLASS, "decor"), ("panel on wood", PLATE, WOOD[1], "decor"),
        ("title tab on panel", ACC, PLATE, "ui"),
        ("default notch on panel", INK, PLATE, "ui"),
        ("legend words on glass", P_INK, GLASS, "text"), ("legend «up» on glass", P_DIM, GLASS, "text"),
        ("readout names on glass", P_DIM, GLASS, "text"),
    ]


TEXT = dict(
    hoy_es="Un mueble en corte muy bonito, pero la ventana es sobre todo zona oscura vacía: la vista desde arriba y "
           "las rampas flotan en dos grandes paneles, la velocidad (Parado / Lento / Rápido) son tres botones "
           "pequeños arriba, y doce perillas chicas en seis tarjetas abajo.",
    piel_es="Se conserva: el mueble de nogal, el vidrio de fósforo oscuro donde la bocina va en azul acero y el "
            "tambor en coral, perillas numeradas de baquelita, balancines, tornillos y mayúsculas espaciadas.",
    A_es="El interruptor de media luna del organista es el protagonista: un medio disco negro sobre la mejilla de "
         "nogal, su palanca inclinada a Lento, Parado o Rápido, y al lado el balancín de «las notas cambian la "
         "velocidad». Debajo, dos cuentarrevoluciones (bocina y tambor) con la aguja en la velocidad de ahora — "
         "calculada con la ley de las rampas — entre las marcas lenta y rápida que fijan sus perillas. En el "
         "centro, el mueble visto desde arriba: bocina y tambor girando, cada uno con el arco que barrió en la "
         "última décima de segundo (lento y rápido se leen de un vistazo, y tras un cambio se ve al tambor "
         "rezagado), y los dos micrófonos como asas sobre los anillos de distancia con su ángulo. A la derecha, "
         "las rampas (velocidad contra tiempo desde el cambio) con la perilla Rampa y sus tiempos; abajo, mueble "
         "y mezcla.",
    B_es="El mueble en corte como protagonista, más grande: bocina y tambor dentro con sus rpm; la velocidad como "
         "un balancín de tres posiciones encima; las perillas en dos columnas y las rampas abajo a la izquierda.",
    why_es="A pone en primer plano el gesto que de verdad se toca (la media luna) y enseña lo que pasa al tocarlo: "
           "las agujas, los arcos barridos y las curvas cuentan la misma subida y bajada. B es bonito pero el corte "
           "no dice la velocidad ni dónde están los micrófonos.",
    fault_en="a fine cut-away cabinet but mostly empty dark space: the from-above view and the ramps float in two "
             "large panels, the speed (Stop / Slow / Fast) is three small keys, twelve small knobs in six cards",
    A_en="«Half-moon»: the organist's half-moon switch the hero (a black half disc on the walnut cheek, its paddle "
         "tipped to Slow, Stop or Fast, the notes rocker beside it); two rev counters under it, each needle at the "
         "speed now (from the ramps' law) between the slow and fast marks its knobs set; the cabinet from above in "
         "the middle (horn and drum turning, each with the arc it swept in the last 0.1 s; the two microphones as "
         "handles on the log distance rings, their angle printed); the ramps at the right with Ramp and the times; "
         "Horn, Drum, Microphones, Cabinet and Mix on the deck",
    B_en="«Cabinet»: the cut-away cabinet kept as the hero, larger (horn and drum with their rpm), the speed as a "
         "three-way rocker over it, the knobs in two side columns, the ramps at the lower left",
    why_en="A puts the gesture that is played (the half-moon) first and shows what it does — the needles, the swept "
           "arcs and the curves tell the same ramp; B's cut-away says neither the speed nor where the microphones are",
)

# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the half-moon switch on the walnut cheek with the notes rocker, two rev counters, "
                  "the cabinet from above with swept arcs and the microphones on their rings, the ramps with Ramp "
                  "and the times, one deck below"],
         still=["the half-moon's words sat under its paddle", "the tachs' names crossed by their needles",
                "Back's rocker ran into Drive's scale", "the ramp's well over the panel's edge"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the half-moon's words inside its rim, the paddle shorter, the lamp outside the chosen word; the "
                  "disc R 112 → 128",
                  "the rev counters' arc 240° so the name and the speed sit in the open foot, clear of the needle "
                  "and the 20 / 500 marks",
                  "the ramps' times as a table (Up, Down once; Horn and Drum rows) — 12 words → 8",
                  "the distance rings up to 3 m inside the glass; one line names the trails («where each rotor "
                  "was in the last 0.1 s»)",
                  "Night its own: the phosphor blooms (two faint wide strokes under the curves, the needles and "
                  "the horn — the kit's glow rings), a darker walnut",
                  "measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs ≥ 40 px"],
         still=["every dial printed 0 / 5 / 10 — numbers that say nothing about rpm, degrees or cm, 36 of them",
                "Spanish not measured", "the notes rocker's caption ran beside it, not over it"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["each dial prints its real range at its two ends (20 / 80 rpm, 300 / 500, 0° / 180°, 10 / 300 "
                  "cm, −12 / +12 dB, 0.25 / 4 ×, 0 / 100 %, −24 / +24 dB): the organ's printed scale, now telling",
                  "knobs grown: Horn and Drum 44 → 48 px, Angle and Distance 52 → 56, Balance 44 → 48, Mix 48 → "
                  "52, Drive and Output 40 → 44; Ramp 40",
                  "the notes rocker centred under its caption, under the switch it throws",
                  "Spanish measured (rota.spanish()): «Cerrada» needed 49 px of a rocker half — Back's rocker 92 → "
                  "100; «RÁPIDO» touched the half disc's rim — the words 10 px further in; every label fits",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the two "
                  "rev counters 160; densest 200 × 200 the ramp knob and its times (25 against a median of 6.5): "
                  "the law's four time constants as the knob scales them — earned"],
         still=["the paddle's knob sat close to its word"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine): the paddle 0.40 → 0.34 R, its knob clear of the chosen word",
                  "inventory against today's face: Stop / Slow / Fast, the horn's and drum's rpm, the from-above "
                  "microphones (angle and distance by drag), the ramps with their up and down times, Horn and Drum "
                  "slow / fast, Ramp, Switched by notes, Angle, Distance, Balance, Back, Drive, Mix, Output — all "
                  "on A; the cut-away picture (a picture, no control) is B's hero instead",
                  "pictures checked against the law: the trails are rpm × 0.1 s (horn 44 rpm → 26°, drum 144 → "
                  "86°), the needles and the ramps' dots the same first-order lag at 1.5 s; both rotors turn the "
                  "same way, as the model's angles do"],
         still=["nothing on the board I would change; for the code: the trails and needles follow the rotors' "
                "angles and speeds from the engine (they stop at rest, ADR 0106), the microphones drag on the glass "
                "as today, the half-moon takes a click on either side and the middle"]),
    dict(n=5, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — the 10 withdrawn"],
         still=["the Ramps glass had no legend: nothing said which curves (solid) are the ramp now, down to "
                "Slow, and which (dashed) are the other way, up to Fast"]),
    dict(n=6, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["a legend inside the glass, in the clear band above 500 rpm between «rpm» and «now · 1.5 s»: "
                  "a solid swatch «down to Slow», a dashed one «up to Fast» — no data under it (measure2 covered "
                  "none)",
                  "Spanish measured for it: «baja a Lento» + «sube a Rápido» need 186 px of the 192 before «ahora»",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the rev "
                  "counters 160; densest 200 × 200 the Ramp knob and its times (25 against a median of 7) — "
                  "earned; contrast pairs re-run"],
         still=["nothing on the board I would change; for the code: the trails and needles follow the rotors' "
                "angles and speeds from the engine (they stop at rest, ADR 0106), the microphones drag on the glass "
                "as today, the half-moon takes a click on either side and the middle; the legend swaps its words "
                "when the switch goes to Fast (the solid curves then rise)"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the coordinator's look (2026-12-21): the distance rings named on themselves — each word sits on its own ring up and to the right (clear of the cabinet), the ring parted round it — instead of a column at the top centre; measure2 re-run in Slate, Paper and Night: covered none, smallest text 11 px"],
         still=["nothing on the board I would change; for the code: the trails and needles follow the rotors' angles and speeds from the engine (they stop at rest, ADR 0106), the microphones drag on the glass as today, the half-moon takes a click on either side and the middle; the legend swaps its words when the switch goes to Fast (the solid curves then rise)"]),
    dict(n=8, lenses=(5, 5, 4, 4, 5), score=9.2,
         changed=["Review (the coordinator, 2026-12-21): A against today's 200 % shot, control by control and mark "
                  "by mark — the 10 withdrawn"],
         still=["no default notches: every dial but Drive and Mix sits at its default, and today marks each one",
                "the distance rings named «1 m», «3 m» where the Distance knob and today say cm",
                "the microphones' readings without their names (today «ANGLE 120°», «DISTANCE 60 cm»)",
                "the notes rocker captioned «Notes switch», today «Switched by notes» (rota.l.notes)",
                "the ramps titled «Ramps» only; today «Ramps: speed since the switch» says what the curves are"]),
    dict(n=9, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the kit's notch at each default that is not an end (cantus-core/src/fx/rota.rs): Horn slow "
                  "40.32 of 20…80, fast 423.36 of 300…500, Drum slow 36, fast 357.3 of 250…450, Ramp 1.00 × (log "
                  "0.25…4, the middle), Angle 120 of 0…180, Distance 60 cm (log 10…300), Balance and Output 0 of "
                  "±; arcs only away from the default — Mix 100 % from 0 (its default), Output +3.6 from 0",
                  "B's dials the same (they drew arcs from 0 at their defaults)",
                  "the rings «10 cm», «30 cm», «100 cm», «300 cm»",
                  "«ANGLE 120°   DISTANCE 60 cm» under the glass's front, names and values",
                  "«Switched by notes» over the rocker; «Ramps: speed since the switch» as the panel's title",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the rev "
                  "counters 160; densest 200 × 200 the Ramp knob and its times (25 against a median of 6.5) — "
                  "earned; contrast 72 pairs, none under; Spanish all fit"],
         still=["kept on purpose: the board's moment is 1.5 s after Slow (horn 44, drum 144 rpm, the dots on the "
                "ramps mid-way) where today's shot has both settled (40 / 36 rpm, the dots at 10 s): the approved "
                "direction shows the ramp working; in code the readings are the engine's",
                "kept on purpose: today's top-right «HORN 40 rpm · DRUM 36 rpm» is the two rev counters",
                "kept on purpose: the cut-away cabinet (a picture, no control) is B's hero, as approved"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (14, 46, 400, 490), "Slate: la media luna y los cuentarrevoluciones"),
                     ("slate", (408, 46, 868, 490), "Slate: el mueble desde arriba"),
                     ("paper", (876, 46, 1246, 490), "Paper: las rampas"),
                     ("night", (14, 498, 868, 668), "Night: bocina, tambor y micrófonos")],
                    note="Misma ventana (1260 × 700) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
