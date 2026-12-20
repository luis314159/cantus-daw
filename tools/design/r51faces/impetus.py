"""Impetus (transient shaper) — round 51 face mock-ups. Its skin kept: olive vinyl amp
covering (Material::Tolex), a glass display, chicken-head knobs over printed scales
(KnobShape::ChickenHead), lamp buttons, a badge; accent lime, sustain violet.

A «Dos perillas» (approved 19/12, polished): the two things a transient shaper does — Attack
    and Sustain — as two big chicken heads either side, one hit under glass above them;
    between them two cards, Timing and Band; Output beside its meter at the top right.
B «Golpe»: the hit is the control — drag the attack on the peak and the sustain on the
    tail — over a row of medium knobs (first pass only).

Three looks: Slate, Paper (a light olive covering, dark printed scales; the glass stays a
dark display in every theme) and Night.
"""
import math
import random

from common import OUT, WORK, frame, today, sheet, detail, details_sheet, grid_sheet, polish_rows
from svgkit import (SANS, MONO, COND, mix, arc, ang, pt, well, segmented, card, led, A0, A1)

UNIT = "impetus"
THEME = "slate"
# The glass is a display: dark, with its own inks, in every theme.
GLASS_T, GLASS_B = "#141815", "#0c0f0d"
GRID = "#25302a"
ACC_D = "#b9f04d"
SUS_D = "#d9a3ff"
G_DIM = "#a8ad9e"
G_LABEL = "#dfe3d6"
G_INK = "#f1f4ea"
THEMES = {
    "slate": dict(TOLEX="#2a2c26", SPECK="#474a3f", CARD="#34362f", EDGE="#0b0c0a", ACC="#b9f04d",
                  SUS="#d9a3ff", ACC_T="#b9f04d", SUS_T="#d9a3ff", INK="#f1f4ea", LABEL="#dfe3d6",
                  DIM="#a8ad9e", SCALE="#e9ecdf", SCALE_DIM="#8d9284", WELL="#0b0c0a", WELL_EDGE="#000000",
                  BTN=("#3f4239", "#24261f"), DROP="#20221d", RULE=("#ffffff", 0.07), SHADE=0.35),
    "paper": dict(TOLEX="#cfcdb8", SPECK="#a9a68c", CARD="#e3e2d3", EDGE="#8c8a76", ACC="#4d7a00",
                  SUS="#7d45b8", ACC_T="#3d6400", SUS_T="#6a32a3", INK="#1c1e17", LABEL="#33362c",
                  DIM="#585c4f", SCALE="#2b2d26", SCALE_DIM="#6f7366", WELL="#f8f8f0", WELL_EDGE="#86846f",
                  BTN=("#f4f4ea", "#d4d3c1"), DROP="#f4f4ea", RULE=("#000000", 0.14), SHADE=0.12),
    "night": dict(TOLEX="#1b1c18", SPECK="#33352d", CARD="#24261f", EDGE="#000000", ACC="#b9f04d",
                  SUS="#d9a3ff", ACC_T="#b9f04d", SUS_T="#d9a3ff", INK="#eef1e7", LABEL="#d6dacd",
                  DIM="#a0a596", SCALE="#e2e5d8", SCALE_DIM="#868b7d", WELL="#070806", WELL_EDGE="#000000",
                  BTN=("#34362f", "#1c1e18"), DROP="#171914", RULE=("#ffffff", 0.06), SHADE=0.5),
}


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def chicken(s, cx, cy, r, v, scale=None, ticks=21, ink=None, fs=10, bipolar=True):
    """A chicken head (KnobShape::ChickenHead): a black bakelite pointer with a white line,
    over a printed scale with its own numbers in the parameter's units."""
    ink = ink or SCALE
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        big = i % 5 == 0
        x0, y0 = pt(cx, cy, r + 4, a)
        x1, y1 = pt(cx, cy, r + (12 if big else 8), a)
        s.line(x0, y0, x1, y1, ink, 1.5 if big else 1, op=1 if big else 0.6)
    if scale:
        for k, lab in enumerate(scale):
            a = ang(k / (len(scale) - 1))
            tx, ty = pt(cx, cy, r + 24, a)
            s.text(tx, ty + fs * 0.36, lab, fs, ink, MONO, 500, "middle")
    if bipolar:
        d = 0.5
        if abs(v - d) > 1e-3:
            s.path(arc(cx, cy, r + 1.5, ang(min(v, d)), ang(max(v, d))), stroke=ACC if v > d else SUS, sw=3,
                   extra=' stroke-linecap="round"')
    # skirt
    s.circle(cx, cy, r * 0.62, fill="#000", op=0.6, filt=s.shadow(3, 3, 0.6))
    s.circle(cx, cy, r * 0.62, fill=s.lin([(0, "#d6d9cf"), (0.55, "#a3a79a"), (1, "#6c7064")]))
    s.circle(cx, cy, r * 0.62, fill="none", stroke="#000", sw=0.8, op=0.6)
    s.circle(cx, cy, r * 0.50, fill="none", stroke="#ffffff", sw=0.6, op=0.35)
    a = ang(v)
    # the head: a round back joined by tangents to a blunt nose (a teardrop)
    L, b, off = r * 1.0, r * 0.40, r * 0.16
    C = pt(cx, cy, off, a + math.pi)
    dist = L + off
    phi = math.acos(b / dist)
    t1 = pt(C[0], C[1], b, a + phi)
    t2 = pt(C[0], C[1], b, a - phi)
    nose = pt(cx, cy, L, a)
    n1 = pt(nose[0], nose[1], 3.2, a + math.pi / 2)
    n2 = pt(nose[0], nose[1], 3.2, a - math.pi / 2)
    back = [pt(C[0], C[1], b, a + phi + (2 * math.pi - 2 * phi) * k / 24) for k in range(25)]
    d = (f"M{n2[0]:.2f},{n2[1]:.2f} Q{nose[0] + 3 * math.cos(a):.2f},{nose[1] + 3 * math.sin(a):.2f} "
         f"{n1[0]:.2f},{n1[1]:.2f} " + " ".join(f"L{x:.2f},{y:.2f}" for x, y in back) + " Z")
    s.path(d, fill="#000", op=0.55, filt=s.shadow(3, 2.5, 0.6))
    s.path(d, fill=s.lin([(0, "#55574f"), (0.45, "#1d1e1b"), (1, "#0a0a09")]), stroke="#000", sw=0.8)
    s.circle(C[0], C[1], b * 0.55, fill=s.rad([(0, "#ffffff", 0.10), (1, "#ffffff", 0.0)]))
    hi0 = pt(cx, cy, r * 0.02, a)
    s.line(hi0[0], hi0[1], nose[0] - 6 * math.cos(a), nose[1] - 6 * math.sin(a), "#f4f5ef", max(1.8, r * 0.05))


