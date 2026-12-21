"""Flexus (through-zero flanger, 1000 × 640) — round 51 faces, third batch (design only).

Its skin kept (kit/skin/modulation.rs FLEXUS): a 70s stomp box's violet lacquer
(Material::Lacquer), the comb glowing violet on a CRT with the zero crossing in lime
(Display::Phosphor), skirted knobs (KnobShape::Skirted), bat toggles (SwitchShape::Bat), a
badge (Plate::Badge), screws, condensed letters as written (Case::AsIs).

A «Abanico» (pick): the tube between two knobs. One CRT draws what a flanger is: across, the
    wet's delay against the dry (through zero: −5 … +5 ms, the lime zero line where they meet);
    up, frequency. The comb's notches are a fan of curves, f = (2k − 1) / 2|τ|, rushing up as
    the delay closes on zero — the jet. The sweep's reach is a shaded band, «now» a needle
    with three ghosts fading behind it, the notches it makes lit where it crosses, their spacing printed.
    Depth and Feedback flank the tube as the heroes; under it one lacquer deck: the Sweep
    section whose controls follow its 3-way bat toggle (only the live ones), the Path (through
    zero, invert), Mix and Output.
B «Dos cintas»: the origin of flanging — two tape reels, the thumb on the second's flange,
    the gap between the heads the delay; a small comb under them; knobs in a row.

The state drawn is today's shot: LFO, free, triangle, 0.30 Hz, depth 8.0 ms, through zero on
(±4 ms round the dry), feedback +40 %, mix 50 %, output −0.3 dB, stereo phase 0°; now +3.36 ms.
"""
import math

from common3 import frame, standard_sheets, data_open, data_close, tw
import common3 as _c3
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "flexus"
NAME_ES = "Flexus (flanger)"
DIRS = {"A": "«Abanico»", "B": "«Dos cintas»"}
PICK = "A"
W, H = 1000, 640


def save(s, unit, tag, tries=3):
    """common3.save, tried again when Edge fails under load."""
    for k in range(tries):
        try:
            return _c3.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The CRT stays dark in every theme.
SCREEN = "#0b0611"
GRID = "#24162f"
GRID_HI = "#3a2650"
VIOLET = "#c58cff"     # the notches
VIOLET_HI = "#ecd6ff"  # the notches the needle makes now
LIME = "#a6e05a"       # the zero crossing (the dry)
PH_INK = "#eadcf6"
PEAK = "#f59ad6"       # the peaks the feedback rings
PH_DIM = "#b39cc9"
REACH = "#7a4fb0"

THEMES = {
    "slate": dict(GLOW=0, LACQ=("#3a2450", "#2a1a3b"), PLATE="#2f1e40", EDGE="#120a1a", INK="#f6effb",
                  LABEL="#eadcf4", DIM="#c2a9d6", ACC="#d9a6ff", ACC_T="#e2b8ff", WELL="#120a19",
                  WELL_EDGE="#000000", SKIRT="#17111c", SCALE="#cbb3dd", RULE="#5d4377", RIM="#a98fc2",
                  KEY="#3a284c", ON_INK="#1d0f29", SHADE=0.45, SCREW="#a497ae", BADGE=("#d9cfe0", "#8e8497"),
                  BADGE_INK="#2a1838", BAT="#e9e6ec", NUT="#8b8592"),
    "paper": dict(GLOW=0, LACQ=("#e6dbee", "#d9cbe4"), PLATE="#eee5f3", EDGE="#a493b2", INK="#1f1029",
                  LABEL="#2e1b3c", DIM="#5c4a6b", ACC="#7c33b8", ACC_T="#6d27a6", WELL="#fbf8fd",
                  WELL_EDGE="#a493b2", SKIRT="#18121d", SCALE="#4f3d5e", RULE="#bba9c9", RIM="#18121d",
                  KEY="#e2d6ea", ON_INK="#ffffff", SHADE=0.14, SCREW="#8b8193", BADGE=("#3a2450", "#22142f"),
                  BADGE_INK="#f1e6f9", BAT="#d8d4dc", NUT="#6f6876"),
    "night": dict(GLOW=3.2, LACQ=("#120a1a", "#0a0510"), PLATE="#0f0816", EDGE="#000000", INK="#f1e8f7",
                  LABEL="#e0d1ec", DIM="#b59dc9", ACC="#d9a6ff", ACC_T="#e2b8ff", WELL="#0a0510",
                  WELL_EDGE="#000000", SKIRT="#130d18", SCALE="#bea6d1", RULE="#43305a", RIM="#9a80b4",
                  KEY="#24172f", ON_INK="#1d0f29", SHADE=0.6, SCREW="#857a8e", BADGE=("#b9adc4", "#6d6276"),
                  BADGE_INK="#1d0f29", BAT="#cfcad4", NUT="#6f6876"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The state on the boards.
TZ = True
DEPTH_MS = 8.0          # through zero: the wet sweeps ±4 ms round the dry
NOW_MS = 3.36
FB = 0.40
RATE = 0.30
SPAN = 5.0              # the axis: −5 … +5 ms (the dry's own delay: the farthest the wet can lead)
F_LO, F_HI = 20.0, 20000.0


# ------------------------------------------------------------------ parts
def lacquer(s, x, y, w, h, r=0):
    """The violet lacquer (Material::Lacquer): a deep gloss with one soft highlight."""
    s.rect(x, y, w, h, r, fill=s.lin([(0, LACQ[0]), (1, LACQ[1])]))
    # the 70s flake in the lacquer: fine silver specks, barely there
    flake = s.grain(LACQ[0], "#ffffff", n=700, size=120, seed=3, rmax=0.7, op=0.22 if THEME != "paper" else 0.5)
    s.rect(x, y, w, h, r, fill=flake, op={"slate": 0.35, "paper": 0.35, "night": 0.14}[THEME])
    s.rect(x, y, w, h * 0.35, r, fill=s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.25),
                                             (1, "#ffffff", 0)]))


