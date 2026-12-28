"""Round 34 (`docs/winds/w2-brass.md` 34.23-34.24): v97's wander rule, from v93's base renders and the
calibration renders. No render here: the runs are the surveys (`tb_sound34.py survey`).

    python -I tb_wander97.py base            # the base table: v93's median swing per cell, its n, sigma, the gap to the band
    python -I tb_wander97.py plan 1          # the stage 1 cells (knots k 3-4; semitones k 3-6), one per line
    python -I tb_wander97.py plan 2          # the stage 2 semitones (k 7-12), from stage 1's readings
    python -I tb_wander97.py trial            # the trial factors for the rule cells v96 does not calibrate (v97cal)
    python -I tb_wander97.py rule [n_j]      # the response test, the factors, and the `wander_scale` dict
    python -I tb_wander97.py judge [ver]     # 34.23 bar 1 on the verdict seeds (survey seeding 2, k 21-24)

The base reads only v93's ladder seeds r1-r4, r13-r16, its survey seeding 1 (k 1-12) and seeding 2 k 1-8
(F-sharp 2's, 34.11). The verdict
seeds (ladder r17-r24, survey seeding 2 k 21-28) never enter it.
"""
from __future__ import annotations

import json
import math
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import tb_swing34 as SW  # noqa: E402

SIGMA_POOLED = 0.204        # 34.23: one render's log sd of swing, 21 knot cells (F-sharp 2 out)
SIGMA_OUT = 0.5             # a cell scattering more is a flicker, not wander: out of scope
EXCLUDE = {(43, "pp")}      # G2 pp, 34.9
PAIR_SD = 0.053             # 34.23: the paired log sd per seed (v96 / v93)
B_MIN, SE_B_MAX = 0.5, 0.15  # 34.23 rule 3
Z_AIM = 1.28                # 34.23 rule 4
LADDER_BASE = {"r1", "r2", "r3", "r4", "r13", "r14", "r15", "r16"}
V96 = {"pp": {41: 1.351, 54: 1.119, 63: 1.224, 64: 1.562, 65: 1.992, 66: 1.827, 67: 2.022, 68: 1.723, 69: 1.846, 70: 1.389},
       "mf": {43: 0.432, 44: 0.539, 45: 0.877, 46: 0.812, 64: 1.266, 65: 1.601, 66: 1.311, 69: 1.193, 70: 1.566},
       "ff": {47: 1.117, 64: 1.286, 65: 1.187, 66: 1.118}}


def se_med(n, sigma):
    return 1.2533 * sigma / math.sqrt(max(n, 1))


def _tag(src, ver):
    """'r3' for a ladder render, 'k5' for a seeding-1 survey render, None for anything else."""
    m = re.fullmatch(rf"{ver} (?:{ver})?(r\d+)", src) or re.fullmatch(rf"{ver} {ver}(r\d+)", src)
    if m:
        return m.group(1)
    m = re.fullmatch(rf"{ver} survey k(\d+)", src)
    if m:
        return f"k{m.group(1)}"
    m = re.fullmatch(rf"{ver} survey ks2k(\d+)", src)     # seeding 2: k 1-8 (F-sharp 2, 34.11) are base,
    return f"s2k{m.group(1)}" if m else None              # k 21-28 are the verdict's


def swings(ver, base_only=True):
    """{(midi, cls): {tag: swing}} of a version's saved renders (ladder and seeding-1 survey)."""
    res = SW.gather(ver)
    import os
    rec_p = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack")) / f"sound34-{ver}.json"
    rec = json.loads(rec_p.read_text()) if rec_p.exists() else {}
    out = {}
    for r in res.values():
        if r["m"] is None or not r["src"].startswith(ver + " "):
            continue
        t = _tag(r["src"], ver)
        if t is None or (base_only and t.startswith("r") and t not in LADDER_BASE):
            continue
        if base_only and t.startswith("k") and int(t[1:]) > 13:     # k 13: a replacement for a base render that did not sound
            continue
        if base_only and t.startswith("s2k") and int(t[3:]) > 8:
            continue
        if t.startswith("k") or t.startswith("s2k"):   # a survey render that did not sound its note is no wander
            key = f"{r['note']}-{r['cls']}-{t[1:] if t.startswith('k') else t[3:]}-2.5" + ("-s2" if t.startswith("s2k") else "")
            if key in rec and not rec[key]["ok"]:
                continue
        out.setdefault((r["note"], r["cls"]), {})[t] = float(r["m"]["swing"])
    return out


