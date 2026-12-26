"""hyb82 run: one v64 note -> control (0), strict control, hybrids a, b, c, all; calibrated on
quick readings, verified by deep.measure + sep81's features. Writes wav/<tag>/*.wav and
res/<tag>.json.

    python -I run.py alto 61 mf
"""
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29/hyb82")
import json  # noqa: E402
import time  # noqa: E402

import numpy as np  # noqa: E402

import hyblib as H  # noqa: E402

g, midi, dyn = sys.argv[1], int(sys.argv[2]), sys.argv[3]
tag = f"{g}-{midi}-{dyn}"
seed = 1000 * midi + H.DYN_I[dyn]
OUT = H.W / "wav" / tag
OUT.mkdir(parents=True, exist_ok=True)
(H.W / "res").mkdir(exist_ok=True)
T0 = time.time()


def log(*a):
    print(f"[{tag} {time.time() - T0:6.0f}s]", *a, flush=True)


def nz(v):
    return None if v is None or not np.isfinite(v) else float(v)


x = H.read_note(H.RENDERS / f"modal-v64-{g}-{midi}-{dyn}.wav")
A = H.analyse(x, midi)
P = H.pool(g, midi, dyn)
v64m = json.loads((H.Path("C:/projects/winds-archive/rust-work/r30/deep/cache") / f"model-modal-v64-{tag}.json").read_text())
PF = P["feats"]
t_on, t_end, a, b, sa, sb = A["win"]
s = slice(int(a * H.SR), int(b * H.SR))
e = A["h"] - A["hh"]
fid = {"hh_snr_steady_db": float(10 * np.log10(np.sum(A["h"][s] ** 2) / np.sum(e[s] ** 2))),
       "hh_snr_whole_db": float(10 * np.log10(np.sum(A["h"] ** 2) / np.sum(e ** 2))),
       "control0_max_abs_diff": float(np.max(np.abs(x - (A["hh"] + A["r"])))), "K": A["K"], "bw": A["bw"]}
strict = A["hh"] + A["r_strict"]
fid["strict_snr_db"] = float(10 * np.log10(np.sum(x ** 2) / np.sum((x - strict) ** 2)))
fid["strict_err_re_noise_db"] = float(10 * np.log10(np.sum((x - strict) ** 2) / np.sum(A["r_strict"] ** 2)))
log("fidelity", fid)
q0 = H.quick(x, midi)
log("q0", {k: round(float(v), 3) for k, v in q0.items() if np.ndim(v) == 0})

# ---------------------------------------------------------------- (a) AM
rt = max(PF["coh_am_r"], 0.05)
P1, P2 = PF["psd_l_1"], PF["psd_l_2"]


def pw(u, v):
    return 10 * np.log10(10 ** (u / 10) + 10 ** (v / 10))


pmt, pm0 = pw(P1, P2), pw(q0["psd_l_1"], q0["psd_l_2"])
if pmt < pm0:
    rho, b1, b2 = float(1 - 10 ** ((pmt - pm0) / 20)), 0.0, 0.0
else:
    rho = 0.0
    b1 = float(np.sqrt(max(10 ** (P1 / 10) - 10 ** (q0["psd_l_1"] / 10), 0.0)))
    b2 = float(np.sqrt(max(10 ** (P2 / 10) - 10 ** (q0["psd_l_2"] / 10), 0.0)))
alpha = 1.0
hist_a = []
for it in range(7):
    G = H.edit_am(A, P, alpha, rho, b1, b2, seed, Vam=v64m['fluct']['am_db'])
    y = H.synth_h(A, gain=G) + A["r"]
    q = H.quick(y, midi, ("am",))
    pm = pw(q["psd_l_1"], q["psd_l_2"])
    hist_a.append({"alpha": alpha, "rho": rho, "b1": b1, "b2": b2, "r": q["coh_am_r"], "pc1": q["coh_am_pc1"],
                   "psd_l_1": q["psd_l_1"], "psd_l_2": q["psd_l_2"], "psd_l_13": pm})
    log("a", hist_a[-1])
    if abs(q["coh_am_r"] - rt) < 0.04 and abs(pm - pmt) < 1.0:
        break
    rn = min(max(q["coh_am_r"], 0.01), 0.995)
    alpha = float(np.clip(alpha * np.sqrt((1 / rt - 1) / (1 / rn - 1)), alpha / 4, alpha * 4))
    e = pmt - pm
    if rho > 0 or (b1 == 0 and b2 == 0 and e < 0):
        rho = float(np.clip(1 - (1 - rho) * 10 ** (e / 20), 0.0, 1.0))
    else:
        b1 = float(np.sqrt(max(b1 ** 2 + 10 ** (P1 / 10) - 10 ** (q["psd_l_1"] / 10), 0.0)))
        b2 = float(np.sqrt(max(b2 ** 2 + 10 ** (P2 / 10) - 10 ** (q["psd_l_2"] / 10), 0.0)))
