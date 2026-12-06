"""The struck ride for the owner's ear: a page with the recording, the recorded tables (model 1)
and the struck plate (model 7) for each zone and stroke, the judges' numbers beside them, and a
blind ABX between the recording and the plate.

    python -I listen_ride.py <renders dir> <out dir> [--seed N] [--title "..."] [--bell-family]

`--bell-family` plays the bell rows from `ride-campana-*-modelo7f.wav`: the bell's own family of
modes (round 45, second pass) in place of the bow's modes driven as the bell zone's table says.

`<renders dir>` is `ride_listen_dump`'s output (`ride-<zone>-<stroke>-modelo{1,7}.wav`, float, the
kit's own left and right; `CANTUS_RIDE_DUMP=<dir> cargo test -p cantus-dsp ride_listen_dump --
--ignored`). The recordings are DRSKit's own takes of the same articulation (`Ride_tip` for the
bow, `Ride_shank_bell` for the bell, `Ride_rest` for the edge), soft, middle and hard by their own
peak, **both microphones summed** (the ride's close microphone and the overhead pair's mean) and
with DRSKit's fade - the last 22.5 % of every file, exactly linear - divided out and the file
stopped where it begins to bite (`research/cymbals-model7/README.md`, finding 1).

Every clip of a row is brought to **one loudness** (the RMS of its first two seconds) before it is
written: the question is the sound, not the level, and the owner's blind tests have always been
run so. The judge (`pair.py --plate --match --above 160`: third octaves per stretch to 8 s and to
16 kHz, the level taken out, the stand and the floor under 160 Hz left out) is run on each model
against its recording **before** the page exists, and its mean |d| is printed on it.

The ABX: for every row, X is the recording or the plate, drawn from `--seed`; the answers are on
the page behind a button, so the owner can check himself, and in `respuestas.txt` beside it.
"""
import html
import os
import random
import sys

import numpy as np
import soundfile as sf
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pair  # noqa: E402

ROOT = 'F:/projects/cantus-refs/tympanum/content/drskit-tympanum/Mics'
ZONES = [('arco', 'Ride_tip', 'el arco (la punta del palo)'),
         ('campana', 'Ride_shank_bell', 'la campana'),
         ('borde', 'Ride_rest', 'el borde')]
STROKES = [('suave', 0.2), ('medio', 0.55), ('fuerte', 1.0)]
SECONDS = 8.0


def takes(art):
    d = os.path.join(ROOT, 'Ride', art)
    return sorted(f[:-4] for f in os.listdir(d) if f.endswith('.wav'))


def read(art, mic, take):
    x, sr = sf.read(os.path.join(ROOT, mic, art, take + '.wav'), always_2d=True)
    return x, sr


def unfade(x):
    """DRSKit's fade divided out: `g(t) = min(1, (T - t) / 0.225 T)`, stopped at 0.9325 T."""
    n = len(x)
    t = np.arange(n) / n
    g = np.minimum(1.0, (1.0 - t) / 0.225)
    stop = int(0.9325 * n)
    return x[:stop] / g[:stop, None] if x.ndim == 2 else x[:stop] / g[:stop]


def recording(art, take):
    ride, sr = read(art, 'Ride', take)
    oh, sr2 = read(art, 'OH', take)
    assert sr == sr2
    n = min(len(ride), len(oh))
    mono = ride[:n, 0] + 0.5 * (oh[:n, 0] + oh[:n, 1])
    x = unfade(mono)
    return np.stack([x, x], axis=1), sr


def by_strength(art):
    ts = takes(art)
    peaks = []
    for t in ts:
        x, _ = read(art, 'Ride', t)
        peaks.append((float(np.max(np.abs(x))), t))
    peaks.sort()
    out = {}
    for name, q in STROKES:
        out[name] = peaks[min(len(peaks) - 1, int(round(q * (len(peaks) - 1))))][1]
    return out


def onset(x):
    e = np.abs(x.mean(axis=1))
    return int(np.argmax(e > 0.03 * e.max()))


