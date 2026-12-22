"""Arca (the amp and its cabinet, 1320 × 740) — round 51 faces, seventh batch (design only).

Its skin kept (kit/skin/side.rs ARCA, ADR 0134): a control plate of green hammered enamel (the
only unit in that material), copper pointers and readouts, a cream second voice for the
cabinet; its display a dark window into the chassis where the valves glow; skirted knobs, bat
toggles, engraved capitals, screws and rules.

A «Bajo la tapa» (pick): the chassis seen with its lid off, every part standing above the
    knobs that drive it. On the chassis floor, in the order the signal meets them: the two
    preamp valves over Gain, the tone stack's board (its three pots) over Bass, Middle and
    Treble, the inverter and the power valves over Presence and Master, the rectifier over
    Sag (the supply's needle beside it), the transformers over Mix and Output — each valve
    glowing as hard as it works, its effort a copper bar under its name; the amp's facts on
    the chassis's own label; the amps as lit legends and the oversampling along the top. On
    the right the cabinet itself, front on: the chosen box with the miked speaker seen
    through a cut in its grille and the microphone on the cone (centre to edge), its side
    view (1 … 30 cm) and the response the choice makes.
B «Pila»: the amp as a stack seen from the front — the head's plate with every knob in one
    row and the valves through its vent, the cabinet under it with the microphone; the
    response in a strip.

The state drawn is today's shot (the Clean combo preset): Clean, 4× (1.1 ms), gain 30 %, bass,
middle, treble, presence 50 %, master 100 %, sag 50 %, mix 100 %, output +5.4 dB; 1×12 open back,
dynamic, the microphone at 30 % and 3.0 cm; the supply at 420 V, sagging 5.5 V. Parameters
from cantus-core/src/fx/arca.rs; the facts from views/fx/arca_words.rs (Clean: 2 × 6V6GT,
22 W, fixed bias push-pull, a valve rectifier).
"""
import math

from common7 import frame, standard_sheets, data_open, data_close, tw
import common7 as _c7
from svgkit import MONO, SANS, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "arca"
NAME_ES = "Arca (amplificador)"
DIRS = {"A": "«Bajo la tapa»", "B": "«Pila»"}
PICK = "A"
W, H = 1320, 740
TOP, BOT = 38, 716


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c7.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The chassis window and the cabinet's panel are dark in every theme (Display::Phosphor).
WIN = "#15100c"
WIN_HI = "#231a12"
CH_FLOOR = ("#4a4038", "#2b241e", "#18130f")
W_INK = "#f1e6d8"
W_DIM = "#c2ae98"
COPPER = "#ef7d4c"
COPPER_HI = "#ffb08a"
CREAM = "#e4d6bb"
GLOW = "#ffa648"

