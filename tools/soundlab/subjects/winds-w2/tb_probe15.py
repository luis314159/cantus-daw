"""Round 15 (`docs/winds/w2-brass.md` section 15): the position bore made steady, its steepening
sized per note, its starts.

    python -I tb_probe15.py grain v58 46ff,41ff "" "|" lips=0.82:2:10:1/1.2:3:4:-1
        # per variant: the listener's grain (the level's 2-20 Hz motion, dB, and its ratio to the
        # takes' largest), the attack peak, the pitch at 20 ms, the centroid, the gates that fire
    python -I tb_probe15.py steep v58 41,46,50,55,60,65,70 0.4,0.7,1.0,1.5,2.5
        # per ff note and steepening gain: the centroid against the TinySOL take's; the gain that
        # meets it (log-interpolated) and the power law fitted through those gains; a fifth
        # argument (mf) sizes that dynamic instead
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))


def _env():
    import lip_trombone as T
    import listener_w2 as LW
    import w2common as C
    import deep_w2 as D
    from soundlab import battery
    import deep
    import tb_probe6 as P6
    return T, LW, C, D, battery, deep, P6


CLS = {"pp": "soft", "mf": "mid", "ff": "loud"}


def _take(D, midi, dyn, takes):
    tk = [m for r, m in takes if r["midi"] == midi and r["dyn"] == dyn and "tinysol" in r["set"]]
    return tk[0] if tk else None


def grain(version, cells, variants):
    T, LW, C, D, battery, deep, P6 = _env()
    cl = LW.cells("trombone")
    takes = D.refs("trombone", log=lambda *a: None)
    for cell in cells:
        midi, dyn = int(cell[:2]), cell[2:]
        es = sorted(cl.get((midi, CLS[dyn]), []), key=lambda e: (not e["anechoic"], e["inst"]))
        refs = [r for r in (LW.ref_readings(e) for e in es) if "error" not in r]
        key = "m:grain, level 2-20 Hz (dB)"
        rv = [r.get(key) for r in refs if r.get(key) is not None]
        kw = "m:pitch 0.3-2 Hz (cents)"
        wv = [r.get(kw) for r in refs if r.get(kw) is not None]
        tk = _take(D, midi, dyn, takes)
        print(f"{cell} takes: grain at most {max(rv) if rv else np.nan:.2f} dB; slow pitch wander "
              f"{min(wv) if wv else np.nan:.1f}-{max(wv) if wv else np.nan:.1f} c; TinySOL centroid "
              f"{tk['bright']['centroid'] if tk else np.nan:5.0f}", flush=True)
        for over in variants:
            tag = " ".join(f"{k}={v}" for k, v in over.items()) or "(as is)"
            y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
            y = 0.5 * np.asarray(y, float) / (np.max(np.abs(y)) or 1.0)
            mb = battery.readings(y, T.SR, C.midi_hz(midi), anechoic=any(e["anechoic"] for e in es))
            fs = battery.gates(mb, refs, C.midi_hz(midi)) if refs else []
            m = deep.measure(y, midi)
            gl = ((m.get("attack") or {}).get("glide") or {})
            g20 = gl.get("20", gl.get(20))
            pk = P6.env_course(y, midi)[0]
            g = sorted({x.split(":")[0] for x in fs})
            print(f"  {tag[:60]:60s} grain {mb.get(key, np.nan):.2f} dB wander {mb.get(kw, np.nan):4.1f} c pk {pk:+5.1f} g20 "
                  f"{g20 if g20 is not None else np.nan:+5.0f} cen {m['bright']['centroid']:5.0f} "
                  f"lip {info.get('lip_cents') or 0:+5.0f} slide {info.get('slide_cents'):+5.0f} "
                  f"{'/'.join(g) or 'ok'}", flush=True)


def steep(version, notes, gains, dyn="ff"):
    T, LW, C, D, battery, deep, P6 = _env()
    takes = D.refs("trombone", log=lambda *a: None)
    fit_f, fit_g = [], []
    for midi in notes:
        tk = _take(D, midi, dyn, takes)
        if tk is None:
            print(f"{midi} {dyn}: no TinySOL take", flush=True)
            continue
        tgt = tk["bright"]["centroid"]
        cens = []
        for gn in gains:
            sg = {"pp": 1.0, "mf": 1.0, "ff": 1.0}
            sg[dyn] = gn
            y, info = T.tb_render(midi, dyn, 1.6, version=version, steep_gain=sg, steep_gain_exp=0.0)
            cens.append(deep.measure(np.asarray(y, float), midi)["bright"]["centroid"])
        line = " ".join(f"{gn:.2f}:{c:5.0f}" for gn, c in zip(gains, cens))
        g_hit = np.nan
        for i in range(len(gains) - 1):
            c0, c1 = cens[i], cens[i + 1]
            if (c0 - tgt) * (c1 - tgt) <= 0 and c1 != c0:
                u = (tgt - c0) / (c1 - c0)
                g_hit = float(np.exp(np.log(gains[i]) + u * (np.log(gains[i + 1]) - np.log(gains[i]))))
                break
        print(f"{midi} {dyn} take {tgt:5.0f} | {line} | gain {g_hit:.2f}", flush=True)
        if np.isfinite(g_hit):
            fit_f.append(C.midi_hz(midi))
            fit_g.append(g_hit)
    if len(fit_f) >= 2:
        x = np.log(np.array(fit_f) / 196.0)
        yv = np.log(np.array(fit_g))
        b, a = np.polyfit(x, yv, 1)
        print(f"fit: gain = {np.exp(a):.3f} x (f / 196)^{b:.3f}; residuals (dB of gain) "
              + " ".join(f"{20 * (yv[i] - a - b * x[i]) / np.log(10):+.1f}" for i in range(len(x))))


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    cmd, ver = argv[0], argv[1]
    if cmd == "grain":
        import tb_probe as TP
        rest = " ".join(argv[3:]).split("|")
        variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
        grain(ver, argv[2].split(","), variants)
    elif cmd == "steep":
        steep(ver, [int(x) for x in argv[2].split(",")], [float(x) for x in argv[3].split(",")],
              argv[4] if len(argv) > 4 else "ff")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
