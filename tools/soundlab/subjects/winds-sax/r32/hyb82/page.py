"""hyb82 page: the blind A/B page (Spanish) and its key (outside the page folder).

Each clip is matched to -23 LUFS integrated (BS.1770, soundlab.loudness) and turned down if
its sample peak would pass -1 dBFS (said in the key). Sides and order are drawn with a fixed
seed; the key goes to hyb82/key.json, never into page/.
"""
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29/hyb82")
import json  # noqa: E402

import numpy as np  # noqa: E402

import hyblib as H  # noqa: E402

TARGET = -23.0
# (what is pitted, note tag, version X, version Y): X is the hybrid, Y the control (0)
PLAN = json.loads((H.W / "plan.json").read_text(encoding="utf-8"))
PAGE = H.W / "page"
PAGE.mkdir(exist_ok=True)
for f in PAGE.glob("*"):
    f.unlink()

rng = np.random.default_rng(8282)
order = rng.permutation(len(PLAN))
key = {"note": "hyb82 blind A/B; A/B sides and order drawn with seed 8282; clips at -23 LUFS integrated", "trials": []}


def level(y):
    L = H.loudness.lufs(y, H.SR)
    z = y * 10 ** ((TARGET - L) / 20)
    pk = float(np.max(np.abs(z)))
    note = None
    if pk > 10 ** (-1 / 20):
        z *= 10 ** (-1 / 20) / pk
        note = f"bajado {20 * np.log10(pk) + 1:.1f} dB (pico)"
    return z, round(float(H.loudness.lufs(z, H.SR)), 2), note


for n, i in enumerate(order, start=1):
    what, tag, vx, vy = PLAN[i]
    swap = bool(rng.integers(0, 2))
    sides = (vy, vx) if swap else (vx, vy)
    ent = {"trial": n, "what": what, "note": tag, "A": sides[0], "B": sides[1], "files": {}}
    for side, ver in zip(("a", "b"), sides):
        y, _ = H.audio.read(H.W / "wav" / tag / f"{ver}.wav", H.SR, channels=1)
        z, L, note = level(y[:, 0])
        fn = f"t{n}{side}.wav"
        H.audio.write(PAGE / fn, z, H.SR)
        ent["files"][fn] = {"version": ver, "lufs": L, "peak_dbfs": round(float(20 * np.log10(np.max(np.abs(z)))), 2), "note": note}
    key["trials"].append(ent)
(H.W / "key.json").write_text(json.dumps(key, indent=1), encoding="utf-8")

blocks = []
for n in range(1, len(PLAN) + 1):
    blocks.append(f"""  <section class="t">
    <h2>Prueba {n}</h2>
    <div class="pair">
      <div><span class="lab">A</span><audio controls preload="auto" src="t{n}a.wav"></audio></div>
      <div><span class="lab">B</span><audio controls preload="auto" src="t{n}b.wav"></audio></div>
    </div>
    <p class="q">¿Cuál suena más a un saxo real?</p>
    <div class="ans">
      <label><input type="radio" name="t{n}" value="A"> A</label>
      <label><input type="radio" name="t{n}" value="B"> B</label>
      <label><input type="radio" name="t{n}" value="="> Igual</label>
    </div>
  </section>""")

html = """<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Escucha a ciegas</title>
<style>
  body { font-family: system-ui, sans-serif; max-width: 760px; margin: 2em auto; padding: 0 1em; color: #222; background: #fafafa; }
  h1 { font-size: 1.4em; }
  .t { background: #fff; border: 1px solid #ddd; border-radius: 8px; padding: 0.8em 1.2em; margin: 1em 0; }
  .t h2 { font-size: 1.05em; margin: 0.2em 0 0.6em; }
  .pair div { display: flex; align-items: center; gap: 0.8em; margin: 0.3em 0; }
  .lab { font-weight: bold; width: 1.2em; }
  audio { width: 100%; max-width: 520px; }
  .q { margin: 0.6em 0 0.3em; }
  .ans label { margin-right: 1.6em; cursor: pointer; }
  #out { width: 100%; font-family: monospace; margin-top: 0.6em; }
  button { font-size: 1em; padding: 0.5em 1.2em; }
</style>
</head>
<body>
  <h1>Escucha a ciegas: saxo</h1>
  <p>Ocho pruebas. En cada una, A y B son la misma nota con el mismo volumen. Escucha las dos (mejor con auriculares)
  y elige la que suene más a un saxo real. Si no notas diferencia, elige «Igual».</p>
""" + "\n".join(blocks) + """
  <p><button id="copy">Copiar respuestas</button> <span id="ok"></span></p>
  <input id="out" readonly>
<script>
  const N = """ + str(len(PLAN)) + """;
  function answers() {
    let s = "hyb82";
    for (let i = 1; i <= N; i++) {
      const c = document.querySelector('input[name="t' + i + '"]:checked');
      s += " " + i + (c ? c.value : "-");
    }
    return s;
  }
  document.getElementById("copy").addEventListener("click", async () => {
    const s = answers();
    const out = document.getElementById("out");
    out.value = s;
    let done = false;
    try { await navigator.clipboard.writeText(s); done = true; } catch (e) {}
    if (!done) { out.select(); try { done = document.execCommand("copy"); } catch (e) {} }
    document.getElementById("ok").textContent = done ? "Copiado." : "Selecciona el texto de abajo y cópialo.";
  });
  // one clip at a time
  document.addEventListener("play", e => {
    document.querySelectorAll("audio").forEach(a => { if (a !== e.target) a.pause(); });
  }, true);
</script>
</body>
</html>
"""
(PAGE / "index.html").write_text(html, encoding="utf-8")
print(json.dumps(key, indent=1))
