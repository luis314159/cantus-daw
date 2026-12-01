"""**How much of a cymbal is not its modes**: the broadband floor between the partials, measured.

A plate of pure decaying sinusoids sounds synthetic however good its mode set is, and this is the
measurement that says why and how much. The statistic is the crash study's own - the standard
deviation of `10 log10 |X|^2` in narrow cells of the late spectrum, which is **5.57 dB** for a
dense complex-Gaussian field and rises as a field becomes resolvable into separate lines.

    python -I plate_field.py <file.wav> [more.wav ...] [--win 0.8,3.8] [--cell 50]
                             [--calibrate] [--spacing 22.86] [--t60 13]

Round 43 measured this ride's late spectrum at **9-10.5 dB** a cell and its own render at
**20-23**, and then found by sweeping the model's knobs that nothing in a modal bank can close
that: no density (x4 the Weyl count moves it 4 dB), no level or decay scatter, no split, no
shorter decay. A sum of pure lines read through a 3 s window puts its energy in a handful of
0.33 Hz bins of a 150-bin cell, and that is a 25 dB sd whatever the modes do.

What does close it is a broadband floor **24-30 dB under the partials**, decaying with them -
nearly nothing to hear on its own, decisive as a texture. `--calibrate` prints that curve (the
statistic against the floor's level) so a file's reading can be turned into an implied floor, and
the implied floor **rises with frequency**, which is the signature of an energy cascade.

The honest caveat: the statistic also falls if the lines are *broadened* rather than joined by
noise - by a wandering frequency, or by being continuously fed. This tool measures that the
energy is between the lines; it does not say by which of those it got there. Both are the chain.
"""
import sys

import numpy as np
import soundfile as sf
from scipy import signal

BANDS = [(200, 400), (400, 800), (800, 1600), (1600, 3200), (3200, 6400), (6400, 12800)]
DENSE = 5.57


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def sd_of(x, sr, win, cell):
    a, b = int(win[0] * sr), int(win[1] * sr)
    b = min(b, len(x))
    seg = x[a:b]
    if len(seg) < sr // 2:
        return None
    n = 1 << 19
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n)) ** 2
    f = np.fft.rfftfreq(n, 1 / sr)
    out = []
    for lo, hi in BANDS:
        sds = []
        c = lo
        while c < hi:
            m = (f >= c) & (f < c + cell)
            if m.sum() > 20:
                sds.append(float((10 * np.log10(S[m] + 1e-30)).std()))
            c += cell
        out.append(float(np.median(sds)) if sds else float('nan'))
    return out


def calibrate(spacing, split, t60, scatter, cell, seed=7):
    """The statistic against a broadband floor's level, on a synthetic band of the model's own
    shape. Returns [(dB under the modal sum, sd)] ascending in level."""
    sr = 48000.0
    rng = np.random.default_rng(seed)
    start, secs = 0.8, 3.0
    t = np.arange(int((start + secs) * sr)) / sr
    modes = np.zeros(len(t))
    k = np.log(2.2) / 2.563
    for f0 in np.arange(700.0, 1800.0, spacing):
        f0 = f0 + rng.uniform(-0.4, 0.4) * spacing
        for s in (-0.5, 0.5):
            a = 10 ** (scatter * rng.standard_normal() / 20.0)
            tt = t60 * np.exp(k * rng.standard_normal())
            modes += a * np.exp(-6.9078 * t / tt) * np.sin(
                2 * np.pi * (f0 + s * split) * t + rng.uniform(0, 2 * np.pi))
    sos = signal.butter(4, [700, 1800], 'bandpass', fs=sr, output='sos')
    noise = signal.sosfilt(sos, rng.standard_normal(len(t))) * np.exp(-6.9078 * t / t60)
    off = int(start * sr)
    pm = np.sqrt(np.mean(modes[off:] ** 2))
    pn = np.sqrt(np.mean(noise[off:] ** 2))
    out = []
    for db in [-60, -40, -30, -24, -18, -12, -9, -6, -3, 0]:
        g = 10 ** (db / 20.0) * pm / pn
        x = (modes + g * noise)[off:]
        n = 1 << 19
        S = np.abs(np.fft.rfft(x * np.hanning(len(x)), n)) ** 2
        f = np.fft.rfftfreq(n, 1 / sr)
        sds = []
        c = 800
        while c < 1600:
            m = (f >= c) & (f < c + cell)
            if m.sum() > 20:
                sds.append(float((10 * np.log10(S[m] + 1e-30)).std()))
            c += cell
        out.append((db, float(np.median(sds))))
    return out


def implied(curve, sd):
    """The floor level a reading implies, read off the calibration (it falls with level)."""
    pts = sorted(curve, key=lambda p: -p[1])
    for (d0, s0), (d1, s1) in zip(pts, pts[1:]):
        if s1 <= sd <= s0:
            x = (sd - s0) / (s1 - s0) if s1 != s0 else 0.0
            return d0 + x * (d1 - d0)
    return pts[0][0] if sd > pts[0][1] else pts[-1][0]


def main(argv):
    files, win, cell, cal = [], (0.8, 3.8), 50.0, False
    spacing, split, t60, scatter = 22.86, 0.86, 13.0, 8.4
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ('--win', '--cell', '--spacing', '--t60', '--split', '--scatter'):
            i += 1
            v = argv[i]
            if a == '--win':
                win = tuple(float(z) for z in v.split(','))
            elif a == '--cell':
                cell = float(v)
            elif a == '--spacing':
                spacing = float(v)
            elif a == '--split':
                split = float(v)
            elif a == '--scatter':
                scatter = float(v)
            else:
                t60 = float(v)
        elif a == '--calibrate':
            cal = True
        elif a.startswith('--'):
            print(__doc__)
            return 2
        else:
            files.append(a)
        i += 1

    curve = calibrate(spacing, split, t60, scatter, cell)
    if cal or not files:
        print("calibration: a synthetic band of the model's own shape plus a broadband floor")
        print('%22s %8s' % ('floor, dB under modes', 'sd dB'))
        for db, sd in curve:
            print('%22d %8.2f' % (db, sd))
        print(f'\n(a dense complex-Gaussian field reads {DENSE} dB; pure modes read '
              f'{curve[0][1]:.1f})')
        if not files:
            return 0
        print()

    print('%24s ' % 'file' + ' '.join('%11s' % f'{a}-{b}' for a, b in BANDS))
    for p in files:
        x, sr = sf.read(p, always_2d=True)
        x = x[:, 0]
        x = x[max(onset(x) - 48, 0):]
        sd = sd_of(x, sr, win, cell)
        if sd is None:
            print('%24s  too short' % p.replace(chr(92), '/').split('/')[-1])
            continue
        name = p.replace(chr(92), '/').split('/')[-1]
        print('%24s ' % name + ' '.join('%11.2f' % v for v in sd))
        print('%24s ' % '  implied floor, dB' + ' '.join('%11.0f' % implied(curve, v)
                                                         for v in sd))
    print('%24s ' % 'a dense field' + ' '.join('%11.2f' % DENSE for _ in BANDS))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
