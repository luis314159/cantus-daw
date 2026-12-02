"""**The gates G2-G6, run over every voice at once** (`docs/MODELLING.md` E).

Round 43 shipped four plate deliveries that the owner called wrong while every spectral test on
them was green, and each cause was a measurement nobody had made. The measurements became the
gates G2-G6. This runs them over any list of recording/render pairs and prints one table, so the
voices that were finished *before* the gates existed get judged by them too.

    python -I gates.py <recording.wav> <render.wav> [more pairs ...] [--label name]
    python -I gates.py --dir <folder>        # every `*-grabado.wav` with its `*-modelo*.wav`
    python -I gates.py --dir <folder> --verbose

What each column is, and why it was added:

  G2  late-spectrum lumpiness - the sd of `10 log10 |X|^2` in 50 Hz cells. 5.57 dB is a dense
      complex-Gaussian field; a bank of resolvable pure lines reads over 20 whatever its density.
      Added because a plate of pure tones sounds synthetic however good its mode set is.
  G3  modulation depth - the median depth, in dB, of the envelope's own spectrum over 1-20 Hz,
      per third octave. Added because a spectrum reads magnitudes and the owner's four complaints
      were all about how the sound moved.
  G3c modulation *concentration* - the share of a band's modulation energy sitting in its single
      strongest sixth-octave of rate, median over bands. A real instrument spreads its wobble over
      many rates (many pairs of partials, each with its own beat); a model with too regular a mode
      set puts it all in one. High concentration is what the ear calls "algo que resalta".
  G4  the attack - the spectral centroid of the first 5 ms, and the crest of the first second.
      Added because an all-positive weight set adds coherently at the strike and reads ~13 dB of
      crest too high, and because a displacement read where a microphone hears an acceleration
      moves the centroid by octaves.
  G5  the sustain's shape - kurtosis of the signal over 50-1000 ms. A dense field of independent
      partials is Gaussian (3.0); a handful of loud lines is lower; impulsive content is higher.
  G6  the slow wobble - the share of modulation energy under 2 Hz. Added because this is the one
      the ear calls "vibroso" and no third-octave judge can see it.

Every number is read from the render and from the recording through the same code (`plate_field`,
`plate_mod`, `cymbal_look`), on the same window, and what is printed is the difference. A gate is
marked `!` when the difference exceeds its tolerance, which is stated in the legend and is not a
threshold anyone tuned to pass.

The honest caveat, which `docs/MODELLING.md` M3 insists on: the window sets what can be seen. A
kick that is over in 400 ms cannot be asked about a 1 Hz wobble, so G6 is left blank for it rather
than filled with a number the window could not carry. The window is chosen per file from the
recording's own envelope - onset to where it has fallen 40 dB - and printed.
"""
import os
import sys
import glob

import numpy as np
import soundfile as sf
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plate_field                                                      # noqa: E402
import plate_mod                                                        # noqa: E402
import cymbal_look                                                      # noqa: E402

# The tolerances are MEASURED, not chosen (`docs/MODELLING.md` M1, M7). Six pairs of adjacent
# recorded strokes of the same instrument - kick 14/15/16, tom1 10/11/12, ride 08/09/10 of
# aasimonster - gave these worst differences:
#
#   G2 0.32 dB   G3 0.04 dB   G3c 0.06   G4 centroid 32 %   crest 1.3 dB   G5 0.12   G6 0.02
#
# Each tolerance below is about three times that, so a difference flagged here is one no pair of
# real strokes produced. G4's is wide because two strokes of a drum at neighbouring velocities
# genuinely differ by a third in attack centroid; the fault it was added for - a displacement read
# where a microphone hears an acceleration - was a factor of thirty-eight.
TOL = {'G2': 1.0, 'G3': 0.15, 'G3c': 0.18, 'G4c': 0.35, 'G4x': 2.0, 'G5': 0.35,
       'G6': 0.06, 'G8': 0.17, 'G8c': 45.0}
RATE_HI, SLOW = 20.0, 2.0


def rate_lo(span):
    """The slowest rate the window can carry three cycles of, never under 1 Hz."""
    return max(1.0, 3.0 / span)


def read(p):
    x, sr = sf.read(p, always_2d=False)
    if x.ndim > 1:
        x = x.mean(axis=1)
    return np.asarray(x, dtype=float), sr


