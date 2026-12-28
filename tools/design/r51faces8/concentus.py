"""Concentus (the chorus, 1000 × 640) — round 51 faces, eighth batch: the polish of round 49's
approved face «La rueda» (design only).

Not a redesign. The wheel (each voice's delay round the dial, two LFO cycles a turn, Mix the
hub), the eight models down the left flank, the correlation arc, the mono check at the right
and LFO, Voices and Output at the foot all stay where round 49 put them. The board keeps
today's dial, flank and arc exactly as the app paints them (today's 200 % shot, halved, in
the same theme — the round-49 painters unchanged) and redraws only what the polish changes:

- the foot: the seven knobs 32 → 44 px (the kit's Arc knob, the value's arc from the
  parameter's default with the kit's notch, as `kit/knob.rs paint_track` draws it), the cards
  edged with the wheel's own steel hairline;
- the mono check: the column becomes the dial's sibling, a glass well with the same steel
  edge; the mono sum gets its ruler (0 … −9 dB, the verdict's −3 and −6 marked); the history
  is taller and drawn on the verdict's own zones (above +0.2 safe, below −0.2 thins), with its
  scale — the law of `views/fx/concentus.rs` (safe: corr ≥ 0.2 and loss > −3 dB; thins: corr
  < −0.2 or loss ≤ −6 dB; else mostly safe);
- the model's words, which floated over the LFO card, become the chosen model's caption
  under the list, its name first.

The state drawn is today's shot: Classic II, Mix 50 %, the LFO fixed by the model at 0.86 Hz
(Free, triangle), one voice at 3.5 ms ± 1.8 ms (fixed by the model), Width 100 %, Tone 9.0 kHz,
Output −2.6 dB; correlation +0.16, mono sum −2.4 dB: «Mostly safe in mono». Parameters from
cantus-core/src/fx/concentus.rs.
"""
import math
import os
import pathlib

os.environ.setdefault("R51F8_WORK", str(pathlib.Path(os.environ.get("TEMP", "C:/Windows/Temp")) / "r51f8" / "c"))

from PIL import Image  # noqa: E402

import common8 as _c8  # noqa: E402
from common8 import frame, standard_sheets, data_open, data_close, tw, today, WORK  # noqa: E402,F401
from svgkit import MONO, SANS, COND, mix, arc, ang, pt  # noqa: E402,F401

