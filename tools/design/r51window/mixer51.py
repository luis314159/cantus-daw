"""Round 51, the main window, screen 1: the mixer.

Starts from round 48's approved board 4 (desk.py, the same tokens and components) and changes
only what the audit of 2026-12-21 found against FL at the same scale:

  1. the meter: two 3-pt bars become one readable stereo meter (2 × 4.5 pt), a peak hold,
     a clip lamp, and the same dB law as the fader so the two read against one scale;
  2. the fader: a recessed slot instead of a light line, a quiet scale (ticks only, 0 dB the
     one longer mark, numbers only under the hand), the cap unchanged (Studio — línea);
  3. the knob's plate takes its strip's own colour, darkened, instead of the navy plate;
  4. under the fader: the level in a well, the peak beside the meter, sends and the route at
     11 pt and up, on one grid.

Everything the owner approved in round 48 stays: the calm knob Ø28, M/S unboxed, inserts as
LEDs and names, the EQ line, the tint 10 %, the selected strip lifted with a blue outline.

python preview / pv.sh: `bash pv.sh mixer51 W1A calm night paper`.
"""
import math

import desk
import svgkit
from desk import (BOARDS, TRACKS, FX, calm_knob, eq_line, glyph_key, led, notes_pic, record_dot, strip_empty, title)
from svgkit import Pic

# ------------------------------------------------------------------ colour helpers


def hexrgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def rgbhex(c):
    return "#%02X%02X%02X" % tuple(max(0, min(255, round(v))) for v in c)


def mixc(a, b, t):
    ca, cb = hexrgb(a), hexrgb(b)
    return rgbhex(tuple(ca[i] + (cb[i] - ca[i]) * t for i in range(3)))


def T(name):
    return svgkit.tok(name)[0]


def plate_of(body_token, dark=True):
    """The knob's plate in its strip's own colour: the body pulled toward the socket (dark looks)
    or toward the plate's light (Paper), so the plate still reads as a recess but never as navy
    on amber."""
    body = T(body_token)
    paper = sum(hexrgb(body)) > 3 * 150
    return mixc(body, "#0B0F16", 0.40) if not paper else mixc(body, "#000000", 0.07)


def slot_of(body_token):
    """The fader's slot: cut into the strip's own colour, darker than it in every look."""
    body = T(body_token)
    paper = sum(hexrgb(body)) > 3 * 150
    return mixc(body, "#0B0F16", 0.72) if not paper else mixc(body, "#000000", 0.28)


# ------------------------------------------------------------------ one dB law for fader and meter
# (dB, position 0..1 of the travel). The fader's law is the app's; the meter uses it too so a
# signal at the fader's level lines up with the cap.
LAW = [(6, 1.0), (0, 0.80), (-6, 0.645), (-12, 0.505), (-24, 0.32), (-48, 0.115), (-90, 0.0)]


def pos(db):
    if db >= LAW[0][0]:
        return 1.0
    for (d0, p0), (d1, p1) in zip(LAW, LAW[1:]):
        if d1 <= db <= d0:
            return p1 + (p0 - p1) * (db - d1) / (d0 - d1)
    return 0.0


def db_of(level):
    """The board's levels (0..1 of the old travel) read as dB on the new law."""
    for (d0, p0), (d1, p1) in zip(LAW, LAW[1:]):
        if p1 <= level <= p0:
            return d1 + (d0 - d1) * (level - p1) / (p0 - p1)
    return -90.0


def fmt_db(db):
    if db <= -89:
        return "−∞"
    s = f"{db:+.1f}" if db > 0.04 else f"{db:.1f}"
    return s.replace("-", "−").replace(".", ",")


TICKS = [6, 0, -6, -12, -24, -48]


def meter_bars(p, pre, x, y, w, h, levels, peaks, clip=False):
    """One stereo meter: a recessed well, two bars, a peak hold each, a clip lamp on top."""
    p.rect(f"{pre} / Well", x - 1, y - 1, 2 * w + 3, h + 2, "meters.well", 1.5)
    for i, (lv, pk) in enumerate(zip(levels, peaks)):
        bx = x + i * (w + 1)
        top = pos(lv)
        for lo, hi, t, nm in ((0, pos(-6), "meters.low", "Low"), (pos(-6), pos(0), "meters.mid", "Mid"),
                              (pos(0), 1.0, "meters.high", "High")):
            t_ = min(top, hi)
            if t_ > lo:
                p.rect(f"{pre} / {i+1} / {nm}", bx, y + h * (1 - t_), w, h * (t_ - lo), t, 0)
        if pk > -89:
            py = y + h * (1 - pos(pk))
            p.rect(f"{pre} / {i+1} / Peak", bx, py - 0.5, w, 1.5, "text.secondary")
    p.rect(f"{pre} / Clip", x - 1, y - 7, 2 * w + 3, 4, "meters.clip" if clip else "meters.well", 1)


