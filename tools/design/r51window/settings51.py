"""Round 51, the main window, screen 8: Settings › Appearance (today `docs/images/appearance.png`).

The audit (2026-12-21): the theme knobs' names change case at random (Hue, SAT, BRIGHT, Contrast,
Text; Depth, ROUND, Text size) and their knobs are 20 pt; the page is one long column with no
picture of what a change does; the logo hides at the end of «Themes» and the taskbar icon's
colour in «Look» (the owner thought both were lost).

  A «Ajuste con vista»: four tabs — Aspecto · Colores · Temas · Logotipo e icono (approved
    2026-12-21); in Aspecto the knobs at 36 pt with one way of naming (Tono, Saturación, Brillo,
    Contraste, Texto · Profundidad, Redondez, Tamaño del texto), each with its value, and a live
    miniature of the window beside them so a turn shows its effect; the meaning colours as one
    grid of swatches with their names.
"""
from desk import BOARDS, notes_pic, title, calm_knob
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc


def knob_unit(p, pre, cx, top, label, value, v):
    p.text(f"{pre} / Label", label, "label", "text.secondary", cx - 45, top, 90, 16, "center")
    calm_knob(p, f"{pre} / Knob", cx, top + 38, 14, v, 0.5, "rest", 4.5)
    p.rect(f"{pre} / Well", cx - 30, top + 64, 60, 18, "surface.well", 3)
    p.text(f"{pre} / Value", value, "value", "text.primary", cx - 30, top + 64, 60, 18, "center")


def mini_window(p, x, y, w, h):
    """A miniature of the window in the current look: top bar, browser, arrangement, mixer."""
    p.rect("Mini / Ground", x, y, w, h, "surface.ink", 6, stroke="lines.control_edge", sw=1)
    p.rect("Mini / Top", x, y, w, 12, "surface.toolbar", 6)
    p.rect("Mini / Browser", x + 1, y + 12, w * 0.16, h - 13, "surface.tile")
    p.rect("Mini / Inspector", x + w * 0.84 - 1, y + 12, w * 0.16, h - 13, "surface.tile")
    ax, aw = x + w * 0.16 + 2, w * 0.68 - 4
    fams = ["dynamics", "dynamics", "source", "tone", "modulation", "space"]
    for i, f in enumerate(fams):
        ry = y + 18 + i * 12
        p.rect(f"Mini / Head {i}", ax, ry, 30, 10, f"desk.strip.{f}.t10", 1)
        p.rect(f"Mini / Clip {i}", ax + 34 + (i % 3) * 20, ry + 1, aw - 60 - (i % 3) * 20, 8, f"hue.{f}", 1, opacity=0.6)
    my = y + 18 + 6 * 12 + 6
    for i in range(14):
        f = fams[i % 6]
        p.rect(f"Mini / Strip {i}", ax + i * (aw / 14), my, aw / 14 - 1, h - (my - y) - 4, f"desk.strip.{f}.t10", 1)
        p.rect(f"Mini / Meter {i}", ax + i * (aw / 14) + aw / 28, my + 20 + (i % 4) * 6, 2, h - (my - y) - 28 - (i % 4) * 6, "meters.low", 0)
    p.rect("Mini / Play", x + w * 0.42, y + 3, 6, 6, "meters.low", 1)