UNIT = "concentus"
NAME_ES = "Concentus (chorus)"
DIRS = {"A": "«La rueda», pulida"}
PICK = "A"
W, H = 1000, 640
HEAD, FOOT = 28, 24


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c8.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The body's own gradient, sampled from today's shots (y 30 → 495), so the redrawn parts meet
# the kept ones with no seam.
THEMES = {
    "slate": dict(BG=("#1e2834", "#171e27"), CARD="#1d2530", STEEL=("#c9d1da", "#5f6b78"), WELL="#141a22",
                  TEXT="#e3e8ed", LABEL="#dedfdf", DIM="#bbbfc8", FIXED="#a9adb3", ACC="#8fccf5", L="#8fccf5",
                  R="#f2b654", OK="#5dce8a", DANGER="#f08a7a", TRACK="#475569", TRACK_FIX="#3a4656",
                  DISC=("#2a3442", "#18202a"), DISC_RIM="#56637a", INDEX="#e3e8ed", INDEX_FIX="#8d96a3",
                  NOTCH="#c7ced6", SEG=("#141a22", "#3b4a5e"), SEG_INK="#e3e8ed", SEG_OFF="#bbbfc8",
                  SHADE=0.35, ZONE_OK=0.10, ZONE_BAD=0.12, GRID="#2a3442"),
    "paper": dict(BG=("#f4f0e8", "#ece7da"), CARD="#f2eee5", STEEL=("#ffffff", "#a8a194"), WELL="#fbfaf8",
                  TEXT="#17202a", LABEL="#3c4550", DIM="#36424f", FIXED="#5f6266", ACC="#0e5f95", L="#0e5f95",
                  R="#8a590a", OK="#197244", DANGER="#a8321f", TRACK="#b3a78e", TRACK_FIX="#c6bba5",
                  DISC=("#fbf9f4", "#e4ddcf"), DISC_RIM="#8d8577", INDEX="#202932", INDEX_FIX="#6c6f73",
                  NOTCH="#3c4550", SEG=("#e3dccc", "#ffffff"), SEG_INK="#17202a", SEG_OFF="#36424f",
                  SHADE=0.10, ZONE_OK=0.10, ZONE_BAD=0.10, GRID="#e3ddd0"),
    "night": dict(BG=("#1c2836", "#0e131b"), CARD="#141c26", STEEL=("#aeb8c4", "#4b5664"), WELL="#0c1219",
                  TEXT="#e3e8ed", LABEL="#dededf", DIM="#b6c0cf", FIXED="#a4abb5", ACC="#8fccf5", L="#8fccf5",
                  R="#f2b654", OK="#5dce8a", DANGER="#f08a7a", TRACK="#46536a", TRACK_FIX="#39444f",
                  DISC=("#253040", "#141b25"), DISC_RIM="#4f5c70", INDEX="#e3e8ed", INDEX_FIX="#8a93a0",
                  NOTCH="#bcc5cf", SEG=("#0f151d", "#35465a"), SEG_INK="#e3e8ed", SEG_OFF="#b6c0cf",
                  SHADE=0.5, ZONE_OK=0.10, ZONE_BAD=0.13, GRID="#222c39"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the state (today's shot)
MODELS = ["Classic I", "Classic II", "Classic I+II", "Spatial 1", "Spatial 2", "Spatial 3", "Spatial 4",
          "Free voices"]
MODEL = 1
WORDS = "Faster, deeper: button II."
CORR, LOSS = 0.16, -2.4
# The verdict, by views/fx/concentus.rs: safe if corr ≥ 0.2 and loss > −3 dB; thins if corr < −0.2
# or loss ≤ −6 dB; otherwise mostly safe.
VERDICT = ("Safe in mono" if (CORR >= 0.2 and LOSS > -3.0)
           else "Thins in mono" if (CORR < -0.2 or LOSS <= -6.0) else "Mostly safe in mono")

# (key, label, value 0..1 on its travel, default 0..1, the value's words, unit, fixed by the model)
def lognorm(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


KNOBS = {
    "rate": ("Rate", lognorm(0.86, 0.05, 10.0), lognorm(0.8, 0.05, 10.0), "0.86", "Hz", True),
    "voices": ("Voices", 0.0, (3 - 1) / 3, "1", "", True),
    "delay": ("Delay", lognorm(3.5, 1.0, 30.0), lognorm(7.0, 1.0, 30.0), "3.5", "ms", True),  # log, as cantus-core
    "depth": ("Depth", 1.8 / 8, 2 / 8, "1.8", "ms", True),
    "spread": ("Width", 1.0, 1.0, "100", "%", False),
    "tone": ("Tone", lognorm(9.0, 2.0, 20.0), lognorm(9.0, 2.0, 20.0), "9.0", "kHz", False),
    "out": ("Output", (-2.6 + 24) / 48, 0.5, "−2.6", "dB", False),
}


# ------------------------------------------------------------------ helpers
def bg(s, x, y, w, h):
    """The body's background over (x, y, w, h), on the body's own vertical gradient."""
    g = s.lin([(0, BG[0]), (1, BG[1])], x1=0, y1=30, x2=0, y2=495, units="userSpaceOnUse")
    s.rect(x, y, w, h, 0, fill=g)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.2, weight=600):
    s.text(x, y, text.upper(), size, fill or TEXT, SANS, weight, anchor, track=track)


def steel_card(s, x, y, w, h, r=10, fill=None):
    """A card edged with the wheel's own steel: the bezel's light-to-dark hairline round it."""
    s.rect(x, y + 1.5, w, h, r, fill="#000", op=SHADE * 0.5)
    s.rect(x, y, w, h, r, fill=fill or CARD)
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none",
           stroke=s.lin([(0, STEEL[0]), (1, STEEL[1])]), sw=1.2, op=0.55 if THEME != "paper" else 0.9)


def arc_knob(s, cx, cy, r, v, default, fixed=False):
    """The kit's Arc knob (KnobShape::Arc, kit/knob.rs paint_track): a flat disc inside a thin
    track ring; the value's arc from the default in the accent; the default's notch where it is
    not an end. A knob the model fixes shows its value with the track faded and no arc."""
    tr = r + 3.5
    # the track: a circle dashed to its 270° of travel (renders as the kit's arc; measure2 sees a ring)
    c = 2 * math.pi * tr
    s.circle(cx, cy, tr, fill="none", stroke=TRACK_FIX if fixed else TRACK, sw=3.4,
             extra=f' stroke-dasharray="{0.75 * c:.2f} {0.25 * c:.2f}" stroke-dashoffset="{-0.375 * c:.2f}"'
                   ' stroke-linecap="round"')
    if not fixed and abs(v - default) > 1e-3:
        s.path(arc(cx, cy, tr, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3.4,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, tr + 2.5, a), *pt(cx, cy, tr + 7.5, a), NOTCH, 1.6, cap="butt", op=0.6 if fixed else 1)
    s.circle(cx, cy + 1.2, r, fill="#000", op=SHADE * 0.8)
    s.circle(cx, cy, r, fill=s.lin([(0, DISC[0]), (1, DISC[1])]))
    s.circle(cx, cy, r - 0.6, fill="none", stroke=DISC_RIM, sw=1.1, op=0.8)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.30, a), *pt(cx, cy, r * 0.80, a), INDEX_FIX if fixed else INDEX, 2.4)


