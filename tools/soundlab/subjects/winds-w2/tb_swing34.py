"""Round 34 (`docs/winds/w2-brass.md` 34.9): the held note's pitch swing, v93's renders against the
steady takes, per note and dynamic, from renders and takes already on disk (no render here).

    python -I tb_swing34.py v93            # the table, knots (the note table's fitted notes) and semitones apart

Per clip, over the held part (0.4 s after the -30 dB onset to 0.3 s before the end): the pitch in
0.15 s windows every 0.05 s (cents), less its straight-line trend. Then:
- swing: the largest max - min within any 0.6 s;
- range: max - min over the held part;
- sd: the standard deviation;
- tau: the wander's correlation time, the lag where the course's autocorrelation first falls under
  1/e (s); short = fast wander, long = slow drift;
- fast: the share of the course's variance above 2 Hz.

Takes: the straight ones (not "vib"), the steady ones by `tb_lock34.steady`, dynamics in classes
(soft pp/p, mid mf, loud f/ff). Renders: every saved v93 render, ladder and survey (`tb_lock34.saved`).
Cells resting on fewer than three takes are marked "*". Cached in W2_OUT/swing34.json.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

KNOTS = (41, 46, 50, 55, 60, 65, 70)       # the note table's fitted notes (v74's `note_table`)
CLS = {"pp": "pp", "p": "pp", "mf": "mf", "f": "ff", "ff": "ff"}
WIN, HOP, SPAN = 0.15, 0.05, 0.6


def held_part(y, sr):
    n = max(1, int(0.005 * sr))
    env = np.sqrt(np.convolve(y * y, np.ones(n) / n, mode="same"))
    on = np.flatnonzero(env > env.max() * 10 ** (-30 / 20))
    if not len(on):
        return None
    return on[0] / sr + 0.4, on[-1] / sr - 0.3


def course(y, sr, f):
    import baselines
    hp = held_part(y, sr)
    if hp is None or hp[1] - hp[0] < 1.0:
        return None
    pad = np.zeros(int(0.05 * sr))
    out = []
    for a in np.arange(hp[0], hp[1] - WIN, HOP):
        seg = y[int(a * sr):int((a + WIN) * sr)]
        fm = baselines.pitch_of(np.concatenate([pad, seg]), f)
        out.append(1200 * np.log2(fm / f) if fm else np.nan)
    c = np.array(out)
    ok = np.isfinite(c)
    if ok.sum() < 12 or ok.mean() < 0.8:
        return None
    t = np.arange(len(c)) * HOP
    c = np.interp(t, t[ok], c[ok])
    c = c - np.polyval(np.polyfit(t, c, 1), t)
    m = int(round(SPAN / HOP))
    swing = max(np.ptp(c[i:i + m + 1]) for i in range(max(1, len(c) - m)))
    ac = np.correlate(c, c, mode="full")[len(c) - 1:]
    ac = ac / (ac[0] + 1e-12)
    below = np.flatnonzero(ac < np.exp(-1))
    tau = float(below[0] * HOP) if len(below) else float("nan")
    F = np.abs(np.fft.rfft(c * np.hanning(len(c)))) ** 2
    fr = np.fft.rfftfreq(len(c), HOP)
    fast = float(F[fr > 2.0].sum() / (F[fr > 0.0].sum() + 1e-12))
    return {"swing": float(swing), "range": float(np.ptp(c)), "sd": float(np.std(c)), "tau": tau, "fast": fast}


def gather(ver):
    import tb_lock34
    from soundlab import audio
    p = C.OUT / "swing34.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    for e in C.catalogue("trombone"):
        if e["art"] == "vib" or e["dyn"] not in CLS:
            continue
        key = f"take|{e['path']}|{e['note']}|{e['dyn']}|{e.get('seg')}"
        if key in res:
            continue
        y = C.read(e)
        r = course(y, C.SR, C.midi_hz(e["note"])) if tb_lock34.steady(y) else None
        res[key] = {"src": e["inst"].split("-")[0], "note": e["note"], "cls": CLS[e["dyn"]], "m": r}
        p.write_text(json.dumps(res))
    for v, tag, midi, dyn, w in tb_lock34.saved([ver]):
        key = f"render|{w}"
        if key in res:
            continue
        y = audio.read(w, C.SR, channels=1)[0][:, 0]
        res[key] = {"src": f"{v} {tag}", "note": midi, "cls": dyn, "m": course(y, C.SR, C.midi_hz(midi))}
        p.write_text(json.dumps(res))
    return res


def table(ver):
    res = gather(ver)
    rows = {}
    for r in res.values():
        if r["m"] is None:
            continue
        side = "render" if r["src"].startswith(ver) else "take"
        rows.setdefault((r["note"], r["cls"]), {"take": [], "render": []})[side].append(r["m"])

    def med(xs, k):
        return float(np.median([x[k] for x in xs])) if xs else float("nan")

    print(f"{ver} against the steady takes: per cell, takes (n) | renders (n): median swing c / range c / tau s / "
          "fast share; the renders' largest swing; ratio of the medians' swing. '*' fewer than 3 takes")
    summary = {"knot": [], "semi": []}
    for grp, label in (("knot", "the knots (the note table's fitted notes)"), ("semi", "the semitones between")):
        print(f"\n== {label}")
        for (midi, cls) in sorted(rows, key=lambda x: (x[0], ("pp", "mf", "ff").index(x[1]))):
            if not 41 <= midi <= 70 or (midi in KNOTS) != (grp == "knot"):
                continue
            tk, rd = rows[(midi, cls)]["take"], rows[(midi, cls)]["render"]
            if not rd:
                continue
            ratio = med(rd, "swing") / med(tk, "swing") if tk else float("nan")
            summary[grp].append(ratio)
            print(f"  {C.note_name(midi):4s} ({midi}) {cls}: takes {len(tk)}{'*' if len(tk) < 3 else ' '} "
                  f"{med(tk, 'swing'):5.1f} / {med(tk, 'range'):5.1f} / {med(tk, 'tau'):4.2f} / {med(tk, 'fast'):.2f}  |  "
                  f"renders {len(rd):2d} {med(rd, 'swing'):5.1f} / {med(rd, 'range'):5.1f} / {med(rd, 'tau'):4.2f} / "
                  f"{med(rd, 'fast'):.2f}, largest {max(x['swing'] for x in rd):5.1f}  ratio {ratio:4.2f}")
    for grp in ("knot", "semi"):
        r = np.array([x for x in summary[grp] if np.isfinite(x)])
        if len(r):
            print(f"{grp}: swing ratio render / take over {len(r)} cells: median {np.median(r):.2f}, "
                  f"range {r.min():.2f}-{r.max():.2f}")


MEASURES = ("swing", "tau")
DEG = 2                                     # the law's degree in pitch (chosen before reading the result)


def _design(midi, cls):
    x = (np.asarray(midi, float) - 55.0) / 12.0
    cols = [x ** k for k in range(DEG + 1)]
    cols += [np.asarray([c == "pp" for c in cls], float), np.asarray([c == "ff" for c in cls], float)]
    return np.stack(cols, axis=1)


def _takes(res, src=None):
    out = [r for r in res.values() if not r["src"].startswith("v") and r["m"] is not None
           and np.isfinite(r["m"]["tau"]) and (src is None or r["src"] == src)]
    return out


def fit_law(takes, k):
    """One smooth law over pitch and dynamic: log(measure) = poly(pitch, DEG) + soft / loud offsets,
    least squares on every take pooled. Returns the coefficients and the residuals' 10/50/90 %."""
    X = _design([t["note"] for t in takes], [t["cls"] for t in takes])
    y = np.log([max(t["m"][k], 1e-3) for t in takes])
    b, *_ = np.linalg.lstsq(X, y, rcond=None)
    e = y - X @ b
    return b, np.percentile(e, [10, 50, 90]), float(np.std(e))


