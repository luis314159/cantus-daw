"""Caelum (shimmer reverb, 1340 × 900) — round 51 faces, seventh batch (design only).

Its skin kept (kit/skin/side_fxa.rs CAELUM, «Night»): a satin night blue (Material::Matte), the
sky a dark phosphor glass in a brass frame, the tail a periwinkle light and the shimmer's second
voice an orchid; soft knobs (KnobShape::Soft), pill switches, a badge plate, light spaced
capitals. Its two drawn instruments stay: the brass astrolabe (the shimmer's voices — the
alidade is the first voice, the fine needle the second: the angle the note in the octave, the
ring the octave) and the glass tubes (the decay by octave — dragged for the decay).

A «Astrolabio» (pick): the astrolabe grows into the left column's hero (Ø 330, the voices
    dragged on it), Amount beside it as the shimmer's hero knob; the sky fills the right
    column's top, the endless rail under it; the tubes lie across under the rail at full width
    (each glows to the tank's decay in its octave, from the DSP's shelf law), Decay their hero
    knob; every other control in calm cards at ≥ 40 px.
B «Bóveda»: the sky across the whole window as the hero with the astrolabe a medallion set
    into its corner; the tubes and the knobs in one deck below.

The state drawn is today's shot (preset «Octave shimmer»): size 72 %, decay 6.5 s, pre-delay
30 ms (free), diffusion 80 %, 16 lines; high corner 7 kHz × 0.45, low corner 250 Hz × 1.00;
shimmer 55 %, first voice +12 st, second +7 st at 0 %; shimmer tone 350 Hz – 9 kHz; motion
35 % at 0.35 Hz, bloom 0; ducking 0 dB (off), −30 dB, 10 ms, 400 ms; output 20 Hz – 20 kHz,
width 100 %, mix 35 %, −0.9 dB; infinite and freeze off, sustain 100 %. Parameters from
cantus-core/src/fx/caelum.rs; the decay per octave from cantus-dsp/src/caelum_tank.rs
(pass_gain: the middle's gain and the two shelves'); the mean line 15 → 320 ms by size.
"""
import math
import random

from common7 import frame, standard_sheets, data_open, data_close, tw
import common7 as _c7
from svgkit import MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "caelum"
NAME_ES = "Caelum (reverberación shimmer)"
DIRS = {"A": "«Astrolabio»", "B": "«Bóveda»"}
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


# The sky and the tubes are a dark glass in every theme; brass is brass.
GLASS = "#07081a"
GLASS_HI = "#111433"
SKY_INK = "#dcdcff"
SKY_DIM = "#a6a8d8"
PERI = "#a49cf6"        # the tail: periwinkle
PERI_HI = "#d7d3ff"
ORCHID = "#e9a0e2"      # the second voice: orchid
BRASS = ("#f6dc8e", "#c9a04a", "#7d5d1e")
BRASS_INK = "#3a2808"   # engraving on brass
LIMB = "#d8b05a"        # the limb where the notes are engraved

THEMES = {
    "slate": dict(GLOW=0, CASE=("#262a52", "#1a1d3c"), PLATE="#2f3462", EDGE="#11132b", LABEL="#e4e4fb",
                  DIM="#b4b6dc", INK="#f5f5ff", ACC="#a9a2f7", ACC_ARC="#b3adff", WELL="#11132c",
                  WELL_EDGE="#000000", BODY="#30355f", RIM="#8f93cf", TRACK="#474c85", SCALE="#aeb1dc",
                  KEY="#3b4176", KEY_ON="#9d97f2", KEY_ON_INK="#10112a", SHADE=0.42, NOTCH="#f0f0ff"),
    "paper": dict(GLOW=0, CASE=("#e6e6f4", "#d6d7ec"), PLATE="#eeeef8", EDGE="#a3a5c9", LABEL="#23244a",
                  DIM="#4a4c78", INK="#14153a", ACC="#4b44b8", ACC_ARC="#5048c4", WELL="#fbfbff",
                  WELL_EDGE="#9a9cc4", BODY="#f4f4fb", RIM="#4d5085", TRACK="#c4c5e2", SCALE="#4a4c78",
                  KEY="#e2e3f3", KEY_ON="#4b44b8", KEY_ON_INK="#ffffff", SHADE=0.12, NOTCH="#14153a"),
    "night": dict(GLOW=2.4, CASE=("#161834", "#0d0e22"), PLATE="#1f2246", EDGE="#06071a", LABEL="#dedff7",
                  DIM="#aaacd4", INK="#f2f2ff", ACC="#a49cf6", ACC_ARC="#ada6ff", WELL="#090a1d",
                  WELL_EDGE="#000000", BODY="#242853", RIM="#8589c4", TRACK="#3b3f74", SCALE="#a5a8d6",
                  KEY="#2d3263", KEY_ON="#9a93ee", KEY_ON_INK="#0c0d24", SHADE=0.55, NOTCH="#ececff"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
SIZE, DECAY, PRE, PSYNC, DIFF, LINES16 = 0.72, 6.5, 30.0, 0, 0.80, True
HHZ, HDEC, LHZ, LDEC = 7000.0, 0.45, 250.0, 1.00
SHIM, PA, PB, PBLVL = 0.55, 12, 7, 0.0
SLO, SHI = 350.0, 9000.0
MDEPTH, MRATE, BLOOM = 0.35, 0.35, 0.0
DUCK, DTHR, DATT, DREL = 0.0, -30.0, 10.0, 400.0
LCUT, HCUT, WIDTH, MIX, OUT = 20.0, 20000.0, 1.0, 0.35, -0.9
INF, FREEZE, ISUS = False, False, 1.0
FS = 48000.0
OCTAVES = [63, 125, 250, 500, 1000, 2000, 4000, 8000]


def lognorm(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def mean_line_ms(size=SIZE):
    """caelum_tank.rs: 15 ms (a small chamber) to 320 ms by size, log."""
    return 15.0 * (320.0 / 15.0) ** size


LINE_MS = 140.0  # today's readout: the mean line with its all-pass


def t60_at(hz, t60=DECAY, hhz=HHZ, hdec=HDEC, lhz=LHZ, ldec=LDEC, line_ms=LINE_MS):
    """The decay the tank achieves at `hz` (caelum_tank.rs pass_gain): the middle's gain a
    pass times the high shelf's (gain at Nyquist the highs' decay) and the low shelf's."""
    L = line_ms / 1000.0

    def pg(t):
        return 10 ** (-3.0 * L / t)
    warp = lambda f: math.tan(math.pi * min(f, 0.4999 * FS) / FS)  # noqa: E731
    w = warp(hz)
    oh, ol = w / warp(hhz), w / warp(lhz)
    mid = pg(t60)
    h = pg(t60 * hdec) / mid
    lo = pg(t60 * ldec) / mid
    hs = math.sqrt((1 + h * h * oh * oh) / (1 + oh * oh))
    ls = math.sqrt((lo * lo + ol * ol) / (1 + ol * ol))
    db = 20 * math.log10(mid * hs * ls)
    return -60.0 * L / db


def note_name(st):
    return f"{st:+d} st"


# ------------------------------------------------------------------ parts
def case(s):
    """Material::Matte: the satin night blue, a soft light from the top."""
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))
    s.rect(0, TOP, W, 160, fill=s.lin([(0, "#ffffff", 0.04 if THEME != "paper" else 0.3), (1, "#ffffff", 0)]))


def card(s, x, y, w, h, r=8):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE * 0.7)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.08 if THEME != "paper" else 0.8)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.20, weight=400):
    """The skin's lettering: light, widely spaced capitals."""
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.20, weight=400):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w, size=12.5):
    """A card's name: a periwinkle tick, the name in spaced capitals, a hairline to the end."""
    s.rect(x, y - 11, 3, 13, 1.2, fill=ACC)
    caps(s, x + 10, y, text, size, weight=500)
    x0 = x + 10 + caps_w(text, size, 0.20, 500) + 10
    if x0 < x + w:
        s.line(x0, y - 4, x + w, y - 4, mix(PLATE, LABEL, 0.25), 1)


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


