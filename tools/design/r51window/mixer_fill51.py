"""Round 51, the main window: what the docked mixer does with its spare width.

Under the arrangement the desk opens in Compact (32 pt a strip) and its empty strips are folded
(ADR 0198), so nine tracks use a quarter of the width. Three answers, each drawn in the whole
window with 4, 9, 24 and 60 tracks:

  A «Ancho automático»: the strips take the widest of six fixed widths at which all of them fit
    (32 · 46 Compact, 62 · 90 Wide, 124 · 168 Large). Large, docked, sets its inserts, EQ and
    sends beside the fader instead of over it.
  B «El canal al lado»: the strips stay Compact; the chosen channel's chain stands beside them.
  C «El mezclador ocupa lo justo»: the desk hugs its strips and the piano roll takes the rest.

The window round the desk is the app's own picture (built/integrated-window-playing-*), with the
track counts written over it; the desk is drawn with mixer51's approved parts.

`bash pv.sh mixer_fill51 FA9 calm night paper` -> out/FA9-<look>.png; codes F{A,B,C}{4,9,24,60},
FW (the six widths), and `python mixer_fill51.py sheet` for the overview. `python mixer_fill51.py
table` prints the rule's thresholds.
"""
import math
import os
import re
import sys

import desk
import mixer51 as M
import svgkit
from desk import BOARDS, calm_knob, glyph_key, led, mini_knob, record_dot, fill_path
from desk_v2 import tw
from mixer51 import (T, fader_slot, fmt_db, meter_bars, mixc, plate_of, pos, slot_of, strip_body, well_value)
from svgkit import Pic

HERE = os.path.dirname(os.path.abspath(__file__))
SHOTS = "C:/projects/daw-r51/window/docs/round51/window/built/integrated-window-playing-%s-100-es.png"
LOOK = sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] in ("calm", "night", "paper") else "calm"
_im = None


def px(x, y):
    """A pixel of the app's picture, so a patch over it is the ground it covers."""
    global _im
    if _im is None:
        from PIL import Image
        _im = Image.open(SHOTS % LOOK).convert("RGB")
    return "#%02X%02X%02X" % _im.getpixel((x, y))


def crop(p, sx, sy, w, h, x, y):
    """A piece of the app's own picture, 1:1."""
    p.els.append(f'<svg x="{p.X(x)}" y="{p.Y(y)}" width="{w}" height="{h}" viewBox="{sx} {sy} {w} {h}" preserveAspectRatio="none">'
                 f'<image href="file:///{SHOTS % LOOK}" width="1920" height="1080"/></svg>')


def dots(p):
    """The app writes a decimal point in every language; mixer51's fixed words hold a comma."""
    for t in p.texts:
        t["chars"] = re.sub(r"(\d),(\d)", r"\1.\2", t["chars"])
    return p


def turned(p, chars, ink, cx, bottom):
    """A name up the strip, as the app's tall Compact head has it."""
    p.els.append(f'<text transform="translate({p.X(cx + 4):.1f},{p.Y(bottom):.1f}) rotate(-90)" font-family="B" font-size="12" '
                 f'font-weight="500" fill="{T(ink)}">{chars}</text>')


def fit(s, avail, role="label"):
    if tw(s, role) <= avail:
        return s
    while s and tw(s + "…", role) > avail:
        s = s[:-1]
    return s.rstrip() + "…" if s else ""


# ------------------------------------------------------------------ the song
# name, family, instrument, icon, inserts, toggles, pan, level dB, meter dB (L, R) or None, sends, EQ curve
KIND = {"Aequalis": "EQ", "Comprimo": "Comp", "Spatium": "Reverb", "Delay": "Delay", "Calor": "Sat", "Porta": "Puerta"}
desk.FX["Puerta"] = desk.FX["Gate"]
# bells (place 0..1, dB, width) and shelves ("cut"/"high", place, dB): curves an EQ can make
FLAT, LOWCUT, BUMP, AIR, SCOOP = ([], [("cut", 0.24, -14), ("high", 0.80, 2.0)], [(0.20, 4.0, 0.11), (0.47, -4.0, 0.10)],
                                  [("cut", 0.20, -14), (0.42, -3.0, 0.08), ("high", 0.74, 4.0)], [(0.20, 2.5, 0.14), (0.52, -5.0, 0.13), ("high", 0.82, 2.0)])


def gain(bands, f):
    g = 0.0
    for b in bands:
        if b[0] == "cut":
            g += b[2] / (1 + math.exp((f - b[1] * 0.45) * 26))
        elif b[0] == "high":
            g += b[2] / (1 + math.exp(-(f - b[1]) * 20))
        else:
            g += b[1] * math.exp(-((f - b[0]) / b[2]) ** 2)
    return g


SONG = [
    ("Bombo", "dynamics", "Tympanum", "kit", ["Aequalis", "Comprimo"], {}, 0.5, -2.5, (-12, -12.4), [], BUMP),
    ("Caja", "dynamics", "Tympanum", "kit", ["Aequalis", "Porta", "Comprimo"], {}, 0.47, -4.0, (-13.5, -14), [("Sala", -15.0)], SCOOP),
    ("Hi-hat", "dynamics", "Tympanum", "kit", ["Aequalis"], {"M": "on"}, 0.62, -8.5, None, [], LOWCUT),
    ("Bajo", "source", "Fides", "wave", ["Aequalis", "Comprimo", "Calor"], {}, 0.5, -3.0, (-15, -15), [], BUMP),
    ("Acordes", "output", "Lamina", "keys", ["Aequalis", "Comprimo"], {}, 0.40, 0.0, (-19, -20), [("Sala", -9.0), ("Eco", -18.0)], SCOOP),
    ("Lead", "modulation", "Unda", "wave", ["Aequalis", "Delay"], {}, 0.56, -5.5, None, [("Sala", -12.0), ("Eco", -9.5)], AIR),
    ("Pad", "tone", "Calor", "wave", ["Aequalis", "Spatium"], {}, 0.5, -9.5, (-21, -20.2), [("Sala", -8.0)], LOWCUT),
    ("Voz", "space", "Entrada 1", "wave", ["Aequalis", "Comprimo", "Porta", "Calor"], {"arm": 1}, 0.5, -1.5, (-5.2, -5.8), [("Sala", -10.5), ("Eco", -14.0)], AIR),
    ("Arpa", "source", "Arcus", "wave", ["Aequalis"], {}, 0.36, -7.0, (-18, -19.5), [("Sala", -6.0)], FLAT),
]
MORE = [("Coros", "space"), ("Piano", "output"), ("Guitarra", "tone"), ("Cuerdas", "source"), ("Palmas", "dynamics"), ("Platos", "dynamics"),
        ("Toms", "dynamics"), ("Sub", "source"), ("Órgano", "output"), ("Coro L", "space"), ("Coro R", "space"), ("Pluck", "modulation"),
        ("Brillo", "modulation"), ("Aire", "tone"), ("Subida", "tone")]
DOCK = [("Sala", "output", "", "wave", ["Spatium"], {}, 0.5, -6.0, (-20, -19.4), [], LOWCUT),
        ("Eco", "output", "", "wave", ["Delay", "Aequalis"], {}, 0.5, -8.0, (-26, -25), [], LOWCUT)]


