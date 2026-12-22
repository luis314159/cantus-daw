"""Round 25 (`docs/winds/w2-brass.md` section 25): the lip sized across the register on Copley &
Strong's measured open areas (copley_strong_1996_area.csv, read by tb_lip24.py).

Per measured column (note x dynamic: mp -> the model's mf, f -> ff) a grid of the lip's rest
opening `x0` (with the press `x0_rel` off) and its pressure gain `lip_kscale` is rendered at that
note (the knots set at the note itself), and each point's opening is read as the column is: the
closed share, h2 and h3 re h1. Cost = ((closed - c) / 0.05)^2 + ((h2 - h2m) / 3)^2 + ((h3 - h3m) / 3)^2.
The best point per column, then per dynamic a line in the note number through them (x0 linear,
log lip_kscale linear); one column held out (D4 by default) to check the line honestly.

    python -I tb_lipfit25.py grid v74 x0=-2,0,2,4 k=0.6,1,1.6 [hold=D4]
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))

import tb_lip24 as LP   # noqa: E402

NOTES = {"Bb2": 46, "F3": 53, "Bb3": 58, "D4": 62, "F4": 65, "Ab4": 68}
DYN = {"mp": "mf", "f": "ff"}


def knots(T, version, midi, dyn, x0, k):
    import tb_fit16 as F
    o = F.with_entry(T, version, {}, "x0", dyn, midi, float(x0))
    o = F.with_entry(T, version, o, "x0_rel", dyn, midi, 0.0)
    o = F.with_entry(T, version, o, "lip_kscale", dyn, midi, float(k))
    return o


def read(version, midi, dyn, over):
    try:
        area, _ = LP.model_area(version, midi, dyn, over)
        return LP.stats(area)
    except Exception as e:      # noqa: BLE001 (a note that does not sound)
        return {"closed": 1.0, "peak": 0.0, "h2": 0.0, "h3": 0.0, "h4": 0.0, "h5": 0.0, "oe": 0.0, "err": str(e)}


def cost(s, m):
    return ((s["closed"] - m["closed"]) / 0.05) ** 2 + ((s["h2"] - m["h2"]) / 3) ** 2 + ((s["h3"] - m["h3"]) / 3) ** 2


def grid(version, xs, ks, hold):
    import lip_trombone as T
    meas = LP.table()
    best = {}
    for col, m in meas.items():
        name, d = col.split("_")
        midi, dyn = NOTES[name], DYN[d]
        base = read(version, midi, dyn, {})
        print(f"{col:7s} measured {LP.line(m)}", flush=True)
        print(f"        {version:8s} {LP.line(base)}  cost {cost(base, m):7.1f}", flush=True)
        if name == hold:
            best[col] = None
            continue
        rows = []
        for x0 in xs:
            for k in ks:
                s = read(version, midi, dyn, knots(T, version, midi, dyn, x0, k))
                c = cost(s, m)
                rows.append((c, x0, k))
                print(f"        x0 {x0:+5.1f} k {k:4.2f} {LP.line(s)}  cost {c:7.1f}", flush=True)
        rows.sort()
        best[col] = rows[0]
        print(f"        -> best x0 {rows[0][1]:+.1f} k {rows[0][2]:.2f} cost {rows[0][0]:.1f}", flush=True)
    for d in ("mp", "f"):
        pts = [(NOTES[c.split("_")[0]], b[1], b[2]) for c, b in best.items() if b and c.endswith("_" + d)]
        mi = np.array([p[0] for p in pts], float)
        bx, ax = np.polyfit(mi - 60, [p[1] for p in pts], 1)
        bk, ak = np.polyfit(mi - 60, np.log([p[2] for p in pts]), 1)
        print(f"{d}: x0 = {ax:+.2f} {bx:+.3f} (midi - 60); lip_kscale = exp({ak:+.3f} {bk:+.4f} (midi - 60))", flush=True)
        if hold:
            midi = NOTES[hold]
            x0 = ax + bx * (midi - 60)
            k = float(np.exp(ak + bk * (midi - 60)))
            s = read(version, midi, DYN[d], knots(T, version, midi, DYN[d], x0, k))
            m = meas[f"{hold}_{d}"]
            base = read(version, midi, DYN[d], {})
            print(f"  held out {hold}_{d}: line x0 {x0:+.2f} k {k:.2f} {LP.line(s)}  cost {cost(s, m):.1f} "
                  f"(as is {cost(base, m):.1f})", flush=True)


def main(argv):
    if len(argv) < 2 or argv[0] != "grid":
        print(__doc__)
        return 2
    kv = {a.split("=")[0]: a.split("=")[1] for a in argv[2:] if "=" in a}
    grid(argv[1], [float(x) for x in kv.get("x0", "-2,0,2,4").split(",")],
         [float(x) for x in kv.get("k", "0.6,1,1.6").split(",")], kv.get("hold", "D4"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
