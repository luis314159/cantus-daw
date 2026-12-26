"""hyb82: shared pieces — the real pool per note/dynamic, the analysis-resynthesis of a note
(psync split -> partial tracks of the harmonic part + residual), and the three feature edits.

Read-only inputs: sep81/sep.py (feature definitions), F:/projects/winds-analysis (refs.json,
cache/ref-*.json), r30/deep (v64 renders and caches). Writes only under hyb82/.
"""
import sys

sys.dont_write_bytecode = True
import json  # noqa: E402
from collections import defaultdict  # noqa: E402
from pathlib import Path  # noqa: E402

import numpy as np  # noqa: E402
from scipy import signal  # noqa: E402

SOUNDLAB = Path("C:/projects/daw-r51/sax/tools/soundlab")
DEEPDIR = SOUNDLAB / "subjects" / "winds-sax"
SEP = Path("C:/projects/winds-archive/rust-work/r29/sep81")
for p in (str(SOUNDLAB), str(DEEPDIR), str(SEP)):
    if p not in sys.path:
        sys.path.insert(0, p)

import deep  # noqa: E402
import sep  # noqa: E402
from soundlab import audio, psync, partials, loudness, core  # noqa: E402
from soundlab.features import Note, f_psync  # noqa: E402

SR = 48000
W = Path("C:/projects/winds-archive/rust-work/r29/hyb82")
RENDERS = Path("C:/projects/winds-archive/rust-work/r30/deep/renders")
DYN_I = {"pp": 0, "p": 1, "mf": 2, "f": 3, "ff": 4}
KEYF = ["coh_am_r", "coh_am_pc1", "psd_l_0", "psd_l_1", "psd_l_2", "psd_l_3", "relphase", "coh_fm_r",
        "coh_fm_pc1", "fm_1", "fm_2", "jitter", "shimmer", "lock_share", "lock_depth", "nhr",
        "ns_100_200", "ns_250_500", "ns_630_1250", "ns_1600_3150", "ns_4k_8k", "ns_10k_16k",
        "am_lo_1", "am_hi_1", "am_lo_2", "am_hi_2", "psd_c_1", "psd_c_2"]


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


# ----------------------------------------------------------------------------- the real pool
_TAKES = None


def takes():
    global _TAKES
    if _TAKES is None:
        _TAKES, _, _ = sep.load()
    return _TAKES


def pool_takes(g, midi, dyn, maxd=1):
    """Takes of the real sets at (g, midi): per set, those at the nearest dynamic within maxd
    steps of `dyn` (both neighbours when tied)."""
    by = defaultdict(list)
    for t in takes():
        if t["group"] == g and t["midi"] == midi:
            by[t["set"]].append(t)
    out = {}
    for s, ts in by.items():
        d = min(abs(DYN_I[t["dyn"]] - DYN_I[dyn]) for t in ts)
        if d <= maxd:
            out[s] = [t for t in ts if abs(DYN_I[t["dyn"]] - DYN_I[dyn]) == d]
    return out


def pool_value(per_set, get):
    """Median over sets of each set's median of get(take) (NaNs dropped)."""
    vals = []
    for ts in per_set.values():
        v = [get(t) for t in ts]
        v = [u for u in v if u is not None and np.isfinite(u)]
        if v:
            vals.append(float(np.median(v)))
    return (float(np.median(vals)) if vals else np.nan), len(vals)


def pool_vec(per_set, get, n):
    """Per-element median over sets of set medians for vector readings (length n)."""
    rows = []
    for ts in per_set.values():
        V = []
        for t in ts:
            v = get(t)
            if v is None:
                continue
            v = np.array([np.nan if u is None else float(u) for u in v][:n] + [np.nan] * max(0, n - len(v)), float)
            V.append(v)
        if V:
            rows.append(np.nanmedian(np.array(V), axis=0))
    if not rows:
        return np.full(n, np.nan)
    with np.errstate(all="ignore"):
        return np.nanmedian(np.array(rows), axis=0)


