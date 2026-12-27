"""What could hold Tonsor's ceiling while it oversamples (docs/round51/tonsor-ceiling.md). Each
remedy is a first path and the steps after it; a step takes the channels so far, driven and
clipped, and the ceiling. `added` is the latency beyond today's 40 samples, `cost` the
multiplications a sample and channel."""
import numpy as np
from scipy.ndimage import maximum_filter1d, minimum_filter1d
from tonsor_copy import DOWN_HALF, HALF, decim, down_taps, guard, interp, levels, tonsor

# The second pass: 4x, through shorter filters than the first's. 8 + 16 samples of latency.
AGAIN_F, AGAIN_UP, AGAIN_DOWN = 4, 8, 16


def path(cutoff):
    return lambda xs, f, c, knee, curve: [
        tonsor(x, f, c, knee, curve, down_taps(f, DOWN_HALF, cutoff)) for x in xs]


def clip(ys, c):
    """A plain clip at the base rate."""
    return [np.clip(y, -c, c) for y in ys]


def again(ys, c, f=AGAIN_F, gain=2.0, cutoff=0.5):
    """Repeated clipping and filtering: what still passes the ceiling, found between the samples,
    band-limited as the residual is and taken off, twice over since the filter gives back about
    half."""
    t = down_taps(f, AGAIN_DOWN, cutoff)
    out = []
    for y in ys:
        u = interp(y, f, AGAIN_UP)
        out.append(y + gain * decim(np.clip(u, -c, c) - u, f, t))
    return out


def again_16(ys, c):
    return again(ys, c, 16)


def dip(half, reader=0):
    """Peak windowing: the gain each sample over the ceiling needs, held over +-`half` samples and
    smoothed by a mean as wide, both channels alike — the guard's own shape. With no `reader` it
    reads the samples and not the waveform between them; with one, the 4x waveform through a filter
    of that half-length. No sample passes; no gain where nothing is over."""
    def step(ys, c):
        n, ys = len(ys[0]), [np.pad(y, 2 * half + 1) for y in ys]
        m = np.max([levels(y, reader) for y in ys] if reader else np.abs(ys), axis=0)
        need = np.where(m > c, c / np.maximum(m, 1e-12), 1.0)
        held = minimum_filter1d(need, 2 * half + 1, mode="constant", cval=1.0)
        w = np.ones(2 * half + 1) / (2 * half + 1)
        g = np.convolve(np.pad(held, half, constant_values=1.0), w, "valid")
        g[maximum_filter1d((held < 1.0).astype(np.int8), 2 * half + 1) == 0] = 1.0
        return [(y * g)[2 * half + 1:2 * half + 1 + n] for y in ys]
    step.__name__ = f"dip {half}" + (f" between, {reader}" if reader else "")
    return step


DIPS = {h: dip(h) for h in (8, 16, 24)}
# (hold, reader): 41 and 47 samples. The long reader's cost is over the bar at 2x only.
BETWEEN = {r: dip(h, r) for h, r in ((16, 8), (15, 16))}


FIRST = {"today": path(0.447), "filter": path(0.5), "clip at 1x": lambda xs, f, *a: [tonsor(x, 1, *a) for x in xs]}
RUNS = {
    "clip at 1x": ("clip at 1x", []),
    "today": ("today", []),
    "last clip": ("today", [clip]),
    "filter": ("filter", []),
    "again": ("filter", [again]),
    "again 16": ("filter", [again_16]),
    "again 16 + clip": ("filter", [again_16, clip]),
    "dip 8": ("today", [DIPS[8]]),
    "dip 16": ("today", [DIPS[16]]),
    "dip 24": ("today", [DIPS[24]]),
    "filter + dip 16": ("filter", [DIPS[16]]),
    "dip between, 8": ("today", [BETWEEN[8]]),
    "dip between, 16": ("today", [BETWEEN[16]]),
    "guard": ("today", [guard]),
}
FINAL = ("last clip", "dip 16", "dip between, 8", "dip between, 16")


def run(name, xs, f, c, knee, curve, known=None):
    """The output of `name`; `known` keeps what the remedies share (one input, one setting)."""
    known = {} if known is None else known
    first, steps = RUNS[name]
    key = (first,)
    if key not in known:
        known[key] = FIRST[first](xs, f, c, knee, curve)
    for step in steps:
        after = key + (step.__name__,)
        if after not in known:
            known[after] = step(known[key], c)
        key = after
    return known[key]


def added(name):
    more = {"again": AGAIN_UP + AGAIN_DOWN, "again_16": AGAIN_UP + AGAIN_DOWN, "guard": 53,
            "dip 8": 16, "dip 16": 32, "dip 24": 48,
            BETWEEN[8].__name__: 32 + 9, BETWEEN[16].__name__: 30 + 17}
    return sum(more.get(s.__name__, 0) for s in RUNS[name][1])


def cost(name, f):
    """(F - 1) phases of 32 up and the residual's low-pass down; the same for a second pass; the
    guard's detector is 3 phases of 32. (A dip or the guard is a mean and a minimum besides: sums
    and comparisons, and only while something is over.)"""
    m = (f - 1) * 2 * HALF + 2 * DOWN_HALF * f + 1
    for s in RUNS[name][1]:
        g = {"again": AGAIN_F, "again_16": 16}.get(s.__name__)
        m += (g - 1) * 2 * AGAIN_UP + 2 * AGAIN_DOWN * g + 1 if g else 96 if s is guard else 2 + sum(6 * r for r, b in BETWEEN.items() if s is b)
    return m
