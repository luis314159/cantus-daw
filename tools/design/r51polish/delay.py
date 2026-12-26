"""Delay — round 51, the polish pass (1000 x 640, the approved «Tape echo» deepened).

What is new, and the data each part needs (all of it already published):

* **The echoes have depth.** Each repeat is drawn in strata: what is left of its lows, of
  4 kHz and of 8 kHz after its passes through the tone (`delay_view::pass_gain`, the unit's own
  one-pole, at three frequencies instead of one). The coral core dies first, rust stays: the
  cooling the owner approved, now measured instead of coloured. A hit is as wide as the time
  between repeats, so the picture is full at any time.
* **The tape is the time ruler.** The input's level heard lately (`tape.heard`: `delay::tel::IN`
  kept a frame at a time, 16.5 s, already in the face) runs from the record head at 0; the play
  head stands at the time and is its handle. What sits under it is what the first repeat plays.
  The repeats written back are the same history a time later, by the feedback.
* **Now**: each repeat's stem is lit up to the level it carries at this moment (`heard_at` x its
  level), and the lanes' meters (`tel::ECHO_L/R`) stand at the right on the lanes' own scale.
* **The deck** has one hero, the note dial with its nine values printed and the chosen one lit;
  one row of names, one line of centres, one row of wells; the feel keys draw the note and say
  the milliseconds each makes (`delay_view::synced_ms`); the sides draw where the repeats go.

    python delay.py [night slate paper es]
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import (HEADER, OUT, TODAY, WORK, Image, Svg, bloom, bump, check, close, contrast, data_open, save,
                       sheet, shell, tw)
from svgkit import MONO, SANS, ang, arc, mix, pt

SCREEN, GLASS_HI = "#120709", "#210d11"
GRID, GRID_HI = "#36191e", "#5a2a32"
CORAL, RUST, HOT = "#ff7d8e", "#c96f4e", "#ffd3d8"
PH_INK, PH_DIM, DRY = "#f6dfe1", "#c79aa0", "#eadadb"
OXIDE = ("#4a2a20", "#38201a", "#241310")
THEMES = {
    "slate": dict(GLOW=0, VINYL=("#3b2226", "#4d2e34", "#261418"), PLATE="#26161b", PLATE_EDGE="#0c0507",
                  ENGRAVE="#e6c9cc", LABEL="#ecd6d8", DIM="#bf9ca1", INK="#fbeff0", ACC="#ff7d8e", ACC_T="#ff9aa7",
                  WELL="#0d0608", WELL_EDGE="#000000", SKIRT="#1b1215", SCALE="#cfaeb2", RULE="#6a3d45",
                  KEY="#36222a", KEY_ON="#1a0b0e", SHADE=0.45, SCREW="#a8989a",
                  BAR=("#53323a", "#3a2227"), FOOT="#3b2025", SHELL_INK="#e2d9db", SHELL_DIM="#c9babd",
                  SHELL_WELL="#2a171b", SHELL_EDGE="#160b0d"),
    "paper": dict(GLOW=0, VINYL=("#dbc8c8", "#e8dada", "#bfa8a9"), PLATE="#f0e6e5", PLATE_EDGE="#a68e90",
                  ENGRAVE="#5a2f36", LABEL="#3d2227", DIM="#6b4a50", INK="#24100f", ACC="#b3263e", ACC_T="#9e1d33",
                  WELL="#fcf9f8", WELL_EDGE="#9c8487", SKIRT="#1f1518", SCALE="#5a3a40", RULE="#b89a9e",
                  KEY="#e2d3d3", KEY_ON="#ffffff", SHADE=0.16, SCREW="#8d8283",
                  BAR=("#fbf5f5", "#ecdedf"), FOOT="#fbefef", SHELL_INK="#2c2f3a", SHELL_DIM="#4c4450",
                  SHELL_WELL="#eccfd2", SHELL_EDGE="#d3a9ae"),
    "night": dict(GLOW=2.4, VINYL=("#190c0f", "#2a171b", "#0b0506"), PLATE="#13090b", PLATE_EDGE="#000000",
                  ENGRAVE="#d9bcc0", LABEL="#e4cdd0", DIM="#b0919a", INK="#f6eaeb", ACC="#ff7d8e", ACC_T="#ff8d9c",
                  WELL="#080304", WELL_EDGE="#000000", SKIRT="#170d10", SCALE="#c0a0a5", RULE="#55303a",
                  KEY="#2a181e", KEY_ON="#1a0b0e", SHADE=0.55, SCREW="#8a7c7e",
                  BAR=("#2c161b", "#1c0d11"), FOOT="#1e0e12", SHELL_INK="#d9ced1", SHELL_DIM="#b7a7ab",
                  SHELL_WELL="#120709", SHELL_EDGE="#080304"),
}
ROCK, ROCK_DIM, ROCK_LIT = "#1c1013", "#b9979c", "#ffb3bd"
WORDS = {
    "en": dict(where="(Insert 3 · Strip 6 · Chords)", preset="Dotted eighth", status="Point at a control to see what it does",
               latency="No latency", beat="BEAT", L="L", R="R", dry="DRY", time="TIME", fb="FEEDBACK", tape="TAPE",
               rec="REC", play="PLAY", now="NOW", note="1/8D", s_rep="REPEATS HEARD", s_tail="TAIL", s_each="EACH REPEAT",
               s_tone="TONE PER REPEAT", at="at 8 kHz", lows="lows", sec=("Time", "Repeats", "Output"), clock="CLOCK",
               nv="NOTE VALUE", feedback="FEEDBACK", tone="TONE", mix="MIX", sides="SIDES", free="Free", sync="Sync",
               feel="FEEL", feels=("Straight", "Dotted", "Triplet"), pp="Ping-pong", both="Both", free_preset="Default"),
    "es": dict(where="(Inserto 3 · Canal 6 · Acordes)", preset="Corchea con puntillo", status="Señala un control para ver qué hace",
               latency="Sin latencia", beat="PULSO", L="I", R="D", dry="SECO", time="TIEMPO", fb="REALIM.", tape="CINTA",
               rec="GRABA", play="LEE", now="AHORA", note="1/8P", s_rep="REPETICIONES OÍDAS", s_tail="COLA",
               s_each="CADA UNA", s_tone="TONO POR REPETICIÓN", at="a 8 kHz", lows="graves",
               sec=("Tiempo", "Repeticiones", "Salida"), clock="RELOJ", nv="FIGURA", feedback="REALIMENTACIÓN",
               tone="TONO", mix="MEZCLA", sides="LADOS", free="Libre", sync="Tempo", feel="TIPO",
               feels=("Normal", "Puntillo", "Tresillo"), pp="Ping-pong", both="Ambos", free_preset="Por defecto"),
}
T = W = None


class Th(dict):
    __getattr__ = dict.__getitem__


def use(theme, lang="en"):
    global T, W
    T, W = Th(THEMES[theme]), Th(WORDS[lang])


# ------------------------------------------------------------------ the unit's own numbers
BPM, SPAN = 120.0, 3.0
SPANS = (0.05, 0.1, 0.2, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0)
SYNC = PING = PLAYING = True
T_MS = FB = TONE = TS = MIX = None


def state(sync=True, ms=375.0, fb=0.42, tone=4500.0, ping=True, mix=0.20, playing=True):
    """The parameters drawn; the span is the code's own (`span_for`: six and a half repeats)."""
    g = globals()
    g.update(SYNC=sync, T_MS=ms, FB=fb, TONE=tone, PING=ping, MIX=mix, PLAYING=playing, TS=ms / 1000)
    g["SPAN"] = next(v for v in SPANS if v >= ms / 1000 * 6.5)