def appearance():
    W, H = 900, 640
    p = Pic("Appearance", W, H)
    p.rect("Ground", 0, 0, W, H, "surface.panel", 8)
    p.rect("Title bar", 0, 0, W, 36, "surface.toolbar", 8)
    p.text("Title", "Apariencia", "title", "text.primary", 14, 0, 200, 36, "left")
    p.text("Compare", "Comparar A / B", "control", "text.secondary", W - 260, 0, 120, 36, "center")
    p.text("Undo", "↶  ↷", "control", "text.secondary", W - 130, 0, 60, 36, "center")
    tabs = ["Aspecto", "Colores", "Temas", "Logotipo e icono"]
    tw_ = (W - 28) / 4
    p.rect("Tabs", 14, 46, W - 28, 28, "surface.well", 6)
    for k, t in enumerate(tabs):
        if k == 0:
            p.rect(f"Tab {t} / On", 16 + k * tw_, 48, tw_ - 4, 24, "toolbar.key_on", 5)
        p.text(f"Tab {t}", t, "control", "text.primary" if k == 0 else "text.secondary", 14 + k * tw_, 46, tw_, 28, "center")
    # mode and themes
    y = 88
    p.text("Mode / Label", "Modo", "label", "text.secondary", 14, y, 100, 24, "left")
    cx = 120
    for k, (word, on) in enumerate((("Oscuro", True), ("Claro", False), ("Como el sistema", False))):
        ww = tw(word, "control") + 26
        p.rect(f"Mode / {word}", cx, y, ww, 24, "toolbar.key_on" if on else "surface.well", 4)
        p.text(f"Mode / {word} / Word", word, "control", "text.primary" if on else "text.secondary", cx, y, ww, 24, "center")
        cx += ww + 4
    for k, (lab, val) in enumerate((("Tema oscuro", "Slate Lapis · Calma"), ("Tema claro", "Slate Lapis · Papel"))):
        ry = y + 34 + k * 30
        p.text(f"Theme {k} / Label", lab, "label", "text.secondary", 14, ry, 100, 24, "left")
        p.rect(f"Theme {k} / Field", 120, ry, 300, 24, "surface.well", 4)
        p.text(f"Theme {k} / Value", val + "  ▾", "control", "text.primary", 130, ry, 280, 24, "left")
    # the knobs, one naming
    y = 196
    p.text("Whole / Band", "Ajustar todo el tema", "section", "text.primary", 14, y, 300, 20, "left")
    for k, (lab, val, v) in enumerate((("Tono", "+0°", 0.5), ("Saturación", "+0 %", 0.5), ("Brillo", "+0 %", 0.5),
                                        ("Contraste", "+0 %", 0.5), ("Texto", "+0 %", 0.5))):
        knob_unit(p, f"Whole {k}", 60 + k * 90, y + 26, lab, val, v)
    y = 316
    p.text("Form / Band", "Forma", "section", "text.primary", 14, y, 300, 20, "left")
    for k, (lab, val, v) in enumerate((("Profundidad", "100 %", 0.6), ("Redondez", "100 %", 0.6), ("Tamaño del texto", "100 %", 0.6))):
        knob_unit(p, f"Form {k}", 60 + k * 90, y + 26, lab, val, v)
    p.text("Density / Label", "Densidad", "label", "text.secondary", 300, y + 34, 70, 24, "left")
    cx = 300
    for k, (word, on) in enumerate((("Compacta", False), ("Normal", True), ("Cómoda", False))):
        ww = tw(word, "control") + 22
        p.rect(f"Density / {word}", cx, y + 58, ww, 24, "toolbar.key_on" if on else "surface.well", 4)
        p.text(f"Density / {word} / Word", word, "control", "text.primary" if on else "text.secondary", cx, y + 58, ww, 24, "center")
        cx += ww + 4
    # colours with a meaning, as a grid
    y = 436
    p.text("Meaning / Band", "Colores con significado", "section", "text.primary", 14, y, 300, 20, "left")
    sw = [("Selección", "accent.selection"), ("Resalte", "accent.highlight"), ("Foco", "accent.focus"), ("Grabar", "accent.record"),
          ("LED encendido", "accent.led_on"), ("Marca", "accent.brand"), ("Medidor bajo", "meters.low"), ("Medidor −6 dB", "meters.mid"),
          ("Medidor 0 dB", "meters.high"), ("Pasos impares", "steps.odd_lit"), ("Pasos pares", "steps.even_lit"), ("Texto", "text.primary")]
    for k, (lab, tok) in enumerate(sw):
        cx, cy = 14 + (k % 3) * 150, y + 26 + (k // 3) * 40
        p.rect(f"Meaning {k} / Swatch", cx, cy, 28, 28, tok, 5)
        p.text(f"Meaning {k} / Name", lab, "label", "text.primary", cx + 36, cy, 110, 28, "left")
    # the live miniature
    p.text("Mini / Label", "Así se ve", "section", "text.primary", 500, 196, 200, 20, "left")
    mini_window(p, 500, 222, 380, 240)
    p.text("Mini / Hint", "Cada cambio se ve aquí al instante, y en la ventana detrás.", "label", "text.secondary", 500, 470, 380, 16, "left")
    return p


def boardW11():
    notes = [
        "Frente a hoy:",
        "· Cuatro pestañas: Aspecto · Colores · Temas · Logotipo e icono (la sección nueva aprobada hoy, con el tuyo propio).",
        "· Nombres de un solo modo (hoy: Hue, SAT, BRIGHT, Contrast, Text; Depth, ROUND, Text size), cada uno con su valor en un pozo.",
        "· Mandos de 28 pt calmos (hoy 20) sobre su placa, como el mezclador.",
        "· Una miniatura de la ventana a la derecha: girar un mando se ve en el acto (hoy solo detrás del diálogo, a medias).",
        "· Colores con significado en una rejilla de 3 × 4 con su muestra de 28 pt (hoy dos columnas con muestras de 24).",
    ]
    return [("Title", lambda: title("Title", 1200, "Ventana principal · 8 · Ajustes › Apariencia — A «Ajuste con vista»",
                                    "Cuatro pestañas, nombres de un solo modo, mandos del escritorio y una miniatura en vivo."), 20, 12),
            ("Appearance", appearance, 20, 60),
            ("Notes", lambda: notes_pic("Notes", 900, notes), 20, 720)]


BOARDS["W11"] = ("Window · settings appearance", 0, 0, 1000, 830, boardW11)
