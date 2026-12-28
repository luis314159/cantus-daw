"""The model of `terminus_copy.py` against the released plug-in (docs/round51/terminus-ceiling.md).

    python -I -X utf8 tools/dynfx/terminus_faithful.py FOLDER_OF_CLAPS
"""
import glob
import os
import sys

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
import numpy as np  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terminus_copy as tc  # noqa: E402
import tonsor_material as mat  # noqa: E402
from clap_unit import Unit  # noqa: E402

if __name__ == "__main__":
    unit = Unit(glob.glob(f"{sys.argv[1]}/**/Cantus Terminus.clap", recursive=True)[0], 48_000)
    print({k: v[2:] for k, v in unit.params.items()})
    for piece in ("hip hop · Unruly", "With All Your Heart"):
        x = mat.faded(mat.piece(piece, 48_000)[:, :144_000], 48_000).astype(np.float32).astype(float)
        for name, s in tc.CASES.items():
            for d in (4, 18):
                s = tc.with_gain(s, d)
                unit.set(**{"Gain": d, "Ceiling": s.ceiling, "Style": list(tc.STYLES).index(s.style), "Clipper": s.clip,
                            "Lookahead": s.look, "True peak": 1})
                y, m = unit.run(x), tc.terminus(x, s, 48_000)
                print(piece, name, d, "latency", unit.late, tc.latency(s, 48_000), "worst %.1e, past 1e-5: %d of %d" % (
                    max(np.abs(a - b).max() for a, b in zip(y, m)),
                    sum(np.count_nonzero(np.abs(a - b) > 1e-5) for a, b in zip(y, m)), 2 * len(y[0])), flush=True)
