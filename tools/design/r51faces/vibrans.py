"""Vibrans (vibrato) — round 51 face mock-ups. Its skin kept: indigo glass, an LCD, value
rings (KnobShape::Arc), pills, an engraved plate; accent violet, the right channel coral.

A «Cinta de tono» (approved 19/12, polished): one picture of a held note — the wobble, its
    rise and its depth in one ribbon — and under it, in the same glass, the controls that
    draw it: each sits under the part of the picture it moves (Rise under the rise bracket,
    Rate under one cycle, Depth under the depth arrow), Rate and Depth as two big dials with
    printed scales, the rest at the ends. No row of cards.
B «Afinador»: a tuner's needle swinging ±depth round the note (first pass only).

Three looks: Slate, Paper (a positive LCD: a pale lavender ground, ink in deep indigo) and
Night.
"""
import math
import sys

from common import OUT, WORK, frame, today, sheet, detail, details_sheet, grid_sheet, polish_rows
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, sector, knob_ring, well, segmented, card, led, A0, A1)

UNIT = "vibrans"
THEME = "slate"
THEMES = {
    "slate": dict(DECK="#101019", CARD="#24243a", EDGE="#08080e", ACC="#a89bff", ACC2="#ff8d9b", ACC_T="#b9afff",
                  INK="#e6e6f5", LABEL="#c3c3dc", DIM="#9a9ac0",
                  LCD_TOP="#1d1f44", LCD_BOT="#14152f", LCD_EDGE="#05050a", SHEEN=0.06,
                  GL_TOP="#1b1c38", GL_BOT="#121327",
                  GRID="#2e3166", GRID_HI="#454a94", L_AX="#9da1dc", L_HI="#c9cbf5", L_INK="#e6e6f5",
                  CHIP="#101230", CHIP2="#2b2f6a", WAVE="#a89bff", WAVE2="#ff8d9b", PLAY="#ffffff",
                  WELL="#0b0b16", WELL_EDGE="#000000", TRACK="#3a3a5c", BODY="#262640", BTN="#2b2b44",
                  BTN_ON_INK="#15152a", ON_INK="#14161a", SEP="#ffffff", SEG_MIX=("#000000", 0.3), SHADE=0.35,
                  RULE="#6c6eb6", SCALE="#b4b6e6"),
    "paper": dict(DECK="#dcdbe8", CARD="#ecebf5", EDGE="#a09fbf", ACC="#5a45d0", ACC2="#c23a52", ACC_T="#4a35c0",
                  INK="#191a33", LABEL="#2f3052", DIM="#56587e",
                  LCD_TOP="#f4f3fd", LCD_BOT="#e6e4f7", LCD_EDGE="#8d8bb8", SHEEN=0.0,
                  GL_TOP="#e2e0f3", GL_BOT="#d8d6ec",
                  GRID="#cfcdea", GRID_HI="#a7a4d8", L_AX="#4f5190", L_HI="#3a3c7a", L_INK="#1d1e45",
                  CHIP="#ffffff", CHIP2="#d9d6f5", WAVE="#5a45d0", WAVE2="#c23a52", PLAY="#2a2b5a",
                  WELL="#fbfbff", WELL_EDGE="#8d8bb8", TRACK="#c3c1e0", BODY="#2c2c48", BTN="#f6f5fd",
                  BTN_ON_INK="#ffffff", ON_INK="#ffffff", SEP="#2f3052", SEG_MIX=("#000000", 0.06), SHADE=0.12,
                  RULE="#6f6d9e", SCALE="#3a3c6a"),
    "night": dict(DECK="#09090f", CARD="#17172a", EDGE="#000000", ACC="#a89bff", ACC2="#ff8d9b", ACC_T="#b9afff",
                  INK="#e1e1f2", LABEL="#bdbdd8", DIM="#9696bc",
                  LCD_TOP="#15173a", LCD_BOT="#0d0e24", LCD_EDGE="#000000", SHEEN=0.05,
                  GL_TOP="#131430", GL_BOT="#0b0c1e",
                  GRID="#262958", GRID_HI="#3c4188", L_AX="#9a9edc", L_HI="#c3c5f2", L_INK="#e1e1f2",
                  CHIP="#0a0b26", CHIP2="#262a62", WAVE="#a89bff", WAVE2="#ff8d9b", PLAY="#ffffff",
                  WELL="#06060e", WELL_EDGE="#000000", TRACK="#33335a", BODY="#20203a", BTN="#232340",
                  BTN_ON_INK="#15152a", ON_INK="#14161a", SEP="#ffffff", SEG_MIX=("#000000", 0.35), SHADE=0.5,
                  RULE="#5c5fa6", SCALE="#aeb0e2"),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def lcd(s, x, y, w, h):
    """The backlit LCD (Display::Lcd: negative in the dark themes, positive in Paper)."""
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill=LCD_EDGE)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, LCD_TOP), (1, LCD_BOT)]))
    if SHEEN:
        s.rect(x, y, w, h * 0.42, 4, fill=s.lin([(0, "#ffffff", SHEEN), (1, "#ffffff", 0.0)]))


