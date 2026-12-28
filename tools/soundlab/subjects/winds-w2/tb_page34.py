"""The round 34 blind page (34.20): per block, 8 trials of a candidate against the official version on one
seed. Each trial is the real take at the same note and dynamic (Iowa's anechoic segment where there is
one, else TinySOL), then A and B in an order drawn at random. They are loudness-matched as on the round
32 page, and the answer is A / B / no difference. The key is written to the scratch folder only, never
beside the page.

    python -I tb_page34.py v92,v93,13,41ff+41mf+46mf+50pp+55ff+60pp+65ff+70ff [v96,v93,13,...]
"""
import base64
import io
import json
import random
import re
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

WD = Path(__file__).resolve().parent
sys.path.insert(0, str(WD))
sys.path.insert(0, str(WD.parent.parent))
import w2common as C  # noqa: E402
from soundlab import loudness  # noqa: E402

# Never import tb_page32: it builds the owner's round 32 page at import. Its three helpers are copied.
SR = C.SR
TARGET = -26.0
CLIP = 2.6


def onset(x):
    e = np.sqrt(np.convolve(x ** 2, np.ones(96) / 96, "same"))
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0])


def prepared(x):
    """As round 32: from 80 ms before the onset, CLIP s, the held note (0.5-1.5 s after the onset)
    at TARGET LUFS, a 150 ms fade at the end."""
    x = np.asarray(x, float)
    i = onset(x)
    g = 10 ** ((TARGET - loudness.lufs(x[i + int(0.5 * SR):i + int(1.5 * SR)], SR)) / 20)
    y = x[max(i - int(0.08 * SR), 0):][:int(CLIP * SR)] * g
    n = int(0.15 * SR)
    y[-n:] *= np.linspace(1.0, 0.0, n)
    if np.max(np.abs(y)) > 0.95:
        raise ValueError(f"clip would exceed full scale ({np.max(np.abs(y)):.2f}); lower the target")
    return y


def ogg(y):
    buf = io.BytesIO()
    sf.write(buf, y[:, None], SR, format="OGG", subtype="VORBIS")
    return "data:audio/ogg;base64," + base64.b64encode(buf.getvalue()).decode()


OUT = Path("C:/projects/winds-archive/escucha-trombon-r34.html")
KEY = Path("C:/projects/daw-winds/scratch-r30/tb_page34_clave.json")
RENDERS = Path("C:/projects/daw-winds/scratch-r30/w2/renders")
NAMES = {41: "Fa2", 46: "Si♭2", 50: "Re3", 55: "Sol3", 60: "Do4", 65: "Fa4", 70: "Si♭4"}
TITLES = ["Primera serie", "Segunda serie"]


def take_of(midi, dyn):
    cat = [e for e in C.catalogue("trombone") if e["note"] == midi and e["dyn"] == dyn]
    for inst in ("iowa-trombone", "tinysol-trombone"):
        es = [e for e in cat if e["inst"] == inst and (e["anechoic"] or inst != "iowa-trombone")]
        if es:
            return C.read(es[0]).astype(float), f"{inst}: {Path(es[0]['path']).name} {es[0].get('seg')}"
    raise LookupError(f"no real take at {midi} {dyn}")


def mono(p):
    y, _ = sf.read(str(p))
    return y[:, 0] if y.ndim > 1 else y


def main(specs):
    rng = random.Random(3434)
    blocks, key = [], {}
    for b, spec in enumerate(specs):
        cand, base, seed, cells = spec.split(",")
        items = []
        for cell in cells.split("+"):
            midi, dyn = int(cell[:2]), cell[2:]
            xr, src = take_of(midi, dyn)
            pair = [(cand, mono(RENDERS / f"trombone-{cand}r{seed}" / f"trombone-{midi}-{dyn}.wav")),
                    (base, mono(RENDERS / f"trombone-{base}r{seed}" / f"trombone-{midi}-{dyn}.wav"))]
            if rng.random() < 0.5:
                pair.reverse()
            name = f"{NAMES[midi]} · {dyn}"
            key[f"{TITLES[b]} / {name}"] = {"A": pair[0][0], "B": pair[1][0], "take": src, "seed": f"r{seed}"}
            items.append({"name": name, "real": ogg(prepared(xr)),
                          "A": ogg(prepared(pair[0][1])), "B": ogg(prepared(pair[1][1]))})
        blocks.append({"title": TITLES[b], "items": items})
    html = TPL.replace("/*DATA*/", json.dumps(blocks, ensure_ascii=False))
    text = re.sub(r"data:audio/ogg;base64,[A-Za-z0-9+/=]+", "", html)
    leaks = [w for w in ("v9", "v8", "v7", "seed", "clave", "r34", "r13") if w in text]
    assert not leaks, f"a key leaked into the page: {leaks}"
    OUT.write_text(html, encoding="utf-8")
    KEY.write_text(json.dumps(key, ensure_ascii=False, indent=1), encoding="utf-8")
    print(OUT, f"{OUT.stat().st_size / 1e6:.2f} MB;", sum(len(b["items"]) for b in blocks), "trials; key:", KEY)


