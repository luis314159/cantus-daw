"""Round 16 (`docs/winds/w2-brass.md` section 16): the player fitted per note, cell by cell, on
TinySOL, into the model's `note_table` (interpolated between the fitted notes).

    python -I tb_fit16.py look v59 46ff,41mf "" "|" lip_gain=1.5
        # per cell: the TinySOL take's centroid, grain, slow pitch wander, attack peak and pitch
        # at 20 ms, then each variant's (fresh 2.5 s renders) with the listener's gates
    python -I tb_fit16.py fit v59 46ff steep_gain cen 0.5,0.7,1.0
        # one parameter of that cell swept through `note_table`, against one of the take's
        # features (cen, grain, wander, pk, g20, oe: odd/even dB); the value that meets it (interpolated)
    python -I tb_fit16.py fit v59 46ff lip_gain wander 1,2,3 -- note_table='{...}'
        # after "--": overrides on the version (as tb_probe.parse reads them)
    python -I tb_fit16.py fit v62 55ff steep_gain cen 0.8,1.2 --nb
        # round 17: the target the median of the TinySOL take and its neighbours a semitone
        # either side (Iowa stays held out); `shut` is the lip's closed share of the cycle
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))

CLS = {"pp": "soft", "mf": "mid", "ff": "loud"}
NEIGH = False                       # round 17: `--nb`, the target the TinySOL neighbours' median
FEATS = ("cen", "grain", "wander", "pk", "g20", "oe")
K_GRAIN = "m:grain, level 2-20 Hz (dB)"
K_WAND = "m:pitch 0.3-2 Hz (cents)"
K_PK = "atk peak re steady (dB)"


def _env():
    import lip_trombone as T
    import listener_w2 as LW
    import w2common as C
    import deep_w2 as D
    from soundlab import battery
    import deep
    return T, LW, C, D, battery, deep


def _g20(m):
    gl = ((m.get("attack") or {}).get("glide") or {})
    v = gl.get("20", gl.get(20))
    return np.nan if v is None else float(v)


class Cell:
    """A cell's takes (for the gates) and its TinySOL take's features (the target)."""

    def __init__(self, env, takes, cell):
        T, LW, C, D, battery, deep = env
        self.midi, self.dyn = int(cell[:2]), cell[2:]
        es = sorted(LW.cells("trombone").get((self.midi, CLS[self.dyn]), []),
                    key=lambda e: (not e["anechoic"], e["inst"]))
        self.es = es
        self.refs = [r for r in (LW.ref_readings(e) for e in es) if "error" not in r]
        ts = [LW.ref_readings(e) for e in es if "tinysol" in e["inst"] and e["note"] == self.midi]
        tk = [m for r, m in takes if r["midi"] == self.midi and r["dyn"] == self.dyn and "tinysol" in r["set"]]
        rd = ts[0] if ts else {}
        if NEIGH:                   # round 17: the TinySOL take and its neighbours a semitone
            # either side (the same dynamic), each feature their median: a target less tied to
            # one take (Iowa stays out: it is the held-out set)
            self.target = self._neigh(env)
            return
        self.target = {"cen": tk[0]["bright"]["centroid"] if tk else np.nan,
                       "grain": rd.get(K_GRAIN, np.nan), "wander": rd.get(K_WAND, np.nan),
                       "pk": rd.get(K_PK, np.nan), "g20": _g20(tk[0]) if tk else np.nan,
                       "oe": tk[0]["bright"].get("odd_even", np.nan) if tk else np.nan}

    def _neigh(self, env):
        T, LW, C, D, battery, deep = env
        rows = []
        for e in self.es:
            if "tinysol" not in e["inst"] or abs(e["note"] - self.midi) > 1:
                continue
            rd = LW.ref_readings(e)
            m = C.cached("r17-deep-" + Path(e["path"]).stem, lambda e=e: deep.measure(C.read(e), e["note"]),
                         sub="battery")
            rows.append({"cen": m["bright"]["centroid"], "grain": rd.get(K_GRAIN, np.nan),
                         "wander": rd.get(K_WAND, np.nan), "pk": rd.get(K_PK, np.nan), "g20": _g20(m),
                         "oe": m["bright"].get("odd_even", np.nan)})
        self.n_takes = len(rows)
        return {k: float(np.nanmedian([r[k] for r in rows])) if rows else np.nan for k in FEATS}

    def line(self):
        t = self.target
        return (f"take   cen {t['cen']:5.0f} grain {t['grain']:.2f} wander {t['wander']:4.1f} "
                f"pk {t['pk']:+5.1f} g20 {t['g20']:+5.0f} oe {t['oe']:+5.1f}")


def measure(env, cell, version, over):
    T, LW, C, D, battery, deep = env
    y, info = T.tb_render(cell.midi, cell.dyn, 2.5, version=version, **over)
    y = 0.5 * np.asarray(y, float) / (np.max(np.abs(y)) or 1.0)
    f0 = C.midi_hz(cell.midi)
    mb = battery.readings(y, T.SR, f0, anechoic=any(e["anechoic"] for e in cell.es))
    fs = battery.gates(mb, cell.refs, f0) if cell.refs else []
    m = deep.measure(y, cell.midi)
    out = {"cen": m["bright"]["centroid"], "grain": mb.get(K_GRAIN, np.nan),
           "wander": mb.get(K_WAND, np.nan), "pk": mb.get(K_PK, np.nan), "g20": _g20(m),
           "oe": m["bright"].get("odd_even", np.nan), "shut": info.get("closed", np.nan),
           "lip": info.get("lip_cents") or 0.0, "slide": info.get("slide_cents") or 0.0,
           "gates": "/".join(sorted({x.split(":")[0] for x in fs})) or "ok"}
    return out


def fmt(o):
    return (f"cen {o['cen']:5.0f} grain {o['grain']:.2f} wander {o['wander']:4.1f} pk {o['pk']:+5.1f} "
            f"g20 {o['g20']:+5.0f} oe {o['oe']:+5.1f} shut {o['shut']:.2f} lip {o['lip']:+4.0f} slide {o['slide']:+4.0f} {o['gates']}")


def with_entry(T, version, over, param, dyn, midi, val):
    """The version's (and the overrides') note_table with one more knot: param, dyn, midi."""
    nt = json.loads(json.dumps(over.get("note_table", T.tb_params(version).get("note_table") or {})))
    nt = {k: {d: {int(m): x for m, x in kn.items()} for d, kn in per.items()} for k, per in nt.items()}
    nt.setdefault(param, {}).setdefault(dyn, {})[midi] = val
    return dict(over, note_table=nt)


def look(version, cells, variants):
    env = _env()
    takes = env[3].refs("trombone", log=lambda *a: None)
    for c in cells:
        cell = Cell(env, takes, c)
        print(f"{c} {cell.line()}", flush=True)
        for over in variants:
            tag = " ".join(f"{k}={v}" for k, v in over.items()) or "(as is)"
            print(f"  {tag[:58]:58s} {fmt(measure(env, cell, version, over))}", flush=True)


def fit(version, c, param, feat, values, over):
    env = _env()
    T = env[0]
    takes = env[3].refs("trombone", log=lambda *a: None)
    cell = Cell(env, takes, c)
    tgt = cell.target[feat]
    print(f"{c} {cell.line()}  | fitting {param} on {feat} -> {tgt:.2f}", flush=True)
    got = []
    for val in values:
        o = measure(env, cell, version, with_entry(T, version, over, param, cell.dyn, cell.midi, val))
        got.append(o[feat])
        print(f"  {param} {val:6.3f}  {fmt(o)}", flush=True)
    hit = np.nan
    for i in range(len(values) - 1):
        a, b = got[i], got[i + 1]
        if np.isfinite(a) and np.isfinite(b) and (a - tgt) * (b - tgt) <= 0 and a != b:
            hit = values[i] + (tgt - a) / (b - a) * (values[i + 1] - values[i])
            break
    print(f"  -> {param} {hit:.3f} meets the take's {feat} {tgt:.2f}", flush=True)


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    import tb_probe as TP
    global NEIGH
    if "--nb" in argv:
        NEIGH = True
        argv = [a for a in argv if a != "--nb"]
    cmd, ver = argv[0], argv[1]
    if cmd == "look":
        rest = " ".join(argv[3:]).split("|")
        variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
        look(ver, argv[2].split(","), variants)
    elif cmd == "fit":
        rest = argv[6:]
        over = {}
        if rest and rest[0] == "--":
            over = TP.parse(rest[1:])
        fit(ver, argv[2], argv[3], argv[4], [float(x) for x in argv[5].split(",")], over)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