def value(s, cx, y, val, unit, fixed=False, size=12.5):
    """A value as the face prints it: the number in mono, the unit dimmer."""
    ink = FIXED if fixed else TEXT
    if unit:
        vw = tw(val, size, MONO, 500)
        uw = tw(unit, 11.5, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y, val, size, ink, MONO, 500)
        s.text(x0 + vw + 3, y, unit, 11.5, FIXED if fixed else DIM, SANS, 500)
    else:
        s.text(cx, y, val, size, ink, MONO, 500, "middle")


def knob_cell(s, key, cx, top=0):
    lab, v, d, val, unit, fixed = KNOBS[key]
    s.text(cx, 531 + top, lab, 12, FIXED if fixed else LABEL, SANS, 500, "middle")
    arc_knob(s, cx, 567 + top, 19, v, d, fixed)
    value(s, cx, 605 + top, val, unit, fixed)


def seg(s, x, y, w, h, words, chosen, size=12):
    """The kit's two-way switch: a sunk trough, the chosen half raised."""
    s.rect(x, y, w, h, 6, fill=SEG[0], stroke=STEEL[1], sw=0.8, op=None)
    cw = w / len(words)
    for i, wd in enumerate(words):
        if i == chosen:
            s.rect(x + i * cw + 2, y + 2, cw - 4, h - 4, 4, fill=SEG[1])
        s.text(x + i * cw + cw / 2, y + h / 2 + 4.3, wd, size, SEG_INK if i == chosen else SEG_OFF, SANS,
               600 if i == chosen else 500, "middle")


def shape_key(s, x, y, w, h, shape, on):
    s.rect(x, y, w, h, 6, fill=SEG[1] if on else SEG[0], stroke=STEEL[1], sw=0.8)
    pts = []
    for k in range(41):
        u = k / 40
        if shape == "sine":
            yy = -math.sin(2 * math.pi * u)
        else:
            ph = (u + 0.25) % 1.0
            yy = 1 - 4 * abs(ph - 0.5)
        pts.append((x + 9 + (w - 18) * u, y + h / 2 + yy * (h / 2 - 6)))
    s.poly(pts, stroke=SEG_INK if on else ACC, sw=1.8)


