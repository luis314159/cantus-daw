"""Round 31 step 2: the loud start's steepening let in later (a time ramp on `steep_amount`).

  python -I tb_attack31.py spread                     # the real takes' own spread of the start, per loud cell
  python -I tb_attack31.py ramp v74 60-ff 0.25 60,100,140   # a0 = 0.25 at the tongue, 1 at T ms (three T)

`spread`: for every real trombone take of the cell (TinySOL, Iowa and the semitone either side,
the listener's cell), the centroid re held at 30 / 60 / 100 ms and the attack's peak (the course
`tb_attack29.course`, the peak `signature.sig`), and their range. `ramp`: v74 with the steepened
part scaled by a raised cosine from a0 at the tongue to 1 at T ms, spliced in through
`start_splice` (its crossfade starting at max(120 ms, T)); the readings of `tb_attack30`.
"""
from __future__ import annotations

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
import tb_attack30 as B  # noqa: E402

SR = C.SR
OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
CELLS = [(55, "ff"), (60, "ff"), (65, "ff"), (70, "ff"), (65, "mf")]


def spread(cells=CELLS):
    import listener_w2 as L
    out = {}
    for midi, dyn in cells:
        cls = {v: k for k, v in L.MODEL_DYN.items()}[dyn]
        rows = []
        for e in sorted(L.cells("trombone").get((midi, cls), []), key=lambda e: (e["note"], e["inst"], e["dyn"])):
            f0 = C.midi_hz(e["note"]) * 2 ** (e["cents"] / 1200)
            x = C.read(e).astype(float)
            c = A.course(x, f0)
            rows.append({"take": f"{e['inst']} {e['note']} {e['dyn']}", "same_note": e["note"] == midi,
                         "cen": [c[i][2] for i in (3, 6, 10)], "loud": [c[i][1] for i in (3, 6, 10)],
                         "peak": B.peak_db(x, e["note"])})
        out[f"{midi}-{dyn}"] = rows
        print(f"{midi}-{dyn}: centroid re held at 30 / 60 / 100 ms (ERB), loudness at 100 ms (dB), the attack's peak (dB)", flush=True)
        for r in rows:
            print(f"  {r['take']:28s}{'' if r['same_note'] else ' (neighbour)':12s} cen {r['cen'][0]:+5.2f} {r['cen'][1]:+5.2f} {r['cen'][2]:+5.2f}"
                  f"  loud100 {r['loud'][2]:+5.1f}  peak {r['peak']:+5.1f}", flush=True)
        c100 = [r["cen"][2] for r in rows]
        pk = [r["peak"] for r in rows]
        print(f"  spread: centroid at 100 ms {min(c100):+.2f} to {max(c100):+.2f} ERB; peak {min(pk):+.1f} to {max(pk):+.1f} dB", flush=True)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "spread31.json").write_text(json.dumps(C.jl(out)))
    return out


def ramp_spec(a0, T):
    return {"steep_ramp": (float(a0), float(T))}


def ramp(ver, midi, dyn, a0, Ts, tag="ramp31"):
    """v74 with the ramp in the start, per T: the readings of `tb_attack30.readings` plus `same`."""
    import lip_trombone as LT
    import tb_swap26 as W
    p = OUT / f"{tag}-{midi}-{dyn}.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    e = W.take(midi, dyn, ("tinysol-trombone",))
    f = C.midi_hz(midi)
    xr = C.read(e).astype(float)
    tk = A.course(xr, f)
    if "take" not in res:
        tr = B.readings(xr, xr, midi, tk)
        tr["att"] = 0.0
        res["take"] = tr
    base = None
    seed = LT.S._seed(midi, dyn)
    keys = [ver] + [f"a0={a0} T={T:g}" for T in Ts]
    for key, T in zip(keys, [None] + list(Ts)):
        if key in res:
            continue
        if base is None:
            base = LT.tb_render(midi, dyn, W.DUR, version=ver)
        if T is None:
            y, ok, same = base[0], bool(base[1].get("ok")), True
        else:
            t0 = max(0.12, T / 1000.0)
            sp = {"base": ver, "t0": t0, "t1": t0 + 0.03, "over": {dyn: ramp_spec(a0, T)}}
            y, info = LT._spliced_render(midi, dyn, W.DUR, True, seed, sp, base_render=base)
            ok = bool(info.get("variant_ok", True))
            n1 = int((LT.S.PRE + t0 + 0.03) * SR)
            same = bool(np.array_equal(np.asarray(y)[n1:], np.asarray(base[0])[n1:]))
        r = B.readings(y, xr, midi, tk)
        r.update(ok=ok, same=same)
        res[key] = r
        p.write_text(json.dumps(C.jl(res)))
    print(f"{midi}-{dyn} ({e['path']}):", flush=True)
    B.show("take", res["take"], take=True)
    for key in keys:
        B.show(key[:10] if key == ver else key, res[key])
    return res


