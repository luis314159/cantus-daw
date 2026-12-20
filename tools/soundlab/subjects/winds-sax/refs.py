"""The saxophone subject's reference catalogue (`references.json`) from the winds sets' notes
tables (`tools/sound-refs/sources/winds/<set>/notes.tsv`, written by the references' own
`make_notes.py`): W0 takes the Iowa alto's single notes (1997, vibrato and not; all ff — its pp
and mf exist only as chromatic runs), VCSL's tenor sustains (vl1 / vl2 / vl3 -> p / mf / f;
its vibrato takes name no dynamic: mf), Good-sounds' alto and tenor "good-sound" notes (one
player, raul; dynamics not labelled: mf; CC BY 4.0 by the owner's ruling), TinySOL's alto
(pp / mf / ff, no vibrato), Karoryfer's Weresax alto (clean condenser, p / f, first round
robin) and SaxTimbre's tenor long tones (vibrato and not; VerySoft..VeryLoud -> pp..ff). A
file already in references.json keeps its measurement.

    python -I refs.py catalogue [--refs <root>]      # writes references.json beside this file

Each file's note is **measured** (the lab's track, the median of its steady part) and the MIDI
note nearest to it kept with its name and the cents off: the sets name notes by different
octave conventions (VCSL's tenor "A#1" sounds A-sharp 2), and a measured note cannot be
misnamed. A file whose pitch cannot be read is left out and said.
"""
import csv
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from soundlab import audio  # noqa: E402
from soundlab.features import Note  # noqa: E402
from soundlab.subject import REPO, expand  # noqa: E402

SOURCES = REPO / "tools" / "sound-refs" / "sources" / "winds"
F_RANGE = (80.0, 1400.0)
VCSL_DYN = {"vl1": "p", "vl2": "mf", "vl3": "f"}
SAXTIMBRE_DYN = {"VerySoft": "pp", "Soft": "p", "Medium": "mf", "Loud": "f", "VeryLoud": "ff"}


def rows(set_id):
    p = SOURCES / set_id / "notes.tsv"
    lines = [ln for ln in p.read_text(encoding="utf-8").splitlines() if not ln.startswith("#")]
    return list(csv.DictReader(lines, delimiter="\t"))


def picks():
    """(set, row, inst, art, dyn) of every file W0 takes."""
    out = []
    for r in rows("iowa"):
        if r["path"].startswith("alto-pitches/"):
            art = "vib" if "vibrato" in r["articulation"] and "non-vibrato" not in r["articulation"] else "nonvib"
            out.append(("iowa", r, "iowa-alto-1997", art, r["dynamic"]))
    for r in rows("vcsl"):
        if r["kind"] == "sax-tenor" or "Tenor Saxophone" in r["path"]:
            if r["articulation"].startswith("sustain"):
                art = "nonvib" if "non-vibrato" in r["articulation"] else "vib"
                out.append(("vcsl", r, "vcsl-tenor-brett", art, VCSL_DYN.get(r["dynamic"]) or "mf"))
    for r in rows("good-sounds"):
        if r["kind"] in ("sax-alto", "sax-tenor") and r["articulation"].startswith("good-sound"):
            out.append(("good-sounds", r, f"gs-{r['kind'][4:]}-raul", "plain", "mf"))
    for r in rows("tinysol"):
        if r["kind"] == "sax-alto" and r["articulation"] == "ordinario":
            out.append(("tinysol", r, "tinysol-alto", "nonvib", r["dynamic"]))
    for r in rows("karoryfer"):
        if r["kind"] == "sax-alto" and r["articulation"] == "sustain, clean condenser" and "_rr1_" in r["path"]:
            out.append(("karoryfer", r, "weresax-alto", "plain", r["dynamic"]))
    for r in rows("saxtimbre"):
        if r["articulation"].startswith("long tone"):
            art = "nonvib" if "non-vibrato" in r["articulation"] else "vib"
            out.append(("saxtimbre", r, "saxtimbre-tenor", art, SAXTIMBRE_DYN.get(r["dynamic"], "mf")))
    return out


def measure(path):
    x, sr = audio.read(path, 48000, channels=1)
    b = Note(x[:, 0], sr, "sustained", F_RANGE).base()
    if not b:
        return None
    f = float(b["f0_hz"])
    m = 69 + 12 * np.log2(f / 440.0)
    return int(round(m)), float(100 * (m - round(m))), f


def catalogue(root, known=None):
    """Every pick measured (or its measurement taken from `known`: {path: entry})."""
    root = Path(root)
    known = known or {}
    out, skipped = [], []
    for set_id, r, inst, art, dyn in picks():
        rel = f"winds/{set_id}/{r['path']}"
        if rel in known:
            k = known[rel]
            got = (k["note"], k["cents"], k["f0_hz"])
        else:
            got = measure(root / rel)
        if got is None:
            skipped.append(rel)
            continue
        note, cents, f = got
        out.append({"path": rel, "source": r["instrument"], "credit": r["credit"],
                    "licence": "Iowa-MIS" if set_id == "iowa" else r["licence"].split()[0],
                    "inst": inst, "art": art, "note": note, "dyn": dyn,
                    "note_named": r["note"], "cents": round(cents, 1), "f0_hz": round(f, 2)})
        print(f"  {rel}: {note} ({cents:+.0f} c) named {r['note']}", flush=True)
    for s in skipped:
        print(f"  left out (no pitch read): {s}")
    return out


def main(argv):
    if argv and argv[0] == "catalogue":
        root = argv[argv.index("--refs") + 1] if "--refs" in argv else expand("$SOUNDLAB_REFS")
        old = HERE / "references.json"
        known = {e["path"]: e for e in json.loads(old.read_text(encoding="utf-8"))} if old.exists() else {}
        cat = catalogue(root, known)
        (HERE / "references.json").write_text(json.dumps(cat, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{len(cat)} references -> {HERE / 'references.json'}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