def fader_slot(p, pre, gx, y, h, fam, db, selected, compact=False, scale_numbers=False, ink="text.placeholder", cap_w=None, numbers_at=None, slot="desk.socket"):
    """A recessed slot (socket with its lip), a quiet scale of ticks to the left, the cap."""
    p.rect(f"{pre} / Slot", gx - 2, y - 2, 4, h + 4, slot, 2)
    p.rect(f"{pre} / Slot lip", gx - 2, y + h + 2, 4, 1, "desk.socket_lip", 0.5)
    tw = 3 if compact else 4
    for d in TICKS:
        ty = y + h * (1 - pos(d))
        long_ = d == 0
        x1 = gx - 5
        x0 = x1 - (tw + (3 if long_ else 0))
        p.rect(f"{pre} / Tick {d}", x0, ty - 0.5, x1 - x0, 1 if not long_ else 1.4, "fader.tick" if not long_ else "text.secondary")
        if scale_numbers and not compact:
            word = "+6" if d == 6 else str(d).replace("-", "−")
            if numbers_at is not None:
                p.text(f"{pre} / Tick {d} / dB", word, "label", ink, numbers_at, ty - 7, 16, 14, "center")
            else:
                p.text(f"{pre} / Tick {d} / dB", word, "label", ink, x0 - 22, ty - 7, 20, 14, "right")
    cy = y + h * (1 - pos(db))
    cw = cap_w or (24 if not compact else 18)
    p.rect(f"{pre} / Cap", gx - cw / 2, cy - 7, cw, 14, "fader.cap_body_mid", 2, stroke="fader.cap_body_foot", sw=1)
    p.rect(f"{pre} / Cap top", gx - cw / 2 + 1, cy - 6, cw - 2, 3, "fader.cap_body_top", 1)
    if selected:
        p.rect(f"{pre} / Cap insert", gx - cw / 2 + 3, cy - 3, cw - 6, 6, "hue." + fam, 1)
    else:
        p.rect(f"{pre} / Cap line", gx - cw / 2 + 2, cy - 1, cw - 4, 2, "hue." + fam)
    return cy


def well_value(p, pre, x, y, w, h, text, ink="text.primary", align="center", ground="desk.socket"):
    p.rect(f"{pre} / Well", x, y, w, h, ground, 3)
    p.text(f"{pre} / Value", text, "value", ink, x + 2, y, w - 4, h, align)


# ------------------------------------------------------------------ the wide strip, round 51
# per track: (sends [(name, value)], route); index as TRACKS
ROUTES = {0: ([], "Batería"), 1: ([], "Batería"), 2: ([], "Batería"), 3: ([], "Batería"), 4: ([], "Máster"),
          5: ([("Sala", 0.3)], "Máster"), 6: ([("Sala", 0.45), ("Eco", 0.25)], "Máster"), 7: ([("Sala", 0.5), ("Eco", 0.4)], "Máster"),
          8: ([("Sala", 0.35), ("Eco", 0.5)], "Máster"), 9: ([("Sala", 0.4)], "Máster"), 10: ([("Sala", 0.38), ("Eco", 0.2)], "Máster"),
          11: ([("Sala", 0.55)], "Máster"), 13: ([], "Máster"), 14: ([], "Máster"), 15: ([], "Máster")}
UNDER = 128  # the zone under the fader: level, sends, route, jacks


def strip_body(p, pre, x, y, w, H, fam, st, tint):
    body = f"desk.strip.{fam}.{tint}" if tint else ("mixer.strip_selected" if st == "selected" else "mixer.strip")
    sel = st == "selected"
    tok_ = body + ("_sel" if sel and tint else "")
    p.rect(f"{pre} / Body", x, y, w, H, tok_)
    p.rect(f"{pre} / Gap", x + w - 1, y, 1, H, "panel.divider")
    return tok_