def plate(s, x, y, w, h, screws=True):
    s.rect(x, y + 2, w, h, 7, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 7, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.05)), (1, mix(PLATE, "#000000", 0.06))]),
           stroke=EDGE, sw=1)
    s.line(x + 7, y + 1, x + w - 7, y + 1, "#ffffff", 0.8, op=0.10)
    if screws:
        for sx, sy in ((x + 11, y + 11), (x + w - 11, y + 11), (x + 11, y + h - 11), (x + w - 11, y + h - 11)):
            screw(s, sx, sy, 4.0, SCREW)


def title(s, x, y, text, w=None, size=12.5):
    """A section name, written as it is (condensed semibold), a violet bar before it and a
    printed rule after it to the section's edge (measured)."""
    s.rect(x, y - 10, 3, 12, 1.2, fill=ACC)
    s.text(x + 9, y, text, size, LABEL, COND, 600)
    if w:
        x0 = x + 9 + tw(text, size, COND, 600) + 10
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def label(s, cx, y, text, size=12, anchor="middle", fill=None, op=None):
    s.text(cx, y, text, size, fill or LABEL, COND, 600, anchor, op=op)


def vwell(s, cx, y, w, value, unit, size=13, op=None, h=22):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    if unit:
        uw = tw(unit, 11.5, COND, 500)
        vw = tw(value, size, COND, 600)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, COND, 600, op=op)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11.5, DIM, COND, 500, op=op)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, COND, 600, "middle", op=op)


def skirted(s, cx, cy, r, v, default=0.0, ticks=11, labels=None, fs=11.5, arc_on=True, dim=False, bipolar=False):
    """A skirted knob (KnobShape::Skirted): a wide black skirt with a silver index line, a lit
    rim so it stands off the lacquer, a fluted cap; a printed scale round it; the value arc in
    violet (from the top when bipolar)."""
    op = 0.5 if dim else None
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = labels is not None and labels[i] != ""
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if big else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.3 if big else 1, op=op)
        if big:
            hw = tw(labels[i], fs, COND, 500) / 2
            lx, ly = pt(cx, cy, r + 14 + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.45, a)
            s.text(lx, ly + fs * 0.36, labels[i], fs, SCALE, COND, 500, "middle", op=op)
    d = 0.5 if bipolar else default
    if arc_on and not dim and abs(v - d) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, d)), ang(max(v, d))), stroke=ACC, sw=2.8,
               extra=' stroke-linecap="round"')
    g = s.uid("k")
    s.raw(f'<g id="{g}"' + (' opacity="0.55"' if dim else "") + ">")
    s.circle(cx, cy + 1, r, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.4))]))
    a = ang(v)
    x0, y0 = pt(cx, cy, r * 0.70, a)
    x1, y1 = pt(cx, cy, r - 2.2, a)
    s.line(x0, y0, x1, y1, "#f1edf4", max(1.8, r * 0.07))
    cr = r * 0.66
    n = 20
    flutes = []
    for i in range(n * 2):
        aa = 2 * math.pi * i / (n * 2)
        flutes.append(pt(cx, cy, cr if i % 2 == 0 else cr * 0.93, aa))
    s.poly(flutes, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.26)), (1, mix(SKIRT, "#000000", 0.2))]), closed=True)
    s.circle(cx, cy, cr * 0.8, fill=s.rad([(0, mix(SKIRT, "#ffffff", 0.22)), (1, SKIRT)], cx=0.4, cy=0.3, r=0.8))
    if r >= 34:  # the heroes' cap carries a violet inlay dot at the index
        ix, iy = pt(cx, cy, cr * 0.62, a)
        s.circle(ix, iy, 2.4, fill=ACC if THEME != "paper" else "#c9a0f0")
    s.raw("</g>")
    # the lit rim, outside the dimming: an off knob still shows its size
    s.circle(cx, cy, r - 0.7, fill="none", stroke=mix(RIM, PLATE, 0.35) if dim else RIM, sw=1.4)


