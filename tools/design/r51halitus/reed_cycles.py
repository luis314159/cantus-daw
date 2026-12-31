"""Round 51, Halitus: how the reed moves over one period at each dynamic, from the reference
model itself (tools/soundlab/subjects/winds-sax/modal_sax.py, its own `loop`): the channel's
opening 1 + x over a held note's period, 48 points, five dynamics. Writes reed_cycles.json."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SAX = os.path.join(HERE, "..", "..", "soundlab", "subjects", "winds-sax")
sys.path.insert(0, os.path.abspath(os.path.join(HERE, "..", "..", "soundlab")))
sys.path.insert(0, os.path.abspath(SAX))
import numpy as np  # noqa: E402

import modal_sax as ms  # noqa: E402



def held(inst, midi, d, p):
    """The held note alone: the loop at the class's breath and lip, no wander, no noise."""
    v = ms.voice(midi, inst, p)
    sr = 48000 * ms.OS
    n = int(.32 * sr)
    g = np.full(n, p["gamma"][d]) * np.clip(np.arange(n) / (.03 * sr), 0, 1)
    z = p["zeta"][d] if isinstance(p["zeta"], dict) else p["zeta"]
    top = p["voice_top"][inst] if isinstance(p["voice_top"], dict) else p["voice_top"]
    if top == "lattice":
        top = v.lattice_fc()
    C = v.C.copy()
    fdb = p["first_db"][inst] if isinstance(p["first_db"], dict) else p["first_db"]
    if fdb and v.register == 1:
        C[v.i_note] *= 10 ** (fdb / 20)
    wr, qr, tau = ms.reed_at(p, inst, midi, v.horn.x0)
    _, _, X = ms.loop(n, sr, v.voiced(p["voicing"], top), v.Q, C, v.d, g, z, 2 * np.pi * wr, qr, lay=p["lay"])
    return 1 + X, sr, v.w[v.i_note] / (2 * np.pi)


if __name__ == "__main__":
    out = {}
    p = ms.params("v31")
    print("gamma", p["gamma"], "zeta", p["zeta"], flush=True)
    for inst, midi in (("alto", 61), ("tenor", 56)):
        for d in ("pp", "p", "mf", "f", "ff"):
            if d not in p["gamma"]:
                continue
            x, sr, f = held(inst, midi, d, p)
            seg = x[int(.24 * sr):]
            # the period: the lag of the best match near the note's own
            T0 = sr / f
            lags = np.arange(int(T0 * .8), int(T0 * 1.25))
            m = seg - seg.mean()
            T = lags[int(np.argmax([np.dot(m[:4000], m[k:k + 4000]) for k in lags]))]
            k0 = int(np.argmax(seg[:T]))
            y = np.maximum(np.interp(k0 + np.arange(48) / 48 * T, np.arange(len(seg)), seg), 0)
            out[f"{inst}.{d}"] = [round(float(q), 3) for q in y]
            print(inst, d, round(sr / T, 1), "Hz; widest", round(y.max(), 2), "least", round(y.min(), 2), "shut for", round(float(np.mean(y < .02)), 2), flush=True)
    json.dump(out, open(os.path.join(HERE, "reed_cycles.json"), "w"))
