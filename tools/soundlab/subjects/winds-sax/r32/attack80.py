"""attack80.py (round 33, A): the one arm as committed (sax.md round 33 item 3): t_attack 25 -> 40 ms (Gazengel &
Dalmont 2011 via Bergeot et al. 2014), everything else v64. Rendered by `modal_sax.render` (its own tuning, 2.5 s)
for v64 and the arm on the same cells, measured by `deep.measure`, against every take at the cell's dynamic.

Per cell: speaks (render's sounds_at_note), the fundamental's 10-90 % rise (attack.t_h1_10_90), the 0.57-1.8 kHz
partials' rise (yard77.rise_mid), the first 150 ms envelope's mean |dB| re the takes' pool (where takes exist), the
time to 90 % (the 5 ms RMS envelope from -40 dB re its steady level to -0.9 dB, ms), and the sustain (partials 1-12
re total over the steady window: max |dB| change, arm vs v64).

    attack80.py <diag|held> [shard k of n]
"""
import json
import sys

import numpy as np

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
import yard77 as Q  # noqa: E402

Y, E = Q.Y, Q.E
S, D = E.S, E.deep
_orig = E._params
OUT = E.CACHE / "att"


def _p(ver):
    if ver == "att40":
        return dict(_orig("v64"), t_attack=0.040)
    return _orig(ver)


S.params = _p
DIAG = [("alto", m, "mf") for m in (56, 64, 68)]
HELD = ([("alto", m, "mf") for m in (61, 66, 73)] + [("tenor", m, "mf") for m in E.NOTES["tenor"]]
        + [(i, m, d) for i in ("alto", "tenor") for m in E.NOTES[i] for d in ("pp", "ff")])


def t90(y, sr=48000):
    w = int(0.005 * sr)
    e = np.sqrt(np.convolve(np.asarray(y, float) ** 2, np.ones(w) / w, mode="same"))
    ss = np.median(e[int(0.8 * sr):int(1.8 * sr)])
    i0 = int(np.argmax(e >= ss * 10 ** (-40 / 20)))
    i9 = int(np.argmax(e >= ss * 10 ** (-0.9 / 20)))
    return (i9 - i0) * 1000.0 / sr


def run(ver, inst, midi, dyn):
    p = OUT / f"{ver}-{inst}-{midi}-{dyn}.json"
    if p.exists():
        return json.loads(p.read_text(encoding="utf-8"))
    S._VOICES.clear()
    y, info = S.render(midi, dyn, 2.5, version=ver, inst=inst)
    m = D.measure(y, midi)
    m["_t90"] = t90(y)
    m["_speaks"] = bool(info.get("sounds_at_note", False))
    m["_scale"] = info.get("scale")
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(D.jl(m)), encoding="utf-8")
    return m


def takes(inst, midi, dyn):
    out = []
    for r in D.catalogue():
        if r["inst"] in E.SETS[inst] and r["note"] == midi and r["dyn"] == dyn:
            mp = D.OUT / "cache" / (D.ref_key(r) + ".json")
            mm = json.loads(mp.read_text(encoding="utf-8")) if mp.exists() else D.cached(
                E.CACHE, D.ref_key(r), lambda r=r: D.measure(D.audio.read(D.ref_root() / r["path"], D.SR, channels=1)[0][:, 0], midi))
            if "error" not in mm:
                out.append(({"set": r["inst"]}, mm))
    return out


def main(cells):
    for inst, midi, dyn in cells:
        rr = takes(inst, midi, dyn)
        th = np.nanmedian([Q.h1(m) for _, m in rr]) if rr else np.nan
        tm = np.nanmedian([Q.rise_mid(m) for _, m in rr]) if rr else np.nan
        pool = Y.pooled(rr, "early") if rr else None
        row = f"{inst} {midi} {dyn} ({len(rr)} takes: h1 {th:5.1f}, mid {tm:5.1f} ms)"
        ms = {}
        for ver in ("v64", "att40"):
            m = run(ver, inst, midi, dyn)
            ms[ver] = m
            env = Y.mabs(Y.env_of(m, "early"), pool) if pool is not None else np.nan
            row += (f" | {ver}: {'speaks' if m['_speaks'] else 'SILENT'} h1 {Q.h1(m):5.1f} mid {Q.rise_mid(m):5.1f} "
                    f"env150 {env:4.1f} dB t90 {m['_t90']:5.1f} ms")
        a = np.array([np.nan if v is None else v for v in ms["v64"]["rel_total_db"][:12]], float)
        b = np.array([np.nan if v is None else v for v in ms["att40"]["rel_total_db"][:12]], float)
        row += f" | sustain max |d| {np.nanmax(np.abs(a - b)):.2f} dB"
        print(row, flush=True)


if __name__ == "__main__":
    which = DIAG if sys.argv[1] == "diag" else HELD
    if len(sys.argv) > 3:
        k, n = int(sys.argv[2]), int(sys.argv[3])
        which = which[k::n]
    main(which)