def glass(s, x, y, w, h):
    s.rect(x - 1, y - 1, w + 2, h + 2, 5, fill="#050605")
    s.rect(x, y, w, h, 4, fill=s.lin([(0, GLASS_T), (1, GLASS_B)]))
    s.path(f"M{x + 4},{y + 4} L{x + w * 0.45},{y + 4} L{x + w * 0.30},{y + h - 4} L{x + 4},{y + h - 4} Z",
           fill="#ffffff", op=0.025)


def hit(s, x, y, w, h, handles=False):
    """One hit, in and out: the attack lifted (lime), the tail let down (violet)."""
    base = y + h - 26
    top = y + 34
    T = 0.30
    n = 500
    on = 0.03
    def env_in(t):
        if t < on:
            return 0.0
        d = t - on
        return min(1.0, d / 0.002) * (0.55 * math.exp(-d / 0.012) + 0.45 * math.exp(-d / 0.16))
    def env_out(t):
        if t < on:
            return 0.0
        d = t - on
        att = 1.0 + 0.6 * math.exp(-d / 0.010)
        sus = 1.0 - 0.4 * (1 - math.exp(-d / 0.03))
        return env_in(t) * att * sus
    X = lambda t: x + 30 + (w - 44) * t / T
    Y = lambda v: base - (base - top) * v / 1.4
    s.line(x + 30, base, x + w - 14, base, GRID, 1)
    for k in range(1, 4):
        s.line(x + 30, Y(k * 0.35), x + w - 14, Y(k * 0.35), GRID, 1)
    pin = [(X(T * i / n), Y(env_in(T * i / n))) for i in range(n + 1)]
    pout = [(X(T * i / n), Y(env_out(T * i / n))) for i in range(n + 1)]
    # the regions between in and out
    att_end = int(n * (on + 0.03) / T)
    up = pout[:att_end] + pin[:att_end][::-1]
    s.poly(up, fill=ACC_D, op=0.35, closed=True)
    dn = pin[att_end:] + pout[att_end:][::-1]
    s.poly(dn, fill=SUS_D, op=0.30, closed=True)
    s.poly(pin, stroke="#9aa093", sw=1.3, op=0.9)
    s.poly(pout, stroke=ACC_D, sw=2.0)
    s.text(x + 30, base + 16, "0", 9.5, G_DIM, MONO, 400)
    for ms in (50, 100, 150, 200, 250):
        s.text(X(ms / 1000), base + 16, f"{ms} ms", 9.5, G_DIM, MONO, 400, "middle")
    # labels on the picture
    pk = max(range(n), key=lambda i: env_out(T * i / n))
    px, py = pout[pk]
    if handles:
        s.circle(px, py, 9, fill=ACC, op=0.25)
        s.circle(px, py, 5.5, fill="#ffffff", stroke=ACC, sw=2)
        s.rect(px + 14, py - 12, 118, 20, 3, fill="#0c0f0d", stroke=ACC, sw=1)
        s.text(px + 20, py + 2, "ATTACK", 9.5, DIM, SANS, 600, track=0.08)
        s.text(px + 126, py + 2, "+60 %", 11, INK, MONO, 500, "end")
        tx, ty = X(0.14), Y(env_out(0.14))
        s.circle(tx, ty, 9, fill=SUS, op=0.25)
        s.circle(tx, ty, 5.5, fill="#ffffff", stroke=SUS, sw=2)
        s.rect(tx + 14, ty - 34, 124, 20, 3, fill="#0c0f0d", stroke=SUS, sw=1)
        s.text(tx + 20, ty - 20, "SUSTAIN", 9.5, DIM, SANS, 600, track=0.08)
        s.text(tx + 132, ty - 20, "−40 %", 11, INK, MONO, 500, "end")
        s.line(px, py + 12, px, py + 30, ACC, 1, dash="2 2")
        s.line(tx, ty - 10, tx, ty - 30, SUS, 1, dash="2 2")
    else:
        s.text(px + 12, py + 4, "ATTACK +60 %", 10, ACC_D, SANS, 600, track=0.06)
        tx, ty = X(0.13), Y(env_out(0.13))
        s.text(tx, ty - 20, "SUSTAIN −40 %", 10, SUS_D, SANS, 600, "middle", track=0.06)


