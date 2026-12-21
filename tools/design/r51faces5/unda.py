"""Unda (the wavetable synth, 1040 × 680) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/instruments.rs UNDA): deep indigo glass (Material::Glass), the table
glowing cyan on phosphor (Display::Phosphor: dark in every theme), a magenta second voice,
value rings (KnobShape::Arc), pills (SwitchShape::Pill), a stripe under the header, wide-tracked
capitals, no ornaments.

One rule of colour: cyan is what you set, magenta is what sounds now.

A «Sacar el cuadro» (pick): a column at the left holds the three oscillators as tabs — each with
    its table's name and the cycle it plays drawn small — and under them Position, one big ring,
    then Warp 1, Warp 2, Detune and Level. The tab opens onto the glass: the whole table in
    perspective, the frame that sounds pulled out to the front, large, before and after its
    warps. Under the glass, filter and amp envelope as one strip.
B «Tira de cuadros»: a flat editor — one cycle over the window — with the 25 frames as a strip
    of thumbnails under it.
"""
import math

from common5 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, A0, A1

UNIT = "unda"
NAME_ES = "Unda (sintetizador de tablas de ondas)"
DIRS = {"A": "«Sacar el cuadro»", "B": "«Tira de cuadros»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(CASE="#10152a", CASE_HI="#182040", PLATE="#262e4a", PLATE_EDGE="#080b18", LABEL="#e8ecfa",
                  DIM="#b6bfdc", INK="#f5f7ff", ACC="#48d6ee", SND="#ff9be8", TRACK="#4d5a86", RIM="#8794c4",
                  BODY="#1b2238", TICK="#ffffff", SEG="#151b30", SEG_ON="#1e4f68", CHIP="#1a2138", SHADE=0.45,
                  KEY_W="#eceff8", KEY_B="#12172a", LIT="#48d6ee"),
    "paper": dict(CASE="#bfc4d8", CASE_HI="#d0d4e4", PLATE="#e6e8f2", PLATE_EDGE="#8c93b0", LABEL="#1b2140",
                  DIM="#4a5275", INK="#10142c", ACC="#00718a", SND="#a3208a", TRACK="#b3b9d2", RIM="#5c6690",
                  BODY="#f7f8fc", TICK="#10142c", SEG="#d2d6e6", SEG_ON="#bfe6ee", CHIP="#f6f7fc", SHADE=0.16,
                  KEY_W="#fbfbfe", KEY_B="#252b46", LIT="#2fb4cf"),
    "night": dict(CASE="#070914", CASE_HI="#0c1022", PLATE="#161b30", PLATE_EDGE="#000000", LABEL="#dfe4f4",
                  DIM="#a4aecd", INK="#eff2fc", ACC="#48d6ee", SND="#ff9be8", TRACK="#3a4570", RIM="#7682b2",
                  BODY="#0f1324", TICK="#ffffff", SEG="#0b0f1e", SEG_ON="#17435a", CHIP="#0f1426", SHADE=0.6,
                  KEY_W="#d6dae6", KEY_B="#0a0d1a", LIT="#48d6ee"),
}
GLASS_T = {
    "slate": dict(GL="#07161c", GL_EDGE="#3d6474", GL_INK="#e8fafd", GL_DIM="#9fc3cd", GL_GRID="#173039",
                  CY="#52dcf2", MG="#ff9be8"),
    "paper": dict(GL="#0a1a21", GL_EDGE="#5a7f90", GL_INK="#e8fafd", GL_DIM="#9fc3cd", GL_GRID="#19343e",
                  CY="#52dcf2", MG="#ff9be8"),
    "night": dict(GL="#030c10", GL_EDGE="#27485a", GL_INK="#e0f4f8", GL_DIM="#93b7c1", GL_GRID="#10252d",
                  CY="#5ce0f5", MG="#ffa3ea"),
}
THEME = "slate"
NIGHT_BLOOM = 0.10


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])
    globals().update(GLASS_T[theme])


use("slate")

# The state on the boards (today's shot, unda.preset.glass_choir): oscillator 1 on Vowels at
# position 0.30 (frame 8 of 25), three voices +18 ct; LFO 1 moves it ±0.25 and the newest voice
# sounds at 0.42 (frame 11); oscillator 2 on Harmonics at 0.50, −8 dB; filter Low 12 dB at
# 3.20 kHz, 20 %, the voice's cutoff now 3.40 kHz; envelope 600 ms, 1.00 s, 80 %, 1.80 s.
POS, LIVE, FRAMES = 0.30, 0.42, 25
FC, FC_LIVE, RES = 3200.0, 3400.0, 0.20
ENV_A, ENV_D, ENV_S, ENV_R = 0.6, 1.0, 0.8, 1.8
VOWELS = [[730, 1090, 2440], [530, 1840, 2480], [270, 2290, 3010], [570, 840, 2410], [300, 870, 2240]]


def norm(c):
    m = max(abs(v) for v in c)
    return [v / m for v in c]


def synth(amps, xs):
    return [sum(a * math.sin(2 * math.pi * (h + 1) * x) for h, a in enumerate(amps)) for x in xs]


def vocal_amps(k):
    """unda_factory::vocal, frame k (0…24): a −6 dB/oct source through three formants."""
    x = k / 6
    v = min(int(x), 3)
    t = min(x - v, 1)
    f = [VOWELS[v][i] + (VOWELS[v + 1][i] - VOWELS[v][i]) * t for i in range(3)]
    return [sum(g / math.sqrt(1 + ((110 * h - c) / b) ** 2) for g, c, b in zip((1, .5, .3), f, (80, 100, 120))) / h
            for h in range(1, 46)]


N = 240
XS = [i / N for i in range(N + 1)]


def cycle(pos, xs=XS):
    """The cycle at a position: the two frames round it mixed, each at its own peak of 1."""
    f = pos * (FRAMES - 1)
    k = min(int(f), FRAMES - 2)
    fine = [i / N for i in range(N)]
    out = [0.0] * len(xs)
    for kk, w in ((k, 1 - (f - k)), (k + 1, f - k)):
        am = vocal_amps(kk)
        pk = max(abs(v) for v in synth(am, fine))
        out = [o + w * v / pk for o, v in zip(out, synth(am, xs))]
    return out


def harmonics_cycle(pos=0.5):
    top = round(2 ** (round(pos * 31) * 10 / 31))
    return norm(synth([1 / math.sqrt(h) for h in range(1, top + 1)], XS))


def saw_cycle():
    return norm([1 - 2 * x for x in XS])


def bend_plus(phi, amt):
    """unda_osc::warp_phase, Bend +."""
    u = 2 * phi - 1
    return 0.5 + 0.5 * math.copysign(abs(u) ** (2 ** (3 * amt)), u)


def lp12_db(hz, fc, res=RES, sr=96000.0):
    """unda_filter::magnitude_db for the SVF's 12 dB low-pass."""
    w = math.tan(math.pi * hz / sr) / math.tan(math.pi * fc / sr)
    k = math.sqrt(2) - (math.sqrt(2) - 0.1) * res
    return -20 * math.log10(max(math.hypot(1 - w * w, k * w), 1e-12))


def seg(t, c):
    """unda_mod::Curve: (e^kt − 1)/(e^k − 1), k = 6c."""
    k = 6 * c
    return t if abs(k) < 1e-4 else (math.exp(k * t) - 1) / (math.exp(k) - 1)


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=s.lin([(0, CASE_HI), (1, CASE)]))
    s.rect(0, HEAD, W, 200, fill=s.lin([(0, "#ffffff", 0.05 if THEME != "paper" else 0.3), (1, "#ffffff", 0)]))


