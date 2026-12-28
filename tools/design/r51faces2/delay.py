"""Delay (stereo delay, 1000 × 640) — round 51 faces, second batch (design only).

Its skin kept (kit/skin/tone.rs DELAY): a tape echo at night — oxblood vinyl (Material::Tolex),
the echoes on a phosphor screen in coral that cools to rust as the tone darkens each repeat
(Display::Phosphor), skirted knobs (KnobShape::Skirted), rockers, an engraved plate, screws,
printed rules, tracked capitals, mono values.

A «Eco de cinta» (pick): the screen is the delay — the echoes on the bar's beat grid, left lane
    over right (ping-pong), each repeat cooler and darker as the tone takes its top; the time,
    the feedback and the tone are handles on the picture, what is heard in a strip under the ruler. Below,
    an engraved deck: Time as the hero dial (the note's base printed round it, its feel in
    three keys beside), Feedback the second hero, Tone, ping-pong and Mix.
B «Rejilla de notas»: the 27 note values as a matrix of keys at the left, the echoes on a bar
    in the middle, a column of knobs at the right.
"""
import math

from common2 import OUT, frame, save, standard_sheets, data_open, data_close
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, segmented, led, screw, contrast  # noqa: F401

UNIT = "delay"
NAME_ES = "Delay (eco estéreo)"
DIRS = {"A": "«Eco de cinta»", "B": "«Rejilla de notas»"}
PICK = "A"

# The displays stay dark in every theme.
SCREEN = "#120709"
GRID = "#3a1a20"
GRID_HI = "#5a2a32"
CORAL = "#ff7d8e"
RUST = "#d98262"
PH_INK = "#f6dfe1"
PH_DIM = "#c79aa0"
DRY = "#e9d6d8"
THEMES = {
    "slate": dict(GLOW=0, DECK="#3b2226", TOLEX=("#3b2226", "#4a2b30"), PLATE="#24141a", PLATE_EDGE="#0c0507",
                  ENGRAVE="#e6c9cc", LABEL="#ecd6d8", DIM="#bf9ca1", INK="#fbeff0", ACC="#ff7d8e",
                  ACC_T="#ff8d9c", WELL="#0d0608", WELL_EDGE="#000000", SKIRT="#191013", SCALE="#cfaeb2",
                  RULE="#6a3d45", BEZEL=("#5a4448", "#1a0f12"), KEY="#2f1c21", KEY_ON_INK="#1a0b0e",
                  SHADE=0.45, SCREW="#a8989a"),
    "paper": dict(GLOW=0, DECK="#d8c4c4", TOLEX=("#d8c4c4", "#cdb6b7"), PLATE="#efe4e3", PLATE_EDGE="#a68e90",
                  ENGRAVE="#5a2f36", LABEL="#3d2227", DIM="#6b4a50", INK="#24100f", ACC="#b3263e",
                  ACC_T="#9e1d33", WELL="#fbf7f6", WELL_EDGE="#9c8487", SKIRT="#1c1214", SCALE="#5a3a40",
                  RULE="#b89a9e", BEZEL=("#8e7b7e", "#3a2a2e"), KEY="#e2d3d3", KEY_ON_INK="#ffffff",
                  SHADE=0.14, SCREW="#8d8283"),
    "night": dict(GLOW=2.6, DECK="#160a0c", TOLEX=("#160a0c", "#21100f"), PLATE="#120809", PLATE_EDGE="#000000",
                  ENGRAVE="#d9bcc0", LABEL="#e4cdd0", DIM="#b0919a", INK="#f6eaeb", ACC="#ff7d8e",
                  ACC_T="#ff8d9c", WELL="#080304", WELL_EDGE="#000000", SKIRT="#130a0c", SCALE="#c0a0a5",
                  RULE="#55303a", BEZEL=("#3e2c30", "#0e0708"), KEY="#24141a", KEY_ON_INK="#1a0b0e",
                  SHADE=0.55, SCREW="#8a7c7e"),
}
THEME = "slate"
ROCK, ROCK_DIM = "#1c1013", "#b9979c"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The unit's state on the boards: 1/8 dotted at 120 BPM, feedback 42 %, tone 4.5 kHz,
# ping-pong, mix 20 % (today's shot).
T_MS, FB, TAIL_S = 375.0, 0.42, 3.0
REPEATS = 8  # 0.42^n under −60 dB at n = 8