def bat(s, cx, cy, labels, chosen, horizontal=False, gap=20, fs=12):
    """A bat toggle (SwitchShape::Bat): a chrome lever on a hex nut, tipped to the chosen word.
    Vertical: the words stacked to its right, top to bottom; horizontal: either side."""
    n = len(labels)
    hexa = [pt(cx, cy, 11, math.radians(30 + 60 * i)) for i in range(6)]
    s.poly(hexa, fill=s.lin([(0, mix(NUT, "#ffffff", 0.4)), (1, mix(NUT, "#000000", 0.35))]), closed=True,
           stroke="#000", sw=0.6)
    s.circle(cx, cy, 6.5, fill=s.rad([(0, "#f4f2f6"), (1, "#5d5863")], cx=0.4, cy=0.35))
    if horizontal:  # tipped left or right, a little up (seen from the player)
        tip_a = math.pi + 0.35 if chosen == 0 else -0.35
    elif n == 3:    # tipped right: up, level, down
        tip_a = [-0.75, 0.0, 0.75][chosen]
    else:
        tip_a = [-0.6, 0.6][chosen]
    L = 25 if not (n == 3 and chosen == 1 and not horizontal) else 6  # the middle: seen end-on
    tx, ty = pt(cx, cy, L, tip_a)
    s.line(cx, cy, tx, ty, "#000", 7.5, op=0.35)
    s.line(cx, cy, tx, ty, s.lin([(0, BAT), (1, mix(BAT, "#000000", 0.45))], x2=1, y2=1), 6)
    s.circle(tx, ty, 4.4, fill=s.rad([(0, "#ffffff"), (1, mix(BAT, "#000000", 0.3))], cx=0.35, cy=0.3))
    if horizontal:
        s.text(cx - 34, cy + fs * 0.36, labels[0], fs, ACC_T if chosen == 0 else DIM, COND, 600, "end")
        s.text(cx + 34, cy + fs * 0.36, labels[1], fs, ACC_T if chosen == 1 else DIM, COND, 600, "start")
        wd = tw(labels[chosen], fs, COND, 600)
        lx = cx - 34 - wd / 2 if chosen == 0 else cx + 34 + wd / 2
        s.circle(lx, cy - fs * 0.36 - 7, 2.6, fill=ACC)
    else:
        ys = [cy - gap, cy, cy + gap] if n == 3 else [cy - gap * 0.7, cy + gap * 0.7]
        for i, lab in enumerate(labels):
            on = i == chosen
            s.text(cx + 34, ys[i] + fs * 0.36, lab, fs, ACC_T if on else DIM, COND, 600)
            if on:
                s.circle(cx + 30 + tw(lab, fs, COND, 600) + 12, ys[i], 3, fill=ACC)


def keys(s, x, y, w, h, glyphs, chosen):
    """Shape keys: a sine and a triangle drawn on two square keys, the chosen one lit."""
    n = len(glyphs)
    gap = 6
    kw = (w - gap * (n - 1)) / n
    for i, gname in enumerate(glyphs):
        kx = x + i * (kw + gap)
        on = i == chosen
        fill = s.lin([(0, mix(ACC, "#ffffff", 0.15)), (1, ACC)]) if on else \
            s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.2))])
        s.rect(kx, y, kw, h, 4, fill=fill, stroke=EDGE, sw=0.8)
        ink = ON_INK if on else LABEL
        pts = []
        for k in range(41):
            t = k / 40
            if gname == "sine":
                v = math.sin(2 * math.pi * t)
            else:
                v = 1 - 4 * abs(((t + 0.25) % 1) - 0.5)
            pts.append((kx + 9 + t * (kw - 18), y + h / 2 - v * (h / 2 - 7)))
        s.poly(pts, stroke=ink, sw=1.8)


# ------------------------------------------------------------------ the CRT: the fan
def fmt_hz(f):
    return f"{f / 1000:.2f}k".replace(".00k", "k") if f >= 1000 else f"{f:.0f}"