def bands():
    res = json.loads((SW.C.OUT / "swing34.json").read_text())
    b, pc, _ = SW.fit_law(SW._takes(res), "swing")
    return lambda midi, cls: (SW.law_at(b, midi, cls) * math.exp(pc[0]), SW.law_at(b, midi, cls) * math.exp(pc[2]))


def table(log=print):
    sw, band = swings("v93"), bands()
    rows = []
    for midi in range(41, 71):
        for cls in ("pp", "mf", "ff"):
            x = list(sw.get((midi, cls), {}).values())
            if not x:
                continue
            lx = np.log(x)
            sig_c = float(np.std(lx, ddof=1)) if len(x) >= 8 else SIGMA_POOLED
            med = float(np.median(x))
            lo, hi = band(midi, cls)
            gap = math.log(lo / med) if med < lo else (math.log(med / hi) if med > hi else
                                                       -min(math.log(med / lo), math.log(hi / med)))
            scope = (midi, cls) not in EXCLUDE and not (len(x) >= 8 and sig_c > SIGMA_OUT)
            rows.append(dict(midi=midi, cls=cls, n=len(x), med=med, sigma=sig_c, lo=lo, hi=hi, gap=gap,
                             scope=scope, knot=midi in SW.KNOTS))
    return rows


def cmd_base():
    print("v93's base (34.23): median swing (c) on ladder r1-4, r13-16 and survey seeding 1; gap in log to the band "
          "(> 0 outside, < 0 inside by that much); sigma the cell's own at n >= 8, else pooled 0.204")
    for r in table():
        flag = "out of scope" if not r["scope"] else ("OUTSIDE" if r["gap"] > 0 else "")
        print(f"  {r['midi']} {r['cls']} {'knot' if r['knot'] else 'semi'} n={r['n']:2d} swing {r['med']:6.2f} "
              f"band {r['lo']:5.2f}-{r['hi']:5.2f} gap {r['gap']:+.2f} sigma {r['sigma']:.2f} {flag}")
    return 0


def cmd_plan(stage):
    for r in table():
        if not r["scope"]:
            continue
        if stage == 1 and (r["knot"] or r["gap"] > -se_med(2, SIGMA_POOLED)):
            print(f"{r['midi']}-{r['cls']} {'3-4' if r['knot'] else '3-6'}")
        if stage == 2 and not r["knot"] and r["n"] < 12 and r["gap"] > -se_med(r["n"], r["sigma"]):
            print(f"{r['midi']}-{r['cls']} 7-12")
    return 0


def rule_cells():
    """The cells that enter the rule: in scope, base on at least 12 renders, median outside the band."""
    return [r for r in table() if r["scope"] and r["n"] >= 12 and r["gap"] > 0]


def calibration(cells, trial_ver="v97cal", trial=None):
    """Per rule cell, the response slope b and its se from the paired renders: v96's where they are
    precise enough (34.23 rule 3), else the trial version's (x1.5 or x1/1.5 on survey k 1-2)."""
    base = swings("v93", base_only=False)
    s96 = swings("v96", base_only=False)
    st = swings(trial_ver, base_only=False) if trial else {}
    out = {}
    for r in cells:
        c = (r["midi"], r["cls"])
        best = None
        for src, sw, m in (("v96", s96, V96.get(r["cls"], {}).get(r["midi"])),
                           (trial_ver, st, (trial or {}).get(r["cls"], {}).get(r["midi"]))):
            if not m or c not in sw:
                continue
            pairs = [math.log(sw[c][t] / base[c][t]) for t in sw[c] if t in base.get(c, {})]
            if not pairs:
                continue
            se_b = PAIR_SD / math.sqrt(len(pairs)) / abs(math.log(m))
            if se_b <= SE_B_MAX and (best is None or se_b < best[2]):
                best = (src, float(np.mean(pairs)) / math.log(m), se_b, len(pairs), m)
        out[c] = best
    return out


def trial_of(cells):
    """The trial factors for the rule cells without a valid calibration: x1.5 under the band, x1/1.5 over."""
    cal = calibration(cells)
    t = {"pp": {}, "mf": {}, "ff": {}}
    for r in cells:
        if cal[(r["midi"], r["cls"])] is None:
            t[r["cls"]][r["midi"]] = 1.5 if r["med"] < r["lo"] else round(1 / 1.5, 4)
    return t


