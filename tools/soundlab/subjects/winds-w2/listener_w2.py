"""The artificial listener (`soundlab/battery.py`, the saxophone's, used as it is) extended to
W2's eight instruments and **calibrated on real against real** (`docs/winds/w2.md` section 3).

    python -I listener_w2.py calibrate [--only clarinet]   # every gate and reading, real vs real
    python -I listener_w2.py judge <model> [--only clarinet] [--out <txt>]   # a model's renders

**The calibration.** In every cell (instrument, target note, dynamic class) with takes from at
least two sets, each take in turn plays "the model" against the others, the first of them a
take of **another set** (the pair the listener would hear: two physical instruments). A gate that
fires on a real take is a false alarm: its rate per instrument says whether the saxophone's
threshold generalises. Each gate's raw margin is kept too (AIR: dB over every take; GRAIN: the
level's 2-20 Hz motion over the takes' largest; BLUNT: dB under the pair's and the median's
peak; ATTACK: the rise over the slowest take), and its 95th percentile over the real takes is
the threshold that would fire on one real take in twenty: the calibrated gate. For the
readings, the excess over the null (JNDs, `battery.compare`) of a real take is what "as far as
another real instrument" measures; its 90th percentile per reading is the calibrated bar.

**The judge** reads a model's renders (`<OUT>/renders/<model>/<instrument>-<midi>-<dyn>.wav`)
in the same cells: every gate at the saxophone's thresholds and at the calibrated ones, and the
readings' excess against the real takes' own distribution.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
from soundlab import audio, battery  # noqa: E402

SR = C.SR
DYNS = {"soft": ("pp", "p"), "mid": ("mf",), "loud": ("f", "ff")}
MODEL_DYN = {"soft": "pp", "mid": "mf", "loud": "ff"}
GATES = ("PITCH", "ATTACK", "AIR", "GRAIN", "BLUNT")
WIDEN = 1


def rkey(e):
    import hashlib
    return "bat-" + hashlib.sha256((e["path"] + str(e.get("seg"))).encode()).hexdigest()[:14]


def ref_readings(e):
    f0 = C.midi_hz(e["note"]) * 2 ** (e["cents"] / 1200)
    r = C.cached(rkey(e), lambda: battery.readings(C.read(e), SR, f0, anechoic=e["anechoic"]), sub="battery")
    # a reading the battery could not take (an attack with no peak) is None in the cache;
    # the gates test it with isfinite, so it is NaN here
    return {k: (np.nan if v is None else v) for k, v in r.items()}


def cells(inst):
    """{(note, class): [entries]} at the instrument's target notes, plain takes only (no
    vibrato runs: the models play straight), cells with at least two sets. An instrument with
    two sets only (bassoon and the brass: no Good-sounds) would give two takes a cell, so a
    real take would be judged against one: its cells take the semitone either side too
    (`WIDEN`), which gives each judged take three or more to stand against."""
    sets = {e["inst"] for e in C.catalogue(inst)}
    w = 0 if len(sets) >= 3 else WIDEN
    out = defaultdict(list)
    for e in C.catalogue(inst):
        if e["art"] == "vib":
            continue
        for t in C.INSTRUMENTS[inst]["targets"]:
            if abs(e["note"] - t) <= w:
                for c, ds in DYNS.items():
                    if e["dyn"] in ds:
                        out[(t, c)].append(e)
    return {k: v for k, v in out.items() if len({e["inst"] for e in v}) >= 2}


def sax_thr(k):
    """The saxophone's threshold for a margin (`battery.gates`): W2's calibrated gate is the
    larger of it and the real takes' 95th percentile, never stricter than the saxophone's (an
    instrument with few takes a cell can read a 95th percentile under 0 dB)."""
    if k.startswith("AIR"):
        return 3.0
    return {"GRAIN_ratio": 2.0, "BLUNT_pair": 2.0, "BLUNT_med": 1.0, "ATTACK_ratio": 1.5}.get(k, 0.0)


def margins(model, refs):
    """Each gate's raw margin (over 0 is the direction that fires, before its threshold)."""
    fin = lambda vs: [v for v in vs if v is not None and np.isfinite(v)]  # noqa: E731
    out = {"PITCH": 0.0 if model["_pitch"]["sounds"] else 1.0}
    slow = max(r["rise_ms"] for r in refs)
    out["ATTACK_ratio"] = model["rise_ms"] / max(slow, 1e-3)
    out["ATTACK_ms"] = model["rise_ms"] - slow
    for key in [k for k in model if k.startswith("air ")]:
        rv = fin([r.get(key) for r in refs])
        if rv and model.get(key) is not None and np.isfinite(model[key]):
            out["AIR " + key[4:]] = model[key] - max(rv)
    key = "m:grain, level 2-20 Hz (dB)"
    rv = fin([r.get(key) for r in refs])
    if rv and np.isfinite(model.get(key, np.nan)):
        out["GRAIN_ratio"] = model[key] / max(max(rv), 1e-3)
    key = "atk peak re steady (dB)"
    rv = fin([r.get(key) for r in refs])
    pk = model.get(key)
    if rv and pk is not None and np.isfinite(pk) and np.isfinite(refs[0].get(key, np.nan)):
        out["BLUNT_pair"] = refs[0][key] - pk
        out["BLUNT_med"] = float(np.median(rv)) - pk
    return out


