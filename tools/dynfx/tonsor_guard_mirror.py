"""`crates/cantus-dsp/src/tonsor_guard.rs` step by step, a frame at a time in f32, against the
study's own guard (`tonsor_guards.banded`), and what its Rust tests will read on their own signals
(docs/round51/tonsor-guard.md). Written while the Rust could not be built.

    python -I -X utf8 tools/dynfx/tonsor_guard_mirror.py
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tonsor_guards as g  # noqa: E402
from tonsor_copy import db, kaiser, tonsor, true_peak  # noqa: E402

F = np.float32
LOW_HALF, LOW_CUTOFF, LOW_BETA = 31, 0.465, 4.0
NEAR, NEAR_BETA, FAR, FAR_BETA, EDGE = 24, 5.5, 4, 6.0, 24
AIM, HOLD_W, GUARD_W = F(0.9885531), 41, 33
READ_DELAY = NEAR + FAR // 2
LEVEL_DELAY = LOW_HALF + READ_DELAY
LATENCY = LEVEL_DELAY + 36
SOFT = LATENCY - LOW_HALF
LOW_TAPS = -(-(2 * LOW_HALF + 1) // 8) * 8
TAKEN = READ_DELAY + EDGE


def halfway(n, beta):
    d = np.arange(n) - n / 2 + 0.5
    return (np.sinc(d) * kaiser(d / (n / 2), beta)).astype(F)


def low_taps():
    m = np.arange(2 * LOW_HALF + 1) - LOW_HALF
    h = np.zeros(LOW_TAPS)
    h[::-1][:len(m)] = np.sinc(2 * LOW_CUTOFF * m) * kaiser(m / LOW_HALF, LOW_BETA)
    return (h / h.sum()).astype(F)


LOW, NEAR_H, FAR_H = low_taps(), halfway(2 * NEAR, NEAR_BETA), halfway(2 * FAR, FAR_BETA)
EDGE_H, TURN = g.edge_taps(EDGE).astype(F), F(np.sqrt(0.5))


def vertex(a, b, c):
    s = F(-1) if b < 0 else F(1)
    a, b, c = a * s, b * s, c * s
    if b <= 0 or a > b or c > b:
        return abs(b)
    den = a - 2 * b + c
    if den >= 0:
        return b
    d = F(0.5) * (a - c) / den
    return min(b - F(0.25) * (a - c) * d, b * F(1.25))


class Peak:
    def __init__(self):
        self.before = self.last = F(0)

    def push(self, p):
        interval = max(vertex(self.before, p[0], p[1]), *(vertex(*p[i:i + 3]) for i in range(3)))
        self.before = p[3]
        level, self.last = max(interval, self.last), interval
        return level


class Reader:
    def __init__(self):
        self.sound, self.taken, self.near, self.twice = (
            np.zeros(n, F) for n in (LOW_TAPS, TAKEN, 2 * NEAR, 2 * FAR + 1))
        self.after, self.soft, self.came = F(0), Peak(), Peak()

    def push(self, x):
        y = self.sound = np.append(self.sound[1:], x)
        soft = F(LOW @ y)
        e = self.taken = np.append(self.taken[1:], y[LOW_TAPS - 1 - LOW_HALF] - soft)
        self.near = np.append(self.near[1:], soft)
        t = self.twice = np.concatenate([self.twice[2:], [F(NEAR_H @ self.near), self.near[NEAR]]]).astype(F)
        p = [t[FAR - 2], self.after, t[FAR - 1], F(FAR_H @ t[:2 * FAR]), t[FAR]]
        self.after = F(FAR_H @ t[1:])
        e0, e2, e4 = e[EDGE - 1], F(EDGE_H @ (e[:EDGE][::-1] + e[EDGE:2 * EDGE])), e[EDGE]
        q = [y[LOW_TAPS - 1 - LEVEL_DELAY], p[1] + TURN * (e0 + e2), p[2] + e2, p[3] + TURN * (e2 + e4),
             y[LOW_TAPS - LEVEL_DELAY]]
        return soft, self.soft.push(p), self.came.push(q)


def run(xs, c, stay):
    xs = [np.asarray(x, F) for x in xs]
    n, read = len(xs[0]), [Reader(), Reader()]
    audio, soft, out = np.zeros((2, LATENCY), F), np.zeros((2, SOFT), F), np.zeros((2, n), F)
    need, held = [F(1)] * HOLD_W, [F(1)] * GUARD_W
    apos = spos = left = on = 0
    aim = F(c) * AIM
    for i in range(n):
        s, lvl, came = zip(*(one.push(x[i]) for one, x in zip(read, xs)))
        lvl, came = max(lvl), max(came)
        if lvl > aim or came > aim:
            left = stay + HOLD_W
        on = ((on << 1) | (left > 0)) & ((1 << GUARD_W) - 1)
        left = max(0, left - 1)
        need = need[1:] + [aim / lvl if lvl > aim else F(1)]
        held = held[1:] + [min(need)]
        gain = F(1) if min(held) == 1 else F(sum(held, F(0)) / F(GUARD_W))
        d, w = audio[:, apos].copy(), soft[:, spos].copy()
        audio[:, apos], soft[:, spos] = [xs[0][i], xs[1][i]], s
        apos, spos = (apos + 1) % LATENCY, (spos + 1) % SOFT
        if on:
            out[:, i] = (d + F(bin(on).count("1") / GUARD_W) * (w - d)) * gain
        else:
            assert gain == 1, "a gain outside the crossfade"
            out[:, i] = d
    return out


WATCHED = g.edge_taps(EDGE)


def noise(n, seed, amp):
    """The Rust tests' generator."""
    s, o = max(1, seed * 2654435761 & 0xFFFFFFFF), np.zeros(n, F)
    for i in range(n):
        s ^= s << 13 & 0xFFFFFFFF
        s ^= s >> 17
        s ^= s << 5 & 0xFFFFFFFF
        o[i] = F(amp) * (F(s) / F(4294967295) * F(2) - F(1))
    return o


