"""Round 46, `drum-song` (BACKLOG §6n item 55, ADR 0179): the mock-up of the drum grid's
articulations grouped under a folding row per piece, for the owner's word before it is
built — today's grid beside it; unfolded, folded, the everyday mix; and three ways a stroke
reads on a folded row (A a mark, B a shade, C the score's sign).

Usage:
    python tools/drums/mock_grouped_rows.py <out_dir> [night|paper ...]

Writes `<out_dir>/grouped-rows-<theme>-es-125.png`, drawn natively at 125 % (the roll's
real sizes × 1.25), Spanish. The kit is Tympanum's studio kit as `tympanum_studio.rs`
defines it; the colours are the real shots' (`mock_common.py`). Pure Pillow.
"""
import os
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mock_grid as G  # noqa: E402
import mock_grid_panel as P  # noqa: E402
from mock_common import THEMES, px, font  # noqa: E402

LANG = "es"
M, GAP, CAP = 40, 40, 64


def panels():
    unf_all = {p[0] for p in G.KIT}
    tip = "Escribe: Hi-hat · Abierto"
    return [
        [
            dict(title="Hoy — una fila por golpe",
                 sub="16 filas por nota MIDI: la caja repartida en cinco sitios, el hi-hat en tres; "
                     "«Pieza · Golpe» en cada tecla",
                 rows=G.rows_today(LANG), grouped=False),
            dict(title="Agrupado y plegado — A, una marca (mi recomendación)",
                 sub="9 filas, una por pieza; el golpe principal liso, los otros con su marca corta; "
                     "las marcas que usa la fila, en su tecla",
                 rows=G.rows_grouped(LANG, set()), grouped=True, variant="A"),
        ],
        [
            dict(title="Agrupado y desplegado — todo abierto",
                 sub="cada pieza una cabecera que se pliega con su flecha; debajo, sus golpes con su nombre "
                     "solo — todos, también los que aún no suenan",
                 rows=G.rows_grouped(LANG, unf_all), grouped=True, variant="A"),
            dict(title="Lo de cada día — la caja abierta, el resto plegado",
                 sub="dibujar en una fila plegada escribe el golpe principal; el campo «Golpe» "
                     "(el pincel) elige otro: aquí «Abierto» en el hi-hat",
                 rows=G.rows_grouped(LANG, {"snare"}), grouped=True, variant="A",
                 brush="Abierto",
                 hint=dict(pid="hihat", sid="open", step=31, tip=tip)),
        ],
        [
            dict(title="B, un tono — sin letras",
                 sub="el principal macizo; los otros hueco, más claro, rayado o medio lleno; "
                     "tranquilo, pero hay que aprenderse el código",
                 rows=G.rows_grouped(LANG, set()), grouped=True, variant="B"),
            dict(title="C, el signo de la partitura",
                 sub="«o» abierto, aro tachado, nota de adorno del flam, × en círculo del aro "
                     "cruzado; claro para quien lee batería, mudo para los demás",
                 rows=G.rows_grouped(LANG, set()), grouped=True, variant="C"),
        ],
    ]


QUESTIONS = [
    "1. ¿Agrupar por pieza como ajuste, «Por pieza» por defecto y «Una por golpe» (hoy) conservado?",
    "2. ¿Cómo se lee un golpe en la fila plegada: A una marca (recomendada), B un tono, C el signo de partitura?",
    "3. ¿Las piezas empiezan plegadas (recomendado: sí; se recuerda por pista) y desplegar muestra todos sus golpes?",
    "4. ¿El orden de abajo arriba bombo, caja, hi-hat, toms, platillos (recomendado), o el del kit / por nota?",
]


def sheet(theme):
    th = THEMES[theme]
    rows_of = panels()
    pw = G.panel_size(rows_of[0][0]["rows"])[0]
    width = 2 * M + 2 * pw + GAP
    heights = [max(G.panel_size(p["rows"])[1] for p in r) for r in rows_of]
    height = px(78) + sum(px(CAP) + h + px(GAP) for h in heights) + px(30) * len(QUESTIONS) + px(60)
    img = Image.new("RGB", (width, height), th["sheet"])
    d = ImageDraw.Draw(img)
    d.text((M, px(18)), "La batería: los golpes agrupados bajo su pieza — maqueta",
           font=font(22, "SemiBold"), fill=th["text"])
    d.text((M, px(48)), f"Ronda 46 · drum-song · tema {'Noche' if theme == 'night' else 'Papel'} · "
           "125 % · el kit de estudio de Tympanum, un groove de dos compases con su redoble",
           font=font(13), fill=th["dim"])
    y = px(78)
    for r, h in zip(rows_of, heights):
        for i, p in enumerate(r):
            x = M + i * (pw + GAP)
            d.text((x, y + px(8)), p["title"], font=font(15, "SemiBold"), fill=th["text"])
            d.text((x, y + px(30)), p["sub"], font=font(12), fill=th["dim"])
            P.draw_panel(img, x, y + px(CAP), th, LANG, p["rows"], p["grouped"],
                         p.get("variant", "A"), p.get("brush"), p.get("hint"))
        y += px(CAP) + h + px(GAP)
    d.text((M, y), "Las preguntas", font=font(15, "SemiBold"), fill=th["text"])
    y += px(26)
    for q in QUESTIONS:
        d.text((M, y), q, font=font(13), fill=th["text"])
        y += px(30)
    return img


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for theme in sys.argv[2:] or ["night", "paper"]:
        p = os.path.join(out, f"grouped-rows-{theme}-{LANG}-125.png")
        sheet(theme).save(p, optimize=True)
        print(p)


if __name__ == "__main__":
    main()
