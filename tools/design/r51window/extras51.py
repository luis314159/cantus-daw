"""Round 51, the owner's three requests of 2026-12-21, drawn before any code:

  W8  the tempo, FL's way: each part of the number is its own control (the whole BPM steps 1,
      the first decimal 0.1, the next 0.01 and 0.001); the part under the hand is underlined
      and the wheel steps it; Shift still makes a drag finer; double-click types a value.
  W9  the piano roll's keyboard: a setting «Nombres en el teclado: Solo Do · Todas», Solo Do by
      default (today's); Todas names every key, the black ones too.
  W10 the logo and the taskbar icon in one place, with the user's own: the ten logos, «Tu
      logotipo» (PNG or SVG, square, from 256 px), its tint, the icon colour, and a preview at
      the sizes the system uses (16, 24, 32, 48) and on the splash.
"""
from desk import BOARDS, notes_pic, title, fill_path
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc
from icons51 import app_icon

LOGOS = "file:///C:/projects/daw-r51/window/crates/cantus-ui/assets/logos/"


# ------------------------------------------------------------------ W8 tempo
def tempo_well(p, pre, x, y, part, dragging=False):
    """The tempo's LCD well (round 44's glass); `part` is the part under the hand: None,
    'whole', 'd1', 'd2', 'd3'."""
    w, h = 132, 30
    p.rect(f"{pre} / Well", x, y, w, h, "surface.well", 5)
    p.rect(f"{pre} / Glass", x + 2, y + 2, w - 4, h - 4, "#000000", 4, opacity=0.18)
    parts = [("whole", "124", 0), ("dot", ",", 0), ("d1", "0", 0), ("d2", "0", 0), ("d3", "0", 0)]
    cx = x + 10
    widths = {"whole": tw("124", "hero"), "dot": 4, "d1": tw("0", "value"), "d2": tw("0", "value"), "d3": tw("0", "value")}
    for key, word, _ in parts:
        ww = widths[key]
        on = part == key or (part == "fine" and key in ("d2", "d3"))
        ink = "text.readout"
        role = "hero" if key in ("whole", "dot") else "value"
        yy = y + (3 if role == "hero" else 9)
        hh = 24 if role == "hero" else 16
        if on:
            p.rect(f"{pre} / {key} / Hover", cx - 2, y + 4, ww + 4, h - 8, "accent.highlight", 3, opacity=0.16)
            p.rect(f"{pre} / {key} / Line", cx, y + h - 5, ww, 1.5, "accent.highlight", 1)
        p.text(f"{pre} / {key}", word, role, ink, cx, yy + (3 if role == "value" else 0), ww + 2, hh, "left")
        cx += ww + (1.5 if key in ("d1", "d2") else 0)
    p.text(f"{pre} / Unit", "BPM", "label", "text.secondary", x + w - 34, y, 30, h, "left")
    if dragging:
        word = {"whole": "+3", "d1": "+0,3", "d2": "+0,03", "d3": "+0,003"}[part]
        pw = tw(word, "label") + 14
        p.rect(f"{pre} / Pill", x + 30, y - 22, pw, 18, "device.value_pill", 4)
        p.text(f"{pre} / Pill / Word", word, "label", "text.primary", x + 30, y - 22, pw, 18, "center")


