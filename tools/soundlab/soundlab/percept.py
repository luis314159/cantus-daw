"""What a listener hears of a note, for weighting the winds' measured differences by audibility
(`docs/winds/analysis.md` section 7). A simple auditory front end, every stage a textbook one:

- **Level.** The clip is played at a stated level: `SPL_AT_M23` dB SPL for -23 LUFS (BS.1770),
  so a 1 kHz sine at -23 LUFS is 70 dB SPL. (The owner's level is unknown; the readings below
  that depend on it - loudness in sones, what is under the threshold - say so.)
- **Outer and middle ear.** Terhardt's (1979) threshold in quiet,
  A(f) = 3.64 f^-0.8 - 6.5 exp(-0.6 (f - 3.3)^2) + 1e-3 f^4 (f in kHz, dB SPL), as both the
  transfer (its negative, re 1 kHz) and the threshold.
- **Auditory filters.** Glasberg & Moore's (1990) ERB_N = 24.7 (4.37 f / 1000 + 1), filters
  roex(p) with p = 4 fc / ERB, centres every `STEP` ERB-number (0.25) from 50 Hz to 15 kHz,
  applied to a power spectrum: the excitation pattern E(b). Level-independent filters (the
  upward spread of masking that grows with level is left out, named: M22).
- **Specific loudness.** N'(b) = C ((E / E_thr)^0.27 - 1)+, a power law per band summed over
  bands times their width in ERBs; C makes a 1 kHz tone of 40 dB SPL 1 sone, and the exponent
  was chosen against ANSI S3.4's 1 kHz anchors 1 / 4 / 16 / 32 sone at 40 / 60 / 80 / 90 dB
  (it reads 1.0 / 4.35 / 16.4 / 31.0; 0.25 read 1.0 / 4.07 / 14.2 / 25.9).
- **In time.** The same on 21 ms frames every `HOP` s, then Moore & Glasberg's (2003)
  short-term smoothing (attack 22 ms, release 50 ms): what the attack and release are read on.
- **Envelopes** (`envelopes`): 4th-order gammatone filters (scipy) every 1.5 ERB, Hilbert
  envelopes: the envelope's fluctuation 1-16 Hz (fluctuation strength's range, Fastl 1982)
  and its modulation at the note's f0 (the periodicity the unresolved partials carry; heard as
  roughness under ~300 Hz and as the tone's buzz or smoothness above: Patterson 1987).

**What the windows cannot see (M3).** The steady pattern uses 4096-point frames (85 ms,
11.7 Hz bins): it resolves partials 50 Hz apart. The time course uses 1024-point frames
(21 ms): an event shorter than ~10 ms is smeared to that; onsets are read to ~5 ms (pinned on
synthetic attacks). The gammatone envelope at the f0 needs the f0 under the filter's width:
from ~1 kHz up for f0 = 100-400 Hz.

**Just-noticeable differences** used to weigh a difference (`JND`): excitation level in a band
1.5 dB (profile analysis of one component in a complex, Green 1988: 1-2 dB); a time 20 % of
the shorter (rise-time and decay-time discrimination, 10-25 %); an envelope fluctuation depth
1.5 dB in 20 log m (Wakefield & Viemeister 1990), nothing under AM detection (m 0.05, -26 dB
in 20 log m rms: Viemeister 1979); loudness 0.5 dB (as a level).
"""
import numpy as np
from scipy import signal

SPL_AT_M23 = 70.0
STEP = 0.25
HOP = 0.002
F_LO, F_HI = 50.0, 15000.0


def erb(f):
    return 24.7 * (4.37 * np.asarray(f, float) / 1000.0 + 1.0)


def erb_number(f):
    return 21.4 * np.log10(4.37 * np.asarray(f, float) / 1000.0 + 1.0)


def erb_inverse(e):
    return (10 ** (np.asarray(e, float) / 21.4) - 1.0) / 4.37 * 1000.0


def centres(step=STEP, lo=F_LO, hi=F_HI):
    return erb_inverse(np.arange(erb_number(lo), erb_number(hi), step))