def window(x, sr):
    a = max(onset(x) - 24, 0)
    return x[a:a + int(SECONDS * sr)]


def rms2(x, sr):
    s = x[:int(2.0 * sr)]
    return float(np.sqrt(np.mean(s ** 2))) + 1e-30


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    rdir, out = argv[0], argv[1]
    seed, title, family = 45, 'El ride golpeado (modelo 7) frente a la grabación', False
    i = 2
    while i < len(argv):
        if argv[i] == '--bell-family':
            family = True
        elif argv[i] == '--seed':
            i += 1
            seed = int(argv[i])
        elif argv[i] == '--title':
            i += 1
            title = argv[i]
        i += 1
    os.makedirs(out, exist_ok=True)
    rng = random.Random(seed)
    rows, answers = [], []
    for zone, art, label in ZONES:
        chosen = by_strength(art)
        for stroke, _ in STROKES:
            take = chosen[stroke]
            rec, sr = recording(art, take)
            rec = window(rec, sr)
            clips = {'grabado': (rec, sr)}
            for model in ('modelo1', 'modelo7'):
                # The bell's own family (round 45, second pass) is `modelo7f` in the renders.
                f = model + ('f' if family and zone == 'campana' and model == 'modelo7' else '')
                m, msr = sf.read(os.path.join(rdir, f'ride-{zone}-{stroke}-{f}.wav'), always_2d=True)
                clips[model] = (window(m, msr), msr)
            # One loudness a row, then one peak gain for the whole row so nothing clips.
            want = rms2(*clips['grabado'])
            for k, (x, s) in clips.items():
                clips[k] = (x * (want / rms2(x, s)), s)
            peak = max(float(np.max(np.abs(x))) for x, _ in clips.values())
            g = 0.89 / peak if peak > 0 else 1.0
            files = {}
            for k, (x, s) in clips.items():
                f = f'{zone}-{stroke}-{k}.wav'
                sf.write(os.path.join(out, f), x * g, s, subtype='PCM_24')
                files[k] = f
            judge = {}
            for model in ('modelo1', 'modelo7'):
                d = pair.compare(os.path.join(out, files['grabado']), os.path.join(out, files[model]),
                                 quiet=True, plate=True, match=True, above=160.0)
                judge[model] = float(np.nanmean(np.abs(d)))
            x_is = rng.choice(['A', 'B'])
            answers.append((zone, stroke, take, x_is))
            rows.append((zone, label, stroke, take, files, judge, x_is))
            print(f'{zone:8s} {stroke:7s} take {take}: model 1 {judge["modelo1"]:.2f} dB, '
                  f'model 7 {judge["modelo7"]:.2f} dB a cell')
    with open(os.path.join(out, 'respuestas.txt'), 'w', encoding='utf-8') as fh:
        for z, s, t, x in answers:
            fh.write(f'{z} {s} (toma {t}): X es {"la grabación" if x == "A" else "el modelo 7"}\n')
    write_page(out, title, rows)
    print(f'wrote {os.path.join(out, "index.html")}')
    return 0


PAGE_CSS = """
:root { --bg:#f6f5f2; --fg:#1d1d1f; --muted:#6b6b70; --card:#fff; --line:#dedcd6; --acc:#2d5bd7; }
@media (prefers-color-scheme: dark) { :root { --bg:#16171a; --fg:#ececee; --muted:#9a9aa2;
  --card:#202226; --line:#33353b; --acc:#7d9bff; } }
body { background:var(--bg); color:var(--fg); font:15px/1.5 system-ui, sans-serif; margin:0; }
main { max-width:980px; margin:0 auto; padding:24px 16px 64px; }
h1 { font-size:24px; margin:0 0 8px; } h2 { font-size:18px; margin:32px 0 8px; }
p.note { color:var(--muted); margin:4px 0 16px; }
.row { background:var(--card); border:1px solid var(--line); border-radius:10px; padding:12px 14px;
  margin:10px 0; }
.row h3 { font-size:15px; margin:0 0 8px; }
.cols { display:grid; grid-template-columns:repeat(auto-fit, minmax(240px, 1fr)); gap:10px; }
.cols div { display:flex; flex-direction:column; gap:4px; }
.lab { font-weight:600; } .num { color:var(--muted); font-size:13px; }
audio { width:100%; }
button { background:var(--acc); color:#fff; border:0; border-radius:6px; padding:8px 14px;
  font-size:14px; cursor:pointer; }
select { font-size:14px; padding:4px; }
.hidden { display:none; } .ans { font-weight:600; }
"""

