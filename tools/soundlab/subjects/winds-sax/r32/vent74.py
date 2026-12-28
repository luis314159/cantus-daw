"""vent74.py: round 32 step 2's table: M0 (present vent), M1 (the soprano's sizes), M2 (M1 + level-dependent
resistance), each in the two arms (neck 0.03 / 0.02, neck at its node; the body at its node in both), on the cells
chosen before the run (alto 71-74, 79, 80; tenor 65-69, 75; pp, mf, ff). Order: silent cells, then out of the
limit (re K: alto -32.8, tenor -46.6, -50 / +25), then the median |move - K| of the speaking cells, then the breath
(cells off the table's). Body notes ran once (the arm does not reach them) and count in both arms.

    vent74.py [--cells]
"""
import glob
import re
import statistics as st
import sys

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import table64  # noqa: E402

R = "C:/projects/winds-archive/rust-work/r29/"
TAB = table64.load()
K = {"alto": -32.8, "tenor": -46.6}
CELLS = [(i, m, d) for i, ms in (("alto", (71, 72, 73, 74, 79, 80)), ("tenor", (65, 66, 67, 68, 69, 75)))
         for m in ms for d in ("pp", "mf", "ff")]
BODY = {("alto", 71), ("tenor", 65), ("tenor", 66)}
OLD = re.compile(r"cav [\d.]+ [\w-]+ \(.*?\) \| (\w+) (\d+) (\w+) \| own +\S+ start +\S+ move +(\S+) .*?(speaks|FAILS) "
                 r"+abs (?:IN|OUT) breath x([\d.]+)")
NEW = re.compile(r"cav [\d.]+ (M[12])-(n03|nnode) \((\w+) [^)]*\) \| (\w+) (\d+) (\w+) \| own +\S+ start +\S+ move +(\S+) "
                 r".*?(speaks|FAILS) +abs (?:IN|OUT) breath x([\d.]+)")


def read_old(patterns):
    out = {}
    for pat in patterns:
        for path in sorted(glob.glob(R + pat)):
            for ln in open(path, encoding="utf-8"):
                m = OLD.match(ln)
                if m:
                    i, mi, d, mv, sp, b = m.groups()
                    out[(i, int(mi), d)] = (float(mv), sp == "speaks", float(b))
    return out


m0_n03 = read_old(["full62-124-*.log", "node64-*.log"])
m0_nnode = {**m0_n03, **read_old(["neck67-full-*.log"])}
new = {}
for path in sorted(glob.glob(R + "vent71-w*.log")):
    for ln in open(path, encoding="utf-8"):
        m = NEW.match(ln)
        if m:
            mod, arm, which, i, mi, d, mv, sp, b = m.groups()
            for a in (("n03", "nnode") if (i, int(mi)) in BODY else (arm,)):
                new.setdefault((mod, a), {})[(i, int(mi), d)] = (float(mv), sp == "speaks", float(b))
SETS = [("M0", "n03", m0_n03), ("M0", "nnode", m0_nnode)] + [
    (mod, arm, new.get((mod, arm), {})) for mod in ("M1", "M2") for arm in ("n03", "nnode")]
print(f"{'model':5s} {'arm':6s} cells silent out  med|mv-K|  breath-moved")
for mod, arm, rows in SETS:
    sil, out, dist, mvd, n = [], [], [], [], 0
    for c in CELLS:
        r = rows.get(c)
        if r is None:
            continue
        n += 1
        mv, sp, b = r
        tag = f"{c[0][0]}{c[1]}{c[2]}"
        if not sp or abs(mv) > 300:
            sil.append(tag)
            continue
        rel = mv - K[c[0]]
        if not (-50 <= rel <= 25):
            out.append(f"{tag} {rel:+.0f}")
        dist.append(abs(rel))
        gs = TAB[c[0]][c[1]][c[2]][1]
        if abs(b - gs) > 1e-3:
            mvd.append(f"{tag} x{b / gs:.2f}")
    md = st.median(dist) if dist else float("nan")
    print(f"{mod:5s} {arm:6s} {n:3d}/36 {len(sil):4d} {len(out):4d} {md:9.1f}  {len(mvd)}")
    if "--cells" in sys.argv:
        print("   silent: " + ", ".join(sil))
        print("   out: " + ", ".join(out))
        print("   breath: " + ", ".join(mvd))
