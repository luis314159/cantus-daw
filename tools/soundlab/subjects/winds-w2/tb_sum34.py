"""Round 34 step 2: v92, the undecided parts summed (w2-brass.md 34.2).

  python -I tb_sum34.py yard v74,v92 1,2,3,4        # round 26's yardstick on the stored judging renders, paired by seed
  python -I tb_sum34.py splice v92 v86 1,2,3,4 46-pp,55-pp   # the joins where two parts meet

`yard`: per cell, the total perceptual distance (tb_swap26.dist, raw reading as round 26) from the
TinySOL take to the model's stored render, over the distance from the take to Iowa's; per seed the
median over the 21 cells and the cells where the model is farther; versions paired by seed.
`splice`: the alignment's correlation in the crossfade (from the ladder's cached info, else rendered)
and the largest 5 ms RMS envelope step over 0.10-0.20 s after the tongue, beside one-part version and v74.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
TARGETS = (41, 46, 50, 55, 60, 65, 70)
DYNS = ("pp", "mf", "ff")
SR = C.SR


def stored(ver, k, midi, dyn):
    import soundfile as sf
    nm = f"{ver}r{k}" if k else ver
    y, _ = sf.read(str(C.OUT / "renders" / f"trombone-{nm}" / f"trombone-{midi}-{dyn}.wav"))
    y = np.asarray(y, float)
    return y.mean(axis=1) if y.ndim > 1 else y


def yard(versions, ks):
    import tb_swap26 as W
    from scipy import stats
    p = OUT / "yard34.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    for midi in TARGETS:
        for dyn in DYNS:
            e = W.take(midi, dyn, ("tinysol-trombone",))
            ei = W.take(midi, dyn, ("iowa-trombone",))
            f = C.midi_hz(midi)
            xr, xo = C.read(e).astype(float), C.read(ei).astype(float)
            (a, b), Ln = W.aligned([xr, xo], 3.3)
            tn = min(2.5, Ln / SR - 0.35)
            kr = f"real|{midi}-{dyn}"
            if kr not in res:
                res[kr] = W.dist(W.features(a, f, tn), W.features(b, f, tn))["total"]
            fa = None
            for v in versions:
                for k in ks:
                    km = f"{v}|{k}|{midi}-{dyn}"
                    if km in res:
                        continue
                    if fa is None:
                        fa = W.features(a, f, tn)
                    (a2, m2), _ = W.aligned([xr, stored(v, k, midi, dyn)], Ln / SR)
                    res[km] = W.dist(W.features(a2, f, tn), W.features(m2, f, tn))["total"]
                    p.write_text(json.dumps(res, indent=0))
    med = {}
    for v in versions:
        row = []
        for k in ks:
            r = [res[f"{v}|{k}|{m}-{d}"] / res[f"real|{m}-{d}"] for m in TARGETS for d in DYNS]
            med[(v, k)] = float(np.median(r))
            row.append(f"seed {k}: {np.median(r):.2f} ({sum(x > 1 for x in r)}/21 farther)")
        print(f"  {v:5s} " + "  |  ".join(row))
    v0 = versions[0]
    for v in versions[1:]:
        d = np.array([med[(v, k)] - med[(v0, k)] for k in ks])
        if len(d) > 1:
            m, s = d.mean(), d.std(ddof=1)
            h = stats.t.ppf(0.975, len(d) - 1) * s / np.sqrt(len(d))
            print(f"  {v} - {v0}: paired mean {m:+.3f}, 95 % [{m - h:+.3f}, {m + h:+.3f}]"
                  + ("  (established)" if m - h > 0 or m + h < 0 else "  (not separable)"))
    return res


def env_step(y):
    """The largest step of a 5 ms RMS envelope (dB, hop 5 ms) over 0.10-0.20 s after the tongue."""
    import lip_trombone as LT
    a, b = int((LT.S.PRE + 0.10) * SR), int((LT.S.PRE + 0.20) * SR)
    h = int(0.005 * SR)
    seg = y[a - h:b + h]
    e = 20 * np.log10(np.sqrt(np.array([np.mean(seg[i:i + h] ** 2) for i in range(0, len(seg) - h, h)])) + 1e-9)
    return float(np.max(np.abs(np.diff(e))))


def splice_corr(ver, k, midi, dyn):
    p = C.OUT / "cache" / f"model-trombone-{ver}r{k}-trombone-{midi}-{dyn}.json"
    if p.exists():
        info = json.loads(p.read_text()).get("info") or {}
        if "splice_corr" in info:
            return info["splice_corr"]
    import lip_trombone as LT
    return LT.tb_render(midi, dyn, 2.5, version=f"{ver}r{k}")[1].get("splice_corr")


def splice(ver, one, ks, cells):
    for midi, dyn in cells:
        for k in ks:
            c2, c1 = splice_corr(ver, k, midi, dyn), splice_corr(one, k, midi, dyn)
            s2, s1, s0 = (env_step(stored(v, k, midi, dyn)) for v in (ver, one, "v74"))
            clean = (c2 is not None and c1 is not None and c2 >= c1 - 0.05) and s2 <= max(s1, s0) + 1.0
            print(f"  {midi}-{dyn} seed {k}: corr {ver} {c2 if c2 is None else round(c2, 3)} / {one} {c1 if c1 is None else round(c1, 3)};"
                  f"  envelope step {ver} {s2:.2f} / {one} {s1:.2f} / v74 {s0:.2f} dB  -> {'clean' if clean else 'NOT CLEAN'}", flush=True)


def main(argv):
    if argv and argv[0] == "yard":
        yard(argv[1].split(","), [int(x) for x in argv[2].split(",")])
        return 0
    if argv and argv[0] == "splice":
        splice(argv[1], argv[2], [int(x) for x in argv[3].split(",")],
               [(int(c.split("-")[0]), c.split("-")[1]) for c in argv[4].split(",")])
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