# ------------------------------------------------------------------ parts
def tw(text, size, family, weight, track=0.0):
    """A text's width with the real font (measure2's measure)."""
    from measure2 import text_box
    b = text_box(0, 0, text, size, family, weight, "start", track * size)
    return b[2] - b[0]


def tolex(s):
    """The vinyl covering (Material::Tolex): a fine pebble grain in two tones."""
    if THEME == "paper":  # a light vinyl: a soft grain, no dark specks (they read as dirt)
        return s.grain(TOLEX[0], "#ffffff", n=900, size=110, seed=11, rmax=1.0, op=0.35)
    return s.grain(TOLEX[0], TOLEX[1], n=1400, size=110, seed=11, rmax=1.1, op=0.55)


def engraved(s, x, y, w, title, size=12):
    """An engraved section name with printed rules either side (Plate::Engraved)."""
    tw = len(title) * size * 0.78 + size * 0.16 * len(title)
    cx = x + w / 2
    s.text(cx, y + 4, title, size, ENGRAVE, SANS, 600, "middle", track=0.16, upper=True)
    s.line(x, y, cx - tw / 2 - 10, y, RULE, 1)
    s.line(cx + tw / 2 + 10, y, x + w, y, RULE, 1)


def skirted(s, cx, cy, r, v, default=0.0, ticks=11, labels=None, fs=11, arc_on=True):
    """A skirted knob (KnobShape::Skirted): a wide black skirt with a silver index line, a
    smaller fluted cap; a printed scale on the plate round it; the value arc in coral."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = labels is not None and labels[i] != ""
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (11 if big else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.3 if big else 1)
        if big:
            # clear of the tick by the label's own half-width along the ray (mono: 0.6 em a glyph)
            hw = 0.3 * fs * len(labels[i])
            lx, ly = pt(cx, cy, r + 15 + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.45, a)
            s.text(lx, ly + fs * 0.36, labels[i], fs, SCALE, MONO, 500, "middle")
    if arc_on and abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1, r, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.65))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.4))]))
    s.circle(cx, cy, r - 0.8, fill="none", stroke="#ffffff", sw=0.7, op=0.12)
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.66, a)
    x1, y1 = pt(cx, cy, r - 2, a)
    s.line(x0, y0, x1, y1, "#e9e4e4", max(1.8, r * 0.07))
    s.circle(cx, cy, r - 1.6, fill="none", stroke=mix(SKIRT, "#ffffff", 0.32), sw=1.2, op=0.7)
    if r >= 28:  # the heroes' skirt carries a brushed nickel band
        s.circle(cx, cy, r * 0.86, fill="none", stroke=s.lin([(0, "#e8e4e2"), (0.5, "#8e8789"), (1, "#5b5456")]),
                 sw=r * 0.1)
    cr = r * 0.7
    n = 18
    flutes = []
    for i in range(n * 2):
        aa = 2 * math.pi * i / (n * 2)
        rr = cr if i % 2 == 0 else cr * 0.93
        flutes.append(pt(cx, cy, rr, aa))
    s.poly(flutes, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.24)), (1, mix(SKIRT, "#000000", 0.2))]), closed=True)
    s.circle(cx, cy, cr * 0.8, fill=s.rad([(0, mix(SKIRT, "#ffffff", 0.2)), (1, SKIRT)], cx=0.4, cy=0.3, r=0.8))


def vwell(s, cx, y, w, value, unit, size=12.5):
    well(s, cx - w / 2, y, w, 22, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        s.text(cx + 6, y + 15.5, value, size, INK, MONO, 500, "end")
        s.text(cx + 9, y + 15.5, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + 15.5, value, size, INK, MONO, 500, "middle")


def rocker(s, x, y, w, h, labels, on):
    """A two-way rocker (SwitchShape::Rocker): a dark bezel, the paddle tipped towards the
    chosen word, which is lit; the other dim."""
    s.rect(x, y, w, h, 4, fill=ROCK, stroke=PLATE_EDGE, sw=1)
    half = w / 2
    px = x + 3 + (half if on == 1 else 0)
    s.rect(px, y + 3, half - 6, h - 6, 3,
           fill=s.lin([(0, "#3a2a2e"), (1, "#120a0c")]) if True else None)
    s.line(px + 3, y + 4.2, px + half - 9, y + 4.2, "#ffffff", 0.8, op=0.25)
    for i, lab in enumerate(labels):
        cx = x + half * i + half / 2
        col = ACC_T if i == on else DIM
        if i == on:
            s.text(cx, y + h / 2 + 4, lab, 11.5, "#ffb3bd", SANS, 600, "middle", track=0.06, upper=True)
        else:
            s.text(cx, y + h / 2 + 4, lab, 11.5, ROCK_DIM, SANS, 600, "middle",
                   track=0.06, upper=True)


def vrocker(s, x, y, w, h, labels, on):
    """A vertical rocker: the paddle tipped up or down, the chosen word lit beside it."""
    s.rect(x, y, w, h, 5, fill=ROCK, stroke=PLATE_EDGE, sw=1)
    half = h / 2
    py_ = y + 3 + (half if on == 1 else 0)
    s.rect(x + 3, py_, w - 6, half - 6, 3, fill=s.lin([(0, "#3a2a2e"), (1, "#120a0c")]))
    s.line(x + 6, py_ + 1.2, x + w - 6, py_ + 1.2, "#ffffff", 0.8, op=0.25)
    for i, lab in enumerate(labels):
        cy = y + half * i + half / 2
        lit = i == on
        s.text(x + w / 2, cy + 4, lab, 11, "#ffb3bd" if lit else ROCK_DIM, SANS,
               600, "middle", track=0.06, upper=True)


def keys(s, x, y, w, h, labels, chosen, size=11.5):
    """A row of square keys (the feel: straight, dotted, triplet), the chosen one lit coral."""
    n = len(labels)
    gap = 5
    kw = (w - gap * (n - 1)) / n
    for i, lab in enumerate(labels):
        kx = x + i * (kw + gap)
        on = i == chosen
        if on:
            s.rect(kx, y, kw, h, 3, fill=s.lin([(0, mix(ACC, "#ffffff", 0.15)), (1, ACC)]), stroke=PLATE_EDGE, sw=0.8)
            s.text(kx + kw / 2, y + h / 2 + 4, lab, size, KEY_ON_INK, SANS, 600, "middle")
        else:
            s.rect(kx, y, kw, h, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.2))]),
                   stroke=PLATE_EDGE, sw=0.8)
            s.text(kx + kw / 2, y + h / 2 + 4, lab, size, LABEL, SANS, 500, "middle")


def plate(s, x, y, w, h):
    s.rect(x, y + 2, w, h, 6, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.08))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + 6, y + 1, x + w - 6, y + 1, "#ffffff", 0.8, op=0.08)
    for sx, sy in ((x + 12, y + 12), (x + w - 12, y + 12), (x + 12, y + h - 12), (x + w - 12, y + h - 12)):
        screw(s, sx, sy, 4.2, SCREW)


# ------------------------------------------------------------------ the screen
def tone_col(n):
    """Repeat n's colour: coral cooling to rust as the tone takes its top."""
    return mix(CORAL, RUST, min(1.0, (n - 1) / 6))