def soft(s, cx, cy, r, v, default=0.0, hue=None):
    """KnobShape::Soft: a matte rubber body standing off the plate by its satin rim, a soft
    cap, a lit dot for the pointer; the value's arc from the default on the track, the
    default's notch where it is not an end."""
    hue = hue or ACC_ARC
    s.path(arc(cx, cy, r + 5, ang(0), ang(1)), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, default)), ang(max(v, default))), stroke=hue, sw=3,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 2, a), *pt(cx, cy, r + 9, a), NOTCH, 1.8, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY, "#ffffff", 0.16)), (0.72, BODY), (1, mix(BODY, "#000000", 0.3))],
                                   cx=0.42, cy=0.32, r=0.78))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM, sw=1.4)
    s.circle(cx, cy, r * 0.72, fill=s.rad([(0, mix(BODY, "#ffffff", 0.12)), (1, mix(BODY, "#000000", 0.1))],
                                          cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.55, ang(v))
    s.circle(px, py, max(2.6, r * 0.08), fill=ACC if THEME != "paper" else "#ffffff")
    if THEME == "paper":
        s.circle(px, py, max(2.6, r * 0.08) + 0.8, fill="none", stroke=ACC, sw=1)


def knob_cell(s, cx, top, lab, v, val, unit, r=21, ww=70, default=0.0, hue=None, size=12):
    """A label, the knob, the value in its well: one cell."""
    s.text(cx, top + 10, lab, size, LABEL, SANS, 500, "middle")
    ky = top + 30 + r
    soft(s, cx, ky, r, v, default, hue)
    vwell(s, cx, ky + r + 13, ww, val, unit)
    return ky


def pills(s, x, y, w, h, labels, chosen, size=12):
    """SwitchShape::Pill: a recessed track, the chosen pill lit periwinkle."""
    s.rect(x, y, w, h, h / 2, fill=WELL, stroke=WELL_EDGE, sw=0.8)
    n = len(labels)
    cw = w / n
    for i, lab in enumerate(labels):
        px = x + i * cw
        if i == chosen:
            s.rect(px + 2, y + 2, cw - 4, h - 4, (h - 4) / 2, fill=s.lin([(0, mix(KEY_ON, "#ffffff", 0.15)), (1, KEY_ON)]))
            s.text(px + cw / 2, y + h / 2 + size * 0.36, lab, size, KEY_ON_INK, SANS, 600, "middle")
        else:
            s.text(px + cw / 2, y + h / 2 + size * 0.36, lab, size, DIM, SANS, 500, "middle")


def brass_frame(s, x, y, w, h, t=9):
    """The sky's brass frame: a bevelled rail, screws at the corners and mid-sides."""
    s.rect(x - t, y - t, w + 2 * t, h + 2 * t, 6, fill=s.lin([(0, BRASS[0]), (0.45, BRASS[1]), (1, BRASS[2])]),
           stroke="#3d2c0a", sw=1)
    s.rect(x - 2, y - 2, w + 4, h + 4, 3, fill="none", stroke="#4a360d", sw=1.6)
    s.rect(x - t + 1.5, y - t + 1.5, w + 2 * t - 3, h + 2 * t - 3, 5, fill="none", stroke="#fff3c4", sw=0.8, op=0.6)
    if THEME == "night":
        s.rect(x - t, y - t, w + 2 * t, h + 2 * t, 6, fill="#000", op=0.22)
    for sx, sy in ((x - t / 2, y - t / 2), (x + w + t / 2, y - t / 2), (x - t / 2, y + h + t / 2),
                   (x + w + t / 2, y + h + t / 2), (x + w / 2, y - t / 2), (x + w / 2, y + h + t / 2)):
        screw(s, sx, sy, 3.2, "#9c7a2e")


def glass(s, x, y, w, h, r=3):
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.35, r=0.85))


def stars(s, x, y, w, h, n=70, seed=11):
    rnd = random.Random(seed)
    for _ in range(n):
        sx, sy = x + rnd.uniform(6, w - 6), y + rnd.uniform(6, h - 6)
        r = rnd.choice((0.6, 0.6, 0.8, 1.0, 1.3))
        s.circle(sx, sy, r, fill="#ffffff", op=rnd.uniform(0.25, 0.7))
    for _ in range(5):
        sx, sy = x + rnd.uniform(40, w - 40), y + rnd.uniform(20, h - 40)
        s.line(sx - 5, sy, sx + 5, sy, "#ffffff", 0.8, op=0.6)
        s.line(sx, sy - 5, sx, sy + 5, "#ffffff", 0.8, op=0.6)


def bloom(s, pts, col, sw=1.6):
    if not GLOW:
        return
    for k, op in ((9, 0.08), (5, 0.15)):
        s.poly(pts, stroke=col, sw=sw + k, op=op)