THEMES = {
    "slate": dict(NIGHTGLOW=0, CASE=("#33403a", "#252f2b"), PLATE=("#2b3a33", "#1f2b26", "#162019"), FLECK="#4b6157",
                  EDGE="#0a100d", LABEL="#e6efe9", DIM="#b2c4ba", INK="#f4f8f5", WELL="#0c1210", WELL_EDGE="#000000",
                  RULE="#4d6157", SHADE=0.45, SCALE="#a9bcb2", ACC="#ef7d4c", SKIRT="#121614",
                  CAP=("#f2f3f2", "#a9b0ac", "#5e6762"), SCREW="#9aa7a0", LEG_OFF="#c9b8a3"),
    "paper": dict(NIGHTGLOW=0, CASE=("#b9d9cc", "#a5cbbb"), PLATE=("#d3e8df", "#c2ddd2", "#afd0c3"), FLECK="#9fc3b4",
                  EDGE="#6f9686", LABEL="#14261e", DIM="#33493f", INK="#0c1a14", WELL="#f6fbf9", WELL_EDGE="#7d9f91",
                  RULE="#86a99b", SHADE=0.14, SCALE="#33493f", ACC="#b5481c", SKIRT="#1b201d",
                  CAP=("#ffffff", "#c6ccc8", "#7d8681"), SCREW="#7f958b", LEG_OFF="#c9b8a3"),
    "night": dict(NIGHTGLOW=2.4, CASE=("#1d2623", "#121916"), PLATE=("#1a2521", "#121b17", "#0b120f"), FLECK="#2f4239",
                  EDGE="#030605", LABEL="#dce8e1", DIM="#a8bbb0", INK="#eef5f1", WELL="#060b09", WELL_EDGE="#000000",
                  RULE="#3c5047", SHADE=0.55, SCALE="#9db2a6", ACC="#ec7646", SKIRT="#0e1210",
                  CAP=("#e6e8e6", "#9ea6a2", "#555e59"), SCREW="#8c9993", LEG_OFF="#c3b29d"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def nv(x, lo, hi):
    return (x - lo) / (hi - lo)


# ------------------------------------------------------------------ the state (today's shot)
MODELS = ["None", "Clean", "Crunch", "Chime", "High gain", "Bass"]
MODELS_ES = ["Ninguno", "Limpio", "Crujiente", "Campanilla", "Alta ganancia", "Bajo"]
MODEL = 1
OS = [("2×", "1.0 ms"), ("4×", "1.1 ms"), ("8×", "1.2 ms")]
OS_I = 1
CABS = ["1×12 open back", "1×12 abierta"]
MICS = [("Dynamic", "Dinámico"), ("Ribbon", "Cinta"), ("Condenser", "Condensador")]
MIC_I = 0
MICPOS, MICDIST = 0.30, 3.0
SUPPLY_V, SAG_V = 420, -5.5
# effort of each valve now (the telemetry's swing): preamp 1, 2, inverter, power ×2, rectifier
EFFORT = {"pre1": 0.42, "pre2": 0.30, "inv": 0.36, "pow": 0.72}

# (label en, label es, value, default, text, unit, hero)
KNOBS = {
    "preamp": [("Gain", "Ganancia", 0.30, 0.5, "30", "%", True)],
    "tone": [("Bass", "Graves", 0.5, 0.5, "50", "%", False), ("Middle", "Medios", 0.5, 0.5, "50", "%", False),
             ("Treble", "Agudos", 0.5, 0.5, "50", "%", False)],
    "power": [("Presence", "Presencia", 0.5, 0.5, "50", "%", False), ("Master", "Maestro", 1.0, 1.0, "100", "%", True),
              ("Sag", "Hundimiento", 0.5, 0.5, "50", "%", False)],
    "output": [("Mix", "Mezcla", 1.0, 1.0, "100", "%", False),
               ("Output", "Salida", nv(5.4, -24, 24), 0.5, "+5.4", "dB", False)],
}
SECTIONS = [("preamp", "Preamp", "Previo"), ("tone", "Tone stack", "Ecualización"),
            ("power", "Power amp", "Etapa de potencia"), ("output", "Output", "Salida")]


def response_db(f):
    """The response of today's choice (1×12 open back, dynamic, 30 %, 3 cm), as today's face
    draws it from the impulse's spectrum: the open back's low shelf, the cone's plateau, its
    presence lift and the fall past 5 kHz."""
    lf = -10 * math.log10(1 + (110 / f) ** 4)
    lift = 2.6 * math.exp(-((math.log2(f / 2900)) ** 2) / 0.35)
    hf = -10 * math.log10(1 + (f / 5600) ** 8)
    return lf + lift + hf + 0.8


def tmb_db(f, t=0.5, m=0.5, b=0.5, R1=250e3, R2=250e3, R3=10e3, R4=100e3, C1=250e-12, C2=0.1e-6, C3=0.047e-6):
    """The Clean model's tone stack (cantus-dsp arca_models CLEAN: AB763, slope 100k, 250 pF,
    0.1 µF, 0.047 µF; treble 250k lin, bass 250k log, middle 10k lin) by Yeh & Smith's
    transfer function; |H| in dB. The bass pot's log taper is cantus-dsp's taper_a."""
    l = (81.0 ** b - 1.0) / 80.0
    b1 = t * C1 * R1 + m * C3 * R3 + l * (C1 * R2 + C2 * R2) + (C1 * R3 + C2 * R3)
    b2 = (t * (C1 * C2 * R1 * R4 + C1 * C3 * R1 * R4) - m * m * (C1 * C3 * R3 * R3 + C2 * C3 * R3 * R3)
          + m * (C1 * C3 * R1 * R3 + C1 * C3 * R3 * R3 + C2 * C3 * R3 * R3)
          + l * (C1 * C2 * R1 * R2 + C1 * C2 * R2 * R4 + C1 * C3 * R2 * R4)
          + l * m * (C1 * C3 * R2 * R3 + C2 * C3 * R2 * R3)
          + (C1 * C2 * R1 * R3 + C1 * C2 * R3 * R4 + C1 * C3 * R3 * R4))
    k = C1 * C2 * C3
    b3 = (l * m * (k * R1 * R2 * R3 + k * R2 * R3 * R4) - m * m * (k * R1 * R3 * R3 + k * R3 * R3 * R4)
          + m * (k * R1 * R3 * R3 + k * R3 * R3 * R4) + t * k * R1 * R3 * R4 - t * m * k * R1 * R3 * R4
          + t * l * k * R1 * R2 * R4)
    a1 = (C1 * R1 + C1 * R3 + C2 * R3 + C2 * R4 + C3 * R4) + m * C3 * R3 + l * (C1 * R2 + C2 * R2)
    a2 = (m * (C1 * C3 * R1 * R3 - C2 * C3 * R3 * R4 + C1 * C3 * R3 * R3 + C2 * C3 * R3 * R3)
          + l * m * (C1 * C3 * R2 * R3 + C2 * C3 * R2 * R3) - m * m * (C1 * C3 * R3 * R3 + C2 * C3 * R3 * R3)
          + l * (C1 * C2 * R2 * R4 + C1 * C2 * R1 * R2 + C1 * C3 * R2 * R4 + C2 * C3 * R2 * R4)
          + (C1 * C2 * R1 * R4 + C1 * C3 * R1 * R4 + C1 * C2 * R3 * R4 + C1 * C2 * R1 * R3 + C1 * C3 * R3 * R4
             + C2 * C3 * R3 * R4))
    a3 = (l * m * (k * R1 * R2 * R3 + k * R2 * R3 * R4) - m * m * (k * R1 * R3 * R3 + k * R3 * R3 * R4)
          + m * (k * R3 * R3 * R4 + k * R1 * R3 * R3 - k * R1 * R3 * R4) + l * k * R1 * R2 * R4 + k * R1 * R3 * R4)
    s = 2j * math.pi * f
    h = (b1 * s + b2 * s * s + b3 * s ** 3) / (1 + a1 * s + a2 * s * s + a3 * s ** 3)
    return 20 * math.log10(abs(h))


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))


