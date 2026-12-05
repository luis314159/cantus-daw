"""Where a ride is struck, as a drive: each zone's third octaves against the bow's, and the Rust
table the plate voice reads (`crates/cantus-dsp/src/pulsus_struck_plate_zones_data.rs`).

A zone is one plate struck somewhere else (DESIGN section 3.1: one mode set, one bank), so what a
zone changes is how much of the stroke each mode is given. That is read here from the recordings,
the way round 43's zone study read it (`ride-data/s16_zones.py`): takes **matched by drive** (the
Ride channel's 0-20 ms level over 200-800 Hz, nearest a common target) so that what is left is the
place and not the force, then the third octaves of each zone less the bow's.

**The window is 20-100 ms, and why.** The first 20 ms hold the stick's click, which the plate's
field already carries as a share of each band's own modal energy (it follows the drive by itself);
counting it here would give the click twice (`M19`). Past 100 ms each band is ruled by its
longest-lived modes, so a later window reads the zone's decay as well as its drive - the edge rings
1.3-1.5 times longer than the bow, which a drive table cannot and must not imitate. 20-100 ms is the
injection with the click gone and the decays not yet in charge. Two takes a zone, their decibels
averaged; bands under 200 Hz (the stand and the floor, `M6`) and over 12.7 kHz are held flat, and
a band either take reads within 60 dB of its own floor is left to its neighbours.

    python -I plate_zones.py [--target DB] [--check]

`--check` prints the tables without writing. Needs round 43's `ridelib.py` (the takes, their fades
divided out) from `F:/projects/cantus-work/tympanum-r43/cymbals/ride-data` (`--ridelib DIR`).
"""
import json
import os
import sys

import numpy as np

RIDELIB = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                    '../../crates/cantus-dsp/src/pulsus_struck_plate_zones_data.rs'))
ZONES = [('BELL', 'Ride_shank_bell'), ('EDGE', 'Ride_rest')]
BOW = 'Ride_tip'
WINDOW_MS = (20, 100)
KEEP = (200.0, 12700.0)


def drive(R, art, take):
    with open(os.path.join(RIDELIB, f'targets-{art}.json'), encoding='utf-8') as fh:
        d = json.load(fh)
    a = np.array([np.nan if v is None else v for v in d['takes'][take]['Ride']['levels_db'][0]])
    k = (R.CS >= 200) & (R.CS <= 800) & np.isfinite(a)
    return 10 * np.log10(np.sum(10 ** (a[k] / 10)))


def thirds(R, y, sr):
    a, b = WINDOW_MS
    s = y[int(a * sr / 1000):int(b * sr / 1000)]
    S = np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 16)) ** 2 / len(s)
    f = np.fft.rfftfreq(1 << 16, 1 / sr)
    return np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30)
                     for c in R.CS])


def zone_db(R, art, target, takes=2):
    ts = R.takes(art)
    d = {t: drive(R, art, t) for t in ts}
    best = sorted(ts, key=lambda t: abs(d[t] - target))[:takes]
    rows = []
    for t in best:
        y, sr, _, _ = R.prepare(art, 'Ride', t)
        rows.append(thirds(R, y, sr))
        print(f'  {art}: take {t}, drive {d[t]:.1f} dB')
    rows = np.array(rows)
    ok = np.all(rows > rows.max(axis=1, keepdims=True) - 60.0, axis=0)
    return rows.mean(axis=0), ok


def main(argv):
    global RIDELIB
    target, check = -33.0, False
    i = 0
    while i < len(argv):
        if argv[i] == '--target':
            i += 1
            target = float(argv[i])
        elif argv[i] == '--ridelib':
            i += 1
            RIDELIB = argv[i]
        elif argv[i] == '--check':
            check = True
        else:
            print(__doc__)
            return 2
        i += 1
    sys.path.insert(0, RIDELIB)
    import ridelib as R
    bow, bow_ok = zone_db(R, BOW, target)
    tables = {}
    for name, art in ZONES:
        z, ok = zone_db(R, art, target)
        diff = z - bow
        # **The level is matched over 1-12.7 kHz, not on the drive.** The drive match is a
        # 200-800 Hz level, and that is exactly the band the edge couples ~9 dB less to (DESIGN
        # section 3.1, `Ride_rest`'s acceptance test), so matching on it leaves the edge's takes
        # 18 dB softer than the bow's and calls a quieter stroke a different place. Over 1 kHz
        # the stick meets the same bronze wherever it lands (the contact's brightening is the
        # stroke's, section 1.6), so the median there is set to 0 and what is left is the place.
        hi = (R.CS >= 1000) & (R.CS <= KEEP[1]) & ok & bow_ok
        offset = float(np.median(diff[hi])) if np.any(hi) else 0.0
        print(f'  {name}: level matched over 1-12.7 kHz by {-offset:+.1f} dB')
        diff = diff - offset
        rows = []
        for c, v, good in zip(R.CS, diff, ok & bow_ok):
            if KEEP[0] <= c <= KEEP[1] and good:
                rows.append((float(c), float(v)))
        tables[name] = rows
        print(f'{name} ({art} less {BOW}, {WINDOW_MS[0]}-{WINDOW_MS[1]} ms): ' +
              ' '.join(f'{c:.0f}:{v:+.1f}' for c, v in rows))
    if check:
        return 0
    with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('//! Where a ride is struck, as a drive: each zone\'s third octaves less the bow\'s over\n')
        fh.write(f'//! {WINDOW_MS[0]}-{WINDOW_MS[1]} ms, takes matched by drive (target {target:.1f} dB). Generated by\n')
        fh.write('//! `tools/tympanum-phys/plate_zones.py` from DRSKit\'s ride takes - never edited by hand.\n')
        for name, rows in tables.items():
            fh.write(f'\n/// `{dict(ZONES)[name]}` less `{BOW}`: (Hz, dB).\n')
            fh.write(f'pub(crate) const {name}: &[(f64, f32)] = &[\n')
            for c, v in rows:
                fh.write(f'    ({c:.1f}, {v:.2f}),\n')
            fh.write('];\n')
    print(f'wrote {OUT}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