def gate_names(fails):
    return {g for g in GATES if any(x.startswith(g) for x in fails)}


def loo(inst, log=print):
    """Every real take as the model against the rest of its cell: (gates fired, margins, excess
    JNDs per reading), one record per take."""
    recs = []
    for (note, c), es in sorted(cells(inst).items()):
        R = [(e, ref_readings(e)) for e in es]
        R = [(e, r) for e, r in R if "error" not in r]
        for i, (e, r) in enumerate(R):
            if e["note"] != note:       # a widened cell's neighbours stand as references only
                continue
            others = [(e2, r2) for j, (e2, r2) in enumerate(R) if j != i]
            other_sets = [(e2, r2) for e2, r2 in others if e2["inst"] != e["inst"]]
            if not other_sets or len(others) < 2:
                continue
            # the pair's take first: another set's (the listener hears two instruments)
            pair = other_sets[0]
            refs = [pair[1]] + [r2 for e2, r2 in others if e2 is not pair[0]]
            f0 = C.midi_hz(note)
            fails = battery.gates(r, refs, f0)
            rows = battery.compare(r, refs)
            recs.append({"note": note, "class": c, "set": e["inst"], "gates": sorted(gate_names(fails)),
                         "fails": fails, "margins": margins(r, refs),
                         "excess": {k: v[2] - np.nan_to_num(v[3]) for k, v in rows.items()},
                         "excess_pair": {k: v[4] - np.nan_to_num(v[3]) for k, v in rows.items() if np.isfinite(v[4])}})
    log(f"  {inst}: {len(recs)} real takes judged as models in {len(cells(inst))} cells")
    return recs


def pct(v, q):
    v = [u for u in v if u is not None and np.isfinite(u)]
    return float(np.percentile(v, q)) if v else np.nan


def calibrate(only=None, log=print):
    res = {}
    for inst in C.ORDER:
        if only and inst not in only:
            continue
        recs = loo(inst, log)
        if not recs:
            continue
        n = len(recs)
        fire = {g: sum(g in r["gates"] for r in recs) / n for g in GATES}
        mk = sorted({k for r in recs for k in r["margins"]})
        thr = {k: pct([r["margins"].get(k) for r in recs], 95) for k in mk}
        ek = sorted({k for r in recs for k in r["excess"]})
        bar = {k: pct([r["excess"].get(k) for r in recs], 90) for k in ek}
        med_ex = {k: pct([r["excess"].get(k) for r in recs], 50) for k in ek}
        res[inst] = {"n": n, "fire": fire, "margin95": thr, "excess90": bar, "excess50": med_ex,
                     "records": recs}
    (C.OUT / "listener-calibration.json").write_text(json.dumps(C.jl(res), indent=1), encoding="utf-8")
    return res


def table(res):
    L = ["### The saxophone's gates on real takes (false alarms: a real instrument judged as the model)",
         "",
         "| instrument | real takes judged | PITCH | ATTACK | AIR | GRAIN | BLUNT |",
         "|---|---|---|---|---|---|---|"]
    for inst, d in res.items():
        L.append(f"| {inst} | {d['n']} | " + " | ".join(f"{100 * d['fire'][g]:.0f} %" for g in GATES) + " |")
    L += ["", "### Each gate's margin on real takes: the 95th percentile (the calibrated threshold) against the saxophone's",
          "",
          "| instrument | AIR 0.2-1 kHz, dB over every take (sax: 3) | AIR 1-2 | AIR 2-4 | AIR 4-8 | GRAIN, x the takes' largest (sax: 2) | "
          "BLUNT, dB under the pair (sax: 2) | BLUNT, dB under the median (sax: 1) | ATTACK, x the slowest (sax: 1.5) |",
          "|---|---|---|---|---|---|---|---|---|"]
    keys = ("AIR 0.2-1 kHz (dB)", "AIR 1-2 kHz (dB)", "AIR 2-4 kHz (dB)", "AIR 4-8 kHz (dB)", "GRAIN_ratio", "BLUNT_pair", "BLUNT_med", "ATTACK_ratio")
    for inst, d in res.items():
        L.append(f"| {inst} | " + " | ".join("-" if not np.isfinite(d["margin95"].get(k, np.nan)) else f"{d['margin95'][k]:.2f}" for k in keys) + " |")
    ek = ["noise between partials (dB)", "body/bright 200-800 Hz re 1-4 kHz (dB)", "sharp", "N", "rise_ms", "atk peak re steady (dB)",
          "t:atk -20 to -1 dB", "m:grain, level 2-20 Hz (dB)", "m:colour 0.3-2 Hz (dB)", "m:pitch 0.3-2 Hz (cents)",
          "E:body 250-700 Hz", "E:upper-mid 1.5-3 kHz", "h2 re total (dB)", "h3 re total (dB)"]
    L += ["", "### The readings: a real take's excess over the null (JND), median / 90th percentile",
          "",
          "| reading | " + " | ".join(res) + " |", "|---|" + "---|" * len(res)]
    for k in ek:
        L.append(f"| {k} | " + " | ".join(
            f"{d['excess50'].get(k, np.nan):+.1f} / {d['excess90'].get(k, np.nan):+.1f}" for d in res.values()) + " |")
    return L