def enamel(s, x, y, w, h, r=6, seed=5):
    """Material::Hammered: green hammered enamel — dimpled flecks over a satin gradient."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PLATE[0]), (0.6, PLATE[1]), (1, PLATE[2])]), stroke=EDGE, sw=1)
    tile = s.grain(PLATE[1], FLECK, n=520, size=110, seed=seed, rmax=1.6, op=0.45)
    s.rect(x + 1, y + 1, w - 2, h - 2, r, fill=tile, op=0.55 if THEME != "paper" else 0.28)
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def window(s, x, y, w, h, r=6):
    """The dark window (Display::Phosphor): a black bezel, the warm dark inside."""
    s.rect(x - 3, y - 3, w + 6, h + 6, r + 2, fill="#050403", stroke=EDGE, sw=1)
    s.rect(x, y, w, h, r, fill=s.rad([(0, WIN_HI), (1, WIN)], cx=0.45, cy=0.4, r=0.9))


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.12, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.12, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def plate_title(s, cx, y, text):
    """Plate::Engraved: the section's name centred, ruled either side to the section's ends."""
    caps(s, cx, y, text, 12, LABEL, "middle", 0.12)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 2, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def skirted(s, cx, cy, r, v, default=0.0):
    """KnobShape::Skirted: a black skirt printed with its scale, a knurled silver cap, a copper
    pointer; the value's copper arc from the default, the default's notch."""
    for i in range(11):
        a = ang(i / 10)
        big = i % 5 == 0
        s.line(*pt(cx, cy, r + 4, a), *pt(cx, cy, r + (9 if big else 6.5), a), SCALE, 1.3 if big else 0.9)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.4, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3.2,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 3.5, a), *pt(cx, cy, r + 10.5, a), INK, 2, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.18)), (1, SKIRT)]))
    s.circle(cx, cy, r - 0.6, fill="none", stroke=mix(SKIRT, "#ffffff", 0.42), sw=1.3)
    cr = r * 0.62
    n = int(cr * 2.2)
    for i in range(n):
        a = 2 * math.pi * i / n
        s.line(*pt(cx, cy, cr - 1.8, a), *pt(cx, cy, cr, a), CAP[2], 0.8)
    s.circle(cx, cy, cr - 1.6, fill=s.rad([(0, CAP[0]), (0.6, CAP[1]), (1, CAP[2])], cx=0.38, cy=0.3, r=0.85))
    a = ang(v)
    s.line(*pt(cx, cy, cr * 0.2, a), *pt(cx, cy, r - 1.5, a), COPPER if THEME != "paper" else "#b5481c",
           max(2.2, r * 0.1))


def valve(s, cx, base, w, h, name, effort, label=True, bar=True):
    """A valve on the chassis: its glass envelope, the plates and grid inside glowing as hard
    as it works (the telemetry's swing), the getter's silver at the top, its socket; under
    it its type and a copper bar as long as its effort."""
    g = effort
    k = 1.0 + 0.35 * (NIGHTGLOW > 0)
    s.circle(cx, base - h * 0.42, w * (1.2 + 0.9 * g) * k, fill=s.rad([(0, GLOW, (0.18 + 0.32 * g) * k), (1, GLOW, 0)]))
    s.rect(cx - w / 2 - 3, base - 8, w + 6, 10, 2, fill=s.lin([(0, "#3a332d"), (1, "#14110e")]))
    s.path(f"M{cx - w / 2},{base - 8} L{cx - w / 2},{base - h + w / 2} A{w / 2},{w / 2} 0 0 1 {cx + w / 2},{base - h + w / 2} "
           f"L{cx + w / 2},{base - 8} Z", fill=s.lin([(0, "#ffffff", 0.16), (0.5, "#ffffff", 0.05), (1, "#ffffff", 0.14)],
                                                    x2=1, y2=0), stroke="#b9c2c7", sw=1.1, op=0.95)
    s.path(f"M{cx - w / 2 + 3},{base - h + w / 2} A{w / 2 - 3},{w / 2 - 3} 0 0 1 {cx + w / 2 - 3},{base - h + w / 2}",
           fill="#9aa5ab", op=0.55)
    pw, ph = w * 0.56, h * 0.48
    py = base - 14 - ph
    s.rect(cx - pw / 2, py, pw, ph, 1.5, fill=s.lin([(0, mix("#8a5a2a", GLOW, g)), (1, mix("#5a3a1c", GLOW, g * 0.7))]),
           stroke="#d9a066", sw=0.8, op=0.95)
    for k in range(3):
        s.line(cx - pw / 2 - 3, py + ph * (0.2 + 0.3 * k), cx + pw / 2 + 3, py + ph * (0.2 + 0.3 * k), "#d9d1c6", 0.9, op=0.7)
    s.line(cx - w / 2 + 4, base - h * 0.85, cx - w / 2 + 4, base - 20, "#ffffff", 1.2, op=0.35)
    if label:
        s.text(cx, base + 18, name, 11, W_DIM, MONO, 500, "middle")
        bw = w * 0.9
        if not bar:
            return
        s.rect(cx - bw / 2, base + 24, bw, 3, 1.5, fill="#3a2a1e")
        data_open(s)
        s.rect(cx - bw / 2, base + 24, bw * effort, 3, 1.5, fill=COPPER)
        data_close(s)


def transformer(s, x, base, w, h):
    s.rect(x, base - h, w, h, 3, fill=s.lin([(0, "#2c2a28"), (1, "#121110")]), stroke="#000", sw=0.8)
    s.rect(x + w * 0.22, base - h + 8, w * 0.56, h - 16, 2, fill=s.lin([(0, "#e27a42"), (1, "#a24d22")]))
    for k in range(int((h - 20) / 5)):
        s.line(x + w * 0.24, base - h + 11 + k * 5, x + w * 0.76, base - h + 11 + k * 5, "#7c3a18", 0.8, op=0.7)
    s.circle(x + 6, base - h + 6, 1.8, fill="#c9c2b8")
    s.circle(x + w - 6, base - h + 6, 1.8, fill="#c9c2b8")


def bat(s, cx, cy, on, label_on, label_off):
    """SwitchShape::Bat: a chrome bat toggle in its nut, thrown up when on."""
    s.circle(cx, cy, 8, fill=s.rad([(0, "#e8ecea"), (1, "#7d8682")]), stroke="#2d3330", sw=0.8)
    s.circle(cx, cy, 4.2, fill="#2b302d")
    tip = (cx, cy - 15) if on else (cx, cy + 15)
    s.line(cx, cy, *tip, "#cfd5d2", 4.6)
    s.circle(*tip, 3.6, fill=s.rad([(0, "#ffffff"), (1, "#9aa39e")]))


# ------------------------------------------------------------------ A: the chassis and the plate
# The plate's sections (x0, x1); the chassis parts stand above them.
PLATE_SEC = {"pilot": (12, 122), "preamp": (130, 270), "tone": (278, 506), "power": (514, 742), "output": (750, 900)}


def legends(s, x, y, es=False):
    """The amps as lit legends (a click chooses one), the chosen one copper with its rule."""
    names = MODELS_ES if es else MODELS
    for i, n in enumerate(names):
        on = i == MODEL
        s.text(x, y, n, 13.5, COPPER if on else LEG_OFF, SANS, 600 if on else 500)
        nw = tw(n, 13.5, SANS, 600 if on else 500)
        if on:
            s.rect(x, y + 7, nw, 2.4, 1, fill=COPPER)
        x += nw + 22
    return x


def os_keys(s, x1, y, es=False):
    """The oversampling: three keys, each with its latency; the chosen lit copper."""
    kw, kh = 88, 28
    x0 = x1 - 3 * kw - 2 * 5
    s.text(x0 - 10, y + 18, "Sobremuestreo" if es else "Oversampling", 11, W_DIM, SANS, 600, "end", track=0.08)
    for i, (n, lat) in enumerate(OS):
        kx = x0 + i * (kw + 5)
        on = i == OS_I
        s.rect(kx, y, kw, kh, 4, fill="#2a1d15" if on else "#1b1410", stroke=COPPER if on else "#4a3a2e", sw=1.2 if on else 0.8)
        s.text(kx + 10, y + 19, n, 13, COPPER if on else W_INK, SANS, 600)
        s.text(kx + kw - 10, y + 19, lat, 12, COPPER if on else W_DIM, MONO, 500, "end")


def facts(s, x, y, es=False):
    """The amp's facts on the chassis's own label (from the model the DSP plays)."""
    s.rect(x, y, 250, 128, 4, fill="#1d1611", stroke="#4a3a2e", sw=1)
    s.text(x + 12, y + 22, "Amplificador" if es else "AMP", 11, W_DIM, SANS, 600, track=0.1, upper=True)
    s.text(x + 12, y + 50, MODELS_ES[MODEL] if es else MODELS[MODEL], 26, COPPER, SANS, 500)
    s.text(x + 12, y + 70, "Amplio y brillante, satura tarde" if es else "Wide and sparkling, breaks up late", 12, W_INK, SANS, 500)
    rows = [("Potencia" if es else "Power valves", "2 × 6V6GT · 22 W"),
            ("Polarización" if es else "Bias", "Fijo, push-pull" if es else "Fixed, push-pull"),
            ("Rectificador" if es else "Rectifier", "De válvula: cede" if es else "Valve: it sags")]
    for k, (a, b) in enumerate(rows):
        yy = y + 90 + k * 15
        s.text(x + 12, yy, a, 11, W_DIM, SANS, 600, track=0.04)
        s.text(x + 112, yy, b, 11.5, W_INK, SANS, 500)


def supply(s, cx, cy, R, es=False):
    """The supply's needle: volts below idle, −50 … 0, dipping as the rectifier sags."""
    a0, a1 = math.radians(200), math.radians(340)
    s.path(arc(cx, cy, R, a0, a1), stroke=W_DIM, sw=1.4)
    for i in range(11):
        a = a0 + (a1 - a0) * i / 10
        big = i % 5 == 0
        s.line(*pt(cx, cy, R, a), *pt(cx, cy, R - (9 if big else 5), a), W_DIM, 1.3 if big else 0.9)
    for v, lab in ((0, "−50"), (5, "−25"), (10, "0")):
        lx, ly = pt(cx, cy, R + 14, a0 + (a1 - a0) * v / 10)
        s.text(lx, ly + 4, lab, 11, W_DIM, MONO, 500, "middle")
    s.path(arc(cx, cy, R - 3, a0 + (a1 - a0) * 0.8, a1), stroke=COPPER, sw=2.4, op=0.55)
    data_open(s)
    a = a0 + (a1 - a0) * (1 + SAG_V / 50)
    s.line(cx, cy, *pt(cx, cy, R - 4, a), COPPER_HI, 2.2)
    data_close(s)
    s.circle(cx, cy, 4.5, fill=COPPER)
    s.text(cx, cy + 20, "V bajo reposo" if es else "V below idle", 11, W_DIM, SANS, 600, "middle", track=0.06, upper=True)


def tone_curve(s, x, y, w, h, es=False):
    """What the tone stack passes now (its law, from Bass, Middle and Treble), in the window
    above the board it is: the Fender stack's scoop."""
    s.rect(x, y, w, h, 4, fill="#0f0b08", stroke="#3a2c22", sw=1)
    s.text(x + 8, y + 16, "Lo que deja pasar" if es else "What it passes", 11, W_DIM, SANS, 600, track=0.06, upper=True)
    px0, px1, py0, py1 = x + 34, x + w - 8, y + 24, y + h - 20
    def fx(f):
        return px0 + (px1 - px0) * math.log10(f / 50) / math.log10(200)
    def dy(db):
        return py0 + (py1 - py0) * (-db) / 30
    for db in (0, -12, -24):
        s.line(px0, dy(db), px1, dy(db), "#2c2119", 1)
        s.text(px0 - 5, dy(db) + 4, f"{db}".replace("-", "−"), 11, W_DIM, MONO, 500, "end")
    for f, lab in ((100, "100"), (1000, "1k"), (10000, "10k")):
        s.line(fx(f), py0, fx(f), py1, "#2c2119", 1)
        s.text(fx(f), py1 + 14, lab, 11, W_DIM, MONO, 500, "middle")
    pts = [(fx(50 * 200 ** (i / 80)), dy(tmb_db(50 * 200 ** (i / 80)))) for i in range(81)]
    data_open(s)
    s.poly(pts, stroke=COPPER_HI, sw=2)
    data_close(s)


def chassis(s, x, y, w, h, es=False):
    window(s, x, y, w, h)
    lx = legends(s, x + 18, y + 26, es)
    os_keys(s, x + w - 14, y + 8, es)
    s.line(x + 12, y + 44, x + w - 12, y + 44, "#3a2c22", 1)
    facts(s, x + 18, y + 58, es)
    # the supply, above the rectifier and Sag
    sx = PLATE_SEC["output"][0] + 30
    s.text(sx - 66, y + 92, "Alimentación" if es else "Supply", 11, W_DIM, SANS, 600, "end", track=0.1, upper=True)
    supply(s, sx, y + 128, 50, es)
    rx = PLATE_SEC["output"][1] - 18
    for k, (lab, val) in enumerate((("Ahora" if es else "Now", f"{SUPPLY_V} V"),
                                    ("Hundim." if es else "Sag", f"{SAG_V:+.1f} V".replace("-", "−")))):
        s.text(rx - 60, y + 172 + k * 18, lab, 11, W_DIM, SANS, 600, "end", track=0.08, upper=True)
        s.text(rx, y + 172 + k * 18, val, 12, W_INK, MONO, 500, "end")
    # the chassis floor and its parts, each over the knobs it answers to
    floor = y + h - 64
    s.rect(x + 10, floor, w - 20, 16, 2, fill=s.lin([(0, CH_FLOOR[0]), (0.5, CH_FLOOR[1]), (1, CH_FLOOR[2])]))
    s.line(x + 10, floor, x + w - 10, floor, "#6a5d52", 1)
    pre = PLATE_SEC["preamp"]
    pc = (pre[0] + pre[1]) / 2
    valve(s, pc - 28, floor, 38, 150, "12AX7", EFFORT["pre1"])
    valve(s, pc + 28, floor, 38, 150, "12AX7", EFFORT["pre2"])
    tone = PLATE_SEC["tone"]
    tb0, tb1 = tone[0] + 18, tone[1] - 18
    s.rect(tb0, floor - 54, tb1 - tb0, 50, 3, fill=s.lin([(0, "#2c4a3a"), (1, "#1a2e24")]), stroke="#0c1712", sw=1)
    for k in range(3):
        px = tb0 + (tb1 - tb0) * (k + 0.5) / 3
        s.circle(px, floor - 30, 11, fill=s.rad([(0, "#c9b38a"), (1, "#7d6640")]), stroke="#3b2e1a", sw=0.8)
        s.line(px, floor - 30, *pt(px, floor - 30, 9, ang(0.5)), "#3b2e1a", 2)
        s.rect(px + 14, floor - 46, 6, 12, 1.5, fill="#c46a2c")
    tone_curve(s, tb0 - 4, floor - 210, tb1 - tb0 + 8, 130, es)
    pw = PLATE_SEC["power"]
    valve(s, pw[0] + 26, floor, 38, 150, "12AX7", EFFORT["inv"])
    valve(s, pw[0] + 92, floor, 56, 206, "6V6GT", EFFORT["pow"])
    valve(s, pw[0] + 158, floor, 56, 206, "6V6GT", EFFORT["pow"])
    # the rectifier: its heaters only (the telemetry reports no effort of its own)
    valve(s, pw[1] - 8, floor, 32, 128, "Rectif." if es else "Rectifier", 0.12, bar=False)
    out = PLATE_SEC["output"]
    transformer(s, out[0] + 14, floor, 58, 84)
    transformer(s, out[0] + 82, floor, 62, 120)
    # the stages named on the chassis floor's front lip
    names = [("preamp", "Preamp", "Previo"), ("tone", "Tone stack", "Ecualización"),
             ("power", "Inverter · power · rectifier", "Inversor · potencia · rectif."),
             ("output", "Transformers", "Transformadores")]
    for key, en, es_ in names:
        a, b = PLATE_SEC[key]
        s.text((a + b) / 2, floor + 44, es_ if es else en, 11, CREAM, SANS, 600, "middle", track=0.08, upper=True)
    s.rect(x + 18, y + 202, 14, 2.4, 1, fill=COPPER)
    s.text(x + 38, y + 206, "El brillo:" if es else "The glow:", 11, W_DIM, SANS, 600, track=0.04, upper=True)
    s.text(x + 38, y + 221, "cuánto trabaja cada válvula" if es else "how hard each valve works", 11, W_DIM, SANS,
           600, track=0.04, upper=True)
    return floor


def plate(s, x, y, w, h, es=False):
    enamel(s, x, y, w, h, seed=9)
    for sx, sy in ((x + 8, y + 8), (x + w - 8, y + 8), (x + 8, y + h - 8), (x + w - 8, y + h - 8)):
        screw(s, sx, sy, 3.4, SCREW)
    # the pilot and the inputs
    a, b = PLATE_SEC["pilot"]
    cx = (a + b) / 2
    s.circle(cx, y + 44, 22, fill=s.rad([(0, "#ffb05a", 0.55), (1, "#ff8a2a", 0)]))
    s.circle(cx, y + 44, 13, fill=s.rad([(0, "#fff0c8"), (0.5, "#f59a3a"), (1, "#a04d12")], cx=0.4, cy=0.35),
             stroke="#2a1708", sw=1)
    s.text(cx, y + 80, "Arca", 13, LABEL, SANS, 600, "middle")
    for k, (lab, lab_es) in enumerate((("High", "Alta"), ("Low", "Baja"))):
        jx = cx - 24 + k * 48
        s.circle(jx, y + 120, 11, fill=s.rad([(0, "#d9dedb"), (1, "#7a837e")]), stroke="#1a1f1c", sw=1)
        s.circle(jx, y + 120, 5, fill="#0b0d0c")
        s.text(jx, y + 146, lab_es if es else lab, 11, LABEL, SANS, 600, "middle", track=0.08, upper=True)
    # the sections, each under its chassis part
    for key, en, es_ in SECTIONS:
        a, b = PLATE_SEC[key]
        plate_title(s, (a + b) / 2, y + 24, es_ if es else en)
        if key != "output":
            s.line(b + 4, y + 16, b + 4, y + h - 16, RULE, 1)
        knobs = KNOBS[key]
        n = len(knobs)
        for i, (lab, lab_es, v, d, val, unit, hero) in enumerate(knobs):
            kx = a + (b - a) * (i + 0.5) / n
            r = 31 if hero else 22
            ky = y + 92 if hero else y + 96
            s.text(kx, y + 46, lab_es if es else lab, 12 if hero else 11.5, LABEL, SANS, 600 if hero else 500, "middle")
            skirted(s, kx, ky, r, v, d)
            vwell(s, kx, ky + r + 15, 66 if hero else 60, val, unit)
    s.line(PLATE_SEC["pilot"][1] + 4, y + 16, PLATE_SEC["pilot"][1] + 4, y + h - 16, RULE, 1)


# ------------------------------------------------------------------ the cabinet
def cab_menu(s, x, y, w, es=False):
    well(s, x, y, w, 30, 3, ground="#120c09", edge="#4a3a2e")
    s.text(x + 12, y + 20, CABS[1] if es else CABS[0], 13, W_INK, SANS, 500)
    cx, cy = x + w - 14, y + 15
    s.poly([(cx - 5, cy - 2.5), (cx, cy + 2.5), (cx + 5, cy - 2.5)], stroke=W_DIM, sw=1.6)


def mic_keys(s, x, y, w, es=False):
    kw = (w - 2 * 5) / 3
    for i, (en, es_) in enumerate(MICS):
        kx = x + i * (kw + 5)
        on = i == MIC_I
        s.rect(kx, y, kw, 30, 4, fill="#2a1d15" if on else "#1b1410", stroke=COPPER if on else "#4a3a2e", sw=1.2 if on else 0.8)
        # the capsule's pictogram: a ball (dynamic), a ribbon, a large diaphragm
        px, py = kx + 15, y + 15
        col = COPPER if on else W_DIM
        if i == 0:
            s.circle(px, py - 2, 5, fill="none", stroke=col, sw=1.4)
            s.line(px, py + 3, px, py + 8, col, 1.6)
        elif i == 1:
            s.rect(px - 4, py - 8, 8, 14, 2, fill="none", stroke=col, sw=1.4)
            s.line(px, py - 6, px, py + 4, col, 1)
        else:
            s.circle(px, py - 1, 6, fill="none", stroke=col, sw=1.4)
            s.circle(px, py - 1, 2, fill=col)
        s.text(kx + 27, y + 20, es_ if es else en, 12.5, COPPER if on else W_INK, SANS, 600 if on else 500)


def cabinet(s, x, y, w, h, es=False):
    """The 1×12 open back, front on: tolex with cream piping, the grille cloth cut away over
    the miked speaker, the microphone on its cone from the cap to the edge."""
    s.rect(x, y, w, h, 10, fill=s.lin([(0, "#2a2622"), (1, "#14110f")]), stroke="#000", sw=1.2)
    s.rect(x + 8, y + 8, w - 16, h - 16, 8, fill="none", stroke=CREAM, sw=1.6, op=0.85)
    gx, gy, gw, gh = x + 20, y + 20, w - 40, h - 40
    s.rect(gx, gy, gw, gh, 4, fill="#3a2f26")
    clip = s.clip(f'<rect x="{gx}" y="{gy}" width="{gw}" height="{gh}" rx="4"/>')
    s.open(clip=clip)
    for k in range(-int(gh / 4), int(gw / 4)):
        s.line(gx + k * 4, gy, gx + k * 4 + gh, gy + gh, "#5a4a3c", 0.8, op=0.45)
    s.close()
    cx, cy, R = gx + gw / 2, gy + gh / 2, min(gw, gh) / 2 - 10
    s.circle(cx, cy, R + 4, fill="#0d0b0a")
    s.circle(cx, cy, R, fill=s.rad([(0, "#5d5047"), (0.55, "#2f2823"), (1, "#1a1613")]))
    for rr in (R * 0.92, R * 0.75, R * 0.55):
        s.circle(cx, cy, rr, fill="none", stroke="#4a4038", sw=1, op=0.7)
    s.circle(cx, cy, R * 0.22, fill=s.rad([(0, "#7a6d63"), (1, "#3b332d")]), stroke="#000", sw=0.8)
    # the microphone on the cone: from the cap (0) to the edge (100 %), on the horizontal
    mx = cx + MICPOS * R
    data_open(s)
    s.circle(mx, cy, 22, fill="none", stroke=COPPER, sw=1.6, op=0.8)
    s.circle(mx, cy, 14, fill=s.rad([(0, "#d9dedb"), (1, "#5d6662")]), stroke="#1a1f1c", sw=1)
    s.circle(mx, cy, 8, fill="#22282a")
    data_close(s)
    s.line(mx + 10, cy + 10, x + w - 30, y + h - 26, "#a9b2ad", 4)
    # its scale under the box: CAP … EDGE, the value at its handle
    sy = y + h + 22
    s.line(cx, sy, cx + R, sy, W_DIM, 1.2)
    for t_ in (0, 0.5, 1):
        s.line(cx + R * t_, sy - 4, cx + R * t_, sy + 4, W_DIM, 1.2)
    s.text(cx, sy + 18, "Centro" if es else "Cap", 11, W_DIM, SANS, 600, "middle", track=0.08, upper=True)
    s.text(cx + R, sy + 18, "Borde" if es else "Edge", 11, W_DIM, SANS, 600, "middle", track=0.08, upper=True)
    data_open(s)
    s.circle(mx, sy, 5, fill=COPPER)
    data_close(s)
    s.text(cx - 14, sy + 4, "Posición" if es else "Position", 11, W_DIM, SANS, 600, "end", track=0.08, upper=True)
    s.text(mx, sy - 10, f"{MICPOS * 100:.0f} %", 12, COPPER_HI, MONO, 600, "middle")


def side_view(s, x, y, w, es=False):
    """The microphone from the side: its distance from the grille, 1 … 30 cm on a log scale."""
    s.text(x, y + 12, "Vista lateral" if es else "Side view", 11, W_DIM, SANS, 600, track=0.08, upper=True)
    bx, by = x + 6, y + 28
    s.rect(bx, by, 12, 40, 2, fill="#3a2f26", stroke="#000", sw=0.8)
    s.poly([(bx + 12, by + 6), (bx + 34, by - 6), (bx + 34, by + 46), (bx + 12, by + 34)], stroke=W_DIM, sw=1.2)
    x0, x1 = bx + 46, x + w - 10
    def dx(cm):
        return x0 + (x1 - x0) * math.log10(cm) / math.log10(30)
    yl = by + 20
    s.line(x0, yl, x1, yl, W_DIM, 1.2)
    for cm in (1, 3, 10, 30):
        s.line(dx(cm), yl - 4, dx(cm), yl + 4, W_DIM, 1.2)
        s.text(dx(cm), yl + 18, f"{cm}", 11, W_DIM, MONO, 500, "middle")
    s.text(x1, yl + 18, "", 11, W_DIM, SANS, 500, "end")
    data_open(s)
    s.line(x0, yl, dx(MICDIST), yl, COPPER, 3)
    s.circle(dx(MICDIST), yl, 7, fill=s.rad([(0, "#d9dedb"), (1, "#5d6662")]), stroke=COPPER, sw=1.6)
    data_close(s)
    s.text(dx(MICDIST) + 14, yl - 10, "Distancia" if es else "Distance", 11, W_DIM, SANS, 600, track=0.08, upper=True)
    s.text(dx(MICDIST) + 14 + caps_w("Distancia" if es else "Distance", 11, 0.08) + 6, yl - 10, f"{MICDIST:.1f} cm", 12,
           COPPER_HI, MONO, 600)
    s.text(x1, yl + 32, "cm", 11, W_DIM, SANS, 500, "end")


def response(s, x, y, w, h, es=False):
    s.text(x, y + 12, "Respuesta" if es else "Response", 11, W_DIM, SANS, 600, track=0.08, upper=True)
    px0, px1, py0, py1 = x + 34, x + w - 6, y + 22, y + h - 20
    def fx(f):
        return px0 + (px1 - px0) * math.log10(f / 50) / math.log10(400)
    def dy(db):
        return py0 + (py1 - py0) * (6 - db) / 36
    for db in (0, -12, -24):
        s.line(px0, dy(db), px1, dy(db), "#3a2c22", 1)
        s.text(px0 - 6, dy(db) + 4, f"{db}".replace("-", "−"), 11, W_DIM, MONO, 500, "end")
    for f, lab in ((100, "100"), (1000, "1k"), (10000, "10k")):
        s.line(fx(f), py0, fx(f), py1, "#3a2c22", 1)
        s.text(fx(f), py1 + 15, lab, 11, W_DIM, MONO, 500, "middle")
    pts = [(fx(50 * 400 ** (i / 120)), dy(max(-30, response_db(50 * 400 ** (i / 120))))) for i in range(121)]
    data_open(s)
    s.poly(pts + [(px1, py1), (px0, py1)], fill=COPPER, op=0.22, closed=True)
    s.poly(pts, stroke=CREAM, sw=2)
    data_close(s)


def cab_panel(s, x, y, w, h, es=False):
    window(s, x, y, w, h)
    cab_menu(s, x + 14, y + 10, w - 28, es)
    mic_keys(s, x + 14, y + 46, w - 28, es)
    s.text(x + 14, y + 96, "La caja" if es else "The cabinet", 11, W_DIM, SANS, 600, track=0.08, upper=True)
    cabinet(s, x + 50, y + 104, w - 100, 254, es)
    side_view(s, x + 14, y + 410, w - 28, es)
    response(s, x + 14, y + 506, w - 28, h - 514, es)


# ------------------------------------------------------------------ the boards
def option_a(theme="slate", es=False):
    use(theme)
    s = frame(UNIT, CASE[1], theme=theme)
    case(s)
    chassis(s, 12, 46, 888, 454, es)
    plate(s, 12, 508, 888, 200, es)
    cab_panel(s, 910, 46, 398, 662, es)
    return s


def option_b():
    """«Pila»: the amp as a stack from the front — the head's plate with every knob in one row
    and its valves through the vent, the cabinet under it with the microphone; the response
    and the side view in a strip at the right."""
    use("slate")
    s = frame(UNIT, CASE[1])
    case(s)
    window(s, 12, 46, 1296, 662)
    legends(s, 30, 74)
    os_keys(s, 1290, 54)
    # the head
    hx, hy, hw, hh = 130, 96, 880, 250
    s.rect(hx, hy, hw, hh, 10, fill=s.lin([(0, "#2a2622"), (1, "#14110f")]), stroke="#000", sw=1.2)
    s.rect(hx + 8, hy + 8, hw - 16, hh - 16, 8, fill="none", stroke=CREAM, sw=1.4, op=0.8)
    s.rect(hx + 24, hy + 22, hw - 48, 82, 4, fill="#0e0b09")
    for i, (nm, ef, vw, vh) in enumerate((("12AX7", 0.42, 26, 64), ("12AX7", 0.3, 26, 64), ("12AX7", 0.36, 26, 64),
                                          ("6V6GT", 0.72, 34, 74), ("6V6GT", 0.72, 34, 74))):
        valve(s, hx + 200 + i * 110, hy + 98, vw, vh, nm, ef, label=False)
    enamel(s, hx + 24, hy + 116, hw - 48, 118, seed=21)
    allk = [k for key in ("preamp", "tone", "power", "output") for k in KNOBS[key]]
    for i, (lab, _, v, d, val, unit, hero) in enumerate(allk):
        kx = hx + 130 + i * 84
        s.text(kx, hy + 138, lab, 11.5, LABEL, SANS, 500, "middle")
        skirted(s, kx, hy + 172, 20, v, d)
        vwell(s, kx, hy + 202, 60, val, unit)
    s.circle(hx + 66, hy + 170, 12, fill=s.rad([(0, "#fff0c8"), (0.5, "#f59a3a"), (1, "#a04d12")], cx=0.4, cy=0.35))
    # the cabinet
    cabinet(s, 300, 362, 540, 300)
    side_view(s, 900, 380, 390)
    response(s, 900, 480, 390, 210)
    return s


def pairs():
    return [
        ("label on enamel", LABEL, PLATE[1], "text"), ("label on dark enamel", LABEL, PLATE[2], "text"),
        ("dim on enamel", DIM, PLATE[2], "text"), ("value in well", INK, WELL, "text"), ("unit in well", DIM, WELL, "text"),
        ("ink in the window", W_INK, WIN_HI, "text"), ("dim in the window", W_DIM, WIN_HI, "text"),
        ("copper in the window", COPPER, WIN_HI, "text"), ("legend off", LEG_OFF, WIN_HI, "text"),
        ("cream on the chassis", CREAM, WIN, "text"), ("copper readout", COPPER_HI, WIN_HI, "text"),
        ("value arc on enamel", ACC, PLATE[2], "ui"), ("skirt edge on enamel", mix(SKIRT, "#ffffff", 0.42) if THEME != "paper" else SKIRT, PLATE[2], "ui"),
        ("default notch on enamel", INK, PLATE[2], "ui"), ("scale tick on enamel", SCALE, PLATE[2], "ui"),
        ("response line", CREAM, WIN, "ui"), ("chosen key edge", COPPER, "#1b1410", "ui"),
        ("effort bar on its track", COPPER, "#3a2a1e", "ui"), ("needle on the window", COPPER_HI, WIN_HI, "ui"),
        ("cabinet piping on tolex", CREAM, "#1c1815", "decor"),
    ]


TEXT = dict(
    hoy_es="Un amplificador con carácter (7.6 en la auditoría): las válvulas que brillan, la caja y su altavoz. Pero "
           "la columna de datos a la izquierda deja mucho vacío, el chasis tiene mucho negro, la caja se dibuja dos "
           "veces (miniatura y altavoz) con aire alrededor, y la placa de control es una tira de perillas pequeñas "
           "sin relación visible con las válvulas que mueve.",
    piel_es="Se conserva: la placa de esmalte verde martillado (la única unidad con ese material), punteros y lecturas "
            "en cobre, crema para la caja, la ventana oscura al chasis donde brillan las válvulas, perillas con "
            "falda, mayúsculas grabadas, tornillos y reglas.",
    A_es="El chasis sin tapa, cada pieza de pie sobre las perillas que la mueven: las dos válvulas del previo sobre "
         "Ganancia, la placa de la ecualización (sus tres potenciómetros) sobre Graves, Medios y Agudos, el "
         "inversor y las de potencia sobre Presencia y Maestro, el rectificador sobre Hundimiento (con la aguja de "
         "la alimentación al lado), los transformadores sobre Mezcla y Salida; cada válvula brilla según trabaja, "
         "con una barra de cobre bajo su nombre; los datos del amplificador en la etiqueta del chasis; los modelos "
         "y el sobremuestreo arriba. A la derecha la caja de frente: la elegida, con el altavoz visto por un corte "
         "en la rejilla y el micrófono sobre el cono (centro a borde), su vista lateral (1…30 cm) y la respuesta.",
    B_es="El amplificador como una pila de frente: el cabezal con todas las perillas en una fila y sus válvulas por "
         "la rejilla, la caja debajo con el micrófono; la respuesta en una tira (un boceto de dirección: sin el "
         "menú de la caja, las teclas del micrófono ni los datos).",
    why_es="A dice qué perilla mueve qué parte del circuito —están una encima de la otra— y gana sitio para la "
           "caja; B parece un amplificador pero esconde el chasis y su trabajo.",
    fault_en="an amp with character, but the facts column leaves much empty, the chassis much black, the cabinet "
             "drawn twice (thumbnail and speaker) with air round it, and the control plate a strip of small knobs "
             "with no visible tie to the valves they move",
    A_en="«Under the lid»: the chassis with its lid off, every part standing over the knobs that drive it — the "
         "preamp valves over Gain, the tone stack's board (its three pots) over Bass, Middle and Treble, the "
         "inverter and power valves over Presence and Master, the rectifier over Sag (the supply's needle beside "
         "it), the transformers over Mix and Output; each valve glowing as it works, a copper bar under its "
         "name; the amp's facts on the chassis label; the models and oversampling along the top; on the right "
         "the cabinet front on, the miked speaker through a cut in its grille, the microphone on the cone (cap "
         "to edge), its side view (1…30 cm) and the response",
    B_en="«Stack»: the amp as a stack from the front — the head's plate with every knob in one row and its valves "
         "through the vent, the cabinet under it with the microphone; the response in a strip (a direction "
         "sketch: no cabinet menu, microphone keys or facts)",
    why_en="A shows which knob moves which part of the circuit — one stands over the other — and wins room for the "
           "cabinet; B looks like an amp but hides the chassis and its work",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the chassis with its parts over their knobs, the facts on the chassis label, the "
                  "plate in its sections, the cabinet front on with the microphone, side view and response"],
         still=["the microphone keys clipped; «SAG −5.5 V» past the window's edge; an empty black middle above the "
                "tone stack"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the cabinet's menu on its own row, the microphone keys with their pictograms on the next",
                  "the supply's readings stacked under its needle, inside the window",
                  "the empty chassis above the tone stack's board now shows what the stack passes: the Clean "
                  "model's AB763 values (cantus-dsp arca_models: slope 100k, 250 pF, 0.1 µF, 0.047 µF; treble 250k "
                  "lin, bass 250k log by taper_a, middle 10k) through Yeh & Smith's transfer function — the Fender "
                  "scoop, −20.7 dB at 400 Hz, at 50 / 50 / 50",
                  "the rectifier drawn with its heaters only and no effort bar: the telemetry reports none for it, "
                  "and the face never states a figure the circuit does not have"],
         still=["compare mark by mark with today; Night looks like Slate; Spanish collisions"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["compared with today's 200 % shot mark by mark, everything found: the six amps as lit legends with "
                  "Clean underlined, Oversampling 2× 1.0 ms · 4× 1.1 ms · 8× 1.2 ms, AMP / Clean / «Wide and "
                  "sparkling, breaks up late» / Power valves 2 × 6V6GT · 22 W / Bias Fixed, push-pull / Rectifier "
                  "Valve: it sags, the supply −50 … 0 with V below idle, Now 420 V, Sag −5.5 V, the 12AX7 ×2 "
                  "preamp, the 12AX7 inverter, 2 × 6V6GT, each with its copper effort bar, the transformers, «The "
                  "glow: how hard each valve works», the pilot, High and Low inputs, Preamp · Tone stack · Power "
                  "amp · Output with their nine knobs and values, 1×12 open back, Dynamic · Ribbon · Condenser, the "
                  "cabinet, Position 30 % Cap … Edge, Side view, Distance 3.0 cm on 1 · 3 · 10 · 30, the response "
                  "0 · −12 · −24 over 100 · 1k · 10k; today's two silver cans (filter capacitors, decoration) left "
                  "out",
                  "arcs from each default (Gain from 50 % down to 30 %, Output from 0 dB up to +5.4), the default "
                  "notches where the default is not an end (Master and Mix rest at 100 %), turns from cantus-core's "
                  "ranges",
                  "Night its own: the valves' glow wider and stronger; Paper's hammered flecks softened (they read "
                  "as dirt)",
                  "the valves and transformers taller (preamp 150, power 206 px) so the chassis's height is used",
                  "Spanish: the oversampling keys 88 px so «Bajo» and «Sobremuestreo» keep apart; «Alimentación» "
                  "clear of the gauge's −25; «Rectif.» under its valve; contrast: the skirt's edge on Paper's enamel"],
         still=["the glow's legend at the chassis's foot crowds the stage names"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the glow's legend in two lines under the amp's facts, so the chassis's foot carries only the "
                  "stage names",
                  "self-review at 100 % and 2× in Slate, Paper, Night and Spanish: nothing touches, every control "
                  "and reading of today present; measure2: covered none, smallest text 11 px, Gain and Master "
                  "62.1 px, the seven others 44.1 px visible, densest 200 × 200 the power section (its valves' "
                  "names and effort bars over Presence, Master and Sag: 20 items against a median of 5, earned)"],
         still=["new strings for the code: «What it passes», «Rectifier», «Inverter · power · rectifier», "
                "«Transformers» and their Spanish (Spanish short form «Hundim.» for the sag reading)",
                "for the code: the tone curve from the chosen model's network (each model its own stack; the "
                "top-boost Chime its two knobs); the valves' glow and effort from the telemetry as today",
                "differs from today on purpose: the facts column becomes the chassis's label, the cabinet is drawn "
                "once (front on, the speaker through a cut in the grille) instead of a thumbnail and a speaker, the "
                "plate's sections sit under their chassis parts, the tone stack's response is new"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", es=True), UNIT, "A-es")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (12, 46, 520, 500), "Slate: el previo y la ecualización sobre sus perillas"),
                     ("slate", (500, 46, 905, 500), "Slate: la potencia, el rectificador y la alimentación"),
                     ("paper", (12, 500, 905, 712), "Paper: la placa de esmalte"),
                     ("night", (905, 46, 1312, 712), "Night: la caja, su micrófono y la respuesta")],
                    note="Misma ventana (1320 × 740) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


EXTRA = [("arca-A-es.png", "A en español (Slate)")]

if __name__ == "__main__":
    main()
