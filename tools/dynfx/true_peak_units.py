"""How far the released units that hold a true-peak ceiling pass it (docs/round51/tonsor-guard.md):
the plug-ins themselves, through `clap_unit.py`, and the study's own judge.

    python -I -X utf8 tools/dynfx/true_peak_units.py FOLDER_OF_CLAPS OUT.csv [jobs]
"""
import csv
import glob
import os
import sys
from concurrent.futures import ProcessPoolExecutor

for v in ("OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ.setdefault(v, "1")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tonsor_material as mat  # noqa: E402
from clap_unit import Unit  # noqa: E402
from tonsor_copy import db, true_peak  # noqa: E402
from tonsor_guards import judge  # noqa: E402

SR, CEILING = 48_000, -1.0
CASES = [("Tonsor", f"{2 ** k}x", {"Curve": 0, "Oversampling": k}, "Drive") for k in (0, 2)] + [
    ("Terminus", "Clean", {}, "Gain"), ("Terminus", "Loud", {"Style": 2}, "Gain"),
    ("Terminus", "Loud, clipper", {"Style": 2, "Clipper": 1}, "Gain"),
    ("Culmen", "as it comes", {}, "Drive")]


def one(a):
    folder, piece, (name, how, sets, drive) = a
    unit, rows = Unit(glob.glob(f"{folder}/**/Cantus {name}.clap", recursive=True)[0], SR), []
    x = mat.faded(mat.piece(piece, SR), SR)
    for d in (4, 8, 18):
        unit.set(**{**sets, drive: d, "Ceiling": CEILING, "True peak": 1})
        ys = unit.run(x)
        rows.append([name, how, piece, d, unit.late] + [
            round(float(max(db(read(y)) for y in ys) - CEILING), 3) for read in (judge, true_peak)])
    return rows


if __name__ == "__main__":
    folder, out = sys.argv[1:3]
    work = [(folder, p, case) for case in CASES for p in mat.REAL + mat.MADE]
    with ProcessPoolExecutor(int(sys.argv[3]) if len(sys.argv) > 3 else 4) as ex:
        rows = [r for part in ex.map(one, work) for r in part]
    with open(out, "w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows([["unit", "setting", "piece", "drive", "latency", "over", "over by the crate's reference"]] + rows)
    print(len(rows), "rows")
