"""What could stand where Terminus's true-peak safety stage stands (docs/round51/terminus-ceiling.md).
Each takes the channels after both gain stages and returns them held; the latency each adds and its
multiplications a sample and channel are in `PRICE`."""
import numpy as np
import terminus_copy as tc
import tonsor_guards as g
from tonsor_copy import interp, levels
from tonsor_guard_study import BANDED, WATCH

LOW, NEAR = BANDED["D"]
TAPS, READ = g.low(*LOW), g.two_steps(*NEAR)
# The filter is whole this far either side of a sample that is over; two half-windows of 16 more, and it has the
# gain's own 56 samples of look-ahead. The study was first run with 40, which needs 72: 16 more than its latency says.
REACH = tc.SPREAD + tc.RAMP - 2 * 16


def split(y):
    """How high the sound itself goes, read in two bands: the low-passed one by the two-step reader, the
    sliver taken off by the filter made for it. The sound is left as it is."""
    return g.watched(y, np.convolve(y, TAPS, "same"), READ.points, WATCH)


def one_filter(side=60, top=0.496, start=0.44):
    """The half-way points by one filter, least squares from 0 to `top` of the rate, then the quarters."""
    k = np.arange(side) + 0.5

    def band(lo, hi):
        f = np.linspace(lo, hi, 600)
        return 2 * np.cos(2 * np.pi * np.outer(f, k)), (hi - lo) / 600
    (a, wa), (b, wb) = band(0.0, start), band(start, top)
    h = np.linalg.solve(wa * a.T @ a + wb * b.T @ b + 1e-9 * np.eye(side), wa * a.sum(0) + wb * b.sum(0))
    taps = np.concatenate([h[::-1], h])

    def read(y):
        half = np.convolve(y, taps)[side:side + len(y)]
        return g.by_intervals(interp(np.stack([y, half], 1).ravel(), 2, 6, 6.0), 4, len(y))
    return read


def by(read, margin=tc.MARGIN_DB):
    return lambda ys, s, sr: tc.safety(ys, s, sr, read, margin)


def need_of(lvl, s, act, margin=tc.MARGIN_DB):
    return np.where(lvl > 10 ** (s.ceiling / 20) * act, np.maximum(tc.db(lvl) - (s.ceiling - margin), 0.0), 0.0)


def beside(read):
    """Today's stage whole, and a better reader beside it that speaks only over the ceiling itself: never over,
    today's output to the bit."""
    def last(ys, s, sr):
        need = np.maximum(need_of(np.maximum(*(levels(y) for y in ys)), s, 0.99),
                          need_of(np.maximum(*(read(y) for y in ys)), s, 10 ** (0.03 / 20), 0.1))
        gain = tc.safe_gain(need, sr)[:len(ys[0])]
        return [y * gain for y in ys]
    return last


def banded(keep=True, act_db=0.03, margin=0.1, stay_ms=250.0, always=False, count=None, reach=REACH):
    """Tonsor's way in this stage's own window: where the sound passes the ceiling, the last of the band is taken off
    and what is left is held. `keep`: today's reader stays, and the new one speaks only over the ceiling, so that
    what is never over is today's to the bit. It speaks from `act_db` over it: both gain stages leave everything they
    hold standing at the ceiling itself, where two readers never agree to the hundredth. Without `keep` the new
    one takes the old one's place and threshold."""
    act = 10 ** (act_db / 20) if keep else 0.99

    def last(ys, s, sr):
        c, n = 10 ** (s.ceiling / 20), len(ys[0])
        ws = [np.convolve(y, TAPS, "same") for y in ys]
        lvl = np.max([READ(w) for w in ws], axis=0)
        came = np.max([g.watched(y, w, READ.points, WATCH) for y, w in zip(ys, ws)], axis=0)
        need = need_of(lvl, s, act, margin if keep else tc.MARGIN_DB)
        if keep:
            need = np.maximum(need, need_of(np.maximum(*(levels(y) for y in ys)), s, 0.99))
        stay = int(stay_ms * 0.001 * sr)
        on = np.maximum(lvl, came) > c * act
        at = np.maximum.accumulate(np.where(on, np.arange(n), -stay - 1))
        on = (np.arange(n) - at <= stay) | always
        if count is not None:
            count.append(int(np.count_nonzero(np.diff(on.astype(np.int8)) > 0)))
        mix = 2.0 * (1.0 - g.shaped(np.where(on, 2.0, 0.0), 1.0, 16, reach))
        gain = tc.safe_gain(need, sr)[:n]
        return [(y + mix * (w - y)) * gain for y, w in zip(ys, ws)]
    return last


LAST = {"today": tc.safety, "perfect reader": by(g.perfect), "longer reader, beside": beside(one_filter()),
        "banded, beside": banded(), "banded, instead": banded(keep=False)}
# latency added; multiplications a sample and channel added, symmetric filters folded
PRICE = {"today": (0, 0), "longer reader, beside": (46, 60 + 24), "banded, beside": (40, 32 + 24 + 16 + 24 + 2),
         "banded, instead": (40, 32 + 24 + 16 + 24 + 2 - 96)}
