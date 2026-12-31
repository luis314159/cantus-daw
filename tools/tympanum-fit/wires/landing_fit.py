"""The jazz drums' landing: what an off-centre stroke changes against a centre one at the same
strength, in the engine's quarter-octave bands, through the microphones the kit's own mix opens
(kick, snare, overheads summed, as `wires_fit.py`). Two anchors, the softer and the harder half
of the strengths both strokes reach. Virtuosity Drums (CC0-1.0); no sample is copied.

Every tom of the jazz kit (tables 22-24) was measured off Virtuosity's low tom (its 113 Hz
fundamental in all three; the high tom's 181 Hz in none), so all three take the low tom's change.
A table's modes hold their energy elsewhere in an octave than the recording does, so the change
as measured would move the engine's octaves by another amount: each table's curve gets a smooth
correction (one number an octave) until its own strokes (`landing_strokes_for_the_fit`,
CANTUS_LANDING_DUMP) change octave by octave as the recording's do.

usage: python -I landing_fit.py <virtuosity root> <out.json> <out.rs> <engine strokes dir | ->
"""
import glob, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import soundfile as sf

V, OUT, RS, ENG = sys.argv[1:5]
SRC = os.path.join(os.path.dirname(__file__), "../../../crates/cantus-dsp/src")
t = open(os.path.join(SRC, "pulsus_measured_tables.rs"), encoding="utf-8").read()
C = np.array([float(x) for x in re.search(r"CENTRES: \[f32; \w+\] = \[([^\]]*)\]", t)[1].split(",")])
MICS = ["kickmic", "snaremic", "oh"]
OC = 88.4 * 2.0 ** np.arange(8)


def engine_energy(table, vel):
    """The engine's own strokes' power per quarter octave, 0-200 ms, over its seeds (`-`: a
    flat one, to build the engine a first time)."""
    if ENG == "-":
        return np.ones(len(C))
    x = np.fromfile(f"{ENG}/{table}-{vel}.f32", "<f4").reshape(32, -1)[:, :9600].astype(float)
    x[:, 4800:] *= np.cos(np.linspace(0, np.pi / 2, 4800)) ** 2
    p = (np.abs(np.fft.rfft(x, 1 << 16)) ** 2).mean(axis=0)
    f = np.fft.rfftfreq(1 << 16, 1 / 48000)
    return np.array([p[(f >= c * 2 ** -.125) & (f < c * 2 ** .125)].sum() for c in C])


def calibrated(D, want, e):
    """`D` (dB a band) plus a correction, linear between octave centres, until the engine's
    octaves change by `want`."""
    k = np.zeros(8)
    inside = [(C >= a * 0.999) & (C < b * 0.999) for a, b in zip(OCT[:-1], OCT[1:])]
    for _ in range(200):
        d = D + np.interp(np.log2(C), np.log2(OC), k)
        got = np.array([10 * np.log10((e[m] * 10 ** (d[m] / 10)).sum() / e[m].sum()) for m in inside])
        k = np.clip(k + 0.5 * (want - got), -12, 12)
    d = np.where((C < 50) | (C > 16500), 0.0, d)
    return d, k, got


OCT = [63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]


def stroke(drum, art, i):
    x = None
    for m in MICS:
        y, sr = sf.read(f"{V}/Samples/{m}/{drum}/{m}_{drum}_{art}_vl{i}.flac", always_2d=True)
        y = y.mean(axis=1)
        x = y if x is None else x[:len(y)] + y[:len(x)]
    a = np.abs(x)
    x = x[max(0, int(np.argmax(a > a.max() * 10 ** -1.5)) - 48):]

    def power(sec, edges):
        s = x[:int(sec * sr)].copy()
        h = len(s) // 2
        s[h:] *= np.cos(np.linspace(0, np.pi / 2, len(s) - h)) ** 2
        p = np.abs(np.fft.rfft(s, 1 << 17)) ** 2
        f = np.fft.rfftfreq(1 << 17, 1 / sr)
        return [10 * np.log10(p[(f >= a) & (f < b)].sum() + 1e-20) for a, b in edges], 10 * np.log10(p.sum())
    q, tot = power(0.4, [(c * 2 ** -.125, c * 2 ** .125) for c in C])
    o, _ = power(0.2, list(zip(OCT[:-1], OCT[1:])))
    return tot, q, o