def plate(s, x, y, w, h, r=8):
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(PLATE, "#ffffff", 0.06)), (0.4, PLATE), (1, mix(PLATE, "#000000", 0.07))]),
           stroke=PLATE_EDGE, sw=1)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.9, op=0.14 if THEME != "paper" else 0.8)


def head(s, x, y, text, size=11.5, ink=None):
    """Plate::Stripe: a cyan bar, then tracked capitals."""
    s.rect(x, y - 10, 3, 12, 1.5, fill=ACC if ink is None else CY)
    s.text(x + 9, y, text.upper(), size, ink or LABEL, COND, 600, track=0.14)


def ring(s, cx, cy, r, v, default=0.0, sw=3.4, mods=(), live=None, tick=(0.42, 0.86)):
    """KnobShape::Arc as the kit paints it: a flat disc inside its ring, the value's arc from the default, the
    default's notch where it is not an end; outside, a thin arc in the colour of whatever moves it, and a
    magenta dot where it stands now."""
    s.circle(cx, cy, r, fill=BODY, stroke=RIM, sw=1.3)
    s.circle(cx, cy, r - 1.2, fill=BODY)
    s.circle(cx, cy, r - 2.4, fill=s.lin([(0, mix(BODY, "#ffffff", 0.07)), (1, BODY)]))
    rr = r + 3.6
    s.path(arc(cx, cy, rr, A0, A1), stroke=TRACK, sw=sw, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, rr, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=sw,
               extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:
        a = ang(default)
        s.line(*pt(cx, cy, rr + sw / 2 + 0.4, a), *pt(cx, cy, rr + sw / 2 + 3.4, a), LABEL, 2.4, cap="butt")
    for i, (lo, hi, hue) in enumerate(mods):
        s.path(arc(cx, cy, rr + 4.6 + i * 3.6, ang(lo), ang(hi)), stroke=hue, sw=1.9, extra=' stroke-linecap="round"')
    a = ang(v)
    x0, y0 = pt(cx, cy, r * tick[0], a)
    x1, y1 = pt(cx, cy, r * tick[1], a)
    s.line(x0, y0, x1, y1, TICK, max(2.2, r * 0.05))
    if live is not None:
        x, y = pt(cx, cy, rr, ang(live))
        s.circle(x, y, 4.2, fill=SND, stroke=BODY, sw=1.2)


def turn(v, lo, hi):
    """Where a logarithmic parameter stands on its knob."""
    return math.log(v / lo) / math.log(hi / lo)


def tag(s, x, y, name, kind, amount=None):
    """What moves a control: the source's own chip from the Modulation row, beside the arc it draws."""
    w = 13 + tw(name, 11, COND, 600) + (5 + tw(amount, 11, SANS, 500) if amount else 0) + 6
    s.rect(x, y, w, 18, 4, fill=CHIP, stroke=PLATE_EDGE, sw=0.8)
    s.rect(x + 3, y + 3.2, 2.6, 11.6, 1.3, fill=hue(kind))
    s.text(x + 9, y + 13, name, 11, INK, COND, 600)
    if amount:
        s.text(x + 14 + tw(name, 11, COND, 600), y + 13, amount, 11, DIM, SANS, 500)
    return w


def val(s, cx, y, value, unit, size=12.5):
    vw = tw(value, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else -3
    x0 = cx - (vw + 3 + uw) / 2
    s.text(x0, y, value, size, INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 3, y, unit, 11, DIM, SANS, 500)


def cell(s, cx, top, label, v, value, unit, default=0.0, mods=(), live=None, r=20):
    s.text(cx, top + 10, label, 11.5, LABEL, SANS, 600, "middle")
    ring(s, cx, top + 43, r, v, default, mods=mods, live=live)
    val(s, cx, top + 78, value, unit)


def pills(s, x, y, words, chosen, cw, h=20):
    s.rect(x, y, cw * len(words), h, h / 2, fill=SEG, stroke=PLATE_EDGE, sw=0.9)
    for i, word in enumerate(words):
        on = i == chosen
        if on:
            s.rect(x + i * cw + 1.5, y + 1.5, cw - 3, h - 3, h / 2 - 1.5, fill=SEG_ON, stroke=ACC, sw=1.2)
        s.text(x + (i + 0.5) * cw, y + h / 2 + 4, word, 11.5, INK if on else DIM, SANS, 600 if on else 500, "middle")


def power(s, x, y, on):
    s.rect(x, y, 24, 13, 6.5, fill=ACC if on else SEG, stroke=RIM, sw=1)
    s.circle(x + (17.5 if on else 6.5), y + 6.5, 4.6, fill=SEG if on else RIM)


def menu(s, x, y, w, word, h=20):
    """‹ name ▾ ›"""
    for xx, d in ((x + 6, -1), (x + w - 6, 1)):
        s.path(f"M{xx - 2 * d},{y + h / 2 - 4} L{xx + 2 * d},{y + h / 2} L{xx - 2 * d},{y + h / 2 + 4}", stroke=LABEL, sw=1.6)
    s.rect(x + 14, y, w - 28, h, h / 2, fill=SEG, stroke=PLATE_EDGE, sw=0.9)
    s.text(x + 25, y + h / 2 + 4, word, 11.5, INK, SANS, 600)
    xx = x + w - 28
    s.path(f"M{xx - 3.5},{y + h / 2 - 1.5} L{xx},{y + h / 2 + 2} L{xx + 3.5},{y + h / 2 - 1.5}", stroke=LABEL, sw=1.5)


def glass(s, x0, y0, x1, y1, r=8, bloom=(0.55, 0.45, 0.65)):
    s.rect(x0, y0 + 2, x1 - x0, y1 - y0, r, fill="#000", op=SHADE)
    s.rect(x0, y0, x1 - x0, y1 - y0, r, fill=GL_EDGE)
    s.rect(x0 + 1.5, y0 + 1.5, x1 - x0 - 3, y1 - y0 - 3, r - 1.5, fill=GL)
    if THEME == "night":
        s.rect(x0 + 1.5, y0 + 1.5, x1 - x0 - 3, y1 - y0 - 3, r - 1.5,
               fill=s.rad([(0, CY, NIGHT_BLOOM), (0.6, CY, 0.03), (1, CY, 0)], cx=bloom[0], cy=bloom[1], r=bloom[2]))


def hue(kind):
    """The sources' colours, a darker set for Paper."""
    lit = dict(env="#efb04f", lfo="#b79bff", note="#8f97ff", mpe="#ff8fc0", ctl="#9fd35c")
    dark = dict(env="#8f5a00", lfo="#6a3fc4", note="#4a50c8", mpe="#b0286a", ctl="#4d7a12")
    return (dark if THEME == "paper" else lit)[kind]


# ------------------------------------------------------------------ the left column: which oscillator, where in its table
LX0, LX1, GX0, GX1, GY0, GY1 = 12, 216, 220, 1028, 36, 390
TABS = [("Vowels", "8 / 25", True, lambda: cycle(POS)), ("Harmonics", "17 / 32", True, harmonics_cycle),
        ("Basic", "1 / 4", False, saw_cycle)]


def thumb(s, x, y, w, h, c, col, op=1.0):
    n = len(c) - 1
    s.poly([(x + i / n * w, y + h / 2 - v * h / 2) for i, v in enumerate(c)], stroke=col, sw=1.6, op=op)


def tabs(s, st, chosen=0):
    """The three oscillators, each with its switch, its table, its frame and the cycle it plays;
    the chosen one is a tab open onto the glass."""
    for i, (name, fr, on, c) in enumerate(st["tabs"]):
        y = 42 + i * 46
        sel = i == chosen
        if sel:
            s.path(f"M{GX0 + 3},{y} L{LX0 + 14},{y} Q{LX0 + 6},{y} {LX0 + 6},{y + 8} L{LX0 + 6},{y + 34} "
                   f"Q{LX0 + 6},{y + 42} {LX0 + 14},{y + 42} L{GX0 + 3},{y + 42}", fill=GL, stroke=GL_EDGE, sw=1.5)
        else:
            s.rect(LX0 + 6, y, LX1 - LX0 - 12, 42, 8, fill=SEG, stroke=PLATE_EDGE, sw=0.9)
        ink, dim = (GL_INK, GL_DIM) if sel else (LABEL if on else DIM, DIM)
        s.rect(LX0 + 14, y + 14.5, 24, 13, 6.5, fill=(CY if sel else ACC) if on else SEG, stroke=GL_DIM if sel else RIM, sw=1)
        s.circle(LX0 + (31.5 if on else 20.5), y + 21, 4.6, fill=GL if on else RIM)
        s.text(LX0 + 45, y + 18, f"{i + 1}", 13, ink, MONO, 600)
        s.text(LX0 + 57, y + 18, name, 12, ink, SANS, 600)
        s.text(LX0 + 57, y + 33, fr if on else "off", 11, dim, SANS, 500)
        thumb(s, LX1 - 58, y + 9, 44, 24, c(), CY if sel else ACC if on else RIM)


def column(s, st):
    plate(s, LX0, 34, LX1 - LX0, 522)
    tabs(s, st)
    cx, cy, r = 114, 276, 58
    s.text(cx, 199, "Position", 13, LABEL, SANS, 600, "middle")
    pos, live, lfo = st["pos"], st["live"], st["lfo"]
    ring(s, cx, cy, r, pos, sw=6, mods=((max(pos - lfo, 0), min(pos + lfo, 1), hue("lfo")),) if lfo else (),
         live=live, tick=(0.70, 0.93))
    f = lambda v: round(v * (st["frames"] - 1)) + 1
    s.text(cx, cy + (6 if live is not None else 8), f"{f(pos)}/{st['frames']}", 22, INK, MONO, 500, "middle")
    if live is not None:
        s.text(cx, cy + 25, f"now {f(live)}", 12, SND, SANS, 600, "middle")
    if lfo:
        amount = f"±{lfo * 100:.0f} %"
        w = 13 + tw("LFO1", 11, COND, 600) + 5 + tw(amount, 11, SANS, 500) + 6
        tag(s, cx - w / 2, cy + 63, "LFO1", "lfo", amount)
    s.line(LX0 + 14, 364, LX1 - 14, 364, PLATE_EDGE, 1, op=0.8)
    for (px, py), a in zip(((66, 372), (162, 372), (66, 464), (162, 464)), st["cells"]):
        cell(s, px, py, *a)


# ------------------------------------------------------------------ the glass: the table, and the frame pulled out of it
TX, TW, DX, TY, DY, AMP = 246, 548, 8.6, 245, 6.0, 40
PX0, PX1, PYC, PA = 250, 998, 335, 34         # the pane in front: its span, its axis, its height


def place(k, u, v):
    """A point of the table: frame k (0…24), phase u, level v; the far frames a little narrower."""
    w = TW * (1 - 0.0045 * k)
    return TX + k * DX + u * w, TY - k * DY - v * AMP * (1 - 0.006 * k)


def frame_line(k):
    f = int(k)
    c = cycle(k / (FRAMES - 1), XS)
    return [place(k, XS[i], v) for i, v in enumerate(c)]


def table_bar(s, name, view, legend):
    x = GX0 + 14
    s.text(x, GY0 + 22, "TABLE", 11.5, GL_DIM, COND, 600, track=0.14)
    glass_menu(s, x + 48, GY0 + 8, 168, name)
    lx = 500
    for col, word in legend:
        s.line(lx, GY0 + 18, lx + 16, GY0 + 18, col, 3)
        s.text(lx + 22, GY0 + 22, word, 11.5, GL_INK, SANS, 500)
        lx += 40 + tw(word, 11.5, SANS, 500)
    cw = max(42, max(tw(w, 11.5, SANS, 600) for w in view) + 20)
    glass_pills(s, GX1 - 12 - cw * 2, GY0 + 8, view, 0, cw)


def pane(s, pts, cap, base=None):
    """The front pane: what sounds, in magenta. `pts` in 0…1 across and −1…1 up (or 0…1 from `base`)."""
    y0 = PYC + PA if base == "floor" else PYC
    k = 2 * PA * 0.74 if base == "floor" else PA
    s.rect(PX0 - 14, PYC - PA - 7, PX1 - PX0 + 28, 2 * PA + 14, 5, fill=mix(GL, MG, 0.07), stroke=MG, sw=1)
    s.line(PX0, y0, PX1, y0, mix(GL, MG, 0.30), 1)
    p = [(PX0 + x * (PX1 - PX0), y0 - v * k) for x, v in pts]
    data_open(s)
    s.poly(p + [(PX1, y0), (PX0, y0)], fill=MG, op=0.16, closed=True)
    s.poly(p, stroke=MG, sw=2.2)
    data_close(s)
    s.text(PX1 + 8, PYC - PA + 7, cap, 11.5, MG, SANS, 600, "end")


def table(s, warp=0.0):
    table_bar(s, "Vowels", ["3D", "2D"], ((CY, "set: frame 8"), (MG, "sounding now: frame 11")))
    ks, kl = 7, LIVE * (FRAMES - 1)
    data_open(s)
    for k in range(FRAMES - 1, -1, -1):
        p = frame_line(k)
        t = 1 - k / (FRAMES - 1)
        a, b = p[0], p[-1]
        s.poly(p + [(b[0], TY - k * DY + AMP * 0.98), (a[0], TY - k * DY + AMP * 0.98)], fill=GL, op=0.80, closed=True)
        s.poly(p, stroke=mix(mix(GL, CY, 0.46), CY, t * 0.36), sw=1.0 + 0.35 * t)
    for k, col, w, op in ((ks, CY, 2.6, 0.10), (kl, MG, 2.6, 0.20)):
        p = frame_line(k)
        axis = [place(k, 1, 0), place(k, 0, 0)]
        s.poly(p + axis, fill=col, op=op, closed=True)
        s.poly(p, stroke=col, sw=w)
    data_close(s)
    # pulled out to the front: guides from the frame's ends to the pane's
    for u, xx in ((0, PX0), (1, PX1)):
        a = place(kl, u, 0)
        s.line(a[0], a[1], xx, PYC - PA - 6, MG, 1, op=0.55, dash="2 4")
    s.rect(PX0 - 14, PYC - PA - 7, PX1 - PX0 + 28, 2 * PA + 14, 5, fill=mix(GL, MG, 0.07), stroke=MG, sw=1, op=1)
    s.line(PX0, PYC, PX1, PYC, mix(GL, MG, 0.30), 1)
    xs = XS
    raw = cycle(LIVE)
    after = raw if warp == 0 else cycle(LIVE, [bend_plus(x, warp) for x in xs])
    data_open(s)
    if warp:
        s.path("M" + " L".join(f"{PX0 + x * (PX1 - PX0):.1f},{PYC - v * PA:.1f}" for x, v in zip(xs, raw)), stroke=GL_DIM,
               sw=1.3, extra=' stroke-dasharray="4 3"')
    pts = [(PX0 + x * (PX1 - PX0), PYC - v * PA) for x, v in zip(xs, after)]
    s.poly(pts + [(PX1, PYC), (PX0, PYC)], fill=MG, op=0.16, closed=True)
    s.poly(pts, stroke=MG, sw=2.6)
    data_close(s)
    cap = "One cycle, after the warps" + ("" if not warp else f" · Bend + {warp * 100:.0f} %, dashed: before")
    s.text(PX1 + 8, PYC - PA + 7, cap, 11.5, MG, SANS, 600, "end")


def glass_menu(s, x, y, w, word):
    global LABEL, INK, SEG, PLATE_EDGE
    keep = LABEL, INK, SEG, PLATE_EDGE
    LABEL, INK, SEG, PLATE_EDGE = GL_INK, GL_INK, mix(GL, "#ffffff", 0.05), GL_EDGE
    menu(s, x, y, w, word)
    LABEL, INK, SEG, PLATE_EDGE = keep


def glass_pills(s, x, y, words, chosen, cw):
    global INK, DIM, SEG, SEG_ON, ACC, PLATE_EDGE
    keep = INK, DIM, SEG, SEG_ON, ACC, PLATE_EDGE
    INK, DIM, SEG, SEG_ON, ACC, PLATE_EDGE = GL_INK, GL_DIM, mix(GL, "#ffffff", 0.05), mix(GL, CY, 0.28), CY, GL_EDGE
    pills(s, x, y, words, chosen, cw)
    INK, DIM, SEG, SEG_ON, ACC, PLATE_EDGE = keep


# ------------------------------------------------------------------ the strip: filter, then amp envelope
SY0, SY1 = 398, 556


def filter_card(s, st, x0=220, x1=620):
    on, FC, FC_LIVE, RES = st["flt"]
    plate(s, x0, SY0, x1 - x0, SY1 - SY0)
    power(s, x0 + 10, SY0 + 7, on)
    s.text(x0 + 42, SY0 + 18, "FILTER 1", 11.5, LABEL, COND, 600, track=0.14)
    menu(s, x1 - 184, SY0 + 4, 176, "Low 12 dB")
    gx0, gx1, gy0, gy1 = x0 + 8, x1 - 8, SY0 + 28, SY0 + 74
    s.rect(gx0, gy0, gx1 - gx0, gy1 - gy0, 4, fill=GL, stroke=GL_EDGE, sw=1)
    xh = lambda hz: gx0 + math.log(hz / 20) / math.log(1000) * (gx1 - gx0)
    gb = gy1 - 14                                     # the hertz have their own line under the plot
    yd = lambda d: gy0 + 8 - max(d, -30) / 30 * (gb - gy0 - 8)
    line, live = (CY, MG) if on else (GL_DIM, GL_DIM)
    for hz, lab in ((100, "100"), (1000, "1k"), (10000, "10k")):
        s.line(xh(hz), gy0 + 1, xh(hz), gb, GL_GRID, 1)
        s.text(xh(hz), gy1 - 3.5, lab, 11, GL_DIM, MONO, 500, "middle")
    hs = [20 * 1000 ** (i / 200) for i in range(201)]
    data_open(s)
    curve = [(xh(h), yd(lp12_db(h, FC, RES))) for h in hs if lp12_db(h, FC, RES) > -30]
    s.poly(curve + [(curve[-1][0], gb), (gx0, gb)], fill=line, op=0.14 if on else 0.06, closed=True)
    if FC_LIVE:
        s.poly([(xh(h), yd(lp12_db(h, FC_LIVE, RES))) for h in hs if lp12_db(h, FC_LIVE, RES) > -30], stroke=live, sw=1.4)
    s.poly(curve, stroke=line, sw=2.2 if on else 1.4)
    data_close(s)
    s.circle(xh(FC), yd(lp12_db(FC, FC, RES)), 4.6, fill=line, stroke=GL, sw=1.2)
    vf = lambda hz: turn(hz, 16, 20000)
    env2 = st["env2"]
    hz, unit = (f"{FC / 1000:.2f}", "kHz")
    cells = (("Cutoff", vf(FC), hz, unit, vf(2000), ((vf(FC), min(vf(FC) + env2, 1), hue("env")),) if env2 else (),
              vf(FC_LIVE) if FC_LIVE else None),
             ("Resonance", RES, f"{RES * 100:.0f}", "%", 0.1, (), None), ("Drive", 0.0, "+0.0", "dB", 0.0, (), None),
             ("Key track", 0.5, "0", "%", 0.5, (), None), ("Mix", 1.0, "100", "%", 1.0, (), None))
    row(s, x0, x1, cells, first=122 if env2 else None)
    if env2:
        tag(s, x0 + 75, SY0 + 106, "ENV2", "env")
        s.text(x0 + 77, SY0 + 137, f"+{env2 * 100:.0f} %", 11, DIM, SANS, 500)


def row(s, x0, x1, cells, first=None):
    """Five rings; `first` widens the first cell, for the chip of the source that moves it."""
    w0 = first or (x1 - x0) / len(cells)
    step = (x1 - x0 - w0) / (len(cells) - 1)
    for i, (lab, v, val_, unit, d, mods, live) in enumerate(cells):
        cx = x0 + (0.5 * w0 if not first else 41) if i == 0 else x0 + w0 + (i - 0.5) * step
        s.text(cx, SY0 + 87, lab, 11.5, LABEL, SANS, 600, "middle")
        ring(s, cx, SY0 + 120, 20, v, d, mods=mods, live=live)
        val(s, cx, SY1 - 5, val_, unit, 12)


def secs(v):
    """A time as today's readouts write it: three figures, ms under a second."""
    return (f"{v:.2f}", "s") if v >= 1 else (f"{v * 1000:.0f}" if v >= 0.1 else f"{v * 1000:.2f}", "ms")


def env_card(s, st, x0=628, x1=1028):
    ENV_A, ENV_D, ENV_S, ENV_R = st["env"]
    plate(s, x0, SY0, x1 - x0, SY1 - SY0)
    head(s, x0 + 12, SY0 + 18, "Amp envelope")
    gx0, gx1, gy0, gy1 = x0 + 8, x1 - 8, SY0 + 28, SY0 + 74
    s.rect(gx0, gy0, gx1 - gx0, gy1 - gy0, 4, fill=GL, stroke=GL_EDGE, sw=1)
    hold = 0.25 * max(ENV_A + ENV_D, ENV_R * 0.5)
    span = ENV_A + ENV_D + hold + ENV_R
    s.text(x1 - 10, SY0 + 18, f"{span:.2f} s shown", 11, DIM, SANS, 500, "end")
    lane = 40                                         # the newest voice's level now has the left edge to itself
    xt = lambda t: gx0 + lane + 14 + t / span * (gx1 - gx0 - lane - 22)
    yl = lambda v: gy1 - 4 - v * (gy1 - gy0 - 11)
    pts = [(xt(0), yl(0)), (xt(ENV_A), yl(1))]
    pts += [(xt(ENV_A + ENV_D * i / 30), yl(1 - (1 - ENV_S) * seg(i / 30, -0.6))) for i in range(31)]
    t2 = ENV_A + ENV_D + hold
    pts += [(xt(t2 + ENV_R * i / 40), yl(ENV_S * (1 - seg(i / 40, -0.6)))) for i in range(41)]
    data_open(s)
    s.poly(pts, fill=CY, op=0.14, closed=True)
    s.poly(pts, stroke=CY, sw=2.2)
    data_close(s)
    for t, v, name in ((ENV_A, 1.0, "A"), (ENV_A + ENV_D, ENV_S, "D·S"), (span, 0.0, "R")):
        x, y = xt(t), yl(v)
        s.circle(x, y, 4.6, fill=CY, stroke=GL, sw=1.2)
        if name == "A" and x < gx0 + lane + 40:
            s.text(x - 6, y + 13, name, 11, GL_INK, SANS, 600, "end")
        elif name == "R":
            s.text(x + 3, y - 9, name, 11, GL_INK, SANS, 600, "end")
        elif v < 0.4:
            s.text(x, y - 9, name, 11, GL_INK, SANS, 600, "middle")
        else:
            s.text(x + (8 if name == "A" else 0), y + (17 if name == "A" else 18), name, 11, GL_INK, SANS, 600,
                   "start" if name == "A" else "middle")
    s.line(gx0 + lane, gy0 + 1, gx0 + lane, gy1 - 1, GL_GRID, 1)
    ym = yl(st["env_v"])
    s.line(gx0 + 1, ym, gx0 + lane, ym, MG, 2.4, cap="butt")
    s.text(gx0 + lane / 2, ym + 13 if ym < (gy0 + gy1) / 2 else ym - 5, f"{st['env_v'] * 100:.0f} %", 11, MG, SANS, 600, "middle")
    row(s, x0, x1, (("Attack", turn(ENV_A, 0.0005, 20), *secs(ENV_A), turn(0.002, 0.0005, 20), (), None), ("Decay", turn(ENV_D, 0.001, 30), *secs(ENV_D), turn(0.6, 0.001, 30), (), None),
                    ("Sustain", ENV_S, f"{ENV_S * 100:.0f}", "%", 1.0, (), None), ("Release", turn(ENV_R, 0.001, 30), *secs(ENV_R), turn(0.12, 0.001, 30), (), None),
                    ("Velocity", 0.5, "50", "%", 0.5, (), None)))


# ------------------------------------------------------------------ the frame's bands and the keyboard
SOURCES = ([(f"ENV{i}", "env") for i in range(1, 5)] + [(f"LFO{i}", "lfo") for i in range(1, 9)]
           + [("VEL", "note"), ("RELVEL", "note"), ("KEY", "note"), ("RND", "note"), ("BEND", "mpe"), ("PRESS", "mpe"),
              ("SLIDE", "mpe"), ("MW", "ctl"), ("AT", "ctl"), ("PB", "ctl"), ("EXPR", "ctl"), ("SUS", "ctl")])


def more(s, x, y):
    """The band's own menu (•••), kept from today."""
    for i in range(3):
        s.rect(x + i * 6.5, y - 1.7, 3.6, 3.6, 1.8, fill=DIM)


def bands(s, names=("Vowel", "Air"), routed={"ENV2": 1, "LFO1": 1}, y=562, h=48):
    split = 266 if len(names[0]) < 7 else 330
    plate(s, 12, y, split - 18, h)
    head(s, 22, y + 21, "Macros")
    more(s, 22 + 9, y + 33)
    for i, name in enumerate(names):
        x = 110 + i * (split - 90) // 2
        s.circle(x, y + h / 2, 20, fill=BODY, stroke=RIM, sw=1.3)
        s.circle(x, y + h / 2, 18.8, fill=BODY)
        s.circle(x, y + h / 2, 17.6, fill=mix(BODY, "#ffffff", 0.04))
        a = ang(0.0)
        s.line(*pt(x, y + h / 2, 9, a), *pt(x, y + h / 2, 17, a), TICK, 2.2)
        s.text(x + 25, y + h / 2 - 3, name, 11.5, LABEL, SANS, 600)
        s.text(x + 25, y + h / 2 + 13, "0 %", 12, INK, MONO, 500)
    plate(s, split, y, W - 12 - split, h)
    head(s, split + 10, y + 21, "Modulation")
    more(s, split + 10 + 9, y + 33)
    cx = split + 112
    cw = (W - 16 - cx) / 12
    for i, (name, kind) in enumerate(SOURCES):
        x, yy = cx + (i % 12) * cw, y + 2.8 + (i // 12) * 22
        s.rect(x, yy, cw - 4, 20.4, 4, fill=CHIP, stroke=PLATE_EDGE, sw=0.8)
        s.rect(x + 3, yy + 4, 2.6, 12.4, 1.3, fill=hue(kind))
        s.text(x + 8, yy + 14.3, name, 11, INK, COND, 600)
        if name in routed:
            s.text(x + cw - 6, yy + 14.3, str(routed[name]), 11, ACC, MONO, 600, "end")


def keyboard(s, y=616, h=37, lit=(48, 55, 60, 64), lo=36, n_white=36, x0=12, x1=1028):
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(CASE, "#000000", 0.35 if THEME != "paper" else 0.12))
    ky, kh = y + 3, h - 6
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        x = x0 + 4 + i * wk
        oc, d = divmod(i, 7)
        k = lo + oc * 12 + whites[d]
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
               if k not in lit else s.lin([(0, mix(LIT, "#ffffff", 0.35)), (1, LIT)]))
    for i in range(n_white - 1):
        oc, d = divmod(i, 7)
        if d in (2, 6):
            continue
        s.rect(x0 + 4 + (i + 1) * wk - wk * 0.3, ky, wk * 0.6, kh * 0.6, 1.5, fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.18)), (1, KEY_B)]))
    for i in range(0, n_white, 7):
        k = lo + i // 7 * 12
        s.text(x0 + 8 + i * wk, ky + kh - 3, f"C{k // 12 - 1}", 11, "#07222a" if k in lit else "#474f6c", SANS, 500)


