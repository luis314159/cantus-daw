"""Round 32: where each cell's steepening sits against shock onset.

  python -I tb_law32.py sigma v74 [41-ff,46-mf,...]

Renders each cell once (seed 0) with `steepen_split` watched. On the forward wave it is given
(Pa, after `p_ref` and the knots), over the steady window 0.5-2.0 s after the tongue, it reads:
- the shock-formation ratio from the wave's slope, sigma_s = beta L S99 / (rho c^3), where S99 is
  the 99th percentile of |dp/dt| and L the path `steepen_split` steps along (sigma_s >= 1: a shock
  forms before the bell's throat);
- the same from the amplitude, sigma_a = beta omega A99 L / (rho c^3), as a sinusoid would form one;
- the steepened part's share of the radiated level, `info["shock_share"]`.
A json per version in TB_ATTACK_OUT.

  python -I tb_law32.py onset peak32.txt

Reads `tb_f2_31.py curve` output and prints, per take and model, the loudness at 100 and 150 ms, the
peak over 100-300 ms, the late level (600-1000 ms) and the overshoot (peak / late): the onset peak
measured against the note's own later level, so a take that fades over the note is not read as one.

  python -I tb_law32.py wander v74 1,2,3,4,5,6,7,8

From the stored renders (W2_OUT/renders/trombone-<ver>r<seed>), per cell: the slow pitch wander
(`m:pitch 0.3-2 Hz`, cents), the slow level wander (`m:colour 0.3-2 Hz`), the grain (`m:grain`) and the
air at 0.2-1 and 4-8 kHz, the seeds' median and range beside the cell's takes, and v74's lip knots
(`lip_gain` x `fluct_cents`: the lip's own wander). Does the model wander more than the takes where
the listener fails, and does it follow the lip's knots?

  python -I tb_law32.py ratios v74 1,2,3,4,5,6,7,8

The same stored readings as ratios: the slow pitch wander over the takes' median, the level wander and
grain over the takes' largest, the air at 4-8 kHz over the takes' highest, the partials' smear at 6 kHz
(6000 / f0 x the slow pitch wander, cents x harmonic number) beside the takes', and sigma_s from `sigma`.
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

CAP = {}
_orig = LT.steepen_split


def _watch(pf, sr, bore, beta=1.2, n_steps=12, loss=1.0):
    CAP.update(pf=np.asarray(pf, float).copy(), beta=beta,
               L=float(np.sum(bore.dxs[(np.arange(len(bore.r)) >= bore.i_lp) & (np.arange(len(bore.r)) < bore.i_bell)])))
    return _orig(pf, sr, bore, beta, n_steps, loss)


LT.steepen_split = _watch
ALL = [(m, d) for d in ("pp", "mf", "ff") for m in (41, 46, 50, 55, 60, 65, 70)]


def sigma(ver, cells=ALL):
    out = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack")) / f"law32-{ver}.json"
    res = json.loads(out.read_text()) if out.exists() else {}
    for midi, dyn in cells:
        k = f"{midi}-{dyn}"
        if k not in res:
            CAP.clear()
            y, info = LT.tb_render(midi, dyn, 2.5, version=ver)
            if "pf" not in CAP:
                res[k] = {"sigma_s": None}
            else:
                pf, SR = CAP["pf"], LT.SR
                a, b = int((LT.S.PRE + 0.5) * SR), int((LT.S.PRE + 2.0) * SR)
                seg = pf[a:b]
                S99 = float(np.percentile(np.abs(np.diff(seg)) * SR, 99))
                A99 = float(np.percentile(np.abs(seg), 99))
                f = 440 * 2 ** ((midi - 69) / 12)
                den = LT.RHO * LT.C ** 3
                res[k] = {"sigma_s": CAP["beta"] * CAP["L"] * S99 / den,
                          "sigma_a": CAP["beta"] * 2 * np.pi * f * A99 * CAP["L"] / den,
                          "A99": A99, "L": CAP["L"], "shock_share": float(info.get("shock_share", np.nan))}
            out.write_text(json.dumps(res, indent=1))
        r = res[k]
        if r.get("sigma_s") is None:
            print(f"  {k:7s} no steepening", flush=True)
        else:
            print(f"  {k:7s} sigma_s {r['sigma_s']:5.2f}  sigma_a {r['sigma_a']:5.2f}  A99 {r['A99']:7.0f} Pa  shock share {r['shock_share']:.3f}", flush=True)
    return res


def onset(path):
    import re
    rows, cell, name = {}, None, None
    for ln in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"^(\d+) (\w+):", ln)
        if m:
            cell = f"{m.group(1)} {m.group(2)}"
            rows[cell] = []
            continue
        m = re.match(r"^  (model \S+|\S+ \d+ \w+ \S+)\s+rise\s+(\d+).*slope\s+([-+\d.]+)", ln)
        if m:
            name = (m.group(1), int(m.group(2)), float(m.group(3)))
            continue
        m = re.match(r"^\s+N %\s+(.*)", ln)
        if m and name:
            rows[cell].append((name, [int(x) for x in m.group(1).split()]))
            name = None
    for c, rs in rows.items():
        print(c)
        for (n, rise, sl), v in rs:
            pk, late = max(v[2:6]), sum(v[7:10]) / 3
            print(f"  {n:34s} rise {rise:4d}  N100 {v[2]:4d} N150 {v[3]:4d}  peak100-300 {pk:4d}  "
                  f"late600-1000 {late:5.0f}  over {100 * pk / late:4.0f}%  slope {sl:+6.1f}")


WK = (("pitch", "m:pitch 0.3-2 Hz (cents)"), ("colour", "m:colour 0.3-2 Hz (dB)"),
      ("grain", "m:grain, level 2-20 Hz (dB)"), ("air.2-1", "air 0.2-1 kHz (dB)"), ("air4-8", "air 4-8 kHz (dB)"))


def wander(ver, seeds):
    from soundlab import audio, battery
    import w2common as C
    import listener_w2 as L
    out = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack")) / f"wander32-{ver}.json"
    res = json.loads(out.read_text()) if out.exists() else {}
    P = LT.tb_params(ver)
    for (note, c), es in sorted(L.cells("trombone").items(), key=lambda kv: (kv[0][1], kv[0][0])):
        dyn = L.MODEL_DYN[c]
        refs = [L.ref_readings(e) for e in es]
        refs = [r for r in refs if "error" not in r]
        for sd in seeds:
            tag = f"{note}-{dyn}-{sd}"
            if tag in res:
                continue
            pth = C.OUT / "renders" / f"trombone-{ver}r{sd}" / f"trombone-{note}-{dyn}.wav"
            if not pth.exists():
                continue
            y = audio.read(pth, LT.SR, channels=1)[0][:, 0]
            m = battery.readings(y, LT.SR, C.midi_hz(note), anechoic=any(e["anechoic"] for e in es))
            res[tag] = {k: (None if m.get(key) is None else float(m[key])) for k, key in WK}
            out.write_text(json.dumps(res, indent=0))
        q = LT.note_params(P, note, dyn)
        lg = q.get("lip_gain")
        lg = lg.get(dyn) if isinstance(lg, dict) else lg
        row = f"{note}-{dyn:2s} lip {lg:3.1f}x{q.get('fluct_cents', 0):3.1f}c"
        for k, key in WK:
            tv = [r[key] for r in refs if r.get(key) is not None and np.isfinite(r[key])]
            mv = [res[f"{note}-{dyn}-{sd}"][k] for sd in seeds if f"{note}-{dyn}-{sd}" in res and res[f"{note}-{dyn}-{sd}"][k] is not None]
            if tv and mv:
                row += f" | {k} takes {min(tv):6.2f}..{max(tv):6.2f} model {np.median(mv):6.2f} ({min(mv):6.2f}..{max(mv):6.2f})"
        print(row, flush=True)
    return res


def ratios(ver, seeds):
    import w2common as C
    import listener_w2 as L
    d0 = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
    res = json.loads((d0 / f"wander32-{ver}.json").read_text())
    law = json.loads((d0 / f"law32-{ver}.json").read_text())
    K = dict(WK)
    print("cell    f0  pitch model / takes' median   colour / max  grain / max  air4-8 - max  smear model takes  sigma_s")
    for (n, c), es in sorted(L.cells("trombone").items(), key=lambda kv: (kv[0][1], kv[0][0])):
        d, f0 = L.MODEL_DYN[c], C.midi_hz(n)
        refs = [L.ref_readings(e) for e in es]
        tk = lambda k: [r[K[k]] for r in refs if np.isfinite(r.get(K[k], np.nan))]
        md = lambda k: float(np.median([res[f"{n}-{d}-{s}"][k] for s in seeds]))
        pm, pt = md("pitch"), float(np.median(tk("pitch")))
        print(f"{n}-{d}  {f0:5.0f}  {pm:5.2f} / {pt:4.2f} = {pm / pt:4.1f}         {md('colour') / max(tk('colour')):4.1f}"
              f"         {md('grain') / max(tk('grain')):4.1f}        {md('air4-8') - max(tk('air4-8')):+6.1f}"
              f"    {6000 / f0 * pm:5.0f} {6000 / f0 * pt:5.0f}     {law[f'{n}-{d}']['sigma_s']:.2f}")


def main(argv):
    if argv and argv[0] == "ratios":
        ratios(argv[1], [int(x) for x in argv[2].split(",")])
        return 0
    if argv and argv[0] == "wander":
        wander(argv[1], [int(x) for x in argv[2].split(",")])
        return 0
    if argv and argv[0] == "onset":
        onset(argv[1])
        return 0
    if argv and argv[0] == "sigma":
        cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2 else ALL)
        sigma(argv[1], cells)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
