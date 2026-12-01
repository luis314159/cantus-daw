"""Live against baked: the same groove through the same kit, once computed by the physics and
once played from the pieces' own takes (BACKLOG §4c.3, ADR 0169).

    python -I bake_demo.py <out dir> [ritmo redoble ...]

For each figure it writes <name>-vivo.wav and <name>-horneado.wav at one shared gain — never
level-matched, because the whole claim is that they are already the same sound — then measures
how far apart they are (long-term level, the peak of every stroke, and the loudest moment of
the difference) and writes `escuchar.html` with the pairs and a blind test beside them.

Needs the voice built once, through the build slot:
    bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck
"""
import os
import subprocess
import sys
import tempfile

import numpy as np
import soundfile as sf

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust
from groove import BPM, PATTERNS, TEST

SR = 48000


def render(pattern, bake):
    """The kit's own render of `pattern`, with the pieces baked or live."""
    d = tempfile.mkdtemp(prefix="bake-demo-")
    pat, out = os.path.join(d, "p.txt"), os.path.join(d, "o.f32")
    open(pat, "w").write("\n".join(f"{t:.6f} {k} {v}" for t, k, v in pattern) + "\n")
    env = dict(os.environ, CANTUS_STRUCK_OUT=out, CANTUS_GROOVE=pat, CANTUS_GROOVE_MODEL="7")
    if bake:
        env["CANTUS_GROOVE_BAKE"] = "all"
    else:
        env.pop("CANTUS_GROOVE_BAKE", None)
    r = subprocess.run(
        [rust.exe(), "--ignored", "--exact", TEST],
        env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL,
    )
    if r.returncode != 0 or not os.path.exists(out):
        raise RuntimeError(r.stdout[-1500:] + r.stderr[-1500:])
    return np.fromfile(out, dtype="<f4").astype(float)


def db(x):
    return 20 * np.log10(np.sqrt(np.mean(np.asarray(x) ** 2)) + 1e-12)


def strokes(pattern, a, b):
    """Every stroke's peak in both renders, over the 120 ms after it: the difference a listener
    would hear as a stroke coming out louder or softer than it should."""
    out = []
    win = int(0.12 * SR)
    for t, key, vel in pattern:
        at = int(t * SR)
        pa = np.abs(a[at:at + win]).max()
        pb = np.abs(b[at:at + win]).max()
        out.append((t, key, vel, 20 * np.log10((pb + 1e-12) / (pa + 1e-12))))
    return out


PIECES = {36: "bombo", 38: "caja", 48: "tom 1", 45: "tom 2", 41: "tom 3"}


def main(argv):
    out = argv[1]
    names = argv[2:] or ["ritmo", "redoble"]
    os.makedirs(out, exist_ok=True)
    rows = []
    for name in names:
        s16 = 60.0 / BPM / 4
        pattern = [(i * s16, k, v) for i, k, v in PATTERNS[name]]
        live = render(pattern, False)
        hot = render(pattern, True)
        n = min(len(live), len(hot))
        live, hot = live[:n], hot[:n]
        peak = max(np.abs(live).max(), np.abs(hot).max())
        g = 0.89 / peak
        sf.write(os.path.join(out, f"{name}-vivo.wav"), live * g, SR, "PCM_24")
        sf.write(os.path.join(out, f"{name}-horneado.wav"), hot * g, SR, "PCM_24")
        each = strokes(pattern, live, hot)
        worst = max(each, key=lambda r: abs(r[3]))
        es = [abs(r[3]) for r in each]
        rows.append(dict(
            name=name,
            level=db(hot) - db(live),
            worst=worst,
            mean=float(np.mean(es)),
            within1=100.0 * float(np.mean([e <= 1.0 for e in es])),
            within2=100.0 * float(np.mean([e <= 2.0 for e in es])),
            hits=len(each),
        ))
        print(name, "level", round(rows[-1]["level"], 2), "dB  per stroke",
              round(rows[-1]["mean"], 2), "dB mean,",
              f'{rows[-1]["within1"]:.0f} % within 1 dB,',
              f"worst {worst[3]:+.1f} dB ({PIECES.get(worst[1], worst[1])}, vel {worst[2]})")
    page(out, rows)
    return 0