# ------------------------------------------------------------------ the state per engine, and the other two pictures
PARTES = dict(count=24, stretch=0.035, tilt=-1.0, pos=0.8)          # unda.preset.stretched_bells
GRANA = dict(density=25.0, glen=0.12, spray=0.04, pos=0.3, lfo=0.3, rate=0.1)  # unda.preset.grain_cloud
M64 = (1 << 64) - 1


def state(engine=0, warp=0.0):
    """What the column, the strip and the bands show: the wavetable, Partes or Grana on oscillator 1."""
    lv = 48 / 54
    off = [("Basic", "1 / 4", False, saw_cycle)]
    if engine == 1:
        return dict(tabs=[("Harmonics", "Partes · 24", True, partes_cycle)] + off * 2, pos=0.8, live=None, lfo=0,
                    frames=32, flt=(False, 2000.0, None, 0.1), env2=0, env=(0.001, 2.5, 0.0, 2.0), env_t=0.9,
                    env_v=1 - seg((0.9 - 0.001) / 2.5, -0.6), macros=("Inharmonic", "Dark"), routed={},
                    cells=[("Tilt", 11 / 24, "−1", "dB/oct", 0.5), ("Odd / even", 0.5, "All", "", 0.5),
                           ("Stretch", 0.675, "+3.5", "%", 0.5), ("Level", 1.0, "+6.0", "dB", lv)])
    if engine == 2:
        live = GRANA["pos"] + GRANA["lfo"] * math.sin(2 * math.pi * GRANA["rate"] * 3.0)
        return dict(tabs=[("Vowels", "Grana · 25", True, lambda: cycle(0.3))] + off * 2, pos=0.3, live=live, lfo=0.3,
                    frames=25, flt=(True, 5000.0, None, 0.1), env2=0, env=(1.0, 0.6, 0.9, 2.5), env_t=1.9,
                    env_v=0.9, macros=("Scatter", "Thickness"), routed={"LFO1": 1},
                    cells=[("Density", turn(25, 1, 200), "25.0", "Hz", turn(30, 1, 200)), ("Length", turn(0.12, 0.005, 0.5), "120", "ms", turn(0.08, 0.005, 0.5)),
                           ("Spray", 0.08, "40.0", "ms", 0.04), ("Level", lv, "+0.0", "dB", lv)])
    return dict(tabs=TABS, pos=POS, live=LIVE, lfo=0.25, frames=FRAMES, flt=(True, FC, FC_LIVE, RES), env2=0.15,
                env=(ENV_A, ENV_D, ENV_S, ENV_R), env_t=ENV_A * 0.86, env_v=0.86, macros=("Vowel", "Air"),
                routed={"ENV2": 1, "LFO1": 1},
                cells=[("Warp 1", warp, f"{warp * 100:.0f}", "%", 0.0), ("Warp 2", 0.0, "0", "%", 0.0),
                       ("Detune", 0.18, "+18", "ct", 0.2), ("Level", lv, "+0.0", "dB", lv)])


