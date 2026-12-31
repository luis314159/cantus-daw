"""Round 51, the main window, screen 12: menus (today `ara-menu.png`: words only, information
lines and actions in the same ink weight, no icons, no shortcuts).

  A «Menú que enseña»: a column for icons (the app's own) and checks; the shortcut at the right
    in secondary ink; sections with a small title; information lines in secondary ink and not
    clickable-looking; a submenu arrow; a dangerous action in the destructive red at the end;
    under the hand, a row in the accent tint. Drawn on Edit and on a clip's context menu.
"""
from desk import BOARDS, notes_pic, title
from desk_v2 import tw
from svgkit import Pic
from icons51 import app_icon

ROW = 26


def menu(name, items, W=290):
    h = 8
    for it in items:
        h += 10 if it is None else (20 if it[0] == "head" else ROW)
    p = Pic(name, W, h)
    p.rect("Face", 0, 0, W, h, "menu.face", 7, stroke="menu.edge", sw=1)
    y = 4
    for k, it in enumerate(items):
        if it is None:
            p.rect(f"Sep {k}", 10, y + 4, W - 20, 1, "menu.separator")
            y += 10
            continue
        kind = it[0]
        if kind == "head":
            p.text(f"Head {k}", it[1], "label", "text.secondary", 12, y + 2, W - 24, 16, "left")
            y += 20
            continue
        _, word, icon, key, state = it
        if state == "hover":
            p.rect(f"Row {k} / Hover", 4, y, W - 8, ROW, "menu.row_hover", 5)
        ink = {"info": "text.secondary", "disabled": "text.disabled", "danger": "accent.destructive"}.get(state, "menu.text")
        if icon == "✓":
            p.text(f"Row {k} / Check", "✓", "control", "accent.highlight", 8, y, 22, ROW, "center")
        elif icon:
            app_icon(p, icon, 20, 9, y + 3, ink if state != "hover" else "text.primary")
        p.text(f"Row {k} / Word", word, "body", ink, 36, y, W - 120, ROW, "left")
        if key == "›":
            p.text(f"Row {k} / Sub", "›", "control", "text.secondary", W - 26, y, 16, ROW, "center")
        elif key:
            p.text(f"Row {k} / Key", key, "label", "text.secondary", W - 110, y, 96, ROW, "right")
        y += ROW
    return p


# r51:window (integration, 2026-12-23): the chords are the app's default keymap's —
# Duplicate is FL's Ctrl+B; Invert selection and Follow have none (Ctrl+I is Insert scene,
# Ableton's chord in the session view; Ctrl+Shift+I is Pick an element; a bare F is no
# convention for Follow).
EDIT = [
    ("item", "Deshacer «Mover clip»", "undo", "Ctrl+Z", ""),
    ("item", "Rehacer", "redo", "Ctrl+Y", "disabled"),
    None,
    ("item", "Cortar", "slice", "Ctrl+X", ""),
    ("item", "Copiar", None, "Ctrl+C", "hover"),
    ("item", "Pegar", None, "Ctrl+V", ""),
    ("item", "Duplicar", None, "Ctrl+B", ""),
    None,
    ("head", "Seleccionar"),
    ("item", "Todo", "select", "Ctrl+A", ""),
    ("item", "Del mismo color", None, "", ""),
    ("item", "Invertir selección", None, "", ""),
    None,
    ("item", "Imán", "snap", "›", ""),
    ("item", "Seguir el cursor", "follow", "", ""),
    None,
    ("item", "Borrar", "erase", "Supr", "danger"),
]

CLIP = [
    ("head", "Clip · Acordes (4 compases)"),
    ("item", "Abrir en el piano roll", "pianoRoll", "Doble clic", ""),
    ("item", "Renombrar…", None, "F2", ""),
    ("item", "Color", None, "›", ""),
    None,
    ("item", "Enlazar copias", None, "", "hover"),
    ("item", "Silenciar el clip", "muteTool", "0", ""),
    ("item", "Bucle", "loop", "", ""),
    ("item", "Ajustar al tempo", "✓", "", ""),
    None,
    ("head", "Plug-in ARA"),
    ("item", "Cantus Test ARA renderiza este clip", None, "", "info"),
    ("item", "Abrir Cantus Test ARA", "plugins", "", ""),
    ("item", "Soltar Cantus Test ARA", None, "", ""),
    None,
    ("item", "Borrar el clip", "erase", "Supr", "danger"),
]


def boardW15():
    notes = [
        "Frente a hoy: los menús son solo palabras; las líneas de información («renderiza este clip») y las acciones tienen el mismo peso.",
        "Ahora: una columna de iconos del programa y de marcas (✓), el atajo a la derecha en tinta secundaria, secciones con título pequeño,",
        "la información en tinta secundaria (no parece pulsable), la flecha de submenú, lo destructivo en rojo al final, y la fila bajo la mano en el acento.",
    ]
    return [("Title", lambda: title("Title", 900, "Ventana principal · 12 · Menús — A «Menú que enseña»",
                                    "Iconos, atajos y secciones; la información no compite con las acciones."), 20, 12),
            ("Edit", lambda: menu("Edit", EDIT), 20, 60),
            ("Clip", lambda: menu("Clip", CLIP, 320), 340, 60),
            ("Notes", lambda: notes_pic("Notes", 900, notes), 20, 520)]


BOARDS["W15"] = ("Window · menus", 0, 0, 900, 590, boardW15)
