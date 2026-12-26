"""engine_stamp.py (round 34): refuse a Halitus tool binary that was not built from this tree.

`halitus_render` and `halitus_phrase` answer `--version` with
`halitus <model> dsp <n> src <16 hex> files <a,b,...>` (`examples/halitus_stamp/stamp.rs`): the
model's version, `DSP_VERSION` and an FNV-1a 64 hash of the voice's source files as compiled. This
module hashes the same files of the working tree the same way and compares. On 2026-12-25 the
release examples were built with a refuted bore's data; the data was put back a second later and
the binaries went on playing it under v64's name (alto mf 60/64/67/72 at +54/+88/+28/+161 cents).

    from engine_stamp import check
    check(exe)                    # SystemExit with the reason, or the stamp line

    engine_stamp.py <exe>         # prints both stamps, exits 1 on a mismatch

A trial binary built from other sources (a copy run while the tree is rebuilt) is taken only when
HALITUS_TRIAL_SRC names its exact hash; it is then reported as a trial, never as the tree's.
"""
import os
import subprocess
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[5] / "crates" / "cantus-dsp" / "src"


def tree_files():
    """Every non-test `src/halitus*` file of the tree, by name, sorted."""
    return sorted(p.name for p in SRC.glob("halitus*") if p.is_file() and "test" not in p.name
                  and p.suffix in (".rs", ".bin") and p.name != "halitus_loop_ref.bin")


def tree_hash(names):
    h = 0xCBF29CE484222325
    for name in names:
        for b in name.encode() + b"\0" + (SRC / name).read_bytes() + b"\0":
            h ^= b
            h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def binary_stamp(exe):
    # stdin closed: a binary from before the stamp reads requests from it and ends at its end
    r = subprocess.run([str(exe), "--version"], capture_output=True, text=True, timeout=60,
                       stdin=subprocess.DEVNULL)
    line = r.stdout.strip()
    if r.returncode != 0 or not line.startswith("halitus "):
        return None
    return line


def check(exe):
    """The binary's stamp line if it matches this tree; SystemExit otherwise."""
    line = binary_stamp(exe)
    if line is None:
        raise SystemExit(f"{exe}: no stamp (built before round 34's `--version`): rebuild it from this tree")
    w = line.split()
    stamp = dict(zip(w[0::2], w[1::2]))
    names = stamp.get("files", "").split(",")
    if names != tree_files():
        raise SystemExit(f"{exe}: its files {names} are not the tree's {tree_files()}: "
                         "update examples/halitus_stamp/stamp.rs and rebuild")
    want = f"{tree_hash(names):016x}"
    if stamp.get("src") != want and stamp.get("src") == os.environ.get("HALITUS_TRIAL_SRC"):
        print(f"TRIAL binary, not this tree ({want}): {line}", file=sys.stderr)
        return line + " TRIAL"
    if stamp.get("src") != want:
        raise SystemExit(f"{exe}: built from other sources (binary {stamp.get('src')}, tree {want}; {line}): "
                         "rebuild it from this tree")
    return line


if __name__ == "__main__":
    exe = sys.argv[1]
    print("binary:", binary_stamp(exe))
    print("tree:   src", f"{tree_hash(tree_files()):016x}", "files", ",".join(tree_files()))
    try:
        print("OK", check(exe))
    except SystemExit as e:
        print("REFUSED", e)
        sys.exit(1)