def partes_partials():
    """wavetable_engines::draw_partes: (ratio, level) of each partial — the frame's, tilted, where stretch puts it."""
    return [(k ** (1 + PARTES["stretch"]), 10 ** (PARTES["tilt"] * math.log2(k) / 20) / math.sqrt(k))
            for k in range(1, PARTES["count"] + 1)]


def partes_cycle(t0=0.0, periods=1.0, n=N):
    ps = partes_partials()
    return norm([sum(a * math.sin(2 * math.pi * r * (t0 + periods * i / n)) for r, a in ps) for i in range(n + 1)])


def partes(s):
    """The partials where they sound, on an axis of octaves, each with the whole harmonic it left behind; in
    front, the first four periods: they no longer repeat."""
    table_bar(s, "Harmonics", ["Partials", "Table"], ((CY, "the 24 partials"), (GL_DIM, "where a harmonic would be")))
    x0, x1, y0, y1 = 280, 1000, GY0 + 44, 264
    ps = partes_partials()
    top = ps[-1][0]
    xr = lambda r_: x0 + math.log(r_) / math.log(top) * (x1 - x0)
    yd = lambda d: y0 - max(d, -60) / 60 * (y1 - y0)
    for d in (0, -30, -60):
        s.line(x0 - 10, yd(d), x1 + 6, yd(d), GL_GRID, 1)
        s.text(x0 - 16, yd(d) + 4, "0 dB" if d == 0 else f"−{-d}", 11, GL_DIM, SANS, 500, "end")
    data_open(s)
    for k, (ra, a) in enumerate(ps, 1):
        y = yd(20 * math.log10(a))
        s.line(xr(k), y1, xr(k), y1 - 12, GL_DIM, 1.2)
        if k > 1:
            s.line(xr(k), y1 - 12, xr(ra), y1 - 22, GL_DIM, 0.8, op=0.6)
        s.line(xr(ra), y, xr(ra), y1 - 22 if k > 1 else y1, CY, 3.0, cap="butt")
        s.circle(xr(ra), y, 4, fill=CY)
    data_close(s)
    for k in (1, 2, 3, 4, 6, 8, 12, 16, 24):
        s.text(xr(k), y1 + 14, f"{k}", 11, GL_DIM, MONO, 500, "middle")
    c = partes_cycle(periods=4.0, n=960)
    pane(s, [(i / 960, v) for i, v in enumerate(c)], "The first four periods: stretched, no two alike")


