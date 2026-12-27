"""The guard's parts, each of which can be swapped (docs/round51/tonsor-guard.md): the reader that
says how high the wave is round every sample, and the gain made from it. Also the study's judge."""
import numpy as np
from scipy.fft import irfft, next_fast_len, rfft
from scipy.ndimage import maximum_filter1d, minimum_filter1d
from tonsor_copy import GUARD_AIM, GUARD_HALF, GUARD_REACH, interp, levels, vertex

GAP = 4096


def rebuilt(x, f=8):
    """`x` at `f` points a sample, exact up to half the sample rate."""
    n = next_fast_len(len(x) + 2 * GAP, real=True)
    n += n % 2
    s = rfft(np.pad(x, (GAP, n - len(x) - GAP)))
    s[-1] *= 0.5
    return irfft(np.pad(s, (0, n * f // 2 + 1 - len(s))), n * f)[GAP * f:(GAP + len(x)) * f] * f


def judge(x):
    """The true peak: 8 points a sample and parabolas, blind to nothing under half the rate."""
    return vertex(rebuilt(x)).max()


def by_intervals(points, f, n):
    """The unit's own way from points to a level a sample: the larger of the two intervals that touch it."""
    v = vertex(points)[:f * n].reshape(n, f).max(axis=1)
    return np.maximum(v, np.concatenate([[0.0], v[:-1]]))


def perfect(x):
    return by_intervals(rebuilt(x), 8, len(x))


def shaped(lvl, aim, half=GUARD_HALF, reach=GUARD_REACH):
    """The gain: what each sample needs, held over +-(half + reach), smoothed by a mean of +-half."""
    need = np.where(lvl > aim, aim / np.maximum(lvl, 1e-12), 1.0)
    held = minimum_filter1d(need, 2 * (half + reach) + 1, mode="constant", cval=1.0)
    w = 2 * half + 1
    g = np.convolve(np.pad(held, half, constant_values=1.0), np.full(w, 1.0 / w), "valid")
    g[maximum_filter1d((held < 1.0).astype(np.int8), w) == 0] = 1.0
    return g


def guarded(ys, c, reader=levels, aim=GUARD_AIM, half=GUARD_HALF, reach=GUARD_REACH, passes=1):
    """The channels held under `c` by a guard of those parts."""
    e = 2 * half + reach + 1
    n, ys = len(ys[0]), [np.pad(y, e) for y in ys]
    for _ in range(passes):
        g = shaped(np.max([reader(y) for y in ys], axis=0), c * aim, half, reach)
        ys = [y * g for y in ys]
    return [y[e:e + n] for y in ys]


def two_steps(near, beta, far=6, far_beta=6.0):
    """A long reader made cheap: the half-way points through `near` taps a side at the base rate, then
    the quarters between those through `far` taps a side at twice the rate, where the wave is far
    from the band's edge and a short filter reads it exactly."""
    def points(x):
        return interp(interp(x, 2, near, beta), 2, far, far_beta)

    def reader(x):
        return by_intervals(points(x), 4, len(x))
    reader.points = points
    reader.multiplies = 2 * near + 4 * far
    reader.delay = near + far // 2
    return reader


def edge_taps(side=24, short=0.003, leak=0.0005):
    """The half-way points of what the low-pass takes off, by `side` taps a side: least squares over
    that band alone (0.43 of the rate to `short` of half of it), a leak from under it weighed at
    `leak`. A filter that need not read the rest of the band gets that much nearer the edge. One side,
    nearest first; the other is its mirror."""
    k = np.arange(side) + 0.5

    def band(lo, hi):
        f = np.linspace(lo, hi, 400)
        return 2.0 * np.cos(2.0 * np.pi * np.outer(f, k)), (hi - lo) / len(f)
    (a, wa), (b, wb) = band(0.43, 0.5 - short), band(0.0, 0.425)
    m = a.T @ a * wa + leak * wb * (b.T @ b) + 1e-6 * np.eye(side)
    return np.linalg.solve(m, a.sum(axis=0) * wa).astype(np.float32).astype(float)


def watched(y, w, points, edge):
    """How high `y` goes, from the points of `w`, its low-passed sound, and those of what was taken off:
    its half-way points through `edge` (or, a number and a beta, a plain reader's), and its quarters
    from the turn it makes from a sample to the next, half a turn a sample."""
    p = points(w)
    if isinstance(edge, tuple):
        half = interp(y, 2, *edge)[1::2] - p[2::4]
    else:
        n = len(edge)
        half = np.convolve(y - w, np.concatenate([edge[::-1], edge]))[n:n + len(y)]
    e = np.stack([y - w, half], axis=1).ravel()  # the edge, two points a sample
    q = p.copy()
    q[0::2] += e
    q[1::2] += np.sqrt(0.5) * (e + np.append(e[1:], 0.0))
    return by_intervals(q, 4, len(y))


def one_step(near, beta=6.0, f=4):
    def reader(x):
        return by_intervals(interp(x, f, near, beta), f, len(x))
    reader.multiplies = (f - 1) * 2 * near
    reader.delay = near + 1
    return reader


def low(half, cutoff, beta):
    """A low-pass at the base rate, flat to just under `cutoff` (a share of the rate)."""
    m = np.arange(-half, half + 1)
    h = np.sinc(2 * cutoff * m) * np.i0(beta * np.sqrt(1 - (m / half) ** 2))
    return (h / h.sum()).astype(np.float32).astype(float)


def banded(ys, c, taps, reader, watch=None, aim=GUARD_AIM, half=GUARD_HALF, reach=GUARD_REACH, stay=12_000,
           always=False, count=None):
    """A guard that takes off the last of the band where it acts: near the edge no reader of a sane
    length sees the wave, so what it holds is first made readable. `ys` low-passed is what is read.
    Where that, or the sound as it came, is over, the low-passed sound is crossfaded in and stays for
    `stay` samples more; the gain is made from its level. The sound as it came is read at its samples
    alone, or between them too by `watch`, the `edge` of `watched`. Never over: the input, to the bit.
    `always`: the filter never leaves. `count`, a list: how many times it came in is added to it."""
    e = 2 * half + reach + 1
    n, ys = len(ys[0]), [np.pad(y, e) for y in ys]
    ws = [np.convolve(y, taps, "same") for y in ys]
    lvl = np.max([reader(w) for w in ws], axis=0)
    came = [watched(y, w, reader.points, watch) if watch is not None else np.abs(y) for y, w in zip(ys, ws)]
    on = np.maximum(lvl, np.max(came, axis=0)) > c * aim
    at = np.maximum.accumulate(np.where(on, np.arange(len(on)), -stay - 1))
    on = (np.arange(len(on)) - at <= stay) | always
    if count is not None:
        count.append(int(np.count_nonzero(np.diff(on.astype(np.int8)) > 0)))
    mix = 2.0 * (1.0 - shaped(np.where(on, 2.0, 0.0), 1.0, half, reach))
    g = shaped(lvl, c * aim, half, reach)
    return [((y + mix * (w - y)) * g)[e:e + n] for y, w in zip(ys, ws)]
