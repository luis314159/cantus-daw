"""Whether the guard's filter is heard as it comes and goes (docs/round51/tonsor-guard.md, "The
filter's coming and going"): a bright pad and cymbals crossing the ceiling, against today's guard and
against the filter left on.

    python -I -X utf8 tools/dynfx/tonsor_guard_edges.py OUT.csv
"""
import csv
import os
import sys

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402
import soundfile as sf  # noqa: E402
from scipy.ndimage import maximum_filter1d  # noqa: E402
from scipy.signal import firwin, resample_poly  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tonsor_guards as g  # noqa: E402
from tonsor_copy import tonsor  # noqa: E402
from tonsor_guard_study import BANDED, WATCH  # noqa: E402
from tonsor_material import faded  # noqa: E402

KIT = "F:/projects/cantus-refs/drums/content/big-rusty-drums/Samples/"
CRASH, RIDE = KIT + "crash_sizzle_17/cr/cl/crs_vl6_rr%d.flac", KIT + "ride_22/rd/cl/rd_vl%d_rr%d.flac"
SECONDS = 12
THIRDS = [(k, k * 2 ** (-1 / 6), k * 2 ** (1 / 6)) for k in (10_000, 12_500, 16_000)] + [(19_000, 18_000, 20_000)]
LIMITS = (0.1, 0.1, 0.1, 0.5)


