"""Round 50's boards, drawn as vectors at the app's own sizes (Slate Lapis Calm) and rendered
through headless Edge with the app's font.

    python docs/round50/design/boards.py          every board: <name>.svg and <name>.png (x2)
"""
import html
import pathlib
import re
import subprocess
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
FONTS = HERE.parents[2] / "crates" / "cantus-ui" / "assets" / "fonts"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
W = {"Light": 300, "Regular": 400, "Medium": 500, "SemiBold": 600}

BG, PANEL, FIELD, LINE = "#1E2736", "#2E3847", "#181E29", "#33405282"
TXT, SEC, DIM, ACC, GREEN = "#E9EDF3", "#AAB5C5", "#6F7C8F", "#7EA2F6", "#5FCB84"
RED, AMBER, VIO = "#F0605F", "#EDB24A", "#B48DF4"
BODY = {"amber": ("#4D422E", "#EDB24A"), "blue": ("#36465C", "#83B0F0"), "green": ("#3C4A42", "#A3D470"),
        "violet": ("#3C4258", "#B99AF5"), "teal": ("#2F4754", "#4CC5BC"), "pink": ("#433F52", "#EE9AC5")}


def t(x, y, s, size=13, fill=TXT, w=400, a="start"):
    return (f'<text x="{x}" y="{y}" font-size="{size}" fill="{fill}" font-weight="{w}" '
            f'text-anchor="{a}">{html.escape(s)}</text>')


def r(x, y, w, h, fill, rx=3, stroke=None, sw=1):
    s = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}"{s}/>'


def p(d, c=SEC, w=1.4, fill="none"):
    return f'<path d="{d}" stroke="{c}" stroke-width="{w}" fill="{fill}" stroke-linecap="round" stroke-linejoin="round"/>'


def chev(x, y, c=SEC):
    return p(f"M{x-4} {y-2}l4 4l4 -4", c)


def right(x, y, c=SEC):
    return p(f"M{x-2} {y-4}l4 4l-4 4", c)


def note(x, y, c=ACC, k=1.0):
    """A quaver: the mark for 'notes from another track'."""
    return (f'<g transform="translate({x} {y}) scale({k})"><ellipse cx="0" cy="4" rx="2.7" ry="2.1" fill="{c}" '
            f'transform="rotate(-18 0 4)"/><path d="M2.4 3.6V-5.2c1 2 3.4 2 3.6 4.6" stroke="{c}" '
            f'stroke-width="1.3" fill="none" stroke-linecap="round"/></g>')


def ear(x, y, c=SEC):
    """Headphones: monitor."""
    return p(f"M{x-5} {y+3}v-2a5 5 0 0 1 10 0v2", c, 1.5) + r(x - 6.4, y + 1.4, 3, 4.6, c, 1.2) + r(x + 3.4, y + 1.4, 3, 4.6, c, 1.2)


def header(y, n, name, sub, fam, x=0, w=236, extra="", sel=False, feed=None):
    b, c = BODY[fam]
    o = r(x, y, w, 43, b, 0, ACC if sel else None, 1.2) + r(x, y, 3, 43, c, 0)
    o += t(x + 8, y + 18, str(n), 11, SEC) + t(x + 24, y + 18, name, 13, TXT, 500)
    o += t(x + 24, y + 34, sub, 12, SEC)
    if feed:
        x0 = x + 24 + 6.0 * len(sub) + 10
        o += note(x0 + 4, y + 30, ACC, .85) + t(x0 + 13, y + 34, feed, 12, ACC, 500)
    return o + extra


def field(x, y, w, text, lead="", dim="", hot=False):
    o = r(x, y, w, 25, FIELD, 4, ACC if hot else "#2A3445")
    tx = x + 10 + (20 if lead else 0)
    o += lead + t(tx, y + 17, text, 13)
    if dim:
        o += t(tx + 6.3 * len(text) + 8, y + 17, dim, 12, SEC)
    return o


