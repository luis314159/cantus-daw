"""Round 34 step 1: is the survey's reader right at F2 ff (w2-brass.md 34.1)?

  python -I tb_reader34.py model v74 41 ff 1,2,4,5,3,10,11,13   # short renders: partials, the reader, the lip
  python -I tb_reader34.py real 41 ff [40,42]                     # the same reader over every real take

The survey reads `octave.sounds_at` on 0.30-0.45 s after the tongue. At F2 ff 24 seeds of 40 read
174-175 Hz, the octave above, while the tuning's pitch tracker read 87 Hz on the same renders. Here
the partials k f (k = 1..8) are measured on that window, re the strongest, with the reader's two
numbers (the SHS pitch and the odd/even balance), the lip's own frequencies (0.82 and 1.2 of the note
times the scale the tuning chose), and the same reader over the real takes at their own onsets.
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
import w2common as C  # noqa: E402

T0, T1 = 0.30, 0.45


def partials(y, sr, f, t0, t1, kmax=8):
    from soundlab import octave
    fr, S = octave._spectrum(y, sr, t0, t1)
    P = S ** 2
    tol = max(3 * fr[1], 0.02 * f)
    lv = np.array([octave._peak(fr, P, k * f, tol) for k in range(1, kmax + 1)])
    return 10 * np.log10(lv / lv.max() + 1e-12)


def read(y, sr, f, t0, t1):
    from soundlab import octave
    ok, f0, oe = octave.sounds_at(y, sr, f, t0=t0, t1=t1)
    return ok, f0, oe


def fixed(y, sr, f, t0, t1, cents=50.0, odd_min=-15.0):
    """The fix (reader 2): the SHS pitch as before; a reading of the octave above is the note when
    its odd partials are there (`odd_even_db` > odd_min, the test the reader already makes), since a
    tone on F3 has none of F2's odd partials. Any other reading fails as before."""
    from soundlab import octave
    f0 = octave.shs_f0(y, sr, lo=f / 2.6, hi=f * 2.6, t0=t0, t1=t1)
    oe = octave.odd_even_db(y, sr, f, t0, t1)
    if np.isfinite(f0) and abs(1200 * np.log2(f0 / (2 * f))) < cents and oe > odd_min:
        f0 = f0 / 2
    return bool(np.isfinite(f0) and abs(1200 * np.log2(f0 / f)) < cents and oe > odd_min), f0, oe


def show(tag, y, sr, f, t0, t1, extra=""):
    pk = partials(y, sr, f, t0, t1)
    ok, f0, oe = read(y, sr, f, t0, t1)
    ok2, f2, _ = fixed(y, sr, f, t0, t1)
    lev = 20 * np.log10(np.sqrt(np.mean(np.asarray(y)[int(t0 * sr):int(t1 * sr)] ** 2)) + 1e-12)
    print(f"  {tag:<22} reader {'ok ' if ok else 'NO '} {f0:6.1f} Hz  odd/even {oe:+6.1f} dB | fixed {'ok ' if ok2 else 'NO '} {f2:6.1f} Hz"
          f" | k1..8 dB " + " ".join(f"{v:5.1f}" for v in pk) + f" | level {lev:5.1f} dB{extra}", flush=True)


def model(ver, midi, dyn, ks, dur=0.6):
    import tb_sound34 as S34
    f = C.midi_hz(midi)
    print(f"{ver} {midi}-{dyn}, window {T0}-{T1} s after the tongue, then {T1}-{dur} s; partials of {f:.1f} Hz")
    for k in ks:
        seed = LT.S._seed(midi, dyn) + S34.offset(k)
        y, info = LT.tb_render(midi, dyn, dur, version=ver, seed=seed)
        ls = info.get("lip_scale") or 1.0
        lips = f" | lip {0.82 * ls * f:.1f}/{1.2 * ls * f:.1f} Hz (scale {ls:.3f}, lip_cents {info.get('lip_cents') or 0:+.1f}, vari {info.get('vari_cents'):+.1f})"
        show(f"k {k}", y, LT.SR, f, LT.S.PRE + T0, LT.S.PRE + T1, lips)
        show(f"k {k} later", y, LT.SR, f, LT.S.PRE + T1, LT.S.PRE + dur)


