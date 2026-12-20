"""The owner's questions page for round 51's faces (in Spanish, as he likes them):
docs/round51/faces/preguntas.html — pictures, today / what would be built / my pick, radios,
a note box per question and a button that copies every answer as text.
"""
import html

from audit import MOCKED, scored
import shutil

from common import OUT, today

FACES = [
    dict(
        unit="vibrans", name="Vibrans (vibrato)",
        hoy="Dos senos sobre un LCD verde salvia pálido y una rampa aparte; cinco perillas pequeñas en tarjetas "
            "casi vacías. Comparte silueta con Tremor, Flexus, Phasis, Anulus y Translatio («dos ciclos de LFO» + "
            "fila de tarjetas). No se ve qué hace un vibrato: la nota que oscila alrededor de su tono.",
        piel="Se conserva: vidrio índigo, LCD, perillas de anillo (FabFilter), acento violeta; canal derecho coral.",
        opts=[
            ("A", "«Cinta de tono»", "Una sola pantalla: una nota sostenida en el tiempo, con la oscilación, cómo "
             "crece (Rise) y su profundidad dibujadas juntas, con cotas (±35 ct, 182 ms · 5.50 Hz, Rise 400 ms) y un "
             "punto arrastrable para Rise/Depth. Debajo, Depth y Rate como dos anillos grandes; el LCD pasa a "
             "retroiluminado (fondo índigo, trazo claro)."),
            ("B", "«Afinador»", "En el centro, la aguja de un afinador que oscila ±profundidad alrededor de la nota "
             "(A4), con la cinta pequeña debajo; Depth y Rate como anillos muy grandes a los lados; una tira abajo "
             "con Rise, forma, estéreo, Mix y Output."),
        ],
        rec="A", why="Explica el vibrato en una imagen (oscilación + subida + profundidad) y une las dos pantallas de "
                     "hoy; B es más vistosa pero la aguja cuenta menos que la cinta.",
    ),
    dict(
        unit="tremor", name="Tremor (trémolo)",
        hoy="Papel cuadriculado con manchas de textura que ensucian la curva; modo en tres botones con una frase "
            "suelta; perillas pequeñas (Ø ~28). Nada recuerda al amplificador vintage que su piel (vinilo verde) "
            "sugiere.",
        piel="Se conserva: vinilo de amplificador verde, gráfica en papel, diales graduados, palancas basculantes, "
             "placa grabada; acento verde.",
        opts=[
            ("A", "«Amplificador»", "La gráfica (papel limpio, sin manchas) dentro de una ventana cromada; debajo "
             "una placa negra grabada con cuatro diales grandes (Speed, Intensity, Edge, Stereo), el modo en un "
             "selector giratorio de tres posiciones, una joya piloto que late al ritmo, Free/Sync en un basculante y "
             "las seis formas como botones; atrás una fila con Swing, Start, Crossover y Output."),
            ("B", "«Carta limpia»", "El orden de hoy, bien hecho: modo arriba con iconos, gráfica limpia y más "
             "alta, Intensity como dial grande, las formas dibujadas grandes, perillas Ø 44."),
        ],
        rec="A", why="Le da silueta propia (un frontal de amplificador) y calma; B arregla los defectos sin "
                     "cambiar la idea.",
    ),
    dict(
        unit="fluctus", name="Fluctus (moldeador de volumen)",
        hoy="Una curva rosa ocupa dos tercios de la ventana sin mostrar el sonido que moldea; controles en una "
            "tira estrecha; textura de tejido.",
        piel="Se conserva: tejido de carbono, pantalla de vidrio, anillos, acento rosa.",
        opts=[
            ("A", "«Editor con audio»", "La curva sigue siendo la protagonista, ahora sobre el sonido (antes: "
             "contorno gris; después: relleno rosa), en una rejilla de tiempo musical (0, 1/8, 1/4…). A la "
             "izquierda una biblioteca de formas (Pump, Swell, Gate, Stutter, Fade, Wave — NUEVO: serían "
             "preajustes de la curva). El punto elegido muestra su ficha (valor, posición, tipo de tramo, "
             "tensión). Abajo: Depth grande, Smooth, Length como selector de valores de nota, Offset, Output."),
            ("B", "«Un botón»", "Para el trabajo rápido (como Kickstart): un Depth enorme a la izquierda, la curva "
             "más pequeña y las formas como botones grandes con dibujo; el editor completo a un clic (Edit "
             "points)."),
        ],
        rec="A", why="Es la forma profesional (LFO Tool / ShaperBox): se ve el efecto sobre el audio. B puede ser "
                     "una vista extra, no la principal.",
    ),
    dict(
        unit="impetus", name="Impetus (moldeador de transitorios)",
        hoy="La pantalla grande es una masa gris de dientes de sierra que no se lee; rosa y lima chillones; "
            "Attack y Sustain —lo único que importa— no mandan.",
        piel="Se conserva: vinilo oliva, pantalla de vidrio, perillas «cabeza de pollo» sobre escala impresa, "
             "botones de lámpara; acento lima, sustain violeta.",
        opts=[
            ("A", "«Dos perillas»", "Attack y Sustain como dos cabezas de pollo grandes a los lados, con escala "
             "impresa en sus unidades (−100…+100 %) y el valor grande; arriba un golpe bajo vidrio (entrada gris, "
             "salida lima, lo levantado en lima y lo bajado en violeta) y la ganancia de los dos últimos compases; "
             "en el centro, lo demás pequeño (Speed, Length, Output, banda, Crossover, Detect from)."),
            ("B", "«Golpe»", "El golpe es el control: se arrastra el pico para Attack y la cola para Sustain, con "
             "sus fichas; debajo, una fila de perillas medianas."),
        ],
        rec="A", why="Como el SPL Transient Designer: dos gestos, legible de lejos. Los tiradores de B se pueden "
                     "añadir también a la pantalla de A.",
    ),
    dict(
        unit="tonsor", name="Tonsor (recortador)",
        hoy="Una curva de transferencia grande y casi vacía y barras rojas; no se ve lo que el recortador le hace "
            "a la onda. (Empata en 5.2 con otras ocho; la elegí porque su pantalla no cuenta su trabajo.)",
        piel="Se conserva: fibra de carbono, osciloscopio, faldas negras con tapa plateada, palancas «bat», "
             "leyendas serigrafiadas; acento naranja.",
        opts=[
            ("A", "«Navaja»", "La onda es la imagen: lo que entra (fantasma), lo que sale (naranja) y en rojo las "
             "puntas que cortó, bajo un techo que se arrastra (Ceiling −0.5 dBTP); la curva queda como recuadro; "
             "medidores IN/OUT/CUT y cifras (cut now, clipped, overs, guard). Controles en tres cajas serigrafiadas: "
             "Input (Drive, Gain match), Shape (Curve en palanca de 3 posiciones, Knee, Oversampling), Output "
             "(Ceiling, True peak, Output)."),
            ("B", "«Curva y medidor»", "Las dos pantallas de hoy, que ahora hablan: dónde vive la señal sobre la "
             "curva (histograma), la zona que se recorta sombreada, medidores de verdad y la historia del corte; "
             "perillas más grandes."),
        ],
        rec="A", why="Se ve el recorte en la onda, como en los mejores (Pro-L, KClip); B es la opción "
                     "conservadora.",
    ),
]