TPL = """<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><title>Escucha: trombón a ciegas</title>
<style>
body{font-family:system-ui,Segoe UI,sans-serif;max-width:860px;margin:2em auto;padding:0 1em;color:#1c2330;background:#f6f4ef}
h1{font-size:1.5em}h2{font-size:1.2em;margin-top:2em}.note{background:#fff;border:1px solid #d9d4c7;border-radius:10px;padding:1em 1.2em;margin:1.2em 0}
.row{display:flex;align-items:center;gap:1em;margin:.6em 0;flex-wrap:wrap}.lab{min-width:7em;font-weight:600}
audio{height:36px}.q label{margin-right:1.2em;white-space:nowrap}
button{font-size:1em;padding:.6em 1.2em;border-radius:8px;border:1px solid #1c2330;background:#1c2330;color:#fff;cursor:pointer}
textarea{width:100%;min-height:4em;font:inherit}input[type=text]{width:100%;font:inherit}.hint{color:#5b6372}
</style></head><body>
<h1>Trombón: ¿cuál se parece más a la real?</h1>
<p class="hint">En cada nota escucha primero la <b>toma real</b> y después <b>A</b> y <b>B</b>: dos versiones del modelo, en un
orden distinto en cada nota. Las tres están igualadas en volumen en la parte sostenida. Elige la que se parezca más a la real
en todo (el inicio, el color y el sonido sostenido). Si no notas diferencia entre A y B, elige <b>no noto diferencia</b>:
es una respuesta tan útil como las otras.</p>
<div id="blocks"></div>
<p><b>Comentario general</b> (opcional):</p><textarea id="gen"></textarea>
<p><button onclick="copyAll()">Copiar respuestas</button> <span id="ok" class="hint"></span></p>
<script>
const DATA = /*DATA*/;
const CH = [["A","A"],["B","B"],["igual","no noto diferencia"]];
const root = document.getElementById("blocks");
DATA.forEach((bl, b) => {
  const hd = document.createElement("h2"); hd.textContent = bl.title; root.appendChild(hd);
  bl.items.forEach((it, i) => {
    const d = document.createElement("div"); d.className = "note"; const id = b + "_" + i;
    let h = `<h3>${it.name}</h3><div class="row"><span class="lab">Toma real</span><audio controls preload="none" src="${it.real}"></audio></div>`;
    for (const s of ["A","B"]) h += `<div class="row"><span class="lab">${s}</span><audio controls preload="none" src="${it[s]}"></audio></div>`;
    h += `<div class="row q"><span class="lab">Más parecida a la real</span>` + CH.map(([v,t]) => `<label><input type="radio" name="p${id}" value="${t}"> ${t}</label>`).join("") + `</div>`;
    h += `<div class="row"><span class="lab">Nota</span><input type="text" id="c${id}" placeholder="opcional"></div>`;
    d.innerHTML = h; root.appendChild(d);
  });
});
function val(n){const e=document.querySelector(`input[name="${n}"]:checked`);return e?e.value:"sin respuesta";}
function copyAll(){
  const L = ["Escucha trombón a ciegas:"];
  DATA.forEach((bl,b)=>{ L.push(bl.title + ":"); bl.items.forEach((it,i)=>{ const id=b+"_"+i;
    const c = document.getElementById("c"+id).value.trim();
    L.push(`- ${it.name}: más parecida: ${val("p"+id)}` + (c ? ` (${c})` : "")); }); });
  const g = document.getElementById("gen").value.trim(); if (g) L.push("Comentario: " + g);
  const t = L.join("\\n");
  navigator.clipboard.writeText(t).then(()=>{document.getElementById("ok").textContent="Copiado.";},
    ()=>{const ta=document.createElement("textarea");ta.value=t;document.body.appendChild(ta);ta.select();document.execCommand("copy");ta.remove();document.getElementById("ok").textContent="Copiado.";});
}
</script></body></html>"""

if __name__ == "__main__":
    main(sys.argv[1:])