def crt(s, x, y, w, h, now=NOW_MS, legend=True, gutter=True, compact=False):
    """The comb across the sweep: x the wet's delay against the dry (ms), y frequency (log);
    the notches f = (2k − 1)/2|τ| as a fan, the reach shaded, the needle now."""
    # the tube: a bulged bezel (rounder corners than any flat screen), black glass, one reflection
    s.rect(x, y, w, h, 22, fill="#000", op=0.5, filt=s.shadow(2, 3, 0.6))
    s.rect(x, y, w, h, 22, fill=s.lin([(0, "#4a3a58"), (0.5, "#241a2e"), (1, "#0c0810")]))
    s.rect(x + 3, y + 3, w - 6, h - 6, 20, fill="none", stroke="#ffffff", sw=0.8, op=0.10)
    gx, gy, gw, gh = x + 10, y + 10, w - 20, h - 20
    s.rect(gx, gy, gw, gh, 16, fill=s.rad([(0, "#170c22"), (1, SCREEN)], cx=0.5, cy=0.45, r=0.75))
    px0, px1 = gx + 54, gx + gw - (66 if gutter else 16)
    py0, py1 = gy + 38, gy + gh - 38
    X = lambda ms: px0 + (ms + SPAN) / (2 * SPAN) * (px1 - px0)
    Y = lambda f: py1 - math.log10(f / F_LO) / math.log10(F_HI / F_LO) * (py1 - py0)
    clip = s.clip(f'<rect x="{px0}" y="{py0}" width="{px1 - px0}" height="{py1 - py0}"/>')
    # grid and axes
    for f, lab in ((50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k"),
                   (5000, "5k"), (10000, "10k")):
        s.line(px0, Y(f), px1, Y(f), GRID_HI if lab in ("100", "1k", "10k") else GRID, 1)
        s.text(px0 - 8, Y(f) + 4, lab, 11, PH_DIM, COND, 500, "end")
    s.text(px0 - 8, py0 + 4, "Hz", 11, PH_DIM, COND, 500, "end")
    for ms in range(-5, 6):
        s.line(X(ms), py0, X(ms), py1, GRID_HI if ms % 5 == 0 else GRID, 1)
    for ms in (-4, -2, 2, 4):
        s.text(X(ms), py1 + 17, f"{ms:+d}".replace("-", "−"), 11, PH_DIM, COND, 500, "middle")
    s.text(px1, py1 + 17, "ms", 11, PH_DIM, COND, 500, "end")
    if not compact:
        s.text(X(-2.5), py1 + 32, "← the wet ahead of the dry", 11, PH_DIM, COND, 500, "middle")
        s.text(X(2.5), py1 + 32, "the wet behind the dry →", 11, PH_DIM, COND, 500, "middle")
    # the reach: the sweep's ±depth/2 round the dry
    half = DEPTH_MS / 2
    s.rect(X(-half), py0, X(half) - X(-half), py1 - py0, 0, fill=REACH, op=0.16)
    s.line(X(-half), py0, X(-half), py1, REACH, 1, op=0.9, dash="3 3")
    s.line(X(half), py0, X(half), py1, REACH, 1, op=0.9, dash="3 3")
    # the fan
    def fan(op_scale=1.0, sw_scale=1.0):
        for k in range(1, 15):
            for side in (-1, 1):
                pts = []
                for i in range(0, 161):
                    tau = 0.03 + (SPAN - 0.03) * (i / 160) ** 1.6
                    f = (2 * k - 1) * 1000.0 / (2 * tau)
                    if f > F_HI:
                        continue
                    pts.append((X(side * tau), Y(max(F_LO, f))))
                if len(pts) < 2:
                    continue
                op = (0.95 if k <= 3 else 0.7 if k <= 6 else 0.38 if k <= 10 else 0.2) * op_scale
                s.poly(pts, stroke=VIOLET, sw=(1.6 if k <= 3 else 1.15 if k <= 8 else 0.9) * sw_scale, op=op)
    data_open(s)
    s.open(clip=clip)
    if GLOW:
        gid = s.uid("gl")
        s.defs.append(f'<filter id="{gid}" x="-20%" y="-20%" width="140%" height="140%">'
                      f'<feGaussianBlur stdDeviation="{GLOW}"/></filter>')
        s.raw(f'<g filter="url(#{gid})" opacity="0.85">')
        fan(1.0, 1.8)
        s.raw("</g>")
    fan()
    # the peaks between the notches, k/|τ|: what the feedback makes ring, brighter as it rises
    for k in range(1, 4):
        for side in (-1, 1):
            pts = []
            for i in range(0, 161):
                tau = 0.03 + (SPAN - 0.03) * (i / 160) ** 1.6
                f = k * 1000.0 / tau
                if f <= F_HI:
                    pts.append((X(side * tau), Y(max(F_LO, f))))
            if len(pts) > 1:
                d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in pts)
                s.path(d, stroke=PEAK, sw=1.4, op=0.35 + 0.6 * abs(FB), extra=' stroke-dasharray="4 3"')
    # the dry: the lime zero line, where the wet crosses it
    s.line(X(0), py0, X(0), py1, LIME, 1.8)
    # the needle now and where it just was: three ghosts fading behind it (the LFO carrying it outwards)
    for i, op in enumerate((0.34, 0.2, 0.1)):
        s.line(X(now - 0.28 * (i + 1)), py0, X(now - 0.28 * (i + 1)), py1, PH_INK, 1.2, op=op)
    if GLOW:  # Night: the phosphor blooms round the needle and its lit notches
        s.raw(f'<g filter="url(#{gid})" opacity="0.9">')
        s.line(X(now), py0, X(now), py1, VIOLET_HI, 3.2)
        for k in range(1, 4):
            s.circle(X(now), Y((2 * k - 1) * 1000.0 / (2 * now)), 6, fill=VIOLET_HI)
        s.raw("</g>")
    s.line(X(now), py0, X(now), py1, PH_INK, 1.6)
    for k in range(1, 40):
        f = (2 * k - 1) * 1000.0 / (2 * now)
        if k > 6:
            break
        r = 3.6 if k <= 3 else 1.8
        if k <= 3:
            s.circle(X(now), Y(f), r + 3, fill=VIOLET_HI, op=0.22)
        s.circle(X(now), Y(f), r, fill=VIOLET_HI)
    s.close()
    data_close(s)
    # outside the data: the zero's name, the needle's head, the notches' Hz in the gutter
    s.text(X(0), py1 + 17, "0 · dry", 11, LIME, COND, 600, "middle")
    s.poly([(X(now) - 5, py0 - 9), (X(now) + 5, py0 - 9), (X(now), py0 - 2)], fill=PH_INK, closed=True)
    if gutter:
        first = 1000.0 / (2 * now)
        for k in (1, 2, 3):
            f = (2 * k - 1) * first
            s.poly([(px1 + 3, Y(f)), (px1 + 9, Y(f) - 4), (px1 + 9, Y(f) + 4)], fill=VIOLET_HI, closed=True)
            s.text(px1 + 13, Y(f) + 4, fmt_hz(f) + (" Hz" if k == 1 else ""), 11, VIOLET_HI, COND, 600)
    if legend:
        ty = gy + 22
        s.text(gx + 18, ty, "THE COMB ACROSS THE SWEEP", 11.5, PH_INK, COND, 600, track=0.06)
        lx = gx + 18 + tw("THE COMB ACROSS THE SWEEP", 11.5, COND, 600, 0.06) + 26
        s.line(lx, ty - 4, lx + 18, ty - 4, PEAK, 1.6, dash="3 2")
        s.text(lx + 24, ty, f"Peaks: feedback {FB * 100:+.0f} %", 11, PH_INK, COND, 500)
        rd = f"Now {now:+.2f} ms · a notch every {1000 / now:.0f} Hz"
        s.text(gx + gw - 18, ty, rd, 11.5, VIOLET_HI, COND, 600, "end")
    return X, Y


