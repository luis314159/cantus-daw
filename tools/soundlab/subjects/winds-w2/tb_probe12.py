"""Round 12 (`docs/winds/w2-brass.md` section 12): the model's pressure transfer function under
playing, measured as Beauchamp measured a played trombone (Second Vienna Talk 2010, "In search
of a source/filter model for brass instruments", Figs. 7-12 and Table 1): per harmonic k of the
steady note, T(k f1) = P_out(k f1) / P_in(k f1), the radiated pressure over the mouthpiece
pressure, in dB. Printed per cell at fixed frequencies (interpolated between harmonics in log f,
never extrapolated) with the features the paper's curves give:

  lo      T(1000) - T(250), dB: the rise below the bell's cutoff (the paper's Table 1, B-flat 1
          mf: -30 dB at 116 Hz to +6 at 812, about 13 dB per octave; the swept sine of Fig. 1
          about 11), the same for every dynamic below cutoff
  spread  at 2500 Hz, ff - pp and mf - pp (Figs. 8-12: ff - pp 22-27 dB, mf - pp 9-17)
  fall    T(4500) - max T(800..2500) per dynamic (Figs. 8-12: pp -13 to -27, mf -15 to -20,
          ff -3 to -5: the loud curve stays flat above cutoff, the soft one falls)
  pm_kPa  the mouthpiece pressure's steady peak in kPa (the forward wave's Pa scale times the
          mouthpiece wave; Gilbert & Petiot 1997 via Campbell & Myers 2023 Fig. 2: about
          +15 / -20 kPa at ff)
  bands   T's mean over the harmonics in 2-3 kHz and 4-5 kHz less its mean in 0.7-1.3 kHz, per
          dynamic, the whole sound and its linear part alone (`lin`); REF is the paper's Figs. 8-12
          read by eye (+-3 dB). The point values above are jagged (T jumps 10 dB between
          neighbouring harmonics where the mouthpiece has a minimum): the bands are what to read

`fit` renders each cell once (the steepening is post hoc on the mouthpiece wave, so it and the
linear part's low-pass are redone offline from the cached pm and linear part) and searches the
low-pass knee, the steepening's gain per dynamic and its exponent in f against REF.

    python -I tb_probe12.py v27 46 53 58 60 65 70        # one version, its notes, 3 dynamics each
    python -I tb_probe12.py v52 46 65 'steep_gain={"pp": 1, "mf": 2, "ff": 1}'   # with overrides (JSON)
    python -I tb_probe12.py fit v27 46 53 58 65 knee=1000,1400 gain=0.5,1,2 exp=0,0.5   # the grid
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import lip_trombone as T  # noqa: E402

FREQS = (250.0, 500.0, 1000.0, 1500.0, 2500.0, 3500.0, 4500.0)
DYNS = ("pp", "mf", "ff")


def harmonics(x, sr, f0, kmax):
    """Amplitude (linear) of harmonics 1..kmax of x by a Hann-windowed FFT's peak near k f0."""
    n = len(x)
    X = np.abs(np.fft.rfft(x * np.hanning(n)))
    fr = np.fft.rfftfreq(n, 1.0 / sr)
    out = []
    for k in range(1, kmax + 1):
        sel = (fr > (k - 0.3) * f0) & (fr < (k + 0.3) * f0)
        out.append(float(X[sel].max()) if np.any(sel) else 0.0)
    return np.array(out)


