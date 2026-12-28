"""Round 34 (`docs/winds/w2-brass.md` 34.5): why three of v93's held notes do not lock (G2 pp k2,
A-flat 2 mf k1, G2 mf k2), against locked seeds of the same notes.

    python -I tb_lockdiag34.py v93 43-pp-2,44-mf-1,43-mf-2,43-pp-1,43-mf-1,44-mf-2

The guess under test: after the tuning the lip settles off the regime and runs loosely locked. A
refutable reading, per render (the survey's seed k, rendered again; renders are deterministic):
- over 0.2 s windows of the held note: the sounding pitch (cents re the note), the lip's own
  frequency re the sounding pitch (the lip's tuning x the wander it is given, `LAST["cents_slow"]`
  + `LAST["cents_fast"]`), and the turning of the relative phase phi_2 = arg c_2 - 2 arg c_1 (as
  `lock_r34`: in cents of the free mode's offset);
- the onset of the beating: the first time the unwrapped phi_2 has turned a quarter turn from its
  value at the start of the steady part;
- the prediction: on the unlocked renders the lip's offset from the sounding pitch is larger than on
  the locked seeds of the same note, and it grows before the beating starts.
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import lip_trombone as LT  # noqa: E402
import tb_sound34  # noqa: E402

WIN = 0.2


def phases(y, sr, f0):
    """(times, unwrapped phi_2) once a period, as lock_r34 demodulates (boxcar of two periods)."""
    t = np.arange(len(y)) / sr
    P = int(round(sr / f0))
    box = np.ones(2 * P) / (2 * P)
    c = {k: np.convolve(y * np.exp(-2j * np.pi * k * f0 * t), box, mode="same")[::P] for k in (1, 2)}
    phi = np.unwrap(np.angle(c[2]) - 2 * np.angle(c[1]))
    return t[::P], phi, np.abs(c[1]), np.abs(c[2])


def one(ver, midi, dyn, k):
    import baselines
    import tb_lock34
    f = 440.0 * 2 ** ((midi - 69) / 12)
    seed = LT.S._seed(midi, dyn) + tb_sound34.offset(k)
    keep = {}
    orig = LT.lip2_loop

    def watch(*a):
        # the loop's arguments: a[1] its rate, a[8] the lips (rad/s), a[13] the lip's detune
        # (the wander as the lip gets it, lip_gain applied), None when the lip is not moved
        out = orig(*a)
        if a[0] > 2.5 * a[1]:   # a full note (the tuning's tries are 0.8 s, about 1.5 s with the lead-in)
            det = a[13]
            keep.update(sr2=a[1], f_lip=a[8][0][0] / (2 * np.pi),
                        cents=None if det is None else 1200 * np.log2(np.asarray(det)))
        return out
    LT.lip2_loop = watch
    try:
        y, info = LT.tb_render(midi, dyn, 2.5, version=ver, seed=seed)
    finally:
        LT.lip2_loop = orig
    y = np.asarray(y, float)
    sr = LT.SR
    vari = info.get("vari_cents") or 0.0
    lk = tb_lock34.lock_of(y, sr, midi)
    f0 = lk["f0"]
    tp, phi, a1, a2 = phases(y, sr, f0)
    pre = LT.S.PRE
    t0s = pre + 0.4
    i0 = int(np.searchsorted(tp, t0s))
    turn = np.abs(phi - phi[i0]) / (2 * np.pi)
    on = np.flatnonzero((turn > 0.25) & (tp > t0s))
    t_beat = float(tp[on[0]] - pre) if len(on) else None
    # the wander's cents per output sample (its own rate: the control's length over the note)
    wc = keep.get("cents")
    print(f"{ver} {midi}-{dyn} k{k}: lock {lk['off']} c (R {lk['R']}), vari {vari:+.1f} c, lip scale "
          f"{info.get('lip_scale'):.4f}, slide {info.get('slide_cents'):+.1f} c; beating from "
          f"{'never' if t_beat is None else f'{t_beat:.2f} s'}", flush=True)
    rows = []
    for a in np.arange(0.3, 2.4, WIN):
        s0, s1 = int((pre + a) * sr), int((pre + a + WIN) * sr)
        seg = y[s0:s1]
        fm = baselines.pitch_of(np.concatenate([np.zeros(int(0.05 * sr)), seg]), f) if len(seg) else None
        pc = 1200 * np.log2(fm / f) - vari if fm else float("nan")     # before the varispeed
        m = (tp >= pre + a) & (tp < pre + a + WIN)
        rate = float(np.polyfit(tp[m], phi[m], 1)[0]) if m.sum() > 3 else float("nan")   # rad/s
        off = 1200 * np.log2(1 + abs(rate) / (2 * np.pi * 2 * f0))
        if wc is not None and len(wc):
            j0, j1 = int((pre + a) * keep["sr2"]), int((pre + a + WIN) * keep["sr2"])
            wv = float(np.mean(wc[j0:max(j1, j0 + 1)]))
        else:
            wv = 0.0
        rows.append((a, pc, wv, off, 20 * np.log10(np.median(a2[m]) / np.median(a1[m]) + 1e-12) if m.sum() else float("nan")))
    lip0 = 1200 * np.log2(keep["f_lip"] / f) if keep else float("nan")
    print(f"   the lip's own tuning {lip0:+.1f} c re the note (mode 1); t s, pitch c (before the varispeed), "
          "lip wander c, the lip's detune re the pitch c (wander - pitch), turning c, h2/h1 dB")
    for a, pc, wv, off, h21 in rows:
        print(f"  {a:4.1f}  {pc:+7.2f}   {wv:+8.2f}      {wv - pc:+8.2f}      {off:6.2f}    {h21:+6.1f}")
    return rows, t_beat, lk


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    for c in argv[1].split(","):
        m, d, k = c.split("-")
        one(argv[0], int(m), d, int(k))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
