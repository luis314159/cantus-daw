"""yard75.py (round 32, the tone gap): no renders, files on disk only (ear72's measurements and the takes' cache).

1. The yardstick: the same envelope number (mean |dB| over the third-octave bands both have, levels re the note's
   total, 100 Hz-12 kHz) between real takes at the same note, mf: take against take of one set (one player or
   instrument), take against take of two sets, and each take against the pooled median of the OTHER sets (what
   the model is scored against, leave-one-out).
2. Where v64's error sits: signed error per band (model - takes), alto and tenor apart; the part common to all
   six notes (per band, the median over notes: a fixed filter in frequency, an EQ or radiation matter) and what
   changes note to note (the rest); each part's mean |dB|.
3. The same split for the first 150 ms (partials 1-10: the steady level plus the onset's own deviation, mean over
   0-150 ms) and for the steady part.

    yard75.py
"""
import itertools
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import ear72 as E  # noqa: E402

D = E.deep
EDGES = E.EDGES
NB = len(EDGES) - 1


def env_of(m, part="steady"):
    """Per band, the partial level re the note's total (one take or render); part 'early': partials 1-10, the
    steady level plus the onset's mean deviation over 0-150 ms."""
    lv = np.array([np.nan if v is None else v for v in m["rel_total_db"]], float)
    snr = np.array([np.nan if v is None else v for v in m["snr_db"]], float)
    if part == "early":
        od = m.get("onset_db")
        if not od:
            return np.full(NB, np.nan)
        t = np.asarray(od["t"], float)
        db = np.asarray([[np.nan if v is None else v for v in row] for row in od["db"]], float)
        sel = (t >= 0) & (t < 0.150)
        dev = np.nanmean(db[:, sel], axis=1)
        lv = lv[:len(dev)] + dev
        snr = snr[:len(dev)]
    rows = [({"set": "x"}, {"rel_total_db": list(lv), "snr_db": list(snr), "f_med": m["f_med"]})]
    return D.envelope(rows, lambda r: True, EDGES)


def pooled(rows, part):
    """The median across sets of each set's median, per band (deep.envelope's pooling)."""
    per = {}
    for r, m in rows:
        per.setdefault(r["set"], []).append(env_of(m, part))
    sets = [np.nanmedian(np.array(v), axis=0) for v in per.values()]
    with np.errstate(all="ignore"):
        return np.nanmedian(np.array(sets), axis=0) if sets else np.full(NB, np.nan)


def mabs(a, b):
    ok = np.isfinite(a) & np.isfinite(b)
    return float(np.mean(np.abs(a[ok] - b[ok]))) if ok.sum() >= 4 else np.nan


def main():
    print("1. THE YARDSTICK (mean |dB| over shared bands, steady part)")
    same, diff, loo, model = [], [], [], {"v64": [], "base32": []}
    for inst in ("alto", "tenor"):
        for midi in E.NOTES[inst]:
            rr = E.refs(inst, midi)
            envs = [(r["set"], env_of(m)) for r, m in rr]
            for (s1, e1), (s2, e2) in itertools.combinations(envs, 2):
                (same if s1 == s2 else diff).append(mabs(e1, e2))
            for k, (s, e) in enumerate(envs):
                others = [x for j, x in enumerate(rr) if x[0]["set"] != s]
                if others:
                    loo.append(mabs(e, pooled(others, "steady")))
            for ver in model:
                m = json.loads((E.CACHE / "cache" / f"{ver}-{inst}-{midi}-mf.json").read_text(encoding="utf-8"))
                model[ver].append(mabs(env_of(m), pooled(rr, "steady")))
    for name, v in (("take vs take, same set", same), ("take vs take, two sets", diff),
                    ("take vs pooled median of the other sets", loo), ("v64 vs pooled takes", model["v64"]),
                    ("base vs pooled takes", model["base32"])):
        v = np.array([x for x in v if np.isfinite(x)])
        print(f"  {name:42s} n {len(v):3d}  median {np.median(v):4.2f}  mean {np.mean(v):4.2f}  "
              f"[{np.percentile(v, 25):4.2f}, {np.percentile(v, 75):4.2f}]")

    for part in ("steady", "early"):
        print(f"\n{2 if part == 'steady' else 3}. WHERE v64's ERROR SITS ({part}{', first 150 ms, partials 1-10' if part == 'early' else ''})")
        for inst in ("alto", "tenor"):
            d = []
            for midi in E.NOTES[inst]:
                rr = E.refs(inst, midi)
                m = json.loads((E.CACHE / "cache" / f"v64-{inst}-{midi}-mf.json").read_text(encoding="utf-8"))
                d.append(env_of(m, part) - pooled(rr, part))
            d = np.array(d)
            with np.errstate(all="ignore"):
                common = np.nanmedian(d, axis=0)
            resid = d - common[None, :]
            ok = np.isfinite(d)
            tot = float(np.mean(np.abs(d[ok])))
            com = float(np.mean(np.abs(np.broadcast_to(common, d.shape)[ok])))
            res = float(np.mean(np.abs(resid[ok])))
            print(f"  {inst}: total mean |dB| {tot:.2f}; common to all notes {com:.2f}; note to note {res:.2f} "
                  f"(cells {ok.sum()})")
            fc = np.sqrt(EDGES[:-1] * EDGES[1:])
            n_ok = np.sum(np.isfinite(d), axis=0)
            print("    band Hz:   " + " ".join(f"{f:6.0f}" for f, n in zip(fc, n_ok) if n >= 3))
            print("    common dB: " + " ".join(f"{c:+6.1f}" for c, n in zip(common, n_ok) if n >= 3))
            with np.errstate(all="ignore"):
                spread = np.nanmedian(np.abs(resid), axis=0)
            print("    note |dB|: " + " ".join(f"{c:6.1f}" for c, n in zip(spread, n_ok) if n >= 3))
            for j, midi in enumerate(E.NOTES[inst]):
                r = resid[j]
                print(f"    {midi}: note-to-note mean |dB| {np.nanmean(np.abs(r)):.2f}, signed by band "
                      + " ".join(f"{x:+.0f}" if np.isfinite(x) else "  ." for x, n in zip(r, n_ok) if n >= 3))


if __name__ == "__main__":
    main()
