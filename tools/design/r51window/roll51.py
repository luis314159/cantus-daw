"""Round 51, the main window, screen 4: the piano roll.

No board of round 48 covers it; today's roll (round 45, `docs/images/pianoroll.png`) is the
base: Lead in Drop, notes named, the other tracks' notes as ghosts, a velocity lane.

The audit of 2026-12-21 against FL's piano roll at the same scale found:
  * the toolbar is one row of loose words (Snap, Ghosts, Bass · Chords · Pluck…, Key, Scale,
    Fold, In key, Quantize, Score) with nothing grouping them;
  * bar, beat and sixteenth lines are almost the same weight, so the bar is hard to find;
  * note rows are thin and the black-key rows barely differ from the white ones;
  * the velocity lane has no scale; the ghosts are grey bars that read like empty rows.

  A «Rejilla que se lee»: the toolbar in units with dividers (tools · grid · what you see · key
    · actions), three weights of line, rows of 16 pt with the black keys a step darker and every
    C marked, notes in the track's colour with velocity as their brightness, ghosts as outlines
    in their own track's colour, a velocity lane with 0 / 64 / 127.
  B «Escala a la vista»: A, plus the chosen key's rows lit (E minor here) and the notes drawn as
    the kit's jewels; out-of-key notes ringed.

`bash pv.sh roll51 W4A calm night paper`.
"""
import desk
from desk import BOARDS, notes_pic, title, fill_path
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc, hexrgb
from icons51 import app_icon

W, H = 1240, 640
TB = 32            # toolbar
KB = 74            # keyboard width
RULER = 22
ROWH = 16
LANE = 112         # velocity lane
LOW, HIGH = 64, 86  # E4 … D6 shown (MIDI), top = HIGH
BW = 196           # a bar
BARS = (1, 6)
FAM = "space"      # Lead's family (pink)
NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"]
BLACK = {1, 3, 6, 8, 10}
E_MINOR = {4, 6, 7, 9, 11, 0, 2}

# Lead in Drop: (bar, beat-in-16ths, length in 16ths, MIDI, velocity 0..1)
LEAD = [(1, 0, 3, 76, 0.86), (1, 4, 3, 76, 0.7), (1, 8, 3, 76, 0.78), (1, 12, 2, 74, 0.6), (1, 14, 4, 72, 0.9),
        (2, 2, 2, 72, 0.6), (2, 4, 3, 72, 0.72), (2, 8, 2, 69, 0.55), (2, 12, 4, 72, 0.8),
        (3, 0, 3, 76, 0.88), (3, 4, 3, 76, 0.7), (3, 8, 3, 76, 0.78), (3, 12, 2, 79, 0.62), (3, 14, 4, 74, 0.86),
        (4, 0, 3, 74, 0.74), (4, 4, 2, 71, 0.6), (4, 8, 2, 71, 0.58), (4, 12, 3, 67, 0.7),
        (5, 0, 3, 76, 0.9), (5, 4, 3, 76, 0.72), (5, 8, 3, 76, 0.8), (5, 12, 2, 81, 0.66), (5, 14, 3, 79, 0.84),
        (6, 0, 3, 77, 0.8), (6, 4, 3, 76, 0.7), (6, 8, 2, 74, 0.6), (6, 12, 4, 72, 0.76)]
# the ghosts: Chords (tone, teal) and Bass (source, blue) under the lead
GHOSTS = [("tone", [(b, 0, 16, n) for b in range(1, 7) for n in ((72, 67, 64) if b % 2 else (71, 67, 62))]),
          ("source", [(b, s, 2, 64 if b % 2 else 62) for b in range(1, 7) for s in (0, 6, 10)])]


def nname(m):
    return f"{NAMES[m % 12]}{m // 12 - 1}"


def ry(m, top):
    return top + (HIGH - m) * ROWH


def x_of(bar, s16, left):
    return left + (bar - BARS[0]) * BW + s16 * BW / 16