def strip_wide51(p, pre, x, y, i, row, H, tint="t10", meter=None, scale_numbers=False, plate_own=True, console=False):
    name, fam, ins, st, tog, pan, kst, level = row[:8]
    w = 62
    sel = st == "selected"
    sec = "desk.strip.ink_sel" if sel else ("desk.strip.ink_t18" if tint == "t18" else "text.secondary")
    body = strip_body(p, pre, x, y, w, H, fam, st, tint)
    # head: the band, number and name at 11 pt and up
    p.rect(f"{pre} / Band", x, y, w - 1, 24, "hue." + fam)
    nx = 15 if i < 9 else 20
    p.text(f"{pre} / Number", str(i + 1), "label", "accent.primary_ink", x + 3, y, nx - 2, 24, "left")
    p.text(f"{pre} / Name", name, "control", "accent.primary_ink", x + nx, y, w - nx - 4, 24, "left")
    if st == "armed":
        record_dot(p, f"{pre} / Armed", x + w - 8, y + 12, 3.2)
    if st == "routed":
        p.rect(f"{pre} / Routed", x + 4, y + 25, w - 9, 2, "accent.brand", 1)
    sy = y + 30
    for j, (fx, on) in enumerate(ins):
        ry = sy + j * 14
        if on:
            p.rect(f"{pre} / Slot {j+1} / LED", x + 6, ry + 5, 4, 4, led(FX[fx]), 1)
        else:
            p.rect(f"{pre} / Slot {j+1} / LED", x + 6.5, ry + 5.5, 3, 3, None, 1, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Slot {j+1} / Name", fx, "label", sec if on else "text.placeholder", x + 14, ry, w - 18, 14, "left")
    p.text(f"{pre} / Slot add", "+", "label", "text.placeholder", x + 4, sy + len(ins) * 14, 12, 14, "center")
    eq_line(p, f"{pre} / EQ", x + 6, x + w - 7, y + 106, sec if sel else "text.placeholder")
    cx = x + (w - 1) / 2
    for k, word in enumerate(("∅", "⇄")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, y + 120, 20, 18, word, tog.get(word, "rest"), sec)
    ptop, br, gap = y + 142, 14, 4.5
    ph = 2 * (br + gap) + 10
    plate = plate_of(body) if plate_own else "desk.plate"
    p.rect(f"{pre} / Plate", x + 5, ptop, w - 11, ph, plate, 10)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, pan, 0.5, kst, gap)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, ptop + ph + 4, 20, 18, word, tog.get(word, "rest"), sec)
    # the fader and the meter on one scale
    fy = y + 232
    fh = H - 232 - UNDER - 6
    db = db_of(level)
    if console:  # B: fader | printed scale | wide meter, as a console strip reads
        gx = x + 14
        fader_slot(p, f"{pre} / Fader", gx, fy, fh, fam, db, sel, scale_numbers=True, ink="text.placeholder", cap_w=20, numbers_at=x + 23, slot=slot_of(body))
    else:
        gx = x + 24
        fader_slot(p, f"{pre} / Fader", gx, fy, fh, fam, db, sel, scale_numbers=scale_numbers, ink=sec, slot=slot_of(body))
    lv = meter or (0.0, 0.0)
    levels = [-6.0 - (1.0 - v) * 34.0 if v > 0 else -90 for v in lv]
    peaks = [d + 4.5 if d > -89 else -90 for d in levels]
    if console:
        meter_bars(p, f"{pre} / Meter", x + 41, fy, 8, fh, levels, peaks)
    else:
        meter_bars(p, f"{pre} / Meter", x + 38, fy, 5.5, fh, levels, peaks)
    # under the fader: level in a well, the peak, sends, the route, the jacks
    uy = y + H - UNDER
    well_value(p, f"{pre} / Level", cx - 20, uy, 40, 18, fmt_db(db), "text.primary", ground=plate_of(body))
    sends, route = ROUTES.get(i, ([], "Máster"))
    for k, (sn, sv) in enumerate(sends[:2]):
        ry = uy + 24 + k * 18
        p.text(f"{pre} / Send {k+1} / Name", sn, "label", sec, x + 5, ry, 34, 16, "left")
        desk.mini_knob(p, f"{pre} / Send {k+1} / Knob", x + w - 13, ry + 8, sv, 0.0, "rest", br=6.5, on="strip")
    p.text(f"{pre} / Route", "→ " + route, "label", sec, x + 2, uy + 64, w - 5, 16, "center")
    for k in range(2):
        p.disc(f"{pre} / Jack {k+1}", cx - 9 + k * 18, uy + 96, 2.2, "text.placeholder")
    if sel:
        p.rect(f"{pre} / Outline", x, y, w - 1, H, None, 0, stroke="accent.highlight", sw=1)