def screen(s, x, y, w, h, beats=True, handles=True, chips=True, wide=True):
    """The echoes in time, left lane over right, on the bar's beat grid."""
    # the tube's window: a nickel trim (the knobs' metal) round a deep black bezel, the glass
    # with rounded corners and one soft reflection across its top — a phosphor tube, not a panel
    s.rect(x - 9, y - 9, w + 18, h + 18, 12, fill="#000", op=0.5, filt=s.shadow(2, 3, 0.6))
    s.rect(x - 9, y - 9, w + 18, h + 18, 12, fill=s.lin([(0, "#d9d4d2"), (0.45, "#8e8789"), (1, "#4a4446")]))
    s.rect(x - 6.5, y - 6.5, w + 13, h + 13, 10, fill=s.lin([(0, BEZEL[1]), (1, "#050203")]))
    s.rect(x - 1.5, y - 1.5, w + 3, h + 3, 9, fill="#000000")
    s.rect(x, y, w, h, 8, fill=s.rad([(0, "#1c0b0e"), (1, SCREEN)], cx=0.5, cy=0.45, r=0.75))
    s.rect(x + 6, y + 3, w - 12, h * 0.16, 6, fill=s.lin([(0, "#ffffff", 0.06), (1, "#ffffff", 0)]))
    gx0, gx1 = x + 56, x + w - 18
    strip = 30 if (chips and wide) else 0  # what is heard: a strip under the ruler, off the picture
    top_ruler, bot_ruler = y + 30, y + h - 26 - strip
    mid = (top_ruler + bot_ruler) / 2
    lane = (bot_ruler - top_ruler) / 2 - 8
    X = lambda ms: gx0 + (gx1 - gx0) * ms / (TAIL_S * 1000)
    # the beat grid (120 BPM: a beat is 500 ms), the bar line brighter; the note's own steps
    for b in range(0, 7):
        xx = X(b * 500)
        s.line(xx, top_ruler, xx, bot_ruler, GRID_HI if b % 4 == 0 else GRID, 1)
        if beats:
            s.text(xx, y + 19, f"{b // 4 + 1}.{b % 4 + 1}", 11, PH_DIM, MONO, 500, "middle")
    for k in range(1, 9):
        xx = X(k * T_MS)
        s.line(xx, top_ruler + 4, xx, top_ruler + 10, PH_DIM, 1)
    if beats:
        s.text(x + 7, y + 19, "BEAT", 11, PH_DIM, SANS, 600, track=0.0)
    for ms, lab in ((0, "0"), (500, "0.5 s"), (1000, "1.0 s"), (1500, "1.5 s"), (2000, "2.0 s"), (2500, "2.5 s"),
                    (3000, "3.0 s")):
        s.text(X(ms), bot_ruler + 17, lab, 11, PH_DIM, MONO, 400, "middle")
    if strip:
        s.line(x + 10, bot_ruler + 28, x + w - 10, bot_ruler + 28, GRID_HI, 1)
    s.line(gx0, mid, gx1, mid, GRID_HI, 1.2)
    for sign in (-1, 1):
        for db in (-20, -40):
            yy = mid + sign * lane * (1 + db / 60)
            s.line(gx0, yy, gx1, yy, GRID, 1, dash="2 4")
    # the lane names and the dB gutter
    s.text(x + 14, mid - lane * 0.5 + 5, "L", 13, PH_INK, SANS, 600, "middle")
    s.text(x + 14, mid + lane * 0.5 + 5, "R", 13, PH_INK, SANS, 600, "middle")
    for sign in (-1, 1):
        for db in (0, -20, -40):
            s.text(gx0 - 6, mid + sign * lane * (1 + db / 60) + 3.5, "0" if db == 0 else f"−{-db}", 11, PH_DIM,
                   MONO, 400, "end")
    s.text(gx0 - 6, mid + 3.5, "dB", 11, PH_DIM, SANS, 500, "end")
    # the feedback's envelope, both lanes
    env_up, env_dn = [], []
    for k in range(0, 121):
        ms = T_MS + k / 120 * (TAIL_S * 1000 - T_MS)
        n = ms / T_MS
        db = 20 * math.log10(FB) * (n - 1)
        hh = lane * max(0.0, 1 + db / 60)
        env_up.append((X(ms), mid - hh))
        env_dn.append((X(ms), mid + hh))
    # the dry hit and the repeats, each drawn as the hit it is: a burst whose fine ripple (the
    # highs) the tone smooths away a little more at every pass
    def burst(xx, hh, up, n, col, op=1.0):
        bw = 30
        hf = 0.5 ** max(0, n - 1)
        pts = [(xx, mid)]
        for k in range(0, 49):
            t = k / 48
            env = math.exp(-t * 4.2)
            rip = 0.62 + 0.38 * abs(math.sin(2 * math.pi * 2.2 * t)) * (1 - hf) + 0.38 * hf * abs(
                math.sin(2 * math.pi * 9.5 * t + 0.4))
            yy = hh * env * rip
            pts.append((xx + t * bw, mid - yy if up else mid + yy))
        pts.append((xx + bw, mid))
        s.poly(pts, fill=col, op=0.30 * op, closed=True)
        s.poly(pts[1:-1], stroke=col, sw=1.3, op=op)
        s.line(xx, mid, xx, mid - hh if up else mid + hh, col, 2.2, op=op)
        s.circle(xx, mid - hh if up else mid + hh, 2.8, fill=col, op=op)

    data_open(s)
    s.poly(env_up, stroke=CORAL, sw=1.1, op=0.65)
    s.poly(env_dn, stroke=CORAL, sw=1.1, op=0.65)
    s.open(clip=s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h}"/>'))
    passes = [False]
    if GLOW:  # Night: the phosphor blooms — the same traces again under them, blurred
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-50%" y="-50%" width="200%" height="200%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        passes = [gid, False]
    for glow in passes:
        if glow:
            s.raw(f'<g filter="url(#{glow})" opacity="0.9">')
        for up in (True, False):
            burst(X(0), lane, up, 0, DRY, 0.9)
        for n in range(1, REPEATS + 1):
            db = 20 * math.log10(FB) * (n - 1)
            hh = lane * max(0.0, 1 + db / 60)
            burst(X(n * T_MS), hh, n % 2 == 1, n, tone_col(n))
        if glow:
            s.raw("</g>")
    if wide:
        s.text(X(0) + 34, mid - lane + 10, "DRY", 11, PH_INK, SANS, 600, track=0.08)
    s.close()
    data_close(s)
    if handles:
        # time: the first repeat's head, dragged across
        hx, hy = X(T_MS), mid - lane
        s.circle(hx, hy, 8, fill=CORAL, op=0.25)
        s.circle(hx, hy, 5.5, fill="#ffffff", stroke=CORAL, sw=2)
        # its reading sits under the envelope, where nothing is drawn (measure2 checks it)
        tx, ty = hx + 14, hy + 24
        s.line(hx + 4, hy + 5, tx + 6, ty, PH_DIM, 1)
        s.rect(tx, ty, 152, 22, 3, fill="#2a0f14", stroke=GRID_HI, sw=1)
        s.text(tx + 8, ty + 15, "TIME", 11, PH_DIM, SANS, 600, track=0.08)
        s.text(tx + 144, ty + 15, "1/8D · 375 ms", 11.5, PH_INK, MONO, 500, "end")
        # feedback: the envelope's handle on the third repeat (left lane)
        n = 3 if wide else 0
        if n == 0:
            return X, mid, lane
        fx_ = X(n * T_MS)
        fy = mid - lane * (1 + 20 * math.log10(FB) * (n - 1) / 60)
        s.circle(fx_, fy, 5.5, fill=SCREEN, stroke="#ffffff", sw=2)
        bx_, by_ = fx_ + 42, fy + 25
        s.line(fx_ + 4, fy + 4, bx_ + 4, by_, PH_DIM, 1)
        s.rect(bx_, by_, 136, 22, 3, fill="#2a0f14", stroke=GRID_HI, sw=1)
        s.text(bx_ + 8, by_ + 15, "FEEDBACK", 11, PH_DIM, SANS, 600, track=0.08)
        s.text(bx_ + 128, by_ + 15, "42 %", 11.5, PH_INK, MONO, 500, "end")
    if not (chips and wide):
        return X, mid, lane
    # what is heard, in one row under the ruler — readings, then the colour's legend
    yy = y + h - 12
    xx = x + 16
    for k, v in (("REPEATS HEARD", "8"), ("TAIL", "3.00 s"), ("TONE PER REPEAT", "−5.8 dB at 8 kHz")):
        s.text(xx, yy, k, 11, PH_DIM, SANS, 600, track=0.06)
        kw = tw(k, 11, SANS, 600, 0.06)
        s.text(xx + kw + 8, yy, v, 11.5, PH_INK, MONO, 500)
        xx += kw + 8 + tw(v, 11.5, MONO, 500) + 30
    lg = "Each repeat darker: tone 4.5 kHz"
    lx = x + w - 16 - tw(lg, 11, SANS, 500)
    s.text(lx, yy, lg, 11, PH_INK, SANS, 500)
    s.rect(lx - 56, yy - 9, 46, 8, 2, fill=s.lin([(0, CORAL), (1, RUST)], x2=1, y2=0))
    return X, mid, lane


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    s.rect(0, 38, 1000, 578, fill=tolex(s))
    screen(s, 24, 55, 952, 280)
    # the deck
    py, ph = 356, 250
    plate(s, 14, py, 972, ph)
    # TIME
    engraved(s, 34, py + 22, 392, "Time")
    tcx, tcy = 112, py + 128
    s.text(tcx, py + 44, "NOTE VALUE", 11.5, LABEL, SANS, 600, "middle", track=0.12)
    bases = ["1/64", "", "1/16", "", "1/4", "", "1/1", "", "4/1"]
    skirted(s, tcx, tcy, 46, 0.5 - 0.125 / 2, ticks=9, labels=bases, fs=11, arc_on=False)
    vwell(s, tcx, tcy + 76, 104, "1/8D", "", 14)
    # beside the dial: the clock rocker, the feel keys, the time it makes
    bx = 222
    # (the time it makes is read on the screen's Time handle — no form field here)
    s.text(bx, py + 78, "CLOCK", 11.5, LABEL, SANS, 600, track=0.12)
    rocker(s, bx, py + 86, 186, 30, ["Free", "Sync"], 1)
    s.text(bx, py + 152, "FEEL", 11.5, LABEL, SANS, 600, track=0.12)
    keys(s, bx, py + 160, 186, 28, ["Straight", "Dotted", "Triplet"], 1, size=11.5)
    s.line(434, py + 40, 434, py + ph - 20, RULE, 1)
    # REPEATS
    engraved(s, 450, py + 22, 290, "Repeats")
    fcx, fcy = 540, py + 128
    s.text(fcx, py + 44, "FEEDBACK", 11.5, LABEL, SANS, 600, "middle", track=0.12)
    skirted(s, fcx, fcy, 46, 0.42 / 0.95, ticks=11, labels=["0", "", "25", "", "", "50", "", "", "75", "", "95"])
    vwell(s, fcx, fcy + 76, 96, "42", "%", 14)
    ocx, ocy = 676, py + 128
    s.text(ocx, py + 66, "TONE", 11.5, LABEL, SANS, 600, "middle", track=0.12)
    tv = math.log(4500 / 200) / math.log(20000 / 200)
    skirted(s, ocx, ocy, 28, tv, default=1.0, ticks=7, labels=["200", "", "", "", "", "", "20k"], fs=11)
    vwell(s, ocx, ocy + 58, 84, "4.5", "kHz", 12.5)
    s.line(756, py + 40, 756, py + ph - 20, RULE, 1)
    # OUTPUT
    engraved(s, 772, py + 22, 196, "Output")
    mcx, mcy = 822, py + 128
    s.text(mcx, py + 66, "MIX", 11.5, LABEL, SANS, 600, "middle", track=0.12)
    skirted(s, mcx, mcy, 28, 0.2, ticks=5, labels=["0", "", "", "", "100"], fs=11)
    vwell(s, mcx, mcy + 58, 72, "20", "%", 12.5)
    s.text(922, py + 66, "SIDES", 11.5, LABEL, SANS, 600, "middle", track=0.12)
    vrocker(s, 880, py + 80, 84, 96, ["Ping-pong", "Both"], 0)
    s.text(922, py + 204, "Repeats cross sides", 11, DIM, SANS, 500, "middle")
    return s


