"""Organum (the tonewheel organ, 1040 × 680, an instrument) — round 51 faces, seventh batch
(design only).

Its skin kept (kit/skin/instruments.rs ORGANUM): walnut cheeks (Material::Wood), a magic eye's
green and a pilot lamp's amber, numbered dials (KnobShape::Dial), ivory stop tabs (its own
`stop_tab` painter, SwitchShape::Custom), the drawbars and the rotor on a printed chart
(Display::Paper, light in every theme), engraved capitals with rules.

A «Consola» (pick): the console as an organist meets it. The nine drawbars hang from a walnut
    rail, pulled out as far as they are set, numbered 1…8 along the shaft and tipped in the
    B-3's brown, white and black, the registration on an ivory plate over them; under them,
    on the printed chart and in the same columns, what each drawbar sounds — its level from
    the drawbar law (8 = 0 dB, 3 dB a step), the note it adds to a C4, the percussion's third
    lit and the 1′ it takes crossed. Beside the bars the cabinet from the front (horn and
    drum turning, each speed now and where it is heading) with Stop · Slow · Fast as three
    ivory tabs; a column of three dial rows (preamp and swell, tone, output). Under the
    rotor, percussion as the B-3's four tabs over its decay; under the dials, the vibrato's
    six-position selector (V1 … C3) with its scanner line and the two manuals' tabs. Macros,
    modulation and the keyboard as today.
B «Tabs»: the stop-tab console — every switch an ivory tab in one long rank across the top,
    the drawbars in the middle, all dials in one row; no charts.

The state drawn is today's shot (the jazz trio preset): upper drawbars 888 000 000, the rotor
on Fast spinning up (horn 318 → 420 rpm, drum 131 → 357), percussion on, 3rd, fast (1.00 s),
normal, taking the 1′; vibrato C3 with neither manual through it; swell 100 %, drive 15 %, key
click −6.0 dB, brilliance +0.0, leakage −40.0 dB, release click −12.0 dB, upper +0.0, lower
−3.0, gain +6.9 dB; macros Drive · Fast · Click · Brilliance at 0 % reaching drive (½),
rot.speed (¼), click (0.3) and brilliance (½). Parameters from cantus-core/src/inst/organ.rs;
laws from cantus-dsp organum_wheels.rs (drawbar_gain) and organum_scanner.rs (10 taps of
0.11 ms, C3 spans 10).
"""
import math

from common7 import frame, standard_sheets, data_open, data_close, tw
import common7 as _c7
from svgkit import MONO, SANS, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "organum"
NAME_ES = "Organum (órgano de ruedas fónicas)"
DIRS = {"A": "«Consola»", "B": "«Tabs»"}
PICK = "A"
W, H = 1040, 680
HEAD, FOOT = 28, 24
TOP, BOT = HEAD, H - FOOT


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c7.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# The printed chart is light in every theme (Display::Paper), a step dimmer at night.
THEMES = {
    "slate": dict(GLOW=0, CASE=("#241c17", "#18120e"), WOOD=("#4a3727", "#3a2a1d", "#2d2017"), GRAIN="#5d4632",
                  EDGE="#0f0a07", LABEL="#efe3d2", DIM="#c9b49b", INK="#fbf3e7", ACC="#84d24b", AMBER="#f1a53a",
                  WELL="#150f0b", WELL_EDGE="#000000", RULE="#6b553f", SHADE=0.45, SCALE="#c8b195",
                  DIAL=("#6a5240", "#3f2f22", "#22180f"), PAPER="#efe8d6", PAPER2="#e6dec9", PGRID="#c4cfd6",
                  PGRID2="#d6dde2", PINK="#3a2e22", PDIM="#6d5c49", TAB=("#fbf4e2", "#e9dcbd", "#bfae8c"),
                  TAB_OFF=("#cdbf9f", "#b3a383", "#8f8165"), TAB_INK="#2d2216", TAB_OFF_INK="#342a1e",
                  KEYS="#f6f3ec", BLACK="#17120e", VIOLET="#b48cf0", SCREW="#a8957d", CHIP="#d6b16f"),
    "paper": dict(GLOW=0, CASE=("#d9c6ae", "#c7b095"), WOOD=("#e8d6bd", "#dcc6a7", "#ccb18f"), GRAIN="#c9ad88",
                  EDGE="#8c7254", LABEL="#33251a", DIM="#4b3826", INK="#1d140c", ACC="#2c5510", AMBER="#9a5a07",
                  WELL="#fbf6ee", WELL_EDGE="#9c8466", RULE="#b29673", SHADE=0.14, SCALE="#5d4834",
                  DIAL=("#7a5f49", "#4d392a", "#2a1e14"), PAPER="#f4eedd", PAPER2="#ebe3cf", PGRID="#c4cfd6",
                  PGRID2="#d6dde2", PINK="#3a2e22", PDIM="#6d5c49", TAB=("#fffaf0", "#f1e6cc", "#c9b896"),
                  TAB_OFF=("#d8cbad", "#c3b394", "#9c8e72"), TAB_INK="#2d2216", TAB_OFF_INK="#4d4130",
                  KEYS="#fbf9f4", BLACK="#1d1712", VIOLET="#7444c4", SCREW="#9c8466", CHIP="#634208"),
    "night": dict(GLOW=2.4, CASE=("#16100c", "#0d0907"), WOOD=("#382a1e", "#2b2016", "#1f1710"), GRAIN="#47362a",
                  EDGE="#050302", LABEL="#e8dccb", DIM="#c2ad94", INK="#f7efe2", ACC="#7cc947", AMBER="#e89a30",
                  WELL="#0d0906", WELL_EDGE="#000000", RULE="#5a4634", SHADE=0.55, SCALE="#bea78c",
                  DIAL=("#5e4838", "#38291d", "#1d140d"), PAPER="#ddd5c2", PAPER2="#d3cab5", PGRID="#b3bec4",
                  PGRID2="#c5cdd1", PINK="#33281d", PDIM="#5f5040", TAB=("#efe6d0", "#dccfaf", "#b2a280"),
                  TAB_OFF=("#c0b292", "#a69677", "#83755a"), TAB_INK="#2a1f14", TAB_OFF_INK="#2b2318",
                  KEYS="#e9e5dc", BLACK="#120e0b", VIOLET="#ad86ec", SCREW="#9a8770", CHIP="#c9a565"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# Amber printed on the chart (≥ 4.5:1 on its cream in every theme).
AMBER_P = "#7a3d00"

# ------------------------------------------------------------------ the state (today's shot)
FEET = ["16′", "5⅓′", "8′", "4′", "2⅔′", "2′", "1⅗′", "1⅓′", "1′"]
RATIO = [0.5, 1.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0]
KIND = ["brown", "brown", "white", "white", "black", "white", "black", "black", "white"]
UPPER = [8, 8, 8, 0, 0, 0, 0, 0, 0]
NOTE_OF = ["C3", "G4", "C4", "C5", "G5", "C6", "E6", "G6", "C7"]   # what each adds to a C4
HORN_RPM, HORN_TO, DRUM_RPM, DRUM_TO = 318, 420, 131, 357
HORN_ANG, DRUM_ANG = 0.13, 0.62          # turns (telemetry)
SPEED = 2                                # 0 stop, 1 slow, 2 fast
PERC_ON, PERC_THIRD, PERC_FAST, PERC_SOFT, PERC_STEAL = True, True, True, False, True
PERC_T60 = 1.00
PERC_ENV = 0.35                          # the telemetry's percussion level now
VIB_MODE, VIB_UP, VIB_LOW, SCAN_POS = 5, False, False, 0.64
VIB_MODES = ["V1", "V2", "V3", "C1", "C2", "C3"]
SPAN = [3, 6, 10]
TAPS, TAP_MS, VIB_HZ = 10, 0.11, 7.00

# (label key english, spanish, value, default, text, unit, mod reach (amount) or 0)
def nv(x, lo, hi):
    return (x - lo) / (hi - lo)


DIALS = [
    ("Preamp and swell", "Preamp. y expresión", [
        ("Swell", "Expresión", 1.0, 1.0, "100", "%", 0.0),
        ("Drive", "Saturación", 0.15, 0.2, "15", "%", 0.5),
        ("Key click", "Clic de tecla", nv(-6, -60, 6), nv(-6, -60, 6), "−6.0", "dB", 0.3)]),
    ("Tone", "Timbre", [
        ("Brilliance", "Brillo", 0.5, 0.5, "+0.0", "dB", 0.5),
        ("Leakage", "Fuga", nv(-40, -80, -20), nv(-40, -80, -20), "−40.0", "dB", 0.0),
        ("Release click", "Clic al soltar", nv(-12, -60, 6), nv(-12, -60, 6), "−12.0", "dB", 0.0)]),
    ("Output", "Salida", [
        ("Upper", "Superior", nv(0, -40, 6), nv(0, -40, 6), "+0.0", "dB", 0.0),
        ("Lower", "Inferior", nv(-3, -40, 6), nv(-3, -40, 6), "−3.0", "dB", 0.0),
        ("Gain", "Ganancia", nv(6.9, -48, 12), nv(0, -48, 12), "+6.9", "dB", 0.0)]),
]
MACROS = [("Drive", 0.5), ("Fast", 0.25), ("Click", 0.3), ("Brilliance", 0.5)]
MOD_SRC = ["MW", "EXPR", "AT", "SUS"]


def drawbar_db(p):
    """cantus-dsp organum_wheels::drawbar_gain in dB: 8 = 0 dB, 3 dB a step; 0 = off."""
    if p <= 0:
        return None
    if p >= 1:
        return -3.0 * (8 - p)
    return 20 * math.log10(p * 10 ** (-21 / 20))


# ------------------------------------------------------------------ parts
def case(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, CASE[0]), (1, CASE[1])]))