def master51(p, pre, x, y, H, w=93):
    """The master: 1.5 × a strip, the readout-gold band, the same slot and scale, a wide meter
    (2 × 7 pt) with the loudness under it."""
    p.rect(f"{pre} / Body", x, y, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", x, y, w, 24, "text.readout")
    p.text(f"{pre} / Name", "Máster", "control", "accent.primary_ink", x + 6, y, w - 12, 24, "left")
    sy = y + 30
    for j, fx in enumerate(("EQ", "Comp", "Limit")):
        fam = {"EQ": "tone", "Comp": "dynamics", "Limit": "output"}[fx]
        p.rect(f"{pre} / Slot {j+1} / LED", x + 6, sy + j * 14 + 5, 4, 4, "hue." + fam, 1)
        p.text(f"{pre} / Slot {j+1} / Name", fx, "label", "text.secondary", x + 14, sy + j * 14, w - 18, 14, "left")
    eq_line(p, f"{pre} / EQ", x + 6, x + w - 7, y + 106)
    cx = x + w / 2
    ptop, br, gap = y + 142, 14, 4.5
    ph = 2 * (br + gap) + 10
    p.rect(f"{pre} / Plate", x + 16, ptop, w - 32, ph, plate_of("mixer.strip"), 10)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, 0.5, 0.5, "rest", gap)
    fy = y + 232
    fh = H - 232 - UNDER - 6
    gx = x + 30
    fader_slot(p, f"{pre} / Fader", gx, fy, fh, "dynamics", 0.0, False, scale_numbers=True, ink="text.secondary", slot=slot_of("mixer.strip"))
    p.rect(f"{pre} / Fader / Cap line gold", gx - 10, fy + fh * (1 - pos(0.0)) - 1, 20, 2, "text.readout")
    meter_bars(p, f"{pre} / Meter", x + 52, fy, 7, fh, [-10.2, -10.9], [-3.1, -3.6])
    uy = y + H - UNDER
    well_value(p, f"{pre} / Level", x + 6, uy, 40, 18, "0,0", ground=plate_of("mixer.strip"))
    p.text(f"{pre} / Peak", "−3,1", "label", "text.secondary", x + 48, uy, 40, 18, "center")
    p.text(f"{pre} / LUFS value", "−9,8", "value", "text.readout", x + 6, uy + 26, w - 12, 18, "center")
    p.text(f"{pre} / LUFS unit", "LUFS a corto plazo", "label", "text.secondary", x + 2, uy + 44, w - 4, 16, "center")
    p.text(f"{pre} / Route", "→ Sal. 1–2", "label", "text.secondary", x + 2, uy + 64, w - 4, 16, "center")
    p.disc(f"{pre} / Jack", cx, uy + 96, 2.2, "text.placeholder")
    p.rect(f"{pre} / Gap", x + w, y, 6, H, "surface.panel")


W1_STRIP_Y, W1_H = 100, 952


def w1_header(name, wd):
    p = Pic(name, wd, 30)
    p.rect(f"{name} / Ground", 0, 0, wd, 30, "surface.toolbar", 0)
    p.text(f"{name} / Panel", "Mezclador", "section", "text.primary", 10, 0, 90, 30, "left")
    for k, (lab, val) in enumerate((("Vista", "Ancha"), ("Color de pista", "10 %"), ("Escala", "Marcas · números en el máster"))):
        x0 = 120 + k * 230
        p.text(f"{name} / Setting {k+1} / Label", lab, "label", "text.secondary", x0, 7, 90, 16, "left")
        p.text(f"{name} / Setting {k+1} / Value", val, "value", "text.primary", x0 + 92, 7, 180, 16, "left")
    return p


def w1_strips(name, first, last, scale_hover=None, plate_own=True, console=False):
    n = last - first + 1
    p = Pic(name, n * 62, W1_H)
    for k, i in enumerate(range(first - 1, last)):
        row = TRACKS[i]
        pre = f"{name} / {i+1}"
        if row is None:
            strip_empty(p, pre, k * 62, 0, i, 62, W1_H, hover=False)
        else:
            strip_wide51(p, pre, k * 62, 0, i, row, W1_H, meter=row[8], scale_numbers=False, plate_own=plate_own, console=console)
    return p


