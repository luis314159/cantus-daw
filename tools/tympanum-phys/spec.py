"""See it: the recording's and the model's spectrograms side by side and their difference,
per microphone and stroke (constant-Q-like: a short window above 1 kHz, a long one below),
level-matched over the first 600 ms. What third octaves over 600 ms cannot show — when a
band sounds — shows here.

    python -I spec.py <mics dir> <params.json[:key]> <out.png> [name=value ...]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track

TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
SR = 48000
FS = np.geomspace(30, 16000, 110)
TS = np.arange(-0.01, 0.8, 0.004)


def cq(x, sr):
    """Band levels (dB) on FS × TS: each band a complex Morlet-like window of 6 cycles
    (at least 4 ms, at most 120 ms)."""
    out = np.empty((len(FS), len(TS)))
    pad = int(0.2 * sr)
    x = np.concatenate([np.zeros(pad), x, np.zeros(pad)])
    for i, f in enumerate(FS):
        n = int(np.clip(6 / f, 0.004, 0.12) * sr) | 1
        w = np.hanning(n) * np.exp(2j * np.pi * f * (np.arange(n) - n // 2) / sr)
        w /= np.hanning(n).sum()
        y = np.abs(signal.fftconvolve(x, w, 'same'))
        k = (pad + TS * sr).astype(int)
        out[i] = 20 * np.log10(y[k] + 1e-12)
    return out


def recorded(root, take):
    xs = {}
    for side, mic in head.REC.items():
        x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
        x = x.mean(axis=1)
        if sr != SR:
            x = signal.resample_poly(x, SR, sr)
        xs[side] = x
    o = min(track.onset(x) for x in xs.values())
    return {s: x[max(o - int(0.02 * SR), 0):] for s, x in xs.items()}, min(o, int(0.02 * SR))


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[3]
    p, sp = render_kick.params([sys.argv[2]] + sys.argv[4:])
    fig, ax = plt.subplots(6, 3, figsize=(15, 22), constrained_layout=True)
    row = 0
    for name, take in TAKES:
        o = rust.render(p, sp[name], 1.2)
        k = track.onset(o['batter'])
        rec, ro = recorded(root, take)
        for side in ('batter', 'resonant'):
            m = np.concatenate([np.zeros(int(0.02 * SR)), o[side][max(k, 0):]])
            r = np.concatenate([np.zeros(int(0.02 * SR) - ro), rec[side]])
            n = int(0.62 * SR)
            g = np.sqrt(np.sum(r[:n] ** 2) / np.sum(m[:n] ** 2))
            A, B = cq(r, SR), cq(m * g, SR)
            top = A.max()
            T = (TS - 0.01) * 1000
            for j, (Z, title, kw) in enumerate((
                    (A - top, f'{name} {side}: recording', dict(vmin=-80, vmax=0, cmap='magma')),
                    (B - top, 'model 7', dict(vmin=-80, vmax=0, cmap='magma')),
                    (np.where(np.maximum(A, B) - top > -70, B - A, 0), 'model − recording (where either is above −70 dB)',
                     dict(vmin=-20, vmax=20, cmap='RdBu_r')))):
                a = ax[row, j]
                im = a.pcolormesh(T, FS, Z, shading='auto', **kw)
                a.set_yscale('log'); a.set_title(title, fontsize=9)
                a.set_yticks([50, 100, 200, 500, 1000, 2000, 5000, 10000]); a.set_yticklabels(['50', '100', '200', '500', '1k', '2k', '5k', '10k'])
                if j != 1:
                    fig.colorbar(im, ax=a, fraction=0.03)
            row += 1
    fig.savefig(out, dpi=70)
    print('wrote', out)
