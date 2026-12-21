"""Round 51, the main window, screens 6 and 7: the browser and the top bar.

Browser today: search, eight filter keys, a drum-kit card, a folder tree whose rows are a
glyph, a name, a key badge and a length; under it a hint line. FL shows each sample's
waveform and plays the chosen one in a strip at the foot.
  A «Formas de onda»: every sound row carries its own waveform (from the sample, drawn small),
    key and tempo as quiet tags; the foot is a player: the chosen sound's waveform, play,
    the level and «sigue el tempo».
  B «Lista y reproductor»: rows stay compact (no waveform in the row), the player at the foot
    grows: waveform with its transients, key, tempo, length, and the drag handle.

Top bar today: groups in boxes; the CPU reading is a blank line beside «0 %», RAM beside it,
MIDI and Armed as words, Peak as a thin bar without a scale.
  A «Estado que se lee»: the CPU a small gauge with its number, RAM beside it in one well;
    MIDI and Armed as lamps with their counts; the peak meter with its 0 dB mark and the
    loudest peak in numbers; the view keys with a hairline under the one shown.
  B «Una píldora de estado»: A's readings folded into one pill (CPU · RAM · MIDI · armed ·
    peak) that opens a panel; the transport and clock take the room.
"""
import math
import desk
from desk import BOARDS, notes_pic, title, fill_path
from desk_v2 import tw
from svgkit import Pic
from mixer51 import T, mixc, pos

SOUNDS = [("Bass Stab C", "C", None, 0.7), ("Chord Stab Am", "Am", None, 0.8), ("Clap Wide", None, None, 0.3),
          ("Drum Loop", None, "124 BPM", 1.9), ("Hat Closed", None, None, 0.1), ("Hat Open", None, None, 0.4),
          ("Kick 808 Deep", None, None, 0.9), ("Kick Punch", None, None, 0.4), ("Pad Swell F#m", "F#m", None, 2.6),
          ("Snare Tight", None, None, 0.3)]


def wave(p, pre, x, y, w, h, seed, kind, ink, op=1.0):
    """A small waveform drawn from a seed: one-shots decay, loops repeat, pads swell."""
    n = max(8, int(w / 2))
    pts_top, pts_bot = [], []
    for k in range(n + 1):
        t = k / n
        if kind == "loop":
            env = 0.35 + 0.65 * math.exp(-((t * 8) % 1) * 5)
        elif kind == "pad":
            env = min(1.0, t * 2.2) * (1 - 0.3 * t)
        else:
            env = math.exp(-t * (3 + seed % 5))
        j = 0.6 + 0.4 * abs(math.sin(seed * 12.9898 + k * 78.233))
        a = env * j * (h / 2 - 1)
        pts_top.append((x + t * w, y + h / 2 - a))
        pts_bot.append((x + t * w, y + h / 2 + a))
    pts = pts_top + pts_bot[::-1]
    fill_path(p, pre, lambda X, Y: "M " + " L ".join(f"{X(px):.1f} {Y(py):.1f}" for px, py in pts) + " Z", ink)


def kind_of(name):
    return "loop" if "Loop" in name else ("pad" if "Pad" in name else "shot")