def band(x, y, w, s, v="", shut=False):
    return (p(f"M{x} {y-13}H{x+w}", "#33405A", 1) + (right(x + 4, y) if shut else chev(x + 5, y)) + t(x + 18, y + 4, s, 13, SEC)
            + (t(x + w, y + 4, v, 12, SEC, a="end") if v else ""))


def menu(x, y, w, rows):
    h = 12 + sum(9 if q is None else 25 for q in rows)
    o = r(x + 2, y + 4, w, h, "#0B0F1688", 6) + r(x, y, w, h, "#2A3443", 6, "#42506A")
    yy = y + 6
    for q in rows:
        if q is None:
            o += p(f"M{x+10} {yy+4}H{x+w-10}", "#3E4B60", 1)
            yy += 9
            continue
        label, kind, *more = q
        if kind == "head":
            o += t(x + 12, yy + 17, label, 11.5, SEC)
        else:
            if kind == "hot":
                o += r(x + 4, yy, w - 8, 25, "#3C5286", 4)
            if kind in ("on",) or "on" in more:
                o += p(f"M{x+11} {yy+13}l3 3l6 -7", ACC, 1.7)
            col = more[0] if more and more[0].startswith("#") else None
            tx = x + 28
            if col:
                o += r(tx, yy + 7, 3, 12, col, 1)
                tx += 10
            o += t(tx, yy + 17, label, 13, DIM if kind == "off" else TXT)
            tail = [m for m in more if m.startswith(":")]
            if tail:
                o += t(x + w - (24 if "sub" in more else 12), yy + 17, tail[0][1:], 12, SEC, a="end")
            if "sub" in more:
                o += right(x + w - 13, yy + 13)
        yy += 25
    return o


def cap(x, y, s, big=True):
    return t(x, y, s, 15 if big else 12.5, TXT if big else SEC, 600 if big else 400)


def inspector(x, y, feed, hot=False):
    w = 262
    o = r(x, y, w, 262, BG, 0) + r(x, y, w, 29, PANEL, 0) + r(x, y, 3, 29, BODY["violet"][1], 0)
    o += t(x + 12, y + 19, "Cuerdas", 14, TXT, 500) + t(x + w - 30, y + 19, "Pista", 12, SEC, a="end") + t(x + w - 12, y + 18, "···", 13, TXT, 600, "end")
    a, v = x + 10, x + 106
    o += band(a, y + 48, w - 22, "Instrumento")
    o += field(a, y + 66, w - 22, "Unda", dim="Cuerdas suaves") + right(x + w - 24, y + 78)
    o += t(a, y + 117, "Notas de", 13, SEC)
    o += field(v, y + 100, 144, feed, note(v + 15, y + 112, ACC if feed != "Esta pista" else SEC), hot=hot) + chev(x + w - 24, y + 112)
    if feed != "Esta pista":
        o += t(a, y + 147, "Toma", 13, SEC) + field(v, y + 130, 144, "Tras sus efectos") + chev(x + w - 24, y + 142)
        o += t(a, y + 177, "Transponer", 13, SEC) + field(v, y + 160, 68, "+12 st")
    o += band(a, y + 208, w - 22, "Inserciones", "1", True) + band(a, y + 238, w - 22, "Grabación", "Las notas que recibe", True)
    return o


def b_notes_a():
    o = cap(20, 30, "A · En el inspector, con marca en la cabecera")
    hs = header(0, 5, "Acordes", "Lamina", "green") + header(44, 6, "Cuerdas", "Unda", "violet", sel=True, feed="Acordes") \
        + header(88, 7, "Pad", "Calor", "teal", feed="Cuerdas") + header(132, 8, "Bajo", "Fides", "blue")
    o += f'<g transform="translate(20 50)">{hs}</g>' + inspector(290, 50, "Acordes", True)
    o += menu(574, 100, 232, [("Esta pista", ""), None, ("Las notas de otra pista", "head"),
                              ("Acordes", "hot", "#A3D470", ":Lamina", "on"), ("Bajo", "", "#83B0F0", ":Fides"),
                              ("Bombo", "", "#EDB24A", ":Tympanum"), ("Pad", "off", "#4CC5BC", ":ya toma de Cuerdas")])
    o += t(20, 250, "La nota azul dice de quién toma", 12, SEC) + t(20, 266, "las notas. Clic en ella abre el", 12, SEC) + t(20, 282, "mismo menú.", 12, SEC)
    o += t(574, 296, "Una pista que haría un bucle sale", 12, SEC) + t(574, 312, "apagada y dice por qué.", 12, SEC)
    return 826, 332, o