def wood(s, x, y, w, h, r=6, seed=3):
    """Material::Wood: walnut (maple in Paper) with a few long grain strokes, a lit top edge."""
    s.rect(x, y + 2, w, h, r, fill="#000", op=SHADE)
    s.rect(x, y, w, h, r, fill=s.lin([(0, WOOD[0]), (0.55, WOOD[1]), (1, WOOD[2])]), stroke=EDGE, sw=1)
    import random
    rnd = random.Random(seed)
    clip = s.clip(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>')
    s.open(clip=clip)
    for k in range(int(h / 9)):
        yy = y + 5 + k * 9 + rnd.uniform(-2, 2)
        amp, ph = rnd.uniform(1.0, 3.2), rnd.uniform(0, 6.28)
        pts = [(x + i * w / 24, yy + amp * math.sin(ph + i * 0.55)) for i in range(25)]
        s.poly(pts, stroke=GRAIN, sw=rnd.uniform(0.6, 1.3), op=0.35 if THEME != "paper" else 0.45)
    s.close()
    s.line(x + r, y + 1, x + w - r, y + 1, "#ffffff", 0.8, op=0.10 if THEME != "paper" else 0.6)


def caps(s, x, y, text, size=11.5, fill=None, anchor="start", track=0.10, weight=600):
    s.text(x, y, text, size, fill or LABEL, SANS, weight, anchor, track=track, upper=True)


def caps_w(text, size=11.5, track=0.10, weight=600):
    return tw(text.upper(), size, SANS, weight, track)


def title(s, x, y, text, w, lamp=None, size=12):
    """Plate::Engraved with rules: the green tab, the engraved name, a rule to the card's end;
    `lamp` (True/False) puts the card's amber pilot before the name (its power)."""
    tx = x
    if lamp is not None:
        pilot(s, x + 6, y - 4, lamp)
        tx = x + 17
    else:
        s.rect(x, y - 10, 3, 12, 1, fill=ACC)
        tx = x + 9
    caps(s, tx, y, text, size, track=0.12)
    x0 = tx + caps_w(text, size, 0.12) + 8
    if x0 < x + w - 6:
        s.line(x0, y - 4, x + w, y - 4, RULE, 1)


def pilot(s, cx, cy, on, r=4.6):
    """The pilot lamp's jewel: amber and lit when on, a dark faceted glass when off."""
    if on:
        s.circle(cx, cy, r * 2.4, fill=s.rad([(0, AMBER, 0.45 + 0.2 * (GLOW > 0)), (1, AMBER, 0)]))
        s.circle(cx, cy, r, fill=s.rad([(0, "#fff1cf"), (0.45, AMBER), (1, mix(AMBER, "#000000", 0.45))],
                                       cx=0.4, cy=0.35), stroke="#000", sw=0.6)
    else:
        s.circle(cx, cy, r, fill=s.rad([(0, "#6a5640"), (1, "#221811")], cx=0.4, cy=0.35), stroke="#000", sw=0.6)


def paper(s, x, y, w, h, r=3, fine=12):
    """Display::Paper: the printed chart, cream with a fine blue-grey grid (light in every theme)."""
    s.rect(x - 1, y - 1, w + 2, h + 2, r + 1, fill="#000", op=0.45)
    s.rect(x, y, w, h, r, fill=s.lin([(0, PAPER), (1, PAPER2)]))
    for gx in range(int(x + fine), int(x + w), fine):
        s.line(gx, y + 1, gx, y + h - 1, PGRID2 if (gx - x) % (fine * 4) else PGRID, 0.7)
    for gy in range(int(y + fine), int(y + h), fine):
        s.line(x + 1, gy, x + w - 1, gy, PGRID2 if (gy - y) % (fine * 4) else PGRID, 0.7)


def vwell(s, cx, y, w, value, unit, size=12.5, h=21):
    well(s, cx - w / 2, y, w, h, 2, ground=WELL, edge=WELL_EDGE)
    if unit:
        vw, uw = tw(value, size, MONO, 500), tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 3 + uw) / 2
        s.text(x0, y + h / 2 + size * 0.36, value, size, INK, MONO, 500)
        s.text(x0 + vw + 3, y + h / 2 + size * 0.36, unit, 11, DIM, SANS, 500)
    else:
        s.text(cx, y + h / 2 + size * 0.36, value, size, INK, MONO, 500, "middle")


