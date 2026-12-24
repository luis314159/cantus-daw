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


def main(argv):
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
