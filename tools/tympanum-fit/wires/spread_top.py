"""Spread's top: what a sloppy drummer does, measured.

A careful drummer's hits at one strength differ by what `spread_study.py` measured. A sloppy
one also wanders on the head. The reference recordings hold the same drum struck at its
centre and off it (Virtuosity Drums' `center` and `offcenter`, every velocity layer): the
octave-band difference between the two at one level is how far a hand's wander moves the
sound. A sloppy drummer is taken here as one whose stick lands anywhere between the centre
and the off-centre spot — a uniform wander over that whole distance: each band's hit-to-hit
spread is then sqrt(careful^2 + (delta / sqrt 12)^2).

The model's tilt moves each band by 3 dB an octave from 1 kHz per unit (`pulsus_measured_tick.rs`):
the real centre-to-off-centre difference, fitted on that line (least squares on
3 log2(f / 1 kHz)), is the tilt distance D the wander spans. Spread s draws each hit's tilt
uniform in +-REACH * s: the top (s = 1) is a sloppy drummer when 2 * REACH = D.

usage: python -I spread_top.py <virtuosity root> <out.json>
"""
import glob, json, re, sys
import numpy as np
import soundfile as sf

V, OUT = sys.argv[1], sys.argv[2]
EDGES = [63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
CENTRES = np.array([float(np.sqrt(a * b)) for a, b in zip(EDGES[:-1], EDGES[1:])])
LINE = 3.0 * np.log2(CENTRES / 1000.0)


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


def layers(mic, folder, art):
    files = sorted(glob.glob(f"{V}/Samples/{mic}/{folder}/{mic}_{folder}_{art}_vl*.flac"), key=vnum)
    rows = [levels(p) for p in files]
    tot = np.array([r[0] for r in rows])
    B = np.array([r[1] for r in rows])
    keep = tot > tot.max() - 30
    return tot[keep], B[keep]


out = {"centres_hz": CENTRES.tolist(), "pieces": {}}
for mic, folder in [("snaremic", "snare"), ("oh", "snare"), ("oh", "htom"), ("oh", "ltom")]:
    tc, Bc = layers(mic, folder, "center")
    to, Bo = layers(mic, folder, "offcenter")
    if len(tc) < 8 or len(to) < 8:
        continue
    lo, hi = max(tc.min(), to.min()), min(tc.max(), to.max())
    careful, delta = [], []
    for b in range(Bc.shape[1]):
        cc = np.polyfit(tc, Bc[:, b], 2)
        co = np.polyfit(to, Bo[:, b], 2)
        careful.append(float(np.std(Bc[:, b] - np.polyval(cc, tc), ddof=3)))
        # The two fits compared over the levels both reach (each band relative to the hit's
        # whole level: the same strength, another spot).
        grid = np.linspace(lo, hi, 16)
        delta.append(float(np.mean(np.polyval(co, grid) - np.polyval(cc, grid))))
    careful, delta = np.array(careful), np.array(delta)
    sloppy = np.sqrt(careful ** 2 + delta ** 2 / 12.0)
    d = float(np.dot(delta, LINE) / np.dot(LINE, LINE))
    out["pieces"][f"{mic}/{folder}"] = {
        "careful_std_db": np.round(careful, 2).tolist(),
        "centre_to_offcentre_db": np.round(delta, 2).tolist(),
        "sloppy_std_db": np.round(sloppy, 2).tolist(),
        "tilt_distance": round(d, 3),
        "line_fit_residual_db": round(float(np.std(delta - d * LINE)), 2),
    }


def model_std(reach_spread):
    return np.sqrt(0.7 ** 2 + 3 * (reach_spread * np.log2(CENTRES / 1000)) ** 2)


out["model_std_db_at_tilt_range"] = {
    str(r): np.round(model_std(r), 2).tolist() for r in [0.06, 0.1, 0.2, 0.3, 0.4, 0.5, 1.0]
}
json.dump(out, open(OUT, "w"), indent=1)
for k, v in out["pieces"].items():
    print(k)
    for kk, vv in v.items():
        print("  ", kk, vv)
for k, v in out["model_std_db_at_tilt_range"].items():
    print("model +-", k, v)