def dial(s, cx, cy, r, v, default=0.0, reach=0.0, numbers=True):
    """KnobShape::Dial: a numbered dial (0 … 10 printed round it) under a walnut-brown knob
    with a lit ivory index; the value's arc from the default in the magic-eye green, the
    default's notch, and a macro's reach as the kit's violet modulation ring outside."""
    for i in range(11):
        a = ang(i / 10)
        big = i % 5 == 0
        s.line(*pt(cx, cy, r + 4, a), *pt(cx, cy, r + (8.5 if big else 6.5), a), SCALE, 1.3 if big else 0.9)
        if numbers and big:
            lx, ly = pt(cx, cy, r + 15, a)
            s.text(lx, ly + 4, str(i), 11, DIM, MONO, 500, "middle")
    if reach > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(v), ang(min(1.0, v + reach))), stroke=VIOLET, sw=3,
               extra=' stroke-linecap="round"')
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.6, ang(min(v, default)), ang(max(v, default))), stroke=ACC, sw=3,
               extra=' stroke-linecap="round"')
    if 1e-3 < default < 1 - 1e-3:
        a = ang(default)
        s.line(*pt(cx, cy, r + 3.5, a), *pt(cx, cy, r + 10, a), INK, 2, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, DIAL[0]), (0.6, DIAL[1]), (1, DIAL[2])]))
    n = int(r * 1.5)
    for i in range(n):
        a = 2 * math.pi * i / n
        s.line(*pt(cx, cy, r * 0.82, a), *pt(cx, cy, r - 0.8, a), mix(DIAL[0], "#ffffff", 0.18), 0.7, op=0.7)
    s.circle(cx, cy, r - 0.6, fill="none", stroke=mix(DIAL[0], "#ffffff", 0.40), sw=1.3)
    s.circle(cx, cy, r * 0.66, fill=s.rad([(0, mix(DIAL[0], "#ffffff", 0.12)), (1, DIAL[1])], cx=0.4, cy=0.3, r=0.85))
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.18, a), *pt(cx, cy, r - 2, a), "#f4ead6", max(2.0, r * 0.10))


def stop_tab(s, x, y, w, h, word, on, size=11.5):
    """The skin's ivory stop tab (`stop_tab`): pressed down and lit when on (a full ivory face,
    its word dark, a warm shadow under the lip); rocked back when off (a shorter, darker face
    under the rail's shadow, its word still legible)."""
    if on:
        s.rect(x, y + 2, w, h, 4, fill="#000", op=0.45)
        s.rect(x, y, w, h, 4, fill=s.lin([(0, TAB[0]), (0.7, TAB[1]), (1, TAB[2])]), stroke="#3a2c1e", sw=0.8)
        s.line(x + 4, y + h - 1.2, x + w - 4, y + h - 1.2, "#7a5f3e", 1.2, op=0.6)
        if GLOW:
            s.rect(x - 2, y - 2, w + 4, h + 4, 6, fill=TAB[0], op=0.10)
        s.text(x + w / 2, y + h / 2 + size * 0.36, word, size, TAB_INK, SANS, 600, "middle")
    else:
        s.rect(x, y + 1, w, h, 4, fill="#000", op=0.35)
        s.rect(x, y, w, h, 4, fill=s.lin([(0, TAB_OFF[2]), (0.35, TAB_OFF[1]), (1, TAB_OFF[0])]),
               stroke="#2a1f14", sw=0.8)
        s.rect(x + 1, y + 1, w - 2, 5, 3, fill="#000", op=0.22)
        s.text(x + w / 2, y + h / 2 + size * 0.36 + 1, word, size, TAB_OFF_INK, SANS, 500, "middle")


def drawbar(s, cx, rail, step, value, kind, foot):
    """A drawbar hanging from the rail, pulled out `value` steps: the shaft printed with its
    numbers 1 … 8 (the one at the rail's lip is its setting), the tip in the B-3's colour."""
    shaft_w = 12
    bottom = rail + value * step
    col = {"brown": ("#8b5a2b", "#5c3815", "#f4e6cf"), "white": ("#fbf8f1", "#d9d1c2", "#2a1f14"),
           "black": ("#2b2520", "#0f0c0a", "#f4e6cf")}[kind]
    if value > 0:
        s.rect(cx - shaft_w / 2, rail, shaft_w, bottom - rail, 1.5,
               fill=s.lin([(0, "#d8cfbd"), (0.5, "#f2ecdf"), (1, "#bdb29c")], x2=1, y2=0))
        for n in range(1, int(value) + 1):
            yy = rail + (value - n) * step + step * 0.62
            s.line(cx - shaft_w / 2, rail + (value - n) * step, cx + shaft_w / 2, rail + (value - n) * step,
                   "#8f8370", 0.7)
            s.text(cx, yy + 3.5, str(n), 11, "#4a3e2e", MONO, 500, "middle")
    tw_, th = 31, 24
    s.rect(cx - tw_ / 2, bottom + 2, tw_, th, 6, fill="#000", op=0.5)
    s.rect(cx - tw_ / 2, bottom, tw_, th, 6, fill=s.lin([(0, col[0]), (1, col[1])]),
           stroke="#000" if kind != "white" else ("#7d715e" if THEME != "paper" else "#4f4332"),
           sw=0.8 if not (kind == "white" and THEME == "paper") else 1.4)
    s.line(cx - tw_ / 2 + 5, bottom + 2, cx + tw_ / 2 - 5, bottom + 2, "#ffffff", 0.9, op=0.35)
    s.text(cx, bottom + th / 2 + 4.6, str(int(value)), 13, col[2], MONO, 600, "middle")


# ------------------------------------------------------------------ the sections
COLS = [60 + i * 38 for i in range(9)]   # the drawbars' (and the chart's) columns


