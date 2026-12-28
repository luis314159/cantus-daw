"""Round 13 (`docs/winds/w2-brass.md` section 13): the lip's mouthpiece spectrum against the real
one. Beauchamp (Archives of Acoustics 37 (2012) 447-454) measured a played trombone's transfer
T = P_out / P_mouthpiece harmonic by harmonic: below 1 kHz it is the same at every dynamic and
every closed-position note from B-flat 1 to B-flat 4 (standard deviation 0.6 dB): one curve,
which his Table 1 samples at 58 Hz steps to 928 Hz (B-flat 1 mf). So below 1 kHz a take's
mouthpiece spectrum is its radiated spectrum less that curve:

    P_in,real(k) = P_out,take(k) - T_Beauchamp(k f1)     (dB, each relative to its fundamental)

(`--model-t` uses the model's own T instead: round 13 found that ill-conditioned, the model's T
at a harmonic moving 10 dB as the harmonic moves against the bore's peak.)

Per cell this prints the model's mouthpiece harmonics, the TinySOL take's inferred ones and the
rms difference over harmonics 2..8 below 930 Hz. His one printed mouthpiece spectrum (B-flat 1,
the pedal, Figs. 5-7 and Table 1) is the shape check: mf falls 26 dB from 58 Hz to 928 Hz.

    python -I tb_probe13.py v27 46mf 46ff 58mf 65mf                    # model against take
    python -I tb_probe13.py v27 46mf 65mf zeta=1.0 area_q=1.2           # with overrides (JSON values)
    python -I tb_probe13.py v53 46mf --t          # also the model's T and Beauchamp's, the outputs model / take
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import lip_trombone as T  # noqa: E402
import w2common as C  # noqa: E402

KMAX, FMAX = 8, 930.0
# Beauchamp 2012, Table 1: T(f) under performance (B-flat 1 mf), dB, at 58 k Hz, k = 1..16
TAB1_F = 58.0 * np.arange(1, 17)
TAB1_T = np.array([-30, -29, -21, -19, -21, -18, -10, -5, -6, -3, -4, 2, 0, 6, 7, 5], float)


def t_beauchamp(f):
    return np.interp(np.log(f), np.log(TAB1_F), TAB1_T)


def harm(x, sr, f0, k):
    """dB of harmonics 1..k by a Hann FFT's peak within +-0.3 f0, and the refined f0."""
    n = len(x)
    X = np.abs(np.fft.rfft(x * np.hanning(n)))
    fr = np.fft.rfftfreq(n, 1.0 / sr)
    sel = (fr > 0.85 * f0) & (fr < 1.15 * f0)
    f0 = float(fr[sel][np.argmax(X[sel])])
    out = []
    for h in range(1, k + 1):
        s = (fr > (h - 0.3) * f0) & (fr < (h + 0.3) * f0)
        out.append(20 * np.log10(max(float(X[s].max()) if np.any(s) else 0.0, 1e-30)))
    return np.array(out), f0


def take_audio(midi, dyn):
    for e in C.catalogue("trombone"):
        if e["note"] == midi and e["dyn"] == dyn and "tinysol" in e["inst"] and e["art"] != "vib":
            return np.asarray(C.read(e), float)
    return None


def cell(version, midi, dyn, over, model_t=False):
    y, info = T.tb_render(midi, dyn, dur=1.6, version=version, _debug=True, **over)
    sr = T.SR
    a, b = int((T.S.PRE + 0.5) * sr), int((T.S.PRE + 1.5) * sr)
    f0n = C.midi_hz(midi)
    k = max(2, min(KMAX, int(FMAX // f0n)))
    pin, f0 = harm(info["pm"][a:b], sr, f0n, k)
    pout, _ = harm(np.asarray(y, float)[a:b], sr, f0n, k)
    tm = pout - pin if model_t else t_beauchamp(f0 * np.arange(1, k + 1))
    x = take_audio(midi, dyn)
    if x is None:
        return None
    n = len(x)
    seg = x[int(0.35 * n):int(0.75 * n)]
    tk, _ = harm(seg, sr, f0n, k)
    real = tk - tm
    mod = pin - pin[0]
    real = real - real[0]
    d = mod[1:] - real[1:]
    return {"k": k, "model": mod.tolist(), "real": real.tolist(), "rms": float(np.sqrt(np.mean(d ** 2))),
            "bias": float(np.mean(d)), "closed": info.get("closed"), "f0": f0,
            "t_model": (pout - pin - (pout - pin)[0]).tolist(),
            "t_beau": (t_beauchamp(f0 * np.arange(1, k + 1)) - t_beauchamp(f0)).tolist(),
            "out_model": (pout - pout[0]).tolist(), "out_take": (tk - tk[0]).tolist()}


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    version = argv[0]
    over = {a.split("=", 1)[0]: json.loads(a.split("=", 1)[1]) for a in argv[1:] if "=" in a}
    model_t = "--model-t" in argv
    show_t = "--t" in argv
    cells = [a for a in argv[1:] if "=" not in a and not a.startswith("--")]
    tag = version + (" " + " ".join(f"{k}={json.dumps(v)}" for k, v in over.items()) if over else "")
    tot = []
    for c in cells:
        midi, dyn = int(c[:2]), c[2:]
        r = cell(version, midi, dyn, over, model_t)
        if r is None:
            print(f"{tag} {c}: no TinySOL take")
            continue
        tot.append(r["rms"])
        print(f"{tag} {c}: model h1..h{r['k']} " + " ".join(f"{v:+4.0f}" for v in r["model"])
              + f" | real " + " ".join(f"{v:+4.0f}" for v in r["real"])
              + f" | rms {r['rms']:4.1f} bias {r['bias']:+5.1f} closed {r['closed']:.2f}", flush=True)
        if show_t:
            for name in ("t_model", "t_beau", "out_model", "out_take"):
                print(f"    {name:9s} " + " ".join(f"{v:+4.0f}" for v in r[name]))
    if tot:
        print(f"{tag}: mean rms {np.mean(tot):.1f} dB over {len(tot)} cells")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
