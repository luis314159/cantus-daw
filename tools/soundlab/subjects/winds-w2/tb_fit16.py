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
    python -I tb_fit16.py fit v81 60ff steep_gain cen 0.8,1.0,1.3 --to=v74
        # round 28: the target that version's own reading of the cell (a rebuilt lip refitted to
        # keep what the official one fitted on the takes)
    python -I tb_fit16.py room
        # round 18: the sets' centroid ratio at notes outside the fit -> W2_OUT/room18.json;
        # `--room` then corrects TinySOL's centroid targets by it (amid / churn / coh: level
        # flutter 3-8 Hz, waveform churn and frequency coherence, as deep_figs reads them)
    python -I tb_fit16.py cells v70 law,lawr,cen
        # round 19: each rendered cell (deep_w2's cache) against the TinySOL neighbours' median;
        # `law` / `lawr`: the colour law within the note and its correlation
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
FEATS = ("cen", "grain", "wander", "pk", "g20", "oe", "amid", "churn", "coh", "fast", "law", "lawr", "crest")
DEEP = {"amid": "am_mid", "churn": "phase_spread", "coh": "coh_fm",
        "fast": "psd_level_fast", "law": "law",   # round 18: deep_figs' readers; round 19: the
        "lawr": None, "crest": "crest"}   # colour law within the note (dB above 1.5 kHz per dB under it), its r; round 21: the crest factor
TO = None                           # round 28: `--to=v74`, the target that version's own reading of
# the cell (a rebuilt lip refitted to keep what the official one fitted on the takes)
ROOM = None                         # round 18: `--room`, TinySOL's centroid targets x the set
# difference (Iowa / TinySOL) fitted by `room` at notes outside the fit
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


def _deep(m):
    import deep_figs as DF
    rd = {k: f for k, _, _, f, _ in DF.FEATURES}
    out = {}
    for a, k in DEEP.items():
        try:
            v = m["bright"].get("law_r") if k is None else rd[k](m)
            out[a] = np.nan if v is None else float(v)
        except Exception:           # noqa: BLE001 (a reading the take cannot give)
            out[a] = np.nan
    return out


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
            self._room()
            return
        self.target = {"cen": tk[0]["bright"]["centroid"] if tk else np.nan,
                       "grain": rd.get(K_GRAIN, np.nan), "wander": rd.get(K_WAND, np.nan),
                       "pk": rd.get(K_PK, np.nan), "g20": _g20(tk[0]) if tk else np.nan,
                       "oe": tk[0]["bright"].get("odd_even", np.nan) if tk else np.nan,
                       **(_deep(tk[0]) if tk else {a: np.nan for a in DEEP})}
        self._room()

    def _room(self):
        if ROOM and np.isfinite(self.target["cen"]) and not ROOM.get("_shape_only"):
            a, b = ROOM[self.dyn]           # log(Iowa / TinySOL) = a + b (midi - 60)
            self.target["cen"] *= float(np.exp(ROOM["_share"] * (a + b * (self.midi - 60))))
        if ROOM and ROOM.get("_shape") and "shape" in ROOM:   # round 22: `--roomshape[=share]`, the
            # crest factor and churn targets x the sets' ratio at the notes outside the fit
            rc, rh = ROOM["shape"][self.dyn]
            self.target["crest"] *= rc ** ROOM["_shape"]
            self.target["churn"] *= rh ** ROOM["_shape"]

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
                         "oe": m["bright"].get("odd_even", np.nan), **_deep(m)})
        self.n_takes = len(rows)
        return {k: float(np.nanmedian([r[k] for r in rows])) if rows else np.nan for k in FEATS}

    def line(self):
        t = self.target
        return (f"take   cen {t['cen']:5.0f} grain {t['grain']:.2f} wander {t['wander']:4.1f} "
                f"pk {t['pk']:+5.1f} g20 {t['g20']:+5.0f} oe {t['oe']:+5.1f} amid {t['amid']:.2f} "
                f"churn {t['churn']:.2f} coh {t['coh']:.2f} fast {t['fast']:.0f} law {t['law']:.2f} r {t['lawr']:.2f} crest {t['crest']:.2f}")


def measure(env, cell, version, over):
    y, info = env[0].tb_render(cell.midi, cell.dyn, 2.5, version=version, **over)
    return measure_y(env, cell, y, info)


