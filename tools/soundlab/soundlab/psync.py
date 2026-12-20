"""The pitch-synchronous harmonic/noise split and the period-locked noise share (winds, W0).

`research/instruments-next/winds-design.md` §5.1 asks for the harmonic and noise parts of a
blown note separated by a pitch-synchronous decomposition, the noise's level per band, and its
**cyclostationarity**: how much of the noise's energy is locked to the period (Chafe's fusion
cue: noise that rides the reed's motion fuses with the tone, noise beside it does not).

The method:

1. **The phase.** The note's f0 track (the lab's YIN track, refined phase-locked by
   `core.refine_track`) is integrated into an instantaneous phase phi(n) in cycles.
2. **The warp.** The signal (upsampled 4x, a cubic spline over it) is read at P equally spaced
   phases per cycle (P a power of two, >= 2 sr / f0_min: every harmonic under Nyquist sits under
   a quarter of the warped rate). Cycle k is row k of a K x P matrix M; a vibrato or a drift is
   gone from M (each row is one period, whatever its length in samples).
3. **The harmonic part.** Each row is replaced by a local quadratic fit across 7 neighbouring
   cycles (a Savitzky-Golay smoother over the cycle index, shifted at the ends): what repeats
   from cycle to cycle, and changes smoothly, is the harmonic part H. The quadratic follows an
   amplitude or colour change (a vibrato's AM, a swell) without the curvature bias a plain mean
   has. H is read back at the samples' own phases (a spline over the warped grid) as h(n); the
   noise is r = x - h, so x = h + r exactly (to the bit, where the split covers).
4. **The noise's share in H.** A linear smoother with weights w keeps w0 of each cycle's own
   noise in H; the residual holds (1 - w0) of the noise power at that cycle (w0 = 1/3 inside,
   larger at the ends): the noise power is the residual's divided by (1 - w0), and the harmonic
   power is h's less the noise H kept. Both corrections are exact in expectation for noise
   independent from cycle to cycle.
5. **The period-locked share** of the noise in a band: the band's residual is warped the same
   way, its power folded by phase (32 bins a cycle) and averaged over the even cycles and over
   the odd cycles separately: m_a(p), m_b(p). The covariance across bins of m_a and m_b is an
   unbiased estimate of the variance of the true phase profile m(p) (their own estimation noise
   is independent). The share is var(m) / mean(m^2) = 1 - mean(m)^2 / mean(m^2): 0 for noise
   whose power does not depend on the phase, 1 - d for noise gated on a fraction d of each
   period, (a^2/2) / (1 + a^2/2) for a power profile 1 + a cos. The depth is sqrt(var) / mean (the
   rms relative modulation), the phase that of the profile's fundamental re the waveform's
   fundamental (cycles).

**What the windows can and cannot see (M3).** The track's last refinement pass is 4 periods
long: a pitch movement faster than about f0 / 8 is not followed, and what it leaves is read as
noise (a real cycle-to-cycle jitter is, rightly, aperiodicity). The smoother spans 7 cycles: a
change of a partial's amplitude whose curvature is visible within 7 periods leaks into the
noise. The share reads the noise only where the noise dominates the residual: a band where the
harmonic part's leakage is comparable reads that leakage, which is itself period-locked —
`tests/test_winds.py` pins the leakage floor on tones with vibrato and jitter.
"""
import numpy as np
from scipy import signal
from scipy.interpolate import CubicSpline

from .core import phase_of, refine_track
from .notes import _track, _f0_steady, onset_end, steady_window

UP = 4          # the signal's upsampling before the spline (harmonics under 1/8 of the rate)
SPAN = 7        # cycles in the smoother
ORDER = 2       # the smoother's polynomial order
BINS = 32       # phase bins for the locked share
OCT_BANDS = (500.0, 1000.0, 2000.0, 4000.0, 8000.0)


