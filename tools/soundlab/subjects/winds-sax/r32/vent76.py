"""vent76.py (round 33, B): one arm, chosen by physics, not by the cells: the level-dependent loss exists in every
open hole whatever its size, so the PRESENT vents (radius 2.0 mm, chimney 8 mm, both vents) plus Kh = 0.5 (as in
vent71's M2: one quasi-linear step from the present vent's own run), the base's places (body vent at each
fingering's mode-2 node, neck 0.03 / 0.02). Judged only on the held-out cells against the base's 320 table.

Held out: every cell but round 32's 36 (alto 71-74, 79, 80; tenor 65-69, 75; at pp, mf, ff), i.e. 284 cells. The
first register's 160 never open a vent (`Horn.walk` places it only for register 2), so they are the base's by
construction; the run covers the 124 held-out cells of the second register. Lines labelled M1 are the base's vent
run again (for the pressure), M2 the arm.

    vent76.py <inst> [skip k of n]
"""
import sys

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import vent71 as V  # noqa: E402

V.GEOM = {"neck": (0.002, 0.008), "body": (0.002, 0.008)}
TESTED = {(i, m, d) for i, ms in (("alto", (71, 72, 73, 74, 79, 80)), ("tenor", (65, 66, 67, 68, 69, 75)))
          for m in ms for d in ("pp", "mf", "ff")}
REG2 = {"alto": range(65, 81), "tenor": range(60, 76)}

if __name__ == "__main__":
    inst = sys.argv[1]
    for midi in REG2[inst]:
        for dyn in ("pp", "p", "mf", "f", "ff"):
            if (inst, midi, dyn) not in TESTED:
                V.main("M2", "n03", [(inst, midi)], [dyn])