G_a = G
y_a = y

# ---------------------------------------------------------------- (b) phase churn
Rt, Ft = PF["relphase"], PF["coh_fm_pc1"]
V = np.array(q0["spread"], float)
s0 = 10 ** (q0["relphase"] / 20)
lam, gam = 1.0, 0.3
hist_b = []
prev = None
for it in range(7):
    D = H.edit_phase(A, P, V, lam, gam, seed)
    y = H.synth_h(A, dphase=D) + A["r"]
    q = H.quick(y, midi, ("ph",))
    hist_b.append({"lam": lam, "gam": gam, "relphase": q["relphase"], "coh_fm_pc1": q["coh_fm_pc1"],
                   "coh_fm_r": q["coh_fm_r"], "jitter": q["jitter"],
                   "cents": float(1200 * np.log2(q["f_med"] / q0["f_med"]))})
    log("b", hist_b[-1])
    ok_r = abs(q["relphase"] - Rt) < 1.5
    ok_f = abs(q["coh_fm_pc1"] - Ft) < 0.04 or (Ft > q0["coh_fm_pc1"] and gam == 0)
    if ok_r and ok_f:
        break
    sn, st = 10 ** (q["relphase"] / 20), 10 ** (Rt / 20)
    lam = float(np.clip(lam * np.sqrt(max(st ** 2 - s0 ** 2, 1e-8) / max(sn ** 2 - s0 ** 2, 1e-8)), lam / 4, lam * 4))
    pc = q["coh_fm_pc1"]
    if prev is not None and abs(pc - prev[1]) > 1e-3 and abs(gam - prev[0]) > 1e-3:
        gn = gam + (Ft - pc) * (gam - prev[0]) / (pc - prev[1])
    else:
        gn = gam + (0.3 if pc > Ft else -0.2)
    prev = (gam, pc)
    gam = float(np.clip(gn, 0.0, 1.0))
D_b = D
y_b = y

# ---------------------------------------------------------------- (c) noise colour and gate
fc = np.asarray(q0["ns_fc"], float)
nt = np.asarray(P["ns_db"], float)
ACT = fc >= 225.0          # sep81's instrument bands; under 225 Hz the residual is the room's
GMAX = 20.0                # no band turned up or down by more than this (a band ruled by a partial's leakage cannot follow)
gdb = np.where(ACT & np.isfinite(nt) & np.isfinite(q0["ns_db"]), nt - q0["ns_db"], 0.0)
gdb = np.clip(gdb, -GMAX, GMAX)
Lt, L0 = PF["lock_share"], q0["lock_share"]
kap = H.kappa_for(max(Lt - L0, 0.0) / max(1 - L0, 1e-3)) if Lt > L0 else 0.0
a_h = float(np.angle(np.fft.rfft(A["sp"]["H"].mean(axis=0))[1]))
psi = float(2 * np.pi * P["locked_phase"] - a_h) if np.isfinite(P["locked_phase"]) else 0.0
hist_c = []
prevk = None
best = None
for it in range(6):
    rc_ = H.edit_noise(A, fc, gdb, kap, psi)
    y = A["hh"] + rc_
    q = H.quick(y, midi, ("noise",))
    dd = nt - q["ns_db"]
    band = ACT & (fc <= 16000) & np.isfinite(dd) & (np.abs(gdb) < GMAX - 0.01)
    h = {"kappa": kap, "lock_share": q["lock_share"], "lock_phase": q["lock_phase"], "nhr": q["nhr"],
         "max_ns_err": float(np.max(np.abs(dd[band]))), "med_ns_err": float(np.median(np.abs(dd[band]))),
         "n_clamped": int(np.sum(ACT & (np.abs(gdb) >= GMAX - 0.01))), "colour_db": gdb.tolist()}
    hist_c.append(h)
    log("c", {k: v for k, v in h.items() if k != "colour_db"})
    score = abs(q["lock_share"] - Lt) / 0.03 + h["med_ns_err"] + 0.2 * h["max_ns_err"]
    if best is None or score < best[0]:
        best = (score, rc_, y, h)
    ok_l = (abs(q["lock_share"] - Lt) < 0.03) or (kap == 0 and q["lock_share"] >= Lt)
    if ok_l and h["max_ns_err"] < 1.0:
        break
    gdb = np.clip(gdb + np.where(ACT & np.isfinite(dd), dd, 0.0), -GMAX, GMAX)
    L = q["lock_share"]
    if Lt > L0 or kap > 0:
        if prevk is not None and abs(L - prevk[1]) > 0.01 and abs(kap - prevk[0]) > 1e-3:
            kn = kap + (Lt - L) * (kap - prevk[0]) / (L - prevk[1])
            kn = float(np.clip(kn, 0.5 * kap, 1.5 * kap + 0.1))
        else:
            kn = kap * (1.0 + 0.5 * np.clip((Lt - L) / max(Lt, 0.05), -0.8, 0.8)) + (0.1 if L < Lt else 0.0)
        prevk = (kap, L)
        kap = float(np.clip(kn, 0.0, 8.0))
