"""The model against the recording as the ear takes them: third octaves per stretch of time
(0-20, 20-100, 100-400, 400-1000 ms) at three strokes, on each microphone and on the two
summed (what a listener is given), the model less the recording in dB. One gain a
microphone for all three strokes (the level law counts), set on the hard stroke's first
100 ms under 200 Hz.

    python -I cells.py <mics dir> <params.json[:key]> [--mics] [name=value ...]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track, pair

TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
SR = 48000
_REC = {}
_RT = {}


def recorded(root, take):
    if (root, take) not in _REC:
        xs = {}
        for side, mic in head.REC.items():
            x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
            x = x.mean(axis=1)
            xs[side] = signal.resample_poly(x, SR, sr) if sr != SR else x
        o = max(min(track.onset(x) for x in xs.values()) - 24, 0)
        n = min(len(x) for x in xs.values())
        _REC[root, take] = {s: x[o:n] for s, x in xs.items()}
    return _REC[root, take]


def low(x):
    sos = signal.butter(4, [35, 200], 'bandpass', fs=SR, output='sos')
    return np.sum(signal.sosfilt(sos, x[:int(0.1 * SR)]) ** 2)


def render(p, sp, seconds=1.1):
    out = {}
    rust.render(p, sp['pp'], 0.001)        # the voice's own copy, made once before the threads
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(3) as ex:
        rs = list(ex.map(lambda n: rust.render(p, sp[n], seconds), [n for n, _ in TAKES]))
    for (name, _), o in zip(TAKES, rs):
        k = max(track.onset(o['batter']) - 24, 0)
        out[name] = {s: o[s][k:] for s in ('batter', 'resonant')}
        out[name]['force'] = o['force'][k:]
        out[name]['power'] = o['power'][k:]
    return out


def gains(root, model):
    rec = recorded(root, '29')
    return {s: np.sqrt(low(rec[s]) / low(model['ff'][s])) for s in ('batter', 'resonant')}


def tables(root, model, g=None):
    """{(take, what): (model dB [window, band], recording dB)} for what in batter, resonant, mix."""
    g = g or gains(root, model)
    out = {}
    for name, take in TAKES:
        rec = recorded(root, take)
        m = {s: g[s] * model[name][s] for s in ('batter', 'resonant')}
        n = min(len(m['batter']), len(rec['batter']), int(1.05 * SR))
        sig = dict(batter=(m['batter'], rec['batter']), resonant=(m['resonant'], rec['resonant']),
                   mix=(m['batter'][:n] + m['resonant'][:n], rec['batter'][:n] + rec['resonant'][:n]))
        for what, (a, b) in sig.items():
            if (root, take, what) not in _RT:
                _RT[root, take, what] = pair.thirds(b, SR)
            out[name, what] = (pair.thirds(a, SR), _RT[root, take, what])
    return out


def diff(M, R, depth=60):
    """Model less recording where either stands within `depth` dB of the recording's top."""
    floor = R[np.isfinite(R)].max() - depth
    return np.where((M > floor) | (R > floor), np.maximum(M, floor) - np.maximum(R, floor), np.nan)


def show(t, whats=('mix',)):
    tot = []
    for what in whats:
        for name, _ in TAKES:
            M, R = t[name, what]
            D = diff(M, R)
            tot.append(np.nanmean(np.abs(D)))
            print(f'== {name}, {what}: model less recording, dB (mean |d| {tot[-1]:.1f})')
            print('     ms   ' + ' '.join(f'{c:4.0f}' if c < 1000 else f'{c / 1000:3.1f}k' for c in pair.CS))
            for (w0, w1), d in zip(pair.WINS, D):
                print(f' {w0:4d}-{w1:<4d} ' + ' '.join('    ' if np.isnan(x) else f'{x:+4.0f}' for x in d))
    print(f'mean |d| over all: {np.mean(tot):.2f} dB')


if __name__ == '__main__':
    args = sys.argv[2:]
    mics = '--mics' in args
    args = [a for a in args if a != '--mics']
    p, sp = render_kick.params(args)
    t = tables(sys.argv[1], render(p, sp))
    show(t, ('batter', 'resonant', 'mix') if mics else ('mix',))
