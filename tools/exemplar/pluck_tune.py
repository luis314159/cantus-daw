"""**Every key of a plucked preset, every zone, every partial: in tune?** (round 44.)

Reads what `cargo run --release -p cantus-ui --example pluck_tune -- <dir>` wrote — the preset
rendered through the engine at every key of its range, with every zone and with each zone alone
— and measures, for each stroke, partials 1 to 8 against the harmonics of the key's equal-tempered
pitch (A4 = 440 Hz), in cents.

How a partial is measured, and why in two steps: a phase-drift estimate (two windows, the phase a
single frequency gains from one to the next: `cantus_dsp::exemplar::builtin::pitch_of`'s method)
is good to hundredths of a cent, but only if it already looks within a couple of hertz of the
partial — a few cents at 3 kHz is several hertz, the phase wraps, and it would report a number
with confidence that is wrong. So each partial is first found on a fine FFT (zero-padded, a
parabola through the peak), and the phase estimate is taken there.

    python -I pluck_tune.py <dir>           (prints the table; flags anything off by > 3 cents)
"""
import csv
import math
import os
import sys

import numpy as np
import soundfile as sf

PARTIALS = 8
TOP = 12_000.0
FLOOR_DB = -40.0      # a partial this far under the fundamental is not judged
FLAG = 3.0            # cents


def midi_hz(k):
    return 440.0 * 2 ** ((k - 69) / 12.0)


def coarse(seg, rate, about, width_ct=60.0):
    """The strongest peak within `width_ct` of `about`: (Hz, dB) on a zero-padded FFT."""
    n = len(seg)
    w = np.hanning(n)
    N = 1 << 19
    Y = np.abs(np.fft.rfft(seg * w, N))
    f = np.fft.rfftfreq(N, 1.0 / rate)
    lo, hi = about * 2 ** (-width_ct / 1200), about * 2 ** (width_ct / 1200)
    band = np.where((f >= lo) & (f <= hi))[0]
    if len(band) < 3:
        return None
    i = band[np.argmax(Y[band])]
    if i <= 0 or i >= len(Y) - 1:
        return f[i], 20 * math.log10(Y[i] + 1e-30)
    a, b, c = Y[i - 1], Y[i], Y[i + 1]
    den = a - 2 * b + c
    p = 0.5 * (a - c) / den if den != 0 else 0.0
    return f[i] + p * (f[1] - f[0]), 20 * math.log10(b + 1e-30)


def refine(seg, rate, about):
    """Phase drift at `about` between two adjacent windows (Hann), each >= 4 periods."""
    usable = len(seg)
    l = min(usable // 2, int(0.25 * rate))
    if l < max(16, int(4 * rate / about)):
        return None
    t = np.arange(l)
    w = 0.5 - 0.5 * np.cos(2 * np.pi * t / l)

    def one(start):
        k = np.arange(start, start + l)
        ph = -2 * np.pi * about * k / rate
        return np.sum(seg[start:start + l] * w * np.exp(1j * ph))

    a, b = one(0), one(l)
    if abs(a) < 1e-9 or abs(b) < 1e-9:
        return None
    d = np.angle(b) - np.angle(a)
    d = (d + np.pi) % (2 * np.pi) - np.pi
    return about + d / (2 * np.pi * l / rate)


def stroke(x, rate, at, held):
    """The stroke's sounding stretch: from 20 ms after its onset to its note-off."""
    s = int((at + 0.02) * rate)
    e = int((at + held) * rate)
    return x[s:e]


def measure(seg, rate, key):
    """Per partial: (h, cents against h x the key's pitch, dB under the fundamental)."""
    f0 = midi_hz(key)
    out = []
    ref = None
    for h in range(1, PARTIALS + 1):
        about = h * f0
        if about > TOP:
            break
        c = coarse(seg[: int(0.5 * rate)], rate, about)
        if not c:
            continue
        fc, db = c
        if ref is None:
            ref = db
        rel = db - ref
        if rel < FLOOR_DB:
            continue
        fr = refine(seg, rate, fc)
        f = fr if fr and abs(1200 * math.log2(fr / fc)) < 5 else fc
        out.append((h, 1200 * math.log2(f / about), rel))
    return out


def main(d):
    keys = [(int(r[0]), float(r[1])) for r in csv.reader(open(os.path.join(d, 'keys.csv')))]
    zones = {r['variant']: r for r in csv.DictReader(open(os.path.join(d, 'zones.csv')))}
    files = sorted(f for f in os.listdir(d) if f.endswith('.wav'))
    held = 1.5
    result = {}
    for f in files:
        variant = f.rsplit('-', 1)[1][:-4]
        x, rate = sf.read(os.path.join(d, f), dtype='float64')
        peak = np.max(np.abs(x)) + 1e-12
        for key, at in keys:
            seg = stroke(x, rate, at, held)
            if len(seg) == 0 or np.max(np.abs(seg)) < peak * 1e-3:
                continue          # this zone does not play this key
            result[(variant, key)] = measure(seg, rate, key)
    variants = ['all'] + sorted(v for v in zones)
    print('cents against the equal-tempered harmonic, partials 1-%d (judged within %d dB of the '
          'fundamental); * over %.0f cents' % (PARTIALS, -FLOOR_DB, FLAG))
    print('%-5s %-6s %s' % ('key', 'zone', '  '.join('h%d' % h for h in range(1, PARTIALS + 1))))
    worst = []
    for key, _ in keys:
        for v in variants:
            m = result.get((v, key))
            if not m:
                continue
            cells = {h: c for h, c, _ in m}
            line = '  '.join(
                ('%+5.1f%s' % (cells[h], '*' if abs(cells[h]) > FLAG else ' ')) if h in cells
                else '   -- ' for h in range(1, PARTIALS + 1))
            name = 'C D EF G A B'
            print('%-5d %-6s %s' % (key, v, line))
            worst.extend((abs(c), key, v, h, c) for h, c, _ in m)
    print()
    worst.sort(reverse=True)
    print('the ten worst:')
    for a, key, v, h, c in worst[:10]:
        print('   key %d (%s) %s partial %d: %+.2f cents' % (
            key, ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'][key % 12] +
            str(key // 12 - 1), v, h, c))
    # Where two zones sound together, the same partial from each: apart by how much?
    print()
    print('crossfades: the same partial from two zones at one key (cents apart)')
    for key, _ in keys:
        zs = [v for v in variants if v != 'all' and (v, key) in result]
        if len(zs) < 2:
            continue
        a = {h: c for h, c, _ in result[(zs[0], key)]}
        b = {h: c for h, c, _ in result[(zs[1], key)]}
        common = sorted(set(a) & set(b))
        print('   key %d %s/%s: %s' % (key, zs[0], zs[1], '  '.join(
            'h%d %+.1f' % (h, a[h] - b[h]) for h in common)))


if __name__ == '__main__':
    main(sys.argv[1])
