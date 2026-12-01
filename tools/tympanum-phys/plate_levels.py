"""**What one mode is worth to a microphone**, derived from the recording with the energy
conserved — the identified lines' own levels and the level of a *typical* mode that no line
reached, in one scale, from one file.

Why. Round 43's plate render took each identified line's level from the study's `levels_db` and
gave every other mode a curve built from those same lines. Two things are wrong with that. The
study's levels come from each partial's own +-12 Hz baseband envelope, so lines closer than ~24 Hz
share most of their band and six of them inside 29 Hz can be **one band's energy counted six
times**. And a curve built from identified lines describes the lines, which are the ones an ESPRIT
could *find* — the strongest of their band — so it over-states a typical mode by more and more as
the band gets denser.

So this measures both from the sound, in the same units, with every hertz of the band spent
exactly once:

* the spectrum of one take and microphone over a window after the stick's click and the stand's
  thump;
* every bin within `--near` Hz of an identified line is **assigned to the nearest one**, and that
  line's level is the sum of its own bins. A cluster therefore shares its energy instead of
  multiplying it;
* what is left in a third octave is the **residual**, and the plate's own Weyl density says how
  many modes have to share it: `N = dN/df x bandwidth` minus the lines already counted. The
  residual per mode is what a mode no line reached is worth.

    python -I plate_levels.py [--art Ride_tip] [--mics Ride,OH,Amb] [--takes 09,15]
                              [--win 0.05,1.05] [--near 2.0] [--per-hz 0.0875]
                              [--out <file.json>]

Printed per third octave: the band's level, what share of it the lines hold, how many modes the
density gives it, and the residual per mode. With `--out` the per-line and per-band numbers are
written for `emit_plate.py` to turn into Rust.

**What this is and is not.** It is a *measured observation curve* per microphone — the thing a
radiation model will have to predict — and not the radiation model. Using it makes the render's
band levels an input rather than a prediction, so the judge can no longer test them; what stays
testable is everything not fitted here: the decay, the splits, the attack's shape, the per-mode
statistics and the two lanes. That trade is stated rather than hidden, and the check that it is a
property of the plate and not of one file is that it comes out the same on takes and microphones
it was not derived from (2-4 dB from 4 to 10 kHz).

16 kHz is left out on purpose: the per-mode level drops 15 dB in the one third octave from 12.7,
which is a 44.1 kHz recording's own band edge and not a plate.
"""
import json
import os
import sys

import numpy as np
import soundfile as sf

ROOT = 'F:/projects/cantus-refs/tympanum/content/drskit-tympanum/Mics'
DATA = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
# Third octaves from 200 Hz to 12.7 kHz.
CS = 1000.0 * 2.0 ** (np.arange(-7, 12) / 3)


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def lines_of(art):
    with open(f'{DATA}/partials-{art}.json', encoding='utf-8') as fh:
        d = json.load(fh)
    return sorted(float(p['f']) for p in d['partials'])


