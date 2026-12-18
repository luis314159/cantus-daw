"""Synthetic notes of known answer for the deep winds estimators (`partials`, `cycles`,
`transients`; MODELLING.md M1). Each generator returns the signal and the truth.

- `partial_tone`: harmonics whose levels, frequencies and phases move by known amounts — a
  common level modulator with a gain per partial (the colour law), independent level
  modulators, a common pitch path (vibrato, drift), independent frequency wander per partial,
  a fixed resonance curve the partials sweep through while the pitch moves (spectral vibrato),
  fixed relative phases, additive noise;
- `jitter_tone`: cycles of i.i.d. Gaussian length and level;
- `attack_release_tone`: partials entering at known delays with a known pitch glide, a breath
  before them, and leaving at known rates;
- `with_room`: a note through an exponentially decaying noise of known T60.
"""
import numpy as np
from scipy import signal

SR = 48000
PAD = 0.25


def lowpass_noise(n, seed, hi, lo=None, sr=SR):
    """Unit-rms Gaussian noise band-limited to lo..hi Hz."""
    w = np.random.default_rng(seed).standard_normal(n + 2 * sr)
    if lo:
        sos = signal.butter(2, [lo, hi], btype="bandpass", fs=sr, output="sos")
    else:
        sos = signal.butter(2, hi, fs=sr, output="sos")
    w = signal.sosfiltfilt(sos, w)[sr:sr + n]
    return w / np.sqrt(np.mean(w * w))


def base_db(nh, tilt=-6.0):
    k = np.arange(1, nh + 1)
    return tilt * np.log2(k) - 1.5 * (k % 2 == 0)


def partial_tone(f0, dur=3.0, nh=None, levels_db=None, phases=None, common_am_db=0.0,
                 am_gain=None, indep_am_db=0.0, am_band=(0.5, 15.0), vib_rate=0.0, vib_cents=0.0,
                 indep_fm_cents=0.0, fm_band=(0.5, 15.0), formant=None, noise_db=None,
                 fade=0.05, sr=SR, seed=7):
    """x = sum_k A_k(t) cos(2 pi (k phi(t) + w_k(t)) + phases_k) + noise. A_k(t) in dB is
    levels_db[k] + am_gain[k] m(t) + e_k(t) [+ formant(k f(t)) if given], m and e_k Gaussian
    in am_band of rms common_am_db and indep_am_db, with PAD s of silence either side; phi follows f0 with a sine vibrato;
    w_k is an independent frequency wander of indep_fm_cents rms (cents of k f0). noise_db: white
    noise power re the harmonic power. Returns (x, truth)."""
    n = int(dur * sr)
    t = np.arange(n) / sr
    nh = nh or max(1, int(0.4 * sr / (f0 * 2 ** (abs(vib_cents) / 1200))))
    nh = min(nh, 40)
    L = base_db(nh) if levels_db is None else np.asarray(levels_db, float)[:nh]
    ph = np.zeros(nh) if phases is None else np.asarray(phases, float)[:nh]
    g = np.ones(nh) if am_gain is None else np.asarray(am_gain, float)[:nh]
    cents = vib_cents * np.sin(2 * np.pi * vib_rate * t) if vib_rate else np.zeros(n)
    f = f0 * 2 ** (cents / 1200)
    phi = np.concatenate([[0.0], np.cumsum(f[:-1]) / sr])
    m = common_am_db * lowpass_noise(n, seed, am_band[1], am_band[0]) if common_am_db else np.zeros(n)
    x = np.zeros(n)
    for k in range(1, nh + 1):
        Lk = L[k - 1] + g[k - 1] * m
        if indep_am_db:
            Lk = Lk + indep_am_db * lowpass_noise(n, seed + 100 + k, am_band[1], am_band[0])
        if formant is not None:
            Lk = Lk + formant(k * f)
        pk = k * phi
        if indep_fm_cents:
            dev = indep_fm_cents * lowpass_noise(n, seed + 300 + k, fm_band[1], fm_band[0])
            pk = pk + np.cumsum(k * f0 * (2 ** (dev / 1200) - 1)) / sr
        x += 10 ** (Lk / 20) * np.cos(2 * np.pi * pk + ph[k - 1])
    nf = int(fade * sr)
    env = np.ones(n)
    env[:nf] = np.linspace(0, 1, nf)
    env[-nf:] = np.linspace(1, 0, nf)
    x *= env
    if noise_db is not None:
        hp = np.mean(x[nf:-nf] ** 2)
        x = x + np.sqrt(hp * 10 ** (noise_db / 10)) * np.random.default_rng(seed + 999).standard_normal(n)
    # silence either side (PAD s): the lab's onset finder reads its floor from the quietest 3 %
    z = np.zeros(int(PAD * sr))
    x = np.concatenate([z, x, z])
    return x, {"f0": f0, "levels_db": L, "phases": ph, "nh": nh, "am_gain": g, "phi": phi}


