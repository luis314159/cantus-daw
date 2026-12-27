"""Terminus in Python (docs/round51/terminus-ceiling.md), read from `crates/cantus-dsp/src/terminus.rs`
and `terminus_os.rs`: the clipper, both gain stages, the true-peak safety stage, every style; no DC
filter, no dither, the Normal monitor. The sums in f64, the micro-decibels in whole numbers as there.
Everything is time-aligned: output sample `n` belongs to input sample `n`. `terminus_faithful.py`
holds it to the released plug-in."""
from dataclasses import dataclass, replace

import numpy as np
from scipy.ndimage import maximum_filter1d
from tonsor_copy import decim, down_taps, interp, levels

SPREAD, RAMP, MARGIN_DB, RELEASE_MS, TP_DELAY = 8, 48, 0.15, 5.0, 17
MICRO = 1e6
# ramp (share of the look-ahead), S-curve, the transient stage's release ms, attack scale, programme
STYLES = {"Clean": (1.0, True, 40.0, 1.0, 1.0), "Punch": (0.4, False, 10.0, 1.0, -0.5),
          "Loud": (0.15, False, 2.5, 2.0, -0.5), "Bus": (1.0, False, 30.0, 0.25, 0.0),
          "Safe": (1.0, True, 150.0, 0.0, 2.0)}


@dataclass(frozen=True)
class Set:
    gain: float = 0.0
    ceiling: float = -1.0
    style: str = "Clean"
    look: float = 2.0
    attack: float = 10.0
    release: float = 200.0
    link_t: float = 0.75
    link_r: float = 1.0
    knee: float = 0.0
    true_peak: bool = True
    clip: float = 0.0


EXPORT = Set(look=5.0)
CASES = {"Clean": Set(), "Punch": Set(style="Punch"), "Loud": Set(style="Loud"), "Bus": Set(style="Bus"),
         "Safe": Set(style="Safe"), "Loud, clipper": Set(style="Loud", clip=1.0), "Export": EXPORT}


def with_gain(s, d):
    return replace(s, gain=float(d))


def coef(ms, sr):
    """In f32, as there: near 1 its rounding is worth 1e-4 of a long release."""
    one = np.float32
    return 0.0 if ms <= 0 else float(np.exp(-one(1) / (one(ms) * one(0.001) * one(sr))))


def db(v):
    return 20 * np.log10(np.maximum(v, 1e-8))


def reduction(level, c, knee):
    over = db(level) - c
    if knee <= 0:
        return np.maximum(over, 0.0)
    return np.where(over <= -knee / 2, 0.0, np.where(over < knee / 2, (over + knee / 2) ** 2 / (2 * knee), over))


def mean_up(v, n):
    """The integer moving average of the last `n`, rounded up."""
    if n == 1:
        return v
    s = np.cumsum(np.concatenate([np.zeros(n, np.int64), v]))
    return (s[n:] - s[:-n] + n - 1) // n


