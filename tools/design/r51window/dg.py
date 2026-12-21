"""Item 58: the drum grid, two directions at 1280 x 820, drawn from the kit's tokens.
Each direction is a list of parts (one Pic each, placed at x, y in the board) plus the
component instances the Penpot board places on top (INSTANCES)."""
import math
from svgkit import Pic, well, icon
import notes as NS

W, H = 1280, 820
ROWS = [  # name, hue token, articulation chips, fold
    ("Crash 1", "hue.dynamics", [], False),
    ("Ride", "hue.dynamics", [], True),
    ("Tom 1", "hue.modulation", [], True),
    ("Tom 2", "hue.modulation", [], True),
    ("Base 1", "hue.modulation", [], False),
    ("Base 2", "hue.modulation", [], False),
    ("Hi-hat", "hue.tone", ["open", "pedal"], True),
    ("Caja", "hue.space", ["rim"], True),
    ("Bombo", "hue.source", [], True),
]
SEL = 6  # the selected row (Hi-hat)
NOTE_OPT = None  # 1..4: the note-colour options (notes.py); None draws the original A
NOTE_LOOK = "calm"
FINAL = False  # "A final": the lanes' caps and curve in the bright edge, the header marks in the notes' own edge
# notes: row -> [(step, length in steps, velocity 0..127, kind)], kind: n normal, g ghost, f flam, r roll, a/p/rim articulations
NOTES = {
    0: [(0, 2, 118, "n")],
    2: [(26, 2, 104, "f")],
    3: [(30, 1, 96, "n")],
    4: [(31, 1, 92, "n")],
    6: [(0, 1, 112, "n"), (2, 1, 70, "n"), (4, 1, 104, "n"), (6, 1, 72, "n"), (8, 1, 110, "n"), (10, 1, 66, "n"),
        (12, 1, 100, "n"), (14, 2, 96, "open"), (16, 1, 112, "n"), (18, 1, 70, "n"), (20, 1, 104, "n"), (22, 1, 68, "n"),
        (24, 1, 108, "n"), (26, 1, 74, "n"), (28, 1, 100, "pedal"), (30, 1, 96, "pedal")],
    7: [(4, 1, 112, "f"), (12, 1, 100, "rim"), (15, 1, 46, "g"), (20, 1, 108, "f"), (28, 4, 90, "r")],
    8: [(0, 1, 120, "n"), (6, 1, 100, "n"), (8, 1, 110, "n"), (16, 1, 120, "n"), (22, 1, 96, "n"), (24, 1, 104, "n")],
}
FEEL = {6: ("58 %", None), 7: (None, "6 ms · 10 %"), 8: (None, "3 ms · 5 %")}
CHIP = {"open": "Ab", "pedal": "Pe", "rim": "Ar"}
RULER = {0: "1", 4: "1.2", 8: "1.3", 12: "1.4", 16: "2", 20: "2.2", 24: "2.3", 28: "2.4", 32: "3"}
HAT = [(0, 0.08), (14, 0.12), (17, 0.9), (20, 0.9), (22, 0.15), (25, 0.3), (30, 0.32), (31, 0.55), (33, 0.55), (36, 0.0)]


def sep(p, name, x, y, h):
    p.rect(name, x, y, 1, h, "lines.control_edge", 0, 0.5)


def chip_glyph(p, name, kind, x, y, ink):
    """A 14-px articulation glyph: open hat (ring), pedal (bar on a stem), rim (a quarter arc and a dot)."""
    if kind == "open":
        p.ring(name, x + 7, y + 7, 4, ink, 1.4)
    elif kind == "pedal":
        p.path(name, lambda X, Y: f"M {X(x+3)} {Y(y+11)} L {X(x+11)} {Y(y+11)} M {X(x+7)} {Y(y+11)} L {X(x+7)} {Y(y+4)}", ink, 1.4)
    else:
        p.arc(name, x + 7, y + 7, 4.5, 200, 340, ink, 1.4)
        p.disc(name + " dot", x + 7, y + 7, 1.4, ink)