def measure_y(env, cell, y, info):
    """Round 22: the readings of a render already made (tb_search22 also tracks its regime)."""
    T, LW, C, D, battery, deep = env
    y = 0.5 * np.asarray(y, float) / (np.max(np.abs(y)) or 1.0)
    f0 = C.midi_hz(cell.midi)
    mb = battery.readings(y, T.SR, f0, anechoic=any(e["anechoic"] for e in cell.es))
    fs = battery.gates(mb, cell.refs, f0) if cell.refs else []
    m = deep.measure(y, cell.midi)
    out = {"cen": m["bright"]["centroid"], "grain": mb.get(K_GRAIN, np.nan),
           "wander": mb.get(K_WAND, np.nan), "pk": mb.get(K_PK, np.nan), "g20": _g20(m),
           "oe": m["bright"].get("odd_even", np.nan), "shut": info.get("closed", np.nan), **_deep(m),
           "lip": info.get("lip_cents") or 0.0, "slide": info.get("slide_cents") or 0.0,
           "gates": "/".join(sorted({x.split(":")[0] for x in fs})) or "ok"}
    return out


def fmt(o):
    return (f"cen {o['cen']:5.0f} grain {o['grain']:.2f} wander {o['wander']:4.1f} pk {o['pk']:+5.1f} "
            f"g20 {o['g20']:+5.0f} oe {o['oe']:+5.1f} amid {o['amid']:.2f} churn {o['churn']:.2f} "
            f"coh {o['coh']:.2f} fast {o['fast']:.0f} law {o['law']:.2f} r {o['lawr']:.2f} crest {o['crest']:.2f} shut {o['shut']:.2f} lip {o['lip']:+4.0f} slide {o['slide']:+4.0f} {o['gates']}")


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
    if TO:
        o0 = measure(env, cell, TO, {})
        tgt = o0[feat]
        print(f"  {TO} as is  {fmt(o0)}", flush=True)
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


FIT_NOTES = (41, 46, 50, 55, 60, 65, 70)


def room():
    """Round 18: the two sets' centroid difference at the notes outside the fit (none within a
    semitone of a fitted note), per dynamic: log(Iowa / TinySOL) = a + b (midi - 60), fitted and
    written to W2_OUT/room18.json for `--room`. Iowa's takes at the fitted notes stay unread."""
    T, LW, C, D, battery, deep = _env()
    from collections import defaultdict
    cen = defaultdict(list)
    shape = defaultdict(list)       # round 21: the crest factor and churn (deep_figs marks both
    # room-sensitive) per set and dynamic at the same notes outside the fit
    for e in C.catalogue("trombone"):
        if e["art"] == "vib" or any(abs(e["note"] - n) <= 1 for n in FIT_NOTES):
            continue
        st = "iowa" if "iowa" in e["inst"] else "tinysol" if "tinysol" in e["inst"] else None
        if st is None:
            continue
        key = f"r18-deep-{Path(e['path']).stem}-{(e.get('seg') or [0])[0]}"
        m = C.cached(key, lambda e=e: deep.measure(C.read(e), e["note"]), sub="battery")
        c = (m.get("bright") or {}).get("centroid") if isinstance(m, dict) else None
        if c:
            cen[(e["dyn"], e["note"], st)].append(float(c))
        if isinstance(m, dict):
            d_ = _deep_shape(m)
            shape[(e["dyn"], st)].append(d_)
    out = {}
    for dyn in ("pp", "mf", "ff"):
        xs, ys = [], []
        for n in sorted({k[1] for k in cen if k[0] == dyn}):
            a_, b_ = cen.get((dyn, n, "iowa")), cen.get((dyn, n, "tinysol"))
            if a_ and b_:
                r = float(np.log(np.median(a_) / np.median(b_)))
                xs.append(n)
                ys.append(r)
                print(f"{dyn} {n}: Iowa {np.median(a_):5.0f} TinySOL {np.median(b_):5.0f} ratio {np.exp(r):.2f}",
                      flush=True)
        if len(xs) >= 3:
            bb, aa = np.polyfit(np.array(xs) - 60.0, ys, 1)
            out[dyn] = [float(aa), float(bb)]
            print(f"{dyn}: Iowa / TinySOL = exp({aa:+.3f} {bb:+.4f} (midi - 60)): x{np.exp(aa + bb * -19):.2f} "
                  f"at F2, x{np.exp(aa):.2f} at C4, x{np.exp(aa + bb * 10):.2f} at B-flat 4", flush=True)
    for dyn in ("pp", "mf", "ff"):
        med = {}
        for st in ("tinysol", "iowa"):
            rows = shape.get((dyn, st), [])
            if rows:
                med[st] = (float(np.nanmedian([r[0] for r in rows])), float(np.nanmedian([r[1] for r in rows])))
                pw = float(np.nanmedian([r[2] for r in rows]))
                print(f"{dyn} {st:8s}: crest median {med[st][0]:.2f} churn median {med[st][1]:.3f} "
                      f"pitch wander 0.5-2 Hz {pw:+.1f} dB (n {len(rows)})", flush=True)
        if len(med) == 2:           # round 22: Iowa / TinySOL for `--roomshape`
            out.setdefault("shape", {})[dyn] = [med["iowa"][0] / med["tinysol"][0], med["iowa"][1] / med["tinysol"][1]]
    (C.OUT / "room18.json").write_text(json.dumps(out, indent=1), encoding="utf-8")