PULIDO = {
    "vibrans": "La mitad de abajo ya no es una fila de tarjetas: el mismo cristal índigo sigue bajo la cinta como "
               "un panel más oscuro, y cada control se sienta debajo de lo que dibuja — Subida bajo el corchete de "
               "subida, Rate bajo un ciclo, Depth bajo la flecha de profundidad (una muesca en el borde lo marca). "
               "Rate y Depth son diales grandes con escala numerada (0.1 / 0.5 / 5 / 20 Hz; 0 / 25 / 75 / 100 ct) "
               "y un glifo que repite la marca de la cinta. Clock, Shape y Stereo a la izquierda («Motion»), Mix y "
               "Output a la derecha; nombres grabados con filetes, sin cajas.",
    "tremor": "Sin cambios de diseño en Slate (era la más fuerte). Nueva: su versión Paper — tapizado leonado, placa "
              "champán cepillada con grabado oscuro, diales negros, bisel cromado con borde oscuro, papel más "
              "blanco — y su versión Night.",
    "fluctus": "Biblioteca de formas de verdad: pestañas Fábrica | Mías, grupos (Pump, Gate, Motion), fichas que son "
               "pequeñas pantallas (rejilla, relleno en degradado bajo la curva, nombre, la elegida con aro y brillo) "
               "y «Save shape» al pie. El punto elegido se edita en una franja encima del cristal (punto, nivel, "
               "posición, tipo de tramo, tensión), así nada tapa la curva. El tempo pasa a Cycle: «At 120 BPM — "
               "500 ms».",
    "impetus": "El centro son dos tarjetas con nombre: Timing (Speed, Length) y Band (Full / Highs / Lows, Detect "
               "from, Crossover). Output sube arriba a la derecha, junto a su medidor de entrada y salida: ya no "
               "queda el «OUT» suelto.",
    "tonsor": "La curva sale del osciloscopio a su propia caja al lado (con las cifras debajo), así la onda tiene "
              "todo el alto. La entrada se ve como un cuerpo gris tenue detrás de la salida naranja (y su muestra en "
              "la leyenda se ve); la rejilla cae en las marcas de dB; el rojo de «lo que cortó» un poco más fuerte.",
}