# ------------------------------------------------------------------ the sky (the tank and the shimmer rising)
LANES = [0, 12, 24, 36, 48]
CLIMB_FROM = 7.0  # the note in the sky entered 7 s ago (today's shot)


def lane_weight(k):
    """How much of the tail sits k shimmer steps up: each pass a share of it climbs
    (`shim`), the shimmer tone's high cut thinning the top lanes."""
    r = SHIM * 0.62
    top = 261.6 * 2 ** (LANES[k] / 12)
    cut = 1.0 / math.sqrt(1 + (top * 8 / SHI) ** 2)  # a note's 8th partial against the high cut
    return (r ** k) * (0.55 + 0.45 * cut)


PHRASES = [7.0, 5.4, 3.8, 2.2, 0.6]  # when the music played, seconds ago (the first is the note that climbs)
STEP_S = (LINE_MS / 1000.0) / (SHIM * 0.073)  # seconds for the tail to climb +12 st


def lane_level(k, age):
    """The tail's level on lane k, `age` seconds ago. Each phrase decays by the set decay
    (−60 dB at T60) while its energy climbs: after e seconds the mean climb is e / STEP_S
    lanes (the dashed line is that mean for one note), the energy spread over the lanes as a
    Poisson share, the shimmer tone's high cut thinning the top lanes."""
    v = 0.0
    for tp in PHRASES:
        e = tp - age
        if e < 0:
            continue
        dec = 10 ** (-3.0 * e / DECAY)
        m = e / STEP_S
        share = math.exp(-m) * m ** k / math.factorial(k)
        v += dec * share * tone_k(k)
    return min(1.0, v / 0.85)


def tone_k(k):
    top = 261.6 * 2 ** (LANES[k] / 12)
    return 1.0 / math.sqrt(1 + (top * 6 / SHI) ** 2)


def climb_st(age):
    """One note's shimmer climbing: +12 st on every pass that shimmers; a pass every mean
    line (140 ms), a share of the tail climbing each pass — its pitch centre over time."""
    passes = age / (LINE_MS / 1000.0)
    return min(48.0, 12.0 * passes * SHIM * 0.073)


def sky(s, x, y, w, h, words=True):
    """The tank's sky: the pitch lanes the tail rises through, 0 … +48 st, over the last
    eight seconds; one note's climb dashed; the stars a field."""
    brass_frame(s, x, y, w, h)
    glass(s, x, y, w, h)
    stars(s, x, y, w, h)
    pad_l, pad_r, pad_t, pad_b = 58, 18, 66, 46
    gx0, gx1, gy0, gy1 = x + pad_l, x + w - pad_r, y + pad_t, y + h - pad_b

    def ty(st):
        return gy1 - (gy1 - gy0) * st / 48.0

    def tx(age):  # seconds ago → x
        return gx1 - (gx1 - gx0) * age / 8.0
    if words:
        caps(s, x + 16, y + 24, "The tank and the shimmer rising", 11.5, SKY_INK, weight=500, track=0.12)
        s.text(x + 16, y + 44, f"Decay {DECAY:.1f} s · Pre-delay {PRE:.0f} ms · Line length {LINE_MS:.0f} ms",
               12, SKY_DIM, SANS, 400)
        # the climb's legend, top right
        lx = x + w - 18 - tw("one note's climb: +12 st each pass that shimmers", 11.5, SANS, 400)
        s.line(lx - 26, y + 40, lx - 6, y + 40, PERI_HI, 1.4, dash="5 4")
        s.text(lx, y + 44, "one note's climb: +12 st each pass that shimmers", 11.5, SKY_DIM, SANS, 400)
    for st in LANES:
        s.line(gx0 - 6, ty(st), gx0, ty(st), SKY_DIM, 1)
        s.text(gx0 - 10, ty(st) + 4, f"{st:+d} st" if st else "0 st", 11, SKY_DIM, MONO, 500, "end")
    for st in LANES:
        s.line(gx0, ty(st), gx1, ty(st), SKY_DIM, 0.8, op=0.3, dash="2 6")
    data_open(s)
    for k, st in enumerate(LANES):
        yy = ty(st)
        hmax = 22.0 if k == 0 else 13.0
        top, bot = [], []
        for n in range(0, 161):
            a = 8.0 - n * 0.05
            v = lane_level(k, a)
            db = 20 * math.log10(max(v, 1e-6))
            hh = max(0.4, hmax * max(0.0, 1 + db / 48.0))
            top.append((tx(a), yy - hh))
            bot.append((tx(a), yy + hh))
        if max(b - a for (_, a), (_, b) in zip(top, bot)) < 2.0:
            continue  # nothing reaches this lane: its guide alone
        mid = [(a, (b + c) / 2) for (a, b), (_, c) in zip(top, bot)]
        for f, op in ((1.0, 0.20), (0.62, 0.38), (0.3, 0.75)):
            tt = [(a, m - (m - b) * f) for (a, b), (_, m) in zip(top, mid)]
            bb = [(a, m + (c - m) * f) for (a, c), (_, m) in zip(bot, mid)]
            s.poly(tt + bb[::-1], fill=PERI if f > 0.5 else PERI_HI, op=op, closed=True)
        bloom(s, mid, PERI_HI, 1.0)
        s.poly(mid, stroke="#f4f2ff", sw=0.9, op=0.85)
    climb = [(tx(a / 10), ty(climb_st(CLIMB_FROM - a / 10))) for a in range(int(CLIMB_FROM * 10), -1, -1)]
    bloom(s, climb, PERI_HI, 1.2)
    s.path("M" + " L".join(f"{a:.1f},{b:.1f}" for a, b in climb), stroke=PERI_HI, sw=1.6,
           extra=' stroke-dasharray="7 5" stroke-linecap="round" stroke-linejoin="round"')
    data_close(s)
    if words:
        caps(s, tx(8.0) + 8, y + h - 12, "Eight seconds ago", 11, SKY_DIM, track=0.12)
        caps(s, gx1, y + h - 12, "Now", 11, SKY_DIM, anchor="end", track=0.12)
        s.text((gx0 + gx1) / 2, y + h - 12, "a band's width: the tail's level there, 48 dB", 11, SKY_DIM, SANS, 400,
               "middle")
    return ty, tx