def toolbar_a():
    p = Pic("Toolbar", W, 32)
    p.rect("Toolbar / Face", 0, 0, W, 32, "surface.toolbar")
    p.rect("Toolbar / Divider", 0, 31, W, 1, "panel.divider")
    # the layout key
    p.rect("Toolbar / Layout key", 8, 6, 26, 20, "surface.well", 3, stroke="control.edge")
    for i, yy in enumerate((11, 15, 19)):
        p.rect(f"Toolbar / Layout bar {i+1}", 15, yy, 12 if i != 1 else 8, 1.5, "text.secondary")
    for x, word, cap_w in [(200, "DIBUJAR", 40), (420, "AJUSTE", 34), (594, "VISTA", 28)]:
        sep(p, f"Toolbar / Separator {word}", x, 6, 20)
        p.text(f"Toolbar / Cluster {word}", word, "micro", "text.placeholder", x + 8, 6, cap_w, 20, "left")
    p.text("Toolbar / Count", "31 notas", "control", "text.primary", 1068, 6, 60, 20, "right")
    p.rect("Toolbar / More key", 1214, 6, 26, 20, "surface.well", 3, stroke="control.edge")
    for i in range(3):
        p.disc(f"Toolbar / More dot {i+1}", 1221 + 6 * i, 16, 1.3, "text.secondary")
    return p


def header_a():
    p = Pic("Header", W, 24)
    p.rect("Header / Face", 0, 0, W, 24, "surface.panel")
    p.rect("Header / Divider", 0, 23, W, 1, "panel.divider")
    p.text("Header / Rows", "Filas", "label", "text.secondary", 12, 0, 40, 24, "left")
    p.rect("Header / Rows pill", 48, 3, 28, 18, "device.value_pill", 3)
    p.text("Header / Rows value", "9", "value", "text.primary", 48, 3, 24, 18, "right")
    p.text("Header / Feel", "Swing · Hum.", "micro", "text.placeholder", 184, 0, 72, 24, "left")
    for i, word in RULER.items():
        x = 262 + 30 * i
        if x > 1268:
            continue
        p.rect(f"Header / Ruler tick {i}", x, 14 if i % 16 else 8, 1, 10 if i % 16 else 16, "lines.bar" if i % 16 else "text.placeholder")
        p.text(f"Header / Ruler {word}", word, "label", "text.primary" if i % 16 == 0 else "text.placeholder", x + 4, 0, 30, 16, "left")
    p.rect("Header / Playhead mark", 262, 0, 2, 24, "editor.playhead")
    return p


def rows_a():
    """Row headers (0..180) and the feel column (180..260), 40-px rows from the board's y 56."""
    p = Pic("Rows", 260, 572)
    p.rect("Rows / Face", 0, 0, 260, 572, "surface.panel")
    p.rect("Rows / Feel well", 180, 0, 80, 572, "panel.recess")
    for i, (name, hue, chips, fold) in enumerate(ROWS):
        y = i * 40
        pre = f"Row {i+1}"
        if i == SEL:
            p.rect(f"{pre} / Selected band", 0, y, 260, 40, "accent.selection_tint")
            p.rect(f"{pre} / Selected edge", 0, y, 2, 40, "accent.selection")
        p.rect(f"{pre} / Line", 0, y + 39, 260, 1, "lines.grid")
        p.rect(f"{pre} / Hue", 6, y + 8, 3, 24, ("notes.jewel." + hue.split(".")[1] + ".edge") if FINAL else hue, 1.5)
        x = 16
        if fold:
            icon(p, f"{pre} / Fold", "chevron_right", 16, y + 16.5, "text.secondary", 1.25)
        x = 28
        p.text(f"{pre} / Name", name, "control", "text.primary", x, y, 70, 40, "left")
        cx = x + {"Hi-hat": 38, "Caja": 30}.get(name, 0)
        for j, c in enumerate(chips):
            chip_glyph(p, f"{pre} / Chip {CHIP[c]}", c, cx + j * 16, y + 13, "text.secondary")
        for j, k in enumerate(("M", "S")):
            kx = 128 + j * 22
            p.rect(f"{pre} / {k} key", kx, y + 11, 18, 18, "surface.well", 3, stroke="control.edge")
            p.text(f"{pre} / {k}", k, "micro", "text.secondary", kx, y + 11, 18, 18, "center")
        sw, hum = FEEL.get(i, (None, None))
        val = sw or hum
        if val:
            p.rect(f"{pre} / Feel pill", 186, y + 10, 68, 20, "device.value_pill", 3)
            p.text(f"{pre} / Feel value", val, "value", "text.primary", 190, y + 10, 60, 20, "center")
            p.text(f"{pre} / Feel kind", "swing" if sw else "hum.", "micro", "text.placeholder", 186, y + 30, 68, 10, "center")
    p.rect("Rows / Edge", 179, 0, 1, 572, "panel.divider")
    p.rect("Rows / Edge 2", 259, 0, 1, 572, "panel.divider")
    return p


