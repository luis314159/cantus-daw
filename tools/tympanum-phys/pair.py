"""Two sound files against each other as the ear takes them: third octaves per stretch of
time (0-20, 20-100, 100-400, 400-1000 ms), the second less the first, each file from its
own onset and at the level it has. For a listening kit's pairs (recorded / modelled).

    python -I pair.py [--plate] [--match] [--above HZ] <recorded.wav> <model.wav> [...]

`--above HZ` leaves out every band under `HZ`. Use it on a cymbal: round 43's own study ruled
the recordings' bands under 160 Hz to be **the stand and the floor, not the plate** - a line at
52.1-53.8 Hz appears in seven different articulations and survives the hi-hat being clamped shut,
which no plate mode can do, and on the ride it sits at 47.6/54.1 Hz at the same frequency from the
softest take to the hardest. A model of the plate alone is *supposed* to be 25-37 dB short there,
so counting those cells measures the studio's hardware and calls it a modelling error.

`--match` takes the **level** out of the judgement: the model is scaled by the one gain that
minimises the mean |d| over the cells both files have (the median of the differences, which is
what minimises a mean absolute error), and the gain is printed. Use it when the two files are not
at the same level by construction - a peak-normalised render against a soft take reads 20-30 dB
out in every cell and says nothing about the shape. Without it the level is part of what is
judged, which is right for a listening kit whose gains were set once.

`--plate` judges a plate instead of a drum: a cymbal rings for seconds and sings up to
16 kHz, so the stretches run on to 8 s and the bands to 16 kHz. A drum's judgement is
unchanged by it, to the number: `WINS` and `CS` are what they were and stay the default.
Mind the last stretches on a recorded take: DRSKit's files are faded out at their ends, so a
cell after the fade says what the editor did, not what the cymbal did — read the take's
length first and leave the stretch out if the fade reaches into it.
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal

CS = 1000 * 2.0 ** (np.arange(-14, 12) / 3)
WINS = [(0, 20), (20, 100), (100, 400), (400, 1000)]
# A plate: the same stretches, then the ring (a crash's wash is still there at 8 s), and the
# two bands a drum has no need of (12.7 and 16 kHz: a cymbal's loudest octave).
LONG = WINS + [(1000, 2000), (2000, 4000), (4000, 8000)]
CS_WIDE = 1000 * 2.0 ** (np.arange(-14, 13) / 3)


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def thirds(x, sr, wins=None, cs=None):
    wins, cs = wins or WINS, CS if cs is None else cs
    out = []
    for a, b in wins:
        s = x[int(a * sr / 1000):int(b * sr / 1000)]
        if len(s) < 64:
            out.append(np.full(len(cs), np.nan)); continue
        S = np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 17)) ** 2 / len(s)
        f = np.fft.rfftfreq(1 << 17, 1 / sr)
        out.append(np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in cs]))
    return np.array(out)


def compare(pa, pb, quiet=False, plate=False, match=False, above=0.0):
    wins, cs = (LONG, CS_WIDE) if plate else (WINS, CS)
    if above > 0:
        cs = np.array([c for c in cs if c >= above])
    a, sr = sf.read(pa, always_2d=True); b, sr2 = sf.read(pb, always_2d=True)
    a, b = a.mean(axis=1), b.mean(axis=1)
    a, b = a[max(onset(a) - 24, 0):], b[max(onset(b) - 24, 0):]
    A, B = thirds(a, sr, wins, cs), thirds(b, sr2, wins, cs)
    floor = A[np.isfinite(A)].max() - 70
    D = np.where((A > floor) | (B > floor), B - A, np.nan)
    gain = 0.0
    if match and np.any(np.isfinite(D)):
        # The median difference is the single offset that minimises the mean |d|.
        gain = float(np.nanmedian(D))
        D = D - gain
    if not quiet:
        print(f'== {os.path.basename(pb)} less {os.path.basename(pa)} (dB; blank: both under -70 dB re the top)')
        print('     ms   ' + ' '.join(f'{c:4.0f}' if c < 1000 else f'{c / 1000:3.1f}k' for c in cs))
        for (w0, w1), d in zip(wins, D):
            print(f' {w0:4d}-{w1:<4d} ' + ' '.join('    ' if np.isnan(x) else f'{x:+4.0f}' for x in d))
        tail = f'; the model was taken down {gain:+.1f} dB first' if match else ''
        if above > 0:
            tail += f'; bands under {above:.0f} Hz left out'
        print(f'mean |d|: {np.nanmean(np.abs(D)):.2f} dB over {int(np.sum(np.isfinite(D)))} cells{tail}')
    return D


if __name__ == '__main__':
    args = sys.argv[1:]
    plate = '--plate' in args
    match = '--match' in args
    above = 0.0
    if '--above' in args:
        i = args.index('--above')
        above = float(args[i + 1])
        del args[i:i + 2]
    args = [a for a in args if a not in ('--plate', '--match')]
    for pa, pb in zip(args[0::2], args[1::2]):
        compare(pa, pb, plate=plate, match=match, above=above)
