"""**How fast a plate shimmers**: the modulation rate of its partials' envelopes, for any file.

A cymbal's shimmer is a beat between the two members of each split mode, and it is the one thing
a third-octave judge cannot see — it reads a magnitude spectrum per window, and a beat is a
matter of phase. Round 43 shipped a split law that was **27 times too fast at 3 kHz** and every
spectral measure said the render was fine; the owner's ear said it was not. So this measures the
thing directly, the same way the cymbal study measured it on the recordings
(`s8_track.py`: each partial's own +-12 Hz baseband envelope), and it is written so a render and a
recording go through the same code.

    python -I plate_beats.py <file.wav> [more.wav ...] [--from 200] [--to 3200] [--step 25]
                             [--win 0.15,2.15] [--half 12]

Per centre frequency: the signal is shifted down to baseband, low-passed to `+-half` Hz, and its
envelope taken over the window. The envelope's own exponential decay is divided out (a straight
line in dB, least squares), and what is left is the modulation: its dominant rate from an FFT of
the detrended envelope, and its depth as the peak-to-trough of that rate's component.

**What it cannot say.** Two tones inside a `+-half` band beat at up to `2*half` Hz, so nothing
faster is visible; the study's own numbers reach 25 Hz against a 24 Hz limit, and 13 % of them
are over 12 Hz, so the window is not what sets them. A centre frequency is also within reach of
its *neighbours*, so the fast population a dense plate shows is the beat against the neighbouring
mode and not the pair - on this ride the two sit at 6-9 Hz and under 2.5 Hz, and the split law is
the slow one. Both are printed.
"""
import sys

import numpy as np
import soundfile as sf
from scipy import signal


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def beats(x, sr, centres, win, half):
    """One row a centre: the dominant modulation rate of its envelope, and the depth."""
    a, b = int(win[0] * sr), int(win[1] * sr)
    if b > len(x):
        b = len(x)
    if b - a < sr // 4:
        return []
    t = np.arange(len(x)) / sr
    # The envelope's own modulation is slow, so the baseband can be decimated hard.
    dec = max(1, int(sr / (8 * half)))
    sos = signal.butter(4, half, 'lowpass', fs=sr, output='sos')
    out = []
    for c in centres:
        z = x * np.exp(-2j * np.pi * c * t)
        z = signal.sosfilt(sos, z)[a:b:dec]
        env = np.abs(z)
        if env.max() <= 0:
            continue
        srd = sr / dec
        # Divide the decay out: a straight line in dB over the window.
        lg = 20 * np.log10(env + 1e-30)
        tt = np.arange(len(lg)) / srd
        k = np.polyfit(tt, lg, 1)
        flat = lg - np.polyval(k, tt)
        flat -= flat.mean()
        if len(flat) < 32:
            continue
        w = np.hanning(len(flat))
        S = np.abs(np.fft.rfft(flat * w))
        f = np.fft.rfftfreq(len(flat), 1 / srd)
        keep = (f > 0.2) & (f < 2 * half)
        if not keep.any():
            continue
        i = int(np.argmax(S[keep]))
        rate = float(f[keep][i])
        # Depth: the peak-to-trough that component alone makes, in dB.
        depth = float(4.0 * S[keep][i] / (len(flat) * 0.5))
        out.append((c, rate, depth, float(-k[0])))
    return out


def main(argv):
    files, lo, hi, step, win, half = [], 200.0, 3200.0, 25.0, (0.15, 2.15), 12.0
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == '--from':
            i += 1
            lo = float(argv[i])
        elif a == '--to':
            i += 1
            hi = float(argv[i])
        elif a == '--step':
            i += 1
            step = float(argv[i])
        elif a == '--half':
            i += 1
            half = float(argv[i])
        elif a == '--win':
            i += 1
            win = tuple(float(v) for v in argv[i].split(','))
        elif a.startswith('--'):
            print(__doc__)
            return 2
        else:
            files.append(a)
        i += 1
    if not files:
        print(__doc__)
        return 2

    centres = np.arange(lo, hi, step)
    print(f'{len(centres)} centres {lo:.0f}-{hi:.0f} Hz every {step:.0f}, '
          f'baseband +-{half:.0f} Hz, window {win[0]}-{win[1]} s')
    for p in files:
        x, sr = sf.read(p, always_2d=True)
        x = x[:, 0]
        x = x[max(onset(x) - 48, 0):]
        rows = beats(x, sr, centres, win, half)
        rows = [r for r in rows if r[2] > 1.0]
        if not rows:
            print(f'{p}: nothing with a depth over 1 dB')
            continue
        r = np.array(rows)
        slow, fast = r[r[:, 1] < 2.5], r[r[:, 1] >= 2.5]
        name = p.replace('\\', '/').split('/')[-1]
        print(f'\n== {name}: {len(r)} centres with a beat over 1 dB deep')
        print('%12s %4s %9s %9s %9s' % ('band Hz', 'n', 'slow med', 'fast med', 'depth med'))
        for a, b in [(200, 600), (600, 1200), (1200, 2200), (2200, 3200)]:
            m = (r[:, 0] >= a) & (r[:, 0] < b)
            if m.sum() < 3:
                continue
            s = r[m & (r[:, 1] < 2.5)]
            f = r[m & (r[:, 1] >= 2.5)]
            print('%5d-%-6d %4d %9s %9s %9.1f' % (
                a, b, int(m.sum()),
                ('%.2f' % np.median(s[:, 1])) if len(s) else '-',
                ('%.2f' % np.median(f[:, 1])) if len(f) else '-',
                float(np.median(r[m, 2]))))
        if len(slow) > 4:
            k = np.polyfit(np.log(slow[:, 0]), np.log(slow[:, 1]), 1)[0]
            print('  slow population: %d centres, median %.2f Hz, log-log slope %+.3f '
                  '(0 = constant Hz, 1 = constant %%)'
                  % (len(slow), float(np.median(slow[:, 1])), k))
        if len(fast) > 4:
            print('  fast population: %d centres, median %.2f Hz (the neighbour mode)'
                  % (len(fast), float(np.median(fast[:, 1]))))
        print('  share slow: %.0f %%' % (100.0 * len(slow) / len(r)))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