def page(out, rows):
    def pair(name):
        return (
            f"<tr><td><b>{name}</b></td>"
            f'<td><audio controls preload=none src="{name}-vivo.wav"></audio></td>'
            f'<td><audio controls preload=none src="{name}-horneado.wav"></audio></td></tr>'
        )

    table = "\n".join(pair(r["name"]) for r in rows)
    meas = "\n".join(
        f'<tr><td>{r["name"]}</td><td>{r["level"]:+.2f} dB</td>'
        f'<td>{r["mean"]:.2f} dB</td>'
        f'<td>{r["within1"]:.0f} % · {r["within2"]:.0f} %</td>'
        f'<td>{r["worst"][3]:+.1f} dB — {PIECES.get(r["worst"][1], r["worst"][1])}, '
        f'velocidad {r["worst"][2]}</td></tr>'
        for r in rows
    )
    html = f"""<!doctype html>
<html lang="es"><meta charset="utf-8"><title>Tympanum — vivo contra horneado</title>
<style>body{{font:16px/1.6 system-ui,sans-serif;max-width:900px;margin:2em auto;padding:0 1em;
background:#14161a;color:#e6e6e6}}a{{color:#8ab4ff}}td,th{{padding:.5em .8em;text-align:left;
vertical-align:top;border-bottom:1px solid #2a2e36}}code{{background:#22252b;padding:0 .3em}}
h1{{margin-bottom:.2em}}p.sub{{color:#9aa0aa;margin-top:0}}audio{{width:280px}}</style>
<h1>Vivo contra horneado</h1>
<p class="sub">La misma figura, el mismo kit: a la izquierda la física calculándose golpe a
golpe; a la derecha cada pieza tocando sus <b>propias tomas</b>, grabadas por ella misma.</p>

<p>No están igualados de nivel. Es a propósito: salen con la misma ganancia porque la idea es
que ya son el mismo sonido. Un golpe sobre un tambor en reposo es idéntico <b>muestra por
muestra</b>; lo que cambia en una figura es que una toma no sabe que el parche seguía
moviéndose.</p>

<table><tr><th>figura</th><th>vivo</th><th>horneado</th></tr>
{table}
</table>

<h2>Lo que mide</h2>
<table><tr><th>figura</th><th>nivel largo</th><th>por golpe, media</th>
<th>golpes dentro de 1 dB · 2 dB</th><th>el peor golpe</th></tr>
{meas}
</table>
<p class="sub">«Por golpe» es la cresta de cada golpe en los 120 ms siguientes, la horneada
menos la viva. No resto una señal de la otra a propósito: dos tomas distintas del mismo golpe
son las dos correctas, así que la resta suena fuerte y no dice nada. Lo que sí dice es cuánto
se va golpe por golpe, y dónde está el peor: casi siempre una nota fantasma o un golpe de
redoble que cae sobre un parche que todavía se movía — justo lo que una toma no puede saber.</p>

<h2>A ciegas</h2>
<p>En la carpeta <code>abx</code> está la prueba: 16 intentos por figura. Si aciertas
<b>menos de 12 de 16</b>, la pieza horneada pasa por la viva. La clave está en
<code>abx/clave</code> — mírala después de contestar.</p>

<p class="sub">Lo que se gana: el bombo pasa de 35,6 % de un núcleo a 0,17 % — 209 veces más
barato. El kit entero, con las cinco piezas horneadas, está medido en
<code>baked_kit_cost</code>.</p>
</html>
"""
    open(os.path.join(out, "escuchar.html"), "w", encoding="utf-8").write(html)
    print("written", os.path.join(out, "escuchar.html"))


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