def history(s, x, y, w, h, bars=64, title="GAIN, LAST TWO BARS"):
    """Gain over the last two bars: up for the attack's lift, down for the tail."""
    mid = y + h / 2
    s.line(x + 22, mid, x + w, mid, GRID, 1)
    rnd = random.Random(4)
    step = (w - 30) / bars
    bw = min(3.5, step * 0.62)
    for i in range(bars):
        bx = x + 26 + i * step
        if i % 8 == 0:
            hh = (h / 2 - 30) * rnd.uniform(0.8, 1)
            s.rect(bx, mid - hh, bw, hh, 0.8, fill=ACC_D, op=0.9)
        elif i % 8 in (1, 2):
            pass
        else:
            v = (h / 2 - 30) * 0.45 * (0.6 + 0.4 * ((i % 8) / 8))
            s.rect(bx, mid, bw, v * rnd.uniform(0.8, 1.0), 0.8, fill=SUS_D, op=0.8)
    s.text(x, y + 10, title, 9.5, G_DIM, SANS, 600, track=0.08)
    s.text(x + w, y + 10, "+0.0 / −4.4 dB", 10.5, G_INK, MONO, 500, "end")
    s.text(x, y + 34, "+6", 9.5, G_DIM, MONO, 400)
    s.text(x, mid + 4, "0", 9.5, G_DIM, MONO, 400)
    s.text(x, y + h - 8, "−6", 9.5, G_DIM, MONO, 400)


