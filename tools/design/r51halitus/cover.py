"""Round 51, Halitus: how much of each pixel is keywork, 0 ... 1, at rest and with every key
moved: the soft edge the breath passes behind. Two passes of the eye alone, no light.

cover.py <folder of the layers> <alto|tenor> <rest|active>      (one a process: the eye numbers
the shapes of every scene it has met)"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402

import render_sax as rs  # noqa: E402
import mitsuba as mi  # noqa: E402

FIXED = {"body", "stand", "cork", "mouthpiece"}

if __name__ == "__main__":
    out = sys.argv[1]
    for inst in sys.argv[2:3]:
        for state in sys.argv[3:4]:
            z = np.load(os.path.join(out, f"{inst}-{state}.npz"))
            down = () if state == "rest" else rs.ACTIVE
            b, d, keys = rs.scene_of(inst, down, 884, 1052, rs.CAMS[inst], 1)
            assert [f"{a}|{m}" for a, m in keys] == [str(k) for k in z["keys"]], "another model than the picture's"
            kw = np.array([a not in FIXED for a, _ in keys] + [False])
            e = {k: v for k, v in d.items() if k != "env"}
            e["integrator"] = {"type": "aov", "aovs": "si:shape_index,dd:depth"}
            e["sensor"] = dict(d["sensor"], film=dict(d["sensor"]["film"], rfilter={"type": "box"}))
            sc = mi.load_dict(e)
            c = np.zeros((1052, 884))
            n = 36
            for i in range(n):
                im = np.array(mi.render(sc, spp=1, seed=300 + i))
                c += kw[np.where(im[..., -1] > 0, np.round(im[..., -2]).astype(int) - 1, len(keys))]
            np.save(os.path.join(out, f"cov-{inst}-{state}.npy"), (c / n).astype(np.float32))
            print(inst, state, round(float((c / n).mean()), 4), flush=True)
