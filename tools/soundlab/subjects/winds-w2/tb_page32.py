"""The round 32 listening page (replaces round 31's): the real take, then A / B per note: v74 against
v88 at F2 ff and F2 pp, v74 against v87 at G3, C4 and B-flat 4 ff; the order drawn so the official
version is A on two or three of the five notes. Judging seed r1 (seed_offset 7919), loudness matched
on the held note. No key in the page: the key is written beside it."""
import base64
import io
import json
import random
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

WD = Path("C:/projects/daw-winds/w2-brass/tools/soundlab/subjects/winds-w2")
sys.path.insert(0, str(WD))
sys.path.insert(0, str(WD.parent.parent))
import w2common as C  # noqa: E402
from soundlab import loudness  # noqa: E402

SR = C.SR
OUT = Path("C:/projects/winds-archive/escucha-trombon-r32.html")
KEY = Path("C:/projects/winds-archive/escucha-trombon-r32-clave.json")
RENDERS = Path("C:/projects/daw-winds/scratch-r30/w2/renders")
NOTES = [(41, "ff", "Fa2", "v88", True), (41, "pp", "Fa2", "v88", False), (55, "ff", "Sol3", "v87", False),
         (60, "ff", "Do4", "v87", False), (70, "ff", "Si♭4", "v87", False)]
TARGET = -26.0
CLIP = 2.6


def onset(x):
    e = np.sqrt(np.convolve(x ** 2, np.ones(96) / 96, "same"))
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0])


def prepared(x):
    """From 80 ms before the onset, CLIP s, the held note (0.5-1.5 s after the onset) at -23 LUFS,
    a 150 ms fade at the end."""
    x = np.asarray(x, float)
    i = onset(x)
    held = x[i + int(0.5 * SR):i + int(1.5 * SR)]
    g = 10 ** ((TARGET - loudness.lufs(held, SR)) / 20)
    y = x[max(i - int(0.08 * SR), 0):][:int(CLIP * SR)] * g
    n = int(0.15 * SR)
    y[-n:] *= np.linspace(1.0, 0.0, n)
    pk = np.max(np.abs(y))
    if pk > 0.95:
        raise ValueError(f"clip would exceed full scale ({pk:.2f}); lower the target")
    return y


def ogg(y):
    buf = io.BytesIO()
    sf.write(buf, y[:, None], SR, format="OGG", subtype="VORBIS")
    return "data:audio/ogg;base64," + base64.b64encode(buf.getvalue()).decode()


def take_of(midi, dyn):
    es = [e for e in C.catalogue("trombone") if e["note"] == midi and e["dyn"] == dyn and e["inst"] == "tinysol-trombone"]
    return C.read(es[0]).astype(float), es[0]["path"]


rng = random.Random(3232)
first = set(rng.sample(range(len(NOTES)), rng.choice([2, 3])))     # the notes where the official version is A
items, key = [], {}
for j, (midi, dyn, name, cand, held_q) in enumerate(NOTES):
    xr, path = take_of(midi, dyn)
    a, _ = sf.read(str(RENDERS / "trombone-v74r1" / f"trombone-{midi}-{dyn}.wav"))
    b, _ = sf.read(str(RENDERS / f"trombone-{cand}r1" / f"trombone-{midi}-{dyn}.wav"))
    a = a[:, 0] if a.ndim > 1 else a
    b = b[:, 0] if b.ndim > 1 else b
    pair = [("v74", a), (cand, b)]
    if j not in first:
        pair.reverse()
    key[f"{name} {dyn}"] = {"A": pair[0][0], "B": pair[1][0], "take": path, "seed": "r1 (seed_offset 7919)"}
    items.append({"held": held_q, "name": f"{name} · {dyn}", "real": ogg(prepared(xr)), "A": ogg(prepared(pair[0][1])), "B": ogg(prepared(pair[1][1]))})

