"""Round 51 design: the owner's question page (Spanish): pictures, options with the designer's
pick marked, radios, a comment per question and «Copiar respuestas».

python page.py <out dir>   (the sheets' JPEGs beside it)
"""
import html
import os
import sys

from PIL import Image

Q = [
    ("saxo", "El saxofón dibujado", [("02-saxofon.jpg", (60, 260, 2340, 1300))],
     "¿El alto y el tenor se ven como saxofones de verdad?",
     ["Así va bien", "Más detalle en las llaves y varillas", "Otro estilo (dígame cuál en el comentario)"], 0,
     "Se reconoce cada pieza a la distancia de la vista; más llaves cuestan tiempo de dibujo sin que se lean."),
    ("musico", "El músico por defecto del alto", [("03-musico.jpg", (60, 270, 2340, 1000))],
     "¿Quién toca el alto al abrirlo?",
     ["Ella (vestido de terciopelo)", "Él (traje)", "Ninguno: el saxofón solo, en su atril"], 0,
     "La misma violinista de Arcus: el escenario común tendrá a los dos; el tenor lo toca él."),
    ("movimiento", "El movimiento al tocar", [("03-musico.jpg", (60, -870, 2340, -20))],
     "¿Cuánto se mueve el músico?",
     ["Quieto", "Sutil (respira, los dedos siguen la nota, un leve balanceo)", "Vivo (más balanceo, la campana sube en los fuertes)"], 1,
     "Calma ante todo, como pidió para el escritorio; «Vivo» queda como opción."),
    ("piel", "La piel de la unidad", [("04-vista.jpg", (60, 270, 2340, 1730)), ("04-vista.jpg", (60, -960, 2340, -125))],
     "¿Qué piel lleva la ventana del saxofón?",
     ["«Humo y laca» (carbón ahumado, latón)", "«Club» (azul petróleo, latón)", "«Burdeos» (vino, oro)"], 0,
     "Acompaña al latón sin competir con él, y se distingue de la madera de Arcus y del azul de Chorda."),
    ("nombre", "El nombre del instrumento", [("04-vista.jpg", (60, 270, 1300, 420))],
     "¿Cómo se llama? (latín, como Chorda, Tympanum y Arcus)",
     ["Halitus («aliento»)", "Spiritus («soplo»)", "Ventus («viento»)", "Otro (escríbalo)"], 0,
     "«Halitus» dice lo que el modelo hace mejor: el aire. Sirve para toda la familia de vientos."),
    ("controles", "Los controles", [("04-vista.jpg", (60, 1760, 2340, 2640))],
     "Los marcados como «adivinados» (Dinámica como perilla, Ataque, Entrada del vibrato, Micrófono, Vista), ¿se quedan?",
     ["Sí, como están", "Quitar alguno (dígame cuál)", "Añadir alguno (dígame cuál)"], 0,
     "Ataque responde a su nota de la escucha (el La♭3 ff pedía un ataque más rápido)."),
    ("sala", "La sala por defecto", [("05-direccion.jpg", (60, -660, 2340, -20))],
     "¿En qué sala aparece el saxofón al abrirlo?",
     ["Escenario (telón rojo, foco)", "Club de jazz (ladrillo, lámparas)", "Estudio (madera, de día)"], 0,
     "El escenario es el lugar común de la orquesta; en Paper se ve el estudio de día."),
    ("acabado", "El acabado por defecto", [("02-saxofon.jpg", (60, -780, 2340, -20))],
     "¿Qué laca trae?",
     ["Laca oro", "Laca vintage (ámbar)", "Plateado", "Níquel negro", "Bronce fosforado"], 0,
     "El saxofón que todos reconocen; los demás quedan como ajuste."),
    ("camara", "La cámara por defecto", [("04-vista.jpg", (60, 270, 2340, 1730)), ("03-musico.jpg", (60, 1100, 2340, 1850))],
     "¿Cómo se encuadra la escena?",
     ["Plano medio (de la rodilla a la cabeza)", "Plano general (todo el cuerpo y la sala)", "Detalle (las manos y las llaves)"], 0,
     "Se leen a la vez la cara, las manos y la campana."),
    ("receta", "La receta de luz para las otras escenas", [("05-direccion.jpg", (60, 680, 2340, 3130))],
     "¿Llevamos la luz, la profundidad y el movimiento a Chorda, Tympanum y Arcus?",
     ["Sí, a las tres, después del saxofón", "Sólo al saxofón por ahora", "No, me gustan como están"], 0,
     "Un solo cambio en el motor (foco, contraluz, fondo suave) las mejora a las tres a la vez."),
    ("escenario", "El escenario común", ["06-escenario-comun.jpg"],
     "¿Cuándo empezamos el escenario donde se reúnen los instrumentos?",
     ["Diseñarlo ya, construirlo después del saxofón", "Construirlo junto con el saxofón", "Más adelante, con la orquesta"], 0,
     "El saxofón se construye pensando en su silla; el escenario llega sin rehacer nada."),
    ("area", "La siguiente área con este trato", ["07-otras-areas.jpg"],
     "¿Qué parte de la interfaz sigue? (escriba el orden completo en el comentario si quiere)",
     ["A · El mezclador", "B · El arreglo", "C · El navegador", "D · La barra superior", "E · Las caras de los plug-ins"], 4,
     "Continúa el punto 63 del backlog (una cara por unidad) y es donde la luz y el material se notan más; el mezclador ya se rediseñó en la ronda 48."),
]


