"""Round 34 (w2-brass.md 34.5): the lock gate on the trombone.

  python -I tb_lock34.py takes                  # every straight take: the bar (1.5 x the largest offset, >= 1 c)
  python -I tb_lock34.py renders v74,v93        # every saved render of those versions, against the bar
  python -I tb_lock34.py cover v74,v93          # the semitone/dynamic cells 41-70 never rendered and saved

The reading is W2's `lock_r34.lock` (winds/w2, round 34 42.0v), loaded read-only from its file
(`TB_LOCK_SRC`): partials 1-3 demodulated at k f0, the free first mode's offset from the harmonic series in
cents (0: locked). The clip's own pitch as `lock_r34.held_f0` (the autocorrelation peak of 0.3 s of the held
part, with `coverage_r34.f0_wide`'s octave rule, copied below so the reeds' modules are not imported).
Renders read: the ladder's (`renders/trombone-<ver>[rN]/`) and the survey's held renders
(`TB_ATTACK_OUT/sound34-renders/<ver>/`, 34.4).
"""
from __future__ import annotations

import importlib.util
import json
import os
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

SRC = Path(os.environ.get("TB_LOCK_SRC", "C:/projects/daw-winds/w2/tools/soundlab/subjects/winds-w2/lock_r34.py"))
ATTACK = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
CELLS = (41, 46, 50, 55, 60, 65, 70)
_L = None


def _lock_mod():
    global _L
    if _L is None:
        path0 = list(sys.path)
        spec = importlib.util.spec_from_file_location("lock_r34_w2", SRC)
        _L = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(_L)
        sys.path[:] = path0         # the module puts its own folder first: taken out again
    return _L


def f0_wide(seg, f0, sr, tol=0.03):
    """`coverage_r34.f0_wide` (winds/w2), copied: the shortest lag whose correlation is within `tol` of
    the best, refined by a parabola. (f, correlation) or None."""
    seg = np.asarray(seg, float) - np.mean(seg)
    lo, hi = max(2, int(sr / (3.5 * f0))), int(sr / (0.3 * f0)) + 1
    n = len(seg)
    if n < hi + 10 or np.dot(seg, seg) <= 0:
        return None
    ks = np.arange(lo, hi)
    r = np.array([np.dot(seg[:n - k], seg[k:]) / np.sqrt(np.dot(seg[:n - k], seg[:n - k]) * np.dot(seg[k:], seg[k:]) + 1e-30)
                  for k in ks])
    j = int(np.flatnonzero(r >= r.max() - tol)[0])
    while j + 1 < len(r) and r[j + 1] > r[j]:
        j += 1
    d = 0.0
    if 0 < j < len(r) - 1:
        a, b, c = r[j - 1], r[j], r[j + 1]
        d = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0.0
    return sr / (ks[j] + d), float(r[j])


