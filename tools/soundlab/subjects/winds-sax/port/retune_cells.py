"""Round 29: tune again only some cells of the shipped tuning table, every other cell kept to the bit.

`tune_halitus.py --only ... --write` writes the table from its work directory's JSON, so it needs the
JSON of the last full tuning; the shipped table (`halitus_tuning.rs`) has since been refinished by hand
of tools (`refinish_halitus.py`, round 25's moves). This reads the shipped table back, tunes the cells
named with `tune_halitus.py` in a work directory of their own, and writes the table with those cells
replaced, its STATE extended and its note kept.

    python -I tools/soundlab/subjects/winds-sax/port/retune_cells.py <work dir> --only alto:70:mf,...
        --state "; round 29 (v64): ..." [--exe <exe>] [--jobs 2] [--starts 1.71 ...]

Any other option (`--starts`, `--keep-start`, `--gammas`, ...) goes to `tune_halitus.py` as it is.
"""
import argparse
import ast
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import halitus_tuning_rs as T  # noqa: E402
from emit_halitus import RANGE, DYNS  # noqa: E402


def read_table():
    src = T.OUT.read_text(encoding="utf-8")
    state = re.search(r'pub const STATE: &str = "(.*)";', src).group(1)
    note = re.search(r'";\n/// (.*)\nconst ALTO', src)
    table = {}
    for inst in ("alto", "tenor"):
        body = re.search(rf"const {inst.upper()}: \[\[\[f64; 5\]; 5\]; \d+\] = (\[.*?\n\]);", src, re.S).group(1)
        table[inst] = ast.literal_eval(body.replace("\n", ""))
    return table, state, note.group(1) if note else ""


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--only", required=True)
    ap.add_argument("--state", required=True)
    ap.add_argument("--exe", default=None)
    ap.add_argument("--jobs", type=int, default=2)
    a, rest = ap.parse_known_args(argv)
    table, state, note = read_table()
    cmd = [sys.executable, "-I", str(HERE / "tune_halitus.py"), a.work, "--only", a.only, "--jobs", str(a.jobs)] + rest
    if a.exe:
        cmd += ["--exe", a.exe]
    subprocess.run(cmd, check=True)
    entries = json.loads((Path(a.work) / "tuning.json").read_text(encoding="utf-8"))["entries"]
    failed = []
    for cellname in a.only.split(","):
        inst, midi, dyn = cellname.split(":")
        r = entries[f"{inst}/{midi}/{dyn}"]
        old = table[inst][int(midi) - RANGE[inst][0]][DYNS.index(dyn)]
        new = T.cell(r)
        table[inst][int(midi) - RANGE[inst][0]][DYNS.index(dyn)] = new
        print(f"{cellname}: {old} -> {new} {'ok' if r['ok'] else 'FAILED'}", flush=True)
        if not r["ok"]:
            failed.append(cellname)
    if failed:
        note = note + " Round 29: failed (played as their first full render): " + ", ".join(failed)
    T.write(table, state + a.state, note)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