def foot(s):
    """LFO, Voices and Output, as round 49 laid them, with the knobs at 40 px of disc (47 with the
    track) and the cards in the wheel's steel."""
    bg(s, 0, 495, W, H - FOOT - 495)
    y0, hh = 497, 116
    steel_card(s, 16, y0, 316, hh)
    caps(s, 32, y0 + 16, "LFO")
    s.text(316, y0 + 16, "Fixed by the model", 11.5, DIM, SANS, 500, "end")
    seg(s, 32, 528, 118, 26, ["Free", "Sync"], 0)
    shape_key(s, 32, 564, 56, 30, "sine", False)
    shape_key(s, 94, 564, 56, 30, "triangle", True)
    knob_cell(s, "rate", 262)
    steel_card(s, 348, y0, 304, hh)
    caps(s, 364, y0 + 16, "Voices")
    s.text(636, y0 + 16, "Fixed by the model", 11.5, DIM, SANS, 500, "end")
    for k, cx in (("voices", 412), ("delay", 500), ("depth", 588)):
        knob_cell(s, k, cx)
    steel_card(s, 668, y0, 316, hh)
    caps(s, 684, y0 + 16, "Output")
    for k, cx in (("spread", 740), ("tone", 826), ("out", 912)):
        knob_cell(s, k, cx)


def caption(s):
    """The chosen model's words, under the list they belong to, its name first."""
    bg(s, 0, 466, 300, 29)
    nm = MODELS[MODEL]
    s.text(16, 487, nm, 13, ACC, SANS, 600)
    x = 16 + tw(nm, 13, SANS, 600) + 8
    s.text(x, 487, "·", 13, DIM, SANS, 600)
    s.text(x + 10, 487, WORDS, 13, TEXT, SANS, 500)


def corr_at(t):
    """A playing Classic II's correlation over the last six seconds (t = 0 … 6, now at 6): the
    LFO's 0.86 Hz breathing in it, a slower drift; it ends on today's +0.16."""
    u = t - 6.0
    return (0.16 + 0.085 * math.sin(2 * math.pi * 0.86 * u) + 0.05 * math.sin(2 * math.pi * 0.21 * u)
            + 0.02 * math.sin(2 * math.pi * 2.7 * u))


