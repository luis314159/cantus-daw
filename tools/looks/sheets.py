"""Round 45, `looks` (ADR 0177): the owner's sheets — each look's choices side by side, cut
from the `shoot_looks` pictures (1920 x 1080 at 125 %, `tools/looks/shots.sh`).

Usage:
    python -I tools/looks/sheets.py <shots dir> <out dir>

Writes `<out dir>/<look>.png` for the heads, the icons, the insert knob, the title bar,
Culmen, Nitor, the picker's cards and Settings > Appearance. Pillow only.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "assets", "fonts")
BG = (24, 27, 32)
INK = (225, 230, 236)
DIM = (150, 160, 172)


def font(size, weight="Regular"):
    return ImageFont.truetype(os.path.join(FONTS, f"BarlowSemiCondensed-{weight}.ttf"), size)


def cut(shots, name, box, scale=1.0):
    im = Image.open(os.path.join(shots, name)).convert("RGB").crop(box)
    if scale != 1.0:
        im = im.resize((round(im.width * scale), round(im.height * scale)), Image.LANCZOS)
    return im


def sheet(out, title, subtitle, panels, cols=1):
    margin, gap, label_h = 32, 24, 34
    rows = [panels[i:i + cols] for i in range(0, len(panels), cols)]
    col_w = [max(r[c][1].width for r in rows if c < len(r)) for c in range(cols)]
    row_h = [max(p[1].height for p in r) + label_h for r in rows]
    W = max(900, margin * 2 + sum(col_w) + gap * (cols - 1))
    # The subtitle wrapped to the sheet's width.
    f = font(18)
    probe = ImageDraw.Draw(Image.new("RGB", (1, 1)))
    lines, cur = [], ""
    for word in subtitle.split():
        cand = (cur + " " + word).strip()
        if probe.textlength(cand, font=f) > W - 2 * margin and cur:
            lines.append(cur)
            cur = word
        else:
            cur = cand
    lines.append(cur)
    top = 90 + 24 * (len(lines) - 1)
    H = margin * 2 + top + sum(row_h) + gap * (len(rows) - 1)
    sh = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(sh)
    d.text((margin, margin), title, font=font(30, "SemiBold"), fill=INK)
    for i, line in enumerate(lines):
        d.text((margin, margin + 42 + 24 * i), line, font=f, fill=DIM)
    y = margin + top
    for r, h in zip(rows, row_h):
        x = margin
        for c, (cap, im) in enumerate(r):
            d.text((x, y), cap, font=font(20, "SemiBold"), fill=INK)
            sh.paste(im, (x, y + label_h))
            x += col_w[c] + gap
        y += h + gap
    sh.save(out)
    print(out, sh.size)


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    shots, out = sys.argv[1:3]
    os.makedirs(out, exist_ok=True)
    o = lambda n: os.path.join(out, n)  # noqa: E731
    heads = (0, 110, 1000, 200)
    sheet(o("heads.png"), "Cabeceras de canal (ítem 3)",
          "A · mismo peso (por defecto): un color con la misma luminosidad y fuerza OKLCH, su tono intacto. "
          "B · banda del número, como FL. Clásica: la de hoy.",
          [("A · Mismo peso (por defecto)", cut(shots, "mixer-head_equal-en-125.png", heads)),
           ("B · Banda del número", cut(shots, "mixer-head_band-en-125.png", heads)),
           ("Clásica (hoy)", cut(shots, "mixer-head_classic-en-125.png", heads))])
    sheet(o("strip-icons.png"), "Iconos de canal: el de la pista del arreglo",
          "Cada canal lleva el icono de la primera pista que suena en él: el que elegiste, o el de su tipo, "
          "como lo dibuja el arreglo. Sin pista (un bus, un retorno): ninguno. Varias pistas: el de la primera.",
          [("El icono de la pista (por defecto)", cut(shots, "mixer-icons_track-en-125.png", heads)),
           ("Solo uno elegido (hoy)", cut(shots, "mixer-icons_chosen-en-125.png", heads))])
    insp = (1580, 190, 1912, 280)
    sheet(o("insert-mix.png"), "Perilla de mezcla en cada inserción (ítem 2)",
          "Inspector › Inserciones: Comprimo al 60 % (su arco y su cifra), Aequalis al 100 % (perilla en silencio). ×2",
          [("Visible (por defecto)", cut(shots, "inspector-mix_knob-en-125.png", insp, 2.0)),
           ("Oculta (hoy)", cut(shots, "inspector-mix_hidden-en-125.png", insp, 2.0))])
    bar = (180, 60, 1760, 110)
    sheet(o("title-bar.png"), "Barra de título del dispositivo (ítem 8)",
          "Calma: 10 objetivos en reposo; A/B, deshacer, tamaño, Swap, fijar y maximizar aparecen con el puntero "
          "sobre la barra y están en el menú de tres puntos. Completa: los 18, siempre.",
          [("Calma, en reposo (por defecto)", cut(shots, "dev-comp-title_calm-en-125.png", bar)),
           ("Calma, con el puntero sobre la barra", cut(shots, "dev-comp-hover-title_calm-en-125.png", bar)),
           ("Completa (hoy)", cut(shots, "dev-comp-title_full-en-125.png", bar))])
    cul = (180, 740, 1800, 940)
    sheet(o("culmen.png"), "Culmen: perillas por sección (ítem 5)",
          "Por sección: perillas una talla más (36 pt) en sus columnas de siempre, ABOVE coral, BELOW verde agua, "
          "RESPONSE zafiro; el anillo de LED se enciende solo fuera del valor por defecto.",
          [("Por sección (por defecto)", cut(shots, "dev-culmen-culmen_sections-en-125.png", cul)),
           ("Fila original", cut(shots, "dev-culmen-culmen_original-en-125.png", cul))])
    nit = (560, 240, 1460, 820)
    sheet(o("nitor.png"), "Nitor: la perilla única como protagonista (ítem 6)",
          "Grande: 170 pt, anillo de 32 segmentos de rosa a oro, el valor y su nombre debajo; zonas y palabras intactas.",
          [("Grande (por defecto)", cut(shots, "dev-nitor-nitor_hero-en-125.png", nit, 0.7)),
           ("Dial original", cut(shots, "dev-nitor-nitor_original-en-125.png", nit, 0.7))], cols=2)
    pick = (360, 60, 1440, 880)
    sheet(o("picker-cards.png"), "Tarjetas del selector: la cara de cada unidad (ítem 7)",
          "Añadir un efecto: la cara real de cada unidad (Tonsor incluido), hecha fuera del hilo de la interfaz; "
          "o un dibujo por tipo.",
          [("La cara de la unidad (por defecto)", cut(shots, "picker-fx-cards_faces-en-125.png", pick, 0.7)),
           ("Un dibujo por tipo (hoy)", cut(shots, "picker-fx-cards_drawings-en-125.png", pick, 0.7))], cols=2)
    comp = (180, 560, 1760, 800)
    sheet(o("comprimo.png"), "Comprimo: perillas por sección (respuestas 2, ítem 4)",
          "Por sección (por defecto): las perillas pequeñas una talla más en sus columnas, Dinámica en su ámbar, "
          "Tiempo verde agua, Salida azul; el arco solo fuera del valor por defecto.",
          [("Por sección (por defecto)", cut(shots, "dev-comp-comprimo_sections-en-125.png", comp)),
           ("Perillas originales", cut(shots, "dev-comp-comprimo_original-en-125.png", comp))])
    mbx = (320, 600, 1500, 840)
    sheet(o("multiplex.png"), "Multiplex: perillas por sección (respuestas 2, ítem 5)",
          "Por sección (por defecto): perillas una talla más en sus columnas, las etiquetas libres de los arcos; "
          "ABOVE coral, BELOW verde agua, RESPONSE azul, KEY violeta.",
          [("Por sección (por defecto)", cut(shots, "dev-multiband-multiplex_sections-en-125.png", mbx)),
           ("Fila original", cut(shots, "dev-multiband-multiplex_original-en-125.png", mbx))])
    ton = (340, 110, 1580, 820)
    sheet(o("note-names.png"), "Nombres de las notas (respuestas 2, ítem 1)",
          "C D E… por defecto en los dos idiomas; Do Re Mi… como ajuste, en todas partes (aquí Tonus). "
          "El Do central es C4 / Do4.",
          [("C D E… (por defecto)", cut(shots, "dev-tonus-notes_letters-en-125.png", ton, 0.6)),
           ("Do Re Mi…", cut(shots, "dev-tonus-notes_solfege-en-125.png", ton, 0.6))], cols=2)
    sett = (400, 60, 1520, 800)
    names = sorted(n for n in os.listdir(shots) if n.startswith("settings-appearance-at"))
    names.sort(key=lambda n: int(n.split("-at")[1].split("-")[0]))
    sheet(o("settings-appearance.png"), "Ajustes › Apariencia: qué cambia cada opción, con vista previa",
          "Cada opción de aspecto es una fila de vistas previas del elemento en el tema actual, una por elección, "
          "con una línea de lo que cambia. La página, de arriba abajo.",
          [(f"desplazada {n.split('-at')[1].split('-')[0]} pt", cut(shots, n, sett, 0.8)) for n in names], cols=2)


if __name__ == "__main__":
    main()
