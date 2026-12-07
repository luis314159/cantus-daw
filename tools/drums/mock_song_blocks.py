"""Round 46, `drum-song` (BACKLOG §6n item 51, ADR 0179): the first mock-up of where a drum
part's song blocks live — A, a lane over the drum track under the sections (with a block's
settings open), or B, the track's inspector — and how a clip edited by hand shows, for the
owner's word beside the grouped rows' mock-up.

Usage:
    python tools/drums/mock_song_blocks.py <out_dir> [night|paper ...]

Writes `<out_dir>/song-blocks-<theme>-es-125.png`, drawn natively at 125 %, Spanish.
Pure Pillow; the parts are `mock_arrange.py`'s.
"""
import os
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mock_arrange as A  # noqa: E402
from mock_common import THEMES, px, font, text_w, vtext, chevron  # noqa: E402

M = 40
WIDTH = 2084
OTHER = [("Bajo", "Gravis · Bajo de dedo", (132, 110, 200)), ("Acordes", "Calor · Pad", (64, 170, 170))]


def arrangement(img, x, y, w, th, lanes=True, sel=None):
    d = ImageDraw.Draw(img)
    gx = x + px(A.HEAD_W)
    bw = (x + w - gx) / A.BARS
    A.draw_ruler(d, x, y, w, gx, bw, th)
    y += px(A.RULER_H)
    A.draw_sections(d, x, y, w, gx, bw, th)
    y += px(A.SECT_H)
    th_h = px(A.TRACK_H) + (px(A.LANE_H) if lanes else 0)
    A.head(d, x, y, px(A.HEAD_W), th_h, th, 1, "Batería", "Tympanum · Estudio", th["note"])
    y_clips = y
    # the blocks' lane sits over the track's clips: lane first, clips under it
    if lanes:
        d.text((x + px(28), y + px(A.TRACK_H) - px(2)), "Partes de batería", font=font(11.5, "SemiBold"), fill=th["text"])
        d.text((x + px(28), y + px(A.TRACK_H) + px(14)), "Rock 8 · 6 bloques", font=font(11), fill=th["dim"])
        A.canvas_lane(d, gx, y, x + w, px(A.LANE_H), th, bw, th["head_lane"])
        for (name, s, n), b in zip(A.SECTIONS, A.BLOCKS):
            A.draw_block(d, A.bar_x(gx, bw, s), y, A.bar_x(gx, bw, s + n), b, th, selected=sel == s)
        y_clips = y + px(A.LANE_H)
    A.canvas_lane(d, gx, y_clips, x + w, px(A.TRACK_H), th, bw, th["lane_a"])
    for (name, s, n), b in zip(A.SECTIONS, A.BLOCKS):
        for c in A.lay(s, n, b["fill"], b.get("edited_bar")):
            A.draw_clip(d, A.bar_x(gx, bw, c["start"]), y_clips, A.bar_x(gx, bw, c["start"] + c["len"]),
                        y_clips + px(A.TRACK_H), bw, c, b, th)
    y = y_clips + px(A.TRACK_H)
    for i, (name, sub, col) in enumerate(OTHER):
        A.head(d, x, y, px(A.HEAD_W), px(A.TRACK_H), th, i + 2, name, sub, col)
        A.canvas_lane(d, gx, y, x + w, px(A.TRACK_H), th, bw, th["lane_b"] if i == 0 else th["lane_a"])
        for name2, s, n in A.SECTIONS:
            x0, x1 = A.bar_x(gx, bw, s), A.bar_x(gx, bw, s + n)
            body = tuple(int(c * 0.45 + b * 0.55) for c, b in zip(col, th["lane_a"]))
            d.rounded_rectangle((x0 + 1, y + px(2), x1 - 1, y + px(A.TRACK_H) - px(2)), radius=px(3), fill=body)
            for k in range(int((x1 - x0) / px(9))):
                yy = y + px(20) + (k * 7 % 5) * px(5)
                d.line((x0 + px(4) + k * px(9), yy, x0 + px(9) + k * px(9), yy), fill=col, width=max(2, px(1.6)))
        y += px(A.TRACK_H)
    return y, gx, bw