def law_at(b, midi, cls):
    return float(np.exp(_design([midi], [cls]) @ b)[0])


def law(ver=None):
    """The target as one law from all steady takes pooled, its band (the takes' 10-90 % around it), the
    two sources left out in turn, and (with a version) each render cell's median against the band."""
    res = gather(ver) if ver else json.loads((C.OUT / "swing34.json").read_text())
    takes = _takes(res)
    srcs = sorted({t["src"] for t in takes})
    print(f"steady takes pooled: {len(takes)} ({', '.join(f'{s} {len(_takes(res, s))}' for s in srcs)}); "
          f"law: log(measure) = degree-{DEG} polynomial in pitch + pp / ff offsets; band = the takes' 10-90 %")
    laws = {}
    for k in MEASURES:
        b, pc, sd = fit_law(takes, k)
        laws[k] = (b, pc)
        print(f"\n== {k}: residual sd {sd:.2f} (log), band x{np.exp(pc[0]):.2f} .. x{np.exp(pc[2]):.2f} of the law")
        print("   note    " + "   ".join(f"{c:>18s}" for c in ("pp", "mf", "ff")))
        for midi in range(41, 71, 3):
            cells = []
            for c in ("pp", "mf", "ff"):
                m = law_at(b, midi, c)
                cells.append(f"{m:5.2f} [{m * np.exp(pc[0]):5.2f}-{m * np.exp(pc[2]):5.2f}]")
            print(f"   {C.note_name(midi):4s}({midi}) " + "   ".join(cells))
        # leave one source out: each source's law against the other's takes, and the laws' gap
        half = 0.5 * (pc[2] - pc[0])
        sub = {s: fit_law(_takes(res, s), k) for s in srcs}
        for s in srcs:
            other = [t for t in takes if t["src"] != s]
            e = np.log([max(t["m"][k], 1e-3) for t in other]) - np.log(
                [law_at(sub[s][0], t["note"], t["cls"]) for t in other])
            print(f"   {s}'s law against the other takes: median {np.exp(np.median(e)):.2f}x, "
                  f"{np.mean(np.abs(e - np.median(e)) <= half) * 100:.0f} % inside the half-band")
        if len(srcs) == 2:
            gap = max(abs(np.log(law_at(sub[srcs[0]][0], m, c)) - np.log(law_at(sub[srcs[1]][0], m, c)))
                      for m in range(41, 71) for c in ("pp", "mf", "ff"))
            print(f"   the two sources' laws differ by up to x{np.exp(gap):.2f}; the half-band is x{np.exp(half):.2f}: "
                  + ("they DISAGREE by more than the band, aim at the band's edge" if gap > half
                     else "inside the band, aim at the centre"))
    if not ver:
        return 0
    rows = {}
    for r in res.values():
        if r["src"].startswith(ver + " ") or r["src"] == ver or r["src"].startswith(ver + "r"):
            if r["m"] is not None and np.isfinite(r["m"]["tau"]):
                rows.setdefault((r["note"], r["cls"]), []).append(r["m"])
    print(f"\n== {ver}'s cells against the law (median of the renders / the law's centre; '<' under the band, "
          "'>' over, ' ' inside)")
    count = {k: {"<": 0, ">": 0, " ": 0} for k in MEASURES}
    for (midi, cls) in sorted(rows, key=lambda x: (x[0], ("pp", "mf", "ff").index(x[1]))):
        if not 41 <= midi <= 70:
            continue
        parts = []
        for k in MEASURES:
            b, pc = laws[k]
            m = law_at(b, midi, cls)
            v = float(np.median([x[k] for x in rows[(midi, cls)]]))
            flag = "<" if v < m * np.exp(pc[0]) else (">" if v > m * np.exp(pc[2]) else " ")
            count[k][flag] += 1
            parts.append(f"{k} {v:5.2f} / {m:5.2f} = {v / m:4.2f}{flag}")
        knot = "knot" if midi in KNOTS else "semi"
        print(f"   {C.note_name(midi):4s}({midi}) {cls} {knot} n={len(rows[(midi, cls)]):2d}  " + "   ".join(parts))
    for k in MEASURES:
        print(f"{k}: under the band {count[k]['<']}, inside {count[k][' ']}, over {count[k]['>']}")
    return 0


