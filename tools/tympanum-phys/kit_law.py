"""**The shipped kit against the drums it was identified from**, piece by piece: the level law
of its top end (`nonlinear.py`) and the decay of that top end, both measured the same way on
the render and on the recording.

    python -I kit_law.py                       (all five pieces)
    python -I kit_law.py tom1 snare            (only these)
    python -I kit_law.py --glow-tau tom1       (pick the glow's forgetting time by measurement)
    CANTUS_GLOW_GAIN=4 python -I kit_law.py tom1       (any of the voice's test knobs)

It renders through the voice's own `a_kit_piece_at_a_row_of_velocities`, which builds the piece
from the **shipped data** through `Bank`, the way a player reaches it - not from a fit's JSON,
which is not the voice (a JSON with no `field_*` key renders a drum with no glow and reads 0.99
for a voice whose own renders read 1.25: that cost an hour and a wrong headline in round 43).

Build the binary first, through the slot:

    bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck

**What is readable and what is not.** The last two windows of the law belong to the recording's
noise floor, not to the drum (`nonlinear.py`): they are printed and must not be aimed at. The
decay is read over 2-12 kHz between -5 and -25 dB of a stroke's own peak, softest take to
hardest, which is the figure the top-end damping is fitted against.
"""
import os
import sys
import glob
import subprocess
import tempfile

import numpy as np
import soundfile as sf
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nonlinear                                                          # noqa: E402
import piece                                                             # noqa: E402
import rust                                                              # noqa: E402

LIB = 'F:/projects/cantus-refs/tympanum/content/drskit-tympanum/Mics'
# The piece's table in the shipped kit. Its articulation and its microphones come from `piece.py`,
# which is where the identification's own answer to both already lives: naming them a second time
# here is how the kick came to be judged against `Kdrum_with_contact` when it was identified from
# `Kdrum_without_contact` - and read 1.66 against 2.50 for it.
PIECES = dict(kick=4, snare=5, tom1=6, tom2=7, tom3=8)


def takes(name):
    """The recorded files of each of the piece's microphones: {side: [paths]}."""
    P = piece.PIECES[name]
    return {side: sorted(glob.glob(os.path.join(LIB, folder, P.art, '*.wav')))
            for side, folder in P.mics.items()}
VELS = '12,20,30,44,60,78,96,112,127'
TEST = 'pulsus::struck::kit::tests::a_kit_piece_at_a_row_of_velocities'


def dump(name, vels=VELS, seconds=1.2, env=None):
    """Render one shipped piece at a row of velocities; the folder of WAVs."""
    table = PIECES[name]
    out = os.path.join(tempfile.mkdtemp(prefix='kit-%s-' % name), 'wav')
    e = dict(os.environ, CANTUS_KIT_DUMP=out, CANTUS_KIT_TABLE=str(table),
             CANTUS_KIT_VELS=vels, CANTUS_KIT_SECONDS=str(seconds))
    e.update(env or {})
    r = subprocess.run([rust.exe(), '--exact', TEST, '--ignored', '--nocapture'],
                       capture_output=True, text=True, env=e, cwd=rust.ROOT,
                       stdin=subprocess.DEVNULL)
    files = sorted(glob.glob(os.path.join(out, '*.wav')))
    if not files:
        raise SystemExit('%s rendered nothing:\n%s\n%s' % (name, r.stdout[-2000:], r.stderr[-2000:]))
    return out


def t60(path, lo=2000.0, hi=12000.0):
    """One stroke's 2-12 kHz decay, -5 dB to -25 dB of its own peak, scaled to 60 dB."""
    x, sr = nonlinear.read(path)
    return t60_of(x, sr, lo, hi)


def t60_of(x, sr, lo=2000.0, hi=12000.0):
    """The same, on samples already in hand.

    Measure from the samples, never from a file written on the way: a model's microphone signal
    is in physical units and can be far over full scale, and `soundfile.write` makes a 16-bit WAV
    unless told otherwise - which clips the attack flat, moves the -5 dB point late and turned a
    72 ms decay into a reading of 1 586 ms. The two render paths were identical to the decibel at
    every instant while their files disagreed by a factor of fifteen."""
    if np.abs(x).max() <= 0:
        return None
    i = int(np.argmax(np.abs(x) > 0.03 * np.abs(x).max()))
    y = signal.sosfilt(signal.butter(4, [lo, min(hi, 0.45 * sr)], 'bandpass',
                                     fs=sr, output='sos'), x[i:])
    e = np.abs(signal.hilbert(y))
    k = max(1, int(0.005 * sr))
    e = np.convolve(e, np.ones(k) / k, 'same')
    g = 20 * np.log10(e + 1e-30)
    g -= g.max()
    a, b = np.flatnonzero(g < -5), np.flatnonzero(g < -25)
    if not len(a) or not len(b) or b[0] <= a[0]:
        return None
    return (b[0] - a[0]) / sr * 3.0


def decays(folder, n=9):
    """The 2-12 kHz decay across the row, in ms, thinned to `n` strokes softest to hardest.

    The row, not its two ends: a model's softest render can have so little over 2 kHz that the
    estimator reads a millisecond off noise, and its hardest can plateau on a field that outlives
    the head - both of which a single pair hides and the row shows."""
    return thin([t60(f) for f in sorted(glob.glob(os.path.join(folder, '*.wav')))], n)


