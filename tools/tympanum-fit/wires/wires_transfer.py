"""Wires' transfer, validated where the truth exists (the pass bar is in `study.md`, written
before this ran): VSCO 2's orchestral snare (CC0; Versilian Studios) predicted snares-off
from its own snares-on strokes with the jazz snare's measured wires' part
(`wires_fit.py`'s JSON), against its real snares-off strokes.

Each stroke as `wires_fit.py` reads one (onset, the engine's quarter-octave bands at its
breakpoints, the stick's first 1.5 ms). VSCO's on and off strokes of one dynamic name are not
one strength (its `v3` off stroke's stick stands 12 dB over its `v3` on stroke's), so the real
off stroke an on stroke is compared with is the off strokes' bands interpolated at the on
stroke's stick level (as `wires_fit.py` pairs the jazz strokes); an on stroke outside the off
strokes' stick range is left out. The jazz part is taken at the VSCO stroke's
dynamic by its stick level relative to its own set (the softest to the hardest of each
mapped onto the jazz off layers' stick range), each band and breakpoint interpolated.

usage: python -I wires_transfer.py <vsco2-percussion root> <wires-fit.json> <out.json> [cantus-dsp/src]
"""
import json, os, re, sys
import numpy as np
import soundfile as sf

ROOT, FIT, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
SRC = sys.argv[4] if len(sys.argv) > 4 else os.path.join(
    os.path.dirname(__file__), "..", "..", "..", "crates", "cantus-dsp", "src")
fit = json.load(open(FIT))
CENTRES, BP_MS = np.array(fit["centres_hz"]), np.array(fit["bp_ms"])


def bands(x, sr):
    a = np.abs(x)
    i0 = int(np.argmax(a > a.max() * 10 ** (-30 / 20)))
    x = x[max(i0 - int(0.0002 * sr), 0):]
    n = len(x)
    X = np.fft.rfft(x)
    f = np.fft.rfftfreq(n, 1 / sr)
    stick = float(10 * np.log10(np.sum(x[: int(0.0015 * sr)] ** 2) + 1e-20))
    out = np.zeros((len(CENTRES), len(BP_MS)))
    for b, c in enumerate(CENTRES):
        lo, hi = c * 2 ** (-1 / 8), c * 2 ** (1 / 8)
        if lo >= sr / 2:
            out[b] = -200
            continue
        e = np.fft.irfft(X * ((f >= lo) & (f < hi)), n) ** 2
        cs = np.concatenate([[0.0], np.cumsum(e)])
        for k, t in enumerate(BP_MS):
            w = max(0.00025, 0.12 * t / 1000)
            a0 = min(int(max(0, (t / 1000 - w) * sr)), n - 1)
            a1 = min(n, int((t / 1000 + w) * sr) + 1)
            out[b, k] = 10 * np.log10((cs[a1] - cs[a0]) / max(a1 - a0, 1) + 1e-20)
    return stick, out


def read(name):
    x, sr = sf.read(os.path.join(ROOT, "Percussion", name), always_2d=True)
    return bands(x.mean(axis=1), sr)


jazz = fit["layers"]
j_stick = np.array([L["stick_db"] for L in jazz])
j_D = np.array([L["on_minus_off"] for L in jazz])
order = np.argsort(j_stick)
j_stick, j_D = j_stick[order], j_D[order]

strokes = {}
for name in sorted(os.listdir(os.path.join(ROOT, "Percussion"))):
    m = re.match(r"Snare2-Hit(SN|NS)_v(\d+)_rr(\d+)_Sum\.wav$", name)
    if m:
        strokes[(m.group(1), int(m.group(2)), int(m.group(3)))] = read(name)
ON = sorted({(v, rr) for (k, v, rr) in strokes if k == "SN"})
OFF_V = sorted({v for (k, v, rr) in strokes if k == "NS"})
offs = sorted((s for (k, v, rr), s in strokes.items() if k == "NS"), key=lambda s: s[0])
off_stick = np.array([s[0] for s in offs])
off_B = np.array([s[1] for s in offs])
on_sticks = np.array([strokes[("SN", v, rr)][0] for v, rr in ON])
lo_s, hi_s = on_sticks.min(), on_sticks.max()