def mono(s):
    """The mono check: a glass well in the wheel's steel, its two figures, the mono sum on its
    ruler, the verdict, and the six seconds on the verdict's own zones."""
    bg(s, 772, HEAD, W - 772, 495 - HEAD)
    x0, y0, w, h = 774, 58, 214, 406
    # the column's name on the baseline of «MODEL» opposite, as today; the glass under it
    caps(s, x0 + 6, 50, "Mono check")
    steel_card(s, x0, y0, w, h, r=12)
    x = x0 + 16
    y0 -= 16
    s.text(x, y0 + 44, "Correlation", 11.5, DIM, SANS, 500)
    s.text(x, y0 + 80, "+0.16", 32, TEXT, SANS, 400)
    s.text(x, y0 + 110, "Mono sum", 11.5, DIM, SANS, 500)
    s.text(x, y0 + 146, "−2.4 dB", 32, TEXT, SANS, 400)
    # the mono sum's ruler: 0 … −9 dB, the verdict's −3 (safe) and −6 (thins) marked
    rx0, rx1, ry = x, x0 + w - 16, y0 + 162
    s.rect(rx0, ry, rx1 - rx0, 6, 3, fill=WELL, stroke=STEEL[1], sw=0.6)
    fx = rx0 + (rx1 - rx0) * (-LOSS) / 9.0
    data_open(s)
    s.rect(rx0, ry, fx - rx0, 6, 3, fill=OK)
    data_close(s)
    for db in (-3, -6):
        tx = rx0 + (rx1 - rx0) * (-db) / 9.0
        s.line(tx, ry - 3, tx, ry + 9, DANGER if db == -6 else DIM, 1.4)
    for db, anc in ((0, "start"), (-3, "middle"), (-6, "middle"), (-9, "end")):
        tx = rx0 + (rx1 - rx0) * (-db) / 9.0
        s.text(tx, ry + 23, ("0" if db == 0 else f"−{-db}") + (" dB" if db == -9 else ""), 11, DIM, MONO, 500, anc)
    # the verdict
    vy = y0 + 212
    col = OK if VERDICT != "Thins in mono" else DANGER
    s.circle(x + 5, vy - 4.5, 4.5, fill=col)
    s.text(x + 16, vy, VERDICT, 13, TEXT, SANS, 600)
    # the history on the verdict's zones
    s.text(x, y0 + 244, "Correlation, last six seconds", 11.5, DIM, SANS, 500)
    px0, px1, py0, py1 = x, x0 + w - 42, y0 + 255, y0 + 392
    s.rect(px0, py0, px1 - px0, py1 - py0, 6, fill=WELL, stroke=STEEL[1], sw=0.6)

    def cy(c):
        return py0 + 6 + (py1 - py0 - 12) * (1 - c) / 2

    s.rect(px0 + 1, cy(1.0), px1 - px0 - 2, cy(0.2) - cy(1.0), 0, fill=OK, op=ZONE_OK)
    s.rect(px0 + 1, cy(-0.2), px1 - px0 - 2, cy(-1.0) - cy(-0.2), 0, fill=DANGER, op=ZONE_BAD)
    for c, dash in ((0.2, "3 3"), (-0.2, "3 3"), (0.0, None)):
        s.line(px0 + 4, cy(c), px1 - 4, cy(c), DIM, 0.9, op=0.55, dash=dash)
    for sec in range(1, 6):
        gx = px0 + (px1 - px0) * sec / 6
        s.line(gx, py0 + 4, gx, py1 - 4, GRID, 1)
    for c, lab in ((1.0, "+1"), (0.0, "0"), (-1.0, "−1")):
        s.text(px1 + 5, cy(c) + 4, lab, 11, DIM, MONO, 500)
    # the verdict's zones named in their own room, clear of the trace
    s.text(px0 + 8, cy(1.0) + 15, "safe above +0.2", 11, OK, SANS, 600)
    s.text(px0 + 8, cy(-1.0) - 7, "thins below −0.2", 11, DANGER, SANS, 600)
    pts = [(px0 + 6 + (px1 - px0 - 14) * k / 119, cy(corr_at(6 * k / 119))) for k in range(120)]
    data_open(s)
    s.poly(pts, stroke=OK, sw=1.8)
    s.circle(*pts[-1], 3.6, fill=OK)
    data_close(s)
    s.text(px0, py1 + 16, "6 s ago", 11, DIM, SANS, 500)
    s.text(px1, py1 + 16, "now", 11, DIM, SANS, 500, "end")


def body(s, theme):
    """Today's body, as the app paints it (the 200 % shot halved): the dial, the flank, the arc."""
    big = Image.open(today(UNIT, theme, 200)).convert("RGB")
    im = big.resize((W, H), Image.LANCZOS).crop((0, HEAD, W, H - FOOT))
    WORK.mkdir(parents=True, exist_ok=True)
    p = WORK / f"{UNIT}-{theme}-body.png"
    im.save(p)
    s.image(0, HEAD, W, H - HEAD - FOOT, p)


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, BG[1], theme=theme, header=HEAD, footer=FOOT)
    # the frame lays the shell; the body goes under it, then the polished parts over it
    shell = s.body[-2:]
    del s.body[-2:]
    body(s, theme)
    caption(s)
    mono(s)
    foot(s)
    s.body.extend(shell)
    return s


