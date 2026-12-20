"""Clarinet A5 (MIDI 81, the top of the clarion): why v4's attack is slow and blunt and its
breath 6-9 dB over the takes', and what fixes it (`docs/winds/w2.md` 4.5). Each variant is
rendered at pp, mf and ff and read by the listener's battery (`battery.readings`) against the
real takes of its cell (`listener_w2.cells`): the rise (ms), the attack's peak over the steady
level (dB), and the floor between the partials per band (dB re the note) - the readings the
ATTACK, BLUNT and AIR gates take.

    python -I a5_probe.py impedance                  # the fingering's peaks: which resonance leads
    python -I a5_probe.py run base noise=0 air_db=0 reg_res=0.08 ...   # variants (key=value[,..])

A variant is `name` or `key=value` pairs joined by `+` (e.g. `gamma_clarion.ff=0.50+noise=0.003`; a tuple as `top_trim=-8:77:81`);
`base` is the version unchanged (`--version v5`; default the latest).
"""
import copy
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
import listener_w2 as LW  # noqa: E402
import modal_clarinet as MC  # noqa: E402
from soundlab import battery  # noqa: E402

SR = C.SR
MIDI = 81
VER = [None]
CELL = {"pp": "soft", "mf": "mid", "ff": "loud"}
AIR = ("air 0.2-1 kHz (dB)", "air 1-2 kHz (dB)", "air 2-4 kHz (dB)", "air 4-8 kHz (dB)")


def impedance():
    """The A5 fingering's input impedance peaks (Hz, ratio to the note, dB re Z_c, Q)."""
    for midi in (76, 79, 81, 82):
        v = MC.voice(midi)
        fk = v.w / (2 * np.pi)
        fg = np.arange(10.0, 12000.0, 1.0)
        mag = 20 * np.log10(np.abs(v.Zin))
        print(f"{midi} open {v.n_open} reg {v.register}: note {v.f:.1f}")
        for k in range(min(7, len(fk))):
            i = int(np.argmin(np.abs(fg - fk[k])))
            print(f"   peak {fk[k]:8.1f} Hz  x{fk[k] / v.f:5.2f}  {mag[i]:5.1f} dB  Q {v.Q[k]:6.1f}  C {v.C[k]:.3g}")


def refs(dyn):
    es = LW.cells("clarinet").get((MIDI, CELL[dyn]), [])
    R = [LW.ref_readings(e) for e in es if e["note"] == MIDI]
    return [r for r in R if "error" not in r]


def summary(R):
    rise = [r["rise_ms"] for r in R if np.isfinite(r.get("rise_ms", np.nan))]
    pk = [r["atk peak re steady (dB)"] for r in R if np.isfinite(r.get("atk peak re steady (dB)", np.nan))]
    air = [max(r[k] for r in R if np.isfinite(r.get(k, np.nan))) for k in AIR]
    return f"rise {np.median(rise):5.0f} ms (slowest {max(rise):4.0f})  peak {np.median(pk):+5.1f} dB  " + \
        "air max " + " ".join(f"{a:6.1f}" for a in air)


def apply(variant):
    """{'key': v, 'gamma_clarion.ff': v, ...} on top of the latest version's parameters."""
    over = {}
    if variant != "base":
        for kv in variant.split("+"):
            k, v = kv.split("=")
            over[k] = tuple(float(u) for u in v.split(":")) if ":" in v else float(v)
    return over


def render(over, dyn, dur=2.0):
    ver = VER[0] or MC.LATEST
    base = MC.params(ver)
    saved = copy.deepcopy(MC.VERSIONS[ver])
    geo = dict(MC.CLARINET)
    try:
        for k, v in over.items():
            if "." in k:
                a, b = k.split(".")
                MC.VERSIONS[ver][a] = dict(MC.VERSIONS[ver].get(a) or base[a], **{b: v})
            elif k == "air_db" and v == 0:
                MC.VERSIONS[ver][k] = None
            else:
                MC.VERSIONS[ver][k] = v
        if any(k in MC.CLARINET for k in over):
            MC.CLARINET.update({k: v for k, v in over.items() if k in MC.CLARINET})
            MC._BORE.clear()
            MC.S._VOICES.pop((MIDI, MC.INST), None)
        y, info = MC.render(MIDI, dyn, dur, version=ver)
    finally:
        MC.VERSIONS[ver] = saved
        if MC.CLARINET != geo:           # the bore as it was, and no voice built on the other
            MC.CLARINET.clear()
            MC.CLARINET.update(geo)
            MC._BORE.clear()
            MC.S._VOICES.pop((MIDI, MC.INST), None)
    return y, info


def run(variants):
    for dyn in ("pp", "mf", "ff"):
        print(f"== {dyn}: takes   {summary(refs(dyn))}")
        for var in variants:
            over = apply(var)
            y, info = render(over, dyn)
            m = battery.readings(np.asarray(y, float), SR, C.midi_hz(MIDI), anechoic=True)
            pk = m.get("atk peak re steady (dB)")
            print(f"   {var[:44]:44s} rise {m['rise_ms']:5.0f} ms  peak {pk if pk is None else round(pk, 1)!s:>5s} dB  air " +
                  " ".join(f"{m.get(k, np.nan):6.1f}" for k in AIR) +
                  f"  | gamma {info['gamma']:.3f} ok {info['ok']} closed {info['closed']:.2f}", flush=True)


def main(argv):
    if "--version" in argv:
        i = argv.index("--version")
        VER[0] = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    if argv and argv[0] == "impedance":
        impedance()
        return 0
    if argv and argv[0] == "run":
        run(argv[1:] or ["base"])
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