def grid_lines(p, x0, y0, w, h, step, n, top_band=None):
    for b in range(0, n, 8):
        p.rect(f"Grid / Beat band {b//8+1}", x0 + b * step + 4 * step, y0, 4 * step, h, "editor.row_black")
    for i in range(n + 1):
        x = x0 + i * step
        if x > x0 + w:
            break
        tok = "lines.bar" if i % 16 == 0 else "lines.beat" if i % 4 == 0 else "lines.grid"
        p.rect(f"Grid / Line {i}", x, y0, 1, h, tok)


def grid_a():
    """Notes area: x 260..1270, y 56..628; velocity shown as each block's fill height."""
    gw, gh = 1010, 572
    p = Pic("Grid", gw, gh)
    p.rect("Grid / Face", 0, 0, gw, gh, "editor.row_white")
    grid_lines(p, 2, 0, gw - 2, gh, 30, 34)
    p.rect(f"Grid / Selected band", 0, SEL * 40, gw, 40, "accent.selection_tint")
    for i in range(9):
        p.rect(f"Grid / Row line {i+1}", 0, i * 40 + 39, gw, 1, "lines.grid")
    for r, notes in NOTES.items():
        hue = ROWS[r][1]
        for j, (s, ln, v, kind) in enumerate(notes):
            x, y, w, h = 2 + s * 30 + 1, r * 40 + 5, ln * 30 - 2, 30
            pre = f"Note {r+1}.{j+1}"
            if kind == "g":
                gc = NS.note(NOTE_OPT, NOTE_LOOK, hue, 127, r == SEL)["stroke"] if NOTE_OPT else hue
                p.rect(f"{pre} / Ghost", x, y, w, h, None, 3, stroke=gc, sw=1.25)
                continue
            if NOTE_OPT:
                note_opt(p, pre, r, x, y, w, h, v, kind, hue)
                continue
            p.rect(f"{pre} / Body", x, y, w, h, "editor.row_black", 3, stroke=hue, sw=1)
            fh = max(4, round(h * v / 127))
            p.rect(f"{pre} / Velocity", x + 1, y + h - fh, w - 2, fh - 1, hue, 2)
            if kind == "f":
                p.rect(f"{pre} / Flam", x - 6, y + 4, 2, h - 8, hue, 1)
            if kind == "r":
                for k in range(1, 8):
                    p.rect(f"{pre} / Roll {k}", x + k * w / 8, y + 6, 1, h - 12, "accent.primary_ink")
            if kind in CHIP:
                p.text(f"{pre} / Art", CHIP[kind], "micro", "accent.primary_ink", x, y + h - 14, w, 12, "center")
    p.rect("Grid / Playhead", 2, 0, 2, gh, "editor.playhead")
    p.rect("Grid / Scrollbar well", gw - 6, 0, 6, gh, "panel.recess")
    p.rect("Grid / Scrollbar thumb", gw - 5, 2, 4, 220, "lines.control_edge", 2)
    return p


def note_opt(p, pre, r, x, y, w, h, v, kind, hue):
    """One note in a note-colour option (notes.py)."""
    s = NS.note(NOTE_OPT, NOTE_LOOK, hue, v, r == SEL)
    if s["full"]:
        p.rect(f"{pre} / Body", x, y, w, h, s["fill"], 3, stroke=s["outline"], sw=1)
        mw = max(3, round((w - 8) * v / 127))
        p.rect(f"{pre} / Meter well", x + 4, y + h - 5, w - 8, 2, s["meter"], 1, opacity=0.25)
        p.rect(f"{pre} / Meter", x + 4, y + h - 5, mw, 2, s["meter"], 1, opacity=0.85)
    else:
        p.rect(f"{pre} / Body", x, y, w, h, s["well"], 3, stroke=s["stroke"], sw=1)
        fh = max(4, round(h * v / 127))
        p.rect(f"{pre} / Velocity", x + 1, y + h - fh, w - 2, fh - 1, s["fill"], 2)
        if s["edge"]:
            p.rect(f"{pre} / Top edge", x + 1, y + 1, w - 2, 2, s["edge"], 1)
    if kind == "f":
        p.rect(f"{pre} / Flam", x - 6, y + 4, 2, h - 8, s["stroke"] or s["fill"], 1)
    if kind == "r":
        for k in range(1, 8):
            p.rect(f"{pre} / Roll {k}", x + k * w / 8, y + 6, 1, h - 12 - (6 if s["full"] else 0), s["ink"])
    if kind in CHIP:
        p.text(f"{pre} / Art", CHIP[kind], "micro", s["ink"], x, y + h - (17 if s["full"] else 14), w, 12, "center")


