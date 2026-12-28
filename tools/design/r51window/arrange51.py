"""Round 51, the main window, screen 2: the arrangement.

Round 48's v2 (approved 2026-12-10) is the base and is kept whole: headers with fixed slots,
mute with identity, meters only while sounding, clips as built. What changes is what the
audit of 2026-12-21 found against FL's playlist and the other leaders:

  A «Regla que guía»: the ruler grows from 18 to 28 pt and reads at 11 pt: sections as tinted
    chips, bar numbers at 11 pt with beat ticks, the loop as a band with its ends, the playhead
    in the accent with its position in a pill; after the song's end the lanes go quieter.
  B «Pistas con nivel»: A, plus a level line and a pan dot in each header, so a quick balance
    needs no mixer (Studio One / Ableton class), still unboxed at rest.

`bash pv.sh arrange51 W2A calm night paper`.
"""
import desk
import desk_v2 as V
from desk import BOARDS, notes_pic, title, fill_path
from desk_v2 import ARR2, SECTIONS2, A_HW, tw
from svgkit import Pic
from mixer51 import T, mixc

BW = 118          # a bar at the window's zoom (16 bars across 1888 pt of lanes)
ROW = 44
VIEW0, VIEW1 = 1, 11
RULER = 46        # sections 18 + bars 28
SONG_END = 10.0   # bars after this are past the song's end
LOOP = (3, 7)
PLAY_AT = 5.6


def arr_frame51(name, hw, view0, view1, bw, rows, row_h, caption, loop=LOOP, end=SONG_END):
    W = hw + (view1 - view0 + 1) * bw
    top = RULER
    p = Pic(name, W, top + rows * row_h)
    a = lambda b: hw + (b - view0) * bw
    p.rect(f"{name} / Ground", 0, 0, W, p.h, "surface.ink")
    p.rect(f"{name} / Header column", 0, 0, hw, p.h, "surface.panel")
    p.rect(f"{name} / Ruler", hw, 18, W - hw, 28, "surface.panel")
    p.rect(f"{name} / Ruler foot", 0, top - 1, W, 1, "panel.divider")
    p.text(f"{name} / Caption", caption, "label", "text.secondary", 8, 16, hw - 12, 28, "left")
    # phrase shading, as v2
    x0, x1 = max(a(5), hw), min(a(9), W)
    if x1 > x0:
        p.rect(f"{name} / Phrase 5-8", x0, top, x1 - x0, p.h - top, "desk.arr.phrase")
    # sections as tinted chips on their own 18-pt row
    tints = ["hue.tone", "hue.modulation", "hue.dynamics"]
    for k, (s, b0, b1) in enumerate(SECTIONS2):
        if b1 <= view0 or b0 > view1:
            continue
        xa, xb = a(max(b0, view0)), a(min(b1, view1 + 1))
        p.rect(f"{name} / Section {s} / Chip", xa + 1, 2, xb - xa - 2, 15, tints[k % 3], 3, opacity=0.22)
        p.rect(f"{name} / Section {s} / Edge", xa + 1, 2, 2, 15, tints[k % 3], 1)
        p.text(f"{name} / Section {s}", s, "control", "text.primary", xa + 8, 1, 140, 17, "left")
    # the loop as a band on the bar row, its two ends as handles
    la, lb = a(loop[0]), a(loop[1])
    p.rect(f"{name} / Loop band", la, 19, lb - la, 26, "accent.brand", 0, opacity=0.16)
    p.rect(f"{name} / Loop top", la, 19, lb - la, 2, "accent.brand", 0)
    for e, xe in (("start", la), ("end", lb)):
        p.rect(f"{name} / Loop {e}", xe - (0 if e == "start" else 2), 19, 2, 26, "accent.brand", 0)
    # bar numbers at 11 pt and beat ticks
    for b in range(view0, view1 + 1):
        x = a(b)
        p.rect(f"{name} / Bar tick {b}", x, 30, 1, 15, "text.secondary")
        p.text(f"{name} / Bar {b}", str(b), "label", "text.primary", x + 4, 22, 28, 16, "left")
        for q in (1, 2, 3):
            p.rect(f"{name} / Beat tick {b}.{q}", x + q * bw / 4, 39, 1, 6, "text.placeholder")
        p.rect(f"{name} / Bar line {b}", x, top, 1, p.h - top, "lines.bar")
        for q in (1, 2, 3):
            p.rect(f"{name} / Beat {b}.{q}", x + q * bw / 4, top, 1, p.h - top, "desk.arr.beat")
    for r in range(1, rows):
        p.rect(f"{name} / Row {r}", hw, top + r * row_h - 1, W - hw, 1, "desk.arr.beat")
    return p


def past_end(name, hw, view0, view1, bw, h, end=SONG_END):
    """After the song's last bar the lanes are a step quieter, with an end mark in the ruler."""
    a = lambda b: hw + (b - view0) * bw
    W = (view1 + 1 - end) * bw
    p = Pic(name, W, h)
    p.rect(f"{name} / Veil", 0, RULER, W, h - RULER, "surface.ink", 0, opacity=0.45)
    p.rect(f"{name} / End mark", 0, 2, 2, h - 2, "text.placeholder")
    p.text(f"{name} / End word", "Fin", "control", "text.secondary", 8, 1, 40, 17, "left")
    return p