def field(d, x, y, w, label, value, th, drop=True, lit=False):
    d.text((x, y + px(4)), label, font=font(12), fill=th["dim"])
    fx = x + px(96)
    d.rounded_rectangle((fx, y, x + w, y + px(22)), radius=px(3), fill=th["accent_tint"] if lit else th["btn"])
    vtext(d, fx + px(8), y, px(22), value, font(12), th["text"])
    if drop:
        chevron(d, x + w - px(15), y + px(8), px(7), True, th["dim"])


def segmented(d, x, y, items, on, th):
    for i, it in enumerate(items):
        w = text_w(d, it, font(12)) + px(18)
        d.rounded_rectangle((x, y, x + w, y + px(22)), radius=px(3),
                            fill=th["accent"] if i == on else th["btn"])
        vtext(d, x + px(9), y, px(22), it, font(12, "SemiBold" if i == on else "Regular"),
              th["sheet"] if i == on else th["text"])
        x += w + px(3)


def popover(img, x, y, th):
    d = ImageDraw.Draw(img)
    w, h = px(360), px(262)
    d.rounded_rectangle((x + px(4), y + px(5), x + w + px(4), y + h + px(5)), radius=px(6), fill=th["shadow"])
    d.rounded_rectangle((x, y, x + w, y + h), radius=px(6), fill=th["chrome_hi"], outline=th["accent"])
    d.polygon([(x + px(40), y), (x + px(50), y - px(9)), (x + px(60), y)], fill=th["accent"])
    d.text((x + px(14), y + px(10)), "Estribillo — bloque de batería", font=font(14, "SemiBold"), fill=th["text"])
    d.text((x + px(14), y + px(29)), "8 compases · se repite en el compás 29", font=font(11.5), fill=th["dim"])
    yy = y + px(54)
    field(d, x + px(14), yy, w - px(60), "Groove", "Rock 8 abierto", th)
    d.rounded_rectangle((x + w - px(40), yy, x + w - px(14), yy + px(22)), radius=px(3), fill=th["btn"])
    d.polygon([(x + w - px(31), yy + px(6)), (x + w - px(22), yy + px(11)), (x + w - px(31), yy + px(16))], fill=th["text"])
    yy += px(34)
    d.text((x + px(14), yy + px(4)), "Variar", font=font(12), fill=th["dim"])
    sx0, sx1 = x + px(110), x + w - px(56)
    cy = yy + px(11)
    d.line((sx0, cy, sx1, cy), fill=th["faint"], width=px(3))
    mid = (sx0 + sx1) / 2
    knob = mid + (sx1 - sx0) / 4
    d.line((mid, cy, knob, cy), fill=th["accent"], width=px(3))
    for k in range(5):
        tx = sx0 + (sx1 - sx0) * k / 4
        d.line((tx, cy + px(5), tx, cy + px(8)), fill=th["faint"])
    d.ellipse((knob - px(6), cy - px(6), knob + px(6), cy + px(6)), fill=th["accent"], outline=th["sheet"])
    d.text((x + w - px(46), yy + px(3)), "+1", font=font(13, "SemiBold"), fill=th["text"])
    d.text((sx0, yy + px(18)), "más simple", font=font(10.5), fill=th["dim"])
    d.text((sx1 - text_w(d, "más cargado", font(10.5)), yy + px(18)), "más cargado", font=font(10.5), fill=th["dim"])
    yy += px(42)
    d.text((x + px(14), yy + px(4)), "Relleno cada", font=font(12), fill=th["dim"])
    segmented(d, x + px(110), yy, ["No", "4 compases", "8 compases"], 2, th)
    yy += px(32)
    d.text((x + px(14), yy + px(4)), "Largo", font=font(12), fill=th["dim"])
    segmented(d, x + px(110), yy, ["1 tiempo", "2 tiempos", "1 compás"], 2, th)
    yy += px(34)
    d.rounded_rectangle((x + px(14), yy + px(3), x + px(28), yy + px(17)), radius=px(3), fill=th["accent"])
    d.line([(x + px(17), yy + px(10)), (x + px(20), yy + px(14)), (x + px(26), yy + px(6))], fill=th["sheet"], width=px(2))
    d.text((x + px(36), yy + px(2)), "Crash en el compás después del relleno", font=font(12), fill=th["text"])
    yy += px(28)
    d.text((x + px(14), yy), "Semilla 7 · cambiar el bloque es un paso de deshacer", font=font(11), fill=th["faint"])