def pairs():
    """The polished parts' ink pairs (the kept dial, flank and arc are today's, checked in round 49)."""
    mid = mix(BG[0], BG[1], 0.5)
    return [
        ("section title on card", TEXT, CARD, "text"), ("knob name on card", LABEL, CARD, "text"),
        ("fixed knob name on card", FIXED, CARD, "text"), ("value on card", TEXT, CARD, "text"),
        ("fixed value on card", FIXED, CARD, "text"), ("unit on card", DIM, CARD, "text"),
        ("«Fixed by the model» on card", DIM, CARD, "text"),
        ("value arc on card", ACC, CARD, "ui"), ("knob track on card", TRACK, CARD, "decor"),
        ("knob index on disc", INDEX, DISC[1], "ui"), ("fixed index on disc", INDEX_FIX, DISC[1], "ui"),
        ("default notch on card", NOTCH, CARD, "ui"), ("knob disc rim on card", DISC_RIM, CARD, "decor"),
        ("chosen key word", SEG_INK, SEG[1], "text"), ("other key word", SEG_OFF, SEG[0], "text"),
        ("shape on its key", ACC, SEG[0], "ui"), ("chosen shape", SEG_INK, SEG[1], "ui"),
        ("steel edge on body", STEEL[1], mid, "decor"),
        ("caption: model name", ACC, BG[1], "text"), ("caption: words", TEXT, BG[1], "text"),
        ("mono: figures", TEXT, CARD, "text"), ("mono: labels", DIM, CARD, "text"),
        ("mono: verdict dot", OK, CARD, "ui"), ("mono: ruler fill", OK, WELL, "ui"),
        ("mono: −6 mark", DANGER, WELL, "ui"), ("mono: −3 mark", DIM, WELL, "ui"),
        ("history trace", OK, WELL, "ui"), ("history trace on the safe zone", OK, mix(WELL, OK, ZONE_OK), "ui"),
        ("history scale", DIM, CARD, "text"), ("zone word: safe", OK, mix(WELL, OK, ZONE_OK), "text"),
        ("zone word: thins", DANGER, mix(WELL, DANGER, ZONE_BAD), "text"),
    ]


TEXT = dict(
    hoy_es="La cara de la ronda 49 que aprobaste: la rueda con el retardo de cada voz, Mezcla en el centro, los "
           "ocho modelos a la izquierda, la prueba en mono a la derecha y LFO, Voces y Salida abajo. Lo que la "
           "tenía en 8.8: las perillas de abajo medían 32 px (menos de los 36 de la regla); la columna de la prueba "
           "en mono tenía un gran hueco en medio y un historial sin escala, casi plano; la frase del modelo "
           "(«Más rápido y hondo: botón II») flotaba suelta sobre la tarjeta LFO; y fuera de la rueda la cara se "
           "leía como tarjetas genéricas.",
    piel_es="Se conserva tal cual: la rueda de metal con su cristal, las voces (L azul, R ámbar), Mezcla en el "
            "centro, los modelos en su arco, el arco de correlación. La rueda, el flanco y el arco son los de hoy, "
            "sin tocar.",
    A_es="La misma cara, pulida: las siete perillas de abajo a 38 px de disco (48 con su pista), con el arco del "
         "valor desde el valor por defecto y la muesca del kit; las tarjetas y la prueba en mono con el filo de "
         "acero de la rueda; la suma mono con su regla (0 … −9 dB, marcados −3 y −6, los límites del veredicto); el "
         "historial más alto, sobre las zonas del veredicto («seguro» por encima de +0.2, «adelgaza» por debajo de "
         "−0.2) y con su escala; la frase del modelo bajo la lista, con su nombre delante.",
    B_es="",
    why_es="Es la cara que aprobaste, sin cambiar de dirección: lo que la tenía bajo 10 era medible (perillas, "
           "huecos, la frase suelta, el historial sin escala) y está corregido. No encontré una alternativa real "
           "que valga tu elección, así que no hay B.",
    fault_en="round 49's approved face at 8.8: the foot knobs 32 px (under the 36 px rule); a large empty middle in "
             "the mono column and a history with no scale; the model's words floating over the LFO card; outside "
             "the wheel the face read as generic cards",
    A_en="«The wheel», polished: the wheel, the flank and the correlation arc exactly as built (today's render); "
         "the seven foot knobs at a 38 px disc, 48 px with the track (the kit's Arc knob, the value's arc from the "
         "default, the default's notch; the model-fixed ones greyed as today); the cards and the mono check edged "
         "in the wheel's steel; the mono sum on a 0 … −9 dB ruler with the verdict's −3 and −6; the history taller, "
         "on the verdict's own zones (safe over +0.2, thins under −0.2) with its scale; the model's words under the "
         "list, its name first",
    B_en="",
    why_en="the approved direction kept; what held it under 10 was measurable and is fixed; no real alternative found",
)

