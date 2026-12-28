"""Latitudo (stereo, 1100 × 640) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/tone.rs LATITUDO): a broadcast goniometer in a rack — brushed steel,
rack ears and screws, green phosphor on a scope glass with its bezel and graticule
(Display::Scope), orange for the side, numbered dials (KnobShape::Dial), rockers
(SwitchShape::Rocker), printed capitals, mono values (Plate::Legend).

A «El río» (pick): the stereo image by frequency is the hero, drawn as a river seen from
    above. Lows to highs run across; the left speaker is one bank and the right the other
    (100 %, dashed). The river is as wide as the image at each frequency: shut to a line
    under the mono crossover, narrow in the lows, past the speakers in the highs (that part in
    orange). Its current shows where a sound panned a quarter, a half, three quarters or hard
    lands. The bands' levels, the two crossovers and the mono line are its handles. At its
    mouth, on the same centre line, the vectorscope; under it, on the same axis, the
    correlation by band and the tone of the mid and the side. Width is the one hero knob; the
    rest is one calm deck of two rows, the output under the scope.
B «Goniómetro»: the vectorscope as the hero in the middle of the rack, the dials round it, a
    slim strip of width by frequency under it.

The state drawn is today's shot: Width 115 %, mono below 120 Hz at 24 dB/oct, bands 70 / 100 /
135 % (80 / 115 / 155 % with Width) crossed at 220 Hz and 4.5 kHz, mid +1.5 dB at 110 Hz, side
−2 dB at 300 Hz and +3 dB at 7.5 kHz, Haas off. The widths and tones are the law of
cantus_dsp::latitudo_view; the scope's points are the demo signal put through it.
"""
import cmath
import math

import numpy as np

from common5 import frame, standard_sheets, data_open, data_close, tw
import common5 as _c5
from svgkit import MONO, SANS, mix, arc, ang, pt, well, screw

UNIT = "latitudo"
NAME_ES = "Latitudo (estéreo)"
DIRS = {"A": "«El río»", "B": "«Goniómetro»"}
PICK = "A"
W, H = 1100, 640
TOP, BOT = 38, 616


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c5.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The scope glass is dark in every theme.
GLASS = "#07110f"
GLASS_HI = "#0f211c"
PGRID = "#17302a"
PGRID_HI = "#2b5146"
P_INK = "#dcf5ea"
P_DIM = "#9cc3b3"
MIDC = "#5fe0a0"
MID_HI = "#b8f7d6"
SIDEC = "#f29a4c"
SIDE_HI = "#ffcf9e"
BAD = "#ff7d6e"