def drawbar_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=11)
    title(s, x + 12, y + 20, "Manual superior" if es else "Upper manual", w - 140)
    # the registration on an ivory plate, as the console prints it (2 · 4 · 3)
    reg = "".join(str(v) for v in UPPER)
    txt = f"{reg[:2]} {reg[2:6]} {reg[6:]}"
    pw = 118
    s.rect(x + w - pw - 10, y + 8, pw, 22, 3, fill=s.lin([(0, TAB[0]), (1, TAB[1])]), stroke="#3a2c1e", sw=0.8)
    s.text(x + w - 10 - pw / 2, y + 24, txt, 13, TAB_INK, MONO, 600, "middle")
    # the rail the bars hang from
    rail = y + 46
    s.rect(x + 8, rail - 12, w - 16, 12, 2, fill=s.lin([(0, mix(WOOD[2], "#000000", 0.35)), (1, mix(WOOD[2], "#000000", 0.6))]))
    s.line(x + 8, rail, x + w - 8, rail, "#000", 1.2, op=0.6)
    chan = mix(WOOD[2], "#000000", 0.30) if THEME != "paper" else mix(WOOD[2], "#000000", 0.12)
    for i, cx in enumerate(COLS):
        cx += x - 10
        s.rect(cx - 8, rail, 16, 8 * 22 + 4, 3, fill=chan, op=0.55)
        for n in range(1, 9):
            s.line(cx - 8, rail + n * 22, cx - 5, rail + n * 22, DIM, 0.8, op=0.5)
        s.rect(cx - 9, rail - 9, 18, 7, 2, fill="#0b0806")
        drawbar(s, cx, rail, 22, UPPER[i], KIND[i], FEET[i])
        s.text(cx, y + h - 14, FEET[i], 12.5, LABEL, SANS, 600, "middle")


def sound_card(s, x, y, w, h, es=False):
    """What each drawbar sounds under a C4, in the bars' own columns: its level from the
    drawbar law, the note it adds; the percussion's third and the 1′ it takes."""
    wood(s, x, y, w, h, seed=12)
    title(s, x + 12, y + 20, "Lo que suena en un Do4" if es else "What it sounds on a C4", w - 24)
    px, py, pw, ph = x + 10, y + 30, w - 20, h - 40
    paper(s, px, py, pw, ph)
    base, top = py + ph - 22, py + 24
    def ydb(db):
        return base - (base - top) * (1 + db / 24.0)
    for db in (0, -12, -24):
        s.line(px + 22, ydb(db), px + pw - 4, ydb(db), PGRID, 0.9)
        s.text(px + 4, ydb(db) + 4, f"{db}" if db else "0", 11, PDIM, MONO, 500)
    s.text(px + pw - 6, py + 14, "dB · 3 dB a step" if not es else "dB · 3 dB por paso", 11, PDIM, SANS, 500, "end")
    lx = px + 30
    s.rect(lx, py + 6, 10, 10, 1, fill=PINK)
    s.text(lx + 14, py + 15, "drawbar" if not es else "barra", 11, PINK, SANS, 500)
    lx += 14 + tw("drawbar" if not es else "barra", 11, SANS, 500) + 12
    s.rect(lx, py + 6, 10, 10, 1, fill="none", stroke=AMBER_P, sw=1.6)
    s.text(lx + 14, py + 15, "percussion" if not es else "percusión", 11, AMBER_P, SANS, 600)
    data_open(s)
    for i, cx in enumerate(COLS):
        cx += x - 10
        db = drawbar_db(UPPER[i])
        if i == 8 and PERC_ON and PERC_STEAL:
            continue
        if db is not None:
            s.rect(cx - 8, ydb(db), 16, base - ydb(db), 1, fill=PINK)
        if i == 4 and PERC_ON and PERC_THIRD:
            s.rect(cx - 8, ydb(0 if not PERC_SOFT else -6), 16, base - ydb(0), 1, fill="none", stroke=AMBER_P, sw=1.8)
    data_close(s)
    for i, cx in enumerate(COLS):
        cx += x - 10
        on = UPPER[i] > 0 or (i == 4 and PERC_ON and PERC_THIRD)
        s.text(cx, base + 15, NOTE_OF[i], 11, PINK if on else PDIM, MONO, 600 if on else 500, "middle")
        if i == 8 and PERC_ON and PERC_STEAL:
            s.line(cx - 6, base - 14, cx + 6, base - 2, PDIM, 1.4)
            s.line(cx - 6, base - 2, cx + 6, base - 14, PDIM, 1.4)
            s.text(cx, base - 20, "taken" if not es else "tomada", 11, PDIM, SANS, 500, "middle")