def LANE_EDGE():
    return ("notes.jewel." + ROWS[SEL][1].split(".")[1] + ".edge") if FINAL else LANE()


def LANE():
    return NS.lane(NOTE_OPT, NOTE_LOOK, ROWS[SEL][1]) if NOTE_OPT else "hue.tone"


def lanes_a():
    """Velocity lane (632..716) and the hi-hat opening lane (720..820)."""
    p = Pic("Lanes", W, 192)
    p.rect("Lanes / Grip", 0, 0, W, 4, "panel.divider")
    for i in range(3):
        p.disc(f"Lanes / Grip dot {i+1}", 634 + 6 * i, 2, 1, "text.placeholder")
    p.rect("Lanes / Left", 0, 4, 260, 188, "surface.panel")
    p.rect("Lanes / Velocity face", 260, 4, 1020, 84, "editor.row_white")
    p.rect("Lanes / Hat face", 260, 92, 1020, 100, "editor.row_white")
    p.rect("Lanes / Gap", 260, 88, 1020, 4, "panel.divider")
    p.text("Lanes / Velocity caption", "VELOCIDAD", "micro", "text.secondary", 268, 6, 80, 14, "left")
    p.text("Lanes / Hat caption", "APERTURA DEL HI-HAT", "micro", "text.secondary", 268, 94, 120, 14, "left")
    p.text("Lanes / Selected row", "Hi-hat", "control", "text.primary", 16, 8, 120, 20, "left")
    p.text("Lanes / Selected hint", "Edita la fila elegida", "label", "text.placeholder", 16, 26, 160, 16, "left")
    for j, (s, ln, v, kind) in enumerate(NOTES[SEL]):
        x = 262 + s * 30 + 14
        top = 84 - round(64 * v / 127)
        p.rect(f"Lanes / Stem {j+1}", x, top, 2, 84 - top, LANE())
        p.rect(f"Lanes / Cap {j+1}", x - 3, top, 8, 3, LANE_EDGE(), 1)
    pts = [(262 + s * 30, 188 - 80 * v) for s, v in HAT]
    d = "M " + " L ".join(f"{{X({x})}} {{Y({y})}}" for x, y in pts)
    p.path("Lanes / Hat curve", lambda X, Y: " ".join(
        (("M " if k == 0 else "L ") + f"{X(x)} {Y(y)}") for k, (x, y) in enumerate(pts)), LANE_EDGE(), 1.6)
    for k, (x, y) in enumerate(pts):
        p.disc(f"Lanes / Hat point {k+1}", x, y, 3, "editor.row_white")
        p.ring(f"Lanes / Hat ring {k+1}", x, y, 3, LANE_EDGE(), 1.4)
    for word, y in [("ABIERTO", 108), ("MEDIO", 140), ("CERRADO", 172)]:
        p.text(f"Lanes / Hat {word}", word, "micro", "text.secondary", 180, y - 6, 72, 12, "right")
    return p


# ------------------------------------------------------------------ direction B: pads and steps
STEP_X0, STEP = 214, 28


def header_b():
    p = Pic("Top", W, 56)
    p.rect("Top / Face", 0, 0, W, 56, "surface.toolbar")
    p.rect("Top / Divider", 0, 55, W, 1, "panel.divider")
    p.text("Top / Kit caption", "KIT", "micro", "text.placeholder", 16, 8, 40, 12, "left")
    p.text("Top / Pattern", "Groove", "hero", "text.primary", 16, 20, 120, 26, "left")
    icon(p, "Top / Pattern chevron", "chevron_down", 92, 31, "text.secondary", 1.25)
    p.text("Top / Mode caption", "MODO", "micro", "text.placeholder", 160, 3, 60, 12, "left")
    p.text("Top / Steps caption", "PASOS", "micro", "text.placeholder", 500, 3, 60, 12, "left")
    p.text("Top / Count", "31 notas", "control", "text.primary", 1100, 18, 80, 20, "right")
    return p


