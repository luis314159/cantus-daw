"""The saxophone's ratio test (`../winds-sax/deep.py`, `deep_figs.paired`: model-to-real distance
over real-to-real distance, feature by feature) on W2's instruments, and the radiation's
calibration in the ear's domain (`deep.calibrate_excitation`'s method), for `docs/winds/w2.md`.

    python -I deep_w2.py refs <inst>                              # the matched references (cached)
    python -I deep_w2.py models <inst> --models clarinet:v1,clarinet:v2   # render and measure
    python -I deep_w2.py steps <inst> [--held iowa-clarinet]      # every version's ratio table
    python -I deep_w2.py calibrate-ex <inst> --from clarinet:v3 --to v4 [--sets a,b] [--per-class]

The measuring is `deep.measure`, unchanged (every reading of the saxophone's analysis); the
pairing is `deep_figs.paired`, with its sets set to the instrument's. The null is real against
real: two takes of **different sets** at the same note and dynamic class; a model's ratio is
its median |model - take| over that null. `--held` names the sets the calibration never saw:
the held-out table measures the model against them only (the null stays every set's).

Renders go to `<OUT>/renders/<model>/<inst>-<midi>-<dyn>.wav` (`listener_w2.judge` reads the
same files); measurements to `<OUT>/cache/`.
"""
import json
import os
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402
import deep  # noqa: E402
import deep_figs  # noqa: E402
from soundlab import audio, octave  # noqa: E402

SR = C.SR
DYNS = ("pp", "mf", "ff")
DUR = 2.5


def sets_of(inst):
    return tuple(sorted({e["inst"] for e in C.catalogue(inst)}))


def refs(inst, log=print):
    rows = []
    for e in C.catalogue(inst):
        if e["note"] not in C.INSTRUMENTS[inst]["targets"] or e["art"] == "vib":
            continue
        k = "deep-" + e["path"].replace("/", "_")[-60:] + ("" if not e.get("seg") else f"-{e['seg'][0]}")
        m = C.cached(k, lambda e=e: deep.measure(C.read(e), e["note"]))
        rows.append(({"group": inst, "midi": e["note"], "set": e["inst"], "dyn": e["dyn"], "art": e["art"],
                      "anechoic": e["anechoic"], "path": e["path"], "seg": e.get("seg")}, m))
    log(f"  {inst}: {len(rows)} reference takes at {C.INSTRUMENTS[inst]['targets']}")
    return [(r, m) for r, m in rows if "error" not in m]


def renderer(model):
    """'clarinet:v3' -> fn(midi, dyn, dur) -> (y, info)."""
    name, ver = model.split(":", 1)
    if name == "clarinet":
        import modal_clarinet
        return lambda midi, dyn, dur, **kw: modal_clarinet.render(midi, dyn, dur, version=ver, **kw)
    if name == "flute":
        import jet_flute
        return lambda midi, dyn, dur, **kw: jet_flute.render(midi, dyn, dur, version=ver, **kw)
    if name == "trombone":
        import lip_trombone
        return lambda midi, dyn, dur, **kw: lip_trombone.tb_render(midi, dyn, dur, version=ver, **kw)
    if name in ("oboe", "bassoon"):
        import modal_reeds
        return lambda midi, dyn, dur, **kw: modal_reeds.render(name, midi, dyn, dur, version=ver, **kw)
    raise KeyError(model)


def tag(model):
    return model.replace(":", "-")


def models(inst, names, log=print):
    rows = []
    for model in names:
        fn = None
        for midi in C.INSTRUMENTS[inst]["targets"]:
            for dyn in DYNS:
                p = C.OUT / "renders" / tag(model) / f"{inst}-{midi}-{dyn}.wav"

                def go(midi=midi, dyn=dyn, p=p):
                    nonlocal fn
                    fn = fn or renderer(model)
                    y, info = fn(midi, dyn, DUR)
                    y = np.asarray(y, float)
                    p.parent.mkdir(parents=True, exist_ok=True)
                    audio.write(p, (0.5 * y / (np.max(np.abs(y)) or 1.0))[:, None], SR)
                    m = deep.measure(y, midi)
                    m["info"] = C.jl({k: v for k, v in info.items() if not isinstance(v, (np.ndarray, list))})
                    ok, f0, oe = octave.sounds_at(y, SR, C.midi_hz(midi))
                    m["octave"] = {"sounds": ok, "shs_f0": round(f0, 2), "odd_even_db": round(oe, 2)}
                    return m
                m = C.cached(f"model-{tag(model)}-{inst}-{midi}-{dyn}", go)
                rows.append(({"group": inst, "midi": midi, "set": model, "dyn": dyn, "art": "model",
                              "wav": str(p)}, m))
                log(f"  {model} {midi} {dyn}: {'error ' + m['error'] if 'error' in m else ('ok' if sounds(m, inst, model, midi, dyn) else 'DOES NOT SOUND ITS NOTE')}")
    return rows