def held_f0(y, sr, f0n):
    """`lock_r34.held_f0`: the clip's own pitch near the written one."""
    y = np.asarray(y, float)
    a = int(0.6 * sr)
    seg = y[a:a + int(0.3 * sr)] if len(y) > a + int(0.3 * sr) else y[len(y) // 3:len(y) // 3 + int(0.2 * sr)]
    r = f0_wide(seg, f0n, sr)
    return r[0] if r and abs(1200 * np.log2(r[0] / f0n)) < 150 else f0n


def lock_of(y, sr, midi):
    """{"off": cents, "R", "k", "f0"} of a clip (None values when too short)."""
    f0 = held_f0(y, sr, C.midi_hz(midi))
    off, R, k = _lock_mod().lock(y, sr, f0)
    return {"off": None if off is None else round(float(off), 3), "R": None if R is None else round(float(R), 3),
            "k": k, "f0": round(float(f0), 3)}


def steady(y, sr=None, drop_db=20.0):
    """A held note without a gap: between the first and last 50 ms frames within 30 dB of the loudest,
    no run of 0.25 s (5 frames) more than `drop_db` (20 dB) under the median of those frames: a silence."""
    sr = sr or C.SR
    n = int(0.05 * sr)
    fr = np.array([np.sqrt(np.mean(y[i:i + n] ** 2)) + 1e-12 for i in range(0, len(y) - n, n)])
    if not len(fr):
        return False
    db = 20 * np.log10(fr / fr.max())
    on = np.flatnonzero(db > -30)
    mid = db[on[0]:on[-1] + 1]
    low = mid < np.median(mid) - drop_db
    run = best = 0
    for b in low:
        run = run + 1 if b else 0
        best = max(best, run)
    return best < 5


def takes(log=print):
    p = C.OUT / "lock-takes-trombone.json"
    res = json.loads(p.read_text()) if p.exists() else []
    if not res:
        dyns = {"soft": ("pp", "p"), "mid": ("mf",), "loud": ("f", "ff")}
        for e in C.catalogue("trombone"):
            if e["art"] == "vib":       # straight takes only (TinySOL's "nonvib", Iowa's plain)
                continue
            cls = next((c for c, ds in dyns.items() if e["dyn"] in ds), None)
            y = C.read(e)
            r = lock_of(y, C.SR, e["note"])
            res.append({"player": "tinysol" if e["inst"].startswith("tinysol") else "iowa", "note": e["note"],
                        "dyn": e["dyn"], "cls": cls, "path": e["path"], **r})
        p.write_text(json.dumps(res, indent=0))
    if res and any("steady" not in r for r in res):
        # 34.5: steady notes only. A catalogue segment that holds a silence (two notes cut as one,
        # Iowa's pp C4B4 run at 28.1-34.7 s labelled C5) is no steady note: its lock reads 169 c, R 0.07
        for r in res:
            r["steady"] = steady(C.read(next(e for e in C.catalogue("trombone") if e["path"] == r["path"]
                                             and e["note"] == r["note"] and e["dyn"] == r["dyn"])))
        p.write_text(json.dumps(res, indent=0))
    for r in res:
        if not r.get("steady", True):
            log(f"  not a steady note, left out: {r['player']} {C.note_name(r['note'])} ({r['note']}) {r['dyn']} "
                f"{Path(r['path']).name}: {r['off']} c, R {r['R']}")
    ok = [r for r in res if r["off"] is not None and r.get("steady", True)]
    tmax = max(r["off"] for r in ok)
    bar = max(1.0, 1.5 * tmax)
    log(f"takes read: {len(ok)} of {len(res)} (the rest too short for the steady part); largest offset {tmax:.2f} c "
        f"-> the bar {bar:.2f} c")
    for r in sorted(ok, key=lambda r: -r["off"])[:8]:
        log(f"  largest: {r['player']} {C.note_name(r['note'])} ({r['note']}) {r['dyn']}: {r['off']:.2f} c, R {r['R']:.2f}, k {r['k']}")
    log("  the low notes E2-B-flat 2 (40-46), every take:")
    for r in sorted([r for r in ok if 40 <= r["note"] <= 46], key=lambda r: (r["note"], r["dyn"], r["player"])):
        log(f"    {r['player']:8s} {C.note_name(r['note'])} {r['dyn']:3s}: {r['off']:.2f} c, R {r['R']:.2f}, k {r['k']}, f0 {r['f0']:.1f}")
    return bar, res


def saved(vers):
    """[(version, seed tag, midi, dyn, path)] of every saved render of those versions."""
    out = []
    for v in vers:
        for d in sorted((C.OUT / "renders").glob(f"trombone-{v}*")):
            tag = d.name.split("-", 1)[1]
            if not re.fullmatch(rf"{v}(r\d+)?", tag):
                continue
            for w in sorted(d.glob("trombone-*-*.wav")):
                m, dy = w.stem.split("-")[1:3]
                out.append((v, tag, int(m), dy, w))
        d = ATTACK / "sound34-renders" / v
        for w in sorted(d.glob("trombone-*-*-*.wav")) if d.exists() else []:
            m, dy, k = w.stem.split("-")[1:4]
            out.append((v, f"survey k{k}", int(m), dy, w))
    return out


def renders(vers, bar=None, log=print):
    from soundlab import audio
    bar = bar or takes(lambda *a: None)[0]
    bad, n, offs = [], 0, []
    for v, tag, midi, dyn, w in saved(vers):
        y = audio.read(w, C.SR, channels=1)[0][:, 0]
        r = lock_of(y, C.SR, midi)
        if r["off"] is None:
            continue
        n += 1
        offs.append((r["off"], v, tag, midi, dyn))
        if r["off"] > bar:
            bad.append((v, tag, midi, dyn, r))
            log(f"  UNLOCKED {v} {tag} {C.note_name(midi)} ({midi}) {dyn}: {r['off']:.2f} c (R {r['R']:.2f}, k {r['k']})")
    log(f"{n} renders of {','.join(vers)} read against the bar {bar:.2f} c: {len(bad)} unlocked; the largest: "
        + "; ".join(f"{v} {tag} {midi}-{dyn} {o:.2f}" for o, v, tag, midi, dyn in sorted(offs, reverse=True)[:6]))
    return bad


def cover(vers, log=print):
    have = {(v, m, d) for v, _, m, d, _ in saved(vers)}
    for v in vers:
        miss = [(m, d) for m in range(41, 71) for d in ("pp", "mf", "ff") if (v, m, d) not in have]
        notes = sorted({m for m, _ in miss})
        log(f"{v}: {len(miss)} of 90 semitone/dynamic cells (41-70) never rendered and saved; notes "
            + ", ".join(f"{C.note_name(m)}" + ("" if all((m, d) in miss for d in ("pp", "mf", "ff")) else
                                                "(" + "/".join(d for d in ("pp", "mf", "ff") if (m, d) in miss) + ")")
                        for m in notes))


def main(argv):
    if argv and argv[0] == "takes":
        takes()
        return 0
    if argv and argv[0] == "renders":
        renders(argv[1].split(","))
        return 0
    if argv and argv[0] == "cover":
        cover(argv[1].split(","))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