# ------------------------------------------------------------------ the endless rail
def infinity(s, cx, cy, ink, sw=1.8):
    s.path(f"M{cx},{cy} C{cx + 4},{cy - 7} {cx + 12},{cy - 7} {cx + 12},{cy} C{cx + 12},{cy + 7} {cx + 4},{cy + 7} "
           f"{cx},{cy} C{cx - 4},{cy - 7} {cx - 12},{cy - 7} {cx - 12},{cy} C{cx - 12},{cy + 7} {cx - 4},{cy + 7} {cx},{cy} Z",
           stroke=ink, sw=sw)


def flake(s, cx, cy, r, ink, sw=1.5):
    for k in range(3):
        a = math.radians(90 + k * 60)
        s.line(*pt(cx, cy, r, a), *pt(cx, cy, -r, a), ink, sw)
        for sgn in (1, -1):
            bx, by = pt(cx, cy, sgn * r * 0.6, a)
            for d in (35, -35):
                s.line(bx, by, *pt(bx, by, r * 0.32, a + math.radians(180 if sgn > 0 else 0) + math.radians(d)), ink, 1)


def rail_key(s, x, y, w, h, lab, on, glyph):
    s.rect(x, y, w, h, 5, fill=s.lin([(0, "#23264a"), (1, "#0f1127")]), stroke="#2c1f06", sw=1.4)
    s.rect(x + 1, y + 1, w - 2, h - 2, 4, fill="none", stroke=PERI if on else "#3a3e6c", sw=1.2 if on else 0.8)
    glyph(s, x + 22, y + h / 2, PERI_HI if on else "#c9cbef")
    s.text(x + 40, y + h / 2 + 4.5, lab, 12.5, "#f2f2ff" if on else "#dedff7", SANS, 500)


def rail(s, x, y, w, h=52):
    """The endless rail on the sky's foot: Infinite, Freeze, Sustain, the input and ducking lamps."""
    s.rect(x, y, w, h, 5, fill=s.lin([(0, BRASS[0]), (0.5, BRASS[1]), (1, BRASS[2])]), stroke="#3d2c0a", sw=1)
    s.line(x + 6, y + 1.2, x + w - 6, y + 1.2, "#fff3c4", 0.8, op=0.7)
    if THEME == "night":
        s.rect(x, y, w, h, 5, fill="#000", op=0.18)
    caps(s, x + 16, y + h / 2 + 4, "Endless", 11.5, BRASS_INK, weight=600, track=0.16)
    kx = x + 16 + caps_w("Endless", 11.5, 0.16, 600) + 16
    rail_key(s, kx, y + 9, 118, h - 18, "Infinite", INF, lambda s_, cx, cy, ink: infinity(s_, cx, cy, ink))
    rail_key(s, kx + 128, y + 9, 108, h - 18, "Freeze", FREEZE, lambda s_, cx, cy, ink: flake(s_, cx, cy, 7, ink))
    sx0 = kx + 128 + 108 + 26
    sx1 = x + w - 204
    caps(s, sx0, y + 18, "Sustain", 11, BRASS_INK, weight=600, track=0.16)
    s.text(sx1, y + 18, f"{ISUS * 100:.0f} %", 11.5, BRASS_INK, MONO, 600, "end")
    s.rect(sx0, y + 28, sx1 - sx0, 9, 4.5, fill="#14163a", stroke="#3d2c0a", sw=1)
    s.rect(sx0 + 1.5, y + 29.5, (sx1 - sx0 - 3) * ISUS, 6, 3, fill=s.lin([(0, PERI), (1, PERI_HI)], x2=1, y2=0))
    hx = sx0 + (sx1 - sx0) * ISUS
    s.rect(hx - 5, y + 24, 10, 17, 2, fill=s.lin([(0, "#f4f5f7"), (1, "#8e95a2")]), stroke="#2a2d36", sw=0.8)
    for i, (lab, col) in enumerate((("Input", "#7d88ff"), ("Ducking", "#ff7a8a"))):
        lx = x + w - 150 + i * 88
        caps(s, lx, y + 18, lab, 11, BRASS_INK, weight=600, track=0.10, anchor="middle")
        s.circle(lx, y + 34, 7, fill="#14163a", stroke="#3d2c0a", sw=1)
        s.circle(lx, y + 34, 4.5, fill=mix(col, "#000000", 0.6))


# ------------------------------------------------------------------ the astrolabe (the shimmer's voices)
def ring_r(R, st):
    """The rete's rings: the octave by the distance from the centre, −36 st inmost, +36 outmost."""
    return R * (0.16 + 0.56 * (st + 36) / 72.0)


def voice_pt(cx, cy, R, st):
    """A voice on the astrolabe: the ring its octave, the angle its note in the octave (0 at top,
    a semitone every 30° clockwise)."""
    octave = 12 * math.floor((st + 0.0001) / 12) if st >= 0 else -12 * math.ceil(-st / 12)
    within = st - octave
    a = math.radians(-90 + within * 30)
    return pt(cx, cy, ring_r(R, octave), a), a