def song(n):
    """The picture's nine tracks; four of them; or the nine and more of the same kind."""
    if n == 4:
        return [SONG[i] for i in (0, 3, 4, 6)]
    out = list(SONG[:n])
    k = 0
    while len(out) < n:
        nm, fam = MORE[k % len(MORE)]
        turn = k // len(MORE)
        lv = [-3.5, -6.0, -4.5, -8.0, -5.0, -10.0, -7.5][k % 7]
        m = [-14, -18, -22, -16, -25, -20][k % 6]
        sends = [[("Sala", -12.0)], [], [("Sala", -9.0), ("Eco", -15.0)]][k % 3]
        out.append((nm + (f" {turn + 1}" if turn else ""), fam, "", "kit" if fam == "dynamics" else "wave",
                    [["Aequalis"], ["Aequalis", "Comprimo"], ["Aequalis", "Spatium"]][k % 3], {}, [0.5, 0.38, 0.62, 0.5, 0.45][k % 5],
                    lv, None if k % 9 == 4 else (m, m - 1), sends, [FLAT, LOWCUT, SCOOP, AIR][k % 4]))
        k += 1
    return out


def chosen(n):
    return 2 if n == 4 else 4   # Acordes


# ------------------------------------------------------------------ A's rule
D_OPEN = 1622        # the desk's width with the inspector open, as in the picture (8 pt left, 10 right)
EMPTY = 32           # an empty place in the right dock is 32 pt in every width
ADD = 40             # the column of «+N» and the add key
LADDER = [("G", 168, 150), ("G", 124, 150), ("W", 90, 99), ("W", 62, 99), ("C", 46, 58), ("C", 32, 58)]   # kind, strip, master and its gap


def needs(step, n, returns=2, empties=1):
    _, w, master = step
    return master + n * w + ADD + returns * w + empties * EMPTY


def pick(n, width=D_OPEN, returns=2, empties=1):
    """The widest step at which every strip fits; the narrowest, scrolled, when none does."""
    for s in LADDER:
        if needs(s, n, returns, empties) <= width:
            return s
    return LADDER[-1]


def most(step, width, returns=2, empties=1):
    _, w, master = step
    return int((width - master - ADD - returns * w - empties * EMPTY) // w)


# ------------------------------------------------------------------ the desk's parts
H = 514
JACK = 474


def icon_of(p, pre, kind, cx, cy, ink):
    if kind == "kit":
        p.line(f"{pre} / Icon a", cx - 5, cy - 4, cx + 3.5, cy + 3, ink, 1.1)
        p.line(f"{pre} / Icon b", cx + 5, cy - 4, cx - 3.5, cy + 3, ink, 1.1)
        p.ring(f"{pre} / Icon c", cx - 4.4, cy + 3.8, 1.4, ink, 1.0)
        p.ring(f"{pre} / Icon d", cx + 4.4, cy + 3.8, 1.4, ink, 1.0)
    elif kind == "keys":
        p.rect(f"{pre} / Icon", cx - 5, cy - 4, 10, 8, None, 1.5, stroke=ink, sw=1)
        for k in (-1.7, 1.7):
            p.rect(f"{pre} / Icon {k}", cx + k - 0.5, cy - 4, 1, 5, ink)
    else:
        p.path(f"{pre} / Icon", lambda X, Y: f"M {X(cx - 5):.1f} {Y(cy):.1f} C {X(cx - 3):.1f} {Y(cy - 6):.1f} {X(cx - 1.5):.1f} {Y(cy - 5):.1f} {X(cx):.1f} {Y(cy):.1f} "
               f"S {X(cx + 3):.1f} {Y(cy + 6):.1f} {X(cx + 5):.1f} {Y(cy):.1f}", ink, 1.2)


def levels_of(tr):
    m = tr[8]
    lv = list(m) if m else [-90, -90]
    return lv, [d + 3.5 if d > -89 else -90 for d in lv]


def short_db(db):
    return fmt_db(db).replace(",", ".") if abs(db) < 9.95 else fmt_db(round(db)).replace(",0", "")


def inks(sel):
    return "desk.strip.ink_sel" if sel else "text.secondary"


def jacks(p, pre, cx, gap=9, y=JACK):
    for k in (-1, 1):
        p.disc(f"{pre} / Jack {k}", cx + k * gap, y, 2.0, "text.placeholder")


def outline(p, pre, x, w):
    p.rect(f"{pre} / Outline", x, 0, w - 1, H, None, 0, stroke="accent.highlight", sw=1)


def compact(p, pre, x, no, tr, w, sel):
    """Compact, 32 pt as the app draws it (the name up the strip); 46: the same rows, the name
    across, the knob Ø24."""
    name, fam, _, ic, ins, tog, pan, db, _, _, _ = tr
    body = strip_body(p, pre, x, 0, w, H, fam, "selected" if sel else "rest", "t10")
    sec = inks(sel)
    cx = x + (w - 1) / 2
    roomy = w > 36
    p.rect(f"{pre} / Band", x, 0, w - 1, 18, "hue." + fam)
    p.text(f"{pre} / Number", str(no), "label", "accent.primary_ink", x, 0, w - 1, 18, "center")
    if tog.get("arm"):
        record_dot(p, f"{pre} / Armed", x + w - 7, 9, 2.6, 1.0)
    if roomy:
        p.text(f"{pre} / Name", fit(name, w - 4), "label", "text.primary", x + 1, 21, w - 3, 16, "center")
        ly, ptop, br, gap = 43, 54, 12, 4.0
    else:
        icon_of(p, pre, ic, cx, 38, "hue." + fam)
        turned(p, fit(name, 54, "control"), "text.primary", cx, 110)
        ly, ptop, br, gap = 118, 128, 10, 3.5
    n = min(len(ins), 3)
    for j, u in enumerate(ins[:3]):
        p.rect(f"{pre} / LED {j}", cx - (n * 7 - 3) / 2 + j * 7, ly, 4, 4, led(desk.FX[KIND[u]]), 1)
    ph = 2 * (br + gap) + 8
    p.rect(f"{pre} / Plate", x + 1, ptop, w - 3, ph, plate_of(body), 8)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, pan, 0.5, "rest", gap)
    kw = 13 if not roomy else 18
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", cx - kw - 0.5 + k * (kw + 1), ptop + ph + 4, kw, 16, word, tog.get(word, "rest"), sec)
    fy = ptop + ph + 40
    fh = 408 - fy
    lv, pk = levels_of(tr)
    if roomy:
        fader_slot(p, f"{pre} / Fader", x + 16, fy, fh, fam, db, sel, compact=True, cap_w=20, slot=slot_of(body))
        meter_bars(p, f"{pre} / Meter", x + 29, fy, 5, fh, lv, pk)
    else:
        fader_slot(p, f"{pre} / Fader", x + 10, fy, fh, fam, db, sel, compact=True, cap_w=16, slot=slot_of(body))
        meter_bars(p, f"{pre} / Meter", x + 19, fy, 4.5, fh, lv, pk)
    well_value(p, f"{pre} / Level", x + 1 if not roomy else cx - 18, 420, w - 3 if not roomy else 36, 17, short_db(db), "text.primary", ground=plate_of(body))
    jacks(p, pre, cx, 7 if not roomy else 9)
    if sel:
        outline(p, pre, x, w)


