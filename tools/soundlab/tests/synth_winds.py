"""Synthetic blown notes with known answers, for the winds estimators' pins (M1): each
generator returns the signal and the truth it was built from.

- `wind_tone`: harmonics on a phase path (vibrato, jitter as a known random walk), noise whose
  power follows the phase (a profile 1 + a cos(2 pi (phi - phase)) or a gate of duty d), at a
  known noise-to-harmonic ratio;
- `onset_tone`: each harmonic growing at its own rate (dB/s) from its own start, then held;
- `slur`: two notes joined by a known pitch path (duration, shape), a level dip and a noise
  burst of known size, optionally a one-sample step (a click);
- `am_tone`: a carrier band amplitude-modulated at a known rate and depth.
"""
import numpy as np
from scipy import signal

SR = 48000


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def _harm_amps(nh, tilt_db=-5.0, f0=None, knee_hz=3000.0, knee_db=-12.0):
    """-5 dB an octave with a ripple; with f0, a further knee_db an octave above knee_hz
    (a horn's partials fall off fast above a few kHz: without it a synthetic note carried
    partials at -30 dB up to 20 kHz that no saxophone has)."""
    ns = np.arange(1, nh + 1)
    db = tilt_db * np.log2(ns) + 2.0 * np.sin(1.3 * ns)
    if f0:
        db = db + knee_db * np.maximum(np.log2(ns * f0 / knee_hz), 0.0)
    return 10 ** (db / 20)


def path_phase(f, sr=SR):
    return np.concatenate([[0.0], np.cumsum(f[:-1]) / sr])


def white(n, seed, lo=None, hi=None, sr=SR):
    w = np.random.default_rng(seed).standard_normal(n)
    if lo or hi:
        lo = lo or 20.0
        hi = min(hi or 0.45 * sr, 0.45 * sr)
        w = signal.sosfiltfilt(signal.butter(6, [lo, hi], "bandpass", fs=sr, output="sos"), w)
    return w / np.sqrt(np.mean(w * w))


def wind_tone(f0, dur=2.0, nh=None, vib_rate=0.0, vib_cents=0.0, jitter_cents=0.0, nhr_db=None,
              mod_a=0.0, mod_phase=0.0, gate_duty=None, noise_lo=1000.0, noise_hi=None,
              fade=0.03, sr=SR, seed=3, am_db=0.0):
    """A steady note (fades of `fade` s at both ends). The noise (band noise_lo..noise_hi) has
    power profile 1 + mod_a cos(2 pi (phi - mod_phase)) over the period, or is gated on
    `gate_duty` of it; its mean power is nhr_db re the harmonic power. Jitter is a slow random
    walk (low-passed at 20 Hz) of `jitter_cents` rms. am_db: the vibrato's AM (+-dB, every
    partial in phase). Returns (x, truth)."""
    n = int(dur * sr)
    t = np.arange(n) / sr
    nh = nh or max(1, int(0.42 * sr / f0))
    cents = vib_cents * np.sin(2 * np.pi * vib_rate * t) if vib_rate else np.zeros(n)
    if jitter_cents:
        j = np.random.default_rng(seed + 100).standard_normal(n)
        j = signal.sosfiltfilt(signal.butter(2, 20.0, fs=sr, output="sos"), j)
        cents = cents + jitter_cents * j / np.sqrt(np.mean(j * j))
    f = f0 * 2 ** (cents / 1200)
    phi = path_phase(f, sr)
    amps = _harm_amps(nh)
    h = np.zeros(n)
    for k in range(1, nh + 1):
        if k * f.max() < 0.45 * sr:
            h += amps[k - 1] * np.cos(2 * np.pi * k * phi)
    if am_db and vib_rate:
        h *= 10 ** (am_db * np.sin(2 * np.pi * vib_rate * t) / 20)
    env = np.ones(n)
    nf = int(fade * sr)
    env[:nf] = np.linspace(0, 1, nf)
    env[-nf:] = np.linspace(1, 0, nf)
    h *= env
    truth = {"f0": f0, "phi": phi, "h": h.copy(), "nh": nh}
    x = h.copy()
    if nhr_db is not None:
        w = white(n, seed, noise_lo, noise_hi, sr)
        frac = phi % 1.0
        if gate_duty is not None:
            prof = (((frac - mod_phase) % 1.0) < gate_duty).astype(float)
        else:
            prof = 1.0 + mod_a * np.cos(2 * np.pi * (frac - mod_phase))
        prof = prof / prof.mean()
        noise = w * np.sqrt(prof) * env
        p_h = np.mean(h[nf:-nf] ** 2)
        noise *= np.sqrt(p_h * 10 ** (nhr_db / 10) / np.mean(noise[nf:-nf] ** 2))
        x += noise
        if gate_duty is not None:
            share = 1.0 - gate_duty
        else:
            share = (mod_a ** 2 / 2) / (1 + mod_a ** 2 / 2)
        truth.update({"noise": noise, "share": share, "nhr_db": nhr_db, "mod_phase": mod_phase,
                      "depth": np.sqrt(share / (1 - share)) if share < 1 else np.inf})
    return x, truth