def threshold_db(f):
    """Terhardt's threshold in quiet (dB SPL)."""
    k = np.maximum(np.asarray(f, float), 20.0) / 1000.0
    return 3.64 * k ** -0.8 - 6.5 * np.exp(-0.6 * (k - 3.3) ** 2) + 1e-3 * k ** 4


def ear_db(f):
    """The outer and middle ear's transfer, re 1 kHz: the threshold's negative."""
    return -(threshold_db(f) - threshold_db(1000.0))


def roex(fb, fc):
    """Each filter's power weight at the bins fb (rows: centres fc)."""
    p = 4.0 * fc / erb(fc)
    g = np.abs(fb[None, :] - fc[:, None]) / fc[:, None]
    return (1.0 + p[:, None] * g) * np.exp(-p[:, None] * g)


_W = {}


def _weights(n, sr, step):
    k = (n, sr, step)
    if k not in _W:
        fb = np.fft.rfftfreq(n, 1.0 / sr)
        fc = centres(step)
        W = roex(fb, fc) * 10 ** (ear_db(np.maximum(fb, 1.0)) / 10)[None, :]
        W[:, fb < 20.0] = 0.0
        _W[k] = (fc, W.astype(np.float64))
    return _W[k]


def spl_scale(x, sr):
    """The factor that puts x in units where a mean square of 1 is 0 dB SPL, x played so
    that -23 LUFS is SPL_AT_M23 dB SPL."""
    from soundlab import loudness
    L = loudness.lufs(np.asarray(x, float), sr)
    return 10 ** ((SPL_AT_M23 + (-23.0 - L)) / 20)