def cabinet_front(s, x, y, w, h, es=False):
    """The cabinet from the front on the chart: the horn turning on top (its bells foreshortened
    by its angle now), the drum below with its scoop where it faces; each rotor's speed now and
    where it is heading."""
    paper(s, x, y, w, h)
    cx = x + w * 0.36
    cw = w * 0.56
    cab_top, cab_bot = y + 14, y + h - 12
    s.rect(cx - cw / 2, cab_top, cw, cab_bot - cab_top, 4, fill="none", stroke=PINK, sw=1.6)
    # the louvres
    for k in range(6):
        ly = cab_top + 14 + k * 7
        s.line(cx - cw / 2 + 10, ly, cx - cw / 2 + 26, ly, PDIM, 1.2)
        s.line(cx + cw / 2 - 26, ly, cx + cw / 2 - 10, ly, PDIM, 1.2)
    mid = cab_top + (cab_bot - cab_top) * 0.48
    s.line(cx - cw / 2, mid, cx + cw / 2, mid, PINK, 1.2)
    data_open(s)
    # the horn: a rotor with its speaking bell one way and a short dummy the other; seen from
    # the front each arm's length goes as cos(angle), the bell's mouth opens as |sin(angle)|
    hy = cab_top + (mid - cab_top) * 0.58
    a = 2 * math.pi * HORN_ANG
    L = cw * 0.40
    c, sn = math.cos(a), math.sin(a)
    ex = cx + L * c
    mouth = 3 + 11 * abs(sn)
    s.poly([(cx, hy - 3), (ex, hy - 11), (ex, hy + 11), (cx, hy + 3)], fill=PINK, op=0.85, closed=True)
    s.path(f"M{ex:.1f},{hy - 11} A{mouth:.1f},11 0 0 {1 if c > 0 else 0} {ex:.1f},{hy + 11}", fill=PAPER2, stroke=PINK, sw=1.6)
    dx2 = cx - L * 0.55 * c
    s.line(cx, hy, dx2, hy, PINK, 4)
    s.circle(dx2, hy, 5, fill=PINK)
    s.circle(cx, hy, 5, fill=PAPER, stroke=PINK, sw=1.8)
    s.line(cx, hy + 5, cx, mid, PDIM, 1.4)
    data_close(s)
    # the two microphones before the cabinet, at the horn's height (today's L and R)
    for sgn, lab in ((-1, "L"), (1, "R")):
        mx = cx + sgn * (cw / 2 + 11)
        s.line(mx, hy, cx + sgn * (cw / 2 - 30), hy, PDIM, 0.9, dash="3 3")
        s.circle(mx, hy, 4.2, fill=PINK)
        s.text(mx, hy + 17, lab, 11, PINK, SANS, 600, "middle")
    data_open(s)
    # the drum: a cylinder, its scoop's window where it faces now (seen when it faces us)
    dy0, dy1 = mid + 18, cab_bot - 22
    dr = cw * 0.36
    ry = 6
    s.path(f"M{cx - dr},{dy0} L{cx - dr},{dy1} A{dr},{ry} 0 0 0 {cx + dr},{dy1} L{cx + dr},{dy0}",
           fill=PAPER2, stroke=PINK, sw=1.5)
    s.path(f"M{cx - dr},{dy0} A{dr},{ry} 0 0 1 {cx + dr},{dy0} A{dr},{ry} 0 0 1 {cx - dr},{dy0} Z",
           fill=PAPER, stroke=PINK, sw=1.5)
    b = 2 * math.pi * DRUM_ANG
    if math.cos(b) < 0.97:
        sx = cx + dr * math.sin(b)
        ww = max(3, 22 * abs(math.cos(b)))
        facing = math.cos(b) < 0
        s.rect(sx - ww / 2, dy0 + 7, ww, dy1 - dy0 - 10, 2, fill=PINK if facing else "none", op=0.75 if facing else 0.5,
               stroke=PINK, sw=1.2)
    s.line(cx, dy1 + ry, cx, cab_bot - 4, PDIM, 1.4)
    data_close(s)
    # the speeds: now, and where they are heading (Fast's)
    rx = cx + cw / 2 + 26
    for lab, now, to, yy in (("Horn" if not es else "Bocina", HORN_RPM, HORN_TO, hy),
                            ("Drum" if not es else "Tambor", DRUM_RPM, DRUM_TO, (dy0 + dy1) / 2 - 4)):
        s.text(rx, yy - 12, lab, 11.5, PINK, SANS, 600)
        s.text(rx, yy + 4, f"{now} rpm", 12, PINK, MONO, 600)
        s.text(rx, yy + 19, f"→ {to}", 11.5, PDIM, MONO, 500)
        bw = x + w - 8 - rx
        s.rect(rx, yy + 25, bw, 4, 2, fill=PGRID)
        data_open(s)
        s.rect(rx, yy + 25, bw * now / to, 4, 2, fill=AMBER_P)
        data_close(s)


def rotary_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=13)
    title(s, x + 12, y + 20, "Altavoz rotativo" if es else "Rotary speaker", w - 24, lamp=True)
    cabinet_front(s, x + 10, y + 32, w - 20, h - 82, es)
    names = ("Parado", "Lento", "Rápido") if es else ("Stop", "Slow", "Fast")
    tw_ = (w - 20 - 2 * 8) / 3
    for i, n in enumerate(names):
        stop_tab(s, x + 10 + i * (tw_ + 8), y + h - 42, tw_, 30, n, i == SPEED, 12.5)


def perc_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=14)
    title(s, x + 12, y + 20, "Percusión" if es else "Percussion", w - 24, lamp=PERC_ON)
    px, py, pw, ph = x + 10, y + 30, w - 20, 44
    paper(s, px, py, pw, ph, fine=11)
    t = f"Decay to −60 dB in {PERC_T60:.2f} s" if not es else f"Cae a −60 dB en {PERC_T60:.2f} s"
    s.text(px + 6, py + 13, t, 11, PINK, SANS, 500)
    data_open(s)
    x0, x1, y0, y1 = px + 6, px + pw - 8, py + 18, py + ph - 4
    s.poly([(x0, y1), (x0, y0), (x0 + (x1 - x0) / 1.1, y1)], fill=AMBER_P, op=0.18, closed=True)
    s.line(x0, y0, x0 + (x1 - x0) / 1.1, y1, AMBER_P, 2)
    # where the percussion is now (telemetry 0.35 = −9.1 dB, so 0.15 of its −60 dB fall)
    f = -20 * math.log10(PERC_ENV) / 60
    s.circle(x0 + (x1 - x0) / 1.1 * f, y0 + (y1 - y0) * f, 3.4, fill=AMBER_P)
    data_close(s)
    names = (("2.º", "3.º"), ("Rápida", "Lenta"), ("Normal", "Suave")) if es else \
        (("2nd", "3rd"), ("Fast", "Slow"), ("Normal", "Soft"))
    state = (1 if PERC_THIRD else 0, 0 if PERC_FAST else 1, 1 if PERC_SOFT else 0)
    gx, gy = x + 10, py + ph + 8
    pw2 = (w - 20 - 8) / 2
    for k, (pair, st) in enumerate(zip(names, state)):
        col, row = k % 2, k // 2
        bx = gx + col * (pw2 + 8)
        by = gy + row * 30
        tw_ = (pw2 - 4) / 2
        for j, n in enumerate(pair):
            stop_tab(s, bx + j * (tw_ + 4), by, tw_, 25, n, j == st, 11.5)
    stop_tab(s, gx + pw2 + 8, gy + 30, pw2, 25, "Toma el 1′" if es else "Takes the 1′", PERC_STEAL, 11.5)


def selector(s, cx, cy, r, pos, labels):
    """The vibrato's six-position selector: a chicken-head on a numbered dial plate, its
    positions printed round it."""
    n = len(labels)
    a0, a1 = math.radians(150), math.radians(390)
    for i, lab in enumerate(labels):
        a = a0 + (a1 - a0) * i / (n - 1)
        s.line(*pt(cx, cy, r + 3, a), *pt(cx, cy, r + 8, a), SCALE, 1.3)
        lx, ly = pt(cx, cy, r + 19, a)
        s.text(lx, ly + 4, lab, 11.5, INK if i == pos else DIM, SANS, 600 if i == pos else 500, "middle")
    a = a0 + (a1 - a0) * pos / (n - 1)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.55, filt=s.shadow(2.5, 2.5, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, DIAL[0]), (1, DIAL[2])]))
    s.circle(cx, cy, r - 0.6, fill="none", stroke=mix(DIAL[0], "#ffffff", 0.40), sw=1.3)
    tip = pt(cx, cy, r + 2, a)
    l1, l2 = pt(cx, cy, r * 0.42, a + math.pi / 2), pt(cx, cy, r * 0.42, a - math.pi / 2)
    tail = pt(cx, cy, r * 0.6, a + math.pi)
    s.poly([tip, l1, tail, l2], fill=s.lin([(0, "#2a1f17"), (1, "#0f0a07")]), closed=True, stroke="#000", sw=0.6)
    s.line(*pt(cx, cy, r * 0.1, a), *pt(cx, cy, r - 1, a), "#f4ead6", 2)


