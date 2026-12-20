"""A modulation filterbank per ERB band (winds, W0; winds-design.md §5.1 "a modulation
filterbank per band, 0.5-64 Hz", gate WG5, the cymbal plan's §1).

1. **The bands.** Fourth-order gammatone filters (scipy's FIR form, 100 ms long — its default 15 ms truncates the low bands; its IIR form, eighth
   order as one polynomial, overflowed under 200 Hz at 48 kHz)
   centred every 2 ERB-numbers (Glasberg & Moore 1990: ERB-number = 21.4 log10(1 + 4.37 f / 1000))
   from 80 Hz to min(10 kHz, 0.42 sr): 16 bands at 48 kHz.
2. **The envelope.** Each band's Hilbert magnitude, low-passed at 150 Hz and taken at 1 kHz.
3. **The modulation bands.** Octaves centred at 0.5, 1, 2, 4, 8, 16, 32 and 64 Hz, edges at
   fc / sqrt 2 and fc sqrt 2. The envelope (its linear trend removed, so a swell is not read
   as a slow modulation) is Hann-windowed and its power spectrum summed over each band, then
   scaled so a sinusoidal envelope E0 (1 + m cos) reads its depth m:
   depth = sqrt(2 P_band) / E0, P_band = 2 sum |X_k|^2 / (N sum w^2).
   A band whose lower edge is under 3 / T (T the segment's length) is left out (None): the
   window's own main lobe lives there, so 0.5 Hz needs 8.5 s and 1 Hz 4.2 s of steady note.
4. **The summaries.** `depth_mean`: per modulation band, the power-weighted rms of the depths
   across the ERB bands; `vib_depth`: its 4 and 8 Hz bands (a vibrato's AM); `fast_depth`:
   16-64 Hz (flutter, growl's beating, Nishimura's > 13 Hz fluctuations that changed
   preference for the flute).

What it cannot see (M3): a vibrato is FM, and a band reads it as AM only where a partial
sits on the filter's flank; the depth there depends on where the partial falls, so the number
compares like with like (the same note, two renders) and is never a vibrato extent. A band
of noise has its own envelope fluctuation (up to the band's width), the same in a recording
and a render at the same noise level.
"""
import numpy as np
from scipy import signal

MOD_FC = (0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0)
ENV_SR = 1000


def erb_number(f):
    return 21.4 * np.log10(1 + 4.37 * np.asarray(f, float) / 1000.0)


def erb_hz(e):
    return (10 ** (np.asarray(e, float) / 21.4) - 1) * 1000.0 / 4.37


def centres(sr, f_lo=80.0, f_hi=10000.0, step=2.0):
    hi = min(f_hi, 0.42 * sr)
    e = np.arange(erb_number(f_lo), erb_number(hi) + 1e-9, step)
    return erb_hz(e)


def envelopes(x, sr, fcs):
    """[bands, frames] at ENV_SR: each gammatone band's Hilbert magnitude, low-passed."""
    q = sr // ENV_SR
    sos = signal.butter(4, 150.0, fs=sr, output="sos")
    out = []
    for fc in fcs:
        b, _ = signal.gammatone(fc, "fir", numtaps=int(0.1 * sr), fs=sr)
        y = signal.fftconvolve(x, b, mode="same")
        env = np.abs(signal.hilbert(y))
        env = signal.sosfiltfilt(sos, env)
        out.append(env[::q])
    return np.array(out)


def mod_depths(env, rate=ENV_SR, mod_fc=MOD_FC):
    """(depth [bands, mod bands] or NaN where unreadable, mean level per band)."""
    n = env.shape[1]
    T = n / rate
    t = np.arange(n) / rate
    w = np.hanning(n)
    fr = np.fft.rfftfreq(n, 1 / rate)
    D = np.full((env.shape[0], len(mod_fc)), np.nan)
    E0 = env.mean(axis=1)
    for i, e in enumerate(env):
        if E0[i] <= 0:
            continue
        tr = np.polyval(np.polyfit(t, e, 1), t)
        X = np.fft.rfft((e - tr) * w)
        P = 2 * np.abs(X) ** 2 / (n * np.sum(w * w))
        for j, fc in enumerate(mod_fc):
            lo, hi = fc / np.sqrt(2), fc * np.sqrt(2)
            if lo < 3.0 / T or hi > rate / 2:
                continue
            sel = (fr >= lo) & (fr < hi)
            D[i, j] = np.sqrt(2 * P[sel].sum()) / E0[i]
    return D, E0


def modulation(x, sr, a=None, b=None):
    """The registry's dict for mono x between a and b s (default: all of it)."""
    s0 = 0 if a is None else int(a * sr)
    s1 = len(x) if b is None else int(b * sr)
    seg = np.asarray(x[s0:s1], float)
    if len(seg) < int(0.5 * sr):
        return {}
    fcs = centres(sr)
    env = envelopes(seg, sr, fcs)
    trim = int(0.05 * ENV_SR)          # the filters' and the cut's own transients
    env = env[:, trim:-trim]
    D, E0 = mod_depths(env)
    p = E0 ** 2
    mean = []
    for j in range(D.shape[1]):
        ok = np.isfinite(D[:, j])
        mean.append(float(np.sqrt(np.sum(p[ok] * D[ok, j] ** 2) / np.sum(p[ok]))) if ok.any() else None)

    def pick(fcs_):
        v = [mean[MOD_FC.index(f)] for f in fcs_ if mean[MOD_FC.index(f)] is not None]
        return float(np.sqrt(np.mean(np.square(v)))) if v else None
    out = {"erb_hz": [float(v) for v in fcs], "mod_hz": list(MOD_FC),
           "depth": [None if not np.isfinite(v) else float(v) for v in D.ravel()],
           "depth_mean": mean, "vib_depth": pick((4.0, 8.0)), "fast_depth": pick((16.0, 32.0, 64.0)),
           "seconds": float(len(seg) / sr)}
    return {k: v for k, v in out.items() if v is not None}
