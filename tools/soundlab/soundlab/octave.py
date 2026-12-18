"""Which octave a note sounds in: subharmonic summation (Hermes 1988) and the odd/even test.

A reed on a conical bore can flip to its second register, where the period is still the
note's but the odd partials (1, 3, 5...) sink 25-40 dB under the even ones: the ear hears the
octave above. A period tracker started at the note's frequency reads the note (the waveform
still repeats every 1/f); it is octave-blind. Round 2 of the winds found v6 and v7 playing
alto A-flat 3 and tenor D3 an octave up through such a check (`docs/winds/analysis.md` 7.1).

- `shs_f0(y, sr, lo, hi)`: the candidate f in [lo, hi) maximising
  sum_k h^(k-1) |S(k f)|, k = 1..15, h = 0.84 (Hermes's compression), on a 1 s Hann
  spectrum of the held part (0.3-1.3 s, or what there is), magnitudes in dB above a floor
  (log compression, so one strong partial does not decide): the pitch a listener names.
- `odd_even_db(y, sr, f)`: the power of partials 1, 3, 5, 7 re 2, 4, 6, 8 (dB). A
  saxophone's own lies within about +-8 dB; the second register reads -20 or less.
- `sounds_at(y, sr, f)`: both - SHS within 50 cents of f and odd/even over -15 dB.
"""
import numpy as np

H = 0.84


def _spectrum(y, sr, t0=0.3, t1=1.3):
    y = np.asarray(y, float)
    a, b = int(t0 * sr), int(t1 * sr)
    if b > len(y):
        a, b = max(0, len(y) - int(1.0 * sr)), len(y)
    z = y[a:b]
    n = 1 << int(np.ceil(np.log2(len(z) * 4)))
    S = np.abs(np.fft.rfft(z * np.hanning(len(z)), n))
    return np.fft.rfftfreq(n, 1.0 / sr), S


def _peak(fr, S, f, tol):
    df = fr[1]
    i0, i1 = int(np.ceil((f - tol) / df)), int(np.floor((f + tol) / df)) + 1
    i0, i1 = max(i0, 0), min(i1, len(S))
    return float(S[i0:i1].max()) if i1 > i0 else 0.0


def shs_f0(y, sr, lo=50.0, hi=1500.0, kmax=15, t0=0.3, t1=1.3):
    fr, S = _spectrum(y, sr, t0, t1)
    L = 20 * np.log10(S / (S.max() + 1e-30) + 1e-12)
    L = np.maximum(L + 60.0, 0.0)              # dB above a floor 60 dB under the top
    cands = 2 ** np.arange(np.log2(lo), np.log2(hi), 1 / 96)
    best, fb = -1.0, np.nan
    for f in cands:
        ks = np.arange(1, kmax + 1)
        ks = ks[ks * f < sr / 2 - 1000]
        tol = max(fr[1], 0.015 * f)
        sc = sum(H ** (k - 1) * _peak(fr, L, k * f, tol) for k in ks)
        if sc > best:
            best, fb = sc, f
    return float(fb)


def odd_even_db(y, sr, f, t0=0.3, t1=1.3):
    fr, S = _spectrum(y, sr, t0, t1)
    P = S ** 2
    tol = max(3 * fr[1], 0.02 * f)
    odd = sum(_peak(fr, P, k * f, tol) for k in (1, 3, 5, 7))
    even = sum(_peak(fr, P, k * f, tol) for k in (2, 4, 6, 8))
    return float(10 * np.log10((odd + 1e-30) / (even + 1e-30)))


def sounds_at(y, sr, f, cents=50.0, odd_min=-15.0, t0=0.3, t1=1.3):
    """(ok, shs f0, odd/even dB) over [t0, t1) s."""
    f0 = shs_f0(y, sr, lo=f / 2.6, hi=f * 2.6, t0=t0, t1=t1)
    oe = odd_even_db(y, sr, f, t0, t1)
    ok = np.isfinite(f0) and abs(1200 * np.log2(f0 / f)) < cents and oe > odd_min
    return bool(ok), f0, oe


def sounds_throughout(y, sr, f, held, start=0.3, win=1.0):
    """sounds_at on every 1 s window of the held note (from `start` to `held` s, the last
    window ending there): a reed can flip register a second into the note. Returns (ok, the
    worst window's shs f0, its odd/even dB)."""
    t0s = list(np.arange(start, max(held - win, start) + 1e-9, win))
    if held - win > start and t0s[-1] < held - win - 1e-6:
        t0s.append(held - win)
    worst = None
    for t0 in t0s:
        r = sounds_at(y, sr, f, t0=t0, t1=t0 + win)
        if worst is None or (not r[0] and worst[0]) or (r[0] == worst[0] and r[2] < worst[2]):
            worst = r
    return worst
