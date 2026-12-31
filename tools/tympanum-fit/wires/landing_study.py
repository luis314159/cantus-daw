"""Where the stick lands, measured finely: what an off-centre stroke changes against a centre
one at the same strength, in quarter octaves from the drum's own fundamental, per microphone,
soft and hard apart (Virtuosity Drums, CC0). Positive: louder off centre. The level compared
is the whole stroke's (0-400 ms), so a difference is a change of timbre.

usage: python -I landing_study.py <virtuosity root> <out.json>
"""
import glob, json, re, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import soundfile as sf

V, OUT = sys.argv[1], sys.argv[2]
HZ = 50 * 2 ** (np.arange(0, 33) / 4)          # 50 Hz .. 12.8 kHz, quarter octaves
MICS = ["oh", "mid", "room", "kickmic", "snaremic"]


def read(p):
    x, sr = sf.read(p, always_2d=True)
    x = x.mean(axis=1)
    a = np.abs(x)
    i0 = max(0, int(np.argmax(a > a.max() * 10 ** (-30 / 20))) - 48)
    s = x[i0:i0 + int(0.4 * sr)]
    s = s * np.concatenate([np.ones(len(s) // 2), np.hanning(len(s) - len(s) // 2 + 1)[:0], np.cos(np.linspace(0, np.pi / 2, len(s) - len(s) // 2)) ** 2])
    n = 1 << 17
    sp = np.abs(np.fft.rfft(s, n)) ** 2
    f = np.fft.rfftfreq(n, 1 / sr)
    band = [10 * np.log10(sp[(f >= c * 2 ** -.125) & (f < c * 2 ** .125)].sum() + 1e-20) for c in HZ]
    m = (f > 50) & (f < 400)
    return 10 * np.log10(sp.sum() + 1e-20), np.array(band), float(f[m][np.argmax(sp[m])])


def art(mic, drum, a):
    fs = sorted(glob.glob(f"{V}/Samples/{mic}/{drum}/{mic}_{drum}_{a}_vl*.flac"),
                key=lambda p: int(re.search(r"_vl(\d+)", p)[1]))
    with ThreadPoolExecutor(6) as ex:
        return list(ex.map(read, fs))


out = {"hz": np.round(HZ, 1).tolist(), "rows": []}
for drum in ["snare", "snareoff", "htom", "ltom"]:
    for mic in MICS:
        c, o = art(mic, drum, "center"), art(mic, drum, "offcenter")
        if len(c) < 6 or len(o) < 6:
            continue
        Lc, Lo = np.array([r[0] for r in c]), np.array([r[0] for r in o])
        Bc, Bo = np.array([r[1] for r in c]), np.array([r[1] for r in o])
        lo, hi = max(Lc.min(), Lo.min(), min(Lc.max(), Lo.max()) - 30), min(Lc.max(), Lo.max())
        row = {"drum": drum, "mic": mic, "n": [len(c), len(o)], "f0": round(float(np.median([r[2] for r in c])), 1),
               "f0_off": round(float(np.median([r[2] for r in o])), 1)}
        mid = (lo + hi) / 2
        for name, grid in [("soft", np.linspace(lo, mid, 8)), ("hard", np.linspace(mid, hi, 8))]:
            d = [float(np.mean(np.polyval(np.polyfit(Lo, Bo[:, b], 2), grid) - np.polyval(np.polyfit(Lc, Bc[:, b], 2), grid))) for b in range(len(HZ))]
            row[name] = np.round(d, 1).tolist()
        res = [float(np.std(Bc[:, b] - np.polyval(np.polyfit(Lc, Bc[:, b], 2), Lc), ddof=3)) for b in range(len(HZ))]
        row["careful"] = np.round(res, 1).tolist()
        out["rows"].append(row)
json.dump(out, open(OUT, "w"), indent=0)
print("hz      " + " ".join(f"{h:5.0f}" for h in HZ))
for r in out["rows"]:
    print(r["drum"], r["mic"], r["n"], "f0", r["f0"], r["f0_off"])
    for k in ("soft", "hard", "careful"):
        print(f"{k:8s}" + " ".join(f"{v:5.1f}" for v in r[k]))
