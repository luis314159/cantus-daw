"""Calor (the analog polysynth, 1040 × 680, Play view) — round 51 faces, fifth batch (design only).

Its skin kept (kit/skin/instruments.rs CALOR): a warm charcoal brushed panel, orange legends
(Plate::Legend), machined caps (KnobShape::Cap), rockers, a scope's graticule under its filter and
envelopes (Display::Scope), screws.

A «Cadena» (pick): one brushed front panel, no cards — the way a 70s polysynth is printed. A
    legend line runs across the top with arrows, VOICE CARDS ▸ FILTER ▸ AMP, naming the path the
    sound takes; under it three scopes on one graticule family: the sixteen voice cards (each lit
    by its envelope, its key, its three oscillators' tuning), the filter's response as the DSP
    computes it (va_response's ladder law; the cutoff handle, a voice's cutoff now, the bass a
    four-pole loses), and the amplifier's envelope drawn from its four times. Below each scope its
    own controls: the cards' condition and voice; the filter with Cutoff and Resonance as the
    two heroes and the model on the legend line; the envelope, and at the path's end CHORUS ▸ OUTPUT. Macros, Modulation and the keyboard stay the instrument's.
B «Latiguillos»: a patch bay — five modules joined by orange patch cords in the order of the
    sound, each module holding its knobs; the filter's curve small in its module.
"""
import math
import random

from common5 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, screw  # noqa: F401

UNIT = "calor"
NAME_ES = "Calor (sintetizador analógico)"
DIRS = {"A": "«Cadena»", "B": "«Latiguillos»"}
PICK = "A"
W, H, HEAD, FOOT = 1040, 680, 28, 24

THEMES = {
    "slate": dict(GLOW=0, CASE="#231d1a", PANEL="#453c37", PANEL_HI="#524842", EDGE="#16110f",
                  LEGEND="#ffb27a", LABEL="#f1e8e1", DIM="#cdbdb2", INK="#fff7f0", WELL="#16110e",
                  WELL_EDGE="#000000", UNIT_INK="#c7b6aa", ACC="#f08a3c", ACC2="#f2c53d",
                  SKIRT="#1a1513", RIM="#a79789", TRACK="#2c2420", BRUSH="#ffffff", BRUSH_OP=0.035,
                  KEY="#3a322e", KEY_ON="#5a3a22", SHADE=0.45, RULE="#8f7d70",
                  KEY_W="#e9edf1", KEY_B="#1b1715", FELT="#9b3b22", BAND="#3b3330", PATH="#b9713a"),
    "paper": dict(GLOW=0, CASE="#ddd2ca", PANEL="#eee6df", PANEL_HI="#f6f0eb", EDGE="#b4a397",
                  LEGEND="#923d0a", LABEL="#2d231e", DIM="#5d4d43", INK="#1c1511", WELL="#fbf8f5",
                  WELL_EDGE="#a99788", UNIT_INK="#6a584d", ACC="#c95a1a", ACC2="#a87a06",
                  SKIRT="#2a2320", RIM="#2a2320", TRACK="#d8cbc1", BRUSH="#000000", BRUSH_OP=0.035,
                  KEY="#e2d8d0", KEY_ON="#f6d2b4", SHADE=0.12, RULE="#a08b7d",
                  KEY_W="#f7f8fa", KEY_B="#2a2320", FELT="#b2492a", BAND="#e5dbd3", PATH="#c27a45"),
    "night": dict(GLOW=1, CASE="#120e0c", PANEL="#2a2320", PANEL_HI="#322a26", EDGE="#080605",
                  LEGEND="#f6a35e", LABEL="#ebe0d8", DIM="#c2b0a4", INK="#fff4ea", WELL="#0b0807",
                  WELL_EDGE="#000000", UNIT_INK="#bba99c", ACC="#f08a3c", ACC2="#f2c53d",
                  SKIRT="#100c0b", RIM="#7c6b60", TRACK="#211a17", BRUSH="#ffffff", BRUSH_OP=0.025,
                  KEY="#262020", KEY_ON="#4a2d18", SHADE=0.6, RULE="#7a685c",
                  KEY_W="#d9dde2", KEY_B="#0f0c0b", FELT="#7d2e1a", BAND="#221c1a", PATH="#a5622f"),
}
# The scopes are dark in every theme (the skin's display), a shade deeper at night.
SCOPE_HI, SCOPE_LO, GRAT, GRAT_HI = "#16252b", "#0b1316", "#22353b", "#3c575f"
CARD_HI, CARD_LO = "#21343b", "#131f24"
S_INK, S_DIM, CURVE = "#f6efe8", "#a9bcc0", "#ff9a4d"
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# The unit's state on the boards (today's shot): Ladder 24 dB, Clean; cutoff 1.40 kHz, resonance
# 62 %, env +2.5 oct, drive 0 dB, bass comp 50 %, key tracking 50 %; condition 40 % (Worn), seed 1;
# amp 2 ms / 200 ms / 80 % / 250 ms; glide 1 ms, unison 2, detune +10 ct; chorus I, mix 50 %;
# quality Good 2×, gain 0 dB; five voices sounding (C3 G3 C4 E4 G4 on cards 3 6 8 12 13).
FC, RESO, BASS_COMP, POLES, FS = 1400.0, 0.62, 0.5, 4, 48000.0
TURN = dict(cutoff=(0.615, 0.667), reso=(0.517, 0.167), env=(0.656, 0.625), drive=(1 / 3, 1 / 3), bass=(0.5, 0.5),
            key=(0.417, 0.417), cond=(0.40, 0.25), glide=(0.0, 0.0), stack=(1 / 7, 0.0), det=(0.2, 0.2),
            a=(0.131, 0.131), d=(0.514, 0.514), s=(0.8, 0.8), r=(0.536, 0.536), mix=(0.5, 0.5), gain=(0.8, 0.8))
MOD_HUE = "#b48cf0"  # a modulation's reach round its knob (the kit's ring): the Brightness macro on the cutoff
LIVE_FC = 2240.0  # the newest voice's cutoff now (its envelope has it 0.68 oct up)
SOUNDING = {3: "C3", 6: "G3", 8: "C4", 12: "E4", 13: "G4"}
LIT_KEYS = (48, 55, 60, 64, 67)
MODELS = ["Ladder", "Cascade", "Diode", "SVF", "Sallen-Key"]
SLOPES = ["6 dB", "12 dB", "18 dB", "24 dB"]
CIRCUITS = ["Clean", "Rough", "Pushed"]
CHORUS = ["Off", "I", "II", "I + II"]
QUALITY = ["Draft 1×", "Good 2×", "Best 4×"]
SOURCES = [("ENV1", "#c9d44a"), ("ENV2", "#c9d44a"), ("LFO1", "#b48cf0"), ("LFO2", "#b48cf0"),
           ("VEL", "#6aa6f0"), ("RELVEL", "#6aa6f0"), ("KEY", "#6aa6f0"), ("RND", "#6aa6f0"),
           ("BEND", "#f07aa6"), ("PRESS", "#f07aa6"), ("SLIDE", "#f07aa6"), ("MW", "#8ccf5a"),
           ("AT", "#8ccf5a"), ("PB", "#8ccf5a"), ("EXPR", "#8ccf5a"), ("SUS", "#8ccf5a")]