def onset_tone(f0, rates_db_s, starts_s, dur=1.5, floor_db=-80.0, t0=0.2, sr=SR, nh=None):
    """Harmonic k grows linearly in dB at rates_db_s[k-1] from floor_db at t0 + starts_s[k-1]
    up to its steady level, then holds. Returns (x, truth)."""
    n = int(dur * sr)
    t = np.arange(n) / sr
    nh = nh or len(rates_db_s)
    amps = _harm_amps(nh)
    x = np.zeros(n)
    for k in range(1, nh + 1):
        lev = np.minimum(floor_db + rates_db_s[k - 1] * np.maximum(t - t0 - starts_s[k - 1], 0.0), 0.0)
        lev = np.where(t < t0 + starts_s[k - 1], -200.0, lev)
        x += amps[k - 1] * 10 ** (lev / 20) * np.cos(2 * np.pi * k * f0 * t)
    return x, {"rates": list(rates_db_s), "starts": list(starts_s), "t0": t0}


def slur(f_a, f_b, dur_a=0.8, dur_b=0.8, trans_s=0.06, dip_db=0.0, burst_db=None, click=0.0,
         shape="cosine", sr=SR, seed=5, nhr_db=-35.0):
    """Note A, a transition of trans_s (the pitch path in log frequency: cosine or linear), note
    B. The level dips by dip_db at the transition's middle (a raised-cosine dip over it); a
    noise burst raises the noise by burst_db over the transition; `click` adds a one-sample
    step of that size (re the harmonic rms) at its middle. Returns (x, truth)."""
    na, nt, nb = int(dur_a * sr), int(trans_s * sr), int(dur_b * sr)
    n = na + nt + nb
    u = np.linspace(0, 1, nt) if nt else np.array([])
    sh = 0.5 - 0.5 * np.cos(np.pi * u) if shape == "cosine" else u
    lf = np.concatenate([np.zeros(na), sh, np.ones(nb)])
    f = f_a * (f_b / f_a) ** lf
    phi = path_phase(f, sr)
    nh = max(1, int(0.42 * sr / max(f_a, f_b)))
    amps = _harm_amps(nh, f0=max(f_a, f_b))
    h = np.zeros(n)
    for k in range(1, nh + 1):
        h += amps[k - 1] * np.cos(2 * np.pi * k * phi)
    g = np.zeros(n)
    if nt and dip_db:
        g[na:na + nt] = -dip_db * (0.5 - 0.5 * np.cos(2 * np.pi * u))
    env = 10 ** (g / 20)
    nf = int(0.03 * sr)
    ramp = np.ones(n)
    ramp[:nf] = np.linspace(0, 1, nf)
    ramp[-nf:] = np.linspace(1, 0, nf)
    rms = np.sqrt(np.mean(h ** 2))
    noise = white(n, seed, 300.0, None, sr) * rms * 10 ** (nhr_db / 20)
    if burst_db and nt:
        b = np.ones(n)
        b[na:na + nt] = 10 ** (burst_db / 20 * (0.5 - 0.5 * np.cos(2 * np.pi * u)))
        noise = noise * b
    x = (h * env + noise) * ramp
    if click:
        x[na + nt // 2:] += click * rms
    return x, {"t_start": na / sr, "t_end": (na + nt) / sr, "dur_ms": 1000 * trans_s,
               "cents": 1200 * np.log2(f_b / f_a), "dip_db": dip_db, "burst_db": burst_db,
               "click_s": (na + nt // 2) / sr if click else None}


def am_tone(fc, rate, depth, dur=3.0, sr=SR, carrier="tone"):
    """A carrier at fc (a sine, or a third of an octave of noise) with envelope
    1 + depth sin(2 pi rate t). Returns (x, truth)."""
    n = int(dur * sr)
    t = np.arange(n) / sr
    if carrier == "tone":
        c = np.sin(2 * np.pi * fc * t)
    else:
        c = white(n, 9, fc * 2 ** (-1 / 6), fc * 2 ** (1 / 6), sr)
    return c * (1 + depth * np.sin(2 * np.pi * rate * t)), {"fc": fc, "rate": rate, "depth": depth}