def browser(variant):
    W, H = 300, 1000
    p = Pic("Browser " + variant, W, H)
    p.rect("Ground", 0, 0, W, H, "surface.panel")
    y = 8
    p.text("Title", "Sonidos", "section", "text.primary", 10, y, 120, 22, "left")
    p.text("Add", "+", "control", "text.secondary", W - 52, y, 20, 22, "center")
    p.text("More", "•••", "control", "text.secondary", W - 28, y, 20, 22, "center")
    y += 28
    p.rect("Search", 10, y, W - 20, 26, "surface.well", 5)
    p.text("Search / Hint", "Buscar sonidos, tono, tempo…", "label", "text.placeholder", 18, y, 200, 26, "left")
    y += 34
    chips = ["Todo", "Batería", "Loops", "Melódico", "FX", "Grooves"]
    cx = 10
    for k, c in enumerate(chips):
        cw = tw(c, "control") + 18
        if cx + cw > W - 10:
            cx = 10
            y += 28
        p.rect(f"Chip {k}", cx, y, cw, 22, "toolbar.key_on" if k == 0 else "surface.tile", 11)
        p.text(f"Chip {k} / Word", c, "control", "text.primary" if k == 0 else "text.secondary", cx, y, cw, 22, "center")
        cx += cw + 6
    y += 32
    # the kit card, one line shorter
    p.rect("Card", 10, y, W - 20, 74, "surface.tile", 6)
    p.text("Card / Title", "Empieza con una batería", "control", "text.primary", 20, y + 6, 200, 18, "left")
    p.text("Card / Line", "Cantus Starter Drums · 33 MB · CC0", "label", "text.secondary", 20, y + 24, 240, 16, "left")
    p.rect("Card / Download", 20, y + 44, 92, 22, "accent.brand", 4)
    p.text("Card / Download / Word", "Descargar", "control", "accent.primary_ink", 20, y + 44, 92, 22, "center")
    p.text("Card / More", "Más paquetes…", "control", "text.secondary", 122, y + 44, 110, 22, "left")
    y += 86
    p.text("Folders", "Mis carpetas", "label", "text.secondary", 10, y, 120, 16, "left")
    y += 20
    p.text("Folder / Chevron", "⌄", "label", "text.secondary", 10, y, 12, 20, "center")
    p.text("Folder / Name", "Batería y golpes", "control", "text.primary", 26, y, 200, 20, "left")
    y += 24
    rowh = 30 if variant == "A" else 22
    chosen = 8
    for k, (nm, key, bpm, ln) in enumerate(SOUNDS):
        ry = y + k * rowh
        if k == chosen:
            p.rect(f"Row {k} / Chosen", 6, ry, W - 12, rowh - 2, "accent.selection_tint", 4)
        if variant == "A":
            wave(p, f"Row {k} / Wave", 22, ry + 4, 56, rowh - 10, k * 7 + 3, kind_of(nm), "hue.source" if k == chosen else "text.secondary")
            p.text(f"Row {k} / Name", nm, "control", "text.primary", 86, ry, 130, rowh - 2, "left")
        else:
            p.text(f"Row {k} / Name", nm, "control", "text.primary", 24, ry, 150, rowh - 2, "left")
        tag = key or bpm
        if tag:
            tw_ = tw(tag, "label") + 10
            p.rect(f"Row {k} / Tag", W - 56 - tw_, ry + (rowh - 2) / 2 - 8, tw_, 16, "surface.well", 8)
            p.text(f"Row {k} / Tag word", tag, "label", "text.secondary", W - 56 - tw_, ry + (rowh - 2) / 2 - 8, tw_, 16, "center")
        p.text(f"Row {k} / Length", f"{ln:.1f} s".replace(".", ","), "label", "text.secondary", W - 52, ry, 42, rowh - 2, "right")
    # the player at the foot
    ph = 96 if variant == "A" else 150
    py = H - ph
    p.rect("Player / Ground", 0, py, W, ph, "surface.toolbar")
    p.rect("Player / Line", 0, py, W, 1, "panel.divider")
    p.text("Player / Name", "Pad Swell F#m", "control", "text.primary", 10, py + 6, 160, 18, "left")
    p.text("Player / Info", "Fa♯ menor · 2,6 s · 48 kHz", "label", "text.secondary", 10, py + 22, 200, 16, "left")
    wh = 32 if variant == "A" else 70
    p.rect("Player / Well", 10, py + 42, W - 20, wh, "surface.well", 4)
    wave(p, "Player / Wave", 14, py + 44, W - 28, wh - 4, 59, "pad", "hue.source")
    p.rect("Player / Played", 14 + (W - 28) * 0.36, py + 42, 1.5, wh, "accent.highlight")
    by = py + 42 + wh + 6
    p.disc("Player / Play", 20, by + 9, 8, "accent.brand")
    fill_path(p, "Player / Play glyph", lambda X, Y: f"M {X(17.5)} {Y(by + 5)} L {X(24)} {Y(by + 9)} L {X(17.5)} {Y(by + 13)} Z", "accent.primary_ink")
    p.text("Player / Follow", "Sigue el tempo", "label", "text.secondary", 36, by, 100, 18, "left")
    p.rect("Player / Vol track", W - 110, by + 8, 90, 2, "lines.control_edge", 1)
    p.rect("Player / Vol fill", W - 110, by + 8, 60, 2, "text.secondary", 1)
    p.disc("Player / Vol knob", W - 50, by + 9, 4, "text.primary")
    if variant == "B":
        p.text("Player / Drag", "⠿ Arrastra al rack, a un pad o al arreglo", "label", "text.placeholder", 10, by + 22, 260, 16, "left")
    return p


def boardW6():
    return [("Title", lambda: title("Title", 1000, "Ventana principal · 6 · Navegador",
                                    "A: cada sonido con su forma de onda y un reproductor al pie. B: filas compactas y un reproductor grande al pie."), 20, 12),
            ("A label", lambda: notes_pic("A label", 300, ["A «Formas de onda»"]), 20, 52),
            ("A", lambda: browser("A"), 20, 72),
            ("B label", lambda: notes_pic("B label", 300, ["B «Lista y reproductor»"]), 340, 52),
            ("B", lambda: browser("B"), 340, 72),
            ("Notes", lambda: notes_pic("Notes", 330, NOTES6), 660, 72)]


