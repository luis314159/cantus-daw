"""Round 51, the main window, screen 9: the routing matrix (Alt+F9; today `docs/images/matrix.png`).

The audit (2026-12-21): the cells that cannot be routed (a strip to itself, a loop) are drawn
as diagonal hatching, the noisiest thing on the page; the three marks (a dot for the output, an
arc for a send, a key for a sidechain) have no legend; the column names stand rotated at 90°.

  A «Matriz con leyenda»: impossible cells a faint dot, not hatching; a legend in the header
    (output, send with its level, sidechain); the column names at 60° so they read without
    turning the head; under the hand, the row and the column lit (a crosshair) and the cell's
    route spelled out in the footer; the strips and the tracks as two titled blocks.
"""
import math
from desk import BOARDS, notes_pic, title, fill_path
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T

STRIPS = [("Kick", "dynamics"), ("Clap", "dynamics"), ("Hats", "dynamics"), ("Percussion", "dynamics"), ("Bass", "modulation"),
          ("Chords", "tone"), ("Pluck", "output"), ("Lead", "space"), ("Choir", "source"), ("Drum bus", "dynamics"),
          ("Reverb", "source"), ("Delay", "source")]
OUT = {0: 10, 1: 10, 2: 10, 3: 10, 4: 0, 5: 0, 6: 0, 7: 0, 8: 0, 9: 0, 10: 0, 11: 0}   # strip -> target (0 = master, n = strip n)
SENDS = {(1, 11): 0.5, (5, 11): 0.6, (6, 11): 0.4, (6, 12): 0.55, (7, 11): 0.3, (7, 12): 0.6, (8, 11): 0.5}
KEYS = {(0, 5), (0, 6), (0, 9)}
CELL = 18


