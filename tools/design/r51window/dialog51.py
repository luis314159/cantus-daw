"""Round 51, the main window, screen 11: dialogs, one pattern (today `record-ask.png`,
`mastering-assistant.png`).

The audit (2026-12-21): the dialogs are long paragraphs over radio buttons, with section titles
as black bars, the heaviest thing in them; the numbers that matter (how many strips, how many MB,
the loudness now and after) sit inside sentences.

  A «Primero lo que importa»: one pattern for every dialog —
    1. the title and one sentence of what will happen;
    2. the numbers as tiles (value big, its unit, what it is);
    3. each choice as a card with its consequence in one line, the recommended one marked;
    4. the detail folded under «Detalles» for whoever wants it;
    5. Esc and the secondary action at the left, the primary at the right.
  Drawn on «Preparar para grabar» and «Asistente de mastering».
"""
from desk import BOARDS, notes_pic, title
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T


def tiles(p, pre, x, y, w, items):
    n = len(items)
    tw_ = (w - (n - 1) * 8) / n
    for k, (val, unit, what) in enumerate(items):
        tx = x + k * (tw_ + 8)
        p.rect(f"{pre} / {k}", tx, y, tw_, 60, "surface.tile", 6)
        p.text(f"{pre} / {k} / Value", val, "hero", "text.primary", tx + 12, y + 6, tw_ - 20, 26, "left")
        if "→" in val:  # a before → after pair: the unit goes under it, with what it is
            p.text(f"{pre} / {k} / What", f"{unit} · {what}", "label", "text.secondary", tx + 12, y + 36, tw_ - 20, 16, "left")
        else:
            p.text(f"{pre} / {k} / Unit", unit, "label", "text.secondary", tx + 12 + tw(val, "hero") * 1.15 + 4, y + 12, 60, 18, "left")
            p.text(f"{pre} / {k} / What", what, "label", "text.secondary", tx + 12, y + 36, tw_ - 20, 16, "left")
    return 60


def choice_cards(p, pre, x, y, w, head, opts):
    p.text(f"{pre} / Head", head, "section", "text.primary", x, y, w, 20, "left")
    cw = (w - 8) / 2
    for k, (word, line, on, rec) in enumerate(opts):
        cx = x + k * (cw + 8)
        p.rect(f"{pre} / {k}", cx, y + 24, cw, 54, "surface.tile", 6, stroke="accent.selection" if on else None, sw=1.5)
        p.ring(f"{pre} / {k} / Radio", cx + 16, y + 40, 6, "accent.selection" if on else "text.secondary", 1.5)
        if on:
            p.disc(f"{pre} / {k} / Dot", cx + 16, y + 40, 3, "accent.selection")
        p.text(f"{pre} / {k} / Word", word, "control", "text.primary", cx + 30, y + 30, cw - 40, 20, "left")
        p.text(f"{pre} / {k} / Line", line, "label", "text.secondary", cx + 30, y + 50, cw - 40, 20, "left")
        if rec:
            rw = tw("Recomendado", "label") + 12
            p.rect(f"{pre} / {k} / Rec", cx + cw - rw - 8, y + 30, rw, 16, "accent.brand", 8, opacity=0.25)
            p.text(f"{pre} / {k} / Rec word", "Recomendado", "label", "text.primary", cx + cw - rw - 8, y + 30, rw, 16, "center")
    return 84


def footer(p, x, y, w, secondary, primary):
    p.rect("Footer / Line", x - 20, y - 12, w + 40, 1, "panel.divider")
    p.rect("Footer / Esc", x, y + 6, 26, 18, None, 3, stroke="lines.control_edge", sw=1)
    p.text("Footer / Esc word", "Esc", "label", "text.secondary", x, y + 6, 26, 18, "center")
    p.text("Footer / Esc means", "cancela", "label", "text.secondary", x + 32, y + 6, 60, 18, "left")
    if secondary:
        p.text("Footer / Secondary", secondary, "control", "text.secondary", x + 110, y, 160, 30, "left")
    pw = tw(primary, "control") + 36
    p.rect("Footer / Cancel", x + w - pw - 110, y, 100, 30, "surface.well", 5)
    p.text("Footer / Cancel word", "Cancelar", "control", "text.primary", x + w - pw - 110, y, 100, 30, "center")
    p.rect("Footer / Primary", x + w - pw, y, pw, 30, "accent.brand", 5)
    p.text("Footer / Primary word", primary, "control", "accent.primary_ink", x + w - pw, y, pw, 30, "center")