# ------------------------------------------------------------------ the DSP's laws
def ladder_db(f, fc=FC, r=RESO, bc=BASS_COMP, tap=POLES, fs=FS):
    """va_response::magnitude_db for the Ladder: the bilinear-warped prototype,
    stage^tap / (1 + 4r·stage^4) × (1 + bass_comp·4r)."""
    g = math.tan(math.pi * min(fc, 0.4999 * fs) / fs)
    w = math.tan(math.pi * min(f, 0.4999 * fs) / fs) / g
    s_ = complex(0.0, w)
    k = 4.0 * min(r, 0.985)
    stage = 1.0 / (1.0 + s_)
    h = stage ** tap / (1.0 + k * stage ** 4) * (1.0 + bc * k)
    return 20.0 * math.log10(max(abs(h), 1e-6))


def bass_loss_db(r=RESO, bc=BASS_COMP):
    k = 4.0 * r
    return 20.0 * math.log10((1.0 + bc * k) / (1.0 + k))


def note_of(hz):
    names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
    m = 69 + 12 * math.log2(hz / 440.0)
    n = round(m)
    return f"{names[n % 12]}{n // 12 - 1} {round((m - n) * 100):+d} ct"


def card_trims():
    """Each card's three oscillators' tuning in cents (seed 1, condition 40 %): what the cards draw."""
    rnd = random.Random(1)
    return [[rnd.gauss(0, 3.2) for _ in range(3)] for _ in range(16)]


# ------------------------------------------------------------------ the same board in Spanish
LANG = "en"
ES = {"Voice cards": "Tarjetas de voz", "Filter": "Filtro", "Amp": "Amplitud", "Voice": "Voz", "Output": "Salida",
      "Ladder": "Escalera", "Cascade": "Cascada", "Diode": "Diodos", "SVF": "Variable", "Clean": "Limpio",
      "Rough": "Áspero", "Pushed": "Forzado", "Off": "No", "Draft 1×": "Borr. 1×", "Good 2×": "Buena 2×",
      "Best 4×": "Máx. 4×", "Re-roll all": "Sortear todas", "Calibrate": "Calibrar", "Condition": "Estado",
      "Cutoff": "Corte", "Resonance": "Resonancia", "Env amount": "Envolvente", "Drive": "Saturación",
      "Bass comp": "Comp. graves", "Key tracking": "Seguimiento", "Glide": "Portam.", "Unison": "Unísono",
      "Uni det": "Desafin.", "Attack": "Ataque", "Decay": "Caída", "Sustain": "Sost.", "Release": "Liber.",
      "Slope": "Pend.", "Mix": "Mezcla", "Gain": "Gan.", "Worn": "Usado", "Seed #1": "Semilla 1", "QUALITY": "CALIDAD",
      "cutoff": "corte", "the newest voice now": "la voz más nueva ahora", "bass −3.8 dB": "graves −3,8 dB",
      "resonance 62 %": "resonancia 62 %", "in": "ent", "CPU per voice": "CPU por voz", "2.21 % · 460 ns": "2,21 % · 460 ns",
      "bars: each card's three oscillators, in cents": "barras: los tres osciladores, en cents",
      "Circuit": "Circuito", "Brightness": "Brillo", "Modulation": "Modulación"}


def T(w):
    return ES.get(w, w) if LANG == "es" else w


def spanish(theme="slate"):
    """The board with the locale's Spanish: T() in the parts, the loose words swapped at the end."""
    global LANG
    LANG = "es"
    try:
        s = option_a(theme)
    finally:
        LANG = "en"
    import re
    s.body = [re.sub(r">([^<]+)</text>", lambda m: ">" + (ES.get(m.group(1)) or ES.get(m.group(1).capitalize(), "").upper()
                                                          * m.group(1).isupper() or m.group(1)) + "</text>", b) for b in s.body]
    return s


# ------------------------------------------------------------------ parts
def brushed(s, x, y, w, h, base, r=6):
    """Brushed metal (Material::Brushed): the plate, a sheen, fine horizontal grain."""
    s.rect(x, y, w, h, r, fill=s.lin([(0, mix(base, "#ffffff", 0.06)), (0.5, base), (1, mix(base, "#000000", 0.08))]))
    i = s.uid("br")
    rnd = random.Random(5)
    lines = "".join(f'<line x1="{x0:.0f}" y1="{yy:.1f}" x2="{x0 + ln:.0f}" y2="{yy:.1f}" stroke="{BRUSH}" '
                    f'stroke-width="0.5" opacity="{rnd.uniform(0.2, 1.0) * BRUSH_OP:.3f}"/>'
                    for yy, x0, ln in [(rnd.uniform(0, 60), rnd.uniform(-60, 200), rnd.uniform(60, 240))
                                       for _ in range(150)])
    s.defs.append(f'<pattern id="{i}" width="240" height="60" patternUnits="userSpaceOnUse">{lines}</pattern>')
    s.rect(x, y, w, h, r, fill=f"url(#{i})", op=0.9)


def legend(s, x, y, text, size=12, ink=None, track=0.12):
    """A screen-printed section name (Plate::Legend), orange capitals; returns its right end."""
    text = T(text)
    s.text(x, y, text, size, ink or LEGEND, SANS, 600, track=track, upper=True)
    return x + tw(text.upper(), size, SANS, 600, track)


def flow_arrow(s, x0, x1, y):
    """The printed line the sound follows, ending in an arrowhead."""
    s.line(x0, y, x1 - 7, y, PATH, 2)
    s.poly([(x1 - 9, y - 5), (x1, y), (x1 - 9, y + 5)], fill=PATH, closed=True)


def cap(s, cx, cy, r, v, default=0.0, ticks=11, ends=None, fs=11):
    """A machined cap (KnobShape::Cap): a dark knurled skirt with a lit rim, a silver cap, a dark
    index on the cap; the value an orange arc on a track round it; printed ticks."""
    if ticks:
        for i in range(ticks):
            a = ang(i / (ticks - 1))
            big = i in (0, ticks - 1)
            x0, y0 = pt(cx, cy, r + 8, a)
            x1, y1 = pt(cx, cy, r + (13 if big else 11), a)
            s.line(x0, y0, x1, y1, DIM, 1.2 if big else 0.9)
    if ends:
        for txt, a in ((ends[0], ang(0)), (ends[1], ang(1))):
            x, y = pt(cx, cy, r + 15, a)
            s.text(x, y + 13, txt, fs, DIM, SANS, 500, "end" if a < math.pi * 1.5 else "start")
    s.path(arc(cx, cy, r + 4, ang(0), ang(1)), stroke=TRACK, sw=3, extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 4, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    s.line(*pt(cx, cy, r + 7, ang(default)), *pt(cx, cy, r + 12.5, ang(default)), LABEL, 2.4, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.55))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.16)), (1, mix(SKIRT, "#000000", 0.3))]))
    s.circle(cx, cy, r - 0.8, fill="none", stroke=RIM, sw=1.6)
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.74, a)
        x1, y1 = pt(cx, cy, r - 2.2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.16), 0.7)
    cr = r * 0.62
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#f6f6f4"), (0.55, "#b4b2ae"), (1, "#6d6a66")], cx=0.38, cy=0.3, r=0.85))
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.12, a)
    x1, y1 = pt(cx, cy, cr * 0.92, a)
    s.line(x0, y0, x1, y1, "#1a1715", max(1.8, r * 0.085))


