"""Round 30 (`docs/winds/w2-brass.md` section 30): what the seed moves, and the judgement on several seeds.

    python -I tb_seed30.py compare v74 v74s        # per feature and cell: how far each version is from the TinySOL takes
    python -I tb_seed30.py why 41 ff v74 3.4        # tb_render's verdict on one render (ok, cents, sounds throughout)
    python -I tb_seed30.py seeds v74,v78,v86 0,7919,15401,23003 [--held tinysol-trombone]   # the paired multi-seed ladder

`compare` reads the cached measures (W2_OUT/cache/model-trombone-<ver>-...json, written by
`deep_w2.py models`): per ladder feature (deep_figs.FEATURES) and cell, the median |model - take|
over the TinySOL takes, in units of the feature's null (median |take - take| between sets); the
features' TinySOL ratios for both versions; the cells and features that move most; each cell's
regime (lip scale, slide, closed share, f0, odd/even).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402

DYNS = ("pp", "mf", "ff")


def cached_model(ver, midi, dyn):
    p = C.OUT / "cache" / f"model-trombone-{ver}-trombone-{midi}-{dyn}.json"
    return json.loads(p.read_text(encoding="utf-8")) if p.exists() else None


def compare(a, b):
    import deep_w2 as D
    import deep_figs as F
    R = D.refs("trombone", lambda *x: None)
    F.ALL_SETS = D.sets_of("trombone")
    F.REF_SETS = ("tinysol-trombone",)
    tabs = {}
    for v in (a, b):
        M = D.load_models("trombone", f"trombone:{v}")
        tabs[v] = {d["key"]: d for d in F.paired(R + M, f"trombone:{v}")}
    keys = sorted(tabs[a], key=lambda k: -abs(tabs[b].get(k, {}).get("ratio", 0) - tabs[a][k]["ratio"]))
    print(f"TinySOL ratio per feature, {a} -> {b} (largest change first):")
    for k in keys:
        if k in tabs[b]:
            print(f"  {tabs[a][k]['label'][:44]:44s} {tabs[a][k]['ratio']:5.2f} -> {tabs[b][k]['ratio']:5.2f}")
    print(f"  median {np.median([d['ratio'] for d in tabs[a].values()]):.2f} -> {np.median([d['ratio'] for d in tabs[b].values()]):.2f}")
    null = {k: d["null"] for k, d in tabs[a].items()}
    moves = []
    for key, label, unit, reader, room in F.FEATURES:
        if key not in null or null[key] <= 0:
            continue
        for midi in C.INSTRUMENTS["trombone"]["targets"]:
            for dyn in DYNS:
                takes = [reader(m) for r, m in R if r["set"] == "tinysol-trombone" and r["midi"] == midi
                         and F.DCLASS.get(r["dyn"], "mid") == F.DCLASS.get(dyn, "mid")]
                takes = [t for t in takes if np.isfinite(t)]
                ma, mb = cached_model(a, midi, dyn), cached_model(b, midi, dyn)
                if not takes or ma is None or mb is None:
                    continue
                va, vb = reader(ma), reader(mb)
                if not (np.isfinite(va) and np.isfinite(vb)):
                    continue
                da = np.median([abs(va - t) for t in takes]) / null[key]
                db = np.median([abs(vb - t) for t in takes]) / null[key]
                moves.append((abs(db - da), label, f"{midi}-{dyn}", va, vb, float(np.median(takes)), da, db))
    moves.sort(key=lambda r: -r[0])
    print(f"\nthe cells and features that move most ({a} -> {b}; value, take's median; distance in nulls):")
    for mv, label, cell, va, vb, tk, da, db in moves[:25]:
        print(f"  {label[:38]:38s} {cell:6s} {va:9.3f} -> {vb:9.3f}  take {tk:9.3f}  |  {da:5.2f} -> {db:5.2f} nulls")
    print(f"\neach cell's regime ({a} | {b}): lip scale, slide cents, closed share, shs f0, odd/even dB")
    for midi in C.INSTRUMENTS["trombone"]["targets"]:
        for dyn in DYNS:
            rows = []
            for v in (a, b):
                m = cached_model(v, midi, dyn) or {}
                i, o = m.get("info", {}), m.get("octave", {})
                rows.append(f"{i.get('lip_scale', np.nan):6.3f} {i.get('slide_cents', np.nan):+7.1f} {i.get('closed', np.nan):5.2f}"
                            f" {o.get('shs_f0', np.nan):7.2f} {o.get('odd_even_db', np.nan):+6.2f} {'ok' if i.get('ok') else 'NOT OK'}")
            print(f"  {midi}-{dyn:2s}  " + "  |  ".join(rows))


def why(midi, dyn, ver, dur):
    import lip_trombone as LT
    from soundlab import octave
    import baselines
    y, info = LT.tb_render(midi, dyn, dur, version=ver)
    f = C.midi_hz(midi)
    print({k: info.get(k) for k in ("ok", "cents", "sounds_at_note", "shs_f0", "vari_cents", "lip_scale", "slide_cents")})
    y = np.asarray(y, float)
    for a in np.arange(0.1, LT.S.PRE + dur, 0.4):     # the pitch and the fundamental's share per 0.4 s
        seg = y[int(a * C.SR):int((a + 0.4) * C.SR)]
        if len(seg) < int(0.2 * C.SR):
            break
        fm = baselines.pitch_of(seg, f)
        ok, f0, oe = octave.sounds_at(seg, C.SR, f)
        print(f"  {a:4.1f}-{a + 0.4:4.1f} s: pitch {1200 * np.log2(fm / f) if fm else float('nan'):+7.1f} cents, sounds at the note {ok}, shs f0 {f0:.2f}")


SAME_AS_V74 = {   # the cells where a version renders v74's samples, by construction (30.0 amended)
    "v78": lambda midi, dyn: dyn == "pp" or (dyn == "ff" and midi <= 55) or (dyn == "mf" and (midi <= 50 or midi == 70)),
    "v86": lambda midi, dyn: not (dyn == "pp" and midi in (46, 50, 55, 60)),
    "v88": lambda midi, dyn: not (midi == 41 and dyn in ("ff", "pp")),     # round 31: F2 ff and pp only
    "v88h": lambda midi, dyn: not (midi == 41 and dyn == "ff"),
    # round 33: v89 at F2 mf, B-flat 2 mf and pp; v90 everywhere but F2 ff and pp; v91 at G3 pp
    "v89": lambda midi, dyn: (midi, dyn) not in ((41, "mf"), (46, "mf"), (46, "pp")),
    "v90": lambda midi, dyn: (midi, dyn) in ((41, "ff"), (41, "pp")),
    "v91": lambda midi, dyn: (midi, dyn) != (55, "pp"),
}


def same_as_v74(v, midi, dyn):
    """By construction, from the table above or, for a start splice on v74 whose overrides are
    knot dicts, where the dynamic has no override or the note is outside every knot range."""
    if v in SAME_AS_V74:
        return SAME_AS_V74[v](midi, dyn)
    import lip_trombone as LT
    p = LT.TB_VERSIONS[v]
    sp = p.get("start_splice")
    if not sp or sp.get("base") != "v74" or any(k not in ("start_splice",) and LT.TB_VERSIONS["v74"].get(k) != p[k] for k in p):
        return False
    ov = (sp.get("over") or {}).get(dyn) or {}
    return all(isinstance(kn, dict) and kn and not min(kn) <= midi <= max(kn) for kn in ov.values())


def prep(k, versions=("v78", "v86")):
    """v74r<k>'s cached measure and render copied to each version's r<k> name where it renders v74's
    samples (deep_w2 then renders only the cells that differ)."""
    import shutil
    n = 0
    for v in versions:
        for midi in C.INSTRUMENTS["trombone"]["targets"]:
            for dyn in DYNS:
                if not same_as_v74(v, midi, dyn):
                    continue
                src = C.OUT / "cache" / f"model-trombone-{'v74r' + str(k) if k else 'v74'}-trombone-{midi}-{dyn}.json"
                dst = C.OUT / "cache" / f"model-trombone-{v + 'r' + str(k) if k else v}-trombone-{midi}-{dyn}.json"
                if src.exists() and not dst.exists():
                    shutil.copyfile(src, dst)
                    n += 1
                ws = C.OUT / "renders" / f"trombone-{'v74r' + str(k) if k else 'v74'}" / f"trombone-{midi}-{dyn}.wav"
                wd = C.OUT / "renders" / f"trombone-{v + 'r' + str(k) if k else v}" / f"trombone-{midi}-{dyn}.wav"
                if ws.exists() and not wd.exists():
                    wd.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(ws, wd)
    print(f"seed {k}: {n} cells copied from v74r{k}")


def check_same(k=1, pairs=(("v78", (50, "ff")), ("v86", (41, "pp")))):
    """The construction checked once: a version's r<k> rendered at a cell it shares with v74r<k>."""
    import lip_trombone as LT
    for v, (midi, dyn) in pairs:
        a = LT.tb_render(midi, dyn, 2.5, version=f"v74r{k}")[0]
        b = LT.tb_render(midi, dyn, 2.5, version=f"{v}r{k}")[0]
        print(f"  {v}r{k} at {midi}-{dyn} against v74r{k}: {'IDENTICAL' if np.array_equal(np.asarray(a), np.asarray(b)) else 'DIFFERENT'}", flush=True)


