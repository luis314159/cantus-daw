"""**The same note, four dynamics, one loudness** — the owner's page for round 44's finding.

The defect the law measured is a timbre one, and level hides it: Chorda's soft note is 13 to 18 dB
brighter than a real piano's *at the same loudness* (`docs/round44/piano-dynamic-law.md`). So every
clip here is brought to one loudness (BS.1770, −20 LUFS, the lab's own `heard.lufs`), which throws
away exactly the cue that is not in question and leaves the one that is.

What to listen for, going down each column: on a real piano the soft note is a **different colour**,
not the loud one turned down — rounder, with the hammer's edge gone. If a column's four clips sound
like one sound at four volumes, that is the defect.

    python -I pp_page.py <out dir> [--lab <renders>] [--src base,fs2,...]

The real pianos are read from their own files, at the layer the velocity would choose; the engine's
sources from the velocity sweep each tag rendered.
"""
import html
import os
import sys

import numpy as np
import soundfile as sf

sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import labpaths                                                             # noqa: E402
from heard import lufs                                                      # noqa: E402

sys.path.insert(0, os.path.join(labpaths.REPO, 'tools', 'sound-refs'))
import cantus_paths                                                         # noqa: E402

sys.path.insert(0, os.path.join(labpaths.REPO, 'tools', 'chorda-voicing'))
import piano_law                                                            # noqa: E402

NOTES = ['C2', 'C4']
# The velocity, and the layer Salamander's sfz chooses for it (`lovel`/`hivel` in its own file).
RUNGS = [(40, 4), (70, 9), (100, 13), (127, 16)]
HELD = 2.6
TARGET = -20.0
# Label, folder, and a **slug of its own**: two columns that shorten to one name would write
# one file and the page would play it twice (and on Windows `Salamander` and the engine's
# `salamander` are the same file name). Every column names its own clips.
REAL = [('bitKlavier, barra del piano', 'bitklavier-grand-piano-bar', 'bitk-bar'),
        ('bitKlavier, ORTF de escenario', 'bitklavier-grand-stage-lid-ortf', 'bitk-ortf'),
        ('Salamander, sus archivos', 'salamander-grand-piano/samples', 'salam-files')]
WHAT = {
    'C2': 'El bajo, donde la ley del piano es más empinada (2,8 a 3,3) y Chorda la más plana.',
    'C4': 'El do central. A 20 dB por debajo de su propio ff, Chorda está 13 a 18 dB más '
          'brillante que cualquiera de los dos pianos reales a la misma sonoridad.',
}


def norm(x, sr):
    """One loudness for every clip, with a 30 ms fade out and no clipping."""
    x = np.asarray(x, float)
    if x.ndim == 1:
        x = x[:, None]
    f = int(0.03 * sr)
    x = x.copy()
    x[-f:] *= np.linspace(1, 0, f)[:, None]
    g = TARGET - lufs(x)
    y = x * 10 ** (g / 20)
    y *= 10 ** ((TARGET - lufs(y)) / 20)
    peak = np.abs(y).max()
    if peak > 10 ** (-1.0 / 20):
        y *= 10 ** (-1.0 / 20) / peak
    return y, sr


def real_clip(rel, note, layer):
    fs = dict(piano_law.layers(str(cantus_paths.refs('piano/content', *rel.split('/'))), note))
    if layer not in fs:
        return None
    x, sr = sf.read(fs[layer], dtype='float64', always_2d=True)
    i = int(np.argmax(np.abs(x).max(axis=1) > 0.03 * np.abs(x).max()))
    return norm(x[i:i + int(HELD * sr)], sr)


def engine_clip(lab, src, note, vel):
    p = piano_law.sweep_path(src) if lab is None else os.path.join(
        lab, 'wav', src, 'vsweep.wav')
    if not os.path.exists(p):
        return None
    x, sr = sf.read(p, dtype='float64', always_2d=True)
    i = piano_law.SWEEP_KEYS.index(piano_law.KEY_OF[note])
    j = piano_law.SWEEP_VELS.index(vel)
    at = (i * len(piano_law.SWEEP_VELS) + j) * piano_law.EVERY
    return norm(x[int(at * sr):int((at + HELD) * sr)], sr)


