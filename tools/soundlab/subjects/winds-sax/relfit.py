"""v27's release: the breath curve that makes the rendered LEVEL follow REL_IOWA. The colour
follows the breath, so the level falls faster than the breath (alto 61 mf: -7.6 dB 500 ms after
the easing starts where the table says -3.4). Per class, the rendered level at each knot (20 ms
rms re the held level, drift and sag off, tune=False) over several notes of both instruments;
the breath's knot moved by the median shortfall, three passes.

    python relfit.py        (from this folder; prints the table modal_sax.REL_IOWA_BREATH holds)
"""
import sys
from pathlib import Path

import numpy as np

W = Path(__file__).resolve().parent
sys.path[:0] = [str(W), str(W.parents[1])]
import modal_sax as M  # noqa: E402

SR = M.SR
NOTES = {"alto": (56, 61, 68, 73), "tenor": (50, 55, 60, 65)}
DYN = {"loud": "ff", "mid": "mf", "soft": "pp"}
HELD = 0.8
orig = M.params
M.params = lambda v: {**orig("v27"), "drift_slope": 0.0, "drift_db": 0.0} if v == "_r" else orig(v)
TARGET = {k: np.array(v, float) for k, v in M.REL_IOWA.items()}


def levels(cls):
    out = []
    for inst, ns in NOTES.items():
        for midi in ns:
            y, _ = M.render(midi, DYN[cls], HELD, version="_r", inst=inst, tune=False)

            def seg(t0):
                return np.sqrt(np.mean(y[int((t0 - 0.01) * SR):int((t0 + 0.01) * SR)] ** 2)) + 1e-12
            st = np.mean([seg(M.PRE + HELD - 0.3 + 0.02 * i) for i in range(5)])
            out.append([20 * np.log10(seg(M.PRE + HELD + ms / 1000.0) / st) for ms in TARGET[cls][:, 1]])
    return np.array(out)


def main():
    breath = {k: v.copy() for k, v in TARGET.items()}
    for it in range(4):
        M.REL_IOWA_BREATH = {k: tuple(map(tuple, v)) for k, v in breath.items()}
        for cls in ("loud", "mid", "soft"):
            L = levels(cls)
            med = np.median(L, axis=0)
            err = TARGET[cls][:, 0] - med
            print(it, cls, "level", np.round(med, 1).tolist())
            print("   err", np.round(err, 1).tolist(), "spread", np.round(L.max(0) - L.min(0), 1).tolist())
            if it < 3:
                # move the breath by the shortfall over the level's local gain (d level / d breath)
                b = breath[cls][:, 0]
                g = np.where(b < -0.3, med / np.minimum(b, -0.3), 1.0)
                g = np.clip(g, 1.0, 3.0)
                nb = np.minimum(b + err / g, 0.0)
                nb[0] = 0.0
                nb = np.minimum.accumulate(nb)          # monotone
                breath[cls][:, 0] = nb
    print("REL_IOWA_BREATH = {")
    for cls, v in breath.items():
        print(f'    "{cls}": ({", ".join(f"({a:.1f}, {b:.0f})" for a, b in v)}),')
    print("}")


main()