def main():
    out = sys.argv[1]
    os.makedirs(os.path.join(out, "q"), exist_ok=True)
    parts = []
    for i, (key, title, pics, ask, opts, pick, why) in enumerate(Q, 1):
        links = []
        for k, pic in enumerate(pics):
            if isinstance(pic, tuple):
                sheet, (x0, y0, x1, y1) = pic
                im = Image.open(os.path.join(out, sheet))
                y0 = y0 if y0 >= 0 else im.height + y0
                y1 = y1 if y1 >= 0 else im.height + y1
                im = im.crop((x0, y0, x1, y1))
                if im.width > 1600:
                    im = im.resize((1600, round(im.height * 1600 / im.width)), Image.LANCZOS)
                name = f"q/{key}-{k + 1}.jpg"
                im.save(os.path.join(out, name), quality=86, optimize=True, progressive=True)
                links.append((sheet, name))
            else:
                links.append((pic, pic))
        imgs = "".join(f'<a href="{s_}" target="_blank" title="Ver la hoja entera"><img src="{n_}" alt="{html.escape(title)}"></a>' for s_, n_ in links)
        radios = []
        for j, o in enumerate(opts):
            mine = ' <span class="pick">mi elección</span>' if j == pick else ""
            chk = " checked" if j == pick else ""
            radios.append(f'<label class="opt{" mine" if j == pick else ""}"><input type="radio" name="{key}" value="{html.escape(o)}"{chk}> {html.escape(o)}{mine}</label>')
        parts.append(f"""
<section data-key="{key}" data-title="{html.escape(title)}">
  <h2><span class="n">{i}</span> {html.escape(title)}</h2>
  <div class="pics">{imgs}</div>
  <p class="ask">{html.escape(ask)}</p>
  <div class="opts">{''.join(radios)}</div>
  <p class="why"><b>Por qué la elijo:</b> {html.escape(why)}</p>
  <textarea placeholder="Comentario (opcional)"></textarea>
</section>""")
    page = f"""<!doctype html>
<html lang="es"><head><meta charset="utf-8"><title>Ronda 51 · Diseño · Preguntas</title>
<style>
body{{background:#0f1014;color:#ece6dc;font:17px/1.5 "Segoe UI",system-ui,sans-serif;margin:0}}
header{{padding:28px 40px;border-bottom:1px solid #2c2d33}}
h1{{margin:0 0 6px;font-size:28px}} header p{{margin:4px 0;color:#a9a39a}}
main{{max-width:1240px;margin:0 auto;padding:10px 40px 120px}}
section{{background:#17181d;border:1px solid #2c2d33;border-radius:10px;padding:20px 24px;margin:26px 0}}
h2{{margin:0 0 12px;font-size:22px}} .n{{display:inline-block;background:#e2b85a;color:#1a1408;border-radius:6px;padding:0 9px;margin-right:6px}}
.pics{{display:flex;flex-direction:column;gap:10px}} .pics img{{width:100%;max-width:1100px;border:1px solid #33343a;border-radius:6px}}
.ask{{font-weight:600;margin:14px 0 8px}}
.opt{{display:block;padding:7px 10px;border-radius:6px;margin:3px 0;cursor:pointer}} .opt:hover{{background:#22242b}}
.opt.mine{{background:#1f2433}} .pick{{background:#7ea2f6;color:#0b1430;font-size:13px;border-radius:5px;padding:1px 7px;margin-left:8px;font-weight:700}}
.why{{color:#a9a39a;font-size:15px}}
textarea{{width:100%;min-height:58px;background:#0f1014;color:#ece6dc;border:1px solid #3a3b42;border-radius:6px;padding:8px;font:inherit;box-sizing:border-box}}
.bar{{position:fixed;bottom:0;left:0;right:0;background:#17181dee;border-top:1px solid #2c2d33;padding:14px 40px;display:flex;gap:16px;align-items:center}}
button{{background:#e2b85a;color:#1a1408;border:0;border-radius:8px;padding:12px 22px;font:700 17px "Segoe UI",sans-serif;cursor:pointer}}
#ok{{color:#9fd49f}}
</style></head><body>
<header><h1>Ronda 51 · La interfaz con gráficos espectaculares — preguntas</h1>
<p>Las hojas están en esta misma carpeta (01 a 07); haga clic en una imagen para verla grande.</p>
<p>Cada pregunta trae marcada mi elección. Cambie lo que quiera, escriba comentarios y pulse «Copiar respuestas»; luego péguelas en el chat.</p></header>
<main>{''.join(parts)}
<section data-key="general" data-title="En general"><h2><span class="n">+</span> En general</h2>
<p class="ask">¿Algo más sobre el diseño?</p><textarea placeholder="Comentario libre"></textarea></section>
</main>
<div class="bar"><button onclick="copiar()">Copiar respuestas</button><span id="ok"></span></div>
<script>
function texto(){{
  const L=["Ronda 51 · diseño · respuestas ("+new Date().toLocaleString("es")+")",""];
  let i=0;
  document.querySelectorAll("section").forEach(s=>{{
    i++;
    const t=s.dataset.title, r=s.querySelector("input[type=radio]:checked"), c=s.querySelector("textarea").value.trim();
    if(!r && !c) return;
    const pick=s.querySelector(".opt.mine input");
    let line=(s.dataset.key==="general"?"+":i)+". "+t+": "+(r?r.value:"—");
    if(r && pick && r===pick) line+=" (la propuesta)";
    L.push(line); if(c) L.push("   Comentario: "+c);
  }});
  return L.join("\\n");
}}
function copiar(){{
  const t=texto();
  const done=()=>{{document.getElementById("ok").textContent="Copiado. Péguelo en el chat.";}};
  if(navigator.clipboard&&window.isSecureContext){{navigator.clipboard.writeText(t).then(done,()=>fallback(t,done));}}
  else fallback(t,done);
}}
function fallback(t,done){{const a=document.createElement("textarea");a.value=t;document.body.appendChild(a);a.select();
  try{{document.execCommand("copy");done();}}catch(e){{alert(t);}} a.remove();}}
</script></body></html>"""
    p = os.path.join(out, "preguntas.html")
    open(p, "w", encoding="utf-8").write(page)
    print(p)


if __name__ == "__main__":
    main()
