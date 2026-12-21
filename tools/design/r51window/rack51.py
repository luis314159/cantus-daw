"""Round 51, the main window, screen 3: the channel rack.

Round 48's v2 rack (approved 2026-12-10) is the base: the kit sums its pads, rows show their
music, one playing column, the lane per step. The audit of 2026-12-21 found two things left:

  * every lit step is the same blue, whatever the channel, so a glance cannot tell the bass's
    steps from the kit's; FL tints its steps by the channel's colour;
  * the drop zone is a large dashed box that reads as a hole under the last row.

  A «Pasos en su color»: a lit step in its channel's own hue (the strip's and the clip's),
    velocity still as the lit height; the drop zone becomes one quiet row like the others.
  B «Teclas con luz»: FL's way: every step a small raised key; a lit key glows in its
    channel's hue and velocity is its brightness, so a row of steps keeps one height.

`bash pv.sh rack51 W3A calm night paper`.
"""
import desk
import desk_v2 as V
from desk import BOARDS, notes_pic, title, fill_path, ST_W, ST_H, RK_ROW, step_x
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc, hexrgb

MODE = {"m": "blue"}


def lit_of(fam):
    """The lit step in its channel's hue: the family's hue, a touch lighter on dark looks so it
    keeps 3:1 on the tinted off step; Paper uses the hue as it is."""
    h = T("hue." + fam)
    paper = sum(hexrgb(T("surface.panel"))) > 3 * 150
    return h if paper else mixc(h, "#FFFFFF", 0.10)


def edge_of(fam):
    h = T("hue." + fam)
    paper = sum(hexrgb(T("surface.panel"))) > 3 * 150
    return mixc(h, "#000000", 0.25) if paper else mixc(h, "#FFFFFF", 0.55)


def step51(p, pre, x, y, fam, beat, vel, muted=False, tech=None, chance=None):
    off = f"desk.rack.beat.{fam}" if beat % 2 else "steps.odd"
    if MODE["m"] == "keys":
        # B: a raised key; lit = its hue at a brightness from the velocity, one height for all
        p.rect(f"{pre}", x, y, ST_W, ST_H, off, 3)
        p.rect(f"{pre} / Top", x + 1, y + 1, ST_W - 2, 2, "#FFFFFF", 2, opacity=0.06)
        p.rect(f"{pre} / Foot", x + 1, y + ST_H - 2, ST_W - 2, 1.5, "#000000", 1, opacity=0.25)
        if vel:
            lit = T("text.disabled") if muted else lit_of(fam)
            p.rect(f"{pre} / Lit", x + 2, y + 2, ST_W - 4, ST_H - 4, lit, 2, opacity=(0.35 + 0.65 * vel))
            p.rect(f"{pre} / Shine", x + 3, y + 3, ST_W - 6, 2, "#FFFFFF", 1, opacity=0.18 * vel)
            n = {"x2": 2, "roll": 4}.get(tech, 1)
            for k in range(1, n):  # a repeat or a roll: the key parted into its hits
                p.rect(f"{pre} / Part {k}", x + 2 + k * (ST_W - 4) / n - 0.5, y + 2, 1.2, ST_H - 4, off, 0)
            if tech == "flam":  # the grace hit: a short bar at the key's left edge
                p.rect(f"{pre} / Grace", x + 2, y + ST_H * 0.45, 3, ST_H * 0.55 - 2, off, 1)
            if chance is not None:
                X1 = x + ST_W - 2
                fill_path(p, f"{pre} / Notch", lambda X, Y: f"M {X(X1 - 6):.2f} {Y(y + 2):.2f} L {X(X1):.2f} {Y(y + 2):.2f} L {X(X1):.2f} {Y(y + 8):.2f} Z", off)
        return
    p.rect(f"{pre}", x, y, ST_W, ST_H, off, 2)
    if vel:
        if muted:
            lit, edge = "text.disabled", "text.placeholder"
        elif MODE["m"] == "hue":
            lit, edge = lit_of(fam), edge_of(fam)
        else:
            lit, edge = "desk.rack.step.lit", "desk.rack.step.edge"
        V.lit_fill(p, pre, x, y, vel, tech, chance, off, lit, edge)


V.step2 = step51  # rack_row2 and step_key2 look it up at call time


