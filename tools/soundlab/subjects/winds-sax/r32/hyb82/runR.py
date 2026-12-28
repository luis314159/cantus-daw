"""hyb82 control R: a real take through the same analysis-resynthesis (nothing changed).
Strict = partial tracks of the split's harmonic part + the split's residual; full = the same
with the residual taken as x - hh (identical to the take by construction).

    python -I runR.py alto 61 mf tinysol-alto
"""
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29/hyb82")
import json  # noqa: E402

import numpy as np  # noqa: E402

import hyblib as H  # noqa: E402

g, midi, dyn, st = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4]
refs = json.loads(H.Path("F:/projects/winds-analysis/refs.json").read_text(encoding="utf-8"))
r = [r for r in refs if r["group"] == g and r["midi"] == midi and r["dyn"] == dyn and r["set"] == st
     and r["ok"] and r["art"] != "vib"][0]
m0 = json.loads((H.Path("F:/projects/winds-analysis/cache") / (r["key"] + ".json")).read_text(encoding="utf-8"))
x = H.read_note(H.Path("F:/projects/cantus-refs") / r["path"])
A = H.analyse(x, midi)
t_on, t_end, a, b, sa, sb = A["win"]
s = slice(int(a * H.SR), int(b * H.SR))
e = A["h"] - A["hh"]
strict = A["hh"] + A["r_strict"]
fid = {"take": r["path"], "art": r["art"], "K": A["K"], "bw": A["bw"],
       "hh_snr_steady_db": float(10 * np.log10(np.sum(A["h"][s] ** 2) / np.sum(e[s] ** 2))),
       "strict_snr_db": float(10 * np.log10(np.sum(x ** 2) / np.sum((x - strict) ** 2))),
       "strict_err_re_noise_db": float(10 * np.log10(np.sum((x - strict) ** 2) / np.sum(A["r_strict"] ** 2))),
       "full_max_abs_diff": float(np.max(np.abs(x - (A["hh"] + A["r"]))))}
print(fid, flush=True)
m = H.deep.measure(strict, midi)
sv = m0.get("sv")
vib = bool(sv and sv.get("fm_cents") and sv["fm_cents"] >= H.sep.VIB_CENTS)
f0 = H.sep.features(m0, {}, vib)
f1 = H.sep.features(m, {}, vib)
fc3, l0 = H.third_oct(x, a, b)
_, l1 = H.third_oct(strict, a, b)
lv = l0 > l0.max() - 60
out = {"fid": fid, "vib": vib, "take": {k: (None if not np.isfinite(v) else v) for k, v in f0.items()},
       "strict": {k: (None if not np.isfinite(v) else v) for k, v in f1.items()},
       "cents": float(1200 * np.log2(m["f_med"] / m0["f_med"])),
       "third_max_abs": float(np.max(np.abs(l1 - l0)[lv])), "third_mean": float(np.mean((l1 - l0)[lv]))}
for k in H.KEYF:
    print(f"  {k:14s} take {f0.get(k, np.nan):8.3f}  strict {f1.get(k, np.nan):8.3f}")
print("cents", out["cents"], "third max", out["third_max_abs"])
(H.W / "res").mkdir(exist_ok=True)
(H.W / "res" / f"R-{g}-{midi}-{dyn}-{st}.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
