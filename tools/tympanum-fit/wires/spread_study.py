"""Spread's default: how much a real drum's hits differ from one another, band by band, at the
same strength — measured on the reference recordings' many layers — against what model 5/6
already varies a hit (each band ±0.7 dB: 0.7 x a sum of three uniform draws, std 0.7 dB,
`pulsus_measured_tick.rs`) plus Spread's tilt (3 dB an octave from 1 kHz at full tilt,
uniform in ±spread: std sqrt(3) * spread * |log2(f / 1 kHz)| dB).

Each piece's layers: octave-band levels over the first 200 ms after the onset, each band
regressed on the hit's whole level (a quadratic: the systematic brightening with strength);
the residual's spread is the hit-to-hit variation at one strength (an upper bound: it also
holds whatever the quadratic misses).

usage: python -I spread_study.py <virtuosity root> <out.json>
"""
import glob, json, re, sys
import numpy as np
import soundfile as sf

V, OUT = sys.argv[1], sys.argv[2]
EDGES = [63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
CENTRES = [float(np.sqrt(a * b)) for a, b in zip(EDGES[:-1], EDGES[1:])]


def levels(path):
    x, sr = sf.read(path, always_2d=True)
    x = x.mean(axis=1)
    a = np.abs(x)
    i0 = int(np.argmax(a > a.max() * 10 ** (-30 / 20)))
    seg = x[i0: i0 + int(0.2 * sr)]
    sp = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    f = np.fft.rfftfreq(len(seg), 1 / sr)
    band = [10 * np.log10(sp[(f >= lo) & (f < hi)].sum() + 1e-20) for lo, hi in zip(EDGES[:-1], EDGES[1:])]
    return 10 * np.log10(sp.sum() + 1e-20), band


def vnum(p):
    return int(re.search(r"_vl(\d+)", p).group(1))


out = {"centres_hz": CENTRES, "pieces": {}}
for mic, piece in [("snaremic", "snare_center"), ("oh", "snare_center"), ("kickmic", "kick_snoff"),
                   ("oh", "htom_center"), ("oh", "ltom_center"), ("oh", "kick_snoff")]:
    kind = piece.split("_")[0]
    folder = "kick" if kind == "kick" else kind
    files = sorted(glob.glob(f"{V}/Samples/{mic}/{folder}/{mic}_{piece}_vl*.flac"), key=vnum)
    if len(files) < 8:
        continue
    rows = [levels(p) for p in files]
    tot = np.array([r[0] for r in rows])
    B = np.array([r[1] for r in rows])
    # Only the layers loud enough to stand well over the noise floor.
    keep = tot > tot.max() - 30
    tot, B = tot[keep], B[keep]
    res = []
    for b in range(B.shape[1]):
        c = np.polyfit(tot, B[:, b], 2)
        r = B[:, b] - np.polyval(c, tot)
        res.append(round(float(np.std(r, ddof=3)), 2))
    out["pieces"][f"{mic}/{piece}"] = {"layers": int(keep.sum()), "residual_std_db": res}


def model_std(spread):
    return [round(float(np.sqrt(0.7 ** 2 + 3 * (spread * np.log2(c / 1000)) ** 2)), 2) for c in CENTRES]


out["model_std_db"] = {str(s): model_std(s) for s in [0.0, 0.03, 0.06, 0.1, 0.15, 0.2, 0.3]}
json.dump(out, open(OUT, "w"), indent=1)
for k, v in out["pieces"].items():
    print(k, v["layers"], v["residual_std_db"])
for k, v in out["model_std_db"].items():
    print("model", k, v)