sel_b = (CENTRES >= 250) & (CENTRES < 16000)
sel_k = (BP_MS >= 12) & (BP_MS <= 450)


def region(m):
    return m[np.ix_(sel_b, sel_k)]


def floor_of(*ms):
    return max(m.max() for m in ms) - 60


res = {"strokes": [], "adjacent": [], "octaves": []}
for v, rr in ON:
    if True:
        s_on, B_on = strokes[("SN", v, rr)]
        if not off_stick.min() <= s_on <= off_stick.max():
            res["strokes"].append({"v": v, "rr": rr, "left_out": "outside the off strokes' range"})
            continue
        B_off = np.empty_like(B_on)
        for b in range(B_off.shape[0]):
            for k in range(B_off.shape[1]):
                B_off[b, k] = np.interp(s_on, off_stick, off_B[:, b, k])
        # The jazz part at this stroke's place in its own dynamic range.
        x = (s_on - lo_s) / max(hi_s - lo_s, 1e-6)
        js = j_stick.min() + x * (j_stick.max() - j_stick.min())
        D = np.empty_like(B_on)
        for b in range(D.shape[0]):
            for k in range(D.shape[1]):
                D[b, k] = np.interp(js, j_stick, j_D[:, b, k])
        fl = floor_of(B_on, B_off)
        pred = np.maximum(B_on - D, fl)
        real = np.maximum(B_off, fl)
        err = float(np.sqrt(np.mean((region(pred) - region(real)) ** 2)))
        res["strokes"].append({"v": v, "rr": rr, "err_db": round(err, 2)})
        real_part = np.maximum(B_on, fl) - real
        row = {}
        for lo, hi in [(2000, 4000), (4000, 8000), (8000, 16000)]:
            sb = (CENTRES >= lo) & (CENTRES < hi)
            pm = float(np.mean(D[np.ix_(sb, sel_k)]))
            rm = float(np.mean(real_part[np.ix_(sb, sel_k)]))
            row[f"{lo}-{hi}"] = {"predicted": round(pm, 1), "real": round(rm, 1), "gap": round(pm - rm, 1)}
        res["octaves"].append({"v": v, "rr": rr, **row})
for rr in [1, 2]:
    for a, b in zip(OFF_V[:-1], OFF_V[1:]):
        Ba, Bb = strokes[("NS", a, rr)][1], strokes[("NS", b, rr)][1]
        fl = floor_of(Ba, Bb)
        d = float(np.sqrt(np.mean((region(np.maximum(Ba, fl)) - region(np.maximum(Bb, fl))) ** 2)))
        res["adjacent"].append({"pair": f"v{a}-v{b}", "rr": rr, "diff_db": round(d, 2)})
med_err = float(np.median([s["err_db"] for s in res["strokes"] if "err_db" in s]))
med_adj = float(np.median([a["diff_db"] for a in res["adjacent"]]))
worst_gap = max(abs(o[k]["gap"]) for o in res["octaves"] for k in o if "-" in k)
# The bar's second part on the octaves' mean over the six strokes.
mean_gap = {}
for k in ["2000-4000", "4000-8000", "8000-16000"]:
    mean_gap[k] = round(float(np.mean([o[k]["gap"] for o in res["octaves"]])), 1)
res["verdict"] = {
    "median_error_db": round(med_err, 2),
    "median_adjacent_dynamics_db": round(med_adj, 2),
    "bar_1": med_err <= med_adj,
    "octave_mean_gaps_db": mean_gap,
    "worst_single_stroke_gap_db": worst_gap,
    "bar_2": all(abs(g) <= 3.0 for g in mean_gap.values()),
}
res["verdict"]["pass"] = res["verdict"]["bar_1"] and res["verdict"]["bar_2"]
json.dump(res, open(OUT, "w"), indent=1)
print(json.dumps(res["verdict"], indent=1))
for s in res["strokes"]:
    print(s)
for o in res["octaves"]:
    print(o)
for a in res["adjacent"]:
    print(a)