state()


def pass_gain(f, sr=48000.0):
    """`delay_view::pass_gain`: the feedback's one-pole at `f`."""
    b = math.exp(-2 * math.pi * TONE / sr)
    w = 2 * math.pi * f / sr
    return (1 - b) / math.sqrt(1 - 2 * b * math.cos(w) + b * b)


def db(x):
    return 20 * math.log10(max(x, 1e-9))


# The input lately, as `tel::IN` reports it (a peak held, let go over 80 ms), at the moment
# drawn: a phrase of chords on the sixteenths, ages in seconds.
NOTES = [(0.055, 0.62), (0.43, 0.80), (0.68, 0.34), (0.805, 0.55), (1.18, 0.86), (1.555, 0.40), (1.805, 0.60),
         (2.055, 0.78), (2.43, 0.30), (2.555, 0.52), (2.93, 0.84), (3.305, 0.45), (3.55, 0.7), (3.93, .8), (4.4, .5),
         (4.8, .7), (5.2, .5), (5.6, .8)]


def heard(age):
    """The input's level `age` seconds ago."""
    v = 0.0
    for at, vel in NOTES if PLAYING else ():
        x = at - age  # seconds since that note began, then
        if x >= 0:
            v = max(v, vel * min(1.0, x / 0.012) * math.exp(-x / 0.10))
    return v


def written_back(age):
    """What the feedback wrote on the tape `age` ago: the same history, a time later each."""
    return max(heard(age + k * TS) * FB ** k for k in range(1, 9))


def echo_now(side):
    """`tel::ECHO_L` (odd repeats) / `ECHO_R` (even), ping-pong."""
    return max(heard(n * TS) * FB ** (n - 1) for n in range(1, 10) if not PING or n % 2 == (1 if side == "L" else 0))


# ------------------------------------------------------------------ parts
def engraved(s, x, y, w, title, inset=(0, 0)):
    size, track = 12, 0.16
    title = title.upper()
    t = tw(title, size, SANS, 600, track)
    cx = x + w / 2
    s.text(cx + track * size / 2, y + 4, title, size, T.ENGRAVE, SANS, 600, "middle", track=track)
    s.line(x + inset[0], y, cx - t / 2 - 12, y, T.RULE, 1)
    s.line(cx + t / 2 + 12, y, x + w - inset[1], y, T.RULE, 1)


def caption(s, x, y, t, anchor="middle", ink=None):
    tr = 0.12
    s.text(x + (tr * 11.5 / 2 if anchor == "middle" else 0), y, t, 11.5, ink or T.LABEL, SANS, 600, anchor, track=tr)


def well(s, cx, y, w, value, unit="", size=13, h=22):
    x = cx - w / 2
    s.rect(x, y, w, h, 3.5, fill=T.WELL, stroke=T.WELL_EDGE, sw=1)
    s.line(x + 4, y + h + 0.6, x + w - 4, y + h + 0.6, "#ffffff", 1, op=0.10 if T.SHADE > 0.2 else 0.8)
    vw = tw(value, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) + 3 if unit else 0
    x0 = cx - (vw + uw) / 2
    s.text(x0, y + h / 2 + size * 0.35, value, size, T.INK, MONO, 500)
    if unit:
        s.text(x0 + vw + 3, y + h / 2 + size * 0.35, unit, 11, T.DIM, SANS, 500)