def ladder(names, held):
    import deep_w2 as D
    out = D.steps("trombone", [f"trombone:{n}" for n in names], held=(held,), log=lambda *a: None)
    res = {}
    for n in names:
        t = out.get("held", {}).get(f"trombone:{n}")
        if not t:
            continue
        r = [d["ratio"] for d in t.values()]
        res[n] = {"median": float(np.median(r)), "over": int(sum(x > 1.5 for x in r)),
                  "build": float(t["build"]["ratio"]) if "build" in t else float("nan"),
                  "sound": len(D.load_models("trombone", f"trombone:{n}"))}
    return res


def table(versions, ks, out, base=None):
    """The paired multi-seed table: per seed and held set, each version's median, count and partials
    2-5; the differences from v74 paired by seed, their mean, sd and the 95 % interval. Round 34:
    `base` (env TB_LADDER_BASE) pairs against another version instead (v95 against v93)."""
    base = base or os.environ.get("TB_LADDER_BASE", "v74")
    p = out / "seeds30.json"
    allr = json.loads(p.read_text()) if p.exists() else {}
    for held in ("tinysol-trombone", "iowa-trombone"):
        for k in ks:
            key = f"{held}|{k}"
            names = [f"{v}r{k}" if k else v for v in [base] + list(versions)]
            if key in allr and all(n in allr[key] for n in names):
                continue
            allr[key] = dict(allr.get(key) or {}, **ladder(names, held))
            p.write_text(json.dumps(allr, indent=1))
    from scipy import stats
    for held in ("tinysol-trombone", "iowa-trombone"):
        print(f"\n== judged against {held}")
        k0 = [k for k in ks if k == 0]
        kj = [k for k in ks if k != 0]
        for v in [base] + list(versions):
            row = []
            for k in ks:
                r = allr[f"{held}|{k}"].get(f"{v}r{k}" if k else v)
                row.append(f"{r['median']:.2f} ({r['over']}) p2-5 {r['build']:.2f}" if r else "   -   ")
            print(f"  {v:5s} " + "  |  ".join(f"seed {k}: {s}" for k, s in zip(ks, row)))
        for v in versions:
            for what in ("median", "over", "build"):
                d = []
                for k in kj:
                    r = allr[f"{held}|{k}"]
                    a, b = r.get(f"{v}r{k}"), r.get(f"{base}r{k}")
                    if a and b:
                        d.append(a[what] - b[what])
                if len(d) >= 2:
                    d = np.array(d, float)
                    m, s = float(d.mean()), float(d.std(ddof=1))
                    h = float(stats.t.ppf(0.975, len(d) - 1) * s / np.sqrt(len(d)))
                    print(f"  {v} - {base}, {what:6s}: paired mean {m:+.3f}, sd {s:.3f}, 95 % [{m - h:+.3f}, {m + h:+.3f}] over {len(d)} seeds"
                          + ("  (established)" if (m - h > 0 or m + h < 0) else "  (not separable)"))
        for what in ("median",):
            v74s = [allr[f"{held}|{k}"].get(f"v74r{k}", {}).get(what) for k in kj]
            v74s = np.array([x for x in v74s if x is not None], float)
            if len(v74s) >= 2:
                print(f"  v74 alone over the seeds: median ratio mean {v74s.mean():.3f}, sd {v74s.std(ddof=1):.3f}"
                      + (f"; the original seed {allr[f'{held}|0']['v74']['median']:.2f}" if k0 and allr.get(f"{held}|0", {}).get("v74") else ""))


def main(argv):
    if argv and argv[0] == "prep":
        prep(int(argv[1]), tuple(argv[2].split(",")) if len(argv) > 2 else ("v78", "v86"))
        return 0
    if argv and argv[0] == "check":
        if len(argv) > 2:     # check 1 v87:50-ff,v87:70-mf
            check_same(int(argv[1]), [(u.split(":")[0], (int(u.split(":")[1].split("-")[0]), u.split("-")[1])) for u in argv[2].split(",")])
        else:
            check_same(int(argv[1]) if len(argv) > 1 else 1)
        return 0
    if argv and argv[0] == "table":     # python -I tb_seed30.py table v78,v86 0,1,2,3,4
        out = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
        table(argv[1].split(","), [int(u) for u in argv[2].split(",")], out)
        return 0
    if argv and argv[0] == "compare":
        compare(argv[1], argv[2])
        return 0
    if argv and argv[0] == "why":
        why(int(argv[1]), argv[2], argv[3], float(argv[4]))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
