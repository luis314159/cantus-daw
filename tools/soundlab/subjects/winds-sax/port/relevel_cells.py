"""Round 29: move only the level of some cells of the shipped tuning table, every other number kept to the bit.

A cell's level is a gain on the rendered note (dB), so moving it changes the loudness and nothing of the tone; the
held level (dB re full scale, read by the lip leak and the colour wander) moves with it, as `tune_halitus.py`'s
`finish` measures it on the scaled note; the pivot (a power-weighted octave) does not depend on the gain.

    python -I tools/soundlab/subjects/winds-sax/port/relevel_cells.py --cells alto:73:mf=-2.0,... --state "; ..."
"""
import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import halitus_tuning_rs as T  # noqa: E402
from emit_halitus import RANGE, DYNS  # noqa: E402
from retune_cells import read_table  # noqa: E402


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--cells", required=True)
    ap.add_argument("--state", required=True)
    a = ap.parse_args(argv)
    table, state, note = read_table()
    for item in a.cells.split(","):
        cellname, db = item.split("=")
        inst, midi, dyn = cellname.split(":")
        row = table[inst][int(midi) - RANGE[inst][0]]
        old = list(row[DYNS.index(dyn)])
        new = old[:2] + [old[2] + float(db), old[3] + float(db)] + old[4:]
        row[DYNS.index(dyn)] = new
        print(f"{cellname}: level {old[2]:.4f} -> {new[2]:.4f}, held {old[3]:.4f} -> {new[3]:.4f}", flush=True)
    T.write(table, state + a.state, note)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
