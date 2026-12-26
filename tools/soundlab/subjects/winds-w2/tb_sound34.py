"""Round 34 step 1: notes that do not sound (w2-brass.md 34.1).

  python -I tb_sound34.py diag 41 mf v74r12 [k]      # one full render (on survey seed k): the tuning's tries, the pitch and level over time
  python -I tb_sound34.py survey v74 41-mf,41-ff 1-40 [dur]   # short renders of the start on many seeds

The survey's test: the note sounds the asked pitch by 400 ms, i.e. `octave.sounds_at` on 0.30-0.45 s
after the tongue (the fundamental heard, within 50 cents; reader 2 since 34.1); on a render of 1.5 s or
more also throughout the held note (34.4). A render `dur` long (default 0.6 s), the
whole player as `tb_render` runs it (the lip's tuning tries, the slide). Seeds: the cell's own seed +
offset 1000 k + 17, k = 1..40 (none of them a judging seed), or a version's `seed_offset` as is.
"""
from __future__ import annotations

import json
import os
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import lip_trombone as LT  # noqa: E402

OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))


# Round 34 (34.9): the survey's seeding. Seeding 1 (rounds 34.1-34.5) gave seed 1000 midi + dyn + 1000 k
# + 17, so note m on seed k+1 and note m+1 on seed k had the same noises (G2 mf k2 and A-flat 2 mf
# k1 the same wander to the cent). Seeding 2, from now on, strides k by 1 000 003, more than the
# whole note range's 1000 midi: every (note, dynamic, k) its own seed, none a ladder seed. Old
# surveys keep their records and resume with TB_SURVEY_SEEDING=1; seeding 2's records are keyed
# "<midi>-<dyn>-<k>-<dur>-s2" and kept as trombone-<midi>-<dyn>-s2k<k>.wav.
SEEDING = os.environ.get("TB_SURVEY_SEEDING", "2")


def offset(k):
    return 1000 * int(k) + 17 if SEEDING == "1" else 1000003 * int(k) + 17


def skey(midi, dyn, k, dur):
    return f"{midi}-{dyn}-{k}-{dur}" + ("" if SEEDING == "1" else "-s2")


def heard(y, f, t0, t1):
    """(sounds the note, the pitch heard Hz) on [t0, t1) s of the array."""
    from soundlab import octave
    y = np.asarray(y, float)
    if np.sqrt(np.mean(y[int(t0 * LT.SR):int(t1 * LT.SR)] ** 2)) < 1e-6:
        return False, 0.0
    ok, fh, oe = octave.sounds_at(y, LT.SR, f, t0=t0, t1=t1)
    # reader 2 (34.1): F2 ff's fundamental is weak (12-16 dB under the strongest partial on the
    # real takes too), so the SHS pitch reads the octave above on 4 of the 6 real takes at E2-F#2 ff;
    # the octave above is the note when the note's odd partials are there (odd/even > -15 dB)
    if not ok and np.isfinite(fh) and abs(1200 * np.log2(fh / (2 * f))) < 50.0 and oe > -15.0:
        ok, fh = True, fh / 2
    return bool(ok), float(fh)


def diag(midi, dyn, ver, seed=None):
    import baselines
    f = 440.0 * 2 ** ((midi - 69) / 12)
    tries = []
    orig = LT.tb_synth

    def watch(m, d, dur, p, scale=1.0, seed=1):
        y, info = orig(m, d, dur, p, scale, seed)
        if dur < 1.0:
            fm = baselines.pitch_of(y, f)
            tries.append((round(p["lips"][0][0], 4), round(scale, 4), fm and round(1200 * np.log2(fm / f), 1),
                          heard(y, f, LT.S.PRE + 0.2, dur)))
        return y, info
    LT.tb_synth = watch
    y, info = LT.tb_render(midi, dyn, 2.5, version=ver, seed=seed)
    LT.tb_synth = orig
    print(f"{ver} {midi} {dyn}: lip_cents {info.get('lip_cents')}, lip_scale {info.get('lip_scale')}, slide_cents {info.get('slide_cents')}, vari_cents {info.get('vari_cents')}")
    for t in tries:
        print(f"  try: lip ratio {t[0]}, bore scale {t[1]}, pitch {t[2]} c, sounds {t[3]}")
    y = np.asarray(y, float)
    for t0 in np.arange(0.05, 2.6, 0.1):
        a, b = LT.S.PRE + t0, LT.S.PRE + t0 + 0.1
        ok, fh = heard(y, f, a, b)
        lev = 20 * np.log10(np.sqrt(np.mean(y[int(a * LT.SR):int(b * LT.SR)] ** 2)) + 1e-12)
        print(f"  {t0:4.2f}-{t0 + 0.1:4.2f} s  level {lev:6.1f} dB  heard {fh:7.1f} Hz ({1200 * np.log2(max(fh, 1e-3) / f):+7.0f} c)  sounds {ok}")