def thin(v, n=9):
    """`n` of a row, evenly spaced, ends included."""
    return v if len(v) <= n else [v[int(round(i * (len(v) - 1) / (n - 1)))] for i in range(n)]


def shape(path, lo=2000.0, hi=12000.0):
    """One stroke's band energy in each window, in dB under its own first window.

    A T60 reads the first 20 dB of a decay and nothing else; the field's fit reads energy out
    to 500 ms. This is the whole shape in one row, so neither can be traded for the other
    without it showing."""
    x, sr = nonlinear.read(path)
    if np.abs(x).max() <= 0:
        return None
    i = int(np.argmax(np.abs(x) > 0.03 * np.abs(x).max()))
    out = []
    for a, b in nonlinear.WINS:
        seg = x[i + int(a * sr / 1000):i + int(b * sr / 1000)]
        if len(seg) < int(0.008 * sr):
            return None
        Y = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
        g = np.fft.rfftfreq(len(seg), 1 / sr)
        out.append(10 * np.log10(Y[(g > lo) & (g < hi)].sum() / len(seg) + 1e-300))
    return [v - out[0] for v in out]


def glow_tau(name, taus=(0.0, 0.004, 0.008, 0.015, 0.025, 0.05)):
    """**How fast the piece's glow should forget**, chosen by the hardest stroke's decay shape.

    The glow is what makes the top end out of the lows, and a single time constant has to serve
    two masters: a long one steepens the level law (the feed keeps climbing after the stick has
    gone) and a short one keeps the decay. Only the shape says which, and it has a real minimum.
    The windows compared are the three the recording can carry; the soft stroke is left out
    because the recording's own noise floor stops it decaying and a model has no floor.

    Round 43 read 8 ms for tom 1 and tom 3 and 15 ms for the kick this way. The fitter's own
    per-band taus (`field_tau_*`) median 7.7, 17.0 and 14.5 ms: they bracket the answer on all
    three and name it on two, so they are a sanity check and not the choice.
    """
    tgt = shape(sorted(takes(name)[piece.PIECES[name].sides[0]])[-1])
    print('the 2-12 kHz band, dB under its own 0-20 ms window, the hardest stroke')
    print('%-22s %s   %s' % ('', '  '.join('%7s' % ('%d-%d' % w) for w in nonlinear.WINS), 'error'))
    print('%-22s %s' % ('the drum', '  '.join('%7.1f' % v for v in tgt)))
    best = None
    for tau in taus:
        got = shape(sorted(glob.glob(os.path.join(
            dump(name, env={'CANTUS_GLOW_TAU': repr(tau)}), '*.wav')))[-1])
        err = float(np.sqrt(np.mean([(a - b) ** 2 for a, b in zip(got[1:4], tgt[1:4])])))
        print('%-22s %s   %4.1f dB' % ('glow_tau %g' % tau,
                                       '  '.join('%7.1f' % v for v in got), err))
        if best is None or err < best[1]:
            best = (tau, err)
    print()
    print('-> glow_tau %g, the shape within %.1f dB over the three windows the recording carries'
          % best)
    return 0


def main(argv):
    if '--glow-tau' in argv:
        rest = [a for a in argv if a != '--glow-tau']
        if len(rest) != 1 or rest[0] not in PIECES:
            print('--glow-tau takes one piece (have %s)' % ', '.join(PIECES))
            return 1
        return glow_tau(rest[0])
    names = [a for a in argv if a in PIECES] or list(PIECES)
    bad = [a for a in argv if a not in PIECES]
    if bad:
        print('not a piece: %s (have %s)' % (', '.join(bad), ', '.join(PIECES)))
        return 1
    print('the slope of (energy over 2 kHz) against (energy under it), window by window;')
    print('1.0 is linear, 2.0 quadratic, 3.0 the cubic term a membrane has. The last two')
    print("windows are the recording's noise floor: printed, not to be aimed at.")
    print()
    print('%-26s %s' % ('', ' '.join('%11s' % ('%d-%d ms' % w) for w in nonlinear.WINS)))
    for name in names:
        P = piece.PIECES[name]
        got = dump(name)
        print('--- %s (%s)' % (name, P.art))
        for side, fs in takes(name).items():
            nonlinear.show('   the drum, %s' % side, nonlinear.law([nonlinear.read(f) for f in fs]))
            print('%-26s the 2-12 kHz decay, soft to hard, ms:  %s'
                  % ('', ' '.join('--' if t is None else '%.0f' % (1000 * t)
                                  for t in thin([t60(f) for f in fs]))))
        nonlinear.show('   the shipped piece', nonlinear.law(
            [nonlinear.read(f) for f in sorted(glob.glob(os.path.join(got, '*.wav')))]))
        print('%-26s the 2-12 kHz decay, soft to hard, ms:  %s'
              % ('', ' '.join('--' if t is None else '%.0f' % (1000 * t) for t in decays(got))))
        if len(P.mics) > 1:
            print('%-26s (the piece sums both microphones and each recorded file holds only one,'
                  % '')
            print('%-26s  so compare its law with both of theirs and not with either:' % '')
            print('%-26s  `permic` in docs/round43/tympanum.md is the like-for-like.)' % '')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
