"""Round 31: F2's start from inside the model.

  python -I tb_f2_31b.py inside 41 ff v74,v74r1 [param=value ...]

Renders the note (the whole note, no splice) and reads, at fixed times after the tongue, from the
last `lip2_loop` call (the tuned render): the mouth pressure (gamma, with its wander), the
mouthpiece pressure's and the flow's fundamental and partials 2-5 (dB re their own steady),
the lip opening's mean and its closed share, and the radiated loudness re steady (as the
listener reads it), plus the listener's rise_ms. Every reading re the steady window 0.8-2.3 s.
"""
from __future__ import annotations

import ast
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import lip_trombone as LT  # noqa: E402
import tb_f2_31 as F  # noqa: E402

TIMES = F.TIMES
CAP = {}
_orig = LT.lip2_loop


def _cap(n, sr, w, Q, C, d, gamma, *a, **k):
    P, U, H = _orig(n, sr, w, Q, C, d, gamma, *a, **k)
    CAP.update(P=P, U=U, H=H, gam=np.asarray(gamma, float), sr=sr)
    return P, U, H


LT.lip2_loop = _cap


def hlev(x, sr, f0, t0, n):
    i = int(t0 * sr) - n // 2
    if i < 0 or i + n > len(x):
        return np.nan, np.nan
    w = np.hanning(n)
    X = np.abs(np.fft.rfft(x[i:i + n] * w))
    fr = np.fft.rfftfreq(n, 1 / sr)
    hk = [X[np.abs(fr - j * f0) <= 0.25 * f0].max() ** 2 for j in range(1, 6)]
    return hk[0], sum(hk[1:])


def inside(midi, dyn, ver, over):
    y, info = LT.tb_render(midi, dyn, 2.5, version=ver, **over)
    sr = CAP["sr"]
    pre = LT.S.PRE
    f0 = LT.C.midi_hz(midi) if hasattr(LT, "C") and hasattr(LT.C, "midi_hz") else 440 * 2 ** ((midi - 69) / 12)
    n = int(0.04 * sr)
    rows = {}
    for name in ("P", "U"):
        x = CAP[name]
        st = [hlev(x, sr, f0, pre + t, n) for t in np.arange(0.8, 2.3, 0.02)]
        s1, s2 = np.nanmean([u[0] for u in st]), np.nanmean([u[1] for u in st])
        v = [hlev(x, sr, f0, pre + ms / 1000, n) for ms in TIMES]
        rows[name + " h1"] = [10 * np.log10(u[0] / s1 + 1e-12) for u in v]
        rows[name + " h2-5"] = [10 * np.log10(u[1] / s2 + 1e-12) for u in v]
    g, H = CAP["gam"], CAP["H"]
    gs = np.mean(g[int((pre + 0.8) * sr):int((pre + 2.3) * sr)])
    hs = np.mean(H[int((pre + 0.8) * sr):int((pre + 2.3) * sr)])
    win = lambda x, ms: x[int((pre + ms / 1000 - 0.01) * sr):int((pre + ms / 1000 + 0.01) * sr)]  # noqa: E731
    rows["gamma %"] = [float(np.mean(win(g, ms)) / gs * 100) for ms in TIMES]
    rows["open mean %"] = [float(np.mean(win(H, ms)) / hs * 100) for ms in TIMES]
    rows["closed %"] = [float(np.mean(win(H, ms) <= 0) * 100) for ms in TIMES]
    r = F.curve_of(y, f0)
    rows["radiated N %"] = r["N_at"]
    print(f"  {ver} {' '.join(f'{k}={v}' for k, v in over.items())}: rise {r['rise_ms']:.0f} ms, wander {r['wander']:.1f} %, slope {r['slope']:+.1f} %/s, sounds {info.get('ok')}", flush=True)
    for k, v in rows.items():
        print(f"      {k:13s}" + " ".join(f"{u:+6.1f}" for u in v), flush=True)
    return r


def with_knot(ver, dyn, over):
    """`over` applied on top of the version's note table: a key the table holds has its knots at
    this dynamic dropped (as `_spliced_render` does), so the override is not undone."""
    nt = LT.tb_params(ver).get("note_table") or {}
    if not any(k in nt for k in over):
        return dict(over)
    o = dict(over)
    o["note_table"] = {k: ({d: kn for d, kn in per.items() if d != dyn} if k in over else per) for k, per in nt.items()}
    return o


