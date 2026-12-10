"""Page «03 Desk», v2 of boards 5 and 6 (desk-v2/ideas.md, the ranked «draw in v2» list), and the
owner's answers of 2026-12-09 (the Appearance rows). Registers its boards into desk.BOARDS."""
import math
from PIL import ImageFont
from svgkit import Pic
import desk
from desk import (BOARDS, title, notes_pic, mini_knob, glass_led, name_key, fill_path, step_x, ST_W, ST_H,
                  RK_ROW, SHADOW)

FONTS = "F:/projects/daw-r47/integration/crates/cantus-ui/assets/fonts/BarlowSemiCondensed-"
ROLE = {"label": ("Regular", 11), "body": ("Regular", 12), "control": ("Medium", 12), "value": ("Regular", 12),
        "section": ("SemiBold", 11), "title": ("Medium", 13), "micro": ("SemiBold", 9), "hero": ("Light", 18)}
_F = {}


def tw(s, role):
    """The text's width in pt, measured with the app's own font."""
    w, size = ROLE[role]
    if (w, size) not in _F:
        _F[(w, size)] = ImageFont.truetype(FONTS + w + ".ttf", size)
    if role == "micro":
        s = s.upper()
    return _F[(w, size)].getlength(s) + (0.3 * len(s) if role == "micro" else 0)


def engine_tag(p, pre, x, y, word="requiere motor", ink="text.readout", edge="text.readout"):
    """A small tag for what needs model or engine work: gold outline, gold ink."""
    w = tw(word, "micro") + 10
    p.rect(f"{pre} / Tag", x, y, w, 14, None, 3, stroke=edge, sw=1)
    p.text(f"{pre} / Tag text", word, "micro", ink, x, y, w, 14, "center")
    return w


# ------------------------------------------------------------------ board 6 v2: the rack
PLAY = 6
KIT_PADS = {"Bombo": {0: 1.0, 4: 1.0, 8: 1.0, 10: 0.4, 12: 1.0, 15: 0.8},
            "Caja": {4: 1.0, 7: 0.7, 11: 0.9, 12: 1.0, 15: 0.4}}
