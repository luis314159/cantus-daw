"""Two versions of a piece against the recording, side by side, for the owner's ear: a page
with three columns — the recording, the voice as it stands, the voice as it would be — and a
blind test between the two versions only (the one question that matters when both are close
to the recording and the measurements disagree).

    python -I listen_abtest.py <out dir> <before dir> <after dir> "<title>" ["<label before>"
                               "<label after>"] ["<a note, HTML>"]

Both input folders are `listen_piece.py`'s output (`<label>-<stroke>-{grabado,modelo7}.wav`).
The recording is taken from the *after* folder and checked against the before one, so a page
cannot quietly compare two different takes.
"""
import os
import shutil
import subprocess
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
STROKES = [("suave", "suave"), ("medio", "medio"), ("fuerte", "fuerte"), ("figura", "una figura")]


def pairs(d):
    """{(label, stroke): (recorded, modelled)} for a listen_piece folder."""
    out = {}
    for f in sorted(os.listdir(d)):
        if f.endswith("-modelo7.wav"):
            stem = f[: -len("-modelo7.wav")]
            label, _, stroke = stem.rpartition("-")
            rec = os.path.join(d, stem + "-grabado.wav")
            if os.path.isfile(rec):
                out[label, stroke] = (rec, os.path.join(d, f))
    return out


def main(argv):
    if len(argv) < 5:
        print(__doc__)
        return 2
    out, before, after, title = argv[1], argv[2], argv[3], argv[4]
    lb = argv[5] if len(argv) > 5 else "como está"
    la = argv[6] if len(argv) > 6 else "como quedaría"
    note = argv[7] if len(argv) > 7 else ""
    b, a = pairs(before), pairs(after)
    keys = [k for k in a if k in b]
    if not keys:
        print("no pair is in both folders")
        return 1
    os.makedirs(out, exist_ok=True)
    rows, specs = [], []
    order = {s: i for i, (s, _) in enumerate(STROKES)}
    for label, stroke in sorted(keys, key=lambda k: (k[0], order.get(k[1], 9))):
        name = f"{label}-{stroke}"
        got = []
        for kind, src in (("grabado", a[label, stroke][0]), (lb, b[label, stroke][1]), (la, a[label, stroke][1])):
            tag = "grabado" if kind == "grabado" else ("antes" if kind == lb else "despues")
            dst = os.path.join(out, f"{name}-{tag}.wav")
            shutil.copyfile(src, dst)
            got.append(os.path.basename(dst))
        rows.append((label, dict(STROKES).get(stroke, stroke), got))
        specs.append(f"{name}={os.path.join(out, f'{name}-antes.wav')},{os.path.join(out, f'{name}-despues.wav')}")
    abx = os.path.join(out, "abx")
    subprocess.run(
        [sys.executable, "-I", os.path.join(ROOT, "tools", "listen", "abx_blind.py"), abx, "8"] + specs,
        check=False,
    )
    page(out, title, note, lb, la, rows)
    print("written", os.path.join(out, "escuchar.html"))
    return 0


def page(out, title, note, lb, la, rows):
    body = "\n".join(
        f"<tr><td><b>{label}</b><br><span class=sub>{what}</span></td>"
        + "".join(f'<td><audio controls preload=none src="{f}"></audio></td>' for f in files)
        + "</tr>"
        for label, what, files in rows
    )
    html = f"""<!doctype html>
<html lang="es"><meta charset="utf-8"><title>{title}</title>
<style>body{{font:16px/1.6 system-ui,sans-serif;max-width:1000px;margin:2em auto;padding:0 1em;
background:#14161a;color:#e6e6e6}}a{{color:#8ab4ff}}td,th{{padding:.5em .8em;text-align:left;
vertical-align:top;border-bottom:1px solid #2a2e36}}code{{background:#22252b;padding:0 .3em}}
h1{{margin-bottom:.2em}}.sub{{color:#9aa0aa}}audio{{width:250px}}</style>
<h1>{title}</h1>
<p class="sub">La grabación a la izquierda, y las dos versiones del modelo al lado. Cada par está
al mismo nivel que su grabación, así que lo que cambia es el sonido y no el volumen.</p>
{f'<p>{note}</p>' if note else ''}
<table><tr><th>golpe</th><th>grabado</th><th>{lb}</th><th>{la}</th></tr>
{body}
</table>
<h2>A ciegas, lo único que decide</h2>
<p>En <code>abx</code> hay 8 intentos por golpe entre <b>las dos versiones del modelo</b> (no
contra la grabación): A y B son las dos, X es una de ellas. Escribe en la hoja si X es A o B.
Si aciertas <b>menos de 6 de 8</b> en un golpe, para tu oído son el mismo sonido y decide la
medida; si las distingues, decide tu oído. La clave está en <code>abx/clave</code> — mírala
después de contestar.</p>
</html>
"""
    open(os.path.join(out, "escuchar.html"), "w", encoding="utf-8").write(html)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