# ------------------------------------------------------------------ A
def badge(s, cx, cy, w=128, h=38):
    """The badge (Plate::Badge): a small nickel plate riveted to the lacquer, the name in
    violet enamel letters — a maker's mark, nothing to press."""
    s.rect(cx - w / 2, cy - h / 2 + 1.2, w, h, 4, fill="#000", op=0.35)
    nickel = ("#e9e6ec", "#a9a3af", "#6f6976") if THEME != "night" else ("#c9c5cf", "#8f8996", "#5a5461")
    s.rect(cx - w / 2, cy - h / 2, w, h, 4, fill=s.lin([(0, nickel[0]), (0.5, nickel[1]), (1, nickel[2])]))
    s.rect(cx - w / 2 + 2.5, cy - h / 2 + 2.5, w - 5, h - 5, 3, fill="none", stroke="#3a2450", sw=1, op=0.6)
    for rx in (cx - w / 2 + 8, cx + w / 2 - 8):
        s.circle(rx, cy, 2.4, fill=s.rad([(0, "#ffffff"), (1, "#5d5863")], cx=0.35, cy=0.3))
    s.text(cx, cy - 1, "FLEXUS", 14, "#3a1f52" if THEME != "night" else "#1f0f30", COND, 600, "middle", track=0.22)
    s.text(cx, cy + 12, "through-zero flanger", 11, "#2a1838", COND, 500, "middle")


def option_a(theme="slate", mode=0):
    use(theme)
    s = frame(UNIT, LACQ[1], theme=theme)
    lacquer(s, 0, 38, W, 578)
    # the tube between the two heroes
    crt(s, 186, 50, 628, 308)
    # DEPTH (left)
    dcx, dcy = 96, 188
    label(s, dcx, 84, "Depth", 13.5)
    skirted(s, dcx, dcy, 44, DEPTH_MS / 10, ticks=11, labels=["0", "", "", "", "", "5", "", "", "", "", "10"])
    vwell(s, dcx, 262, 96, "8.0", "ms", 15, h=26)
    s.text(dcx, 310, "Reach ±4.0 ms", 11.5, DIM, COND, 500, "middle")
    s.text(dcx, 326, "round the dry", 11.5, DIM, COND, 500, "middle")
    # FEEDBACK (right): bipolar, zero at the top
    fcx, fcy = 904, 188
    label(s, fcx, 84, "Feedback", 13.5)
    skirted(s, fcx, fcy, 44, (FB + 0.95) / 1.9, ticks=11, labels=["−95", "", "", "", "", "0", "", "", "", "", "+95"],
            bipolar=True)
    vwell(s, fcx, 262, 96, "+40", "%", 15, h=26)
    badge(s, fcx, 320)
    # the deck
    py, ph = 372, 234
    plate(s, 14, py, 972, ph)
    # SWEEP: its bat toggle leads; only the live controls follow it
    title(s, 34, py + 30, "Sweep", 470)
    label(s, 92, py + 62, "Sweep by", 12)
    bat(s, 58, py + 118, ["LFO", "Envelope", "Manual"], mode, gap=26)
    if mode == 1:  # the one caption that says what the lever cannot: the envelope follows the playing
        s.text(92, py + 186, "Playing harder", 11.5, DIM, COND, 500, "middle")
        s.text(92, py + 202, "sweeps further.", 11.5, DIM, COND, 500, "middle")
    s.line(176, py + 52, 176, py + ph - 18, RULE, 1)
    if mode == 0:  # the LFO: rate, clock, shape, stereo phase
        rcx, rcy = 236, py + 124
        label(s, rcx, py + 62, "Rate", 12)
        skirted(s, rcx, rcy, 30, math.log(RATE / 0.02) / math.log(10 / 0.02), ticks=7,
                labels=["0.02", "", "", "", "", "", "10"], default=0.0)
        vwell(s, rcx, rcy + 52, 74, "0.30", "Hz", 13)
        label(s, 360, py + 62, "Clock", 12)
        bat(s, 360, py + 96, ["Free", "Sync"], 0, horizontal=True)
        label(s, 360, py + 140, "Shape", 12)
        keys(s, 318, py + 150, 84, 32, ["sine", "tri"], 1)
        scx, scy = 462, py + 124
        label(s, scx, py + 62, "Stereo phase", 12)
        skirted(s, scx, scy, 24, 0.0, ticks=5, labels=["0°", "", "", "", "180°"])
        vwell(s, scx, scy + 46, 62, "0", "°", 13)
    elif mode == 1:  # the envelope: how fast it follows, how much it hears
        for i, (lab, v, val, unit, scale) in enumerate((
                ("Attack", math.log(5 / 0.5) / math.log(200), "5.0", "ms", ["0.5", "", "", "", "100"]),
                ("Release", math.log(200 / 10) / math.log(200), "200", "ms", ["10", "", "", "", "2k"]),
                ("Sensitivity", 0.5, "+24", "dB", ["0", "", "", "", "48"]))):
            cx = 250 + i * 104
            label(s, cx, py + 62, lab, 12)
            skirted(s, cx, py + 124, 30, v, ticks=5, labels=scale)
            vwell(s, cx, py + 176, 74, val, unit, 13)
    else:  # manual: one position
        label(s, 348, py + 62, "Position", 12)
        skirted(s, 348, py + 128, 40, 0.5, ticks=11, labels=["0", "", "", "", "", "50", "", "", "", "", "100"])
        vwell(s, 348, py + 186, 84, "50", "%", 14)
    s.line(522, py + 40, 522, py + ph - 18, RULE, 1)
    # PATH
    title(s, 540, py + 30, "Path", 220)
    label(s, 600, py + 70, "Through zero", 12)
    bat(s, 600, py + 104, ["Off", "On"], 1, horizontal=True)
    label(s, 600, py + 148, "Invert wet", 12)
    bat(s, 600, py + 182, ["Off", "On"], 0, horizontal=True)
    dlx, dly = 712, py + 124
    label(s, dlx, py + 62, "Delay", 12)
    skirted(s, dlx, dly, 24, math.log(0.5 / 0.05) / math.log(100), ticks=5, labels=["", "", "", "", ""], dim=True)
    s.text(dlx, dly + 46, "Set by", 11.5, DIM, COND, 500, "middle")
    s.text(dlx, dly + 62, "through zero", 11.5, DIM, COND, 500, "middle")
    s.line(768, py + 40, 768, py + ph - 18, RULE, 1)
    # OUTPUT
    title(s, 786, py + 30, "Output", 186)
    mcx, mcy = 838, py + 128
    label(s, mcx, py + 60, "Mix", 12)
    skirted(s, mcx, mcy, 32, 0.5, ticks=5, labels=["0", "", "50", "", "100"])
    vwell(s, mcx, mcy + 54, 70, "50", "%", 13)
    ocx, ocy = 934, py + 124
    label(s, ocx, py + 62, "Output", 12)
    skirted(s, ocx, ocy, 24, (-0.3 + 24) / 48, ticks=5, labels=["", "", "0", "", ""], bipolar=True)
    vwell(s, ocx, ocy + 46, 74, "−0.3", "dB", 13)
    return s


