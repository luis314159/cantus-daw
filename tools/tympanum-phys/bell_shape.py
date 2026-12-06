"""**What a bell stroke is against a bow stroke, over time**: the ride's third octaves in every
stretch from the strike to 4 s, the bell's less the bow's, each take referred to its own
20-100 ms - so a row reads how the bell's sound *moves* differently from the bow's, with the
drive (which `plate_zones.py` already measured over 20-100 ms) taken out.

Round 45's bell is the one ride zone the struck plate plays worse than the tables, and the
cells said why in two halves: its first 20 ms are short and over 3 kHz it rings too long. This
reads both halves from the recordings alone, the way the kit's judge reads a render, so the bell
family (`pulsus_struck_plate_bell_data.rs`) is fitted to numbers measured with the same window:

* `0-20` is the **Hann-windowed 0-20 ms** stretch, the window the zones' table and the round-45
  log quoted ("+8.6/+7.5/+4.4 dB at 250/315/400 Hz, +18.3 at 5 kHz"). It attenuates the first
  millisecond almost to nothing (`M3`), so what it reads is content that lasts milliseconds;
* `0-5`, `5-10`, `10-20` split that stretch to say **how fast** the excess goes, and only where
  the band can be resolved in that time: a third octave at f is `0.23 f` wide, so a stretch of
  `T` ms resolves it only if `0.23 f T / 1000 > 2` (about 1.7 kHz for 5 ms, 870 Hz for 10 ms).
  Cells the window cannot carry are printed blank;
* `100-400` ... `2000-4000` read the decay: a bell whose lines ring longer than the bow's below
  650 Hz and die sooner above 850 Hz (the per-line T60s) shows here as a rising or falling row.

Takes are matched by drive exactly as `plate_zones.py` does (the Ride channel's 0-20 ms level
over 200-800 Hz nearest `--target`), two takes a zone, decibels averaged, the close microphone
only (the zones' table is read on it). Bands under 200 Hz are the stand (`M6`) and left out.

    python -I bell_shape.py [--target DB] [--art Ride_shank_bell] [--json out.json]
    python -I bell_shape.py --decay      # band T60s, bow and bell, 1-12.7 kHz, every take
"""
import json
import os
import sys

import numpy as np

RIDELIB = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
BOW = 'Ride_tip'
WINS = [(0, 5), (5, 10), (10, 20), (0, 20), (20, 100), (100, 400), (400, 1000), (1000, 2000),
        (2000, 4000)]
REF = WINS.index((20, 100))
KEEP = (200.0, 12700.0)


def resolvable(c, a, b):
    return 0.23 * c * (b - a) / 1000.0 > 2.0


def shape(R, art, target, takes=2):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import plate_zones as Z
    ts = R.takes(art)
    d = {t: Z.drive(R, art, t) for t in ts}
    best = sorted(ts, key=lambda t: abs(d[t] - target))[:takes]
    rows = []
    for t in best:
        y, sr, usable, _ = R.prepare(art, 'Ride', t)
        th = R.thirds(y, sr, wins=WINS)
        rows.append(th - th[REF][None, :])
        print(f'  {art}: take {t}, drive {d[t]:.1f} dB, usable {usable:.2f} s')
    return np.nanmean(np.array(rows), axis=0)


def band_t60(R, art, c, t0=0.15, t1=3.0):
    """A third octave's own decay over every take of `art`: the slope of its 20 ms envelope from
    `t0` to the fade (or `t1`), kept only while it is 10 dB over the take's own floor (the last
    half second before the fade). The median over the takes; nan where fewer than three fit."""
    out = []
    for t in R.takes(art):
        y, sr, usable, _ = R.prepare(art, 'Ride', t)
        e = R.env(R.band(y, sr, c), sr, 10.0)
        tt = np.arange(len(e)) * 0.01 + 0.01
        stop = min(t1, usable - 0.1)
        floor = np.median(e[(tt > usable - 0.6) & (tt < usable - 0.1)])
        k = (tt >= t0) & (tt <= stop) & (e > floor + 10.0)
        if k.sum() < 30:
            continue
        slope = np.polyfit(tt[k], e[k], 1)[0]
        if slope < -1.0:
            out.append(-60.0 / slope)
    return float(np.median(out)) if len(out) >= 3 else float('nan'), len(out)


def decays(R):
    """The bow's and the bell's band T60 per third octave, and their ratio, 1-12.7 kHz: what the
    bell family's modes over its lines (2.9 kHz) take from the bow's law."""
    print('   Hz   bow T60   bell T60   bell/bow   (takes)')
    rows = []
    for c in R.CS:
        if not 1000.0 <= c <= KEEP[1]:
            continue
        b, nb = band_t60(R, BOW, c)
        z, nz = band_t60(R, 'Ride_shank_bell', c)
        rows.append((float(c), b, z, z / b))
        print(f'{c:6.0f} {b:8.2f} s {z:8.2f} s {z / b:9.2f}     ({nb}, {nz})')
    return rows


def main(argv):
    target, art, out = -33.0, 'Ride_shank_bell', None
    i = 0
    while i < len(argv):
        if argv[i] == '--decay':
            sys.path.insert(0, RIDELIB)
            import ridelib as R
            decays(R)
            return 0
        if argv[i] == '--target':
            i += 1
            target = float(argv[i])
        elif argv[i] == '--art':
            i += 1
            art = argv[i]
        elif argv[i] == '--json':
            i += 1
            out = argv[i]
        else:
            print(__doc__)
            return 2
        i += 1
    sys.path.insert(0, RIDELIB)
    import ridelib as R
    bow = shape(R, BOW, target)
    zone = shape(R, art, target)
    diff = zone - bow
    keep = [(k, c) for k, c in enumerate(R.CS) if KEEP[0] <= c <= KEEP[1]]
    print(f'\n{art} less {BOW}, each referred to its own 20-100 ms (dB):')
    print('   Hz  ' + ''.join(f'{a:>5}-{b:<5}' for a, b in WINS))
    table = {}
    for k, c in keep:
        cells = []
        for w, (a, b) in enumerate(WINS):
            ok = (a, b) == (0, 20) or (b - a) >= 80 or resolvable(c, a, b)
            cells.append(float(diff[w, k]) if ok else None)
        table[f'{c:.1f}'] = cells
        print(f'{c:6.0f} ' + ''.join('     .     ' if v is None else f'{v:+9.1f}  ' for v in cells))
    print('\nthe bow alone, each band against its own 20-100 ms (dB):')
    for k, c in keep:
        print(f'{c:6.0f} ' + ''.join(f'{v:+9.1f}  ' for v in bow[:, k]))
    if out:
        with open(out, 'w', encoding='utf-8') as fh:
            json.dump({'art': art, 'bow': BOW, 'wins_ms': WINS, 'diff_db': table,
                       'bow_db': {f'{c:.1f}': [float(v) for v in bow[:, k]] for k, c in keep}},
                      fh, indent=1)
        print(f'wrote {out}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