def pool(g, midi, dyn):
    """The pooled real readings at (g, midi, dyn): every sep feature, plus the vectors the
    edits need (relphase spread per k, third-octave residual spectrum, AM rms per partial and
    band, locked phase)."""
    ps = pool_takes(g, midi, dyn)
    if not ps:
        return None
    feats = {}
    for f in sep.FEATS:
        feats[f], _ = pool_value(ps, lambda t, f=f: t["v"].get(f, np.nan))
    held = {s: [t for t in ts if not t["vib"]] for s, ts in ps.items()}
    held = {s: ts for s, ts in held.items() if ts}
    spread = pool_vec(held, lambda t: (t["m"].get("relphase") or {}).get("spread"), 12)
    ns_fc = None
    for ts in ps.values():
        for t in ts:
            if t["m"].get("noise_spec"):
                ns_fc = np.array(t["m"]["noise_spec"]["fc"], float)
                break
        if ns_fc is not None:
            break
    ns_db = pool_vec(ps, lambda t: (t["m"].get("noise_spec") or {}).get("db"), len(ns_fc))
    am = {}
    for j in range(4):
        am[j] = pool_vec(held, lambda t, j=j: [row[j] if row else None for row in (t["m"].get("fluct") or {}).get("am_db", [])], 12)
    # the locked phase: circular median-ish — circular mean of set circular means
    zs = []
    for ts in ps.values():
        ph = [t["m"].get("noise", {}).get("locked_phase") for t in ts]
        ph = [u for u in ph if u is not None]
        if ph:
            zs.append(np.mean(np.exp(2j * np.pi * np.array(ph))))
    lph = float((np.angle(np.mean(zs)) / (2 * np.pi)) % 1.0) if zs else np.nan
    return {"feats": feats, "sets": {s: [(t["dyn"], t["key"]) for t in ts] for s, ts in ps.items()},
            "held_sets": sorted(held), "spread": spread, "ns_fc": ns_fc, "ns_db": ns_db,
            "am": am, "locked_phase": lph}


def feats_of(m):
    """sep81's features of one measure dict (held, no wavpass)."""
    return sep.features(m, {}, False)


# ----------------------------------------------------------------------------- analysis-resynthesis
HOP_N = 12                         # samples per frame of the stored tracks (4 kHz frame rate)
FS_HOP = SR / HOP_N
PH_HI = 8.0                        # top of the in-band phase churn (Hz): faster moves read as cycle jitter


def read_note(path):
    x, _ = audio.read(path, SR, channels=1)
    x = x[:, 0]
    return x / (np.max(np.abs(x)) or 1.0)


def analyse(x, midi):
    """psync split of x (as deep.measure makes it) and the complex baseband Z (K x T, every
    HOP_N samples) of each harmonic of the split's harmonic part h on the split's phase."""
    f = midi_hz(midi)
    sp = psync.split(x, SR, f_range=(f * 2 ** (-5 / 12), f * 2 ** (5 / 12)))
    f_med = sp["f_med"]
    bw = partials.default_bw(f_med)
    K = int(max(1, min(220, np.floor(0.45 * SR / (f_med * 1.03)))))
    sos = signal.butter(4, bw, fs=SR, output="sos")
    idx = np.arange(0, len(x), HOP_N)
    Z = np.empty((K, len(idx)), complex)
    h = sp["h"]
    for i in range(K):
        c = np.exp(-2j * np.pi * (i + 1) * sp["phi"])
        Z[i] = (signal.sosfiltfilt(sos, h * c.real) + 1j * signal.sosfiltfilt(sos, h * c.imag))[idx]
    t_on, t_end, a, b, sa, sb = deep.windows(x, SR)
    A = {"x": x, "midi": midi, "sp": sp, "h": h, "r_strict": sp["r"].copy(), "phi": sp["phi"], "Z": Z, "idx": idx,
         "K": K, "bw": bw, "f_med": f_med, "win": (t_on, t_end, a, b, sa, sb), "t": idx / SR}
    # the residual everything the partial tracks do not hold: x = hh + r exactly; r_strict is
    # the split's own residual (hh + r_strict is the strict resynthesis, for the fidelity)
    A["hh"] = synth_h(A)
    A["r"] = x - A["hh"]
    return A


def synth_h(A, gain=None, dphase=None):
    """sum_k 2 Re(Z_k G_k e^{j dphi_k} e^{2 pi j k phi}); gain, dphase: K x T at the frame rate
    (None: unchanged)."""
    n = len(A["x"])
    pos = np.arange(n, dtype=float)
    fpos = A["idx"].astype(float)
    y = np.zeros(n)
    for i in range(A["K"]):
        z = A["Z"][i]
        if gain is not None:
            z = z * gain[i]
        if dphase is not None:
            z = z * np.exp(1j * dphase[i])
        zr = np.interp(pos, fpos, z.real)
        zi = np.interp(pos, fpos, z.imag)
        ph = 2 * np.pi * (i + 1) * A["phi"]
        y += 2.0 * (zr * np.cos(ph) - zi * np.sin(ph))
    return y


