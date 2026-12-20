"""The release of the anechoic Iowa alto takes (round 5, item c), against the model's.

Per note: the level (20 ms frames, 5 ms hop) re the steady level, aligned on `t20`, where it
first falls 20 dB under steady and stays under; read at fixed offsets before and after; and
the bright share (2-8 kHz re 0.2-1 kHz, dB) at the same offsets re its steady value.

    python rel_iowa.py takes   -> rel-takes.json     (Iowa ff pitches + the pp/mf/ff runs cut)
    python rel_iowa.py model v24 [v27 ...] -> rel-<v>.json (the six target notes x pp/mf/ff)
    python rel_iowa.py table rel-takes.json rel-v24.json ...
"""
import json
import os
import sys
from pathlib import Path

import numpy as np
from scipy import signal

W = Path(__file__).resolve().parent
sys.path.insert(0, str(W)); sys.path.insert(0, str(W.parents[1]))
from soundlab import audio  # noqa: E402

SR = 48000
ROOT = Path(os.environ.get("SOUNDLAB_REFS") or os.environ.get("CANTUS_REFS") or "F:/projects/cantus-refs") / "winds" / "iowa"
OFF = [-1000, -700, -500, -300, -200, -100, -50, -20, 0, 20, 50, 100, 150]
NAMES = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"]


def midi_of(name):
    for i, n in sorted(enumerate(NAMES), key=lambda q: -len(q[1])):
        if name.startswith(n):
            return 12 * (int(name[len(n):]) + 1) + i
    raise ValueError(name)


def frames(x, sr=SR):
    h = int(0.02 * sr); hop = int(0.005 * sr)
    n = (len(x) - h) // hop
    idx = np.arange(h)[None, :] + hop * np.arange(n)[:, None]
    e = np.mean(x[idx] ** 2, axis=1) + 1e-20
    return np.arange(n) * hop / sr + 0.01, 10 * np.log10(e)


def band_db(x, lo, hi, sr=SR):
    sos = signal.butter(4, [lo, hi], btype="bandpass", fs=sr, output="sos")
    return frames(signal.sosfiltfilt(sos, x), sr)[1]


def one(x, a, b, sr=SR, end=None):
    """The release of the note held over [a, b) (s) in x: dict or None."""
    t, L = frames(x, sr)
    s = (t >= a + 0.25 * (b - a)) & (t < a + 0.75 * (b - a))
    if s.sum() < 20:
        return None
    Ls = float(np.median(L[s]))
    floor = float(np.percentile(L, 3))
    after = np.nonzero((t > a + 0.5 * (b - a)) & (t < (end or b)))[0]
    above = after[L[after] >= Ls - 20]
    if not len(above):
        return None
    i20 = above[-1] + 1
    if i20 >= len(t):
        return None
    t20 = t[i20]
    Lb = band_db(x, 2000, 8000, sr) - band_db(x, 200, 1000, sr)
    Lbs = float(np.median(Lb[s]))
    lev, bri = [], []
    for o in OFF:
        j = int(np.argmin(np.abs(t - (t20 + o / 1000))))
        lev.append(float(L[j] - Ls)); bri.append(float(Lb[j] - Lbs) if L[j] - Ls > -35 else None)
    def to(db):
        k = np.nonzero(L[i20:] < Ls - db)[0]
        return float((t[i20 + k[0]] - t20) * 1000) if len(k) and Ls - db > floor + 6 else None
    # the start of the release: the last frame within 1 dB of steady, re t20
    within = np.nonzero((L >= Ls - 1) & (t < t20))[0]
    t1 = float((t[within[-1]] - t20) * 1000) if len(within) else None
    return {"Ls": Ls, "floor_re": floor - Ls, "lev": lev, "bri": bri, "to30": to(30), "to40": to(40),
            "to50": to(50), "t1": t1, "held": float(t20 - a)}


def segments(x, sr=SR, gap=0.25):
    """The notes of a run: frames within 45 dB of the loudest, gaps under `gap` s bridged."""
    t, L = frames(x, sr)
    on = np.r_[False, L > max(np.max(L) - 45, np.percentile(L, 5) + 18), False].astype(int)
    st = np.nonzero(np.diff(on) == 1)[0]; en = np.nonzero(np.diff(on) == -1)[0]
    segs = []
    for a, b in zip(st, en):
        if segs and t[a] - segs[-1][1] < gap:
            segs[-1] = (segs[-1][0], t[min(b, len(t) - 1)])
        else:
            segs.append((t[a], t[min(b, len(t) - 1)]))
    return [s for s in segs if s[1] - s[0] > 0.6]