def w1_master(name):
    p = Pic(name, 99, W1_H)
    master51(p, name, 0, 0, W1_H)
    return p


def boardW1A():
    X0 = 20
    sx = X0 + 8 + 99
    parts = [
        ("Title", lambda: title("Title", 1880, "Ventana principal · 1 · Mezclador — A «Calma que se lee» (desde el tablero 4 aprobado)",
                                "Igual que la ronda 48 salvo: un medidor estéreo legible con pico y luz de saturación en la misma ley que el fader; "
                                "ranura hundida con escala discreta (0 dB la marca larga); la placa del mando toma el color de su tira; "
                                "nivel, pico, envíos y ruta a 11 pt sobre una sola rejilla."), X0, 10),
        ("Header", lambda: w1_header("Header", 1350), X0, 62),
        ("Master", lambda: w1_master("Master"), X0 + 8, W1_STRIP_Y),
    ]
    for a in range(1, 21, 4):
        parts.append((f"Strips {a}-{a+3}", (lambda a=a: w1_strips(f"Strips {a}-{a+3}", a, a + 3, scale_hover=6)), sx + (a - 1) * 62, W1_STRIP_Y))
    parts.append(("Notes", lambda: notes_pic("Notes", 500, NOTES_A), 1400, 100))
    return parts


NOTES_A = [
    "Qué cambia, medido contra FL a la misma escala (2026-12-21):",
    "· Medidor: 2 × 3 pt (hoy) → 2 × 5,5 pt en un pozo, pico retenido,",
    "  luz de saturación arriba. FL: ~17 pt. Máster 2 × 7 pt.",
    "· Ley: el medidor usa la ley del fader; una señal a −6 dB llega",
    "  a la altura del tapón cuando el fader está en −6.",
    "· Ranura hundida (zócalo + labio) en vez de la línea clara.",
    "· Escala: 6 marcas (+6, 0, −6, −12, −24, −48); 0 dB la larga.",
    "  Los números, una vez, en el máster (a la izquierda de todo).",
    "· Placa del mando del color de su tira (hoy azul marino",
    "  sobre ámbar).",
    "· Bajo el fader: nivel en un pozo, envíos con su mando, ruta,",
    "  conectores. El pico: marca retenida + luz; su número al pasar.",
    "  Todo a 11 pt o más.",
    "",
    "Se queda lo aprobado en la ronda 48: mando calmo Ø28,",
    "M/S sin caja, inserts como LED y nombre, línea de EQ,",
    "color de pista 10 %, la elegida con contorno azul,",
    "tapón Studio — línea, tiras vacías discretas.",
    "",
    "Marcas en reposo por tira: hoy 5 + medidor; A: 5 + medidor",
    "+ 6 marcas de escala (gris, 1 pt) + nivel en pozo.",
]

BOARDS["W1A"] = ("Window · mixer A", 0, 0, 1920, 1080, boardW1A)


def boardW1C():
    """Today (round 48's strip, as the app draws it) beside A, strips 4–8, for the 2× sheet."""
    def today():
        p = Pic("Today", 5 * 62, W1_H)
        for k, i in enumerate(range(3, 8)):
            row = TRACKS[i]
            desk.strip_wide(p, f"Today / {i+1}", k * 62, 0, i, row[:8], H=W1_H, tint="t10", cap="linea", meter=row[8])
        return p
    def a():
        p = Pic("A", 5 * 62, W1_H)
        for k, i in enumerate(range(3, 8)):
            row = TRACKS[i]
            strip_wide51(p, f"A / {i+1}", k * 62, 0, i, row, W1_H, meter=row[8])
        return p
    return [("Today label", lambda: notes_pic("Today label", 300, ["Hoy (ronda 48)"]), 10, 4),
            ("A label", lambda: notes_pic("A label", 300, ["A «Calma que se lee»"]), 350, 4),
            ("Today", today, 10, 26), ("A", a, 350, 26)]


BOARDS["W1C"] = ("Window · mixer today vs A", 0, 0, 670, W1_H + 36, boardW1C)