def shape_btn(s, x, y, w, h, kind, on):
    g = BTN
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(g, "#ffffff", 0.08)), (1, mix(g, "#000000", 0.2))]) if not on
           else s.lin([(0, mix(ACC, "#ffffff", 0.1)), (1, mix(ACC, "#000000", 0.15))]),
           stroke=WELL_EDGE if THEME == "paper" else "#000", sw=0.8)
    ink = BTN_ON_INK if on else LABEL
    pts = []
    for i in range(41):
        t = i / 40
        v = math.sin(2 * math.pi * t) if kind == "sine" else (1 - 4 * abs(((t + 0.25) % 1) - 0.5))
        pts.append((x + 8 + t * (w - 16), y + h / 2 - v * (h / 2 - 6)))
    s.poly(pts, stroke=ink, sw=1.6)


def ring(s, cx, cy, r, v, default=0.0, sw=3.4):
    knob_ring(s, cx, cy, r, v, ACC, track=TRACK, body=BODY, default=default, sw=sw)


def cell(s, cx, top, label, value, unit, r, v, default=0.0, hero=False):
    s.text(cx, top + 10, label, 11 if hero else 10.5, LABEL, SANS, 600, "middle", track=0.12, upper=True)
    cy = top + 24 + r
    ring(s, cx, cy, r, v, default, sw=4.2 if hero else 3.2)
    ww, wh = (92, 26) if hero else (62, 19)
    wy = cy + r + (10 if hero else 8)
    well(s, cx - ww / 2, wy, ww, wh, 4, ground=WELL, edge=WELL_EDGE)
    fs = 17 if hero else 11.5
    if unit:
        s.text(cx + 4, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "end")
        s.text(cx + 7, wy + wh / 2 + fs * 0.36, unit, fs * 0.72, DIM, SANS, 500)
    else:
        s.text(cx, wy + wh / 2 + fs * 0.36, value, fs, INK, MONO, 500, "middle")


