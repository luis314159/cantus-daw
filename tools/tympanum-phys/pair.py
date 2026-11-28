"""Two sound files against each other as the ear takes them: third octaves per stretch of
time (0-20, 20-100, 100-400, 400-1000 ms), the second less the first, each file from its
own onset and at the level it has. For a listening kit's pairs (recorded / modelled).

    python -I pair.py <recorded.wav> <model.wav> [...more pairs]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal

CS = 1000 * 2.0 ** (np.arange(-14, 12) / 3)
WINS = [(0, 20), (20, 100), (100, 400), (400, 1000)]


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def thirds(x, sr):
    out = []
    for a, b in WINS:
        s = x[int(a * sr / 1000):int(b * sr / 1000)]
        if len(s) < 64:
            out.append(np.full(len(CS), np.nan)); continue
        S = np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 17)) ** 2 / len(s)
        f = np.fft.rfftfreq(1 << 17, 1 / sr)
        out.append(np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in CS]))
    return np.array(out)


def compare(pa, pb, quiet=False):
    a, sr = sf.read(pa, always_2d=True); b, sr2 = sf.read(pb, always_2d=True)
    a, b = a.mean(axis=1), b.mean(axis=1)
    a, b = a[max(onset(a) - 24, 0):], b[max(onset(b) - 24, 0):]
    A, B = thirds(a, sr), thirds(b, sr2)
    floor = A.max() - 70
    D = np.where((A > floor) | (B > floor), B - A, np.nan)
    if not quiet:
        print(f'== {os.path.basename(pb)} less {os.path.basename(pa)} (dB; blank: both under -70 dB re the top)')
        print('     ms   ' + ' '.join(f'{c:4.0f}' if c < 1000 else f'{c / 1000:3.1f}k' for c in CS))
        for (w0, w1), d in zip(WINS, D):
            print(f' {w0:4d}-{w1:<4d} ' + ' '.join('    ' if np.isnan(x) else f'{x:+4.0f}' for x in d))
    return D


if __name__ == '__main__':
    for pa, pb in zip(sys.argv[1::2], sys.argv[2::2]):
        compare(pa, pb)