def envelope(A, rise=0.15, fall=0.1):
    """0 before the onset, 1 over the held part, ramps of rise / fall s (frame rate)."""
    t_on, t_end = A["win"][0], A["win"][1]
    t = A["t"]
    e = np.clip((t - t_on) / rise, 0, 1) * np.clip((t_end - t) / fall, 0, 1)
    return 0.5 - 0.5 * np.cos(np.pi * e)


def shaped_noise(rng, n, fs, bands, rows=1):
    """rows x n Gaussian noise whose rms in each (lo, hi, rms) band is rms (flat density in the
    band, smooth 0.1-Hz-wide edges); rms may be an array of length rows."""
    F = np.fft.rfftfreq(n, 1 / fs)
    W = np.random.default_rng(rng).standard_normal((rows, n))
    S = np.fft.rfft(W, axis=1)
    out = np.zeros((rows, n))
    for lo, hi, rms in bands:
        m = np.clip((F - lo) / 0.1 + 0.5, 0, 1) * np.clip((hi - F) / 0.1 + 0.5, 0, 1)
        y = np.fft.irfft(S * m[None, :], n, axis=1)
        sd = y.std(axis=1, keepdims=True)
        out += y / np.maximum(sd, 1e-12) * np.reshape(np.asarray(rms, float), (-1, 1) if np.ndim(rms) else ())
    return out


def fill_k(v, K, tail=(6, 12)):
    """A per-partial vector (first entries measured, NaN where unusable) extended to K partials:
    NaN inside filled by interpolation, past the end by the median of entries tail[0]..tail[1]."""
    v = np.asarray(v, float)
    k = np.arange(1, len(v) + 1)
    ok = np.isfinite(v)
    if ok.sum() == 0:
        return np.full(K, np.nan)
    w = np.interp(k, k[ok], v[ok])
    tl = w[tail[0] - 1:tail[1]]
    out = np.full(K, float(np.median(tl)))
    out[:min(K, len(w))] = w[:K]
    return out


# ----------------------------------------------------------------------------- the edits
def sustain_frames(A):
    sa, sb = A["win"][4], A["win"][5]
    return (A["t"] >= sa) & (A["t"] < sb)


def common_fluct(A):
    """v64's own common level movement: the power-weighted mean of the partials' dB tracks,
    band-passed 0.5-20 Hz (frame rate), and the weights."""
    s0 = sustain_frames(A)
    w = np.mean(np.abs(A["Z"][:, s0]) ** 2, axis=1)
    w = w / w.sum()
    L = 20 * np.log10(np.maximum(np.abs(A["Z"]), 1e-12))
    c = np.sum(w[:, None] * L, axis=0)
    # read over the sustain only (the onset and the release are steps, not fluctuations): held
    # at its edge values outside, band-passed, then faded by the envelope
    i = np.nonzero(s0)[0]
    c = np.concatenate([np.full(i[0], c[i[0]]), c[i[0]:i[-1] + 1], np.full(len(c) - i[-1] - 1, c[i[-1]])])
    sos = signal.butter(2, [0.5, 20.0], btype="bandpass", fs=FS_HOP, output="sos")
    return signal.sosfiltfilt(sos, c) * envelope(A), w


