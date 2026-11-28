"""A piece's listening files (the piece is `CANTUS_PIECE`): the struck model through the
Rust voice beside the recording — single strokes at three strengths and a short figure, the
piece's microphones summed as the recording's are, one gain a microphone for every stroke
(cells.py's), each pair then at the same RMS. Writes `<label>-<stroke>-{grabado,modelo7}.wav`
and prints the judge's table (pair.py) for every pair: read it before anyone listens.

    CANTUS_PIECE=tom1 python -I listen_piece.py <mics dir> <params.json[:key]> <out dir>

`listen_page.py <out dir> <title>` then makes the page and the blind test of everything in
the folder.
"""
import sys, os
import numpy as np, soundfile as sf
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render_kick, rust, track, cells, pair, piece

SR = 48000
NAMES = dict(pp='suave', mf='medio', ff='fuerte')
# a figure: (beat, stroke strength 0..1 between the soft and the hard take)
FIGURE = [(0.0, 1.0), (0.5, 0.5), (0.75, 0.75), (1.0, 1.0), (1.5, 0.3), (1.75, 0.5), (2.0, 0.85), (2.5, 1.0)]


def match(a, ref):
    return a * np.sqrt(np.mean(ref ** 2) / (np.mean(a ** 2) + 1e-30))


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[3]
    p, sp = render_kick.params([sys.argv[2]])
    os.makedirs(out, exist_ok=True)
    P = piece.CUR
    takes = dict(P.takes)
    lo, hi = int(takes['pp']), int(takes['ff'])
    model0 = cells.render(p, sp, 2.0)
    g = cells.gains(root, model0)

    def model(v, secs):
        o = rust.render(p, v, secs + 0.1)
        k = max(track.onset(o['batter']) - 24, 0)
        return sum(g[s] * o[s] for s in P.sides)[k:k + int(secs * SR)]

    def real(take, secs):
        r = cells.recorded(root, take)
        n = min(len(r[s]) for s in P.sides)
        x = sum(r[s][:n] for s in P.sides)[:int(secs * SR)].copy()
        fade = min(int(0.05 * SR), len(x))
        x[-fade:] *= np.linspace(1, 0, fade)
        return x

    def speed(u):
        """Between the soft and the hard stroke's speeds, through the mid one's."""
        return float(np.exp(np.interp(u, [0, 0.5, 1], np.log([sp['pp'], sp['mf'], sp['ff']]))))

    pairs = []
    for name, take in P.takes:
        a, b = real(take, 1.8), model(sp[name], 1.8)
        b = b[:len(a)]
        b[-2400:] *= np.linspace(1, 0, 2400)
        pairs.append((NAMES[name], a, match(b, a)))
    beat = 0.5
    fig = {}
    for kind in ('real', 'modelo'):
        y = np.zeros(int((FIGURE[-1][0] * beat + 2.2) * SR))
        for t, u in FIGURE:
            x = real(f'{round(lo + u * (hi - lo)):02d}', 1.8) if kind == 'real' else model(speed(u), 1.8)
            at = int(t * beat * SR)
            y[at:at + len(x)] += x[:len(y) - at]
        fig[kind] = y
    pairs.append(('figura', fig['real'], match(fig['modelo'], fig['real'])))
    peak = max(max(np.abs(a).max(), np.abs(b).max()) for _, a, b in pairs)
    label = P.label.replace(' ', '')
    worst = 0.0
    for name, a, b in pairs:
        fa, fb = os.path.join(out, f'{label}-{name}-grabado.wav'), os.path.join(out, f'{label}-{name}-modelo7.wav')
        for f, x in ((fa, a), (fb, b)):
            sf.write(f, x / peak * 10 ** (-1 / 20), SR, 'PCM_24')
        if name != 'figura':
            D = pair.compare(fa, fb)
            print(f'   mean |d| {np.nanmean(np.abs(D)):.1f} dB, worst {np.nanmax(np.abs(D)):.0f} dB')
            worst = max(worst, float(np.nanmax(np.abs(D))))
    print(f'written {out}; the worst cell of all: {worst:.0f} dB')