def cmd_rule(n_j=4, trial=None):
    cells = rule_cells()
    cal = calibration(cells, trial=trial)
    scale = {"pp": {}, "mf": {}, "ff": {}}
    print(f"v97's rule (34.23): {len(cells)} cells outside the band on n >= 12; response b >= {B_MIN}; "
          f"aim inside by {Z_AIM} x sqrt(se(n_base)^2 + se({n_j})^2)")
    for r in cells:
        c = (r["midi"], r["cls"])
        cb = cal[c]
        if cb is None:
            print(f"  {r['midi']} {r['cls']}: no valid calibration yet (trial needed)")
            continue
        src, b, se_b, n, m_cal = cb
        if b < B_MIN:
            print(f"  {r['midi']} {r['cls']}: b {b:.2f} (se {se_b:.2f}, {src} x{m_cal:.2f} on {n}) < {B_MIN}: stays at v93")
            continue
        delta = Z_AIM * math.sqrt(se_med(r["n"], r["sigma"]) ** 2 + se_med(n_j, r["sigma"]) ** 2)
        centre = math.sqrt(r["lo"] * r["hi"])
        target = min(r["lo"] * math.exp(delta), centre) if r["med"] < r["lo"] else max(r["hi"] * math.exp(-delta), centre)
        m = math.exp(math.log(target / r["med"]) / b)
        scale[r["cls"]][r["midi"]] = round(m, 3)
        print(f"  {r['midi']} {r['cls']}: base {r['med']:.2f} (n {r['n']}, sigma {r['sigma']:.2f}) band {r['lo']:.2f}-{r['hi']:.2f}; "
              f"b {b:.2f} ({src}, se {se_b:.2f}); delta {delta:.2f}; target {target:.2f} -> x{m:.3f}")
    print("wander_scale = " + json.dumps({d: {int(k): v for k, v in sorted(t.items())} for d, t in scale.items()}))
    return 0


def cmd_judge(ver="v97", ks=(21, 22, 23, 24), base="v93"):
    """34.23 bar 1 on the verdict seeds (survey seeding 2, k 21-24): every rule cell's median swing not
    established outside the band (beyond the edge by more than 1.64 se(n_j, sigma_c)). The paired
    factor against v93 on the same seeds and the counts are printed beside it, not bars."""
    import lip_trombone as LT
    scale = LT.TB_VERSIONS[ver]["wander_scale"]
    tab = {(r["midi"], r["cls"]): r for r in table()}
    sv, sb = swings(ver, base_only=False), swings(base, base_only=False)
    want = {f"s2k{k}" for k in ks}
    fails, cnt = [], {"<": 0, " ": 0, ">": 0}
    print(f"{ver} on survey seeding 2 k {ks[0]}-{ks[-1]} (34.23 bar 1): median swing against the band, "
          "fail = beyond the edge by more than 1.64 se")
    for cls, t in scale.items():
        for midi in sorted(t):
            c, r = (midi, cls), tab[(midi, cls)]
            x = {k: v for k, v in sv.get(c, {}).items() if k in want}
            if not x:
                print(f"  {midi} {cls}: no verdict renders"); fails.append(c); continue
            med = float(np.median(list(x.values())))
            se_j = se_med(len(x), r["sigma"])
            out = math.log(r["lo"] / med) if med < r["lo"] else (math.log(med / r["hi"]) if med > r["hi"] else 0.0)
            flag = "<" if med < r["lo"] else (">" if med > r["hi"] else " ")
            cnt[flag] += 1
            bad = out > 1.64 * se_j
            if bad:
                fails.append(c)
            pr = [math.log(x[k] / sb[c][k]) for k in x if k in sb.get(c, {})]
            print(f"  {midi} {cls}: x{t[midi]:.3f}  median {med:5.2f} (n {len(x)}) band {r['lo']:.2f}-{r['hi']:.2f} "
                  f"outside by {out:.2f} (limit {1.64 * se_j:.2f}) {'FAIL' if bad else 'ok'}"
                  + (f"; paired vs {base} x{math.exp(np.mean(pr)):.2f} on {len(pr)}" if pr else ""))
    print(f"rule cells: under {cnt['<']}, inside {cnt[' ']}, over {cnt['>']}; failing: "
          + (", ".join(f"{m} {c}" for m, c in fails) if fails else "none"))
    return 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "base":
        sys.exit(cmd_base())
    if a and a[0] == "plan":
        sys.exit(cmd_plan(int(a[1])))
    if a and a[0] == "trial":
        print("trial = " + json.dumps({d: {int(k): v for k, v in sorted(t.items())} for d, t in trial_of(rule_cells()).items()}))
        sys.exit(0)
    if a and a[0] == "judge":
        sys.exit(cmd_judge(a[1] if len(a) > 1 else "v97"))
    if a and a[0] == "rule":
        import lip_trombone as LT
        tr = LT.TB_VERSIONS.get("v97cal", {}).get("wander_scale")
        sys.exit(cmd_rule(int(a[1]) if len(a) > 1 else 4, tr))
    print(__doc__)
    sys.exit(1)