def eq_curve(p, pre, x, y, w, h, pts, ground, ink):
    """The strip's curve over its 0 dB line, in a well of the strip's own colour."""
    p.rect(f"{pre} / Well", x, y, w, h, ground, 3)
    p.rect(f"{pre} / Zero", x + 4, y + h / 2 - 0.5, w - 8, 1, "text.placeholder", 0, opacity=0.45)
    q = []
    for k in range(int(w) - 7):
        v = h / 2 - gain(pts, k / (w - 8)) * (h / 2 - 6) / 7
        if v <= h - 4:   # a low cut enters the well from its foot
            q.append((x + 4 + k, y + max(v, 4)))
    d = lambda X, Y: "M " + " L ".join(f"{X(a):.1f} {Y(b):.2f}" for a, b in q)
    p.path(f"{pre} / Curve", d, ink, 1.4)


def wide90(p, pre, x, no, tr, w, sel):
    """Wide with room: strip_wide51's rows at their own heights; the units by their names, a send
    with its value."""
    name, fam, _, _, ins, tog, pan, db, _, sends, eq = tr
    body = strip_body(p, pre, x, 0, w, H, fam, "selected" if sel else "rest", "t10")
    sec = inks(sel)
    cx = x + (w - 1) / 2
    p.rect(f"{pre} / Band", x, 0, w - 1, 24, "hue." + fam)
    nx = 15 if no < 10 else 21
    p.text(f"{pre} / Number", str(no), "label", "accent.primary_ink", x + 5, 0, nx, 24, "left")
    p.text(f"{pre} / Name", fit(name, w - nx - 12, "control"), "control", "accent.primary_ink", x + nx + 3, 0, w - nx - 8, 24, "left")
    if tog.get("arm"):
        record_dot(p, f"{pre} / Armed", x + w - 10, 12, 3.2)
    for j, u in enumerate(ins[:5]):
        p.rect(f"{pre} / Slot {j} / LED", x + 8, 30 + j * 14 + 5, 4, 4, led(desk.FX[KIND[u]]), 1)
        p.text(f"{pre} / Slot {j} / Name", u, "label", sec, x + 17, 30 + j * 14, w - 20, 14, "left")
    p.text(f"{pre} / Slot add", "+", "label", "text.placeholder", x + 4, 30 + len(ins[:5]) * 14, 12, 14, "center")
    M.eq_line(p, f"{pre} / EQ", x + 8, x + w - 9, 106, sec if sel else "text.placeholder")
    for k, word in enumerate(("∅", "⇄")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, 120, 20, 18, word, "rest", sec)
    p.rect(f"{pre} / Plate", x + 5, 142, w - 11, 47, plate_of(body), 10)
    calm_knob(p, f"{pre} / Knob", cx, 142 + 23.5, 14, pan, 0.5, "rest", 4.5)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, 193, 20, 18, word, tog.get(word, "rest"), sec)
    fy, fh = 232, H - 232 - M.UNDER - 6
    lv, pk = levels_of(tr)
    fader_slot(p, f"{pre} / Fader", cx - 9, fy, fh, fam, db, sel, slot=slot_of(body))
    meter_bars(p, f"{pre} / Meter", cx + 8, fy, 7, fh, lv, pk)
    uy = H - M.UNDER
    well_value(p, f"{pre} / Level", cx - 22, uy, 44, 18, fmt_db(db), "text.primary", ground=plate_of(body))
    for k, (sn, sv) in enumerate(sends[:2]):
        ry = uy + 24 + k * 18
        p.text(f"{pre} / Send {k} / Name", sn, "label", sec, x + 7, ry, 34, 16, "left")
        p.text(f"{pre} / Send {k} / Value", short_db(sv), "label", "text.primary", x + 34, ry, w - 58, 16, "right")
        mini_knob(p, f"{pre} / Send {k} / Knob", x + w - 14, ry + 8, (60 + sv) / 66, 0.0, "rest", br=6.5, on="strip")
    p.text(f"{pre} / Route", "→ Máster", "label", sec, x + 2, uy + 64, w - 5, 16, "center")
    jacks(p, pre, cx, y=H - 32)
    if sel:
        outline(p, pre, x, w)


def wing(p, pre, x, w, body, sec, ins, eq, sends, route, roomy):
    """What Large keeps beside its fader: the inserts, the EQ and the sends, then the route on the
    level's own line."""
    rh = 17
    for j, u in enumerate(ins[:6]):
        ry = 32 + j * rh
        p.rect(f"{pre} / Slot {j} / LED", x, ry + 6.5, 4, 4, led(desk.FX[KIND[u]]), 1)
        p.text(f"{pre} / Slot {j} / Name", u, "label", "text.primary", x + 9, ry, 60, rh, "left")
        if roomy:
            p.text(f"{pre} / Slot {j} / Kind", KIND[u], "label", sec, x + 58, ry, w - 58, rh, "right")
    p.text(f"{pre} / Slot add", "+", "label", "text.placeholder", x - 4, 32 + len(ins[:6]) * rh, 12, rh, "center")
    eq_curve(p, f"{pre} / EQ", x, 142, w, 60, eq, plate_of(body), "text.primary")
    for k, (sn, sv) in enumerate(sends[:4]):
        ry = 220 + k * 32
        p.text(f"{pre} / Send {k} / Name", sn, "label", sec, x, ry, 40, 16, "left")
        p.text(f"{pre} / Send {k} / Value", fmt_db(sv) + (" dB" if roomy else ""), "label", "text.primary", x + 30, ry, w - 30, 16, "right")
        p.rect(f"{pre} / Send {k} / Track", x, ry + 18, w, 4, slot_of(body), 2)
        p.rect(f"{pre} / Send {k} / Fill", x, ry + 18, round(w * pos(sv), 1), 4, "accent.highlight", 2)
    if route:
        p.text(f"{pre} / Route", route, "label", sec, x, 420, w, 18, "left")


def large(p, pre, x, no, tr, w, sel, returned=False):
    """Large, docked: the mix at the left at the fader's full length, the sound and the sends at
    its right. A desk under the arrangement has width, not height."""
    name, fam, inst, _, ins, tog, pan, db, _, sends, eq = tr
    body = strip_body(p, pre, x, 0, w, H, fam, "selected" if sel else "rest", "t10")
    sec = inks(sel)
    roomy = w > 140
    core = 66 if roomy else 58
    p.rect(f"{pre} / Band", x, 0, w - 1, 24, "hue." + fam)
    nx = 15 if no < 10 else 21
    p.text(f"{pre} / Number", str(no), "label", "accent.primary_ink", x + 6, 0, nx, 24, "left")
    p.text(f"{pre} / Name", name, "control", "accent.primary_ink", x + nx + 4, 0, w - nx - 12, 24, "left")
    right = x + w - 8
    if tog.get("arm"):
        record_dot(p, f"{pre} / Armed", x + w - 11, 12, 3.2)
        right -= 14
    if inst and right - (x + nx + 4 + tw(name, "control") + 10) >= tw(inst, "label"):
        p.text(f"{pre} / Instrument", inst, "label", "accent.primary_ink", right - 80, 0, 80, 24, "right")
    cx = x + core / 2 + 1
    for k, word in enumerate(("∅", "⇄")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, 32, 20, 18, word, "rest", sec)
    p.rect(f"{pre} / Plate", cx - 25.5, 54, 51, 47, plate_of(body), 10)
    calm_knob(p, f"{pre} / Knob", cx, 54 + 23.5, 14, pan, 0.5, "rest", 4.5)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, 105, 20, 18, word, tog.get(word, "rest"), sec)
    fy, fh = 142, 408 - 142
    lv, pk = levels_of(tr)
    fader_slot(p, f"{pre} / Fader", cx - 8, fy, fh, fam, db, sel, slot=slot_of(body))
    meter_bars(p, f"{pre} / Meter", cx + 7, fy, 6, fh, lv, pk)
    well_value(p, f"{pre} / Level", cx - 22, 420, 44, 18, fmt_db(db), "text.primary", ground=plate_of(body))
    wing(p, pre, x + core + 5, w - core - 14, body, sec, ins, eq, sends, "→ Máster", roomy)
    jacks(p, pre, cx)
    if sel:
        outline(p, pre, x, w)