def vib_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=15)
    title(s, x + 12, y + 20, "Vibrato / coro" if es else "Vibrato / chorus", w - 24)
    px, py, pw, ph = x + 10, y + 30, w - 20, 36
    paper(s, px, py, pw, ph, fine=11)
    span = SPAN[VIB_MODE % 3]
    t = (f"{VIB_MODES[VIB_MODE]}: sweeps {(span - 1) * TAP_MS:.2f} ms of line at {VIB_HZ:.2f} Hz" if not es else
         f"{VIB_MODES[VIB_MODE]}: recorre {(span - 1) * TAP_MS:.2f} ms de línea a {VIB_HZ:.2f} Hz")
    s.text(px + 6, py + 13, t, 11, PINK, SANS, 500)
    ly = py + 26
    x0, x1 = px + 12, px + pw - 12
    dx = (x1 - x0) / (TAPS - 1)
    s.rect(x0 - 5, ly - 7, (span - 1) * dx + 10, 14, 4, fill=AMBER_P, op=0.16)
    s.line(x0, ly, x1, ly, PDIM, 1)
    for i in range(TAPS):
        s.circle(x0 + i * dx, ly, 2.6, fill=PDIM)
    if VIB_UP or VIB_LOW:
        data_open(s)
        sx = x0 + SCAN_POS * (x1 - x0)
        s.line(sx, ly - 10, sx, ly + 10, AMBER_P, 2.5)
        data_close(s)
    sel_cx, sel_cy = x + 62, y + h - 30
    selector(s, sel_cx, sel_cy, 19, VIB_MODE, VIB_MODES)
    tx = x + 132
    tw_ = (x + w - 10 - tx - 6) / 2
    names = ("Superior", "Inferior") if es else ("Upper", "Lower")
    s.text(tx, y + h - 54, "Through it" if not es else "Pasa por él", 11, DIM, SANS, 500)
    for i, (n, on) in enumerate(zip(names, (VIB_UP, VIB_LOW))):
        stop_tab(s, tx + i * (tw_ + 6), y + h - 46, tw_, 26, n, on, 11.5)
    if not (VIB_UP or VIB_LOW):
        s.text(x + w - 12, y + h - 10, "no manual goes through it" if not es else "ningún manual pasa por él", 11,
               DIM, SANS, 500, "end")


def dial_cards(s, x, y, w, h, es=False, r=20, gap=6, pad=8, size=11):
    """Three cards of numbered dials; each knob's slot as wide as its longer label (English or
    Spanish) plus air, the cards' widths shared out by those needs."""
    need = []
    for name, name_es, dials in DIALS:
        slots = [max(tw(l, size, SANS, 500), tw(le, size, SANS, 500), 2 * r + 14) + 10 for l, le, *_ in dials]
        head = max(caps_w(name, 12, 0.12), caps_w(name_es, 12, 0.12)) + 40 - 2 * pad
        if head > sum(slots):
            slots = [sl * head / sum(slots) for sl in slots]
        need.append(slots)
    total = sum(sum(sl) for sl in need) + 2 * pad * 3 + gap * 2
    k = (w - 0) / total
    cx0 = x
    for (name, name_es, dials), slots in zip(DIALS, need):
        cw = (sum(slots) + 2 * pad) * k
        wood(s, cx0, y, cw, h, seed=20 + len(name))
        title(s, cx0 + 12, y + 20, name_es if es else name, cw - 24)
        sx = cx0 + pad * k
        for (lab, lab_es, v, d, val, unit, reach), sl in zip(dials, slots):
            sw = sl * k
            cx = sx + sw / 2
            s.text(cx, y + 44, lab_es if es else lab, size, LABEL, SANS, 500, "middle")
            ky = y + 76
            dial(s, cx, ky, r, v, d, reach, numbers=False)
            vwell(s, cx, ky + r + 13, min(64, sw - 4), val, unit)
            sx += sw
        cx0 += cw + gap * k


def menu_key(s, x, y):
    """The card's ••• menu: a small key with three round dots."""
    key = mix(WOOD[2], "#000000", 0.35) if THEME != "paper" else mix(WOOD[0], "#ffffff", 0.35)
    s.rect(x, y, 26, 14, 3, fill=key, stroke=EDGE, sw=0.6)
    for k in range(3):
        s.circle(x + 7 + k * 6, y + 7, 1.6, fill=LABEL)


def macros_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=30)
    caps(s, x + 12, y + 22, "Macros", 12, track=0.12)
    menu_key(s, x + 12, y + 32)
    step = (w - 110) / 4
    for i, (name, amt) in enumerate(MACROS):
        cx = x + 104 + step * i
        dial(s, cx, y + h / 2 + 2, 19, 0.0, 0.0, 0.0, numbers=False)
        s.text(cx + 30, y + h / 2 - 2, name.upper(), 11.5, LABEL, SANS, 600, track=0.06)
        s.text(cx + 30, y + h / 2 + 14, "0 %", 12, INK, MONO, 500)


def mod_card(s, x, y, w, h, es=False):
    wood(s, x, y, w, h, seed=31)
    caps(s, x + 12, y + 22, "Modulación" if es else "Modulation", 12, track=0.12)
    menu_key(s, x + 12, y + 32)
    cx = x + 14 + caps_w("Modulación" if es else "Modulation", 12, 0.12) + 18
    cw = (x + w - 12 - cx - 3 * 6) / 4
    for i, n in enumerate(MOD_SRC):
        bx = cx + i * (cw + 6)
        s.rect(bx, y + 16, cw, 26, 3, fill=s.lin([(0, mix(WOOD[1], "#ffffff", 0.06)), (1, mix(WOOD[2], "#000000", 0.2))]),
               stroke=EDGE, sw=0.8)
        s.rect(bx + 3, y + 20, 3, 18, 1, fill=CHIP)
        s.text(bx + 12, y + 33, n, 11.5, LABEL, SANS, 600)