def ribbon(s, lx, ly, lw, lh, depth_t=1.30):
    """The pitch ribbon of a held note (shared by the first pass and the polish)."""
    lcd(s, lx, ly, lw, lh)
    px0, px1 = lx + 60, lx + lw - 16
    cy = ly + 140
    k = 2.3  # px per cent
    for c in (-50, -25, 25, 50):
        y = cy - c * k
        s.line(px0, y, px1, y, GRID, 1)
        s.text(px0 - 8, y + 3.5, f"{c:+d}", 10, L_AX, MONO, 400, "end")
    s.line(px0, cy, px1, cy, GRID_HI, 1.2)
    s.rect(px0 - 50, cy - 9, 34, 18, 3, fill=CHIP2)
    s.text(px0 - 33, cy + 4, "A4", 10.5, L_INK, MONO, 500, "middle")
    s.text(px0 - 8, ly + 16, "cents", 9.5, L_AX, SANS, 500, "end")
    T = 1.4

    def X(t):
        return px0 + (px1 - px0) * t / T
    for t in (0.0, 0.25, 0.5, 0.75, 1.0, 1.25):
        s.line(X(t), ly + 8, X(t), ly + lh - 24, GRID, 1, op=0.7)
        s.text(X(t), ly + lh - 9, f"{t:.2f} s" if t else "0", 10, L_AX, MONO, 400, "middle")
    on, rise, depth, rate = 0.12, 0.40, 35.0, 5.5

    def env(t):
        return 0.0 if t < on else min(1.0, (t - on) / rise)
    top, bot = [], []
    n = 700
    for i in range(n + 1):
        t = T * i / n
        e = env(t) * depth
        top.append((X(t), cy - e * k))
        bot.append((X(t), cy + e * k))
    s.poly(top + bot[::-1], fill=WAVE, op=0.10, closed=True)
    s.poly(top, stroke=WAVE, sw=1, op=0.55)
    s.poly(bot, stroke=WAVE, sw=1, op=0.55)
    for ph, col, sw, op in ((math.radians(30), WAVE2, 1.4, 0.9), (0.0, WAVE, 2.2, 1.0)):
        pts = []
        for i in range(n + 1):
            t = T * i / n
            v = env(t) * depth * math.sin(2 * math.pi * rate * (t - on) + ph) if t >= on else 0.0
            pts.append((X(t), cy - v * k))
        s.poly(pts, stroke=col, sw=sw, op=op)
    s.line(X(on), ly + 26, X(on), ly + lh - 24, L_HI, 1, dash="3 3", op=0.7)
    s.text(X(on) + 5, ly + 22, "NOTE ON", 9.5, L_HI, SANS, 600, track=0.08)
    by = cy + depth * k + 26
    s.line(X(on), by, X(on + rise), by, WAVE, 1.4)
    s.line(X(on), by - 4, X(on), by + 4, WAVE, 1.4)
    s.line(X(on + rise), by - 4, X(on + rise), by + 4, WAVE, 1.4)
    s.rect(X(on) + 18, by - 22, 98, 17, 3, fill=CHIP, op=0.92)
    s.text(X(on) + 24, by - 9, "RISE", 9.5, L_AX, SANS, 600, track=0.08)
    s.text(X(on) + 110, by - 9, "400 ms", 10.5, L_INK, MONO, 500, "end")
    hx, hy = X(on + rise), cy - depth * k
    s.circle(hx, hy, 7, fill=WAVE, op=0.25)
    s.circle(hx, hy, 4.5, fill="#ffffff", stroke=WAVE, sw=2)
    dx = X(depth_t)
    s.line(dx, cy - depth * k, dx, cy + depth * k, L_INK, 1.2, op=0.9)
    s.poly([(dx - 4, cy - depth * k + 6), (dx, cy - depth * k), (dx + 4, cy - depth * k + 6)], stroke=L_INK, sw=1.2)
    s.poly([(dx - 4, cy + depth * k - 6), (dx, cy + depth * k), (dx + 4, cy + depth * k - 6)], stroke=L_INK, sw=1.2)
    s.rect(dx + 8, cy - 9, 98, 18, 3, fill=CHIP, op=0.92)
    s.text(dx + 14, cy + 4, "DEPTH", 9.5, L_AX, SANS, 600, track=0.08)
    s.text(dx + 101, cy + 4, "±35 ct", 10.5, L_INK, MONO, 500, "end")
    t1 = on + (0.25 + 2) / rate
    t2 = t1 + 1 / rate
    yb = cy - depth * k - 12
    s.line(X(t1), yb, X(t2), yb, L_INK, 1.1, op=0.85)
    s.line(X(t1), yb - 4, X(t1), yb + 4, L_INK, 1.1, op=0.85)
    s.line(X(t2), yb - 4, X(t2), yb + 4, L_INK, 1.1, op=0.85)
    s.text((X(t1) + X(t2)) / 2, yb - 7, "182 ms · 5.50 Hz", 10, L_INK, MONO, 500, "middle")
    tp = 1.2
    s.line(X(tp), ly + 8, X(tp), ly + lh - 24, PLAY, 1, op=0.55)
    vp = depth * math.sin(2 * math.pi * rate * (tp - on))
    s.circle(X(tp), cy - vp * k, 3.6, fill=PLAY)
    return dict(rise=(X(on) + X(on + rise)) / 2, cycle=(X(t1) + X(t2)) / 2, depth=dx)