def master_large(p, pre):
    w = 144
    p.rect(f"{pre} / Body", 0, 0, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", 0, 0, w, 24, "text.readout")
    p.text(f"{pre} / Name", "Máster", "control", "accent.primary_ink", 6, 0, 80, 24, "left")
    cx = 40
    pl = plate_of("mixer.strip")
    p.rect(f"{pre} / Plate", cx - 25.5, 54, 51, 47, pl, 10)
    calm_knob(p, f"{pre} / Knob", cx, 77.5, 14, 0.5, 0.5, "rest", 4.5)
    glyph_key(p, f"{pre} / M", cx - 10, 105, 20, 18, "M", "rest", "text.secondary")
    fy, fh = 142, 408 - 142
    fader_slot(p, f"{pre} / Fader", cx - 6, fy, fh, "dynamics", 0.0, False, scale_numbers=True, ink="text.secondary", slot=slot_of("mixer.strip"))
    p.rect(f"{pre} / Fader / Gold", cx - 16, fy + fh * (1 - pos(0.0)) - 1, 20, 2, "text.readout")
    meter_bars(p, f"{pre} / Meter", cx + 11, fy, 7, fh, [-9.2, -9.9], [-4.6, -5.0])
    well_value(p, f"{pre} / Level", cx - 22, 420, 44, 18, "0.0", ground=pl)
    x, ww = 78, 58
    for j, (u, f) in enumerate((("EQ", "tone"), ("Comp", "dynamics"), ("Limit", "output"))):
        p.rect(f"{pre} / Slot {j} / LED", x, 32 + j * 17 + 6.5, 4, 4, "hue." + f, 1)
        p.text(f"{pre} / Slot {j} / Name", u, "label", "text.primary", x + 9, 32 + j * 17, 48, 17, "left")
    p.text(f"{pre} / Slot add", "+", "label", "text.placeholder", x - 4, 32 + 3 * 17, 12, 17, "center")
    eq_curve(p, f"{pre} / EQ", x, 142, ww, 60, [("high", 0.8, 1.6), (0.3, 1.0, 0.12)], pl, "text.primary")
    for k, (lab, val, ink) in enumerate((("LUFS corto", "−9.8", "text.readout"), ("Pico", "−4.6", "text.primary"))):
        p.text(f"{pre} / {lab} / Label", lab, "label", "text.secondary", x, 218 + k * 40, ww + 6, 16, "left")
        p.text(f"{pre} / {lab} / Value", val, "value", ink, x, 233 + k * 40, ww, 16, "left")
    p.text(f"{pre} / Route", "→ Sal. 1–2", "label", "text.secondary", x, 420, ww + 6, 18, "left")
    jacks(p, pre, cx)


def master_compact(p, pre):
    w = 54
    p.rect(f"{pre} / Body", 0, 0, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", 0, 0, w, 18, "text.readout")
    p.text(f"{pre} / Name", "Máster", "label", "accent.primary_ink", 0, 0, w, 18, "center")
    top = COMPACT_TOP[0]
    p.rect(f"{pre} / Plate", 10, top, w - 20, 35, plate_of("mixer.strip"), 8)
    calm_knob(p, f"{pre} / Knob", w / 2, top + 17.5, 10, 0.5, 0.5, "rest", 3.5)
    fy = COMPACT_TOP[1]
    fh = 408 - fy
    fader_slot(p, f"{pre} / Fader", 17, fy, fh, "dynamics", 0.0, False, cap_w=18, slot=slot_of("mixer.strip"))
    p.rect(f"{pre} / Fader / Gold", 10, fy + fh * (1 - pos(0.0)) - 1, 14, 2, "text.readout")
    meter_bars(p, f"{pre} / Meter", 31, fy, 7, fh, [-9.2, -9.9], [-4.6, -5.0])
    p.text(f"{pre} / LUFS", "−9.8 LUFS", "label", "text.readout", 0, 420, w, 17, "center")
    jacks(p, pre, w / 2, 11)


COMPACT_TOP = [128, 203]


def strip(p, x, no, tr, step, sel):
    kind, w, _ = step
    pre = f"Strip {no}"
    if kind == "C":
        compact(p, pre, x, no, tr, w, sel)
    elif kind == "G":
        large(p, pre, x, no, tr, w, sel)
    elif w == 90:
        wide90(p, pre, x, no, tr, w, sel)
    else:   # the approved Wide strip itself
        name, fam, _, _, ins, tog, pan, db, m, sends, _ = tr
        M.ROUTES[no - 1] = ([(s, (60 + v) / 66) for s, v in sends], "Máster")
        meter = tuple(1 - (-6 - v) / 34 for v in m) if m else None
        row = (name, fam, [(KIND[u], 1) for u in ins], "selected" if sel else "rest", tog, pan, "rest", pos(db))
        M.strip_wide51(p, pre, x, 0, no - 1, row, H, meter=meter)
        if sel:
            outline(p, pre, x, w)
        if tog.get("arm"):
            record_dot(p, f"{pre} / Armed", x + w - 8, 12, 3.2)


def master(p, step):
    if step[0] == "C":
        COMPACT_TOP[:] = [128, 203] if step[1] == 32 else [56, 134]
        master_compact(p, "Master")
    elif step[0] == "G":
        master_large(p, "Master")
    else:
        M.master51(p, "Master", 0, 0, H)
        for t in p.texts:
            t["chars"] = {"−3,1": "−4,6"}.get(t["chars"], t["chars"])


def empty_place(p, pre, x, no):
    p.rect(f"{pre} / Body", x, 0, EMPTY, H, "mixer.strip")
    p.rect(f"{pre} / Gap", x + EMPTY - 1, 0, 1, H, "panel.divider")
    p.text(f"{pre} / Number", str(no), "label", "text.placeholder", x, 0, EMPTY - 1, 18, "center")


def add_column(p, x, folded):
    """«+N» (the folded empty strips, a click shows them) over the add key: one column."""
    top = 0
    if folded:
        p.text("Fold / N", f"+{folded}", "control", "text.secondary", x, 0, 40, 20, "center")
        top = 26
    p.rect("Add / Key", x + 6, top, 28, 28, None, 4, stroke="lines.control_edge", sw=1)
    p.text("Add / Plus", "+", "control", "text.secondary", x + 6, top, 28, 28, "center")


def cable(p, name, x0, x1, depth, ink, sw, y=JACK):
    p.path(name, lambda X, Y: f"M {X(x0):.1f} {Y(y):.1f} C {X(x0):.1f} {Y(y + depth):.1f} {X(x0 + (x1 - x0) * 0.12):.1f} {Y(y + depth):.1f} {X((x0 + x1) / 2):.1f} {Y(y + depth):.1f} "
           f"S {X(x1):.1f} {Y(y + depth):.1f} {X(x1):.1f} {Y(y):.1f}", ink, sw)
    for k, x in enumerate((x0, x1)):
        p.disc(f"{name} / End {k}", x, y, 3.2, "mixer.strip")
        p.ring(f"{name} / End {k} ring", x, y, 3.2, ink, 1.4)


def y0(y):
    """How deep the first cable hangs from sockets at `y`, over the strips' foot."""
    return H - y - 18


def jack_x(x, step):
    kind, w, _ = step
    if kind == "G":
        return x + (66 if w > 140 else 58) / 2 + 1
    return x + (w - 1) / 2


def draw_desk(n, step, width, dock_right=True, cables=True):
    """The master, the strips, «+N» and the add key, and the right dock at the desk's right edge."""
    tracks = song(n)
    sel = chosen(n)
    p = Pic("Desk", width, H)
    kind, w, mw = step
    master(p, step)
    first_dock = 14 if n < 13 else (30 if n < 29 else n + 2)
    dock_w = 2 * w + EMPTY
    x = mw
    room = width - mw - dock_w - ADD
    shown, hidden = n, 0
    if n * w > room:
        pill = 40
        shown = int((width - mw - dock_w - 10 - pill) // w)
        hidden = n - shown
    xs = []
    for i in range(shown):
        strip(p, x, i + 1, tracks[i], step, i == sel)
        xs.append(x)
        x += w
    end = x
    if hidden:   # the overflow's pill in its own slot (round 39), the add key past the last strip
        p.rect("Overflow / Pill", x + 3, H / 2 - 13, 36, 26, "mixer.strip", 13)
        p.text("Overflow / N", f"{hidden} ›", "control", "text.primary", x + 3, H / 2 - 13, 36, 26, "center")
        f = shown / n
        p.rect("Scroll / Thumb", mw, H + 1, round((x - mw) * f), 3, "text.placeholder", 1.5)
    else:
        add_column(p, x, first_dock - 1 - n)
        end = x + ADD
    dx = width - dock_w if dock_right else end + 8
    for k, tr in enumerate(DOCK):
        strip(p, dx + k * w, first_dock + k, tr, step, False)
    empty_place(p, "Dock empty", dx + 2 * w, first_dock + 2)
    if cables:
        s = jack_x(xs[sel], step)
        mx = {"C": 27, "W": 46.5, "G": 40}[kind]
        off = 7 if (kind, w) == ("C", 32) else 9
        y = H - 32 if kind == "W" else JACK
        cable(p, "Cable out", mx - (11 if kind == "C" else 0 if kind == "W" else 9), s + off, y0(y) + 8, "accent.highlight", 1.8, y)
        for k in range(2):
            cable(p, f"Cable send {k}", s - off, jack_x(dx + k * w, step) - off, y0(y) + 7 * k, "hue.space", 1.2, y)
    return dots(p), end, dx


# ------------------------------------------------------------------ the window round it
def chrome(n):
    """The app's own picture with the desk's area cleared and the counts of an n-track song."""
    p = Pic("Window", 1920, 1080)
    crop(p, 0, 0, 1920, 1080, 0, 0)
    panel = px(900, 800)
    p.rect("Desk ground", 0, 536, 1638, 522, panel)
    if n != 9:
        for x, y, w, s, ink in ((90, 25, 126, f"{n} pistas · 10 compases · 0:20", "text.secondary"), (34, 125, 60, f"{n} pistas", "text.secondary")):
            p.rect(f"Count {x}", x, y, w, 14, px(x + 150, y + 2) if y < 100 else px(100, 133))
            p.text(f"Count {x} / Words", s, "label", ink, x + 1, y, w, 14, "left")
    # the vertical bar of the tracks
    if n > 9:
        h = max(28, round(262 * 9 / n))
        p.rect("Track bar cover", 1633, 146 + h, 5, 266 - h, px(1628, 300))
    if n == 4:
        p.rect("Track bar cover", 1633, 146, 5, 266, px(1628, 300))
        p.rect("Armed cover", 1482, 14, 54, 18, px(1478, 14))
        p.text("Armed", "0 armadas", "label", "text.secondary", 1484, 14, 54, 18, "left")
        for k, src in enumerate((0, 3, 4, 6)):
            crop(p, 0, 146 + src * 44, 931, 44, 0, 146 + k * 44)
            if k != src:
                p.rect(f"Lane {k} / Number cover", 5, 146 + k * 44 + 8, 9, 13, px(16, 146 + src * 44 + 8))
                p.text(f"Lane {k} / Number", str(k + 1), "label", "text.secondary", 6, 146 + k * 44 + 7, 10, 14, "left")
        p.rect("Lanes below / Heads", 0, 146 + 4 * 44, 191, 351 - 4 * 44, "surface.panel")
        for r in range(4):
            y = 146 + (4 + r) * 44
            crop(p, 192, 278, 148, 44, 192, y)
            crop(p, 340, 366, 295, 44, 340, y)
            crop(p, 192, 278, 148, 44, 635, y)
            crop(p, 192, 278, 148, 44, 783, y)
    # the inspector's channel sections folded, so they do not contradict the strip's own inserts
    p.rect("Inspector cover", 1641, 436, 266, 510, px(1800, 960))
    for k, (word, val) in enumerate((("Inserciones", "2"), ("Ecualizador", ""), ("Envíos", "2"))):
        y = 440 + k * 26
        p.path(f"Inspector / {word} / Chevron", lambda X, Y, y=y: f"M {X(1654)} {Y(y + 6)} L {X(1658)} {Y(y + 10)} L {X(1654)} {Y(y + 14)}", "text.secondary", 1.2)
        p.text(f"Inspector / {word}", word, "control", "text.secondary", 1665, y, 120, 20, "left")
        p.text(f"Inspector / {word} / N", val, "label", "text.secondary", 1860, y, 41, 20, "right")
    crop(p, 1641, 703, 266, 243, 1641, 522)
    return p


def header(p, auto, used):
    """The desk's title row: Auto beside the three widths. Lit is what the user chose; the line
    under a width is the one Auto is using."""
    keys = (["Auto"] if auto else []) + ["Compacto", "Ancho", "Grande"]
    ws = {"Auto": 48, "Compacto": 66, "Ancho": 58, "Grande": 64}
    x0 = 378
    total = sum(ws[k] for k in keys) + 2
    p.rect("Header / Cover", 372, 512, 470, 23, px(1200, 524))
    p.rect("Header / Seg", x0, 514, total, 20, px(550, 532) if LOOK == "paper" else px(550, 515), 4, stroke=px(550, 533), sw=1)
    x = x0 + 1
    for k in keys:
        on = k == ("Auto" if auto else used)
        if on:
            if LOOK == "paper":
                p.rect(f"Header / {k} / On", x, 515, ws[k], 18, "#FFFFFF", 3, stroke=px(379, 524), sw=1)
            else:
                p.rect(f"Header / {k} / On", x, 515, ws[k], 18, px(383, 524), 3)
        p.text(f"Header / {k}", k, "control", "text.primary" if on or (auto and k == used) else "text.secondary", x, 513, ws[k], 21, "center")
        if auto and k == used:
            p.rect(f"Header / {k} / In use", x + ws[k] / 2 - 9, 531, 18, 2, "accent.highlight", 1)
        x += ws[k]
    crop(p, 588, 512, 134, 23, x + 10, 512)
    return x + 154


# ------------------------------------------------------------------ B: the chosen channel beside the strips
CARD_H = 446     # over the sockets, so the sends' cables pass under it


def channel_card(w, tr, no):
    """The chosen channel's chain, left to right as the sound runs: inserts, EQ, sends, out."""
    name, fam, inst, _, ins, _, pan, db, _, sends, eq = tr
    p = Pic("Channel", w, CARD_H)
    p.rect("Channel / Ground", 0, 0, w, CARD_H, "mixer.strip")
    p.rect("Channel / Band", 0, 0, w, 24, "hue." + fam)
    p.text("Channel / Name", f"{no}  {name}", "control", "accent.primary_ink", 10, 0, 200, 24, "left")
    p.text("Channel / Instrument", inst, "label", "accent.primary_ink", w - 130, 0, 120, 24, "right")
    c1, c3 = 204, 172
    c2 = w - c1 - c3 - 4 * 14
    x1, x2, x3 = 14, 14 + c1 + 14, w - 14 - c3
    for x, word in ((x1, "Inserciones"), (x2, "Ecualizador"), (x3, "Envíos")):
        p.text(f"Channel / {word}", word, "section", "text.secondary", x, 34, 120, 18, "left")
    params = {"Aequalis": [("Graves", "+2.0 dB"), ("Medios", "−4.0 dB")], "Comprimo": [("Umbral", "−18.0 dB"), ("Ratio", "3.0 : 1")]}
    for j, u in enumerate(ins):
        y = 58 + j * 84
        p.rect(f"Channel / Insert {j}", x1, y, c1, 76, "surface.tile", 5)
        p.rect(f"Channel / Insert {j} / Family", x1, y, 3, 76, led(desk.FX[KIND[u]]), 1)
        p.text(f"Channel / Insert {j} / Name", u, "control", "text.primary", x1 + 12, y + 4, 90, 20, "left")
        p.disc(f"Channel / Insert {j} / Lamp", x1 + c1 - 13, y + 14, 3.5, "accent.led_on")
        for k, (lab, val) in enumerate(params.get(u, [])):
            p.text(f"Channel / Insert {j} / {lab}", lab, "label", "text.secondary", x1 + 12, y + 28 + k * 20, 60, 18, "left")
            p.text(f"Channel / Insert {j} / {lab} / Value", val, "value", "text.primary", x1 + 80, y + 28 + k * 20, c1 - 92, 18, "right")
    p.text("Channel / Insert add", "+  Añadir un efecto", "label", "text.secondary", x1 + 2, 58 + len(ins) * 84, 160, 20, "left")
    gy, gh = 58, 300
    p.rect("Channel / EQ / Well", x2, gy, c2, gh, "surface.well", 4)
    for f, lab in ((0.2, "100"), (0.5, "1k"), (0.8, "10k")):
        p.rect(f"Channel / EQ / {lab}", x2 + c2 * f, gy + 6, 1, gh - 28, "lines.beat")
        p.text(f"Channel / EQ / {lab} / Hz", lab, "label", "text.secondary", x2 + c2 * f - 20, gy + gh - 19, 40, 16, "center")
    eq_big(p, x2, gy, c2, gh - 20)
    for k, (lab, hz, g, f) in enumerate((("Graves", "100 Hz", "+2.0 dB", "dynamics"), ("Medios", "1.20 kHz", "−4.0 dB", "tone"), ("Agudos", "8.00 kHz", "+2.0 dB", "source"))):
        bx = x2 + k * c2 / 3
        p.rect(f"Channel / Band {k} / Dot", bx, 375, 7, 2, "hue." + f)
        p.text(f"Channel / Band {k} / Name", lab, "label", "text.secondary", bx + 11, 368, 80, 16, "left")
        p.text(f"Channel / Band {k} / Hz", hz, "value", "text.primary", bx, 385, 80, 16, "left")
        p.text(f"Channel / Band {k} / Gain", g, "value", "text.primary", bx, 402, 80, 16, "left")
    for k, (sn, sv) in enumerate(sends):
        y = 58 + k * 44
        p.text(f"Channel / Send {k}", sn, "control", "text.primary", x3, y, 60, 18, "left")
        p.text(f"Channel / Send {k} / Value", fmt_db(sv) + " dB", "value", "text.primary", x3 + 60, y, c3 - 60, 18, "right")
        p.rect(f"Channel / Send {k} / Track", x3, y + 22, c3, 6, "surface.well", 3)
        p.rect(f"Channel / Send {k} / Fill", x3, y + 22, c3 * pos(sv), 6, "accent.highlight", 3)
    p.text("Channel / Send add", "+  Añadir un envío", "label", "text.secondary", x3 + 2, 58 + len(sends) * 44, 160, 20, "left")
    for k, (lab, val) in enumerate((("Nivel", "0.0 dB"), ("Paneo", "20 L"), ("Salida", "Máster"))):
        y = 334 + k * 28
        p.rect(f"Channel / {lab} / Line", x3, y - 3, c3, 1, "panel.divider")
        p.text(f"Channel / {lab}", lab, "label", "text.secondary", x3, y, 60, 22, "left")
        p.text(f"Channel / {lab} / Value", val, "value", "text.primary", x3 + 60, y, c3 - 60, 22, "right")
    p.rect("Channel / Outline", 0, 0, w, CARD_H, None, 0, stroke="accent.highlight", sw=1)
    return dots(p)


def eq_big(p, x, y, w, h):
    import math
    mid = y + h / 2
    p.rect("Channel / EQ / Zero", x + 6, mid, w - 12, 1, "lines.bar")
    pts = []
    for k in range(81):
        f = k / 80
        g = 2.0 / (1 + math.exp((f - 0.24) * 26)) - 4.0 * math.exp(-((f - 0.52) / 0.09) ** 2) + 2.0 / (1 + math.exp(-(f - 0.77) * 26))
        pts.append((x + 6 + f * (w - 12), mid - g * h / 14))
    fill_path(p, "Channel / EQ / Area", lambda X, Y: f"M {X(pts[0][0]):.1f} {Y(mid):.1f} L " + " L ".join(f"{X(a):.1f} {Y(b):.1f}" for a, b in pts) +
              f" L {X(pts[-1][0]):.1f} {Y(mid):.1f} Z", mixc(T("surface.well"), T("accent.highlight"), 0.16))
    p.path("Channel / EQ / Curve", lambda X, Y: "M " + " L ".join(f"{X(a):.1f} {Y(b):.1f}" for a, b in pts), "text.primary", 1.6)
    for k, (f, fam) in enumerate(((0.2, "dynamics"), (0.52, "tone"), (0.82, "source"))):
        a, b = pts[int(f * 80)]
        p.disc(f"Channel / EQ / Point {k}", a, b, 5, "hue." + fam)


# ------------------------------------------------------------------ C: the piano roll in the space left
def roll(w, h):
    """The approved piano roll (roll51's own parts) on the chosen clip, Acordes, at the pane's size."""
    import roll51 as R
    R.FAM, R.LOW, R.HIGH, R.LANE = "output", 50, 70, 126
    R.ROWH = 16
    top = R.TB + R.RULER
    R.BARS = (7, 10)
    R.BW = (w - R.KB) / 4
    seq = [(60, 64, 67), (57, 60, 64), (53, 57, 60), (55, 59, 62)]
    R.LEAD = [(7 + b, s * 8, 7.6, m, 0.62 + 0.07 * ((b + s + k) % 4)) for b in range(4) for s in (0, 1) for k, m in enumerate(seq[(b * 2 + s) % 4])]
    p = Pic("Roll", w, h)
    p.rect("Roll / Ground", 0, 0, w, h, "surface.ink")
    rows_h = (R.HIGH - R.LOW + 1) * R.ROWH
    R.ruler(p, R.KB, R.TB, w)
    p.rect("Roll / Corner", 0, R.TB, R.KB, R.RULER, "surface.panel")
    R.grid(p, R.KB, top, w, top + rows_h, "A")
    R.keyboard(p, 0, top, "A")
    p.els = [e for e in p.els if 'id="Keys / Played"' not in e]
    p.texts = [t for t in p.texts if t["name"] != "Keys / Played / Name"]
    for k, (b, s, l, m, vel) in enumerate(R.LEAD):
        R.note(p, f"Note {k}", R.x_of(b, s, R.KB) + 1, R.ry(m, top), l * R.BW / 16, m, vel, "A")
    R.velocity_lane(p, R.KB, top + rows_h, w)
    # the toolbar with what fits: the clip, the tools, the grid
    p.rect("Roll / Bar", 0, 0, w, R.TB, "surface.toolbar")
    p.rect("Roll / Bar / Line", 0, R.TB - 1, w, 1, "panel.divider")
    p.rect("Roll / Clip / Well", 10, 6, 128, 20, "control.well.hover", 3)
    p.rect("Roll / Clip / Swatch", 16, 11, 3, 10, "hue.output", 1)
    p.text("Roll / Clip / Name", "Acordes", "control", "text.primary", 24, 6, 90, 20, "left")
    p.text("Roll / Clip / Chevron", "▾", "label", "text.secondary", 122, 6, 12, 20, "center")
    from icons51 import app_icon
    for k, it in enumerate(["draw", "select", "slice", "erase", "muteTool", "zoom"]):
        if k == 0:
            p.rect("Roll / Tool on", 152, 4, 28, 24, "toolbar.key_on", 4)
        app_icon(p, it, 24, 154 + k * 30, 4, "accent.highlight" if k == 0 else "text.secondary")
    p.text("Roll / Grid / Label", "Rejilla", "label", "text.secondary", 346, 0, 40, R.TB, "left")
    p.text("Roll / Grid / Value", "1/16 ▾", "control", "text.primary", 384, 0, 50, R.TB, "left")
    if w > 700:
        p.text("Roll / Key / Label", "Tono", "label", "text.secondary", 446, 0, 30, R.TB, "left")
        p.text("Roll / Key / Value", "Do mayor ▾", "control", "text.primary", 474, 0, 80, R.TB, "left")
    p.text("Roll / Count", "24 notas", "label", "text.secondary", w - 90, 0, 80, R.TB, "right")
    return dots(p)


def board(alt, n):
    X, Y = 8, 540
    parts = []
    if alt == "A":
        step = pick(n)
        used = {"C": "Compacto", "W": "Ancho", "G": "Grande"}[step[0]]

        def win():
            p = chrome(n)
            header(p, True, used)
            return p
        parts = [("Window", win, 0, 0), ("Desk", lambda: draw_desk(n, step, D_OPEN)[0], X, Y)]
    elif alt == "B":
        step = LADDER[-1]
        dock_w = 2 * 32 + EMPTY
        room = D_OPEN - 58 - n * 32 - ADD - dock_w - 24
        card = min(960, room) if room >= 560 else 0

        def win():
            p = chrome(n)
            hx = header(p, False, "Compacto")
            p.rect("Header / Channel", hx, 514, 62, 20, "toolbar.key_on" if card else px(1200, 524), 4)
            p.text("Header / Channel / Word", "Canal", "control", "text.primary" if card else "text.disabled", hx, 513, 62, 21, "center")
            return p
        parts = [("Window", win, 0, 0), ("Desk", lambda: draw_desk(n, step, D_OPEN)[0], X, Y)]
        if card:
            parts.append(("Channel", lambda: channel_card(card, song(n)[chosen(n)], chosen(n) + 1), X + D_OPEN - dock_w - 12 - card, Y))
    else:
        step = LADDER[-1]
        dock_w = 2 * 32 + EMPTY
        whole = 58 + n * 32 + ADD + 8 + dock_w
        width = min(whole, 980)
        rx = X + width + 9

        def win():
            p = chrome(n)
            p.rect("Tabs cover", 108, 511, 1530, 24, px(1200, 524))
            p.rect("Tab line cover", 0, 534, 372, 2, px(1200, 524))
            p.text("Desk menu / Width", "Compacto ▾", "control", "text.secondary", X + width - 104, 513, 70, 21, "right")
            p.text("Desk menu / More", "•••", "control", "text.secondary", X + width - 26, 513, 24, 21, "center")
            p.rect("Split", rx - 5, 511, 3, 547, "panel.divider")
            crop(p, 112, 512, 212, 23, rx + 6, 512)
            p.rect("Roll tab / Line", rx + 2, 511, 100, 2, "accent.highlight")
            return p
        parts = [("Window", win, 0, 0), ("Desk", lambda: draw_desk(n, step, width, dock_right=True)[0], X, Y),
                 ("Roll", lambda: roll(1636 - rx, 516), rx, 538)]
    return parts


for _alt in "ABC":
    for _n in (4, 9, 12, 18, 24, 60):
        BOARDS[f"F{_alt}{_n}"] = (f"Mixer space {_alt} · {_n} tracks", 0, 0, 1920, 1080, (lambda a=_alt, k=_n: board(a, k)))


# ------------------------------------------------------------------ the six widths, and when they change
def line(p, name, chars, x, y, w, role="label", ink="text.secondary", align="left"):
    p.text(name, chars, role, ink, x, y, w, 18, align)


def widths_head():
    p = Pic("Head", 1880, 60)
    line(p, "Title", "Mezclador acoplado · A «Ancho automático» · los seis anchos", 0, 0, 900, "title", "text.primary")
    line(p, "Sub", "Dos pistas de la misma canción en cada ancho, a tamaño real; los recuentos, con el inspector abierto. Auto usa el mayor en el que caben todas las tiras. "
         "Compacto, Ancho y Grande, pulsados, lo dejan fijo.", 0, 22, 1400)
    return p


def widths_strips():
    p = Pic("Widths", 1240, H + 50)
    x = 0
    for (kind, w, _), low in zip(LADDER, (1, 7, 10, 15, 22, 31)):
        q = Pic("part", 2 * w, H)
        for k, i in enumerate((4, 7)):
            strip(q, k * w, i + 1, SONG[i], (kind, w, 0), k == 0)
        p.els.append(f'<g transform="translate({x},46)">{"".join(q.els)}</g>')
        p.defs += q.defs
        for t in dots(q).texts:
            t["x"] += x
            t["y"] += 46
            p.texts.append(t)
        word = {"C": "Compacto", "W": "Ancho", "G": "Grande"}[kind]
        hi = most((kind, w, dict((a[1], a[2]) for a in LADDER)[w]), D_OPEN)
        line(p, f"{w} / Name", f"{word} · {w}", x, 0, 140, "control", "text.primary")
        line(p, f"{w} / Range", f"{low}–{hi} pistas", x, 18, 140)
        x += 2 * w + 34
    return p


def widths_table():
    p = Pic("Table", 620, 620)
    line(p, "T", "Hasta cuántas pistas usa cada ancho", 0, 0, 500, "section", "text.primary")
    line(p, "T sub", "Con dos retornos y un hueco a la derecha, ventana de 1920", 0, 18, 500)
    cols = (("Inspector abierto", D_OPEN), ("Inspector cerrado", D_OPEN + 284), ("Inspector y navegador", D_OPEN - 300))
    for k, (word, _) in enumerate(cols):
        line(p, f"H{k}", word, 130 + k * 130, 44, 120, align="right")
    for r, s in enumerate(LADDER):
        y = 66 + r * 22
        p.rect(f"R{r} / Line", 0, y - 2, 510, 1, "panel.divider")
        line(p, f"R{r}", {"C": "Compacto", "W": "Ancho", "G": "Grande"}[s[0]] + f" · {s[1]}", 0, y, 120, "control", "text.primary")
        for k, (_, d) in enumerate(cols):
            line(p, f"R{r}.{k}", str(most(s, d)), 130 + k * 130, y, 120, "value", "text.primary", "right")
    y = 222
    blocks = [("Puede cambiar", ["al abrir la canción o el mezclador", "al añadir, quitar, plegar o desplegar pistas",
                                 "al abrir o cerrar el inspector o el navegador", "al soltar el borde de la ventana o del panel (no mientras se arrastra)"]),
              ("No cambia", ["con el puntero sobre el mezclador: espera a que salga", "al elegir otra pista, al reproducir o al grabar",
                             "al cambiar la altura del panel: el ancho sigue igual", "mientras se escribe un nombre o un valor"]),
              ("Si no caben ni a 32", ["el mezclador se desplaza; el máster y los retornos quedan fijos"]),
              ("Si eliges un ancho", ["Compacto 32, Ancho 62 o Grande 124 quedan fijos en esa distribución", "de ventana hasta que vuelvas a pulsar Auto"])]
    for head, rows in blocks:
        line(p, head, head, 0, y, 400, "section", "text.primary")
        for r in rows:
            y += 18
            line(p, r, r, 0, y, 600)
        y += 30
    return p


BOARDS["FW"] = ("Mixer space A · the six widths", 0, 0, 1920, 680,
                lambda: [("Head", widths_head, 20, 16), ("Widths", widths_strips, 20, 84), ("Table", widths_table, 1310, 84)])


# ------------------------------------------------------------------ the overview
def sheet(look="calm"):
    """The desk's part of every board: the three alternatives side by side, a row for each song."""
    from PIL import Image, ImageDraw, ImageFont
    fonts = os.path.join(HERE, "../../../crates/cantus-ui/assets/fonts/BarlowSemiCondensed-%s.ttf")
    f = lambda w, s: ImageFont.truetype(fonts % w, s)
    box = (0, 511, 1640, 1058)
    ink, ink2 = T("text.primary"), T("text.secondary")
    left, cw, gap = 110, 750, 24
    ch = round(cw * 547 / 1640)
    top = 40 + 40 + ch + 40
    im = Image.new("RGB", (left + 3 * (cw + gap), top + 66 + 4 * (ch + gap)), T("surface.ink"))
    d = ImageDraw.Draw(im)
    shot = lambda path, x, y: im.paste(Image.open(path).convert("RGB").crop(box).resize((cw, ch), Image.LANCZOS), (x, y))
    d.text((left, 22), "Mezclador acoplado: qué hacer con el ancho libre", font=f("SemiBold", 26), fill=ink)
    d.text((24, 80), "Hoy", font=f("SemiBold", 20), fill=ink)
    d.text((24, 106), "9 pistas", font=f("Regular", 17), fill=ink2)
    shot(SHOTS % look, left, 80)
    x = left + cw + gap
    for k, t in enumerate(("Hoy las tiras miden siempre 32 puntos: con 9 pistas queda vacío el 75 % del ancho.",
                           "Abajo, la misma canción en las tres propuestas, con 4, 9, 24 y 60 pistas.",
                           "Las canciones llevan aquí inserciones y dos retornos (Sala y Eco) para ver dónde quedan.")):
        d.text((x, 80 + k * 28), t, font=f("Regular", 19), fill=ink2)
    alts = (("A", "Ancho automático", "Las tiras crecen por pasos y enseñan lo que llevan"),
            ("B", "El canal al lado", "Tiras compactas y la cadena de la pista elegida"),
            ("C", "El mezclador ocupa lo justo", "El espacio libre pasa al piano roll"))
    for c, (alt, name, words) in enumerate(alts):
        x = left + c * (cw + gap)
        d.text((x, top), f"{alt} · {name}", font=f("SemiBold", 22), fill=ink)
        if alt == "A":
            d.text((x + d.textlength(f"{alt} · {name}", font=f("SemiBold", 22)) + 16, top + 3), "Recomendada", font=f("SemiBold", 18), fill=T("accent.highlight"))
        d.text((x, top + 30), words, font=f("Regular", 18), fill=ink2)
        for r, n in enumerate((4, 9, 24, 60)):
            y = top + 66 + r * (ch + gap)
            shot(os.path.join(HERE, "out", f"F{alt}{n}-{look}.png"), x, y)
            if c == 0:
                d.text((24, y), str(n), font=f("SemiBold", 26), fill=ink)
                d.text((24, y + 30), "pistas", font=f("Regular", 17), fill=ink2)
    im.save(os.path.join(HERE, "out", f"sheet-{look}.png"))


def table():
    for word, d in (("inspector open (the picture)", D_OPEN), ("inspector closed", D_OPEN + 284), ("browser and inspector open", D_OPEN - 300)):
        for label, r, e in (("two returns and one empty place", 2, 1), ("no returns yet, three empty places", 0, 3)):
            print(word, d, label, " ".join(f"{s[1]}:{most(s, d, r, e)}" for s in LADDER))
    for n in (1, 2, 3, 4, 5, 6, 7, 9, 10, 14, 15, 21, 22, 24, 30, 31, 44, 60):
        s = pick(n)
        used = min(needs(s, n), D_OPEN)
        print(n, s[:2], used, f"free {100 * (1 - used / D_OPEN):.0f} %")


if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "table":
    table()
if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "sheet":
    sheet()