def _smoother(K, span=SPAN, order=ORDER):
    """(starts[K], weights[K, span], keep[K]): cycle k's harmonic estimate is
    sum_j weights[k, j] * M[starts[k] + j]; keep[k] = weights[k, k - starts[k]] is the share
    of cycle k's own noise that stays in it."""
    span = min(span, K)
    order = min(order, span - 1)
    X = np.vander(np.arange(span, dtype=float), order + 1, increasing=True)
    hat = X @ np.linalg.pinv(X)  # rows: the fit evaluated at each position of the window
    k = np.arange(K)
    starts = np.clip(k - span // 2, 0, K - span)
    pos = k - starts
    return starts, hat[pos], hat[pos, pos]


def warp_grid(phi, n_first_cycle, K, P):
    """The fractional sample positions where phi = c0 + j / P, j = 0 .. K P - 1."""
    grid = n_first_cycle + np.arange(K * P) / P
    n = np.arange(len(phi), dtype=float)
    return np.interp(grid, phi, n)


def _reader(x):
    """A cubic spline over x upsampled UP times: a function of fractional sample positions."""
    xu = signal.resample_poly(x, UP, 1)
    return CubicSpline(np.arange(len(xu)) / UP, xu, extrapolate=False)


def warp(x, pos, K, P):
    v = _reader(x)(pos)
    return np.nan_to_num(v).reshape(K, P)


def track(x, sr, f_range, nominal_hz=None):
    """(times s, f0 Hz, f_med) over the whole of x: the lab's YIN track within +-4 semitones of
    the note's median f0 (frames YIN rejects interpolated), held constant beyond its ends."""
    t_on, t_end = onset_end(x, sr)[2:4]
    f_med = nominal_hz or _f0_steady(x[int(t_on * sr):int(t_end * sr)], sr, *f_range)
    if not f_med:
        raise ValueError("no pitch")
    t, f, _ = _track(x, sr, f_med)
    if len(f) < 8:
        raise ValueError("too short for a track")
    a, b = steady_window(x, sr, t_on, t_end)
    sel = (t >= a) & (t <= b)
    f_med = float(np.median(f[sel])) if sel.sum() > 4 else float(np.median(f))
    return t, f, f_med


def _harmonic(M):
    starts, W, keep = _smoother(M.shape[0])
    H = np.zeros_like(M)
    for j in range(W.shape[1]):
        H += W[:, j][:, None] * M[starts + j]
    return H, keep


def cycle_offsets(M, H, nmax=8):
    """Each cycle's phase offset (cycles) against its harmonic template: M[k] is H[k] read
    e_k later, e_k = sum w n theta_n / (2 pi sum w n^2) over harmonics n <= nmax (w = |M_n||H_n|,
    theta_n the cross-spectrum's angle), smoothed over 3 cycles."""
    nmax = min(nmax, M.shape[1] // 2 - 1)
    C = np.fft.rfft(M, axis=1)[:, 1:nmax + 1]
    G = np.fft.rfft(H, axis=1)[:, 1:nmax + 1]
    X = C * np.conj(G)
    n = np.arange(1, nmax + 1)[None, :]
    w = np.abs(X)
    e = np.sum(w * n * np.angle(X), axis=1) / (2 * np.pi * np.maximum(np.sum(w * n * n, axis=1), 1e-30))
    return np.convolve(np.pad(e, 1, mode="edge"), np.ones(3) / 3, mode="valid")


def split(x, sr, times=None, f0=None, f_med=None, f_range=(40.0, 2000.0), refine=True, align=2):
    """The split of mono x over its whole length. Returns a dict: h, r (len(x); x = h + r),
    phi (cycles, from 0 at sample 0), f (Hz at each sample), keep (per sample: the share of the
    noise left in h), K, P, c0 (the first full cycle's phase), M and H (K x P), cover (the
    samples between the first and last full cycle), f_med.

    `align` passes correct the phase cycle by cycle (`cycle_offsets`): the track's 4-period
    window cannot follow a vibrato's curvature at a low f0 (a 110 Hz tone with a 30-cent
    vibrato leaves -36 dB of harmonic in the residual on the track alone, -60 dB aligned)."""
    x = np.asarray(x, float)
    if times is None:
        times, f0, f_med = track(x, sr, f_range)
    if refine:
        f0 = refine_track(x, sr, times, f0, f_med)
    phi, finst = phase_of(times, f0, len(x), sr)
    # The track's frames ripple at the period (the projection's window against the waveform):
    # a phase error at f0 that no per-cycle offset can undo. Low-passed at f0 / 6 (a 110 Hz
    # vibrato tone: -36 dB of harmonic left in the residual before, below -55 dB after).
    if len(finst) > 64:
        sos = signal.butter(2, min(f_med / 6.0, 0.4 * sr), fs=sr, output="sos")
        finst = signal.sosfiltfilt(sos, finst)
        phi = np.concatenate([[0.0], np.cumsum(finst[:-1]) / sr])
    c0 = int(np.ceil(phi[0]))
    K = int(np.floor(phi[-1])) - c0
    if K < SPAN:
        raise ValueError("fewer cycles than the smoother spans")
    P = int(2 ** np.ceil(np.log2(2.0 * sr / max(float(np.min(finst)), 20.0))))
    pos = warp_grid(phi, c0, K, P)
    M = warp(x, pos, K, P)
    H, keep = _harmonic(M)
    for _ in range(align):
        e = cycle_offsets(M, H)
        centre = np.interp(c0 + np.arange(K) + 0.5, phi, np.arange(len(phi), dtype=float))
        corr = np.interp(np.arange(len(phi)), centre, e)
        phi_new = phi + corr
        if np.any(np.diff(phi_new) <= 0):
            break
        phi = phi_new
        pos = warp_grid(phi, c0, K, P)
        M = warp(x, pos, K, P)
        H, keep = _harmonic(M)
    finst = np.gradient(phi) * sr
    # back to the samples: H flattened is a function of the warped index (phi - c0) P
    flat = H.ravel()
    wi = (phi - c0) * P
    cover = (wi >= 0) & (wi <= K * P - 1)
    h = np.zeros(len(x))
    spl = CubicSpline(np.arange(K * P, dtype=float), flat, extrapolate=False)
    h[cover] = spl(wi[cover])
    h[~cover] = x[~cover]          # outside the full cycles nothing is split: all "harmonic"
    r = x - h
    kc = np.clip(np.floor(phi - c0).astype(int), 0, K - 1)
    keep_s = np.where(cover, keep[kc], 1.0)
    return {"h": h, "r": r, "phi": phi, "f": finst, "keep": keep_s, "K": K, "P": P, "c0": c0,
            "M": M, "H": H, "cover": cover, "f_med": float(f_med), "pos": pos}


def powers(sp, a=None, b=None, sr=None):
    """(harmonic power, noise power) over samples [a, b) of the covered part, both corrected
    for the noise the smoother kept in h."""
    sel = sp["cover"].copy()
    if a is not None:
        m = np.zeros(len(sel), bool)
        m[a:b] = True
        sel &= m
    r2 = sp["r"][sel] ** 2
    k = sp["keep"][sel]
    noise = float(np.sum(r2) / max(np.sum(1.0 - k), 1e-12))     # mean noise power per sample
    harm = float(np.mean(sp["h"][sel] ** 2) - noise * np.mean(k))
    return harm, noise


def bandpass(x, sr, lo, hi):
    hi = min(hi, 0.45 * sr)
    if lo >= hi:
        return None
    sos = signal.butter(4, [lo, hi], btype="bandpass", fs=sr, output="sos")
    return signal.sosfiltfilt(sos, x)


def locked(sp, y, sr, cycles=None):
    """The period-locked share, depth and phase of y (a band of the noise, the same length as
    the note) over the split's cycles (or the slice `cycles` of them)."""
    K, P = sp["K"], sp["P"]
    E = warp(y, sp["pos"], K, P) ** 2
    if cycles is not None:
        E = E[cycles]
    k = E.shape[0]
    if k < 8:
        return None
    E = E.reshape(k, BINS, P // BINS).mean(axis=2)
    ma, mb = E[0::2].mean(axis=0), E[1::2].mean(axis=0)
    m = 0.5 * (ma + mb)
    mu = float(m.mean())
    if mu <= 0:
        return None
    var = float(np.mean((ma - ma.mean()) * (mb - mb.mean())))
    share = var / (mu * mu + max(var, 0.0))
    # phase of the profile's fundamental re the waveform's fundamental, in cycles [0, 1)
    hw = sp["H"] if cycles is None else sp["H"][cycles]
    a_h = np.angle(np.fft.rfft(hw.mean(axis=0))[1])
    a_m = np.angle(np.fft.rfft(m)[1])
    return {"share": float(np.clip(share, 0.0, 1.0)), "depth": float(np.sqrt(max(var, 0.0)) / mu),
            "phase": float(((a_h - a_m) / (2 * np.pi)) % 1.0), "var": var, "mean": mu}
