"""Round 51, the main window, screen 5: the inspector (a mixer strip in view).

Today (`shoot_inspector`, strip case): one long column — the instrument, the input, Pre FX and
latency, inserts, the EQ, sends, then nine folded rows of equal weight (Receives, Routing,
Sidechain, Recording, Automation, Level, Freeze, Channel modulators). The audit found: nothing
says at the top what the strip is doing (its level, pan, meter); the folded rows are a list of
equal lines; the EQ's band labels are small.

  A «Ficha del canal»: a head card with the strip itself (band, name, a meter, level, pan,
    M/S); the sections with content as cards; the folded ones as a 2-column grid of label/value
    tiles that opens one at a time.
  B «Pestañas»: the same head card, then tabs (Canal · Efectos · Envíos · Ruteo · Grabación) so
    one thing is in view at a time and nothing scrolls.

`bash pv.sh insp51 W5 calm night paper`.
"""
import desk
from desk import BOARDS, notes_pic, title, calm_knob, glyph_key, fill_path
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc, meter_bars, pos

IW, IH = 300, 900
FAMC = "source"


def head_card(p, x, y, w):
    """The strip in the inspector: its band and name, a meter, the level and pan, M/S."""
    h = 96
    p.rect("Head / Card", x, y, w, h, f"desk.strip.{FAMC}.t10", 6)
    p.rect("Head / Band", x, y, w, 26, "hue." + FAMC, 6)
    p.rect("Head / Band foot", x, y + 20, w, 6, "hue." + FAMC)
    p.text("Head / Number", "1", "label", "accent.primary_ink", x + 8, y, 14, 26, "left")
    p.text("Head / Name", "Keys", "control", "accent.primary_ink", x + 22, y, 120, 26, "left")
    p.text("Head / Kind", "Canal del mezclador", "label", "accent.primary_ink", x + w - 150, y, 142, 26, "right")
    # meter, horizontal, with the 0 dB mark
    mx, my, mw = x + 10, y + 36, w - 20
    p.rect("Head / Meter well", mx, my, mw, 11, "meters.well", 2)
    for k, lv in enumerate((-9.0, -10.5)):
        L = mw * pos(lv)
        p.rect(f"Head / Meter {k}", mx + 1, my + 1 + k * 5, L * 0.8 / 0.8, 4, "meters.low", 1)
    p.rect("Head / Unity", mx + mw * pos(0.0), my - 2, 1.5, 15, "text.secondary")
    # level, pan, M S
    p.text("Head / Level label", "Nivel", "label", "desk.strip.ink_t18", x + 10, y + 52, 40, 14, "left")
    p.rect("Head / Level well", x + 10, y + 70, 64, 18, mixc(T(f"desk.strip.{FAMC}.t10"), "#0B0F16", 0.4), 3)
    p.text("Head / Level value", "−2,4 dB", "value", "text.primary", x + 10, y + 70, 64, 18, "center")
    p.text("Head / Pan label", "Paneo", "label", "desk.strip.ink_t18", x + 92, y + 52, 40, 14, "left")
    calm_knob(p, "Head / Pan", x + 104, y + 81, 8, 0.42, 0.5, "rest", 3.0)
    p.text("Head / Pan value", "15 L", "value", "text.primary", x + 124, y + 70, 40, 18, "left")
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"Head / {word}", x + w - 64 + k * 26, y + 66, 22, 22, word, "rest", "text.secondary")
    return h


def section(p, x, y, w, name, count=None, open_=True):
    p.text(f"{name} / Chevron", "⌄" if open_ else "›", "label", "text.secondary", x, y, 12, 22, "center")
    p.text(f"{name} / Title", name, "section", "text.primary", x + 14, y, 160, 22, "left")
    if count is not None:
        p.text(f"{name} / Count", str(count), "label", "text.secondary", x + w - 40, y, 36, 22, "right")
    return 24