def pairs():
    k = mix(KEY, "#ffffff", 0.04)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("engraved name", ENGRAVE, PLATE, "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("key word, other", LABEL, k, "text"),
        ("key word, chosen", KEY_ON_INK, ACC, "text"),
        ("rocker word, lit", "#ffb3bd", "#120a0c", "text"),
        ("rocker word, other", ROCK_DIM, ROCK, "text"),
        ("knob scale on plate", SCALE, PLATE, "text"), ("knob arc on plate", ACC, PLATE, "ui"),
        ("skirt on plate", SKIRT, PLATE, "decor"), ("index line on skirt", "#e9e4e4", SKIRT, "ui"),
        ("printed rule", RULE, PLATE, "decor"),
        ("screen ruler text", PH_DIM, SCREEN, "text"), ("screen ink", PH_INK, "#2a0f14", "text"),
        ("chip label", PH_DIM, "#2a0f14", "text"), ("legend text", PH_INK, "#1d0a0e", "text"),
        ("first repeat", CORAL, SCREEN, "ui"), ("last repeat (rust)", RUST, SCREEN, "ui"),
        ("feedback envelope", mix(SCREEN, CORAL, 0.65), SCREEN, "ui"), ("dry hit", mix(SCREEN, DRY, 0.85), SCREEN, "ui"),
        ("beat grid", GRID_HI, SCREEN, "decor"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    use("slate")
    s = frame(UNIT, DECK)
    s.rect(0, 38, 1000, 578, fill=tolex(s))
    plate(s, 14, 48, 254, 560)
    engraved(s, 30, 70, 222, "Note value")
    bases = ["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1/1", "2/1", "4/1"]
    feels = ["", "D", "T"]
    s.text(96, 98, "STRAIGHT", 9.5, DIM, SANS, 600, "middle", track=0.06)
    s.text(160, 98, "DOTTED", 9.5, DIM, SANS, 600, "middle", track=0.06)
    s.text(224, 98, "TRIPLET", 9.5, DIM, SANS, 600, "middle", track=0.06)
    for i, b in enumerate(bases):
        yy = 106 + i * 40
        for j, f in enumerate(feels):
            kx = 70 + j * 64
            on = (i == 3 and j == 1)
            if on:
                s.rect(kx, yy, 54, 32, 3, fill=s.lin([(0, mix(ACC, "#ffffff", 0.15)), (1, ACC)]))
                s.text(kx + 27, yy + 20.5, b + f, 11.5, KEY_ON_INK, MONO, 600, "middle")
            else:
                s.rect(kx, yy, 54, 32, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.2))]),
                       stroke=PLATE_EDGE, sw=0.8)
                s.text(kx + 27, yy + 20.5, b + f, 11.5, LABEL, MONO, 500, "middle")
    s.text(30, 488, "CLOCK", 11.5, LABEL, SANS, 600, track=0.12)
    rocker(s, 30, 496, 222, 30, ["Free", "Sync"], 1)
    s.text(141, 556, "375 ms at 120 BPM", 11, LABEL, SANS, 500, "middle")
    screen(s, 288, 56, 470, 544, beats=True, handles=True, chips=False, wide=False)
    plate(s, 778, 48, 208, 560)
    engraved(s, 794, 70, 176, "Repeats")
    s.text(882, 100, "FEEDBACK", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    skirted(s, 882, 172, 44, 0.42 / 0.95, labels=["0", "", "", "", "", "", "", "", "", "", "95"])
    vwell(s, 882, 240, 92, "42", "%", 13)
    s.text(882, 292, "TONE", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    skirted(s, 882, 344, 28, math.log(4500 / 200) / math.log(100), default=1.0, ticks=7,
            labels=["200", "", "", "", "", "", "20k"], fs=9)
    vwell(s, 882, 400, 84, "4.5", "kHz")
    engraved(s, 794, 448, 176, "Output")
    rocker(s, 800, 462, 164, 30, ["Both", "Ping-pong"], 1)
    s.text(830, 546, "MIX", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    skirted(s, 910, 542, 22, 0.2, ticks=5, labels=["0", "", "", "", "100"], fs=9)
    vwell(s, 830, 562, 64, "20", "%")
    return s


TEXT = dict(
    hoy_es="Una pantalla de ecos correcta, pero a su derecha una columna de lecturas como un formulario "
           "(repeticiones, cola, tono por repetición, primera repetición) y abajo tres tarjetas con solo cuatro "
           "perillas; el tempo y la figura como una lista desplegable. No se ve la figura sobre el compás.",
    piel_es="Se conserva: eco de cinta de noche — vinilo burdeos, pantalla de fósforo en coral que se enfría a "
            "óxido con cada repetición, perillas con falda, basculantes, placa grabada con tornillos.",
    A_es="La pantalla es el delay: los ecos sobre la rejilla del compás (compás · tiempo arriba, segundos abajo), "
         "el carril izquierdo sobre el derecho (ping-pong), cada repetición más fría y oscura según el tono; el "
         "tiempo y la realimentación son tiradores sobre la imagen y lo que se oye va en una franja bajo la regla, "
         "fuera de los ecos. "
         "Abajo, una placa grabada: la figura como dial protagonista (la base impresa alrededor, su «feel» en tres "
         "teclas: normal, con puntillo, tresillo), Libre/Al tempo en basculante, Realimentación como segundo "
         "protagonista, Tono, Ping-pong y Mezcla.",
    B_es="Las 27 figuras como una matriz de teclas a la izquierda (base × normal/puntillo/tresillo), los ecos en "
         "el centro, una columna de perillas a la derecha.",
    why_es="Explica el eco en el compás de un vistazo y deja la figura como gesto principal, como un eco de cinta; "
           "B es rápida para elegir figuras pero la pantalla queda estrecha.",
    fault_en="a column of readouts like a form beside the echoes; four small knobs in three cards; the note a drop-down",
    A_en="«Tape echo»: the echoes on the bar's beat grid, left over right, cooling coral→rust per repeat, time and "
         "feedback as handles, what is heard in a strip under the ruler, off the echoes; an engraved deck with the note dial (base) + feel keys, "
         "Feedback, Tone, ping-pong, Mix",
    B_en="«Note grid»: the 27 note values as a key matrix at the left, the echoes in the middle, a knob column at the right",
    why_en="the echo explained on the bar, the note the main gesture; B's screen is narrow",
)


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, "A", None, DIRS,
                    [("slate", (14, 44, 520, 360), "Slate: los ecos sobre el compás"),
                     ("slate", (14, 366, 440, 612), "Slate: la figura"),
                     ("paper", (440, 366, 990, 612), "Paper: repeticiones y salida"),
                     ("night", (440, 44, 990, 360), "Night: lo que se oye")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 3), score=7.6, changed=["First drawing: echoes on the beat grid, the deck below."],
         still=["Scale labels collide with knob titles", "BAR · BEAT legend collides with the last beat",
                "L/R letters crowd the dB gutter", "Mix label loose at the left of its knob"]),
    dict(n=2, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["Bar.beat on every grid line, «BEAT» in the gutter", "dB gutter 0 / −20 / −40 for both lanes",
                  "Screen 284 px, deck 250 px: titles clear the scales", "Mix as a knob like Tone; Sides as a "
                  "vertical rocker with its one line"],
         still=["Repeats are bare bars: the tone's work is only a colour", "Paper vinyl's dark specks read as dirt",
                "Rocker words weak on Paper", "Night only a step from Slate"]),
    dict(n=3, lenses=(4, 4, 4, 5, 4), score=8.4,
         changed=["Each repeat drawn as the hit it is, its fine ripple (the highs) smoothed a little more at each "
                  "pass", "Echoes clipped to the screen", "Paper: a soft light grain", "Rockers are hardware: "
                  "dark in every theme", "Night: deeper vinyl, the phosphor blooms"],
         still=["Knobs read as generic dark knobs", "Screen numbers at 9.5 px"]),
    dict(n=4, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["A brushed nickel band on the heroes' skirts (FL's calm silver)", "Screen words 10–10.5 px",
                  "B: no chips colliding in its narrow screen"],
         still=["The 1/4 and 50 marks missing on the heroes' scales"]),
    dict(n=5, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["Titles up 6 px so 1/4 and 50 are printed", "Sides' line at 10 px"],
         still=["P: the screen is still a plain panel; a phosphor tube's window would carry the tape echo"]),
    dict(n=6, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["The screen became a phosphor tube's window: a nickel trim (the knobs' metal) round a deep black "
                  "bezel, rounded glass, one soft reflection; the screen 3 px further in"],
         still=["L: axis numbers at 10 px, the house minimum; larger would crowd the 6-beat ruler",
                "The kit must draw the Night bloom with its glow rings and be compared"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Every word at 11 px or more (Speculum showed the 10 px floor is not a wall): the beat and "
                  "seconds rulers, the dB gutter, the chips, the legend, the knob scales, rocker and key words, "
                  "units in the wells; captions 11.5 px, section names 12 px",
                  "«BEAT» set tight at the gutter's edge so it clears 1.1", "Knob scale labels set out by their own width, clear of the ticks", "Sides' two lines became one: «Repeats "
                  "cross sides»", "Checked at 100 % and 200 % in Slate, Paper and Night: nothing touches"],
         still=["Nothing more known to change in the design; in code, the kit's Night bloom is diffed against "
                "this board"]),
    dict(n=8, lenses=(4, 5, 5, 4, 5), score=9.2,
         changed=["Review (the coordinator, 2026-12-20) — row 7's 10 withdrawn: the summary box (repeats heard, "
                  "tail, tone per repeat) sat in the right lane at 1.5–3.0 s, where longer echoes are drawn, and "
                  "the colour legend sat in the upper lane; MAKES «375 ms at 120 BPM» read as a form field",
                  "Measured with measure2: the Time chip's box hid 83 points of the feedback envelope"],
         still=["Readouts off the picture", "Handle chips off the data", "MAKES out"]),
    dict(n=9, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["What is heard moved to one strip inside the glass under the seconds ruler (repeats heard, "
                  "tail, tone per repeat, then the colour legend), widths measured with the real fonts; the "
                  "lanes gave up 30 px",
                  "The Time and Feedback readings sit under the envelope with a leader from their handles: "
                  "measure2 finds no data under any word or box in Slate, Paper or Night (was 83 points)",
                  "MAKES removed: the time it makes is the Time handle's reading; Clock and Feel re-centred",
                  "Knobs measured: Note value and Feedback 92 px (visible 84), Tone and Mix 56 (visible 51); "
                  "densest 200 × 200 = 15 items (the Repeats section) against a median of 5 — earned, it holds "
                  "the hero and its scale"],
         still=["Nothing more known to change in the design; in code, the kit's Night bloom is diffed against "
                "this board"]),
]
