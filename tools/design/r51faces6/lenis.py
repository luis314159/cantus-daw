"""Lenis (the resonance suppressor, 1340 × 900) — round 51 faces, sixth batch (design only).

Its skin kept (kit/skin/side_fxb.rs LENIS, Laboratory): a bench analyser — an enamelled
instrument on a lab bench, its spectrum a teal phosphor trace on a dark graticule, the cuts in a
second phosphor (rose); cap knobs (KnobShape::Cap), lamp keys (SwitchShape::Lamp), a badge plate
(Plate::Badge), fine printed rules, screws, the turned Depth dial, seven-segment readouts behind
smoked glass, BNC sockets with their signal lamps, the maker's emblem.

A «Banco» (pick): the whole window is the instrument. The screen shows *why* a peak is cut: the
    spectrum in, the outline the detector judges it against (Sharpness sets its width), the
    threshold over that outline (Selectivity sets its height), and what is shaved off each peak
    hatched in rose between the spectrum in and out, the cut per frequency hanging from the top,
    the focus curve under it on the same axis with the From / To limits and the six bands. The
    right column holds the heroes on the enamel at full size — the turned Depth dial, Sharpness
    and Selectivity beside the readouts and the lamp keys; the tiny strip of cards is gone: Time,
    Focus, the focus band and Output are printed sections of the same front panel, every knob 44 px.
B «Esfera»: the Depth dial as a big clock face in the middle, the spectrum a slim strip over it,
    the other controls round the dial.

Every curve is computed from the DSP's law (crates/cantus-dsp/src/lenis_detect.rs): the outline
a robust smooth over envelope_octaves(sharpness) (peaks clipped at +1 dB, three times), the
threshold 1.5 + 5·selectivity dB, the cut depth · gate · excess with the soft gate e/(e + 4),
never below the outline nor past 30 dB, weighted by focus_weight (the limits fading over ⅓ oct).
"""
import math

from common6 import frame, standard_sheets, data_open, data_close, tw
import common6 as _c6
from svgkit import COND, MONO, SANS, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "lenis"
NAME_ES = "Lenis (supresor de resonancias)"
DIRS = {"A": "«Banco»", "B": "«Esfera»"}
PICK = "A"
W, H = 1340, 900
TOP, BOT = 38, 876


def save(s, unit, tag, tries=3):
    for k in range(tries):
        try:
            return _c6.save(s, unit, tag)
        except Exception:
            if k == tries - 1:
                raise


# ---------------------------------------------------------------- the instrument's own colours
# The graticule glass is dark in every theme (Display::Scope); the enamel is the instrument's and
# stays (dimmer at night, a lamp over it); the bench round it follows the theme.
GLASS = "#071412"
GLASS_HI = "#0c1f1c"
GRID = "#12302b"
GRID_HI = "#1c4640"
G_INK = "#d8f3ee"
G_DIM = "#9cc7c0"
TEAL = "#4fd8c2"        # accent (168°, .62, .60)
TEAL_HI = "#b9fff1"
ROSE = "#ee7f98"        # second (348°, .72, .68)
ROSE_HI = "#ffc2cf"
AMBER = "#e8c46a"       # the focus curve, as today
OUTLINE = "#f2f6f5"