# ------------------------------------------------------------------ B
def reel(s, cx, cy, r, turn=0.0, thumb=False):
    """A tape reel seen from the front: the flange, three windows, the hub, the tape wound."""
    s.circle(cx, cy + 2, r, fill="#000", op=0.45, filt=s.shadow(3, 3, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, "#d9d5de"), (1, "#7d7884")]))
    s.circle(cx, cy, r * 0.78, fill="#3a2a1c")  # the tape wound on it
    s.circle(cx, cy, r * 0.42, fill=s.lin([(0, "#cfcad4"), (1, "#8b8592")]))
    for k in range(3):
        a = turn + k * 2 * math.pi / 3
        x, y = pt(cx, cy, r * 0.62, a)
        s.circle(x, y, r * 0.13, fill="#0e0a12")
    s.circle(cx, cy, r * 0.12, fill="#2a2430")
    if thumb:  # the thumb on the flange: the original way to drag the second machine back
        x, y = pt(cx, cy, r * 0.94, math.radians(-40))
        s.path(f"M{x - 12:.1f},{y - 22:.1f} q18,-6 24,10 q4,14 -8,20 q-16,4 -20,-10 z", fill="#c9a38a",
               stroke="#6e4f3e", sw=1)


def option_b():
    use("slate")
    s = frame(UNIT, LACQ[1])
    lacquer(s, 0, 38, W, 578)
    plate(s, 14, 48, 972, 330)
    title(s, 34, 76, "Two tapes, one a little late", 940)
    reel(s, 190, 210, 96, 0.3)
    reel(s, 520, 210, 96, 0.9, thumb=True)
    label(s, 190, 334, "Dry: machine A", 12)
    label(s, 520, 334, "Wet: machine B, held back", 12)
    # the heads and the gap: the delay
    s.rect(660, 150, 300, 130, 8, fill=SCREEN, stroke=EDGE, sw=1)
    s.text(676, 172, "THE GAP", 11.5, PH_INK, COND, 600, track=0.06)
    s.rect(700, 196, 40, 48, 4, fill="#8b8592")
    s.rect(850, 196, 40, 48, 4, fill="#8b8592")
    s.line(740, 220, 850, 220, LIME, 1.5, dash="3 3")
    s.text(795, 212, "+3.36 ms", 14, VIOLET_HI, COND, 600, "middle")
    s.text(810, 268, "Through zero: B passes A", 11.5, PH_DIM, COND, 500, "middle")
    # the comb now, small
    s.rect(14, 390, 520, 216, 8, fill=SCREEN, stroke=EDGE, sw=1)
    s.text(30, 412, "THE COMB NOW", 11.5, PH_INK, COND, 600, track=0.06)
    gx0, gx1, gy0, gy1 = 50, 520, 426, 584
    pts = []
    data_open(s)
    for i in range(400):
        f = 20 * (1000 ** (i / 399))
        m = abs(1 + math.cos(2 * math.pi * f * NOW_MS / 1000)) / 2
        db = max(-30, 20 * math.log10(max(1e-3, m)))
        pts.append((gx0 + (gx1 - gx0) * i / 399, gy0 + (gy1 - gy0) * (-db / 30)))
    s.poly(pts, stroke=VIOLET, sw=1.4)
    data_close(s)
    plate(s, 546, 390, 440, 216)
    for i, (lab, v, val, unit) in enumerate((("Depth", 0.8, "8.0", "ms"), ("Feedback", 0.71, "+40", "%"),
                                             ("Rate", 0.45, "0.30", "Hz"), ("Mix", 0.5, "50", "%"))):
        cx = 604 + i * 106
        label(s, cx, 424, lab, 12)
        skirted(s, cx, 486, 30, v, ticks=7, bipolar=(lab == "Feedback"))
        vwell(s, cx, 536, 74, val, unit, 13)
    return s