def playhead51(name, h, where):
    """The playhead in the accent, its head a tab with the position."""
    word = where
    w = tw(word, "label") + 14
    p = Pic(name, w, h)
    cx = w / 2
    p.rect(f"{name} / Tab", 0, 0, w, 16, "accent.highlight", 3)
    p.text(f"{name} / Where", word, "label", "accent.primary_ink", 0, 0, w, 16, "center")
    fill_path(p, f"{name} / Point", lambda X, Y: f"M {X(cx - 5):.1f} {Y(16):.1f} L {X(cx + 5):.1f} {Y(16):.1f} L {X(cx):.1f} {Y(22):.1f} Z", "accent.highlight")
    p.rect(f"{name} / Line", cx - 0.75, 16, 1.5, h - 16, "accent.highlight")
    return p


def header_level(p, pre, x, y, w, h, fam, level, pan=0.5):
    """B: a level line along the header's foot (0 dB at 80 %), a pan tick above its start."""
    lx0, lx1 = x + 12, x + w - 12
    ly = y + h - 6
    p.rect(f"{pre} / Level track", lx0, ly, lx1 - lx0, 2, "lines.control_edge", 1)
    fam_tok = "hue." + (fam or "output")
    p.rect(f"{pre} / Level fill", lx0, ly, (lx1 - lx0) * level, 2, fam_tok, 1, opacity=0.85)
    p.rect(f"{pre} / Unity", lx0 + (lx1 - lx0) * 0.8, ly - 2, 1, 6, "text.placeholder")
    tx = lx0 + (lx1 - lx0) * level
    p.disc(f"{pre} / Level thumb", tx, ly + 1, 3.2, "text.secondary")


LEVELS = [0.74, 0.70, 0.62, 0.72, 0.66, 0.60, 0.55, 0.76, 0.58, 0.0]


def lanes51(name, i, variant, playing=True):
    p = V.lane2_part(name, i, "B" if playing else "A", ROW, A_HW, VIEW0, VIEW1, BW, playing=playing)
    if variant == "B" and ARR2[i][1] is not None:
        header_level(p, f"{name} / Header", 0, 0, A_HW, ROW, ARR2[i][1], LEVELS[i])
    return p


def board_arr(variant):
    FX, FY = 20, 96
    W = A_HW + (VIEW1 - VIEW0 + 1) * BW
    a = lambda b: A_HW + (b - VIEW0) * BW
    big = {"A": "Ventana principal · 2 · Arreglo — A «Regla que guía» (desde el v2 aprobado)",
           "B": "Ventana principal · 2 · Arreglo — B «Pistas con nivel»"}[variant]
    small = {"A": "Se queda todo el v2: cabeceras con ranuras fijas, silencio con identidad, medidor solo con sonido, clips. Cambia la regla "
                  "(28 pt, secciones en fichas de color, compases a 11 pt con tiempos, el bucle como banda), el cursor en el acento con su posición, "
                  "y el final de la canción.",
             "B": "Como A, y cada cabecera lleva una línea de nivel con su 0 dB marcado: un balance rápido sin abrir el mezclador "
                  "(como Studio One y Ableton). Sin caja en reposo; el número al pasar la mano."}[variant]
    parts = [("Title", lambda: title("Title", 1880, big, small), 20, 12),
             ("Frame", lambda: arr_frame51("Frame", A_HW, VIEW0, VIEW1, BW, 10, ROW, "Sonando · 44 pt"), FX, FY)]
    for i in range(10):
        parts.append((f"Lane {i+1}", (lambda i=i: lanes51(f"Lane {i+1}", i, variant)), FX, FY + RULER + i * ROW))
    parts.append(("Past end", lambda: past_end("Past end", A_HW, VIEW0, VIEW1, BW, RULER + 10 * ROW), FX + a(SONG_END), FY))
    parts.append(("Playhead", lambda: playhead51("Playhead", 28 + 10 * ROW, "5.3.2"), FX + a(PLAY_AT) - (tw("5.3.2", "label") + 14) / 2, FY + 18))
    notes = NOTES[variant]
    parts.append(("Notes", lambda: notes_pic("Notes", 1880, notes), 20, FY + RULER + 10 * ROW + 24))
    return parts


NOTES = {
    "A": [
        "Qué cambia frente al v2 (aprobado 2026-12-10) y por qué, medido contra la lista de reproducción de FL a la misma escala:",
        "· Regla de 18 a 28 pt: los números de compás de 9 a 11 pt (hoy no pasan la regla de 11 pt), con marcas de tiempo; las secciones en fichas de su color.",
        "· El bucle como banda con sus extremos (hoy una línea fina arriba): se ve dónde empieza y acaba sin buscarlo.",
        "· El cursor en el color de acento con su posición (5.3.2): hoy blanco y sin número.",
        "· Tras el último compás de la canción, los carriles un paso más quietos y una marca «Fin».",
        "Todo lo demás es el v2 tal cual: ranuras M / S / grabar / automatización, medidores de 3 pt solo sonando, clips con su contenido, enlazados, bucles.",
    ],
    "B": [
        "B frente a A: una línea de nivel en el pie de cada cabecera (0 dB marcado al 80 %, el pulgar en el valor, color de la familia).",
        "Arrastrar la línea cambia el volumen de la pista; Alt+arrastrar, el paneo. El número aparece bajo la mano. El carril de automatización (Filtro · Pad) no lleva línea: manda su curva.",
        "Coste: una marca más por cabecera en reposo. Ganancia: equilibrar sin abrir el mezclador, como Studio One y Ableton.",
    ],
}

BOARDS["W2A"] = ("Window · arrangement A", 0, 0, 1920, 720, lambda: board_arr("A"))
BOARDS["W2B"] = ("Window · arrangement B", 0, 0, 1920, 720, lambda: board_arr("B"))