THEMES = {
    "slate": dict(GLOW=0, BENCH=("#262c31", "#1b2024"), ENAMEL=("#d3dcd8", "#bcc8c3"), EDGE="#5d6a65",
                  INK="#17211e", LABEL="#1f2b27", DIM="#3b4a45", RULE="#7f8f89", SHADE=0.40,
                  SKIRT="#20272a", RIM="#596a66", SCALE="#33413d", WELL="#0d1513", WELL_EDGE="#000000",
                  V_INK="#e6f4f0", V_DIM="#a9c4bd", KEY="#2a3134", KEY_EDGE="#0b0f10", LAMP_OFF="#1a2a28",
                  SEG_OFF="#3a1216", SEG="#ff4d4d", SMOKE="#150708", STRIP="#24302d", ARC="#0a6556"),
    "paper": dict(GLOW=0, BENCH=("#e5e8e6", "#d6dbd8"), ENAMEL=("#d6dfdb", "#c3cec9"), EDGE="#7d8a85",
                  INK="#121c19", LABEL="#1a2622", DIM="#34433e", RULE="#7a8a84", SHADE=0.18,
                  SKIRT="#20272a", RIM="#596a66", SCALE="#2f3d39", WELL="#0d1513", WELL_EDGE="#000000",
                  V_INK="#e6f4f0", V_DIM="#a9c4bd", KEY="#2a3134", KEY_EDGE="#0b0f10", LAMP_OFF="#1a2a28",
                  SEG_OFF="#3a1216", SEG="#ff4d4d", SMOKE="#150708", STRIP="#24302d", ARC="#0a6556"),
    "night": dict(GLOW=2.2, BENCH=("#0e1113", "#080a0b"), ENAMEL=("#a3aea9", "#8e9a95"), EDGE="#3c4744",
                  INK="#0b1210", LABEL="#0f1715", DIM="#24302c", RULE="#55635e", SHADE=0.55,
                  SKIRT="#181d20", RIM="#4a5a56", SCALE="#1f2a27", WELL="#060b0a", WELL_EDGE="#000000",
                  V_INK="#dcefe9", V_DIM="#9fbdb5", KEY="#202629", KEY_EDGE="#050708", LAMP_OFF="#132220",
                  SEG_OFF="#2c0d10", SEG="#ff4d4d", SMOKE="#0f0506", STRIP="#1b2523", ARC="#03332c"),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ---------------------------------------------------------------- the unit's state (preset Gentle)
DEPTH, SHARP, SELECT = 0.5, 0.5, 0.5
ATT, REL = 5.0, 80.0
LO_HZ, HI_HZ = 150.0, 20000.0
QUAL, CURVE, DELTA, CHAN = 1, 0, 0, 0
MIX, OUT_DB = 1.0, 0.7
BANDS = [(False, 150.0, 0.0, 1.0), (False, 400.0, 0.0, 1.0), (False, 1000.0, 0.0, 1.0),
         (False, 2500.0, 0.0, 1.0), (False, 5000.0, 0.0, 1.0), (False, 10000.0, 0.0, 1.0)]
PICKED = 0
LATENCY_MS = 10.6       # Standard: 1024 points at 48 kHz (lenis.rs Quality::geometry)


def vlog(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


def vlin(v, lo, hi):
    return (v - lo) / (hi - lo)


# ---------------------------------------------------------------- the law (lenis_detect.rs)
def envelope_octaves(sharp):
    return 3.0 * 0.125 ** max(0.0, min(1.0, sharp))


def threshold_db(select):
    return 1.5 + 5.0 * max(0.0, min(1.0, select))


def gate(e):
    return e / (e + 4.0) if CURVE == 0 else min(e / 2.0, 1.0)


def focus_weight(hz):
    o = math.log2(hz)

    def edge(d):
        if d <= 0:
            return 1.0
        if d >= 1 / 3:
            return 0.0
        return 0.5 + 0.5 * math.cos(math.pi * d / (1 / 3))
    lim = edge(math.log2(LO_HZ) - o) * edge(o - math.log2(HI_HZ))
    w = 1.0
    for on, bhz, amt, wid in BANDS:
        if on:
            d = abs(o - math.log2(bhz))
            if d < wid:
                w += amt * (0.5 + 0.5 * math.cos(math.pi * d / wid))
    return lim * max(0.0, min(2.0, w))


N = 420
_R = __import__('random').Random(11)
JIT = [(_R.uniform(0.25, 0.75), _R.uniform(6, 60), _R.uniform(0, 6.3)) for _ in range(9)]
FREQS = [20.0 * 1000.0 ** (i / (N - 1)) for i in range(N)]


def spectrum_in():
    """A sung vocal over a guitar bed, dBFS (deterministic): a slow tilt, the low shelf, the
    voice's body, presence and air, and four resonances that ring (2.1, 2.9, 3.3 and 5.2 kHz)."""
    out = []
    for f in FREQS:
        o = math.log2(f / 1000.0)
        d = -24.0 - 4.5 * max(0.0, o) ** 1.35 - 1.6 * max(0.0, -o - 2.8) * 5
        d += 6.0 * math.exp(-((o + 2.6) / 0.9) ** 2) + 4.5 * math.exp(-((o + 1.3) / 0.7) ** 2)
        d -= 22.0 / (1 + math.exp(-(o - 2.25) * 9.0))
        for fc, g, wd in ((2100, 11.0, 0.05), (2900, 15.0, 0.045), (3300, 9.0, 0.04), (5200, 12.0, 0.04),
                          (720, 7.0, 0.06)):
            d += g * math.exp(-((math.log2(f / fc)) / wd) ** 2)
        d += sum(a * math.sin(math.log2(f) * k + ph) for a, k, ph in JIT)
        out.append(d)
    return out


def outline(spec):
    """The detector's envelope, its way: the spectrum smoothed over a box of W octaves, the peaks
    clipped at the estimate + 1 dB and smoothed again, three times."""
    half = 0.5 * envelope_octaves(SHARP)
    oc = [math.log2(f) for f in FREQS]
    cur = list(spec)
    env = list(spec)
    for _ in range(3):
        env = []
        for i in range(N):
            acc = n = 0
            for j in range(N):
                if abs(oc[j] - oc[i]) <= half:
                    acc += cur[j]
                    n += 1
            env.append(acc / n)
        cur = [min(spec[i], env[i] + 1.0) for i in range(N)]
    return env


SPEC = spectrum_in()
ENV = outline(SPEC)
THR = threshold_db(SELECT)


def cut_db(i):
    e = SPEC[i] - ENV[i]
    w = focus_weight(FREQS[i]) * DEPTH
    x = e - THR
    if w <= 0 or x <= 0:
        return 0.0
    return min(w * gate(x) * e, e, 30.0)


CUT = [cut_db(i) for i in range(N)]
OUT = [SPEC[i] - CUT[i] for i in range(N)]
MOST = max(CUT)


# ---------------------------------------------------------------- parts
def print_(s, x, y, text, size=11.5, ink=None, anchor="start", weight=500, track=0.04, family=SANS):
    """Printed on the enamel (Lettering: as is, regular-ish, fine tracking)."""
    s.text(x, y, text, size, ink or LABEL, family, weight, anchor, track=track)


def rule_head(s, x, y, w, text, size=12):
    """A section's printed name and its fine rule to the section's end (Ornaments.rules)."""
    print_(s, x, y, text, size, INK, "start", 600, 0.04)
    tx = x + tw(text, size, SANS, 600, 0.04) + 10
    if x + w - tx > 8:
        s.line(tx, y - 4, x + w, y - 4, RULE, 1)


def bench(s):
    s.rect(0, TOP, W, BOT - TOP, fill=s.lin([(0, BENCH[0]), (1, BENCH[1])]))


def case(s, x, y, w, h):
    """The enamelled instrument: a lacquered sage case with a lit top edge, a darker lip, the two
    carrying handles at its sides and a screw at each corner."""
    s.rect(x, y + 4, w, h, 16, fill="#000", op=SHADE)
    s.rect(x, y, w, h, 16, fill=s.lin([(0, mix(ENAMEL[0], "#ffffff", 0.18)), (0.08, ENAMEL[0]), (1, ENAMEL[1])]),
           stroke=EDGE, sw=1.4)
    s.rect(x + 8, y + 8, w - 16, h - 16, 11, fill="none", stroke="#ffffff", sw=1, op=0.35)
    s.line(x + 18, y + 1.2, x + w - 18, y + 1.2, "#ffffff", 1.2, op=0.6)
    for hx in (x + 14, x + w - 14):
        s.rect(hx - 7, y + 110, 14, h - 220, 7, fill=s.lin([(0, "#f4f7f6"), (0.5, "#9aa7a2"), (1, "#56625e")], x2=1, y2=0),
               stroke=EDGE, sw=0.8)
        for yy in (y + 104, y + h - 116):
            s.rect(hx - 10, yy, 20, 12, 3, fill=s.lin([(0, "#cfd8d4"), (1, "#7b8883")]), stroke=EDGE, sw=0.8)
    for cx, cy in ((x + 34, y + 22), (x + w - 34, y + 22), (x + 34, y + h - 22), (x + w - 34, y + h - 22)):
        screw(s, cx, cy, 4.4, "#9aa5a1")


def bezel(s, x, y, w, h):
    """The screen's black bezel, its inner lip, and the dark graticule glass."""
    s.rect(x - 2, y + 3, w + 4, h + 2, 14, fill="#000", op=0.45)
    s.rect(x, y, w, h, 14, fill=s.lin([(0, "#2a3032"), (1, "#0d1011")]), stroke="#05080a", sw=1.2)
    s.rect(x + 12, y + 12, w - 24, h - 24, 6, fill=s.lin([(0, GLASS_HI), (1, GLASS)]))
    s.rect(x + 12, y + 12, w - 24, h - 24, 6, fill="none", stroke="#000", sw=1.5, op=0.8)
    return x + 12, y + 12, w - 24, h - 24


def notch(s, cx, cy, r, d, ink=None):
    """The default's notch (the kit's: only where the default is not an end)."""
    if 0.001 < d < 0.999:
        x0, y0 = pt(cx, cy, r + 4, ang(d))
        x1, y1 = pt(cx, cy, r + 11, ang(d))
        s.line(x0, y0, x1, y1, ink or INK, 2.4)


def cap(s, cx, cy, r, v, default=0.0, ticks=11, ends=None, fs=11):
    """A cap knob (KnobShape::Cap): a knurled dark skirt with a lit rim that stands off the
    enamel, a silver cap, one pointer line; the value a teal arc from the default."""
    for i in range(ticks):
        a = ang(i / (ticks - 1))
        x0, y0 = pt(cx, cy, r + 5, a)
        x1, y1 = pt(cx, cy, r + (10 if i in (0, ticks - 1, ticks // 2) else 8), a)
        s.line(x0, y0, x1, y1, SCALE, 1.1)
    if ends:
        for txt, a in ((ends[0], ang(0)), (ends[1], ang(1))):
            lx, ly = pt(cx, cy, r + 15, a)
            s.text(lx, ly + 10, txt, fs, DIM, MONO, 500, "middle")
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 2.8, ang(min(v, default)), ang(max(v, default))), stroke=ARC, sw=3,
               extra=' stroke-linecap="round"')
    notch(s, cx, cy, r, default)
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2.2, 2.4, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, mix(SKIRT, "#ffffff", 0.18)), (1, mix(SKIRT, "#000000", 0.35))]))
    n = int(r * 1.7)
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 1.2, a)
        s.line(x0, y0, x1, y1, mix(SKIRT, "#ffffff", 0.14), 0.7, op=0.8)
    cr = r * 0.62
    s.circle(cx, cy, cr + 0.8, fill="#000", op=0.45)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#f7f9f9"), (0.55, "#aeb8b5"), (1, "#66716e")], cx=0.38, cy=0.3, r=0.85))
    s.circle(cx, cy, cr, fill="none", stroke="#ffffff", sw=0.6, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.12, a)
    x1, y1 = pt(cx, cy, r - 1.6, a)
    s.line(x0, y0, x1, y1, "#0d1114", max(1.8, r * 0.085))