def inspector(img, x, y, w, h, th):
    d = ImageDraw.Draw(img)
    d.rectangle((x, y, x + w, y + h), fill=th["chrome"])
    d.text((x + px(12), y + px(10)), "Batería", font=font(15, "SemiBold"), fill=th["text"])
    d.text((x + px(12), y + px(30)), "Tympanum · Estudio", font=font(11.5), fill=th["dim"])
    yy = y + px(58)
    chevron(d, x + px(12), yy + px(4), px(8), True, th["dim"])
    d.text((x + px(26), yy), "Parte de batería", font=font(13, "SemiBold"), fill=th["text"])
    yy += px(26)
    cols = [px(12), px(84), px(196), px(250)]
    for c, t in zip(cols, ["Sección", "Groove", "Variar", "Relleno"]):
        d.text((x + c, yy), t, font=font(11), fill=th["faint"])
    yy += px(18)
    for i, ((name, s, n), b) in enumerate(zip(A.SECTIONS, A.BLOCKS)):
        if i == 2:
            d.rounded_rectangle((x + px(6), yy - px(2), x + w - px(6), yy + px(22)), radius=px(3), fill=th["accent_tint"])
        vals = [name, b["groove"], A.vary_word(b["vary"]).split()[1], f"cada {b['fill']}" if b["fill"] else "no"]
        for c, t in zip(cols, vals):
            d.text((x + c, yy + px(2)), t, font=font(12), fill=th["text"])
        if b.get("edited_bar") is not None:
            r = px(3)
            d.ellipse((x + w - px(18) - r, yy + px(10) - r, x + w - px(18) + r, yy + px(10) + r), fill=th["edited"])
        yy += px(26)
    yy += px(8)
    d.text((x + px(12), yy), "Estribillo: crash tras el relleno · largo 1 compás", font=font(11.5), fill=th["dim"])
    yy += px(26)
    d.rounded_rectangle((x + px(12), yy, x + px(170), yy + px(24)), radius=px(3), fill=th["btn"])
    vtext(d, x + px(22), yy, px(24), "Rehacer desde las secciones", font(12), th["text"])


def menu(img, x, y, title, items, th, w=300):
    d = ImageDraw.Draw(img)
    h = px(30) + px(26) * len(items)
    d.rounded_rectangle((x + px(3), y + px(4), x + px(w) + px(3), y + h + px(4)), radius=px(5), fill=th["shadow"])
    d.rounded_rectangle((x, y, x + px(w), y + h), radius=px(5), fill=th["chrome_hi"], outline=th["bar"])
    d.text((x + px(12), y + px(7)), title, font=font(11.5), fill=th["dim"])
    yy = y + px(28)
    for label, new in items:
        if label == "-":
            d.line((x + px(8), yy + px(12), x + px(w) - px(8), yy + px(12)), fill=th["bar"])
        else:
            if new:
                d.rounded_rectangle((x + px(4), yy, x + px(w) - px(4), yy + px(24)), radius=px(3), fill=th["accent_tint"])
            vtext(d, x + px(14), yy, px(24), label, font(12.5, "SemiBold" if new else "Regular"), th["text"])
            if new:
                tw = text_w(d, "nuevo", font(10.5))
                d.text((x + px(w) - px(14) - tw, yy + px(6)), "nuevo", font=font(10.5), fill=th["accent"])
        yy += px(26)
    return h


QUESTIONS = [
    "5. ¿Dónde viven los bloques: A un carril sobre la pista de batería, bajo las secciones (recomendado), o B el inspector de la pista?",
    "6. Un clip editado a mano: ¿se conserva y se marca «a mano» al rehacer, con «Volver al bloque» en su menú (recomendado), o se pregunta cada vez?",
    "7. Secciones del mismo nombre (dos «Estribillo»): ¿comparten un bloque — se cambia una vez, cambian todas (recomendado) — o cada una el suyo?",
]


