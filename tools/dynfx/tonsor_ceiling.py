"""How far Tonsor passes its ceiling while it oversamples with True peak off, and what each remedy
would do (docs/round51/tonsor-ceiling.md). Ceiling 0 dB; every piece at a sample peak of 0 dBFS.

    python -I -X utf8 tools/dynfx/tonsor_ceiling.py today|remedies|rates|alias|ideal|level|nulls OUT.csv [jobs]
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
import tonsor_material as mat  # noqa: E402
import tonsor_remedies as rem  # noqa: E402
from tonsor_copy import db, decim, down_taps, interp, shape, true_peak, up_taps  # noqa: E402,F401

# At a knee of 0 the three curves are one plain clip: they differ only with a knee.
CURVES = (("hard", 0.0), ("hard", 6.0), ("soft", 6.0), ("analog", 6.0))
DRIVES = (4, 8, 18)
# The bar's, and others no remedy was chosen on.
BAR_SINES, OTHER_SINES = (5003, 7001, 11003, 14983), (3001, 6007, 9001, 13003, 17011)
NUDGE = 10 ** (0.1 / 20)


def over(ys):
    m = np.max(np.abs(ys), axis=0)
    return [round(float(v), 4) for v in (
        db(m.max()), max(db(true_peak(y)) for y in ys),
        100 * np.mean(m > 1 + 1e-6), 100 * np.mean(m > NUDGE))]


def job(a):
    name, sr, runs, f = a
    xs, rows = mat.piece(name, sr), []
    for (curve, knee), d in itertools.product(CURVES, DRIVES):
        driven, known = [x * 10 ** (d / 20) for x in xs], {}
        for r in runs:
            ys = rem.run(r, driven, f, 1.0, knee, curve, known)
            rows.append([name, sr, r, f, curve, knee, d] + over(ys))
    return rows


def alias(a):
    """A sine that repeats in one second at 48 kHz: whatever is on no harmonic is a fold."""
    r, f, hz, drive = a
    sr = 48_000
    x = 10 ** (drive / 20) * np.sin(2 * np.pi * hz * np.arange(3 * sr) / sr + 0.4)
    y = rem.run(r, [x], f, 1.0, 0.0, "hard")[0][sr:2 * sr]
    p = np.abs(np.fft.rfft(y)) ** 2
    p[0] = 0.0
    own = np.arange(hz, sr // 2, hz)
    fund = p[hz]
    p[own] = 0.0
    return [[r, f, hz, drive, round(float(10 * np.log10(p[:20_001].sum() / fund + 1e-30)), 2)]]


def ideal_clip(x, curve, knee):
    """The waveform clipped at 64x and band-limited to the base rate by long filters."""
    f, half = 64, 96
    k = 10 ** (-knee / 20)
    u = shape(interp(x, f, half, 12.0), k, 1.0, curve)
    return decim(u, f, down_taps(f, half, 0.47, 9.0))


def ideal(a):
    """Two seconds round the loudest: what is under 20 kHz against the ideal's, dB of the ideal."""
    name, runs, factors = a
    sr, rows = 48_000, []
    x = mat.piece(name, sr)
    at = int(np.clip(np.abs(x).max(axis=0).argmax(), sr, x.shape[1] - sr))
    x = x[:, at - sr:at + sr]
    fr = np.fft.rfftfreq(x.shape[1] - 2000, 1 / sr) <= 20_000
    spec = lambda v: np.fft.rfft(v[1000:-1000] * np.hanning(len(v) - 2000))[fr]  # noqa: E731
    for (curve, knee), d in itertools.product((("hard", 0.0), ("soft", 6.0)), DRIVES):
        xs = [v * 10 ** (d / 20) for v in x]
        want = [spec(ideal_clip(v, curve, knee)) for v in xs]
        for f, r in itertools.product(factors, runs):
            got = [spec(y) for y in rem.run(r, xs, f, 1.0, knee, curve)]
            e = sum((np.abs(g - w) ** 2).sum() for g, w in zip(got, want))
            rows.append([name, r, f, curve, knee, d,
                         round(float(10 * np.log10(e / sum((np.abs(w) ** 2).sum() for w in want))), 2)])
    return rows


def level(name):
    """What a gain takes off the whole against today's, at 4x: dB of mean square, the share of
    samples it moves, and its deepest."""
    xs, rows = mat.piece(name, 48_000), []
    for d in DRIVES:
        driven, known = [x * 10 ** (d / 20) for x in xs], {}
        was = rem.run("today", driven, 4, 1.0, 0.0, "hard", known)
        for r in ("dip 16", "dip between, 8", "dip between, 16", "guard"):
            ys = rem.run(r, driven, 4, 1.0, 0.0, "hard", known)
            g = np.concatenate([y[np.abs(w) > 1e-4] / w[np.abs(w) > 1e-4] for y, w in zip(ys, was)])
            rows.append([name, r, d] + [round(float(v), 2) for v in (
                20 * np.log10(np.linalg.norm(ys) / np.linalg.norm(was)), 100 * np.mean(g < 0.9995), db(g.min()))])
    return rows


def nulls():
    x = mat.piece("hip hop · Unruly", 48_000)
    top = max(np.abs(interp(v, 16)).max() for v in x)
    x = [(v / top * 0.94).astype(np.float32).astype(float) for v in x]
    return [[r, f, all(np.array_equal(a, b) for a, b in zip(rem.run(r, x, f, 1.0, 0.0, "soft"), x))]
            for r in rem.RUNS for f in (2, 4, 8, 16)]


def main(what, out, jobs=4):
    pieces = mat.REAL + mat.MADE
    # Not those already out by their folds and a sister's measure ("alias").
    chosen = [r for r in rem.RUNS if r not in ("clip at 1x", "again 16", "again 16 + clip", "dip 8", "dip 24")]
    head = ["piece", "rate", "run", "factor", "curve", "knee", "drive", "peak", "true peak", "over %", "over 0.1 dB %"]
    if what == "today":
        fn, work = job, [(n, sr, ("today",), f) for sr in (44_100, 48_000, 96_000) for n in pieces
                         for f in (1, 2, 4, 8, 16)]
    elif what == "remedies":
        fn, work = job, [(n, 48_000, chosen, f) for n in pieces for f in (2, 4, 8, 16)]
    elif what == "rates":
        fn, work = job, [(n, sr, ("today",) + rem.FINAL, f) for sr in (44_100, 96_000) for n in pieces for f in (2, 8)]
    elif what == "alias":
        head = ["run", "factor", "sine", "drive", "folds dB"]
        fn, work = alias, list(itertools.product(rem.RUNS, (2, 4, 8, 16), BAR_SINES + OTHER_SINES, (8, 18)))
    elif what == "ideal":
        head = ["piece", "run", "factor", "curve", "knee", "drive", "error dB"]
        fn, work = ideal, [(n, tuple(rem.RUNS), (2, 8)) for n in mat.REAL]
    elif what == "level":
        head = ["piece", "run", "drive", "mean square dB", "moved %", "deepest dB"]
        fn, work = level, mat.REAL
    else:
        head, rows = ["run", "factor", "null"], nulls()
        fn, work = None, []
    if fn:
        with ProcessPoolExecutor(jobs) as ex:
            rows = [row for part in ex.map(fn, work) for row in part]
    with open(out, "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([head] + rows)
    print(what, len(rows), "rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], *(int(v) for v in sys.argv[3:]))