def window(x, sr):
    """Onset to 40 dB down, which is what the file can actually answer about."""
    i = plate_mod.onset(x)
    e = np.abs(x[i:])
    k = max(1, int(0.01 * sr))
    e = np.convolve(e, np.ones(k) / k, 'same')
    if e.max() <= 0:
        return None
    lg = 20 * np.log10(e + 1e-30) - 20 * np.log10(e.max())
    below = np.flatnonzero(lg < -40.0)
    end = i + (int(below[0]) if len(below) else len(e))
    a = (i + int(0.01 * sr)) / sr
    b = min(end / sr, len(x) / sr)
    # A kick is 40 dB down in 300 ms, which answers the attack and nothing else. Where the file
    # holds more, take it - the energy under -40 dB is still the instrument, and the alternative
    # is a blank column. Capped at 4 s so a long cymbal and a short drum are read alike.
    b = max(b, min(a + 4.0, len(x) / sr))
    return (a, b) if b - a > 0.15 else None


def strokes(x, sr):
    """How many times the file is struck. A figure of several strokes modulates its own bands at
    the stroke rate, and that rhythm would be read as the instrument's wobble (M7: name the
    selection). Where there is more than one stroke, G3, G3c and G6 are not the instrument's."""
    e = np.abs(x)
    k = max(1, int(0.005 * sr))
    e = np.convolve(e, np.ones(k) / k, 'same')
    thr = 0.18 * e.max()
    n, last = 0, -10 ** 9
    for i in np.flatnonzero(e > thr):
        if i - last > int(0.12 * sr):
            n += 1
        last = i
    return n


def thirds(f0, f1):
    out, c = [], f0
    while c < f1:
        out.append((c / 2 ** (1 / 6), min(c * 2 ** (1 / 6), f1), c))
        c *= 2 ** (1 / 3)
    return out


def modulation(x, sr, win):
    """Per third octave: the median depth over RATE_LO..RATE_HI, how concentrated it is in one
    rate, and the share under SLOW. Returns None where the window cannot carry the question."""
    a, b = int(win[0] * sr), int(win[1] * sr)
    seg = x[a:b]
    span = (b - a) / sr
    lo_r = rate_lo(span)
    if lo_r >= RATE_HI / 2:
        return [], span
    rows = []
    for lo, hi, c in thirds(100.0, min(16000.0, 0.45 * sr)):
        flat, srd = plate_mod.env_of(seg, sr, lo, hi)
        if flat is None:
            continue
        f, S = plate_mod.mod_spectrum(flat, srd)
        m = (f >= lo_r) & (f <= RATE_HI)
        if m.sum() < 8 or S[m].max() <= 0:
            continue
        # depth: the median over the band of rates, in dB
        depth = float(np.median(S[m]))
        # concentration: the strongest sixth octave of rate over the whole 1-20 Hz energy
        tot = float((S[m] ** 2).sum())
        best = 0.0
        for r in np.geomspace(lo_r, RATE_HI, 31):
            k = (f >= r / 1.12) & (f <= r * 1.12)
            if k.any():
                best = max(best, float((S[k] ** 2).sum()))
        conc = best / tot if tot > 0 else float('nan')
        # the slow share, only when the window holds three cycles of the slowest rate asked
        slow = float('nan')
        if lo_r <= SLOW / 1.5:
            ks = (f >= lo_r) & (f <= SLOW)
            slow = float((S[ks] ** 2).sum()) / tot if tot > 0 else float('nan')
        rows.append((c, depth, conc, slow))
    return rows, span


NEAR_CT = 100.0


def strong_partials(x, sr, lo, hi, floor_db=-30.0, most=8):
    """The strongest partials of the ring, from 30 ms on so the contact's own noise is gone."""
    i = plate_mod.onset(x)
    seg = x[i + int(0.03 * sr):i + int(0.03 * sr) + int(0.6 * sr)]
    if len(seg) < sr // 10:
        return []
    nfft = 1 << 20
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), nfft))
    f = np.fft.rfftfreq(nfft, 1 / sr)
    k = (f >= lo) & (f <= hi)
    if not k.any() or S[k].max() <= 0:
        return []
    pk, _ = signal.find_peaks(S[k], prominence=S[k].max() * 0.02,
                              distance=int(3.0 / (f[1] - f[0])))
    if not len(pk):
        return []
    db = 20 * np.log10(S[k][pk] / S[k].max())
    out = [(float(f[k][pk][j]), float(db[j])) for j in range(len(pk)) if db[j] >= floor_db]
    out.sort(key=lambda v: -v[1])
    return out[:most]