PAGE = """<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<title>Chorda: la misma nota, cuatro dinámicas, una sonoridad</title>
<style>
 body{{font:15px/1.6 system-ui,Segoe UI,sans-serif;max-width:1100px;margin:2rem auto;padding:0 16px;
      background:#15181c;color:#e8e6e3}}
 h1{{font-size:1.5rem;margin:0 0 .3rem}} h2{{font-size:1.15rem;margin:2.2rem 0 .2rem;color:#cfe3ff}}
 p{{color:#bfc5cc;max-width:76ch}} b{{color:#fff}}
 table{{border-collapse:collapse;width:100%;margin:.8rem 0 0}}
 th,td{{border-bottom:1px solid #2a2f36;padding:.45rem .5rem;text-align:left;vertical-align:middle}}
 th{{color:#9fb3c8;font-weight:600;font-size:.86rem}}
 td.v{{color:#fff;font-variant-numeric:tabular-nums;white-space:nowrap}}
 audio{{width:200px;height:30px}}
 .note{{color:#8d97a3;font-size:.86rem}}
</style></head><body>
<h1>La misma nota, cuatro dinámicas, una sonoridad</h1>
<p>Cada recorte está llevado a la <b>misma sonoridad</b> (BS.1770, −20 LUFS), así que la
diferencia de volumen — que no está en cuestión — no se oye, y queda sólo el
<b>color</b>, que sí lo está.</p>
<p><b>Qué escuchar, bajando por una columna:</b> en un piano real la nota suave es un
<i>color distinto</i>, no la fuerte con el volumen bajado — más redonda, sin el filo del
macillo. Si las cuatro de una columna suenan a un mismo sonido a cuatro volúmenes, ese es el
defecto. Los tres pianos de cola son la referencia, cada uno en sus propios archivos;
<b>base</b> es Chorda tal como va hoy; <b>fs2</b> y <b>cand</b> son Chorda con mandos que ya
existen y viajan sin usar — <code>felt_soft=0,2</code> (fieltro más blando sólo en los
golpes suaves, el ff intacto a la décima de decibelio) y, en <b>cand</b>, además
<code>vmin=1,9</code> (el macillo más lento algo más rápido, para que el rango
dinámico no se ensanche de más).</p>
<p class="note">Nada de esto está en el producto: es una medición y una propuesta, sin
afinar por los filtros del laboratorio ni por tu oído.</p>
{rows}
</body></html>
"""


def main():
    args = list(sys.argv[1:])
    lab, srcs = None, ['salamander', 'base', 'fs2']
    for flag in ('--lab', '--src'):
        if flag in args:
            i = args.index(flag)
            if flag == '--lab':
                lab = args[i + 1]
            else:
                srcs = args[i + 1].split(',')
            del args[i:i + 2]
    out = args[0]
    os.makedirs(out, exist_ok=True)
    cols = [(n, 'real', r, s) for n, r, s in REAL] \
        + [(s, 'engine', s, 'eng-' + s) for s in srcs]
    slugs = [c[3] for c in cols]
    assert len(set(s.lower() for s in slugs)) == len(slugs), 'two columns share a file name'
    body = []
    for note in NOTES:
        body.append('<h2>%s</h2><p>%s</p><table><tr><th>velocidad</th>%s</tr>'
                    % (note, html.escape(WHAT[note]),
                       ''.join('<th>%s</th>' % html.escape(n) for n, _, _, _ in cols)))
        for vel, layer in RUNGS:
            cells = []
            for name, kind, ref, slug in cols:
                got = real_clip(ref, note, layer) if kind == 'real' \
                    else engine_clip(lab, ref, note, vel)
                if not got:
                    cells.append('<td class="note">—</td>')
                    continue
                y, sr = got
                fn = '%s-v%d-%s.wav' % (note, vel, slug)
                sf.write(os.path.join(out, fn), y, sr, subtype='PCM_16')
                cells.append('<td><audio controls preload="none" src="%s"></audio></td>'
                             % html.escape(fn))
            body.append('<tr><td class="v">%d<br><span class="note">capa %d</span></td>%s</tr>'
                        % (vel, layer, ''.join(cells)))
        body.append('</table>')
    page = os.path.join(out, 'escuchar.html')
    with open(page, 'w', encoding='utf-8') as f:
        f.write(PAGE.format(rows='\n'.join(body)))
    print(page)


if __name__ == '__main__':
    main()
