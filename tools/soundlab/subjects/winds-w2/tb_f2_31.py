"""Round 31: F2's swell, the cause before any fit.

The listener's ATTACK gate (`battery.readings`) reads `rise_ms`: the time from 10 % to 90 % of
the total short-term loudness's mean over the steady window (`notes.steady_window`). This tool
reads the same quantities, and what lies behind them, the same way for real takes and renders:

  python -I tb_f2_31.py curve 41 loud [v74,v74r1,...]   # real takes of the cell (and neighbours), then renders
  python -I tb_f2_31.py curve 41 soft v74,v74r1

Per clip: rise_ms, the 10 / 90 % crossings after t_on (ms), the steady window (s after t_on),
the loudness at fixed times re the steady loudness (%), the steady loudness's slope over the
window (% per s) and its slow wander (sd of the 50 ms-smoothed loudness, %), and the level
(dB re its own steady) of the fundamental and of partials 2-5 at the same times.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402
from soundlab import audio, loudness, percept as P  # noqa: E402
from soundlab.notes import onset_end, steady_window  # noqa: E402

SR = C.SR
TIMES = (25, 50, 100, 150, 200, 300, 400, 600, 800, 1000)


def harm_course(x, f0, t_on, a, b, times):
    """Level (dB re the steady window's mean) of h1 and of h2-5 summed, at `times` ms after t_on,
    from 40 ms Hann frames."""
    n = int(0.04 * SR)
    w = np.hanning(n)

    def lev(t0):
        i = int(t0 * SR) - n // 2
        if i < 0 or i + n > len(x):
            return np.nan, np.nan
        X = np.abs(np.fft.rfft(x[i:i + n] * w))
        fr = np.fft.rfftfreq(n, 1 / SR)
        hk = [X[np.abs(fr - k * f0) <= 0.5 * f0 * 0.5].max() ** 2 for k in range(1, 6)]
        return hk[0], sum(hk[1:])
    st = [lev(t) for t in np.arange(a, b, 0.02)]
    s1 = np.nanmean([u[0] for u in st])
    s2 = np.nanmean([u[1] for u in st])
    out = []
    for ms in times:
        l1, l2 = lev(t_on + ms / 1000)
        out.append((10 * np.log10(l1 / s1 + 1e-12), 10 * np.log10(l2 / s2 + 1e-12)))
    return out


def curve_of(x, f0):
    x = np.asarray(x, float)
    x = x * 10 ** ((-23.0 - loudness.lufs(x, SR)) / 20)
    _, _, t_on0, t_end, _ = onset_end(x, SR)
    a, b = steady_window(x, SR, t_on0, t_end)
    tc = P.timecourse(x, SR)
    ar = P.attack_release(tc, a, b)
    t, N = tc["t"], tc["N"]
    Ns, t_on = ar["N_steady"], ar["t_on"]
    i_on = int(np.searchsorted(t, t_on)) if np.isfinite(t_on) else 0
    r10 = P._cross(t, N, 0.1 * Ns, i_on)
    r90 = P._cross(t, N, 0.9 * Ns, i_on)
    s = (t >= a) & (t < b)
    slope = float(np.polyfit(t[s], N[s] / Ns, 1)[0] * 100)
    k = max(int(0.05 / (t[1] - t[0])), 1)
    sm = np.convolve(N[s] / Ns, np.ones(k) / k, "valid")
    wander = float(np.std(sm) * 100)
    at = [float(np.interp(t_on + ms / 1000, t, N) / Ns * 100) for ms in TIMES]
    hc = harm_course(x, f0, t_on, a, b, TIMES)
    return {"rise_ms": (r90 - r10) * 1000, "r10": (r10 - t_on) * 1000, "r90": (r90 - t_on) * 1000,
            "win": (a - t_on, b - t_on), "dur": t_end - t_on, "slope": slope, "wander": wander,
            "N_at": at, "h1": [u[0] for u in hc], "h25": [u[1] for u in hc],
            "t_on": t_on, "Ns": Ns}


def show(tag, r):
    print(f"  {tag:34s} rise {r['rise_ms']:5.0f}  r10 {r['r10']:4.0f} r90 {r['r90']:5.0f}  win {r['win'][0]:.2f}-{r['win'][1]:.2f} s"
          f"  slope {r['slope']:+5.1f} %/s wander {r['wander']:4.1f} %", flush=True)
    print("      N %  " + " ".join(f"{v:4.0f}" for v in r["N_at"]), flush=True)
    print("      h1 dB" + " ".join(f"{v:+5.1f}" for v in r["h1"]), flush=True)
    print("      h2-5 " + " ".join(f"{v:+5.1f}" for v in r["h25"]), flush=True)


def main(argv):
    import listener_w2 as L
    if argv and argv[0] == "curve":
        note, cls = int(argv[1]), argv[2]
        vers = argv[3].split(",") if len(argv) > 3 and argv[3] else []
        out = {}
        print(f"{note} {cls}: loudness at " + " ".join(f"{t}" for t in TIMES) + " ms after t_on, re the steady loudness")
        print(" real takes (the listener's cell, neighbours a semitone either side):")
        for e in sorted(L.cells("trombone").get((note, cls), []), key=lambda e: (e["note"], e["inst"])):
            f0 = C.midi_hz(e["note"]) * 2 ** (e["cents"] / 1200)
            r = curve_of(C.read(e), f0)
            tag = f"{e['inst'][:14]} {e['note']} {e['dyn']} {Path(e['path']).name[:12]}"
            show(tag, r)
            out[tag] = r
        for v in vers:
            p = L.model_path(f"trombone-{v}", "trombone", note, L.MODEL_DYN[cls])
            if not p.exists():
                print(f"  {v}: no render at {p}")
                continue
            y = audio.read(p, SR, channels=1)[0][:, 0]
            r = curve_of(y, C.midi_hz(note))
            show(f"model {v}", r)
            out[f"model {v}"] = r
        o = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
        o.mkdir(parents=True, exist_ok=True)
        (o / f"f2-curve-{note}-{cls}.json").write_text(json.dumps(C.jl(out)))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