def sounds(m, inst, model, midi, dyn):
    """Whether a model's render sounds its note. Round 34 (w2-brass.md 34.1): for the trombone,
    reader 2 (`C.sounds_at2`): reader 1 (`deep.sounds`) read the octave above F2 ff's weak
    fundamental, and the ladder left F2 ff out on most seeds. A reader-1 pass is a reader-2 pass;
    a reader-1 failure is read again from the saved render once and the verdict kept in the cache
    (`reader2`): the render's tuning (lip found, within 3 cents) and the note heard throughout the
    held note and on 0.3-1.3 s."""
    if deep.sounds(m):
        return True
    if inst != "trombone":
        return False
    if "reader2" in m:
        return bool(m["reader2"]["sounds"])
    w = C.OUT / "renders" / tag(model) / f"{inst}-{midi}-{dyn}.wav"
    if not w.exists():
        return False
    import lip_trombone
    y = audio.read(w, SR, channels=1)[0][:, 0]
    f = C.midi_hz(midi)
    inf = m.get("info") or {}
    thr = C.sounds_throughout2(y, SR, f, lip_trombone.S.PRE + DUR)
    at = C.sounds_at2(y, SR, f)
    ok = bool(inf.get("lip_cents") is not None and inf.get("cents") is not None and abs(inf["cents"]) < 3.0
              and thr[0] and at[0])
    m["reader2"] = {"sounds": ok, "throughout_f0": round(thr[1], 2), "at_f0": round(at[1], 2)}
    p = C.OUT / "cache" / f"model-{tag(model)}-{inst}-{midi}-{dyn}.json"
    if p.exists():
        p.write_text(json.dumps(C.jl(m)), encoding="utf-8")
    return ok


def load_models(inst, model):
    rows = []
    for midi in C.INSTRUMENTS[inst]["targets"]:
        for dyn in DYNS:
            p = C.OUT / "cache" / f"model-{tag(model)}-{inst}-{midi}-{dyn}.json"
            if p.exists():
                m = json.loads(p.read_text(encoding="utf-8"))
                if "error" not in m and sounds(m, inst, model, midi, dyn):
                    rows.append(({"group": inst, "midi": midi, "set": model, "dyn": dyn, "art": "model",
                                  "wav": str(C.OUT / "renders" / tag(model) / f"{inst}-{midi}-{dyn}.wav")}, m))
    return rows


def ranked(inst, rows, model, judge_sets):
    deep_figs.ALL_SETS = sets_of(inst)
    deep_figs.REF_SETS = judge_sets
    return deep_figs.paired(rows, model)


def steps(inst, names, held=None, log=print):
    """Each version's ratio table, side by side; held = the sets the calibration never saw."""
    R = refs(inst, lambda *a: None)
    out = {}
    for which, judge_sets in (("all", sets_of(inst)), ("held", tuple(held) if held else None)):
        if judge_sets is None:
            continue
        tabs = {}
        for model in names:
            M = load_models(inst, model)
            if not M:
                continue
            tabs[model] = {d["key"]: d for d in ranked(inst, R + M, model, judge_sets)}
        out[which] = tabs
    lines = []
    for which, tabs in out.items():
        if not tabs:
            continue
        keys = sorted({k for t in tabs.values() for k in t}, key=lambda k: -max(t.get(k, {}).get("ratio", 0) for t in tabs.values()))
        lines += [f"{inst}: ratio = median |model - take| / median |take - take of another set| ({'every set' if which == 'all' else 'judged against ' + ','.join(held)})",
                  f"{'feature':44s} " + " ".join(f"{m.split(':')[1]:>6s}" for m in tabs)]
        for k in keys:
            lab = next(t[k]["label"] for t in tabs.values() if k in t)
            lines.append(f"{lab[:44]:44s} " + " ".join(f"{tabs[m][k]['ratio']:6.2f}" if k in tabs[m] else "     -" for m in tabs))
        lines.append(f"{'median ratio':44s} " + " ".join(f"{np.median([d['ratio'] for d in t.values()]):6.2f}" for t in tabs.values()))
        lines.append(f"{'features over 1.5':44s} " + " ".join(f"{sum(d['ratio'] > 1.5 for d in t.values()):6d}" for t in tabs.values()))
        lines.append(f"{'renders that sound their note':44s} " + " ".join(f"{len(load_models(inst, m)):6d}" for m in tabs))
        lines.append("")
    txt = "\n".join(lines)
    (C.OUT / f"steps-{inst}.txt").write_text(txt, encoding="utf-8")
    (C.OUT / f"steps-{inst}.json").write_text(json.dumps(C.jl(out), indent=1), encoding="utf-8")
    log(txt)
    return out


def exc_cached(key, load, fc):
    p = C.OUT / "cache" / f"ex3-{key}.json"
    if p.exists():
        return np.array(json.loads(p.read_text(encoding="utf-8")))
    v = deep.exc_pattern(load(), fc)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(v.tolist()), encoding="utf-8")
    return v


