"""The owner's page for round 51's second batch of faces (in Spanish, as he likes them):
docs/round51/faces2/preguntas.html — per unit today, the approved direction A after its passes
(Slate, Paper, Night), B for reference, the pass table, what is left, radios, a note box,
and a button that copies every answer as text. Pictures by relative path.
"""
import html
import importlib
import shutil

from common2 import OUT, today

UNITS = ("aula", "anulus", "translatio", "phasis", "delay", "speculum", "discrimen", "nitor")
# The calibration: the faces already approved, on the same five lenses (C P K D L).
CALIB = [
    ("Concentus (r49)", (5, 4, 4, 5, 4)), ("Fragor (r49)", (5, 5, 4, 4, 4)), ("Tympanum (r49)", (5, 5, 4, 5, 4)),
    ("Tonsor A (r51)", (4, 5, 5, 5, 4)), ("Tremor A (r51)", (5, 5, 5, 4, 4)), ("Vibrans A (r51)", (4, 4, 5, 5, 4)),
    ("Impetus A (r51)", (4, 5, 5, 4, 4)), ("Fluctus A (r51)", (4, 4, 4, 5, 4)),
]
BEFORE = {"aula": 5.2, "anulus": 5.2, "translatio": 5.2, "phasis": 5.2, "delay": 5.2, "speculum": 5.2,
          "discrimen": 5.2, "nitor": 5.2}


def esc(s):
    return html.escape(str(s), quote=True)


def score(lenses):
    return sum(lenses) / 2.5


def modules():
    return [importlib.import_module(u) for u in UNITS]


