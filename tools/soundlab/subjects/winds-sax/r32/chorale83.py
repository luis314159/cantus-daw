"""chorale83.py (round 34, item 4): a ChoraleBricks alto line to a note list for the engine's
`halitus_phrase` example, and the same stretch of the real take beside it.

ChoraleBricks (Stefan Balke, Axel Berndt, Meinard Mueller, International Audio Laboratories Erlangen,
TISMIR 8(1), 2025, DOI 10.5334/tismir.252; Zenodo 10.5281/zenodo.20849469), CC BY 4.0. Credit line for
anything made from it: "ChoraleBricks, Balke, Berndt & Mueller (AudioLabs Erlangen), CC BY 4.0".

The notes CSV (`start_sec;end_sec;dur_sec;pitch;...;pitch_dev_cents;midi_velocity`): `pitch` is the
sounding MIDI note (01_as G4 reads 396.6 Hz in its f0 CSV, 392 Hz + 20 c), `pitch_dev_cents` the player's
offset from A 440. The annotations leave 5-60 ms between notes the player joins; the line is marked a
legato chorale line. So the converter's one rule, declared, not tuned on the model:
  - a note followed by a DIFFERENT pitch within GAP_SLUR s is held 20 ms into the next (the engine slurs
    a note that starts before the last one ends);
  - a note followed by the SAME pitch, or after a longer gap (a breath), is tongued as written.
Every note plays at mf (velocity 64/127): the takes carry no dynamic marking and the velocity column is
100 throughout. The take's tuning: the median of `pitch_dev_cents`, passed to the engine as `fine`.

    chorale83.py survey
    chorale83.py make <song> <01|02> <first note> <last note> <out dir>

`survey` lists each alto track's phrases (runs between gaps of >= GAP_BREATH s) of 10-15 s.
`make` writes notes.txt (the engine's input), real.wav (the take's stretch, 0.3 s before the first note
to 1.0 s after the last, its own sample rate), and meta.json (fine cents, the rule's counts, the credit).
"""
import csv
import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path("F:/projects/cantus-refs/winds/chorale-bricks/01_AudioAndAnnotations")
GAP_SLUR = 0.10      # s: under this, a change of pitch is a slur
GAP_BREATH = 0.25    # s: at or over this, a phrase boundary (a breath)
VEL = 64.0 / 127.0   # mf in `dyn_of_velocity`
LEAD = 0.3           # s of the take before the first note; the engine's list starts there too
CREDIT = "ChoraleBricks, Balke, Berndt & Mueller (AudioLabs Erlangen), CC BY 4.0"


def notes(song, part):
    with open(ROOT / song / "annotations" / f"{part}_as_notes.csv", encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter=";"))
    return [(float(r["start_sec"]), float(r["end_sec"]), int(r["pitch"]), float(r["pitch_dev_cents"]))
            for r in rows]


def phrases(ns):
    """Runs of note indices between breaths (gaps >= GAP_BREATH)."""
    out, s = [], 0
    for i in range(1, len(ns) + 1):
        if i == len(ns) or ns[i][0] - ns[i - 1][1] >= GAP_BREATH:
            out.append((s, i - 1))
            s = i
    return out


def survey():
    for song in sorted(p.name for p in ROOT.iterdir() if p.is_dir()):
        for part in ("01", "02"):
            if not (ROOT / song / "annotations" / f"{part}_as_notes.csv").exists():
                continue
            ns = notes(song, part)
            ph = phrases(ns)
            # joined runs of whole phrases, 10-15 s
            for a in range(len(ph)):
                for b in range(a, len(ph)):
                    i0, i1 = ph[a][0], ph[b][1]
                    dur = ns[i1][1] - ns[i0][0]
                    if 10.0 <= dur <= 15.0:
                        ms = [n[2] for n in ns[i0:i1 + 1]]
                        print(f"{song:40s} {part} notes {i0:3d}-{i1:3d} ({i1 - i0 + 1:2d}) {dur:5.1f} s "
                              f"MIDI {min(ms)}-{max(ms)} phrases {b - a + 1}")


def make(song, part, i0, i1, out):
    ns = notes(song, part)[i0:i1 + 1]
    t0 = ns[0][0] - LEAD
    lines, slurs, tongued = [], 0, 0
    for k, (on, off, midi, _) in enumerate(ns):
        if k + 1 < len(ns):
            nxt = ns[k + 1]
            if nxt[2] != midi and nxt[0] - off < GAP_SLUR:
                off = nxt[0] + 0.020
                slurs += 1
            else:
                tongued += 1
        lines.append(f"{on - t0:.3f} {off - t0:.3f} {midi} {VEL:.4f}")
    fine = float(np.median([n[3] for n in ns]))
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "notes.txt").write_text(
        f"# {song} {part}_as notes {i0}-{i1}; {CREDIT}\n" + "\n".join(lines) + "\n", encoding="utf-8")
    x, sr = sf.read(ROOT / song / "tracks" / f"{part}_as.wav", dtype="float32")
    a, b = int(max(t0, 0.0) * sr), int(min(ns[-1][1] + 1.0, len(x) / sr) * sr)
    sf.write(out / "real.wav", x[a:b], sr, subtype="FLOAT")
    meta = dict(song=song, part=part, notes=[i0, i1], seconds=round(ns[-1][1] - ns[0][0], 2),
                midi=[min(n[2] for n in ns), max(n[2] for n in ns)], fine_cents=round(fine, 1),
                slurred=slurs, tongued=tongued, velocity=round(VEL, 4), credit=CREDIT,
                rule=f"slur if the next pitch differs and the gap < {GAP_SLUR} s; breath gap >= {GAP_BREATH} s")
    (out / "meta.json").write_text(json.dumps(meta, indent=1), encoding="utf-8")
    print(json.dumps(meta))


if __name__ == "__main__":
    if sys.argv[1] == "survey":
        survey()
    else:
        make(sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]), sys.argv[6])
