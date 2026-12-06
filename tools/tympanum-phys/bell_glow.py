"""**The bell's attack**: what a bell stroke holds in its first hundred milliseconds that its own
modes do not, per third octave, as a burst of band noise with a level and a time constant - and
the Rust table the plate's field plays it from (`pulsus_struck_plate_bell_glow_data.rs`).

Round 45's bell family plays the bell's own lines and decays, and the judge then reads it 10-25 dB
short in its first 100 ms in almost every band. The bell's own takes say what that is: its 0-20 ms
stands over its 20-100 ms by +10.6 dB at 250 Hz, +8.4 at 1.26 kHz, +13.2 at 5 kHz (six takes,
take-to-take sd 0.3-1.5 dB, 3.3 at 5 kHz), where the bow's does by -4 to +5 with an sd up to 4.4 -
and by 100-400 ms the bell's 250 Hz band has fallen 29 dB. Content that lasts milliseconds to
tens of them and is gone before the lines rule (`M3`: a 0-20 ms Hann window cannot see a 1 ms
click, so this is not one).

What is fitted, per band: the family's render (`ride_listen_dump`'s `modelo7f`) is brought to the
recording's level on the sustain (the median difference over 400 Hz-2.5 kHz in the 0.4-2 s
stretches, where the lines rule both); what the recording holds over the render in each early
stretch (0-20, 20-100, 100-400 ms, Hann, `ridelib.thirds`) is the excess; and a burst
`A^2 exp(-2t/tau)` read through the same windows is fitted to it, `tau` on a grid from 2 to 150 ms.
`A^2` is stated against the render's own band level in 0-20 ms, so the voice can play it as a
**share of the band's modal energy at the strike** - self-calibrating at every velocity, as the
stick's click is. Both numbers are inputs (`M14`); what stays testable is the split of the first
20 ms (0-5, 5-10, 10-20), the attack gates (G4) and the judge's later cells.

    python -I bell_glow.py <family render.wav> [--takes 05,06,07,08] [--check]
"""
import os
import sys

import numpy as np
import soundfile as sf

RIDELIB = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
ART = 'Ride_shank_bell'
OUT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                    '../../crates/cantus-dsp/src/pulsus_struck_plate_bell_glow_data.rs'))
EARLY = [(0, 20), (20, 100), (100, 400)]
LATE = [(400, 1000), (1000, 2000)]
KEEP = (200.0, 12700.0)


def windowed(sr, a, b, tau):
    """A burst's mean square through a Hann window over [a, b) ms, per unit `A^2`."""
    t = np.arange(int(a * sr / 1000), int(b * sr / 1000)) / sr
    h = np.hanning(len(t))
    return float(np.sum(h * h * np.exp(-2.0 * t / tau)) / np.sum(h * h))


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    render, takes, check = argv[0], ['05', '06', '07', '08'], False
    i = 1
    while i < len(argv):
        if argv[i] == '--takes':
            i += 1
            takes = argv[i].split(',')
        elif argv[i] == '--check':
            check = True
        i += 1
    sys.path.insert(0, RIDELIB)
    import ridelib as R
    wins = EARLY + LATE
    rec = []
    for t in takes:
        y, sr, _, _ = R.prepare(ART, 'Ride', t)
        rec.append(R.thirds(y, sr, wins=wins))
    rec = 10 * np.log10(np.mean(10 ** (np.array(rec) / 10), axis=0))
    x, rsr = sf.read(render, always_2d=True)
    m = 0.5 * (x[:, 0] + x[:, 1])
    o = R.onset(m)
    ren = R.thirds(m[max(o - int(0.001 * rsr), 0):], rsr, wins=wins)
    keep = [(k, c) for k, c in enumerate(R.CS) if KEEP[0] <= c <= KEEP[1]]
    mid = [k for k, c in keep if 400 <= c <= 2500]
    gain = float(np.median((rec[3:, :] - ren[3:, :])[:, mid]))
    ren = ren + gain
    print(f'render brought up {gain:+.1f} dB on the sustain (0.4-2 s, 400 Hz-2.5 kHz)')
    # Capped at 150 ms (a T60 of a second): past that an excess is the sustain itself, which a
    # burst must not stand in for (`M35`), and the fit says so by pegging at the cap.
    taus = np.exp(np.linspace(np.log(0.002), np.log(0.15), 120))
    rows = []
    print('    Hz   excess 0-20 / 20-100 / 100-400 dB   share dB  tau ms  fit rms dB')
    for k, c in keep:
        ex = 10 ** (rec[:3, k] / 10) - 10 ** (ren[:3, k] / 10)
        exdb = [10 * np.log10(v / 10 ** (ren[w, k] / 10)) if v > 0 else -np.inf
                for w, v in enumerate(ex)]
        if ex[0] <= 0:
            print(f'{c:6.0f}   ' + ' / '.join(f'{v:+5.1f}' for v in exdb) + '   none')
            continue
        best = None
        for tau in taus:
            b = np.array([windowed(rsr, a, z, tau) for a, z in EARLY])
            use = ex > 0
            # The amplitude that fits the windows that hold an excess, in the log.
            la = np.mean(np.log10(ex[use]) - np.log10(b[use]))
            pred = 10 ** la * b
            err = np.where(use, 10 * np.log10(np.maximum(pred, 1e-30) / np.where(use, ex, 1.0)),
                           np.maximum(0.0, 10 * np.log10(np.maximum(pred, 1e-30)
                                                          / 10 ** (ren[:3, k] / 10)) + 6.0))
            rms = float(np.sqrt(np.mean(err ** 2)))
            if best is None or rms < best[0]:
                best = (rms, tau, 10 ** la)
        rms, tau, a2 = best
        share = 10 * np.log10(a2 / 10 ** (ren[0, k] / 10))
        rows.append((float(c), share, tau * 1000.0))
        print(f'{c:6.0f}   ' + ' / '.join(f'{v:+5.1f}' for v in exdb) +
              f'   {share:+7.1f}  {tau * 1000:6.1f}  {rms:6.2f}')
    if check:
        return 0
    with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('//! The bell\'s attack as a burst a band: its level as a share of the band\'s modal energy\n')
        fh.write('//! at the strike (dB) and its time constant (ms). Generated by\n')
        fh.write('//! `tools/tympanum-phys/bell_glow.py` from DRSKit\'s bell takes '
                 f'({",".join(takes)}) against the bell\n//! family\'s render - never edited by hand.\n\n')
        fh.write('/// (Hz, share dB, tau ms), ascending.\n')
        fh.write('pub(crate) const BELL_GLOW: &[(f64, f32, f32)] = &[\n')
        for c, s, t in rows:
            fh.write(f'    ({c:.1f}, {s:.2f}, {t:.2f}),\n')
        fh.write('];\n')
    print(f'wrote {OUT}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