def sheet(theme):
    th = THEMES[theme]
    img = Image.new("RGB", (WIDTH, px(1500)), th["sheet"])
    d = ImageDraw.Draw(img)
    w = WIDTH - 2 * M
    d.text((M, px(18)), "La batería por secciones: los bloques de la canción — primera maqueta",
           font=font(22, "SemiBold"), fill=th["text"])
    d.text((M, px(48)), f"Ronda 46 · drum-song · tema {'Noche' if theme == 'night' else 'Papel'} · 125 % · "
           "cada bloque un groove puesto como clips enlazados sobre su sección, con Variar y Relleno cada 4/8",
           font=font(13), fill=th["dim"])
    y = px(84)
    d.text((M, y), "A. Un carril sobre la pista de batería, bajo las secciones (mi recomendación)",
           font=font(15, "SemiBold"), fill=th["text"])
    d.text((M, y + px(21)), "el bloque se ve donde se ven las secciones; clic en un bloque abre sus ajustes; "
           "los rellenos caen al final de cada frase; el punto ámbar avisa de un clip editado a mano",
           font=font(12), fill=th["dim"])
    y += px(46)
    end, gx, bw = arrangement(img, M, y, w, th, lanes=True, sel=12)
    lane_y = y + px(A.RULER_H + A.SECT_H)
    pop_y = lane_y + px(A.LANE_H) + px(10)
    popover(img, int(A.bar_x(gx, bw, 12)) + px(6), pop_y, th)
    y = max(end, pop_y + px(262)) + px(40)
    d.text((M, y), "B. En el inspector de la pista", font=font(15, "SemiBold"), fill=th["text"])
    d.text((M, y + px(21)), "la tabla de secciones al lado; el lienzo no cambia, pero el bloque queda lejos "
           "de lo que suena", font=font(12), fill=th["dim"])
    y += px(46)
    iw = px(330)
    end, _, _ = arrangement(img, M, y, w - iw - px(12), th, lanes=False)
    end = max(end, y + px(330))
    inspector(img, M + w - iw, y, iw, end - y, th)
    y = end + px(40)
    d.text((M, y), "Cómo se empieza y un clip editado a mano", font=font(15, "SemiBold"), fill=th["text"])
    d.text((M, y + px(21)), "el menú de la pista crea la parte desde las secciones; el menú de un clip "
           "«a mano» lo devuelve a su bloque o lo saca de él", font=font(12), fill=th["dim"])
    y += px(50)
    h1 = menu(img, M, y, "Pista · Batería", [("Parte de batería desde las secciones…", True),
                                              ("Quitar la parte de batería", False), ("-", False),
                                              ("Renombrar", False), ("Color", False)], th)
    h2 = menu(img, M + px(340), y, "Clip · a mano (Estribillo, compás 31)",
              [("Volver al groove del bloque", True), ("Sacar del bloque", True), ("-", False),
               ("Hacer único", False), ("Seleccionar enlazados", False)], th, w=320)
    tip_x = M + px(700)
    d.rounded_rectangle((tip_x, y, tip_x + px(560), y + px(64)), radius=px(5), fill=th["chrome_hi"], outline=th["edited"])
    d.text((tip_x + px(12), y + px(9)), "Editado a mano", font=font(13, "SemiBold"), fill=th["edited"])
    d.text((tip_x + px(12), y + px(30)), "Al rehacer el bloque este clip se conserva tal cual. Clic derecho › "
           "«Volver al groove del bloque»", font=font(12), fill=th["text"])
    y += max(h1, h2) + px(36)
    d.text((M, y), "Las preguntas", font=font(15, "SemiBold"), fill=th["text"])
    y += px(26)
    for q in QUESTIONS:
        d.text((M, y), q, font=font(13), fill=th["text"])
        y += px(28)
    return img.crop((0, 0, WIDTH, y + px(24)))


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for theme in sys.argv[2:] or ["night", "paper"]:
        p = os.path.join(out, f"song-blocks-{theme}-es-125.png")
        sheet(theme).save(p, optimize=True)
        print(p)


if __name__ == "__main__":
    main()