def _mix(x):
    x = (x + 0x9E3779B97F4A7C15) & M64
    x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & M64
    x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & M64
    return x ^ (x >> 31)


def _unit(*parts):
    h = 0x5EED
    for q in parts:
        h = _mix(h ^ q)
    return (h >> 40) / (1 << 24)


def grains(seconds=3.0, seed=1):
    """unda_grana's scheduler: (start s, frame 0…24) of every grain — its own hash, jitter and spray."""
    t, n, out = 0.0, 0, []
    while t < seconds:
        pos = GRANA["pos"] + GRANA["lfo"] * math.sin(2 * math.pi * GRANA["rate"] * t)
        f = (pos + GRANA["spray"] * 10 * (2 * _unit(seed, 0x6A, n, 4) - 1)) * 24
        out.append((t, round(min(max(f, 0), 24))))
        n += 1
        t += (0.75 + 0.5 * _unit(seed, 0x7B, n)) / GRANA["density"]
    return out


def grana(s):
    """The cloud: time across, the table's frames up; each grain as long as it sounds and shaped by its window
    (Hann), falling within the spray's reach of the position; in front, how much they add up to."""
    table_bar(s, "Vowels", ["Grains", "Table"], ((CY, "set: frame 8, and the spray's reach"), (MG, "the grains")))
    x0, x1, y0, y1 = 296, 1000, GY0 + 46, 262
    span = 3.0
    xt = lambda t: x0 + t / span * (x1 - x0)
    yf = lambda f: y1 - f / 24 * (y1 - y0)
    for f in (0, 7, 14, 24):
        s.line(x0, yf(f), x1, yf(f), GL_GRID, 1)
        s.text(x0 - 8, yf(f) + 4, f"frame {f + 1}" if f == 24 else str(f + 1), 11, GL_DIM, SANS, 500, "end")
    for sec in (0, 1, 2, 3):
        s.line(xt(sec), y0, xt(sec), y1, GL_GRID, 1)
        s.text(xt(sec), y1 + 15, f"{sec} s", 11, GL_DIM, MONO, 500, "middle")
    path = [(t * span / 80, GRANA["pos"] + GRANA["lfo"] * math.sin(2 * math.pi * GRANA["rate"] * t * span / 80)) for t in range(81)]
    reach = GRANA["spray"] * 10
    clampf = lambda p: min(max(p, 0), 1) * 24
    data_open(s)
    s.poly([(xt(t), yf(clampf(p + reach))) for t, p in path] + [(xt(t), yf(clampf(p - reach))) for t, p in path[::-1]],
           fill=CY, op=0.12, closed=True)
    s.line(x0, yf(7.2), x1, yf(7.2), CY, 1.8)
    for t, f in grains(span):
        w = GRANA["glen"]
        up = [(xt(min(t + w * i / 14, span)), yf(f) - 5.5 * (0.5 - 0.5 * math.cos(2 * math.pi * i / 14))) for i in range(15)]
        dn = [(x, 2 * yf(f) - y) for x, y in up[::-1]]
        s.poly(up + dn, fill=MG, op=0.80, closed=True)
    data_close(s)
    s.text(xt(0) + 6, y0 + 10, "LFO1 carries the position up", 11, GL_DIM, SANS, 500)
    gs, pts = grains(span), []
    for i in range(481):
        t = i / 480 * span
        pts.append(sum(0.5 - 0.5 * math.cos(2 * math.pi * (t - g) / GRANA["glen"]) for g, _ in gs if 0 <= t - g <= GRANA["glen"]))
    pk = max(pts)
    pane(s, [(i / 480, v / pk) for i, v in enumerate(pts)], "How much the grains add up to: three at once on average", base="floor")