def lamp_btn(s, x, y, w, h, lab, on):
    s.rect(x, y, w, h, 4, fill=s.lin([(0, BTN[0]), (1, BTN[1])]) if not on else
           s.lin([(0, mix(ACC_D, "#ffffff", 0.15)), (1, mix(ACC_D, "#000000", 0.18))]), stroke="#000", sw=0.8)
    s.text(x + w / 2, y + h / 2 + 4, lab, 11, "#1c2410" if on else LABEL, SANS, 600, "middle")


def small_cell(s, cx, top, label, value, unit, r, v, dimmed=False):
    s.text(cx, top + 10, label, 10.5, DIM if dimmed else LABEL, SANS, 600, "middle", track=0.12, upper=True)
    cy = top + 30 + r
    chicken(s, cx, cy, r, v, ticks=11, bipolar=False, ink=SCALE_DIM if dimmed else SCALE)
    wy = cy + r + 14
    well(s, cx - 31, wy, 62, 19, 3, ground=WELL, edge=WELL_EDGE)
    s.text(cx + 3, wy + 13.5, value, 11.5, DIM if dimmed else INK, MONO, 500, "end")
    s.text(cx + 6, wy + 13.5, unit, 9.5, DIM, SANS, 500)


# ------------------------------------------------------------------ A
def out_meter(s, x, y, w, h, lev, lab):
    """A thin segment meter (a display: dark in every theme)."""
    s.rect(x, y, w, h, 2, fill="#070806")
    nseg = 28
    for i in range(nseg):
        sy = y + h - (i + 1) * h / nseg + 1
        on = (i + 1) / nseg <= lev
        c = ACC_D if i < nseg - 4 else "#ffd24d" if i < nseg - 1 else "#ff5a48"
        s.rect(x + 1.5, sy, w - 3, h / nseg - 2, 0.6, fill=c if on else "#1a1e18")
    s.text(x + w / 2, y + h + 14, lab, 9.5, LABEL, SANS, 600, "middle", track=0.08)