def ruler_b():
    p = Pic("Ruler", 1116, 24)
    p.rect("Ruler / Face", 0, 0, 1116, 24, "surface.panel")
    p.rect("Ruler / Divider", 0, 23, 1116, 1, "panel.divider")
    p.text("Ruler / Rows", "Filas", "label", "text.secondary", 16, 0, 40, 24, "left")
    p.rect("Ruler / Rows pill", 52, 3, 28, 18, "device.value_pill", 3)
    p.text("Ruler / Rows value", "9", "value", "text.primary", 52, 3, 24, 18, "right")
    for i, word in RULER.items():
        x = 206 + 4 + i * STEP
        if x > 1112:
            continue
        p.rect(f"Ruler / Tick {i}", x, 14 if i % 16 else 8, 1, 10 if i % 16 else 16, "lines.bar" if i % 16 else "text.placeholder")
        p.text(f"Ruler / Mark {word}", word, "label", "text.primary" if i % 16 == 0 else "text.placeholder", x + 4, 0, 30, 16, "left")
    return p


def pads_b():
    """Pads column (0..206): a hue lamp, the pad in the row's hue, its name in dark ink."""
    p = Pic("Pads", 206, 9 * 44)
    p.rect("Pads / Face", 0, 0, 206, 9 * 44, "surface.panel")
    for i, (name, hue, chips, fold) in enumerate(ROWS):
        y = i * 44
        pre = f"Pad {i+1}"
        if i == SEL:
            p.rect(f"{pre} / Selected band", 0, y, 206, 44, "accent.selection_tint")
        p.disc(f"{pre} / Lamp", 14, y + 22, 4, "accent.led_on")
        p.rect(f"{pre} / Mute key", 26, y + 13, 18, 18, "surface.well", 3, stroke="control.edge")
        p.text(f"{pre} / Mute", "M", "micro", "text.secondary", 26, y + 13, 18, 18, "center")
        p.rect(f"{pre} / Pad", 52, y + 5, 146, 34, hue, 4)
        p.rect(f"{pre} / Pad light", 53, y + 6, 144, 1, "depth.light")
        p.text(f"{pre} / Name", name, "control", "accent.primary_ink", 62, y + 5, 100, 34, "left")
        for j, c in enumerate(chips):
            chip_glyph(p, f"{pre} / Chip {CHIP[c]}", c, 162 + j * 16 - (16 if len(chips) > 1 else 0), y + 15, "accent.primary_ink")
        if i == SEL:
            p.rect(f"{pre} / Selected ring", 50, y + 3, 150, 38, None, 6, stroke="accent.focus", sw=1.5)
    return p


def steps_face_b():
    gw, gh = 32 * STEP + 12, 9 * 44
    p = Pic("Steps", gw, gh)
    p.rect("Steps / Face", 0, 0, gw, gh, "surface.panel")
    p.rect("Steps / Selected band", 0, SEL * 44, gw, 44, "accent.selection_tint")
    p.rect("Steps / Playhead", 1, 0, 2, gh, "editor.playhead")
    return p