def add_row(name):
    """The drop zone as one quiet row: a «+» and the two things it takes."""
    p = Pic(name, V.W6, RK_ROW)
    p.rect(f"{name} / Ground", 0, 0, V.W6, RK_ROW - 1, "surface.panel")
    p.rect(f"{name} / Line", 0, RK_ROW - 1, V.W6, 1, "panel.divider")
    p.text(f"{name} / Plus", "+", "control", "text.secondary", 72, 0, 22, RK_ROW - 1, "center")
    p.text(f"{name} / Add", "Añadir un canal", "control", "text.secondary", 100, 0, 140, RK_ROW - 1, "left")
    p.text(f"{name} / Drop", "o suelta aquí un sonido · sobre un canal, cambia su muestra", "label", "text.placeholder",
           step_x(0), 0, 420, RK_ROW - 1, "left")
    return p


def board_rack(mode):
    def run(f):
        def g():
            MODE["m"] = mode
            return f()
        return g
    y_rows = 62 + 34
    big = {"hue": "Ventana principal · 3 · Rack de canales — A «Pasos en su color» (desde el v2 aprobado)",
           "keys": "Ventana principal · 3 · Rack de canales — B «Teclas con luz»"}[mode]
    small = {"hue": "Se queda todo el v2. El paso encendido toma el color de su canal (el de su tira y su clip); la velocidad sigue siendo la altura. "
                    "La zona para soltar sonidos pasa a ser una fila más.",
             "keys": "Como FL: cada paso es una tecla pequeña en relieve; encendida, brilla en el color de su canal y la velocidad es su brillo, "
                     "así la fila conserva una sola altura."}[mode]
    H = 34 + 7 * RK_ROW + V.LANE_H + RK_ROW
    parts = [
        ("Title", lambda: title("Title", 1200, big, small), 20, 12),
        ("Rack ground", lambda: (lambda p: (p.rect("Rack ground / Ground", 0, 0, V.W6, H, "surface.panel", 6), p)[1])(Pic("Rack ground", V.W6, H)), 20, 62),
        ("Rack header", run(lambda: V.rack_header2("Rack header")), 20, 62),
        ("Rows 1-3", run(lambda: V.rack_rows2("Rows 1-3", 0, 2)), 20, y_rows),
        ("Rows 4", run(lambda: V.rack_rows2("Rows 4", 3, 3, lane_after=3)), 20, y_rows + 3 * RK_ROW),
        ("Rows 5-7", run(lambda: V.rack_rows2("Rows 5-7", 4, 6)), 20, y_rows + 4 * RK_ROW + V.LANE_H),
        ("Add row", lambda: add_row("Add row"), 20, y_rows + 7 * RK_ROW + V.LANE_H),
        ("Key caption", lambda: notes_pic("Key caption", 460, ["Estados del paso (canal Bajo)"]), 740, 62),
        ("Step key", run(lambda: V.step_key2("Step key")), 744, 84),
        ("Notes", lambda: notes_pic("Notes", 1200, NOTES[mode]), 20, 62 + H + 16),
    ]
    return parts


NOTES = {
    "hue": [
        "Por qué: hoy todos los pasos encendidos son del mismo azul; de un vistazo no se distingue el bajo del kit. FL tiñe sus pasos con el color del canal.",
        "El encendido usa el tono de la familia (el mismo de la tira y del clip), un 10 % más claro en los temas oscuros para guardar 3:1 sobre el paso teñido.",
        "La velocidad, el floreo, el redoble, la repetición y la muesca de probabilidad se dibujan igual que en el v2.",
        "La caja punteada para soltar sonidos (hoy un hueco grande bajo la última fila) pasa a ser una fila: «+ Añadir un canal o suelta aquí un sonido».",
    ],
    "keys": [
        "B frente a A: el paso es una tecla en relieve (luz arriba, sombra abajo); encendida, se ilumina en el color de su canal.",
        "La velocidad es el brillo (35 % a 100 %), no la altura: la fila se lee como una línea de luces, como en FL.",
        "Coste: la velocidad exacta se lee peor que con la altura; por eso el carril de velocidad bajo la fila sigue disponible.",
    ],
}

BOARDS["W3A"] = ("Window · rack A", 0, 0, 1240, 560, lambda: board_rack("hue"))
BOARDS["W3B"] = ("Window · rack B", 0, 0, 1240, 560, lambda: board_rack("keys"))