def knob(s, cx, cy, r, v, marks=(), minor=(), arc_from=None, chosen=None):
    """The skirted knob: a satin black skirt, a nickel band lit from above, a fluted cap with
    a shallow dish, and one ivory line from the cap's edge to the skirt's — read at a glance."""
    for m in minor:
        a = ang(m)
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 9.5, a), T.SCALE, 1, op=0.8)
    for m, word in marks:
        a = ang(m)
        lit = chosen is not None and abs(m - chosen) < 1e-6
        s.line(*pt(cx, cy, r + 6, a), *pt(cx, cy, r + 11.5, a), T.ACC if lit else T.SCALE, 2.2 if lit else 1.3)
        fs = 11.5 if lit else 11
        hw = tw(word, fs, MONO, 600 if lit else 500) / 2
        rr = r + 15 + abs(math.cos(a)) * hw + abs(math.sin(a)) * fs * 0.42
        lx, ly = pt(cx, cy, rr, a)
        s.text(lx, ly + fs * 0.36, word, fs, T.ACC_T if lit else T.SCALE, MONO, 600 if lit else 500, "middle")
    if arc_from is not None:
        if v > arc_from:
            a0, a1 = arc_from, v
        else:
            a0, a1 = v, arc_from
        s.path(arc(cx, cy, r + 3.2, ang(a0), ang(a1)), stroke=T.ACC, sw=3, extra=' stroke-linecap="round"')
    s.circle(cx, cy + 2, r + 0.5, fill="#000000", op=0.55, filt=s.shadow(3.5, 4, 0.55))
    k = T.SKIRT
    s.circle(cx, cy, r, fill=s.lin([(0, mix(k, "#ffffff", 0.26)), (0.5, mix(k, "#ffffff", 0.05)), (1, mix(k, "#000000", 0.45))]))
    s.circle(cx, cy, r - 0.7, stroke=s.lin([(0, "#ffffff", 0.42), (0.5, "#ffffff", 0.10), (1, "#ffffff", 0.05)]), sw=1)
    # the nickel band
    bw = max(2.6, r * 0.075)
    s.circle(cx, cy, r * 0.80, stroke=s.lin([(0, "#f3efed"), (0.45, "#9a9294"), (1, "#4d4649")]), sw=bw)
    s.circle(cx, cy, r * 0.80 - bw / 2 - 0.5, stroke="#000000", sw=1, op=0.6)
    # the fluted cap
    cr = r * 0.72
    n = 24 if r > 34 else 18
    pts = []
    for i in range(n * 8):
        a = 2 * math.pi * i / (n * 8)
        pts.append(pt(cx, cy, cr * (0.968 + 0.032 * math.cos(n * a)), a))
    s.poly(pts, fill=s.lin([(0, mix(k, "#ffffff", 0.30)), (0.55, mix(k, "#ffffff", 0.08)), (1, mix(k, "#000000", 0.35))]),
           closed=True)
    ir = cr * 0.80
    s.circle(cx, cy, ir, fill=s.lin([(0, mix(k, "#000000", 0.30)), (1, mix(k, "#ffffff", 0.20))]))
    s.circle(cx, cy, ir - 1.2, fill=s.rad([(0, mix(k, "#ffffff", 0.17)), (1, mix(k, "#ffffff", 0.03))], cx=0.45, cy=0.25, r=0.8))
    # the index: one ivory line
    a = ang(v)
    s.line(*pt(cx, cy, ir * 0.62, a), *pt(cx, cy, r - 2.2, a), "#000000", max(3.6, r * 0.10), op=0.5)
    s.line(*pt(cx, cy, ir * 0.62, a), *pt(cx, cy, r - 2.4, a), "#f7f1ea", max(2.4, r * 0.062))


def plate(s, x, y, w, h):
    s.rect(x, y + 2, w, h, 7, fill="#000000", op=T.SHADE, filt=s.shadow(1, 2.5, 0.5))
    s.rect(x, y, w, h, 7, fill=s.lin([(0, mix(T.PLATE, "#ffffff", 0.07)), (0.2, mix(T.PLATE, "#ffffff", 0.025)),
                                      (1, mix(T.PLATE, "#000000", 0.10))]), stroke=T.PLATE_EDGE, sw=1)
    s.line(x + 7, y + 1.2, x + w - 7, y + 1.2, "#ffffff", 1, op=0.12 if T.SHADE > 0.2 else 0.9)
    for sx, sy, t in ((x + 11, y + 11, 25), (x + w - 11, y + 11, 70), (x + 11, y + h - 11, 110), (x + w - 11, y + h - 11, 40)):
        s.circle(sx, sy + 0.7, 4.2, fill="#000000", op=0.5)
        s.circle(sx, sy, 3.8, fill=s.lin([(0, mix(T.SCREW, "#ffffff", 0.35)), (1, mix(T.SCREW, "#000000", 0.45))]))
        c, q = 2.7 * math.cos(math.radians(t)), 2.7 * math.sin(math.radians(t))
        s.line(sx - c, sy - q, sx + c, sy + q, "#1a1214", 1.1)


def paddle(s, x, y, w, h):
    s.rect(x, y, w, h, 3, fill=s.lin([(0, "#4a353a"), (0.5, "#2b1b1f"), (1, "#1c1114")]))
    s.line(x + 3, y + 1, x + w - 3, y + 1, "#ffffff", 1, op=0.28)


# The nine bases as written, 1/64 … 4/1: (open head, stem, flags); 2/1 is a breve, 4/1 a longa.
BASES = (("1/64", 0, 1, 4), ("1/32", 0, 1, 3), ("1/16", 0, 1, 2), ("1/8", 0, 1, 1), ("1/4", 0, 1, 0), ("1/2", 1, 1, 0),
         ("1/1", 1, 0, 0), ("2/1", 2, 0, 0), ("4/1", 2, 1, 0))


