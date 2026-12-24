"""Round 29 (`docs/winds/w2-brass.md` section 29): the attack on v74.

    python -I tb_attack29.py shape [tinysol-trombone,iowa-trombone]   # step A: the precursor's shape per take
    python -I tb_attack29.py rank v74 [46,50,...] [--out DIR]         # step B: pp's bright start, suspects swapped

`shape` (read only): every take, read from the earliest sample the file keeps before its onset
(Iowa's notes are cut from runs: the cut is moved 150 ms back, so it cannot hide a precursor) to
40 ms after it. The 2 ms RMS level each ms, re the held note (0.5-1.0 s after the onset), dB:
  lead     the level 30-5 ms before the onset
  slope    the lead's slope (a line fitted to its dB), and the main rise's (onset to -6 dB re held), dB/ms
  plateau  ms before the main rise that the level stays within 6 dB of the lead's
  floor    the first 5 ms read, when the take keeps 60 ms or more before the onset
  pitched  the lead's autocorrelation at the note's period; cen its centroid re the held note's (ERB)
A plateau: the lead's slope at most 0.3 of the main rise's, and the lead 10 dB or more above the
floor where the floor is read. The onset is tb_swap26's (10 % of the 99th percentile of a 2 ms RMS).
Each set's rows are written as they end (`<out>/shape-<set>.json`).
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

SR = C.SR
PRE = 0.15
DYNS = ("pp", "mf", "ff")
OUT = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r29/attack"))


def raw(e):
    x = C.read_file(C.REFS / e["path"])
    if e.get("seg"):
        a, b = e["seg"]
        a0 = max(a - PRE, 0.0)
        return np.ascontiguousarray(x[int(a0 * SR):int(b * SR)], dtype=float)
    return np.ascontiguousarray(x, dtype=float)


def env2(x):
    return np.sqrt(np.convolve(x ** 2, np.ones(96) / 96, "same"))


def onset(x):
    e = env2(x)
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0])


def db(v):
    return 20 * np.log10(np.maximum(v, 1e-9))


def erb(f):
    return 21.4 * np.log10(1 + 0.00437 * f)


def centroid_erb(x):
    if len(x) < 64:
        return float("nan")
    w = np.hanning(len(x))
    X = np.abs(np.fft.rfft((x - x.mean()) * w, 1 << int(np.ceil(np.log2(len(x) * 2)))))
    fr = np.fft.rfftfreq(2 * (len(X) - 1), 1 / SR)
    return float(erb(np.sum(fr * X ** 2) / max(np.sum(X ** 2), 1e-20)))


def pitched(x, f):
    per = int(round(SR / f))
    if len(x) < 2 * per:
        return float("nan")
    x = x - x.mean()
    a, b = x[:-per], x[per:]
    return float(np.dot(a, b) / max(np.sqrt(np.dot(a, a) * np.dot(b, b)), 1e-12))


def shape_take(e):
    x = raw(e)
    i = onset(x)
    hs = x[i + int(0.5 * SR):i + int(1.0 * SR)]
    if i < int(0.035 * SR) or len(hs) < int(0.3 * SR):
        return None
    held = float(np.sqrt(np.mean(hs ** 2)))
    if held <= 0:
        return None
    ms = SR // 1000
    L = db(env2(x)[::ms]) - db(held)        # one value per ms
    io = i // ms
    f = C.midi_hz(e["note"])
    lead = L[io - 30:io - 5]
    t = np.arange(len(lead), dtype=float)
    s_lead = float(np.polyfit(t, lead, 1)[0])
    r = np.flatnonzero(L[io:io + 200] >= -6.0)
    j6 = io + (int(r[0]) if len(r) else 40)
    s_main = float((L[j6] - L[io]) / max(j6 - io, 1))
    lv = float(np.median(lead))
    k = io - 5
    while k > 0 and abs(L[k] - lv) <= 6.0:
        k -= 1
    floor = float(np.median(L[:5])) if io >= 60 else float("nan")
    seg = x[i - int(0.030 * SR):i - int(0.005 * SR)]
    cen_h = centroid_erb(hs[:int(0.1 * SR)])
    plateau = bool(s_main > 0 and s_lead <= 0.3 * s_main and (floor != floor or lv - floor >= 10.0))
    return {"note": e["note"], "dyn": e["dyn"], "path": e["path"], "lead": lv, "s_lead": s_lead,
            "s_main": s_main, "plateau_ms": io - 5 - k, "floor": floor, "pitched": pitched(seg, f),
            "cen": centroid_erb(seg) - cen_h, "before_ms": io, "plateau": plateau, "held_db": float(db(held))}


def shape(sets, out):
    cat = C.catalogue("trombone")
    allrows = {}
    for s in sets:
        p = out / f"shape-{s}.json"
        if p.exists():
            rows = json.loads(p.read_text())
        else:
            rows = []
            for e in cat:
                if e["inst"] != s:
                    continue
                try:
                    r = shape_take(e)
                except (ValueError, IndexError) as ex:
                    r = None
                    print(f"  {e['path']}: {ex!r}", flush=True)
                if r:
                    rows.append(r)
            p.write_text(json.dumps(C.jl(rows), indent=0))
        for r in rows:              # the lead's own level (dBFS): a recording's floor stays put
            r["lead_abs"] = r["lead"] + r["held_db"]    # across the dynamics, a player's does not
        allrows[s] = rows
        print(f"{s}: {sum(1 for e in cat if e['inst'] == s)} takes in the catalogue", flush=True)
        print_set(s, rows)
    return allrows


def med(rows, key, sel=None):
    v = np.array([r[key] for r in rows if (sel is None or sel(r)) and r[key] is not None], float)
    v = v[np.isfinite(v)]
    return (float(np.median(v)) if len(v) else float("nan")), len(v)


def print_set(s, rows):
    n = len(rows)
    pl = [r for r in rows if r["plateau"]]
    print(f"{s}: {n} takes read, plateau {len(pl)} ({len(pl) / max(n, 1):.0%})", flush=True)
    for name, sel in (("all", None),) + tuple((d, (lambda r, d=d: r["dyn"] == d)) for d in DYNS):
        sub = [r for r in rows if sel is None or sel(r)]
        if not sub:
            continue
        sp = [r for r in sub if r["plateau"]]
        print(f"  {name:3s} takes {len(sub):3d} plateau {len(sp):3d}"
              f"  lead {med(sub, 'lead')[0]:+6.1f} dB (plateaus {med(sp, 'lead')[0]:+6.1f})"
              f"  slope lead/main {med(sub, 's_lead')[0]:+5.2f}/{med(sub, 's_main')[0]:+5.2f} dB/ms"
              f"  plateau {med(sp, 'plateau_ms')[0]:4.0f} ms"
              f"  pitched {med(sp, 'pitched')[0]:+.2f} (others {med([r for r in sub if not r['plateau']], 'pitched')[0]:+.2f})"
              f"  cen {med(sp, 'cen')[0]:+5.1f} ERB  floor {med(sub, 'floor')[0]:+6.1f} dB ({med(sub, 'floor')[1]} read)"
              f"  before {med(sub, 'before_ms')[0]:3.0f} ms"
              f"  | dBFS: held {med(sub, 'held_db')[0]:+6.1f}, lead {med(sub, 'lead_abs')[0]:+6.1f}"
              f" (plateaus {med(sp, 'lead_abs')[0]:+6.1f})", flush=True)


SUSPECTS = (("overshoot", {"overshoot": {"pp": 0.0, "mf": 1.2, "ff": 0.5}}),
            ("t_tongue", {"t_tongue": 0.03}),
            ("press", {"press_follow": 0.0}),
            ("steep", {"steep_off": True}),
            ("gap", {"tongue_gap": 0.0}),
            ("noise", {"noise": 0.0}))
RANK_DUR = 3.4


def course(x, f):
    import tb_swap26 as W
    (x,), _ = W.aligned([np.asarray(x, float)], 3.3)
    return W.attack_course(x, f)


def att(xr, xm, f):
    import tb_swap26 as W
    (a, b), L = W.aligned([np.asarray(xr, float), np.asarray(xm, float)], 3.3)
    t1 = min(2.5, L / SR - 0.35)
    return W.dist(W.features(a, f, t1), W.features(b, f, t1))["att"]


def rank_cell(midi, ver, suspects, dyn="pp"):
    """One cell: the take's, the version's and each suspect's start (each spliced into the version's
    render), the centroid and loudness re held per 10 ms and the attack distance to the take."""
    import lip_trombone as LT
    import tb_swap26 as W
    e = W.take(midi, dyn, ("tinysol-trombone",))
    if e is None:
        return {"error": "no TinySOL take"}
    f = C.midi_hz(midi)
    xr = C.read(e).astype(float)
    seed = LT.S._seed(midi, dyn)
    y0, i0 = LT.tb_render(midi, dyn, RANK_DUR, version=ver)
    row = {"take": e["path"], "course": {"take": course(xr, f), ver: course(y0, f)},
           "att": {ver: att(xr, y0, f)}, "ok": {ver: bool(i0.get("ok"))}, "lag": {}, "bitid": {}}
    n1 = int((LT.S.PRE + 0.15) * SR)
    for name, ov in suspects:
        sp = {"base": ver, "over": {dyn: ov}, "t0": 0.12, "t1": 0.15}
        y, info = LT._spliced_render(midi, dyn, RANK_DUR, True, seed, sp, base_render=(y0, i0))
        row["course"][name] = course(y, f)
        row["att"][name] = att(xr, y, f)
        row["ok"][name] = bool(info.get("variant_ok"))
        row["lag"][name] = info.get("splice_lag")
        row["bitid"][name] = bool(np.array_equal(np.asarray(y)[n1:], np.asarray(y0)[n1:]))
    return row


def show_rank(midi, row, ver):
    print(f"{midi}-pp ({row['take']}): centroid re held (ERB) at 10/20/30/40/60 ms | loudness re held (dB) at 20/40 ms"
          f" | att (JND) | variant sounds | held after 150 ms bit-identical", flush=True)
    tk = row["course"]["take"]
    for k, c in row["course"].items():
        ex = np.mean([c[i][2] - tk[i][2] for i in (2, 3, 4)])
        print(f"  {k:9s} " + " ".join(f"{c[i][2]:+5.2f}" for i in (1, 2, 3, 4, 6))
              + f" | {c[2][1]:+5.1f} {c[4][1]:+5.1f} | excess 20-40 ms {ex:+5.2f} ERB"
              + (f" | att {row['att'][k]:5.2f} | {row['ok'][k]} | {row['bitid'][k]} lag {row['lag'][k]}" if k in row["att"] and k != "take" and k != ver
                 else (f" | att {row['att'][k]:5.2f}" if k in row["att"] else "")), flush=True)


def rank(ver, notes, out):
    for m in notes:
        p = out / f"rank-{m}-pp.json"
        if p.exists():
            row = json.loads(p.read_text())
        else:
            row = rank_cell(m, ver, SUSPECTS)
            p.write_text(json.dumps(C.jl(row)))
        if "error" in row:
            print(f"{m}-pp: {row['error']}", flush=True)
        else:
            show_rank(m, row, ver)


def main(argv):
    out = OUT
    if "--out" in argv:
        i = argv.index("--out")
        out = Path(argv[i + 1])
        argv = argv[:i] + argv[i + 2:]
    out.mkdir(parents=True, exist_ok=True)
    if argv and argv[0] == "shape":
        sets = (argv[1] if len(argv) > 1 else "tinysol-trombone,iowa-trombone").split(",")
        shape(sets, out)
        return 0
    if argv and argv[0] == "rank":
        notes = [int(u) for u in argv[2].split(",")] if len(argv) > 2 else list(C.INSTRUMENTS["trombone"]["targets"])
        rank(argv[1], notes, out)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
