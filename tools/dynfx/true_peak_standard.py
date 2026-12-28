"""The live meters' true peak beside the published one: ITU-R BS.1770 (Annex 2)'s own interpolator, its
stated under-read, and EBU Tech 3341's cases 15 to 23 with their tolerance (docs/round51/terminus-ceiling.md).
The coefficients below are the document's table, column by column, not read from our crate.

    python -I -X utf8 tools/dynfx/true_peak_standard.py OUT.csv
"""
import csv
import os
import sys

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terminus_copy as tc  # noqa: E402
import tonsor_guards as g  # noqa: E402
import tonsor_material as mat  # noqa: E402

SR = 48_000
A = [0.0017089843750, 0.0109863281250, -0.0196533203125, 0.0332031250000, -0.0594482421875, 0.1373291015625,
     0.9721679687500, -0.1022949218750, 0.0476074218750, -0.0266113281250, 0.0148925781250, -0.0083007812500]
B = [-0.0291748046875, 0.0292968750000, -0.0517578125000, 0.0891113281250, -0.1665039062500, 0.4650878906250,
     0.7797851562500, -0.2003173828125, 0.1015625000000, -0.0582275390625, 0.0330810546875, -0.0189208984375]
PHASES = (A, B, B[::-1], A[::-1])


def db(v):
    return float(tc.db(v))


def published(x):
    """Annex 2: four phases, the largest absolute value."""
    return db(max(np.abs(np.convolve(x, p)).max() for p in PHASES))


def ours(x):
    return db(tc.levels(x).max())


def exact(x):
    return db(g.judge(x))


def tapered(x, sr, ms=10):
    n = sr * ms // 1000
    w = 0.5 - 0.5 * np.cos(np.pi * (np.arange(n) + 0.5) / n)
    x[:n] *= w
    x[-n:] *= w[::-1]
    return x


def sine(part, amp, deg, seconds=1.0):
    n = np.arange(int(SR * seconds))
    return tapered(amp * np.sin(2 * np.pi * part * n + np.radians(deg)), SR)


def burst(offset):
    """Cases 20 to 23: fs/6 at 0.5 with one period of fs/4 at 1.0 in it, made at 4 fs, filtered, every fourth."""
    one = np.sin(2 * np.pi * np.arange(16) / 16)
    side = 0.5 * np.sin(2 * np.pi * np.arange(24 * 2000) / 24)
    x = tapered(np.concatenate([side, one, side]), 4 * SR)
    s = np.fft.rfft(x)  # the anti-aliasing filter: straight to 0.45 of fs, nothing over half of it
    f = np.fft.rfftfreq(len(x), 1 / (4 * SR)) / SR
    s *= np.clip((0.5 - f) / 0.05, 0, 1)
    return np.fft.irfft(s, len(x))[offset::4]


if __name__ == "__main__":
    rows = []

    def say(kind, name, x, want=None):
        e = exact(x)
        rows.append([kind, name, "" if want is None else want, round(e, 3), round(published(x), 3), round(ours(x), 3),
                     round(published(x) - e, 3), round(ours(x) - e, 3)])
        print(*rows[-1], flush=True)

    for case, part, amp, deg, want in ((15, 1 / 4, 0.5, 0, -6), (16, 1 / 4, 0.5, 45, -6), (17, 1 / 6, 0.5, 60, -6),
                                       (18, 1 / 8, 0.5, 67.5, -6), (19, 1 / 4, 1.41, 45, 3)):
        say("3341", case, sine(part, amp, deg), want)
    for k in range(4):
        say("3341", 20 + k, burst(k), 0)
    for part in (0.30, 0.40, 0.45, 0.4583, 0.47, 0.48, 0.49, 0.495):
        for kind, deg in (("sine, the worst of 30 phases", range(0, 180, 6)),):
            each = [sine(part, 0.5, d, 0.25) for d in deg]
            e = max(exact(x) for x in each)
            rows.append([kind, part, -6.02, round(e, 3), round(min(map(published, each)), 3), round(min(map(ours, each)), 3),
                         round(min(published(x) - exact(x) for x in each), 3), round(min(ours(x) - exact(x) for x in each), 3)])
            print(*rows[-1], flush=True)
    for name in mat.REAL + mat.MADE:
        x = mat.faded(mat.piece(name, SR), SR)[0]
        say("as it is", name, x)
        say("clipped 8 dB in", name, np.clip(x * 10 ** 0.4, -1, 1))
    with open(sys.argv[1], "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([["kind", "what", "should read", "exact", "published", "ours", "published - exact",
                                   "ours - exact"]] + rows)