def note(s, cx, by, ink, *, base=3, feel=0, k=1.12):
    """A note value as written: its head, its stem, its flags; the feel's dot or its 3. `by` is
    the head's middle; everything is a filled path or a stroke of the kit's."""
    _, head, stem, flags = BASES[base]
    hx = cx - 3 * k
    by += max(0, flags - 2) * 1.5  # the tallest two stand a little lower, clear of the key's edge
    if head == 2:
        by -= (8 if stem else 4) * k  # no tall stem over them: raised, the longa's tail clear of the word
    if head == 0:
        s.raw(f'<ellipse cx="{hx:.2f}" cy="{by:.2f}" rx="{4.5 * k:.2f}" ry="{3.2 * k:.2f}" fill="{ink}" '
              f'transform="rotate(-22 {hx:.2f} {by:.2f})"/>')
    elif head == 1 and stem:
        s.raw(f'<ellipse cx="{hx:.2f}" cy="{by:.2f}" rx="{4.0 * k:.2f}" ry="{2.7 * k:.2f}" fill="none" stroke="{ink}" '
              f'stroke-width="{1.5 * k:.2f}" transform="rotate(-28 {hx:.2f} {by:.2f})"/>')
    elif head == 1:  # the semibreve: wider, its hole leaning
        s.raw(f'<path fill-rule="evenodd" fill="{ink}" d="M{hx - 6 * k:.2f},{by:.2f} a{6 * k:.2f},{3.7 * k:.2f} 0 1 0 {12 * k:.2f},0 '
              f'a{6 * k:.2f},{3.7 * k:.2f} 0 1 0 {-12 * k:.2f},0 z M{hx - 2.6 * k:.2f},{by - 1.7 * k:.2f} '
              f'a{2.2 * k:.2f},{3.1 * k:.2f} -32 1 0 {5.2 * k:.2f},{3.4 * k:.2f} a{2.2 * k:.2f},{3.1 * k:.2f} -32 1 0 {-5.2 * k:.2f},{-3.4 * k:.2f} z"/>')
    else:  # the square heads of the breve and the longa
        w, h = 6.2 * k, 3.3 * k
        for sg in (-1, 1):
            s.line(hx - w, by + sg * h, hx + w, by + sg * h, ink, 2.3 * k, cap="butt")
        s.line(hx - w, by - 6 * k, hx - w, by + 6 * k, ink, 1.4 * k, cap="butt")
        s.line(hx + w, by - 6 * k, hx + w, by + (13 if stem else 6) * k, ink, 1.4 * k, cap="butt")
    if stem and head < 2:
        sx = cx + 1.1 * k
        rise = 23 + max(0, flags - 2) * 2.6
        top = by - rise * k
        s.line(sx, by - 1.2 * k, sx, top, ink, 1.4 * k, cap="butt")
        for f in range(flags):
            y = top + f * (4.9 if flags == 2 else 4.5) * k
            if flags <= 2:
                s.path(f"M{sx - 0.7 * k:.2f},{y:.2f} c{1 * k:.2f},{6 * k:.2f} {8.5 * k:.2f},{6.5 * k:.2f} {5.6 * k:.2f},{14.5 * k:.2f} "
                       f"c{0.6 * k:.2f},{-6 * k:.2f} {-4 * k:.2f},{-7.6 * k:.2f} {-5.6 * k:.2f},{-8 * k:.2f} z", fill=ink)
            else:  # three and four flags: short ones, so the gaps between them stay open
                s.path(f"M{sx - 0.7 * k:.2f},{y:.2f} c{1 * k:.2f},{3.4 * k:.2f} {7.4 * k:.2f},{3.6 * k:.2f} {6.6 * k:.2f},{8.6 * k:.2f} "
                       f"c{-1.6 * k:.2f},{-3.8 * k:.2f} {-5 * k:.2f},{-4 * k:.2f} {-6.6 * k:.2f},{-5.2 * k:.2f} z", fill=ink)
    side = (9 if head == 0 else 10.5) if head < 2 else 8.5
    if feel == 1:
        s.circle(cx + (side if head or flags != 1 else 9) * k, by - (0 if head < 2 else 0), 2 * k, fill=ink)
    if feel == 2:
        s.text(cx + (side + 2) * k, by + 3, "3", 11, ink, SANS, 600, "middle")