def inserts(p, x, y, w):
    rows = [("Aequalis", "EQ", "tone", True), ("Comprimo", "Comp", "dynamics", True), ("Spatium", "Space · en pausa", "space", False),
            ("Cantus", "Ganancia de prueba", "output", True)]
    for k, (nm, kind, fam, on) in enumerate(rows):
        ry = y + k * 26
        p.rect(f"Inserts / {k} / Row", x, ry, w, 24, "surface.tile", 4)
        p.rect(f"Inserts / {k} / Family", x, ry, 3, 24, "hue." + fam, 1, opacity=1 if on else 0.35)
        p.text(f"Inserts / {k} / N", str(k + 1), "label", "text.secondary", x + 8, ry, 12, 24, "left")
        p.text(f"Inserts / {k} / Name", nm, "control", "text.primary" if on else "text.disabled", x + 22, ry, 90, 24, "left")
        p.text(f"Inserts / {k} / Kind", kind, "label", "text.secondary" if on else "text.disabled", x + 22 + tw(nm, "control") + 8, ry, 130, 24, "left")
        p.disc(f"Inserts / {k} / Lamp", x + w - 12, ry + 12, 3.5, "accent.led_on" if on else "text.disabled")
    p.text("Inserts / Add", "+  Añadir un efecto", "label", "text.secondary", x + 4, y + 4 * 26, 200, 20, "left")
    return 4 * 26 + 24


def eq(p, x, y, w):
    h = 70
    p.rect("EQ / Well", x, y, w, h, "surface.well", 4)
    for f, lab in ((0.22, "100"), (0.52, "1k"), (0.82, "10k")):
        p.rect(f"EQ / Grid {lab}", x + w * f, y + 4, 1, h - 8, "lines.grid")
        p.text(f"EQ / Hz {lab}", lab, "label", "text.secondary", x + w * f - 15, y + h - 15, 30, 14, "center")
    p.rect("EQ / Zero", x + 4, y + h / 2, w - 8, 1, "lines.beat")
    pts = [(0, 0), (0.15, -2), (0.3, -4), (0.45, -1), (0.52, 6), (0.6, 0), (0.78, -3), (0.9, -5), (1, -5)]
    p.path("EQ / Curve", lambda X, Y: "M " + " L ".join(f"{X(x + 6 + a * (w - 12)):.1f} {Y(y + h / 2 + b * 1.6):.1f}" for a, b in pts), "text.primary", 1.6)
    for k, (fx, by, fam) in enumerate(((0.22, -3.8, "dynamics"), (0.52, 6, "tone"), (0.82, -4.5, "source"))):
        p.disc(f"EQ / Band {k}", x + w * fx, y + h / 2 + by * 1.6, 4.5, "hue." + fam)
    labs = [("Shelf grave", "100 Hz", "+2,5", "dynamics"), ("Campana", "1,20 kHz", "−3,5", "tone"), ("Shelf agudo", "8,00 kHz", "+3,0", "source")]
    cw = w / 3
    for k, (nm, hz, db, fam) in enumerate(labs):
        cx = x + k * cw
        p.rect(f"EQ / {k} / Dot", cx + 2, y + h + 9, 6, 2, "hue." + fam)
        p.text(f"EQ / {k} / Name", nm, "label", "text.secondary", cx + 11, y + h + 2, cw - 12, 16, "left")
        p.text(f"EQ / {k} / Hz", hz, "value", "text.primary", cx + 2, y + h + 18, cw - 4, 16, "left")
        p.text(f"EQ / {k} / dB", db + " dB", "label", "text.secondary", cx + 2, y + h + 34, cw - 4, 16, "left")
    return h + 56


def sends(p, x, y, w):
    for k, (nm, v, word) in enumerate((("Sala", 0.62, "−6,0 dB"), ("Eco", 0.45, "−12,4 dB"))):
        ry = y + k * 28
        p.text(f"Sends / {k} / Name", nm, "control", "text.primary", x + 4, ry, 60, 24, "left")
        bx, bw = x + 64, w - 64
        p.rect(f"Sends / {k} / Track", bx, ry + 4, bw, 16, "surface.well", 3)
        p.rect(f"Sends / {k} / Fill", bx + 1, ry + 5, (bw - 2) * v, 14, "hue.space", 2, opacity=0.45)
        p.text(f"Sends / {k} / Value", word, "value", "text.primary", bx + 6, ry + 4, bw - 12, 16, "right")
    p.text("Sends / Add", "+  Añadir un envío", "label", "text.secondary", x + 4, y + 56, 200, 20, "left")
    return 80


TILES = [("Recibe", "Nada"), ("Ruteo", "Máster"), ("Cadena lateral", "Nada"), ("Grabación", "Sin entrada"),
         ("Automatización", "0 carriles"), ("Congelar", "No"), ("Moduladores", "Ninguno"), ("Pre FX · Latencia", "0,0 ms")]


