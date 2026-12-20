"""The attack and the release of a blown note read on its partials' tracks (`partials.tracks`),
and the room the recording carries (winds, the deep analysis).

**Attack** (from the first frame where the harmonic sum is within 40 dB of its steady level):
- `t_h1_10_90`: the fundamental's rise from 10 % to 90 % of its steady amplitude (ms);
- `t20`: each partial's first crossing of 20 dB under its own steady level, re the
  fundamental's (ms; positive: it comes after);
- `glide`: the fundamental's frequency re its steady value (cents) at 5, 10, 20, 40, 80 ms
  after it crosses -20 dB;
- `air_db`: the level of what is *not* harmonic (the total in the analysis band less the
  partials) over the 30 ms before the fundamental crosses -20 dB, re the steady harmonic
  level, and `air_lead` (ms): how long before that crossing the non-harmonic part first rose
  within 40 dB of the steady harmonic level (a breath that precedes the tone).

**Release** (from the last frame where the harmonic sum is within 3 dB of steady):
- `decay_db_s`: each strong partial's rate of fall over its first 20 dB (dB/s), a line fitted
  between -3 and -23 dB re its steady level (NaN where it never falls that far);
- `t_rel_ms`: the harmonic sum's fall from -3 to -30 dB.

**The room** (`room`): the Schroeder integral of the signal's energy from the release on; the
slope between -5 and -25 dB re its start read as a decay time T60 (s), and the energy left
100 ms after the harmonic sum fell 30 dB, re the steady level (`tail_db`). An anechoic note
reads the instrument's own ring-down (well under 0.2 s); a room reads its reverberation.

**The windows (M3).** The tracks' low-pass (bw, 30-80 Hz) spreads any event over about
1 / (2 bw) = 6-16 ms: an attack shorter than that reads that long, and the delay between two
partials is read to about 2 ms (pinned on synthetic onsets). The non-harmonic part is read
through the same bandwidth, so a click of 1 ms is smeared to the window's length.
"""
import numpy as np


def _first(t, v, thr, start=0):
    i = np.nonzero(v[start:] >= thr)[0]
    return float(t[start + i[0]]) if len(i) else np.nan


def steady_ref(tr, a, b):
    s = (tr["t"] >= a) & (tr["t"] < b)
    return np.sqrt(np.mean(tr["a"][:, s] ** 2, axis=1))


def attack(tr, x, sr, a, b, kmax=10):
    """The attack's readings (see the module doc); [a, b) is the steady window."""
    t = tr["t"]
    ref = steady_ref(tr, a, b)
    K = min(kmax, tr["K"])
    hs = np.sqrt(np.sum(tr["a"] ** 2, axis=0))
    href = float(np.sqrt(np.sum(ref ** 2)))
    i0 = int(np.argmax(hs >= href * 10 ** (-40 / 20)))
    h1 = tr["a"][0]
    t1_20 = _first(t, h1, ref[0] * 0.1, i0)
    t10 = _first(t, h1, ref[0] * 0.1, i0)
    t90 = _first(t, h1, ref[0] * 0.9, i0)
    t20 = np.array([_first(t, tr["a"][k], ref[k] * 0.1, i0) - t1_20 for k in range(K)]) * 1000
    f1 = tr["finst"][0]
    s = (t >= a) & (t < b)
    fs1 = float(np.median(f1[s]))
    glide = {}
    for ms in (5, 10, 20, 40, 80):
        j = np.searchsorted(t, t1_20 + ms / 1000)
        glide[ms] = float(1200 * np.log2(max(f1[min(j, len(t) - 1)], 1e-6) / fs1)) if np.isfinite(t1_20) else np.nan
    # the non-harmonic part, through the tracks' own bandwidth: total power smoothed alike
    step = int(round((t[1] - t[0]) * sr))
    from scipy import signal
    sos = signal.butter(4, tr["bw"], fs=sr, output="sos")
    ptot = signal.sosfiltfilt(sos, np.asarray(x, float) ** 2)[::step][:len(t)]
    pharm = np.sum(tr["a"] ** 2, axis=0) / 2.0
    pn = np.maximum(ptot - pharm, 1e-30)
    href_p = href ** 2 / 2.0
    j20 = np.searchsorted(t, t1_20) if np.isfinite(t1_20) else 0
    j30 = max(0, j20 - int(0.03 / (t[1] - t[0])))
    air = 10 * np.log10(np.mean(pn[j30:j20]) / href_p) if j20 > j30 else np.nan
    first_air = np.nonzero(pn[:j20 + 1] >= href_p * 1e-4)[0]
    lead = (t1_20 - t[first_air[0]]) * 1000 if len(first_air) else np.nan
    return {"t_h1_10_90": (t90 - t10) * 1000, "t20": t20, "glide": glide, "air_db": float(air),
            "air_lead": float(lead), "t_h1_20": t1_20}


def release(tr, a, b, kmax=10):
    t = tr["t"]
    ref = steady_ref(tr, a, b)
    hs = np.sqrt(np.sum(tr["a"] ** 2, axis=0))
    href = float(np.sqrt(np.sum(ref ** 2)))
    above = np.nonzero(hs >= href * 10 ** (-3 / 20))[0]
    if not len(above):
        return None
    j0 = int(above[-1])
    below30 = np.nonzero(hs[j0:] < href * 10 ** (-30 / 20))[0]
    t_rel = (t[j0 + below30[0]] - t[j0]) * 1000 if len(below30) else np.nan
    rates = []
    for k in range(min(kmax, tr["K"])):
        L = 20 * np.log10(np.maximum(tr["a"][k, j0:], 1e-12) / max(ref[k], 1e-12))
        i3 = np.nonzero(L < -3)[0]
        i23 = np.nonzero(L < -23)[0]
        if not len(i3) or not len(i23) or i23[0] - i3[0] < 3:
            rates.append(np.nan)
            continue
        seg = slice(i3[0], i23[0] + 1)
        rates.append(float(-np.polyfit(t[j0:][seg], L[seg], 1)[0]))
    return {"decay_db_s": np.array(rates), "t_rel_ms": float(t_rel), "t_release": float(t[j0])}


def room(x, sr, t_release, steady_db, t_fall30=None):
    """The decay after the release: (T60 s from the Schroeder integral between -5 and -25 dB,
    tail energy 100 ms after the fall, dB re the steady level)."""
    x = np.asarray(x, float)
    i0 = int(t_release * sr)
    e = x[i0:] ** 2
    if len(e) < int(0.05 * sr):
        return {"t60": np.nan, "tail_db": np.nan}
    S = np.cumsum(e[::-1])[::-1]
    S = 10 * np.log10(S / S[0] + 1e-30)
    tt = np.arange(len(S)) / sr
    i5 = np.nonzero(S < -5)[0]
    i25 = np.nonzero(S < -25)[0]
    t60 = np.nan
    if len(i5) and len(i25) and i25[0] > i5[0] + 10:
        sl = np.polyfit(tt[i5[0]:i25[0]], S[i5[0]:i25[0]], 1)[0]
        t60 = float(-60.0 / sl) if sl < 0 else np.nan
    tail = np.nan
    if t_fall30 is not None and np.isfinite(t_fall30):
        j = int((t_fall30 + 0.1) * sr)
        w = x[j:j + int(0.05 * sr)]
        if len(w) > 100:
            tail = float(10 * np.log10(np.mean(w ** 2) + 1e-30) - steady_db)
    return {"t60": t60, "tail_db": tail}