# ------------------------------------------------------------------ the screen
def screen(s, x, y, w, h):
    """The phosphor tube: the echoes in time over the tape they come from."""
    # the tube's window: nickel trim, black bezel, glass
    s.rect(x - 8, y - 8, w + 16, h + 16, 12, fill="#000000", op=0.5, filt=s.shadow(2.5, 3, 0.6))
    s.rect(x - 8, y - 8, w + 16, h + 16, 12, fill=s.lin([(0, "#e4dfdd"), (0.4, "#928a8c"), (1, "#474043")]))
    if T.SHADE < 0.2:  # on Paper the rim's lit edge needs a line of its own
        s.rect(x - 8.5, y - 8.5, w + 17, h + 17, 12.5, stroke="#8a7477", sw=1)
    s.rect(x - 6, y - 6, w + 12, h + 12, 10.5, fill=s.lin([(0, "#0b0506"), (1, "#2b1d20")]))
    s.rect(x - 1, y - 1, w + 2, h + 2, 8, fill="#000000")
    s.rect(x, y, w, h, 7.5, fill=s.rad([(0, GLASS_HI), (1, SCREEN)], cx=0.42, cy=0.36, r=0.72))
    gx0, gx1 = x + 60, x + w - 46
    X = lambda t: gx0 + (gx1 - gx0) * t / SPAN  # noqa: E731
    ruler = y + 18                       # the beats' words
    names = y + 41                       # the handles' words
    top = y + 48                         # 0 dB, left
    strip = y + h - 28                   # what is heard
    tape_h = 34
    tape1 = strip - 22
    tape0 = tape1 - tape_h
    heads = tape0 - 17                   # the heads' row
    bot = heads - 5                      # 0 dB, right
    mid = (top + bot) / 2
    lane = (bot - top) / 2
    H = lambda d: lane * max(0.0, 1 + d / 60)  # noqa: E731

    # ---- the grid: beats, the bar brighter; -20 and -40 dB
    for b in range(0, int(SPAN * BPM / 60) + 1):
        xx = round(X(b * 60 / BPM)) + 0.5
        bar = b % 4 == 0
        s.line(xx, top, xx, bot, GRID_HI if bar else GRID, 1, cap="butt")
        s.line(xx, y + 24, xx, y + 28, PH_DIM if bar else GRID_HI, 1, cap="butt")
        s.text(xx, ruler, f"{b // 4 + 1}.{b % 4 + 1}", 11, PH_INK if bar else PH_DIM, MONO, 500, "middle")
    s.text(x + 8, ruler, W.beat, 11, PH_DIM, SANS, 600)
    for sg in (-1, 1):
        for d in (0, -20, -40):
            yy = round(mid + sg * H(d)) + 0.5
            s.line(gx0, yy, gx1, yy, GRID, 1, cap="butt", dash=None if d == 0 else "2 4")
            s.text(gx0 - 9, yy + 3.6, "0" if d == 0 else f"\u2212{-d}", 11, PH_DIM, MONO, 400, "end")
    s.text(gx0 - 9, mid + 4, "dB", 11, PH_DIM, SANS, 500, "end")
    s.text(x + 17, mid - lane * 0.5 + 4.5, W.L, 13, PH_INK, SANS, 600, "middle")
    s.text(x + 17, mid + lane * 0.5 + 4.5, W.R, 13, PH_INK, SANS, 600, "middle")

    # ---- the echoes
    ww = X(TS) - X(0)
    data_open(s)
    s.open(clip=s.clip(f'<rect x="{gx0 - 6:.1f}" y="{top - 8:.1f}" width="{gx1 - gx0 + 6:.1f}" height="{bot - top + 16:.1f}"/>'))

    def hit(xx, d, up, reach=0.93):
        """A hit's shape: its fall from `d` dB, as wide as the time to the next repeat."""
        pts = [(xx, mid)]
        for i in range(0, 41):
            t = i / 40
            hh = H(d) * (1 - t) ** 1.75
            if hh < 0.4:
                pts.append((xx + t * ww * reach, mid))
                break
            pts.append((xx + t * ww * reach, mid - hh if up else mid + hh))
        return pts

    g4, g8 = db(pass_gain(4000)), db(pass_gain(8000))
    each = db(FB)

    def fill(c, up, a0, a1):
        return s.lin([(0, c, a0 if up else a1), (1, c, a1 if up else a0)])

    last = 1 + int(math.log(0.001) / math.log(FB))     # `repeats_heard`: down to −60 dB
    shown = min(last, int(SPAN / TS + 1e-6))
    lanes = lambda n: ((n % 2 == 1,) if PING else (True, False))  # noqa: E731

    def echo(n, up):
        xx = X(n * TS)
        d = each * (n - 1)
        rows = [(d, RUST, 0.50, 0.16), (d + g4 * (n - 1), CORAL, 0.62, 0.18), (d + g8 * (n - 1), HOT, 0.60, 0.12)]
        for dd, c, a0, a1 in rows:
            if dd <= -59:
                continue
            p = hit(xx, dd, up)
            s.poly(p, fill=fill(c, up, a0, a1), closed=True)
            s.poly(p[1:], stroke=c, sw=1.2, op=0.95)

    for up in (True, False):
        p = hit(X(0), 0, up)
        s.poly(p, fill=fill(DRY, up, 0.42, 0.07), closed=True)
        s.poly(p[1:], stroke=DRY, sw=1.2, op=0.8)
    if T.GLOW:
        s.raw(f'<g filter="{bloom(s, T.GLOW)}" opacity="0.75">')
        for n in range(shown, 0, -1):
            for up in lanes(n):
                echo(n, up)
        s.raw("</g>")
    for n in range(shown, 0, -1):
        for up in lanes(n):
            echo(n, up)

    # the decay through the heads, in each lane from its own first repeat
    for up, n0 in ((True, 1), (False, 2 if PING else 1)):
        a, b = n0 * TS, min(SPAN, TS * (1 + 60 / -each))
        q = []
        for t in (a, b):
            hh = H(each * (t / TS - 1))
            q.append((X(t), mid - hh if up else mid + hh))
        s.line(*q[0], *q[1], CORAL, 1.2, op=0.7)
    s.close()
    s.line(gx0, round(mid) + 0.5, gx1, round(mid) + 0.5, GRID_HI, 1, cap="butt")

    # now: the stem of each repeat lit up to what it carries at this moment
    glow = bloom(s, 3.2)
    for n in range(0, shown + 1):
        xx = X(n * TS)
        lim = 0 if n == 0 else each * (n - 1)
        now = db(heard(n * TS)) + lim
        c = "#ffffff" if n == 0 else mix(HOT, "#ffb59a", min(1.0, (n - 1) / 5))
        for up in ((True, False) if n == 0 else lanes(n)):
            sg = -1 if up else 1
            s.line(xx, mid, xx, mid + sg * H(lim), DRY if n == 0 else CORAL, 1.4, op=0.55)
            if H(now) > 1:
                s.raw(f'<g filter="{glow}">')
                s.line(xx, mid, xx, mid + sg * H(now), c if n == 0 else CORAL, 5, op=0.8, cap="butt")
                s.raw("</g>")
                s.line(xx, mid, xx, mid + sg * H(now), c, 3, cap="butt")
            if n and not (up and n in (1, 3)):
                s.circle(xx, mid + sg * H(lim), 2.6, fill=mix(CORAL, "#e79a7c", min(1.0, (n - 1) / 5)))
    close(s)

    # ---- the tape
    tx0, tx1 = gx0, gx1
    s.rect(tx0 - 2, tape0 - 1, tx1 - tx0 + 4, tape_h + 2, 2, fill="#000000")
    s.rect(tx0, tape0, tx1 - tx0, tape_h, 1, fill=s.lin([(0, OXIDE[0]), (0.25, OXIDE[1]), (1, OXIDE[2])]))
    s.line(tx0, tape0 + 0.6, tx1, tape0 + 0.6, "#c88f78", 1, op=0.45, cap="butt")
    tm = tape0 + tape_h / 2
    data_open(s)
    n = int(SPAN * 60)
    amp = lambda v: (tape_h / 2 - 3.5) * min(1.0, v) ** 0.78  # noqa: E731

    def trace(level, c, edge):
        """A level's trace on the oxide, mirrored about its middle, its edge cut dark so the two
        histories read apart."""
        ps = [(X(i / 60), amp(level(i / 60))) for i in range(n + 1)]
        q = [(xx, tm - a) for xx, a in ps] + [(xx, tm + a) for xx, a in reversed(ps)]
        s.poly(q, closed=True, stroke="#1c0d0a", sw=2.4, op=0.8)
        s.poly(q, closed=True, fill=s.lin([(0, mix(c, "#000000", 0.05)), (0.5, mix(c, "#000000", 0.38)), (1, mix(c, "#000000", 0.05))]))
        s.poly(q, closed=True, stroke=edge, sw=0.8, op=0.9)
    s.open(clip=s.clip(f'<rect x="{tx0}" y="{tape0}" width="{tx1 - tx0}" height="{tape_h}"/>'))
    if PLAYING:  # a stopped song's tape is bare oxide
        trace(written_back, "#e2606f", "#ff9aa7")
        trace(heard, "#d8c6c4", "#fff6f3")
    s.close()
    close(s)
    s.text(gx0 - 9, tm + 4, W.tape, 11, PH_DIM, SANS, 600, "end")

    # the heads that touch it: record at 0, play at the time — the handle
    def head(xx, on):
        c0, c1 = ("#fff3f1", "#c9a9a8") if on else ("#c9c1c1", "#6d6466")
        s.poly([(xx - 8, heads + 1), (xx + 8, heads + 1), (xx + 8, heads + 10), (xx + 2.4, tape0 + 1.5), (xx - 2.4, tape0 + 1.5),
                (xx - 8, heads + 10)], fill=s.lin([(0, c0), (1, c1)]), stroke="#000000", sw=0.8, closed=True)
        s.line(xx, heads + 5, xx, tape0 + 1, "#2a1518", 1.2, cap="butt")
    px = X(TS)
    s.line(px, mid if PING else bot, px, heads, CORAL, 1.2, op=0.75, dash="1.5 4")
    head(X(0) + 0.5, False)
    head(px, True)
    s.line(px, tape0 + 1, px, tape1, "#fff3f1", 1.6, cap="butt")
    s.text(X(0) + 15, heads + 12, W.rec, 11, PH_DIM, SANS, 600, track=0.06)
    s.text(px + 14, heads + 12, W.play, 11, PH_INK, SANS, 600, track=0.06)

    # the seconds
    step = 0.5 if SPAN <= 3 else 1.0
    for i in range(0, int(SPAN / step) + 1):
        xx = X(i * step)
        s.line(xx, tape1 + 2, xx, tape1 + 5, PH_DIM, 1, cap="butt")
        s.text(xx, tape1 + 17, "0" if i == 0 else f"{i * step:.1f} s", 11, PH_DIM, MONO, 400, "middle")

    # ---- the handles and their words, on one line over the lanes
    s.text(X(0) - 1, names, W.dry, 11, PH_DIM, SANS, 600, track=0.08)
    hy = top
    s.circle(px, hy, 10, fill=CORAL, op=0.28)
    s.circle(px, hy, 6, fill="#ffffff", stroke=CORAL, sw=2.2)

    def tag(xx, k, v):
        s.text(xx, names, k, 11, PH_DIM, SANS, 600, track=0.08)
        s.text(xx + tw(k, 11, SANS, 600, 0.08) + 9, names, v, 12, "#ffffff", MONO, 500)
    said = (f"{W.note} · " if SYNC else "") + f"{T_MS:.0f} ms"
    tag(px + 12, W.time, said)
    ends = px + 12 + tw(W.time, 11, SANS, 600, 0.08) + 9 + tw(said, 12, MONO, 500)
    fx = X(3 * TS)
    fy = mid - H(each * 2)
    fw = max(fx + 8, ends + 18)  # short times: the words wait past Time's, the leader bends to them
    if fw > fx + 8:
        s.poly([(fx, fy - 8), (fx, names + 3.5), (fw - 5, names + 3.5)], stroke=PH_DIM, sw=1, op=0.8)
    else:
        s.line(fx, names - 8, fx, fy - 8, PH_DIM, 1, op=0.8)
    s.circle(fx, fy, 9, fill="#ffffff", op=0.10)
    s.circle(fx, fy, 5.6, fill=SCREEN, stroke="#ffffff", sw=2.1)
    tag(fw, W.fb, f"{FB * 100:.0f} %")

    # ---- the lanes now, on the lanes' own scale
    mx = x + w - 23
    s.text(x + w - 10, names, W.now, 11, PH_DIM, SANS, 600, "end")
    for side, sg in (("L", -1), ("R", 1)):
        y0 = mid + (sg * 2 if sg > 0 else -lane)
        s.rect(mx, y0, 9, lane - 2, 1.5, fill="#090304", stroke=GRID_HI, sw=1)
        hh = H(db(echo_now(side)))
        yy = mid + 3 if sg > 0 else mid - hh
        g = (HOT, RUST) if sg < 0 else (RUST, HOT)
        s.rect(mx + 2, yy, 5, hh - 3, 0.8, fill=s.lin([(0, g[0]), (1, g[1])]))

    # ---- what is heard
    s.line(x + 14, strip + 0.5, x + w - 14, strip + 0.5, GRID_HI, 1, cap="butt")
    yy, xx = strip + 18, x + 16
    parts = ((W.s_rep, str(last), ""), (W.s_tail, f"{last * TS:.2f}", "s"), (W.s_each, f"\u2212{-each:.1f}", "dB"),
             (W.s_tone, f"\u2212{-g8:.1f}", f"dB {W.at}"))
    for k, v, u in parts:
        s.text(xx, yy, k, 11, PH_DIM, SANS, 600, track=0.05)
        xx += tw(k, 11, SANS, 600, 0.05) + 7
        s.text(xx, yy, v + (" " + u if u else ""), 11.5, PH_INK, MONO, 500)
        xx += tw(v + (" " + u if u else ""), 11.5, MONO, 500) + 20
    lx = x + w - 16
    for lab, c in (("8 kHz", HOT), ("4 kHz", CORAL), (W.lows, RUST)):
        lx -= tw(lab, 11, SANS, 500)
        s.text(lx, yy, lab, 11, PH_INK, SANS, 500)
        lx -= 14
        s.rect(lx, yy - 8.5, 9, 9, 1.5, fill=c)
        lx -= 12
    if lx < xx - 14:
        print("  strip overrun", round(xx - 14 - lx, 1))
    # the glass: one soft reflection
    s.rect(x, y, w, 26, 7.5, fill=s.lin([(0, "#ffffff", 0.075), (1, "#ffffff", 0)]))