def edit_am(A, P, alpha, rho, b1, b2, seed, Vam=None):
    """(a) gain K x T (linear). Three parts, in dB: (1) independent per-partial fluctuations:
    in 3-8 and 8-20 Hz what the real pool's per-partial AM rms has beyond v64's own
    (sqrt(T^2 - V^2)), in 0.5-2 Hz (kept clear of the 3-8 Hz reading) the pool's slow rms (or its 3-8 Hz rms) times alpha — the
    knob for the coherence — all with their effect on the total level projected out (they move
    power between the partials); (2) -rho times v64's own common level movement (0.5-20 Hz),
    the block motion partly taken back; (3) a fresh common movement of rms b1 (3-8 Hz) and b2
    (8-20 Hz), when the real total level moves more. Each partial's mean power is kept."""
    K, T = A["K"], len(A["t"])

    def tk(v, dflt):
        v = fill_k(v, K)
        return np.where(np.isfinite(v), v, dflt)
    T0, T1, T2 = tk(P["am"][0], np.nan), tk(P["am"][1], 0.5), tk(P["am"][2], 0.3)
    T0 = np.where(np.isfinite(T0), T0, T1)
    if Vam is None:
        V1 = V2 = np.zeros(K)
    else:
        Vam = np.array([[np.nan if u is None else u for u in row] for row in Vam], float)
        V1, V2 = tk(Vam[:, 1], 0.0), tk(Vam[:, 2], 0.0)
    D1 = np.sqrt(np.maximum(T1 ** 2 - V1 ** 2, 0.0))
    D2 = np.sqrt(np.maximum(T2 ** 2 - V2 ** 2, 0.0))
    u = shaped_noise(seed, T, FS_HOP, [(0.5, 2.0, alpha * T0), (3.0, 8.0, D1), (8.0, 20.0, D2)], rows=K)
    c, w = common_fluct(A)
    env = envelope(A)
    s = (A["t"] >= A["win"][2]) & (A["t"] < A["win"][3])   # the steady window: where the spectrum is read
    com = -rho * c
    if b1 > 0 or b2 > 0:
        com = com + shaped_noise(seed + 7, T, FS_HOP, [(3.0, 8.0, b1), (8.0, 20.0, b2)], rows=1)[0]
    for _ in range(4):        # alternate: each partial's mean power kept, the total untouched by u
        u = u - 10 * np.log10(np.sum(w[:, None] * 10 ** (u / 10), axis=0))[None, :]
        mu = 10 * np.log10(np.mean(10 ** (u[:, s] / 10), axis=1))
        u = u - mu[:, None]
    n = (u + com[None, :]) * env[None, :]
    mu = 10 * np.log10(np.mean(10 ** (n[:, s] / 10), axis=1))
    n = n - mu[:, None] * env[None, :]
    return 10 ** (n / 20)


def edit_phase(A, P, V, lam, gam, seed):
    """(b) relative-phase churn K x T (rad), partials 2.., sigma_k = sqrt(real spread^2 - v64
    spread^2) times lam; a share gam of its variance in 0.5-PH_HI Hz (phase density ~ 1/f^2: a
    flat frequency wander, i.e. partly independent FM), the rest slow (0.05-0.5 Hz). The
    component along k (a time shift, what the carrier and the cycle events read) is projected
    out over partials 2-8 so the pitch and the cycle timing stay."""
    K, T = A["K"], len(A["t"])
    Tk = fill_k(P["spread"], K)
    Vk = fill_k(V, K)
    Vk = np.where(np.isfinite(Vk), Vk, 0.0)
    sig = np.sqrt(np.maximum(Tk ** 2 - Vk ** 2, 0.0))
    sig[0] = 0.0
    sig = np.where(np.isfinite(sig), sig, 0.0)
    slow = shaped_noise(seed + 11, T, FS_HOP, [(0.05, 0.5, 1.0)], rows=K)
    F = np.fft.rfftfreq(T, 1 / FS_HOP)
    m = np.clip((F - 0.5) / 0.1 + 0.5, 0, 1) * np.clip((PH_HI - F) / 0.5 + 0.5, 0, 1) / np.maximum(F, 0.5)
    Wn = np.random.default_rng(seed + 13).standard_normal((K, T))
    band = np.fft.irfft(np.fft.rfft(Wn, axis=1) * m[None, :], T, axis=1)
    band /= np.maximum(band.std(axis=1, keepdims=True), 1e-12)
    d = (np.sqrt(1 - gam) * slow + np.sqrt(gam) * band) * (lam * sig)[:, None]
    s = sustain_frames(A)
    w = np.mean(np.abs(A["Z"][:8, s]) ** 2, axis=1)
    kk = np.arange(1, min(8, K) + 1)
    w = w[:len(kk)]
    c = (w[1:, None] * kk[1:, None] * d[1:len(kk)]).sum(axis=0) / max(float(np.sum(w[1:] * kk[1:] ** 2)), 1e-30)
    d[1:len(kk)] -= kk[1:, None] * c[None, :]
    return d * envelope(A)[None, :]


def colour_gain(fc, g_db, n):
    """Zero-phase gain over rfft bins of length n: g_db at third-octave centres fc,
    interpolated in log frequency, held past the ends."""
    F = np.fft.rfftfreq(n, 1 / SR)
    ok = np.isfinite(g_db)
    lf = np.log10(np.maximum(F, 1.0))
    g = np.interp(lf, np.log10(fc[ok]), g_db[ok])
    return 10 ** (g / 20)