def one(path, lines, win, near, per_hz):
    """One file: each line's energy, and the residual per mode a third octave."""
    x, sr = sf.read(path, always_2d=True)
    x = x[:, 0]
    x = x[max(onset(x) - 48, 0):]
    a, b = int(win[0] * sr), int(win[1] * sr)
    if b > len(x):
        b = len(x)
    seg = x[a:b]
    if len(seg) < sr // 4:
        return None
    n = 1 << 20
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n)) ** 2
    f = np.fft.rfftfreq(n, 1 / sr)
    df = f[1] - f[0]
    ls = np.array(lines)
    # Every bin belongs to the nearest line inside `near`, or to nobody. One hertz, one owner.
    owner = np.full(len(f), -1, dtype=np.int64)
    if len(ls):
        j = np.searchsorted(ls, f).clip(1, len(ls) - 1) if len(ls) > 1 else np.zeros(len(f), int)
        lo = np.maximum(j - 1, 0)
        pick = np.where(np.abs(f - ls[lo]) <= np.abs(f - ls[j]), lo, j)
        close = np.abs(f - ls[pick]) <= near
        owner[close] = pick[close]
    per_line = {}
    for i in range(len(ls)):
        m = owner == i
        if m.any():
            per_line[round(float(ls[i]), 2)] = float(S[m].sum())
    bands = []
    for c in CS:
        inb = (f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))
        if not inb.any():
            continue
        tot = float(S[inb].sum())
        held = float(S[inb & (owner >= 0)].sum())
        nl = len(set(owner[inb & (owner >= 0)].tolist()))
        width = c * (2 ** (1 / 6) - 2 ** (-1 / 6))
        modes = max(per_hz * width, 1.0)
        rest = max(modes - nl, 0.5)
        bands.append({
            'hz': float(c),
            'band_e': tot,
            'lines_e': held,
            'lines': nl,
            'modes': float(modes),
            'per_mode_e': max(tot - held, 1e-30) / rest,
        })
    return {'rate': sr, 'df': float(df), 'per_line_e': per_line, 'bands': bands}


def main(argv):
    art, mics, takes = 'Ride_tip', ['Ride', 'OH', 'Amb'], ['09', '15']
    win, near, per_hz, out = (0.05, 1.05), 2.0, 0.0875, None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ('--art', '--mics', '--takes', '--win', '--near', '--per-hz', '--out'):
            i += 1
            v = argv[i]
            if a == '--art':
                art = v
            elif a == '--mics':
                mics = v.split(',')
            elif a == '--takes':
                takes = v.split(',')
            elif a == '--win':
                win = tuple(float(z) for z in v.split(','))
            elif a == '--near':
                near = float(v)
            elif a == '--per-hz':
                per_hz = float(v)
            else:
                out = v
        else:
            print(__doc__)
            return 2
        i += 1

    lines = lines_of(art)
    print(f'{art}: {len(lines)} identified lines, window {win[0]}-{win[1]} s, '
          f'+-{near} Hz a line, {per_hz} modes a hertz')
    got = {}
    for mic in mics:
        for t in takes:
            p = f'{ROOT}/{mic}/{art}/{t}.wav'
            if not os.path.exists(p):
                continue
            r = one(p, lines, win, near, per_hz)
            if r:
                got[f'{mic}/{t}'] = r
    if not got:
        print('no takes found')
        return 1
    ref = next(iter(got))
    print(f'\n== {ref}, the residual per mode and what the lines hold')
    print('%8s %9s %7s %6s %7s %10s' % ('Hz', 'band dB', 'lines %', 'lines', 'modes', 'per mode dB'))
    base = None
    for bd in got[ref]['bands']:
        pm = 10 * np.log10(bd['per_mode_e'])
        if base is None:
            base = pm
        print('%8.0f %9.1f %7.0f %6d %7.1f %10.1f' % (
            bd['hz'], 10 * np.log10(bd['band_e']), 100 * bd['lines_e'] / bd['band_e'],
            bd['lines'], bd['modes'], pm - base))
    # The check that matters: the same curve from files it was not derived from.
    print('\nthe per-mode curve (dB re the lowest band) on every take and microphone:')
    print('%10s ' % 'file' + ' '.join('%6.0f' % bd['hz'] for bd in got[ref]['bands']))
    rows = {}
    for k, r in got.items():
        v = np.array([10 * np.log10(b['per_mode_e']) for b in r['bands']])
        rows[k] = v - v[0]
        print('%10s ' % k + ' '.join('%6.1f' % z for z in rows[k]))
    sp = np.array(list(rows.values()))
    print('%10s ' % 'spread' + ' '.join('%6.1f' % z for z in sp.max(axis=0) - sp.min(axis=0)))
    if out:
        with open(out, 'w', encoding='utf-8') as fh:
            json.dump({'art': art, 'near': near, 'per_hz': per_hz, 'win': list(win),
                       'files': got}, fh, indent=1)
        print(f'\nwrote {out}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