# ------------------------------------------------------------------ A
def option_a(theme="slate", warp=0.0, engine=0):
    """`warp` > 0 draws Bend + on Warp 1: the EXTRA board, to show the cycle bend."""
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    plate(s, LX0, 34, LX1 - LX0, 522)
    glass(s, GX0, GY0 - 2, GX1, GY1)
    st = state(engine, warp)
    column(s, st)
    if engine == 0:
        table(s, warp)
    else:
        (partes if engine == 1 else grana)(s)
    filter_card(s, st)
    env_card(s, st)
    bands(s, st["macros"], st["routed"])
    keyboard(s)
    return s


# ------------------------------------------------------------------ B
def option_b():
    """«Tira de cuadros»: one cycle flat over the window with the 25 frames as thumbnails under it,
    every control in one row of rings."""
    use("slate")
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    glass(s, 12, 36, 1028, 420)
    glass_pills(s, 28, 46, ["1", "2", "3"], 0, 34)
    glass_menu(s, 142, 46, 190, "Vowels")
    s.text(1014, 60, "frame 8, sounding 11", 11.5, GL_INK, SANS, 500, "end")
    s.line(30, 210, 1010, 210, GL_GRID, 1)
    data_open(s)
    for pos, col, w in ((POS, CY, 2.4), (LIVE, MG, 2.4)):
        s.poly([(30 + x * 980, 210 - v * 118) for x, v in zip(XS, cycle(pos))], stroke=col, sw=w)
    data_close(s)
    for k in range(FRAMES):
        x = 24 + k * 39.8
        on = k == 7
        s.rect(x, 352, 36, 36, 4, fill=mix(GL, CY, 0.22 if on else 0.05), stroke=CY if on else MG if k == 10 else GL_EDGE,
               sw=1.6 if on or k == 10 else 0.8)
        data_open(s)
        thumb(s, x + 4, 358, 28, 24, cycle(k / 24)[::4], CY if on else MG if k == 10 else mix(GL, CY, 0.6))
        data_close(s)
        if k in (0, 7, 10, 24):
            s.text(x + 18, 404, str(k + 1), 11, GL_DIM, MONO, 500, "middle")
    plate(s, 12, 428, 1016, 128)
    cells = (("Position", POS, "8/25", ""), ("Warp 1", 0, "0", "%"), ("Warp 2", 0, "0", "%"), ("Detune", 0.18, "+18", "ct"),
             ("Level", 48 / 54, "+0.0", "dB"), ("Cutoff", 0.743, "3.20", "kHz"), ("Reson.", 0.2, "20", "%"),
             ("Drive", 0, "+0.0", "dB"), ("Track", 0.5, "0", "%"), ("Mix", 1, "100", "%"), ("Attack", turn(ENV_A, 0.0005, 20), "600", "ms"),
             ("Decay", 0.670, "1.00", "s"), ("Sustain", 0.8, "80", "%"), ("Release", 0.727, "1.80", "s"), ("Velocity", 0.5, "50", "%"))
    head(s, 24, 446, "Oscillator 1")
    head(s, 362, 446, "Filter 1")
    head(s, 700, 446, "Amp envelope")
    for i, (lab, v, vv, u) in enumerate(cells):
        cell(s, 46 + i * 67.6, 458, lab, v, vv, u, r=17)
    bands(s)
    keyboard(s)
    return s