# ------------------------------------------------------------------ A
def glyph(s, kind, x, y, col):
    """The small marks that tie a control to its part of the ribbon (drawn as strokes)."""
    if kind == "rise":
        s.poly([(x, y + 4), (x + 9, y - 4), (x + 16, y - 4)], stroke=col, sw=1.6)
    elif kind == "rate":
        s.line(x, y - 4, x, y + 4, col, 1.4)
        s.line(x + 16, y - 4, x + 16, y + 4, col, 1.4)
        s.poly([(x + 1 + 14 * i / 16, y - 3.2 * math.sin(2 * math.pi * i / 16)) for i in range(17)], stroke=col, sw=1.4)
    elif kind == "depth":
        s.line(x + 4, y - 6, x + 4, y + 6, col, 1.4)
        s.poly([(x + 1, y - 3), (x + 4, y - 6), (x + 7, y - 3)], stroke=col, sw=1.4)
        s.poly([(x + 1, y + 3), (x + 4, y + 6), (x + 7, y + 3)], stroke=col, sw=1.4)


def dial(s, cx, cy, r, v, label, kind, value, unit, scale):
    """A hero dial: the value ring (KnobShape::Arc) inside a printed scale with its numbers
    (ScaleMarks), the name with its glyph above, the value large below."""
    for i in range(21):
        a = ang(i / 20)
        big = i % 5 == 0
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (11 if big else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.3 if big else 0.9, op=1 if big else 0.7)
    for vv, lab in scale:
        a = ang(vv)
        tx, ty = pt(cx, cy, r + 23, a)
        s.text(tx, ty + 3.5, lab, 9.5, SCALE, MONO, 500, "middle")
    ring(s, cx, cy, r, v, sw=5)
    tw = len(label) * 8.6
    s.text(cx + 12, cy - r - 16, label, 12, LABEL, SANS, 600, "middle", track=0.16, upper=True)
    glyph(s, kind, cx + 12 - tw / 2 - 26, cy - r - 20, ACC_T)
    wy = cy + r + 12
    well(s, cx - 50, wy, 100, 28, 5, ground=WELL, edge=WELL_EDGE)
    s.text(cx + 8, wy + 20, value, 18, INK, MONO, 500, "end")
    s.text(cx + 12, wy + 20, unit, 12, DIM, SANS, 500)


def small(s, cx, cy, r, v, label, value, unit, default=0.0, kind=None):
    tw = len(label) * 7.6
    s.text(cx + (10 if kind else 0), cy - r - 12, label, 10.5, LABEL, SANS, 600, "middle", track=0.12, upper=True)
    if kind:
        glyph(s, kind, cx + 10 - tw / 2 - 24, cy - r - 16, ACC_T)
    ring(s, cx, cy, r, v, default, sw=3.4)
    wy = cy + r + 10
    well(s, cx - 31, wy, 62, 20, 4, ground=WELL, edge=WELL_EDGE)
    s.text(cx + 4, wy + 14.5, value, 11.5, INK, MONO, 500, "end")
    s.text(cx + 7, wy + 14.5, unit, 9.5, DIM, SANS, 500)


def header(s, x0, x1, y, title, anchor="start"):
    """An engraved section name with its printed rule (Plate::Engraved), no card around it."""
    tw = len(title) * 8.2
    if anchor == "start":
        s.text(x0, y, title, 10.5, LABEL, SANS, 600, track=0.18, upper=True)
        s.line(x0 + tw + 10, y - 4, x1, y - 4, RULE, 1)
    else:
        mid = (x0 + x1) / 2
        s.text(mid, y, title, 10.5, LABEL, SANS, 600, "middle", track=0.18, upper=True)
        s.line(x0, y - 4, mid - tw / 2 - 10, y - 4, RULE, 1)
        s.line(mid + tw / 2 + 10, y - 4, x1, y - 4, RULE, 1)