def tiles(p, x, y, w):
    cw = (w - 6) / 2
    for k, (lab, val) in enumerate(TILES):
        tx, ty = x + (k % 2) * (cw + 6), y + (k // 2) * 44
        p.rect(f"Tiles / {k}", tx, ty, cw, 40, "surface.tile", 5)
        p.text(f"Tiles / {k} / Label", lab, "label", "text.secondary", tx + 8, ty + 3, cw - 12, 16, "left")
        p.text(f"Tiles / {k} / Value", val, "control", "text.primary", tx + 8, ty + 19, cw - 24, 18, "left")
        p.text(f"Tiles / {k} / Open", "›", "control", "text.secondary", tx + cw - 16, ty + 10, 12, 20, "center")
    return 4 * 44


def instrument_row(p, x, y, w):
    p.rect("Instrument / Row", x, y, w, 30, "surface.tile", 5)
    p.text("Instrument / Glyph", "▦", "control", "text.secondary", x + 8, y, 16, 30, "center")
    p.text("Instrument / Name", "Firmus", "control", "text.primary", x + 30, y, 60, 30, "left")
    p.text("Instrument / Kind", "Teclas", "label", "text.secondary", x + 80, y, 80, 30, "left")
    p.text("Instrument / Open", "Abrir ›", "label", "text.secondary", x + w - 60, y, 52, 30, "right")
    return 36


def inspector(variant):
    p = Pic("Inspector " + variant, IW, IH)
    p.rect("Ground", 0, 0, IW, IH, "surface.panel")
    x, w = 10, IW - 20
    y = 8
    y += head_card(p, x, y, w) + 10
    y += instrument_row(p, x, y, w)
    if variant == "A":
        y += section(p, x, y, w, "Inserciones", 4)
        y += inserts(p, x, y, w) + 4
        y += section(p, x, y, w, "Ecualizador")
        y += eq(p, x, y, w) + 4
        y += section(p, x, y, w, "Envíos", 2)
        y += sends(p, x, y, w) + 4
        y += section(p, x, y, w, "Más")
        y += tiles(p, x, y, w)
    else:
        tabs = ["Canal", "Efectos", "Envíos", "Ruteo", "Grabar"]
        tw_ = w / len(tabs)
        p.rect("Tabs / Ground", x, y, w, 28, "surface.well", 5)
        for k, t in enumerate(tabs):
            if k == 1:
                p.rect(f"Tabs / {t} / On", x + k * tw_ + 2, y + 2, tw_ - 4, 24, "toolbar.key_on", 4)
            p.text(f"Tabs / {t}", t, "control", "text.primary" if k == 1 else "text.secondary", x + k * tw_, y, tw_, 28, "center")
        y += 36
        y += section(p, x, y, w, "Inserciones", 4)
        y += inserts(p, x, y, w) + 8
        y += section(p, x, y, w, "Ecualizador")
        y += eq(p, x, y, w) + 8
        p.text("Tabs / Hint", "Envíos, ruteo y grabación en sus pestañas: nada se desplaza.", "label", "text.placeholder", x, y, w, 16, "left")
    return p


def boardW5():
    return [("Title", lambda: title("Title", 1000, "Ventana principal · 5 · Inspector (canal del mezclador)",
                                    "A: una ficha del canal arriba, secciones con contenido como tarjetas, lo plegado en una rejilla de fichas. "
                                    "B: la misma ficha y pestañas, sin desplazar."), 20, 12),
            ("A label", lambda: notes_pic("A label", 300, ["A «Ficha del canal»"]), 20, 52),
            ("A", lambda: inspector("A"), 20, 72),
            ("B label", lambda: notes_pic("B label", 300, ["B «Pestañas»"]), 340, 52),
            ("B", lambda: inspector("B"), 340, 72),
            ("Notes", lambda: notes_pic("Notes", 330, NOTES), 660, 72)]


NOTES = [
    "Frente a hoy:",
    "· Arriba, la ficha del canal: su banda y nombre,",
    "  un medidor con la marca de 0 dB, nivel en un",
    "  pozo, paneo con el mando calmo, M y S. Hoy",
    "  el inspector no dice cómo suena la pista.",
    "· El instrumento en una fila con «Abrir ›».",
    "· Inserciones como fichas con su color de",
    "  familia y su luz; la pausada, apagada.",
    "· EQ: etiquetas de banda a 11 pt, frecuencia",
    "  a 12 pt, la ganancia debajo; puntos del",
    "  color de cada banda.",
    "· Las nueve filas plegadas (todas iguales)",
    "  pasan a 8 fichas en dos columnas con su",
    "  valor: se leen sin abrir nada.",
    "",
    "B: las mismas piezas en pestañas.",
    "Coste: un clic más para ver otra cosa;",
    "a cambio, nada se desplaza.",
]

BOARDS["W5"] = ("Window · inspector A and B", 0, 0, 1000, 990, boardW5)