def pairs():
    """Every ink on its ground in the current theme, for contrast5.py."""
    bloom = mix(GL, CY, NIGHT_BLOOM)
    pane = mix(GL, MG, 0.07)
    return [
        ("label on plate", LABEL, PLATE, "text"), ("dim on plate", DIM, PLATE, "text"), ("value on plate", INK, PLATE, "text"),
        ("Position's value on its disc", INK, BODY, "text"), ("«now 11» on the disc", SND, BODY, "text"),
        ("tab words", LABEL, SEG, "text"), ("tab dim words", DIM, SEG, "text"), ("chosen pill's word", INK, SEG_ON, "text"),
        ("source word", INK, CHIP, "text"), ("C label on a white key", "#474f6c", KEY_W, "text"),
        ("C label on a lit key", "#07222a", LIT, "text"),
        ("value arc on plate", ACC, PLATE, "ui"), ("value arc on its track", ACC, TRACK, "decor"),
        ("disc's edge on plate", RIM, PLATE, "ui"), ("default's notch on plate", LABEL, PLATE, "ui"),
        ("handle's name on the fill", GL_INK, mix(GL, CY, 0.14), "text"), ("tick on the disc", TICK, BODY, "ui"),
        ("magenta dot on the disc's edge", SND, PLATE, "ui"), ("thumbnail on its tab", ACC, SEG, "ui"),
        ("thumbnail of an oscillator off", RIM, SEG, "ui"), ("pill's edge", ACC, SEG, "ui"), ("how many routes", ACC, CHIP, "text"),
        ] + [(f"{k} colour on {g}", hue(k), c, "ui") for k in ("env", "lfo", "note", "mpe", "ctl")
             for g, c in (("its chip", CHIP), ("the plate", PLATE))] + [
        ("glass words", GL_INK, GL, "text"), ("glass dim words", GL_DIM, GL, "text"),
        ("the frame set on glass", CY, GL, "ui"), ("the frame sounding on glass", MG, GL, "ui"),
        ("the farthest frame on glass", mix(GL, CY, 0.46), GL, "ui"), ("words in the pane", MG, pane, "text"),
        ("glass pill's word", GL_INK, mix(GL, CY, 0.28), "text"), ("the ghost before the warps", GL_DIM, pane, "ui"),
        ("grid on glass", GL_GRID, GL, "decor"), ("plate edge", PLATE_EDGE, CASE, "decor"), ("track", TRACK, PLATE, "decor"),
    ] + ([("glass dim words at the bloom", GL_DIM, bloom, "text"), ("frame set at the bloom", CY, bloom, "ui"),
          ("the farthest frame at the bloom", mix(GL, CY, 0.46), bloom, "decor")] if THEME == "night" else [])