def astrolabe(s, cx, cy, R, words=True, small=False):
    """The brass astrolabe: the mater with its throne, the limb's twelve notes, the octave
    rings of the rete; the alidade (the first voice, lit periwinkle) and the fine needle (the
    second voice, orchid, dim at level 0)."""
    # throne and shackle
    s.circle(cx, cy - R - 14, 9, fill="none", stroke=BRASS[1], sw=3)
    s.path(f"M{cx - 30},{cy - R + 6} Q{cx},{cy - R - 18} {cx + 30},{cy - R + 6} Z",
           fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]), stroke="#3d2c0a", sw=1)
    s.circle(cx, cy + 3, R, fill="#000", op=0.45, filt=s.shadow(4, 5, 0.5))
    s.circle(cx, cy, R, fill=s.rad([(0, BRASS[0]), (0.88, LIMB), (1, "#8a6824")]), stroke="#3d2c0a", sw=1.2)
    s.circle(cx, cy, R * 0.82, fill=s.rad([(0, "#e6c26a"), (1, "#a97f2c")], cx=0.45, cy=0.4, r=0.8),
             stroke="#5c4310", sw=1)
    if THEME == "night":
        s.circle(cx, cy, R, fill="#000", op=0.14)
    # the limb: twelve notes
    for i in range(12):
        a = math.radians(-90 + i * 30)
        s.line(*pt(cx, cy, R * 0.82, a), *pt(cx, cy, R * 0.86, a), BRASS_INK, 1.4)
        for j in range(1, 5):
            aa = a + math.radians(j * 6)
            s.line(*pt(cx, cy, R * 0.82, aa), *pt(cx, cy, R * 0.84, aa), BRASS_INK, 0.8)
        tx_, ty_ = pt(cx, cy, R * 0.92, a)
        s.text(tx_, ty_ + 4.5, str(i), 12 if not small else 11, BRASS_INK, SANS, 600, "middle")
    # the rete's octave rings
    for st in range(-36, 37, 12):
        rr = ring_r(R, st)
        s.circle(cx, cy, rr, fill="none", stroke="#5c4310", sw=1.1 if st else 1.6, op=0.85)
    # the rete's open work: the ecliptic (an offset ring) and its star pointers
    ecx, ecy, er = cx, cy - R * 0.17, R * 0.5
    s.circle(ecx, ecy, er, fill="none", stroke="#4a360d", sw=2.4, op=0.8)
    s.circle(ecx, ecy, er, fill="none", stroke="#f0d184", sw=1.1, op=0.9)
    for k, a in enumerate((-150, -100, -20, 35, 80, 140, 200)):
        ar = math.radians(a)
        bx_, by_ = pt(ecx, ecy, er, ar)
        tipx, tipy = pt(ecx, ecy, er * (1.22 if k % 2 else 0.78), ar)
        side = (math.cos(ar + math.pi / 2) * 3.2, math.sin(ar + math.pi / 2) * 3.2)
        s.poly([(bx_ + side[0], by_ + side[1]), (tipx, tipy), (bx_ - side[0], by_ - side[1])],
               fill="#f0d184", stroke="#4a360d", sw=0.8, closed=True)
    if words:
        # each ring named where it crosses the ray to the 3 (free of both needles), one above
        # the ray and the next below, so neighbours never touch
        for i, st in enumerate((-36, -24, -12, 0, 12, 24, 36)):
            rr = ring_r(R, st)
            lab = num(f"{st:+d}") if st else "0"
            lw = tw(lab, 11, MONO, 600)
            lx, ly = cx + rr, cy + (-9 if i % 2 == 0 else 9)
            s.rect(lx - lw / 2 - 3, ly - 6.5, lw + 6, 13, 3, fill="#ecc96f", stroke="#5c4310", sw=0.6)
            s.text(lx, ly + 4, lab, 11, BRASS_INK, MONO, 600, "middle")
    data_open(s)
    (fx, fy), fa = voice_pt(cx, cy, R, PA)
    (sx, sy), sa = voice_pt(cx, cy, R, PB)
    # the alidade: a broad rule through the centre to the first voice
    ax0, ay0 = pt(cx, cy, -R * 0.78, fa)
    ax1, ay1 = pt(cx, cy, R * 0.78, fa)
    s.line(ax0, ay0, ax1, ay1, "#4a360d", 7)
    s.line(ax0, ay0, ax1, ay1, "#e9c977", 4.5)
    # the fine needle to the second voice
    s.line(cx, cy, *pt(cx, cy, R * 0.78, sa), "#4a360d", 2.2)
    s.line(cx, cy, *pt(cx, cy, R * 0.78, sa), mix(ORCHID, "#5c4310", 0.55 if PBLVL < 0.01 else 0.0), 1.4)
    data_close(s)
    s.circle(fx, fy, 9, fill="#2a2f6e", stroke="#f6f4ff", sw=1.6)
    s.circle(fx, fy, 5, fill=PERI_HI)
    s.circle(sx, sy, 7.5, fill="#3a2440", stroke=ORCHID, sw=1.4)
    s.circle(sx, sy, 3.5, fill=mix(ORCHID, "#3a2440", 0.55 if PBLVL < 0.01 else 0.0))
    s.circle(cx, cy, 6, fill=BRASS[0], stroke="#3d2c0a", sw=1)


# ------------------------------------------------------------------ the tubes (the decay by octave)
def tubes(s, x, y, w, h, words=True):
    """Eight glass tubes on brass rails, one an octave: each glows to the decay the tank
    achieves in its octave (log 0.3 … 60 s); the decay set is the dotted line."""
    lab_w = 44
    t0, t1 = y + 30, y + h - 30
    s.rect(x + lab_w, t0 - 8, w - lab_w, 7, 3, fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]))
    s.rect(x + lab_w, t1 + 1, w - lab_w, 7, 3, fill=s.lin([(0, BRASS[0]), (1, BRASS[2])]))

    def ty(sec):
        return t1 - (t1 - t0) * lognorm(sec, 0.3, 60.0)
    for sec, lab in ((60, "60 s"), (10, "10 s"), (1, "1 s")):
        s.text(x + lab_w - 8, ty(sec) + 4, lab, 11, DIM, MONO, 500, "end")
    n = len(OCTAVES)
    cw = (w - lab_w) / n
    tw_ = min(34, cw * 0.5)
    for i, f in enumerate(OCTAVES):
        cx = x + lab_w + cw * (i + 0.5)
        s.rect(cx - tw_ / 2, t0, tw_, t1 - t0, tw_ / 2, fill=GLASS, stroke="#5c608f", sw=1)
    data_open(s)
    for i, f in enumerate(OCTAVES):
        cx = x + lab_w + cw * (i + 0.5)
        sec = t60_at(f)
        top = ty(sec)
        if GLOW:
            s.rect(cx - tw_ / 2 - 4, top - 6, tw_ + 8, t1 - top + 4, tw_ / 2, fill=PERI, op=0.16)
        s.rect(cx - tw_ / 2 + 3, top, tw_ - 6, t1 - top - 2, (tw_ - 6) / 2,
               fill=s.lin([(0, PERI_HI), (0.25, PERI), (1, mix(PERI, "#1a1550", 0.5))]))
    data_close(s)
    for i, f in enumerate(OCTAVES):
        cx = x + lab_w + cw * (i + 0.5)
        s.rect(cx - tw_ / 2 + 5, t0 + 6, 3, t1 - t0 - 12, 1.5, fill="#ffffff", op=0.12)
    for i, f in enumerate(OCTAVES):
        cx = x + lab_w + cw * (i + 0.5)
        sec = t60_at(f)
        s.text(cx, t0 - 14, f"{sec:.1f} s", 11.5, INK, MONO, 600, "middle")
        s.text(cx, t1 + 24, f"{f // 1000} kHz" if f >= 1000 else f"{f} Hz", 11, DIM, MONO, 500, "middle")
    yd = ty(DECAY)
    s.line(x + lab_w + 4, yd, x + w - 4, yd, INK, 1.2, dash="2 4")
    return ty