def b_notes_b():
    o = cap(20, 30, "B · Un selector de entrada en cada cabecera")
    def big(y, n, name, inst, fam, src, hot=False):
        b, c = BODY[fam]
        g = r(0, y, 236, 69, b, 0) + r(0, y, 3, 69, c, 0) + t(8, y + 18, str(n), 11, SEC) + t(24, y + 18, name, 13, TXT, 500) + t(24, y + 34, inst, 12, SEC)
        return g + r(24, y + 42, 200, 20, FIELD, 3, ACC if hot else "#2A3445") + note(35, y + 51, ACC if hot else SEC, .8) + t(46, y + 56, src, 12, ACC if hot else SEC) + chev(212, y + 52)
    g = big(0, 5, "Acordes", "Lamina", "green", "Teclado") + big(70, 6, "Cuerdas", "Unda", "violet", "Acordes", True) \
        + big(140, 7, "Pad", "Calor", "teal", "Acordes", True) + big(210, 8, "Bajo", "Fides", "blue", "Teclado")
    o += f'<g transform="translate(20 50)">{g}</g>'
    for i, s in enumerate(["Se ve siempre, sin abrir nada.", "Cada cabecera mide 69 puntos", "en vez de 43: caben unas cuatro", "pistas donde hoy caben siete.",
                           "Con cabeceras bajas, el selector", "se esconde y queda como en A."]):
        o += t(280, 70 + i * 19, s, 13, SEC)
    return 480, 350, o


def b_layer():
    o = cap(20, 30, "Añadir una capa: un teclado, varios instrumentos")
    o += f'<g transform="translate(20 50)">{header(0, 5, "Acordes", "Lamina", "green", sel=True)}{header(44, 6, "Bajo", "Fides", "blue")}</g>'
    o += menu(120, 86, 230, [("Renombrar", ""), ("Duplicar", "", ":Ctrl+D"), ("Añadir una capa…", "hot"), ("Escribir las notas que recibe", "off"), None, ("Congelar", "")])
    o += p("M372 150h34m-7 -6l7 6l-7 6", ACC, 2)
    o += f'<g transform="translate(430 50)">{header(0, 5, "Acordes", "Lamina", "green")}{header(44, 6, "Acordes · capa", "Unda", "violet", sel=True, feed="Acordes")}{header(88, 7, "Bajo", "Fides", "blue")}</g>'
    for i, s in enumerate(["Se elige el instrumento y la pista nueva", "nace debajo, tomando ya las notas.", "Todo es un solo paso de deshacer."]):
        o += t(430, 208 + i * 17, s, 12.5, SEC)
    return 690, 270, o