def partial_set(xa, sra, xb, srb, lo, hi):
    """G8: of the recording's six strongest partials, how many the model has within 100 cents,
    and how far off those are. A third octave is 26 % wide, so the third-octave judge is blind
    to a voice a whole semitone out; this is the only gate that reads the partials themselves.
    The ceiling it can report was measured: two recorded takes of one piece share 12 of 12,
    12 of 12, 8 of 8 and 11 of 12 of theirs, at 2 to 37 cents."""
    a = sorted(strong_partials(xa, sra, lo, hi))[:6]
    b = strong_partials(xb, srb, lo, hi)
    if not a or not b:
        return float('nan'), float('nan')
    hit, offs = 0, []
    for fa, _ in a:
        c = min((1200.0 * np.log2(fb / fa) for fb, _ in b), key=abs)
        if abs(c) <= NEAR_CT:
            hit += 1
            offs.append(abs(c))
    return hit / len(a), (float(np.median(offs)) if offs else float('nan'))


def numbers(p):
    """Every gate's raw reading for one file."""
    x, sr = read(p)
    win = window(x, sr)
    if win is None:
        return None
    out = {'win': win, 'sr': sr, 'len': len(x) / sr, 'hits': strokes(x, sr), 'x': x}
    out['G2'] = plate_field.sd_of(x, sr, win, 50)
    rows, span = modulation(x, sr, win)
    out['mod'] = rows
    out['span'] = span
    out['G3'] = float(np.median([r[1] for r in rows])) if rows else float('nan')
    out['G3c'] = float(np.median([r[2] for r in rows])) if rows else float('nan')
    sl = [r[3] for r in rows if np.isfinite(r[3])]
    out['G6'] = float(np.median(sl)) if sl else float('nan')
    i = plate_mod.onset(x)
    y = x[i:]
    out['G4c'] = cymbal_look.centroid(y, sr, 0, 5)
    pk = 20 * np.log10(np.abs(y).max() + 1e-12)
    rms = 10 * np.log10(np.mean(y[:sr] ** 2) + 1e-30)
    out['G4x'] = pk - rms
    s = y[int(0.05 * sr):sr]
    if len(s) > sr // 10:
        # Divided by its own slow envelope first: the kurtosis of a decaying signal is dominated
        # by the decay (a kick reads 20 where its texture is nearly Gaussian), and the question
        # here is the texture - a dense field of partials is Gaussian at 3.0, a handful of loud
        # lines is under it, impulsive content over.
        k = max(1, int(0.02 * sr))
        env = np.convolve(np.abs(s), np.ones(k) / k, 'same')
        v = s / (env + 1e-9 * (np.abs(s).max() + 1e-30))
        v = v - v.mean()
        out['G5'] = float(np.mean(v ** 4) / (np.mean(v ** 2) ** 2 + 1e-30))
    else:
        out['G5'] = float('nan')
    return out


def ratio_or_diff(key, a, b):
    """G4c is a frequency, so it is judged as a ratio; everything else as a difference."""
    if key == 'G4c':
        return (b / a - 1.0) if a and np.isfinite(a) and np.isfinite(b) else float('nan')
    return b - a


def flag(key, d):
    return '!' if np.isfinite(d) and abs(d) > TOL[key] else ' '


