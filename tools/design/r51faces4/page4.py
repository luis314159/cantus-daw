"""The owner's page for round 51's fourth batch of faces (in Spanish, as he likes them):
docs/round51/faces3/preguntas.html — per unit today, the recommended direction after its passes
(Slate, Paper, Night), B, the pass table, what is left, any trade-off posed as a question with
the recommendation, radios A / B / A con cambios / otra, a note box, and a button that copies
every answer as text. Pictures by relative path.
"""
import pathlib as _p
import sys as _s
_s.path.insert(0, str(_p.Path(__file__).resolve().parent))  # python -I drops the script's folder

import html
import importlib
import shutil

from common4 import OUT, today, UNITS

# The calibration: the faces already approved, on the same five lenses (C P K D L).
CALIB = [
    ("Concentus (r49)", (5, 4, 4, 5, 4)), ("Fragor (r49)", (5, 5, 4, 4, 4)), ("Tympanum (r49)", (5, 5, 4, 5, 4)),
    ("Tonsor A (r51)", (4, 5, 5, 5, 4)), ("Tremor A (r51)", (5, 5, 5, 4, 4)), ("Vibrans A (r51)", (4, 4, 5, 5, 4)),
    ("Impetus A (r51)", (4, 5, 5, 4, 4)), ("Fluctus A (r51)", (4, 4, 4, 5, 4)),
    ("Delay A (r51, 2.º lote)", (5, 5, 5, 5, 5)), ("Aula A (r51, 2.º lote)", (5, 5, 5, 4, 5)),
    ("Speculum A (r51, 2.º lote)", (5, 5, 5, 5, 4)),
    ("Flexus A (r51, 3.er lote)", (5, 5, 5, 5, 5)), ("Culmen A (r51, 3.er lote)", (5, 5, 5, 5, 5)),
]
BEFORE = {"comparatio": 6.0, "fides": 6.0, "fractus": 6.0, "lamina": 6.0, "pulsus": 6.0, "rota": 6.0,
          "comprimo": 6.4, "multiplex": 6.4}
# Extra boards a unit drew (other modes or views), shown under its three themes. Each unit's
# module may also declare EXTRA = [(file, caption_es), …]; that wins over this table.
EXTRA = {}
# The owner's questions in Spanish (the modules write them in English, as the record).
PREG_ES = {
    "multiplex": ["Los cuatro carriles de historia de hoy (la ganancia de cada banda en ~10 s) se sustituyen por las "
                  "cortinas y una línea que retiene lo más hondo de los últimos 2 s. Pro-MB de FabFilter tampoco tiene "
                  "carriles. Recomiendo la cara tal como está; si los echas de menos, los carriles pueden volver como "
                  "una vista."],
    "fractus": ["Las cuatro páginas de hoy (Secuenciador, Troceado, Color, Nube) desaparecen: el nombre de un carril "
                "abre su módulo en la placa, y las perillas de la nube están siempre a la vista. Recomiendo la cara "
                "tal como está."],
}


def esc(s):
    return html.escape(str(s), quote=True)


def score(lenses):
    return sum(lenses) / 2.5


def modules():
    return [importlib.import_module(u) for u in UNITS]


