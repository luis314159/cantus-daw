"""Tonsor's true-peak guard against the bar of docs/round51/tonsor-guard.md: today's, a longer
reader alone, and guards that take off the last of the band where they act.

    python -I -X utf8 tools/dynfx/tonsor_guard_study.py bar|rates|today|blind|parts|sines|nulls OUT.csv [jobs]
"""
import csv
import itertools
import os
import sys
from concurrent.futures import ProcessPoolExecutor

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tonsor_guards as g  # noqa: E402
import tonsor_material as mat  # noqa: E402
from tonsor_ceiling import BAR_SINES, CURVES, DRIVES, OTHER_SINES  # noqa: E402
from tonsor_copy import db, tonsor, true_peak  # noqa: E402

FACTORS = (1, 2, 4, 8, 16)
# (low-pass half, cutoff, beta), (near taps a side, beta, far taps a side): the quickest that
# held on a first, coarse look (three seconds of the hardest pieces), and three with more room.
BANDED = {
    "A": ((23, 0.465, 4.0), (20, 5.0, 4)),
    "B": ((27, 0.465, 4.0), (20, 5.5, 4)),
    "C": ((31, 0.465, 4.0), (20, 5.5, 4)),
    "D": ((31, 0.465, 4.0), (24, 5.5, 4)),
}
# How the sound as it came is read, to know when to act. "D, blind" goes by its samples alone and
# "D, plain" by a plain reader of 16 taps a side: the bar was run with each in turn, and each missed.
WATCH, PLAIN = g.edge_taps(), (16, 3.0)
SHAPE = 2 * g.GUARD_HALF + g.GUARD_REACH


def runner(name, stay=12_000):
    if name == "today":
        return g.guarded
    if name == "longer reader":
        return lambda ys, c: g.guarded(ys, c, g.two_steps(60, 6.0))
    lp, rd = BANDED[name[0]]
    taps, reader, watch = g.low(*lp), g.two_steps(*rd), {"blind": None, "plain": PLAIN}.get(name[3:], WATCH)
    return lambda ys, c: g.banded(ys, c, taps, reader, watch, stay=stay)


def price(name):
    """Samples of latency, and multiplications a sample of the guard alone."""
    if name == "today":
        return 17 + SHAPE, 96
    if name == "longer reader":
        r = g.two_steps(60, 6.0)
        return r.delay + SHAPE, r.multiplies
    lp, rd = BANDED[name]
    r = g.two_steps(*rd)
    return lp[0] + r.delay + SHAPE, -(-(2 * lp[0] + 1) // 8) * 8 + r.multiplies + len(WATCH) + 2


def top(ys, read=g.judge):
    return max(float(db(read(y))) for y in ys)


def held(a):
    name, sr, f, runs = a
    x, rows = mat.faded(mat.piece(name, sr), sr), []
    for (curve, knee), d in itertools.product(CURVES, DRIVES):
        ys = [tonsor(v * 10 ** (d / 20), f, 1.0, knee, curve) for v in x]
        base = sum((z ** 2).sum() for z in g.guarded(ys, 1.0))  # today's
        for r in runs:
            zs = runner(r, sr // 4)(ys, 1.0)
            p = sum((z ** 2).sum() for z in zs)
            rows.append([name, sr, f, curve, knee, d, r, round(top(zs), 3), round(top(zs, true_peak), 3),
                         round(float(10 * np.log10(p / base)), 3)])
    return rows


def parts(a):
    name, f = a
    x, rows = mat.faded(mat.piece(name, 48_000), 48_000), []
    for d in DRIVES:
        ys = [tonsor(v * 10 ** (d / 20), f, 1.0, 0.0, "hard") for v in x]
        rows.append([name, f, d] + [round(top(g.guarded(ys, 1.0, **how)), 3) for how in (
            {}, {"reader": g.perfect}, {"reach": 300}, {"reader": g.perfect, "reach": 300})])
    return rows


def sines(a):
    """As `alias` in tonsor_ceiling.py: one second that repeats, what is on no harmonic is a fold."""
    r, f, hz, d = a
    sr = 48_000
    x = 10 ** (d / 20) * np.sin(2 * np.pi * hz * np.arange(3 * sr) / sr + 0.4)
    y = tonsor(x, f, 1.0, 0.0, "hard")
    y = (runner(r)([y], 1.0)[0] if r != "off" else y)[sr:2 * sr]
    p = np.abs(np.fft.rfft(y)) ** 2
    p[0] = 0.0
    fund = p[hz]
    p[np.arange(hz, sr // 2, hz)] = 0.0
    return [[r, f, hz, d, round(float(10 * np.log10(p[:20_001].sum() / fund + 1e-30)), 2)]]


def nulls(a):
    """The share of samples changed with the true peak under the aim: 0 is the null."""
    name, r, at = a
    x = mat.faded(mat.piece(name, 48_000), 48_000)
    x = x * at / max(g.judge(v) for v in x)
    return [[name, r, at, float(np.mean(np.array(runner(r)(list(x), 1.0)) != x) * 100)]]


def main(what, out, jobs=4):
    every, runs = mat.REAL + mat.MADE, ("today", "longer reader") + tuple(BANDED)
    if what == "bar":
        head = ["piece", "rate", "factor", "curve", "knee", "drive", "guard", "over", "over, the crate's reference", "level"]
        fn, work = held, [(p, 48_000, f, ("A", "D")) for f in FACTORS for p in every]
    elif what == "today":
        head = ["piece", "rate", "factor", "curve", "knee", "drive", "guard", "over", "over, the crate's reference", "level"]
        fn, work = held, [(p, sr, f, ("today",)) for sr, fs in ((48_000, FACTORS), (44_100, (1, 4)), (96_000, (1, 4)))
                          for f in fs for p in every]
    elif what == "blind":
        head = ["piece", "rate", "factor", "curve", "knee", "drive", "guard", "over", "over, the crate's reference", "level"]
        fn, work = held, [(p, 48_000, f, ("longer reader", "D, plain") + tuple(f"{b}, blind" for b in BANDED))
                          for f in FACTORS for p in every]
    elif what == "rates":
        head = ["piece", "rate", "factor", "curve", "knee", "drive", "guard", "over", "over, the crate's reference", "level"]
        fn, work = held, [(p, sr, f, ("D",)) for sr in (44_100, 96_000) for f in (1, 4) for p in every]
    elif what == "parts":
        head = ["piece", "factor", "drive", "today", "perfect reader", "flat gain", "both"]
        fn, work = parts, [(p, f) for p in every for f in (1, 4)]
    elif what == "sines":
        head = ["guard", "factor", "sine", "drive", "folds dB"]
        fn, work = sines, list(itertools.product(("off",) + runs, FACTORS, BAR_SINES + OTHER_SINES, (8, 18)))
    else:
        head = ["piece", "guard", "true peak", "changed %"]
        fn, work = nulls, list(itertools.product(every, runs, (0.5, 0.95, 0.98)))
    for r in runs:
        print(r, "latency %d, %d multiplications" % price(r))
    with ProcessPoolExecutor(jobs) as ex:
        rows = [row for part in ex.map(fn, work) for row in part]
    with open(out, "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([head] + rows)
    print(what, len(rows), "rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], *(int(v) for v in sys.argv[3:]))