def layers(drum, art):
    n = sorted(int(re.search(r"_vl(\d+)\.", p)[1]) for p in glob.glob(f"{V}/Samples/oh/{drum}/oh_{drum}_{art}_vl*.flac"))
    with ThreadPoolExecutor(6) as ex:
        r = list(ex.map(lambda i: stroke(drum, art, i), n))
    return [np.array([x[k] for x in r]) for k in range(3)]


out, rows = {"centres_hz": C.tolist(), "octaves_hz": OCT, "drums": {}}, []
for tab, drum in [([21], "snare"), ([22, 23, 24], "ltom")]:
    (Lc, Bc, Oc), (Lo, Bo, Oo) = layers(drum, "center"), layers(drum, "offcenter")
    hi = min(Lc.max(), Lo.max()); lo = max(Lc.min(), Lo.min(), hi - 30)
    fit = lambda L, Y, g: np.stack([np.polyval(np.polyfit(L, Y[:, b], 2), g) for b in range(Y.shape[1])])
    d = {"tables": tab}
    for name, g in [("soft", np.linspace(lo, (lo + hi) / 2, 8)), ("hard", np.linspace((lo + hi) / 2, hi, 8))]:
        D = (fit(Lo, Bo, g) - fit(Lc, Bc, g)).mean(axis=1)
        D[(C < 50) | (C > 16500)] = 0.0
        d[name] = np.round(D, 1).tolist()
        d[name + "_octaves"] = np.round((fit(Lo, Oo, g) - fit(Lc, Oc, g)).mean(axis=1), 2).tolist()
    d["careful_octaves"] = np.round([np.std(Oc[:, b] - np.polyval(np.polyfit(Lc, Oc[:, b], 2), Lc), ddof=3) for b in range(8)], 2).tolist()
    out["drums"][drum] = d
    print(drum, tab, "\n  soft", d["soft"], "\n  hard", d["hard"], "\n  oct", d["soft_octaves"], d["hard_octaves"], d["careful_octaves"])
    f = lambda v: "        " + ",\n        ".join(", ".join(f"{int(round(x*10))}" for x in v[i:i + 19]) for i in range(0, 38, 19)) + ","
    for tb in tab:
        curves = []
        for name, vel in [("soft", 40), ("hard", 100)]:
            c, k, got = calibrated(np.array(d[name]), np.array(d[name + "_octaves"]), engine_energy(tb, vel))
            print("  table", tb, name, "correction", np.round(k, 1), "octaves reached", np.round(got, 1))
            d[f"t{tb}_{name}"] = np.round(c, 1).tolist()
            curves.append(c)
        rows.append(f"/// Table {tb} ({drum}): the softer half of the strengths, then the harder.\npub(crate) static T{tb}: [[i16; NB]; 2] = [\n    [\n{f(curves[0])}\n    ],\n    [\n{f(curves[1])}\n    ],\n];\n")
json.dump(out, open(OUT, "w"), indent=0)
open(RS, "w", encoding="utf-8", newline="\n").write("""// @generated by tools/tympanum-fit/wires/landing_fit.py (docs/round51/tympanum-knobs/
// landing-fit.json): what an off-centre stroke changes against a centre one at the same strength,
// tenths of a dB per quarter-octave band, measured off Virtuosity Drums (Versilian Studios and
// Karoryfer Samples, played by Austin McMahon; CC0-1.0 — no sample of it is here). Do not edit
// by hand.

use super::super::NB;

""" + "\n".join(rows))
