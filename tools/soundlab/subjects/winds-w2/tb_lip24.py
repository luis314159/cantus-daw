"""Round 24 (`docs/winds/w2-brass.md` section 24): the lip's opening against Copley & Strong's
measured open areas (JASA 99, 1996, Appendix Tables AI-AII, transcribed in copley_strong_1996_area.csv).

For a measured column and for a model cell the same readings of one period of the open area:

  closed  the share of the period with the area under 2 % of its peak
  peak    the phase of the peak area, degrees after the closure (180 = symmetric)
  h2..h5  the area waveform's harmonics re its fundamental, dB
  oe      odd (3, 5) over even (2, 4) harmonics of the area, dB

The model's opening is v.Hh (lip2_loop's h) over the steady part, folded on its own period and
taken as an area through `area_q` (area ~ h^q, open only).

    python -I tb_lip24.py table                       # the measured columns
    python -I tb_lip24.py model v74 70pp "" "|" x0=1.5 "|" x0=4   # a cell, then variants (table knots
                                                       # of that cell are set as knots)
"""
import csv
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))


def stats(area):
    """Readings of one period of area (any number of equal phase steps, phase 0 = closure)."""
    a = np.asarray(area, float)
    n = len(a)
    peak = float(np.max(a)) or 1e-12
    closed = float(np.mean(a < 0.02 * peak))
    ph = 360.0 * int(np.argmax(a)) / n
    spec = np.abs(np.fft.rfft(a - a.mean()))
    h = 20 * np.log10(np.maximum(spec[1:6], 1e-12) / max(spec[1], 1e-12))
    odd = spec[3] ** 2 + spec[5] ** 2
    even = spec[2] ** 2 + spec[4] ** 2
    oe = 10 * np.log10(max(odd, 1e-24) / max(even, 1e-24))
    return {"closed": closed, "peak": ph, "h2": h[1], "h3": h[2], "h4": h[3], "h5": h[4], "oe": oe}


def line(s):
    return (f"closed {s['closed']:.2f} peak {s['peak']:5.0f} deg  h2 {s['h2']:+6.1f} h3 {s['h3']:+6.1f} "
            f"h4 {s['h4']:+6.1f} h5 {s['h5']:+6.1f} dB  odd/even {s['oe']:+6.1f} dB")


def table():
    rows = [r for r in csv.reader(l for l in open(HERE / "copley_strong_1996_area.csv", encoding="utf-8")
                                  if not l.startswith("#"))]
    head, body = rows[0], rows[1:]
    out = {}
    for j, name in enumerate(head[1:], 1):
        out[name] = stats([float(r[j]) for r in body])
    return out


def model_area(version, midi, dyn, over):
    import lip_trombone as T
    y, info = T.tb_render(midi, dyn, 2.0, version=version, _debug=True, **over)
    h = np.asarray(info["h_open"], float)
    p = T.tb_params(version)
    q = float(over.get("area_q", p.get("area_q", 1.0)) or 1.0)
    sr = T.SR
    f = 440.0 * 2 ** ((midi - 69) / 12)
    a, b = int(0.8 * sr), int(1.6 * sr)
    seg = np.maximum(h[a:b], 0.0) ** q
    # the period from the opening itself (autocorrelation near the note), then fold on it
    per0 = sr / f
    ac = np.correlate(seg - seg.mean(), seg - seg.mean(), "full")[len(seg) - 1:]
    lo, hi = int(per0 * 0.8), int(per0 * 1.2)
    per = lo + int(np.argmax(ac[lo:hi]))
    k = len(seg) // per
    fold = seg[:k * per].reshape(k, per).mean(axis=0)
    # phase 0 at the closure: the start of the longest closed run, else the minimum
    i0 = int(np.argmin(fold))
    closed = fold < 0.02 * fold.max()
    if closed.any():
        idx = np.flatnonzero(closed)
        runs = np.split(idx, np.flatnonzero(np.diff(idx) > 1) + 1)
        r = max(runs, key=len)
        i0 = int(r[-1])         # the measured phase 0 is the last closed frame before opening
    return np.roll(fold, -i0), info


def model(version, cell, variants):
    import tb_fit16 as F
    import lip_trombone as T
    midi, dyn = int(cell[:2]), cell[2:]
    tab = T.tb_params(version).get("note_table") or {}
    for over in variants:
        o = {}
        for k, v in over.items():
            if k in tab and dyn in tab[k]:
                o = F.with_entry(T, version, o, k, dyn, midi, v)
            else:
                o[k] = v
        area, info = model_area(version, midi, dyn, o)
        tag = " ".join(f"{k}={v}" for k, v in over.items()) or "(as is)"
        print(f"  {cell} {tag[:30]:30s} {line(stats(area))}", flush=True)


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    if argv[0] == "table":
        for k, s in table().items():
            print(f"  {k:7s} {line(s)}")
        return 0
    import tb_probe as TP
    rest = " ".join(argv[3:]).split("|")
    variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
    model(argv[1], argv[2], variants)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
