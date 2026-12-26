"""hyb82 summary: per note, every version's sep81 features against the real pool, the side
effects (third-octave envelope, partial levels, pitch), and the measure-based distance to the
real pool (the "ear score by measures"). Writes summary.json and summary.txt.
"""
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29/hyb82")
import json  # noqa: E402

import numpy as np  # noqa: E402

import hyblib as H  # noqa: E402

TAGS = ["alto-61-mf", "alto-68-pp", "alto-73-ff", "tenor-50-mf", "tenor-60-ff", "tenor-70-mf"]
V = ["v64", "control0", "strict0", "a", "b", "c", "all"]
GROUPS = {"a": ["coh_am_r", "coh_am_pc1", "psd_l_1", "psd_l_2"],
          "b": ["relphase", "coh_fm_r", "coh_fm_pc1"],
          "c": ["ns_250_500", "ns_630_1250", "ns_1600_3150", "ns_4k_8k", "ns_10k_16k", "nhr", "lock_share"]}
GUARD = ["am_lo_1", "am_hi_1", "fm_1", "fm_2", "jitter", "shimmer", "crest", "centroid", "psd_c_1", "psd_c_2"]
SCORE = GROUPS["a"] + GROUPS["b"] + GROUPS["c"]


def scales():
    """Per feature, the typical distance of one real set from the pool of the others: the
    median over every target note x dynamic pool of |set median - median of the other sets|."""
    out = {}
    for f in SCORE + GUARD:
        ds = []
        for g, notes in H.deep.TARGETS.items():
            for midi in notes:
                for dyn in ("pp", "mf", "ff"):
                    ps = H.pool_takes(g, midi, dyn)
                    vals = []
                    for ts in ps.values():
                        v = [t["v"].get(f, np.nan) for t in ts]
                        v = [u for u in v if np.isfinite(u)]
                        if v:
                            vals.append(float(np.median(v)))
                    for i in range(len(vals)):
                        oth = vals[:i] + vals[i + 1:]
                        if oth:
                            ds.append(abs(vals[i] - np.median(oth)))
        out[f] = float(np.median(ds)) if ds else np.nan
    return out


def nanf(v):
    return np.nan if v is None else float(v)


