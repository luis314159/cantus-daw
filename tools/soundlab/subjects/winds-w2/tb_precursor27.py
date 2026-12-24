"""Round 27 (`docs/winds/w2-brass.md` section 27): is the soft start 20-30 ms before a TinySOL
trombone take's onset the player's, or the recording's? A player's precursor (the lips buzzing
before the tongue lets the full breath through) is pitched at the note and appears in every
source; a room's or an edit's is not pitched, or appears in one source only.

Per take (the brass the catalogue holds, TinySOL and Iowa, every note and dynamic), read with
150 ms before its onset (Iowa's notes are cut from runs: the cut's start is moved back too, so a
cut cannot hide a precursor):
  floor    the level of the first 20 ms read re the held note (0.5-1.0 s after the onset), dB
  lead     the level 30-5 ms before the onset re the held note, dB
  rise     lead - floor: > 6 dB is a precursor
  pitched  the normalised autocorrelation of the lead window at the note's period (> 0.5 pitched)
The onset is tb_swap26's (10 % of the 99th percentile of a 2 ms RMS).

    python -I tb_precursor27.py [trombone,trumpet,horn,tuba]
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

SR = C.SR
PRE = 0.15


def raw(e):
    x = C.read_file(C.REFS / e["path"])
    if e.get("seg"):
        a, b = e["seg"]
        a0 = max(a - PRE, 0.0)
        return np.ascontiguousarray(x[int(a0 * SR):int(b * SR)]), a - a0
    return np.ascontiguousarray(x), 0.0


def onset(x):
    e = np.sqrt(np.convolve(x ** 2, np.ones(96) / 96, "same"))
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0])


def db(v):
    return 20 * np.log10(max(v, 1e-9))


def rms(x):
    return float(np.sqrt(np.mean(x ** 2))) if len(x) else 0.0


def pitched(x, f):
    per = int(round(SR / f))
    if len(x) < 2 * per:
        return float("nan")
    x = x - x.mean()
    a, b = x[:-per], x[per:]
    return float(np.dot(a, b) / max(np.sqrt(np.dot(a, a) * np.dot(b, b)), 1e-12))


def take(e):
    x, pre = raw(e)
    i = onset(x)
    held = rms(x[i + int(0.5 * SR):i + int(1.0 * SR)])
    if i < int(0.035 * SR) or held <= 0:
        return None
    lead = x[i - int(0.030 * SR):i - int(0.005 * SR)]
    floor = rms(x[:int(min(0.02, i / SR - 0.035) * SR)]) if i > int(0.04 * SR) else float("nan")
    f = C.midi_hz(e["note"])
    return {"floor": db(floor) - db(held) if floor == floor else float("nan"), "lead": db(rms(lead)) - db(held),
            "pitched": pitched(lead, f), "room_s": i / SR}


def main(argv):
    insts = (argv[0] if argv else "trombone,trumpet,horn,tuba").split(",")
    for inst in insts:
        cat = C.catalogue(inst)
        sets = sorted({e["inst"] for e in cat})
        for s in sets:
            rows = [r for r in (take(e) for e in cat if e["inst"] == s) if r]
            if not rows:
                continue
            fl = np.array([r["floor"] for r in rows])
            ld = np.array([r["lead"] for r in rows])
            pt = np.array([r["pitched"] for r in rows])
            rise = ld - fl
            pre = np.isfinite(rise) & (rise > 6.0)
            print(f"{inst:9s} {s:22s} takes {len(rows):3d}  precursor {int(pre.sum()):3d}  "
                  f"lead {np.nanmedian(ld):+6.1f} dB  floor {np.nanmedian(fl):+6.1f} dB  "
                  f"pitched (precursors) {np.nanmedian(pt[pre]) if pre.any() else float('nan'):+.2f}  "
                  f"(others) {np.nanmedian(pt[~pre]) if (~pre).any() else float('nan'):+.2f}  "
                  f"silence read {np.median([r['room_s'] for r in rows]) * 1000:4.0f} ms", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