def jitter_tone(f0, dur=3.0, jitter_sd=0.0, shimmer_sd_db=0.0, nh=8, sr=SR, seed=11, noise_db=None):
    """Cycles whose lengths are T (1 + jitter_sd e_c) and whose levels are shimmer_sd_db e_c dB,
    e Gaussian and independent from cycle to cycle. Expected local jitter 1.128 jitter_sd, local
    shimmer 1.128 shimmer_sd_db."""
    rng = np.random.default_rng(seed)
    T = 1.0 / f0
    nc = int(dur * f0) + 2
    lens = T * (1 + jitter_sd * rng.standard_normal(nc))
    gains = 10 ** (shimmer_sd_db * rng.standard_normal(nc) / 20)
    edges = np.concatenate([[0.0], np.cumsum(lens)])
    n = int(dur * sr)
    ts = np.arange(n) / sr
    c = np.clip(np.searchsorted(edges, ts, side="right") - 1, 0, nc - 1)
    phi = c + (ts - edges[c]) / lens[c]
    L = base_db(nh)
    x = sum(10 ** (L[k - 1] / 20) * np.cos(2 * np.pi * k * phi) for k in range(1, nh + 1))
    # the level steps half a cycle from the peak (phase 0, where the event is read), smoothed
    # over 0.1 ms (no broadband click)
    cg = np.clip(np.floor(phi + 0.5).astype(int), 0, nc - 1)
    gs = np.convolve(gains[cg], np.ones(5) / 5, mode="same")
    x = x * gs
    if noise_db is not None:
        x = x + np.sqrt(np.mean(x ** 2) * 10 ** (noise_db / 10)) * np.random.default_rng(seed + 5).standard_normal(n)
    z = np.zeros(int(PAD * sr))
    return np.concatenate([z, x, z]), {"jitter_pct": 112.8 * jitter_sd, "shimmer_db": 1.128 * shimmer_sd_db}


def attack_release_tone(f0, dur=2.0, delays_ms=None, rise_ms=20.0, glide_cents=0.0, glide_tau_ms=15.0,
                        air_db=None, air_lead_ms=0.0, decay_db_s=None, t_on=0.2, nh=8, sr=SR, seed=21):
    """Partial k starts at t_on + delays_ms[k] and rises (a raised cosine) over rise_ms; the
    pitch starts glide_cents off and approaches the note with time constant glide_tau_ms; a
    noise of air_db re the steady harmonic power starts air_lead_ms before the fundamental and
    stays at that level until it ends; at t_on + dur each partial decays at decay_db_s[k]."""
    n = int((t_on + dur + 1.0) * sr)
    t = np.arange(n) / sr
    delays = np.zeros(nh) if delays_ms is None else np.asarray(delays_ms, float)
    dec = np.full(nh, 200.0) if decay_db_s is None else np.asarray(decay_db_s, float)
    tt = np.maximum(t - t_on, 0.0)
    cents = glide_cents * np.exp(-tt / (glide_tau_ms / 1000))
    f = f0 * 2 ** (cents / 1200)
    phi = np.concatenate([[0.0], np.cumsum(f[:-1]) / sr])
    L = base_db(nh)
    t_off = t_on + dur
    x = np.zeros(n)
    for k in range(1, nh + 1):
        s = t_on + delays[k - 1] / 1000
        u = np.clip((t - s) / (rise_ms / 1000), 0, 1)
        env = 0.5 - 0.5 * np.cos(np.pi * u)
        env = env * np.where(t > t_off, 10 ** (-dec[k - 1] * (t - t_off) / 20), 1.0)
        x += 10 ** (L[k - 1] / 20) * env * np.cos(2 * np.pi * k * phi)
    if air_db is not None:
        hp = 0.5 * np.sum(10 ** (L / 10))
        g = ((t >= t_on - air_lead_ms / 1000) & (t < t_off)).astype(float)
        g = np.convolve(g, np.ones(48) / 48, mode="same")
        x = x + g * np.sqrt(hp * 10 ** (air_db / 10)) * np.random.default_rng(seed).standard_normal(n)
    return x, {"t_on": t_on, "t_off": t_off, "delays": delays, "decay": dec}


def with_room(x, t60, drr_db=0.0, sr=SR, seed=31):
    """x plus its reverberation: an exponentially decaying Gaussian noise of decay time t60,
    scaled so its energy is drr_db under the direct sound's."""
    n = int(1.5 * t60 * sr)
    tt = np.arange(n) / sr
    ir = np.random.default_rng(seed).standard_normal(n) * 10 ** (-3 * tt / t60)
    ir *= np.sqrt(10 ** (-drr_db / 10) / np.sum(ir ** 2))
    wet = signal.fftconvolve(x, ir)[:len(x)]
    return x + wet
