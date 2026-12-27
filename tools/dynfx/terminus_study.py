"""Terminus at its true-peak ceiling, against the bar of docs/round51/terminus-ceiling.md.

    python -I -X utf8 tools/dynfx/terminus_study.py bar|rates|parts|nulls|sines|edges OUT.csv [jobs]
"""
import csv
import itertools
import os
import sys
from concurrent.futures import ProcessPoolExecutor

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402
from scipy.signal import bilinear, lfilter  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terminus_copy as tc  # noqa: E402
import terminus_remedies as rem  # noqa: E402
import tonsor_guard_edges as edge  # noqa: E402
import tonsor_guards as g  # noqa: E402
import tonsor_material as mat  # noqa: E402
from tonsor_ceiling import BAR_SINES, OTHER_SINES  # noqa: E402

GAINS, EVERY = (4, 8, 18), mat.REAL + mat.MADE
THIRDS = [(1000 * 2 ** (k / 3 - 1 / 6), 1000 * 2 ** (k / 3 + 1 / 6)) for k in range(-13, 13)] + [(18_000, 20_000)]


def over(ys, s):
    return round(max(float(tc.db(g.judge(y))) for y in ys) - s.ceiling, 3)


def k_weighted(x, sr):
    """BS.1770's two filters, from their analogue shapes."""
    f, q, vh = 1681.974450955533, 0.7071752369554196, 10 ** (3.999843853973347 / 20)
    vb, k = vh ** 0.4996667741545416, np.tan(np.pi * f / sr)
    a0 = 1 + k / q + k * k
    x = lfilter([(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
                [1, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0], x)
    f, q = 38.13547087602444, 0.5003270373238773
    k = np.tan(np.pi * f / sr)
    a0 = 1 + k / q + k * k
    return lfilter([1, -2, 1], [1, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0], x)


def loudness(ys, sr):
    """Integrated, with BS.1770's two gates."""
    n = int(0.1 * sr)
    p = sum((k_weighted(y, sr)[:len(y) // n * n].reshape(-1, n) ** 2).mean(axis=1) for y in ys)
    b = np.convolve(p, np.full(4, 0.25), "valid")
    b = b[b > 10 ** ((-70 + 0.691) / 10)]
    b = b[b > 0.1 * b.mean()]
    return float(-0.691 + 10 * np.log10(b.mean()))


def bands(y, sr):
    f, p = np.fft.rfftfreq(len(y), 1 / sr), np.abs(np.fft.rfft(y)) ** 2
    return np.array([p[(f >= a) & (f < b)].sum() for a, b in THIRDS]), p[f < 17_800].sum()


def change(zs, ts, sr):
    """Against today's: LU, the most any third to 16 kHz moves, 18 to 20 kHz, and what is left under 17.8 kHz."""
    a, b = (sum(bands(y, sr)[0] for y in v) for v in (zs, ts))
    d = np.abs(10 * np.log10((a + 1e-20) / (b + 1e-20)))
    left = sum(bands(x - y, sr)[1] for x, y in zip(zs, ts)) / sum(bands(y, sr)[1] for y in ts)
    return [round(loudness(zs, sr) - loudness(ts, sr), 3), round(d[:-1].max(), 3), round(d[-1], 3),
            round(float(10 * np.log10(left + 1e-30)), 1)]


def held(a):
    name, sr, case, d, runs = a
    x = mat.faded(mat.piece(name, sr), sr)
    s = tc.with_gain(tc.CASES[case], d)
    ys, rows = tc.stages(x, s, sr), []
    ts = tc.safety(ys, s, sr)
    for r in runs:
        zs = ts if r == "today" else rem.LAST[r](ys, s, sr)
        rows.append([name, sr, case, d, r, over(zs, s)] + change(zs, ts, sr))
    return rows


def parts(a):
    """One part at a time made perfect, or put aside."""
    name, case, d = a
    x, s, sr = mat.faded(mat.piece(name, 48_000), 48_000), tc.with_gain(tc.CASES[case], d), 48_000
    ys, seen = tc.stages(x, s, sr), tc.stages(x, s, sr, g.perfect)
    return [[name, case, d] + [over(z, s) for z in (
        ys, tc.safety(ys, s, sr), tc.safety(seen, s, sr), tc.safety(ys, s, sr, g.perfect),
        tc.safety(ys, s, sr, margin=0.3))]]


def nulls(a):
    """True peak just at or under the ceiling and no gain: how many samples differ from today's."""
    name, case, under = a
    x, s, sr = mat.faded(mat.piece(name, 48_000), 48_000), tc.CASES[case], 48_000
    x = x * 10 ** ((s.ceiling - under) / 20) / max(g.judge(v) for v in x)
    ys = tc.stages(x, s, sr)
    ts = tc.safety(ys, s, sr)
    return [[name, case, under, r, sum(int(np.count_nonzero(z != t)) for z, t in zip(rem.LAST[r](ys, s, sr), ts)),
             round(float(np.abs(np.array(rem.LAST[r](ys, s, sr)) - ts).max()), 6)] for r in ("banded, beside", "banded, instead")]


def sines(a):
    case, hz, d = a
    sr, s = 48_000, tc.with_gain(tc.CASES[case], d)
    x = np.sin(2 * np.pi * hz * np.arange(3 * sr) / sr + 0.4)
    ys, rows = tc.stages([x, x], s, sr), []
    for r in ("today", "banded, beside", "banded, instead"):
        y = rem.LAST[r](ys, s, sr)[0][sr:2 * sr]
        p = np.abs(np.fft.rfft(y)) ** 2
        p[0], fund = 0.0, p[hz]
        p[np.arange(hz, sr // 2, hz)] = 0.0
        rows.append([case, hz, d, r, round(float(10 * np.log10(p[:20_001].sum() / fund + 1e-30)), 2)])
    return rows


def edges(a):
    """The filter's coming and going, by tonsor-guard.md's limits, on its pad and cymbals."""
    name, sr, case, up = a
    x = mat.faded(getattr(edge, name)(sr), sr)
    s, came = tc.with_gain(tc.CASES[case], 0), []
    x *= 10 ** ((s.ceiling + up) / 20) / np.abs(x).max()
    ys = tc.stages(x, s, sr)
    new, always = rem.banded(count=came)(ys, s, sr), rem.banded(always=True)(ys, s, sr)
    step, swing, tremble, click = edge.compared(ys, tc.safety(ys, s, sr), new, always, sr, rem.TAPS)
    return [[name, sr, case, up, came[0]] + [round(float(v), 3) for v in (*step, *swing, *click)] +
            [round(v, 4) for v in tremble.values()]]


def main(what, out, jobs=1):
    if what in ("bar", "rates"):
        head = ["piece", "rate", "case", "gain", "guard", "over", "LU", "thirds", "18-20k", "left"]
        runs = tuple(k for k in rem.LAST if k != "perfect reader") if what == "bar" else ("today", "banded, beside")
        cases = tc.CASES if what == "bar" else ("Clean", "Loud, clipper", "Export")
        fn, work = held, [(p, sr, k, d, runs) for sr in ((48_000,) if what == "bar" else (44_100, 96_000))
                          for k in cases for d in GAINS for p in EVERY]
    elif what == "parts":
        head = ["piece", "case", "gain", "before the safety stage", "today", "first reader perfect", "last reader perfect",
                "margin 0.3"]
        fn, work = parts, list(itertools.product(EVERY, ("Clean", "Loud", "Loud, clipper"), (4, 18)))
    elif what == "nulls":
        head = ["piece", "case", "dB under", "guard", "samples changed", "by at most"]
        fn, work = nulls, list(itertools.product(EVERY, ("Clean", "Loud, clipper"), (0.0, 0.03, 0.1, 1.0)))
    elif what == "edges":
        head = ["material", "rate", "case", "over", "comings"] + [f"{w} {b}" for w in ("step", "swing") for b, *_ in edge.THIRDS] + [
            "click", "click, by masking", "today's stage, the same", "the new one, the same", "tremble today", "tremble new", "tremble always on"]
        fn, work = edges, list(itertools.product(("pad", "cymbals"), (44_100, 48_000), ("Clean", "Loud, clipper"), (1.5, 4.0, 10.0)))
    else:
        head = ["case", "sine", "gain", "guard", "folds dB"]
        fn, work = sines, list(itertools.product(("Clean", "Loud", "Loud, clipper"), BAR_SINES + OTHER_SINES, (8, 18)))
    with ProcessPoolExecutor(jobs) as ex, open(out, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(head)
        for rows in ex.map(fn, work):
            w.writerows(rows)
            fh.flush()
    print(what, "done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], *(int(v) for v in sys.argv[3:]))
