"""Round 51, Halitus: the places on the picture that the app needs to know, in points of the
442 x 526 picture: the bore's centre line with its half width and the way along it, each
hole and each touch, the reed's tip, the bell's mouth. Writes places.json, the table the code
would carry (about 5 KB for each instrument)."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402

import check_bore  # noqa: E402
import fingering as fg  # noqa: E402
import sax_build  # noqa: E402

CAMS = dict(alto=(8.4, 25.3, 69.0), tenor=(12.1, 33.6, 89.2))
W, H = 442, 526


def project(P, cam):
    P = np.atleast_2d(np.asarray(P, float))
    cx, cy, h = cam
    f = H / h * 420.0 / (420.0 - P[:, 2])
    return np.stack([W / 2 + (P[:, 0] - cx) * f, H / 2 - (P[:, 1] - cy) * f], 1), f


if __name__ == "__main__":
    out = {}
    for inst in ("alto", "tenor"):
        b = sax_build.build(inst)
        P, s = check_bore.bore(b)
        N = len(b.pts["neck"])
        R = np.concatenate([[.35 * b.S], b.pts["neck_r"][::-1], b.pts["radius"][1:]])
        t = np.concatenate([np.linspace(0, s[-1], 97)])
        Q = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
        r = np.interp(t, s, R)
        xy, f = project(Q, CAMS[inst])
        # c / 2f against the way along the bore: where the cone's own apex lies
        ws = list(range(58, 74))
        x = [check_bore.place(b, P, s, fg.first_open(fg.cups(*fg.touches(w), w))[0]) for w in ws]
        y = [34700 / 2 / (440 * 2 ** ((w - fg.WRITTEN_UP[inst] - 69) / 12)) for w in ws]
        k, m = np.polyfit(x, y, 1)
        e = dict(bore=[[round(float(v), 2) for v in (p[0], p[1], q * g, u)] for p, q, g, u in zip(xy, r, f, t)], apex=round(float(m / k), 2))
        e["holes"] = {}
        for h, _ in fg.LADDER[:-1]:
            if "cup_" + h in b.pts:
                xy, _ = project(b.pts["cup_" + h], CAMS[inst])
                e["holes"][h] = [round(float(v), 1) for v in xy[0]] + [round(float(check_bore.place(b, P, s, h)), 1)]
        for q in ("rim", "mouth", "reed", "cork0"):
            xy, _ = project(b.pts[q], CAMS[inst])
            e[q] = [round(float(v), 1) for v in xy[0]]
        rx, f = project(b.pts["rim"], CAMS[inst])
        n = np.asarray(b.pts["rim_n"], float)
        a = np.linspace(0, 2 * np.pi, 41)[:-1]
        u = np.cross(n, (0, 0, 1))
        u /= np.linalg.norm(u)
        v = np.cross(n, u)
        ring = b.pts["rim"] + b.pts["radius"][-1] * .86 * (np.cos(a)[:, None] * u + np.sin(a)[:, None] * v)
        e["lip"] = [[round(float(c), 1) for c in p] for p in project(ring, CAMS[inst])[0]]
        out[inst] = e
        print(inst, len(e["bore"]), "bore points; apex", e["apex"], "cm before the tip; holes", len(e["holes"]))
    json.dump(out, open(os.path.join(HERE, "places.json"), "w"), indent=None)
