"""A prototype's hit beside a recorded one: third octaves (level-matched over 40 Hz-16 kHz),
the fundamental's track, T30 and peak time per band.

    python -I compare.py <proto.npy|wav> <recorded.wav> [seconds]
"""
import sys
import numpy as np, soundfile as sf
from scipy import signal

BANDS = [(40, 120), (120, 400), (400, 1500), (1500, 4000), (4000, 12000)]


def load(p):
    if p.endswith('.npy'):
        return np.load(p), 48000
    x, sr = sf.read(p, always_2d=True)
    return x.mean(axis=1), sr


def trim(x, sr):
    e = np.abs(x)
    o = int(np.argmax(e > 0.03 * e.max()))
    return x[max(0, o - int(0.001 * sr)):]


def thirds(x, sr, secs):
    x = x[:int(secs * sr)]
    S = np.abs(np.fft.rfft(x, 1 << 17)) ** 2
    f = np.fft.rfftfreq(1 << 17, 1 / sr)
    cs = 1000 * 2.0 ** (np.arange(-15, 13) / 3)
    return cs, np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in cs])


def band(x, sr, lo, hi):
    return signal.sosfilt(signal.butter(4, [lo, min(hi, 0.45 * sr)], 'bandpass', fs=sr, output='sos'), x)


def t30(y, sr):
    e = np.cumsum((y ** 2)[::-1])[::-1]
    d = 10 * np.log10(e / e[0] + 1e-30)
    a, b = np.argmax(d < -5), np.argmax(d < -35)
    return 2 * (b - a) / sr * 1000 if b > a else float('nan')


def peak_ms(y, sr):
    env = np.abs(signal.hilbert(y[:int(0.1 * sr)]))
    k = max(1, int(0.0005 * sr))
    return np.argmax(np.convolve(env, np.ones(k) / k, 'same')) / sr * 1000


def f0s(x, sr):
    out = []
    n = int(0.08 * sr)
    for t0 in (0.0, 0.02, 0.05, 0.1, 0.2, 0.4):
        s = x[int(t0 * sr):int(t0 * sr) + n]
        if len(s) < n:
            break
        S = np.abs(np.fft.rfft(s * np.hanning(n), 1 << 18))
        f = np.fft.rfftfreq(1 << 18, 1 / sr)
        m = (f > 30) & (f < 140)
        out.append(f[np.argmax(S * m)])
    return out


secs = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
(a, sa), (b, sb) = load(sys.argv[1]), load(sys.argv[2])
a, b = trim(a, sa), trim(b, sb)
cs, ta = thirds(a, sa, secs)
_, tb = thirds(b, sb, secs)
m = (cs >= 40) & (cs <= 16000)
ta = ta - 10 * np.log10(np.sum(10 ** (ta[m] / 10)))
tb = tb - 10 * np.log10(np.sum(10 ** (tb[m] / 10)))
print('thirds, model - recording (dB):')
print('  ' + ' '.join(f'{c:.0f}:{d:+.0f}' for c, d in zip(cs[m], (ta - tb)[m])))
print('f0 track model:', ' '.join(f'{f:.1f}' for f in f0s(a, sa)))
print('f0 track rec  :', ' '.join(f'{f:.1f}' for f in f0s(b, sb)))
for nm, x, sr in (('model', a, sa), ('rec  ', b, sb)):
    print(nm, 'T30:', ' '.join(f'{t30(band(x, sr, lo, hi), sr):.0f}' for lo, hi in BANDS),
          '| peak ms:', ' '.join(f'{peak_ms(band(x, sr, lo, hi), sr):.1f}' for lo, hi in BANDS))