def main():
    S = scales()
    lines = []
    summ = {"scales": S, "notes": {}}
    lines.append("scales (typical real set-to-others distance): " + ", ".join(f"{k} {v:.3f}" for k, v in S.items()))
    for tag in TAGS:
        p = H.W / "res" / f"{tag}.json"
        if not p.exists():
            lines.append(f"{tag}: missing")
            continue
        r = json.loads(p.read_text(encoding="utf-8"))
        pool = r["pool"]["feats"]
        ent = {"fid": r["fidelity"], "params": {k: {kk: vv for kk, vv in v.items() if kk != "colour_db"} for k, v in r["params"].items()},
               "sets": r["pool"]["sets"], "feat": {}, "dist": {}, "side": {}}
        lines.append("")
        lines.append(f"== {tag}  pool sets: " + "; ".join(f"{s} ({','.join(sorted(set(d for d, _ in v)))})" for s, v in r["pool"]["sets"].items()))
        lines.append(f"   fidelity: hh vs h {r['fidelity']['hh_snr_steady_db']:.1f} dB (steady), strict resynth vs v64 "
                     f"{r['fidelity']['strict_snr_db']:.1f} dB (error {r['fidelity']['strict_err_re_noise_db']:.1f} dB re the noise), "
                     f"control0 max |x - y| {r['fidelity']['control0_max_abs_diff']:.1e}; K={r['fidelity']['K']} bw={r['fidelity']['bw']:.0f} Hz")
        lines.append("   " + "feature".ljust(13) + "pool".rjust(8) + "".join(v.rjust(9) for v in V) + "   scale")
        for f in SCORE + GUARD:
            row = [nanf(r["feats"][v].get(f)) for v in V]
            ent["feat"][f] = {"pool": nanf(pool.get(f)), **dict(zip(V, row))}
            mark = "*" if f in SCORE else " "
            lines.append(f"  {mark}{f:13s}{nanf(pool.get(f)):8.3f}" + "".join(f"{x:9.3f}" for x in row) + f"   {S[f]:.3f}")
        # distances to the pool in scale units
        for v in V:
            d = {}
            for grp, fs in GROUPS.items():
                u = [abs(nanf(r["feats"][v].get(f)) - nanf(pool.get(f))) / S[f] for f in fs]
                u = [x for x in u if np.isfinite(x)]
                d[grp] = float(np.sqrt(np.mean(np.square(u)))) if u else np.nan
            u = [abs(nanf(r["feats"][v].get(f)) - nanf(pool.get(f))) / S[f] for f in SCORE]
            u = [x for x in u if np.isfinite(x)]
            d["total"] = float(np.sqrt(np.mean(np.square(u))))
            u = [abs(nanf(r["feats"][v].get(f)) - nanf(pool.get(f))) / S[f] for f in GUARD]
            u = [x for x in u if np.isfinite(x)]
            d["guard"] = float(np.sqrt(np.mean(np.square(u))))
            ent["dist"][v] = d
        lines.append("   distance to the real pool (rms of |v - pool| / scale): " + "  ".join(
            f"{v}: a {ent['dist'][v]['a']:.2f} b {ent['dist'][v]['b']:.2f} c {ent['dist'][v]['c']:.2f} tot {ent['dist'][v]['total']:.2f} guard {ent['dist'][v]['guard']:.2f}"
            for v in ("control0", "a", "b", "c", "all")))
        # side effects: third-octave envelope (bands holding a partial with SNR >= 20 dB in
        # control 0), all bands, partial levels 1-20 (SNR >= 20), pitch
        fc = np.array(r["third"]["fc"])
        c0 = np.array(r["third"]["control0"])
        f0 = r["f_med"]["control0"]
        snr = np.array([nanf(u) for u in r["snr_db"]["control0"]], float)
        K = len(snr)
        fk = f0 * np.arange(1, K + 1)
        lo, hi = fc * 2 ** (-1 / 6), fc * 2 ** (1 / 6)
        harm = np.array([np.any((fk >= a) & (fk < b) & (snr >= 20)) for a, b in zip(lo, hi)])
        L0 = np.array([nanf(u) for u in r["level_db"]["control0"]], float)
        for v in V[2:]:
            d = np.array(r["third"][v]) - c0
            lv = c0 > c0.max() - 60
            Lv = np.array([nanf(u) for u in r["level_db"][v]], float)
            n = min(20, len(L0), len(Lv))
            sel = snr[:n] >= 20
            dl = (Lv[:n] - L0[:n])[sel]
            cents = 1200 * np.log2(r["f_med"][v] / f0)
            se = {"third_harm_max": float(np.max(np.abs(d[harm & lv]))), "third_harm_mean": float(np.mean(d[harm & lv])),
                  "third_all_max": float(np.max(np.abs(d[lv]))), "third_all_at": float(fc[lv][np.argmax(np.abs(d[lv]))]),
                  "partial_max": float(np.max(np.abs(dl))), "partial_med": float(np.median(np.abs(dl))), "cents": float(cents)}
            ent["side"][v] = se
            lines.append(f"   {v:8s} 1/3-oct (partial bands) max |d| {se['third_harm_max']:5.2f} dB mean {se['third_harm_mean']:+5.2f}; "
                         f"all bands max {se['third_all_max']:5.2f} dB at {se['third_all_at']:.0f} Hz; partials 1-20 max |d| {se['partial_max']:4.2f} "
                         f"(median {se['partial_med']:4.2f}) dB; pitch {cents:+5.2f} cents")
        summ["notes"][tag] = ent
    for f in sorted((H.W / "res").glob("R-*.json")):
        r = json.loads(f.read_text(encoding="utf-8"))
        lines.append("")
        lines.append(f"== control R {f.stem}: {r['fid']}")
        lines.append(f"   strict resynth vs take: pitch {r['cents']:+.3f} cents, 1/3-oct max |d| {r['third_max_abs']:.2f} dB (mean {r['third_mean']:+.2f})")
        for k in SCORE + GUARD:
            a, b = nanf(r["take"].get(k)), nanf(r["strict"].get(k))
            lines.append(f"   {k:14s} take {a:8.3f}  strict {b:8.3f}  diff {b - a:+7.3f}  ({(b - a) / S[k]:+.2f} scale)")
        summ.setdefault("controlR", {})[f.stem] = r
    txt = "\n".join(lines)
    (H.W / "summary.txt").write_text(txt, encoding="utf-8")
    (H.W / "summary.json").write_text(json.dumps(summ, indent=1, default=float), encoding="utf-8")
    print(txt)


main()