def _deep_shape(m):
    import deep_figs as DF
    rd = {k: f for k, _, _, f, _ in DF.FEATURES}
    out = []
    for k in ("crest", "phase_spread", "psd_pitch_slow"):   # round 23: the slow pitch wander too
        try:
            v = rd[k](m)
            out.append(np.nan if v is None else float(v))
        except Exception:           # noqa: BLE001
            out.append(np.nan)
    return out


def cells(version, feats):
    """Round 19: every cell of a rendered version (its deep_w2 cache under W2_OUT) against the
    TinySOL neighbours' median (`--nb`'s target), for the features named: where a ratio comes from."""
    global NEIGH
    NEIGH = True
    env = _env()
    T, LW, C, D, battery, deep = env
    M = {(r["midi"], r["dyn"]): m for r, m in D.load_models("trombone", "trombone:" + version)}
    print("cell  " + " ".join(f"{f:>15s}" for f in feats) + "   (model / takes)")
    for midi in C.INSTRUMENTS["trombone"]["targets"]:
        for dyn in ("pp", "mf", "ff"):
            m = M.get((midi, dyn))
            if m is None:
                continue
            t = Cell(env, [], f"{midi}{dyn}").target
            o = {"cen": m["bright"]["centroid"], "oe": m["bright"].get("odd_even", np.nan), "g20": _g20(m), **_deep(m)}
            print(f"{midi}{dyn:2s} " + " ".join(f"{o.get(f, np.nan):7.2f}/{t.get(f, np.nan):7.2f}" for f in feats),
                  flush=True)


def main(argv):
    if len(argv) < 1 or (argv[0] != "room" and len(argv) < 3):
        print(__doc__)
        return 2
    import tb_probe as TP
    global NEIGH
    if "--nb" in argv:
        NEIGH = True
        argv = [a for a in argv if a != "--nb"]
    global ROOM, TO
    to_ = [a for a in argv if a.startswith("--to=")]
    argv = [a for a in argv if not a.startswith("--to=")]
    if to_:
        TO = to_[0].split("=", 1)[1]
    rs = [a for a in argv if a.startswith("--roomshape")]
    argv = [a for a in argv if not a.startswith("--roomshape")]
    rm = [a for a in argv if a.startswith("--room")]
    argv = [a for a in argv if not a.startswith("--room")]
    if rm or rs:                    # `--room` the whole difference, `--room=0.5` half of it (the
        # centroid); round 22: `--roomshape[=share]` the crest factor and churn, from the same file
        import w2common as C
        ROOM = json.loads((C.OUT / "room18.json").read_text(encoding="utf-8"))
        ROOM["_share"] = (float(rm[0].split("=")[1]) if "=" in rm[0] else 1.0) if rm else 0.0
        ROOM["_shape_only"] = not rm
        ROOM["_shape"] = (float(rs[0].split("=")[1]) if "=" in rs[0] else 1.0) if rs else 0.0
    if argv and argv[0] == "room":
        room()
        return 0
    cmd, ver = argv[0], argv[1]
    if cmd == "cells":
        cells(ver, argv[2].split(","))
    elif cmd == "look":
        rest = " ".join(argv[3:]).split("|")
        variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
        look(ver, argv[2].split(","), variants)
    elif cmd == "fit":
        rest = argv[6:]
        over = {}
        if rest and rest[0] == "--":
            knots = [r for r in rest[1:] if r.startswith("knot.")]
            over = TP.parse([r for r in rest[1:] if not r.startswith("knot.")])
            if knots:               # round 18: `knot.x0_rel=0`, another knot of this cell held
                import lip_trombone as T
                c_ = argv[2]
                for kn in knots:
                    k_, v_ = kn[5:].split("=")
                    over = with_entry(T, ver, over, k_, c_[2:], int(c_[:2]), float(v_))
        fit(ver, argv[2], argv[3], argv[4], [float(x) for x in argv[5].split(",")], over)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
