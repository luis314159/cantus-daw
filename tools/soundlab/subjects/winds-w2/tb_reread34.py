"""Round 34: rounds 30-33's judgements read again with reader 2 (w2-brass.md 34.3).

  python -I tb_reread34.py tables OLD_DIR NEW_DIR     # each seeds30.json: v86-v91 - v74, paired, old and new
  python -I tb_reread34.py listener NEW_SUBDIR         # the listener's failures per version and seed set, old and new
  python -I tb_reread34.py same v93 1,2,3,4            # v93's ladder renders against v74's: identical where no slide event

The comparisons are those of 30.3 (v86), 30.5 (v87), 31.5 (v88, seeds 1-4 and 5-8) and 33.5 (v89 and
v91 on 1-4 and 9-12, v90 on 1-4), on the same renders (v87r2-4 and v90r1-4 rendered again: their
files had been cleaned; the renders are deterministic). Only the reader changes: the ladder's
`deep_w2.sounds` and the listener's `fold_octave`.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402

SETS = (("v86", (1, 2, 3, 4)), ("v87", (1, 2, 3, 4)), ("v88", (1, 2, 3, 4)), ("v88", (5, 6, 7, 8)),
        ("v89", (1, 2, 3, 4)), ("v89", (9, 10, 11, 12)), ("v90", (1, 2, 3, 4)), ("v91", (1, 2, 3, 4)),
        ("v91", (9, 10, 11, 12)))
HELD = (("tinysol-trombone", "TinySOL"), ("iowa-trombone", "Iowa"))


def paired(allr, held, v, ks, what, base="v74"):
    from scipy import stats
    d = []
    for k in ks:
        r = allr.get(f"{held}|{k}") or {}
        a, b = r.get(f"{v}r{k}"), r.get(f"{base}r{k}")
        if a and b:
            d.append(a[what] - b[what])
    if len(d) < 2:
        return None
    d = np.array(d, float)
    m, s = float(d.mean()), float(d.std(ddof=1))
    h = float(stats.t.ppf(0.975, len(d) - 1) * s / np.sqrt(len(d))) if s > 0 else 0.0
    est = "worse" if m - h > 0 else ("better" if m + h < 0 else "n.s.")
    if s == 0 and m != 0:
        est = "worse" if m > 0 else "better"
    return m, m - h, m + h, est


def sound_counts(allr, held, v, ks):
    return [((allr.get(f"{held}|{k}") or {}).get(f"{v}r{k}") or {}).get("sound") for k in ks]


def tables(old_dir, new_dir, sets=SETS, base="v74"):
    old = json.loads((Path(old_dir) / "seeds30.json").read_text())
    new = json.loads((Path(new_dir) / "seeds30.json").read_text())
    print(f"paired {{version}} - {base} (mean [95 %], established?) old reader -> reader 2; renders that sound per seed")
    changed = []
    for v, ks in sets:
        for held, hn in HELD:
            for what in ("median", "over", "build"):
                o, n = paired(old, held, v, ks, what, base), paired(new, held, v, ks, what, base)
                if o is None or n is None:
                    print(f"  {v} seeds {ks[0]}-{ks[-1]} {hn} {what}: missing (old {o is not None}, new {n is not None})")
                    continue
                flag = "  <== CHANGES" if o[3] != n[3] else ""
                if flag:
                    changed.append((v, ks, hn, what, o[3], n[3]))
                print(f"  {v} seeds {ks[0]}-{ks[-1]} {hn:7s} {what:6s}: {o[0]:+.3f} [{o[1]:+.3f}, {o[2]:+.3f}] {o[3]:6s} -> "
                      f"{n[0]:+.3f} [{n[1]:+.3f}, {n[2]:+.3f}] {n[3]:6s}{flag}")
            print(f"  {v} seeds {ks[0]}-{ks[-1]} {hn:7s} sound: {base} {sound_counts(old, held, base, ks)} -> {sound_counts(new, held, base, ks)};"
                  f" {v} {sound_counts(old, held, v, ks)} -> {sound_counts(new, held, v, ks)}")
    print("established verdicts that change:", changed or "none")
    return changed


def fails(path):
    if not Path(path).exists():
        return None
    sax, w2 = [], []
    for ln in Path(path).read_text(encoding="utf-8").splitlines():
        m = re.match(r"\s+(sax|W2)\s+(.*)", ln)
        if m:
            (sax if m.group(1) == "sax" else w2).append(m.group(2))
    return sax, w2


def listener(new_sub, sets=SETS, base="v74"):
    newd = C.OUT / new_sub
    seen = set()
    for v, ks in [(base, (1, 2, 3, 4)), (base, (5, 6, 7, 8)), (base, (9, 10, 11, 12))] + list(sets):
        if (v, ks) in seen:
            continue
        seen.add((v, ks))
        tot = {"old": [0, 0], "new": [0, 0]}
        diffs = []
        for k in ks:
            o = fails(C.OUT / f"listener-trombone-{v}r{k}.txt")
            n = fails(newd / f"listener-trombone-{v}r{k}.txt")
            if o is None or n is None:
                diffs.append(f"seed {k}: missing (old {o is not None}, new {n is not None})")
                continue
            for t, x in (("old", o), ("new", n)):
                tot[t][0] += len(x[0])
                tot[t][1] += len(x[1])
            gone = [f"-{s}" for s in o[0] if s not in n[0]]
            came = [f"+{s}" for s in n[0] if s not in o[0]]
            if gone or came:
                diffs.append(f"seed {k}: " + "; ".join(gone + came))
        print(f"  {v} seeds {ks[0]}-{ks[-1]}: sax / W2 failures {tot['old'][0]} / {tot['old'][1]} -> {tot['new'][0]} / {tot['new'][1]}")
        for d in diffs:
            print(f"      {d[:220]}")


def same(ver, ks, base="v74"):
    """Every cell of ver r<k> against base r<k>: the saved renders' samples, and the slide events
    from the cache's info."""
    from soundlab import audio
    n_same = n_ev = n_diff = 0
    for k in ks:
        for midi in C.INSTRUMENTS["trombone"]["targets"]:
            for dyn in ("pp", "mf", "ff"):
                wa = C.OUT / "renders" / f"trombone-{ver}r{k}" / f"trombone-{midi}-{dyn}.wav"
                wb = C.OUT / "renders" / f"trombone-{base}r{k}" / f"trombone-{midi}-{dyn}.wav"
                ca = C.OUT / "cache" / f"model-trombone-{ver}r{k}-trombone-{midi}-{dyn}.json"
                if not (wa.exists() and wb.exists() and ca.exists()):
                    print(f"  r{k} {midi}-{dyn}: missing")
                    continue
                ev = (json.loads(ca.read_text()).get("info") or {}).get("slide_events")
                ya = audio.read(wa, C.SR, channels=1)[0][:, 0]
                yb = audio.read(wb, C.SR, channels=1)[0][:, 0]
                ident = len(ya) == len(yb) and np.array_equal(ya, yb)
                if ev:
                    n_ev += 1
                    print(f"  r{k} {midi}-{dyn}: slide event {ev}; {'identical' if ident else 'differs (expected)'}")
                elif ident:
                    n_same += 1
                else:
                    n_diff += 1
                    print(f"  r{k} {midi}-{dyn}: NO slide event but DIFFERS from {base}")
    print(f"{ver} against {base} on seeds {ks}: {n_same} cells without a slide event identical, {n_diff} differ; {n_ev} with an event")


def main(argv):
    if argv and argv[0] == "tables":
        tables(argv[1], argv[2])
        return 0
    if argv and argv[0] == "listener":
        listener(argv[1])
        return 0
    if argv and argv[0] == "same":
        same(argv[1], [int(k) for k in argv[2].split(",")], *argv[3:4])     # [base], default v74
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