BAND02 = bool(os.environ.get("TB_AIR02"))   # round 32: render again an entry stored without the 0.2-1 kHz air


def switch(midi, dyn, vers, specs, out):
    """Whole-note variants per seed through the listener's own readings (`battery.readings`)."""
    import json
    from soundlab import battery
    res = json.loads(out.read_text()) if out.exists() else {}
    f0 = 440 * 2 ** ((midi - 69) / 12)
    import listener_w2 as L
    cls = {v: k for k, v in L.MODEL_DYN.items()}[dyn]
    for e in sorted(L.cells("trombone").get((midi, cls), []), key=lambda e: (e["note"], e["inst"])):
        if e["note"] != midi:
            continue
        m = L.ref_readings(e)
        print(f"  take {e['inst'][:12]:12s}{'':16s} rise {m['rise_ms']:5.0f}  peak {m['atk peak re steady (dB)']:+5.1f}  air4-8 {m['air 4-8 kHz (dB)']:+6.1f}  air.2-1 {m['air 0.2-1 kHz (dB)']:+6.1f}"
              f"  sharp {m['sharp']:.2f} grain {m['m:grain, level 2-20 Hz (dB)']:.2f} colour {m['m:colour 0.3-2 Hz (dB)']:.2f}", flush=True)
    for ver in vers:
        for key, ov in specs:
            tag = f"{ver}|{key}"
            if tag not in res or (BAND02 and "air02" not in res[tag]):   # round 32: the air at 0.2-1 kHz
                y, info = LT.tb_render(midi, dyn, 2.5, version=ver, **with_knot(ver, dyn, ov))
                m = battery.readings(np.asarray(y, float), LT.SR, f0)
                r = F.curve_of(y, f0)
                res[tag] = {"rise": m["rise_ms"], "peak": m["atk peak re steady (dB)"], "sharp": m["sharp"],
                            "grain": m["m:grain, level 2-20 Hz (dB)"], "colour": m["m:colour 0.3-2 Hz (dB)"],
                            "air48": m["air 4-8 kHz (dB)"], "air02": m["air 0.2-1 kHz (dB)"], "sounds": m["_pitch"]["sounds"],
                            "N": r["N_at"], "wander": r["wander"], "ok": bool(info.get("ok"))}
                out.write_text(json.dumps(LT.S.jl(res) if hasattr(LT.S, "jl") else res, default=float))
            q = res[tag]
            print(f"  {ver:6s} {key:22s} rise {q['rise']:5.0f}  peak {q['peak']:+5.1f}  air4-8 {q['air48']:+6.1f}" + (f"  air.2-1 {q['air02']:+6.1f}" if "air02" in q else "") + f"  sounds {q['sounds']!s:5s}"
                  + (f"  sharp {q['sharp']:.2f} grain {q['grain']:.2f} colour {q['colour']:.2f}" if "sharp" in q else "")
                  + f"  wander {q['wander']:4.1f}  N% at 50/100/150/200/400/800: " + " ".join(f"{q['N'][i]:4.0f}" for i in (1, 2, 3, 4, 6, 8)), flush=True)
    return res


def main(argv):
    if argv and argv[0] == "switch":     # switch 41 ff v74,v74r1 'base:' 'steep_off:steep_off=True' ...
        midi, dyn = int(argv[1]), argv[2]
        specs = []
        for s in argv[4:]:
            key, rest = s.split(":", 1)
            ov = {}
            for a in [u for u in rest.split(";") if u]:
                k, v = a.split("=", 1)
                ov[k] = ast.literal_eval(v)
            specs.append((key, ov))
        import os
        o = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
        o.mkdir(parents=True, exist_ok=True)
        switch(midi, dyn, argv[3].split(","), specs, o / f"f2-switch-{midi}-{dyn}.json")
        return 0
    if argv and argv[0] == "inside":
        midi, dyn = int(argv[1]), argv[2]
        over = {}
        for a in argv[4:]:
            k, v = a.split("=", 1)
            over[k] = ast.literal_eval(v)
        print(f"{midi} {dyn}: at " + " ".join(str(t) for t in TIMES) + " ms after the tongue")
        for ver in argv[3].split(","):
            inside(midi, dyn, ver, over)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
