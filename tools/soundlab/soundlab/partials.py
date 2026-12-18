"""Each harmonic followed over time: its level, its instantaneous frequency and its phase
against the fundamental's, by heterodyne on the note's own phase (winds, the deep analysis).

`docs/winds/analysis.md` uses these to find what makes a model saxophone unlike a real one.
Every reading here is pinned on synthetic notes of known answer in `tests/test_winds_deep.py`
(MODELLING.md M1) before it is run on a recording.

**The method.** The note's phase phi(n) (cycles; the pitch-synchronous split's, `psync.split`,
which follows a vibrato to the cycle) is the carrier. Harmonic k is brought to 0 Hz by
z_k(n) = x(n) exp(-2 pi j k phi(n)) and low-passed (Butterworth order 4, forward and back:
zero phase, 8th order in magnitude) at `bw` Hz, then read every `hop_s`:

    x ~ sum_k a_k cos(2 pi k phi + theta_k)  =>  z_k = (a_k / 2) exp(j theta_k)

- the level is 20 log10(2 |z_k|) (dB re full scale);
- the instantaneous frequency is k f(n) + d(theta_k)/dt / (2 pi): a partial off the harmonic
  series, or one that wanders alone, shows here and nowhere else;
- the **relative phase** psi_k = theta_k - k theta_1 is the waveform's shape, free of the track's
  own error (a phase error e of the carrier moves theta_k by k e and theta_1 by e);
- the **noise floor** beside harmonic k is the same reading at k + 1/2 (between two partials,
  through the same filter): what a track's wobble would be if it were only noise.

**What the windows can and cannot see (M3).** `bw` defaults to min(0.3 f0, 80 Hz): the
neighbouring harmonic, f0 away, is 3.3 cutoffs out and falls ~80 dB; a fluctuation faster than
`bw` is not followed. A partial whose level is within ~25 dB of the floor beside it has its
wobble set by that noise, not by the instrument: `fluct` and `coherence` leave such partials
out (`snr_min`). The first and last 1 / bw seconds of a note are the filter's own transient.
"""
import numpy as np
from scipy import signal

from . import psync

HOP = 0.001
SNR_MIN = 25.0


def default_bw(f0):
    return float(min(0.3 * f0, 80.0))


def heterodyne(x, sr, phi, kmax, bw, hop_s=HOP, half=False):
    """Complex baseband of harmonics 1..kmax (or k + 1/2 with half=True) on the phase phi
    (cycles), every hop_s: (t, Z[kmax, T])."""
    sos = signal.butter(4, bw, fs=sr, output="sos")
    step = max(1, int(round(hop_s * sr)))
    idx = np.arange(0, len(x), step)
    Z = np.empty((kmax, len(idx)), complex)
    for i in range(kmax):
        k = i + 1 + (0.5 if half else 0.0)
        c = np.exp(-2j * np.pi * k * phi)
        re = signal.sosfiltfilt(sos, x * c.real)
        im = signal.sosfiltfilt(sos, x * c.imag)
        Z[i] = (re + 1j * im)[idx]
    return idx / sr, Z


def tracks(x, sr, sp=None, kmax=40, bw=None, hop_s=HOP, f_range=(40.0, 2000.0), f_hi=None):
    """The harmonics of mono x. Returns a dict: t (s), a (K x T linear amplitude), db, theta
    (unwrapped along time), finst (K x T, Hz), f (the carrier's f0 at each frame), psi (K x T,
    the relative phase, wrapped to (-pi, pi]), floor_db (K x T: the reading at k + 1/2),
    f_med, bw, sp (the split, for the per-cycle readings). Harmonics above f_hi (default
    0.45 sr) are left out."""
    x = np.asarray(x, float)
    if sp is None:
        sp = psync.split(x, sr, f_range=f_range)
    f_med = sp["f_med"]
    bw = bw or default_bw(f_med)
    f_hi = f_hi or 0.45 * sr
    K = int(max(1, min(kmax, np.floor(f_hi / (f_med * 1.03)))))
    t, Z = heterodyne(x, sr, sp["phi"], K, bw, hop_s)
    # the floor between partials through a narrower filter (the nearest partial is only f0 / 2
    # away), its power scaled to bw: the noise's density taken as flat near the partial
    bwf = min(0.12 * f_med, bw)
    _, N = heterodyne(x, sr, sp["phi"], K, bwf, hop_s, half=True)
    N = N * np.sqrt(bw / bwf)
    step = max(1, int(round(hop_s * sr)))
    f = sp["f"][::step][:len(t)]
    a = 2.0 * np.abs(Z)
    theta = np.unwrap(np.angle(Z), axis=1)
    dth = np.gradient(theta, t, axis=1) / (2 * np.pi)
    ks = np.arange(1, K + 1)[:, None]
    finst = ks * f[None, :] + dth
    psi = np.angle(np.exp(1j * (theta - ks * theta[0:1])))
    return {"t": t, "a": a, "db": 20 * np.log10(np.maximum(a, 1e-12)), "theta": theta,
            "finst": finst, "f": f, "psi": psi, "floor_db": 20 * np.log10(np.maximum(2 * np.abs(N), 1e-12)),
            "f_med": f_med, "bw": bw, "sp": sp, "K": K}