# ------------------------------------------------------------------ the values as the knobs read them
def V():
    return dict(
        size=(SIZE, 0.6), pre=(PRE / 1000, 0.02), psync=(PSYNC / 8, 0.0), diff=(DIFF, 0.75),
        decay=(lognorm(DECAY, 0.3, 60), lognorm(4.0, 0.3, 60)),
        hhz=(lognorm(HHZ, 1000, 20000), lognorm(6000, 1000, 20000)), hdec=(lin(HDEC, 0.1, 1.0), lin(0.5, 0.1, 1.0)),
        lhz=(lognorm(LHZ, 50, 1000), lognorm(250, 50, 1000)), ldec=(lognorm(LDEC, 0.25, 4.0), 0.5),
        shim=(SHIM, 0.0), pa=(lin(PA, -36, 36), lin(12, -36, 36)), pb=(lin(PB, -36, 36), lin(7, -36, 36)),
        pblvl=(PBLVL, 0.0), slo=(lognorm(SLO, 20, 2000), lognorm(300, 20, 2000)),
        shi=(lognorm(SHI, 1000, 20000), lognorm(9000, 1000, 20000)),
        mdepth=(MDEPTH, 0.3), mrate=(lognorm(MRATE, 0.02, 10), lognorm(0.4, 0.02, 10)), bloom=(BLOOM / 4000, 0.0),
        duck=(DUCK / 48, 0.0), dthr=(lin(DTHR, -60, 0), lin(-30, -60, 0)),
        datt=(lognorm(DATT, 0.1, 500), lognorm(10, 0.1, 500)), drel=(lognorm(DREL, 10, 5000), lognorm(400, 10, 5000)),
        lcut=(lognorm(LCUT, 20, 1000), 0.0), hcut=(lognorm(HCUT, 1000, 20000), 1.0), width=(WIDTH / 1.5, 1 / 1.5),
        mix=(MIX, 0.0), out=(lin(OUT, -24, 24), 0.5))


def cell(s, key, cx, top, lab, val, unit, r=21, ww=70, size=12):
    v, d = V()[key]
    return knob_cell(s, cx, top, lab, v, val, unit, r=r, ww=ww, default=d, size=size)


def sub(s, x, y, text):
    caps(s, x, y, text, 11, DIM, weight=500, track=0.16)


def divider(s, x, y0, y1):
    s.line(x, y0, x, y1, mix(PLATE, LABEL, 0.18), 1)


# ------------------------------------------------------------------ A «Astrolabio»
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE[1], theme=theme)
    case(s)
    # ---- left: the shimmer's voices, the shimmer, motion and ducking
    card(s, 16, 48, 508, 414)
    title(s, 32, 72, "Shimmer voices", 476)
    astrolabe(s, 270, 270, 166)
    s.text(270, 452, f"First voice {PA:+d} st", 12, ACC if THEME != "paper" else "#3d379c", SANS, 600, "end")
    s.text(278, 452, f"· Second voice {PB:+d} st, level {PBLVL * 100:.0f} %", 12, LABEL, SANS, 500)
    card(s, 16, 470, 508, 202)
    title(s, 32, 494, "Shimmer", 320)
    cell(s, "shim", 80, 512, "Amount", f"{SHIM * 100:.0f}", "%", r=31, ww=78)
    cell(s, "pa", 170, 512, "First voice", f"{PA:+d}", "st")
    cell(s, "pb", 248, 512, "Second voice", f"{PB:+d}", "st")
    cell(s, "pblvl", 326, 512, "Second level", f"{PBLVL * 100:.0f}", "%")
    divider(s, 369, 490, 658)
    sub(s, 384, 494, "Tone")
    cell(s, "slo", 412, 512, "Low cut", f"{SLO:.0f}", "Hz", ww=68)
    cell(s, "shi", 482, 512, "High cut", f"{SHI / 1000:.1f}", "kHz", ww=68)
    card(s, 16, 680, 508, 190)
    title(s, 32, 704, "Motion", 190)
    cell(s, "mdepth", 54, 718, "Depth", f"{MDEPTH * 100:.0f}", "%", ww=62, r=24)
    cell(s, "mrate", 122, 718, "Rate", f"{MRATE:.2f}", "Hz", ww=62, r=24)
    cell(s, "bloom", 190, 718, "Bloom", f"{BLOOM:.0f}", "ms", ww=62, r=24)
    divider(s, 228, 700, 856)
    title(s, 240, 704, "Ducking", 274)
    cell(s, "duck", 272, 718, "Range", f"{DUCK:+.1f}", "dB", ww=62, r=24)
    cell(s, "dthr", 344, 718, "Threshold", f"{DTHR:.1f}", "dB", ww=62, r=24)
    cell(s, "datt", 414, 718, "Attack", f"{DATT:.1f}", "ms", ww=62, r=24)
    cell(s, "drel", 482, 718, "Release", f"{DREL:.0f}", "ms", ww=62, r=24)
    # ---- right: the sky, the rail, the decay, space and output
    sky(s, 549, 57, 766, 268)
    rail(s, 540, 342, 784, 52)
    card(s, 540, 402, 784, 270)
    title(s, 556, 426, "Decay by octave", 520)
    cell(s, "decay", 612, 440, "Decay", f"{DECAY:.2f}", "s", r=31, ww=84)
    tubes(s, 664, 434, 446, 224)
    divider(s, 1118, 418, 658)
    sub(s, 1132, 440, "Damping")
    cell(s, "hhz", 1176, 446, "High corner", f"{HHZ / 1000:.1f}", "kHz", r=19, ww=72)
    cell(s, "hdec", 1270, 446, "High decay", f"{HDEC:.2f}", "×", r=19, ww=66)
    cell(s, "lhz", 1176, 552, "Low corner", f"{LHZ:.0f}", "Hz", r=19, ww=72)
    cell(s, "ldec", 1270, 552, "Low decay", f"{LDEC:.2f}", "×", r=19, ww=66)
    card(s, 540, 680, 384, 190)
    title(s, 556, 704, "Space", 150)
    sub(s, 726, 704, "Tank")
    pills(s, 772, 689, 140, 22, ["8 lines", "16 lines"], 1 if LINES16 else 0, size=11.5)
    cell(s, "size", 590, 718, "Size", f"{SIZE * 100:.0f}", "%", r=24)
    cell(s, "pre", 682, 718, "Pre-delay", f"{PRE:.1f}", "ms", r=24)
    cell(s, "psync", 774, 718, "Sync", "Free", "", r=24)
    cell(s, "diff", 866, 718, "Diffusion", f"{DIFF * 100:.0f}", "%", r=24)
    card(s, 932, 680, 392, 190)
    title(s, 948, 704, "Output", 360)
    for i, (k, lab, val, u) in enumerate((("lcut", "Low cut", f"{LCUT:.0f}", "Hz"),
                                         ("hcut", "High cut", f"{HCUT / 1000:.1f}", "kHz"),
                                         ("width", "Width", f"{WIDTH * 100:.0f}", "%"),
                                         ("mix", "Mix", f"{MIX * 100:.0f}", "%"),
                                         ("out", "Output", f"{OUT:+.1f}", "dB"))):
        cell(s, k, 972 + i * 76, 718, lab, val, u, r=24, ww=68)
    return s