NOTES6 = [
    "Frente a hoy:",
    "· Filtros como fichas que se acomodan solas",
    "  (hoy dos filas de teclas con huecos).",
    "· La tarjeta de la batería una línea más corta.",
    "· A: cada sonido con su forma de onda pequeña",
    "  (golpe, loop o pad se distinguen sin oír);",
    "  tono y tempo como etiquetas discretas.",
    "· Un reproductor al pie: la forma de onda del",
    "  sonido elegido, reproducir, «sigue el tempo»",
    "  y su volumen. Hoy al pie hay solo una frase.",
    "B: sin forma de onda en la fila (más sonidos a",
    "la vista); el reproductor crece y dice cómo",
    "arrastrarlo.",
]


LEFT_END, RIGHT_START = [0], [0]


def top_bar(variant):
    W, H = 1920, 44
    p = Pic("Top " + variant, W, H)
    p.rect("Ground", 0, 0, W, H, "surface.toolbar")

    def box(name, x, w):
        p.rect(f"{name} / Box", x, 7, w, 30, "surface.well", 5)

    # left: the mark, the song
    p.rect("Mark", 12, 9, 26, 26, "accent.brand", 6)
    p.text("Song", "Neon Tide •", "control", "text.primary", 46, 4, 140, 18, "left")
    p.text("Song / Info", "10 pistas · 64 compases · 2:03", "label", "text.secondary", 46, 22, 200, 16, "left")
    x = 250
    box("Mode", x, 80)
    p.text("Mode / Pat", "Pat", "control", "text.secondary", x, 7, 38, 30, "center")
    p.rect("Mode / Song on", x + 38, 10, 40, 24, "toolbar.key_on", 4)
    p.text("Mode / Song", "Song", "control", "text.primary", x + 38, 7, 40, 30, "center")
    x += 88
    box("Transport", x, 150)
    p.text("Transport / Back", "⏮", "control", "text.secondary", x + 4, 7, 30, 30, "center")
    p.rect("Transport / Play on", x + 38, 10, 34, 24, "meters.low", 4, opacity=0.25)
    fill_path(p, "Transport / Play", lambda X, Y: f"M {X(x + 49)} {Y(15)} L {X(x + 62)} {Y(22)} L {X(x + 49)} {Y(29)} Z", "meters.low")
    p.rect("Transport / Stop", x + 82, 16, 12, 12, "text.secondary", 2)
    p.disc("Transport / Rec", x + 124, 22, 7, "accent.record")
    x += 158
    box("Loop", x, 36)
    p.text("Loop / Glyph", "⟲", "control", "text.primary", x, 7, 36, 30, "center")
    x += 44
    box("Tempo", x, 100)
    p.text("Tempo / Value", "124,000", "hero", "text.readout", x + 8, 7, 80, 30, "left")
    p.text("Tempo / Unit", "BPM", "label", "text.secondary", x + 72, 7, 26, 30, "left")
    x += 108
    box("Sig", x, 40)
    p.text("Sig / Value", "4/4", "control", "text.primary", x, 7, 40, 30, "center")
    x += 48
    box("Clock", x, 196 if variant == "B" else 164)
    p.text("Clock / Label", "COMPÁS · TIEMPO · TIC", "micro", "text.secondary", x + 8, 7, 150, 11, "left")
    p.text("Clock / Value", "23.2.798", "hero", "text.readout", x + 8, 15, 110, 22, "left")
    p.text("Clock / Time", "0:43.47", "control", "text.readout", x + 118, 15, 60, 22, "left")
    x += (196 if variant == "B" else 164) + 8
    box("Snap", x, 80)
    p.text("Snap / Glyph", "U", "control", "accent.highlight", x + 6, 7, 20, 30, "center")
    p.text("Snap / Value", "1/16 ▾", "control", "text.primary", x + 28, 7, 50, 30, "left")
    x += 88
    box("Undo", x, 56)
    p.text("Undo / Glyph", "↶   ↷", "control", "text.secondary", x, 7, 56, 30, "center")
    x += 64
    views = ["Navegador", "Arreglo", "Rack", "Piano roll", "Automatización", "Mezclador", "Inspector"]
    box("Views", x, 7 * 30 + 4)
    glyphs = ["▭", "≡", "⋮⋮", "▥", "∿", "⫼", "▯"]
    for k, g in enumerate(glyphs):
        vx = x + 2 + k * 30
        on = k in (0, 1, 5, 6)
        p.text(f"Views / {views[k]}", g, "control", "text.primary" if on else "text.secondary", vx, 7, 30, 30, "center")
        if on:
            p.rect(f"Views / {views[k]} / Shown", vx + 7, 33, 16, 2, "accent.highlight", 1)
    LEFT_END[0] = x + 7 * 30 + 4
    # right side
    rx = 1920 - 12
    p.text("More", "•••", "control", "text.secondary", rx - 30, 7, 30, 30, "center")
    rx -= 40
    p.text("Settings", "⚙", "control", "text.secondary", rx - 30, 7, 30, 30, "center")
    rx -= 40
    box("Device", rx - 136, 136)
    p.text("Device / Name", "ASIO4ALL v2 ▾", "control", "text.primary", rx - 128, 7, 126, 30, "left")
    rx -= 144
    if variant == "A":
        box("Peak", rx - 160, 160)
        p.text("Peak / Label", "Pico", "label", "text.secondary", rx - 154, 7, 28, 30, "left")
        mx, mw = rx - 124, 84
        for k, lv in enumerate((-4.2, -4.8)):
            p.rect(f"Peak / Well {k}", mx, 15 + k * 7, mw, 5, "meters.well", 1)
            p.rect(f"Peak / Bar {k}", mx, 15 + k * 7, mw * pos(lv), 5, "meters.low", 1)
        p.rect("Peak / Unity", mx + mw * pos(0), 12, 1.5, 20, "text.secondary")
        p.text("Peak / Value", "−3,1", "value", "text.primary", rx - 38, 7, 34, 30, "right")
        rx -= 168
        bw = 264
        box("Load", rx - bw, bw)
        x0 = rx - bw + 8
        p.text("Load / CPU", "CPU", "label", "text.secondary", x0, 7, 26, 30, "left")
        p.rect("Load / Gauge", x0 + 28, 19, 34, 6, "meters.well", 3)
        p.rect("Load / Gauge fill", x0 + 28, 19, 34 * 0.14, 6, "meters.low", 3)
        p.text("Load / CPU value", "14 %", "value", "text.primary", x0 + 66, 7, 34, 30, "left")
        p.text("Load / RAM", "74 MB", "label", "text.secondary", x0 + 100, 7, 38, 30, "left")
        p.rect("Load / Sep", x0 + 142, 13, 1, 18, "panel.divider")
        p.disc("Load / MIDI lamp", x0 + 152, 22, 3.5, "accent.led_on")
        p.text("Load / MIDI", "MIDI", "label", "text.primary", x0 + 159, 7, 30, 30, "left")
        p.disc("Load / Armed lamp", x0 + 196, 22, 3.5, "accent.record")
        p.text("Load / Armed", "1 armada", "label", "text.primary", x0 + 203, 7, 50, 30, "left")
        RIGHT_START[0] = rx - bw
    else:
        box("Health", rx - 250, 250)
        p.disc("Health / Lamp", rx - 238, 22, 4, "meters.low")
        p.text("Health / Words", "CPU 14 % · 74 MB · MIDI · 1 armada", "label", "text.primary", rx - 228, 7, 200, 30, "left")
        p.rect("Health / Peak", rx - 28, 15, 6, 14, "meters.low", 1)
        p.rect("Health / Peak2", rx - 20, 17, 6, 12, "meters.low", 1)
        RIGHT_START[0] = rx - 250
    assert RIGHT_START[0] > LEFT_END[0] + 8, (variant, LEFT_END[0], RIGHT_START[0])
    return p