def window(tr, a, b):
    """The frames of [a, b) s."""
    return (tr["t"] >= a) & (tr["t"] < b)


def levels(tr, a, b):
    """Each harmonic's mean power over [a, b), in dB, and its SNR against the floor beside it."""
    s = window(tr, a, b)
    p = np.mean(tr["a"][:, s] ** 2, axis=1) / 2.0
    nf = np.mean((10 ** (tr["floor_db"][:, s] / 20)) ** 2, axis=1) / 2.0
    return 10 * np.log10(np.maximum(p, 1e-24)), 10 * np.log10(np.maximum(p, 1e-24) / np.maximum(nf, 1e-24))


def _bandpass_rows(v, fs, lo, hi):
    hi = min(hi, 0.45 * fs)
    if lo <= 0:
        sos = signal.butter(4, hi, fs=fs, output="sos")
    else:
        sos = signal.butter(4, [lo, hi], btype="bandpass", fs=fs, output="sos")
    return signal.sosfiltfilt(sos, v, axis=-1)


MOD_BANDS = ((0.5, 3.0), (3.0, 8.0), (8.0, 20.0), (20.0, 40.0))


def fluct(tr, a, b, bands=MOD_BANDS, snr_min=SNR_MIN, kmax=20):
    """The fluctuations of each partial over [a, b): rms of its level (dB) and of its frequency
    (cents re k f_med) in each modulation band. Partials under snr_min, or past kmax, are NaN.
    Returns {"am_db": K x B, "fm_cents": K x B, "snr": K, "use": K bool}. A band whose lower
    edge is under 2 / (b - a) is NaN (too few cycles to read it)."""
    s = window(tr, a, b)
    fs = 1.0 / (tr["t"][1] - tr["t"][0])
    L = tr["db"][:, s]
    ks = np.arange(1, tr["K"] + 1)[:, None]
    C = 1200 * np.log2(np.maximum(tr["finst"][:, s], 1e-6) / (ks * tr["f_med"]))
    lv, snr = levels(tr, a, b)
    use = (snr >= snr_min) & (np.arange(tr["K"]) < kmax)
    am = np.full((tr["K"], len(bands)), np.nan)
    fm = np.full((tr["K"], len(bands)), np.nan)
    pad = int(0.25 * fs)
    for j, (lo, hi) in enumerate(bands):
        if lo < 2.0 / (b - a) or hi > 0.9 * tr["bw"]:
            continue
        Lf = _bandpass_rows(L, fs, lo, hi)[:, pad:-pad]
        Cf = _bandpass_rows(C, fs, lo, hi)[:, pad:-pad]
        am[use, j] = np.sqrt(np.mean(Lf[use] ** 2, axis=1))
        fm[use, j] = np.sqrt(np.mean(Cf[use] ** 2, axis=1))
    return {"am_db": am, "fm_cents": fm, "snr": snr, "use": use, "level_db": lv}


