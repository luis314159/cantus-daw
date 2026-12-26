"""yard77.py (round 33, A1): the attack's yardstick, files on disk only (ear72's renders, the takes' cache).

(a) The first 150 ms envelope (yard75's 'early': partials 1-10, steady level + the onset's mean deviation over
    0-150 ms, re the note's total, per third-octave band) between real takes: same set, two sets, a take against
    the pooled median of the other sets; alto and tenor apart; with v64 and the base against the pool.
(b) Rise times: the fundamental's 10-90 % (`attack.t_h1_10_90`) and the mean 10-90 % rise of the partials between
    0.57 and 1.8 kHz (from `onset_db`: -20 dB to -0.9 dB re each partial's own steady level); their spread
    between takes (same set, two sets, take vs the other sets' median) and v64's difference from the pool.
(c) The steady 3.71 compared like with like: one set against one set. v64's envelope with the EQ's part refitted
    without the set it is judged on: the EQ acts as a per-band correction common to all notes of an instrument,
    so v64_S = v64 + (common error re the pool of the other sets) - (common error re the pool of all sets),
    computed over these six notes; then v64_S against set S alone, beside every other set against set S. This
    stands in for a real leave-one-set-out EQ refit (deep.py calibrate-ex over all notes), which is not run.

    yard77.py
"""
import itertools
import json
import sys

import numpy as np

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import yard75 as Y  # noqa: E402

E = Y.E


def rise_mid(m, lo=570.0, hi=1800.0):
    od = m.get("onset_db")
    if not od:
        return np.nan
    t = np.asarray(od["t"], float)
    db = np.asarray([[np.nan if v is None else v for v in row] for row in od["db"]], float)
    out = []
    for k in range(db.shape[0]):
        if not (lo <= (k + 1) * m["f_med"] <= hi):
            continue
        d = db[k]
        ok = np.isfinite(d)
        if ok.sum() < 5:
            continue
        i10 = np.argmax((d >= -20.0) & ok)
        i90 = np.argmax((d >= -0.9) & ok & (np.arange(len(d)) >= i10))
        if d[i10] >= -20.0 and d[i90] >= -0.9 and i90 >= i10:
            out.append((t[i90] - t[i10]) * 1000)
    return float(np.mean(out)) if out else np.nan


def h1(m):
    a = m.get("attack") or {}
    v = a.get("t_h1_10_90")
    return np.nan if v is None else float(v)


def stats(v):
    v = np.array([x for x in v if np.isfinite(x)])
    if not len(v):
        return "n 0"
    return f"n {len(v):3d} median {np.median(v):5.1f} mean {np.mean(v):5.1f} [{np.percentile(v, 25):5.1f}, {np.percentile(v, 75):5.1f}]"


def model_m(ver, inst, midi):
    return json.loads((E.CACHE / "cache" / f"{ver}-{inst}-{midi}-mf.json").read_text(encoding="utf-8"))


