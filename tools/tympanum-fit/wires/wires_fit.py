"""Wires: what a snare's wires add to each band of a stroke, measured on the jazz kit's source.

Virtuosity Drums (CC0-1.0; Versilian Studios and Karoryfer Samples, played by Austin
McMahon — the jazz kit's tables 17-24 are measured from it) recorded its snare with the
snares on (`snare_center`, 36 layers) and off (`snareoff_center`, 12). Its own SFZ maps the
off strokes behind controller 21 (`locc21=101`, `Programs/mappings/*_all.sfz`); Cantus's copy
of the pack does not play them, and is not changed: this script is the local map — it reads
each mic's `<mic>/snare_center_map.sfz` and `snareoff_center_map.sfz` and mixes the
microphones the kit's own mix opens at its defaults (`02-full-kit.sfz` `set_cc101..111`: the
kick mic, the snare mic and the overheads at full, mid, room and vintage closed), so a
stroke here is the stroke the recorded kit plays.

Each stroke: its onset (−30 dB of its peak), then in each of the engine's quarter-octave
bands (`pulsus_measured_tables.rs` `CENTRES`) the energy around each of its breakpoints
(`BP_MS`) — a window of ±max(0.25 ms, 12 % of the time) — in dB. Each snares-off layer is
paired with the snares-on strokes by the stick (the first 1.5 ms, before a wire answers):
the on strokes' band levels interpolated at the off stroke's stick level. The wires' part
is then, band by band and breakpoint by breakpoint, `on − off` in dB (positive: the wires
add; negative: they damp the head) where the snares-on stroke stands over the recording's
floor (60 dB under the stroke's peak band), the off stroke taken at the floor where it is
under it (so a wire's part over a silent bare head is a lower bound), 0 where the on stroke
is under the floor.

Out: JSON with the bands, breakpoints, and per off layer its velocity (the middle of its
`lovel..hivel`), its stick level, and its `on_minus_off` [band][breakpoint] dB.

usage: python -I wires_fit.py <virtuosity root> <out.json> [cantus-dsp/src]
"""
import json, os, re, sys
import numpy as np
import soundfile as sf

V, OUT = sys.argv[1], sys.argv[2]
SRC = sys.argv[3] if len(sys.argv) > 3 else os.path.join(
    os.path.dirname(__file__), "..", "..", "..", "crates", "cantus-dsp", "src")
MICS = ["kickmic", "snaremic", "oh"]


def engine_grid():
    t = open(os.path.join(SRC, "pulsus_measured_tables.rs"), encoding="utf-8").read()
    def arr(name):
        m = re.search(name + r": \[f32; \w+\] = \[([^\]]*)\]", t)
        return np.array([float(x) for x in m.group(1).split(",")])
    return arr("CENTRES"), arr("BP_MS")


CENTRES, BP_MS = engine_grid()


def regions(mic, art):
    p = f"{V}/Programs/mappings/{mic}/{art}_map.sfz"
    out, cur = [], None
    for line in open(p, encoding="utf-8", errors="replace"):
        line = line.strip()
        if line.startswith("<region>"):
            cur = {"lovel": 1, "hivel": 127}
            out.append(cur)
        elif cur is not None and "=" in line:
            k, v = line.split("=", 1)
            cur[k.strip()] = v.strip()
    for r in out:
        r["lovel"], r["hivel"] = int(r["lovel"]), int(r["hivel"])
        r["file"] = os.path.normpath(os.path.join(V, "Programs", r["sample"]))
    return out


def stroke(art, i):
    """Layer `i` of `art`, the open microphones summed, mono."""
    x, sr = None, None
    for mic in MICS:
        r = regions(mic, art)[i]
        y, sr = sf.read(r["file"], always_2d=True)
        y = y.mean(axis=1)
        x = y if x is None else (x[: len(y)] + y[: len(x)])
    return x, sr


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


def layers(art):
    rs = regions("snaremic", art)
    res = []
    for i, r in enumerate(rs):
        x, sr = stroke(art, i)
        s, B = bands(x, sr)
        res.append({"vel": 0.5 * (r["lovel"] + r["hivel"]), "stick": s, "bands": B})
        print(art, i, round(s, 1), file=sys.stderr)
    return res


on = sorted(layers("snare_center"), key=lambda r: r["stick"])
off = layers("snareoff_center")
on_stick = np.array([r["stick"] for r in on])
on_B = np.array([r["bands"] for r in on])
out = {"centres_hz": CENTRES.tolist(), "bp_ms": BP_MS.tolist(), "mics": MICS, "layers": []}
for r in off:
    s = r["stick"]
    # The on strokes' bands at this stick level (each band and breakpoint interpolated in dB
    # over the on strokes' stick levels; past the ends, the nearest).
    B_on = np.empty_like(r["bands"])
    for b in range(B_on.shape[0]):
        for k in range(B_on.shape[1]):
            B_on[b, k] = np.interp(s, on_stick, on_B[:, b, k])
    floor = max(B_on.max(), r["bands"].max()) - 60
    d = np.where(B_on > floor, B_on - np.maximum(r["bands"], floor), 0.0)
    out["layers"].append({
        "vel": r["vel"],
        "stick_db": round(s, 2),
        "stick_gap_db": round(float(s - np.interp(s, on_stick, on_stick)), 2),
        "on_minus_off": np.round(d, 2).tolist(),
    })
json.dump(out, open(OUT, "w"), indent=0)
# A summary: the wires' part by octave groups at a few breakpoints, softest to hardest.
groups = [(250, 1000), (1000, 2000), (2000, 4000), (4000, 8000), (8000, 16000)]
for L in out["layers"]:
    d = np.array(L["on_minus_off"])
    row = []
    for lo, hi in groups:
        sel = (CENTRES >= lo) & (CENTRES < hi)
        row.append([round(float(d[sel][:, k].mean()), 1) for k in (7, 10, 12, 14, 16)])
    print("vel", L["vel"], "stick", L["stick_db"], row)