def main():
    ms = modules()
    for m in ms:
        shutil.copyfile(today(m.UNIT), OUT / f"hoy-{m.UNIT}.png")
    out = []
    w = out.append
    w("<!doctype html><html lang=es><meta charset=utf-8><title>Ronda 51 — caras, segundo lote</title>")
    w("""<style>
body{font:15px/1.5 'IBM Plex Sans',Segoe UI,sans-serif;margin:0;background:#eef0f3;color:#1d2229}
main{max-width:1500px;margin:0 auto;padding:24px 32px 80px}
h1{font-size:28px;margin:0 0 6px} h2{font-size:23px;margin:44px 0 8px;border-top:2px solid #c9ced6;padding-top:20px}
h3{font-size:17px;margin:18px 0 6px}
.lead{color:#465061;max-width:1050px}
.nota{background:#e3f3ea;border:1px solid #2f9a5c;border-radius:6px;padding:10px 14px;max-width:1050px}
img{max-width:100%;border:1px solid #b9c0ca;border-radius:4px;cursor:zoom-in;background:#fff}
.big img{width:100%}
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
</style><main>""")
    w("<h1>Ronda 51 — las caras de los plug-ins, segundo lote</h1>")
    w("<p class=nota><b>Tu respuesta del 20/12:</b> «Sigue tus recomendaciones pero buscamos un 10, sigue "
      "mejorándolos. Aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar.» Así que la dirección "
      "recomendada (A) de cada una de las ocho quedó como la elegida y la fui puliendo en pasadas, mirando cada "
      "una al 100 % y al 200 %, en Slate Lapis, Paper y Night, junto a FabFilter, Soundtoys, FL y Arturia. Abajo, "
      "por unidad: cómo está hoy, la A final en sus tres temas, la B (solo como referencia), la tabla de pasadas "
      "con su nota y lo que todavía cambiaría. <b>Lo que no marques = sigo con la A.</b></p>")
    w("<p class=lead>Nota /10 = composición (C) + personalidad (P) + controles (K) + pantalla (D) + legibilidad "
      "(L), 1–5 cada una, suma ÷ 2.5 — la misma escala de la auditoría. Todas las maquetas conservan el marco real "
      "de la ventana (cabecera y pie de hoy) y solo cambian el cuerpo; todo lo dibujado lo puede pintar el kit "
      "vectorial (sin mapas de bits). La cara de hoy queda como «Clásica» en el menú ⋯. Haz clic en una imagen "
      "para verla a tamaño real.</p>")
    # the summary and the calibration
    w("<h2>Resumen</h2><table><tr><th>Unidad</th><th>Hoy</th><th>A final</th><th>C P K D L</th>"
      "<th>Pasadas</th></tr>")
    for m in ms:
        last = m.PASSES[-1]
        w(f"<tr><td>{esc(m.NAME_ES)}</td><td class=n>{BEFORE[m.UNIT]:.1f}</td><td class=n><b>"
          f"{score(last['lenses']):.1f}</b></td><td>{' '.join(map(str, last['lenses']))}</td>"
          f"<td class=n>{len(m.PASSES)}</td></tr>")
    w("</table>")
    w("<h3>Calibración: las caras ya aprobadas, en la misma escala</h3><table><tr><th>Cara</th><th>C P K D L</th>"
      "<th>/10</th></tr>")
    for name, l5 in CALIB:
        w(f"<tr><td>{esc(name)}</td><td>{' '.join(map(str, l5))}</td><td class=n>{score(l5):.1f}</td></tr>")
    w("</table><p class=lead>Contraste medido en los tres temas para las ocho A: todo texto ≥ 4.5:1 y toda marca "
      "≥ 3:1 (tabla en <a href='contrast.md'>contrast.md</a>).</p>")
    w("<p class=lead><b>Qué quiere decir el 10, y la revisión medida.</b> Primero las ocho llegaron a 10 al subir "
      "toda palabra a 11 px o más. Después una revisión (20/12) encontró cosas que todavía se podían nombrar, y "
      "entonces medí cada cara con una herramienta (<code>measure2.py</code>) en los tres temas: <b>(1)</b> ninguna "
      "palabra, ficha o lectura tapa un dato dibujado; <b>(2)</b> cada perilla se ve de 36 px o más (el disco o "
      "anillo que de verdad destaca del panel: una falda oscura sobre un panel oscuro no cuenta); <b>(3)</b> cuál es "
      "la zona más densa y si esa densidad se la gana. Siete de las ocho tenían algo real (fichas sobre datos, "
      "perillas que solo mostraban su tapa) y se corrigió; las tablas de pasadas lo cuentan con números. Seis "
      "quedan en 10; Aula y Speculum en 9.6, porque lo que queda en su lista es una decisión con costo (te la "
      "pregunto abajo), no un arreglo que sepamos que mejora. Las caras ya aprobadas siguen en K 4 y L 4 por letra "
      "pequeña y perillas chicas: la misma revisión medida las subiría, y la propongo para la ronda en que se "
      "construyan.</p>")
    for i, m in enumerate(ms, 1):
        u, t = m.UNIT, m.TEXT
        w(f"<h2>{i}. {esc(m.NAME_ES)}</h2>")
        w("<div class=grid2>")
        w(f"<figure><figcaption>Hoy</figcaption><img src='hoy-{u}.png'></figure>")
        w(f"<figure><figcaption class=pick><span class=star>★</span> A {esc(m.DIRS['A'])} — la elegida, tras "
          f"{len(m.PASSES)} pasadas (Slate Lapis)</figcaption><img src='{u}-A.png'></figure>")
        w("</div><div class=grid>")
        w(f"<figure><figcaption>A en Paper</figcaption><img src='{u}-A-paper.png'></figure>")
        w(f"<figure><figcaption>A en Night</figcaption><img src='{u}-A-night.png'></figure>")
        w(f"<figure><figcaption>B {esc(m.DIRS['B'])} (referencia)</figcaption><img src='{u}-B.png'></figure>")
        w("</div>")
        w(f"<p><a href='{u}-sheet.jpg'>Hoja: hoy | A | B y los tres temas</a> · "
          f"<a href='{u}-200.jpg'>Detalles al 200 %</a></p>")
        w(f"<div class=row><b>Hoy</b><span>{esc(t['hoy_es'])}</span></div>")
        w(f"<div class=row><b>Su personalidad</b><span>{esc(t['piel_es'])}</span></div>")
        w(f"<div class=row><b>A {esc(m.DIRS['A'])}</b><span>{esc(t['A_es'])}</span></div>")
        w(f"<div class=row><b>B {esc(m.DIRS['B'])}</b><span>{esc(t['B_es'])}</span></div>")
        w(f"<div class=row><b>Por qué A</b><span>{esc(t['why_es'])}</span></div>")
        w("<div class=row><b>Pasadas</b><div><table><tr><th>#</th><th>C P K D L</th><th>/10</th>"
          "<th>Qué cambié (en inglés, como el registro)</th></tr>")
        for k, p in enumerate(m.PASSES):
            cls = " class=fin" if k == len(m.PASSES) - 1 else ""
            w(f"<tr{cls}><td>{p['n']}</td><td>{' '.join(map(str, p['lenses']))}</td><td class=n>"
              f"{score(p['lenses']):.1f}</td><td>{esc('; '.join(p['changed']))}</td></tr>")
        w("</table>")
        left = m.PASSES[-1]["still"]
        w("<b>Lo que todavía cambiaría / por qué no es 10:</b><ul class=left>"
          + "".join(f"<li>{esc(x)}</li>" for x in left) + "</ul></div></div>")
        q = u
        w("<div class=row><b>¿Vale?</b><div>"
          f"<div class='opt r'><label><input type=radio name='{q}' value='A tal como está'> <b>A tal como está</b> "
          "(recomendada): paso al código</label></div>"
          f"<div class=opt><label><input type=radio name='{q}' value='A con cambios (ver nota)'> <b>A con "
          "cambios</b> — dímelos en la nota</label></div>"
          f"<div class=opt><label><input type=radio name='{q}' value='Mejor B'> <b>Mejor B</b></label></div>"
          f"<div class=opt><label><input type=radio name='{q}' value='Otra (ver nota)'> <b>Otra</b> — "
          "descríbela en la nota</label></div></div></div>")
        w(f"<div class=row><b>Nota</b><textarea data-q='{q}' placeholder='Lo que quieras cambiar…'></textarea></div>")
    w("<h2>Nota general</h2><textarea data-q='general'></textarea>")
    w("<h2>Copiar respuestas</h2><button onclick='copiar()'>Copiar respuestas</button>"
      "<textarea id=out readonly></textarea>")
    w("""<div class=zoom id=z onclick="this.style.display='none'"><img id=zi></div>
<script>
document.querySelectorAll('main img').forEach(i=>i.onclick=()=>{zi.src=i.src;z.style.display='flex'});
function copiar(){
 const names=[...new Set([...document.querySelectorAll('input[type=radio]')].map(r=>r.name))];
 let t='Ronda 51 — caras, segundo lote: mis respuestas\\n';
 for(const n of names){const c=document.querySelector('input[name="'+n+'"]:checked');
  t+='\\n'+n+': '+(c?c.value:'(sin marcar: A tal como está)');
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