TECH = {("Bombo", 15): "roll", ("Caja", 11): "flam", ("Bajo", 11): "x2"}
CHANCE = {("Bajo", 8): 0.6, ("Bajo", 14): 0.35}
BAJO = {0: 1.0, 3: 0.7, 6: 1.0, 8: 1.0, 11: 0.7, 14: 0.4}
ARPA = {k: (1.0, 0.4, 0.7, 0.4)[(k // 2) % 4] for k in range(0, 16, 2)}
# (step, length in steps, pitch)
CHORDS = [(s, 4, n) for s, ch in ((0, (60, 64, 67)), (4, (57, 60, 64)), (8, (65, 69, 72)), (12, (67, 71, 74))) for n in ch]
LEAD = [(0, 2, 72), (2, 1, 74), (3, 1, 76), (4, 3, 79), (7, 1, 77), (8, 2, 76), (10, 2, 74), (12, 1, 72), (13, 1, 71), (14, 2, 69)]
ROWS = [  # name, family, kind, state, content
    ("Tympanum", "dynamics", "kit", "rest", None),
    ("Bombo", "dynamics", "pad", "rest", KIT_PADS["Bombo"]),
    ("Caja", "dynamics", "pad", "rest", KIT_PADS["Caja"]),
    ("Bajo", "source", "row", "selected", BAJO),
    ("Acordes", "output", "notes", "hover", CHORDS),
    ("Lead", "modulation", "notes", "muted", LEAD),
    ("Arpa", "tone", "row", "rest", ARPA),
]
LANE_H = 40
W6 = step_x(15) + ST_W + 12


def lit_fill(p, pre, x, y, vel, tech, chance, off, lit, edge):
    """The lit fill to its velocity; a flam's grace tick, a repeat's or roll's sub-blocks, chance's notch."""
    hh = ST_H * vel
    top = y + ST_H - hh
    if tech == "flam":
        p.rect(f"{pre} / Grace", x, y + ST_H - hh * 0.5, 3, hh * 0.5, lit, 1)
        x0, w = x + 5, ST_W - 5
    else:
        x0, w = x, ST_W
    n = {"x2": 2, "roll": 4}.get(tech, 1)
    bw = (w - (n - 1)) / n
    for k in range(n):
        bx = x0 + k * (bw + 1)
        p.rect(f"{pre} / Lit {k+1}", bx, top, bw, hh, lit, 2 if n == 1 else 1)
        p.rect(f"{pre} / Level {k+1}", bx + (2 if n == 1 else 0.5), top, bw - (4 if n == 1 else 1), 1.5, edge)
    if chance is not None:
        X1 = x0 + w
        fill_path(p, f"{pre} / Notch", lambda X, Y: f"M {X(X1 - 7):.2f} {Y(top):.2f} L {X(X1):.2f} {Y(top):.2f} L {X(X1):.2f} {Y(top + 7):.2f} Z", off)


def step2(p, pre, x, y, fam, beat, vel, muted=False, tech=None, chance=None):
    off = f"desk.rack.beat.{fam}" if beat % 2 else "steps.odd"
    p.rect(f"{pre}", x, y, ST_W, ST_H, off, 2)
    if vel:
        lit, edge = ("text.disabled", "text.placeholder") if muted else ("desk.rack.step.lit", "desk.rack.step.edge")
        lit_fill(p, pre, x, y, vel, tech, chance, off, lit, edge)


def row_ground(p, pre, y, st, h=RK_ROW - 1):
    p.rect(f"{pre} / Ground", 0, y, W6, h, "surface.tile" if st == "hover" else "surface.panel")
    if st == "selected":
        p.rect(f"{pre} / Selection", 0, y, W6, h, "accent.selection_tint")
    # RA3: one playing column, a band across every row
    p.rect(f"{pre} / Playing", step_x(PLAY) - 2, y, ST_W + 4, h, "desk.rack.playing")


def rack_row2(p, pre, y, i, row):
    name, fam, kind, st, content = row
    row_ground(p, pre, y, st)
    cy = y + (RK_ROW - 1) / 2
    # RA1: LED and knobs keep their columns for pads; only the key indents
    glass_led(p, f"{pre} / LED", 12, cy, st != "muted")
    mini_knob(p, f"{pre} / Pan", 34, cy, 0.36 if st == "hover" else (0.5 if i % 3 else 0.42), 0.5, "hover" if st == "hover" else "rest")
    mini_knob(p, f"{pre} / Vol", 56, cy, 0.78 if i % 2 else 0.66, 0.78, "rest")
    if kind != "pad":
        p.rect(f"{pre} / Number", 72, cy - 10, 22, 20, "desk.rack.number", 3)
        if st == "hover":
            p.rect(f"{pre} / Number edge", 72, cy - 10, 22, 20, None, 3, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Number value", str(i + 1), "value", "desk.rack.number_ink", 72, cy - 10, 22, 20, "center")
    kx = 116 if kind == "pad" else 100
    word = name + ("  ▾" if kind == "kit" else "")
    name_key(p, f"{pre} / Key", kx, cy - 12, 248 - kx, 24, fam, word, selected=(st == "selected"), sub=(kind == "pad"))
    ink = f"desk.rack.key.{fam}." + ("lit_ink" if st == "selected" else ("sub_ink" if kind == "pad" else "ink"))
    if kind == "kit":
        p.text(f"{pre} / Key / Pads", "2 de 8", "label", ink, 248 - 50, cy - 12, 44, 24, "right")
        # RA2: the pads' hits merged, one tick per step, height by velocity
        base = cy + 11
        p.rect(f"{pre} / Hits base", step_x(0), base, step_x(15) + ST_W - step_x(0), 1, "desk.rack.hit_base")
        for s in range(16):
            v = max(KIT_PADS["Bombo"].get(s, 0), KIT_PADS["Caja"].get(s, 0))
            if v:
                h = 5 + 17 * v
                p.rect(f"{pre} / Hit {s+1}", step_x(s) + ST_W / 2 - 1.5, base - h, 3, h, "desk.clip.dynamics.note", 1)
        return
    if name == "Arpa":
        p.text(f"{pre} / Key / Hint", "Alt+clic: pasos", "micro", ink, 248 - 80, cy - 12, 74, 24, "right")
    if kind == "notes":
        # RA2: a mini piano roll in the arrangement's note colour; the beat bands kept at 45 %
        for g in (1, 3) if st != "muted" else ():  # a muted row drops its beat tint: its dim notes need 3:1
            x0 = step_x(g * 4) - 2
            p.rect(f"{pre} / Band {g+1}", x0, cy - ST_H / 2, step_x(g * 4 + 3) + ST_W + 2 - x0, ST_H, f"desk.rack.band.{fam}", 2)
        lo = min(n for _, _, n in content)
        hi = max(n for _, _, n in content)
        top, bot = cy - 12.5, cy + 12.5
        note = "desk.clip.muted.note" if st == "muted" else f"desk.clip.{fam}.note"
        for k, (s, d, n) in enumerate(content):
            yy = bot - 3 - (n - lo) / (hi - lo) * (bot - top - 3)
            x0 = step_x(s)
            x1 = step_x(s + d - 1) + ST_W
            p.rect(f"{pre} / Note {k+1}", x0, yy, x1 - x0, 3, note, 1.5)
        return
    for s in range(16):
        step2(p, f"{pre} / Step {s+1}", step_x(s), cy - ST_H / 2, fam, s // 4, content.get(s), muted=(st == "muted"),
              tech=TECH.get((name, s)), chance=CHANCE.get((name, s)))


def lane2(p, pre, y):
    """RB1: the per-step lane under Bajo, Probability chosen; bars only for lit steps."""
    p.rect(f"{pre} / Ground", 0, y, W6, LANE_H - 1, "desk.rack.lane")
    p.rect(f"{pre} / Playing", step_x(PLAY) - 2, y, ST_W + 4, LANE_H - 1, "desk.rack.playing")
    lw = tw("Carril", "label")
    p.text(f"{pre} / Label", "Carril", "label", "text.secondary", 100, y + 4, lw + 4, 16, "left")
    vx = 100 + lw + 6
    vw = tw("Probabilidad", "control")
    p.text(f"{pre} / Value", "Probabilidad", "control", "text.primary", vx, y + 4, vw + 4, 16, "left")
    p.text(f"{pre} / Chevron", "▾", "label", "text.primary", vx + vw + 4, y + 4, 10, 16, "center")
    engine_tag(p, pre, 100, y + 22)
    base = y + LANE_H - 7
    p.rect(f"{pre} / Base", step_x(0), base, step_x(15) + ST_W - step_x(0), 1, "desk.rack.lane_base")
    for s, _ in BAJO.items():
        v = CHANCE.get(("Bajo", s), 1.0)
        h = (LANE_H - 14) * v
        x = step_x(s) + ST_W / 2 - 5
        p.rect(f"{pre} / Bar {s+1}", x, base - h, 10, h, "desk.rack.step.lit" if v >= 1 else "desk.rack.lane_low", 1)
        if v < 1:
            p.text(f"{pre} / Bar {s+1} / Value", f"{round(v * 100)} %", "label", "text.secondary", x + 12, base - h - 2, 34, 14, "left")


def rack_header2(name):
    """RA5: labels 11 pt, values 12 pt, 6 pt label to value, 20 pt between units; «Pasos 16» over the grid's end."""
    p = Pic(name, W6, 34)
    p.rect(f"{name} / Ground", 0, 0, W6, 33, "surface.panel", 6)
    p.rect(f"{name} / Line", 0, 33, W6, 1, "panel.divider")
    x = 12
    for k, (lab, val) in enumerate((("Patrón", "Estribillo"), ("Rejilla", "1/16"), ("Velocidad", "100"), ("Groove", "Ninguno"))):
        lw, vw = tw(lab, "label"), tw(val, "value")
        p.text(f"{name} / Unit {k+1} / Label", lab, "label", "text.secondary", x, 8, lw + 4, 18, "left")
        p.text(f"{name} / Unit {k+1} / Value", val, "value", "text.primary", x + lw + 6, 8, vw + 6, 18, "left")
        x += lw + 6 + vw + 20
    lw = tw("Swing", "label")
    p.text(f"{name} / Swing / Label", "Swing", "label", "text.secondary", x, 8, lw + 4, 18, "left")
    mini_knob(p, f"{name} / Swing / Knob", x + lw + 6 + 10, 17, 0.62, 0.5, "rest")
    p.text(f"{name} / Swing / Value", "12 %", "value", "text.primary", x + lw + 6 + 20 + 6, 8, tw("12 %", "value") + 6, 18, "left")
    end = step_x(15) + ST_W
    vw, lw = tw("16", "value"), tw("Pasos", "label")
    p.text(f"{name} / Steps / Value", "16", "value", "text.primary", end - vw - 4, 8, vw + 4, 18, "right")
    p.text(f"{name} / Steps / Label", "Pasos", "label", "text.secondary", end - vw - 6 - lw - 4, 8, lw + 4, 18, "right")
    p.rect(f"{name} / Playhead tick", step_x(PLAY), 31, ST_W, 2, "accent.highlight")
    return p


def rack_rows2(name, first, last, lane_after=None):
    ys, y = [], 0
    for i in range(first, last + 1):
        ys.append(y)
        y += RK_ROW + (LANE_H if i == lane_after else 0)
    p = Pic(name, W6, y)
    for k, i in enumerate(range(first, last + 1)):
        rack_row2(p, f"{name} / {i+1}", ys[k], i, ROWS[i])
        if i == lane_after:
            lane2(p, f"{name} / Lane", ys[k] + RK_ROW)
    if first == 0:  # RA1: the tree from the kit key to its pads
        x = 108
        y0, y1 = (RK_ROW - 1) / 2 + 12, RK_ROW + (RK_ROW - 1) / 2 + RK_ROW
        p.rect(f"{name} / Tree", x, y0, 1, y1 - y0, "desk.rack.tree")
        for r in (1, 2):
            p.rect(f"{name} / Tree tick {r}", x, r * RK_ROW + (RK_ROW - 1) / 2, 8, 1, "desk.rack.tree")
    return p


def chooser(name):
    """RB1's chooser, open: the lane's unit under the hand and its menu."""
    items = [("Velocidad", False), ("Probabilidad", True), ("Paneo", True), ("Tono fino", True), ("Liberación", False),
             ("Repetición", True), None, ("Bloquear parámetro…", True)]
    W = 250
    p = Pic(name, W, 34 + 22 * 7 + 9 + 8)
    lw = tw("Carril", "label")
    p.rect(f"{name} / Unit box", 0, 4, lw + 6 + tw("Probabilidad", "control") + 26, 22, "control.well.hover", 3, stroke="lines.control_edge", sw=1)
    p.text(f"{name} / Label", "Carril", "label", "text.secondary", 6, 7, lw + 4, 16, "left")
    vx = 6 + lw + 6
    p.text(f"{name} / Value", "Probabilidad", "control", "text.primary", vx, 7, tw("Probabilidad", "control") + 4, 16, "left")
    p.text(f"{name} / Chevron", "▾", "label", "text.primary", vx + tw("Probabilidad", "control") + 4, 7, 10, 16, "center")
    my = 30
    mh = 22 * 7 + 9 + 8
    p.rect(f"{name} / Menu", 0, my, W, mh, "menu.face", 4, stroke="menu.edge", sw=1)
    y = my + 4
    for k, it in enumerate(items):
        if it is None:
            p.rect(f"{name} / Separator", 8, y + 4, W - 16, 1, "menu.separator")
            y += 9
            continue
        word, motor = it
        chosen = word == "Probabilidad"
        if chosen:
            p.rect(f"{name} / Item {k+1} / Hover", 4, y, W - 8, 22, "menu.row_hover", 3)
        p.text(f"{name} / Item {k+1}", word, "body", "menu.text", 14, y, 150, 22, "left")
        if motor:
            tw_ = tw("motor", "micro") + 10
            p.rect(f"{name} / Item {k+1} / Tag", W - 12 - tw_, y + 4, tw_, 14, None, 3, stroke="text.readout", sw=1)
            p.text(f"{name} / Item {k+1} / Tag text", "motor", "micro", "menu.text" if chosen else "text.readout", W - 12 - tw_, y + 4, tw_, 14, "center")
        y += 22
    return p


def step_key2(name):
    rows = [("off0", "Apagado · tiempo liso"), ("off1", "Apagado · tiempo teñido"), ("v1", "Encendido · 100 %"),
            ("v7", "Encendido · 70 %"), ("v4", "Encendido · 40 %"), ("chance", "Probabilidad 60 % (muesca)"),
            ("x2", "Repetición × 2"), ("flam", "Floreo (flam)"), ("roll", "Redoble"), ("play", "Sonando (columna)"),
            ("hover", "Rejilla bajo la mano")]
    col = 6
    p = Pic(name, 470, col * 30)
    for k, (key, lab) in enumerate(rows):
        x, y = (k // col) * 240, (k % col) * 30
        pre = f"{name} / {k+1}"
        if key == "hover":
            lw = tw("Rejilla", "label")
            p.rect(f"{pre} / Box", x - 4, y + 1, lw + 6 + tw("1/16", "value") + 24, 22, "control.well.hover", 3, stroke="lines.control_edge", sw=1)
            p.text(f"{pre} / Label", "Rejilla", "label", "text.secondary", x, y + 3, lw + 4, 18, "left")
            p.text(f"{pre} / Value", "1/16", "value", "text.primary", x + lw + 6, y + 3, 30, 18, "left")
            p.text(f"{pre} / Chevron", "▾", "label", "text.primary", x + lw + 6 + tw("1/16", "value") + 4, y + 3, 10, 18, "center")
            p.text(f"{pre} / Caption", lab, "label", "text.secondary", x + 110, y + 3, 120, 18, "left")
            continue
        if key == "play":
            p.rect(f"{pre} / Band", x - 2, y - 2, ST_W + 4, ST_H + 4, "desk.rack.playing")
        vel = {"v1": 1.0, "v7": 0.7, "v4": 0.4, "chance": 1.0, "x2": 0.7, "flam": 0.9, "roll": 0.8, "play": 1.0}.get(key)
        step2(p, pre, x, y, "source", 1 if key == "off1" else 0, vel, tech={"x2": "x2", "flam": "flam", "roll": "roll"}.get(key),
              chance=0.6 if key == "chance" else None)
        p.text(f"{pre} / Label", lab, "label", "text.secondary", x + ST_W + 10, y + 3, 150, 18, "left")
        if key in ("chance", "x2"):
            engine_tag(p, pre, x + ST_W + 14 + tw(lab, "label"), y + 5, "motor")
    return p


def board6v2():
    lines = [
        "v2 sobre v1 (ideas.md, lista 1, 3 y 8). El kit suma los golpes de sus pads (alto = velocidad) y «2 de 8» pasa a su tecla;",
        "los pads conservan las columnas de LED y mandos, solo la tecla se sangra, con una línea de árbol.",
        "Acordes y Lead muestran sus notas en el color de las notas del arreglo (Lead silenciada: tinta apagada). Arpa sigue en pasos.",
        "Carril por paso bajo Bajo: Probabilidad, muesca en los pasos 9 y 15 (60 %, 35 %) y una repetición × 2 en el 12.",
        "Probabilidad, repetición, paneo y tono por paso requieren modelo y motor (BACKLOG §C 18); velocidad y liberación no.",
        "Una columna de reproducción (banda y marca) en vez de siete contornos. Floreo en Caja 12, redoble en Bombo 16.",
        "Cabecera a un ritmo: 6 pt de etiqueta a valor, 20 pt entre unidades; «Pasos 16» alineado al final de la rejilla.",
        "Contraste (Calma / Noche / Papel): notas sobre la fila ≥ 6,57 / 6,59 / 4,56; golpes del kit 10,1 / 10,1 / 6,19;",
        "encendido sobre apagado 3,56 / 3,56 / 3,88 (Papel antes 5,66); sobre tiempo teñido ≥ 3,01 / 3,01 / 3,33;",
        "barra del carril bajo 100 % 3,13 / 3,14 / 3,01; Lead silenciada ≥ 3,20 / 3,23 / 3,02.",
    ]
    y_rows = 62 + 34
    return [
        ("Title", lambda: title("Title", 1200, "Rack · filas v2 (ideas.md 1, 3 y 8) · aprobado 2026-12-10",
                                "Las filas muestran su música, los pads conservan las columnas, un carril por paso, una sola columna de reproducción."), 20, 12),
        ("Rack ground", lambda: (lambda p: (p.rect("Rack ground / Ground", 0, 0, W6, 34 + 7 * RK_ROW + LANE_H, "surface.panel", 6), p)[1])(Pic("Rack ground", W6, 34 + 7 * RK_ROW + LANE_H)), 20, 62),
        ("Rack header", lambda: rack_header2("Rack header"), 20, 62),
        ("Rows 1-3", lambda: rack_rows2("Rows 1-3", 0, 2), 20, y_rows),
        ("Rows 4", lambda: rack_rows2("Rows 4", 3, 3, lane_after=3), 20, y_rows + 3 * RK_ROW),
        ("Rows 5-7", lambda: rack_rows2("Rows 5-7", 4, 6), 20, y_rows + 4 * RK_ROW + LANE_H),
        ("Chooser caption", lambda: notes_pic("Chooser caption", 460, ["El selector del carril, abierto · necesita modelo (BACKLOG §C 18)"]), 740, 62),
        ("Chooser", lambda: chooser("Chooser"), 740, 82),
        ("Key caption", lambda: notes_pic("Key caption", 460, ["Estados del paso (canal Bajo)"]), 740, 316),
        ("Step key", lambda: step_key2("Step key"), 744, 338),
        ("Legend", lambda: notes_pic("Legend", 700, lines), 20, 62 + 34 + 7 * RK_ROW + LANE_H + 16),
    ]


BOARDS["D6v2"] = ("6 v2 · Rack", 1400, 2480, 1240, 600, board6v2)


# ------------------------------------------------------------------ board 5 v2: the arrangement
from desk import clip_content as clip_content_v1, _rng

A_HW, A_BW, A_ROW = 190, 74, 44
SLOTS = (81, 62, 43, 24)  # slot left edges, measured from the header's right edge (A1)
# name, family, subline, state at rest (A), state playing (B), clips, kit lightness, meter level (B), clipped
ARR2 = [
    ("Bombo", "dynamics", "Tympanum · Kit", "rest", "rest", [(1, 7, "kick", {}), (7, 10, "kick", {})], "up", 0.78, False),
    ("Caja", "dynamics", "Tympanum · Kit", "hover", "rest", [(3, 7, "snare", {}), (7, 10, "snare", {})], None, 0.70, False),
    ("Hi-hat", "dynamics", "Tympanum · Kit", "muted", "muted", [(1, 10, "hat", {"muted": "track"})], "down", None, False),
    ("Bajo", "source", "Fides · Sub", "soloed", "rest", [(3, 7, "bass", {}), (7, 10, "bass", {})], None, 0.66, False),
    ("Acordes", "output", "Chorda · Piano", "selected", "selected", [(3, 7, "chords", {}), (7, 10, "chords", {"selected": 1})], None, 0.58, False),
    ("Lead", "modulation", "Nitor · Sierra", "rest", "rest", [(1, 3, "lead", {"muted": "clip"}), (7, 10, "lead", {})], None, None, False),
    ("Pad", "tone", "Nitor · Cuerdas", "automated", "automated", [(1, 10, "pad", {"loop": 2})], None, 0.50, False),
    ("Voz", "space", "Entrada 1 · mono", "armed", "armed", [(3, 9.5, "audio", {})], None, 0.92, True),
    ("Arpa", "source", "Arcus · Arpa", "rest", "rest", None, None, 0.55, False),
    ("Filtro · Pad", None, "Pad › Corte", "rest", "rest", [(1, 10, "auto", {})], None, None, False),
]
ARPA_A = [(3, 5, "arp", {"ghost": 1}), (5, 7, "arp", {"dragged": 1, "linked": 1}), (7, 10, "arp", {"linked": 1})]
ARPA_B = [(3, 5, "arp", {"linked": 1, "siblings": 1, "hover": 1}), (5, 7, "arp", {"linked": 1, "siblings": 1}),
          (7, 10, "arp", {"linked": 1, "siblings": 1})]
CLIPNAME2 = {"kick": "Bombo", "snare": "Caja", "hat": "Hi-hat", "bass": "Bajo", "chords": "Acordes", "lead": "Lead",
             "pad": "Pad", "audio": "Voz", "arp": "Arpa", "auto": "Corte"}
CHORD_SEQ = [("C", (60, 64, 67)), ("Am", (57, 60, 64)), ("F", (53, 57, 60)), ("G", (55, 59, 62))]


def fit(s, avail, role):
    if tw(s, role) <= avail:
        return s
    while s and tw(s + "…", role) > avail:
        s = s[:-1]
    return (s.rstrip() + "…") if s else ""


def curve_glyph(p, pre, x, y, ink, sw=1.6):
    """The automation glyph: a 10 × 6 pt step curve (A1), never the letter A."""
    p.path(pre, lambda X, Y: f"M {X(x):.2f} {Y(y + 6):.2f} L {X(x + 3):.2f} {Y(y + 6):.2f} L {X(x + 6):.2f} {Y(y):.2f} L {X(x + 10):.2f} {Y(y):.2f}", ink, sw)


def arr_header2(p, pre, x, y, w, h, i, row, st, level=None, clipped=False, tint="t10"):
    name, fam, sub, _, _, _, _, _, _ = row
    sel = st.startswith("selected")
    if fam:
        step = {"t10": "t18", "t18": "t26"}[tint] if st == "hover" else tint
        body = f"desk.strip.{fam}.{step}" + ("_sel" if sel else "")  # its own colour lifted: the blue stays in the outline
    else:
        body = "control.well.hover" if st == "hover" else ("mixer.strip_selected" if sel else "surface.tile")
    p.rect(f"{pre} / Tile", x, y, w, h - 1, body)
    if sel:
        p.rect(f"{pre} / Outline", x, y, w, h - 1, None, 0, stroke="accent.highlight", sw=1)
    p.rect(f"{pre} / Colour", x, y, 3, h - 1, f"hue.{fam}" if fam else "accent.automated")
    sec = ("desk.strip.ink_sel" if sel else {"t18": "desk.strip.ink_t18", "t26": "desk.strip.ink_t26"}.get(step if fam else "t10", "text.secondary"))
    R = x + w
    avail = (R - SLOTS[0] - 4) - (x + 24)
    ny = y + (h - 32) / 2
    p.text(f"{pre} / Number", str(i + 1), "label", sec, x + 7, ny, 15, 16, "left")
    p.text(f"{pre} / Name", fit(name, avail, "control"), "control", "text.primary", x + 24, ny, avail, 16, "left")
    p.text(f"{pre} / Subline", fit(sub, avail, "label"), "label", sec, x + 24, ny + 16, avail, 14, "left")
    on = {"muted": {"M"}, "soloed": {"S"}, "armed": {"arm"}, "automated": {"auto"}, "muted_armed": {"M", "arm"},
          "selected_automated": {"auto"}}.get(st, set())
    by = y + (h - 1 - 16) / 2
    for slot, key in zip(SLOTS, ("M", "S", "arm", "auto")):
        sx = R - slot
        sp = f"{pre} / Slot {key}"
        if key in on:
            if key == "arm":
                desk.record_dot(p, f"{sp} / Dot", sx + 8, by + 8, 5)
            else:
                fill = {"M": "hue.dynamics", "S": "desk.badge.solo", "auto": "desk.badge.auto"}[key]
                p.rect(f"{sp} / Badge", sx, by, 16, 16, fill, 3)
                if key == "auto":
                    curve_glyph(p, f"{sp} / Curve", sx + 3, by + 5, "accent.primary_ink")
                else:
                    p.text(f"{sp} / Glyph", key, "label", "accent.primary_ink", sx, by, 16, 16, "center")
        elif st == "hover":
            if key == "arm":
                p.disc(f"{sp} / Dot", sx + 8, by + 8, 3.5, sec)
            elif key == "auto":
                curve_glyph(p, f"{sp} / Curve", sx + 3, by + 5, sec)
            else:
                p.text(f"{sp} / Glyph", key, "label", sec, sx, by, 16, 16, "center")
    if level:  # B1: a 3-pt meter on the right edge, only while sound plays
        top, bot = y + 6, y + h - 7
        hh = (bot - top) * level
        p.rect(f"{pre} / Meter", R - 5, bot - hh, 3, hh, "desk.meter.header", 1)
        if clipped:
            p.rect(f"{pre} / Peak ring", R - 6, top - 1, 5, 4, "accent.primary_ink", 1)
            p.rect(f"{pre} / Peak", R - 5, top, 3, 2, "accent.record")


def dashed_rect(p, pre, x, y, w, h, tok, on=3, off=3):
    """A5: the drag ghost as a dashed 1-pt outline, drawn as dashes."""
    k = 0
    for (x0, y0, dx, dy, L) in ((x, y, 1, 0, w), (x, y + h - 1, 1, 0, w), (x, y, 0, 1, h), (x + w - 1, y, 0, 1, h)):
        t = 0
        while t < L:
            d = min(on, L - t)
            p.rect(f"{pre} / Dash {k}", x0 + dx * t, y0 + dy * t, d if dx else 1, d if dy else 1, tok)
            k += 1
            t += on + off


def notes_seq(kind, b):
    if kind == "chords":
        out = []
        for half in (0, 1):
            _, ch = CHORD_SEQ[(b * 2 + half) % 4]
            out += [(half * 2, 1.9, n) for n in ch]
        return out
    if kind == "pad":
        ch = ((48, 55, 60), (45, 52, 57))[(b - 1) % 2]
        return [(0, 3.9, n) for n in ch]


def notes_content(p, pre, kind, b0, b1, cx0, bw, top, bot, note):
    lo, hi = {"chords": (53, 67), "pad": (45, 60)}[kind]
    H = bot - top
    nh = max(3.0, H / (hi - lo + 1))
    beat = bw / 4
    for b in range(b0, b1):
        for k, (t, d, n) in enumerate(notes_seq(kind, b)):
            yy = bot - nh - (n - lo) / (hi - lo) * (H - nh)
            p.rect(f"{pre} / Note {b}.{k}", cx0 + (b - b0) * bw + t * beat + 0.5, yy, d * beat - 1, nh, note, min(1.5, nh / 2))


def audio2(p, pre, x0, x1, top, bot, fill, line, a, bw, bar_at, c0, c1, hover=False):
    """B2: the wave shaped by its fades (equal power), a gap at bar 5, the gain line where it is not flat."""
    r = _rng(3)
    mid, amp = (top + bot) / 2, (bot - top) / 2
    n = int((x1 - x0) / 2)
    fade = 0.5
    pts = []
    for k in range(n + 1):
        x = x0 + k * (x1 - x0) / n
        b = bar_at(x)
        env = 0.3 + 0.7 * abs(math.sin((b - c0) * math.pi * 2.1)) ** 0.6
        if 5.0 <= b <= 5.3:
            env = 0.04
        if b - c0 < fade:
            env *= math.sin((b - c0) / fade * math.pi / 2)
        if c1 - b < fade:
            env *= math.sin(max(0.0, c1 - b) / fade * math.pi / 2)
        pts.append((x, amp * env * (0.55 + 0.45 * r())))
    fill_path(p, f"{pre} / Wave", lambda X, Y: "M " + " L ".join(f"{X(x):.1f} {Y(mid - q):.1f}" for x, q in pts) + " L " +
              " L ".join(f"{X(x):.1f} {Y(mid + q):.1f}" for x, q in reversed(pts)) + " Z", fill)
    xs, xe = a(c0), a(c1)
    for nm, xa, xb, up in (("Fade in", xs, a(c0 + fade), True), ("Fade out", a(c1 - fade), xe, False)):
        if xb < x0 or xa > x1:
            continue
        def d(X, Y, xa=xa, xb=xb, up=up):
            q = []
            for k in range(13):
                t = k / 12
                g = math.sin(t * math.pi / 2) if up else math.cos(t * math.pi / 2)
                q.append(f"{X(xa + t * (xb - xa)):.1f} {Y(bot - g * (bot - top)):.1f}")
            return "M " + " L ".join(q)
        p.path(f"{pre} / {nm}", d, line, 1.0)
    # the gain envelope, drawn because it is not flat (pulled down over the gap at bar 5)
    gy, dy = top + 3, bot - 5
    raw = [(xs, gy), (a(4.85), gy), (a(4.98), dy), (a(5.32), dy), (a(5.45), gy), (xe, gy)]
    lo_x, hi_x = max(x0, xs), min(x1, xe)
    pts2 = []
    for (xa, ya), (xb, yb) in zip(raw, raw[1:]):  # the polyline clipped to the visible body
        for xq, yq in ((xa, ya), (xb, yb)):
            if lo_x <= xq <= hi_x:
                pts2.append((xq, yq))
        for edge in (lo_x, hi_x):
            if xa < edge < xb:
                pts2.append((edge, ya + (yb - ya) * (edge - xa) / (xb - xa)))
    pts2 = sorted(set(pts2))
    p.path(f"{pre} / Gain", lambda X, Y: "M " + " L ".join(f"{X(q):.1f} {Y(r):.1f}" for q, r in pts2), line, 1.0)
    if hover:
        for k, gx in enumerate((a(4.98), a(5.32))):
            if lo_x + 3 <= gx <= hi_x - 3:
                p.rect(f"{pre} / Gain point {k+1}", gx - 2.5, dy - 2.5, 5, 5, line, 1)


def speaker_off(p, pre, x, y, ink):
    p.path(f"{pre} / Speaker", lambda X, Y: f"M {X(x):.1f} {Y(y + 3):.1f} L {X(x + 2):.1f} {Y(y + 3):.1f} L {X(x + 5):.1f} {Y(y):.1f} "
           f"L {X(x + 5):.1f} {Y(y + 9):.1f} L {X(x + 2):.1f} {Y(y + 6):.1f} L {X(x):.1f} {Y(y + 6):.1f} Z", ink, 1.0)
    p.line(f"{pre} / Speaker slash", x + 6.5, y + 2, x + 9.5, y + 7, ink, 1.0)


def chain_mark(p, pre, x, y, ink):
    """B4: a 10 × 6 pt chain after a linked clip's name."""
    p.rect(f"{pre} / Chain 1", x, y, 6, 5, None, 2, stroke=ink, sw=1)
    p.rect(f"{pre} / Chain 2", x + 4, y + 1, 6, 5, None, 2, stroke=ink, sw=1)


def clip2(p, pre, fam, kind, f, kit, c0, c1, a, bw, bar_at, view0, view1, y, h, sh, chords=False, hover=False):
    v0, v1 = max(c0, view0), min(c1, view1 + 1)
    if v0 >= v1:
        return
    x, w = a(v0) + 1, a(v1) - a(v0) - 2
    if f.get("ghost"):
        dashed_rect(p, f"{pre} / Ghost", x, y + 1, w, h - 2, "desk.arr.ghost")
        return
    muted = f.get("muted")
    if kind == "auto":
        body, name, ink, note, seam = "desk.clip.auto.body", None, "desk.clip.auto.ink", "desk.clip.auto.line", None
    elif muted:
        body, name, ink, note, seam = (f"desk.clip.{fam}.muted_body", f"desk.clip.{fam}.muted_name", "desk.clip.muted.ink",
                                       f"desk.clip.{fam}.muted_note", None)
    else:
        body = f"desk.clip.{fam}.body" + ({"up": "_up", "down": "_down"}.get(kit, "") if fam == "dynamics" else "")
        name, ink, note, seam = f"desk.clip.{fam}.name", f"desk.clip.{fam}.ink", f"desk.clip.{fam}.note", f"desk.clip.{fam}.seam"
    if f.get("dragged"):
        p.grad_rect(f"{pre} / Shadow", x + 1, y + 4, w, h - 2, 4, [(0, SHADOW, 0.0), (0.4, SHADOW, 0.35), (1, SHADOW, 0.5)])
        y -= 3
    p.rect(f"{pre} / Body", x, y + 1, w, h - 2, body, 3)
    if name:
        p.rect(f"{pre} / Strip", x, y + 1, w, sh, name, 3)
        p.rect(f"{pre} / Strip foot", x, y + sh - 2, w, 3, name)
    # the strip's words: the name as typed (A4), pinned at the view's left edge when the clip starts before it
    words = CLIPNAME2[kind]
    if kind == "audio":
        words = "Voz · Comp A ▾ · 3 de 5 tomas" if hover else "Voz · Comp A · 3 de 5 tomas"
    right = 0
    if kind == "audio":
        gw = tw("−2,5 dB", "label")
        p.text(f"{pre} / Gain value", "−2,5 dB", "label", ink, x + w - gw - 8, y + 1, gw + 4, sh, "right")
        right = gw + 10
    if muted == "clip":
        speaker_off(p, f"{pre} / Muted", x + w - 14, y + 2 + (sh - 10) / 2, ink)
        right = 16
    chain = 14 if f.get("linked") else 0
    shown = fit(words, w - 10 - right - chain, "section")
    p.text(f"{pre} / Name", shown, "section", ink, x + 5, y + 1, max(8, w - 8 - right), sh, "left")
    if chain and shown:
        chain_mark(p, pre, x + 5 + tw(shown, "section") + 4, y + 1 + (sh - 6) / 2, ink)
    top, bot = y + sh + 3, y + h - 4
    if chords:  # B6: chord symbols at each change, at the top of the body (56-pt rows)
        for b in range(int(v0), int(math.ceil(v1))):
            for half in (0, 1):
                cx = a(b + half / 2)
                if cx < x - 2 or cx + 28 > x + w:
                    continue
                sym = CHORD_SEQ[(b * 2 + half) % 4][0]
                p.text(f"{pre} / Chord {b}.{half}", sym, "label", ink, max(cx + 3, x + 5), top - 1, 30, 13, "left")
        top += 12
    if kind in ("kick", "snare", "hat", "bass", "lead", "arp"):
        clip_content_v1(p, pre, kind, int(v0), int(math.ceil(v1)), a(int(v0)), bw, top, bot, note)
    elif kind in ("chords", "pad"):
        notes_content(p, pre, kind, int(v0), int(math.ceil(v1)), a(int(v0)), bw, top, bot, note)
    elif kind == "audio":
        audio2(p, pre, x + 2, x + w - 2, top, bot, note, ink, a, bw, bar_at, c0, c1, hover)
        for k, wb in enumerate((4.8, 7.5)):  # warp markers on the strip's bottom edge, clear of its words
            if x < a(wb) < x + w:
                p.rect(f"{pre} / Warp {k+1}", a(wb) - 0.5, y + sh - 2, 1, 3, ink)
        if hover:  # the fade and gain handles, top corners and middle, on hover only
            for k, hx in enumerate((x + 1, x + w - 7)):
                if (k == 0 and c0 >= view0) or (k == 1 and c1 <= view1 + 1):
                    p.rect(f"{pre} / Handle {k+1}", hx, y + sh + 1, 6, 6, ink, 1)
    elif kind == "auto":
        a_top, a_bot = y + sh + 2, y + h - 3
        n = 60
        pts = []
        for k in range(n + 1):
            xb = v0 + (v1 - v0) * k / n
            ph = (xb - c0) / (c1 - c0)
            val = 0.15 + 0.75 * (ph ** 1.6) if ph < 0.66 else 0.9 - 0.6 * (ph - 0.66) / 0.34
            pts.append((a(xb), a_bot - val * (a_bot - a_top)))
        fill_path(p, f"{pre} / Area", lambda X, Y: f"M {X(pts[0][0]):.1f} {Y(a_bot):.1f} L " + " L ".join(f"{X(q):.1f} {Y(r):.1f}" for q, r in pts) +
                  f" L {X(pts[-1][0]):.1f} {Y(a_bot):.1f} Z", "desk.clip.auto.fill2")
        p.path(f"{pre} / Line", lambda X, Y: "M " + " L ".join(f"{X(q):.1f} {Y(r):.1f}" for q, r in pts), note, 1.5)
        if hover:
            q, r = pts[48]
            p.disc(f"{pre} / Point", q, r, 3, note)
            vw = tw("Corte 2,4 kHz", "label") + 10
            p.rect(f"{pre} / Value pill", q - 3, r - 22, vw, 15, "device.value_pill", 3)
            p.text(f"{pre} / Value", "Corte 2,4 kHz", "label", "text.primary", q - 3, r - 22, vw, 15, "center")
    loop = f.get("loop")
    for b in range(int(c0) + 1, int(math.ceil(c1))):
        if not (x < a(b) < x + w):
            continue
        if loop and (b - c0) % loop == 0:  # B5: a loop's repetitions, a notch in the strip and a seam
            p.rect(f"{pre} / Loop notch {b}", a(b) - 0.5, y + sh - 4, 1, 5, ink)
            p.rect(f"{pre} / Loop seam {b}", a(b) - 0.5, y + sh + 1, 1, h - sh - 3, seam)
        elif not loop and b in (3, 7) and seam:
            p.rect(f"{pre} / Seam {b}", a(b) - 0.5, y + sh + 1, 1, h - sh - 3, seam)
    if f.get("siblings"):
        p.rect(f"{pre} / Siblings", x, y + sh + 1, w, 2, "accent.highlight")
    if f.get("selected"):
        p.rect(f"{pre} / Selected", x, y + 1, w, h - 2, None, 3, stroke="accent.highlight", sw=1.5)
    if f.get("dragged"):
        p.rect(f"{pre} / Lifted", x, y + 1, w, h - 2, None, 3, stroke="text.primary", sw=1)
    if f.get("hover") and f.get("linked"):
        tt = "3 copias enlazadas"
        ww = tw(tt, "label") + 10
        p.rect(f"{pre} / Tooltip", x + 6, y + sh + 5, ww, 15, "device.value_pill", 3)
        p.text(f"{pre} / Tooltip text", tt, "label", "text.primary", x + 6, y + sh + 5, ww, 15, "center")


def lane2_part(name, i, variant, h, hw, view0, view1, bw, playing=False):
    row = ARR2[i]
    nm, fam, sub, stA, stB, clips, kit, level, clipped = row
    st = stB if variant == "B" else stA
    if variant == "C":
        st = "selected" if nm == "Acordes" else ("automated" if nm == "Pad" else ("armed" if nm == "Voz" else "rest"))
    if clips is None:
        clips = ARPA_B if variant == "B" else ARPA_A
    W = hw + (view1 - view0 + 1) * bw
    p = Pic(name, W, h)
    arr_header2(p, f"{name} / Header", 0, 0, hw, h, i, row, st, level if playing else None, clipped)
    a = lambda b: hw + (b - view0) * bw
    bar_at = lambda x: view0 + (x - hw) / bw
    sh = 13 if h <= 44 else 14
    for c, (c0, c1, kind, f) in enumerate(clips):
        hov = variant == "C" and kind in ("audio", "auto")
        clip2(p, f"{name} / Clip {c+1}", fam, kind, f, kit, c0, c1, a, bw, bar_at, view0, view1, 0, h, sh,
              chords=(variant == "C" and kind == "chords"), hover=hov)
    return p


SECTIONS2 = [("Intro", 1, 3), ("Estrofa", 3, 7), ("Estribillo", 7, 10)]


def arr_frame2(name, hw, view0, view1, bw, rows, row_h, caption):
    W = hw + (view1 - view0 + 1) * bw
    top = 36
    p = Pic(name, W, top + rows * row_h)
    a = lambda b: hw + (b - view0) * bw
    p.rect(f"{name} / Ground", 0, 0, W, p.h, "surface.ink")
    p.rect(f"{name} / Header column", 0, 0, hw, p.h, "surface.panel")
    p.rect(f"{name} / Ruler", hw, 18, W - hw, 18, "surface.panel")
    p.rect(f"{name} / Ruler foot", 0, top - 1, W, 1, "panel.divider")
    p.text(f"{name} / Caption", caption, "label", "text.secondary", 8, 9, hw - 12, 18, "left")
    # A3: every other 4-bar phrase (bars 5–8) lifted 2 %
    x0, x1 = max(a(5), hw), min(a(9), W)
    if x1 > x0:
        p.rect(f"{name} / Phrase 5-8", x0, top, x1 - x0, p.h - top, "desk.arr.phrase")
    for s, b0, b1 in SECTIONS2:
        if b1 <= view0 or b0 > view1:
            continue
        x = a(max(b0, view0))
        p.rect(f"{name} / Section {s} / Tick", x, 2, 1, 14, "lines.bar")
        p.text(f"{name} / Section {s}", s, "section", "text.primary", x + 6, 0, 120, 18, "left")
    for b in range(view0, view1 + 1):
        x = a(b)
        if not (name == "Frame A" and b == 6):  # the drag pill covers bar 6's number
            p.text(f"{name} / Bar {b}", str(b), "micro", "text.secondary", x + 4, 20, 24, 14, "left")
        p.rect(f"{name} / Bar line {b}", x, top, 1, p.h - top, "lines.bar")
        if bw / 4 >= 14:  # beat lines at 40 % of the bar line's step; gone below 14 pt a beat
            for q in (1, 2, 3):
                p.rect(f"{name} / Beat {b}.{q}", x + q * bw / 4, top, 1, p.h - top, "desk.arr.beat")
    for r in range(1, rows):
        p.rect(f"{name} / Row {r}", hw, top + r * row_h - 1, W - hw, 1, "desk.arr.beat")
    return p


def units_band(name, units, w):
    """Settings as label/value units on the 6/20 rhythm; a «requiere motor» tag where the value needs model work."""
    p = Pic(name, w, 20)
    x = 0
    for k, (lab, val, motor) in enumerate(units):
        lw, vw = tw(lab, "label"), tw(val, "value")
        p.text(f"{name} / {k+1} / Label", lab, "label", "text.secondary", x, 1, lw + 4, 18, "left")
        p.text(f"{name} / {k+1} / Value", val, "value", "text.primary", x + lw + 6, 1, vw + 6, 18, "left")
        x += lw + 6 + vw + 8
        if motor:
            x += engine_tag(p, f"{name} / {k+1}", x, 3, "motor · fase final") + 4
        x += 12
    return p


def snap_part(name, h):
    p = Pic(name, 1, h)
    p.rect(f"{name} / Line", 0, 0, 1, h, "desk.arr.snap")
    return p


def pill_part(name, text):
    w = tw(text, "label") + 12
    p = Pic(name, w, 15)
    p.rect(f"{name} / Pill", 0, 0, w, 15, "device.value_pill", 3)
    p.text(f"{name} / Text", text, "label", "text.primary", 0, 0, w, 15, "center")
    return p


def playhead_part(name, h):
    p = Pic(name, 9, h)
    p.rect(f"{name} / Line", 4, 0, 1, h, "text.primary")
    fill_path(p, f"{name} / Head", lambda X, Y: f"M {X(0):.1f} {Y(0):.1f} L {X(9):.1f} {Y(0):.1f} L {X(4.5):.1f} {Y(6):.1f} Z", "text.primary")
    return p


def comp_menu(name):
    items = [("Comp A", True), ("Comp B", False), None, ("Nuevo comp", False)]
    W = 130
    p = Pic(name, W, 4 + 3 * 22 + 9 + 4)
    p.rect(f"{name} / Face", 0, 0, W, p.h, "menu.face", 4, stroke="menu.edge", sw=1)
    y = 4
    for k, it in enumerate(items):
        if it is None:
            p.rect(f"{name} / Separator", 8, y + 4, W - 16, 1, "menu.separator")
            y += 9
            continue
        word, chosen = it
        if chosen:
            p.rect(f"{name} / {k+1} / Row", 4, y, W - 8, 22, "menu.row_hover", 3)
            p.text(f"{name} / {k+1} / Check", "✓", "body", "menu.text", W - 26, y, 16, 22, "center")
        p.text(f"{name} / {k+1} / Text", word, "body", "menu.text", 14, y, 90, 22, "left")
        y += 22
    return p


def gallery2(name):
    states = [("rest", "Reposo"), ("hover", "Bajo la mano"), ("muted", "Silenciada"), ("soloed", "Solo"),
              ("armed", "Armada"), ("automated", "Automatizada"), ("selected", "Elegida"), ("muted_armed", "Silenciada y armada")]
    w, gap = 143, 8
    p = Pic(name, 8 * (w + gap) - gap, 44 + 18)
    for k, (st, lab) in enumerate(states):
        row = ("Bajo", "source", "Fides", "rest", "rest", [], None, None, False)
        arr_header2(p, f"{name} / {k+1}", k * (w + gap), 0, w, 44, 3, row, st)
        p.text(f"{name} / {k+1} / State", lab, "micro", "text.placeholder", k * (w + gap), 47, w, 14, "center")
    return p


def gallery18(name):
    """«Color de pista» at 10 and 18 %: the kit and a cool family at rest, under the hand (one step up) and selected."""
    states = [("rest", "Reposo"), ("hover", "Bajo la mano"), ("selected", "Elegida"), ("selected_automated", "Elegida y automatizada")]
    rows = [("Caja", "dynamics", "t10", 1), ("Caja", "dynamics", "t18", 1), ("Bajo", "source", "t10", 3), ("Bajo", "source", "t18", 3)]
    w, gap = 143, 8
    p = Pic(name, 4 * (w + gap) - gap, 4 * 46 + 18)
    for r, (nm, fam, tint, i) in enumerate(rows):
        for k, (st, lab) in enumerate(states):
            row = (nm, fam, tint[1:] + " %", "rest", "rest", [], None, None, False)
            arr_header2(p, f"{name} / {r+1}.{k+1}", k * (w + gap), r * 46, w, 44, i, row, st, tint=tint)
            if r == 3:
                p.text(f"{name} / {k+1} / State", lab, "micro", "text.placeholder", k * (w + gap), 4 * 46, w, 14, "center")
    return p


FA, FB, FY = (20, 916, 100)
CROP = (20, 612)
R56 = [4, 5, 6, 7, 9]


def board5v2():
    W44 = A_HW + 9 * A_BW
    a = lambda b: A_HW + (b - 1) * A_BW
    parts = [
        ("Title", lambda: title("Title", 1760, "Arreglo · cabeceras y clips v2 (ideas.md 2, 4, 5, 6 y 7) · aprobado 2026-12-10",
                                "Botones en ranuras fijas, silencio con identidad, medidores que solo aparecen con sonido, el clip de voz dice qué se le hizo, "
                                "rejilla por frases, nombres legibles, arrastre sin choques, clips enlazados, bucles y acordes."), 20, 12),
        ("Settings", lambda: units_band("Settings", [("Botones de pista", "Cuando están encendidos", False),
                                                     ("Medidores en cabecera", "Finos, 3 pt", False),
                                                     ("Nombres de acordes", "A 56 pt y más", True),
                                                     ("Alto de fila", "44 pt", False)], 1760), 20, 66),
        ("Frame A", lambda: arr_frame2("Frame A", A_HW, 1, 9, A_BW, 10, A_ROW, "En reposo · 44 pt"), FA, FY),
    ]
    for i in range(10):
        parts.append((f"A {i+1}", (lambda i=i: lane2_part(f"A {i+1}", i, "A", A_ROW, A_HW, 1, 9, A_BW)), FA, FY + 36 + i * A_ROW))
    parts += [
        ("Snap A", lambda: snap_part("Snap A", 10 * A_ROW), FA + a(5), FY + 36),
        ("Drag pill", lambda: pill_part("Drag pill", "Compás 5 · +2"), FA + a(5) + 17, FY + 19),
        ("Frame B", lambda: arr_frame2("Frame B", A_HW, 1, 9, A_BW, 10, A_ROW, "Sonando · 44 pt"), FB, FY),
    ]
    for i in range(10):
        parts.append((f"B {i+1}", (lambda i=i: lane2_part(f"B {i+1}", i, "B", A_ROW, A_HW, 1, 9, A_BW, playing=True)), FB, FY + 36 + i * A_ROW))
    parts.append(("Playhead B", lambda: playhead_part("Playhead B", 18 + 10 * A_ROW), FB + a(5.6) - 4, FY + 18))
    hw56, bw56 = 190, 70
    parts.append(("Crop", lambda: arr_frame2("Crop", hw56, 5, 9, bw56, 5, 56, "56 pt · bajo la mano"), CROP[0], CROP[1]))
    for k, i in enumerate(R56):
        parts.append((f"C {i+1}", (lambda i=i: lane2_part(f"C {i+1}", i, "C", 56, hw56, 5, 9, bw56)), CROP[0], CROP[1] + 36 + k * 56))
    comp_x = CROP[0] + hw56 + 1 + 5 + tw("Voz · ", "section")
    parts.append(("Comp menu", lambda: comp_menu("Comp menu"), comp_x, CROP[1] + 36 + 3 * 56 + 16))
    lines = [
        "1 Botones en ranuras fijas (M, S, grabar, automatización) medidas desde el borde derecho: se encienden donde se pulsan;",
        "   punto rojo para grabar y una curva para automatización, nunca «O» ni «A». Dos estados a la vez no chocan (último de la fila).",
        "2 Silencio con identidad: la pista Hi-hat y el clip Lead 1–2 conservan 30 % de su tono; el clip silenciado lleva su altavoz.",
        "3 Sonando: un medidor de 3 pt en el borde derecho de la cabecera, nada en reposo; Hi-hat silenciada sin medidor; tope rojo en Voz.",
        "4 Voz: fundidos de igual potencia, «Comp A · 3 de 5 tomas», −2,5 dB y dos marcas de warp; a 56 pt, asas, línea de ganancia y menú.",
        "5 Rejilla: tiempos a 40 % del compás, frase 5–8 aclarada 2 %. Nombres a 11 pt como se escribieron; fijos al borde al desplazar.",
        "6 Arrastre: hueco punteado, «Compás 5 · +2» en la regla, línea de imán por todos los carriles. Automatización a toda la altura.",
        "7 Arpa enlazada (cadena); al pasar el ratón, sus copias se subrayan. Pad en bucle de 2 compases (muescas). Acordes con su cifrado.",
        "Motor · fase final: los nombres de acordes (un reconocedor de notas a acorde, BACKLOG). Lo demás es dibujo: el modelo tiene los datos.",
        "Contraste (Calma / Noche / Papel): notas silenciadas ≥ 3,12 / 3,66 / 3,27; medidor ≥ 3,74 / 3,73 / 3,95;",
        "línea de automatización sobre su relleno 3,62 / 4,13 / 4,13; línea de imán 3,33 / 3,44 / 3,15.",
        "La batería lleva un ámbar fijo en vez de la mezcla al 10 %, para que pese como los tonos fríos (F8); aprobado el 2026-12-10.",
    ]
    parts += [
        ("Gallery caption", lambda: notes_pic("Gallery caption", 800, ["Estados de la cabecera (pista 4, Bajo), 44 pt"]), 580, 612),
        ("Gallery", lambda: gallery2("Gallery"), 580, 632),
        ("Legend", lambda: notes_pic("Legend", 590, lines), 580, 716),
        ("Tint caption", lambda: notes_pic("Tint caption", 600, ["Color de pista al 10 % (por defecto) y al 18 %: al pasar el ratón sube un paso; la elegida aclara su propio color"]), 1176, 712),
        ("Tint gallery", lambda: gallery18("Tint gallery"), 1176, 732),
    ]
    return parts


BOARDS["D5v2"] = ("5 v2 · Arrangement", 0, 2720, 1800, 940, board5v2)
# the board's «Color de pista» gallery alone, to build it in place
BOARDS["D5T"] = ("5 v2 · Arrangement", 0, 2720, 1800, 940, lambda: [q for q in board5v2() if q[0].startswith("Tint")])


# ------------------------------------------------------------------ the Appearance rows (owner 2026-12-09)
import appear as AP

ROWS_AP = {
    "es": [("Alto de fila del arreglo", ["44 pt", "56 pt"], 0, False,
            "La altura de las pistas del arreglo. 56 pt deja sitio a las notas y al cifrado de los acordes; el zoom vertical sigue igual. Por defecto, 44 pt."),
           ("Color de pista", ["Solo banda", "Banda y cuerpo 10 %", "Banda y cuerpo 18 %"], 1, True,
            "Un solo ajuste tiñe los cuerpos de las tiras del mezclador, las cabeceras del arreglo y las teclas del rack. Por defecto, banda y cuerpo al 10 %.")],
    "en": [("Arrangement row height", ["44 pt", "56 pt"], 0, False,
            "The height of the arrangement's tracks. 56 pt leaves room for the notes and the chord names; vertical zoom is unchanged. 44 pt is the default."),
           ("Track colour", ["Band only", "Band and body 10 %", "Band and body 18 %"], 1, True,
            "One setting tints the mixer's strip bodies, the arrangement's headers and the rack's keys. Band and body at 10 % is the default.")],
}
TAG = {"es": "aprobado 2026-12-10", "en": "approved 2026-12-10"}
AP_SECTIONS = [("Ventana ancha · English", "en", 900, False), ("Ventana ancha · Español", "es", 900, False),
               ("Página estrecha · Español: la etiqueta arriba, una miniatura por línea", "es", 360, True)]
PW, PH = AP.PIC_W, AP.PIC_H


def tile_frame(p, name, chosen):
    if chosen:
        p.rect(f"{name} / Ring", 0, 0, PW, PH, None, 4, stroke="accent.highlight", sw=2)
    else:
        p.rect(f"{name} / Edge", 0, 0, PW, PH, None, 4, stroke="lines.control_edge", sw=1)


def tile_rows(name, opt, chosen):
    """Row height: two tracks of the arrangement at half scale (22 or 28 pt)."""
    p = Pic(name, PW, PH)
    p.rect(f"{name} / Ground", 0, 0, PW, PH, "surface.ink", 4)
    rh = 44 * 0.4 if opt == 0 else 56 * 0.4  # both at 40 %: three tracks at 44, two and a part at 56
    for r, (fam, kind) in enumerate((("output", "chords"), ("modulation", "lead"), ("tone", "pad"))):
        y = 3 + r * rh
        if y >= PH - 6:
            break
        hh = min(rh, PH - 3 - y)
        pre = f"{name} / Row {r+1}"
        p.rect(f"{pre} / Header", 3, y, 40, hh - 1, f"desk.strip.{fam}.t10")
        p.rect(f"{pre} / Edge", 3, y, 2, hh - 1, f"hue.{fam}")
        p.rect(f"{pre} / Body", 46, y + 1, PW - 49, hh - (3 if hh == rh else 1), f"desk.clip.{fam}.body", 2)
        p.rect(f"{pre} / Strip", 46, y + 1, PW - 49, 5, f"desk.clip.{fam}.name", 2)
        if hh < rh:
            continue
        top, bot = y + 8, y + rh - 3
        for k in range(6):
            yy = bot - 2 - ((k * 5 + r * 3) % 7) / 6 * (bot - top - 2)
            p.rect(f"{pre} / Note {k+1}", 49 + k * 18, yy, 14, 2, f"desk.clip.{fam}.note", 1)
    tile_frame(p, name, chosen)
    return p


def tile_colour(name, opt, chosen):
    """Track colour: two mixer strips, an arrangement header and a rack key on its plain row, as the option says."""
    p = Pic(name, PW, PH)
    p.rect(f"{name} / Ground", 0, 0, PW, PH, "surface.panel", 4)
    tint = [None, "t10", "t18"][opt]
    for k, fam in enumerate(("source", "space")):
        x = 3 + k * 25
        body = f"desk.strip.{fam}.{tint}" if tint else "mixer.strip"
        p.rect(f"{name} / Strip {k+1}", x, 3, 24, PH - 6, body)
        p.rect(f"{name} / Strip {k+1} / Band", x, 3, 24, 7, f"hue.{fam}")
        p.rect(f"{name} / Strip {k+1} / Fader", x + 8, 20, 2, PH - 28, "fader.groove")
        p.rect(f"{name} / Strip {k+1} / Cap", x + 4, 34, 10, 5, "fader.cap_body_mid", 1)
    key = "desk.rack.key." + ["plain.top", "space.top", "space.top18"][opt]
    p.rect(f"{name} / Key", 56, 34, 46, 20, key, 3)
    p.rect(f"{name} / Key / Top light", 58, 34, 42, 1, "#FFFFFF", 0, opacity=0.16)
    p.rect(f"{name} / Key / Foot", 58, 53, 42, 1, key.replace("top", "foot"))
    p.rect(f"{name} / Key / Name", 61, 42, 26, 4, "text.primary" if opt == 0 else "desk.rack.key.space.ink", 1)
    for s in range(4):
        p.rect(f"{name} / Step {s+1}", 108 + s * 11, 36, 9, 16, "desk.rack.step.lit" if s in (0, 3) else "steps.odd", 1)
    for k, (fam, y) in enumerate((("source", 3),)):
        body = f"desk.strip.{fam}.{tint}" if tint else "surface.tile"
        p.rect(f"{name} / Row {k+1}", 56, y, PW - 59, 26, body)
        p.rect(f"{name} / Row {k+1} / Edge", 56, y, 2, 26, f"hue.{fam}")
        p.rect(f"{name} / Row {k+1} / Name", 62, y + 8, 34, 4, "text.secondary", 1)
        p.rect(f"{name} / Row {k+1} / Sub", 62, y + 15, 24, 3, "text.placeholder", 1)
    tile_frame(p, name, chosen)
    return p


def ap_section(i):
    title, lang, pw, above = AP_SECTIONS[i]
    x0 = AP.PAD if above else AP.PAD + AP.LABEL_W + AP.GAP
    room = pw - x0 - AP.LANE
    name = f"AP {i+1}"
    blocks, y = [], 16
    for r, (label, names, chosen, proposal, hint) in enumerate(ROWS_AP[lang]):
        lines = AP.lines_of(len(names), room) if not above else [[k] for k in range(len(names))]
        top = y + (24 + 4 if above else 0)
        tiles_h = len(lines) * (PH + AP.NAME_H) + (len(lines) - 1) * AP.GAP
        hl = AP.wrap(hint, room)
        blocks.append((r, label, names, chosen, proposal, y, top, lines, hl, tiles_h))
        y = top + tiles_h + 4 + 16 * len(hl) + 20
    ph = y
    page = Pic(name, pw, ph)
    page.rect(f"{name} / Page", 0, 0, pw, ph, "menu.face", 6, stroke="card.edge", sw=1)
    page.text(f"{name} / Caption", title, "label", "text.placeholder", 0, -20, pw, 16, "left")
    tiles = []
    for r, label, names, chosen, proposal, y, top, lines, hl, tiles_h in blocks:
        pre = f"{name} / Row {r+1}"
        if above:
            page.text(f"{pre} / Label", label, "label", "text.secondary", AP.PAD, y, room, 24, "left")
            if proposal:
                engine_tag(page, pre, AP.PAD + tw(label, "label") + 8, y + 5, TAG[lang], "text.secondary", "lines.control_edge")
        else:
            page.text(f"{pre} / Label", label, "label", "text.secondary", AP.PAD, y, AP.LABEL_W - 6, 24, "right")
            if proposal:
                tgw = tw(TAG[lang], "micro") + 10
                engine_tag(page, pre, AP.PAD + AP.LABEL_W - 6 - tgw, y + 26, TAG[lang], "text.secondary", "lines.control_edge")
        for li, line in enumerate(lines):
            for j, k in enumerate(line):
                tx, ty = x0 + j * (PW + AP.GAP), top + li * (PH + AP.NAME_H + AP.GAP)
                page.text(f"{pre} / Name {k+1}", names[k], "label", "text.primary" if k == chosen else "text.secondary",
                          tx, ty + PH, PW, AP.NAME_H, "center")
                tiles.append((r, k, chosen, tx, ty))
        for li, t in enumerate(hl):
            page.text(f"{pre} / Hint {li+1}", t, "label", "text.secondary", x0, top + tiles_h + 4 + 16 * li, room, 16, "left")
    return pw, ph, page, tiles


def board_ap():
    parts = [("Title", lambda: title("Title", 1240, "Apariencia · filas del escritorio (respuestas del dueño, 2026-12-09 y 2026-12-10)",
                                     "Alto de fila del arreglo (44 pt por defecto) y Color de pista (10 % por defecto; la batería, en ámbar fijo), "
                                     "con la geometría de la fila de Apariencia; en página estrecha, la etiqueta va arriba. Por confirmar: las teclas del rack (0 %, lisas; 10 %, como hoy; 18 %, un paso más)."), 20, 12)]
    pos = [(20, 92), (20, 0), (960, 92)]
    y_next = None
    for i in range(3):
        pw, ph, page, tiles = ap_section(i)
        px, py = pos[i]
        if i == 1:
            py = y_next
        if i == 0:
            y_next = 92 + ph + 44
        parts.append((f"Section {i+1}", (lambda page=page: page), px, py))
        for r, k, chosen, tx, ty in tiles:
            fn = tile_rows if r == 0 else tile_colour
            parts.append((f"S{i+1} tile {r+1}.{k+1}", (lambda fn=fn, k=k, chosen=chosen, i=i, r=r: fn(f"S{i+1} Tile {r+1}.{k+1}", k, k == chosen)),
                          px + tx, py + ty))
    return parts


BOARDS["DAP"] = ("Appearance · desk rows", 2200, 0, 1340, 720, board_ap)
# its «Color de pista» tiles alone, to rebuild them in place
BOARDS["DAPT"] = ("Appearance · desk rows", 2200, 0, 1340, 720, lambda: [q for q in board_ap() if " tile 2." in q[0]])