def _frames_power(x, sr, n, hop):
    """Power spectra (frames x bins) of Hann frames, scaled so that a sine of mean square s
    sums to s over its bins (the excitation of a tone in its own band is its level)."""
    w = np.hanning(n)
    norm = 1.0 / (np.sum(w ** 2) * n / 2)
    starts = np.arange(0, max(len(x) - n, 0) + 1, hop)
    out = np.empty((len(starts), n // 2 + 1))
    for j in range(0, len(starts), 256):
        idx = starts[j:j + 256, None] + np.arange(n)[None, :]
        out[j:j + 256] = np.abs(np.fft.rfft(x[idx] * w, axis=1)) ** 2 * norm
    t = (starts + n / 2) / sr
    return t, out


# C so that a 1 kHz tone of 40 dB SPL is 1 sone (set by `_calibrate` on first use)
_C = {}
ALPHA = 0.27


def specific(E, fc):
    """N'(b) (sone per ERB) from the excitation E (mean square re 0 dB SPL, bands x ...)."""
    # the threshold seen through the ear's own transfer is the same in every band
    thr = 10 ** (threshold_db(1000.0) / 10)
    return _cal() * np.maximum((np.maximum(E, 0.0) / thr) ** ALPHA - 1.0, 0.0)


def _cal():
    if "c" not in _C:
        _C["c"] = 1.0
        sr, n = 48000, 4096
        t = np.arange(sr) / sr
        x = np.sqrt(2) * np.sin(2 * np.pi * 1000.0 * t) * 10 ** (40 / 20)
        fc, W = _weights(n, sr, STEP)
        _, P = _frames_power(x, sr, n, n // 2)
        E = W @ P.mean(axis=0)
        _C["c"] = 1.0 / float(np.sum(specific(E, fc)) * STEP)
    return _C["c"]


def steady(x, sr, a, b, step=STEP, scale=None):
    """The steady excitation pattern over [a, b) s: {fc, E_db (dB SPL), N1 (sone/ERB), N
    (sone)}. x is scaled to its playback level (`spl_scale`) unless `scale` is given."""
    x = np.asarray(x, float) * (spl_scale(x, sr) if scale is None else scale)
    n = 4096
    seg = x[int(a * sr):int(b * sr)]
    _, P = _frames_power(seg, sr, n, n // 4)
    fc, W = _weights(n, sr, step)
    E = W @ P.mean(axis=0)
    N1 = specific(E, fc)
    return {"fc": fc, "E_db": 10 * np.log10(E + 1e-12), "N1": N1, "N": float(np.sum(N1) * step)}


def timecourse(x, sr, step=0.5, scale=None, tau_a=0.022, tau_r=0.050):
    """Short-term specific loudness in time: {t, fc, E_db (bands x frames), N1 (smoothed),
    N (total, smoothed)}; 1024-point frames every HOP s."""
    x = np.asarray(x, float) * (spl_scale(x, sr) if scale is None else scale)
    n = 1024
    t, P = _frames_power(np.r_[np.zeros(n // 2), x, np.zeros(n // 2)], sr, n, int(HOP * sr))
    t = t - (n // 2) / sr
    fc, W = _weights(n, sr, step)
    E = W @ P.T
    N1 = specific(E, fc)
    ka, kr = 1 - np.exp(-HOP / tau_a), 1 - np.exp(-HOP / tau_r)
    S = np.zeros_like(N1)
    s = np.zeros(N1.shape[0])
    for j in range(N1.shape[1]):
        v = N1[:, j]
        s = s + np.where(v > s, ka, kr) * (v - s)
        S[:, j] = s
    return {"t": t, "fc": fc, "step": step, "E_db": 10 * np.log10(E + 1e-12), "N1": S, "N": S.sum(axis=0) * step}


GROUPS = (("low", 50.0, 1000.0), ("mid", 1000.0, 3000.0), ("high", 3000.0, 12000.0))


def group_loudness(tc):
    """{group: loudness in time (sone)} over the GROUPS' bands."""
    out = {}
    for g, lo, hi in GROUPS:
        sel = (tc["fc"] >= lo) & (tc["fc"] < hi)
        out[g] = tc["N1"][sel].sum(axis=0) * tc["step"]
    return out


def _cross(t, v, thr, start=0):
    i = np.nonzero(v[start:] >= thr)[0]
    return float(t[start + i[0]]) if len(i) else np.nan


def attack_release(tc, a, b, t_rel=None):
    """The attack and release in perceptual time, from the short-term loudness:
    - `t_on`: total loudness first over 5 % of its steady value (s);
    - per group: `t50`, `t90` (ms after t_on) where it first reaches 50 / 90 % of its steady
      loudness; `order` = high's t50 - low's t50 (ms; positive: the top arrives later);
    - `air_sone`: the most loudness in 30-180 ms before the total first reaches 20 % of
      steady (what is heard before the tone speaks), `air_db` the same as a level re steady;
    - release (from `t_rel` or the last frame within 1 dB of steady): per group `t_fall`,
      the time (ms) to fall to 10 % of steady loudness (-10 dB in loudness: ~ -33 dB SPL);
      `tail` the loudness integral after the release re the steady loudness (ms).
    [a, b) is the steady window."""
    t, N = tc["t"], tc["N"]
    s = (t >= a) & (t < b)
    Ns = float(np.mean(N[s]))
    t_on = _cross(t, N, 0.05 * Ns)
    i_on = int(np.searchsorted(t, t_on)) if np.isfinite(t_on) else 0
    gl = group_loudness(tc)
    out = {"t_on": t_on, "N_steady": Ns}
    for g, v in gl.items():
        vs = float(np.mean(v[s]))
        out[g + "_steady"] = vs
        out[g + "_t50"] = (_cross(t, v, 0.5 * vs, i_on) - t_on) * 1000
        out[g + "_t90"] = (_cross(t, v, 0.9 * vs, i_on) - t_on) * 1000
    out["order"] = out["high_t50"] - out["low_t50"]
    t20 = _cross(t, N, 0.2 * Ns, i_on)
    pre = (t >= t20 - 0.18) & (t < t20 - 0.03)
    out["air_sone"] = float(np.max(N[pre])) if pre.any() else np.nan
    # as a level: loudness goes as intensity^ALPHA
    out["air_db"] = 10 / ALPHA * np.log10(max(out["air_sone"], 1e-6) / Ns) if np.isfinite(out["air_sone"]) else np.nan
    if t_rel is None:
        late = np.nonzero((N >= Ns * 10 ** (-1 / 10 * ALPHA)) & (t > a))[0]
        t_rel = float(t[late[-1]]) if len(late) else b
    i_r = int(np.searchsorted(t, t_rel))
    out["t_rel"] = t_rel
    for g, v in gl.items():
        vs = out[g + "_steady"]
        j = np.nonzero(v[i_r:] < 0.1 * vs)[0]
        out[g + "_fall"] = float(t[i_r + j[0]] - t_rel) * 1000 if len(j) else np.nan
    dt = t[1] - t[0]
    out["tail"] = float(np.sum(N[i_r:]) * dt / Ns * 1000)
    return out


def envelopes(x, sr, f0, a, b, step_erb=1.5, lo=500.0, hi=10000.0):
    """Gammatone envelopes over [a, b): per centre fc, `fluct_db` (the envelope's 1-16 Hz
    rms re its mean, 20 log) and `m_f0` (the envelope's component at f0, amplitude re its
    mean: 2/3 for two equal tones f0 apart in one filter, near 2 for a pulse-like envelope,
    0 when the envelope repeats at 2 f0)."""
    x = np.asarray(x, float)
    fcs = erb_inverse(np.arange(erb_number(lo), erb_number(hi), step_erb))
    fl, mf = [], []
    seg = slice(int(a * sr), int(b * sr))
    for fc in fcs:
        bb, aa = signal.gammatone(fc, "iir", fs=sr)
        y = signal.lfilter(bb, aa, x)
        env = np.abs(signal.hilbert(y))[seg]
        mu = np.mean(env) + 1e-20
        dec = 48
        e2 = signal.resample_poly(env, 1, dec)
        fs2 = sr / dec
        sos = signal.butter(2, [1.0, 16.0], btype="bandpass", fs=fs2, output="sos")
        bp = signal.sosfiltfilt(sos, e2 - np.mean(e2))
        cut = int(0.25 * fs2) if len(bp) > 2 * int(0.5 * fs2) else 0   # the filter's edges
        fl.append(20 * np.log10(np.std(bp[cut:len(bp) - cut]) / mu + 1e-9))
        # the envelope's power within f0 +-4 % (Welch, 0.25 s Hann segments): a fixed-frequency
        # DFT over the whole window read a real note 10 cents off, or wandering, as nearly
        # nothing (the first version; withdrawn in the commit that found it)
        fq, pw = signal.welch(env - mu, sr, nperseg=min(len(env), int(0.25 * sr)), scaling="spectrum")
        half = 0.04 * f0 + 2 * (fq[1] - fq[0])           # +-4 %, and the window's main lobe
        band = np.abs(fq - f0) <= half
        mf.append(float(np.sqrt(2 * np.sum(pw[band]) / 1.5) / mu) if band.any() else np.nan)
    return {"fc": fcs, "fluct_db": np.array(fl), "m_f0": np.array(mf)}


def bark(f):
    """Traunmueller's (1990) critical-band rate."""
    f = np.asarray(f, float)
    return 26.81 * f / (1960.0 + f) - 0.53


def sharpness(st):
    """Zwicker's sharpness (acum) of a steady pattern (`steady`): 0.11 int N'(z) g(z) z dz / N
    over the critical-band rate z (Bark), g = 1 under 16 Bark and 0.066 exp(0.171 z) above
    (Zwicker & Fastl, Psychoacoustics, ch. 9). N' per ERB is moved to per Bark through the
    two scales' local ratio. Sharp is what a listener calls harsh or bright; its opposite is
    the "sweet", "dull" end. A critical band of noise at 1 kHz is 1 acum by definition."""
    z = bark(st["fc"])
    dz_de = np.gradient(z) / STEP                       # Bark per ERB at each centre
    n_bark = st["N1"] / np.maximum(dz_de, 1e-9)
    g = np.where(z < 16, 1.0, 0.066 * np.exp(0.171 * z))
    num = np.trapezoid(n_bark * g * z, z)
    den = np.trapezoid(n_bark, z)
    return float(0.11 * num / den) if den > 0 else np.nan


JND = {"sharp_rel": 0.06, "E_db": 1.5, "time_rel": 0.2, "fluct_db": 1.5, "m_db": 1.5, "loud_db": 0.5}
AM_DETECT_DB = -26.0