PAGE_JS = """
function revealAnswers() {
  var items = document.querySelectorAll('.ans');
  var right = 0, asked = 0;
  for (var i = 0; i < items.length; i++) {
    items[i].classList.remove('hidden');
    var sel = document.getElementById('pick' + i);
    if (sel && sel.value) { asked++; if (sel.value === items[i].getAttribute('data-x')) { right++; } }
  }
  document.getElementById('score').textContent = asked ? ('Aciertos: ' + right + ' de ' + asked) : '';
}
"""


def write_page(out, title, rows):
    e = html.escape
    parts = [f'<!doctype html><html lang="es"><head><meta charset="utf-8">'
             f'<meta name="viewport" content="width=device-width, initial-scale=1">'
             f'<title>Ride golpeado</title><style>{PAGE_CSS}</style></head><body><main>',
             f'<h1>{e(title)}</h1>',
             '<p class="note">Cada fila: la grabación de DRSKit (micrófono del ride más el par de '
             'arriba, sin el fundido del archivo), el modelo 1 (las tablas grabadas, lo que suena por '
             'defecto) y el modelo 7 (la placa golpeada, experimental). Los tres al mismo volumen. '
             'El número es el juez (dB por celda, tercios de octava hasta 8 s y 16 kHz, sin el '
             'soporte bajo 160 Hz): menos es más parecido.</p>',
             '<h2>1. Escuchar</h2>']
    for zone, label, stroke, take, files, judge, _ in rows:
        parts.append(f'<div class="row"><h3>{e(label)} — golpe {e(stroke)} '
                     f'<span class="num">(toma {e(take)})</span></h3><div class="cols">')
        for k, name in (('grabado', 'Grabación'), ('modelo1', 'Modelo 1 · tablas'),
                        ('modelo7', 'Modelo 7 · placa golpeada')):
            num = '' if k == 'grabado' else f'<span class="num">juez {judge[k]:.2f} dB</span>'
            parts.append(f'<div><span class="lab">{name}</span>{num}'
                         f'<audio controls preload="none" src="{e(files[k])}"></audio></div>')
        parts.append('</div></div>')
    parts.append('<h2>2. Prueba ciega (ABX)</h2><p class="note">A es la grabación, B es el modelo 7; '
                 'X es uno de los dos. Elige cuál es X en cada fila y al final pulsa el botón.</p>')
    for i, (zone, label, stroke, take, files, judge, x_is) in enumerate(rows):
        x_file = files['grabado'] if x_is == 'A' else files['modelo7']
        parts.append(f'<div class="row"><h3>{e(label)} — golpe {e(stroke)}</h3><div class="cols">'
                     f'<div><span class="lab">A</span><audio controls preload="none" '
                     f'src="{e(files["grabado"])}"></audio></div>'
                     f'<div><span class="lab">B</span><audio controls preload="none" '
                     f'src="{e(files["modelo7"])}"></audio></div>'
                     f'<div><span class="lab">X</span><audio controls preload="none" '
                     f'src="{e(x_file)}"></audio>'
                     f'<select id="pick{i}"><option value="">X es…</option><option value="A">A</option>'
                     f'<option value="B">B</option></select>'
                     f'<span class="ans hidden" data-x="{x_is}">X era {x_is}</span></div></div></div>')
    parts.append('<p><button onclick="revealAnswers()">Ver respuestas</button> '
                 '<span id="score" class="ans"></span></p>')
    parts.append(f'<script>{PAGE_JS}</script></main></body></html>')
    with open(os.path.join(out, 'index.html'), 'w', encoding='utf-8') as fh:
        fh.write('\n'.join(parts))


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