def coherence(tr, a, b, lo=0.5, hi=20.0, snr_min=SNR_MIN, kmax=12, what="am"):
    """Do the partials move together? Over [a, b), the level (what="am", dB) or the frequency
    (what="fm", cents re k f_med) of each usable partial, band-passed lo..hi Hz, then:
    `r_med` the median correlation between pairs, `pc1` the share of the variance on the first
    principal component of the standardised rows (1: one movement for all; 1/N: each its own),
    and `r` (N x N), `ks` (the partials used). None if fewer than three partials are usable."""
    s = window(tr, a, b)
    fs = 1.0 / (tr["t"][1] - tr["t"][0])
    _, snr = levels(tr, a, b)
    ks = [k for k in range(min(kmax, tr["K"])) if snr[k] >= snr_min]
    if len(ks) < 3:
        return None
    if what == "am":
        V = tr["db"][ks][:, s]
    else:
        kk = np.array(ks)[:, None] + 1
        V = 1200 * np.log2(np.maximum(tr["finst"][ks][:, s], 1e-6) / (kk * tr["f_med"]))
    pad = int(0.25 * fs)
    V = _bandpass_rows(V, fs, lo, hi)[:, pad:-pad]
    sd = V.std(axis=1)
    keep = sd > 1e-9
    V, ks = V[keep], [k for k, q in zip(ks, keep) if q]
    if len(ks) < 3:
        return None
    Zs = (V - V.mean(axis=1, keepdims=True)) / V.std(axis=1, keepdims=True)
    r = (Zs @ Zs.T) / Zs.shape[1]
    iu = np.triu_indices(len(ks), 1)
    ev = np.linalg.eigvalsh(r)
    return {"r_med": float(np.median(r[iu])), "pc1": float(ev[-1] / ev.sum()), "r": r,
            "ks": [k + 1 for k in ks], "sd": V.std(axis=1)}


def spectral_vibrato(tr, a, b, rate=None, half_bw=1.5, snr_min=SNR_MIN, kmax=20):
    """How each partial's level follows the pitch while it moves, over [a, b): both band-passed
    around the vibrato's rate (found as the f0 track's strongest movement in 3-9 Hz when not
    given). Per partial: `slope` (dB per cent; a fixed resonance under the partial gives its
    slope in dB an octave / 1200), `r` (the correlation), `am_db` (the level's peak deviation
    at that rate). `fm_cents` is the f0's peak deviation. None when the pitch does not move."""
    s = window(tr, a, b)
    fs = 1.0 / (tr["t"][1] - tr["t"][0])
    c = 1200 * np.log2(tr["f"][s] / tr["f_med"])
    c = c - c.mean()
    if rate is None:
        n = len(c)
        F = np.abs(np.fft.rfft(c * np.hanning(n), 8 * n))
        fr = np.fft.rfftfreq(8 * n, 1 / fs)
        sel = (fr >= 3.0) & (fr <= 9.0)
        rate = float(fr[sel][np.argmax(F[sel])])
    lo, hi = max(0.5, rate - half_bw), rate + half_bw
    pad = int(0.25 * fs)
    cf = _bandpass_rows(c, fs, lo, hi)[pad:-pad]
    fm = float(np.sqrt(2) * cf.std())
    if fm < 1.0:
        return None
    _, snr = levels(tr, a, b)
    K = min(kmax, tr["K"])
    L = _bandpass_rows(tr["db"][:K, s], fs, lo, hi)[:, pad:-pad]
    vc = float(np.mean(cf * cf))
    slope = (L @ cf) / len(cf) / vc
    r = (L @ cf) / len(cf) / (L.std(axis=1) * cf.std() + 1e-12)
    ok = snr[:K] >= snr_min
    return {"rate": rate, "fm_cents": fm, "slope": np.where(ok, slope, np.nan),
            "r": np.where(ok, r, np.nan), "am_db": np.where(ok, np.sqrt(2) * L.std(axis=1), np.nan)}


def relphase_stability(tr, a, b, snr_min=SNR_MIN, kmax=12):
    """The waveform's shape over [a, b): per partial the circular mean of psi_k (rad) and its
    circular spread (rad, sqrt(-2 ln R)); a steady shape reads near 0, a shape that churns
    (phases drifting apart, as partials that are not locked do) reads over 1."""
    s = window(tr, a, b)
    _, snr = levels(tr, a, b)
    K = min(kmax, tr["K"])
    z = np.exp(1j * tr["psi"][:K, s]).mean(axis=1)
    R = np.clip(np.abs(z), 1e-12, 1.0)
    spread = np.sqrt(-2.0 * np.log(R))
    ok = snr[:K] >= snr_min
    return {"mean": np.where(ok, np.angle(z), np.nan), "spread": np.where(ok, spread, np.nan)}