def well(s, x, y, w, h=20, r=3):
    s.rect(x, y, w, h, r, fill=WELL)
    s.rect(x + 0.5, y + 0.5, w - 1, h - 1, r, fill="none", stroke=WELL_EDGE, sw=1, op=0.6)
    s.line(x + r, y + h - 0.4, x + w - r, y + h - 0.4, "#ffffff", 0.8, op=0.10)


def vwell(s, cx, y, value, unit, w=None, size=12, h=20):
    vw = tw(value, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    w = w or max(56, vw + uw + 18)
    well(s, cx - w / 2, y, w, h)
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y + h / 2 + 4.3, value, size, INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y + h / 2 + 4.3, unit, 11, UNIT_INK, SANS, 500)


def cell(s, cx, top, label, r, v, value, unit, default=0.0, ends=None, size=11.5, ticks=11):
    """Label (printed, light), the cap, its value in a well."""
    label = T(label)
    s.text(cx, top, label, size, LABEL, SANS, 600, "middle", track=0.06, upper=True)
    cy = top + 14 + r + 4
    cap(s, cx, cy, r, v, default, ticks=ticks, ends=ends)
    vwell(s, cx, cy + r + 12, value, unit)
    return cy


def rocker(s, x, y, w, h, words, chosen, size=11.5):
    """A row of rockers (SwitchShape::Rocker): each a small key in a recess, the chosen one pressed
    with an orange lamp line along its top."""
    s.rect(x, y, w, h, 4, fill=mix(PANEL, "#000000", 0.35 if THEME != "paper" else 0.12), stroke=EDGE, sw=0.8)
    n = len(words)
    cw = (w - 4) / n
    for i, wd in enumerate(map(T, words)):
        kx = x + 2 + i * cw
        on = i == chosen
        top = mix(KEY_ON if on else KEY, "#ffffff", 0.10)
        s.rect(kx + 1, y + 2, cw - 2, h - 4, 3, fill=s.lin([(0, top), (1, mix(KEY_ON if on else KEY, "#000000", 0.18))]))
        if on:
            s.rect(kx + 5, y + 4, cw - 10, 2.2, 1, fill=ACC)
        s.text(kx + cw / 2, y + h / 2 + size * 0.38 + (1 if on else 0), wd, size,
               INK if on else DIM, SANS, 600 if on else 500, "middle")


def key(s, x, y, w, h, word, size=11.5):
    """A push key with a short throw (the panel's), its word in light capitals."""
    s.rect(x, y + 1.5, w, h, 4, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.12)), (1, mix(KEY, "#000000", 0.15))]),
           stroke=EDGE, sw=0.8)
    s.text(x + w / 2, y + h / 2 + size * 0.36, T(word), size, LABEL, SANS, 600, "middle", track=0.06, upper=True)