_, r_c, y_c, hbest = best
hist_c.append({"chosen": {k: v for k, v in hbest.items()}})

# ---------------------------------------------------------------- all, and the verification
y_all = H.synth_h(A, gain=G_a, dphase=D_b) + r_c
vers = {"control0": x, "strict0": strict, "a": y_a, "b": y_b, "c": y_c, "all": y_all}
for k, v in vers.items():
    H.audio.write(OUT / f"{k}.wav", v * 0.5, H.SR)          # half scale: no clipping; pages re-level
res = {"tag": tag, "pool": {"sets": P["sets"], "held_sets": P["held_sets"], "feats": {k: nz(v) for k, v in PF.items()},
                            "locked_phase": nz(P["locked_phase"]), "spread": [nz(u) for u in P["spread"]],
                            "ns_db": [nz(u) for u in P["ns_db"]]},
       "fidelity": fid, "params": {"a": hist_a[-1], "b": hist_b[-1], "c": {**hbest, "psi": psi}},
       "calib": {"a": hist_a, "b": hist_b, "c": hist_c}, "feats": {"v64": {k: nz(v) for k, v in H.feats_of(v64m).items()}},
       "f_med": {"v64": v64m["f_med"]}, "spread": {}, "ns_db": {}, "third": {}, "level_db": {}}
fc3, ref3 = H.third_oct(x, a, b)
res["third"]["fc"] = fc3.tolist()
res["third"]["control0"] = ref3.tolist()
for k, v in vers.items():
    m = H.deep.measure(v, midi)
    ft = H.feats_of(m)
    res["feats"][k] = {kk: nz(vv) for kk, vv in ft.items()}
    res["f_med"][k] = m["f_med"]
    res["spread"][k] = (m.get("relphase") or {}).get("spread")
    res["ns_db"][k] = (m.get("noise_spec") or {}).get("db")
    pk = float(np.max(np.abs(v)))
    res["level_db"][k] = [None if u is None else u + 20 * np.log10(pk) for u in m.get("level_db")]   # on the common scale
    res.setdefault("snr_db", {})[k] = m.get("snr_db")
    res.setdefault("peak", {})[k] = pk
    _, l3 = H.third_oct(v, a, b)
    res["third"][k] = l3.tolist()
    log("measured", k, {f: round(ft.get(f, np.nan), 3) for f in ("coh_am_r", "coh_am_pc1", "psd_l_1", "psd_l_2", "relphase",
                                                                 "coh_fm_pc1", "jitter", "lock_share", "nhr", "ns_250_500", "ns_4k_8k")})
(H.W / "res" / f"{tag}.json").write_text(json.dumps(res, indent=1), encoding="utf-8")
log("done")