def survey(ver, cells, ks, dur=0.6):
    p_ = OUT / f"sound34-{ver}.json"
    res = json.loads(p_.read_text()) if p_.exists() else {}
    t_start = time.time()
    for midi, dyn in cells:
        f = 440.0 * 2 ** ((midi - 69) / 12)
        for k in ks:
            key = skey(midi, dyn, k, dur)
            # a pass of reader 1 is a pass of reader 2 (which only adds the octave above with its odd
            # partials); a failure of reader 1 is rendered and read again
            if key in res and (res[key]["ok"] or res[key].get("reader") == 2) and (dur < 1.5 or "lock" in res[key]):
                continue
            seed = LT.S._seed(midi, dyn) + offset(k)
            y, info = LT.tb_render(midi, dyn, dur, version=ver, seed=seed)
            ok, fh = heard(y, f, LT.S.PRE + 0.30, LT.S.PRE + 0.45)
            held = None
            if dur >= 1.5:      # 34.4: a held render must also hold the note throughout (reader 2)
                import w2common as C
                hr = C.sounds_throughout2(np.asarray(y, float), LT.SR, f, LT.S.PRE + dur)
                held = bool(hr[0])
                if not held:
                    ok, fh = False, float(hr[1])
            lk = None
            if dur >= 1.5:      # 34.5: the lock gate on every held render, and the render kept for it
                import tb_lock34
                lk = tb_lock34.lock_of(np.asarray(y, float), LT.SR, midi)
                wd = OUT / "sound34-renders" / ver
                wd.mkdir(parents=True, exist_ok=True)
                from soundlab import audio
                ya = np.asarray(y, float)
                audio.write(wd / (f"trombone-{midi}-{dyn}-{k}.wav" if SEEDING == "1" else f"trombone-{midi}-{dyn}-s2k{k}.wav"), (0.5 * ya / (np.max(np.abs(ya)) or 1.0))[:, None], LT.SR)
            import tb_reader34
            pk = tb_reader34.partials(y, LT.SR, f, LT.S.PRE + 0.30, LT.S.PRE + 0.45)
            res[key] = {"ok": ok, "hz": fh, "lip_cents": info.get("lip_cents"), "found": info.get("lip_cents") is not None,
                        "slide": info.get("slide_events"), "vari": info.get("vari_cents"), "reader": 2, "held": held, "lock": lk,
                        "scale": info.get("scale"), "slide_cents": info.get("slide_cents"), "lip_scale": info.get("lip_scale"),
                        "cents": info.get("cents"),
                        "partials_db": [round(float(v), 1) for v in pk]}
            p_.write_text(json.dumps(res, indent=0))
        bad = [k for k in ks if not res[skey(midi, dyn, k, dur)]["ok"]]
        print(f"  {ver} {midi}-{dyn}: {len(ks) - len(bad)}/{len(ks)} sound by 400 ms"
              + (f"; silent or wrong on seeds {bad} (heard " + ", ".join(f"{res[skey(midi, dyn, k, dur)]['hz']:.0f}" for k in bad) + " Hz)" if bad else "")
              + (f"; the lip found no slot on {sum(not res[skey(midi, dyn, k, dur)].get('found', True) for k in ks)}" if any(not res[skey(midi, dyn, k, dur)].get("found", True) for k in ks) else "")
              + (f"; the slide met another regime on {sum(bool(res[skey(midi, dyn, k, dur)].get('slide')) for k in ks)}" if any(res[skey(midi, dyn, k, dur)].get("slide") for k in ks) else "")
              + f"  [{time.time() - t_start:.0f} s]", flush=True)
    return res


def parse_ks(s):
    if "-" in s:
        a, b = s.split("-")
        return list(range(int(a), int(b) + 1))
    return [int(x) for x in s.split(",")]


def main(argv):
    if argv and argv[0] == "diag":
        diag(int(argv[1]), argv[2], argv[3], (LT.S._seed(int(argv[1]), argv[2]) + offset(int(argv[4]))) if len(argv) > 4 else None)
        return 0
    if argv and argv[0] == "survey":
        cells = [(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")]
        survey(argv[1], cells, parse_ks(argv[3]), float(argv[4]) if len(argv) > 4 else 0.6)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