def keyboard(s, x, y, w, h):
    s.rect(x - 2, y - 2, w + 4, h + 4, 4, fill=mix(WOOD[2], "#000000", 0.4))
    n = 52
    kw = w / n
    for i in range(n):
        s.rect(x + i * kw, y, kw - 1, h, 1.5, fill=s.lin([(0, KEYS), (1, mix(KEYS, "#000000", 0.08))]))
    for i in range(n - 1):
        if i % 7 in (0, 1, 3, 4, 5):
            bx = x + (i + 1) * kw - kw * 0.32
            s.rect(bx, y, kw * 0.64, h * 0.62, 1.5, fill=s.lin([(0, "#3a332d"), (1, BLACK)]))


# ------------------------------------------------------------------ the boards
def option_a(theme="slate", es=False):
    use(theme)
    s = frame(UNIT, CASE[1], theme=theme, header=HEAD, footer=FOOT)
    case(s)
    drawbar_card(s, 10, 36, 384, 300, es)
    rotary_card(s, 404, 36, 308, 300, es)
    perc_card(s, 722, 36, 308, 144, es)
    vib_card(s, 722, 188, 308, 148, es)
    sound_card(s, 10, 344, 384, 146, es)
    dial_cards(s, 404, 344, 626, 146, es)
    macros_card(s, 10, 498, 590, 88, es)
    mod_card(s, 608, 498, 422, 88, es)
    keyboard(s, 12, 594, 1016, 54)
    return s


def option_b():
    """«Tabs»: every switch an ivory tab in one rank across the top, the drawbars wide in the
    middle, every dial in one row; no charts."""
    use("slate")
    s = frame(UNIT, CASE[1], header=HEAD, footer=FOOT)
    case(s)
    wood(s, 10, 36, 1020, 62, seed=40)
    tabs = [("Stop", SPEED == 0), ("Slow", SPEED == 1), ("Fast", SPEED == 2), ("Perc", PERC_ON), ("3rd", PERC_THIRD),
            ("Fast", PERC_FAST), ("Soft", PERC_SOFT), ("Takes 1′", PERC_STEAL), ("V1", False), ("V2", False),
            ("V3", False), ("C1", False), ("C2", False), ("C3", True), ("Upper", VIB_UP), ("Lower", VIB_LOW)]
    tw_ = (1000 - 15 * 4) / 16
    for i, (n, on) in enumerate(tabs):
        stop_tab(s, 20 + i * (tw_ + 4), 52, tw_, 32, n, on, 11.5)
    wood(s, 10, 106, 1020, 270, seed=41)
    title(s, 22, 126, "Upper manual", 990)
    rail = 150
    s.rect(18, rail - 12, 1004, 12, 2, fill=mix(WOOD[2], "#000000", 0.5))
    for i in range(9):
        cx = 90 + i * 105
        drawbar(s, cx, rail, 22, UPPER[i], KIND[i], FEET[i])
        s.text(cx, 368, FEET[i], 12.5, LABEL, SANS, 600, "middle")
    wood(s, 10, 384, 1020, 108, seed=42)
    allk = [d for _, _, ds in DIALS for d in ds]
    for i, (lab, _, v, d, val, unit, reach) in enumerate(allk):
        cx = 66 + i * 112
        s.text(cx, 404, lab, 11.5, LABEL, SANS, 500, "middle")
        dial(s, cx, 436, 20, v, d, reach, numbers=False)
        vwell(s, cx, 466, 70, val, unit)
    macros_card(s, 10, 498, 590, 88)
    mod_card(s, 608, 498, 422, 88)
    keyboard(s, 12, 594, 1016, 54)
    return s


def pairs():
    return [
        ("label on walnut", LABEL, WOOD[1], "text"), ("label on dark walnut", LABEL, WOOD[2], "text"),
        ("dim on walnut", DIM, WOOD[2], "text"), ("value in well", INK, WELL, "text"),
        ("unit in well", DIM, WELL, "text"), ("ink on chart", PINK, PAPER2, "text"),
        ("dim ink on chart", PDIM, PAPER2, "text"), ("amber on chart", AMBER_P, PAPER2, "text"),
        ("on tab word", TAB_INK, TAB[1], "text"), ("off tab word", TAB_OFF_INK, TAB_OFF[1], "text"),
        ("on tab against off tab", TAB[0], TAB_OFF[2], "ui"),
        ("value arc on walnut", ACC, WOOD[2], "ui"), ("macro reach on walnut", VIOLET, WOOD[2], "ui"),
        ("dial edge on its wood", mix(DIAL[0], "#ffffff", 0.40) if THEME != "paper" else DIAL[2], WOOD[2], "ui"),
        ("dial index on knob", "#f4ead6", DIAL[1], "ui"), ("default notch on walnut", INK, WOOD[2], "ui"),
        ("scale tick on walnut", SCALE, WOOD[2], "ui"), ("drawbar on chart", PINK, PAPER2, "ui"),
        ("green tab on walnut", ACC, WOOD[1], "ui"), ("white drawbar tip on walnut", "#fbf8f1" if THEME != "paper" else "#4f4332", WOOD[2], "ui"),
        ("brown tip number", "#f4e6cf", "#5c3815", "text"), ("white tip number", "#2a1f14", "#d9d1c2", "text"),
        ("shaft number", "#4a3e2e", "#e3dccd", "text"), ("plate digits", TAB_INK, TAB[1], "text"),
        ("drawbar footage", LABEL, WOOD[2], "text"), ("chip bar on chip", CHIP, WOOD[2], "ui"),
    ]


