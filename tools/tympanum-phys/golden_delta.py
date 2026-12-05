"""How far a golden moved: two folders of `CANTUS_GOLDEN_DUMP` renders, file by file.

A golden hash says *that* a render changed, never by how much, and `CLAUDE.md` asks every
re-bless to state the size of the change. Dump the renders before and after the change
(`CANTUS_GOLDEN_DUMP=<folder>` on the golden tests, once on each side of the commit) and run

    python -I golden_delta.py <before-folder> <after-folder>

For each `*.f32` (raw little-endian float32, as the tests write them) present on both sides it
prints the samples, the max |delta|, the RMS of the delta in dBFS, and each side's RMS with the
change in dB; a file on one side only is named. Identical files print `same bits`.
"""
import os
import sys

import numpy as np


def read(p):
    return np.fromfile(p, dtype='<f4').astype(np.float64)


def db(x):
    return 20 * np.log10(max(x, 1e-30))


def main(argv):
    if len(argv) != 2:
        print(__doc__)
        return 2
    a_dir, b_dir = argv
    names = sorted(set(os.listdir(a_dir)) | set(os.listdir(b_dir)))
    for n in names:
        if not n.endswith('.f32'):
            continue
        pa, pb = os.path.join(a_dir, n), os.path.join(b_dir, n)
        if not (os.path.exists(pa) and os.path.exists(pb)):
            print(f'{n}: only {"before" if os.path.exists(pa) else "after"}')
            continue
        a, b = read(pa), read(pb)
        if len(a) != len(b):
            print(f'{n}: lengths differ ({len(a)} against {len(b)})')
            m = min(len(a), len(b))
            a, b = a[:m], b[:m]
        if np.array_equal(a, b):
            print(f'{n}: same bits ({len(a)} samples)')
            continue
        d = b - a
        ra, rb = np.sqrt(np.mean(a * a)), np.sqrt(np.mean(b * b))
        print(f'{n}: {len(a)} samples, max |d| {np.max(np.abs(d)):.3g}, '
              f'RMS d {db(np.sqrt(np.mean(d * d))):.1f} dBFS, '
              f'RMS {ra:.4g} -> {rb:.4g} ({db(rb) - db(ra):+.2f} dB)')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