def boardW1B():
    X0 = 20
    sx = X0 + 8 + 99
    parts = [
        ("Title", lambda: title("Title", 1880, "Ventana principal · 1 · Mezclador — B «Consola con escala»",
                                "Como A, pero cada tira se lee como una de consola: fader a la izquierda, la escala impresa en el medio, "
                                "un medidor ancho (2 × 8 pt, casi el de FL) a la derecha. Más información a la vista, algo menos de calma."), X0, 10),
        ("Header", lambda: w1_header("Header", 1350), X0, 62),
        ("Master", lambda: w1_master("Master"), X0 + 8, W1_STRIP_Y),
    ]
    for a in range(1, 21, 4):
        parts.append((f"Strips {a}-{a+3}", (lambda a=a: w1_strips(f"Strips {a}-{a+3}", a, a + 3, console=True)), sx + (a - 1) * 62, W1_STRIP_Y))
    parts.append(("Notes", lambda: notes_pic("Notes", 500, NOTES_B), 1400, 100))
    return parts


NOTES_B = [
    "B frente a A:",
    "· Medidor 2 × 8 pt (A: 2 × 5,5; hoy 2 × 3; FL ~17).",
    "· La escala impresa en cada tira, entre fader y medidor:",
    "  se lee el nivel de un vistazo, sin pasar la mano.",
    "· El tapón baja a 20 pt de ancho para dejar sitio a los números.",
    "· Marcas en reposo por tira: A + 6 números de escala.",
    "",
    "Lo demás igual que A.",
]

BOARDS["W1B"] = ("Window · mixer B", 0, 0, 1920, 1080, boardW1B)


# ------------------------------------------------------------------ Compact, docked under the arrangement
def strip_compact51(p, pre, x, y, i, row, H, tint="t10", meter=None):
    name, fam, ins, st, tog, pan, kst, level = row[:8]
    w = 32
    sel = st == "selected"
    sec = "desk.strip.ink_sel" if sel else "text.secondary"
    body = strip_body(p, pre, x, y, w, H, fam, st, tint)
    p.rect(f"{pre} / Band", x, y, w - 1, 18, "hue." + fam)
    p.text(f"{pre} / Number", str(i + 1), "label", "accent.primary_ink", x, y, w - 1, 18, "center")
    if st == "routed":
        p.rect(f"{pre} / Routed", x + 3, y + 19, w - 7, 2, "accent.brand", 1)
    if st == "armed":
        record_dot(p, f"{pre} / Armed", x + w - 5, y + 24, 2.2)
    for j, (fx, on) in enumerate(ins[:3]):
        if on:
            p.rect(f"{pre} / LED {j+1}", x + 5 + j * 7, y + 26, 4, 4, led(FX[fx]), 1)
        else:
            p.rect(f"{pre} / LED {j+1}", x + 5.5 + j * 7, y + 26.5, 3, 3, None, 1, stroke="lines.control_edge", sw=1)
    ptop, br, gap = y + 36, 10, 3.5
    ph = 2 * (br + gap) + 8
    cx = x + (w - 1) / 2
    p.rect(f"{pre} / Plate", x + 1, ptop, w - 3, ph, plate_of(body), 8)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, pan, 0.5, kst, gap)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", x + 2 + k * 14, ptop + ph + 4, 13, 16, word, tog.get(word, "rest"), sec)
    fy = y + 112
    fh = H - 112 - 40
    db = db_of(level)
    fader_slot(p, f"{pre} / Fader", x + 10, fy, fh, fam, db, sel, compact=True, cap_w=16, slot=slot_of(body))
    lv = meter or (0.0, 0.0)
    levels = [-6.0 - (1.0 - v) * 34.0 if v > 0 else -90 for v in lv]
    peaks = [d + 4.5 if d > -89 else -90 for d in levels]
    meter_bars(p, f"{pre} / Meter", x + 19, fy, 4.5, fh, levels, peaks)
    short = fmt_db(db) if abs(db) < 9.95 else fmt_db(round(db)).replace(",0", "")
    well_value(p, f"{pre} / Level", x + 1, y + H - 30, w - 3, 16, short, "text.primary", ground=plate_of(body))
    p.disc(f"{pre} / Jack", cx, y + H - 7, 2.0, "text.placeholder")
    if sel:
        p.rect(f"{pre} / Outline", x, y, w - 1, H, None, 0, stroke="accent.highlight", sw=1)