def option_a(theme="slate"):
    """A «Dos perillas», polished: the middle is two cards with their names — Timing (Speed,
    Length) and Band (Full / Highs / Lows, Crossover, Detect from); Output moved up beside
    its meter, so no loose «OUT» is left between them."""
    use(theme)
    s = frame(UNIT, TOLEX, theme=theme)
    s.rect(0, 38, 1000, 578, fill=s.grain(TOLEX, SPECK, n=1500, rmax=0.8, op=0.4))
    card(s, 14, 46, 972, 262, None, ground=CARD, edge=EDGE, shade=SHADE)
    glass(s, 24, 56, 560, 242)
    s.text(36, 74, "A HIT THROUGH IT", 10, G_DIM, SANS, 600, track=0.12)
    s.line(404, 70, 420, 70, "#9aa093", 1.3)
    s.text(424, 74, "In", 10.5, G_LABEL, SANS, 500)
    s.line(448, 70, 464, 70, ACC_D, 2)
    s.text(468, 74, "Out", 10.5, G_LABEL, SANS, 500)
    s.rect(500, 65, 12, 10, 1, fill=SUS_D, op=0.5)
    s.text(516, 74, "Change", 10.5, G_LABEL, SANS, 500)
    hit(s, 24, 56, 560, 242)
    glass(s, 592, 56, 236, 242)
    history(s, 604, 66, 212, 220, bars=32, title="GAIN, 2 BARS")
    # Output, beside its meter, on the plate at the top right
    s.line(838, 62, 838, 292, RULE[0], 1, op=RULE[1])
    out_meter(s, 850, 70, 14, 200, 0.74, "IN")
    out_meter(s, 874, 70, 14, 200, 0.66, "OUT")
    small_cell(s, 938, 116, "Output", "−2.8", "dB", 24, 0.42)
    # the heroes
    y0 = 316
    for cx, lab, v, val in ((150, "Attack", 0.80, "+60 %"), (850, "Sustain", 0.30, "−40 %")):
        card(s, cx - 136, y0, 272, 292, None, ground=CARD, edge=EDGE, shade=SHADE)
        s.text(cx, y0 + 30, lab.upper(), 14, LABEL, SANS, 600, "middle", track=0.2)
        chicken(s, cx, y0 + 142, 66, v, scale=["−100", "−50", "0", "+50", "+100"], fs=10)
        well(s, cx - 56, y0 + 236, 112, 32, 5, ground=WELL, edge=WELL_EDGE)
        s.text(cx, y0 + 259, val, 20, ACC_T if lab == "Attack" else SUS_T, MONO, 500, "middle")
    # between: two named cards
    card(s, 294, y0, 412, 128, "Timing", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    small_cell(s, 430, y0 + 20, "Speed", "10.0", "ms", 20, 0.3)
    small_cell(s, 570, y0 + 20, "Length", "220", "ms", 20, 0.45)
    yb = y0 + 136
    card(s, 294, yb, 412, 156, "Band", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC, shade=SHADE)
    for i, lab in enumerate(("Full", "Highs", "Lows")):
        lamp_btn(s, 310 + i * 66, yb + 34, 62, 28, lab, i == 0)
    s.text(310, yb + 90, "DETECT FROM", 10, DIM, SANS, 600, track=0.1)
    s.rect(310, yb + 98, 194, 26, 4, fill=DROP, stroke=WELL_EDGE, sw=0.8)
    s.text(320, yb + 115, "Its own signal", 11, LABEL, SANS, 500)
    s.path(f"M{490},{yb + 108} l5,5 l5,-5", stroke=LABEL, sw=1.4)
    s.line(530, yb + 34, 530, yb + 140, RULE[0], 1, op=RULE[1])
    small_cell(s, 618, yb + 22, "Crossover", "200", "Hz", 20, 0.35, dimmed=True)
    return s


def pairs():
    """Contrast pairs of the current theme: (what, ink, ground, kind)."""
    return [
        ("label on plate", LABEL, CARD, "text"), ("dim text on plate", DIM, CARD, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("Attack value", ACC_T, WELL, "text"), ("Sustain value", SUS_T, WELL, "text"),
        ("printed scale numbers", SCALE, CARD, "text"), ("dimmed scale (Crossover off)", SCALE_DIM, CARD, "ui"),
        ("lamp, off", LABEL, mix(BTN[0], BTN[1], 0.5), "text"), ("lamp, lit", "#1c2410", ACC_D, "text"),
        ("dropdown text", LABEL, DROP, "text"),
        ("Attack arc on plate", ACC, CARD, "ui"), ("Sustain arc on plate", SUS, CARD, "ui"),
        ("pointer line on the head", "#f4f5ef", "#1d1e1b", "ui"), ("silver skirt against the head", "#a3a79a", "#1d1e1b", "ui"),
        ("bakelite head on plate", "#1d1e1b", CARD, "decor"), ("card on covering", EDGE, TOLEX, "decor"),
        ("glass text", G_DIM, GLASS_T, "text"), ("glass legend", G_LABEL, GLASS_T, "text"),
        ("out trace", ACC_D, GLASS_B, "ui"), ("in trace", "#9aa093", GLASS_B, "ui"),
        ("sustain bars", mix(GLASS_B, SUS_D, 0.8), GLASS_B, "ui"),
    ]




# ------------------------------------------------------------------ B
def option_b():
    s = frame(UNIT, TOLEX)
    s.rect(0, 38, 1000, 578, fill=s.grain(TOLEX, SPECK, n=1500, rmax=0.8, op=0.4))
    card(s, 14, 46, 972, 352, None, ground=CARD, edge=EDGE)
    glass(s, 24, 56, 952, 332)
    s.text(36, 76, "THE HIT — DRAG THE PEAK FOR ATTACK, THE TAIL FOR SUSTAIN", 10, DIM, SANS, 600, track=0.1)
    s.line(830, 72, 846, 72, "#9aa093", 1.3)
    s.text(850, 76, "In", 10.5, LABEL, SANS, 500)
    s.line(876, 72, 892, 72, ACC, 2)
    s.text(896, 76, "Out", 10.5, LABEL, SANS, 500)
    hit(s, 24, 56, 680, 332, handles=True)
    history(s, 724, 110, 236, 160)
    y0, h = 406, 202
    card(s, 14, y0, 300, h, "Shape", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    small_cell(s, 94, y0 + 30, "Attack", "+60", "%", 34, 0.8)
    small_cell(s, 234, y0 + 30, "Sustain", "−40", "%", 34, 0.3)
    card(s, 322, y0, 210, h, "Timing", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    small_cell(s, 378, y0 + 46, "Speed", "10.0", "ms", 22, 0.3)
    small_cell(s, 474, y0 + 46, "Length", "220", "ms", 22, 0.45)
    card(s, 540, y0, 298, h, "Band", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    for i, lab in enumerate(("Full", "Highs", "Lows")):
        lamp_btn(s, 556 + i * 60, y0 + 40, 56, 28, lab, i == 0)
    small_cell(s, 798, y0 + 46, "Crossover", "200", "Hz", 18, 0.35, dimmed=True)
    s.text(556, y0 + 98, "DETECT FROM", 10, DIM, SANS, 600, track=0.1)
    s.rect(556, y0 + 106, 194, 24, 4, fill="#20221d", stroke="#000", sw=0.8)
    s.text(566, y0 + 122, "Its own signal", 11, LABEL, SANS, 500)
    s.path(f"M{736},{y0 + 116} l5,5 l5,-5", stroke=LABEL, sw=1.4)
    card(s, 846, y0, 140, h, "Output", ground=CARD, edge=EDGE, title_ink=LABEL, accent=ACC)
    small_cell(s, 916, y0 + 46, "Output", "−2.8", "dB", 22, 0.42)
    return s


def main():
    """The polish pass: A in three themes, the rows sheet, 200 % details."""
    got = {}
    for th in ("slate", "paper", "night"):
        tag = "" if th == "slate" else f"-{th}"
        got[th] = option_a(th).save(WORK / f"{UNIT}-A{tag}.svg", png_out=OUT / f"{UNIT}-A{tag}.png")
    use("slate")
    grid_sheet("Impetus (transitorios) — A «Dos perillas»: aprobada y pulida, en tres temas (100 %)",
               polish_rows(UNIT, got), OUT / f"{UNIT}-pulido.jpg",
               note="Pulido: en medio dos tarjetas con nombre (Tiempo y Banda); Output sube junto a su medidor; "
                    "ya no queda «OUT» suelto. Paper: tapizado oliva claro, escalas impresas oscuras.")
    items = [("Slate al 200 %", detail(got["slate"], (284, 306, 716, 612), 2, WORK / f"{UNIT}-pd-slate.png")),
             ("Paper al 200 %", detail(got["paper"], (284, 306, 716, 612), 2, WORK / f"{UNIT}-pd-paper.png")),
             ("Night al 200 %", detail(got["night"], (584, 46, 990, 310), 2, WORK / f"{UNIT}-pd-night.png"))]
    details_sheet("Impetus A pulida — detalles al 200 % (render vectorial a 2×)", items, OUT / f"{UNIT}-pulido-200.jpg")


if __name__ == "__main__":
    main()