# ------------------------------------------------------------------ B «Bóveda»
def option_b():
    """The sky across the window as the hero, the astrolabe a medallion set into its corner;
    the rail under it; the tubes and every knob in one deck below."""
    use("slate")
    s = frame(UNIT, CASE[1])
    case(s)
    sky(s, 25, 57, 1290, 330)
    s.circle(1188, 246, 116, fill=GLASS)
    astrolabe(s, 1188, 250, 102, words=False, small=True)
    rail(s, 16, 404, 1308, 52)
    card(s, 16, 466, 1308, 404)
    title(s, 32, 490, "Decay by octave", 420)
    tubes(s, 28, 500, 420, 200)
    cell(s, "decay", 520, 500, "Decay", f"{DECAY:.2f}", "s", r=31, ww=84)
    row1 = [("size", "Size", f"{SIZE * 100:.0f}", "%"), ("pre", "Pre-delay", f"{PRE:.1f}", "ms"),
            ("psync", "Sync", "Free", ""), ("diff", "Diffusion", f"{DIFF * 100:.0f}", "%"),
            ("hhz", "High corner", f"{HHZ / 1000:.1f}", "kHz"), ("hdec", "High decay", f"{HDEC:.2f}", "×"),
            ("lhz", "Low corner", f"{LHZ:.0f}", "Hz"), ("ldec", "Low decay", f"{LDEC:.2f}", "×")]
    for i, (k, lab, val, u) in enumerate(row1):
        cell(s, k, 640 + i * 84, 500, lab, val, u, r=22, ww=70, size=11.5)
    sub(s, 640, 640, "Tank")
    pills(s, 690, 626, 140, 22, ["8 lines", "16 lines"], 1)
    row2 = [("shim", "Amount", f"{SHIM * 100:.0f}", "%"), ("pa", "First voice", f"{PA:+d}", "st"),
            ("pb", "Second voice", f"{PB:+d}", "st"), ("pblvl", "Second level", "0", "%"),
            ("slo", "Low cut", f"{SLO:.0f}", "Hz"), ("shi", "High cut", f"{SHI / 1000:.1f}", "kHz"),
            ("mdepth", "Depth", "35", "%"), ("mrate", "Rate", "0.35", "Hz"), ("bloom", "Bloom", "0", "ms"),
            ("duck", "Range", "+0.0", "dB"), ("dthr", "Threshold", "-30.0", "dB"), ("datt", "Attack", "10.0", "ms"),
            ("drel", "Release", "400", "ms"), ("lcut", "Low cut", "20", "Hz"), ("hcut", "High cut", "20.0", "kHz"),
            ("width", "Width", "100", "%"), ("mix", "Mix", "35", "%"), ("out", "Output", "-0.9", "dB")]
    for i, (k, lab, val, u) in enumerate(row2):
        cell(s, k, 52 + i * 72.5, 726, lab, val, u, r=19, ww=62, size=11)
    return s