def takes():
    out = []
    for f in sorted((ROOT / "alto-pitches").glob("AltoSax.NoVib.ff.*.aif")):
        x, _ = audio.read(f, SR, channels=1)
        x = np.asarray(x, float); x = x.mean(axis=1) if x.ndim == 2 else x
        segs = segments(x)
        if not segs:
            continue
        a, b = max(segs, key=lambda s: s[1] - s[0])
        r = one(x, a, min(b + 0.3, len(x) / SR))
        if r:
            r.update(src="pitches", dyn="ff", midi=midi_of(f.name.split(".")[3]))
            out.append(r)
    for f in sorted((ROOT / "alto-1997").glob("AltoSax.NoVib.*.aiff")):
        dyn, rng = f.name.split(".")[2], f.name.split(".")[3]
        lo = hi = None
        # names like C4B4, Db3B3, C5Ab5: split where the second note name starts
        for k in range(2, len(rng)):
            try:
                lo, hi = midi_of(rng[:k]), midi_of(rng[k:])
                break
            except (ValueError, IndexError):
                continue
        x, _ = audio.read(f, SR, channels=1)
        x = np.asarray(x, float); x = x.mean(axis=1) if x.ndim == 2 else x
        segs = segments(x)
        if hi is None or len(segs) != hi - lo + 1:
            print("skip", f.name, len(segs), "segments for", None if hi is None else hi - lo + 1, file=sys.stderr)
            continue
        for k, (a, b) in enumerate(segs):
            r = one(x, a, min(b + 0.3, len(x) / SR))
            if r:
                r.update(src="runs", dyn=dyn, midi=lo + k)
                out.append(r)
    return out


def model(ver):
    import modal_sax as M
    out = []
    if ver == "relprobe":         # v24 with the Iowa release (before it is a version)
        M.VERSIONS = {k: v for k, v in M.VERSIONS.items() if list(M.VERSIONS).index(k) <= list(M.VERSIONS).index("v24")}
        M.VERSIONS["relprobe"] = dict(release="curve", rel_table="iowa", tail_s="auto")
    for dyn in ("pp", "mf", "ff"):
        for midi in (56, 61, 66, 68, 73, 78):
            held = 1.6
            y, info = M.render(midi, dyn, held, version=ver, inst="alto")
            y = np.asarray(y, float)
            r = one(y, M.PRE, M.PRE + held + 0.5, end=M.PRE + held + 2.0)
            if r:
                r.update(src=ver, dyn=dyn, midi=midi, ok=info["ok"])
                out.append(r)
    return out


def table(files):
    for f in files:
        rows = json.load(open(f))
        print("==", f, len(rows), "notes")
        for dyn in ("pp", "mf", "ff"):
            rs = [r for r in rows if r["dyn"] == dyn]
            if not rs:
                continue
            lev = np.median([r["lev"] for r in rs], axis=0)
            bri = [np.median([r["bri"][i] for r in rs if r["bri"][i] is not None] or [np.nan]) for i in range(len(OFF))]
            def med(k):
                v = [r[k] for r in rs if r[k] is not None]
                return f"{np.median(v):6.0f}" if v else "     -"
            print(f"  {dyn} n={len(rs):2d} level re steady at ms re t20: " + " ".join(f"{o:+d}:{v:+.1f}" for o, v in zip(OFF, lev)))
            print(f"         bright 2-8k re 0.2-1k:               " + " ".join(f"{o:+d}:{v:+.1f}" for o, v in zip(OFF, bri)))
            print(f"         -30/-40/-50 dB after t20 (ms): {med('to30')} {med('to40')} {med('to50')}   last within 1 dB (ms before t20): {med('t1')}"
                  f"   floor re steady {np.median([r['floor_re'] for r in rs]):.0f} dB")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "takes":
        json.dump(takes(), open("rel-takes.json", "w"))
        table(["rel-takes.json"])
    elif cmd == "model":
        for v in sys.argv[2:]:
            json.dump(model(v), open(f"rel-{v}.json", "w"))
            table([f"rel-{v}.json"])
    else:
        table(sys.argv[2:])
