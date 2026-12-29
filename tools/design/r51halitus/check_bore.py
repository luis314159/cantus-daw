"""Round 51, Halitus: do the drawn holes stand where the acoustics put them? For every note of
the first register the way down the drawn bore from the mouthpiece's tip to its first open hole
is set against c / 2f, the length a cone sounds; a straight line of slope 1 with a small
residue says that the picture's holes are the instrument's."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402

import fingering as fg  # noqa: E402
import sax_build  # noqa: E402

C = 34700.0


def bore(b):
    """The bore's centre line from the mouthpiece's tip to the rim, and its length along it."""
    N = b.pts["neck"][::-1]
    P = np.vstack([b.pts["mouth"][None], N, b.pts["path"][1:]])
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    return P, s


def place(b, P, s, hole):
    if hole == "bell":
        return s[-1]
    return s[int(np.argmin(np.linalg.norm(P - b.pts["cup_" + hole], axis=1)))]


if __name__ == "__main__":
    fg.selftest()
    for inst in ("alto", "tenor"):
        b = sax_build.build(inst)
        P, s = bore(b)
        rows = []
        for w in range(58, 74):
            f = 440 * 2 ** ((w - fg.WRITTEN_UP[inst] - 69) / 12)
            hole = fg.first_open(fg.cups(*fg.touches(w), w))[0]
            rows.append((w, hole, place(b, P, s, hole), C / 2 / f))
        x, y = np.array([r[2] for r in rows]), np.array([r[3] for r in rows])
        k, m = np.polyfit(x, y, 1)
        res = y - (k * x + m)
        print(inst, "bore", round(s[-1], 1), "cm; c/2f =", round(k, 3), "x +", round(m, 1), "cm; residue rms", round(float(np.std(res)), 2),
              "cm, worst", round(float(np.abs(res).max()), 2))
        for r, e in zip(rows, res):
            print("  ", r[0], r[1], round(r[2], 1), round(r[3], 1), round(e, 2))