THEMES = {
    "slate": dict(GLOW=0, STEEL=("#3d4f49", "#25322e"), BRUSH=0.05, PLATE="#31423c", EDGE="#0b1210", INK="#effaf5",
                  LABEL="#dbeae3", DIM="#aec5bb", ACC="#62d89c", ACC2="#f29a4c", WELL="#0c1512", WELL_EDGE="#000000",
                  PTR="#f3faf6", BODY="#1a2421", RIM="#a5b9b1", SCALE="#9fb5ac", RULE="#54695f", SHADE=0.42, SCREW="#9fb0a9",
                  OFF=0.14, ROCK="#22302b", TRACK="#17211e"),
    "paper": dict(GLOW=0, STEEL=("#dcebe4", "#bfd6cb"), BRUSH=0.07, PLATE="#e3f0ea", EDGE="#86a598", INK="#0c241a",
                  LABEL="#17382b", DIM="#426255", ACC="#11794f", ACC2="#b0520c", WELL="#f7fcfa", WELL_EDGE="#86a598",
                  PTR="#16241e", BODY="#f3f8f5", RIM="#4f6f62", SCALE="#4b6b5e", RULE="#a9c4b8", SHADE=0.12, SCREW="#8a9f96",
                  OFF=0.07, ROCK="#cfe2d9", TRACK="#b4cdc1"),
    "night": dict(GLOW=2.2, STEEL=("#1f2f29", "#0e1714"), BRUSH=0.035, PLATE="#1b2a25", EDGE="#040807", INK="#e9f7f0",
                  LABEL="#cfe3d9", DIM="#9db8ac", ACC="#57cf92", ACC2="#e89044", WELL="#070d0b", WELL_EDGE="#000000",
                  PTR="#f3faf6", BODY="#101917", RIM="#8fa89d", SCALE="#8ba399", RULE="#3a4f46", SHADE=0.55, SCREW="#7f948b",
                  OFF=0.14, ROCK="#14201c", TRACK="#0a110f"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the law
WIDTH, W_LO, W_MID, W_HI = 1.15, 0.70, 1.00, 1.35
MONO_HZ, X_LO, X_HI = 120.0, 220.0, 4500.0
M_LO, S_LO, S_HI = (110.0, 1.5), (300.0, -2.0), (7500.0, 3.0)
M_HI = (8000.0, 0.0)


def _lp(hz, fc):
    s = 1j * hz / fc
    return 1 / (1 + math.sqrt(2) * s + s * s) ** 2


def _hp(hz, fc):
    s = 1j * hz / fc
    return s ** 4 / (1 + math.sqrt(2) * s + s * s) ** 2


def band_width(hz):
    """band_width(): the three bands' widths summed as the Linkwitz–Riley tree sums them."""
    ap2 = _lp(hz, X_HI) + _hp(hz, X_HI)
    return abs(_lp(hz, X_LO) * ap2 * W_LO + _hp(hz, X_LO) * (_lp(hz, X_HI) * W_MID + _hp(hz, X_HI) * W_HI))


def width_at(hz):
    return WIDTH * band_width(hz) * abs(_hp(hz, MONO_HZ))


def shelf_db(hz, fc, db, high):
    """A 6 dB/oct shelf."""
    g = 10 ** (db / 20)
    s = 1j * hz / fc
    return 20 * math.log10(abs((g * s + 1) / (s + 1) if high else (s + g) / (s + 1)))


def mid_db(hz):
    return shelf_db(hz, *M_LO, False) + shelf_db(hz, *M_HI, True)


def side_db(hz):
    return shelf_db(hz, *S_LO, False) + shelf_db(hz, *S_HI, True)


_POINTS = None


def scope_points(n=1500):
    """The last points of the demo signal (views/fx/stereo.rs demo_signal, its own noise)
    through the law, and its readings as the meters take them."""
    global _POINTS
    if _POINTS is None:
        sr, sec = 48000, 1.5
        N = int(sr * sec)
        seed = 23
        t = np.arange(N) / sr
        tau = 2 * math.pi
        vib = 1 + 0.004 * np.sin(tau * 5.5 * t)
        voice = 0.22 * np.sin(tau * 330 * vib * t) + 0.07 * np.sin(tau * 660 * vib * t)
        pl = 0.2 * np.sin(tau * 220 * t) + 0.14 * np.sin(tau * 277.2 * t)
        pr = 0.2 * np.sin(tau * 221.7 * t + 2) + 0.14 * np.sin(tau * 279.9 * t + 1)
        bass, wide = 0.25 * np.sin(tau * 55 * t), 0.08 * np.sin(tau * 82 * t)
        env = np.exp(-((t * 4) % 1) * 30)
        hat, hats = [0.0, 0.0], np.zeros((2, N))
        for i in range(N):
            for c in range(2):
                v = []
                for _ in range(2):
                    seed ^= (seed << 13) & 0xFFFFFFFF
                    seed ^= seed >> 17
                    seed ^= (seed << 5) & 0xFFFFFFFF
                    v.append(seed / 0xFFFFFFFF * 2 - 1)
                hat[c] = 0.6 * hat[c] + v[0] * 0.12 * env[i] + v[1] * 0.03
                hats[c, i] = hat[c]
        l, r = voice + pl + bass + wide + hats[0], voice + pr + bass - wide + hats[1]
        f = np.maximum(np.fft.rfftfreq(N, 1 / sr), 1.0)
        wv = np.array([width_at(x) * 10 ** (side_db(x) / 20) for x in f])
        mv = np.array([10 ** (mid_db(x) / 20) for x in f])
        m = np.fft.irfft(np.fft.rfft((l + r) / 2) * mv, N)
        sd = np.fft.irfft(np.fft.rfft((l - r) / 2) * wv, N)
        L, R = m + sd, m - sd
        # The meters forget over 300 ms (latitudo.rs METER_MS). The points shown are drawn from
        # the same memory — each picked where that weight's sum passes the next equal share —
        # so the cloud's own correlation is the number printed beside it.
        tau = 0.3 * sr
        w = np.exp(-(N - 1 - np.arange(N)) / tau)
        ll, rr, lr = (float(np.sum(w * a * b)) for a, b in ((L, L), (R, R), (L, R)))
        corr = lr / math.sqrt(ll * rr)
        sdb = 10 * math.log10((ll + rr - 2 * lr) / (ll + rr + 2 * lr))
        c = np.cumsum(w) / np.sum(w)
        k = np.minimum(np.searchsorted(c, (np.arange(n) + 0.5) / n), N - 1)
        _POINTS = (L[k], R[k], corr, sdb)
    return _POINTS


# ------------------------------------------------------------------ parts
def steel(s, x, y, w, h, r=0, c=None, seed=5):
    """Brushed steel (Material::Brushed): a cool gradient under hair-fine level strokes."""
    c = c or STEEL
    s.rect(x, y, w, h, r, fill=s.lin([(0, c[0]), (1, c[1])]))
    import random
    rnd = random.Random(seed)
    cp = s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>')
    s.open(clip=cp)
    for _ in range(int(h * 1.1)):
        yy, x0, ln = y + rnd.random() * h, x + rnd.uniform(-0.3, 0.9) * w, rnd.uniform(0.2, 0.7) * w
        s.line(x0, yy, x0 + ln, yy, "#ffffff" if rnd.random() < 0.55 else "#000000", 0.6, op=rnd.uniform(0.3, 1) * BRUSH)
    s.close()


def plate(s, x, y, w, h, r=4, seed=9):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    steel(s, x, y, w, h, r, (mix(PLATE, "#ffffff", 0.06), mix(PLATE, "#000000", 0.12)), seed)
    s.rect(x, y, w, h, r, fill="none", stroke=EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.14 if THEME != "paper" else 0.7)


def ears(s):
    """The rack ears: the two flanges with their slotted screws."""
    for x in (0, W - 24):
        steel(s, x, TOP, 24, BOT - TOP, 0, (mix(STEEL[0], "#000000", 0.18), mix(STEEL[1], "#000000", 0.18)), seed=21)
        s.line(x + (24 if x == 0 else 0), TOP, x + (24 if x == 0 else 0), BOT, EDGE, 1)
        for y in (TOP + 26, BOT - 26):
            s.rect(x + 5, y - 9, 14, 18, 7, fill="#000", op=0.35)
            screw(s, x + 12, y, 5.6, SCREW)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.08, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.08, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w=None, size=12, hue=None):
    """Plate::Legend: a printed name in capitals after its tab, a hairline to the section's end."""
    s.rect(x, y - 10, 3, 12, 1, fill=hue or ACC)
    caps(s, x + 9, y, text, size)
    if w:
        x0 = x + 9 + caps_w(text, size) + 8
        if x0 < x + w - 6:
            s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def off_ink():
    """A disabled control's words: as dim as 4.5:1 lets them be (the app's r45 rule)."""
    return mix(DIM, PLATE, OFF)


def vwell(s, cx, y, w, value, unit, size=12, h=20, off=False):
    well(s, cx - w / 2, y, w, h, 2, ground=WELL, edge=WELL_EDGE)
    ink = off_ink() if off else INK
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 2.5 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, ink, MONO, 500)
        s.text(x0 + vw + 2.5, y + h / 2 + size * 0.36, unit, 11, off_ink() if off else DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, ink, MONO, 500, "middle")


def dial(s, cx, cy, r, v, default=0.0, hue=None, numbers=None, off=False):
    """KnobShape::Dial: a black body with a machined rim and an index line on a printed scale,
    the value's arc in the voice's colour (green for the mid and the image, orange the side)."""
    hue = hue or ACC
    n = 11
    RIM_, BODY_, SCALE_ = (mix(c, PLATE, 0.45) for c in (RIM, BODY, SCALE)) if off else (RIM, BODY, SCALE)
    for i in range(n):
        a = ang(i / (n - 1))
        big = i % 5 == 0
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (9 if big else 7.5), a)
        s.line(x0, y0, x1, y1, SCALE_, 1.3 if big else 1)
        if numbers and big:
            lab = numbers[i // 5]
            hw = tw(lab, 11, MONO, 500) / 2
            lx, ly = pt(cx, cy, r + 14 + abs(math.cos(a)) * hw + abs(math.sin(a)) * 3, a)
            s.text(lx, ly + 4, lab, 11, SCALE, MONO, 500, "middle")
    if abs(v - default) > 1e-3 and not off:
        s.path(arc(cx, cy, r + 2.2, ang(min(v, default)), ang(max(v, default))), stroke=hue, sw=2.8 if r < 30 else 4,
               extra=' stroke-linecap="round"')
    light = THEME == "paper"      # the kit's Paper dial: a white body, a dark index line
    if not off:                   # the parameter's default, the kit's bright mark
        a = ang(default)
        s.line(*pt(cx, cy, r + 5.5, a), *pt(cx, cy, r + 8.5, a), INK, 1.8, cap="butt")
    s.circle(cx, cy + 1, r, fill="#000" if not light else RIM, op=0.5, filt=s.shadow(2.5, 2.5, 0.5 if not light else 0.28))
    s.circle(cx, cy, r, fill=s.rad([(0, mix(BODY_, "#ffffff", (0.2 if not light else 1.0) if not off else 0.08)), (0.7, BODY_), (1, mix(BODY_, "#000000", 0.35 if not light else 0.13))],
                                   cx=0.4, cy=0.3, r=0.8))
    s.circle(cx, cy, r - 0.7, fill="none", stroke=RIM_, sw=1.4 if r < 30 else 2)
    s.circle(cx, cy, r * 0.66, fill="none", stroke="#000", sw=1, op=0.4 if not light else 0.10)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.28, a), *pt(cx, cy, r - 3, a), PTR if not off else mix(PTR, PLATE, 0.5), max(2.2, r * 0.085))