def lookahead(need, hold, b1, b2, release):
    """`Lookahead`: hold, let go, two means. `need` in dB; what comes out is causal, in dB."""
    v = np.ceil(np.maximum(need, 0.0) * MICRO).astype(np.int64)
    h = maximum_filter1d(v, hold, origin=(hold - 1) // 2, mode="constant")  # the last `hold`
    held, now = h.copy(), 0
    if release > 0:
        # only where it decays: from each fall of the hold until the hold passes it again
        at = np.flatnonzero(np.concatenate([[False], h[1:] < h[:-1]]))
        end, hl = 0, h.tolist()
        out = {}
        for i in at.tolist():
            if i < end:
                continue
            now, k = hl[i - 1], i
            while k < len(hl):
                now = int(now * release)
                if hl[k] >= now:
                    break
                out[k] = now
                k += 1
            end = k
        if out:
            held[np.fromiter(out.keys(), np.int64)] = np.fromiter(out.values(), np.int64)
    return mean_up(mean_up(held, b1), b2) / MICRO


def envelopes(need, s, sr):
    """The release stage of both channels, which share the programme's memory."""
    _, _, _, scale, prog = STYLES[s.style]
    att, rel, slow = coef(s.attack * scale, sr), coef(s.release, sr), coef(s.release * max(1 + prog, 0.05), sr)
    work, up, down = 0.0, 1.0 / sr, 1.0 - 1.0 / sr
    cur, out = [0.0, 0.0], ([], [])
    for a, b in zip(need[0].tolist(), need[1].tolist()):
        for ch, x in ((0, a), (1, b)):
            c = cur[ch]
            if x == 0.0 and c == 0.0:
                out[ch].append(0.0)
                continue
            if x > c:
                c = x + (c - x) * att
            else:
                if prog > 0:
                    k = rel + (slow - rel) * min(work, 1.0)
                elif prog < 0:
                    k = rel + (slow - rel) * min(max(1 - c / 6, 0.0), 1.0)
                else:
                    k = rel
                c = x + (c - x) * k
            cur[ch] = c = 0.0 if c < 1e-6 else c
            out[ch].append(c)
        work = work + up if max(cur) > 1.0 else work * down
    return np.array(out)


def clipped(x, t):
    """The clipper: a tanh knee from 70 % of `t`, at 4x; what it changes is cut at 0.40 of the rate."""
    u = interp(x, 4)
    a = 0.7 * t
    m = np.abs(u)
    y = np.where(m <= a, u, np.copysign(a + (t - a) * np.tanh((m - a) / (t - a)), u))
    return x + decim(y - u, 4, down_taps(4, 16, 0.40, 6.0))


def stages(xs, s, sr, read=levels):
    """Up to the safety stage."""
    ramp_share, s_curve, rel_t, _, _ = STYLES[s.style]
    look = round(min(max(s.look, 0), 5) * 0.001 * sr)
    ramp = min(int(look * ramp_share + 0.5), look)
    b1, b2 = ((ramp + 3) // 2, ramp + 2 - (ramp + 3) // 2) if s_curve else (ramp + 1, 1)
    c = 10 ** (s.ceiling / 20)
    xs = [x * 10 ** (s.gain / 20) for x in xs]
    if s.clip > 0:
        xs = [clipped(x, c * 10 ** ((1 - s.clip) * 6 / 20)) for x in xs]
    n = len(xs[0])
    lv = [read(x) if s.true_peak else np.abs(x) for x in xs]
    foot = c * 10 ** (-0.5 * s.knee / 20)
    req = [np.where(v > foot, reduction(v, s.ceiling, s.knee), 0.0) for v in lv]
    loud = np.maximum(*req)
    env = envelopes([r + (loud - r) * s.link_r for r in req], s, sr)
    ys = []
    for ch in range(2):
        need = np.concatenate([req[ch] + (loud - req[ch]) * s.link_t, np.zeros(ramp)])
        t = lookahead(need, ramp + 1, b1, b2, coef(rel_t, sr))[ramp:ramp + n]
        g = np.maximum(t, env[ch])
        ys.append(np.where(g < 1e-6, xs[ch], xs[ch] * 10 ** (-g / 20)))
    return ys


def safety(ys, s, sr, read=levels, margin=MARGIN_DB):
    """The true-peak safety stage, as it is."""
    c, n = 10 ** (s.ceiling / 20), len(ys[0])
    lv = np.maximum(*(read(y) for y in ys))
    need = np.where(lv > c * 0.99, np.maximum(db(lv) - (s.ceiling - margin), 0.0), 0.0)
    return [y * g for y, g in zip(ys, [safe_gain(need, sr)[:n]] * 2)]


def safe_gain(need, sr):
    late = SPREAD + RAMP
    b1 = (RAMP + 3) // 2
    g = lookahead(np.concatenate([need, np.zeros(late)]), 2 * SPREAD + RAMP + 1, b1, RAMP + 2 - b1,
                  coef(RELEASE_MS, sr))[late:]
    return np.where(g < 1e-6, 1.0, 10 ** (-g / 20))


def terminus(xs, s, sr, last=safety):
    """The whole unit; `last` is its safety stage."""
    ys = stages(xs, s, sr)
    c = 10 ** (s.ceiling / 20)
    if s.true_peak:
        ys = last(ys, s, sr)
    return [np.clip(y, -c, c) for y in ys]


def latency(s, sr):
    return (32 if s.clip > 0 else 0) + (2 * TP_DELAY + SPREAD + RAMP if s.true_peak else 0) + round(s.look * 0.001 * sr)