def toolbar(p, x, y, w, variant):
    p.rect("Toolbar / Ground", x, y, w, TB, "surface.toolbar")
    p.rect("Toolbar / Line", x, y + TB - 1, w, 1, "panel.divider")
    cx = x + 10
    # unit 1: what is edited
    p.text("Toolbar / Clip / Label", "Piano roll", "section", "text.primary", cx, y, 80, TB, "left")
    cx += 76
    p.rect("Toolbar / Clip / Well", cx, y + 6, 128, 20, "control.well.hover", 3)
    p.rect("Toolbar / Clip / Swatch", cx + 6, y + 11, 3, 10, "hue." + FAM, 1)
    p.text("Toolbar / Clip / Value", "Lead › Drop", "control", "text.primary", cx + 14, y + 6, 100, 20, "left")
    p.text("Toolbar / Clip / Chevron", "▾", "label", "text.secondary", cx + 112, y + 6, 12, 20, "center")
    cx += 140

    def divider():
        nonlocal cx
        p.rect(f"Toolbar / Divider {cx}", cx, y + 8, 1, TB - 16, "panel.divider")
        cx += 10

    def keys(name, items, chosen):
        nonlocal cx
        for k, it in enumerate(items):
            ww = 28
            if k == chosen:
                p.rect(f"Toolbar / {name} / {k} / On", cx, y + 4, ww, 24, "toolbar.key_on", 4)
            app_icon(p, it, 24, cx + 2, y + 4, "accent.highlight" if k == chosen else "text.secondary")
            cx += ww + 2
        cx += 6

    def unit(name, lab, val, chev=True):
        nonlocal cx
        lw, vw = tw(lab, "label"), tw(val, "control")
        p.text(f"Toolbar / {name} / Label", lab, "label", "text.secondary", cx, y, lw + 4, TB, "left")
        p.text(f"Toolbar / {name} / Value", val + (" ▾" if chev else ""), "control", "text.primary", cx + lw + 6, y, vw + 16, TB, "left")
        cx += lw + 6 + vw + (16 if chev else 4) + 14

    def toggle(name, word, on):
        nonlocal cx
        ww = tw(word, "control") + 22
        p.rect(f"Toolbar / {name} / Well", cx, y + 6, ww, 20, "control.well.on" if on else "control.well.hover", 3)
        p.disc(f"Toolbar / {name} / Lamp", cx + 9, y + 16, 3, "accent.led_on" if on else "text.disabled")
        p.text(f"Toolbar / {name} / Word", word, "control", "text.primary" if on else "text.secondary", cx + 16, y + 6, ww - 18, 20, "left")
        cx += ww + 8

    divider()
    keys("Tools", ["draw", "select", "slice", "erase", "muteTool", "zoom"], 0)
    divider()
    unit("Grid", "Rejilla", "1/16")
    toggle("Snap", "Imán", True)
    divider()
    toggle("Ghosts", "Fantasmas", True)
    unit("Ghost tracks", "de", "Acordes, Bajo")
    divider()
    unit("Key", "Tono", "Mi menor" if variant == "B" else "Sin tono")
    toggle("Fold", "Plegar", False)
    divider()
    p.text("Toolbar / Quantize", "Cuantizar", "control", "text.secondary", cx, y, 70, TB, "left")
    cx += 70
    p.text("Toolbar / Score", "Partitura", "control", "text.secondary", cx, y, 70, TB, "left")
    p.text("Toolbar / Count", f"{len(LEAD)} notas", "label", "text.secondary", x + w - 90, y, 80, TB, "right")


def keyboard(p, x, top, variant):
    for m in range(HIGH, LOW - 1, -1):
        yy = ry(m, top)
        black = (m % 12) in BLACK
        p.rect(f"Keys / {m} / White", x, yy, KB, ROWH, "keys.white")
        if black:
            p.rect(f"Keys / {m} / Black", x, yy + 1, KB * 0.62, ROWH - 2, "keys.black", 2)
        p.rect(f"Keys / {m} / Seam", x, yy + ROWH - 0.5, KB, 0.5, "#000000", 0, opacity=0.18)
        if m % 12 == 0:
            p.text(f"Keys / {m} / Name", nname(m), "label", "#3A3F48", x + KB - 30, yy, 26, ROWH, "right")
    # the note under the hand / last played: E5
    m = 76
    p.rect("Keys / Played", x, ry(m, top), KB, ROWH, "hue." + FAM, 0, opacity=0.55)
    p.text("Keys / Played / Name", nname(m), "label", "#1B1E24", x + KB - 30, ry(m, top), 26, ROWH, "right")


def grid(p, left, top, right, bottom, variant):
    for m in range(HIGH, LOW - 1, -1):
        yy = ry(m, top)
        pc = m % 12
        fill = "surface.ink"
        p.rect(f"Grid / Row {m}", left, yy, right - left, ROWH, fill)
        if pc in BLACK:
            p.rect(f"Grid / Row {m} / Black", left, yy, right - left, ROWH, "#000000", 0, opacity=0.16)
        if variant == "B" and pc in E_MINOR:
            p.rect(f"Grid / Row {m} / In key", left, yy, right - left, ROWH, "accent.brand", 0, opacity=0.07)
        if pc == 0:
            p.rect(f"Grid / Row {m} / C", left, yy + ROWH - 1, right - left, 1, "lines.beat")
    for b in range(BARS[0], BARS[1] + 1):
        bx = x_of(b, 0, left)
        for s in range(1, 16):
            if s % 4:
                p.rect(f"Grid / {b}.{s}", bx + s * BW / 16, top, 1, bottom - top, "lines.grid", 0, opacity=0.55)
            else:
                p.rect(f"Grid / {b}.{s} / Beat", bx + s * BW / 16, top, 1, bottom - top, "lines.beat")
        p.rect(f"Grid / Bar {b}", bx, top, 1.5, bottom - top, "lines.bar")


