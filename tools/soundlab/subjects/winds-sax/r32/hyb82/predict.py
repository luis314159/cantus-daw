"""hyb82 task 3: the measure-based prediction per trial (not on the page)."""
import sys
sys.dont_write_bytecode = True
import json
from pathlib import Path
W = Path("C:/projects/winds-archive/rust-work/r29/hyb82")
key = json.loads((W / "key.json").read_text(encoding="utf-8"))
S = json.loads((W / "summary.json").read_text(encoding="utf-8"))
out = []
for t in key["trials"]:
    d = S["notes"][t["note"]]["dist"]
    A, B = t["A"], t["B"]
    dA, dB = d[A]["total"], d[B]["total"]
    grp = t["what"].split()[0]
    g = "total" if grp == "all" else grp
    pred = "A" if dA < dB else "B"
    line = (f"trial {t['trial']}: {t['note']} {t['what']}: A={A} B={B}; distance to real pool (scale units, rms of 14 features) "
            f"A {dA:.2f} B {dB:.2f} -> predicts {pred} by {abs(dA - dB):.2f}; own group ({g}) A {d[A][g]:.2f} B {d[B][g]:.2f}; "
            f"guard features A {d[A]['guard']:.2f} B {d[B]['guard']:.2f}")
    out.append(line)
    print(line)
(W / "prediction.txt").write_text("\n".join(out), encoding="utf-8")
