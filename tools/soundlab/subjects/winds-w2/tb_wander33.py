"""Round 33: the slow pitch wander as one law (w2-brass.md 33.0).

  python -I tb_wander33.py target                 # the takes' slow pitch wander per player and cell
  python -I tb_wander33.py model v74 0,1,2,3,4    # the same reading on stored renders (W2_OUT/renders)
  python -I tb_wander33.py transfer v74 [cells]   # T: the note's slow cents per cent of the lip's slow drive, seed 0

One reading for takes and model: 1.2 s from 0.35 s after the onset (`battery.onset_end`), the pitch
from the harmonic tracks of `battery.motion` (every 10 ms), its 0.5 s moving mean less that mean's
straight line, the std in cents. Players: TinySOL, Iowa (the catalogue) and VSCO-2 Community
Edition's tenor trombone sustains (CC0, `VSCO` folder on C: scratch, never committed), layers
v1 / v2 / v3 read as pp / mf / ff.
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
import lip_trombone as LT  # noqa: E402
import w2common as C  # noqa: E402

T0, WIN, HOP, N = 0.35, 1.2, 480, 2048
TARGETS = (41, 46, 50, 55, 60, 65, 70)
DYNS = ("pp", "mf", "ff")
VSCO = Path(os.environ.get("TB_VSCO", "C:/projects/daw-winds/scratch-r33/vsco"))
VSCO_NOTES = {"F1": 41, "A#1": 46, "D2": 50, "F2": 53, "C3": 60, "F3": 65}
VSCO_DYN = {"v1": "pp", "v2": "mf", "v3": "ff"}
OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))


def track(x, sr, f0, a, b):
    """The pitch every 10 ms in [a, b) (cents re its median) from harmonics 1-4, as `battery.motion`."""
    w, NN = np.hanning(N), 8 * N
    fr = np.fft.rfftfreq(NN, 1 / sr)
    F = []
    for s0 in range(int(a * sr), int(b * sr) - N, HOP):
        S = np.abs(np.fft.rfft(x[s0:s0 + N] * w, NN))
        est = []
        for k in range(1, 5):
            sel = np.abs(fr - k * f0) <= 0.03 * k * f0
            if sel.any():
                i = np.flatnonzero(sel)[np.argmax(S[sel])]
                est.append((fr[i] / k, S[i]))
        F.append(sum(e * m for e, m in est) / max(sum(m for _, m in est), 1e-30))
    F = np.array(F)
    return 1200 * np.log2(F / np.median(F))


def slow(v):
    """The 0.5 s moving mean less its straight line (`battery.motion`'s slow part)."""
    from soundlab.battery import _smooth
    sl = _smooth(v, 50)
    t = np.arange(len(sl))
    return sl - np.polyval(np.polyfit(t, sl, 1), t)


def window(x, sr):
    from soundlab import battery
    x = np.asarray(x, float)
    _, _, t_on, t_end, _ = battery.onset_end(x, sr)
    a = t_on + T0
    return a, a + WIN, t_end


def wander(x, sr, f0):
    a, b, t_end = window(x, sr)
    if b > len(x) / sr - 0.05 or b > t_end:
        return None
    return float(np.std(slow(track(np.asarray(x, float), sr, f0, a, b))))


def takes():
    """(player, note, dyn, f0, loader) for every plain take of the trombone and every VSCO sustain."""
    out = []
    for e in C.catalogue("trombone"):
        if e["art"] == "vib":     # as the listener: every take but the vibrato runs (TinySOL's are
            continue              # "nonvib", some of them "nonvib-retuned", a whole-note retune)
        pl = "tinysol" if e["inst"].startswith("tinysol") else "iowa"
        out.append((pl, e["note"], e["dyn"], C.midi_hz(e["note"]) * 2 ** (e["cents"] / 1200), lambda e=e: C.read(e)))
    from soundlab import audio
    for f in sorted(VSCO.glob("tenortbn_sus_*_v*_1.wav")):
        nm, v = f.stem.split("_")[2], f.stem.split("_")[3]
        if nm in VSCO_NOTES:
            out.append(("vsco", VSCO_NOTES[nm], VSCO_DYN[v], C.midi_hz(VSCO_NOTES[nm]),
                        lambda f=f: audio.read(f, C.SR, channels=1)[0][:, 0]))
    return out


def target():
    p = OUT / "wander33-takes.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    for pl, note, dyn, f0, load in takes():
        k = f"{pl}|{note}|{dyn}"
        if k not in res:
            res[k] = wander(load(), C.SR, f0)
            p.write_text(json.dumps(res, indent=0))
    rows = {}
    for k, v in res.items():
        pl, note, dyn = k.split("|")
        if v is not None:
            rows.setdefault((pl, int(note), dyn), []).append(v)
    players = ("tinysol", "iowa", "vsco")
    print("every take: player, note, dynamic, slow pitch wander (cents)")
    for dyn in DYNS:
        print(f"  {dyn}: " + "  ".join(f"{pl[:2]}{n}:{np.median(v):.2f}" for (pl, n, d), v in sorted(rows.items(), key=lambda kv: (kv[0][1], kv[0][0])) if d == dyn))
    # per player and cell (the note and a semitone either side): the median of log wander
    cell = {}
    for (pl, n, d), v in rows.items():
        for t in TARGETS:
            if abs(n - t) <= 1:
                cell.setdefault((pl, t, d), []).extend(np.log(np.maximum(v, 1e-3)))
    med = {k: float(np.median(v)) for k, v in cell.items()}
    print("\nper cell (the note and a semitone either side): the median wander per player (cents), and over every take")
    for d in DYNS:
        for t in TARGETS:
            allv = [x for pl in players for x in cell.get((pl, t, d), [])]
            q = np.exp(np.percentile(allv, [10, 50, 90])) if allv else [np.nan] * 3
            print(f"  {t}-{d}  " + "  ".join(f"{pl:7s} {np.exp(med[(pl, t, d)]):5.2f}" if (pl, t, d) in med else f"{pl:7s}   -  " for pl in players)
                  + f"   all: median {q[1]:5.2f}, 10-90 % {q[0]:5.2f}-{q[2]:5.2f} ({len(allv)} takes)")
    # the players' spread against the notes'
    sp_pl = [np.std([med[(pl, t, d)] for pl in players if (pl, t, d) in med]) for d in DYNS for t in TARGETS
             if sum((pl, t, d) in med for pl in players) >= 2]
    sp_nt = [np.std([med[(pl, t, d)] for t in TARGETS if (pl, t, d) in med]) for pl in players for d in DYNS
             if sum((pl, t, d) in med for t in TARGETS) >= 3]
    if not sp_pl:
        return med
    print(f"\nthe players' spread (std of log wander across players within a cell, mean over {len(sp_pl)} cells): {np.mean(sp_pl):.3f}")
    print(f"the notes' spread (std of log wander across cells within a player and dynamic, mean over {len(sp_nt)}): {np.mean(sp_nt):.3f}")
    for pl in players:
        lv = [med[(pl, t, d)] for t in TARGETS for d in DYNS if (pl, t, d) in med]
        print(f"  {pl:7s}: {len(lv)} cells, geometric mean wander {np.exp(np.mean(lv)):.2f} cents")
    # paired by cell: each player against the others where both have the cell
    for i, a in enumerate(players):
        for b in players[i + 1:]:
            dd = [med[(a, t, d)] - med[(b, t, d)] for t in TARGETS for d in DYNS if (a, t, d) in med and (b, t, d) in med]
            if dd:
                print(f"  {a} / {b}: x{np.exp(np.mean(dd)):.2f} on {len(dd)} shared cells, the log ratio's sd {np.std(dd):.2f}")
    json.dump({f"{pl}|{t}|{d}": v for (pl, t, d), v in med.items()}, open(OUT / "wander33-cells.json", "w"), indent=0)
    return med


def model(ver, seeds):
    p = OUT / f"wander33-{ver}.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    from soundlab import audio
    for sd in seeds:
        name = f"trombone-{ver}r{sd}" if sd else f"trombone-{ver}"
        for d in DYNS:
            for t in TARGETS:
                k = f"{sd}|{t}|{d}"
                pth = C.OUT / "renders" / name / f"trombone-{t}-{d}.wav"
                if k in res or not pth.exists():
                    continue
                res[k] = wander(audio.read(pth, C.SR, channels=1)[0][:, 0], C.SR, C.midi_hz(t))
                p.write_text(json.dumps(res, indent=0))
    for d in DYNS:
        print(f"  {ver} {d}: " + "  ".join(
            f"{t}:{np.median([res[f'{s}|{t}|{d}'] for s in seeds if res.get(f'{s}|{t}|{d}') is not None]):.2f}" for t in TARGETS
            if any(res.get(f"{s}|{t}|{d}") is not None for s in seeds)))
    return res


def transfer(ver, cells):
    """Seed 0: the note's slow pitch regressed on the lip's slow drive (`LAST["cents_slow"]` x
    `lip_gain`, averaged over each 10 ms frame), both through the same mean and line."""
    p = OUT / f"transfer33-{ver}.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    P = LT.tb_params(ver)
    for t, d in cells:
        k = f"{t}-{d}"
        if k not in res:
            y, info = LT.tb_render(t, d, 2.5, version=ver)
            y = np.asarray(y, float)
            q = LT.note_params(P, t, d) if P.get("note_table") else P
            lg = q.get("lip_gain", 1.0)
            lg = lg.get(d, 1.0) if isinstance(lg, dict) else lg
            cs = np.asarray(LT.LAST["cents_slow"], float) * lg
            os_ = len(cs) / len(y)
            a, b, _ = window(y, LT.SR)
            out = slow(track(y, LT.SR, C.midi_hz(t), a, b))
            starts = range(int(a * LT.SR), int(b * LT.SR) - N, HOP)
            drv = np.array([cs[int((s0 + N / 2) * os_)] for s0 in starts])
            inn = slow(drv)
            m = min(len(out), len(inn))
            out, inn = out[:m], inn[:m]
            slope = float(np.dot(out, inn) / max(np.dot(inn, inn), 1e-12))
            res[k] = {"T": slope, "ratio": float(np.std(out) / max(np.std(inn), 1e-12)),
                      "r": float(np.corrcoef(out, inn)[0, 1]), "out": float(np.std(out)), "in": float(np.std(inn)),
                      "lip_gain": float(lg)}
            p.write_text(json.dumps(res, indent=1))
        r = res[k]
        print(f"  {k:6s} lip_gain {r['lip_gain']:3.1f}  drive {r['in']:5.2f} c  note {r['out']:5.2f} c  T {r['T']:+.3f}  (std ratio {r['ratio']:.3f}, r {r['r']:+.2f})", flush=True)
    return res


def law(ver="v74"):
    """33.0's law from the measurements: the target (a line of log wander in the note per dynamic,
    fitted to the pooled cell medians), T = exp(a_d) K1^-b (`mechanism`, one slope, one intercept per
    dynamic), the drive per unit lip_gain d0 (median over the cells, seed 0, 1.2 s); lip_gain =
    target / (d0 T). Prints it beside v74's and v74's wander, and the constants for `lip_law`."""
    import io
    import contextlib
    tk = json.loads((OUT / "wander33-takes.json").read_text())
    pooled = {}
    for k, v in tk.items():
        pl, n, d = k.split("|")
        if v is None:
            continue
        for t in TARGETS:
            if abs(int(n) - t) <= 1:
                pooled.setdefault((t, d), []).append(np.log(max(v, 1e-3)))
    with contextlib.redirect_stdout(io.StringIO()):
        rows = mechanism(ver)
    use = [x for x in rows if x["r"] >= 0.5 and x["T"] > 0]
    y = np.log([x["T"] for x in use])
    X = np.column_stack([np.log([x["K1"] for x in use])] + [[1.0 if x["d"] == d else 0.0 for x in use] for d in DYNS])
    coef, *_ = np.linalg.lstsq(X, y, rcond=None)
    b, a = -float(coef[0]), {d: float(c) for d, c in zip(DYNS, coef[1:])}
    tr = json.loads((OUT / f"transfer33-{ver}.json").read_text())
    d0 = float(np.median([r["in"] / r["lip_gain"] for r in tr.values()]))
    line = {}
    for d in DYNS:
        xs = np.array([t for t in TARGETS], float) - 55.0
        ys = np.array([np.median(pooled[(t, d)]) for t in TARGETS])
        c1, c0 = np.polyfit(xs, ys, 1)
        line[d] = (float(c0), float(c1))
    mw = json.loads((OUT / f"wander33-{ver}.json").read_text())
    P = LT.tb_params(ver)
    print(f"T = exp(a_d) K1^-{b:.2f}, a = " + ", ".join(f"{d} {a[d]:+.2f}" for d in DYNS) + f"; d0 = {d0:.2f} c per unit lip_gain")
    print("target: log wander = c0 + c1 (note - 55): " + ", ".join(f"{d} ({line[d][0]:+.2f}, {line[d][1]:+.4f})" for d in DYNS))
    ka, kb = {}, {}
    print("cell    takes' median (10-90 %)   line   v74 wander (seeds 0-8)  K1    T law  lip_gain v74 -> law   wander foreseen")
    for d in DYNS:
        for t in TARGETS:
            K, _ = stiffness(t, P)
            T = np.exp(a[d]) * K[0] ** -b
            tgt = np.exp(line[d][0] + line[d][1] * (t - 55))
            lg_law = tgt / (d0 * T)
            q = LT.note_params(P, t, d)
            lg = q.get("lip_gain", 1.0)
            lg = lg.get(d, 1.0) if isinstance(lg, dict) else lg
            vals = [mw[f"{s}|{t}|{d}"] for s in range(9) if mw.get(f"{s}|{t}|{d}") is not None]
            w74 = float(np.median(vals))
            q10, q50, q90 = np.exp(np.percentile(pooled[(t, d)], [10, 50, 90]))
            flag = "over" if w74 > q90 else ("under" if w74 < q10 else "")
            print(f"  {t}-{d:2s}  {q50:5.2f} ({q10:4.2f}-{q90:4.2f})   {tgt:5.2f}   {w74:5.2f} {flag:5s}          {K[0]:5.1f}  {T:.3f}   {lg:4.2f} -> {lg_law:5.2f}      {w74 * lg_law / lg:5.2f}"
                  f"   | measured T: lip_gain {lg * tgt / w74:5.2f}")
            # the knots: the response is linear in the drive (`mechanism`'s extra term for lip_gain:
            # slope +0.08), so the measured transfer gives lip_gain = v74's x target / v74's wander
            if (t, d) not in ((41, "ff"), (41, "pp")):
                kb.setdefault(d, {})[t] = round(float(lg * tgt / w74), 2)
                if flag == "over" or (t, d) == (46, "pp"):
                    ka.setdefault(d, {})[t] = round(float(min(lg, lg * tgt / w74)), 2)
    print("knots (a), lowering only:", ka)
    print("knots (b), the whole law:", kb)
    return dict(b=b, a=a, d0=d0, line=line, knots_a=ka, knots_b=kb)


def fails(versions, seeds):
    """The listener's failures (the sax's thresholds) per version and seed, from its reports."""
    import re
    for v in versions:
        tot, cells = 0, {}
        for sd in seeds:
            f = C.OUT / f"listener-trombone-{v}r{sd}.txt" if sd else C.OUT / f"listener-trombone-{v}.txt"
            if not f.exists():
                print(f"  {v} seed {sd}: no report")
                continue
            got = re.findall(r"^  sax  (\d+ \w+): (\w+)", f.read_text(encoding="utf-8"), re.M)
            tot += len(got)
            for c, g in got:
                cells.setdefault(f"{c} {g}", []).append(sd)
        print(f"  {v}: {tot} failures over seeds {','.join(map(str, seeds))}: " + "; ".join(f"{k} (seeds {','.join(map(str, x))})" for k, x in sorted(cells.items())))


def main(argv):
    if argv and argv[0] == "fails":      # fails v74,v89 1,2,3,4
        fails(argv[1].split(","), [int(x) for x in argv[2].split(",")])
        return 0
    if argv and argv[0] == "law":
        print(json.dumps(law(*argv[1:2])))
        return 0
    if argv and argv[0] == "transfer2":     # transfer2 v74 0,1,...,8 [w]
        transfer2(argv[1], [int(x) for x in argv[2].split(",")], long=not (len(argv) > 3 and argv[3] == "w"))
        return 0
    if argv and argv[0] == "mechanism":
        mechanism(argv[1])
        return 0
    if argv and argv[0] == "target":
        target()
        return 0
    if argv and argv[0] == "model":
        model(argv[1], [int(x) for x in argv[2].split(",")])
        return 0
    if argv and argv[0] == "transfer":
        cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2
                 else [(t, d) for d in DYNS for t in TARGETS])
        transfer(argv[1], cells)
        return 0
    print(__doc__)
    return 2



