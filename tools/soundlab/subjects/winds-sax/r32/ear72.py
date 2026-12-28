"""ear72.py (round 32, step 4): does the new tube move the tone toward the real one? v64 against the base bore
(cavity 1.24, the body vent at each fingering's mode-2 node, the neck vent at 0.03 / 0.02; the present EQ), each
rendered by `modal_sax.render` (its own tuning search, 2.5 s, mf), measured by `deep.measure` (levels re the note's
own total, so the level does not enter: matched by construction), against every reference take at the note at mf.

Notes (first register, then second; cells that speak in both): alto 56, 61, 64, 66, 68, 73; tenor 46, 50, 55, 60,
65, 70 (deep.py's matched set, alto 78 swapped for 64: v64 does not speak at 78).

Per note: the spectral envelope (median partial level re total per third-octave band of partial frequency,
100 Hz-12 kHz, `deep.envelope`, takes pooled per set then across sets) model minus takes, its mean |dB| over the
bands both have; and the attack (`t_h1_10_90`, the fundamental's 10-90 % rise, ms) model minus the takes' median.

    ear72.py
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, "C:/projects/winds-archive/rust-work/r29")
sys.path.insert(0, "C:/projects/daw-r51/sax/tools/soundlab/subjects/winds-sax")
import node64 as N  # noqa: E402
import deep  # noqa: E402

S = N.S
NOTES = {"alto": (56, 61, 64, 66, 68, 73), "tenor": (46, 50, 55, 60, 65, 70)}
REG2 = {"alto": 65, "tenor": 60}
SETS = {"alto": deep.ALTO, "tenor": deep.TENOR}
CACHE = Path("C:/projects/winds-archive/rust-work/r29/ear72-cache")
EDGES = 2 ** np.arange(np.log2(100), np.log2(12000), 1 / 3)
_params = S.params
_cur = {}


def _p(ver):
    if ver == "base32":
        p = dict(_params("v64"), mp_vol={"alto": 1.24, "tenor": 1.24})
        if _cur.get("node") is not None:
            p["body_vent"] = {"alto": _cur["node"], "tenor": _cur["node"]}
        return p
    return _params(ver)


S.params = _p


def refs(inst, midi):
    out = []
    root = deep.ref_root()
    for r in deep.catalogue():
        if r["inst"] in SETS[inst] and r["note"] == midi and r["dyn"] == "mf":
            key = deep.ref_key(r)
            main = deep.OUT / "cache" / (key + ".json")
            if main.exists():
                m = json.loads(main.read_text(encoding="utf-8"))
            else:
                def fn(r=r):
                    x, _ = deep.audio.read(root / r["path"], deep.SR, channels=1)
                    return deep.measure(x[:, 0], midi)
                m = deep.cached(CACHE, key, fn)
            if "error" not in m:
                out.append(({"set": r["inst"]}, m))
    return out


def model(inst, midi, ver):
    key = f"{ver}-{inst}-{midi}-mf"
    p = CACHE / "cache" / (key + ".json")
    if p.exists():
        return json.loads(p.read_text(encoding="utf-8"))
    _cur["node"] = None
    if ver == "base32" and midi >= REG2[inst]:
        base = dict(_params("v64"), mp_vol={"alto": 1.24, "tenor": 1.24}, body_vent=None)
        _cur["node"], *_ = N.node_m(base, inst, midi)
    S._VOICES.clear()
    y, info = S.render(midi, "mf", 2.5, version=ver, inst=inst)
    m = deep.measure(y, midi)
    m["_info"] = {k: info.get(k) for k in ("sounds_at_note", "vari_cents", "scale", "gamma_scale") if k in info}
    m["_node"] = _cur["node"]
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(deep.jl(m)), encoding="utf-8")
    return m


def main():
    tot = {"v64": [[], []], "base32": [[], []]}
    for inst in ("alto", "tenor"):
        for midi in NOTES[inst]:
            rr = refs(inst, midi)
            env_r = deep.envelope(rr, lambda r: True, EDGES)
            att_r = float(np.nanmedian([m["attack"]["t_h1_10_90"] for _, m in rr if m.get("attack")]))
            line = f"{inst} {midi} (reg {1 if midi < REG2[inst] else 2}, {len(rr)} takes, attack {att_r:5.1f} ms)"
            for ver in ("v64", "base32"):
                m = model(inst, midi, ver)
                env_m = deep.envelope([({"set": "model"}, m)], lambda r: True, EDGES)
                ok = np.isfinite(env_m) & np.isfinite(env_r)
                d = env_m[ok] - env_r[ok]
                att = m["attack"]["t_h1_10_90"] if m.get("attack") else float("nan")
                tot[ver][0].append(float(np.mean(np.abs(d))))
                tot[ver][1].append(abs(att - att_r))
                line += (f" | {ver}: env {np.mean(np.abs(d)):4.1f} dB (signed {np.mean(d):+4.1f}, {ok.sum()} bands) "
                         f"attack {att - att_r:+6.1f} ms {m.get('_info', {})}")
            print(line, flush=True)
    for ver in ("v64", "base32"):
        e, a = np.array(tot[ver][0]), np.array(tot[ver][1])
        print(f"{ver}: envelope mean |dB| {np.mean(e):.2f} (median {np.median(e):.2f}); attack mean |ms| "
              f"{np.nanmean(a):.1f} (median {np.nanmedian(a):.1f})", flush=True)


if __name__ == "__main__":
    main()