def edit_noise(A, fc, g_db, kappa, psi):
    """(c) the residual re-coloured by g_db (third-octave) and gated by the cycle phase: power
    profile exp(kappa cos(2 pi phi - psi)) / I0(kappa) (mean 1: the noise power kept)."""
    r = A["r"]
    n = len(r)
    nf = int(2 ** np.ceil(np.log2(n + SR // 2)))
    R = np.fft.rfft(r, nf) * colour_gain(fc, g_db, nf)
    rc = np.fft.irfft(R, nf)[:n]
    if kappa > 0:
        p = np.exp(kappa * np.cos(2 * np.pi * A["phi"] - psi)) / np.i0(kappa)
        rc = rc * np.sqrt(p)
    return rc


def gate_share(kappa):
    """The locked share of a white noise gated by exp(kappa cos)."""
    return 1 - np.i0(kappa) ** 2 / np.i0(2 * kappa)


def kappa_for(share):
    lo, hi = 0.0, 20.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if gate_share(mid) < share:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


# ----------------------------------------------------------------------------- quick readings
def quick(y, midi, what=("am", "ph", "noise")):
    """The few readings the calibration needs, computed exactly as deep.measure computes them
    (normalised, the same windows, split, tracks), as sep81 feature values plus vectors."""
    x = np.asarray(y, float)
    x = x / (np.max(np.abs(x)) or 1.0)
    f = midi_hz(midi)
    t_on, t_end, a, b, sa, sb = deep.windows(x, SR)
    sp = psync.split(x, SR, f_range=(f * 2 ** (-5 / 12), f * 2 ** (5 / 12)))
    out = {"f_med": sp["f_med"]}
    if "am" in what or "ph" in what:
        tr = partials.tracks(x, SR, sp=sp, kmax=40, f_hi=12000.0)
        out["f_med"] = tr["f_med"]
        if "am" in what:
            c = partials.coherence(tr, sa, sb, what="am")
            out["coh_am_r"], out["coh_am_pc1"] = (c["r_med"], c["pc1"]) if c else (np.nan, np.nan)
            ss = (tr["t"] >= sa) & (tr["t"] < sb)
            Lt = 10 * np.log10(np.sum(tr["a"][:, ss] ** 2, axis=0) + 1e-30)
            fs = 1.0 / (tr["t"][1] - tr["t"][0])
            fq, pl = deep.welch_db(Lt, fs, int(2 * fs))
            keep = fq <= 40
            for j, (lo, hi) in enumerate(sep.PB):
                out[f"psd_l_{j}"] = sep.band_pow(fq[keep], pl[keep], lo, hi)
        if "ph" in what:
            rp = partials.relphase_stability(tr, a, b)
            out["spread"] = rp["spread"]
            out["relphase"] = sep.db20(sep.nmed(rp["spread"][1:6]))
            c = partials.coherence(tr, sa, sb, what="fm")
            out["coh_fm_r"], out["coh_fm_pc1"] = (c["r_med"], c["pc1"]) if c else (np.nan, np.nan)
            from soundlab import cycles
            cy = cycles.jitter_shimmer(x, SR, sp, a, b) or {}
            out["jitter"] = sep.db20(cy.get("jitter_pct"))
    if "noise" in what:
        s = slice(int(a * SR), int(b * SR))
        fc, pr = core.band_powers(sp["r"][s], SR, per_oct=3, fc_lo=100.0, fc_hi=16000.0)
        hp = np.mean(sp["h"][s] ** 2)
        out["ns_fc"], out["ns_db"] = np.asarray(fc), 10 * np.log10(np.maximum(pr, 1e-30) / hp)
        n = Note(x[:, None], SR, "sustained", (f / 1.5, f * 1.5), nominal=midi)
        try:
            nb = f_psync(n)
        except (ValueError, IndexError):
            nb = {}
        out["lock_share"] = nb.get("locked_share", np.nan)
        out["lock_phase"] = nb.get("locked_phase", np.nan)
        out["nhr"] = nb.get("nhr_db", np.nan)
    return out


def third_oct(y, a, b):
    """Third-octave levels (dB, as given: no normalisation, every version shares v64's scale)
    over [a, b) s, 50 Hz-16 kHz."""
    x = np.asarray(y, float)
    s = slice(int(a * SR), int(b * SR))
    fc, p = core.band_powers(x[s], SR, per_oct=3, fc_lo=50.0, fc_hi=16000.0)
    return np.asarray(fc), 10 * np.log10(np.maximum(p, 1e-30))
