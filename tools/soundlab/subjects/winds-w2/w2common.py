"""W2's shared table: the eight instruments after the saxophone (clarinet, flute, oboe, bassoon;
trumpet, horn, trombone, tuba), their reference sets, the notes each is judged on, and the
readers every W2 script uses. Python, offline; nothing here is product code.

The sets (`docs/winds/w2.md` section 1 lists them with their licences):

- `tinysol-<inst>`: TinySOL (IRCAM), ordinario pp / mf / ff, one physical instrument per folder,
  studio, CC BY 4.0;
- `iowa-<inst>`: the University of Iowa MIS pre-2012 chromatic runs, pp / mf / ff, **anechoic**,
  cut into notes by `refs_w2.py` (the "without restrictions" terms, ADR 0042's amendment);
- `gs-<inst>`: Good-sounds' "good-sound" notes (one player each; the owner's CC BY 4.0 ruling),
  where the set has the instrument (clarinet, flute, oboe, trumpet).

A catalogue entry (`references-w2.json`) is a dict: path (under $CANTUS_REFS), seg ([t0, t1] s
in the file, or None for a single-note file), inst (the set id: each set is one physical
instrument, ADR 0160), instrument, art, dyn, note (measured MIDI), cents, f0_hz, anechoic,
licence, credit.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from soundlab import audio  # noqa: E402

SR = 48000
REFS = Path(os.environ.get("SOUNDLAB_REFS") or os.environ.get("CANTUS_REFS") or "F:/projects/cantus-refs")
OUT = Path(os.environ.get("W2_OUT", "F:/projects/winds-analysis/w2"))
CATALOGUE = HERE / "references-w2.json"

# family, the sounding range (MIDI), the notes the deep comparison and the models play
INSTRUMENTS = {
    "clarinet": dict(family="woodwind", exciter="single reed, cylinder", lo=50, hi=94,
                     targets=(52, 55, 58, 62, 67, 72, 76, 81),
                     tinysol="Winds/Clarinet_Bb", iowa="runs-Bbclarinet", gs="clarinet"),
    "flute": dict(family="woodwind", exciter="air jet", lo=59, hi=97,
                  targets=(62, 67, 72, 77, 81, 86, 91),
                  tinysol="Winds/Flute", iowa="runs-flute", gs="flute"),
    "oboe": dict(family="woodwind", exciter="double reed, cone", lo=58, hi=92,
                 targets=(60, 65, 70, 74, 79, 84, 89),
                 tinysol="Winds/Oboe", iowa="runs-oboe", gs="oboe"),
    "bassoon": dict(family="woodwind", exciter="double reed, cone", lo=34, hi=75,
                    targets=(36, 41, 46, 50, 55, 60, 65),
                    tinysol="Winds/Bassoon", iowa="runs-bassoon", gs=None),
    "trumpet": dict(family="brass", exciter="lips", lo=52, hi=87,
                    targets=(55, 60, 65, 70, 74, 79, 84),
                    tinysol="Brass/Trumpet_C", iowa="runs-Bbtrumpet", gs="trumpet"),
    "horn": dict(family="brass", exciter="lips", lo=34, hi=78,
                 targets=(41, 46, 50, 55, 60, 65, 70),
                 tinysol="Brass/Horn", iowa="runs-frenchhorn", gs=None),
    "trombone": dict(family="brass", exciter="lips", lo=40, hi=73,
                     targets=(41, 46, 50, 55, 60, 65, 70),
                     tinysol="Brass/Trombone", iowa="runs-tenortrombone", gs=None),
    "tuba": dict(family="brass", exciter="lips", lo=26, hi=61,
                 targets=(29, 34, 38, 43, 48, 53, 57),
                 tinysol="Brass/Bass_Tuba", iowa="runs-tuba", gs=None),
}
ORDER = ("clarinet", "flute", "oboe", "bassoon", "trumpet", "horn", "trombone", "tuba")
DCLASS = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def note_name(m):
    n = ("C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B")[int(m) % 12]
    return f"{n}{int(m) // 12 - 1}"


def catalogue(instrument=None):
    cat = json.loads(CATALOGUE.read_text(encoding="utf-8")) if CATALOGUE.exists() else []
    return [e for e in cat if instrument is None or e["instrument"] == instrument]


_LAST = {}


def read_file(path):
    """The whole file, mono (first channel), at SR; the last file read is kept (the Iowa runs
    are read note after note), nothing more."""
    p = str(path)
    if p not in _LAST:
        _LAST.clear()
        x, _ = audio.read(p, SR, channels=1)
        _LAST[p] = x[:, 0]
    return _LAST[p]


def read(e):
    """One catalogue entry's note, mono at SR."""
    x = read_file(REFS / e["path"])
    if e.get("seg"):
        a, b = e["seg"]
        x = x[int(a * SR):int(b * SR)]
    return np.ascontiguousarray(x)


def jl(v):
    """JSON-able, rounded."""
    if isinstance(v, dict):
        return {str(k): jl(u) for k, u in v.items()}
    if isinstance(v, (list, tuple)):
        return [jl(u) for u in v]
    if isinstance(v, np.ndarray):
        return [jl(u) for u in v.tolist()]
    if isinstance(v, (np.floating, float)):
        return None if not np.isfinite(v) else round(float(v), 5)
    if isinstance(v, (np.integer,)):
        return int(v)
    if isinstance(v, np.bool_):
        return bool(v)
    return v


def cached(key, fn, sub="cache"):
    p = OUT / sub / (key + ".json")
    if p.exists():
        return json.loads(p.read_text(encoding="utf-8"))
    p.parent.mkdir(parents=True, exist_ok=True)
    try:
        m = fn()
    except (ValueError, IndexError, np.linalg.LinAlgError, ZeroDivisionError) as ex:
        m = {"error": repr(ex)}
    p.write_text(json.dumps(jl(m)), encoding="utf-8")
    return m
