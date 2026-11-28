"""E1's listening kit: the struck kick (model 7, the Rust voice through rust.py) beside
DRSKit's recorded kick — single strokes at three strengths and a short figure, both
microphones summed as the recording's are, each pair at the same RMS — as `escuchar.html`
and a blind ABX (tools/listen/abx_blind.py: 4 trials an item, 16 in all).

    python -I listen_e1.py <mics dir> <params.json[:key]> <out dir>
"""
import sys, os, subprocess, shutil
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track, cells

SR = 48000
STROKES = [('suave', '03'), ('medio', '16'), ('fuerte', '29')]
FIGURE = [(0.0, '29'), (0.5, '16'), (0.75, '22'), (1.0, '29'), (1.5, '10'), (1.75, '16'), (2.0, '25'), (2.5, '29')]
ART = 'Kdrum_without_contact'


def recorded(root, take):
    xs = []
    for side, mic in head.REC.items():
        x, sr = sf.read(os.path.join(root, mic, ART, take + '.wav'), always_2d=True)
        x = x.mean(axis=1)
        if sr != SR:
            x = signal.resample_poly(x, SR, sr)
        xs.append(x)
    n = min(len(x) for x in xs)
    o = max(min(track.onset(x) for x in xs) - 48, 0)
    return xs[0][o:n], xs[1][o:n]


def speed(take, sp):
    """A take's stroke speed: the three fitted ones, log-interpolated over the take number."""
    return float(np.exp(np.interp(int(take), [3, 16, 29], np.log([sp['pp'], sp['mf'], sp['ff']]))))


def match(a, ref):
    return a * np.sqrt(np.mean(ref ** 2) / (np.mean(a ** 2) + 1e-30))


def write(path, x, peak):
    sf.write(path, x / peak * 10 ** (-1 / 20), SR, 'PCM_24')


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[3]
    p, sp = render_kick.params([sys.argv[2]])
    os.makedirs(out, exist_ok=True)
    # one gain a microphone, the same for every stroke: the hard stroke's level on each
    rb, rr = recorded(root, '29')
    o = rust.render(p, sp['ff'], 2.0)
    k = max(track.onset(o['batter']) - 48, 0)
    n = int(0.5 * SR)
    # (cells.py's gains: the judge's and the listener's files are the same sound)
    g = cells.gains(root, {'ff': {'batter': o['batter'][k:], 'resonant': o['resonant'][k:]}})
    gb, gr = g['batter'], g['resonant']

    def model(take, secs):
        o = rust.render(p, speed(take, sp), secs + 0.1)
        k = max(track.onset(o['batter']) - 48, 0)
        return (gb * o['batter'] + gr * o['resonant'])[k:k + int(secs * SR)]

    def real(take, secs):
        b, r = recorded(root, take)
        x = (b + r)[:int(secs * SR)]
        fade = int(0.05 * SR)
        x[-fade:] *= np.linspace(1, 0, fade)
        return x

    pairs = []
    for name, take in STROKES:
        a, b = real(take, 1.6), model(take, 1.6)
        b[-2400:] *= np.linspace(1, 0, 2400)
        pairs.append((name, a, match(b, a)))
    beat = 0.5
    fig = {}
    for kind, fn in (('real', real), ('modelo', model)):
        y = np.zeros(int((FIGURE[-1][0] * beat + 2.0) * SR))
        for t, take in FIGURE:
            x = fn(take, 1.6)
            at = int(t * beat * SR)
            y[at:at + len(x)] += x[:len(y) - at]
        fig[kind] = y
    pairs.append(('figura', fig['real'], match(fig['modelo'], fig['real'])))
    peak = max(max(np.abs(a).max(), np.abs(b).max()) for _, a, b in pairs)
    rows, specs = [], []
    for name, a, b in pairs:
        fa, fb = os.path.join(out, f'bombo-{name}-grabado.wav'), os.path.join(out, f'bombo-{name}-modelo7.wav')
        write(fa, a, peak); write(fb, b, peak)
        rows.append(f'<tr><td>{name}</td><td><audio controls preload="none" src="{os.path.basename(fa)}"></audio></td>'
                    f'<td><audio controls preload="none" src="{os.path.basename(fb)}"></audio></td></tr>')
        specs.append(f'{name}={fa},{fb}')
    abx = os.path.join(out, 'abx')
    shutil.rmtree(abx, ignore_errors=True)
    tool = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'listen', 'abx_blind.py')
    subprocess.run([sys.executable, '-I', tool, abx, '4'] + specs, check=True, stdin=subprocess.DEVNULL)
    open(os.path.join(out, 'escuchar.html'), 'w', encoding='utf-8').write(f'''<!doctype html>
<html lang="es"><meta charset="utf-8"><title>Tympanum, modelo 7 — E1: el bombo</title>
<style>body{{font:16px/1.5 system-ui,sans-serif;max-width:860px;margin:2em auto;padding:0 1em;background:#14161a;color:#e6e6e6}}
td,th{{padding:.4em .8em;text-align:left}}audio{{width:300px}}code{{background:#22252b;padding:0 .3em}}</style>
<h1>Tympanum, modelo 7 — entrega E1: el bombo</h1>
<p>A la izquierda, el bombo grabado de DRSKit (sus dos micrófonos sumados). A la derecha, el bombo
<b>generado</b> por el modelo 7: dos parches, el aire del casco y una maza de fieltro que choca; nada de la
grabación suena aquí, solo se midió contra ella. Cada par está a la misma sonoridad.</p>
<table><tr><th>golpe</th><th>grabado</th><th>modelo 7</th></tr>
{''.join(rows)}</table>
<h2>La prueba a ciegas</h2>
<p>En la carpeta <code>abx</code> hay 16 pruebas (4 por golpe). En cada una escucha <code>A</code>, <code>B</code> y
<code>X</code> y anota en <code>hoja.txt</code> si X es A o B, y cuál te suena más real. La clave está en
<code>abx/clave</code>: mírala solo al terminar. La entrega se da por buena si aciertas menos de 12 de 16.</p>
<h2>Lo que hay que saber</h2>
<ul>
<li>Es la segunda versión (28 nov). La primera sonaba a tarola: tenía un siseo de 400 Hz a 12 kHz y no tenía cuerpo;
ahora el parche batidor y el resonante suenan en sus modos largos (64 y 88 Hz), el clic dura lo que el de la grabación
y los agudos de después solo aparecen en los golpes fuertes, como en un bombo real.</li>
<li>En la grabación suenan también los toms por simpatía y la sala (un modo a 70 Hz); el modelo aún no los tiene (llegan con el kit, E5).</li>
</ul></html>''')
    print('written', out)