# ------------------------------------------------------------------ the deck
def idle_ink():
    """The Feel keys' ink with the clock free: as low as a word still to be read may go."""
    for i in range(0, 41):
        c = mix(T.PLATE, T.LABEL, i / 40)
        if contrast(c, mix(T.PLATE, "#ffffff", 0.05)) >= 4.6:
            return c
    return T.LABEL


def feel_key(s, x0, ky, bw, kh, i, word, ms, base=3, chosen=1):
    """One feel: the note as written, its word, the time it makes. In use: a key, the chosen one
    lit. With the clock free: flat on the plate, no fill and no edge, only the choice it will
    come back to in a thin outline."""
    on = i == chosen
    if SYNC:
        g = T.ACC if on else T.KEY
        s.rect(x0, ky + 1.5, bw, kh, 4, fill="#000000", op=0.35)
        s.rect(x0, ky, bw, kh, 4, fill=s.lin([(0, mix(g, "#ffffff", 0.14 if on else 0.10)), (1, mix(g, "#000000", 0.06 if on else 0.18))]),
               stroke=T.PLATE_EDGE, sw=1)
        s.line(x0 + 4, ky + 1.2, x0 + bw - 4, ky + 1.2, "#ffffff", 1, op=0.35 if on or T.SHADE < 0.2 else 0.14)
        ink = T.KEY_ON if on else T.LABEL
        small = ink if on else mix(T.DIM, T.LABEL, 0.45)
    else:
        ink = small = idle_ink()
        if on:
            s.rect(x0 + 0.5, ky + 0.5, bw - 1, kh - 1, 4, stroke=mix(T.PLATE, ink, 0.75), sw=1)
    note(s, x0 + bw / 2, ky + 36, ink, base=base, feel=i)
    s.text(x0 + bw / 2, ky + 62, word, 11.5, ink, SANS, 600 if SYNC else 500, "middle")
    s.text(x0 + bw / 2, ky + 80, ms, 11, small, MONO, 500, "middle")