def pad(sr):
    """Four notes of seven saws each, every harmonic under 0.499 of the rate, swelling 2 dB."""
    n, rng, out = SECONDS * sr, np.random.default_rng(7), []
    t = np.arange(n) / sr
    for _ in range(2):
        s = np.zeros(n // 2 + 1, complex)
        for note in (110.0, 164.81, 246.94, 277.18):
            for cents in np.linspace(-12, 12, 7):
                k = np.round(note * 2 ** (cents / 1200) * SECONDS) * np.arange(1, 400)
                k = k[k < 0.499 * n].astype(int)
                np.add.at(s, k, np.exp(-1j * (np.arange(1, len(k) + 1) * rng.uniform(0, 2 * np.pi))) / np.arange(1, len(k) + 1))
        out.append(np.fft.irfft(s, n) * 10 ** ((np.sin(2 * np.pi * 0.25 * t) - 1) / 20))
    return np.array(out)


def cymbals(sr):
    """Eighths on the ride at 120, a sizzle crash every bar, ringing down over one another."""
    was = 44_100
    n, x = SECONDS * was, np.zeros((SECONDS + 30) * was)

    def hit(path, at, level):
        y = sf.read(path, always_2d=True)[0][:, 0]
        x[at:at + len(y)] += level * y / np.abs(y).max()
    for i in range(SECONDS * 4):
        hit(RIDE % (3 + 2 * (i % 2 == 0), 1 + i % 3), i * was // 4, 0.35 if i % 2 else 0.5)
        if i % 8 == 0:
            hit(CRASH % (1 + i // 8 % 4), i * was // 4, 1.0)
    x = x[:n]
    if sr != was:
        k = np.gcd(sr, was)
        up, down = sr // k, was // k
        x = resample_poly(x, up, down, window=firwin(2 * 64 * up + 1, 0.97 / up, window=("kaiser", 10.0)))
    return np.array([x, 0.8 * x])


def frames(x, n, hop):
    """Power spectra of Hann frames, a sine of 1 at 0 dB."""
    w = np.hanning(n + 1)[:n]
    f = np.lib.stride_tricks.sliding_window_view(x, n)[::hop]
    return np.abs(np.fft.rfft(f * w, axis=1)) ** 2 / (w.sum() / 2) ** 2


def bands(p, sr, edges):
    """Level in dB of each band, a frame a row."""
    f = np.arange(p.shape[1]) * sr / (2 * (p.shape[1] - 1))
    return np.stack([10 * np.log10(p[:, (f >= a) & (f < b)].sum(axis=1) + 1e-30) for a, b in edges], axis=1)


def critical():
    """ERB-wide bands from 100 Hz to 17.8 kHz (Glasberg and Moore)."""
    e = [100.0]
    while e[-1] < 17_800:
        e.append(min(17_800.0, e[-1] + max(100.0, 24.7 * (4.37 * e[-1] / 1000 + 1))))
    return list(zip(e, e[1:]))


def quiet(edges):
    """The threshold of hearing (Terhardt), its lowest in each band, dB SPL less 100: full scale at 100."""
    def at(f):
        k = f / 1000
        return 3.64 * k ** -0.8 - 6.5 * np.exp(-0.6 * (k - 3.3) ** 2) + 1e-3 * k ** 4
    return np.array([at(np.linspace(a, b, 40)).min() for a, b in edges]) - 100.0


def masking(s):
    """What the ear has beside a band at that moment: the loudest of the bands round it, 25 dB less a band
    down and 15 a band up, and of the frames within 10 ms."""
    m = s.copy()
    for k in range(1, 5):
        m[:, k:] = np.maximum(m[:, k:], s[:, :-k] - 15 * k)
        m[:, :-k] = np.maximum(m[:, :-k], s[:, k:] - 25 * k)
    return maximum_filter1d(m, 9, axis=0)


def measured(x, sr, f):
    ys = [tonsor(v, f, 1.0, 0.0, "hard") for v in x]
    lp, rd = BANDED["D"]
    taps, came = g.low(*lp), []

    def new(always):
        return g.banded(ys, 1.0, taps, g.two_steps(*rd), WATCH, stay=sr // 4, always=always, count=None if always else came)
    today, d, on = g.guarded(ys, 1.0), new(False), new(True)
    return (came[0], *compared(ys, today, d, on, sr, taps))


def compared(ys, today, d, on, sr, taps):
    """The bar's figures: `ys` before the guard, behind today's, behind the new one, and with its filter left on."""
    edges = [(a, b) for _, a, b in THIRDS]
    w = [np.convolve(y, taps, "same") for y in ys]
    n20, n10 = int(sr * 0.02) // 2 * 2, int(sr * 0.0107) // 2 * 2
    step, swing, tremble, click = np.zeros(4), np.zeros(4), {"today": 0.0, "new": 0.0, "always on": 0.0}, np.full(4, -np.inf)
    for ch in range(2):
        def mean(v):
            return bands(frames(v, 4096, 2048).mean(axis=0)[None], sr, edges)[0]
        step = np.maximum(step, np.abs(mean(w[ch]) - mean(ys[ch])))
        diff = bands(frames(d[ch], n20, n20 // 2), sr, edges) - bands(frames(on[ch], n20, n20 // 2), sr, edges)
        swing = np.maximum(swing, diff.max(axis=0) - diff.min(axis=0))
        top = [(10_000, 20_000)]
        ref = bands(frames(ys[ch], n20, n20 // 2), sr, top)
        for name, v in (("today", today), ("new", d), ("always on", on)):
            r = np.diff((bands(frames(v[ch], n20, n20 // 2), sr, top) - ref)[:, 0])
            tremble[name] = max(tremble[name], float(np.sqrt(np.mean(r ** 2))))
        crit = critical()
        s = bands(frames(on[ch], n10, n10 // 4), sr, crit)
        # the filter's, then what the guard itself does to the sound, today and now
        for k, (v, under) in enumerate(((d[ch] - on[ch], s), (d[ch] - on[ch], masking(s)),
                                        (today[ch] - ys[ch], masking(s)), (d[ch] - ys[ch], masking(s)))):
            e = bands(frames(v, n10, n10 // 4), sr, crit)
            click[k] = max(click[k], np.where(e > quiet(crit), e - under, -np.inf).max())
    return step, swing, tremble, click


def main(out):
    rows = []
    for sr in (44_100, 48_000):
        for name, make in (("pad", pad), ("cymbals", cymbals)):
            x = faded(make(sr), sr)
            x /= np.abs(x).max()
            for f in (1, 4):
                for over in (0.3, 1.5, 4.0):
                    came, step, swing, tr, click = measured(x * 10 ** (over / 20), sr, f)
                    ok = (step <= LIMITS).all() and (swing <= LIMITS).all() and click[0] <= -40 and \
                        tr["new"] <= tr["today"] + 0.02
                    rows.append([name, sr, f, over, came] + [round(float(v), 3) for v in (*step, *swing)] +
                                [round(float(v), 1) for v in click] + [round(v, 4) for v in tr.values()] + [ok])
                    print(*rows[-1], flush=True)
    with open(out, "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([["material", "rate", "factor", "over", "comings"] + [f"{w} {b}" for w in ("step", "swing")
                                  for b, *_ in THIRDS] + ["click", "click, by masking", "today's guard, the same", "the new guard, the same", "tremble today", "tremble new", "tremble always on", "passes"]] + rows)


if __name__ == "__main__":
    main(sys.argv[1])