# ---- judging a model

def fold_octave(m, f, cents=50.0, odd_min=-15.0):
    """Round 34 (w2-brass.md 34.1), the trombone's models: reader 2 on the battery's own reading.
    `octave.sounds_at` read the octave above F2 ff's weak fundamental (on 4 of 6 real takes at E2-F#2
    ff too); a reading of the octave above is the note when the note's odd partials are there."""
    p = m["_pitch"]
    if not p["sounds"] and np.isfinite(p["heard_hz"]) and p["heard_hz"] > 0 \
            and abs(1200 * np.log2(p["heard_hz"] / (2 * f))) < cents and p["odd_even_db"] > odd_min:
        m["_pitch"] = dict(p, sounds=True, heard_hz=p["heard_hz"] / 2, reader1_hz=p["heard_hz"])


def model_path(model, inst, midi, dyn):
    return C.OUT / "renders" / model / f"{inst}-{midi}-{dyn}.wav"


def judge(model, only=None, cal=None, log=print):
    """Every cell's renders (when present) through the gates at both thresholds and the
    readings' excess, against the real takes' 90th percentile."""
    cal = cal or json.loads((C.OUT / "listener-calibration.json").read_text(encoding="utf-8"))
    L = [f"The artificial listener on {model} (gates: the saxophone's thresholds / W2's calibrated ones)", ""]
    summ = {}
    for inst in C.ORDER:
        if only and inst not in only or inst not in cal:
            continue
        cb = cal[inst]
        ex_all, fails_sax, fails_cal, ncell = defaultdict(list), [], [], 0
        for (note, c), es in sorted(cells(inst).items()):
            p = model_path(model, inst, note, MODEL_DYN[c])
            if not p.exists():
                continue
            y = audio.read(p, SR, channels=1)[0][:, 0]
            m = battery.readings(y, SR, C.midi_hz(note), anechoic=any(e["anechoic"] for e in es))
            if inst == "trombone":
                fold_octave(m, C.midi_hz(note))
            # the pair's take: the anechoic one where there is one (M50, M6), else the first
            es2 = sorted(es, key=lambda e: (not e["anechoic"], e["inst"]))
            refs = [ref_readings(e) for e in es2]
            refs = [r for r in refs if "error" not in r]
            ncell += 1
            fs = battery.gates(m, refs, C.midi_hz(note))
            fails_sax += [f"{note} {c}: {x}" for x in fs]
            mg = margins(m, refs)
            for k, v in mg.items():
                thr = cb["margin95"].get(k)
                if k == "PITCH" and v > 0:
                    fails_cal.append(f"{note} {c}: PITCH")
                elif thr is not None and np.isfinite(thr) and k != "PITCH" and k != "ATTACK_ms" and v > max(thr, sax_thr(k)):
                    fails_cal.append(f"{note} {c}: {k} {v:.2f} (real takes' 95th pct {thr:.2f}, the sax's {sax_thr(k):.2f})")
            for k, v in battery.compare(m, refs).items():
                ex_all[k].append(v[2] - np.nan_to_num(v[3]))
        if not ncell:
            continue
        over = []
        for k, vs in ex_all.items():
            b = cb["excess90"].get(k)
            if b is not None and np.isfinite(b):
                over.append((float(np.median(vs)) - b, k, float(np.median(vs)), b))
        over.sort(reverse=True)
        summ[inst] = {"cells": ncell, "fails_sax": fails_sax, "fails_cal": fails_cal, "over": over}
        L += [f"== {inst}: {ncell} cells; {len(fails_sax)} failures at the sax's thresholds, {len(fails_cal)} at W2's"]
        L += [f"  sax  {x}" for x in fails_sax] + [f"  W2   {x}" for x in fails_cal]
        L += ["  readings over the real takes' 90th percentile (model's median excess - the bar, JND):"]
        L += [f"    {k:40s} model {v:+6.1f}  bar {b:+6.1f}  over {o:+6.1f}" for o, k, v, b in over if o > 0]
        L += [""]
    return "\n".join(L) + "\n", summ


def main(argv):
    only = tuple(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    if argv and argv[0] == "calibrate":
        res = calibrate(only)
        txt = "\n".join(table(res)) + "\n"
        (C.OUT / "listener-calibration.md").write_text(txt, encoding="utf-8")
        print(txt)
        return 0
    if argv and argv[0] == "judge":
        txt, _ = judge(argv[1], only)
        out = argv[argv.index("--out") + 1] if "--out" in argv else C.OUT / f"listener-{argv[1]}.txt"
        Path(out).write_text(txt, encoding="utf-8")
        print(txt)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