def main():
    for inst in ("alto", "tenor"):
        print(f"\n===== {inst} =====")
        acc = {k: [] for k in ("e_same", "e_two", "e_loo", "e_v64", "e_base",
                               "h_same", "h_two", "h_loo", "h_v64", "m_same", "m_two", "m_loo", "m_v64")}
        for midi in E.NOTES[inst]:
            rr = E.refs(inst, midi)
            items = [(r["set"], Y.env_of(m, "early"), h1(m), rise_mid(m)) for r, m in rr]
            for a, b in itertools.combinations(items, 2):
                tag = "same" if a[0] == b[0] else "two"
                acc["e_" + tag].append(Y.mabs(a[1], b[1]))
                acc["h_" + tag].append(abs(a[2] - b[2]))
                acc["m_" + tag].append(abs(a[3] - b[3]))
            for s, e, hh, mm in items:
                others = [x for x in rr if x[0]["set"] != s]
                if not others:
                    continue
                acc["e_loo"].append(Y.mabs(e, Y.pooled(others, "early")))
                acc["h_loo"].append(abs(hh - np.nanmedian([h1(m) for _, m in others])))
                acc["m_loo"].append(abs(mm - np.nanmedian([rise_mid(m) for _, m in others])))
            pool_e = Y.pooled(rr, "early")
            pool_h = np.nanmedian([h1(m) for _, m in rr])
            pool_m = np.nanmedian([rise_mid(m) for _, m in rr])
            mv = model_m("v64", inst, midi)
            acc["e_v64"].append(Y.mabs(Y.env_of(mv, "early"), pool_e))
            acc["e_base"].append(Y.mabs(Y.env_of(model_m("base32", inst, midi), "early"), pool_e))
            acc["h_v64"].append(h1(mv) - pool_h)
            acc["m_v64"].append(rise_mid(mv) - pool_m)
            print(f"  {midi}: rise h1 takes {pool_h:5.1f} v64 {h1(mv):5.1f} ms | rise 0.57-1.8 kHz takes {pool_m:5.1f} "
                  f"v64 {rise_mid(mv):5.1f} ms")
        print("  (a) first 150 ms envelope, mean |dB|:")
        for k, name in (("e_same", "same set"), ("e_two", "two sets"), ("e_loo", "take vs other sets' pool"),
                        ("e_v64", "v64 vs pool"), ("e_base", "base vs pool")):
            print(f"      {name:26s} {stats(acc[k])}")
        print("  (b) fundamental's 10-90 % rise, |ms| between:")
        for k, name in (("h_same", "same set"), ("h_two", "two sets"), ("h_loo", "take vs other sets' median")):
            print(f"      {name:26s} {stats(acc[k])}")
        print(f"      v64 - takes (signed)       {stats(acc['h_v64'])}")
        print("  (b) 0.57-1.8 kHz partials' mean 10-90 % rise, |ms| between:")
        for k, name in (("m_same", "same set"), ("m_two", "two sets"), ("m_loo", "take vs other sets' median")):
            print(f"      {name:26s} {stats(acc[k])}")
        print(f"      v64 - takes (signed)       {stats(acc['m_v64'])}")

        # (c) steady, one set against one set, the EQ's part refitted without the judged set
        sets = sorted({r["set"] for m_ in E.NOTES[inst] for r, _ in E.refs(inst, m_)})
        v_s, s_s = [], []
        for S_ in sets:
            d_all, d_oth = [], []
            for midi in E.NOTES[inst]:
                rr = E.refs(inst, midi)
                ve = Y.env_of(model_m("v64", inst, midi))
                d_all.append(ve - Y.pooled(rr, "steady"))
                oth = [x for x in rr if x[0]["set"] != S_]
                d_oth.append(ve - Y.pooled(oth, "steady") if oth else np.full(Y.NB, np.nan))
            with np.errstate(all="ignore"):
                corr = np.nanmedian(np.array(d_all), axis=0) - np.nanmedian(np.array(d_oth), axis=0)
            corr = np.nan_to_num(corr)
            for midi in E.NOTES[inst]:
                rr = E.refs(inst, midi)
                mine = [x for x in rr if x[0]["set"] == S_]
                if not mine:
                    continue
                es = Y.pooled(mine, "steady")
                v_s.append(Y.mabs(Y.env_of(model_m("v64", inst, midi)) + corr, es))
                for T_ in sets:
                    if T_ != S_:
                        th = [x for x in rr if x[0]["set"] == T_]
                        if th:
                            s_s.append(Y.mabs(Y.pooled(th, "steady"), es))
        print("  (c) steady, one set against one set, mean |dB|:")
        print(f"      v64 (EQ part refitted without the judged set) vs that set  {stats(v_s)}")
        print(f"      another set vs that set                                     {stats(s_s)}")


if __name__ == "__main__":
    main()
