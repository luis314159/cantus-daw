"""Round 7: the tuning table's level, held level and pivot measured again on every entry, its
breath and scale kept (`tune_halitus.py`'s `finish` on the shipped table, MODELLING M31: the
generated file is regenerated, never edited).

v29 measures the pivot from each band's cross-power with the whole (`held_terms`), and its
colour drifts about that pivot, so the entries' pivots and the level that puts each held note at
its dynamic's loudness are measured again on the Rust voice:

1. the entry's note (its scale and breath, level 0 dB, the sag and the leak off, the tuner's
   seed) and its pivot from that render;
2. the same note with that pivot, so the colour's wander and drift turn about it while the
   level is read: the level that puts it at the dynamic's loudness, and its held level.

    python -I tools/soundlab/subjects/winds-sax/port/refinish_halitus.py <work dir> [--exe <exe>] [--jobs 4]
        [--only tenor:44-53] [--state "; round 13: ..."]

Round 13: `--only` measures again only the notes named (inst:lo-hi, comma-separated), every other
cell kept to the bit; `--state` is appended to the table's STATE.
"""
import argparse
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tune_halitus as tu  # noqa: E402
import halitus_tuning_rs  # noqa: E402
from emit_halitus import RANGE, DYNS  # noqa: E402
from soundlab import loudness  # noqa: E402


def shipped():
    """(table, state, note) of the shipped `halitus_tuning.rs`."""
    src = halitus_tuning_rs.OUT.read_text(encoding="utf-8")
    state = re.search(r'pub const STATE: &str = "(.*)";', src).group(1)
    note = re.search(r'STATE: &str = ".*";\n/// (.*)\n', src)
    table = {}
    for inst in ("alto", "tenor"):
        body = re.search(rf"const {inst.upper()}: \[\[\[f64; 5\]; 5\]; \d+\] = \[\n(.*?)\n\];", src, re.S).group(1)
        rows = []
        for line in body.splitlines():
            nums = [float(x) for x in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", line)]
            assert len(nums) == 25, line[:80]
            rows.append([nums[5 * d:5 * d + 5] for d in range(5)])
        assert len(rows) == RANGE[inst][1] - RANGE[inst][0] + 1
        table[inst] = rows
    return table, state, note.group(1) if note else ""


def refinish(rend, work, inst, midi, dyn, cell):
    sc, gs = cell[0], cell[1]
    f = 440.0 * 2 ** ((midi - 69) / 12)
    g = tu.gamma_of(inst, midi, dyn) * gs
    out = str(work / f"f-{inst}-{midi}-{dyn}.wav")
    base = f"{inst} {midi} {dyn} {tu.HELD} {out} scale={sc!r} gamma={g!r} level=0.0 seed={midi} sag=0 leak=0"
    y = rend(base)
    if np.max(np.abs(y)) == 0:
        return cell
    _, piv = tu.held_terms(y, f, 0.0)
    y = rend(base + f" held=-200.0 piv={piv!r}")
    lv = tu.TARGET_LUFS[dyn] - loudness.lufs(y, tu.m.SR)
    held_db, _ = tu.held_terms(y, f, lv)
    return [sc, gs, float(lv), float(held_db), float(piv)]


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--exe", default=None)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--only", default=None, help="inst:lo-hi[,...]: only these notes (every dynamic)")
    ap.add_argument("--state", default=None, help="text appended to the table's STATE")
    a = ap.parse_args(argv)
    work = Path(a.work)
    work.mkdir(parents=True, exist_ok=True)
    table, state, note = shipped()
    jobs = [(inst, RANGE[inst][0] + i, DYNS[d]) for inst in ("alto", "tenor")
            for i in range(len(table[inst])) for d in range(5)]
    if a.only:
        spans = [(w.split(":")[0], *map(int, w.split(":")[1].split("-"))) for w in a.only.split(",")]
        jobs = [j for j in jobs if any(j[0] == i_ and lo <= j[1] <= hi for i_, lo, hi in spans)]
    rends = [tu.Renderer(Path(a.exe) if a.exe else tu.EXE) for _ in range(a.jobs)]
    try:
        def go(w):
            out = []
            for inst, midi, dyn in jobs[w::a.jobs]:
                old = table[inst][midi - RANGE[inst][0]][DYNS.index(dyn)]
                new = refinish(rends[w], work, inst, midi, dyn, old)
                out.append(((inst, midi, dyn), old, new))
            return out
        with ThreadPoolExecutor(a.jobs) as ex:
            res = [x for sl in ex.map(go, range(a.jobs)) for x in sl]
    finally:
        for r in rends:
            r.close()
    log = []
    for (inst, midi, dyn), old, new in sorted(res):
        table[inst][midi - RANGE[inst][0]][DYNS.index(dyn)] = new
        log.append({"key": f"{inst}/{midi}/{dyn}", "old": old, "new": new})
    d_lv = [x["new"][2] - x["old"][2] for x in log]
    d_piv = [x["new"][4] - x["old"][4] for x in log]
    print(f"{len(log)} entries: level moved {np.median(d_lv):+.3f} dB median, {min(d_lv):+.2f}..{max(d_lv):+.2f}; "
          f"pivot {np.median(d_piv):+.3f} octave median, {min(d_piv):+.2f}..{max(d_piv):+.2f}")
    (work / "refinish.json").write_text(json.dumps(log, indent=1), encoding="utf-8")
    if a.state:
        state += a.state
    elif "round 7" not in state:
        state += "; round 7: the levels and the pivots measured again (v29's cross-power pivot, refinish_halitus.py)"
    halitus_tuning_rs.write(table, state, note)
    print("wrote", halitus_tuning_rs.OUT)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
