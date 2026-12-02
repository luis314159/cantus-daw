"""**How much of a drum's top end is made by its own loudness**, measured, and whether a model
makes any of it.

A linear instrument plays louder when it is hit harder and keeps its shape: every band grows by
the same number of decibels, so the high band against the low band is a straight line of slope
**1**. A nonlinear one makes its highs *out of* its lows - a membrane whose tension rises with its
own deflection feeds the high modes from the low ones - and then the high band grows as a power of
the low one, slope **2** for a quadratic process and **3** for the cubic (Duffing) term a
symmetric membrane has.

    python -I nonlinear.py --takes <folder of one piece's takes>
    python -I nonlinear.py --model <params.json[:key]> [--speeds 0.3,5.0,10]
    python -I nonlinear.py --takes <folder> --model <params.json>      (both, side by side)

What round 43 measured with it, over every velocity layer DRSKit has, on the first 20 ms:

    kick 2.50   snare 1.81   tom1 2.10   tom2 1.56   tom3 1.48      (r = 0.97 to 0.995)

and the model of the same tom, over ten speeds: **0.99**. The drums are linear and the drums they
are made from are not. It is the same gap the plate has, and it is why every soft stroke in the
kit is 4 to 15 dB too bright over 2 kHz while the hard ones are right: the model cannot darken,
because darkening is what a nonlinearity does when you stop driving it.

**The control is the window, and it is not optional.** A compressor or a limiter anywhere in the
recording chain squashes the loud low band in every window alike and produces exactly the same
steep slope, so a single number cannot tell a drum from a studio. A strike nonlinearity is steep
while the head is deflected and flat once it rings down. Measured:

    kick  2.50 -> 1.88 -> 1.85 -> 0.35 -> 0.01       over 0-20, 20-60, 60-150, 150-400, 400-900 ms
    tom1  2.10 -> 2.74 -> 2.67 -> 0.95 -> 0.13
    tom3  1.48 -> 1.98 -> 3.07 -> 1.91 -> 0.04

The slope collapses, so it is the drum. And the toms' *rise* to 2.7-3.1 between 20 and 150 ms is
the cubic term showing itself: energy is still climbing into the top for a tenth of a second after
the stick has gone, which no linear bank can do and which is the same signature the ride's octaves
show when they peak at 261 and 487 ms.

**The late windows belong to the room, not to the drum, and must not be fitted.** On tom 1 the
softest take's 2-12 kHz band sits 16.1 dB under its own strike at 400-900 ms and does not fall any
further, while the hardest take's sits 54.3 dB under: the soft take has reached the recording's
noise floor and stopped decaying, so the slope the fit reads there (0.21) is the floor's and not
the instrument's. A model has no floor and cannot reproduce it, and chasing it would mean damping
a drum to death. Read the first three windows; print the last two and do not aim at them.

What this does **not** say: which modes feed which. It measures that the top is made from the
bottom and how fast, not the path. That needs the coupling itself.
"""
import os
import sys
import glob

import numpy as np
import soundfile as sf

WINS = [(0, 20), (20, 60), (60, 150), (150, 400), (400, 900)]
SPLIT, TOP = 2000.0, 12000.0


def read(p):
    x, sr = sf.read(p, always_2d=False)
    if x.ndim > 1:
        x = x.mean(axis=1)
    return np.asarray(x, float), sr


def bands(x, sr, a_ms, b_ms):
    """One window's energy under and over `SPLIT`, in dB."""
    if x.size == 0 or not np.isfinite(x).all() or np.abs(x).max() <= 0:
        return None
    i = int(np.argmax(np.abs(x) > 0.03 * np.abs(x).max()))
    s = i + int(a_ms * sr / 1000)
    e = i + int(b_ms * sr / 1000)
    seg = x[s:min(e, len(x))]
    if len(seg) < int(0.008 * sr):
        return None
    Y = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    g = np.fft.rfftfreq(len(seg), 1 / sr)
    lo = Y[g < SPLIT].sum()
    hi = Y[(g > SPLIT) & (g < TOP)].sum()
    if lo <= 0 or hi <= 0:
        return None
    return 10 * np.log10(lo), 10 * np.log10(hi)


def law(sets):
    """The slope of the high band against the low band, window by window, with its correlation."""
    out = []
    for w in WINS:
        rows = [b for b in (bands(x, sr, *w) for x, sr in sets) if b]
        if len(rows) < 5:
            out.append((float('nan'), float('nan')))
            continue
        lo = np.array([r[0] for r in rows])
        hi = np.array([r[1] for r in rows])
        if lo.max() - lo.min() < 4.0:
            out.append((float('nan'), float('nan')))
            continue
        out.append((float(np.polyfit(lo, hi, 1)[0]), float(np.corrcoef(lo, hi)[0, 1])))
    return out


def show(label, rows):
    print('%-26s %s' % (label, ' '.join(
        '      --   ' if not np.isfinite(a) else '%6.2f r%.2f' % (a, r) for a, r in rows)))


def main(argv):
    takes = model = None
    speeds = (0.3, 5.0, 10)
    i = 0
    while i < len(argv):
        if argv[i] == '--takes':
            takes = argv[i + 1]; i += 2
        elif argv[i] == '--model':
            model = argv[i + 1]; i += 2
        elif argv[i] == '--speeds':
            a, b, n = argv[i + 1].split(','); speeds = (float(a), float(b), int(n)); i += 2
        else:
            i += 1
    if not takes and not model:
        print(__doc__)
        return 1
    print('the slope of (energy over %.0f kHz) against (energy under it), window by window.'
          % (SPLIT / 1000))
    print('1.0 is a linear instrument; 2.0 a quadratic nonlinearity; 3.0 the cubic one a')
    print('membrane has. A slope that stays steep in the LAST window is a compressor, not a drum.')
    print()
    print('%-26s %s' % ('', ' '.join('%11s' % ('%d-%d ms' % w) for w in WINS)))
    if takes:
        fs = sorted(glob.glob(os.path.join(takes, '*.wav')))
        sets = [read(f) for f in fs]
        if len(sets) < 5:
            print('(only %d takes in %s: this needs the velocity layers)' % (len(sets), takes))
        else:
            show('%d recorded takes' % len(sets), law(sets))
    if model:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import rust                                                      # noqa: E402
        import render_kick                                               # noqa: E402
        p, _ = render_kick.params([model])
        vs = np.geomspace(speeds[0], speeds[1], speeds[2])
        sets = [(rust.render(p, float(v), 0.9)['batter'], 48000) for v in vs]
        show('the model, %d speeds' % len(vs), law(sets))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