def scope(s, x, y, w, h, r=5):
    """The scope (Display::Scope): a bezel, a dark warm glass, its graticule laid by the caller."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill=mix(EDGE, "#000000", 0.3))
    s.rect(x - 1.5, y - 1.5, w + 3, h + 3, r + 1, fill="none", stroke=mix(PANEL, "#ffffff", 0.18), sw=0.8, op=0.6)
    s.rect(x, y, w, h, r, fill=s.lin([(0, SCOPE_HI), (1, SCOPE_LO)]))
    s.rect(x, y, w, h * 0.45, r, fill=s.lin([(0, "#ffffff", 0.035), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ the three scopes
VOX, FIL, AMP = (20, 70, 248, 192), (280, 70, 412, 192), (704, 70, 316, 192)


def voice_cards(s):
    """The sixteen voice cards: raised on the scope's ground, a lamp by the amplifier's envelope,
    the key it plays, its number, and its three oscillators' tuning as bars round a centre line."""
    x, y, w, h = VOX
    scope(s, x, y, w, h)
    trims = card_trims()
    gx, gy, gap = x + 8, y + 8, 5
    cw, ch = (w - 16 - 3 * gap) / 4, (h - 16 - 3 * gap) / 4
    for i in range(16):
        cx, cy = gx + (i % 4) * (cw + gap), gy + (i // 4) * (ch + gap)
        on = (i + 1) in SOUNDING
        s.rect(cx, cy, cw, ch, 3, fill=s.lin([(0, CARD_HI), (1, CARD_LO)]), stroke=ACC if on else "#31474e",
               sw=1.2 if on else 0.8)
        lx, ly = cx + 9, cy + 11
        if on:
            if GLOW:
                s.circle(lx, ly, 8, fill=s.rad([(0, ACC, 0.55), (1, ACC, 0)]))
            s.circle(lx, ly, 3.4, fill=s.rad([(0, "#fff0dd"), (0.45, ACC), (1, "#8a4a14")]))
            s.text(cx + 17, cy + 15, SOUNDING[i + 1], 12, S_INK, MONO, 600)
        else:
            s.circle(lx, ly, 3.2, fill="#3c565e")
        s.text(cx + cw - 5, cy + 15, str(i + 1), 11, S_INK if on else S_DIM, MONO, 500, "end")
        by = cy + ch - 11
        s.line(cx + 8, by, cx + cw - 8, by, "#4a656d", 0.8)
        data_open(s)
        for k, c in enumerate(trims[i]):
            bx = cx + 14 + k * (cw - 28) / 2
            hh = max(1.2, min(8, abs(c) * 1.3))
            s.rect(bx - 2.5, by - hh if c > 0 else by, 5, hh, 0.8, fill=ACC2 if on else "#a88a3a")
        data_close(s)


F_LO, F_HI, DB_HI, DB_LO = 20.0, 20000.0, 24.0, -48.0
PX0, PX1, PY0, PY1 = 328, 682, 82, 238


def fx(f):
    return PX0 + (PX1 - PX0) * math.log(f / F_LO) / math.log(F_HI / F_LO)


def fy(db):
    return PY0 + (PY1 - PY0) * (DB_HI - max(DB_LO, min(DB_HI, db))) / (DB_HI - DB_LO)


def filter_scope(s, full=True):
    x, y, w, h = FIL
    scope(s, x, y, w, h)
    for db in range(24, -49, -12):
        yy = fy(db)
        s.line(PX0, yy, PX1, yy, GRAT_HI if db == 0 else GRAT, 1 if db == 0 else 0.8)
        s.text(PX0 - 6, yy + 4, f"{db:+d}".replace("-", "−") if db else "0", 11, S_DIM, MONO, 500, "end")
    for f in (20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000):
        xx = fx(f)
        s.line(xx, PY0, xx, PY1, GRAT, 0.8)
        if f in (50, 100, 200, 500, 1000, 2000, 5000, 10000):
            lab = f"{f // 1000}k" if f >= 1000 else str(f)
            s.text(xx, y + h - 6, lab, 11, S_DIM, MONO, 500, "middle")
    for k in range(41):  # the scope's ticked axis along 0 dB
        xx = PX0 + (PX1 - PX0) * k / 40
        s.line(xx, fy(0) - 2, xx, fy(0) + 2, GRAT_HI, 0.8)
    s.text(PX0 - 6, y + h - 6, "Hz", 11, S_DIM, SANS, 500, "end")
    # the level going in: a slim meter at the scope's left edge
    mx, my0, my1 = x + 9, PY0, PY1
    for k in (0, 5.5):
        s.rect(mx - 2 + k, my0 + 5, 4.5, my1 - my0 - 5, 1, fill="#05090b")
    s.rect(mx - 2, my0, 10, 3.4, 0.8, fill="#ff5a48")
    s.text(mx + 3, y + h - 6, "in", 11, S_DIM, SANS, 500, "middle")
    data_open(s)
    lv = 0.94
    for k in (0, 5.5):
        s.rect(mx - 2 + k, my1 - (my1 - my0) * lv, 4.5, (my1 - my0) * lv, 1,
               fill=s.lin([(0, "#f5b13d"), (0.3, "#8ccf5a"), (1, "#4fc07a")]))
    pts = []
    n = 220
    for i in range(n + 1):
        f = F_LO * (F_HI / F_LO) ** (i / n)
        db = ladder_db(f)
        if db < DB_LO:  # end exactly where it crosses the floor
            pf = F_LO * (F_HI / F_LO) ** ((i - 1) / n)
            pd = ladder_db(pf)
            u = (pd - DB_LO) / (pd - db)
            pts.append((fx(pf) + (fx(f) - fx(pf)) * u, fy(DB_LO)))
            break
        pts.append((fx(f), fy(db)))
    s.path("M" + f"{PX0},{PY1} L" + " L".join(f"{a:.2f},{b:.2f}" for a, b in pts) + f" L{pts[-1][0]:.2f},{PY1} Z",
           fill=s.lin([(0, CURVE, 0.26), (1, CURVE, 0.05)]))
    if GLOW:
        s.poly(pts, stroke=CURVE, sw=7, op=0.18)
    s.poly(pts, stroke=CURVE, sw=2.2)
    cx, cy = fx(FC), fy(ladder_db(FC))
    s.line(cx, PY0, cx, PY1, CURVE, 1, op=0.55, dash="3 4")
    lx, ly = fx(LIVE_FC), fy(ladder_db(LIVE_FC))
    s.circle(lx, ly, 5, fill=SCOPE_LO, stroke=S_INK, sw=1.8)
    # the bass a four-pole loses at this resonance, from 0 dB to the passband
    bx, b0, b1 = fx(26), fy(0), fy(ladder_db(26))
    s.line(bx, b0, bx, b1, S_INK, 1.4)
    s.line(bx - 4, b0, bx + 4, b0, S_INK, 1.2)
    s.line(bx - 4, b1, bx + 4, b1, S_INK, 1.2)
    s.circle(cx, cy, 8, fill=CURVE, stroke="#fff0dd", sw=1.6)
    data_close(s)
    s.text(fx(26) + 9, fy(0) + 24, f"bass {bass_loss_db():.1f} dB".replace("-", "−"), 11.5, S_INK, SANS, 500)
    # the readout, in the free corner over the slope
    if not full:
        return
    s.text(PX1 - 6, PY0 + 14, "1.40 kHz", 14, S_INK, MONO, 600, "end")
    s.text(PX1 - 6, PY0 + 30, note_of(FC), 11.5, S_DIM, MONO, 500, "end")
    s.text(PX1 - 6, PY0 + 45, "resonance 62 %", 11.5, S_DIM, SANS, 500, "end")
    # what the two marks are
    ky = PY0 + 14
    s.circle(PX0 + 14, ky - 4, 5, fill=CURVE, stroke="#fff0dd", sw=1.4)
    s.text(PX0 + 25, ky, "cutoff", 11.5, S_DIM, SANS, 500)
    kx = PX0 + 25 + tw(T("cutoff"), 11.5, SANS, 500) + 18
    s.circle(kx, ky - 4, 4.4, fill=SCOPE_LO, stroke=S_INK, sw=1.6)
    s.text(kx + 11, ky, "the newest voice now", 11.5, S_DIM, SANS, 500)


AT, DT, SL, RT = 2.0, 200.0, 0.80, 250.0


def amp_scope(s):
    """The amplifier's envelope from its four times: the attack a line, the decay and the release
    exponentials (fast then slow, as the DSP's), the sustain held; time on a square-root scale."""
    x, y, w, h = AMP
    scope(s, x, y, w, h)
    X0, X1, Y0, Y1 = x + 14, x + w - 14, y + 16, y + h - 26
    k = 5.4
    a_w, d_w, held, r_w = math.sqrt(AT) * k, math.sqrt(DT) * k, 60.0, math.sqrt(RT) * k
    total = a_w + d_w + held + r_w
    sx = (X1 - X0) / total
    a_w, d_w, held, r_w = (v * sx for v in (a_w, d_w, held, r_w))
    for i in range(5):
        yy = Y0 + (Y1 - Y0) * i / 4
        s.line(X0, yy, X1, yy, GRAT_HI if i == 4 else GRAT, 0.8)
    marks = [X0, X0 + a_w, X0 + a_w + d_w, X0 + a_w + d_w + held, X1]
    for xx in marks:
        s.line(xx, Y0, xx, Y1, GRAT, 0.8)
    ys = Y1 - (Y1 - Y0) * SL
    pts = [(X0, Y1), (X0 + a_w, Y0)]
    for i in range(1, 25):
        t = i / 24
        pts.append((X0 + a_w + d_w * t, ys + (Y0 - ys) * math.exp(-4 * t)))
    pts.append((marks[3], ys))
    for i in range(1, 25):
        t = i / 24
        pts.append((marks[3] + r_w * t, Y1 - (Y1 - ys) * math.exp(-4 * t)))
    data_open(s)
    s.path("M" + " L".join(f"{a:.2f},{b:.2f}" for a, b in pts) + f" L{X1:.2f},{Y1:.2f} Z",
           fill=s.lin([(0, CURVE, 0.24), (1, CURVE, 0.05)]))
    if GLOW:
        s.poly(pts, stroke=CURVE, sw=7, op=0.18)
    s.poly(pts, stroke=CURVE, sw=2.2)
    for i, (px, py) in enumerate([(marks[1], Y0), (marks[2], ys), (marks[3], ys)]):
        s.circle(px, py, 4.2, fill=SCOPE_LO, stroke="#fff0dd", sw=1.6)
    data_close(s)
    for xa, xb, wd in ((marks[0], marks[1], "A"), (marks[1], marks[2], "D"), (marks[2], marks[3], "S"),
                       (marks[3], marks[4], "R")):
        s.text((xa + xb) / 2, y + h - 8, wd, 11.5, S_DIM, MONO, 500, "middle")


# ------------------------------------------------------------------ the panel
# The deck: two rows on one grid. Row 1 the condition, the heroes and the envelope; row 2 (its labels
# at R2) the voice, the filter's four, the chorus and the output.
R1, R2 = 296, 434


def deck_voices(s):
    s.text(20, 280, T("bars: each card's three oscillators, in cents"), 11, DIM, SANS, 500)
    s.text(58, R1 - 1, "CONDITION", 11.5, LABEL, SANS, 600, "middle", track=0.06)
    cap(s, 58, 333, 20, *TURN["cond"])
    vwell(s, 58, 365, "40", "%")
    s.text(104, 318, "Worn", 14, LEGEND, SANS, 600)
    s.text(104, 336, "Seed #1", 12, DIM, SANS, 500)
    key(s, 160, 302, 108, 24, "Re-roll all")
    key(s, 160, 334, 108, 24, "Calibrate")
    x = legend(s, 20, 412, "Voice")
    s.line(x + 8, 408, 268, 408, RULE, 1)
    for cx, lab, k, val, unit in ((58, "Glide", "glide", "1", "ms"), (144, "Unison", "stack", "2", ""),
                                  (230, "Uni det", "det", "+10", "ct")):
        cell(s, cx, R2, lab, 20, TURN[k][0], val, unit, TURN[k][1])


def deck_filter(s):
    """The heroes flank the filter's two choices; its four other knobs run under them."""
    hero = T("Cutoff").upper(), T("Resonance").upper()
    for cx, word, k, val, unit in ((344, hero[0], "cutoff", "1.40", "kHz"), (628, hero[1], "reso", "62", "%")):
        s.text(cx, R1 - 2, word, 12.5, LABEL, SANS, 600, "middle", track=0.08)
        cap(s, cx, 347, 38, *TURN[k])
        vwell(s, cx, 395, val, unit, w=92, size=13.5, h=22)
    s.path(arc(344, 347, 38 + 8.5, ang(TURN["cutoff"][0]), ang(0.80)), stroke=MOD_HUE if THEME != "paper" else
           mix(MOD_HUE, "#000000", 0.35), sw=2, extra=' stroke-linecap="round"')
    s.text(486, 312, "SLOPE", 11.5, LABEL, SANS, 600, "middle", track=0.06)
    rocker(s, 400, 320, 172, 24, SLOPES, 3, size=11)
    s.text(486, 371, "CIRCUIT", 11.5, LABEL, SANS, 600, "middle", track=0.06)
    rocker(s, 400, 379, 172, 24, CIRCUITS, 0)
    for cx, lab, k, val, unit in ((331, "Env amount", "env", "+2.5", "oct"), (434, "Drive", "drive", "+0.0", "dB"),
                                  (537, "Bass comp", "bass", "50", "%"), (640, "Key tracking", "key", "50", "%")):
        cell(s, cx, R2, lab, 20, TURN[k][0], val, unit, TURN[k][1])


def rocker_col(s, x, y, w, words, chosen, per=1, h=24):
    """The same rockers stacked, `per` to a row, in one recess."""
    rows = math.ceil(len(words) / per)
    s.rect(x, y, w, rows * h + 4, 4, fill=mix(PANEL, "#000000", 0.35 if THEME != "paper" else 0.12), stroke=EDGE, sw=0.8)
    cw = (w - 4) / per
    for i, wd in enumerate(map(T, words)):
        kx, ky, on = x + 2 + (i % per) * cw, y + 2 + (i // per) * h, i == chosen
        s.rect(kx + 1, ky + 1, cw - 2, h - 2, 3, fill=s.lin([(0, mix(KEY_ON if on else KEY, "#ffffff", 0.10)),
                                                             (1, mix(KEY_ON if on else KEY, "#000000", 0.18))]))
        if on:
            s.rect(kx + 5, ky + 3, cw - 10, 2.2, 1, fill=ACC)
        s.text(kx + cw / 2, ky + h / 2 + 4.8, wd, 11.5, INK if on else DIM, SANS, 600 if on else 500, "middle")


def deck_right(s):
    for cx, lab, k, val, unit in ((743, "Attack", "a", "2.0", "ms"), (822, "Decay", "d", "200", "ms"),
                                  (901, "Sustain", "s", "80", "%"), (980, "Release", "r", "250", "ms")):
        cell(s, cx, R1 - 1, lab, 20, TURN[k][0], val, unit, TURN[k][1])
    # the end of the chain: the path comes back along the row and enters the chorus, then the output
    x = legend(s, 716, 412, "Chorus")
    flow_arrow(s, x + 6, 868, 408)
    rocker_col(s, 704, 432, 84, CHORUS, 1, per=2, h=28)
    cell(s, 826, R2, "Mix", 20, TURN["mix"][0], "50", "%", TURN["mix"][1])
    x = legend(s, 874, 412, "Output")
    s.line(x + 8, 408, 1020, 408, RULE, 1)
    s.text(874, 428, "QUALITY", 11, DIM, SANS, 600, track=0.06)
    rocker_col(s, 874, 433, 80, QUALITY, 1, h=19)
    s.text(874, 508, "CPU per voice", 11, DIM, SANS, 500)
    s.text(874, 521, "2.21 % · 460 ns", 11, DIM, SANS, 500)
    cell(s, 988, R2, "Gain", 20, TURN["gain"][0], "+0.0", "dB", TURN["gain"][1])


def dots(s, x, y):
    """The section's ⋯ menu: three round dots (the font's glyph read as dashes)."""
    for k in range(3):
        s.circle(x + 2 + k * 6, y, 1.8, fill=DIM)


def bottom(s):
    """The instrument's own band: the macro (Brightness) and the sixteen Modulation sources."""
    for x0, x1 in ((8, 200), (206, 1032)):
        s.rect(x0, 535.5, x1 - x0, 56, 5, fill="#000", op=SHADE)
        s.rect(x0, 534, x1 - x0, 56, 5, fill=s.lin([(0, mix(BAND, "#ffffff", 0.05)), (1, BAND)]), stroke=EDGE, sw=0.8)
    s.text(20, 554, "Macros", 12.5, LABEL, SANS, 600, track=0.04)
    dots(s, 20, 572)
    cap(s, 100, 562, 20, 0.0, ticks=0)
    s.text(128, 560, "Brightness", 11.5, LABEL, SANS, 600)
    s.text(128, 577, "0 %", 12, INK, MONO, 500)
    s.text(218, 554, "Modulation", 12.5, LABEL, SANS, 600, track=0.04)
    dots(s, 218, 572)
    x0, cw = 322, (1024 - 322) / 8
    for i, (name, hue) in enumerate(SOURCES):
        cx, cy = x0 + (i % 8) * cw, 540 + (i // 8) * 25
        s.rect(cx, cy, cw - 6, 21, 3, fill=s.lin([(0, mix(KEY, "#ffffff", 0.08)), (1, mix(KEY, "#000000", 0.12))]),
               stroke=EDGE, sw=0.8)
        s.rect(cx + 4, cy + 4, 2.6, 13, 1, fill=hue if THEME != "paper" else mix(hue, "#000000", 0.45))
        s.text(cx + 12, cy + 15, name, 11.5, INK, COND, 600, track=0.02)


def keyboard(s, y=600, h=52, lo=36, n_white=36, x0=8, x1=1032):
    s.rect(x0, y, x1 - x0, h, 5, fill=mix(CASE, "#000000", 0.25) if THEME != "paper" else "#cdbfb5")
    s.rect(x0 + 4, y + 2, x1 - x0 - 8, 3, 1, fill=FELT)
    ky, kh = y + 5, h - 8
    wk = (x1 - x0 - 8) / n_white
    whites = [0, 2, 4, 5, 7, 9, 11]
    for i in range(n_white):
        x = x0 + 4 + i * wk
        k = lo + i // 7 * 12 + whites[i % 7]
        on = k in LIT_KEYS
        fill = s.lin([(0, mix(ACC, "#ffffff", 0.35)), (1, ACC)]) if on else \
            s.lin([(0, KEY_W), (1, mix(KEY_W, "#000000", 0.08))])
        s.rect(x + 0.5, ky, wk - 1, kh, 2, fill=fill)
    for i in range(n_white - 1):
        if i % 7 in (2, 6):
            continue
        x = x0 + 4 + (i + 1) * wk - wk * 0.3
        s.rect(x, ky, wk * 0.6, kh * 0.6, 1.5, fill=s.lin([(0, mix(KEY_B, "#ffffff", 0.2)), (1, KEY_B)]))
    for i in range(0, n_white, 7):
        k = lo + i // 7 * 12
        s.text(x0 + 8 + i * wk, ky + kh - 5, f"C{k // 12 - 1}", 11, "#2a1c12" if k in LIT_KEYS else "#5a4a40",
               SANS, 600 if k in LIT_KEYS else 500)


def panel_a(s):
    brushed(s, 8, 34, 1024, 494, PANEL, r=6)
    s.rect(8, 34, 1024, 494, 6, fill="none", stroke=EDGE, sw=1)
    for x, y in ((17, 43), (1023, 43), (17, 521), (1023, 521)):
        screw(s, x, y, 3.4)


# ------------------------------------------------------------------ A
def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=CASE)
    panel_a(s)
    x = legend(s, 34, 57, "Voice cards")
    flow_arrow(s, x + 8, 276, 53)
    x = legend(s, 284, 57, "Filter")
    s.line(x + 8, 53, 358, 53, PATH, 2)
    rocker(s, 358, 41, 322, 22, MODELS, 0, size=11)
    flow_arrow(s, 683, 703, 53)
    x = legend(s, 709, 57, "Amp")
    # past the amplifier the path turns down the right edge, back under the envelope and into the chorus
    s.path(f"M{x + 8},53 L1022,53 Q1027,53 1027,58 L1027,387 Q1027,392 1022,392 L703,392 Q698,392 698,397 "
           f"L698,403 Q698,408 703,408", stroke=PATH, sw=2)
    s.poly([(703, 403), (712, 408), (703, 413)], fill=PATH, closed=True)
    voice_cards(s)
    filter_scope(s)
    amp_scope(s)
    deck_voices(s)
    deck_filter(s)
    deck_right(s)
    bottom(s)
    keyboard(s)
    return s


# ------------------------------------------------------------------ B
def jack(s, cx, cy, word, up=True):
    s.circle(cx, cy, 9, fill=s.rad([(0, "#d9d4cd"), (0.7, "#8f8a83"), (1, "#5a5650")], cx=0.4, cy=0.35))
    s.circle(cx, cy, 5, fill="#0c0908")
    s.text(cx - 15, cy + 4, word, 11, DIM, SANS, 500, "end")


def cord(s, x0, y0, x1, y1, sag=60):
    """A patch cord: a hanging curve, its shadow and a highlight along it."""
    mx = (x0 + x1) / 2
    d = f"M{x0:.1f},{y0:.1f} C{x0 + (x1 - x0) * 0.2:.1f},{y0 + sag:.1f} {x1 - (x1 - x0) * 0.2:.1f},{y1 + sag:.1f} {x1:.1f},{y1:.1f}"
    s.path(d, stroke="#000", sw=9, op=0.35)
    s.path(d, stroke=mix(ACC, "#000000", 0.12), sw=7)
    s.path(d, stroke=mix(ACC, "#ffffff", 0.35), sw=2, op=0.6)


def option_b():
    use("slate")
    s = frame(UNIT, CASE, theme="slate", header=HEAD, footer=FOOT)
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=CASE)
    panel_a(s)
    mods = [("Voice cards", 16, 270), ("Filter", 294, 330), ("Amp", 632, 170), ("Chorus", 810, 100), ("Output", 918, 106)]
    for name, x, w in mods:
        s.rect(x, 44, w, 432, 6, fill=s.lin([(0, mix(PANEL, "#ffffff", 0.05)), (1, mix(PANEL, "#000000", 0.06))]),
               stroke=EDGE, sw=1)
        legend(s, x + 12, 64, name)
    # voice cards module
    global VOX, FIL, AMP, PX0, PX1, PY0, PY1
    keep = (VOX, FIL, AMP, PX0, PX1, PY0, PY1)
    VOX = (26, 74, 250, 170)
    voice_cards(s)
    s.text(64, 268, "CONDITION", 11.5, LABEL, SANS, 600, "middle", track=0.06)
    cap(s, 64, 304, 18, 0.40)
    vwell(s, 64, 334, "40", "%")
    s.text(110, 284, "Worn", 14, LEGEND, SANS, 600)
    key(s, 176, 268, 100, 24, "Re-roll all")
    key(s, 176, 300, 100, 24, "Calibrate")
    for cx, lab, v, val, unit, dflt in ((64, "Glide", 0.05, "1", "ms", 0.0), (150, "Unison", 1 / 7, "2", "", 0.0),
                                        (236, "Uni det", 0.55, "+10", "ct", 0.5)):
        cell(s, cx, 374, lab, 18, v, val, unit, dflt)
    # filter module
    FIL = (302, 74, 314, 140)
    PX0, PX1, PY0, PY1 = 344, 606, 84, 192
    filter_scope(s, full=False)
    rocker(s, 302, 222, 314, 22, MODELS, 0)
    cap(s, 352, 300, 34, math.log(FC / 20) / math.log(1000))
    s.text(352, 254, "CUTOFF", 12, LABEL, SANS, 600, "middle", track=0.08)
    vwell(s, 352, 346, "1.40", "kHz", w=88)
    cap(s, 566, 300, 34, RESO)
    s.text(566, 254, "RESONANCE", 12, LABEL, SANS, 600, "middle", track=0.08)
    vwell(s, 566, 346, "62", "%", w=88)
    cell(s, 459, 262, "Env amount", 18, *TURN["env"][:1], "+2.5", "oct", TURN["env"][1])
    for cx, lab, v, val, unit in ((352, "Bass comp", 0.5, "50", "%"), (459, "Drive", 0.5, "0.0", "dB"),
                                  (566, "Key tracking", 0.5, "50", "%")):
        cell(s, cx, 384, lab, 18, v, val, unit, 0.5 if lab == "Drive" else 0.0, ticks=0)
    # amp module
    AMP = (640, 74, 154, 130)
    amp_scope(s)
    for i, (lab, v, val, unit) in enumerate((("Attack", 0.12, "2.0", "ms"), ("Decay", 0.45, "200", "ms"),
                                             ("Sustain", 0.80, "80", "%"), ("Release", 0.48, "250", "ms"))):
        cell(s, 677 + (i % 2) * 80, 226 + (i // 2) * 106, lab, 18, v, val, unit)
    # chorus + output modules
    for i, wd in enumerate(CHORUS):
        rocker(s, 822, 76 + i * 28, 76, 24, [wd], 0 if i == 1 else 9)
    cell(s, 860, 210, "Mix", 20, 0.5, "50", "%")
    for i, wd in enumerate(QUALITY):
        rocker(s, 928, 76 + i * 28, 86, 24, [wd], 0 if i == 1 else 9)
    cell(s, 971, 210, "Gain", 20, 0.5, "0.0", "dB", 0.5)
    # the bay: jacks and the cords in the order of the sound
    for cx, wd in ((90, "out"), (330, "in"), (580, "out"), (660, "in"), (770, "out"), (835, "in"), (885, "out"), (960, "in")):
        jack(s, cx, 494, wd)
    for a, b in ((90, 330), (580, 660), (770, 835), (885, 960)):
        cord(s, a, 494, b, 494, sag=36 if b - a > 100 else 32)
    VOX, FIL, AMP, PX0, PX1, PY0, PY1 = keep
    bottom(s)
    keyboard(s)
    return s


def pairs():
    p_lo, p_hi = mix(PANEL, "#000000", 0.08), mix(PANEL, "#ffffff", 0.06)
    key_g = mix(KEY, "#ffffff", 0.05)
    out = [
        ("legend on panel (light end)", LEGEND, p_hi, "text"), ("legend on panel (dark end)", LEGEND, p_lo, "text"),
        ("label on panel", LABEL, p_hi, "text"), ("dim word on panel", DIM, p_hi, "text"),
        ("value in well", INK, WELL, "text"), ("unit in well", UNIT_INK, WELL, "text"),
        ("rocker word off", DIM, mix(KEY, "#ffffff", 0.1), "text"),
        ("rocker word chosen", INK, mix(KEY_ON, "#ffffff", 0.1), "text"),
        ("key word", LABEL, mix(KEY, "#ffffff", 0.12), "text"), ("source name", INK, key_g, "text"),
        ("macro label on band", LABEL, mix(BAND, "#ffffff", 0.05), "text"),
        ("scope words", S_INK, SCOPE_HI, "text"), ("scope axis", S_DIM, SCOPE_HI, "text"),
        ("card number", S_DIM, CARD_HI, "text"), ("card key", S_INK, CARD_HI, "text"),
        ("curve on scope", CURVE, SCOPE_LO, "ui"), ("live voice ring", S_INK, SCOPE_LO, "ui"),
        ("lit card edge", ACC, CARD_LO, "ui"), ("tuning bars", ACC2, CARD_LO, "ui"),
        ("quiet bars", "#a88a3a", CARD_LO, "ui"),
        ("default notch", LABEL, PANEL, "ui"), ("clip lamp", "#ff5a48", SCOPE_HI, "ui"),
        ("knob rim on panel", RIM, PANEL, "ui"), ("knob arc on panel", ACC, PANEL, "ui"),
        ("modulation ring", MOD_HUE if THEME != "paper" else mix(MOD_HUE, "#000000", 0.35), PANEL, "ui"),
        ("rocker lamp line", ACC, mix(KEY_ON, "#ffffff", 0.1), "ui"),
        ("printed path on panel", PATH, PANEL, "decor"), ("track on panel", TRACK, PANEL, "decor"),
        ("lit key label", "#2a1c12", mix(ACC, "#ffffff", 0.12), "text"),
        ("white key label", "#5a4a40", mix(KEY_W, "#000000", 0.05), "text"),
    ]
    for name, hue in SOURCES[:1] + SOURCES[2:3] + SOURCES[4:5] + SOURCES[8:9] + SOURCES[11:12]:
        out.append((f"source hue {name}", hue if THEME != "paper" else mix(hue, "#000000", 0.45), key_g, "ui"))
    return out


TEXT = dict(
    hoy_es="El filtro y las tarjetas de voz se ven bien, pero todo va en seis tarjetas genéricas con perillas iguales: "
           "ni el corte ni la resonancia mandan, nada dice qué camino sigue el sonido y la envolvente no se ve.",
    piel_es="Se conserva: el panel de metal cepillado color carbón cálido, las leyendas serigrafiadas en naranja, las "
            "perillas de tapa torneada, los basculantes, la retícula de osciloscopio y los tornillos.",
    A_es="Un solo panel, sin tarjetas, como se serigrafiaba un polifónico de los setenta: una línea naranja impresa "
         "sigue el sonido — tarjetas de voz, filtro, amplitud — y vuelve bajo la envolvente hasta el chorus y la "
         "salida. Sobre ella, tres osciloscopios: las dieciséis tarjetas de voz (piloto, nota y afinación de sus tres "
         "osciladores), la respuesta del filtro calculada con la ley del DSP (el corte es el asa; un anillo marca el "
         "corte de la voz más nueva; se ve cuánto grave pierde) y la envolvente de amplitud. Debajo de cada uno, sus "
         "controles; Corte y Resonancia son los protagonistas.",
    B_es="Cinco módulos (voces, filtro, amplitud, chorus, salida) unidos por latiguillos naranjas, cada uno con sus "
         "perillas; la curva del filtro, pequeña en su módulo.",
    why_es="A dice el camino del sonido con una línea y deja el filtro grande; en B los latiguillos no se pueden mover "
           "(el orden es fijo), así que prometen algo que el sinte no hace, y la curva queda pequeña.",
    fault_en="the filter and the cards are sound, but six generic cards of equal knobs: neither Cutoff nor Resonance "
             "leads, nothing says the path the sound takes, and the envelope is not drawn",
    A_en="«Chain»: one brushed panel with no cards, printed as a 70s polysynth's: an orange path runs from VOICE CARDS "
         "through FILTER and AMP, turns back under the envelope and ends in CHORUS and OUTPUT; three scopes on it — the "
         "sixteen voice cards (lamp, key, their three oscillators' tuning), the filter's response from the DSP's law "
         "(the cutoff its handle, the newest voice's cutoff a ring, the bass it loses measured), the amplifier's "
         "envelope — and under each its own controls; Cutoff and Resonance the heroes",
    B_en="«Patch cords»: five modules joined by orange cords, each with its knobs; the filter's curve small",
    why_en="A says the path in one printed line and keeps the filter large; B's cords cannot be moved (the order is "
           "fixed), so they promise what the synth does not do, and its curve is small",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 3), score=7.6,
         changed=["First board: one panel, three scopes over their controls, Cutoff and Resonance at 76 px"],
         still=["the brushed grain read as corrugated iron; the path hardly visible; Gain ran past the panel's edge",
                "the curve drawn along the floor past 6.5 kHz; small knobs exactly 36 px"]),
    dict(n=2, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["the path printed in orange, 2 px, turning down the right edge into Chorus and Output — the "
                  "silhouette; the grain fine and faint; the curve stops at the floor",
                  "contrast: the panel darker, the legend lighter (Slate 4.1 → over 4.5:1), the knob rims 3:1, Paper's "
                  "legend and source hues darker"],
         still=["every knob drawn at a guessed angle", "the cards' bars unexplained",
                "ticks of the inline knobs touched the rockers", "Spanish not drawn"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every knob at its real turn and default (inst/analog.rs ranges): an arc only where the value has "
                  "left its default, as the kit; the modulation ring on the cutoff kept (the Brightness macro's)",
                  "small knobs 36 → 38–40 px; the inline Mix and Gain without ticks, clear of their rockers",
                  "the bars named under their scope; the whole board drawn in Spanish (calor-A-es), nothing collides",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the rest "
                  "38–40; densest 200 × 200: 40 items at (760,358), Chorus and Output with their two rocker rows and "
                  "four envelope wells, against a median of 16 — all today's controls, earned"],
         still=["the macro knob was 36 px (now 40)"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Own review, trying to withdraw the 10: inventory against analog.rs play() — model, cutoff, "
                  "resonance, env, drive, bass comp, key, slope, circuit, condition with its word and seed, re-roll, "
                  "calibrate, the four amp times, glide, unison, detune, chorus and mix, quality with its CPU line, "
                  "gain, the macro, sixteen sources, the keyboard: all on A",
                  "pictures against the law: the passband at −3.8 dB is bass_loss_db(62 %, 50 %); the peak and the "
                  "24 dB slope are va_response's ladder"],
         still=["for the code: with SVF the Slope rockers become the morph's middle, with Sallen-Key they go (as "
                "today); new short Spanish strings needed for Decay…Release, Glide and Detune (Sost., Liber., "
                "Portam., Desafin.) and for the quality words; the legend lines «bars: …» and «the newest voice now» "
                "are new strings; Night's bloom with the kit's glow rings"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["From the 200 % crops: the curve ends exactly where it crosses the floor (it had a hook); the "
                  "readout's last line lifted off the 0 dB line; re-measured in three themes, the numbers of pass 3"],
         still=["nothing more known on the board; for the code: with SVF the Slope rockers become the morph's middle, "
                "with Sallen-Key they go (as today); new short Spanish strings (Sost., Liber., Portam., Desafin., the "
                "quality words), «bars: …» and «the newest voice now» new in both languages; Night's bloom with the "
                "kit's glow rings"]),
    dict(n=6, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["Review (the coordinator, 2026-12-21) — pass 5's 10 withdrawn: Chorus and Output squeezed into the "
                  "lower right corner while the panel stood empty under both heroes; Mix and Gain named at the side; "
                  "the Macros and Modulation menus drawn as dashes"],
         still=["give the end of the chain room", "one way to name a knob", "round dots"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["The deck on two rows across the panel: Condition, the heroes and the envelope; under them the "
                  "voice, the filter's four knobs, the chorus and the output, one pitch per section",
                  "the heroes flank Slope and Circuit, so nothing stands empty; the amplifier's column 260 → 316 px",
                  "Chorus and Output side by side, about 150 px each: Mix and Gain with their name above and their value in "
                  "a well; the printed path comes back under the envelope and enters them in the sound's order",
                  "the menus as three round dots; every small knob 40 px; the screws clear of the wells",
                  "measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the rest "
                  "40; densest 200 × 200: 40 items at (720,358), the envelope's wells over Chorus and Output, against "
                  "a median of 16, today's controls; Spanish re-drawn, nothing collides"],
         still=["nothing more known on the board; for the code: with SVF the Slope rockers become the morph's middle, "
                "with Sallen-Key they go (as today); the bars come from the engine's card trims (the board's are "
                "seeded stand-ins); new short Spanish strings (Pend., Sost., Liber., Portam., Desafin., Gan., the "
                "quality words); «bars: …» and «the newest voice now» new in both languages; Night's bloom with the "
                "kit's glow rings"]),
    dict(n=8, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Accepted by the coordinator, then compared with today's 200 % shot mark by mark; brought back: the "
                  "scope's own dark teal glass and its ticked axis (the board had browned it), the input's two "
                  "channels and clip lamp, the default's notch on every knob, «Quality» over its rockers, «Seed #1», "
                  "+0.0 dB as today prints",
                  "measured again in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the "
                  "rest 40; densest 200 × 200: 41 items at (720,358) against a median of 16; Spanish re-drawn"],
         still=["nothing more known on the board; for the code: with SVF the Slope rockers become the morph's middle, "
                "with Sallen-Key they go (as today); the bars come from the engine's card trims (the board's are "
                "seeded stand-ins); new short Spanish strings (Pend., Sost., Liber., Portam., Desafin., Gan., the "
                "quality words); «bars: …» and «the newest voice now» new in both languages; Night's bloom with the "
                "kit's glow rings"]),
]
EXTRA = [("calor-A-es.png", "A en español (Slate)")]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    save(spanish(), UNIT, "A-es")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (274, 38, 700, 424), "Slate: el filtro y sus dos protagonistas"),
                     ("slate", (12, 38, 276, 390), "Slate: las dieciséis tarjetas de voz"),
                     ("paper", (694, 38, 1032, 530), "Paper: amplitud, chorus y salida"),
                     ("night", (274, 38, 700, 424), "Night: el filtro como fósforo")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    main()
