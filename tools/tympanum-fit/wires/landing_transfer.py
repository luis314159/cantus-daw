"""Bar 1 of the new Spread law (study.md, «The bar for the new law»): one drum's off-centre
change predicted from another's over f/f0. usage: python -I landing_transfer.py <landing-study.json>"""
import json, sys
import numpy as np
J = json.load(open(sys.argv[1])); HZ = np.array(J["hz"]); F0 = dict(snare=228.0, snareoff=226.0, htom=181.6, ltom=113.7)
def cur(d, k): return np.mean([r[k] for r in J["rows"] if r["drum"] == d and r["mic"] in ("oh", "mid")], axis=0)
for a, b in [("htom", "ltom"), ("ltom", "htom"), ("snareoff", "snare")]:
    for k in ("soft", "hard"):
        r = HZ / F0[b]; m = (r >= .9) & (r <= 8); t = cur(b, k)[m]
        p = np.interp(np.log(r[m]), np.log(HZ / F0[a]), cur(a, k)); L = 3 * np.log2(HZ[m] / 1000)
        tilt = t - L * (t @ L) / (L @ L); rm = lambda e: float(np.sqrt(np.mean(e ** 2)))
        ok = rm(p - t) < min(rm(t), rm(tilt))
        print(f"{a}->{b} {k}: law {rm(p-t):.2f}  none {rm(t):.2f}  tilt {rm(tilt):.2f}  {'PASS' if ok else 'FAIL'}  corr {np.corrcoef(p,t)[0,1]:.2f}")