def knob_cell(s, cx, top, lab, v, val, unit, r=20, ww=54, default=0.0, hue=None, off=False):
    s.text(cx, top + 10, lab, 11.5, off_ink() if off else LABEL, SANS, 500, "middle")
    ky = top + 24 + r
    dial(s, cx, ky, r, v, default, hue, off=off)
    vwell(s, cx, ky + r + 7, ww, val, unit, off=off)
    return ky


def rocker(s, x, y, w, h, labels, chosen, size=11.5, rows=1):
    """SwitchShape::Rocker: a bar of keys, the chosen one pressed in with its lamp line lit."""
    cols = math.ceil(len(labels) / rows)
    s.rect(x, y, w, h, 3, fill=mix(ROCK, "#000000", 0.45 if THEME != "paper" else 0.3), stroke=EDGE, sw=1)
    cw, ch = w / cols, h / rows
    for i, lab in enumerate(labels):
        bx, by = x + (i % cols) * cw, y + (i // cols) * ch
        on = i in (chosen if isinstance(chosen, (set, tuple)) else (chosen,))
        top, bot = (mix(ROCK, "#000000", 0.35), mix(ROCK, "#ffffff", 0.05)) if on else \
            (mix(ROCK, "#ffffff", 0.16), mix(ROCK, "#000000", 0.12))
        if on and THEME == "paper":
            top, bot = "#3a5a4d", "#4b6e60"
        s.rect(bx + 1.5, by + 1.5, cw - 3, ch - 3, 2, fill=s.lin([(0, top), (1, bot)]))
        if on:
            s.rect(bx + 6, by + ch - 5, cw - 12, 2, 1, fill="#62e6a6")
        ink = ("#ffffff" if on else INK) if THEME == "paper" else (INK if on else DIM)
        s.text(bx + cw / 2, by + ch / 2 + size * 0.36 - (1 if on else 0), lab, size, ink, SANS, 600 if on else 500, "middle")


def glass(s, x, y, w, h, r=5):
    """Display::Scope: a black bezel, the green-black glass, a sheen across its top."""
    s.rect(x - 4, y - 4, w + 8, h + 8, r + 3, fill=s.lin([(0, "#0a0f0d"), (1, "#2b3833")]), stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, GLASS_HI), (1, GLASS)], cx=0.5, cy=0.4, r=0.85))


def bloom(s, pts, col):
    if not GLOW:
        return
    for sw, op in ((10, 0.10), (5.5, 0.18)):
        s.poly(pts, stroke=col, sw=sw, op=op)