def ruler(p, left, y, right):
    p.rect("Ruler / Ground", left, y, right - left, RULER, "surface.panel")
    p.rect("Ruler / Line", left, y + RULER - 1, right - left, 1, "panel.divider")
    for b in range(BARS[0], BARS[1] + 1):
        bx = x_of(b, 0, left)
        p.rect(f"Ruler / Bar {b} / Tick", bx, y + 6, 1.5, RULER - 6, "text.secondary")
        p.text(f"Ruler / Bar {b}", str(b), "label", "text.primary", bx + 5, y + 2, 30, 16, "left")
        for q in (1, 2, 3):
            p.rect(f"Ruler / Beat {b}.{q}", bx + q * BW / 4, y + RULER - 6, 1, 5, "text.placeholder")
            p.text(f"Ruler / Beat {b}.{q} / N", f"{b}.{q + 1}", "label", "text.placeholder", bx + q * BW / 4 + 3, y + 3, 30, 14, "left")


def note(p, pre, x, y, w, m, vel, variant, out_of_key=False):
    loud, soft = T(f"notes.velocity.{FAM}.loud"), T("notes.velocity.soft")
    fill = mixc(soft, loud, max(0.0, min(1.0, (vel - 0.5) / 0.42)))
    if variant == "B":
        p.rect(f"{pre} / Body", x, y + 1, w - 1, ROWH - 2, f"notes.jewel.{FAM}.body", 3)
        p.rect(f"{pre} / Fill", x + 1.5, y + 2.5, w - 4, ROWH - 5, fill, 2)
        p.rect(f"{pre} / Shine", x + 2.5, y + 3, w - 6, 2, "#FFFFFF", 1, opacity=0.35)
        if out_of_key:
            p.rect(f"{pre} / Ring", x - 1, y, w + 1, ROWH, None, 4, stroke="accent.destructive", sw=1.4)
    else:
        p.rect(f"{pre} / Body", x, y + 1, w - 1, ROWH - 2, fill, 3)
        p.rect(f"{pre} / Edge", x, y + 1, w - 1, ROWH - 2, None, 3, stroke=f"notes.jewel.{FAM}.edge", sw=1)
    ink = T("notes.velocity.ink_dark") if sum(hexrgb(fill)) > 3 * 140 else T("notes.velocity.ink_light")
    if w > 24:
        p.text(f"{pre} / Name", nname(m), "label", ink, x + 4, y, w - 6, ROWH, "left")


def ghosts(p, left, top):
    for fam, notes in GHOSTS:
        for k, (b, s, l, m) in enumerate(notes):
            if not (LOW <= m <= HIGH):
                continue
            x0 = x_of(b, s, left)
            w = l * BW / 16
            p.rect(f"Ghost / {fam} / {k}", x0 + 1, ry(m, top) + 2, w - 3, ROWH - 4, "hue." + fam, 2, opacity=0.13)
            p.rect(f"Ghost / {fam} / {k} / Edge", x0 + 1, ry(m, top) + 2, w - 3, ROWH - 4, None, 2, stroke="hue." + fam, sw=1, sopacity=0.55)


def velocity_lane(p, left, top, right):
    h = LANE
    p.rect("Lane / Ground", left - KB, top, right - left + KB, h, "surface.panel")
    p.rect("Lane / Top", left - KB, top, right - left + KB, 1, "panel.divider")
    p.text("Lane / Name", "Velocidad", "section", "text.primary", left - KB + 8, top + 6, 70, 16, "left")
    p.text("Lane / Chevron", "▾", "label", "text.secondary", left - KB + 8, top + 22, 70, 16, "left")
    base = top + h - 10
    span = h - 26
    for v, lab in ((0, "0"), (64, "64"), (127, "127")):
        yy = base - span * v / 127
        p.rect(f"Lane / Line {v}", left, yy, right - left, 1, "lines.grid" if v != 64 else "lines.beat")
        p.text(f"Lane / Scale {v}", lab, "label", "text.secondary", left - 30, yy - 7, 26, 14, "right")
    loud = T(f"notes.velocity.{FAM}.loud")
    for k, (b, s, l, m, vel) in enumerate(LEAD):
        x0 = x_of(b, s, left) + 2
        yy = base - span * vel
        p.rect(f"Lane / Stem {k}", x0, yy, 2, base - yy, loud, 1)
        p.disc(f"Lane / Head {k}", x0 + 1, yy, 3.4, loud)


