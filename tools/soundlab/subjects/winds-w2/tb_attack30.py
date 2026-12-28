"""Round 30 (`docs/winds/w2-brass.md` section 30): the loud attack on v74.

    python -I tb_attack30.py rank v74 [41-ff,...] [--out DIR]       # step 1: start-only suspects at the loud cells
    python -I tb_attack30.py fit v74 41-ff <param> <v1,v2,v3>       # step 2: one start-only knot, three values

Each suspect (or value) is spliced into the version's render (`start_splice`: the variant's first
120 ms crossfaded into the version's by 150 ms, the held note the version's bit for bit). Per
variant, against the TinySOL take: the loudness and centroid re held at 30 / 60 / 100 ms of the
course (t 0 = 20 ms before the onset) and their excess over the take (mean over 30-100 ms), the
attack's peak over the steady level (`signature.sig`), the attack distance (`att`, round 26's raw
reading) and partials 2-5 after the fundamental (ms, the median of `t20` over partials 2-5, as
the ladder reads it). A json per cell (`<out>/rank30-<cell>.json`), written as each variant ends.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402
import tb_attack29 as A  # noqa: E402

SR = C.SR
OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
CELLS = [(41, "ff"), (46, "ff"), (50, "ff"), (55, "ff"), (60, "ff"), (65, "ff"), (70, "ff"), (65, "mf")]
SUSPECTS = (("overshoot", lambda d: {"overshoot": {"pp": 1.2, "mf": 1.2, "ff": 0.5, d: 0.0}}),
            ("t_tongue", lambda d: {"t_tongue": 0.03}),
            ("gap", lambda d: {"tongue_gap": 0.0}),
            ("press", lambda d: {"press_follow": 0.0}),
            ("steep", lambda d: {"steep_off": True}),
            ("noise", lambda d: {"noise": 0.0}),
            ("settle", lambda d: {"settle": (0.5, 80.0)}))


def build_ms(y, midi):
    import deep
    import deep_figs as F
    m = deep.measure(np.asarray(y, float), midi)
    t20 = (m.get("attack") or {}).get("t20", [np.nan] * 6)
    v = np.array(t20[1:5], float)
    v = v[np.isfinite(v)]
    return float(np.median(v)) if len(v) else float("nan")


def peak_db(y, midi):
    import signature
    return float(signature.sig(np.asarray(y, float), C.midi_hz(midi))["atk_peak"])


def readings(y, xr, midi, tk):
    f = C.midi_hz(midi)
    c = A.course(y, f)
    idx = range(3, 11)                  # 30-100 ms of the course
    return {"loud": [c[i][1] for i in (3, 6, 10)], "cen": [c[i][2] for i in (3, 6, 10)],
            "loud_ex": float(np.mean([c[i][1] - tk[i][1] for i in idx])),
            "cen_ex": float(np.mean([c[i][2] - tk[i][2] for i in idx])),
            "peak": peak_db(y, midi), "att": A.att(xr, y, f), "build": build_ms(y, midi)}


def show(key, r, take=False):
    s = (f"  {key:10s} loud {r['loud'][0]:+5.1f} {r['loud'][1]:+5.1f} {r['loud'][2]:+5.1f} dB  cen {r['cen'][0]:+5.2f} {r['cen'][1]:+5.2f} {r['cen'][2]:+5.2f} ERB"
         f"  peak {r['peak']:+5.1f} dB  build {r['build']:5.1f} ms")
    if not take:
        s += f"  | excess loud {r['loud_ex']:+5.2f} cen {r['cen_ex']:+5.2f}  att {r['att']:5.2f}"
        if "same" in r:
            s += f"  | sounds {r['ok']} same {r['same']}"
    print(s, flush=True)


def variants_cell(ver, midi, dyn, specs, out, tag):
    """specs: [(key, overrides)]; the json `<out>/<tag>-<midi>-<dyn>.json` keeps every reading."""
    import lip_trombone as LT
    import tb_swap26 as W
    p = out / f"{tag}-{midi}-{dyn}.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    e = W.take(midi, dyn, ("tinysol-trombone",))
    f = C.midi_hz(midi)
    xr = C.read(e).astype(float)
    tk = A.course(xr, f)
    if "take" not in res:
        tr = readings(xr, xr, midi, tk)
        tr["att"] = 0.0
        res["take"] = tr
        p.write_text(json.dumps(C.jl(res)))
    base = None
    seed = LT.S._seed(midi, dyn)
    n1 = int((LT.S.PRE + 0.15) * SR)
    for key, ov in [(ver, None)] + list(specs):
        if key in res:
            continue
        if base is None:
            base = LT.tb_render(midi, dyn, W.DUR, version=ver)
        if ov is None:
            y, ok, same = base[0], bool(base[1].get("ok")), True
        else:
            y, info = LT._spliced_render(midi, dyn, W.DUR, True, seed,
                                         {"base": ver, "over": {dyn: ov}}, base_render=base)
            ok = bool(info.get("variant_ok", True))
            same = bool(np.array_equal(np.asarray(y)[n1:], np.asarray(base[0])[n1:]))
        r = readings(y, xr, midi, tk)
        r.update(ok=ok, same=same)
        res[key] = r
        p.write_text(json.dumps(C.jl(res)))
    print(f"{midi}-{dyn} ({e['path']}): loudness / centroid re held at 30 / 60 / 100 ms, the attack's peak, partials 2-5 after the fundamental", flush=True)
    show("take", res["take"], take=True)
    for key in [ver] + [k for k, _ in specs]:
        show(key, res[key])
    return res


def main(argv):
    out = OUT
    if "--out" in argv:
        i = argv.index("--out")
        out = Path(argv[i + 1])
        argv = argv[:i] + argv[i + 2:]
    out.mkdir(parents=True, exist_ok=True)
    if argv and argv[0] == "rank":
        cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2 else CELLS)
        for midi, dyn in cells:
            variants_cell(argv[1], midi, dyn, [(k, fn(dyn)) for k, fn in SUSPECTS], out, "rank30")
        return 0
    if argv and argv[0] == "fit":
        import ast
        midi, dyn = int(argv[2].split("-")[0]), argv[2].split("-")[1]
        param = argv[3]
        vals = [ast.literal_eval(u) for u in argv[4].split(";")] if ";" in argv[4] else [float(u) for u in argv[4].split(",")]
        res = variants_cell(argv[1], midi, dyn, [(f"{param}={v}", {param: v}) for v in vals], out, f"fit30-{param}")
        keys = [f"{param}={v}" for v in vals]
        ok = [k for k in keys if res[k]["build"] <= max(res[argv[1]]["build"], res["take"]["build"]) + 5.0]
        best = min(ok, key=lambda k: res[k]["att"]) if ok else None
        print(f"  -> {best} (the best of three on att that passes the partials 2-5 gate)", flush=True)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