def boardW8():
    cases = [(None, False, "En reposo", "124,000 BPM, como hoy."),
             ("whole", False, "Sobre «124»", "Arrastrar o la rueda: de 1 en 1."),
             ("d1", False, "Sobre el primer decimal", "De 0,1 en 0,1."),
             ("d2", False, "Sobre el segundo", "De 0,01 en 0,01."),
             ("d3", False, "Sobre el tercero", "De 0,001 en 0,001."),
             ("d1", True, "Arrastrando el primer decimal", "La píldora dice cuánto lleva: +0,3.")]

    def pic():
        p = Pic("Tempo", 1200, 300)
        for k, (part, drag, cap, line) in enumerate(cases):
            x = 20 + (k % 3) * 390
            y = 40 + (k // 3) * 130
            tempo_well(p, f"Case {k}", x, y, part, drag)
            p.text(f"Case {k} / Caption", cap, "control", "text.primary", x + 150, y, 230, 18, "left")
            p.text(f"Case {k} / Line", line, "label", "text.secondary", x + 150, y + 16, 230, 16, "left")
        return p
    notes = [
        "Como FL: cada parte del número es su propio control. Bajo la mano, la parte que se va a mover se subraya en el acento.",
        "Arrastrar arriba o abajo, o la rueda, mueve esa parte: 1, 0,1, 0,01 o 0,001 BPM por paso (hoy: 0,25 BPM por píxel en todo el número).",
        "Shift hace el arrastre diez veces más fino en cualquier parte. Doble clic escribe el valor (hoy vuelve a 120: pasa a Alt+doble clic).",
        "Clic en «BPM» sigue siendo marcar el tempo (Tap). Lo mismo para el compás 4/4 (numerador y denominador, cada uno el suyo).",
    ]
    return [("Title", lambda: title("Title", 1200, "Petición · Tempo con dígito a elegir (como FL)",
                                    "Afinar el tempo moviendo solo el dígito que importa."), 20, 12),
            ("Pic", pic, 0, 50), ("Notes", lambda: notes_pic("Notes", 1200, notes), 20, 340)]


# ------------------------------------------------------------------ W9 keyboard names
NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"]
ES = ["Do", "Do♯", "Re", "Re♯", "Mi", "Fa", "Fa♯", "Sol", "Sol♯", "La", "La♯", "Si"]
BLACK = {1, 3, 6, 8, 10}


def keys(p, pre, x, y, all_names, lang="en"):
    KB, ROWH = 86, 16
    for i, m in enumerate(range(84, 59, -1)):
        yy = y + i * ROWH
        pc = m % 12
        p.rect(f"{pre} / {m} / White", x, yy, KB, ROWH, "keys.white")
        if pc in BLACK:
            p.rect(f"{pre} / {m} / Black", x, yy + 1, KB * 0.6, ROWH - 2, "keys.black", 2)
        p.rect(f"{pre} / {m} / Seam", x, yy + ROWH - 0.5, KB, 0.5, "#000000", 0, opacity=0.18)
        nm = (NAMES if lang == "en" else ES)[pc] + str(m // 12 - 1)
        if pc == 0:
            p.text(f"{pre} / {m} / Name", nm, "control", "#2A2F38", x + KB - 40, yy, 36, ROWH, "right")
        elif all_names:
            if pc in BLACK:
                p.text(f"{pre} / {m} / Name", nm, "label", "#E6E8EB", x + 3, yy, KB * 0.6 - 5, ROWH, "left")
            else:
                p.text(f"{pre} / {m} / Name", nm, "label", "#4A505A", x + KB - 40, yy, 36, ROWH, "right")


def boardW9():
    def pic():
        p = Pic("Keys", 1200, 470)
        p.rect("Ground", 0, 0, 1200, 470, "surface.ink")
        for k, (cap, allnames, lang) in enumerate((("Solo Do (por defecto, como hoy)", False, "en"),
                                                  ("Todas · C D E…", True, "en"),
                                                  ("Todas · Do Re Mi…", True, "es"))):
            x = 20 + k * 200
            p.text(f"Cap {k}", cap, "control", "text.primary", x, 6, 190, 18, "left")
            keys(p, f"Keys {k}", x, 30, allnames, lang)
        # the setting, in the piano roll's «•••» menu and in Settings › Piano roll
        mx, my = 660, 30
        p.rect("Menu", mx, my, 330, 150, "menu.face", 6, stroke="menu.edge", sw=1)
        p.text("Menu / Head", "Ver", "section", "text.secondary", mx + 12, my + 6, 100, 18, "left")
        rows = [("Fantasmas", "Acordes, Bajo"), ("Plegar", "No"), ("Nombres en las notas", "Si caben"),
                ("Nombres en el teclado", "Solo Do ▸")]
        for i, (a, b) in enumerate(rows):
            ry = my + 28 + i * 28
            if i == 3:
                p.rect(f"Menu / Row {i} / Hover", mx + 4, ry, 322, 26, "menu.row_hover", 4)
            p.text(f"Menu / Row {i} / Label", a, "body", "menu.text", mx + 14, ry, 180, 26, "left")
            p.text(f"Menu / Row {i} / Value", b, "label", "text.secondary", mx + 190, ry, 126, 26, "right")
        sx, sy = mx + 334, my + 28 + 3 * 28
        p.rect("Sub", sx, sy - 4, 150, 64, "menu.face", 6, stroke="menu.edge", sw=1)
        for i, (word, on) in enumerate((("Solo Do", True), ("Todas", False))):
            ry = sy + i * 28
            p.text(f"Sub / {word}", word, "body", "menu.text", sx + 30, ry, 110, 26, "left")
            if on:
                p.text(f"Sub / {word} / Check", "✓", "body", "accent.highlight", sx + 8, ry, 18, 26, "center")
        return p
    notes = [
        "Un ajuste «Nombres en el teclado»: Solo Do (por defecto, como hoy) o Todas. Con Todas, cada tecla lleva su nombre:",
        "las blancas a la derecha, las negras sobre la tecla negra en tinta clara; el Do sigue en su peso mayor para encontrar la octava.",
        "Se cambia en el menú «•••» del piano roll (Ver ▸ Nombres en el teclado) y en Ajustes ▸ Piano roll. Sigue el idioma y la notación",
        "que ya elige el usuario (C D E o Do Re Mi). Se guarda con los ajustes, no con la canción.",
    ]
    return [("Title", lambda: title("Title", 1200, "Petición · Nombres de todas las notas en el teclado del piano roll",
                                    "Desactivado por defecto; una opción del menú Ver y de Ajustes."), 20, 12),
            ("Pic", pic, 0, 50), ("Notes", lambda: notes_pic("Notes", 1200, notes), 20, 530)]


# ------------------------------------------------------------------ W10 the logo and the icon, with the user's own
def boardW10():
    def pic():
        W = 1200
        p = Pic("Logo", W, 560)
        p.rect("Ground", 0, 0, W, 560, "surface.panel", 6)
        p.text("Band", "Logotipo e icono", "section", "text.primary", 16, 10, 300, 22, "left")
        p.text("Where", "Ajustes ▸ Apariencia ▸ Logotipo e icono (hoy: parte en «Temas», parte en «Aspecto»)", "label", "text.secondary",
               16, 30, 700, 16, "left")
        side = 64
        for k in range(10):
            x = 16 + k * (side + 12)
            on = k == 2
            p.rect(f"Logo {k+1} / Tile", x, 60, side + 8, side + 8, "surface.tile", 6)
            if on:
                p.rect(f"Logo {k+1} / On", x, 60, side + 8, side + 8, None, 6, stroke="accent.selection", sw=1.5)
            p.els.append(f'<image href="{LOGOS}{k+1:02d}.svg" x="{p.X(x + 8):.1f}" y="{p.Y(68):.1f}" width="{side - 8}" height="{side - 8}"/>')
        # the user's own
        x = 16 + 10 * (side + 12)
        p.rect("Own / Tile", x, 60, side + 8, side + 8, None, 6, stroke="lines.control_edge", sw=1.2)
        p.text("Own / Plus", "+", "hero", "text.secondary", x, 64, side + 8, 30, "center")
        p.text("Own / Word", "Tu logotipo", "label", "text.secondary", x, 100, side + 8, 16, "center")
        y = 150
        p.text("Own / Hint", "Tu logotipo: PNG o SVG cuadrado, desde 256 px. Se guarda con tus ajustes (no con las canciones).", "label",
               "text.secondary", 16, y, 760, 16, "left")
        p.rect("Upload", 16, y + 24, 140, 26, "accent.brand", 5)
        p.text("Upload / Word", "Subir imagen…", "control", "accent.primary_ink", 16, y + 24, 140, 26, "center")
        p.text("Remove", "Quitar y volver al de Cantus", "control", "text.secondary", 170, y + 24, 220, 26, "left")
        y += 70
        for k, (lab, opts, on) in enumerate((("Colores del logotipo", ["Original", "Del tema", "Del icono"], 0),
                                             ("Color del icono", ["Automático", "Original", "Del tema", "Grafito", "Propio…"], 0))):
            ry = y + k * 36
            p.text(f"Row {k} / Label", lab, "label", "text.secondary", 16, ry, 140, 26, "left")
            cx = 160
            for i, o in enumerate(opts):
                ow = tw(o, "control") + 22
                p.rect(f"Row {k} / {o}", cx, ry, ow, 26, "toolbar.key_on" if i == on else "surface.well", 4)
                p.text(f"Row {k} / {o} / Word", o, "control", "text.primary" if i == on else "text.secondary", cx, ry, ow, 26, "center")
                cx += ow + 4
        p.text("Own note", "Con tu logotipo, «Colores del logotipo» queda en Original: tu imagen se muestra tal cual.", "label", "text.placeholder",
               16, y + 72, 700, 16, "left")
        # the preview at the sizes the system uses
        y += 110
        p.text("Preview", "Así se verá", "section", "text.primary", 16, y, 200, 20, "left")
        bar_y = y + 30
        p.rect("Taskbar", 16, bar_y, 520, 56, "#1F2430", 6)
        p.text("Taskbar / Word", "Barra de tareas", "label", "#9AA3AD", 26, bar_y + 4, 200, 14, "left")
        for i, sz in enumerate((16, 24, 32, 48)):
            bx = 40 + i * 110
            p.els.append(f'<image href="{LOGOS}03.svg" x="{p.X(bx):.1f}" y="{p.Y(bar_y + 50 - sz):.1f}" width="{sz}" height="{sz}"/>')
            p.text(f"Size {sz}", f"{sz} px", "label", "#9AA3AD", bx + sz + 6, bar_y + 34, 50, 16, "left")
        p.rect("Splash", 580, y + 30, 360, 200, "#10131A", 8)
        p.els.append(f'<image href="{LOGOS}03.svg" x="{p.X(720):.1f}" y="{p.Y(y + 60):.1f}" width="80" height="80"/>')
        p.text("Splash / Name", "Cantus", "title", "#E6E8EB", 580, y + 150, 360, 20, "center")
        p.text("Splash / Word", "Pantalla de inicio", "label", "#9AA3AD", 580, y + 172, 360, 16, "center")
        return p
    notes = [
        "Hoy el logotipo (10 dibujos y su color) está al final de la pestaña «Temas» y el color del icono de la barra de tareas en «Aspecto»;",
        "por eso no se encuentra. Pasan juntos a una sección propia, «Logotipo e icono», con una vista previa a los tamaños reales.",
        "Nuevo: «Tu logotipo» — un estudio sube su imagen (PNG o SVG cuadrado, desde 256 px); se usa en la ventana, la barra de tareas",
        "y la pantalla de inicio. «Quitar» vuelve al de Cantus. La imagen se copia a la carpeta de ajustes; nunca se escribe en las canciones.",
        "La marca Cantus sigue en «Acerca de» y en el título de la ventana (TRADEMARKS.md: el nombre es del dueño; el icono propio es del usuario).",
    ]
    return [("Title", lambda: title("Title", 1200, "Petición · Logotipo e icono en un lugar, con el tuyo propio",
                                    "Los diez de Cantus, su color, el color del icono y un logotipo subido por el usuario."), 20, 12),
            ("Pic", pic, 20, 50), ("Notes", lambda: notes_pic("Notes", 1200, notes), 20, 625)]


BOARDS["W8"] = ("Request · tempo digits", 0, 0, 1240, 420, boardW8)
BOARDS["W9"] = ("Request · key names", 0, 0, 1240, 610, boardW9)
BOARDS["W10"] = ("Request · logo and icon", 0, 0, 1240, 720, boardW10)