def transfer(midi, dyn, version, dur=1.6, **over):
    from scipy import signal
    y, info = T.tb_render(midi, dyn, dur=dur, version=version, _debug=True, **over)
    p = dict(T.tb_params(version), **over)
    if "y_lin" not in info:
        return None
    out = info["y_lin"] + info["y_add"]
    v = T.voice(midi, p.get("geo", "v1"), p.get("cup_v"))
    if p.get("bell_dir"):
        out = signal.fftconvolve(out, T.bell_fir(v.bore.r[-1], p.get("bell_dir"), p.get("bell_axis", 0.0)), "same")
    sr = T.SR
    pm = info["pm"]
    a, b = int((T.S.PRE + 0.5) * sr), int((T.S.PRE + dur - 0.1) * sr)
    f0 = 440.0 * 2 ** ((midi - 69) / 12)
    # the played f0 from the mouthpiece's spectrum
    X = np.abs(np.fft.rfft(pm[a:b] * np.hanning(b - a)))
    fr = np.fft.rfftfreq(b - a, 1.0 / sr)
    sel = (fr > 0.8 * f0) & (fr < 1.25 * f0)
    f0 = float(fr[sel][np.argmax(X[sel])])
    kmax = int(5200 // f0)
    hi = harmonics(pm[a:b], sr, f0, kmax)
    ho = harmonics(out[a:b], sr, f0, kmax)
    lin = info["y_lin"]
    if p.get("bell_dir"):
        lin = signal.fftconvolve(lin, T.bell_fir(v.bore.r[-1], p.get("bell_dir"), p.get("bell_axis", 0.0)), "same")
    hl = harmonics(lin[a:b], sr, f0, kmax)
    ok = (hi > hi.max() * 1e-5) & (ho > 0)
    fk = f0 * np.arange(1, kmax + 1)
    tdb = np.where(ok, 20 * np.log10(np.maximum(ho, 1e-30) / np.maximum(hi, 1e-30)), np.nan)
    fwd = signal.fftconvolve(pm, v.g_fwd)[:len(pm)]
    pref = float(np.max(np.abs(info["pf"][a:b])) / (np.max(np.abs(fwd[a:b])) or 1.0))
    pm_pa = pm[a:b] * pref
    tlin = np.where(ok, 20 * np.log10(np.maximum(hl, 1e-30) / np.maximum(hi, 1e-30)), np.nan)
    return {"f0": f0, "fk": fk.tolist(), "tdb": tdb.tolist(), "tlin": tlin.tolist(),
            "pm_kpa": [float(np.max(pm_pa)) / 1e3, float(np.min(pm_pa)) / 1e3],
            "in_db": (20 * np.log10(np.maximum(hi, 1e-30))).tolist(),
            "out_db": (20 * np.log10(np.maximum(ho, 1e-30))).tolist()}


def at(r, f):
    fk, t = np.array(r["fk"]), np.array(r["tdb"])
    m = np.isfinite(t)
    fk, t = fk[m], t[m]
    if len(fk) < 2 or f < fk[0] or f > fk[-1]:
        return float("nan")
    return float(np.interp(np.log(f), np.log(fk), t))


BANDS = ((700.0, 1300.0), (2000.0, 3000.0), (4000.0, 5000.0))
# Beauchamp 2010 Figs. 8-12 read by eye (+-3 dB), band means relative to the 700-1300 Hz band:
# (B2 - B1, B3 - B1) per dynamic, his B-flat 2, F3, B-flat 3, D4, F4 averaged; the ranges in brackets
REF = {"pp": ((-10.0, -7, -12), (-15.0, -9, -20)), "mf": ((6.0, 4, 10), (-7.0, -4, -10)),
       "ff": ((14.0, 12, 16), (15.0, 11, 18))}


def band(r, lo, hi, key="tdb"):
    fk, t = np.array(r["fk"]), np.array(r[key])
    m = (fk >= lo) & (fk <= hi) & np.isfinite(t)
    return float(np.mean(t[m])) if np.any(m) else float("nan")


def fit_cells(version, notes, cache):
    """Round 12: the lip's renders once per cell (the steepening is post hoc on the mouthpiece
    wave, so it and the linear part's low-pass can be redone offline): pm, the linear radiated
    part, the forward wave's Pa scale, saved to `cache` (npz)."""
    cells = {}
    for m in notes:
        for d in DYNS:
            f_ = Path(cache) / f"fit-{version}-{m}-{d}.npz"
            if not f_.exists():
                y, info = T.tb_render(m, d, dur=1.6, version=version, _debug=True)
                p = T.tb_params(version)
                v = T.voice(m, p.get("geo", "v1"), p.get("cup_v"))
                from scipy import signal
                fwd = signal.fftconvolve(info["pm"], v.g_fwd)[:len(info["pm"])]
                a, b = int((T.S.PRE + 0.5) * T.SR), int((T.S.PRE + 1.5) * T.SR)
                pref = float(np.max(np.abs(info["pf"][a:b])) / (np.max(np.abs(fwd[a:b])) or 1.0))
                np.savez(f_, pm=info["pm"], y_lin=info["y_lin"], pref=pref)
            z = np.load(f_)
            cells[(m, d)] = (z["pm"], z["y_lin"], float(z["pref"]))
    return cells


def fit_eval(version, cells, knee, order, gains, gexp, lp_all=False):
    """Band features (B2 - B1, B3 - B1) per cell with the linear part low-passed at (knee, order)
    and the steepening at the version's scale x gains[dyn] x (f / 196)^gexp."""
    from scipy import signal
    p = T.tb_params(version)
    out = {}
    for (m, d), (pm, y_lin, pref) in cells.items():
        v = T.voice(m, p.get("geo", "v1"), p.get("cup_v"))
        lin = y_lin
        if knee and not lp_all:
            lin = signal.sosfilt(signal.butter(int(order), knee / (T.SR / 2), output="sos"), y_lin)
        p_ref = pref * gains[d] * (v.f / 196.0) ** gexp
        pf = signal.fftconvolve(pm, v.g_fwd)[:len(pm)] * p_ref
        d_ = T.steepen_split(pf, T.SR, v.bore, p["beta"], int(p["steep_split"]), p.get("steep_loss", 1.0)) / p_ref
        L = v.bore.L_steep
        d_ = np.interp(np.arange(len(d_)) - L / T.C * T.SR, np.arange(len(d_)), d_, left=0.0)
        y_add = signal.fftconvolve(d_, v.ir_p)[:len(d_)]
        tot = lin + y_add
        if knee and lp_all:     # the low-pass on the whole radiated sound, the steepened part too
            tot = signal.sosfilt(signal.butter(int(order), knee / (T.SR / 2), output="sos"), tot)
        if p.get("bell_dir"):
            bf = T.bell_fir(v.bore.r[-1], p.get("bell_dir"), p.get("bell_axis", 0.0))
            tot = signal.fftconvolve(tot, bf, "same")
        a, b = int((T.S.PRE + 0.5) * T.SR), int((T.S.PRE + 1.5) * T.SR)
        f0 = 440.0 * 2 ** ((m - 69) / 12)
        kmax = int(5200 // f0)
        hi = harmonics(pm[a:b], T.SR, f0, kmax)
        ho = harmonics(tot[a:b], T.SR, f0, kmax)
        r = {"fk": (f0 * np.arange(1, kmax + 1)).tolist(),
             "tdb": (20 * np.log10(np.maximum(ho, 1e-30) / np.maximum(hi, 1e-30))).tolist()}
        bb = [band(r, *B) for B in BANDS]
        out[(m, d)] = (bb[1] - bb[0], bb[2] - bb[0], float(np.max(np.abs(pm[a:b]))) * p_ref / 1e3)
    return out


def fit_main(argv):
    """fit <version> <notes...> knee=a,b,c gain=a,b,c exp=a,b,c: the grid, the best gain per
    dynamic for each (knee, exp), sorted by the summed squared distance to REF."""
    version = argv[0]
    notes = [int(a) for a in argv[1:] if "=" not in a]
    kv = {a.split("=")[0]: [float(x) for x in a.split("=")[1].split(",")] for a in argv[1:] if "=" in a}
    import w2common as C
    cells = fit_cells(version, notes, C.OUT)
    rows = []
    for knee in kv.get("knee", [0.0]):
        for gexp in kv.get("exp", [0.0]):
            tot, best = 0.0, {}
            for d in DYNS:
                sub = {k: c for k, c in cells.items() if k[1] == d}
                bd = None
                for g in kv.get("gain", [1.0]):
                    ev = fit_eval(version, sub, knee, int(kv.get("order", [2])[0]), {d: g}, gexp,
                                  bool(kv.get("all", [0])[0]))
                    err = sum((x2 - REF[d][0][0]) ** 2 + (x3 - REF[d][1][0]) ** 2 for x2, x3, _ in ev.values())
                    if bd is None or err < bd[0]:
                        bd = (err, g, ev)
                best[d] = bd
                tot += bd[0]
            rows.append((tot, knee, gexp, best))
            print(f"knee {knee:6.0f} exp {gexp:+.2f}: err {tot:7.0f}  " + "  ".join(
                f"{d} g {best[d][1]:.2f} ({best[d][0]:.0f})" for d in DYNS), flush=True)
    rows.sort(key=lambda r: r[0])
    tot, knee, gexp, best = rows[0]
    print(f"best: knee {knee:.0f} exp {gexp:+.2f} gains " + ", ".join(f"{d} {best[d][1]:.2f}" for d in DYNS))
    for d in DYNS:
        for (m, _), (x2, x3, kpa) in sorted(best[d][2].items()):
            print(f"  {m:3d} {d}: B2-B1 {x2:+5.1f} B3-B1 {x3:+5.1f}   (ref {REF[d][0][0]:+.0f} / {REF[d][1][0]:+.0f})"
                  f"  forward-scale mouthpiece peak {kpa:.1f} kPa")
    return 0


def main(argv):
    if argv and argv[0] == "fit":
        return fit_main(argv[1:])
    if len(argv) < 2:
        print(__doc__)
        return 2
    version = argv[0]
    over = {a.split("=", 1)[0]: json.loads(a.split("=", 1)[1]) for a in argv[1:] if "=" in a}
    if isinstance(over.get("lin_lp"), list):
        over["lin_lp"] = tuple(over["lin_lp"])
    notes = [int(a) for a in argv[1:] if "=" not in a]
    tag = version + ("+" + ",".join(f"{k}={json.dumps(v)}" for k, v in over.items()) if over else "")
    res = {}
    for m in notes:
        for d in DYNS:
            r = transfer(m, d, version, **over)
            res[f"{m}-{d}"] = r
            if r is None:
                print(f"{version} {m} {d}: no steepening, no debug", flush=True)
                continue
            vals = " ".join(f"{at(r, f):6.1f}" for f in FREQS)
            print(f"{tag} {m:3d} {d}: f0 {r['f0']:6.1f}  T@{'/'.join(str(int(f)) for f in FREQS)}: {vals}"
                  f"  pm {r['pm_kpa'][0]:+.1f}/{r['pm_kpa'][1]:+.1f} kPa", flush=True)
    print("features (Beauchamp 2010: lo 11-15 dB/oct; spread@2500 ff-pp 22-27, mf-pp 9-17; "
          "fall pp -13..-27, mf -15..-20, ff -3..-5)")
    for m in notes:
        rs = {d: res.get(f"{m}-{d}") for d in DYNS}
        if any(r is None for r in rs.values()):
            continue
        lo = {d: (at(r, 1000) - at(r, 250)) / 2.0 for d, r in rs.items()}
        sp = {d: at(rs[d], 2500) - at(rs["pp"], 2500) for d in ("mf", "ff")}
        fall = {}
        for d, r in rs.items():
            pk = np.nanmax([at(r, f) for f in (800, 1000, 1250, 1500, 2000, 2500)])
            fall[d] = at(r, 4500) - pk
        bb = {d: [band(r, *B) for B in BANDS] for d, r in rs.items()}
        bl = {d: [band(r, *B, key="tlin") for B in BANDS] for d, r in rs.items()}
        print(f"{tag} {m:3d}: bands B2-B1 / B3-B1 " + "  ".join(
            f"{d} {bb[d][1] - bb[d][0]:+5.1f}/{bb[d][2] - bb[d][0]:+5.1f} (lin {bl[d][2] - bl[d][0]:+5.1f})" for d in DYNS)
            + "   ref " + "  ".join(f"{d} {REF[d][0][0]:+.0f}/{REF[d][1][0]:+.0f}" for d in DYNS), flush=True)
        print(f"{tag} {m:3d}: lo/oct pp {lo['pp']:5.1f} mf {lo['mf']:5.1f} ff {lo['ff']:5.1f} | "
              f"spread mf-pp {sp['mf']:5.1f} ff-pp {sp['ff']:5.1f} | "
              f"fall pp {fall['pp']:6.1f} mf {fall['mf']:6.1f} ff {fall['ff']:6.1f}", flush=True)
    import w2common as C
    path = C.OUT / f"tb-transfer-{version}-{'-'.join(map(str, notes))}{'-over' if over else ''}.json"
    path.write_text(json.dumps(res))
    print("written", path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
