"""**Is each track of a song at A = 440?** (round 44: the owner hears the nylon guitar of *Paper
Lanterns* out of tune at A4, and the guitar alone measures in tune — so what it sounds against is
measured too.)

For each stem (`render_demos -- <dir> --whole <id>` writes them): its spectrum in 0.5 s frames,
every strong peak (within 30 dB of the frame's strongest, 60 Hz - 4 kHz) placed by a parabola,
and its distance from the nearest equal-tempered pitch in cents. A track in tune gathers at 0; a
track tuned off gathers at its offset; a track with wow or chorus spreads.

    python -I stem_tuning.py <stems dir>
"""
import math
import os
import sys

import numpy as np
import soundfile as sf


def peaks_cents(x, rate):
    n = int(0.5 * rate)
    hop = n // 2
    w = np.hanning(n)
    N = 1 << 17
    f = np.fft.rfftfreq(N, 1.0 / rate)
    band = (f > 60) & (f < 4000)
    out = []
    weights = []
    for s in range(0, len(x) - n, hop):
        seg = x[s:s + n]
        if np.max(np.abs(seg)) < 1e-3:
            continue
        Y = np.abs(np.fft.rfft(seg * w, N))
        Yb = np.where(band, Y, 0.0)
        top = Yb.max()
        if top <= 0:
            continue
        thr = top * 10 ** (-30 / 20)
        idx = np.where((Yb[1:-1] > thr) & (Yb[1:-1] > Yb[:-2]) & (Yb[1:-1] >= Yb[2:]))[0] + 1
        for i in idx:
            a, b, c = Y[i - 1], Y[i], Y[i + 1]
            den = a - 2 * b + c
            p = 0.5 * (a - c) / den if den != 0 else 0.0
            fr = f[i] + p * (f[1] - f[0])
            if fr <= 0:
                continue
            m = 69 + 12 * math.log2(fr / 440.0)
            out.append(100 * (m - round(m)))
            weights.append(b)
    return np.array(out), np.array(weights)


def main(d):
    print('%-14s %8s %8s %8s %8s   (cents from the nearest equal-tempered pitch, A = 440)'
          % ('stem', 'median', 'mean', 'spread', 'peaks'))
    for f in sorted(os.listdir(d)):
        if not f.endswith('.wav'):
            continue
        x, rate = sf.read(os.path.join(d, f), dtype='float64', always_2d=True)
        x = x.mean(1)
        c, w = peaks_cents(x, rate)
        if len(c) == 0:
            print('%-14s  (silent)' % f)
            continue
        # weighted by level, so the partials that carry the pitch count most
        order = np.argsort(c)
        cw = np.cumsum(w[order]) / w.sum()
        med = c[order][np.searchsorted(cw, 0.5)]
        mean = float(np.average(c, weights=w))
        spread = float(np.sqrt(np.average((c - mean) ** 2, weights=w)))
        print('%-14s %+8.1f %+8.1f %8.1f %8d' % (f[:-4], med, mean, spread, len(c)))


if __name__ == '__main__':
    main(sys.argv[1])
