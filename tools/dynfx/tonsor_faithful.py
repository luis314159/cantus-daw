"""The copy against the numbers the crate's own tests assert, and those ADR 0056 records from
them. Run: python -I -X utf8 tools/dynfx/tonsor_faithful.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tonsor_copy import *  # noqa: E402,F403

SR, bad = 48_000, 0


def say(what, got, want, ok):
    global bad
    bad += not ok
    print(f"{'ok  ' if ok else 'FAIL'} {what}: {got}  (crate: {want})")


def sine(hz, n, sr=SR, ph=0.0):
    return np.sin(2 * np.pi * hz * np.arange(n) / sr + ph)


def tones(n, peak):
    return peak * (0.5 * sine(110, n) + 0.3 * sine(1234, n, ph=0.3) + 0.2 * sine(5111, n, ph=1.1))


for f in (2, 4, 8, 16):
    x = 0.5 * sine(1000, 2000)
    at = np.arange(2000 * f) / f
    e = np.abs(interp(x, f) - 0.5 * np.sin(2 * np.pi * 1000 * at / SR))[200 * f:1900 * f].max()
    say(f"{f}x interpolator's error", f"{e:.2e}", "< 1.6e-4", e < 1.6e-4)
    r = lambda hz: np.sin(2 * np.pi * hz * np.arange(4000 * f) / SR / f)  # noqa: E731
    d = decim(r(5000), f, down_taps(f))[2000:3900]
    s = np.abs(decim(r(30000), f, down_taps(f))[2000:3900]).max()
    say(f"{f}x decimator, 5 kHz and 30 kHz", f"{np.abs(d).max():.5f}, {s:.1e}", "1 ± 0.006, < 3.2e-4",
        abs(np.abs(d).max() - 1) < 0.006 and s < 3.2e-4)
    e = np.abs(d - sine(5000, 4000)[2000:3900]).max()
    say(f"{f}x decimator's alignment", f"{e:.1e}", "< 0.01", e < 0.01)

x = tones(12_000, 0.8)
same = all(np.array_equal(tonsor(x, f, 1.0, 0.0, c), x) for f in (2, 4, 8, 16) for c in ("hard", "soft", "analog"))
say("no overs: the input, to the bit", same, "true", same)

c = 10 ** (-1 / 20)
x = sine(1000, 24_000) * 10 ** (12 / 20)
over = {f: float(db(np.abs(tonsor(x, f, c, 0, "hard")[4800:-100]).max() / c)) for f in (2, 4, 8, 16)}
say("1 kHz +12 dB, over the ceiling", {f: round(v, 3) for f, v in over.items()}, "< 0.1; ADR 0056: within 0.034",
    max(over.values()) < 0.1 and round(max(over.values()), 3) <= 0.034)

n = 24_000
isp = 0.98 * np.sqrt(2) * np.sin(np.pi / 2 * np.arange(n) + np.pi / 4)
x = 0.5 * isp + tones(n, 1.6)
v = float(db(true_peak(tonsor(x, 1, c, 0, "hard")) / c))
say("plain clip's true peak over", f"{v:.2f}", "> 0.5; ADR 0056: +1.88", abs(v - 1.88) < 0.01)
g = [round(float(db(true_peak(guard([tonsor(x, f, c, 0, 'hard')] * 2, c)[0]) / c)), 3) for f in (1, 4, 16)]
say("the guard's, at 1, 4, 16x", g, "<= 0.05; ADR 0056 recorded -0.045 … -0.072", max(g) <= 0.05)

r = np.random.default_rng(3).normal(size=100_000) / 4
near = [abs(float(db(true_peak(y) / true_peak(y, share=1)))) for y in
        [tonsor(r * 10 ** (d / 20), f, 1.0, 0, "hard") for d in (4, 8, 18) for f in (1, 2, 8)]]
say("true peak read in part and whole", f"{max(near):.4f} dB apart", "ours: <= 0.01", max(near) <= 0.01)

x = sine(7000, 48_000) * 10 ** (12 / 20)


def alias(f):
    t = tonsor(x, f, c, 0, "hard")[8000:-100]
    t = t[:len(t) // 48 * 48]
    m = np.arange(len(t))
    a = lambda hz: np.abs(np.dot(t, np.exp(-2j * np.pi * hz * m / SR)))  # noqa: E731
    return float(db(max(a(13_000), a(1_000)) / a(7000)))


a1, a16 = alias(1), alias(16)
say("7 kHz folds at 1x, 16x", f"{a1:.1f}, {a16:.1f} dB", "> -45, 30 dB lower", a1 > -45 and a16 < a1 - 30)
print("failures:", bad)
