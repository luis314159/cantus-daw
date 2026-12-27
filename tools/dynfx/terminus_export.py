"""The export's loudness step (`cantus-export`, `normalise`) and what would make its file read its
ceiling on an exact meter (docs/round51/terminus-ceiling.md).

    python -I -X utf8 tools/dynfx/terminus_export.py OUT.csv
"""
import csv
import os
import sys
import time

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terminus_copy as tc  # noqa: E402
import tonsor_guards as g  # noqa: E402
import tonsor_material as mat  # noqa: E402
from tonsor_copy import vertex  # noqa: E402
from terminus_study import loudness  # noqa: E402

SR, CEILING, MOST = 48_000, -1.0, 30.0


def meter(ys):
    """What the export reads today: the short reader."""
    return max(float(tc.db(tc.levels(y).max())) for y in ys)


def exact(ys, n=32_768, edge=2_048):
    """The judge in pieces, as a program would: each block with `edge` samples of its neighbours, faded where
    they end, rebuilt by its own transform at 8 points a sample. Memory for one block, whatever the length."""
    top, fade = 0.0, 0.5 - 0.5 * np.cos(np.pi * (np.arange(edge) + 0.5) / edge)
    w = np.concatenate([fade, np.ones(n - 2 * edge), fade[::-1]])
    step = n - 4 * edge
    for y in ys:
        y = np.pad(y, (2 * edge, n))
        for at in range(0, len(y) - n + 1, step):
            s = np.fft.rfft(y[at:at + n] * w)
            s[-1] *= 0.5
            p = np.fft.irfft(np.pad(s, (0, 4 * n + 1 - len(s))), 8 * n) * 8
            top = max(top, vertex(p[(2 * edge - 1) * 8:(n - 2 * edge + 1) * 8]).max())
    return float(tc.db(top))


def normalise(x, target, how):
    """`normalise` with its limiter. "today": its own meter. "held": the file's true peak read exactly, the ceiling
    handed to the limiter lowered by what passes, and at the end a trim for what is left. "exact": the same, and raised
    by what is spare too, so that the file reads its ceiling from both sides."""
    read = meter if how == "today" else exact
    at, tp, asked, best = loudness(x, SR), read(x), CEILING, None
    gain = min(target - at, MOST)
    if tp + gain <= CEILING:
        return [v * 10 ** (gain / 20) for v in x], 0
    for k in range(1, 7 if how == "today" else 9):
        ys = tc.terminus(x, tc.Set(gain=0.0, ceiling=asked, look=5.0), SR) if gain == 0 else tc.terminus(
            [v * 10 ** (gain / 20) for v in x], tc.Set(ceiling=asked, look=5.0), SR)
        err = target - loudness(ys, SR)
        spare = 0.0 if how == "today" else CEILING - read(ys)
        off = max(-spare, 0.0) if how == "held" else abs(spare)
        miss = max(abs(err) / 0.05, off / 0.02)
        if best is None or miss < best[0]:
            best = (miss, ys, k)
        if miss < 1 or gain >= MOST:
            break
        gain = min(gain + err, MOST)
        if how == "exact" or spare < 0:
            asked = min(asked + spare, 0.0)
    ys = best[1]
    if how != "today" and read(ys) > CEILING:
        ys = [y * 10 ** ((CEILING - read(ys)) / 20) for y in ys]
    return ys, k


if __name__ == "__main__":
    rows = []
    for name in mat.REAL + mat.MADE:
        x = mat.faded(mat.piece(name, SR), SR)
        a = time.perf_counter()
        whole = max(float(tc.db(g.judge(v))) for v in x)
        b = time.perf_counter()
        apart = exact(x) - whole
        c = time.perf_counter()
        for target in (-14.0, -9.0):
            for how in ("today", "held", "exact"):
                ys, k = normalise(x, target, how)
                rows.append([name, target, how, k, round(loudness(ys, SR) - target, 3),
                             round(max(float(tc.db(g.judge(y))) for y in ys) - CEILING, 3), round(meter(ys) - CEILING, 3),
                             round(apart, 4), round((c - b) / (2 * len(x[0]) / SR) * 1000, 1)])
                print(*rows[-1], flush=True)
    with open(sys.argv[1], "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([["piece", "target", "how", "passes", "LU off", "reads over", "its own meter says",
                                   "blocks against whole", "ms a second and channel"]] + rows)