def attseeds(va, vb, cells, ks):
    """31.0's (d) and (e) from the stored renders: per cell and seed, the attack distance to the
    TinySOL take and the centroid re held at 100 ms; (d) the summed distance vb - va paired by
    seed with its 95 % interval; (e) per cell, |centroid - take's| for each, mean over the seeds."""
    import soundfile as sf
    import tb_swap26 as W
    from scipy import stats
    R = C.OUT / "renders"
    nm = lambda v, k: f"{v}r{k}" if k else v  # noqa: E731
    att_d, far = [], {}
    rows = {}
    for midi, dyn in cells:
        e = W.take(midi, dyn, ("tinysol-trombone",))
        f = C.midi_hz(midi)
        xr = C.read(e).astype(float)
        c_take = A.course(xr, f)[10][2]
        rows[(midi, dyn)] = []
        for k in ks:
            r = {}
            for v in (va, vb):
                y, _ = sf.read(str(R / f"trombone-{nm(v, k)}" / f"trombone-{midi}-{dyn}.wav"))
                y = np.asarray(y, float)
                y = y.mean(axis=1) if y.ndim > 1 else y
                r[v] = (A.att(xr, y, f), A.course(y, f)[10][2])
            rows[(midi, dyn)].append(r)
            print(f"{midi}-{dyn} seed {k}: att {va} {r[va][0]:5.2f} {vb} {r[vb][0]:5.2f}  cen100 {va} {r[va][1]:+5.2f} {vb} {r[vb][1]:+5.2f} take {c_take:+5.2f}", flush=True)
        far[(midi, dyn)] = (float(np.mean([abs(r[va][1] - c_take) for r in rows[(midi, dyn)]])),
                            float(np.mean([abs(r[vb][1] - c_take) for r in rows[(midi, dyn)]])))
    d = np.array([[rows[c][i][vb][0] - rows[c][i][va][0] for i in range(len(ks))] for c in rows]).sum(axis=0)
    m, s = float(d.mean()), float(d.std(ddof=1)) if len(d) > 1 else 0.0
    h = float(stats.t.ppf(0.975, len(d) - 1) * s / np.sqrt(len(d))) if len(d) > 1 else float("nan")
    print(f"(d) att summed over the cells, {vb} - {va} per seed: {np.round(d, 2).tolist()}; mean {m:+.2f}, 95 % [{m - h:+.2f}, {m + h:+.2f}]"
          + ("  (separably better)" if m + h < 0 else "  (not separably better)"))
    for c, (a, b) in far.items():
        print(f"(e) {c[0]}-{c[1]}: centroid at 100 ms off the take by {a:.2f} ERB ({va}) and {b:.2f} ({vb})" + ("" if b <= a else "  <- a cost"))
    return d, far


def main(argv):
    if argv and argv[0] == "attseeds":   # attseeds v74 v88 41-ff,41-pp 1,2,3,4
        cells = [(int(c.split("-")[0]), c.split("-")[1]) for c in argv[3].split(",")]
        attseeds(argv[1], argv[2], cells, [int(u) for u in argv[4].split(",")])
        return 0
    if argv and argv[0] == "spread":
        spread()
        return 0
    if argv and argv[0] == "ramp":
        midi, dyn = int(argv[2].split("-")[0]), argv[2].split("-")[1]
        ramp(argv[1], midi, dyn, float(argv[3]), [float(u) for u in argv[4].split(",")])
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