CSS = """<style>
body{font:15px/1.5 'IBM Plex Sans',Segoe UI,sans-serif;margin:0;background:#eef0f3;color:#1d2229}
main{max-width:1500px;margin:0 auto;padding:24px 32px 80px}
h1{font-size:28px;margin:0 0 6px} h2{font-size:23px;margin:44px 0 8px;border-top:2px solid #c9ced6;padding-top:20px}
h3{font-size:17px;margin:18px 0 6px}
.lead{color:#465061;max-width:1050px}
.nota{background:#e3f3ea;border:1px solid #2f9a5c;border-radius:6px;padding:10px 14px;max-width:1050px}
.preg{background:#fff6dd;border:1px solid #d6a21e;border-radius:6px;padding:10px 14px;margin:8px 0}
img{max-width:100%;border:1px solid #b9c0ca;border-radius:4px;cursor:zoom-in;background:#fff}
.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;align-items:start}
.grid2{display:grid;grid-template-columns:repeat(2,1fr);gap:14px;align-items:start}
figure{margin:0}figcaption{font-weight:600;margin:4px 0}
figcaption.pick{color:#1b7a46}
.row{display:grid;grid-template-columns:170px 1fr;gap:10px;margin:6px 0}
.row b{color:#465061}
.opt{background:#fff;border:1px solid #d5dae1;border-radius:6px;padding:8px 12px;margin:6px 0}
.opt.r{border-color:#2f9a5c;box-shadow:0 0 0 2px #cfe9da}
label{cursor:pointer}textarea{width:100%;min-height:54px;font:inherit;padding:6px;border-radius:4px;border:1px solid #b9c0ca}
table{border-collapse:collapse;background:#fff;font-size:13.5px;margin:6px 0}td,th{border:1px solid #d5dae1;padding:3px 8px;text-align:left;vertical-align:top}
td.n{text-align:right;font-variant-numeric:tabular-nums}
tr.fin td{background:#e3f3ea;font-weight:600}
ul.left{margin:4px 0 0 0;padding-left:20px}
button{font:600 16px inherit;padding:10px 18px;border-radius:6px;border:0;background:#1b7a46;color:#fff;cursor:pointer}
#out{width:100%;min-height:180px;margin-top:10px}
.zoom{position:fixed;inset:0;background:rgba(0,0,0,.85);display:none;align-items:center;justify-content:center;z-index:9;overflow:auto}
.zoom img{max-width:none;max-height:none;cursor:zoom-out;border:0}
.star{color:#c99400}
</style>"""

SCRIPT = """<div class=zoom id=z onclick="this.style.display='none'"><img id=zi></div>
<script>
document.querySelectorAll('main img').forEach(i=>i.onclick=()=>{zi.src=i.src;z.style.display='flex'});
function copiar(){
 const names=[...new Set([...document.querySelectorAll('input[type=radio]')].map(r=>r.name))];
 let t='Ronda 51 — caras, cuarto lote: mis respuestas\\n';
 for(const n of names){const c=document.querySelector('input[name="'+n+'"]:checked');
  t+='\\n'+n+': '+(c?c.value:'(sin marcar: la recomendada)');
  const a=document.querySelector('textarea[data-q="'+n+'"]'); if(a&&a.value.trim()) t+='\\n   nota: '+a.value.trim();}
 const g=document.querySelector('textarea[data-q=general]'); if(g.value.trim()) t+='\\n\\nNota general: '+g.value.trim();
 out.value=t; out.select(); navigator.clipboard&&navigator.clipboard.writeText(t).catch(()=>{});
 try{document.execCommand('copy')}catch(e){}
}
</script>"""


def radios(w, q, opts, pick):
    w("<div>")
    for value, text in opts:
        cls = "opt r" if value == pick else "opt"
        w(f"<div class='{cls}'><label><input type=radio name='{esc(q)}' value='{esc(value)}'> {text}</label></div>")
    w("</div>")


