"""Slur analysis and click detection (winds, W0; winds-design.md §5.1 "transitions" and gate
WG6: a slur's duration, its pitch path, its level dip, its noise burst; no click).

A file holding two or more notes played legato (a slur reference, MTG's scales) is read so:

1. **The notes.** A YIN track over the family's range (2.5 ms hop) and a level per frame;
   stable stretches are runs of at least 80 ms whose pitch stays within 25 cents of their own
   running median; neighbouring stretches within 50 cents merge. Every pair of consecutive
   stretches at least 70 cents apart is a transition.
2. **The precise path.** Around each transition a second YIN track whose integration window
   is two periods of the higher note (the coarse track's window is two periods of the
   family's lowest pitch and would smear a 40 ms slur into 60 ms), searched between the two
   notes +-3 semitones.
3. **The readings**, with tol = max(15 cents, 10 % of the interval):
   - `dur_ms`: from the last frame within tol of note A to the first frame within tol of note
     B after it that stays there for 30 ms;
   - `path`: the pitch at 10, 30, 50, 70 and 90 % of the transition as a fraction of the
     interval (a linear path in cents reads 0.1 ... 0.9, a raised cosine 0.024 ... 0.976);
   - `overshoot_cents`: the farthest the pitch goes past B in the 80 ms after it arrives;
   - `dip_db`: the level (an RMS over two periods of the lower note) 30 ms either side of the
     transition, less its lowest value inside it;
   - `burst_db`: the noise inside the transition against the noise 30-130 ms either side; the
     noise is the residual of a harmonic projection that follows the measured track (the
     lab's `core.project` over four periods), above 1 kHz. A crossfade of two pitches reads as
     a burst too (the other note's partials are not on the track): that is a fault a slur
     test should flag;
   - `click_z`: the largest click statistic (below) inside the transition; `click_db`, WG6's
     own measure: the largest high-passed (0.3 sr) magnitude inside the transition (+-5 ms)
     over the 99.9th percentile of the steady 100 ms either side — "no sample-to-sample step
     above the band's" is this number placed in the references' band.
4. **Clicks**, anywhere in the file: the signal high-passed at 0.3 of the sample rate (8th-order
   Butterworth), each sample's magnitude over the largest magnitude of its neighbours from 1 ms
   to 2.5 periods of the family's lowest pitch away on either side; a click is a sample over
   Z_CLICK = 3 (9.5 dB louder than anything around it). A scale from the local median fired
   once a period: a blown waveform's sharp corner is a high-passed peak every period, and
   only its having a peer a period away tells it from a click. A linear-prediction detector
   (Vaseghi; Godsill & Rayner), even with a long-term pitch predictor, read the period's pulse
   of a vibrato tone as clicks (its integer lag cannot follow the period) and was dropped.
   The floor (M3): a step is seen when its high-passed size is several times the noise's
   largest value there; `tests/test_winds.py` pins the sizes found and missed.

What the windows cannot see (M3): a transition shorter than about two periods of the lower
note is read at about that length; the burst's projection blurs over four periods, so a clean
fast glide reads a few dB of "burst" from the projection alone (`tests/test_winds.py` pins
both).
"""
import numpy as np
from scipy import signal

from .core import yin_track, median_filter, refine_track, phase_of, project, resynth

Z_CLICK = 3.0


def _level(x, sr, win_s, times):
    w = max(int(win_s * sr), 8)
    p = np.convolve(x * x, np.ones(w) / w, mode="same")
    idx = np.clip((times * sr).astype(int), 0, len(x) - 1)
    return 10 * np.log10(p[idx] + 1e-20)


def stable_runs(t, c, voiced, min_s=0.08, tol=25.0):
    """[(i0, i1, median cents)] of runs where c stays within tol of its running median."""
    dt = float(np.median(np.diff(t))) if len(t) > 1 else 0.0025
    med = median_filter(np.where(voiced, c, np.nan_to_num(c)), max(int(0.06 / dt) | 1, 3))
    ok = voiced & (np.abs(c - med) < tol)
    runs, i = [], 0
    while i < len(ok):
        if not ok[i]:
            i += 1
            continue
        j = i
        while j + 1 < len(ok) and ok[j + 1] and abs(c[j + 1] - np.median(c[i:j + 1])) < tol:
            j += 1
        if t[j] - t[i] >= min_s:
            runs.append([i, j, float(np.median(c[i:j + 1]))])
        i = j + 1
    merged = []
    for r in runs:
        if merged and abs(r[2] - merged[-1][2]) < 50.0:
            merged[-1][1] = r[1]
            merged[-1][2] = float(np.median([merged[-1][2], r[2]]))
        else:
            merged.append(r)
    return merged