def pairs():
    limb_at_numbers = mix(LIMB, "#8a6824", 0.33)
    return [
        ("card label", LABEL, PLATE, "text"), ("dim words on card", DIM, PLATE, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("tube readings", INK, PLATE, "text"), ("pill off", DIM, WELL, "text"),
        ("pill on", KEY_ON_INK, KEY_ON, "text"), ("pill on mark", KEY_ON, WELL, "ui"),
        ("value arc", ACC_ARC, PLATE, "ui"), ("knob rim", RIM, PLATE, "ui"),
        ("default notch", NOTCH, PLATE, "ui"), ("pointer dot (Paper: its ring)", ACC, BODY, "ui"),
        ("track", TRACK, PLATE, "decor"), ("card tick", ACC, PLATE, "ui"),
        ("sky words", SKY_INK, GLASS, "text"), ("sky dim words", SKY_DIM, GLASS, "text"),
        ("tail band", PERI, GLASS, "ui"), ("climb", PERI_HI, GLASS, "ui"),
        ("tube fill", PERI, GLASS, "ui"), ("decay set line", INK, PLATE, "ui"),
        ("astrolabe notes", BRASS_INK, limb_at_numbers, "text"), ("ring names", BRASS_INK, "#ecc96f", "text"),
        ("first voice", PERI_HI, "#2a2f6e", "ui"), ("second voice ring", ORCHID, BRASS[1], "decor"),
        ("rail words", BRASS_INK, BRASS[1], "text"), ("rail key words", "#dedff7", "#1a1d3f", "text"),
        ("sustain fill", PERI, "#14163a", "ui"), ("first voice caption", ACC if THEME != "paper" else "#3d379c", PLATE, "text"),
    ]


TEXT = dict(
    hoy_es="Ya tenía carácter: el cielo en su marco de latón, el astrolabio de las voces y los tubos de la caída "
           "por octava. Le faltaba orden: el astrolabio pequeño en una esquina, y debajo seis tarjetas con 27 "
           "perillas chicas, todas iguales, sin una que mande.",
    piel_es="Se conserva: el azul noche satinado, el cielo de cristal oscuro en marco de latón, la cola en "
            "pervinca y la segunda voz en orquídea, perillas de goma blanda, interruptores en píldora, mayúsculas "
            "finas y espaciadas; el astrolabio y los tubos de vidrio, que siguen siendo controles (se arrastran).",
    A_es="El astrolabio crece y manda en la columna izquierda (Ø 330): la alidada es la primera voz y la aguja "
         "fina la segunda —el ángulo es la nota dentro de la octava, el anillo la octava—, con Cantidad como "
         "perilla protagonista bajo él. A la derecha, el cielo: cada carril de +12 st es una banda tan ancha como "
         "el nivel de la cola en ese momento (calculado con la caída y la subida del shimmer), con la subida de "
         "una nota en línea discontinua. Bajo el cielo, el riel Sin fin. Los tubos de la caída por octava, "
         "calculados con la ley de los estantes del tanque, con Caída como segunda protagonista y la "
         "amortiguación a su lado (lo que los forma). Abajo, Movimiento, Atenuación, Espacio y Salida con "
         "perillas de 48 px.",
    B_es="El cielo ocupa todo el ancho como protagonista, con el astrolabio como medallón en su esquina; debajo, "
         "el riel, los tubos y todas las perillas en una sola placa (un boceto: en español no caben las "
         "etiquetas de la fila larga).",
    why_es="A pone cada instrumento junto a lo que lo gobierna —el astrolabio con el shimmer, los tubos con la "
           "caída y la amortiguación— y da a las dos perillas que más se tocan su tamaño; B lo ve bonito pero "
           "esconde las voces en un medallón y aprieta las perillas.",
    fault_en="strong character (the sky, the astrolabe, the tubes) but no order: a small astrolabe in a corner and "
             "six cards of 27 equal small knobs, none leading",
    A_en="«Astrolabe»: the astrolabe grows into the left column's hero (Ø 330; the alidade the first voice, the fine "
         "needle the second: the angle the note in the octave, the ring the octave) with Amount the shimmer's hero "
         "knob under it; the sky on the right, each +12 st lane a band as wide as the tail's level there (from the "
         "set decay and the shimmer's climb, 48 dB), one note's climb dashed; the endless rail under it; the tubes "
         "by octave from the tank's shelf law with Decay their hero and Damping beside them; Motion, Ducking, Space "
         "and Output at 48 px",
    B_en="«Vault»: the sky across the window as the hero, the astrolabe a medallion in its corner; the rail, the "
         "tubes and every knob in one deck (a sketch: the long row does not fit in Spanish)",
    why_en="A sets each instrument beside what governs it — the astrolabe with the shimmer, the tubes with the decay "
           "and damping — and gives the two most-played knobs their size; B is pretty but hides the voices in a "
           "medallion and crowds the knobs",
)

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the astrolabe the left column's hero with Amount under it, the sky right, the rail, "
                  "the tubes across with Decay their hero and Damping beside them, four calm cards at the foot",
                  "Compared with today's 200 % shot before scoring: every control of today's face is on A (Space 5 + "
                  "Tank, Damping 4, Shimmer 4, Shimmer tone 2, Motion 3, Ducking 4, Output 5; Infinite, Freeze, "
                  "Sustain, the Input and Ducking lamps; the sky's title, its decay/pre-delay/line-length line, the "
                  "lanes 0 … +48, eight seconds ago / now; the astrolabe's notes, rings, both voices and the voices' "
                  "caption; the tubes' readings, 60 / 10 / 1 s, the dotted decay and the octaves)"],
         still=["the astrolabe's ring names collided on one line", "the sky's lanes read as flat bars",
                "the bottom cards half empty; Motion's wells touched"]),
    dict(n=2, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["The astrolabe's rings named where they cross the ray to the 3 (free of both needles), one above "
                  "the ray and the next below, so no two names touch",
                  "The sky drawn from the tail's law: each phrase decays by the set decay and climbs a lane per "
                  "3.5 s (the mean line over the shimmer's share), the energy spread over the lanes as a Poisson "
                  "share, the shimmer's high cut thinning the top; a band's width is its level over 48 dB (said "
                  "on the glass); the glows as a core in a halo; the lane guides out of the data",
                  "The foot rebalanced: Motion and Ducking 68 / 70 px apart with their wells clear; the four foot "
                  "cards 190 px, the knobs 48 px",
                  "Night its own: the phosphor blooms on the bands, the climb and the tubes; the brass a step dimmer",
                  "Measured (measure2) in Slate, Paper and Night: covered none, smallest text 11 px, knobs 38 / 42 "
                  "/ 48 px, Amount and Decay 62 px; contrast: every pair passes"],
         still=["at 2×: numbers printed with a hyphen where the kit prints a true minus",
                "the astrolabe without its rete reads as a dial",
                "Spanish: «Entrada» and «Atenuación» on the rail overlap by 3 px"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The true minus on every printed number (wells, ring names)",
                  "The rete drawn: the ecliptic (an offset ring) and seven star pointers, under the ring names and "
                  "the needles, so the astrolabe reads as one",
                  "The rail's lamps 88 px apart and the sustain slider shortened for them; Spanish measured with the "
                  "real font in every slot (Primera voz 64 / Segunda voz 68 / Nivel segunda 76 px in 78-px cells; "
                  "Profundidad 67 px; Entrada 57 and Atenuación 81 px now 19 px apart)",
                  "Amount's label on the row's line with the others",
                  "Review (mine, trying to withdraw the 10): compared again with today's 200 % shot — every control "
                  "and reading on A, arcs from the defaults, notches at Size, Pre-delay, Diffusion, Decay, the "
                  "corners, Depth, Rate, Threshold, Width and Output; the tubes' readings equal today's (6.5 … 3.9 s, "
                  "from the shelf law); nothing over data; text ≥ 11 px; knobs ≥ 38 px; the densest window 21 "
                  "items against a median of 7.5 (the decay card's head: the tubes' readings and Damping), earned"],
         still=["for code: the astrolabe and the tubes are today's painters (caelum_astro.rs, caelum_desk.rs) at "
                "their new size; the sky's bands need the tank's level per lane (the model above, or telemetry), "
                "a change to caelum_sky.rs; Night's bloom with the kit's glow rings",
                "new strings: «one note's climb: +12 st each pass that shimmers», «a band's width: the tail's "
                "level there, 48 dB», «level» in the voices' caption"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (16, 46, 526, 470), "Slate: el astrolabio, las voces del shimmer"),
                     ("slate", (538, 46, 1330, 400), "Slate: el cielo y el riel Sin fin"),
                     ("paper", (538, 400, 1330, 680), "Paper: la caída por octava y la amortiguación"),
                     ("night", (16, 466, 526, 872), "Night: shimmer, movimiento y atenuación")],
                    note="Misma ventana (1340 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
