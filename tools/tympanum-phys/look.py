"""A first look at a recorded drum's takes: level, fundamental and its glide, the low
partials (frequency, T60), per-octave T30 and per-band peak time, mic by mic.

    python -I look.py <kit mics dir> <articulation> [mic ...]
"""
import sys, os, glob
import numpy as np, soundfile as sf
from scipy import signal


def load(p):
    x, sr = sf.read(p, always_2d=True)
    return x.mean(axis=1), sr


def onset(x, sr):
    e = np.abs(x)
    th = 0.05 * e.max()
    return int(np.argmax(e > th))


def f0_track(x, sr, lo=30, hi=200):
    """The strongest low partial's frequency in 40-ms windows (zero-padded FFT, parabolic)."""
    out = []
    n = int(0.08 * sr)
    for t0 in (0.0, 0.02, 0.05, 0.1, 0.2, 0.4):
        a = int(t0 * sr)
        s = x[a:a + n]
        if len(s) < n:
            break
        S = np.abs(np.fft.rfft(s * np.hanning(n), 1 << 18))
        f = np.fft.rfftfreq(1 << 18, 1 / sr)
        m = (f > lo) & (f < hi)
        k = np.argmax(S * m)
        out.append((t0, f[k]))
    return out


def partials(x, sr, fmax=1500, n=14):
    N = int(0.5 * sr)
    s = x[int(0.03 * sr):int(0.03 * sr) + N]
    S = 20 * np.log10(np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 18)) + 1e-12)
    f = np.fft.rfftfreq(1 << 18, 1 / sr)
    m = f < fmax
    pk, _ = signal.find_peaks(S[m], prominence=8, distance=int(4 / (f[1] - f[0])))
    pk = sorted(pk, key=lambda k: -S[k])[:n]
    top = S[pk[0]] if pk else 0
    return sorted((f[k], S[k] - top) for k in pk)


def band(x, sr, lo, hi):
    sos = signal.butter(4, [lo, min(hi, 0.45 * sr)], 'bandpass', fs=sr, output='sos')
    return signal.sosfilt(sos, x)


def t30(y, sr):
    e = np.cumsum((y ** 2)[::-1])[::-1]
    d = 10 * np.log10(e / e[0] + 1e-30)
    a = np.argmax(d < -5)
    b = np.argmax(d < -35)
    if b <= a:
        return float('nan')
    return 2 * (b - a) / sr * 1000


def peak_ms(y, sr):
    env = np.abs(signal.hilbert(y[:int(0.1 * sr)]))
    k = max(1, int(0.0005 * sr))
    env = np.convolve(env, np.ones(k) / k, 'same')
    return np.argmax(env) / sr * 1000


BANDS = [(40, 120), (120, 400), (400, 1500), (1500, 4000), (4000, 12000)]

root, art = sys.argv[1], sys.argv[2]
mics = sys.argv[3:] or sorted(os.listdir(root))
for mic in mics:
    files = sorted(glob.glob(os.path.join(root, mic, art, '*.wav')))
    if not files:
        continue
    print(f'== {mic}/{art}: {len(files)} takes')
    for p in (files[0], files[len(files) // 2], files[-1]):
        x, sr = load(p)
        o = onset(x, sr)
        x = x[max(0, o - int(0.002 * sr)):]
        rms = 20 * np.log10(np.sqrt(np.mean(x[:int(0.5 * sr)] ** 2)) + 1e-12)
        print(f' {os.path.basename(p)} sr {sr} len {len(x)/sr:.2f}s rms500 {rms:.1f} dB peak {20*np.log10(np.abs(x).max()+1e-12):.1f}')
        print('   f0(t):', ' '.join(f'{t*1000:.0f}ms:{f:.1f}' for t, f in f0_track(x, sr)))
        print('   partials:', ' '.join(f'{f:.0f}({a:.0f})' for f, a in partials(x, sr)))
        print('   T30 ms :', ' '.join(f'{lo}-{hi}:{t30(band(x, sr, lo, hi), sr):.0f}' for lo, hi in BANDS))
        print('   peak ms:', ' '.join(f'{lo}-{hi}:{peak_ms(band(x, sr, lo, hi), sr):.1f}' for lo, hi in BANDS))