def glyph_sheet():
    """All nine bases by the three feels, on the keys at their own size: the chosen, a plain
    key and the free clock's; 200 %, Slate and Paper side by side."""
    from polishkit import render
    s = Svg(1420, 920, "#1c1f25")
    s.text(24, 34, "Delay: the note glyphs, nine bases by three feels", 17, "#eef0f4", SANS, 600)
    for col, th in enumerate(("slate", "paper")):
        use(th)
        x0 = 16 + col * 698
        s.rect(x0, 50, 690, 854, 6, fill=T.PLATE)
        for j, h in enumerate(("Plain key", "Chosen", "Clock free")):
            s.text(x0 + 62 + j * 208 + 96, 72, h, 12, T.LABEL, SANS, 600, "middle")
        for r, b in enumerate(BASES):
            y = 82 + r * 91
            s.text(x0 + 46, y + 47, b[0], 12, T.LABEL, MONO, 500, "end")
            for j in range(3):
                state(sync=j < 2)
                for f in range(3):
                    beats = (0.0625, 0.125, 0.25, 0.5, 1, 2, 4, 8, 16)[r] * (1, 1.5, 2 / 3)[f] * 500
                    ms = f"{beats:.1f} ms" if beats < 100 else f"{beats:.0f} ms" if beats < 1000 else f"{beats / 1000:.2f} s" if beats < 9995 else f"{beats / 1000:.1f} s"
                    feel_key(s, x0 + 62 + j * 208 + f * 66, y, 62, 87, f, WORDS["en"]["feels"][f], ms, base=r, chosen=f if j == 1 else 1 if j == 2 else -1)
    print(render(s.svg(), OUT / "delay-glyphs.png", s.w, s.h, 2))
    use("slate")
    state()


def deck(s, x, y, w, h):
    plate(s, x, y, w, h)
    sec, cap, cy, wy = y + 18, y + 41, y + 121, y + 189
    a0, a1, b0, b1, c0, c1 = 32, 424, 452, 742, 770, 968
    for (p, q), t, i in zip(((a0, a1), (b0, b1), (c0, c1)), W.sec, ((10, 0), (0, 0), (0, 10))):
        engraved(s, p, sec, q - p, t, i)
    for xx in ((a1 + b0) / 2, (b1 + c0) / 2):
        s.line(xx, y + 34, xx, y + h - 16, T.RULE, 1)
        s.line(xx + 1, y + 34, xx + 1, y + h - 16, "#ffffff", 1, op=0.04 if T.SHADE > 0.2 else 0.7)
    # TIME: the hero
    hx = 122
    caption(s, hx, cap, W.nv if SYNC else W.time)
    names = ["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1/1", "2/1", "4/1"]
    if SYNC:
        knob(s, hx, cy + 2, 50, 3 / 8, marks=[(i / 8, n) for i, n in enumerate(names)], chosen=3 / 8)
        well(s, hx, wy, 84, W.note, "", 14)
    else:  # `time_marks` of the code: the free time's scale
        ms = lambda v: math.log(v) / math.log(2000)  # noqa: E731
        knob(s, hx, cy + 2, 50, ms(T_MS), marks=[(0, "1"), (ms(10), "10"), (ms(50), "50"), (ms(100), "100"), (ms(200), "200"),
                                                 (ms(500), "500"), (1, "2000")], minor=[ms(3), ms(20), ms(1000)], arc_from=0)
        well(s, hx, wy, 84, f"{T_MS:.0f}", "ms", 14)
    kx, kw = 232, a1 - 232
    caption(s, kx, cap, W.clock, "start")
    s.text(kx + kw, cap, "120 BPM", 11, T.DIM, MONO, 500, "end")
    ry = cap + 9
    s.rect(kx, ry, kw, 32, 4, fill=ROCK, stroke=T.PLATE_EDGE, sw=1)
    paddle(s, kx + (kw / 2 + 1 if SYNC else 3), ry + 3, kw / 2 - 4, 26)
    for i, t in enumerate((W.free, W.sync)):
        s.text(kx + kw * (0.25 + 0.5 * i), ry + 20, t.upper(), 11.5, ROCK_LIT if i == SYNC else ROCK_DIM, SANS, 600, "middle", track=0.06)
    caption(s, kx, y + 107, W.feel, "start", None if SYNC else T.DIM)
    ky, kh, gap = y + 116, wy + 22 - (y + 116), 6
    bw = (kw - 2 * gap) / 3
    for i, t in enumerate(W.feels):
        feel_key(s, kx + i * (bw + gap), ky, bw, kh, i, t, ("250 ms", "375 ms", "167 ms")[i])
    # REPEATS
    fx, tx = 536, 674
    caption(s, fx, cap, W.feedback)
    knob(s, fx, cy, 38, FB / 0.95, marks=[(0, "0"), (25 / 95, "25"), (50 / 95, "50"), (75 / 95, "75"), (1, "95")],
         minor=[12.5 / 95, 37.5 / 95, 62.5 / 95, 85 / 95], arc_from=0)
    well(s, fx, wy, 84, f"{FB * 100:.0f}", "%", 14)
    caption(s, tx, cap, W.tone)
    lg = lambda f: math.log(f / 200) / math.log(100)  # noqa: E731
    knob(s, tx, cy, 30, lg(TONE), marks=[(0, "200"), (lg(1000), "1k"), (lg(5000), "5k"), (1, "20k")],
         minor=[lg(500), lg(2000), lg(10000)], arc_from=1)
    well(s, tx, wy, 84, f"{TONE / 1000:.1f}", "kHz", 14)
    # OUTPUT
    ox = 818
    caption(s, ox, cap, W.mix)
    knob(s, ox, cy, 30, MIX, marks=[(0, "0"), (0.5, "50"), (1, "100")], minor=[0.25, 0.75], arc_from=0)
    well(s, ox, wy, 72, f"{MIX * 100:.0f}", "%", 14)
    sx, sw = 884, c1 - 884
    caption(s, sx + sw / 2, cap, W.sides)
    sy, sh = cap + 9, wy + 22 - cap - 9
    s.rect(sx, sy, sw, sh, 5, fill=ROCK, stroke=T.PLATE_EDGE, sw=1)
    paddle(s, sx + 3, sy + 3 + (0 if PING else sh / 2 - 2), sw - 6, sh / 2 - 4)
    for i, t in enumerate((W.pp, W.both)):
        c = ROCK_LIT if i == (0 if PING else 1) else ROCK_DIM
        m = sy + sh * (0.25 + 0.5 * i)
        iy = m - 10
        for j in range(4):
            px, ln = sx + sw / 2 - 21 + j * 14, 11 - j * 2.2
            for up in ((j % 2 == 0,) if i == 0 else (True, False)):
                s.line(px, iy + (-2 if up else 2), px, iy + (-2 - ln if up else 2 + ln), c, 3, cap="butt")
        s.text(sx + sw / 2, m + 23, t.upper(), 11, c, SANS, 600, "middle", track=0.03)


