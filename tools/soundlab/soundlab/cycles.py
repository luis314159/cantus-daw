"""Cycle by cycle: the jitter (the period's change from one cycle to the next) and the shimmer
(the level's), read on each cycle's own event (winds, the deep analysis).

**The method.** The pitch-synchronous split (`psync.split`) gives the phase path and the mean
period's shape. The shape's most prominent extremum (largest |value|, its sign kept) is the
cycle's **event** — on a beating reed the closing, as the glottal closure is in a voice. In
each cycle the event is searched within +-0.2 of a period of where the phase path expects it,
on the note low-passed at min(12 f0, 6 kHz) and upsampled 4 times, its time refined by a
parabola fitted over +-2 % of a period around the extremum (three samples are not enough on
the broad peak of a low note: they left 0.18 % of jitter on a clean 104 Hz tone). Then, as Praat reads pulses:

    jitter (local, %)   = mean |T_c - T_c-1| / mean T,  T_c = tau_c+1 - tau_c
    shimmer (local, dB) = mean |20 log10 (A_c+1 / A_c)|,  A_c the event's height

For i.i.d. Gaussian period errors of relative sd s the local jitter is 2 s / sqrt(pi) =
1.128 s, and alike for the shimmer. A whole-period cross-correlation (the first version of
this file) read only 0.45 of a known jitter: a period-long window averages each cycle with its
neighbour. **What it cannot see (M3):** additive noise moves the event (a noise at -30 dB re
the harmonics adds about 0.1 % of apparent jitter; `tests/test_winds_deep.py` pins that floor),
and a waveform with two extrema of nearly equal height can swap them from cycle to cycle —
`flips` counts the cycles whose event jumped by over a quarter of a period, which are left
out.
"""
import numpy as np
from scipy import signal

UP = 4


def events(x, sr, sp):
    """(tau: each cycle's event time in s, amp: its height, sign) over the split's cycles."""
    x = np.asarray(x, float)
    w = sp["H"].mean(axis=0)
    P = len(w)
    j = int(np.argmax(np.abs(w)))
    sgn = 1.0 if w[j] >= 0 else -1.0
    pe = j / P
    fc = min(12 * sp["f_med"], 6000.0, 0.45 * sr)
    y = signal.sosfiltfilt(signal.butter(6, fc, fs=sr, output="sos"), x)
    yu = signal.resample_poly(y, UP, 1) * sgn
    phi = sp["phi"]
    n = np.arange(len(phi), dtype=float)
    cyc = sp["c0"] + np.arange(sp["K"]) + pe
    expect = np.interp(cyc, phi, n) * UP
    half = 0.2 * sr / sp["f_med"] * UP
    hw = max(2, int(round(0.02 * sr / sp["f_med"] * UP)))   # the parabola: +-2 % of a period
    tau, amp = [], []
    for e in expect:
        a, b = int(max(1, e - half)), int(min(len(yu) - 2, e + half))
        if b <= a + 2:
            tau.append(np.nan)
            amp.append(np.nan)
            continue
        i = a + int(np.argmax(yu[a:b]))
        lo, hi = max(0, i - hw), min(len(yu), i + hw + 1)
        u = np.arange(lo, hi) - i
        c2, c1, c0 = np.polyfit(u, yu[lo:hi], 2)
        d = float(np.clip(-c1 / (2 * c2), -hw, hw)) if c2 < 0 else 0.0
        tau.append((i + d) / (UP * sr))
        amp.append(c0 + c1 * d + c2 * d * d)
    return np.array(tau), np.array(amp), sgn


def jitter_shimmer(x, sr, sp, a=None, b=None):
    """Local jitter (%) and shimmer (dB) over the cycles whose event lies in [a, b) s, with
    the count of cycle pairs used and of `flips` left out. Events under a third of the
    median height are left out too (an attack, a release, a gap)."""
    tau, amp, _ = events(x, sr, sp)
    ok = np.isfinite(tau)
    if a is not None:
        ok &= (tau >= a) & (tau < b)
    med = np.nanmedian(amp[ok]) if ok.any() else np.nan
    ok &= amp > med / 3
    T = np.diff(tau)
    pair = ok[:-1] & ok[1:]
    Tm = np.nanmedian(T[pair]) if pair.any() else np.nan
    flip = pair & (np.abs(T - Tm) > 0.25 * Tm)
    good = pair & ~flip
    idx = np.nonzero(good[:-1] & good[1:])[0]
    if len(idx) < 8:
        return None
    dT = np.abs(T[idx + 1] - T[idx])
    L = 20 * np.log10(np.maximum(amp, 1e-12))
    dL = np.abs(L[idx + 1] - L[idx])
    return {"jitter_pct": float(100 * dT.mean() / T[good].mean()), "shimmer_db": float(dL.mean()),
            "cycles": int(len(idx)), "flips": int(flip.sum())}