def strip(x, name, fam, n, mon, armed=False, menu_open=False, always=False):
    b, c = BODY[fam]
    o = r(x, 50, 95, 330, b, 0) + r(x, 50, 95, 24, c, 0) + t(x + 6, 67, str(n), 11.5, "#141A24", 600) + t(x + 22, 67, name, 13, "#141A24", 600)
    if armed:
        o += f'<circle cx="{x+83}" cy="62" r="4" fill="{RED}" stroke="#141A24" stroke-width="1.4"/>'
    o += t(x + 6, 92, "Aequalis", 12, SEC)
    o += r(x + 6, 112, 83, 46, "#252E3B", 8)
    for cx, rr in ((x + 31, 14), (x + 69, 10)):
        o += f'<circle cx="{cx}" cy="135" r="{rr}" fill="#37404E" stroke="#111722" stroke-width="1.5"/>' + p(f"M{cx} {135-rr+3}v5", SEC, 1.6)
    ms = [x + 20, x + 47, x + 74] if (mon or always) else [x + 33, x + 62]
    o += t(ms[0], 183, "M", 12, TXT, 500, "middle") + t(ms[1], 183, "S", 12, TXT, 500, "middle")
    if mon or always:
        mx = ms[2]
        if mon == "on":
            o += r(mx - 12, 168, 24, 21, "#5FCB84", 4) + ear(mx, 177, "#10202A")
        elif mon == "auto":
            o += ear(mx, 177, GREEN) + t(mx + 9, 189, "A", 8.5, GREEN, 600)
        elif mon == "off":
            o += ear(mx, 177, SEC)
        else:
            o += ear(mx, 177, "#5B6675")
    o += r(x + 27, 205, 3, 150, "#57637A", 1) + r(x + 15, 262, 27, 14, "#2B3442", 3, "#10151F") + r(x + 18, 268, 21, 2, c, 0)
    for k in (64, 69):
        o += r(x + k, 205, 4, 150, "#10151F", 0) + r(x + k, 290 if name != "Bajo" else 255, 4, 65 if name != "Bajo" else 100, GREEN, 0)
    o += t(x + 6, 372, "−5.0", 12, TXT)
    return o


def b_monitor_a():
    o = cap(20, 30, "A · Solo en los canales con entrada de audio")
    o += strip(20, "Bajo", "blue", 6, None) + strip(116, "Voz", "pink", 7, "auto", True) + strip(212, "Guitarra", "amber", 8, "on", True) + strip(308, "Coros", "pink", 9, "off")
    o += menu(424, 172, 250, [("Escucha de Guitarra", "head"), ("No", "", ":nunca te oyes por Cantus"), ("Auto", "", ":armada, salvo al repasar"), ("Sí", "hot", "on", ":siempre te oyes")])
    for i, s in enumerate(["Clic cambia: No, Auto, Sí.", "Clic derecho abre este menú.", "Gris: No. Verde con A: Auto.", "Verde lleno: Sí."]):
        o += t(424, 80 + i * 18, s, 12.5, SEC)
    return 700, 400, o


def b_monitor_b():
    o = cap(20, 30, "B · En todos los canales, apagado donde no hay entrada")
    o += strip(20, "Bajo", "blue", 6, None, always=True) + strip(116, "Voz", "pink", 7, "auto", True) + strip(212, "Guitarra", "amber", 8, "on", True) + strip(308, "Acordes", "teal", 9, None, always=True)
    for i, s in enumerate(["M, S y Escucha quedan alineados", "en toda la mesa, pero hay un botón", "que no hace nada en cada canal", "sin entrada."]):
        o += t(424, 80 + i * 18, s, 12.5, SEC)
    return 700, 400, o


def btn(x, y, w, s, prim=False):
    return r(x, y, w, 28, "#4468C8" if prim else "#3A4656", 4, "#141A24") + t(x + w / 2, y + 19, s, 13, TXT, 500, "middle")