def _hp(x, sr):
    sos = signal.butter(8, 0.3 * sr, btype="highpass", fs=sr, output="sos")
    return np.abs(signal.sosfiltfilt(sos, x))


def clicks(x, sr, z=Z_CLICK, f_lo=60.0):
    """(times s of each click, the statistic per sample). The signal high-passed at 0.3 sr
    (8th-order Butterworth: a wind's partials are weak there, a step's energy is not); each
    sample's magnitude over the largest magnitude 1 ms to 2.5 / f_lo s either side of it. A
    blown waveform's sharp corner is a high-passed peak every period, and has a peer one
    period away inside the span; a click has none."""
    from scipy.ndimage import maximum_filter1d
    d = _hp(x, sr)
    g = max(int(0.001 * sr), 1)
    W = max(int(2.5 / f_lo * sr), 4 * g)
    size = W - g
    # the largest over [n - W, n - g] and over [n + g, n + W]
    left = maximum_filter1d(d, size, origin=(size - 1) // 2, mode="nearest")
    left = np.concatenate([np.zeros(g), left[:-g]])
    right = maximum_filter1d(d, size, origin=-(size // 2), mode="nearest")
    right = np.concatenate([right[g:], np.zeros(g)])
    peer = np.maximum(left, right)
    zz = d / np.maximum(peer, 1e-9 * max(float(d.max()), 1e-30))
    zz[:W] = np.minimum(zz[:W], 1.0)
    zz[-W:] = np.minimum(zz[-W:], 1.0)
    hits = np.nonzero(zz > z)[0]
    ev = []
    for h in hits:
        if not ev or h - ev[-1] > int(0.005 * sr):
            ev.append(h)
    return np.array(ev) / sr, zz


def _residual_hi(x, sr, t, f, f_ref, hp_hz=1000.0):
    ff = refine_track(x, sr, t, f, f_ref)
    phi, _ = phase_of(t, ff, len(x), sr)
    nh = max(1, int(0.45 * sr / f_ref))
    cen, c = project(x, phi, sr, f_ref, nh, periods=4.0, window="hann")
    h = resynth(len(x), phi, cen, c)
    r = x - h
    r[: cen[0] if len(cen) else len(r)] = 0.0
    if len(cen):
        r[cen[-1]:] = 0.0
    sos = signal.butter(4, hp_hz, btype="highpass", fs=sr, output="sos")
    return signal.sosfiltfilt(sos, r)


def transition(x, sr, t_a, t_b, c_a, c_b, zz):
    """The readings of one transition between stable notes ending at t_a and starting at t_b
    (coarse, s) at c_a and c_b cents (re A4)."""
    f_a, f_b = 440 * 2 ** (c_a / 1200), 440 * 2 ** (c_b / 1200)
    lo, hi = min(f_a, f_b), max(f_a, f_b)
    s0, s1 = max(int((t_a - 0.25) * sr), 0), min(int((t_b + 0.25) * sr), len(x))
    seg = x[s0:s1]
    t, f, ap = yin_track(seg, sr, lo * 2 ** (-0.25), hi * 2 ** 0.25, hop_s=0.001, win_periods=2, f_hint=hi)
    if len(f) < 50:
        return None
    t = t + s0 / sr
    c = 1200 * np.log2(f / 440.0)
    d = c_b - c_a
    tol = max(15.0, 0.1 * abs(d))
    inA = np.abs(c - c_a) <= tol
    inB = np.abs(c - c_b) <= tol
    mid = 0.5 * (t_a + t_b)
    # the last frame in A before the middle; the first in B after it that stays 30 ms
    ia = np.nonzero(inA & (t <= mid + 0.02))[0]
    if not len(ia):
        return None
    ia = ia[-1]
    stay = max(int(0.03 / 0.001), 1)
    ib = None
    for j in range(ia + 1, len(t) - stay):
        if inB[j] and inB[j:j + stay].all():
            ib = j
            break
    if ib is None:
        return None
    ta, tb = float(t[ia]), float(t[ib])
    out = {"interval_cents": float(d), "dur_ms": 1000 * (tb - ta)}
    if tb > ta:
        u = np.interp(ta + np.array([0.1, 0.3, 0.5, 0.7, 0.9]) * (tb - ta), t, (c - c_a) / d)
        out["path"] = [float(v) for v in u]
    after = (t >= tb) & (t <= tb + 0.08)
    out["overshoot_cents"] = float(max(0.0, np.max((c[after] - c_b) * np.sign(d)))) if after.any() else 0.0
    lev = _level(x, sr, 2.0 / lo, t)
    side = ((t >= ta - 0.03) & (t < ta)) | ((t > tb) & (t <= tb + 0.03))
    inside = (t >= ta) & (t <= tb)
    if side.any() and inside.any():
        out["dip_db"] = float(np.mean(lev[side]) - np.min(lev[inside]))
    try:
        r = _residual_hi(seg, sr, t - s0 / sr, f, float(np.sqrt(lo * hi)))
        rt = np.arange(len(r)) / sr + s0 / sr
        ins = (rt >= ta) & (rt <= max(tb, ta + 0.005))
        steady = ((rt >= ta - 0.13) & (rt <= ta - 0.03)) | ((rt >= tb + 0.03) & (rt <= tb + 0.13))
        if ins.sum() > 10 and steady.sum() > 100:
            out["burst_db"] = float(10 * np.log10(np.mean(r[ins] ** 2) / (np.mean(r[steady] ** 2) + 1e-30) + 1e-30))
    except (ValueError, IndexError):
        pass
    a, b = int(ta * sr), int(tb * sr) + 1
    out["click_z"] = float(np.max(zz[max(a - int(0.005 * sr), 0):b + int(0.005 * sr)]))
    d = _hp(x[s0:s1], sr)
    dt_ = np.arange(len(d)) / sr + s0 / sr
    ins = (dt_ >= ta - 0.005) & (dt_ <= tb + 0.005)
    st = ((dt_ >= ta - 0.13) & (dt_ <= ta - 0.03)) | ((dt_ >= tb + 0.03) & (dt_ <= tb + 0.13))
    if ins.any() and st.sum() > 100:
        out["click_db"] = float(20 * np.log10((d[ins].max() + 1e-30) / (np.percentile(d[st], 99.9) + 1e-30)))
    out["t_s"] = [ta, tb]
    return out


def analyse(x, sr, f_range):
    """{"transitions": [...], "click_s": [...]} for mono x."""
    t, f, ap = yin_track(x, sr, f_range[0], f_range[1])
    if len(f) < 20:
        return {"transitions": [], "click_s": []}
    lev = _level(x, sr, 0.01, t)
    voiced = (ap < 0.3) & (lev > np.percentile(lev, 99) - 40)
    c = 1200 * np.log2(np.maximum(f, 1.0) / 440.0)
    runs = stable_runs(t, c, voiced)
    ct, zz = clicks(x, sr, f_lo=f_range[0])
    trans = []
    for (a0, a1, ca), (b0, b1, cb) in zip(runs, runs[1:]):
        if abs(cb - ca) < 70.0:
            continue
        r = transition(x, sr, float(t[a1]), float(t[b0]), ca, cb, zz)
        if r:
            trans.append(r)
    return {"transitions": trans, "click_s": [float(v) for v in ct]}


def summary(res):
    """The registry's flat dict: medians over the transitions, and each one's values."""
    tr = res["transitions"]
    out = {"n_transitions": float(len(tr)), "click_count": float(len(res["click_s"]))}
    if not tr:
        return out
    for k in ("dur_ms", "dip_db", "burst_db", "overshoot_cents", "click_z", "click_db"):
        v = [q[k] for q in tr if q.get(k) is not None]
        if v:
            out[k] = float(np.median(v))
            out[k + "_each"] = [float(q[k]) if q.get(k) is not None else None for q in tr]
    paths = [q["path"] for q in tr if q.get("path")]
    if paths:
        out["path"] = [float(v) for v in np.median(np.array(paths), axis=0)]
    out["interval_cents_each"] = [q["interval_cents"] for q in tr]
    return out