TPL = """<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><title>Escucha: trombón, inicios</title>
<style>
body{font-family:system-ui,Segoe UI,sans-serif;max-width:860px;margin:2em auto;padding:0 1em;color:#1c2330;background:#f6f4ef}
h1{font-size:1.5em}.note{background:#fff;border:1px solid #d9d4c7;border-radius:10px;padding:1em 1.2em;margin:1.2em 0}
.row{display:flex;align-items:center;gap:1em;margin:.6em 0;flex-wrap:wrap}.lab{min-width:7em;font-weight:600}
audio{height:36px}.q{margin:.3em 0 .8em 8em}.q label{margin-right:1em;white-space:nowrap}
input[type=range]{width:14em}.val{display:inline-block;width:2.5em;text-align:right;font-weight:600}
button{font-size:1em;padding:.6em 1.2em;border-radius:8px;border:1px solid #1c2330;background:#1c2330;color:#fff;cursor:pointer}
textarea{width:100%;min-height:5em;font:inherit}.hint{color:#5b6372}
</style></head><body>
<h1>Trombón: el inicio de cinco notas</h1>
<p class="hint">Cinco notas: Fa2 en <b>ff</b> y en <b>pp</b>, y Sol3, Do4 y Si♭4 en <b>ff</b>. Escucha primero la <b>toma real</b> y después <b>A</b> y <b>B</b>
(dos versiones del modelo, en orden distinto en cada nota). Las tres están igualadas en volumen en la parte
sostenida. Fíjate sobre todo en el <b>inicio</b>: cuánto tarda en llegar a su volumen, si entra con decisión o crece despacio,
y si suena demasiado brillante o apagado al empezar. En el Fa2 ff te preguntamos también por el sonido sostenido.</p>
<div id="notes"></div>
<p><b>Comentario general</b> (opcional):</p><textarea id="gen"></textarea>
<p><button onclick="copyAll()">Copiar respuestas</button> <span id="ok" class="hint"></span></p>
<script>
const DATA = /*DATA*/;
const START = [["brillante","demasiado brillante o brusco"],["apagado","demasiado apagado o lento"],["real","como la real"]];
const HELD = ["demasiado brillante","demasiado apagado","como la real"];
const root = document.getElementById("notes");
DATA.forEach((it, i) => {
  const d = document.createElement("div"); d.className = "note";
  let h = `<h2>${it.name}</h2><div class="row"><span class="lab">Toma real</span><audio controls preload="none" src="${it.real}"></audio></div>`;
  for (const s of ["A","B"]) {
    h += `<div class="row"><span class="lab">${s}</span><audio controls preload="none" src="${it[s]}"></audio>
      <span>¿Qué tan cerca de la real? <input type="range" min="0" max="10" step="1" value="5" id="r${i}${s}"
      oninput="document.getElementById('v${i}${s}').textContent=this.value"><span class="val" id="v${i}${s}">5</span>/10</span></div>
      <div class="q">El inicio de ${s}: ` + START.map(([k,t]) => `<label><input type="radio" name="s${i}${s}" value="${t}"> ${t}</label>`).join("") + `</div>`
      + (it.held ? `<div class="q">El sonido sostenido de ${s}: ` + HELD.map(t => `<label><input type="radio" name="h${i}${s}" value="${t}"> ${t}</label>`).join("") + `</div>` : "");
  }
  h += `<div class="row"><span class="lab">¿Cuál prefieres?</span>
    <label><input type="radio" name="p${i}" value="A"> A</label><label><input type="radio" name="p${i}" value="B"> B</label>
    <label><input type="radio" name="p${i}" value="igual"> igual</label></div>`;
  d.innerHTML = h; root.appendChild(d);
});
function val(n){const e=document.querySelector(`input[name="${n}"]:checked`);return e?e.value:"sin respuesta";}
function copyAll(){
  const L = ["Escucha trombón: inicios de cinco notas:"];
  DATA.forEach((it,i)=>{
    const hA = it.held ? `, sostenido: ${val("h"+i+"A")}` : "", hB = it.held ? `, sostenido: ${val("h"+i+"B")}` : "";
    L.push(`- ${it.name}: A ${document.getElementById("r"+i+"A").value}/10 (inicio: ${val("s"+i+"A")}${hA}), B ${document.getElementById("r"+i+"B").value}/10 (inicio: ${val("s"+i+"B")}${hB}), prefiero: ${val("p"+i)}`);
  });
  const g = document.getElementById("gen").value.trim(); if (g) L.push("Comentario: " + g);
  const t = L.join("\\n");
  navigator.clipboard.writeText(t).then(()=>{document.getElementById("ok").textContent="Copiado.";},
    ()=>{const ta=document.createElement("textarea");ta.value=t;document.body.appendChild(ta);ta.select();document.execCommand("copy");ta.remove();document.getElementById("ok").textContent="Copiado.";});
}
</script></body></html>"""

OUT.write_text(TPL.replace("/*DATA*/", json.dumps(items, ensure_ascii=False)), encoding="utf-8")
KEY.write_text(json.dumps(key, ensure_ascii=False, indent=1), encoding="utf-8")
html = OUT.read_text(encoding="utf-8")
import re
text = re.sub(r"data:audio/ogg;base64,[A-Za-z0-9+/=]+", "", html)
assert all(w not in text for w in ("v74", "v87", "v88", "r32", "seed", "clave")), "a key leaked into the page"
print("official as A on notes", sorted(first)); print(OUT, f"{OUT.stat().st_size / 1e6:.2f} MB", len(items), "notes; key:", KEY)
