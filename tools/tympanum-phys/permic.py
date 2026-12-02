"""**Like for like**: a piece's model against the recording **microphone by microphone**, at the
articulation its own identification used.

    python -I permic.py                (all five pieces)
    python -I permic.py kick snare     (only these)
    CANTUS_LOSS_HI=4 python -I permic.py snare      (any of the voice's test knobs)

`kit_law.py` renders the shipped piece through `Bank`, which is the voice as a player reaches it -
and on the kick and the snare that voice **sums two microphones** while the library holds one file
per microphone. Comparing the sum with one of them compares nothing: the kick read 1.66 against
2.50 that way, and per microphone the same model reads **2.36 against 2.38** on the batter side and
**1.92 against 2.02** on the resonant one. Its first window was never wrong. The articulation is the
second half of the same mistake - the kick was identified from `Kdrum_without_contact` and was being
judged against `Kdrum_with_contact`, a different stroke.

So: one microphone at a time, through the parameter file the piece was emitted from, with the law
(`nonlinear.py`) and the 2-12 kHz decay of the same renders side by side with the recording's own
velocity layers. The row, not its ends (`docs/MODELLING.md` M28), and the last two windows are the
recording's noise floor and are not to be aimed at.

What it reads as of round 43:

    kick     batter   2.38 2.34 2.26  ->  2.36 2.27 2.58     the law is right; the decay is 1.7x long
             resonant 2.02 1.90 2.11  ->  1.92 2.22 2.49     the decay is 10x SHORT (246 -> 27 ms)
    snare    batter   1.81 1.01 0.73  ->  0.83 0.88 0.57     the first window is half the drum's
             resonant 1.94 0.93 0.79  ->  0.79 0.79 0.63     and the same on the other side
"""
import os
import sys
import glob

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nonlinear                                                         # noqa: E402
import rust                                                              # noqa: E402
import render_kick                                                       # noqa: E402
import piece                                                             # noqa: E402
import kit_law                                                           # noqa: E402

# the parameter file each shipped piece was emitted from
W = 'F:/projects/cantus-work/tympanum-r43/'
FITS = dict(kick='kick-all-9-field.json', snare='snare-shipped.json',
            tom1='tom1-shipped.json', tom2='tom2-shipped.json', tom3='tom3-all-5-field.json')
SPEEDS = np.geomspace(0.3, 9.0, 9)
SR = 48000


def decays(sets):
    """The 2-12 kHz decay of each render in the row, in ms: the same estimator the recording gets,
    read off the samples and never off a file written on the way (`kit_law.t60_of`)."""
    return [kit_law.t60_of(x, SR) for x in sets]


def ms(v):
    return ' '.join('--' if t is None else '%.0f' % (1000 * t) for t in v)


def main(argv):
    names = [a for a in argv if a in FITS] or list(FITS)
    bad = [a for a in argv if a not in FITS]
    if bad:
        print('not a piece: %s (have %s)' % (', '.join(bad), ', '.join(FITS)))
        return 1
    print('the slope of (energy over 2 kHz) against (energy under it), window by window, and the')
    print('2-12 kHz decay of the same row. One microphone at a time, against its own recording.')
    print()
    print('%-24s %s' % ('', ' '.join('%11s' % ('%d-%d ms' % w) for w in nonlinear.WINS)))
    for name in names:
        P = piece.PIECES[name]
        p, _ = render_kick.params([W + FITS[name]])
        r = [rust.render(p, float(v), 0.9) for v in SPEEDS]
        print('--- %s (%s)' % (name, P.art))
        for side, folder in P.mics.items():
            rec = sorted(glob.glob(os.path.join(kit_law.LIB, folder, P.art, '*.wav')))
            nonlinear.show('   %s, the drum' % side,
                           nonlinear.law([nonlinear.read(f) for f in rec]))
            print('%-24s   the decay, soft to hard: %s'
                  % ('', ms(kit_law.thin([kit_law.t60(f) for f in rec]))))
            nonlinear.show('   %s, the model' % side,
                           nonlinear.law([(d[side], SR) for d in r]))
            print('%-24s   the decay, soft to hard: %s' % ('', ms(decays([d[side] for d in r]))))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