def b_audio():
    o = cap(20, 30, "1 · Mientras Cantus lo intenta")
    o += r(20, 46, 400, 104, "#2A3443", 8, "#42506A") + f'<circle cx="44" cy="72" r="5" fill="{AMBER}"/>'
    o += t(60, 77, "UMC404HD dejó de responder", 14.5, TXT, 600) + t(60, 99, "Probando otra forma de abrirla: búfer de 512 (2 de 4)", 13, SEC)
    o += r(60, 116, 340, 4, FIELD, 2) + r(60, 116, 170, 4, ACC, 2) + t(60, 139, "Tu canción sigue abierta. La toma grabada está guardada.", 12.5, SEC)
    o += cap(20, 186, "2 · Si una forma funciona")
    o += r(20, 202, 400, 62, "#2A3443", 8, "#42506A") + f'<circle cx="44" cy="226" r="5" fill="{GREEN}"/>'
    o += t(60, 231, "UMC404HD volvió, con un búfer de 512", 14.5, TXT, 600) + t(60, 251, "Cantus lo recordará para esta interfaz.", 13, SEC)
    x = 450
    o += cap(x, 30, "3 · Si ninguna funciona")
    o += r(x, 46, 440, 322, "#2A3443", 8, "#42506A") + f'<circle cx="{x+24}" cy="72" r="5" fill="{RED}"/>'
    o += t(x + 40, 77, "Windows tampoco recibe sonido de UMC404HD", 14.5, TXT, 600)
    o += t(x + 40, 99, "El problema está en la conexión o en la interfaz, no en tu canción.", 13, SEC)
    for i, (a, b) in enumerate([("Revisa el cable USB", "Conéctalo firme, directo a la computadora, sin concentrador."),
                                ("Apaga y enciende la interfaz", "Espera diez segundos antes de encenderla."),
                                ("Prueba otro controlador", "ASIO de Behringer, si lo tienes instalado.")]):
        yy = 130 + i * 46
        o += f'<circle cx="{x+50}" cy="{yy+2}" r="10" fill="{FIELD}"/>' + t(x + 50, yy + 6.5, str(i + 1), 12.5, TXT, 600, "middle") + t(x + 70, yy + 3, a, 13.5, TXT, 500) + t(x + 70, yy + 20, b, 12.5, SEC)
    o += btn(x + 40, 278, 120, "Probar de nuevo", True) + btn(x + 168, 278, 130, "Usar los parlantes") + btn(x + 306, 278, 118, "Copiar informe")
    o += t(x + 40, 332, "Cantus la abre sola en cuanto vuelva a responder.", 12.5, SEC) + t(x + 40, 350, "El informe lleva el equipo de audio y sus errores, nada de tu canción.", 12.5, SEC)
    return 910, 390, o


def b_about():
    o = r(20, 20, 520, 150, "#2A3443", 8, "#42506A") + r(44, 38, 472, 22, "#141A24", 2) + t(52, 54, "Gracias a la comunidad", 13, TXT, 500)
    o += t(44, 84, "Lo que pidieron y ya está en Cantus.", 13, SEC)
    o += t(44, 112, "@kurotansan", 13.5, ACC, 500) + t(140, 112, "Las notas de una pista tocan el instrumento de otra", 13, TXT) + t(516, 112, "beta.25", 12, SEC, a="end")
    o += t(44, 148, "¿Falta algo? Cuéntalo en GitHub", 13, ACC) + right(226, 144, ACC)
    return 560, 190, o


BOARDS = {"notes-A": b_notes_a, "notes-B": b_notes_b, "layer": b_layer, "monitor-A": b_monitor_a,
          "monitor-B": b_monitor_b, "audio-stops": b_audio, "about": b_about}


def main():
    css = "".join(f"@font-face{{font-family:Barlow;src:url('{(FONTS / f'BarlowSemiCondensed-{n}.ttf').as_uri()}');font-weight:{w}}}" for n, w in W.items())
    for name, fn in BOARDS.items():
        w, h, body = fn()
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" '
               f'font-family="Barlow, \'Barlow Semi Condensed\', sans-serif"><rect width="{w}" height="{h}" fill="#151B26"/>{body}</svg>\n')
        (HERE / f"{name}.svg").write_text(re.sub(r"(</\w+>|/>)(?=<)", r"\1\n", svg), encoding="utf-8", newline="\n")
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
            page = pathlib.Path(tmp) / "p.html"
            page.write_text(f"<!doctype html><meta charset=utf-8><style>{css}body{{margin:0;overflow:hidden}}svg{{display:block}}</style>{svg}", encoding="utf-8")
            subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files",
                            "--virtual-time-budget=3000", f"--user-data-dir={tmp}\\profile", "--force-device-scale-factor=2",
                            f"--window-size={w},{h}", f"--screenshot={HERE / (name + '.png')}", page.as_uri()],
                           check=True, capture_output=True, timeout=90)
        print(name, w, h)


if __name__ == "__main__":
    main()