def lv(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# ------------------------------------------------------------------ the river
F0, F1 = 20.0, 20000.0
BINS = 32
FS = [F0 * (F1 / F0) ** (k / 260) for k in range(261)]


def hz_text(f):
    return f"{f / 1000:g}k" if f >= 1000 else f"{f:g}"


def river(s, x, y, w, h, cy, reach):
    """The image by frequency (cy: the centre line, shared with the scope; reach: 200 %)."""
    glass(s, x, y, w, h)
    gx0, gx1 = x + 50, x + w
    fx = lambda f: gx0 + math.log(f / F0) / math.log(F1 / F0) * (gx1 - gx0)
    wy = lambda p, side=-1: cy + side * p / 2.0 * reach     # p: 1.0 = 100 %
    top, foot = cy - reach - 4, cy + reach + 4
    ax = foot + 15                                          # the frequency row
    ty0, ty1 = y + h - 58, y + h - 8                        # the tone's lane
    tc = (ty0 + ty1) / 2
    gy = lambda d: tc - d / 6 * (ty1 - ty0) / 2 * 0.82
    for f in (50, 100, 200, 500, 1000, 2000, 5000, 10000):
        s.line(fx(f), top, fx(f), foot, PGRID, 0.8)
        s.line(fx(f), ty0, fx(f), ty1, PGRID, 0.8)
        s.text(fx(f), ax, hz_text(f), 11, P_DIM, MONO, 500, "middle")
    s.text(x + 10, ax, "Hz", 11, P_DIM, SANS, 500)
    # below the mono crossover: the closed ground
    mx = fx(MONO_HZ)
    cp = s.clip(f'<rect x="{gx0}" y="{top}" width="{mx - gx0:.1f}" height="{foot - top}"/>')
    s.open(clip=cp)
    for k in range(-30, int((mx - gx0) / 9) + 2):
        xx = gx0 + k * 9
        s.line(xx, foot, xx + (foot - top), top, PGRID_HI, 1, op=0.8)
    s.close()
    # the water
    edge = [(f, width_at(f)) for f in FS]
    up = [(fx(f), wy(p)) for f, p in edge]
    dn = [(fx(f), wy(p, 1)) for f, p in edge]
    in_up = [(fx(f), wy(min(p, 1.0))) for f, p in edge]
    in_dn = [(fx(f), wy(min(p, 1.0), 1)) for f, p in edge]
    data_open(s)
    s.poly(in_up + in_dn[::-1], fill=s.lin([(0, MIDC, 0.42), (0.5, MIDC, 0.16), (1, MIDC, 0.42)]), closed=True)
    over = [k for k, (f, p) in enumerate(edge) if p > 1.0]
    k0 = over[0]
    for a, b in ((up, in_up), (dn, in_dn)):
        s.poly(a[k0:] + b[k0:][::-1], fill=SIDEC, op=0.42, closed=True)
    for q, op in ((0.25, 0.35), (0.5, 0.5), (0.75, 0.65)):
        for sd in (-1, 1):
            s.poly([(fx(f), wy(p * q, sd)) for f, p in edge], stroke=MID_HI, sw=1, op=op)
    for a in (up, dn):
        bloom(s, a, MIDC)
        s.poly(a[:k0 + 1], stroke=MID_HI, sw=2.4)
        s.poly(a[k0:], stroke=SIDE_HI, sw=2.4)
    data_close(s)
    s.line(gx0, cy, gx1, cy, P_INK, 1, op=0.55, dash="1 4")
    # the speakers: the banks at 100 %
    for sd in (-1, 1):
        s.line(gx0, wy(1, sd), gx1, wy(1, sd), P_INK, 1.1, op=0.8, dash="6 5")
    for p, sd, lab in ((2, -1, "200 %"), (1, -1, "L 100"), (0, 1, "0"), (1, 1, "R 100"), (2, 1, "200 %")):
        yy = wy(p, sd)
        s.text(gx0 - 7, yy + 4 + (4 if p == 2 and sd < 0 else -3 if p == 2 else 0), lab, 11,
               P_INK if p == 1 else P_DIM, MONO, 500, "end")
    # the mono line and the crossovers, their tabs on the top edge
    ry = y + 12

    def tab(f, txt, col):
        xx = fx(f)
        s.line(xx, ry + 9, xx, foot, col, 1.4)
        ww = tw(txt, 11, MONO, 500) + 12
        s.rect(xx - ww / 2, ry - 8, ww, 17, 3, fill=GLASS_HI, stroke=col, sw=1.2)
        s.text(xx, ry + 4, txt, 11, P_INK, MONO, 500, "middle")

    tab(X_LO, "220 Hz", P_DIM)
    tab(X_HI, "4.5 kHz", P_DIM)
    s.line(mx, ry + 9, mx, foot, P_INK, 1.6)
    s.poly([(mx - 6, ry - 6), (mx + 6, ry - 6), (mx, ry + 8)], fill=P_INK, closed=True)
    s.text(mx - 11, ry + 4, "mono below 120 Hz", 11, P_INK, SANS, 500, "end")
    # the bands' levels: a bar over each band, dragged up and down
    for (a, b), p, lab in (((F0, X_LO), 0.805, "80 %"), ((X_LO, X_HI), 1.15, "115 %"), ((X_HI, F1), 1.5525, "155 %")):
        xa, xb = fx(a) + 6, fx(b) - 6
        yy = wy(p)
        xm = (xa + xb) / 2 if lab != "80 %" else fx(48)
        s.line(xm - 24, yy, xm + 24, yy, P_INK, 4)
        s.text(xm, yy - 8 if p > 1.12 else yy + 16, lab, 13, P_INK, MONO, 600, "middle")
    # the correlation of each band, between the river and the tone
    ay = ax + 17
    s.text(x + 10, ay, "Corr", 11, P_DIM, SANS, 500)
    for (a, b), v in (((F0, X_LO), 0.84), ((X_LO, X_HI), 0.70), ((X_HI, F1), -0.09)):
        xa, xb = fx(a) + 6, fx(b) - 6
        c = (xa + xb) / 2
        col = MIDC if v > 0.2 else BAD
        s.line(xa, ay - 4, c - 26, ay - 4, col, 1.6, op=0.8)
        s.line(c + 26, ay - 4, xb, ay - 4, col, 1.6, op=0.8)
        s.text(c, ay, f"{'+' if v >= 0 else '−'}{abs(v):.2f}", 11.5, col, MONO, 600, "middle")
    # the tone of the mid and of the side
    for d in (6, 0, -6):
        s.line(gx0, gy(d), gx1, gy(d), PGRID_HI if d == 0 else PGRID, 0.9)
        s.text(gx0 - 7, gy(d) + 4, f"{'+' if d > 0 else '−' if d < 0 else ''}{abs(d)}" + (" dB" if d > 0 else ""), 11,
               P_DIM, MONO, 500, "end")
    data_open(s)
    for fn, col in ((side_db, SIDEC), (mid_db, MIDC)):
        pts = [(fx(f), gy(fn(f))) for f in FS]
        bloom(s, pts, col)
        s.poly(pts, stroke=col, sw=2)
    data_close(s)
    # each shelf's handle on its curve, its letter on a disc clear of both curves: the mid's
    # above, the side's below, so they never cover each other where the corners meet
    for (f, _), fn, col, lab, ly in ((M_LO, mid_db, MIDC, "M", tc - 17), (M_HI, mid_db, MIDC, "M", tc - 17),
                                     (S_LO, side_db, SIDEC, "S", tc + 17), (S_HI, side_db, SIDEC, "S", tc + 17)):
        s.line(fx(f), gy(fn(f)), fx(f), ly, col, 1.3)
        s.circle(fx(f), gy(fn(f)), 3.6, fill=col, stroke=GLASS, sw=1.3)
        s.circle(fx(f), ly, 8, fill=col, stroke=GLASS, sw=1)
        s.text(fx(f), ly + 4.2, lab, 12, "#0b1512", SANS, 700, "middle")
    lx = fx(1000)
    s.text(lx, gy(6) + 4, "mid", 11, MID_HI, SANS, 600, "middle")
    s.text(lx + 60, gy(6) + 4, "side", 11, SIDE_HI, SANS, 600, "middle")
    return fx


# ------------------------------------------------------------------ the scope
def scope(s, x, y, w, cy, R):
    """The vectorscope as the app draws it (stereo_scope.rs): M up, S across, L and R on the
    diagonals; the zoom follows the level, so the rings at 0, −6 and −12 dB move with it; the
    newest points brightest; the polar outline, where the energy points."""
    cx = x + w / 2
    L, Rr, _, _ = scope_points()
    zoom = 0.42 / math.sqrt(float(np.mean(L * L + Rr * Rr)))
    ring = lambda k: s.path(arc(cx, cy, k, 0, math.pi) + " " + arc(cx, cy, k, math.pi, 2 * math.pi), stroke=PGRID_HI, sw=1)
    ring(R)
    rings = [(d, 10 ** (d / 20) * zoom * R) for d in (0, -6, -12)]
    rings = [(d, rr) for d, rr in rings if 6 < rr < R * 0.97]
    for _, rr in rings:
        ring(rr)
    for a in (-90, 0, 45, -45):
        r = math.radians(a)
        s.line(cx - R * math.cos(r), cy - R * math.sin(r), cx + R * math.cos(r), cy + R * math.sin(r), PGRID_HI, 0.8)
    px, py = (Rr - L) / math.sqrt(2) * zoom, (L + Rr) / math.sqrt(2) * zoom
    f = 1 / np.maximum(1.0, np.hypot(px, py))
    n = len(L)
    s.raw('<g data-role="data">')
    for k, op in ((0, 0.35), (1, 0.6), (2, 0.9)):
        part = range(n * k // 3, n * (k + 1) // 3)
        d = "".join(f"M{cx + px[q] * f[q] * R:.1f},{cy - py[q] * f[q] * R:.1f}h0.1" for q in part)
        s.raw(f'<path d="{d}" fill="none" stroke="{MIDC}" stroke-width="1.8" stroke-linecap="round" opacity="{op}"/>')
    s.raw('</g>')
    ang_ = np.arctan2(np.where(py < 0, -py, py), np.where(py < 0, -px, px)).clip(0, math.pi)
    bins = np.bincount(np.minimum((ang_ / math.pi * BINS).astype(int), BINS - 1), weights=np.hypot(px, py), minlength=BINS)
    bins = bins / bins.max()
    out = [(j / BINS * math.pi, R * (0.08 + 0.9 * bins[min(j, BINS - 1)])) for j in range(BINS + 1)]
    s.poly([(cx + math.cos(a) * r, cy - math.sin(a) * r) for a, r in out], stroke=P_INK, sw=1.4, op=0.62)
    q = R * 0.7071
    for lab, lx, ly, an in (("M", cx, cy - R - 6, "middle"), ("S", cx - R - 6, cy + 4, "end"), ("S", cx + R + 6, cy + 4, "start"),
                            ("L", cx - q - 7, cy - q - 3, "end"), ("R", cx + q + 7, cy - q - 3, "start")):
        s.text(lx, ly, lab, 12, P_INK, SANS, 600, an)
    for d, rr in rings:
        if d == -12:              # this ring runs inside the cloud: its number stands clear, on a lead
            e = q * 0.62
            s.line(cx - rr * 0.7071, cy + rr * 0.7071, cx - e, cy + e, P_DIM, 0.9)
            s.text(cx - e - 3, cy + e + 7, "−12", 11, P_DIM, MONO, 500, "end")
            continue
        s.text(cx + rr * 0.7071 + 5, cy + rr * 0.7071 + 9, f"−{-d}" if d else "0", 11, P_DIM, MONO, 500)


def bar(s, x, y, w, v, lab, val, ends=None, inp=None, worst=None):
    """A centre-zero bar: the correlation, the balance. As today: the thin mark is the input's,
    the triangle under the bar the lowest of the last three seconds."""
    s.text(x, y + 9, lab, 11.5, P_DIM, SANS, 500)
    s.text(x + w, y + 9, val, 11.5, P_INK, MONO, 500, "end")
    bx, bw = x + 34, w - 34 - 67
    s.rect(bx, y - 1, bw, 12, 2, fill="#030706", stroke=PGRID_HI, sw=0.8)
    xv = lambda u: bx + bw / 2 + u * bw / 2
    for q in (-0.5, 0.5):
        s.line(xv(q), y + 1, xv(q), y + 9, PGRID_HI, 1)
    s.rect(min(xv(0), xv(v)), y + 1.5, max(2, abs(xv(v) - xv(0))), 7, 1, fill=MIDC)
    s.line(xv(0), y + 1, xv(0), y + 9, P_DIM, 1)
    if ends:
        s.text(bx + 4, y + 9, ends[0], 11, P_DIM, SANS, 500)
        s.text(bx + bw - 4, y + 9, ends[1], 11, P_DIM, SANS, 500, "end")
    if inp is not None:
        s.line(xv(inp), y - 2.5, xv(inp), y + 12.5, GLASS, 4, cap="butt")
        s.line(xv(inp), y - 2.5, xv(inp), y + 12.5, P_INK, 1.8, cap="butt")
    if worst is not None:
        s.poly([(xv(worst), y + 10), (xv(worst) + 5, y + 16.5), (xv(worst) - 5, y + 16.5)], fill=MIDC, stroke=GLASS, sw=1, closed=True)


# ------------------------------------------------------------------ A «El río»
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, STEEL[1], theme=theme)
    steel(s, 0, TOP, W, BOT - TOP, 0, seed=3)
    ears(s)
    CY = 169
    # the river
    title(s, 34, 60, "Width by frequency")
    lx = 226
    s.rect(lx, 51, 16, 9, 1, fill=ACC2)
    s.text(lx + 22, 60, "past the speakers: more side", 11.5, LABEL, SANS, 500)
    lx += 22 + tw("past the speakers: more side", 11.5, SANS, 500) + 18
    for k in range(3):
        s.line(lx, 51.5 + k * 4, lx + 16, 51.5 + k * 4, ACC, 1.4)
    s.text(lx + 22, 60, "panned 25, 50, 75 %", 11.5, LABEL, SANS, 500)
    s.text(680, 60, "Tone", 11.5, LABEL, SANS, 500, "end")
    rocker(s, 688, 46, 142, 21, ["6 dB/oct", "12 dB/oct"], 0, size=11)
    river(s, 34, 76, 796, 276, CY, 79)
    # the mouth: the scope, on the river's centre line; the output under it
    title(s, 848, 60, "Vectorscope", 218)
    glass(s, 848, 76, 218, 240)
    scope(s, 848, 76, 218, CY + 2, 80)
    s.text(1058, 92, "−9.0 dB", 11, P_INK, MONO, 500, "end")
    s.text(1058 - tw("−9.0 dB", 11, MONO, 500) - 5, 92, "side", 11, SIDE_HI, SANS, 600, "end")
    bar(s, 858, 260, 198, 0.78, "Corr", "+0.78", inp=0.60, worst=0.59)
    bar(s, 858, 280, 198, 0.02, "Bal", "R 0.2 dB", ("L", "R"), inp=0.02)
    s.line(861, 299, 861, 310, P_INK, 1.8, cap="butt")
    s.text(868, 308, "input", 11, P_DIM, SANS, 500)
    s.poly([(927, 300), (932, 307), (922, 307)], fill=MIDC, closed=True)
    s.text(937, 308, "lowest in 3 s", 11, P_DIM, SANS, 500)
    deck(s)
    return s


def deck(s):
    """The controls: Width the hero; the image, the bands in the river's own order, the tones
    and the mono bass in two rows; the output and Haas under the scope."""
    plate(s, 30, 362, 804, 248)
    title(s, 42, 382, "Width", 106)
    dial(s, 98, 470, 44, WIDTH / 2, 0.5, numbers=("0", "100", "200"))
    vwell(s, 98, 540, 84, "115", "%", size=16, h=27)
    s.text(98, 588, "× every band", 11.5, DIM, SANS, 500, "middle")
    s.line(162, 374, 162, 600, RULE, 1)
    title(s, 176, 382, "Image", 262)
    db = lambda v: (v + 24) / 36
    for i, (lab, v, val, u, d, hue) in enumerate((("Mid", db(0), "+0.0", "dB", db(0), None), ("Side", db(0), "+0.0", "dB", db(0), ACC2),
                                                 ("Rotation", 0.5, "+0.0", "°", 0.5, None), ("Balance", 0.5, "0", "%", 0.5, None))):
        knob_cell(s, 209 + i * 65, 390, lab, v, val, u, default=d, hue=hue, ww=58)
    title(s, 462, 382, "Width by band", 362)
    for i, (lab, v, val, u, d) in enumerate((("Low", 0.35, "70", "%", 0.5), ("Cross", lv(X_LO, 40, 2000), "220", "Hz", lv(250, 40, 2000)),
                                            ("Mid", 0.5, "100", "%", 0.5), ("Cross", lv(X_HI, 500, 16000), "4.5", "kHz", lv(4000, 500, 16000)),
                                            ("High", 0.675, "135", "%", 0.5))):
        knob_cell(s, 497 + i * 72, 390, lab, v, val, u, default=d, ww=60)
    s.line(176, 491, 824, 491, RULE, 1)
    g = lambda v: (v + 12) / 24
    for x, name, hue, (fl, gl), (fh, gh), txt in ((176, "Mid tone", ACC, M_LO, M_HI, ("110", "+1.5", "8.0", "+0.0")),
                                                  (420, "Side tone", ACC2, S_LO, S_HI, ("300", "−2.0", "7.5", "+3.0"))):
        title(s, x, 508, name, 230, hue=hue)
        for i, (lab, v, val, u, d) in enumerate((("Low at", lv(fl, 20, 2000), txt[0], "Hz", lv(150, 20, 2000)), ("Low", g(gl), txt[1], "dB", 0.5),
                                                ("High at", lv(fh, 1000, 20000), txt[2], "kHz", lv(8000, 1000, 20000)), ("High", g(gh), txt[3], "dB", 0.5))):
            knob_cell(s, x + 29 + i * 58, 512, lab, v, val, u, default=d, hue=hue, ww=55)
    title(s, 664, 508, "Mono bass", 160)
    knob_cell(s, 697, 512, "Below", lv(MONO_HZ, 20, 1000), "120", "Hz", ww=58)
    s.text(781, 522, "Mono slope", 11.5, LABEL, SANS, 500, "middle")
    rocker(s, 738, 532, 86, 52, ["6", "12", "24", "48"], 2, rows=2)
    # under the scope
    plate(s, 844, 328, 226, 282)
    title(s, 856, 347, "Output", 202)
    knob_cell(s, 888, 352, "Level", db(0), "+0.0", "dB", default=db(0), ww=58, r=22)
    s.text(991, 362, "Listen", 11.5, LABEL, SANS, 500, "middle")
    rocker(s, 923, 369, 135, 25, ["Stereo", "Mid", "Side"], 0, size=11)
    for i, lab in enumerate(("L ↔ R", "Ø L", "Ø R")):
        rocker(s, 923 + i * 46, 402, 43, 25, [lab], 9, size=11)
    s.line(856, 456, 1058, 456, RULE, 1)
    title(s, 856, 475, "Haas", 202)
    knob_cell(s, 888, 481, "Delay", 0.0, "Off", None, ww=54)
    knob_cell(s, 950, 481, "Amount", 0.5, "50", "%", ww=54, off=True)
    rocker(s, 988, 488, 70, 78, ["Right", "Left", "Safe"], 0, size=11.5, rows=3)
    s.text(957, 597, "Off: set a delay", 11.5, DIM, SANS, 500, "middle")


# ------------------------------------------------------------------ Spanish, measured
def spanish():
    """The A board's words in Spanish (locales/fx/stereo.es.txt), measured with the real fonts
    against their slots: (what, needed px, slot px)."""
    out = []
    w = lambda t_, z=11.5, wt=500: tw(t_, z, SANS, wt)

    def row(names, pitch):
        for a, b in zip(names, names[1:]):
            out.append((f"{a} | {b}", (w(a) + w(b)) / 2 + 5, pitch))

    row(("Medio", "Lateral", "Rotación", "Balance"), 65)
    row(("Graves", "Cruce", "Medios", "Cruce", "Agudos"), 72)
    row(("Graves en", "Graves", "Agudos en", "Agudos"), 58)
    row(("Retardo", "Cantidad"), 62)
    for name, slot in (("Anchura", 106), ("Imagen", 262), ("Anchura por banda", 362), ("Tono del medio", 230),
                       ("Tono lateral", 230), ("Graves en mono", 160), ("Salida", 202), ("Vectorscopio", 218)):
        out.append((name + " (title)", caps_w(name, 12) + 9, slot))
    head = 9 + caps_w("Anchura por frecuencia", 12) + 14 + 22 + w("fuera de los altavoces: más lateral") + 14 + 22 + \
        w("paneo 25, 50, 75 %") + 14 + w("Tono")
    out.append(("the river's heading row", head, 680 - 34))
    out.append(("mono bajo 120 Hz (glass)", tw("mono bajo 120 Hz", 11, SANS, 500) + 4, 277 - 11 - 84))
    for k in ("Estéreo", "Medio", "Lateral"):
        out.append((k + " (rocker)", tw(k, 11, SANS, 600) + 5, 135 / 3))
    for k in ("Derecha", "Izquierda", "Seguro"):
        out.append((k + " (rocker)", w(k, 11.5, 600) + 6, 70))
    out.append(("Pendiente mono", w("Pendiente mono"), 90))
    out.append(("Por debajo | Pendiente mono", (w("Por debajo") + w("Pendiente mono")) / 2 + 5, 84))
    out.append(("Escuchar", w("Escuchar"), 128))
    out.append(("Apagado: elige un retardo", w("Apagado: elige un retardo"), 202))
    out.append(("× cada banda", w("× cada banda"), 116))
    out.append(("lateral −9.0 dB (scope)", tw("lateral", 11, SANS, 600) + 5 + tw("−9.0 dB", 11, MONO, 500), 1058 - 966))
    out.append(("entrada · mínima en 3 s (scope)", 10 + tw("entrada", 11, SANS, 500) + 6, 922 - 858))
    out.append(("mínima en 3 s (scope)", tw("mínima en 3 s", 11, SANS, 500), 1056 - 937))
    out.append(("Apagado (well)", tw("No", 12, MONO, 500) + 6, 54))
    out.append(("medio | lateral (tone)", (tw("medio", 11, SANS, 600) + tw("lateral", 11, SANS, 600)) / 2 + 6, 60))
    return out


def pairs():
    """Every ink on its ground the A board uses (text 4.5:1, marks 3:1)."""
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim label on plate", DIM, PLATE, "text"),
        ("disabled word on plate", off_ink(), PLATE, "text"), ("disabled value in well", off_ink(), WELL, "text"),
        ("disabled rim on plate", mix(RIM, PLATE, 0.45), PLATE, "decor"), ("M on its disc", "#0b1512", MIDC, "text"),
        ("S on its disc", "#0b1512", SIDEC, "text"), ("lowest mark on glass", MIDC, GLASS_HI, "ui"),
        ("label on steel", LABEL, STEEL[0], "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("dial numbers on plate", SCALE, PLATE, "text"),
        ("dial rim on plate", RIM, PLATE, "ui"), ("index line on body", PTR, BODY, "ui"), ("image arc on plate", ACC, PLATE, "ui"),
        ("side arc on plate", ACC2, PLATE, "ui"), ("legend orange on steel", ACC2, STEEL[0], "ui"),
        ("legend green on steel", ACC, STEEL[0], "ui"), ("rocker word, off", DIM if THEME != "paper" else INK, mix(ROCK, "#ffffff", 0.16), "text"),
        ("rocker word, on", INK if THEME != "paper" else "#ffffff", mix(ROCK, "#ffffff", 0.05) if THEME != "paper" else "#4b6e60", "text"),
        ("glass words", P_INK, GLASS_HI, "text"), ("glass scale", P_DIM, GLASS_HI, "text"),
        ("river edge on glass", MID_HI, GLASS_HI, "ui"), ("river edge past the speakers", SIDE_HI, GLASS_HI, "ui"),
        ("speaker line over the river", P_INK, mix(GLASS_HI, MIDC, 0.42), "ui"),
        ("level on the water past the speakers", P_INK, mix(GLASS_HI, SIDEC, 0.42), "text"),
        ("mid on glass", MIDC, GLASS_HI, "ui"), ("side on glass", SIDEC, GLASS_HI, "ui"),
        ("correlation number", MIDC, GLASS_HI, "text"), ("correlation, bad", BAD, GLASS_HI, "text"),
        ("points on glass", mix(GLASS_HI, MIDC, 0.75), GLASS_HI, "ui"), ("ring on glass", PGRID_HI, GLASS, "decor"),
    ]


# ------------------------------------------------------------------ B «Goniómetro»
def option_b():
    use("slate")
    s = frame(UNIT, STEEL[1])
    steel(s, 0, TOP, W, BOT - TOP, 0, seed=3)
    ears(s)
    glass(s, 372, 52, 356, 408, 10)
    scope(s, 372, 52, 356, 236, 146)
    bar(s, 392, 414, 316, 0.78, "Corr", "+0.78", None)
    bar(s, 392, 436, 316, 0.02, "Bal", "R 0.2 dB", None)
    db = lambda v: (v + 24) / 36
    plate(s, 34, 46, 324, 418)
    title(s, 46, 66, "Image", 300)
    dial(s, 106, 138, 40, WIDTH / 2, 0.5, numbers=("0", "100", "200"))
    vwell(s, 106, 200, 80, "115", "%", size=14, h=24)
    knob_cell(s, 210, 80, "Mid", db(0), "+0.0", "dB", default=db(0), ww=58)
    knob_cell(s, 300, 80, "Side", db(0), "+0.0", "dB", default=db(0), ww=58, hue=ACC2)
    knob_cell(s, 210, 176, "Rotation", 0.5, "+0.0", "°", default=0.5, ww=58)
    knob_cell(s, 300, 176, "Balance", 0.5, "0", "%", default=0.5, ww=58)
    title(s, 46, 296, "Width by band", 300)
    for i, (lab, v, val, u) in enumerate((("Low", 0.35, "70", "%"), ("Cross", 0.44, "220", "Hz"), ("Mid", 0.5, "100", "%"),
                                         ("Cross", 0.63, "4.5", "kHz"), ("High", 0.675, "135", "%"))):
        knob_cell(s, 76 + i * 60, 312, lab, v, val, u, default=0.5 if u == "%" else v, ww=54)
    plate(s, 742, 46, 324, 418)
    for x, y, name, hue, txt, vs in ((754, 66, "Mid tone", ACC, ("110", "+1.5", "8.0", "+0.0"), (0.37, 0.5625, 0.69, 0.5)),
                                     (754, 192, "Side tone", ACC2, ("300", "−2.0", "7.5", "+3.0"), (0.59, 0.417, 0.67, 0.625))):
        title(s, x, y, name, 300, hue=hue)
        for i, lab in enumerate(("Low at", "Low", "High at", "High")):
            knob_cell(s, x + 36 + i * 74, y + 6, lab, vs[i], txt[i], ("Hz", "dB", "kHz", "dB")[i], default=0.5, hue=hue, ww=58)
    title(s, 754, 326, "Mono bass", 140)
    knob_cell(s, 784, 336, "Below", lv(120, 20, 1000), "120", "Hz", ww=58)
    rocker(s, 822, 362, 74, 48, ["6", "12", "24", "48"], 2, rows=2)
    title(s, 910, 326, "Haas", 146)
    knob_cell(s, 938, 336, "Delay", 0.0, "Off", None, ww=54)
    knob_cell(s, 996, 336, "Amount", 0.5, "50", "%", ww=48, off=True)
    rocker(s, 1022, 350, 40, 72, ["R", "L", "Safe"], 0, size=11, rows=3)
    glass(s, 34, 480, 780, 124)
    fx = lambda f: 34 + math.log(f / F0) / math.log(F1 / F0) * 780
    wy = lambda p: 596 - p / 2 * 104
    pts = [(fx(f), wy(width_at(f))) for f in FS]
    s.line(34, wy(1), 814, wy(1), P_INK, 1, op=0.6, dash="6 5")
    data_open(s)
    s.poly([(34, 596)] + pts + [(814, 596)], fill=MIDC, op=0.3, closed=True)
    s.poly(pts, stroke=MID_HI, sw=2.2)
    data_close(s)
    s.text(44, 498, "width by frequency", 11, P_DIM, SANS, 500)
    s.text(44, wy(1) - 5, "100 %", 11, P_DIM, MONO, 500)
    plate(s, 828, 474, 238, 134)
    title(s, 840, 494, "Output", 214)
    knob_cell(s, 872, 502, "Level", db(0), "+0.0", "dB", default=db(0), ww=58)
    rocker(s, 914, 520, 142, 25, ["Stereo", "Mid", "Side"], 0, size=11)
    for i, lab in enumerate(("L ↔ R", "Ø L", "Ø R")):
        rocker(s, 914 + i * 48, 556, 46, 25, [lab], 9, size=11)
    return s


TEXT = dict(
    hoy_es="Buen vectorscopio y buena curva, pero debajo hay seis tarjetas con veintidós perillas chicas, casi todas "
           "del mismo tamaño, y la anchura por frecuencia parece un EQ: no se ve como una imagen que se abre.",
    piel_es="Se conserva: el goniómetro de radiodifusión en su rack de acero cepillado, orejas y tornillos, vidrio de "
            "osciloscopio verde, naranja para el lateral, diales con índice blanco, balancines y mayúsculas impresas.",
    A_es="La imagen estéreo por frecuencia es la protagonista, dibujada como un río visto desde arriba: graves a la "
         "izquierda, agudos a la derecha, el altavoz izquierdo en una orilla y el derecho en la otra. El río es tan "
         "ancho como la imagen en cada frecuencia: cerrado en una línea bajo los 120 Hz en mono, estrecho en los "
         "graves y desbordado en los agudos (en naranja, lo que pasa de los altavoces). Las líneas de corriente dicen "
         "dónde cae un sonido paneado. Los niveles de cada banda, los dos cruces y la línea del mono son asas. En su "
         "desembocadura, sobre la misma línea central, el vectorscopio; debajo, en el mismo eje, la correlación por "
         "banda y el tono del medio y del lateral. Anchura es la única perilla grande; el resto, dos filas tranquilas, "
         "con las bandas en el mismo orden que el río.",
    B_es="El vectorscopio como protagonista, grande y al centro del rack, con los diales a los lados y una tira de "
         "anchura por frecuencia abajo.",
    why_es="A hace visible lo que Latitudo hace y otros no: qué tan ancho queda cada registro, dónde se cierra y "
           "dónde se pasa de los altavoces, con las asas encima. B se ve muy de estudio, pero un vectorscopio solo "
           "mide: no dice qué frecuencia abre la imagen ni se puede tomar con el ratón.",
    fault_en="a good scope and a good curve over six cards of twenty-two small, equal knobs; the width by frequency "
             "looks like an EQ, not like an image that opens",
    A_en="«The river»: the stereo image by frequency the hero, a river from above — lows to highs across, the left "
         "speaker one bank and the right the other (100 %, dashed), as wide as the image at each frequency: shut to "
         "a line under the mono crossover, narrow in the lows, past the speakers in the highs (orange: more side "
         "than the source had); streamlines where a sound panned 25, 50 and 75 % lands; the bands' levels, the two "
         "crossovers and the mono line its handles; at its mouth, on the same centre line, the vectorscope; under it "
         "on the same axis the correlation by band and the mid and side tone; Width the one 88 px hero, the rest "
         "one deck of two rows with the bands in the river's order, Output and Haas under the scope",
    B_en="«Goniometer»: the vectorscope the hero in the middle of the rack, the dials either side, a slim strip of "
         "width by frequency under it",
    why_en="A shows what Latitudo does that others do not (how wide each register is, where it shuts, where it "
           "passes the speakers) with the handles on it; B only measures — a scope names no frequency and takes no drag",
)

# The passes on A (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on the 200 % crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the river and the scope on one centre line; the widths from the unit's own law "
                  "(cantus_dsp::latitudo_view ported: the Linkwitz–Riley bands and the mono high-pass): 42 % at 120 "
                  "Hz, 115 % at 1 kHz, 155 % at 15 kHz, today's curve"],
         still=["the scope's M axis was drawn at 0.72 of its S axis", "its −6 lay on the points",
                "no legend for the orange or the streamlines", "no deck yet"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the scope at one scale both ways, its numbers on the lower diagonal, clear of the points",
                  "a legend on the river's heading row: orange, past the speakers; the streamlines, 25, 50, 75 %",
                  "the deck: Width at 88 px with 0 / 100 / 200 printed, twenty 40 px dials in two rows, the bands "
                  "as Low, Cross, Mid, Cross, High — the river's order; Level 44 px and Haas under the scope",
                  "measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs 40, 44 and 88 px"],
         still=["Spanish: «Estéreo» needed 44 px of a 43 px key", "Paper's brushing read as scratches"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the Listen rocker 128 → 135 px; every other Spanish word fits (spanish())",
                  "Paper's brushing at less than half its strength", "contrast pairs in the three themes: none below"],
         still=[]),
    dict(n=4, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (mine) — the 10 withdrawn"],
         still=["the river says 80 / 115 / 155 % where the band dials say 70 / 100 / 135 %, and nothing said why",
                "orange meant two things: the side, and past the speakers"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Width's caption «× every band»: 70 × 1.15 = 80, 135 × 1.15 = 155",
                  "the legend joins the two meanings, which are one: «past the speakers: more side» (over 100 % the "
                  "side is louder than in the source)",
                  "the side's level (−9.0 dB) had gone from the scope: back in its corner",
                  "«80 %» had the speaker line through it: it hangs under its bar, over clear ground; Paper's "
                  "brushing down again (0.13 → 0.07)",
                  "inventory against today's face: the scope with corr, side and balance; the width curve with its "
                  "three levels, two crossovers and mono line; the correlation by band; the tone lane with four "
                  "handles and 6 / 12 dB/oct; Width, Mid, Side, Rotation, Balance; Low, Mid, High and the two "
                  "crossovers; Output, Stereo / Mid / Side, L ↔ R, Ø L, Ø R; both tones' four dials; Mono below and "
                  "its slope; Haas's delay, amount, mode and its hint — all on A",
                  "measure2 re-run in Slate, Paper, Night: covered none; smallest text 11 px; densest 200 × 200 the "
                  "Output card (39 against a median of 9.5): nine keys of two real switches and the polarity, and "
                  "Haas's heading — no key under 41 × 23 px"],
         still=["nothing on the board I would change; for the code: the scope's points on this board are the demo "
                "signal put through the law in Python (its own correlation 0.72), the printed readings today's shot's "
                "(+0.78); the mono line dims the hatch when off; the band bars drag up and down, the tabs sideways"]),
    dict(n=6, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — the 10 withdrawn"],
         still=["the scope's cloud had a correlation of 0.72 beside a printed +0.78",
                "Paper's knobs were drawn dark where the skin's Paper knobs are light",
                "the short Spanish forms were not checked against the locales"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the demo signal was right, my window was not: read with the meters' own 300 ms memory "
                  "(METER_MS) it gives +0.777 and −9.02 dB, today's +0.78 and −9.0; the cloud is now drawn from that "
                  "same memory, and its own correlation is 0.783, its side −9.1 dB",
                  "Paper's dials are the kit's own: a white body with a dark index line, a grey-green rim that holds the "
                  "visible size (40, 44 and 88 px) and 3:1 on the plate",
                  "the words taken from the locales where they exist (Tone / Tono, Mono slope / Pendiente mono, Listen "
                  "/ Escuchar, Below / Por debajo); the only short forms left are today's CORR and BAL",
                  "the low shelves' corners start their arcs at 150 Hz, the parameter's default",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 22 knobs at 40, 44 and 88 px; "
                  "densest 200 × 200 39 against a median of 9.5 (the Output card's keys); contrast pairs: none below"],
         still=[]),
    dict(n=8, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Review (the coordinator, 2026-12-21), mark by mark against today's 200 % shot — the 10 withdrawn"],
         still=["the tone handles had lost their letters, M and S, and two of them met near 8 kHz",
                "the Corr bar had lost its triangle",
                "with Haas off only Amount's words were dimmed, not its knob"]),
    dict(n=9, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["M and S back, 12 px on 16 px discs, on short stems: the mid's above the curves, the side's below, so "
                  "at 7.5 and 8 kHz both read whole",
                  "the triangle is the lowest correlation of the last three seconds, the thin line the input's own "
                  "(stereo_scope.rs, both on Corr; the line on Bal too): back with today's positions (0.59, 0.60), "
                  "and named under the bars, which today leaves to the hint",
                  "Haas off: Amount dimmed whole — name, scale, body, index line, value — its words still 4.8:1 or more "
                  "on the plate in the three themes",
                  "found in the same comparison and brought back: the scope's polar outline (where the energy points), "
                  "its zoom that follows the level and its −12 ring, the newest points brightest, L and R in the balance "
                  "bar and the bars' quarter lines, 12 dB/oct in full, the mark at each dial's default",
                  "the scope's glass 16 px taller for the two names; Output and Haas closed up under it",
                  "measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 22 knobs at 40, 44 and 88 px; "
                  "densest 200 × 200 39 against a median of 10.5 (the Output card's keys); contrast pairs: none below"],
         still=["nothing on the board I would change; for the code: the band bars drag up and down, the tabs sideways, "
                "the mono line dims the hatch when off",
                "new strings for the code: Width by frequency / Anchura por frecuencia; past the speakers: more side "
                "/ fuera de los altavoces: más lateral; panned 25, 50, 75 % / paneo 25, 50, 75 %; mono below {hz} / "
                "mono bajo {hz}; Cross / Cruce; Low at / Graves en; High at / Agudos en; Low / Graves and High / "
                "Agudos in sentence case (today's short forms are GRAVE and AGUDO); Level / Nivel; Delay / Retardo "
                "and Amount / Cantidad under Haas; × every band / × cada banda"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (28, 42, 836, 358), "Slate: el río, la correlación por banda y el tono"),
                     ("paper", (838, 42, 1074, 614), "Paper: el vectorscopio, la salida y Haas"),
                     ("night", (28, 360, 836, 614), "Night: Anchura y las dos filas")],
                    note="Misma ventana (1100 × 640) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