def board_roll(variant):
    X, Y = 20, 70
    left, right = X + KB, X + W
    top = Y + TB + RULER
    grid_bottom = Y + H - LANE
    rows_h = (HIGH - LOW + 1) * ROWH

    def roll():
        p = Pic("Roll", W, H)
        p.rect("Roll / Ground", 0, 0, W, H, "surface.ink")
        toolbar(p, 0, 0, W, variant)
        ruler(p, KB, TB, W)
        p.rect("Roll / Corner", 0, TB, KB, RULER, "surface.panel")
        grid(p, KB, TB + RULER, W, TB + RULER + rows_h, variant)
        keyboard(p, 0, TB + RULER, variant)
        ghosts(p, KB, TB + RULER)
        for k, (b, s, l, m, vel) in enumerate(LEAD):
            x0 = x_of(b, s, KB)
            ook = variant == "B" and (m % 12) not in E_MINOR
            note(p, f"Note {k}", x0 + 1, ry(m, TB + RULER), l * BW / 16, m, vel, variant, ook)
        ph = x_of(3, 9, KB)
        p.rect("Playhead", ph, TB, 1.5, rows_h + RULER, "accent.highlight")
        fill_path(p, "Playhead / Head", lambda X_, Y_: f"M {X_(ph - 5):.1f} {Y_(TB)} L {X_(ph + 6.5):.1f} {Y_(TB)} L {X_(ph + 0.75):.1f} {Y_(TB + 7)} Z", "accent.highlight")
        velocity_lane(p, KB, TB + RULER + rows_h, W)
        return p

    big = {"A": "Ventana principal · 4 · Piano roll — A «Rejilla que se lee»",
           "B": "Ventana principal · 4 · Piano roll — B «Escala a la vista»"}[variant]
    small = {"A": "La barra en unidades separadas; compás, tiempo y semicorchea con tres pesos; filas de 16 pt, teclas negras un paso más oscuras y cada Do marcado; "
                  "notas del color de la pista con la velocidad como brillo; fantasmas como contornos de su propio color; carril de velocidad con escala.",
             "B": "Como A, y con un tono elegido (Mi menor) sus filas se aclaran y las notas fuera del tono llevan un anillo; las notas son las «joyas» del kit."}[variant]
    return [("Title", lambda: title("Title", 1880, big, small), 20, 12),
            ("Roll", roll, X, Y),
            ("Notes", lambda: notes_pic("Notes", 560, NOTES[variant]), X + W + 30, Y)]


NOTES = {
    "A": [
        "Frente a hoy (ronda 45), medido contra el piano roll de FL:",
        "· Barra: cinco unidades con separadores —",
        "  qué se edita · herramientas · rejilla e imán ·",
        "  qué se ve (fantasmas y de qué pistas) · tono ·",
        "  acciones. Hoy son palabras sueltas en una fila.",
        "· Rejilla en tres pesos: compás 1,5 pt fuerte,",
        "  tiempo medio, semicorchea tenue.",
        "· Filas de 16 pt (hoy 14), las de tecla negra",
        "  un paso más oscuras, cada Do con su línea.",
        "· Nota: color de la pista; la velocidad es",
        "  el brillo (suave → fuerte). Nombre dentro",
        "  a 11 pt si cabe.",
        "· Fantasmas: contorno y 13 % de relleno del",
        "  color de su pista (Acordes verde azulado,",
        "  Bajo azul); hoy barras grises.",
        "· Carril de velocidad con 0 / 64 / 127 y",
        "  tallos con cabeza.",
        "· El cursor en el acento, como en el arreglo.",
    ],
    "B": [
        "B frente a A:",
        "· Con un tono elegido, sus filas se aclaran",
        "  (7 de 12): se ve dónde caen las notas.",
        "· Nota fuera del tono: un anillo rojo fino",
        "  (Fa natural en Mi menor, compás 6).",
        "· Notas «joya» del kit: cuerpo, relleno por",
        "  velocidad y un brillo arriba.",
        "Coste: más color en la rejilla; sin tono",
        "elegido, B se ve igual que A.",
    ],
}

BOARDS["W4A"] = ("Window · piano roll A", 0, 0, 1880, 730, lambda: board_roll("A"))
BOARDS["W4B"] = ("Window · piano roll B", 0, 0, 1880, 730, lambda: board_roll("B"))