def pairs():
    k = mix(KEY, "#ffffff", 0.04)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim word on plate", DIM, PLATE, "text"),
        ("label on lacquer", LABEL, LACQ[0], "text"), ("dim word on lacquer", DIM, LACQ[0], "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("chosen bat word", ACC_T, PLATE, "text"), ("knob scale on plate", SCALE, PLATE, "text"),
        ("knob scale on lacquer", SCALE, LACQ[0], "text"), ("knob arc on plate", ACC, PLATE, "ui"),
        ("knob arc on lacquer", ACC, LACQ[0], "ui"), ("knob's lit rim on plate", RIM, PLATE, "ui"),
        ("knob's lit rim on lacquer", RIM, LACQ[0], "ui"), ("index line on skirt", "#f1edf4", SKIRT, "ui"),
        ("shape glyph, other key", LABEL, k, "ui"), ("shape glyph, chosen", ON_INK, ACC, "ui"),
        ("section bar", ACC, PLATE, "ui"), ("printed rule", RULE, PLATE, "decor"),
        ("badge letters", "#3a1f52" if THEME != "night" else "#1f0f30", "#a9a3af" if THEME != "night" else "#8f8996", "text"),
        ("badge line", "#2a1838", "#a9a3af" if THEME != "night" else "#8f8996", "text"),
        ("screen axis", PH_DIM, SCREEN, "text"), ("screen title", PH_INK, SCREEN, "text"),
        ("reading now", VIOLET_HI, SCREEN, "text"), ("zero's name", LIME, SCREEN, "text"),
        ("notch line", VIOLET, SCREEN, "ui"), ("peak line (feedback)", PEAK, SCREEN, "ui"), ("zero line", LIME, SCREEN, "ui"),
        ("needle", PH_INK, SCREEN, "ui"), ("reach edge", REACH, SCREEN, "decor"),
        ("grid", GRID_HI, SCREEN, "decor"),
    ]


TEXT = dict(
    hoy_es="La silueta de la familia de modulación: «la húmeda frente a la seca en dos ciclos» (otra vez dos "
           "ciclos de LFO), un «peine ahora» que se lee como ruido, tres tarjetas para elegir el barrido y una "
           "tarjeta Envolvente gris casi siempre; perillas pequeñas en cuatro tarjetas.",
    piel_es="Se conserva: pedal de los 70 en laca violeta, el peine brillando violeta en un tubo de rayos "
            "catódicos con el cruce por cero en lima, perillas con falda, palancas (bat toggles), placa de marca, "
            "tornillos, letra condensada.",
    A_es="El tubo entre dos perillas. Un solo tubo dibuja lo que es un flanger: en horizontal el retardo de la "
         "húmeda frente a la seca (por cero: −5 … +5 ms, la línea lima donde se cruzan), en vertical la "
         "frecuencia. Las muescas del peine son un abanico de curvas, f = (2k − 1)/2|τ|, que se disparan hacia "
         "arriba cuando el retardo se acerca a cero — el «avión». El alcance del barrido es una franja, «ahora» "
         "una aguja con tres fantasmas que se desvanecen detrás, y las muescas que hace ahora se encienden donde la cruza, con su separación "
         "escrita («una muesca cada 298 Hz»); entre ellas, discontinuos, los picos que hace sonar la "
         "realimentación (más brillantes cuanto más alta). Profundidad y Realimentación flanquean el tubo como protagonistas; "
         "debajo, una placa: Barrido con su palanca de tres posiciones (LFO, Envolvente, Manual) y solo los "
         "controles vivos de ese modo, el Camino (por cero, invertir) y la salida.",
    B_es="«Dos cintas»: el origen del flanger — dos bobinas, el pulgar frenando la segunda, el hueco entre "
         "cabezales es el retardo; un peine pequeño debajo y cuatro perillas en fila.",
    why_es="A explica el flanger con exactitud (dónde caen las muescas, por qué suena a avión al pasar por cero) "
           "y quita la tarjeta gris: solo se ve lo que el modo usa. B tiene encanto pero sus bobinas son "
           "decoración y su peine dice poco.",
    fault_en="the modulation family's silhouette: «the wet against the dry over two cycles» (two LFO cycles "
             "again), a «comb now» that reads like noise, three cards to choose the sweep and an Envelope card "
             "greyed most of the time; small knobs in four cards",
    A_en="«Fan»: the tube between two knobs — one CRT, x the wet's delay against the dry (through zero −5 … +5 ms, "
         "the lime zero line), y log frequency; the notches a fan f = (2k−1)/2|τ| rushing up at zero (the jet), "
         "the reach shaded, the needle now with three fading ghosts, its notches lit and their spacing printed, the peaks the feedback rings dashed between them; Depth and "
         "Feedback flank it as heroes; one deck: Sweep led by a 3-way bat toggle showing only the live "
         "controls, Path (through zero, invert), Mix and Output",
    B_en="«Two tapes»: two reels, a thumb on the second's flange, the gap the delay; a small comb; four knobs",
    why_en="A shows exactly where the notches fall and why zero sounds like a jet, and drops the greyed card; "
           "B's reels are decoration",
)


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (180, 44, 820, 364), "Slate: el abanico del peine"),
                     ("slate", (14, 364, 524, 612), "Slate: el barrido sigue a su palanca"),
                     ("paper", (520, 364, 990, 612), "Paper: camino y salida"),
                     ("night", (10, 44, 330, 364), "Night: Profundidad")],
                    note="Misma ventana (1000 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")
    # the 200 % sheet again, with the deck as it follows the Envelope position of its bat toggle
    save(option_a("slate", 1), UNIT, "A-env")
    use("slate")
    from common3 import crop2x, detail_sheet, OUT
    items = [("Slate: el abanico del peine", crop2x(UNIT, "A", (180, 44, 820, 364))),
             ("Slate: el barrido sigue a su palanca (LFO)", crop2x(UNIT, "A", (14, 364, 524, 612))),
             ("…y en Envolvente: solo sus tres controles", crop2x(UNIT, "A-env", (14, 364, 524, 612))),
             ("Paper: camino y salida", crop2x(UNIT, "A-paper", (520, 364, 990, 612))),
             ("Night: Profundidad", crop2x(UNIT, "A-night", (10, 44, 330, 364)))]
    detail_sheet(f"{NAME_ES} — A al 200 % (render vectorial a 2×)", items, OUT / f"{UNIT}-200.jpg")


