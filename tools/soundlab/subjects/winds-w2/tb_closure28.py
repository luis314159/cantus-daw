"""Round 28 (`docs/winds/w2-brass.md` section 28.1): the lips' closure law fitted on Copley &
Strong's columns alone.

The law (lip_trombone's `closure_law`): s = D (gamma / 1.6)^a exp(b (midi - 60)); contact 0.1 s,
contact_damp 2 s. Each column was read (`tb_lip24.py columns v74 hold=D4 contact=0.1s
contact_exp=1.5 contact_damp=2s`) at a few s; per column the cost (closed share in 0.05, h2 / h3
in 3 dB) is interpolated in log(s + 0.05), flat outside the s read; D, a, b are found on a grid
minimising the summed cost of the columns that were read. The held-out note's s is printed for the
one check that follows.

    python -I tb_closure28.py fit 0=lip-columns-v74.txt 1=lip-columns-contact0.1.txt 0.3=law03.txt 3=law3.txt
"""
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))

HOLD = "D4"        # the held-out note: never in the fit
NOTES = {"Bb2": 46, "F3": 53, "Bb3": 58, "D4": 62, "F4": 65, "Ab4": 68}
RX = re.compile(r"closed ([\d.]+) peak +(-?\d+) deg +h2 +([-\d.]+) h3 +([-\d.]+)")


def read(path):
    """{column: (measured, model)} readings from a `columns` output (the old-fold lines skipped)."""
    out, col, meas = {}, None, None
    for ln in Path(path).read_text(encoding="utf-8").splitlines():
        m = RX.search(ln)
        if not m:
            continue
        r = tuple(float(m[i]) for i in (1, 3, 4))
        if " measured " in ln:
            col, meas = ln.split()[0], r
        elif "rounds 24-25" in ln:
            continue
        elif col and col not in out:
            out[col] = (meas, r)
    return out


def cost(meas, r):
    return ((r[0] - meas[0]) / 0.05) ** 2 + ((r[1] - meas[1]) / 3) ** 2 + ((r[2] - meas[2]) / 3) ** 2


def gamma(midi, dyn, version="v74"):
    import lip_trombone as T
    p = T.tb_params(version)
    g = dict(p["gamma"])
    if p.get("ff_tilt"):
        g["ff"] = g["ff"] * (440.0 * 2 ** ((midi - 69) / 12) / 196.0) ** (-p["ff_tilt"])
        p = dict(p, gamma=g)
    p = T.note_params(p, midi, dyn)
    return float(p["gamma"][dyn])


def law(D, a, b, g, midi):
    return D * (g / 1.6) ** a * np.exp(b * (midi - 60))


def fit(pairs):
    data = {}       # column -> [(s, cost)]
    for s, path in pairs:
        for col, (meas, r) in read(path).items():
            data.setdefault(col, []).append((s, cost(meas, r)))
    cols = sorted(data, key=lambda c: (NOTES[c.split("_")[0]], c))
    info = {}
    for c in cols:
        name, d = c.split("_")
        midi, dyn = NOTES[name], ("mf" if d == "mp" else "ff")
        pts = sorted(data[c])
        info[c] = (midi, gamma(midi, dyn), np.log([s + 0.05 for s, _ in pts]), np.array([v for _, v in pts]))
        print(f"{c:7s} gamma {info[c][1]:.2f}  " + "  ".join(f"s {s:4.2f}: {v:6.1f}" for s, v in pts), flush=True)
    fitted = [c for c in cols if not c.startswith(HOLD + "_")]
    best = None
    for D in np.exp(np.linspace(np.log(0.05), np.log(3.0), 40)):
        for a in np.linspace(-3, 3, 25):
            for b in np.linspace(-0.3, 0.3, 25):
                tot = 0.0
                for c in fitted:
                    midi, g, xs, ys = info[c]
                    tot += np.interp(np.log(law(D, a, b, g, midi) + 0.05), xs, ys)
                if best is None or tot < best[0]:
                    best = (tot, D, a, b)
    tot, D, a, b = best
    base = sum(info[c][3][0] for c in fitted)
    print(f"\nlaw: D {D:.3f}  a {a:+.2f}  b {b:+.3f}   summed cost {tot:.1f} (v74 {base:.1f}) over {len(fitted)} columns")
    for c in cols:
        midi, g, xs, ys = info[c]
        s = law(D, a, b, g, midi)
        print(f"  {c:7s} s {s:5.2f}  cost {np.interp(np.log(s + 0.05), xs, ys):6.1f} (v74 {ys[0]:6.1f})")
    for name in [n for n in NOTES if not any(c.startswith(n + '_') for c in fitted)]:
        for d, dyn in (("f", "ff"), ("mp", "mf")):
            midi = NOTES[name]
            g = gamma(midi, dyn)
            print(f"  held out {name}_{d}: gamma {g:.2f}  s {law(D, a, b, g, midi):.3f}")
    for dyn in ("pp", "mf", "ff"):
        print(f"  {dyn}: " + "  ".join(f"{m}: {law(D, a, b, gamma(m, dyn), m):.2f}" for m in (41, 46, 50, 55, 60, 65, 70)))


def main(argv):
    if not argv or argv[0] != "fit":
        print(__doc__)
        return 2
    fit([(float(a.split("=", 1)[0]), a.split("=", 1)[1]) for a in argv[1:]])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