def drums(n):
    h, t = noise(n, 3, 1.0).astype(float), np.arange(n) % 6_000 / 48_000
    kind = np.arange(n) // 6_000 % 4
    hat = 0.25 * np.diff(h, prepend=0.0) * np.exp(-t / 0.02)
    kick = 0.9 * np.sin(2 * np.pi * (50 * t + 4.5 * (1 - np.exp(-t / 0.03)))) * np.exp(-t / 0.12)
    snare = (0.6 * h + 0.4 * np.sin(2 * np.pi * 180 * t)) * np.exp(-t / 0.06)
    return (np.select([kind % 2 == 0, kind == 1], [kick, snare], 0.0) + hat).astype(F)


def main():
    taps, reader = g.low(LOW_HALF, LOW_CUTOFF, LOW_BETA), g.two_steps(NEAR, NEAR_BETA, FAR, FAR_BETA)
    print("latency", LATENCY)
    n, c = 24_000, 10 ** (-1 / 20)
    top = lambda zs, read=g.judge: max(float(db(read(np.asarray(z, float)) / c)) for z in zs)  # noqa: E731
    for name, xs in (("noise", (noise(n, 1, 1.0), noise(n, 2, 1.0))), ("drums", (drums(n), drums(n)))):
        for drive in (4, 8, 18):
            for f in (1, 4):
                ys = [tonsor(x.astype(float) * 10 ** (drive / 20), f, c, 0.0, "hard") for x in xs]
                old, new, said = g.guarded(ys, c), g.banded(ys, c, taps, reader, WATCHED), ""
                if f == 1:
                    got = run([y[:9_000] for y in ys], c, 12_000)
                    said = "; the mirror differs by %.1e" % max(
                        np.abs(a[LATENCY:] - b[:9_000 - LATENCY]).max() for a, b in zip(got, new))
                print(f"{name} +{drive} dB, {f}x: {top(new):+.3f} dB over (the first guard {top(old):+.3f}, "
                      f"the crate's reference {top(new, true_peak):+.3f}){said}", flush=True)
    # A burst near the band's edge that no sample shows.
    t = np.arange(8_000) - 3_000.5
    x = 1.1 * np.exp(-(t / 20) ** 2) * np.cos(2 * np.pi * 0.47 * t)
    got = run([x[2_500:3_500]] * 2, 1.0, 12_000)[0].astype(float)
    print("the burst: samples %+.2f dB, wave %+.2f, held at %+.2f; by the samples alone %+.2f" % tuple(
        db(v) for v in (np.abs(x).max(), g.judge(x), g.judge(got), g.judge(g.banded([x], 1.0, taps, reader)[0]))))
    x = np.concatenate([np.clip(drums(3_000) * 3, -1, 1), noise(3_000, 5, 0.3)])
    a, b = run([x, x], 1.0, 500)[0], g.banded([x.astype(float)] * 2, 1.0, taps, reader, WATCHED, stay=500)[0]
    print("away again: the mirror differs by %.1e;" % np.abs(a[LATENCY:] - b[:-LATENCY]).max(),
          "back to the bit:", np.array_equal(a[3_000 + LATENCY + 700:], x[3_700:-LATENCY]))


if __name__ == "__main__":
    main()