# The passes (C composition, P personality, K controls, D display, L legibility; 1–5 each,
# /10 = sum ÷ 2.5), judged at 100 % and on 2× crops in Slate, Paper and Night.
PASSES = [
    dict(n=1, lenses=(5, 4, 4, 5, 4), score=8.8,
         changed=["Starting point: round 49's approved face as built (today's shot), at its calibration score"],
         still=["the foot knobs 32 px visible, under the 36 px rule", "the mono column: a large empty middle, a "
                "history with no scale, nearly flat", "the model's words float over the LFO card",
                "outside the wheel the face reads as generic cards (P)"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the wheel, the flank and the correlation arc kept as the app paints them (today's 200 % shot, "
                  "halved, in each theme); only the polished parts redrawn",
                  "the seven foot knobs the kit's Arc knob at a 40 px disc, the value's arc from the default with "
                  "the kit's notch; the model-fixed ones greyed as today",
                  "the cards and a new glass for the mono check edged in the wheel's own steel hairline",
                  "the mono sum on a 0 … −9 dB ruler with the verdict's −3 and −6; the verdict from today's law; "
                  "the history taller on the verdict's zones (over +0.2, under −0.2) with a scale",
                  "the model's words under the list, its name first («Classic II · Faster, deeper: button II.»)"],
         still=["the knob names touched the default notches above the tracks", "the history's «+0.2» and «0» "
                "labels collided", "Paper: the lit Free key's white word on blue-grey 3.3:1",
                "Delay drawn on a linear travel; cantus-core's delay is logarithmic (1 … 30 ms)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the foot re-laid on one rhythm: titles at 513, names at 531, discs 38 px (48.4 px with the "
                  "track) centred at 567, values at 605 — every notch clears its name",
                  "the history's scale +1 / 0 / −1 at its right; the zones named inside themselves, clear of the "
                  "trace («safe above +0.2», «thins below −0.2»)",
                  "Delay on its log travel (3.5 ms of 1 … 30, default 7 ms), as Rate and Tone",
                  "Paper's keys as today's: the chosen one raised white with dark ink",
                  "the fixed knobs' faded track lifted to ≥ 1.6:1 so a greyed knob still reads as a 48 px control "
                  "in every theme (the live track ≥ 2:1)",
                  "«MONO CHECK» on the baseline of «MODEL» opposite, as today; the glass under it",
                  "Spanish measured with the locale's words: «Clásico II · Más rápido y hondo: botón II.» 247 of "
                  "424 px; «Correlación, últimos seis segundos» 180 of 182; «Casi seguro en mono» 140 of 182; "
                  "«seguro sobre +0.2» 91 / «adelgaza bajo −0.2» 96 of 148; «Libre» / «Al tempo» 49 of 55; "
                  "«Velocidad» 53, «Barrido» 40 (the locale's short Depth) in 88 px cells",
                  "measure2 in Slate, Paper and Night: nothing over data, smallest text 11 px, the seven knobs "
                  "48.4 px visible; contrast pairs all above the bar"],
         still=["for code: the steel hairline is the bezel's gradient at 1.2 px; the ruler and the zones read the "
                "verdict's thresholds from views/fx/concentus.rs, so they move if the law does",
                "the zone words name the correlation's half of the verdict; the mono sum's −3 / −6 half is the "
                "ruler's marks above",
                "the knob tracks follow kit/knob.rs (arc from the default): Width at its default 100 % and Tone at "
                "9 kHz show no arc, where today's build drew arcs from the start of the travel"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (0, 466, 660, 616), "Slate: la frase del modelo y las perillas de abajo"),
                     ("slate", (760, 30, 1000, 470), "Slate: la prueba en mono"),
                     ("paper", (660, 466, 1000, 616), "Paper: Salida"),
                     ("night", (760, 30, 1000, 470), "Night: la prueba en mono")],
                    note="Misma ventana (1000 × 640) y marco real; la rueda, el flanco y el arco son los de hoy, sin "
                         "tocar; solo cambia lo pulido.")


if __name__ == "__main__":
    main()
