"""Tonsor's oversampled path in Python (docs/round51/tonsor-ceiling.md), read from
`crates/cantus-dsp/src/tonsor.rs`, `dynfx_os.rs` and `terminus_os.rs`: the same filters (their
taps rounded to f32), the same curves, the sums in f64. Gains are at their targets (no glides).
Everything is time-aligned: an output sample `n` belongs to input sample `n`; `LATENCY` is what
the unit adds."""
import numpy as np
from scipy.signal import upfirdn

HALF, DOWN_HALF = 16, 24
UP_BETA, DOWN_BETA, DOWN_CUTOFF = 6.0, 8.0, 0.447
LATENCY = HALF + DOWN_HALF
GUARD_HALF, GUARD_REACH, GUARD_AIM, TP_DELAY = 16, 4, 0.9885531, 17


def kaiser(r, beta):
    return np.i0(beta * np.sqrt(np.maximum(0.0, 1.0 - r * r))) / np.i0(beta)


def up_taps(f, half=HALF, beta=UP_BETA):
    """The interpolator: 1 at its centre, exactly 0 at every other multiple of the factor."""
    c = half * f
    off = np.arange(-c, c + 1)
    h = np.sinc(off / f) * kaiser(off / c, beta)
    h[off % f == 0] = 0.0
    h[c] = 1.0
    return h.astype(np.float32).astype(float)


def down_taps(f, half=DOWN_HALF, cutoff=DOWN_CUTOFF, beta=DOWN_BETA):
    """The residual's low-pass, unity at DC."""
    c = half * f
    m = np.arange(-c, c + 1)
    h = np.sinc(2.0 * cutoff / f * m) * kaiser(m / c, beta)
    return (h / h.sum()).astype(np.float32).astype(float)


def interp(x, f, half=HALF, beta=UP_BETA):
    return upfirdn(up_taps(f, half, beta), x, up=f)[half * f:half * f + len(x) * f]


def decim(r, f, taps):
    half = (len(taps) - 1) // 2 // f
    return upfirdn(taps, r, up=1, down=f)[half:half + len(r) // f]


def shape(u, k, c, curve):
    m = np.abs(u)
    w = c - k
    if w <= c * 1e-6:
        y = np.full_like(m, c)
    else:
        v = np.maximum(m - k, 0.0) / w
        if curve == "hard":
            y = np.where(v >= 2.0, c, k + w * (v - 0.25 * v * v))
        elif curve == "soft":
            y = k + w * np.tanh(v)
        else:
            y = k + w * v / np.sqrt(1.0 + v * v)
    return np.where(m <= k, u, np.copysign(np.minimum(y, c), u))


def residual(x, f, k, c, curve):
    u = interp(x, f)
    return shape(u, k, c, curve) - u


def tonsor(x, f, c=1.0, knee_db=0.0, curve="soft", taps=None):
    """One channel, already driven, True peak off."""
    k = c * 10 ** (-knee_db / 20)
    if f == 1:
        return shape(x, k, c, curve)
    return x + decim(residual(x, f, k, c, curve), f, down_taps(f) if taps is None else taps)


def vertex(p):
    """The parabola's top at every point of `p` that is a local maximum of its size."""
    a, b, c = p[:-2], p[1:-1], p[2:]
    s = np.where(b < 0, -1.0, 1.0)
    a, b, c = a * s, b * s, c * s
    den = a - 2 * b + c
    top = (b > 0) & (a <= b) & (c <= b) & (den < 0)
    d = np.where(top, 0.5 * (a - c) / np.where(top, den, 1.0), 0.0)
    v = np.where(top, np.minimum(b - 0.25 * (a - c) * d, b * 1.25), np.abs(b))
    return np.concatenate([[abs(p[0])], v, [abs(p[-1])]])


def levels(x, half=HALF):
    """`TruePeak`: per sample, the larger peak of the two intervals that touch it."""
    v = vertex(np.append(interp(np.append(x, 0.0), 4, half), 0.0))[:4 * len(x) + 1]
    iv = np.maximum.reduce([v[i:4 * len(x) + 1 - 4 + i:4] for i in range(5)])
    return np.maximum(iv, np.concatenate([[0.0], iv[:-1]]))


def guard(ys, c):
    """The true-peak guard over the channels `ys`; adds TP_DELAY + 2·16 + 4 = 53 samples."""
    from scipy.ndimage import minimum_filter1d
    e = 2 * GUARD_HALF + GUARD_REACH + 1
    n, ys = len(ys[0]), [np.pad(y, e) for y in ys]  # the gain moves before the first sample
    lvl = np.maximum.reduce([levels(y) for y in ys])
    aim = c * GUARD_AIM
    need = np.where(lvl > aim, aim / np.maximum(lvl, 1e-12), 1.0)
    w = 2 * (GUARD_HALF + GUARD_REACH) + 1
    held = minimum_filter1d(need, w, mode="constant", cval=1.0)
    w = 2 * GUARD_HALF + 1
    g = np.convolve(np.pad(held, GUARD_HALF, constant_values=1.0), np.ones(w) / w, "valid")
    return [(y * g)[e:e + n] for y in ys]


def true_peak(x, f=8, half=64, share=8):
    """The waveform between the samples: 8 points a sample through a filter 129 samples long
    (β 12, as `reference_true_peak`), refined by parabolas. Read only in the blocks that a short
    2x reading puts highest, one in `share` (tonsor_faithful.py checks it finds the same peak)."""
    if share <= 1 or len(x) < 65_536:
        return vertex(interp(x, f, half, 12.0)).max()
    x = np.pad(x, (0, -len(x) % 256))
    rough = np.abs(interp(x, 2, 16)).reshape(-1, 512).max(axis=1)
    mask = np.zeros(len(rough) + 2, bool)
    mask[1 + np.argsort(rough)[-(len(rough) // share):]] = True
    edges = np.flatnonzero(np.diff(mask.astype(int)))
    top = 0.0
    for a, b in edges.reshape(-1, 2) * 256:
        at = max(0, a - 2 * half)
        p = vertex(interp(x[at:b + 2 * half], f, half, 12.0))
        top = max(top, p[(a - at) * f:(b - at) * f].max())
    return top


def db(v):
    return 20 * np.log10(np.maximum(v, 1e-12))