def calibrate_ex(inst, model, to, cal_sets, per_class=False, min_pairs=6, out_file=None, log=print):
    """`deep.calibrate_excitation`'s method: minus the median over the calibration sets of each
    set's median (model - take) excitation difference per third of an octave, the model's
    renders that do not sound their note left out; smoothed over three bands, faded to 0 dB an
    octave beyond the data, added to the curve the model had, clipped to +-18 dB. Per dynamic
    class where the class has `min_pairs` pairs."""
    edges = 2 ** np.arange(np.log2(100), np.log2(12000), 1 / 3)
    fc = np.sqrt(edges[:-1] * edges[1:])
    refs_ = defaultdict(list)
    for e in C.catalogue(inst):
        if e["note"] in C.INSTRUMENTS[inst]["targets"] and e["art"] != "vib" and e["inst"] in cal_sets:
            k = "deep-" + e["path"].replace("/", "_")[-60:] + ("" if not e.get("seg") else f"-{e['seg'][0]}")
            refs_[(e["note"], C.DCLASS[e["dyn"]])].append((e["inst"], exc_cached(k, lambda e=e: C.read(e), fc)))
    if inst in ("oboe", "bassoon"):         # the double reeds' curves: `modal_reeds_eq-<inst>-<v>.json`
        import modal_reeds
        prev_name = modal_reeds.params(inst, model.split(":")[1]).get("reed_eq")
        eq_file = lambda v: HERE / f"modal_reeds_eq-{inst}-{v}.json"  # noqa: E731
    else:
        import modal_clarinet as MC
        prev_name = MC.params(model.split(":")[1]).get("cl_eq")
        eq_file = lambda v: HERE / f"modal_clarinet_eq-{v}.json"  # noqa: E731
    old = json.loads(eq_file(prev_name).read_text(encoding="utf-8")) if prev_name else None
    per = defaultdict(list)
    cls = defaultdict(lambda: defaultdict(list))
    lo_f = min(C.midi_hz(m) for m in C.INSTRUMENTS[inst]["targets"])
    for r, m in load_models(inst, model):
        v = exc_cached(f"model-{tag(model)}-{inst}-{r['midi']}-{r['dyn']}", lambda r=r: audio.read(r["wav"], SR, channels=1)[0][:, 0], fc)
        for s, rv in refs_.get((r["midi"], C.DCLASS[r["dyn"]]), []):
            per[s].append(v - rv)
            cls[C.DCLASS[r["dyn"]]][s].append(v - rv)

    def curve(pp, prev):
        d = -np.median([np.median(np.array(v), axis=0) for v in pp.values()], axis=0)
        j = np.arange(len(d))
        i0 = int(np.searchsorted(fc, lo_f))          # under the lowest fundamental: no data
        d[:i0] = d[i0]
        far = np.clip(i0 - j, 0, None)
        d = d * np.clip(1.0 - far / 3.0, 0.0, 1.0)
        d = np.convolve(np.pad(d, 1, mode="edge"), np.ones(3) / 3, mode="valid")
        return d, np.clip(d + prev, -18, 18)
    prev = np.interp(np.log2(fc), np.log2(old["fc"]), old["db"]) if old else 0.0
    d, db = curve(per, prev)
    res = {"fc": [round(float(v), 2) for v in fc], "db": [round(float(v), 2) for v in db], "from": model,
           "domain": "excitation", "sets": sorted(per), "how": "deep_w2.calibrate_ex"}
    log("change " + " ".join(f"{f:.0f}:{v:+.1f}" for f, v in zip(fc, d)))
    if per_class:
        res["by_class"], res["pairs"] = {}, {}
        for c, pc in sorted(cls.items()):
            n = sum(len(v) for v in pc.values())
            res["pairs"][c] = n
            if n < min_pairs:
                continue
            obc = (old or {}).get("by_class") or {}
            pcp = np.interp(np.log2(fc), np.log2(old["fc"]), obc[c]) if c in obc else prev
            dc_, dbc = curve(pc, pcp)
            res["by_class"][c] = [round(float(v), 2) for v in dbc]
            log(f"{c} ({n} pairs) change " + " ".join(f"{f:.0f}:{v:+.1f}" for f, v in zip(fc, dc_)))
    (out_file or eq_file(to)).write_text(json.dumps(res, indent=1), encoding="utf-8")
    return res


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    cmd, inst = argv[0], argv[1]
    if cmd == "refs":
        refs(inst)
        return 0
    if cmd == "models":
        models(inst, argv[argv.index("--models") + 1].split(","))
        return 0
    if cmd == "steps":
        held = argv[argv.index("--held") + 1].split(",") if "--held" in argv else None
        names = argv[argv.index("--models") + 1].split(",") if "--models" in argv else \
            sorted({p.name.split("-")[0] + ":" + p.name.split("-")[1] for p in (C.OUT / "renders").glob(f"{inst}-*")})
        steps(inst, names, held)
        return 0
    if cmd == "calibrate-ex":
        sets = argv[argv.index("--sets") + 1].split(",") if "--sets" in argv else list(sets_of(inst))
        calibrate_ex(inst, argv[argv.index("--from") + 1], argv[argv.index("--to") + 1], sets, "--per-class" in argv)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
