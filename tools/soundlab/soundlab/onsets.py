"""Per-harmonic onset rates (winds, W0; winds-design.md §5.1 "the attack at full resolution",
gate WG3).

Each harmonic's envelope through the attack is read from a short-time spectrum: a
Blackman-Harris window of four periods of the note's steady f0 (its main lobe ends at the
neighbouring harmonics, its sidelobes are 92 dB down: with a Hann window of three periods, a
neighbour already at its steady level leaked through the first sidelobe at -31 dB and hid the
lower half of a late harmonic's rise), hopped by 1 ms, zero-padded 4x; harmonic n's level in
a frame is the largest bin within n f0 +- f0 / 5 (a scoop of up to a third of a semitone at
the start stays inside), scaled so a steady sinusoid reads its amplitude. Per harmonic:

- its steady level S_n (the median over the steady window) and its floor (the median before
  the onset, or the 5th percentile);
- `t20_ms`, `t3_ms`: when it first reaches S_n - 20 dB and S_n - 3 dB, from the note's onset;
- `rate_db_s`: the slope of a straight line through its dB envelope from max(S_n - 30,
  floor + 6) to S_n - 6 dB (at least 10 dB and 4 frames, else None): the growth rate the
  clarinet literature quotes (475 dB/s for the fundamental, Li et al. 2016);
- `delay_ms`: t20 against the fundamental's.

**Why the window does not bias the rate (M3).** A level growing linearly in dB is an
exponential; a window over an exponential returns the same exponential times a constant, so
the slope is exact and only the level shifts — by (alpha sigma)^2 / 2 nepers for the window's
spread sigma: under 0.1 dB at 475 dB/s and 233 Hz. The window does cap what can be read: the
fit's top (S_n - 6 dB) must lie half a window before the partial stops growing, or the window
rounds the knee into the slope. At 1500 dB/s that is 4 ms, so the window (17 ms at 233 Hz,
38 ms at 104 Hz) reads the knee: `tests/test_winds.py` pins 300-1500 dB/s at 233 and 523 Hz
and 300-900 dB/s at 104 Hz, and the faster rates there read low.
"""
import numpy as np

from .core import bh_window

NH = 10


def harmonic_levels(x, sr, f0, nh=NH, periods=4.0, hop_s=0.001, t_from=0.0, t_to=None):
    """(frame centres s, levels dB [nh, frames]) between t_from and t_to (s)."""
    L = int(round(periods * sr / f0))
    hop = max(int(hop_s * sr), 1)
    a = max(int(t_from * sr) - L // 2, 0)
    b = len(x) if t_to is None else min(int(t_to * sr) + L // 2, len(x))
    seg = x[a:b]
    if len(seg) < L + hop:
        return np.array([]), np.zeros((nh, 0))
    nfft = 1 << int(np.ceil(np.log2(4 * L)))
    w = bh_window(L)
    starts = np.arange(0, len(seg) - L, hop)
    fr = np.fft.rfftfreq(nfft, 1 / sr)
    out = np.full((nh, len(starts)), -200.0)
    g = 2.0 / w.sum()
    for blk in range(0, len(starts), 512):
        st = starts[blk:blk + 512]
        frames = seg[st[:, None] + np.arange(L)[None, :]] * w
        S = np.abs(np.fft.rfft(frames, nfft, axis=1)) * g
        for n in range(1, nh + 1):
            sel = (fr >= (n - 0.2) * f0) & (fr <= (n + 0.2) * f0)
            if not sel.any():
                continue
            out[n - 1, blk:blk + len(st)] = 20 * np.log10(S[:, sel].max(axis=1) + 1e-12)
    t = (a + starts + L / 2) / sr
    return t, out


def _first(t, v, thr):
    i = np.nonzero(v >= thr)[0]
    return None if not len(i) else float(t[i[0]])


def onsets(x, sr, f0, t_on, steady, nh=NH):
    """The per-harmonic onset readings of a note (mono x) with steady f0, onset t_on (s) and a
    steady window (a, b) s. A dict of vectors (index n - 1) and scalars."""
    a, b = steady
    t, A = harmonic_levels(x, sr, f0, nh, t_from=max(t_on - 0.06, 0.0), t_to=min(b, t_on + 0.8))
    if not len(t):
        return {}
    t_steady = (t >= a) & (t <= b)
    if t_steady.sum() < 5:
        t_steady = t >= t[-1] - 0.1
    pre = t < t_on - 0.01
    rates, t20, t3 = [], [], []
    for n in range(nh):
        e = A[n]
        S = float(np.median(e[t_steady]))
        floor = float(np.median(e[pre])) if pre.sum() >= 5 else float(np.percentile(e, 5))
        if S - floor < 15 or S < A[:, t_steady].max() - 60:
            rates.append(None)
            t20.append(None)
            t3.append(None)
            continue
        live = t >= t_on - 0.02
        x20, x3 = _first(t[live], e[live], S - 20), _first(t[live], e[live], S - 3)
        t20.append(None if x20 is None else 1000 * (x20 - t_on))
        t3.append(None if x3 is None else 1000 * (x3 - t_on))
        lo, hi = max(S - 30, floor + 6), S - 6
        rate = None
        if hi - lo >= 10:
            i_lo = np.nonzero(live & (e >= lo))[0]
            if len(i_lo):
                i_hi = np.nonzero((np.arange(len(e)) > i_lo[0]) & (e >= hi))[0]
                if len(i_hi) and i_hi[0] - i_lo[0] >= 3:
                    s = slice(i_lo[0], i_hi[0] + 1)
                    rate = float(np.polyfit(t[s], e[s], 1)[0])
        rates.append(rate)
    d0 = t20[0]
    out = {"n": list(range(1, nh + 1)), "rate_db_s": rates, "t20_ms": t20, "t3_ms": t3,
           "delay_ms": [None if (v is None or d0 is None) else v - d0 for v in t20]}
    if rates[0] is not None:
        out["rate_h1_db_s"] = rates[0]
    ok = [(k + 1, v) for k, v in enumerate(t20) if v is not None]
    if len(ok) >= 4:
        from scipy.stats import spearmanr
        out["order_rho"] = float(spearmanr([k for k, _ in ok], [v for _, v in ok])[0])
    return out