def stiffness(midi, P, hs=(1, 2, 3, 4)):
    """The bore's hold on the note's frequency: per harmonic h, the phase slope of the mode it sits
    on, dphi / dln f = Q (r + 1/r) / (1 + Q^2 (r - 1/r)^2), r = h f / f_mode (a Lorentzian: 2Q on the
    peak, falling as the harmonic sits off it), and h1's place in cents."""
    v = LT.voice(midi, P.get("geo", "v1"), P.get("cup_v"), P.get("slide"))
    f = C.midi_hz(midi)
    fn = v.w / (2 * np.pi)
    out = []
    for h in hs:
        i = int(np.argmin(np.abs(fn - h * f)))
        r, Q = h * f / fn[i], float(v.Q[i])
        out.append(Q * (r + 1 / r) / (1 + Q ** 2 * (r - 1 / r) ** 2))
    i1 = int(np.argmin(np.abs(fn - f)))
    return out, 1200 * np.log2(f / fn[i1])


def mechanism(ver):
    """Which one quantity explains the transfer: the bore's hold on h1, on h1-h4 (weights 1/h),
    or the blowing pressure. log T fitted by least squares on cells whose note follows the lip
    (r >= 0.5), one slope for every dynamic, one intercept each; leave-one-out error."""
    res = json.loads((OUT / f"transfer33-{ver}.json").read_text())
    pb = OUT / f"transfer33b-{ver}-long.json"
    if pb.exists():                 # the nine seeds pooled (`transfer2`), when it has been run
        rb = json.loads(pb.read_text())
        for k in list(res):
            rs = [v for kk, v in rb.items() if kk.rsplit("-", 1)[0] == k]
            if rs:
                oi, ii, oo = (sum(r[x] for r in rs) for x in ("oi", "ii", "oo"))
                res[k] = dict(res[k], T=oi / ii, r=oi / np.sqrt(ii * oo))
    P = LT.tb_params(ver)
    rows = []
    for k, r in res.items():
        t, d = int(k.split("-")[0]), k.split("-")[1]
        K, cents = stiffness(t, P)
        q = LT.note_params(P, t, d) if P.get("note_table") else P
        g = q["gamma"][d] if isinstance(q["gamma"], dict) else q["gamma"]
        rows.append(dict(cell=k, t=t, d=d, T=r["T"], r=r["r"], K1=K[0], Kw=sum(x / h for h, x in zip((1, 2, 3, 4), K)), cents=cents, gamma=g))
    print("cell    T      r      h1 off its mode  hold h1  hold h1-h4  gamma")
    for x in sorted(rows, key=lambda x: (DYNS.index(x["d"]), x["t"])):
        print(f"  {x['cell']:6s} {x['T']:+.3f}  {x['r']:+.2f}   {x['cents']:+6.0f} c     {x['K1']:6.1f}   {x['Kw']:6.1f}     {x['gamma']:.2f}")
    use = [x for x in rows if x["r"] >= 0.5 and x["T"] > 0]
    y = np.log([x["T"] for x in use])
    for name in ("K1", "Kw", "gamma"):
        X = np.column_stack([np.log([x[name] for x in use])] + [[1.0 if x["d"] == d else 0.0 for x in use] for d in DYNS])
        keep = X[:, 1:].any(axis=0)
        X = X[:, [True] + list(keep)]
        b, *_ = np.linalg.lstsq(X, y, rcond=None)
        res_ = y - X @ b
        loo = []
        for i in range(len(y)):
            m = np.arange(len(y)) != i
            bi, *_ = np.linalg.lstsq(X[m], y[m], rcond=None)
            loo.append(y[i] - X[i] @ bi)
        ss = float(np.sum((y - y.mean()) ** 2))
        print(f"  log T on log {name:5s}: slope {b[0]:+.2f}, R2 {1 - np.sum(res_ ** 2) / ss:.2f}, leave-one-out rms {np.sqrt(np.mean(np.square(loo))):.2f} (x{np.exp(np.sqrt(np.mean(np.square(loo)))):.2f})"
              f"  on {len(y)} cells; B-flat 2 mf / D3 mf predicted x{np.exp(b[0] * (np.log([x[name] for x in rows if x['cell'] == '46-mf'][0]) - np.log([x[name] for x in rows if x['cell'] == '50-mf'][0]))):.1f}")
    X = np.column_stack([np.ones(len(y))])
    print(f"  no quantity (one mean over every cell) rms {np.std(y):.2f}")
    return rows