def esc(s):
    return html.escape(s, quote=True)


def main():
    for f in FACES:
        shutil.copyfile(today(f["unit"]), OUT / f"hoy-{f['unit']}.png")
    rows = scored()
    out = []
    w = out.append
    w("<!doctype html><html lang=es><meta charset=utf-8><title>Ronda 51 — caras de los plug-ins: preguntas</title>")
    w("""<style>
body{font:15px/1.5 'IBM Plex Sans',Segoe UI,sans-serif;margin:0;background:#eef0f3;color:#1d2229}
main{max-width:1500px;margin:0 auto;padding:24px 32px 80px}
h1{font-size:28px;margin:0 0 6px} h2{font-size:22px;margin:40px 0 8px;border-top:2px solid #c9ced6;padding-top:20px}
.lead{color:#465061;max-width:1000px}
.nota{background:#e3f3ea;border:1px solid #2f9a5c;border-radius:6px;padding:10px 14px;max-width:1000px}
img{max-width:100%;border:1px solid #b9c0ca;border-radius:4px;cursor:zoom-in;background:#fff}
.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;align-items:start}
.grid figure{margin:0}.grid figcaption{font-weight:600;margin:4px 0}
.row{display:grid;grid-template-columns:170px 1fr;gap:10px;margin:6px 0}
.row b{color:#465061}.rec{color:#1b7a46;font-weight:600}
.opt{background:#fff;border:1px solid #d5dae1;border-radius:6px;padding:8px 12px;margin:6px 0}
.opt.r{border-color:#2f9a5c;box-shadow:0 0 0 2px #cfe9da}
label{cursor:pointer}textarea{width:100%;min-height:54px;font:inherit;padding:6px;border-radius:4px;border:1px solid #b9c0ca}
table{border-collapse:collapse;background:#fff;font-size:13.5px}td,th{border:1px solid #d5dae1;padding:3px 8px;text-align:left}
tr.m td{background:#fde8e8}tr.n td{background:#fff4dc}
button{font:600 16px inherit;padding:10px 18px;border-radius:6px;border:0;background:#1b7a46;color:#fff;cursor:pointer}
#out{width:100%;min-height:160px;margin-top:10px}
.zoom{position:fixed;inset:0;background:rgba(0,0,0,.85);display:none;align-items:center;justify-content:center;z-index:9;overflow:auto}
.zoom img{max-width:none;max-height:none;cursor:zoom-out;border:0}
</style><main>""")
    w("<h1>Ronda 51 — las caras de los plug-ins</h1>")
    w("<p class=nota><b>Aprobadas las cinco A el 19/12; pasada de pulido.</b> Antes del código pulí las cinco "
      "como pidió la revisión y dibujé cada una en <b>Paper</b> (claro) y <b>Night</b>. Abajo, por unidad: la "
      "aprobada, la pulida y sus dos temas. Contraste medido en los tres temas: todo texto ≥ 4.5:1 y todo lo "
      "demás ≥ 3:1 (312 pares; tabla en <a href='contrast.md'>contrast.md</a>); revisadas también a 200 %.</p>")
    w("<h2>0. La pasada de pulido</h2>")
    for f in FACES:
        u = f["unit"]
        w(f"<h3>{esc(f['name'])}</h3>")
        w("<div class=grid>")
        for cap, src in (("A aprobada (19/12)", f"{u}-A-aprobada.png"), ("A pulida — Slate", f"{u}-A.png"),
                         ("A pulida — Paper", f"{u}-A-paper.png")):
            w(f"<figure><figcaption>{esc(cap)}</figcaption><img src='{src}'></figure>")
        w("</div><div class=grid>")
        w(f"<figure><figcaption>A pulida — Night</figcaption><img src='{u}-A-night.png'></figure>")
        w(f"<figure><figcaption>Hoy (para comparar)</figcaption><img src='hoy-{u}.png'></figure>")
        w("</div>")
        w(f"<p><a href='{u}-pulido.jpg'>Hoja: hoy | aprobada | pulida, y Paper y Night</a> · "
          f"<a href='{u}-pulido-200.jpg'>Detalles al 200 %</a></p>")
        w(f"<div class=row><b>Qué cambió</b><span>{esc(PULIDO[u])}</span></div>")
        q = f"pulido-{u}"
        w("<div class=row><b>¿Vale?</b><div>"
          f"<div class='opt r'><label><input type=radio name='{q}' value='La pulida'> <b>La pulida</b>, en sus tres "
          "temas (recomendada)</label></div>"
          f"<div class=opt><label><input type=radio name='{q}' value='La aprobada sin pulir'> <b>La aprobada sin "
          "pulir</b></label></div>"
          f"<div class=opt><label><input type=radio name='{q}' value='Cambios (ver nota)'> <b>Cambios</b> — dímelos "
          "en la nota</label></div></div></div>")
        w(f"<div class=row><b>Nota</b><textarea data-q='{q}' placeholder='Lo que quieras cambiar…'></textarea></div>")
    w("<h3>La biblioteca de formas de Fluctus (función nueva)</h3>")
    w("<p class=lead>Una forma es solo la curva (puntos, tipo de tramo, tensión), no Depth ni Length. Vienen 12 de "
      "fábrica en tres grupos — <b>Pump</b>: Pump 1/4, Pump soft, Pump hard; <b>Gate</b>: Gate 1/8, Gate 1/16, "
      "Trance gate; <b>Motion</b>: Swell, Fade out, Stutter, Wave, Ramp up, Bounce — dentro de la app. Elegir una "
      "reemplaza la curva y se deshace con Ctrl+Z. El proyecto guarda la curva misma, así se abre igual en otra "
      "máquina.</p>")
    w("<div class=row><b>Formas propias</b><div>"
      "<div class='opt r'><label><input type=radio name=formas value='Sí: Save shape, en Mías'> <b>Sí</b>: «Save "
      "shape» guarda la curva con nombre en <i>Mías</i> (un archivo pequeño en la carpeta de datos, "
      "presets/fluctus/shapes), se renombran y borran desde la ficha y salen en el buscador de preajustes "
      "(recomendado)</label></div>"
      "<div class=opt><label><input type=radio name=formas value='Solo las de fábrica'> <b>Solo las de "
      "fábrica</b></label></div></div></div>")
    w("<div class=row><b>Nota</b><textarea data-q='formas'></textarea></div>")
    w("<h2 style='margin-top:56px'>Primera pasada (ya respondida: las cinco A)</h2>")
    w("<p class=lead>Lo que sigue es la auditoría y las direcciones que viste el 19/12; queda como registro.</p>")
    w("<p class=lead>Como pediste: primero el diseño, después el código. Revisé las 54 caras que existen hoy "
      "(efectos e instrumentos), las puntué y dibujé 2 direcciones para las 5 peores, cada una <b>con la "
      "personalidad de su unidad</b> (su piel, sus colores, sus perillas). Todas las maquetas mantienen el marco "
      "real (cabecera y pie) y solo cambian el cuerpo; todo se puede dibujar con el kit vectorial de la app (sin "
      "bitmaps). Haz clic en una imagen para verla a tamaño real. <b>Lo que no marques = hago lo que recomiendo.</b> "
      "Como siempre, la cara de hoy queda como opción <i>Clásica</i> en el menú ⋯ de cada unidad.</p>")
    w("<h2>1. La auditoría</h2>")
    w('<p><img src="00-auditoria.jpg" alt="auditoría"></p>')
    w("<p class=lead>Nota /10 = composición + personalidad + controles + pantalla + legibilidad (1–5 cada una), "
      "sobre la captura al 100 % en Slate Lapis, comparada con FabFilter, Soundtoys, FL y Arturia. Rojo = maqueta "
      "en esta ronda; ámbar = siguiente lote.</p>")
    w("<table><tr><th>#</th><th>Unidad</th><th>Nota</th><th>C</th><th>P</th><th>K</th><th>D</th><th>L</th>"
      "<th>Lo que falla</th></tr>")
    for i, r in enumerate(rows):
        cls = "m" if r["unit"] in MOCKED else ("n" if i < 16 else "")
        w(f"<tr class='{cls}'><td>{i + 1}</td><td>{r['unit'].capitalize()}</td><td><b>{r['score']:.1f}</b></td>"
          f"<td>{r['c']}</td><td>{r['p']}</td><td>{r['k']}</td><td>{r['d']}</td><td>{r['l']}</td>"
          f"<td>{esc(r['es'])}</td></tr>")
    w("</table>")
    w("<h3>Lo que se repite (hallazgos comunes)</h3><ul>"
      "<li><b>Una sola silueta para unas 20 unidades</b>: las de la ronda 32 son «pantalla arriba + fila de tarjetas "
      "con perillas pequeñas». Seis de modulación además repiten «dos ciclos de LFO». Es lo que más las hace "
      "parecer planas.</li>"
      "<li><b>Perillas pequeñas</b> (Ø ~28 px) en tarjetas con mucho aire: la investigación pide ≥ 36 y una o dos "
      "protagonistas.</li>"
      "<li><b>El contraste no es el problema</b>: etiquetas medidas a 5.4–6.8:1 y valores a ~9.5:1 hoy; en las "
      "maquetas, etiquetas 8.8–12.7:1, textos tenues ≥ 5.3:1, trazos ≥ 3:1.</li>"
      "<li><b>Por verificar en la app</b>: en las capturas al 100 % de las caras de 1000 px de ancho, el borde "
      "derecho y el pie salen cortados ~8 px (al 200 % no). Puede ser solo de la captura.</li></ul>")
    n = 2
    for f in FACES:
        u = f["unit"]
        w(f"<h2>{n}. {esc(f['name'])}</h2>")
        w('<div class=grid>')
        w(f'<figure><figcaption>Hoy</figcaption><img src="hoy-{u}.png"></figure>')
        for k, title, _ in f["opts"]:
            cap = f"{k} {title}" + (" — recomendada" if k == f["rec"] else "")
            w(f'<figure><figcaption>{esc(cap)}</figcaption><img src="{u}-{k}.png"></figure>')
        w("</div>")
        w(f'<p><a href="{u}-sheet.jpg">Hoja comparativa</a> · <a href="{u}-details.jpg">Detalles ampliados</a></p>')
        w(f"<div class=row><b>Hoy</b><span>{esc(f['hoy'])}</span></div>")
        w(f"<div class=row><b>Su personalidad</b><span>{esc(f['piel'])}</span></div>")
        w("<div class=row><b>Las direcciones</b><div>")
        for k, title, what in f["opts"]:
            r = " r" if k == "A" else ""
            w(f"<div class='opt{r}'><b>{k} {esc(title)}</b>{' — elegida el 19/12' if r else ''}<br>{esc(what)}</div>")
        w("</div></div>")
        n += 1
    w(f"<h2>{n}. Lo que sigue</h2>")
    w("<div class=row><b>Por defecto</b><div>"
      "<div class='opt r'><label><input type=radio name=defecto value='La nueva cara por defecto, la de hoy como Clásica'> "
      "<b>La nueva cara por defecto</b>, la de hoy como «Clásica» en el menú ⋯ (como Concentus, Fragor y Tympanum)"
      " (recomendada)</label></div>"
      "<div class=opt><label><input type=radio name=defecto value='La de hoy por defecto, la nueva como opción'> "
      "<b>La de hoy por defecto</b>, la nueva como opción</label></div></div></div>")
    w("<div class=row><b>Siguiente lote</b><div>"
      "<div class='opt r'><label><input type=radio name=lote value='Familia de modulación entera (Anulus, Translatio, Phasis, Flexus) + Aula, Delay, Speculum'> "
      "<b>Terminar la familia de modulación</b> (Anulus, Translatio, Phasis, Flexus) para que ninguna comparta "
      "silueta, más Aula, Delay y Speculum (recomendado)</label></div>"
      "<div class=opt><label><input type=radio name=lote value='Los 11 ámbar en orden de nota'> "
      "<b>Los 11 ámbar</b> en orden de nota</label></div>"
      "<div class=opt><label><input type=radio name=lote value='Pasar ya al mezclador / arreglo / navegador / barra'> "
      "<b>Pasar ya</b> al mezclador, el arreglo, el navegador y la barra superior</label></div></div></div>")
    w("<div class=row><b>Nota general</b><textarea data-q='general'></textarea></div>")
    w("<h2>Copiar respuestas</h2><button onclick='copiar()'>Copiar respuestas</button>"
      "<textarea id=out readonly></textarea>")
    w("""<div class=zoom id=z onclick="this.style.display='none'"><img id=zi></div>
<script>
document.querySelectorAll('main img').forEach(i=>i.onclick=()=>{zi.src=i.src;z.style.display='flex'});
function copiar(){
 const names=[...new Set([...document.querySelectorAll('input[type=radio]')].map(r=>r.name))];
 let t='Ronda 51 — caras de los plug-ins: mis respuestas\\n';
 for(const n of names){const c=document.querySelector('input[name="'+n+'"]:checked');
  t+='\\n'+n+': '+(c?c.value:'(sin marcar: lo que recomiendas)');
  const a=document.querySelector('textarea[data-q="'+n+'"]'); if(a&&a.value.trim()) t+='\\n   nota: '+a.value.trim();}
 const g=document.querySelector('textarea[data-q=general]'); if(g.value.trim()) t+='\\n\\nNota general: '+g.value.trim();
 out.value=t; out.select(); navigator.clipboard&&navigator.clipboard.writeText(t).catch(()=>{});
 try{document.execCommand('copy')}catch(e){}
}
</script></main></html>""")
    (OUT / "preguntas.html").write_text("\n".join(out), encoding="utf-8")
    print(OUT / "preguntas.html")


if __name__ == "__main__":
    main()