def option_a(theme="slate"):
    """A «Cinta de tono», polished: one indigo instrument, the ribbon above and the controls
    below in the same glass; Rise, Rate and Depth each under the part of the ribbon it draws
    (a notch on the glass marks the spot), Rate and Depth as big dials with printed scales."""
    use(theme)
    s = frame(UNIT, DECK, theme=theme)
    x0, y0, w, h = 14, 46, 972, 562
    card(s, x0, y0, w, h, "Pitch on a held note", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    led(s, 744, y0 + 16, 3.2, True, WAVE)
    s.text(752, y0 + 20, "Left", 10.5, LABEL, SANS, 500)
    led(s, 792, y0 + 16, 3.2, True, WAVE2)
    s.text(800, y0 + 20, "Right", 10.5, LABEL, SANS, 500)
    well(s, 856, y0 + 6, 120, 20, 4, ground=WELL, edge=WELL_EDGE)
    s.text(866, y0 + 20, "A4", 11.5, INK, MONO, 500)
    s.text(966, y0 + 20, "440.0 Hz", 11, DIM, MONO, 500, "end")
    at = ribbon(s, 24, 78, 952, 286, depth_t=(680 - 84) / 876 * 1.4)
    # the lower glass: the same instrument, a darker pane
    gy, gh = 372, 228
    s.rect(24, gy, 952, gh, 4, fill=s.lin([(0, GL_TOP), (1, GL_BOT)]), stroke=LCD_EDGE, sw=1)
    s.line(28, gy + 1, 972, gy + 1, "#ffffff", 0.8, op=0.08 if THEME != "paper" else 0.6)
    for x in (at["rise"], at["cycle"], 680):
        s.poly([(x - 6, gy), (x, gy + 6), (x + 6, gy)], fill=ACC, op=0.9, closed=True)
    cy = 494
    header(s, 36, 236, 396, "Motion")
    header(s, 262, 776, 396, "Vibrato", anchor="middle")
    header(s, 800, 964, 396, "Output")
    # Motion: clock and shape, stereo spread
    s.text(36, 440, "CLOCK", 10, LABEL, SANS, 600, track=0.12)
    segmented(s, 36, 448, 112, 24, ["Free", "Sync"], 0, ACC, ground=GL_BOT, ink=LABEL, size=10.5,
              on_ink=ON_INK, sep=SEP, well_mix=SEG_MIX, edge=WELL_EDGE)
    s.text(36, 506, "SHAPE", 10, LABEL, SANS, 600, track=0.12)
    shape_btn(s, 36, 514, 53, 30, "sine", True)
    shape_btn(s, 95, 514, 53, 30, "tri", False)
    small(s, 200, cy, 24, 30 / 180, "Stereo", "30", "°")
    # Vibrato: Rise under the rise bracket, Rate under one cycle, Depth under the depth arrow
    small(s, at["rise"], cy, 30, 0.4, "Rise", "400", "ms", kind="rise")
    dial(s, at["cycle"], cy, 50, 0.74, "Rate", "rate", "5.50", "Hz",
         [(0, "0.1"), (0.30, "0.5"), (0.74, "5"), (1, "20")])
    dial(s, 680, cy, 50, 0.35, "Depth", "depth", "35", "ct", [(0, "0"), (0.25, "25"), (0.75, "75"), (1, "100")])
    # Output
    small(s, 842, cy, 26, 1.0, "Mix", "100", "%")
    small(s, 928, cy, 26, 0.5, "Output", "+0.0", "dB", default=0.5)
    return s


def pairs():
    """Contrast pairs of the current theme: (what, ink, ground, kind)."""
    return [
        ("label on the lower glass", LABEL, GL_BOT, "text"), ("unit / dim on glass", DIM, GL_BOT, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("card title", LABEL, CARD, "text"), ("scale numbers", SCALE, GL_BOT, "text"),
        ("LCD axis text", L_AX, LCD_BOT, "text"), ("LCD chip text", L_INK, CHIP, "text"),
        ("LCD note-on text", L_HI, LCD_TOP, "text"), ("segment, chosen", ON_INK, ACC, "text"),
        ("segment, other", LABEL, mix(GL_BOT, SEG_MIX[0], SEG_MIX[1]), "text"),
        ("left trace", WAVE, LCD_BOT, "ui"), ("right trace", WAVE2, LCD_BOT, "ui"),
        ("ring arc on glass", ACC, GL_BOT, "ui"), ("ring arc against its track", ACC, TRACK, "ui"),
        ("ring dot on the knob", "#ffffff", BODY, "ui"), ("ring track on glass", TRACK, GL_BOT, "decor"),
        ("glyph / notch", ACC_T, GL_BOT, "ui"), ("printed rule", RULE, GL_TOP, "ui"),
        ("shape button, lit", BTN_ON_INK, ACC, "ui"),
    ]


# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, DECK)
    y0, h = 46, 404
    # the side columns: Depth and Rate as heroes
    for x, lab, val, unit, v in ((14, "Depth", "35", "ct", 0.35), (758, "Rate", "5.50", "Hz", 0.55)):
        card(s, x, y0, 228, h, None, ground=CARD, edge=EDGE)
        cx = x + 114
        s.text(cx, y0 + 40, lab, 13, LABEL, SANS, 600, "middle", track=0.16, upper=True)
        ring(s, cx, y0 + 160, 78, v, sw=6)
        well(s, cx - 64, y0 + 262, 128, 34, 5, ground=WELL, edge=WELL_EDGE)
        s.text(cx + 8, y0 + 286, val, 24, INK, MONO, 500, "end")
        s.text(cx + 12, y0 + 286, unit, 15, DIM, SANS, 500)
        lo, hi = ("0", "100 ct") if lab == "Depth" else ("0.1", "20 Hz")
        s.text(cx - 58, y0 + 252, lo, 10, DIM, MONO, 500, "end")
        s.text(cx + 58, y0 + 252, hi, 10, DIM, MONO, 500)
        if lab == "Rate":
            segmented(s, cx - 70, y0 + 322, 140, 26, ["Free", "Sync"], 0, ACC, ground=CARD, ink=LABEL)
    # the tuner
    card(s, 250, y0, 500, h, None, ground=CARD, edge=EDGE)
    lx, ly, lw, lh = 260, 56, 480, 384
    lcd(s, lx, ly, lw, lh)
    cx, cy, R = 500, 268, 168
    deg = lambda c: math.radians(-90 + c * 1.2)  # ±50 ct = ±60°
    d = 35
    a0, a1 = deg(-d), deg(d)
    s.path(sector(cx, cy, R - 22, R - 4, a0, a1), fill=ACC, op=0.14)
    s.path(arc(cx, cy, R - 4, a0, a1), stroke=ACC, sw=2.4, op=0.9)
    for c in range(-50, 51, 5):
        a = deg(c)
        big = c % 25 == 0
        x0_, y0_ = pt(cx, cy, R, a)
        x1_, y1_ = pt(cx, cy, R + (14 if big else 7), a)
        s.line(x0_, y0_, x1_, y1_, "#c9cbf5" if big else "#7f84c4", 1.6 if big else 1)
        if big:
            tx, ty = pt(cx, cy, R + 27, a)
            s.text(tx, ty + 4, f"{c:+d}" if c else "0", 11, "#c9cbf5", MONO, 500, "middle")
    for i, c in enumerate((12, 17, 21)):
        a = deg(c)
        x_, y_ = pt(cx, cy, R - 8, a)
        s.line(cx, cy, x_, y_, ACC, 1.2, op=0.10 + i * 0.07)
    a = deg(-8)
    x_, y_ = pt(cx, cy, R - 30, a)
    s.line(cx, cy, x_, y_, ACC2, 1.6, op=0.9)
    a = deg(24)
    x_, y_ = pt(cx, cy, R - 4, a)
    s.line(cx, cy, x_, y_, "#ffffff", 2.4)
    s.circle(cx, cy, 9, fill="#2b2f6a", stroke=ACC, sw=1.5)
    s.text(cx, cy + 44, "A4", 30, INK, SANS, 600, "middle")
    s.text(cx, cy + 64, "440.0 Hz  ·  now +24 ct", 11, DIM, MONO, 500, "middle")
    s.text(lx + 12, ly + 20, "THE NOTE, AS IT SWINGS", 10, DIM, SANS, 600, track=0.12)
    led(s, lx + lw - 92, ly + 16, 3, True, "#ffffff")
    s.text(lx + lw - 84, ly + 20, "Left", 10, LABEL, SANS, 500)
    led(s, lx + lw - 48, ly + 16, 3, True, ACC2)
    s.text(lx + lw - 40, ly + 20, "Right", 10, LABEL, SANS, 500)
    rx0, rx1, ry = lx + 20, lx + lw - 20, 392
    s.line(rx0, ry, rx1, ry, GRID_HI, 1)
    pts = []
    for i in range(401):
        t = i / 400 * 1.2
        e = 0 if t < 0.1 else min(1, (t - 0.1) / 0.4)
        pts.append((rx0 + (rx1 - rx0) * i / 400, ry - 18 * e * math.sin(2 * math.pi * 5.5 * (t - 0.1))))
    s.poly(pts, stroke=ACC, sw=1.6)
    s.text(rx0, ry + 36, "RISE 400 ms", 9.5, DIM, SANS, 600, track=0.08)
    s.text(rx1, ry + 36, "LAST 1.2 s", 9.5, DIM, SANS, 600, "end", track=0.08)
    # the strip below
    yb = 458
    hb = 616 - 8 - yb
    card(s, 14, yb, 972, hb, None, ground=CARD, edge=EDGE)
    xs = [80, 270, 470, 690, 890]
    cell(s, xs[0], yb + 14, "Rise", "400", "ms", 26, 0.4)
    s.text(xs[1], yb + 24, "SHAPE", 10.5, LABEL, SANS, 600, "middle", track=0.12)
    shape_btn(s, xs[1] - 78, yb + 44, 74, 36, "sine", True)
    shape_btn(s, xs[1] + 4, yb + 44, 74, 36, "tri", False)
    cell(s, xs[2], yb + 14, "Stereo", "30", "°", 26, 30 / 180)
    cell(s, xs[3], yb + 14, "Mix", "100", "%", 26, 1.0)
    cell(s, xs[4], yb + 14, "Output", "+0.0", "dB", 26, 0.5, default=0.5)
    for x in (170, 375, 575, 790):
        s.line(x, yb + 16, x, yb + hb - 16, "#ffffff", 1, op=0.07)
    return s


def main():
    """The polish pass: A in three themes, the rows sheet, 200 % details."""
    got = {}
    for th in ("slate", "paper", "night"):
        tag = "" if th == "slate" else f"-{th}"
        got[th] = option_a(th).save(WORK / f"{UNIT}-A{tag}.svg", png_out=OUT / f"{UNIT}-A{tag}.png")
    use("slate")
    grid_sheet("Vibrans (vibrato) — A «Cinta de tono»: aprobada y pulida, en tres temas (100 %)",
               polish_rows(UNIT, got), OUT / f"{UNIT}-pulido.jpg",
               note="Pulido: abajo ya no hay fila de tarjetas; el mismo cristal sigue bajo la cinta y cada control se "
                    "sienta bajo lo que dibuja (Subida, un ciclo, la profundidad). Paper: LCD positivo.")
    items = [("Slate al 200 %", detail(got["slate"], (250, 360, 780, 604), 2, WORK / f"{UNIT}-pd-slate.png")),
             ("Paper al 200 %", detail(got["paper"], (14, 360, 520, 604), 2, WORK / f"{UNIT}-pd-paper.png")),
             ("Night al 200 %", detail(got["night"], (600, 200, 990, 604), 2, WORK / f"{UNIT}-pd-night.png"))]
    details_sheet("Vibrans A pulida — detalles al 200 % (render vectorial a 2×)", items, OUT / f"{UNIT}-pulido-200.jpg")


if __name__ == "__main__":
    main()