def drive(ver, midi, dyn, seed_k, dur=2.5):
    """The lip's slow drive (cents, at SR * OS) of a stored render, made again without the lip loop:
    `tb_controls` with the parameters `tb_synth` gives it (note table, cell switches, low notes)."""
    name = f"{ver}r{seed_k}" if seed_k else ver
    p = dict(LT.tb_params(name))
    seed = LT.S._seed(midi, dyn) + int(p.get("seed_offset") or 0)
    if p.get("note_table"):
        p = LT.note_params(p, midi, dyn)
    if p.get("cell_params") and (midi, dyn) in p["cell_params"]:
        p = dict(p, **p["cell_params"][(midi, dyn)])
    if p.get("low_notes") and C.midi_hz(midi) < p["low_notes"][0]:
        lo_ = dict(p["low_notes"][1])
        lo_.pop("overshoot", None)
        if isinstance(lo_.get("lip_gain"), dict):
            lo_["lip_gain"] = lo_["lip_gain"].get(dyn, p.get("lip_gain", 1.0))
        p = dict(p, **lo_)
    sr2 = LT.SR * LT.OS
    n = int((LT.S.PRE + dur + p["t_release"] + 0.3) * sr2)
    LT.tb_controls(n, sr2, dur, dyn, p, seed)
    lg = p.get("lip_gain", 1.0)
    lg = lg.get(dyn, 1.0) if isinstance(lg, dict) else lg
    return np.asarray(LT.LAST["cents_slow"], float) * lg, float(lg)