TEXT = dict(
    hoy_es="La tabla en 3D ya es lo mejor de la ventana, pero es solo un fondo: el cuadro que suena se pierde entre los "
           "demás, las deformaciones no se ven, los osciladores 2 y 3 se esconden tras un número y quince perillas "
           "se reparten en tres tarjetas del mismo peso.",
    piel_es="Se conserva: cristal índigo profundo, la tabla en cian sobre fósforo, magenta como segunda voz, anillos de "
            "valor, píldoras, la franja bajo la cabecera, mayúsculas espaciadas y ningún adorno.",
    A_es="Una sola regla de color: cian es lo que ajustas, magenta lo que suena ahora. A la izquierda, los tres "
         "osciladores como pestañas, cada uno con su interruptor, su tabla y su ciclo en pequeño; debajo Posición, un "
         "anillo grande con el cuadro escrito dentro, y Deformación 1 y 2, Desafinación y Nivel. La pestaña elegida se abre al "
         "cristal: los 25 cuadros en perspectiva y, sacado al frente y en grande, el que suena, después de sus "
         "deformaciones (con una puesta, el ciclo de antes queda en línea de trazos). Debajo, filtro y envolvente en una franja, con la "
         "curva y el punto del instante en magenta. Lo que mueve un control se dice a su lado con la misma ficha de la fila de "
         "Modulación (LFO1 ±25 %, ENV2 +15 %) y un solo arco de su color. Con el motor Partes el cristal enseña cada parcial "
         "donde suena y el armónico del que se apartó, y las perillas pasan a Inclinación, Impares / pares, Estiramiento y "
         "Nivel; con Grana, la nube de granos en el tiempo y Densidad, Longitud, Dispersión y Nivel. Nada más cambia de sitio.",
    B_es="«Tira de cuadros»: un ciclo plano a toda la ventana, los 25 cuadros en miniatura debajo y quince anillos iguales "
         "en una fila.",
    why_es="A enseña a la vez la tabla entera, dónde estás en ella y la onda exacta que sale, y deja ver los tres "
           "osciladores sin abrir nada; B dibuja mejor un ciclo suelto, pero la tabla deja de ser un paisaje, no hay "
           "protagonista y los otros osciladores vuelven a ser números.",
    fault_en="the 3-D table is the window's best thing but only a backdrop: the frame that sounds is lost among the rest, "
             "the warps are not seen, oscillators 2 and 3 hide behind a digit, fifteen knobs share three equal cards",
    A_en="«Pull the frame out»: cyan is what you set, magenta what sounds now. A column with the three oscillators as tabs "
         "(switch, table, their cycle drawn small), Position as one big ring with its frame inside, then Warp 1, Warp 2, "
         "Detune, Level; the tab opens onto the glass — the 25 frames in perspective and, pulled to the front, the cycle "
         "that sounds after its warps (dashed: before) — over one strip of filter and amp envelope. What moves a "
         "control is named beside it by its own chip from the Modulation row, with one arc in that colour. With Partes the "
         "glass shows each partial where it sounds and the harmonic it left (Tilt, Odd / even, Stretch, Level); with Grana, "
         "the cloud of grains over time (Density, Length, Spray, Level); nothing else moves",
    B_en="«Frame strip»: one flat cycle over the window, the 25 frames as thumbnails under it, fifteen equal rings in a row",
    why_en="A shows the whole table, where you are in it and the exact wave that leaves it, with all three oscillators in "
           "sight; B draws one cycle larger but loses the landscape, the hero and the other oscillators",
)

EXTRA = [("unda-A-warp.png", "La misma cara con Deformación 1 en Curvar + al 45 %: el ciclo del frente se dobla y el de antes "
                             "queda en línea de trazos"),
         ("unda-A-partes.png", "El motor Partes: cada parcial donde suena, y abajo el armónico del que se apartó"),
         ("unda-A-grana.png", "El motor Grana: la nube de granos en el tiempo, dentro del alcance de la dispersión")]


PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 5), score=8.8,
         changed=["First board: the left column (oscillator tabs, Position, four rings) opening onto the glass; 25 frames "
                  "computed from unda_factory::vocal, the sounding one pulled to the front; filter from magnitude_db, "
                  "envelope from the DSP's curve"],
         still=["Position's outer arc touched its label", "Cutoff's value arc ran from the top of the range, under its "
                "modulation arcs", "the table flat and its lines angular", "the first tab drew the sounding frame beside "
                "the words of the set one"]),
    dict(n=2, lenses=(5, 5, 5, 4, 5), score=9.6,
         changed=["Position 10 px down; Cutoff's arc from the bottom", "waves 33 → 40 px tall, every point drawn; the "
                  "farthest frame 2.6 → over 3:1", "the macros' reach in its own pale colour (it shared the LFOs' purple)",
                  "the count of routes back on its source instead of a dot", "a board with Bend + at 45 % to show the "
                  "cycle bend against its dashed original"],
         still=["source chips 18.5 px tall, less than today's", "«Serie armónica» met the tab's drawing and «Escalera, bajo "
                "24 dB» the menu's arrow"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["chips 20.4 px; the tab's drawing 44 px and the filter's menu 176 px, so the Spanish fits (Deform. 1, "
                  "Desaf. in the locale's short forms)",
                  "the Macros and Modulation menus (•••), dropped by mistake, are back under their titles",
                  "own review: inventory against views/inst/wavetable*.rs complete (3 oscillators, table menu, 3D / 2D, "
                  "position, two warps, detune, level, the filter's switch, type and five knobs, the envelope's five, two "
                  "macros, 24 sources, keyboard); measure2: covered 0, smallest text 11, 17 knobs 37–117 px; every pair "
                  "of ink and ground passes in three themes"],
         still=["the 200 × 200 px over the filter and the sources stays the densest (51 items): it is the real count of 24 "
                "sources, kept as today"]),
    dict(n=4, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["the coordinator's review, 2026-12-21: the 10 withdrawn"],
         still=["Position's and Cutoff's outer arcs do not say what they are", "sixteen rings at 37 px",
                "Partes and Grana re-lay the glass and were only described"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["each modulated ring keeps one outer arc, in its source's colour, with that source's own chip beside it "
                  "and its depth: LFO1 ±25 % under Position, ENV2 +15 % by Cutoff", "a macro's reach is drawn only while "
                  "the macro is off zero or under the pointer (both stand at 0 % here), so no unexplained arc is left",
                  "rings 37 → 41 px, macros too", "Partes drawn (stretched_bells): 24 partials at k^1.035 against the "
                  "whole harmonics, and four periods that do not repeat", "Grana drawn (grain_cloud): the engine's own "
                  "scheduler — hash, jitter, spray — over three seconds, and what the grains add up to",
                  "the filter's hertz on their own line (a low cutoff ran through «10k»); a filter switched off drawn "
                  "grey", "every ring at its parameter's real turn (Cutoff 0.743, Attack 0.669, Release 0.727, Level 0.889)"],
         still=["value arcs began at the minimum, not the default"]),
    dict(n=6, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["the coordinator's review against today's 200 % shots, 2026-12-21"],
         still=["value arcs from the minimum and no default notches (today: Detune, Resonance, Decay, Sustain)",
                "the envelope lost its A, D·S and R and the mark at its left edge",
                "the Partes and Grana pictures in Play are a change from today: the owner decides"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every ring's arc from its default, the default's notch where it is not an end, on all three engines "
                  "(Detune 20 ct, Cutoff 2 kHz, Resonance 10 %, Attack 2 ms, Decay 600 ms, Sustain 100 %, Release "
                  "120 ms, Density 30 Hz, Length 80 ms, Spray 20 ms)",
                  "the envelope names its corners A, D·S and R again; the mark at its left edge is today's: the newest "
                  "voice's envelope level now (tel::ENV), in magenta, with its value, in a lane of its own — it "
                  "replaces the dot I had put on the curve, which guessed at a time the telemetry does not give",
                  "compared once more with today: what still differs is listed in the coordinator's reply"],
         still=["PREGUNTA: today Play always shows the table, whatever the engine; the Partes and Grana pictures live in "
                "Edit. I recommend Play shows the engine's own picture — the partials where they sound, the grains over "
                "time — with the 3D / 2D switch becoming «Partials | Table» or «Grains | Table» to get the table back. "
                "Approve that, or keep the table in Play?"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", warp=0.45), UNIT, "A-warp")
    save(option_a("slate", engine=1), UNIT, "A-partes")
    save(option_a("slate", engine=2), UNIT, "A-grana")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (220, 34, 1028, 392), "Slate: la tabla y el cuadro que suena"),
                     ("slate", (12, 34, 216, 556), "Slate: osciladores y Posición"),
                     ("paper", (220, 396, 1028, 556), "Paper: filtro y envolvente"),
                     ("night", (12, 396, 620, 654), "Night: filtro, macros y teclado")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