def vwell(s, cx, y, w, val, unit, h=21, size=12.5):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw = tw(val, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    x0 = cx - (vw + (4 + uw if unit else 0)) / 2
    s.text(x0, y + h / 2 + 4.5, val, size, V_INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 4, y + h / 2 + 4.5, unit, 11, V_DIM, SANS, 500)


def cell(s, cx, top, label, v, val, unit, r=25, default=0.0, ww=70):
    """A knob's cell on the panel: its printed name, the cap, the value in its well."""
    print_(s, cx, top, label, 12, LABEL, "middle", 500)
    cy = top + 16 + r
    cap(s, cx, cy, r, v, default)
    vwell(s, cx, cy + r + 12, ww, val, unit)
    return cy


def key(s, x, y, w, h, lit, label=None, size=11.5):
    """A lamp key (SwitchShape::Lamp): a dark cap with a frosted lamp window across its top, lit
    teal when the key is in; its name printed on the enamel under it."""
    s.rect(x, y + 2, w, h, 4, fill="#000", op=0.45)
    s.rect(x, y, w, h, 4, fill=s.lin([(0, mix(KEY, "#ffffff", 0.12)), (1, mix(KEY, "#000000", 0.25))]),
           stroke=KEY_EDGE, sw=1)
    lw = s.lin([(0, TEAL_HI), (1, TEAL)]) if lit else s.lin([(0, mix(LAMP_OFF, "#ffffff", 0.08)), (1, LAMP_OFF)])
    s.rect(x + 5, y + 5, w - 10, 8, 2, fill=lw)
    if lit and GLOW:
        s.rect(x + 3, y + 3, w - 6, 12, 3, fill=TEAL, op=0.25)
    s.line(x + 5, y + h - 4, x + w - 5, y + h - 4, "#ffffff", 0.8, op=0.12)
    if label:
        print_(s, x + w / 2, y + h + 15, label, size, LABEL, "middle", 600 if lit else 500)


SEGS = {"0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc",
        "7": "abc", "8": "abcdefg", "9": "abcdfg", " ": ""}


def digits(s, x, y, w, h, text, cells=3):
    """Seven-segment red digits behind smoked glass, every segment drawn, the unlit ones faint."""
    s.rect(x, y, w, h, 4, fill=SMOKE, stroke="#000", sw=1.2)
    s.rect(x + 2, y + 2, w - 4, h / 2 - 2, 3, fill="#ffffff", op=0.05)
    chars = []
    for ch in text:
        if ch == "." and chars:
            chars[-1] = (chars[-1][0], True)
        else:
            chars.append((ch, False))
    chars = [(" ", False)] * (cells - len(chars)) + chars
    dh = h - 14
    dw = dh * 0.52
    gap = (w - 12 - cells * dw) / max(1, cells - 1) if cells > 1 else 0
    t = max(2.4, dh * 0.12)
    for k, (ch, dot) in enumerate(chars):
        x0 = x + 6 + k * (dw + gap) + 2
        y0 = y + 7
        pts = {"a": ((x0 + 1, y0), (x0 + dw - 1, y0)), "b": ((x0 + dw, y0 + 1), (x0 + dw - 1, y0 + dh / 2 - 1)),
               "c": ((x0 + dw - 1, y0 + dh / 2 + 1), (x0 + dw - 2, y0 + dh - 1)),
               "d": ((x0 - 1, y0 + dh), (x0 + dw - 3, y0 + dh)),
               "e": ((x0, y0 + dh / 2 + 1), (x0 - 1, y0 + dh - 1)), "f": ((x0 + 1, y0 + 1), (x0, y0 + dh / 2 - 1)),
               "g": ((x0, y0 + dh / 2), (x0 + dw - 1, y0 + dh / 2))}
        on = SEGS.get(ch, "")
        for seg, (a, b) in pts.items():
            lit = seg in on
            if lit and GLOW:
                s.line(*a, *b, SEG, t + 4, op=0.3)
            s.line(*a, *b, SEG if lit else SEG_OFF, t)
        if dot:
            s.circle(x0 + dw + gap * 0.5, y0 + dh, t * 0.6, fill=SEG)


def socket(s, cx, cy, label, lamp_on):
    """A BNC socket with its signal lamp and printed name (decor and a lit lamp, as today)."""
    print_(s, cx - 48, cy + 4, label, 11.5, LABEL, "end", 600, 0.06)
    s.circle(cx - 34, cy, 5, fill="#3fd36b" if lamp_on else "#20402a", stroke="#000", sw=0.8)
    if lamp_on:
        s.circle(cx - 34, cy, 9, fill="#3fd36b", op=0.22)
    s.circle(cx, cy, 15, fill=s.rad([(0, "#f2f4f4"), (0.6, "#a7b0ad"), (1, "#5a6461")], cx=0.38, cy=0.3))
    s.circle(cx, cy, 8, fill="#1b1f20", stroke="#cfd6d4", sw=1.4)
    s.circle(cx, cy, 2.4, fill="#d6dcda")


def badge(s, x, y):
    """The maker's badge: a raised nickel plate with the emblem (calm water over rough stones)
    and the name, then the model printed on the enamel."""
    w, h = 158, 40
    s.rect(x, y + 2, w, h, 5, fill="#000", op=0.35)
    s.rect(x, y, w, h, 5, fill=s.lin([(0, "#f4f6f6"), (0.5, "#c9d0ce"), (1, "#8d9794")]), stroke="#5d6865", sw=1)
    ex, ey = x + 14, y + 8
    for k in range(3):
        yy = ey + 5 + k * 6
        s.path(f"M{ex},{yy} q7,-4 13,0 t13,0 t8,0", stroke="#1d2524", sw=1.5)
    s.path(f"M{ex},{ey + 25} l7,-6 l5,3 l7,-7 l8,8 l7,-3 l0,5 z", fill="#1d2524")
    s.text(x + 66, y + 27, "LENIS", 19, "#141a19", SANS, 500, track=0.06)
    for sx in (x + 6, x + w - 6):
        s.circle(sx, y + h / 2, 2.6, fill="#7b8582", stroke="#3b4442", sw=0.6)


# ---------------------------------------------------------------- the screen
def hatch(s, col, op=0.85, step=5, sw=1.1):
    i = s.uid("ht")
    s.defs.append(f'<pattern id="{i}" width="{step}" height="{step}" patternUnits="userSpaceOnUse" '
                  f'patternTransform="rotate(45)"><rect width="{step}" height="{step}" fill="{col}" opacity="0.18"/>'
                  f'<line x1="0" y1="0" x2="0" y2="{step}" stroke="{col}" stroke-width="{sw}" opacity="{op}"/></pattern>')
    return f"url(#{i})"


def screen(s, gx, gy, gw, gh, compact=False):
    """The graticule: the cut per frequency hanging from the top, From / To, the spectrum in and
    out with the outline and the threshold the detector judges each peak by, what is shaved off
    hatched, the focus curve under it, the frequency axis. Returns fx (frequency → x)."""
    px0, px1 = gx + 86, gx + gw - 40

    def fx(f):
        return px0 + (px1 - px0) * math.log(f / 20.0) / math.log(1000.0)
    # --- legend row and the frame's numbers
    ly = gy + 20
    x = gx + 18
    for kind, word in (("line", "Spectrum in"), ("rose", "Spectrum out"), ("hatch", "What is shaved off"),
                       ("dash", "Outline"), ("band", "Threshold"), ("amber", "Focus")):
        if kind == "line":
            s.line(x, ly - 4, x + 16, ly - 4, TEAL, 2.2)
        elif kind == "rose":
            s.line(x, ly - 4, x + 16, ly - 4, ROSE, 2.2)
        elif kind == "hatch":
            s.rect(x, ly - 10, 16, 11, 2, fill=hatch(s, ROSE))
        elif kind == "dash":
            s.line(x, ly - 4, x + 16, ly - 4, OUTLINE, 1.4, dash="3 3")
        elif kind == "band":
            s.rect(x, ly - 10, 16, 11, 2, fill=OUTLINE, op=0.16)
            s.line(x, ly - 10, x + 16, ly - 10, OUTLINE, 1, dash="1.5 2.5", op=0.8)
        else:
            s.line(x, ly - 4, x + 16, ly - 4, AMBER, 2.2)
        s.text(x + 22, ly, word, 11.5, G_INK, SANS, 500)
        x += 22 + tw(word, 11.5, SANS, 500) + 20
    # --- the cut lane, hanging from the top rule
    cy0, cy1 = gy + 36, gy + 92
    s.line(px0, cy0, px1, cy0, ROSE, 1, op=0.55)
    for db in (6, 12):
        yy = cy0 + (cy1 - cy0) * db / 12
        s.line(px0, yy, px1, yy, GRID, 1)
        s.text(px1 + 6, yy + 4, f"{db} dB", 11, ROSE_HI, MONO, 500)
    s.text(px0 + 8, cy0 + 22, "Cut per frequency", 11.5, G_DIM, SANS, 500)
    s.text(px0 + 8, cy0 + 40, f"{1024}-point frame · bins of 47 Hz", 11, G_DIM, SANS, 500)
    data_open(s)
    for i in range(0, N - 1):
        if CUT[i] > 0.05:
            x0, x1 = fx(FREQS[i]), fx(FREQS[i + 1])
            s.rect(x0, cy0, max(0.8, x1 - x0), (cy1 - cy0) * min(CUT[i], 12) / 12, 0, fill=ROSE)
    data_close(s)
    # --- From / To in their own row, their lines through the spectrum and the focus lane
    ry = gy + 100
    sy0, sy1 = gy + 130, gy + 346          # spectrum 0 … −80 dBFS
    fy0, fy1 = gy + 370, gy + 446          # focus: twice … left alone
    ay = gy + gh - 16
    s.rect(px0, sy0, fx(LO_HZ) - px0, fy1 - sy0, 0, fill="#000000", op=0.28)
    for f in (LO_HZ, HI_HZ):
        xx = fx(f)
        s.line(xx, ry + 22, xx, fy1 + 6, AMBER, 1.2, op=0.9)
    for f, word, anchor in ((LO_HZ, "From 150 Hz", "start"), (HI_HZ, "To 20 kHz", "end")):
        xx = fx(f)
        ww = tw(word, 11.5, SANS, 600) + 14
        bx = xx if anchor == "start" else xx - ww
        s.rect(bx, ry, ww, 21, 4, fill="#2a2412", stroke=AMBER, sw=1)
        s.text(bx + 7, ry + 15, word, 11.5, "#ffe7a6", SANS, 600)
    # --- the spectrum grid
    def dy(db):
        return sy0 + (sy1 - sy0) * (-db) / 80.0
    for db in (0, -24, -48, -72):
        s.line(px0, dy(db), px1, dy(db), GRID, 1)
        s.text(px0 - 8, dy(db) + 4, f"{db}" if db else "0", 11, G_DIM, MONO, 500, "end")
    s.text(px0 - 8, sy1 + 4, "dBFS", 11, G_DIM, SANS, 500, "end")
    for f in (50, 100, 200, 500, 1000, 2000, 5000, 10000):
        s.line(fx(f), sy0, fx(f), fy1, GRID_HI if f in (100, 1000, 10000) else GRID, 1)
    data_open(s)
    pts_in = [(fx(FREQS[i]), dy(SPEC[i])) for i in range(N)]
    pts_out = [(fx(FREQS[i]), dy(OUT[i])) for i in range(N)]
    pts_env = [(fx(FREQS[i]), dy(ENV[i])) for i in range(N)]
    pts_thr = [(fx(FREQS[i]), dy(ENV[i] + THR)) for i in range(N)]
    s.poly(pts_env + pts_thr[::-1], fill=OUTLINE, op=0.15, closed=True)
    s.path("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts_thr), stroke=OUTLINE, sw=1, op=0.7,
           extra=' stroke-dasharray="1.5 2.5"')
    s.poly(pts_in + [(px1, sy1), (px0, sy1)], fill=TEAL, op=0.10, closed=True)
    # what is shaved off: between in and out, where the cut acts
    i = 0
    while i < N:
        if CUT[i] > 0.05:
            j = i
            while j < N and CUT[j] > 0.05:
                j += 1
            seg_in = pts_in[max(0, i - 1):j + 1]
            seg_out = pts_out[max(0, i - 1):j + 1]
            s.poly(seg_in + seg_out[::-1], fill=ROSE, op=0.45, closed=True)
            s.poly(seg_in + seg_out[::-1], fill=hatch(s, ROSE_HI, 0.95, 4, 1.2), closed=True)
            i = j
        i += 1
    s.path("M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts_env), stroke=OUTLINE, sw=1.4, op=0.85,
           extra=' stroke-dasharray="4 3"')
    s.poly(pts_out, stroke=ROSE, sw=1.8)
    s.poly(pts_in, stroke=TEAL, sw=2)
    if GLOW:
        s.poly(pts_in, stroke=TEAL, sw=5, op=0.18)
    data_close(s)
    # --- the most-cut ring named in the empty headroom, a leader down to its tip
    k = max(range(N), key=lambda i: CUT[i])
    kx, ky = fx(FREQS[k]), dy(SPEC[k])
    bump = SPEC[k] - ENV[k]
    note = f"{FREQS[k] / 1000:.1f} kHz rings {bump:.1f} dB over the outline: {CUT[k]:.1f} dB of it taken off"
    nw = tw(note, 11.5, SANS, 500)
    tx = min(px1 - 6, kx + nw / 2)
    s.text(tx, sy0 + 18, note, 11.5, ROSE_HI, SANS, 500, "end")
    s.line(kx, sy0 + 24, kx, ky - 6, ROSE_HI, 1, dash="2 2")
    # --- the focus lane
    for frac, word in ((0.0, "Twice"), (0.5, "As set"), (1.0, "Left alone")):
        yy = fy0 + (fy1 - fy0) * frac
        s.line(px0, yy, px1, yy, GRID, 1, dash="2 4" if frac != 0.5 else None)
        s.text(px0 - 8, yy + 4, word, 11, G_DIM, SANS, 500, "end")
    fpts = [(fx(f), fy1 - (fy1 - fy0) * focus_weight(f) / 2) for f in FREQS]
    s.poly(fpts + [(px1, fy1), (px0, fy1)], fill=AMBER, op=0.12, closed=True)
    data_open(s)
    # the curve parted under each band's handle: the handle carries the curve there
    holes = [(fx(b[1]) - 14, fx(b[1]) + 14) for b in BANDS]
    run = []
    for q in fpts:
        if any(a <= q[0] <= b for a, b in holes):
            if len(run) > 1:
                s.poly(run, stroke=AMBER, sw=2)
            run = []
        else:
            run.append(q)
    if len(run) > 1:
        s.poly(run, stroke=AMBER, sw=2)
    data_close(s)
    mid = (fy0 + fy1) / 2
    for k, (on, bhz, amt, wid) in enumerate(BANDS):
        xx = fx(bhz)
        r = 9
        if k == PICKED:
            s.circle(xx, mid, r + 4, fill="none", stroke=AMBER, sw=1.4)
        s.circle(xx, mid, r, fill=GLASS if not on else "#3a2e10", stroke=AMBER, sw=1.4)
        s.text(xx, mid + 4, str(k + 1), 11, "#ffe7a6", MONO, 600, "middle")
    # --- the frequency axis
    for f, word in ((20, "20 Hz"), (50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1 kHz"),
                    (2000, "2k"), (5000, "5k"), (10000, "10k"), (20000, "20 kHz")):
        anchor = "start" if f == 20 else ("end" if f == 20000 else "middle")
        s.text(fx(f), ay, word, 11, G_DIM, MONO, 500, anchor)
    return fx


def depth_dial(s, cx, cy, r, v):
    """The Depth dial: a printed scale on the enamel (0, 50, 100), a knurled black skirt, a turned
    silver cap with its concentric grooves, one pointer; the value a teal arc from 0."""
    for i in range(41):
        a = ang(i / 40)
        big = i % 10 == 0
        x0, y0 = pt(cx, cy, r + 8, a)
        x1, y1 = pt(cx, cy, r + (20 if big else 14), a)
        s.line(x0, y0, x1, y1, SCALE, 1.6 if big else 1)
    for txt, t in (("0", 0.0), ("50", 0.5), ("100", 1.0)):
        lx, ly = pt(cx, cy, r + 32, ang(t))
        s.text(lx, ly + 4, txt, 12, DIM, MONO, 500, "middle")
    s.path(arc(cx, cy, r + 4, ang(0), ang(v)), stroke=ARC, sw=4, extra=' stroke-linecap="round"')
    s.circle(cx, cy + 3, r, fill="#000", op=0.5, filt=s.shadow(3, 4, 0.5))
    s.circle(cx, cy, r, fill=s.lin([(0, "#3a4245"), (1, "#0e1214")]))
    n = 90
    for i in range(n):
        a = 2 * math.pi * i / n
        x0, y0 = pt(cx, cy, r * 0.80, a)
        x1, y1 = pt(cx, cy, r - 2, a)
        s.line(x0, y0, x1, y1, "#59656a", 0.9, op=0.9)
    s.circle(cx, cy, r - 1, fill="none", stroke="#7d8b88", sw=1.6)
    cr = r * 0.64
    s.circle(cx, cy, cr + 1.5, fill="#000", op=0.5)
    s.circle(cx, cy, cr, fill=s.rad([(0, "#fbfcfc"), (0.5, "#b8c1be"), (1, "#69736f")], cx=0.38, cy=0.3, r=0.9))
    for k in range(1, 6):
        s.circle(cx, cy, cr * k / 6, fill="none", stroke="#ffffff" if k % 2 else "#5e6865", sw=0.7, op=0.35)
    a = ang(v)
    x0, y0 = pt(cx, cy, cr * 0.2, a)
    x1, y1 = pt(cx, cy, r - 3, a)
    s.line(x0, y0, x1, y1, "#0b0e10", 3.2)


# ---------------------------------------------------------------- A «Banco»
def fmt_db(v):
    return f"{v:+.1f}"


def option_a(theme="slate"):
    use(theme)
    s = frame(UNIT, BENCH[1], theme=theme)
    bench(s)
    case(s, 14, 46, 1312, 822)
    gx, gy, gw, gh = bezel(s, 60, 66, 884, 540)
    screen(s, gx, gy, gw, gh)

    # --- the deck under the screen: printed sections of the same panel
    hy, top = 630, 648
    rule_head(s, 64, hy, 150, "Time")
    cell(s, 104, top, "Attack", vlog(ATT, 0.5, 200), "5.0", "ms", default=vlog(5, 0.5, 200))
    cell(s, 184, top, "Release", vlog(REL, 5, 2000), "80.0", "ms", default=vlog(80, 5, 2000))
    rule_head(s, 244, hy, 150, "Focus")
    cell(s, 284, top, "From", vlog(LO_HZ, 20, 20000), "150", "Hz", default=0.0)
    cell(s, 364, top, "To", vlog(HI_HZ, 20, 20000), "20", "kHz", default=1.0)
    # the focus band: its on lamp in the heading, the six band keys, its three knobs
    print_(s, 446, hy, "Focus band", 12, INK, "start", 600, 0.04)
    bx = 446 + tw("Focus band", 12, SANS, 600, 0.04) + 14
    s.line(bx + 46 + tw("Off", 11.5, SANS, 500) + 10, hy - 4, 446 + 316, hy - 4, RULE, 1)
    on = BANDS[PICKED][0]
    s.rect(bx, hy - 13, 38, 16, 8, fill=TEAL if on else "#3b4643", stroke=KEY_EDGE, sw=0.8)
    s.circle(bx + (30 if on else 8), hy - 5, 6, fill="#f2f6f5", stroke="#4c5754", sw=0.8)
    print_(s, bx + 46, hy, "On" if on else "Off", 11.5, DIM, "start", 500)
    print_(s, 450, top, "Band", 12, LABEL, "start", 500)
    for k in range(6):
        kx = 448 + (k % 3) * 29
        ky = top + 10 + (k // 3) * 28
        lit = k == PICKED
        s.rect(kx, ky + 1.5, 26, 24, 3, fill="#000", op=0.4)
        s.rect(kx, ky, 26, 24, 3, fill=TEAL if lit else KEY, stroke=KEY_EDGE, sw=0.8)
        s.text(kx + 13, ky + 17, str(k + 1), 12, "#06201b" if lit else "#e6f0ed", MONO, 600, "middle")
    _, bhz, bamt, bw = BANDS[PICKED]
    cell(s, 588, top, "Frequency", vlog(bhz, 20, 20000), "150", "Hz", default=vlog(150, 20, 20000))
    cell(s, 668, top, "Amount", vlin(bamt, -1, 1), "0", "%", default=0.5)
    cell(s, 752, top, "Width", vlog(bw, 0.1, 4), "1.00", "oct", default=vlog(1, 0.1, 4), ww=80)
    rule_head(s, 806, hy, 154, "Output")
    cell(s, 842, top, "Mix", MIX, "100", "%", default=1.0)
    cell(s, 922, top, "Output", vlin(OUT_DB, -24, 24), "+0.7", "dB", default=0.5)

    # --- the foot: the badge and the model, the sockets
    badge(s, 64, 800)
    print_(s, 238, 826, "Resonance analyser and suppressor", 12.5, LABEL, "start", 500)

    # --- the right column: the heroes and the instrument's keys
    cxr = 1131
    print_(s, cxr, 80, "Depth", 13, INK, "middle", 600)
    depth_dial(s, cxr, 202, 62, DEPTH)
    vwell(s, cxr, 294, 84, "50", "%", 23, 14)
    for cx, word, v in ((1066, "Sharpness", SHARP), (1196, "Selectivity", SELECT)):
        print_(s, cx, 346, word, 12.5, INK, "middle", 600)
        cap(s, cx, 390, 27, v, default=0.5)
        vwell(s, cx, 430, 74, "50", "%")
    for x, word, val, unit in ((978, "Most cut", f"{MOST:.1f}", "dB"), (1140, "Latency", f"{LATENCY_MS:.1f}", "ms")):
        print_(s, x, 482, word, 11.5, LABEL, "start", 600, 0.06)
        digits(s, x, 490, 104, 42, val, 3)
        print_(s, x + 110, 526, unit, 12, LABEL, "start", 500)
    rule_head(s, 978, 566, 310, "Quality")
    for k, word in enumerate(("Fast", "Standard", "Precise")):
        key(s, 978 + k * 106, 576, 96, 28, k == QUAL, word)
    rule_head(s, 978, 646, 200, "Curve")
    for k, word in enumerate(("Soft", "Hard")):
        key(s, 978 + k * 106, 656, 96, 28, k == CURVE, word)
    rule_head(s, 1190, 646, 98, "Listen")
    key(s, 1190, 656, 96, 28, DELTA == 1, "What is removed")
    rule_head(s, 978, 726, 310, "Channels")
    for k, word in enumerate(("Linked", "Independent", "Mid and side")):
        key(s, 978 + k * 106, 736, 96, 28, k == CHAN, word)
    socket(s, 1130, 822, "Input", True)
    socket(s, 1262, 822, "Output", True)
    return s


# ---------------------------------------------------------------- B «Esfera»
def option_b():
    """The Depth dial as a big clock face in the middle of the enamel, the spectrum a slim strip
    over it, the other controls round the dial."""
    use("slate")
    s = frame(UNIT, BENCH[1])
    bench(s)
    case(s, 14, 46, 1312, 822)
    gx, gy, gw, gh = bezel(s, 60, 62, 1220, 210)
    px0, px1 = gx + 60, gx + gw - 30

    def fx(f):
        return px0 + (px1 - px0) * math.log(f / 20.0) / math.log(1000.0)

    def dy(db):
        return gy + 20 + (gh - 50) * (-db) / 80.0
    for db in (0, -24, -48, -72):
        s.line(px0, dy(db), px1, dy(db), GRID, 1)
        s.text(px0 - 8, dy(db) + 4, str(db), 11, G_DIM, MONO, 500, "end")
    data_open(s)
    s.poly([(fx(FREQS[i]), dy(OUT[i])) for i in range(N)], stroke=ROSE, sw=1.6)
    s.poly([(fx(FREQS[i]), dy(SPEC[i])) for i in range(N)], stroke=TEAL, sw=1.8)
    for i in range(N - 1):
        if CUT[i] > 0.05:
            s.rect(fx(FREQS[i]), gy + 8, 1.6, CUT[i] * 3, 0, fill=ROSE)
    data_close(s)
    for f, word in ((20, "20 Hz"), (100, "100"), (1000, "1 kHz"), (10000, "10k")):
        s.text(fx(f), gy + gh - 8, word, 11, G_DIM, MONO, 500, "middle" if f > 20 else "start")
    # the clock face
    cx, cy, r = 670, 548, 150
    s.circle(cx, cy, r + 46, fill=mix(ENAMEL[0], "#ffffff", 0.25), stroke=EDGE, sw=1)
    print_(s, cx, cy - r - 58, "Depth", 15, INK, "middle", 600)
    depth_dial(s, cx, cy, r, DEPTH)
    vwell(s, cx, cy + r + 52, 96, "50", "%", 24, 15)
    # round the dial
    cell(s, 150, 320, "Sharpness", SHARP, "50", "%", r=26, default=0.5)
    cell(s, 290, 320, "Selectivity", SELECT, "50", "%", r=26, default=0.5)
    cell(s, 150, 450, "Attack", vlog(ATT, 0.5, 200), "5.0", "ms", default=vlog(5, 0.5, 200))
    cell(s, 290, 450, "Release", vlog(REL, 5, 2000), "80.0", "ms", default=vlog(80, 5, 2000))
    cell(s, 150, 580, "From", vlog(LO_HZ, 20, 20000), "150", "Hz")
    cell(s, 290, 580, "To", 1.0, "20", "kHz", default=1.0)
    cell(s, 1050, 320, "Frequency", vlog(150, 20, 20000), "150", "Hz", default=vlog(150, 20, 20000))
    cell(s, 1190, 320, "Amount", 0.5, "0", "%", default=0.5)
    cell(s, 1050, 450, "Width", vlog(1, 0.1, 4), "1.00", "oct", default=vlog(1, 0.1, 4), ww=84)
    cell(s, 1190, 450, "Mix", 1.0, "100", "%", default=1.0)
    cell(s, 1050, 580, "Output", vlin(OUT_DB, -24, 24), "+0.7", "dB", default=0.5)
    digits(s, 1140, 600, 104, 42, f"{MOST:.1f}", 3)
    print_(s, 1140, 592, "Most cut", 11.5, LABEL, "start", 600)
    for k, word in enumerate(("Fast", "Standard", "Precise", "Soft", "Hard", "Removed", "Linked", "Indep.", "M/S")):
        key(s, 120 + k * 122, 776, 100, 26, k in (QUAL, 3 + CURVE, 6 + CHAN), word)
    badge(s, 1130, 806)
    return s


TEXT = dict(
    hoy_es="Un banco de analizador bonito: el instrumento esmaltado con su pantalla, el dial de Profundidad, las "
           "lecturas de siete segmentos y las teclas con piloto; pero debajo, una tira de tarjetas con diez perillas "
           "diminutas, y la pantalla no dice por qué se corta un pico.",
    piel_es="Se conserva: el banco de laboratorio — el instrumento esmaltado verde salvia con sus asas y tornillos, el "
            "espectro en fósforo turquesa sobre retícula oscura, los cortes en rosa, perillas de tapa plateada, teclas "
            "con piloto, el dial torneado de Profundidad, lecturas rojas de siete segmentos tras cristal ahumado, los "
            "conectores BNC con sus pilotos y la placa del fabricante.",
    A_es="Toda la ventana es el instrumento. La pantalla enseña por qué se corta cada pico: el espectro de entrada, el "
         "contorno con el que el detector lo juzga (la Nitidez fija su anchura), el umbral sobre ese contorno (la "
         "Selectividad fija su altura) y, en rosa rayado, lo que se le rasura a cada pico entre la entrada y la "
         "salida; arriba la atenuación por frecuencia, abajo la curva de enfoque con Desde / Hasta y las seis "
         "bandas, todo en el mismo eje; el pico más atenuado lleva su cuenta («2.9 kHz sobresale 15.4 dB del "
         "contorno: se le quitan 5.7 dB»). A la derecha, los protagonistas en el esmalte a tamaño completo: el dial "
         "de Profundidad, Nitidez y Selectividad, las lecturas y las teclas. La tira de tarjetas desaparece: Tiempo, "
         "Enfoque, la banda de enfoque y Salida son secciones impresas del mismo panel, cada perilla de 44 px.",
    B_es="El dial de Profundidad como una gran esfera de reloj en el centro, el espectro en una franja fina encima y "
         "los demás controles alrededor.",
    why_es="A enseña la ley entera (contorno, umbral, parte rasurada) donde actúa y conserva cada control a buen "
           "tamaño; B es vistosa pero la pantalla queda en una franja y el porqué se pierde.",
    fault_en="a fine bench, but a strip of ten tiny knobs in cards under it, and a screen that never says why a "
             "peak is cut",
    A_en="«Bench»: the whole window is the instrument; the screen shows why each peak is cut — the spectrum in, the "
         "outline the detector judges it against (Sharpness sets its width), the threshold over it (Selectivity "
         "sets its height), what is shaved off each peak hatched rose between in and out, the cut per frequency "
         "above and the focus curve below on one axis, the most-cut ring named with its numbers; the heroes on the "
         "enamel at full size (the turned Depth dial, Sharpness, Selectivity) beside the readouts and lamp keys; "
         "Time, Focus, the focus band and Output printed sections of the same panel, every knob 44 px",
    B_en="«Dial»: Depth as a big clock face in the middle, the spectrum a slim strip above, the rest round it",
    why_en="A shows the whole law (outline, threshold, the shaved part) where it acts and keeps every control at a "
           "good size; B hides the why in a strip",
)


def pairs():
    e = ENAMEL[1]
    return [
        ("printed word on enamel", LABEL, e, "text"), ("section name on enamel", INK, e, "text"),
        ("dim print on enamel", DIM, e, "text"), ("dial scale numbers", DIM, e, "text"),
        ("value in well", V_INK, WELL, "text"), ("unit in well", V_DIM, WELL, "text"),
        ("glass legend", G_INK, GLASS_HI, "text"), ("glass scale", G_DIM, GLASS, "text"),
        ("cut scale", ROSE_HI, GLASS, "text"), ("ring note", ROSE_HI, GLASS_HI, "text"),
        ("From/To chip", "#ffe7a6", "#2a2412", "text"), ("band number", "#ffe7a6", GLASS, "text"),
        ("spectrum in", TEAL, GLASS, "ui"), ("spectrum out", ROSE, GLASS, "ui"),
        ("outline", OUTLINE, GLASS, "ui"), ("focus curve", AMBER, GLASS, "ui"),
        ("cut bars", ROSE, GLASS, "ui"),
        ("knob skirt on enamel", SKIRT, e, "ui"), ("knob scale ticks", SCALE, e, "ui"),
        ("value arc on enamel", ARC, e, "ui"), ("default notch", INK, e, "ui"),
        ("lit lamp window on key", TEAL, KEY, "ui"), ("key on enamel", KEY, e, "ui"),
        ("lit band key against an unlit one", TEAL, KEY, "ui"), ("key edge on enamel", KEY_EDGE, e, "ui"), ("band key number (lit)", "#06201b", TEAL, "text"),
        ("band key number", "#e6f0ed", KEY, "text"),
        ("seven-segment digit", SEG, SMOKE, "ui"), ("unlit segment", SEG_OFF, SMOKE, "decor"),
        ("printed rule", RULE, e, "decor"),
    ]


def spanish():
    out = []
    for st, size, w8, room in (
            ("Profundidad", 13, 600, 200), ("Nitidez", 12.5, 600, 120), ("Selectividad", 12.5, 600, 120),
            ("Máxima atenuación", 11.5, 600, 156), ("Latencia", 11.5, 600, 140),
            ("Calidad", 12, 600, 300), ("Curva", 12, 600, 200), ("Escuchar", 12, 600, 98), ("Canales", 12, 600, 300),
            ("Rápida", 11.5, 500, 100), ("Normal", 11.5, 600, 100), ("Precisa", 11.5, 500, 100),
            ("Suave", 11.5, 600, 100), ("Dura", 11.5, 500, 100), ("Lo que se quita", 11.5, 500, 100),
            ("Enlazados", 11.5, 600, 100), ("Independientes", 11.5, 500, 104), ("Medio y lados", 11.5, 500, 100),
            ("Tiempo", 12, 600, 150), ("Ataque", 12, 500, 78), ("Liberación", 12, 500, 78),
            ("Enfoque", 12, 600, 150), ("Desde", 12, 500, 78), ("Hasta", 12, 500, 78),
            ("Banda de enfoque", 12, 600, 316 - 110), ("Banda", 12, 500, 90), ("Frecuencia", 12, 500, 80),
            ("Cantidad", 12, 500, 80), ("Anchura", 12, 500, 80), ("Salida", 12, 600, 154),
            ("Mezcla", 12, 500, 78), ("Entrada", 11.5, 600, 80),
            ("Analizador y supresor de resonancias", 12.5, 500, 640),
            ("Atenuación por frecuencia", 11.5, 500, 380), ("Ventana de 1024 puntos · bandas de 47 Hz", 11, 500, 380),
            ("Desde 150 Hz", 11.5, 600, 140), ("Hasta 20 kHz", 11.5, 600, 140),
            ("El doble", 11, 500, 76), ("Lo ajustado", 11, 500, 76), ("Sin tocar", 11, 500, 76)):
        out.append((st, round(tw(st, size, SANS, w8), 1), room))
    leg = sum(22 + tw(w_, 11.5, SANS, 500) + 20 for w_ in ("Espectro de entrada", "Espectro de salida",
                                                           "Lo que se rasura", "Contorno", "Umbral", "Enfoque"))
    out.append(("glass legend (6 marks)", round(leg, 1), 860 - 18))
    note = "2.9 kHz sobresale 15.4 dB del contorno: se le quitan 5.7 dB"
    out.append(("the ring's note", round(tw(note, 11.5, SANS, 500), 1), 700))
    return out


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (60, 66, 560, 400), "Slate: el porqué de cada pico (contorno, umbral, lo rasurado)"),
                     ("slate", (960, 60, 1320, 470), "Slate: los protagonistas en el esmalte"),
                     ("paper", (56, 600, 960, 860), "Paper: el panel bajo la pantalla"),
                     ("night", (960, 460, 1320, 860), "Night: lecturas y teclas")],
                    note="Misma ventana (1340 × 900) y marco real (cabecera y pie de hoy); solo cambia el cuerpo.")