def rule(ver, exclude=((43, "pp"),)):
    """The wander version's rule (34.14): per note and dynamic, the pitch swing brought to the law's
    band, at its nearer edge, by scaling the lip's wander gain at that note: m = edge / swing when
    the renders' median swing is outside the band, else 1 (the note's wander is linear in the lip's
    drive, 33.1). G2 pp (a flicker between regimes, not wander) is left out. Prints the table as a
    `wander_scale` dict for `lip_trombone.py`."""
    res = gather(ver)
    takes = _takes(res)
    b, pc, _ = fit_law(takes, "swing")
    rows = {}
    for r in res.values():
        if (r["src"].startswith(ver + " ") or r["src"].startswith(ver + "r")) and r["m"] is not None:
            rows.setdefault((r["note"], r["cls"]), []).append(r["m"]["swing"])
    out = {"pp": {}, "mf": {}, "ff": {}}
    print(f"{ver}: the swing brought to the law's band (x{np.exp(pc[0]):.2f}-x{np.exp(pc[2]):.2f}), nearer edge")
    for (midi, cls) in sorted(rows, key=lambda x: (x[0], ("pp", "mf", "ff").index(x[1]))):
        if not 41 <= midi <= 70:
            continue
        s = float(np.median(rows[(midi, cls)]))
        m = law_at(b, midi, cls)
        lo, hi = m * np.exp(pc[0]), m * np.exp(pc[2])
        k = lo / s if s < lo else (hi / s if s > hi else 1.0)
        tag = "left out" if (midi, cls) in exclude else ""
        if (midi, cls) not in exclude and k != 1.0:
            out[cls][midi] = round(k, 3)
        print(f"  {C.note_name(midi):4s}({midi}) {cls} n={len(rows[(midi, cls)]):2d} swing {s:5.1f} band "
              f"{lo:5.1f}-{hi:5.1f} -> x{k:.2f} {tag}")
    print("wander_scale = " + json.dumps({d: {int(k_): v for k_, v in sorted(t.items())} for d, t in out.items()}))
    return 0


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    if argv[0] == "rule":
        return rule(argv[1])
    if argv[0] == "law":
        return law(argv[1] if len(argv) > 1 else None)
    table(argv[0])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