def transfer2(ver, seeds, long=True):
    """T from the stored renders on several seeds: the note's slow pitch regressed on the lip's slow
    drive made again (`drive`), over 0.35 s to 2.2 s after the onset (long) or 33.0's 1.2 s; one
    slope per cell over the seeds pooled, and its spread over the seeds."""
    from soundlab import audio
    p_ = OUT / f"transfer33b-{ver}-{'long' if long else 'w'}.json"
    res = json.loads(p_.read_text()) if p_.exists() else {}
    for d in DYNS:
        for t in TARGETS:
            for sd in seeds:
                k = f"{t}-{d}-{sd}"
                if k in res:
                    continue
                pth = C.OUT / "renders" / (f"trombone-{ver}r{sd}" if sd else f"trombone-{ver}") / f"trombone-{t}-{d}.wav"
                if not pth.exists():
                    continue
                y = audio.read(pth, C.SR, channels=1)[0][:, 0].astype(float)
                cs, lg = drive(ver, t, d, sd)
                os_ = LT.OS
                a, b, t_end = window(y, C.SR)
                if long:
                    b = min(a - T0 + 2.2, t_end - 0.1)
                out = slow(track(y, C.SR, C.midi_hz(t), a, b))
                starts = range(int(a * C.SR), int(b * C.SR) - N, HOP)
                inn = slow(np.array([cs[min(int((s0 + N / 2) * os_), len(cs) - 1)] for s0 in starts]))
                m = min(len(out), len(inn))
                res[k] = {"oi": float(np.dot(out[:m], inn[:m])), "ii": float(np.dot(inn[:m], inn[:m])),
                          "oo": float(np.dot(out[:m], out[:m])), "n": m, "lg": lg}
                p_.write_text(json.dumps(res, indent=0))
    print("cell    T pooled  (per seed)                                   r pooled  lip_gain")
    for d in DYNS:
        for t in TARGETS:
            rs = [res[f"{t}-{d}-{sd}"] for sd in seeds if f"{t}-{d}-{sd}" in res]
            if not rs:
                continue
            oi, ii, oo = (sum(r[x] for r in rs) for x in ("oi", "ii", "oo"))
            print(f"  {t}-{d:2s}  {oi / ii:+.3f}   (" + " ".join(f"{r['oi'] / max(r['ii'], 1e-9):+.2f}" for r in rs)
                  + f")   {oi / np.sqrt(ii * oo):+.2f}   {rs[0]['lg']:.1f}")
    return res


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