if __name__ == "__main__":
    for st, w_, room in spanish():
        print(f"{'  ' if w_ <= room else '!!'} {st:40s} {w_:6.1f} / {room}")

PASSES = [
    dict(n=1, lenses=(4, 5, 4, 4, 4), score=8.4,
         changed=["First board: the whole window the instrument; the screen shows the outline and the threshold the "
                  "detector judges each peak by and what is shaved off; the heroes on the enamel; the deck printed "
                  "on the same panel"],
         still=["Mix's and Output's wells collided", "Depth's 50 sat on its title", "the badge's emblem ran into "
                "the name", "the spectrum's ripple regular (it read as a pattern, not a voice)"]),
    dict(n=2, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["Output's section re-spaced (wells 6 px apart), Depth's title over the dial's 50, the emblem "
                  "narrowed", "the spectrum's fine structure seeded and irregular",
                  "the resonances raised to today's height (most cut 5.7 dB, today's shot 4.8)"],
         still=["the shaved part a few pixels wide at 100 % (narrow rings in 47-Hz bins): the why is drawn but not "
                "read", "the band numbers lay on the focus curve (measure2: 6 × 12 points)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the most-cut ring named in the empty headroom with a leader to its tip, its numbers from the law "
                  "(«2.9 kHz rings 15.4 dB over the outline: 5.7 dB of it taken off» — depth 0.5 × the soft gate "
                  "11.4/15.4 × 15.4)", "the shaved part a solid rose under its hatch",
                  "the focus curve parted under each band's handle, its tint outside the data: nothing over data",
                  "value arcs a darker teal per theme (3:1 on the enamel; 2.29 before)"],
         still=["the focus band's «Off» sat on its heading's rule", "empty enamel under the deck"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the heading's rule starts after «Off»; the deck's knobs 44 → 50 px, the badge lower",
                  "Compared with today's 200 % shot, mark by mark: the legend (Spectrum in / out, Focus) and the "
                  "frame's numbers; Cut per frequency with its scale; From / To; dBFS 0 … −72; Twice / As set / Left "
                  "alone; the six band handles, band 1 picked; Depth 0 · 50 · 100 and 50 %; Most cut and Latency in "
                  "seven segments; Quality (Standard lit), Curve (Soft lit), Listen (What is removed), Channels "
                  "(Linked lit); the sockets and their lamps; the badge and the model; Sharpness, Selectivity, "
                  "Attack, Release, From, To, the focus band's switch (off), its six keys, Frequency, Amount, Width, "
                  "Mix, Output — every turn from cantus-core's ranges, arcs from the defaults (From, Output and Depth "
                  "move), the default notch wherever the default is not an end (Depth, From, To and Mix have none)",
                  "Measured (measure2) in Slate, Paper and Night: nothing over data; smallest text 11 px; Depth 124 "
                  "px, Sharpness and Selectivity 54, the deck's nine knobs 50; the two BNC sockets read 16–30 px but "
                  "are sockets, not knobs; densest 200 × 200 the focus band's keys and knobs (24 items against a "
                  "median of 4.5), earned; contrast 30 pairs × 3 themes, none under the bar"],
         still=["What differs from today on purpose: the deck's cards are printed sections of the instrument; "
                "Sharpness and Selectivity moved from the deck to the heroes' column; the Width's unit reads «oct» "
                "(the parameter's unit) where today's card spells «octaves»; Paper keeps the instrument as it is "
                "(today too), only the bench round it follows the theme",
                "New for the code: the detector's outline in the meter (one array beside the spectrum and the "
                "reduction), the threshold drawn from Selectivity, the most-cut ring's note; new strings «What is "
                "shaved off», «Outline», «Threshold» and the ring's sentence"]),
]