if __name__ == "__main__":
    main()


# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First drawing: the fan on one CRT between Depth and Feedback; the deck below with the Sweep "
                  "section led by its 3-way bat toggle"],
         still=["the axis's direction words collide with ±4", "a «…» mark crowds 744 Hz in the gutter",
                "the bat toggles' tips touch their words; the chosen word barely lighter than the other",
                "the badge reads as a key", "30 notch curves clot into a white blob at the top",
                "measure2: «0 · dry» over the fan's tips (52 points); Delay's off knob 0 px visible"]),
    dict(n=2, lenses=(5, 4, 5, 4, 5), score=9.2,
         changed=["the direction words on a row of their own under the ms axis («← the wet ahead of the dry», "
                  "«the wet behind the dry →»); «0 · dry» moved to the axis, in lime, under its line",
                  "the fan clipped at 20 kHz (no tips past the glass) and thinned to 20 curves; lit dots only for "
                  "the audible first notches; the gutter's «…» dropped",
                  "bat words set 34 px from the nut, the chosen one lit and marked by a lamp",
                  "the badge a riveted nickel maker's plate (FLEXUS, through-zero flanger), nothing to press",
                  "an off knob keeps its lit rim (its colour dimmed, not its opacity): Delay 48 px visible",
                  "measure2 in Slate, Paper, Night: no word or box over data; knobs 88/88 heroes, 64 Mix, 60 Rate, "
                  "48 the rest; smallest text 11 px"],
         still=["the deck only ever shown in LFO: does it really follow the bat?",
                "the needle's trail is a hatch of grey stripes", "Feedback, a hero, draws nothing on the picture",
                "the lacquer is a flat gradient: little of a 70s pedal"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the Sweep section drawn in all three positions of its bat: LFO (Rate, Clock, Shape, Stereo "
                  "phase), Envelope (Attack, Release, Sensitivity — shown on the 200 % sheet), Manual (Position); "
                  "the middle position seen end-on; the line under the bat is the mode's own words "
                  "(flexus.words.*)",
                  "the trail a soft gradient behind the needle; the fan 14 curves, faded by order",
                  "Feedback drawn: the peaks between the notches (k/|τ|), three dashed rose curves whose brightness "
                  "follows the feedback, legended «Peaks: feedback +40 %»; the reach is named under Depth "
                  "(«Reach ±4.0 ms round the dry») — each hero now draws on the tube",
                  "a fine silver flake in the violet lacquer (the 70s pedal's paint), fainter on Night where it "
                  "read as dust; Night's badge a darker nickel",
                  "Delay's word at full contrast while its knob recedes",
                  "Spanish measured: the title row is 539 of 572 px with «EL PEINE Y SU BARRIDO», «Picos: realim. "
                  "+40 %» and the reading; every label fits its slot",
                  "measure2 in all three themes: covered none, smallest text 11 px, knobs 88 / 88 / 64 / 60 / 48 / "
                  "48 / 48 px visible; densest 200 × 200 = 16 items (Depth: its name, knob, scale, well and the "
                  "reach line) against a median of 5.5 — earned, one hero and its scale"],
         still=["(the coordinator's review at 100 % found three: the trail reads as glare, a loose sentence "
                "under Sweep by, Night nearly Slate — see pass 4)"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the white gradient trail replaced by three ghost needles 0.28 ms apart, fading 34/20/10 % — "
                  "where the needle just was, nothing that reads as glare or a selection",
                  "the loose sentence under «Sweep by» dropped in LFO and Manual (the lever says it); kept only "
                  "in Envelope, where «Playing harder sweeps further» says what the lever cannot",
                  "Night its own: a deeper lacquer (#120a1a → #0a0510, plate #0f0816) and the phosphor blooming "
                  "on the fan, the needle and its lit notches (SVG blur 3.2 here; the kit's glow rings in code)",
                  "measure2 and the contrast pairs re-run in Slate, Paper and Night (numbers in the report)"],
         still=["nothing on the board I would change; for the kit: Night's bloom drawn with the glow rings and "
                "diffed, and the Spanish title «EL PEINE Y SU BARRIDO» (the English one would not fit in Spanish)"]),
]
