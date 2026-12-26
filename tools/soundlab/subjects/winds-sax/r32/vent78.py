"""vent78.py (round 33, B): the present vents + Kh = 0.5 (vent76) against the base's existing table on the 124
held-out cells of the second register (the first register's 160 open no vent: the base's by construction). Bar
(the coordinator's): fewer silent cells, no more out-of-limit cells, at most one cell lost per three cured. Also: the
base re-run inside vent76 (lines M1) against the base's table, as a check that the run reproduces it.

    vent78.py
"""
import glob
import re
import sys

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import vent74 as T  # noqa: E402

R = T.R
base = T.m0_n03
arm, rerun = {}, {}
for path in sorted(glob.glob(R + "vent76-*.log")):
    for ln in open(path, encoding="utf-8"):
        m = T.NEW.match(ln)
        if m:
            mod, a, which, i, mi, d, mv, sp, b = m.groups()
            (arm if mod == "M2" else rerun)[(i, int(mi), d)] = (float(mv), sp == "speaks", float(b))


def state(r, inst):
    if r is None:
        return None
    mv, sp, _ = r
    if not sp or abs(mv) > 300:
        return "silent"
    return "out" if not (-50 <= mv - T.K[inst] <= 25) else "in"


cells = sorted(arm)
cnt = {"base": {"silent": 0, "out": 0, "in": 0}, "arm": {"silent": 0, "out": 0, "in": 0}}
cured, lost, same_rerun, diff_rerun = [], [], 0, []
for c in cells:
    sb, sa = state(base.get(c), c[0]), state(arm[c], c[0])
    if sb is None:
        continue
    cnt["base"][sb] += 1
    cnt["arm"][sa] += 1
    rank = {"in": 0, "out": 1, "silent": 2}
    tag = f"{c[0][0]}{c[1]}{c[2]}"
    if rank[sa] < rank[sb]:
        cured.append(f"{tag} {sb}->{sa}")
    elif rank[sa] > rank[sb]:
        lost.append(f"{tag} {sb}->{sa}")
    sr = state(rerun.get(c), c[0])
    if sr == sb:
        same_rerun += 1
    elif sr is not None:
        diff_rerun.append(f"{tag} table {sb} rerun {sr}")
n = sum(cnt["base"].values())
print(f"held-out cells judged: {n}")
for k in ("base", "arm"):
    print(f"  {k}: silent {cnt[k]['silent']}, out {cnt[k]['out']}, in {cnt[k]['in']}")
print(f"  cured {len(cured)}: " + ", ".join(cured))
print(f"  lost {len(lost)}: " + ", ".join(lost))
ok = (cnt["arm"]["silent"] < cnt["base"]["silent"] and cnt["arm"]["out"] <= cnt["base"]["out"]
      and len(lost) * 3 <= len(cured))
print(f"  bar: {'PASSES' if ok else 'FAILS'}")
print(f"  the base re-run agrees with the base's table on {same_rerun} cells; differs on {len(diff_rerun)}: "
      + ", ".join(diff_rerun))