def steps_row_b(i):
    """One row of step keys: alternate shade every beat; lit keys in the row's hue, a velocity bar
    in their top half, the articulation glyph below it."""
    gw = 32 * STEP + 12
    p = Pic(f"Steps row {i+1}", gw, 44)
    hue = ROWS[i][1]
    notes = {s: (ln, v, k) for s, ln, v, k in NOTES.get(i, [])}
    covered = set()
    for s, (ln, v, k) in notes.items():
        covered.update(range(s, s + ln))
    for s in range(32):
        x, ky = 4 + s * STEP, 5
        pre = f"Step {i+1}.{s+1}"
        if s in notes:
            ln, v, k = notes[s]
            w = ln * STEP - 4
            if k == "g":
                p.rect(f"{pre} / Ghost", x, ky, w, 34, "steps.odd" if (s // 4) % 2 == 0 else "steps.even", 3, stroke=hue, sw=1.5)
                continue
            p.rect(f"{pre} / Lit", x, ky, w, 34, hue, 3)
            p.rect(f"{pre} / Light", x + 1, ky + 1, w - 2, 1, "depth.light")
            vy = ky + 3 + round(17 * (1 - v / 127))
            p.rect(f"{pre} / Velocity", x + 3, vy, w - 6, 2, "accent.primary_ink", 1)
            if k == "f":
                p.rect(f"{pre} / Flam", x + 3, ky + 26, 2, 5, "accent.primary_ink")
                p.rect(f"{pre} / Flam 2", x + 7, ky + 26, 2, 5, "accent.primary_ink")
            if k == "r":
                for q in range(1, 8):
                    p.rect(f"{pre} / Roll {q}", x + q * w / 8, ky + 24, 1, 7, "accent.primary_ink")
            if k in CHIP:
                chip_glyph(p, f"{pre} / Art", k, x + w / 2 - 7, ky + 19, "accent.primary_ink")
        elif s not in covered:
            tok = "steps.odd" if (s // 4) % 2 == 0 else "steps.even"
            p.rect(f"{pre} / Key", x, ky, STEP - 4, 34, tok, 3)
            p.rect(f"{pre} / Key shade", x, ky + 30, STEP - 4, 4, "panel.recess", 3)
    return p


def feel_b():
    """The row strip at the right: swing and humanise as mini knobs, value beside each."""
    p = Pic("Feel", 1280 - 1116, 9 * 44 + 24)
    p.rect("Feel / Face", 0, 0, 164, 9 * 44 + 24, "surface.panel")
    p.rect("Feel / Edge", 0, 0, 1, 9 * 44 + 24, "panel.divider")
    p.text("Feel / Swing title", "SWING", "micro", "text.placeholder", 10, 4, 60, 16, "left")
    p.text("Feel / Hum title", "HUMANIZAR", "micro", "text.placeholder", 84, 4, 70, 16, "left")
    vals = {6: (0.58, "58 %", 0.0, "—"), 7: (0.0, "—", 0.4, "6 ms"), 8: (0.0, "—", 0.25, "3 ms")}
    for i in range(9):
        y = 24 + i * 44
        if i == SEL:
            p.rect(f"Feel / Selected band {i+1}", 1, y, 163, 44, "accent.selection_tint")
        sv, st, hv, ht = vals.get(i, (0.0, "—", 0.0, "—"))
        for j, (v, t) in enumerate(((sv, st), (hv, ht))):
            cx, cy = 22 + j * 74, y + 22
            pre = f"Feel {i+1} / {'Swing' if j == 0 else 'Hum'}"
            p.arc(f"{pre} groove", cx, cy, 9, 135, 405, "knob.groove", 2)
            if v > 0:
                p.arc(f"{pre} arc", cx, cy, 9, 135, 135 + 270 * v, "knob.arc.rest", 2)
            p.disc(f"{pre} cap", cx, cy, 6.5, "knob.cap_lit")
            a = math.radians(135 + 270 * v)
            p.line(f"{pre} pointer", cx + 1.5 * math.cos(a), cy + 1.5 * math.sin(a), cx + 5.5 * math.cos(a), cy + 5.5 * math.sin(a), "text.primary", 1.5)
            p.text(f"{pre} value", t, "value", "text.primary" if v > 0 else "text.placeholder", cx + 14, y + 12, 40, 20, "left")
    return p


def lanes_b():
    """One lane under tabs: the selected row's velocities as bars on the same steps."""
    LH = 820 - 480
    p = Pic("Lane", W, LH)
    p.rect("Lane / Face", 0, 0, W, LH, "surface.panel")
    p.rect("Lane / Divider", 0, 0, W, 1, "panel.divider")
    p.rect("Lane / Tab strip", 0, 1, W, 28, "surface.toolbar")
    LW = LH - 48
    p.rect("Lane / Well", 214, 36, 32 * STEP + 4, LW, "editor.row_white")
    for i in range(33):
        x = 214 + 2 + i * STEP
        p.rect(f"Lane / Line {i}", x, 36, 1, LW, "lines.bar" if i % 16 == 0 else "lines.beat" if i % 4 == 0 else "lines.grid")
    for k, frac in enumerate((0.25, 0.5, 0.75)):
        p.rect(f"Lane / Level {k+1}", 214, 36 + LW * (1 - frac), 32 * STEP + 4, 1, "lines.grid")
    for j, (s, ln, v, kind) in enumerate(NOTES[SEL]):
        x = 214 + 4 + s * STEP
        hgt = round((LW - 8) * v / 127)
        p.rect(f"Lane / Bar {j+1}", x + 2, 36 + LW - hgt, STEP - 8, hgt, "hue.tone", 2)
        p.text(f"Lane / Bar value {j+1}", str(v), "micro", "text.secondary", x - 2, 36 + LW - hgt - 14, STEP, 12, "center")
    p.text("Lane / Row", "Hi-hat", "title", "text.primary", 16, 40, 160, 20, "left")
    p.text("Lane / Row hint", "Velocidad de cada paso;", "label", "text.placeholder", 16, 62, 180, 16, "left")
    p.text("Lane / Row hint 2", "arrastra para cambiarla.", "label", "text.placeholder", 16, 78, 180, 16, "left")
    for word, y in [("127", 36), ("64", 36 + LW // 2 - 6), ("1", 36 + LW - 12)]:
        p.text(f"Lane / Scale {word}", word, "micro", "text.placeholder", 180, y, 28, 12, "right")
    return p


DIRECTIONS = {
    "A": {"title": "A · Filas serenas", "parts": [("Toolbar", toolbar_a, 0, 0), ("Header", header_a, 0, 32), ("Rows", rows_a, 0, 56),
                                                 ("Grid", grid_a, 260, 56), ("Lanes", lanes_a, 0, 628)]},
    "B": {"title": "B · Pads y pasos", "parts": [("Top", header_b, 0, 0), ("Pads", pads_b, 0, 80), ("Steps", steps_face_b, 206, 80),
                                                ("Feel", feel_b, 1116, 56), ("Ruler", ruler_b, 0, 56), ("Lane", lanes_b, 0, 480)]
          + [(f"Steps row {i+1}", (lambda i=i: steps_row_b(i)), 206, 80 + i * 44) for i in range(9)]},
}

# component instances on top: (family, variant props, x, y, {text layer: words}, width or None)
INSTANCES = {
    "A": [("Dropdown", {"State": "rest"}, 40, 4, {"Value": "Kit › Groove"}, 150),
          ("Button", {"Content": "Icon", "State": "on"}, 250, 6, {}, None),
          ("Dropdown", {"State": "rest"}, 282, 4, {"Value": "Repetir 1/16"}, 120),
          ("Dropdown", {"State": "rest"}, 462, 4, {"Value": "1/16"}, 64),
          ("Toggle", {"Kind": "Dot", "State": "on"}, 534, 6, {"Label": "Imán"}, None),
          ("Toggle", {"Kind": "Dot", "State": "on"}, 630, 6, {"Label": "Fantasmas"}, 74),
          ("Toggle", {"Kind": "Dot", "State": "rest"}, 710, 6, {"Label": "Plegar"}, 56),
          ("Dropdown", {"State": "rest"}, 772, 4, {"Value": "Sin tonalidad"}, 116),
          ("Button", {"Content": "Text", "State": "rest"}, 1140, 6, {"Label": "Cuantizar"}, None)],
    "B": [("Segmented", {"Segments": "3", "State": "rest"}, 160, 16, {"Segment 1": "Rejilla", "Segment 2": "Pasos", "Segment 3": "Partitura"}, None),
          ("Segmented", {"Segments": "4", "State": "rest"}, 500, 16, {"Segment 1": "8", "Segment 2": "16", "Segment 3": "32", "Segment 4": "64"}, None),
          ("Toggle", {"Kind": "Lamp", "State": "on"}, 836, 18, {"Label": "Repetir 1/16"}, None),
          ("Button", {"Content": "Text", "State": "rest"}, 1196, 18, {"Label": "Cuantizar"}, None),
          ("Tab", {"State": "active"}, 214, 483, {"Label": "Velocidad"}, None),
          ("Tab", {"State": "rest"}, 314, 483, {"Label": "Apertura"}, None),
          ("Tab", {"State": "rest"}, 414, 483, {"Label": "Afinación"}, None)],
}