TEXT = dict(
    hoy_es="Las barras armónicas con carácter (8.º de la auditoría en personalidad), pero en tarjetas genéricas: "
           "las barras como deslizadores verticales con su número al pie, el altavoz rotativo visto desde arriba "
           "como el de Rota, la percusión y el vibrato como pares de pastillas oscuras, nueve perillas pequeñas en "
           "tres tarjetas iguales; las teclas de marfil de su piel no aparecen.",
    piel_es="Se conserva: nogal, el verde del ojo mágico y el ámbar de la luz piloto, perillas de esfera numerada, las "
            "teclas de registro de marfil (su pintor propio), las barras y el rotor sobre un gráfico impreso, "
            "letras grabadas con reglas.",
    A_es="La consola como la encuentra el organista: las nueve barras cuelgan de un riel de nogal, sacadas tanto "
         "como están puestas, numeradas 1…8 en el vástago y con la punta marrón, blanca o negra del B-3; la "
         "registración en una placa de marfil. Debajo, en el gráfico impreso y en las mismas columnas, lo que suena "
         "cada barra en un Do4: su nivel por la ley de la barra (8 = 0 dB, 3 dB por paso), la nota que añade, la "
         "tercera de la percusión y el 1′ que toma. Al lado el gabinete de frente (bocina y tambor girando, su "
         "velocidad ahora y hacia dónde va) con Parado · Lento · Rápido como tres teclas de marfil; la percusión "
         "como las teclas del B-3 sobre su caída; el vibrato con su selector de seis posiciones (V1…C3), la línea "
         "del escáner y las teclas de los manuales; tres filas de perillas numeradas; macros, modulación y teclado "
         "como hoy.",
    B_es="La consola de teclas: todos los interruptores en una fila de teclas de marfil arriba, las barras anchas "
         "en el centro, todas las perillas en una fila; sin gráficos.",
    why_es="A dice qué suena cada barra justo debajo de ella y le da a cada interruptor su tecla de marfil, como el "
           "instrumento; B es fiel al B-3 pero no enseña nada de lo que suena.",
    fault_en="drawbars with character, but generic cards: the drawbars as vertical sliders numbered at the foot, the "
             "rotary seen from above as Rota's, percussion and vibrato as dark pill pairs, nine small knobs in "
             "three equal cards; the skin's ivory stop tabs never shown",
    A_en="«Console»: the nine drawbars hang from a walnut rail, pulled out as set, numbered 1…8 on the shaft and "
         "tipped brown, white or black as the B-3's, the registration on an ivory plate; under them on the "
         "printed chart, in the same columns, what each sounds on a C4 (its level by the drawbar law, 8 = 0 dB and "
         "3 dB a step; the note it adds; the percussion's third; the 1′ it takes); the cabinet from the front "
         "(horn and drum turning, speed now and where it heads) over Stop · Slow · Fast as ivory tabs; "
         "percussion as the B-3's tabs over its decay; the vibrato's six-position selector with its scanner line "
         "and the manuals' tabs; three rows of numbered dials; macros, modulation and keyboard as today",
    B_en="«Tabs»: every switch an ivory tab in one rank across the top, the drawbars wide in the middle, every "
         "dial in one row; no charts (a direction sketch: no rotary picture, no readings)",
    why_en="A shows what each drawbar sounds right under it and gives every switch its ivory tab, as the "
           "instrument does; B is true to the B-3 but shows nothing of the sound",
)

PASSES = [
    dict(n=1, lenses=(4, 4, 4, 4, 4), score=8.0,
         changed=["First board: the drawbars hanging from the rail over the chart of what they sound, the "
                  "cabinet from the front with the speed tabs, percussion and vibrato as tabs and a selector, "
                  "three dial rows, macros, modulation, keyboard"],
         still=["the chart's dB scale under the first column; Leakage and Release click touching; the sweep read "
                "1.10 ms (span × 0.11) where today's law gives 0.99"]),
    dict(n=2, lenses=(5, 4, 5, 5, 4), score=9.2,
         changed=["the drawbars' columns 45 → 38 px (tips 31 wide) so the dial row gets 626 px: each dial's slot as "
                  "wide as its longer label in English or Spanish, the cards' widths shared out by those needs and "
                  "their titles; the chart's dB scale (0, −12, −24) clear of the first column",
                  "the scanner's sweep by its law, (span − 1) × 0.11 ms = 0.99 ms for C3, as today",
                  "the cabinet redrawn: the speaking bell flared and foreshortened by the horn's angle, the dummy "
                  "arm, the drum a cylinder with its scoop's window where it faces",
                  "Spanish: «Preamp. y expresión» (the full «Preamplificador y expresión» does not fit a third of "
                  "the row)"],
         still=["compare mark by mark with today; contrast on Paper and Night"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["compared with today's 200 % shot mark by mark: the L and R microphones of today's rotary card "
                  "were missing — drawn before the cabinet at the horn's height on dashed leads; the modulation "
                  "chips carry today's gold bar (not invented colours); everything else found: the registration "
                  "88 8000 000, the nine tips and their B-3 colours, the footages, the rotary's pilot, Horn 318 → "
                  "420 and Drum 131 → 357 rpm, Stop / Slow / Fast, the percussion's pilot, its decay «to −60 dB in "
                  "1.00 s» and the dot of its level now, 2nd / 3rd, Fast / Slow, Normal / Soft, Takes the 1′, the "
                  "scanner's line and span, «no manual goes through it», V1 … C3, Upper and Lower, the nine dials "
                  "with their values, the violet reach of Drive, Key click and Brilliance (macros 1, 3, 4), Gain's "
                  "green arc from 0 dB, every default notch, the macros' and modulation's ••• menus, the keyboard",
                  "turns from cantus-core's ranges (click −60 … +6, leak −80 … −20, levels −40 … +6, gain −48 … +12)",
                  "contrast: off tab words darker (≥ 4.76:1 in every theme), Paper's dim ink, green arc and chip "
                  "bars, Night's amber on the chart; the ••• keys light on Paper",
                  "each drawbar's channel recessed in the wood, its eight steps ticked, so the bars pushed in read "
                  "as travel, not empty wood",
                  "the vibrato's chart 36 px tall so the selector's V3 and C1 clear it"],
         still=["the percussion's envelope dot was placed by eye"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the percussion's dot where the law puts it: the telemetry's level 0.35 is −9.1 dB, 0.15 of its "
                  "fall to −60 dB in 1.00 s",
                  "self-review at 100 % and 2× in Slate, Paper and Night and in Spanish: nothing touches, nothing "
                  "over data, every control of today's Play view present; measure2: covered none, smallest text 11 "
                  "px, nine dials 40.1 px and four macros 38.1 px visible, densest 200 × 200 the drawbars' shafts "
                  "(36 items against a median of 17: their printed steps, earned)"],
         still=["new strings for the code: «What it sounds on a C4», «drawbar», «percussion», «dB · 3 dB a step», "
                "«taken», «Through it» and their Spanish; «Preamp. y expresión» as the Spanish card title",
                "for the code: the chart's columns follow the drawbars' (the same x); the percussion's hollow bar is "
                "drawn at its normal level (0 dB), Soft lowers it by perc.soft; the horn's foreshortening and the "
                "scoop come from tel::HORN_ANGLE and DRUM_ANGLE; Night's bloom as the kit's glow rings",
                "differs from today on purpose: the rotary seen from the front instead of from above (Rota's A owns "
                "the view from above and the half-moon); the percussion and vibrato pairs as ivory stop tabs (the "
                "skin's own switch) and the vibrato's six modes as the B-3's chicken-head selector; the "
                "registration's sound shown under the bars (new)"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", es=True), UNIT, "A-es")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (10, 36, 440, 340), "Slate: las barras y su registración"),
                     ("slate", (10, 340, 440, 494), "Slate: lo que suena cada barra"),
                     ("paper", (446, 36, 1030, 340), "Paper: el rotor, la percusión y el vibrato"),
                     ("night", (446, 340, 1030, 494), "Night: las perillas")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


EXTRA = [("organum-A-es.png", "A en español (Slate)")]

if __name__ == "__main__":
    main()