def onset(x, sr):
    n = int(0.005 * sr)
    e = np.sqrt(np.convolve(np.asarray(x, float) ** 2, np.ones(n) / n, "same"))
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0]) / sr


def real(midi, dyn, more=()):
    for m in (midi, *more):
        for e in C.catalogue("trombone"):
            if e["note"] != m or e["dyn"] != dyn or e["art"] == "vib":
                continue
            x = C.read(e)
            f = C.midi_hz(m) * 2 ** (e.get("cents", 0.0) / 1200)
            on = onset(x, C.SR)
            pl = "tinysol" if e["inst"].startswith("tinysol") else "iowa"
            show(f"{pl} {m}-{dyn} {Path(e['path']).stem[:12]}", x, C.SR, f, on + T0, on + T1, f" | onset {on:.2f} s")


def ladder(names=None):
    """The ladder's `DOES NOT SOUND ITS NOTE` read again from its saved renders (renders/<model>/,
    normalised, which neither reader minds): reader 1 as `deep_w2` ran it (`sounds_at` on 0.3-1.3 s,
    and the render's own `sounds_throughout` over the held note), and reader 2 on the same windows."""
    import json
    from soundlab import audio, octave
    rows = []
    for d in sorted((C.OUT / "renders").glob("trombone-*")):
        if names and d.name.split("-", 1)[1] not in names:
            continue
        for w in sorted(d.glob("trombone-*.wav")):
            midi, dyn = int(w.stem.split("-")[1]), w.stem.split("-")[2]
            cp = C.OUT / "cache" / f"model-{d.name}-trombone-{midi}-{dyn}.json"
            m = json.loads(cp.read_text(encoding="utf-8")) if cp.exists() else {}
            inf, oc = m.get("info") or {}, m.get("octave") or {}
            was = bool(inf.get("ok", True)) and bool(oc.get("sounds", True))
            if was:
                continue
            y = audio.read(w, C.SR, channels=1)[0][:, 0]
            f = C.midi_hz(midi)
            held = len(y) / C.SR - 0.3
            wins = list(np.arange(0.3, max(held - 1.0, 0.3) + 1e-9, 1.0)) + [max(held - 1.0, 0.3)]
            r2 = [fixed(y, C.SR, f, t, t + 1.0) for t in wins]
            ok2 = all(r[0] for r in r2) and inf.get("lip_cents") is not None and inf.get("cents") is not None and abs(inf["cents"]) < 3.0
            rows.append((d.name, midi, dyn, ok2))
            print(f"  {d.name:<20} {midi} {dyn}: reader 1 fails (shs {oc.get('shs_f0')} Hz, odd/even {oc.get('odd_even_db')} dB,"
                  f" cents {inf.get('cents')}, lip found {inf.get('lip_cents') is not None}); reader 2 "
                  + ("sounds" if ok2 else "FAILS: " + ", ".join(f"{r[1]:.1f} Hz/{r[2]:+.1f} dB" for r in r2)), flush=True)
    print(f"{sum(r[3] for r in rows)} of {len(rows)} renders the ladder left out sound their note by reader 2")
    return rows


def main(argv):
    if argv and argv[0] == "ladder":
        ladder(argv[1].split(",") if len(argv) > 1 else None)
        return 0
    if argv and argv[0] == "model":
        model(argv[1], int(argv[2]), argv[3], [int(k) for k in argv[4].split(",")])
        return 0
    if argv and argv[0] == "real":
        real(int(argv[1]), argv[2], [int(m) for m in argv[3].split(",")] if len(argv) > 3 else ())
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