def brightness(tr, a, b, f_split=1500.0, snr_min=10.0, f_top=8000.0):
    """The harmonic colour over [a, b): `rel_db` each partial re the fundamental (dB), `slope`
    the regression of level on log2(k) (dB an octave, partials under f_top), `centroid` (Hz,
    the partials' power-weighted mean frequency), `odd_even` (dB: odd partials 3..11 over even
    2..12), and `law`: within the note, the slope of the level above f_split against the level
    under it, frame by frame, the fluctuations band-passed 0.5-15 Hz (dB per dB: 1 if the
    colour holds while the level moves, over 1 when louder means brighter, as a beating reed's
    does). `law_r` is that regression's correlation."""
    lv, snr = levels(tr, a, b)
    K = tr["K"]
    fk = tr["f_med"] * np.arange(1, K + 1)
    ok = (snr >= snr_min) & (fk < f_top)
    rel = lv - lv[0]
    ks = np.arange(1, K + 1)
    slope = float(np.polyfit(np.log2(ks[ok]), rel[ok], 1)[0]) if ok.sum() >= 3 else np.nan
    p = 10 ** (lv / 10) * ok
    centroid = float(np.sum(p * fk) / max(np.sum(p), 1e-30))
    odd = [k for k in range(3, 12, 2) if k <= K]
    even = [k for k in range(2, 13, 2) if k <= K]
    oe = 10 * np.log10(max(np.sum(10 ** (lv[np.array(odd) - 1] / 10)), 1e-30) /
                       max(np.sum(10 ** (lv[np.array(even) - 1] / 10)), 1e-30)) if odd and even else np.nan
    s = window(tr, a, b)
    fs = 1.0 / (tr["t"][1] - tr["t"][0])
    P = tr["a"][:, s] ** 2
    lo_m = (fk < f_split) & ok
    hi_m = (fk >= f_split) & ok
    law, law_r = np.nan, np.nan
    if lo_m.any() and hi_m.any() and s.sum() > fs:
        Llo = 10 * np.log10(P[lo_m].sum(axis=0) + 1e-30)
        Lhi = 10 * np.log10(P[hi_m].sum(axis=0) + 1e-30)
        pad = int(0.25 * fs)
        u = _bandpass_rows(Llo, fs, 0.5, 15.0)[pad:-pad]
        v = _bandpass_rows(Lhi, fs, 0.5, 15.0)[pad:-pad]
        if u.std() > 0.02:
            law = float(np.dot(u, v) / np.dot(u, u))
            law_r = float(np.corrcoef(u, v)[0, 1])
    return {"rel_db": rel, "level_db": lv, "snr": snr, "slope": slope, "centroid": centroid,
            "odd_even": float(oe), "law": law, "law_r": law_r, "fk": fk}


def period_shape(tr, a, b, n=256, kmax=30, snr_min=10.0):
    """One period of the harmonic part rebuilt from the mean complex amplitude of each partial
    over [a, b) (levels and phases re the fundamental), normalised to unit rms, and its crest
    factor (peak / rms): the same spectrum with other phases reads another crest."""
    s = window(tr, a, b)
    _, snr = levels(tr, a, b)
    K = min(kmax, tr["K"])
    amp = np.sqrt(np.mean(tr["a"][:K, s] ** 2, axis=1))
    ph = np.angle(np.exp(1j * tr["psi"][:K, s]).mean(axis=1))
    amp = np.where(snr[:K] >= snr_min, amp, 0.0)
    th = np.arange(n) / n
    w = sum(amp[k] * np.cos(2 * np.pi * (k + 1) * th + ph[k]) for k in range(K))
    rms = float(np.sqrt(np.mean(w * w))) or 1.0
    w = w / rms
    return {"wave": w, "crest": float(np.max(np.abs(w)))}