def boardW7():
    def crop(variant, half):
        return top_bar(variant)
    return [("Title", lambda: title("Title", 1880, "Ventana principal · 7 · Barra superior",
                                    "A: estado que se lee (CPU con su medidor y número, RAM, MIDI y armadas como luces, pico con 0 dB y su número; "
                                    "vistas con una línea bajo las visibles). B: todo el estado en una píldora que abre un panel."), 0, 12),
            ("A label", lambda: notes_pic("A label", 400, ["A «Estado que se lee»"]), 0, 120),
            ("A", lambda: top_bar("A"), 0, 140),
            ("B label", lambda: notes_pic("B label", 400, ["B «Una píldora de estado»"]), 0, 200),
            ("B", lambda: top_bar("B"), 0, 220),
            ("Notes", lambda: notes_pic("Notes", 1880, NOTES7), 0, 280)]


NOTES7 = [
    "Frente a hoy: la lectura de CPU es una línea vacía junto a «0 %» y se ve rota; ahora un medidor pequeño con su número y la RAM al lado.",
    "MIDI y Armadas pasan de palabras a luces con su cuenta (verde: llega MIDI; rojo: pistas armadas). El pico lleva la marca de 0 dB y el número más alto.",
    "Las vistas mantienen sus iconos; las que están visibles llevan una línea del acento debajo (hoy un fondo azul en tres de siete, poco distinguible).",
    "B pliega todo el estado en una píldora: menos piezas en la barra, el reloj puede crecer; el detalle se abre al pulsarla.",
]

BOARDS["W6"] = ("Window · browser A and B", 0, 0, 1000, 1090, boardW6)
BOARDS["W7"] = ("Window · top bar A and B", 0, 0, 1920, 380, boardW7)