def record_dialog():
    W, H = 560, 470
    p = Pic("Record", W, H)
    p.rect("Face", 0, 0, W, H, "surface.panel", 10, stroke="lines.control_edge", sw=1)
    x, w = 24, W - 48
    p.text("Title", "Preparar para grabar", "title", "text.primary", x, 18, w, 24, "left")
    p.text("Lead", "Cantus fija el sonido de lo que ya está mezclado para que la tarjeta trabaje menos y puedas bajar el búfer.",
           "label", "text.secondary", x, 44, w, 18, "left")
    y = 74
    y += tiles(p, "Tiles", x, y, w, [("8", "canales", "se renderizan, 31 s cada uno"), ("179", "MB", "en la carpeta del proyecto"),
                                     ("1", "en vivo", "Vocal take: está armada")]) + 18
    y += choice_cards(p, "Master", x, y, w, "Máster", [("En vivo", "La cadena del máster sobre la suma", True, True),
                                                        ("Horneado", "Toda la mezcla en un render", False, False)]) + 8
    y += choice_cards(p, "Mix", x, y, w, "Controles de mezcla", [("En vivo", "Fader, paneo, mute y solo funcionan", True, True),
                                                                 ("Bloqueados", "Hasta que salgas del modo", False, False)]) + 8
    p.text("Details", "›  Detalles: 4 canales quedan bloqueados porque otro horneado (un retorno, un bus) los contiene · un canal que no",
           "label", "text.secondary", x, y + 4, w, 16, "left")
    p.text("Details 2", "   se puede renderizar queda en vivo y se nombra · no acorta la latencia de tu interfaz.", "label", "text.secondary", x, y + 20, w, 16, "left")
    footer(p, x, H - 50, w, None, "Preparar")
    return p


def mastering_dialog():
    W, H = 620, 500
    p = Pic("Mastering", W, H)
    p.rect("Face", 0, 0, W, H, "surface.panel", 10, stroke="lines.control_edge", sw=1)
    x, w = 24, W - 48
    p.text("Title", "Asistente de mastering", "title", "text.primary", x, 18, w, 24, "left")
    p.text("Lead", "Escucha la canción y propone una cadena para el máster que la lleva a la plataforma elegida.", "label",
           "text.secondary", x, 44, w, 18, "left")
    y = 72
    for k, (lab, val) in enumerate((("Plataforma", "Spotify ▾"), ("Estilo", "Pop ▾"), ("Escuchar", "Toda la canción ▾"))):
        cx = x + k * (w / 3)
        p.text(f"Target {k} / Label", lab, "label", "text.secondary", cx, y, 80, 16, "left")
        p.rect(f"Target {k} / Field", cx, y + 18, w / 3 - 10, 24, "surface.well", 4)
        p.text(f"Target {k} / Value", val, "control", "text.primary", cx + 8, y + 18, w / 3 - 26, 24, "left")
    y += 56
    p.text("Hears", "Lo que oye  ·  ahora → propuesto (objetivo)", "section", "text.primary", x, y, w, 20, "left")
    y += 24
    y += tiles(p, "Tiles", x, y, w, [("−23,7 → −14,0", "LUFS", "integrado (−14)"), ("−7,7 → −1,1", "dBTP", "pico real (≤ −1,0)"),
                                     ("0,8 → 0,4", "LU", "rango (4–8)")]) + 16
    p.text("Chain", "Cadena propuesta", "section", "text.primary", x, y, w, 20, "left")
    y += 24
    for k, (nm, line, fam) in enumerate((("Aequalis", "Hacia la curva de Pop: −3 dB en 31–63 Hz, +3 dB en 125 Hz y en 8 kHz…", "tone"),
                                         ("Terminus", "12,6 dB en un limitador de pico real a −1,0 dBTP → −14,0 LUFS", "dynamics"))):
        ry = y + k * 46
        p.rect(f"Unit {k}", x, ry, w, 40, "surface.tile", 6)
        p.rect(f"Unit {k} / Fam", x, ry, 3, 40, "hue." + fam, 1)
        p.text(f"Unit {k} / Name", nm, "control", "text.primary", x + 14, ry + 2, 120, 18, "left")
        p.text(f"Unit {k} / Line", line, "label", "text.secondary", x + 14, ry + 20, w - 30, 16, "left")
    y += 2 * 46 + 6
    p.text("Compare", "Comparar:   Apagado   ·   A · Mezcla   ·   B · Máster", "control", "text.secondary", x, y, w, 22, "left")
    p.text("Details", "›  Detalles: tabla completa (rango, 3 s más fuertes, ancho, mono), curva por octavas", "label", "text.secondary", x, y + 24, w, 16, "left")
    footer(p, x, H - 50, w, "Volver a escuchar", "Aplicar al máster")
    return p


def boardW14():
    notes = [
        "Un patrón para todos los diálogos: título y una frase de lo que pasará; los números que importan como fichas (hoy dentro de frases);",
        "cada opción como una tarjeta con su consecuencia en una línea y la recomendada marcada (hoy botones de radio bajo barras negras);",
        "lo demás plegado en «Detalles»; Esc y la acción secundaria a la izquierda, la principal a la derecha, en el acento.",
        "Se aplica después a Exportar, Grabar, Paquetes, Moduladores, Audio a MIDI, Stems y el resto (mismos componentes).",
    ]
    return [("Title", lambda: title("Title", 1300, "Ventana principal · 11 · Diálogos — A «Primero lo que importa»",
                                    "Dibujado en Preparar para grabar y en el Asistente de mastering."), 20, 12),
            ("Record", record_dialog, 20, 60),
            ("Mastering", mastering_dialog, 610, 60),
            ("Notes", lambda: notes_pic("Notes", 1300, notes), 20, 580)]


BOARDS["W14"] = ("Window · dialogs", 0, 0, 1260, 660, boardW14)