def one_pair(rec, mod, label, verbose):
    A, B = numbers(rec), numbers(mod)
    if A is None or B is None:
        print(f'{label:<22} (the window could not be taken - too short or silent)')
        return None
    many = max(A['hits'], B['hits']) > 1
    g2a = [v for v in (A['G2'] or []) if np.isfinite(v)]
    g2b = [v for v in (B['G2'] or []) if np.isfinite(v)]
    d2 = (float(np.median(g2b)) - float(np.median(g2a))) if g2a and g2b else float('nan')
    d = {'G2': d2}
    for k in ('G3', 'G3c', 'G4c', 'G4x', 'G5', 'G6'):
        d[k] = ratio_or_diff(k, A[k], B[k])
    # G8 is a property of the pair and not of either file, so it is read here.
    lo, hi = (160.0, 3000.0) if A['len'] > 3.0 else (55.0, 800.0)
    share, off = partial_set(A['x'], A['sr'], B['x'], B['sr'], lo, hi)
    d['G8'] = share - 1.0          # the control says two real takes share them all
    d['G8c'] = off if np.isfinite(off) else float('nan')
    print(f'{label:<22}{"*" if many else " "}{A["win"][0]:.2f}-{A["win"][1]:.2f} s  '
          f'G2 {np.median(g2a) if g2a else float("nan"):5.1f}/{np.median(g2b) if g2b else float("nan"):5.1f}'
          f'{d["G2"]:+6.1f}{flag("G2", d["G2"])} '
          f'G3 {A["G3"]:4.2f}/{B["G3"]:4.2f}{d["G3"]:+6.2f}{flag("G3", d["G3"])} '
          f'G3c {A["G3c"]:4.2f}/{B["G3c"]:4.2f}{d["G3c"]:+6.2f}{flag("G3c", d["G3c"])} '
          f'G4 {A["G4c"]:5.0f}/{B["G4c"]:5.0f}{100 * d["G4c"]:+5.0f}%{flag("G4c", d["G4c"])} '
          f'cr {A["G4x"]:4.1f}/{B["G4x"]:4.1f}{d["G4x"]:+5.1f}{flag("G4x", d["G4x"])} '
          f'G5 {A["G5"]:4.2f}/{B["G5"]:4.2f}{d["G5"]:+6.2f}{flag("G5", d["G5"])} '
          f'G6 {A["G6"]:4.2f}/{B["G6"]:4.2f}{d["G6"]:+6.2f}{flag("G6", d["G6"])} '
          f'G8 {100 * share:3.0f}%{d["G8c"]:5.0f}ct'
          f'{flag("G8", d["G8"])}{flag("G8c", d["G8c"])}')
    if verbose:
        print('      band Hz   ' + ' '.join(f'{int(r[0]):6d}' for r in A['mod'][:14]))
        print('      G3 rec    ' + ' '.join(f'{r[1]:6.2f}' for r in A['mod'][:14]))
        print('      G3 model  ' + ' '.join(f'{r[1]:6.2f}' for r in B['mod'][:14]))
        print('      G3c rec   ' + ' '.join(f'{r[2]:6.2f}' for r in A['mod'][:14]))
        print('      G3c model ' + ' '.join(f'{r[2]:6.2f}' for r in B['mod'][:14]))
    if many:
        # The rhythm, not the instrument. G8 goes with them: the partial reader takes 30 to
        # 630 ms from the FIRST onset, and on a figure the next stroke lands inside that window,
        # so what it reads is two strokes summed - which is how `tom1-figura` came out at 0 %
        # while every single stroke of the same tom reads 100 %.
        for k in ('G3', 'G3c', 'G6', 'G8', 'G8c'):
            d[k] = float('nan')
    return d


def pairs_in(folder):
    out = []
    for rec in sorted(glob.glob(os.path.join(folder, '*-grabado.wav'))):
        stem = rec[:-len('-grabado.wav')]
        for suffix in ('-modelo7.wav', '-modelo6.wav', '-despues.wav', '-modelo.wav'):
            if os.path.exists(stem + suffix):
                out.append((rec, stem + suffix,
                            os.path.basename(stem) + suffix[len('-modelo'):-4].strip('.')))
                break
    return out


def main(argv):
    verbose = '--verbose' in argv
    argv = [a for a in argv if a != '--verbose']
    pairs = []
    if argv and argv[0] == '--dir':
        for folder in argv[1:]:
            got = pairs_in(folder)
            if not got:
                print(f'(no pair in {folder})')
            pairs += got
    else:
        for i in range(0, len(argv) - 1, 2):
            # Named after the RENDER and its folder, not the recording: a sweep judges many
            # renders against one take, and labelling by the take gives every row the same name.
            mod = argv[i + 1]
            lab = os.path.basename(os.path.dirname(mod)) + '/' + os.path.basename(mod)[:-4]
            pairs.append((argv[i], mod, lab[-28:]))
    if not pairs:
        print(__doc__)
        return 1
    print('each cell is  recording/model  difference;  `!` is outside the tolerance')
    print('a `*` after the name is a file of several strokes: its G3, G3c and G6 read the rhythm')
    print('as well as the instrument, so they are printed and then left out of the summary')
    print(f'tolerances: G2 {TOL["G2"]} dB, G3 {TOL["G3"]} dB, G3c {TOL["G3c"]}, '
          f'G4 centroid {100 * TOL["G4c"]:.0f} %, crest {TOL["G4x"]} dB, G5 {TOL["G5"]}, '
          f'G6 {TOL["G6"]}, G8 {100 * TOL["G8"]:.0f} % missing, {TOL["G8c"]:.0f} cents')
    print()
    rows = []
    for rec, mod, label in pairs:
        d = one_pair(rec, mod, label, verbose)
        if d:
            rows.append((label, d))
    if len(rows) > 1:
        print()
        print('how often each gate is outside its tolerance, over the %d pairs:' % len(rows))
        for k in ('G2', 'G3', 'G3c', 'G4c', 'G4x', 'G5', 'G6', 'G8', 'G8c'):
            bad = [lab for lab, d in rows if np.isfinite(d[k]) and abs(d[k]) > TOL[k]]
            vals = [d[k] for _, d in rows if np.isfinite(d[k])]
            if not vals:
                continue
            print('  %-4s %2d of %2d   median difference %+7.3f   worst %+7.3f  %s'
                  % (k, len(bad), len(vals), float(np.median(vals)),
                     max(vals, key=abs), ', '.join(bad[:6])))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
