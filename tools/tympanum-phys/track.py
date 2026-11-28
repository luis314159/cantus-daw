"""The low partials of a kick over time: ESPRIT on a 50-ms window stepped through the hit
(30-160 Hz), each window's four strongest partials as Hz:dB re the first window's strongest.
The glide and the level-dependent decay read off it; the same on a recorded take's two
microphones or on a prototype's renders.

    python -I track.py rec <mics dir> <take>         (both of DRSKit's kick microphones)
    python -I track.py npy <file.npy> [...]          (48 kHz renders)
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head

TIMES = (0, 10, 20, 30, 45, 60, 80, 100, 130, 160, 200, 250, 300, 400)


def esprit(x, order):
    n = len(x); L = n // 2
    H = np.lib.stride_tricks.sliding_window_view(x, n - L + 1)
    U, _, _ = np.linalg.svd(H.T, full_matrices=False)
    U = U[:, :order]
    return np.linalg.eigvals(np.linalg.lstsq(U[:-1], U[1:], rcond=None)[0])


def track(x, sr, times=TIMES, band=(30, 160)):
    """[(ms, [(Hz, dB), ...])]: `x` starts at the stroke; `band` the partials looked at (a kick's by default)."""
    x = x[:int(0.6 * sr)]
    x = signal.sosfiltfilt(signal.butter(4, list(band), 'bandpass', fs=sr, output='sos'), x)
    dec = int(sr // (5 * band[1]))
    y = signal.decimate(x, dec, ftype='fir', zero_phase=True); srd = sr / dec
    w = int(0.05 * srd)
    ref, rows = None, []
    for t0 in times:
        s = y[int(t0 * srd / 1000):int(t0 * srd / 1000) + w]
        if len(s) < w:
            break
        z = esprit(s, 8)
        f = np.angle(z) * srd / (2 * np.pi)
        k = (f > band[0] * 1.07) & (f < band[1] * 0.94) & (np.abs(z) < 1.05)
        z, f = z[k], f[k]
        if len(z) == 0:
            rows.append((t0, []))
            continue
        t = np.arange(len(s))
        B = np.hstack([z[None, :] ** t[:, None], np.conj(z)[None, :] ** t[:, None]])
        c = np.linalg.lstsq(B, s.astype(complex), rcond=None)[0]
        amp = 2 * np.abs(c[:len(z)]) * np.abs(z) ** (len(s) / 2)
        if ref is None:
            ref = amp.max()
        od = np.argsort(-amp)[:4]
        od = od[np.argsort(f[od])]
        rows.append((t0, [(float(f[i]), float(20 * np.log10(amp[i] / ref + 1e-12))) for i in od]))
    return rows


def show(title, rows):
    print(f'== {title}')
    for t0, ps in rows:
        print(f' {t0:4d} ms  ' + '  '.join(f'{f:6.1f}:{d:5.1f}' for f, d in ps))


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


if __name__ == '__main__':
    if sys.argv[1] == 'rec':
        root, take = sys.argv[2], sys.argv[3]
        xs = {}
        for side, mic in head.REC.items():
            x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
            xs[side] = x.mean(axis=1)
        o = min(onset(x) for x in xs.values())
        for side, x in xs.items():
            show(f'take {take}, the {side} side ({head.REC[side]})', track(x[o:], sr))
    else:
        for path in sys.argv[2:]:
            x = np.load(path)
            show(path, track(x[onset(x):], 48000))