def matrix_pic(hover=(5, 11)):
    nc = 13  # master + 12 strips
    left = 190
    top = 150
    W = 900
    rows = len(STRIPS) + 9 + 2
    H = top + rows * CELL + 80
    p = Pic("Matrix", W, H)
    p.rect("Ground", 0, 0, W, H, "surface.panel", 6)
    p.text("Title", "Ruteo", "title", "text.primary", 12, 6, 80, 24, "left")
    p.text("Count", "12 canales · 14 rutas", "label", "text.secondary", 80, 6, 200, 24, "left")
    # legend
    lx = 300
    p.disc("Legend / Out", lx + 6, 18, 5, "hue.dynamics")
    p.text("Legend / Out / Word", "Salida", "label", "text.secondary", lx + 16, 8, 60, 20, "left")
    lx += 80
    p.arc("Legend / Send", lx + 6, 19, 5, 135, 405 - 90, "text.secondary", 1.8)
    p.text("Legend / Send / Word", "Envío (el arco es su nivel)", "label", "text.secondary", lx + 16, 8, 170, 20, "left")
    lx += 190
    p.text("Legend / Key", "⚿", "control", "text.readout", lx, 8, 14, 20, "center")
    p.text("Legend / Key / Word", "Cadena lateral", "label", "text.secondary", lx + 16, 8, 100, 20, "left")
    lx += 120
    p.disc("Legend / No", lx + 6, 18, 2, "text.secondary")
    p.text("Legend / No / Word", "No se puede (a sí mismo o un bucle)", "label", "text.secondary", lx + 16, 8, 220, 20, "left")
    # column names at 60°
    cols = [("Máster", "text.readout")] + [(n, "hue." + f) for n, f in STRIPS]
    for c, (nm, tok) in enumerate(cols):
        cx = left + c * CELL + CELL / 2
        p.rect(f"Col {c} / Chip", left + c * CELL + 2, top - 18, CELL - 4, 14, tok, 2)
        p.text(f"Col {c} / N", "M" if c == 0 else str(c), "label", "accent.primary_ink", left + c * CELL, top - 18, CELL, 14, "center")
        # rotated name: drawn with an SVG transform
        X, Y = p.X(cx + 3), p.Y(top - 24)
        col = T("text.primary") if c != hover[1] else T("accent.highlight")
        p.els.append(f'<text x="{X:.1f}" y="{Y:.1f}" transform="rotate(-60 {X:.1f} {Y:.1f})" fill="{col}" '
                     f'font-family="B" font-size="11">{nm}</text>')
    p.text("To", "A →", "label", "text.secondary", left - 40, top - 40, 36, 16, "right")
    # blocks
    def block(y0, name, n, labels, kind):
        p.text(f"{name} / Head", name, "section", "text.primary", 12, y0, 160, CELL, "left")
        for r in range(n):
            ry = y0 + CELL + r * CELL
            nm, fam = labels[r]
            lit = (r == hover[0] and kind == "strips")
            if lit:
                p.rect(f"{name} / Row {r} / Lit", 8, ry, left + nc * CELL - 8, CELL, "accent.highlight", 0, opacity=0.10)
            p.rect(f"{name} / Row {r} / Chip", 12, ry + 2, 20, CELL - 4, "hue." + fam, 2)
            p.text(f"{name} / Row {r} / N", str(r + 1), "label", "accent.primary_ink", 12, ry + 2, 20, CELL - 4, "center")
            p.text(f"{name} / Row {r} / Name", nm, "label", "text.primary", 38, ry, 140, CELL, "left")
            for c in range(nc):
                x = left + c * CELL
                p.rect(f"{name} / Cell {r}.{c}", x + 0.5, ry + 0.5, CELL - 1, CELL - 1, "surface.ink", 2)
                cx, cy = x + CELL / 2, ry + CELL / 2
                if kind == "strips":
                    self_ = (c == r + 1)
                    loop = (r + 1 == 10 and c in (1, 2, 3, 4)) or (r >= 10 and c in (6, 7, 8, 9) and False)
                    if self_ or loop:
                        p.disc(f"{name} / No {r}.{c}", cx, cy, 1.4, "text.placeholder")
                    elif OUT.get(r) == c:
                        p.disc(f"{name} / Out {r}.{c}", cx, cy, 4.5, "hue." + fam)
                    elif (r + 1, c) in SENDS:
                        lv = SENDS[(r + 1, c)]
                        p.arc(f"{name} / Send {r}.{c}", cx, cy, 5.5, 135, 135 + 270 * lv, "hue." + fam, 1.8)
                    elif (r, c) in KEYS:
                        p.text(f"{name} / Key {r}.{c}", "⚿", "label", "text.readout", x, ry, CELL, CELL, "center")
                if kind == "strips" and (c == hover[1] or lit):
                    p.rect(f"{name} / Lit {r}.{c}", x + 0.5, ry + 0.5, CELL - 1, CELL - 1, "accent.highlight", 2,
                           opacity=0.30 if (c == hover[1] and lit) else 0.13)
                if kind != "strips":
                    if c == r + 1:
                        p.disc(f"{name} / Out {r}.{c}", cx, cy, 4.5, "hue." + fam)
                    else:
                        p.disc(f"{name} / Free {r}.{c}", cx, cy, 3.5, None or "surface.ink")
                        p.ring(f"{name} / Free ring {r}.{c}", cx, cy, 3.5, "lines.control_edge", 1)
        return y0 + CELL + n * CELL + 10
    y = block(top + 4, "Canales del mezclador", len(STRIPS), STRIPS, "strips")
    tracks = [(n, f) for n, f in STRIPS[:9]]
    y = block(y, "Pistas", 9, tracks, "tracks")
    # the footer: the cell under the hand, spelled out
    p.rect("Footer", 0, H - 30, W, 30, "surface.toolbar", 0)
    p.text("Footer / Word", "6 Chords → 11 Reverb · envío −6,0 dB · post-fader. Clic: quitar · rueda: nivel · doble clic: abrir el envío",
           "label", "text.primary", 12, H - 30, W - 24, 30, "left")
    return p


def boardW12():
    notes = [
        "Frente a hoy: las celdas imposibles (a sí mismo, un bucle) pasan de un rayado diagonal, lo más ruidoso de la página, a un punto tenue;",
        "la leyenda arriba nombra las cuatro marcas; los nombres de columna a 60° en vez de 90°; bajo la mano, la fila y la columna se iluminan",
        "y el pie dice la ruta completa con su nivel y lo que hace cada gesto. Canales del mezclador y pistas, dos bloques con su título.",
    ]
    return [("Title", lambda: title("Title", 1200, "Ventana principal · 9 · Matriz de ruteo — A «Matriz con leyenda»",
                                    "Lo imposible se calla, las marcas tienen leyenda, la celda bajo la mano se explica."), 20, 12),
            ("Matrix", lambda: matrix_pic(), 20, 60),
            ("Notes", lambda: notes_pic("Notes", 1200, notes), 20, 790)]


BOARDS["W12"] = ("Window · routing matrix", 0, 0, 1000, 850, boardW12)