def master_compact51(p, pre, x, y, H):
    w = 54
    p.rect(f"{pre} / Body", x, y, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", x, y, w, 18, "text.readout")
    p.text(f"{pre} / Name", "Máster", "label", "accent.primary_ink", x, y, w, 18, "center")
    ptop = y + 36
    p.rect(f"{pre} / Plate", x + 10, ptop, w - 20, 35, plate_of("mixer.strip"), 8)
    calm_knob(p, f"{pre} / Knob", x + w / 2, ptop + 17.5, 10, 0.5, 0.5, "rest", 3.5)
    fy, fh = y + 112, H - 112 - 40
    fader_slot(p, f"{pre} / Fader", x + 16, fy, fh, "dynamics", 0.0, False, compact=False, cap_w=18, slot=slot_of("mixer.strip"),
               scale_numbers=False)
    meter_bars(p, f"{pre} / Meter", x + 30, fy, 7, fh, [-10.2, -10.9], [-3.1, -3.6])
    p.text(f"{pre} / LUFS", "−9,8 LUFS", "label", "text.readout", x, y + H - 30, w, 16, "center")
    p.rect(f"{pre} / Gap", x + w, y, 4, H, "surface.panel")


def boardW1D():
    H = 470
    def frame():
        p = Pic("Docked", 1316, H + 30)
        p.rect("Docked / Ground", 0, 0, 1316, H + 30, "surface.panel")
        p.text("Docked / Tab", "Mezclador", "section", "text.primary", 10, 0, 100, 28, "left")
        for k, (lab, on) in enumerate((("Compacto", True), ("Ancho", False), ("Grande", False))):
            bx = 300 + k * 74
            if on:
                p.rect(f"Docked / View {lab}", bx, 4, 70, 20, "toolbar.key_on", 4)
            p.text(f"Docked / View {lab} / Word", lab, "control", "text.primary" if on else "text.secondary", bx, 4, 70, 20, "center")
        p.text("Docked / Empty", "Tiras vacías plegadas · +4", "label", "text.secondary", 560, 0, 200, 28, "left")
        p.rect("Docked / Line", 0, 28, 1316, 1, "panel.divider")
        return p

    def strips():
        p = Pic("Compact strips", 58 + 20 * 32 + 80, H)
        master_compact51(p, "Master", 0, 0, H)
        x = 58
        for i, row in enumerate(TRACKS[:16]):
            if row is None:
                strip_empty(p, f"{i+1}", x, 0, i, 32, H, band=18)
            else:
                strip_compact51(p, f"{i+1}", x, 0, i, row, H, meter=row[8])
            x += 32
        p.rect("Fold", x, 0, 38, H, "mixer.strip")
        p.text("Fold / Word", "+4", "control", "text.secondary", x, 0, 38, 18, "center")
        p.rect("Add", x + 42, 22, 28, 28, None, 4, stroke="lines.control_edge", sw=1)
        p.text("Add / Plus", "+", "control", "text.secondary", x + 42, 22, 28, 28, "center")
        return p

    return [("Title", lambda: title("Title", 1880, "Ventana principal · 1b · Mezclador acoplado, Compacto (A, segunda pasada)",
                                    "Lo mismo que A en Ancho, a 32 pt por tira bajo el arreglo: medidor 2 × 4,5 pt en la ley del fader, ranura hundida con sus marcas, "
                                    "placa del color de la tira, nivel en un pozo; las vacías plegadas en «+4»."), 20, 12),
            ("Docked", frame, 20, 70), ("Strips", strips, 20, 100),
            ("Notes", lambda: notes_pic("Notes", 520, NOTES_D), 1360, 100)]


NOTES_D = [
    "Compacto, acoplado (la vista por defecto bajo el arreglo):",
    "· Tira de 32 pt, mando Ø20 (aprobado 2026-12-10).",
    "· Medidor 2 × 4,5 pt (hoy 2 × 3) junto a la ranura,",
    "  la misma ley que el fader; luz de saturación arriba.",
    "· Tapón de 16 pt para dejar sitio al medidor.",
    "· El nivel en un pozo al pie (−4, −9,5…).",
    "· Las vacías, plegadas en «+4» (hoy una fila de",
    "  38 tiras vacías ocupa media pantalla).",
    "· Número de tira a 11 pt (hoy 9).",
]

BOARDS["W1D"] = ("Window · mixer docked compact", 0, 0, 1920, 620, boardW1D)