def board(theme="slate", lang="en", **st):
    use(theme, lang)
    state(**st)
    s = Svg(1000, 640, T.VINYL[0])
    s.rect(0, 0, 1000, 640, fill=bump(s, *T.VINYL))
    screen(s, 24, 46, 952, 316)
    deck(s, 16, 380, 968, 227)
    shell(s, name="Delay", where=W.where, preset=W.preset if SYNC else W.free_preset, status=W.status, latency=W.latency, ink=T.SHELL_INK,
          dim=T.SHELL_DIM, acc=T.ACC, bar=s.lin([(0, T.BAR[0]), (1, T.BAR[1])]), foot=T.FOOT, well=T.SHELL_WELL,
          edge=T.SHELL_EDGE, lamp=mix(T.ACC, "#ffffff", 0.62) if T.SHADE < 0.2 else None)
    return s


def pairs(theme):
    use(theme)
    p = mix(T.PLATE, "#ffffff", 0.05)
    k = mix(T.KEY, "#ffffff", 0.10)
    return [("label / plate", T.LABEL, p, 4.5), ("section / plate", T.ENGRAVE, p, 4.5), ("scale / plate", T.SCALE, p, 4.5),
            ("lit value / plate", T.ACC_T, p, 4.5), ("BPM / plate", T.DIM, p, 4.5), ("value / well", T.INK, T.WELL, 4.5),
            ("unit / well", T.DIM, T.WELL, 4.5), ("key / key", T.LABEL, k, 4.5), ("key ms / key", mix(T.DIM, T.LABEL, 0.45), k, 4.5),
            ("idle feel / plate", idle_ink(), p, 4.5),
            ("chosen / accent", T.KEY_ON, T.ACC, 4.5), ("rocker lit", ROCK_LIT, "#3a272b", 4.5),
            ("rocker dim", ROCK_DIM, ROCK, 4.5), ("arc / plate", T.ACC, p, 3), ("index / skirt", "#f7f1ea", mix(T.SKIRT, "#ffffff", .26), 3),
            ("screen words", PH_DIM, GLASS_HI, 4.5), ("lows / screen", RUST, GLASS_HI, 3), ("4 kHz / screen", CORAL, GLASS_HI, 3),
            ("shell", T.SHELL_INK, T.BAR[0], 4.5), ("shell place", T.SHELL_DIM, T.BAR[0], 4.5)]


BOARDS = {"night": ("night", "en"), "slate": ("slate", "en"), "paper": ("paper", "en"), "es": ("slate", "es"),
          "paper-es": ("paper", "es"), "free": ("slate", "en")}
FREE = dict(sync=False, ms=420.0, fb=0.60, tone=2500.0, ping=False, mix=0.35, playing=False)


def before_after():
    """The code today beside the board, both at 125 % (the newest shots' scale), then crops."""
    from polishkit import render
    rows, crops = [], []
    for th in ("slate", "paper"):
        old = Image.open(TODAY / f"delay-{th}-125.png").convert("RGB")
        new = Image.open(render(board(th).svg(), WORK / f"delay-{th}-125.png", 1000, 640, 1.25)).convert("RGB")
        rows.append([(f"Today's code, {th}, 125 %", old), ("The new board, the same scale", new.crop((0, 0, 1250, 800)))])
        crops.append((old, new))
    for (n, o, b) in (("The echoes", (30, 52, 640, 480), (30, 48, 640, 476)), ("The hero and its keys", (20, 480, 610, 770), (20, 474, 610, 764)),
                      ("Repeats and output", (560, 480, 1235, 770), (560, 474, 1235, 764))):
        i = 1 if n.startswith("The hero") else 0
        big = lambda im: im.resize((1250, round(im.height * 1250 / im.width)), Image.LANCZOS)  # noqa: E731
        rows.append([(f"{n}: today", big(crops[i][0].crop(o))), (f"{n}: the board", big(crops[i][1].crop(b)))])
    print(sheet("Delay: today's code and the new board", rows, OUT / "delay-before-after.jpg"))


def main(which):
    for n in which:
        s = board(*BOARDS[n], **(FREE if n == "free" else {}))
        print(n, save(s, f"delay-{n}"))
        for b in check(s):
            print("  ", b)
    if "free" in which:
        glyph_sheet()
    if set(which) >= {"slate", "paper"}:
        before_after()
    for th in THEMES:
        for n, a, b, lim in pairs(th):
            if contrast(a, b) < lim:
                print(f"  contrast {th} {n}: {contrast(a, b):.2f} < {lim}")


if __name__ == "__main__":
    main(sys.argv[1:] or list(BOARDS))