def main():
    ms = modules()
    for m in ms:
        if today(m.UNIT).exists():  # else keep the committed copy
            shutil.copyfile(today(m.UNIT), OUT / f"hoy-{m.UNIT}.png")
    out = []
    w = out.append
    w("<!doctype html><html lang=es><meta charset=utf-8><title>Ronda 51 — caras, cuarto lote</title>")
    w(CSS + "<main>")
    w("<h1>Ronda 51 — las caras de los plug-ins, cuarto lote</h1>")
    w("<p class=nota><b>Qué es:</b> las ocho más bajas que quedaban en la auditoría — Comparatio, Fides, Fractus, "
      "Lamina, Pulsus y Rota (6.0/10) y Comprimo y Multiplex (6.4, las de mezcla más usadas). Fides, Lamina y "
      "Pulsus son instrumentos; las otras cinco, efectos. Para cada una dibujé dos direcciones nuevas (A y B), "
      "recomiendo A, y la pulí en pasadas; después hice una revisión que intentó quitarle el 10 a cada una (lo "
      "logró en las ocho) y otra pasada para corregir lo encontrado. Tu regla del 20/12: «buscamos un 10; "
      "aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar». Aprobaste este lote el 21/12 («Si, dale»). "
      "<b>Lo que no marques = sigo con la recomendada.</b></p>")
    w("<p class=nota><b>Tu respuesta del 21/12:</b> «Me gusta como se ve, apruebo todas tus recomendaciones; solo "
      "trabajemos en los que la puntuación aún no alcanza nuestro estándar o ya encontraste puntos a mejorar». Así "
      "que las ocho quedan en A, y las dos preguntas (las cortinas de Multiplex en lugar de los carriles de historia; "
      "el nombre del carril de Fractus que abre su módulo en lugar de las cuatro páginas) quedan como recomendé. Las "
      "ocho están en 10 sin nada conocido por cambiar, así que sigo con el quinto lote.</p>")
    w("<p class=nota><b>Preguntas en amarillo:</b> donde la A quita algo de la cara de hoy a cambio de algo mejor "
      "(p. ej. Fractus sin sus cuatro páginas, Multiplex sin los cuatro carriles de historia), te lo pregunto con mi "
      "recomendación ya marcada.</p>")
    w("<p class=lead>Nota /10 = composición (C) + personalidad (P) + controles (K) + pantalla (D) + legibilidad "
      "(L), 1–5 cada una, suma ÷ 2.5 — la escala de la auditoría y de los tres lotes anteriores. Cada pasada se midió "
      "con la herramienta del segundo lote (<code>measure2.py</code>) en Slate Lapis, Paper y Night: <b>(1)</b> "
      "ninguna palabra, ficha o lectura tapa un dato dibujado; <b>(2)</b> cada perilla se ve de 36 px o más (el disco "
      "o anillo que de verdad destaca del panel); <b>(3)</b> ninguna letra bajo 11 px; <b>(4)</b> la zona más densa "
      "se gana su densidad. Además revisé que cada control de la cara de hoy siga en la nueva. Todas las maquetas "
      "conservan el marco real de la ventana (cabecera y pie de hoy) y solo cambian el cuerpo; todo lo dibujado lo "
      "puede pintar el kit vectorial. Cada una conserva su personalidad (piel y colores de su hoja, ADR 0074) y "
      "ninguna repite la silueta de otra (ADR 0190). La cara de hoy queda como «Clásica» en el menú ⋯. Haz clic en "
      "una imagen para verla a tamaño real.</p>")
    w("<h2>Resumen</h2><table><tr><th>Unidad</th><th>Hoy</th><th>Recomendada</th><th>Final</th><th>C P K D L</th>"
      "<th>Pasadas</th></tr>")
    for m in ms:
        last = m.PASSES[-1]
        w(f"<tr><td>{esc(m.NAME_ES)}</td><td class=n>{BEFORE[m.UNIT]:.1f}</td><td>{m.PICK} {esc(m.DIRS[m.PICK])}</td>"
          f"<td class=n><b>{score(last['lenses']):.1f}</b></td><td>{' '.join(map(str, last['lenses']))}</td>"
          f"<td class=n>{len(m.PASSES)}</td></tr>")
    w("</table>")
    w("<h3>Calibración: caras ya aprobadas, en la misma escala</h3><table><tr><th>Cara</th><th>C P K D L</th>"
      "<th>/10</th></tr>")
    for name, l5 in CALIB:
        w(f"<tr><td>{esc(name)}</td><td>{' '.join(map(str, l5))}</td><td class=n>{score(l5):.1f}</td></tr>")
    w("</table><p class=lead>Contraste medido en los tres temas para las ocho: todo texto ≥ 4.5:1 y toda marca "
      "≥ 3:1 (tabla en <a href='contrast.md'>contrast.md</a>).</p>")
    for i, m in enumerate(ms, 1):
        u, t, pk = m.UNIT, m.TEXT, m.PICK
        other = "B" if pk == "A" else "A"
        w(f"<h2>{i}. {esc(m.NAME_ES)}</h2>")
        w("<div class=grid2>")
        w(f"<figure><figcaption>Hoy ({BEFORE[u]:.1f}/10)</figcaption><img src='hoy-{u}.png'></figure>")
        w(f"<figure><figcaption class=pick><span class=star>★</span> {pk} {esc(m.DIRS[pk])} — recomendada, tras "
          f"{len(m.PASSES)} pasadas (Slate Lapis)</figcaption><img src='{u}-{pk}.png'></figure>")
        w("</div><div class=grid>")
        w(f"<figure><figcaption>{pk} en Paper</figcaption><img src='{u}-{pk}-paper.png'></figure>")
        w(f"<figure><figcaption>{pk} en Night</figcaption><img src='{u}-{pk}-night.png'></figure>")
        w(f"<figure><figcaption>{other} {esc(m.DIRS[other])}</figcaption><img src='{u}-{other}.png'></figure>")
        w("</div>")
        extra = getattr(m, "EXTRA", None) or EXTRA.get(u, [])
        if extra and all((OUT / f).exists() for f, _ in extra):
            w("<div class=grid>" + "".join(f"<figure><figcaption>{esc(c)}</figcaption><img src='{f}'></figure>"
                                           for f, c in extra) + "</div>")
        w(f"<p><a href='{u}-sheet.jpg'>Hoja: hoy | A | B y los tres temas</a> · "
          f"<a href='{u}-200.jpg'>Detalles al 200 %</a></p>")
        w(f"<div class=row><b>Hoy</b><span>{esc(t['hoy_es'])}</span></div>")
        w(f"<div class=row><b>Su personalidad</b><span>{esc(t['piel_es'])}</span></div>")
        w(f"<div class=row><b>A {esc(m.DIRS['A'])}</b><span>{esc(t['A_es'])}</span></div>")
        w(f"<div class=row><b>B {esc(m.DIRS['B'])}</b><span>{esc(t['B_es'])}</span></div>")
        w(f"<div class=row><b>Por qué {pk}</b><span>{esc(t['why_es'])}</span></div>")
        w("<div class=row><b>Pasadas</b><div><table><tr><th>#</th><th>C P K D L</th><th>/10</th>"
          "<th>Qué cambié (en inglés, como el registro)</th></tr>")
        for k, p in enumerate(m.PASSES):
            cls = " class=fin" if k == len(m.PASSES) - 1 else ""
            w(f"<tr{cls}><td>{p['n']}</td><td>{' '.join(map(str, p['lenses']))}</td><td class=n>"
              f"{score(p['lenses']):.1f}</td><td>{esc('; '.join(p['changed']))}</td></tr>")
        w("</table>")
        still = m.PASSES[-1]["still"]
        qs = [x for x in still if x.startswith("PREGUNTA")]
        rest = [x for x in still if not x.startswith("PREGUNTA")]
        w("<b>Lo que queda (notas para el código, o nada):</b><ul class=left>"
          + "".join(f"<li>{esc(x)}</li>" for x in rest) + ("" if rest else "<li>Nada que sepa cambiar.</li>")
          + "</ul></div></div>")
        for j, q in enumerate(qs):
            q = PREG_ES[u][j] if u in PREG_ES else q.split(':', 1)[1].strip()
            w(f"<div class=preg><b>Pregunta:</b> {esc(q)}</div>")
            w("<div class=row><b>Tu decisión</b>")
            radios(w, f"{u}-pregunta{j + 1}", [("Como recomiendas", "<b>Como recomiendas</b>"),
                                               ("Al revés (ver nota)", "<b>Al revés</b> — dímelo en la nota")],
                   "Como recomiendas")
            w("</div>")
        w("<div class=row><b>¿Cuál?</b>")
        radios(w, u, [(f"{pk} tal como está", f"<b>{pk} tal como está</b> (recomendada): paso al código"),
                      (f"{pk} con cambios (ver nota)", f"<b>{pk} con cambios</b> — dímelos en la nota"),
                      (f"Mejor {other}", f"<b>Mejor {other}</b>"),
                      ("Otra (ver nota)", "<b>Otra</b> — descríbela en la nota")], f"{pk} tal como está")
        w("</div>")
        w(f"<div class=row><b>Nota</b><textarea data-q='{u}' placeholder='Lo que quieras cambiar…'></textarea></div>")
    w("<h2>Nota general</h2><textarea data-q='general'></textarea>")
    w("<h2>Copiar respuestas</h2><button onclick='copiar()'>Copiar respuestas</button>"
      "<textarea id=out readonly></textarea>")
    w(SCRIPT + "</main></html>")
    (OUT / "preguntas.html").write_text("\n".join(out), encoding="utf-8")
    print(OUT / "preguntas.html")


if __name__ == "__main__":
    main()
