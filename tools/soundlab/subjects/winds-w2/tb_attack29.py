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


def floor_of(x):
    """(segment, rms re held): the clip's own floor, from its start to 10 ms before its onset
    (none when fewer than 5 ms are kept)."""
    i = onset(x)
    seg = np.asarray(x[:max(i - int(0.010 * SR), 0)], float)
    held = float(np.sqrt(np.mean(np.asarray(x[i + int(0.5 * SR):i + int(1.0 * SR)], float) ** 2)))
    if len(seg) < int(0.005 * SR) or held <= 0:
        return None, 0.0
    return seg, float(np.sqrt(np.mean(seg ** 2))) / held


def add_floor(y, fl, seed=29):
    """y with a noise of the floor's spectrum and level re held (`fl` = floor_of(another clip))
    added over its whole length."""
    seg, rel = fl
    y = np.asarray(y, float)
    if seg is None or rel <= 0:
        return y
    n = len(y)
    S0 = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    f0 = np.fft.rfftfreq(len(seg), 1 / SR)
    F = np.fft.rfftfreq(n, 1 / SR)
    g = np.sqrt(np.interp(F, f0, S0))
    Z = np.fft.rfft(np.random.default_rng(seed).standard_normal(n)) * g
    z = np.fft.irfft(Z, n)
    i = onset(y)
    held = float(np.sqrt(np.mean(y[i + int(0.5 * SR):i + int(1.0 * SR)] ** 2)))
    return y + z * (rel * held / max(float(np.sqrt(np.mean(z ** 2))), 1e-20))


def gate(y):
    """Silence before 5 ms ahead of the onset (a 2 ms rise): the pre-onset span gated."""
    y = np.array(y, float)
    i = max(onset(y) - int(0.005 * SR), 0)
    r = int(0.002 * SR)
    a = max(i - r, 0)
    y[:a] = 0.0
    y[a:i] *= np.linspace(0.0, 1.0, i - a, endpoint=False)
    return y


def floor_cell(midi, dyn, ver):
    """One cell, on the short window as round 26's yardstick: the take against the model and against
    the other real trombone, read three ways: as round 26 (raw), with each side given the other's
    floor (floor), with the pre-onset span gated in all three (gated)."""
    import lip_trombone as LT
    import tb_swap26 as W
    e = W.take(midi, dyn, ("tinysol-trombone",))
    ei = W.take(midi, dyn, ("iowa-trombone",))
    if e is None or ei is None:
        return {"error": "no pair of takes"}
    f = C.midi_hz(midi)
    xr, xo = C.read(e).astype(float), C.read(ei).astype(float)
    ym, _ = LT.tb_render(midi, dyn, W.DUR, version=ver)
    ym = np.asarray(ym, float)
    fr, fo, fm = floor_of(xr), floor_of(xo), floor_of(ym)
    ways = {"raw": (xr, xo, xr, ym),
            "floor": (add_floor(xr, fo), add_floor(xo, fr), add_floor(xr, fm), add_floor(ym, fr)),
            "gated": (gate(xr), gate(xo), gate(xr), gate(ym))}
    row = {"take": e["path"], "other": ei["path"], "floor_db": {k: (20 * np.log10(v[1]) if v[1] > 0 else None)
                                                             for k, v in (("take", fr), ("other", fo), ("model", fm))}}
    (a, b), Ln = W.aligned([xr, xo], 3.3)
    tn = min(2.5, Ln / SR - 0.35)
    for k, (r1, o1, r2, m2) in ways.items():
        (a, b), _ = W.aligned([r1, o1], Ln / SR)
        (a2, m2_), _ = W.aligned([r2, m2], Ln / SR)
        row[k] = {"real_vs_real": W.dist(W.features(a, f, tn), W.features(b, f, tn)),
                  "real_vs_model": W.dist(W.features(a2, f, tn), W.features(m2_, f, tn))}
    return row


def floor_table(out):
    rows = {p.stem[6:]: json.loads(p.read_text()) for p in sorted(out.glob("floor-*.json"))}
    rows = {k: v for k, v in rows.items() if "error" not in v}
    print(f"{len(rows)} cells; per part: model / other trombone, median of the per-cell ratios (cells where the model is farther)")
    for way in ("raw", "floor", "gated"):
        s = []
        for part in ("att", "exc", "mf0", "fluct", "mod", "total"):
            m = np.array([v[way]["real_vs_model"][part] for v in rows.values()])
            o = np.array([v[way]["real_vs_real"][part] for v in rows.values()])
            r = m / np.maximum(o, 1e-9)
            s.append(f"{part} {np.median(m):.1f}/{np.median(o):.1f} = {np.median(r):.2f} ({int((r > 1).sum())})")
        print(f"  {way:5s} " + "  ".join(s))
    for k, v in rows.items():
        print(f"  {k:6s} floor dB re held take {v['floor_db']['take']} other {v['floor_db']['other']} model {v['floor_db']['model']}"
              + "  att model/other: " + "  ".join(f"{w} {v[w]['real_vs_model']['att']:.1f}/{v[w]['real_vs_real']['att']:.1f}"
                                                   for w in ("raw", "floor", "gated")))


def floor_run(ver, cells, out):
    for midi, dyn in cells:
        p = out / f"floor-{midi}-{dyn}.json"
        if p.exists():
            continue
        row = floor_cell(midi, dyn, ver)
        p.write_text(json.dumps(C.jl(row)))
        print(f"{midi}-{dyn} done", flush=True)
    floor_table(out)


def fit_start(ver, midi, param, values, out, dyn="pp"):
    """Step B2: one start-only parameter at one cell, three values, each spliced into the version's
    render: the centroid re held at 20-40 ms against the take's (the target), and the attack distance
    read with the take's floor given to the model (29.0 amended). Each value saved as it ends."""
    import lip_trombone as LT
    import tb_swap26 as W
    p = out / f"fit-{param}-{midi}-{dyn}.json"
    res = json.loads(p.read_text()) if p.exists() else {}
    e = W.take(midi, dyn, ("tinysol-trombone",))
    f = C.midi_hz(midi)
    xr = C.read(e).astype(float)
    fr = floor_of(xr)
    tk = course(xr, f)
    seed = LT.S._seed(midi, dyn)
    base = None
    for v in [ver] + list(values):
        key = str(v)
        if key not in res:
            if base is None:
                base = LT.tb_render(midi, dyn, W.DUR, version=ver)
            if v == ver:
                y, ok = base[0], bool(base[1].get("ok"))
            else:
                y, info = LT._spliced_render(midi, dyn, W.DUR, True, seed,
                                             {"base": ver, "over": {dyn: {param: float(v)}}}, base_render=base)
                ok = bool(info.get("variant_ok", True))
            c = course(y, f)
            res[key] = {"excess": float(np.mean([c[i][2] - tk[i][2] for i in (2, 3, 4)])),
                        "cen": [c[i][2] for i in (1, 2, 3, 4, 6)], "loud": [c[i][1] for i in (2, 4)],
                        "att_floor": att(xr, add_floor(y, fr), f), "ok": ok}
            p.write_text(json.dumps(C.jl(res)))
        r = res[key]
        print(f"{midi}-{dyn} {param} {key:>5s}: excess 20-40 ms {r['excess']:+5.2f} ERB | centroid "
              + " ".join(f"{u:+5.2f}" for u in r["cen"]) + f" | loudness {r['loud'][0]:+5.1f} {r['loud'][1]:+5.1f}"
              f" | att (floor) {r['att_floor']:5.2f} | sounds {r['ok']}", flush=True)
    vals = [str(v) for v in values]
    best = min(vals, key=lambda k: abs(res[k]["excess"]))
    print(f"  -> {param} {best} (the best of three on the excess)", flush=True)


def same(tag_a, tag_b):
    """Two versions' stored renders (W2_OUT/renders/trombone-<tag>/): byte-identical files, and for
    those that differ, the part after 150 ms of the tongue compared once each file's 0.5 x peak
    scaling is undone (the largest difference re the peak, and where the first one lies)."""
    from soundlab import audio
    import lip_trombone as LT
    S = LT.S
    da, db_ = C.OUT / "renders" / f"trombone-{tag_a}", C.OUT / "renders" / f"trombone-{tag_b}"
    for pa in sorted(da.glob("trombone-*.wav")):
        pb = db_ / pa.name
        if not pb.exists():
            print(f"  {pa.name}: missing in {tag_b}")
            continue
        if pa.read_bytes() == pb.read_bytes():
            print(f"  {pa.name}: IDENTICAL")
            continue
        a, _ = audio.read(str(pa), SR, channels=1)
        b, _ = audio.read(str(pb), SR, channels=1)
        a, b = a[:, 0] / np.max(np.abs(a)), b[:, 0] / np.max(np.abs(b))
        if len(a) != len(b):    # round 31: a held-note change retunes the slide (another length)
            print(f"  {pa.name}: differs in length ({len(a)} / {len(b)} samples): the held note changed")
            continue
        sp_ = LT.TB_VERSIONS.get(tag_a, {}).get("start_splice") or {}
        n1 = int((S.PRE + max(0.15, float(sp_.get("t1", 0.15)))) * SR)   # from the splice's end
        k = float(np.dot(a[n1:], b[n1:]) / np.dot(b[n1:], b[n1:]))     # the peak scalings' ratio
        d = np.abs(a[n1:] - k * b[n1:])
        first = np.flatnonzero(np.abs(a - k * b) > 1e-3)
        print(f"  {pa.name}: differs; after {1000 * (n1 / SR - S.PRE):.0f} ms max |a - k b| {float(d.max()):.2e} re peak (k {k:.4f});"
              f" first difference > 1e-3 at {1000 * (first[0] / SR - S.PRE) if len(first) else float('nan'):.1f} ms re the tongue")


def gatesens(ver, cells, out, offs=(5, 15, 25)):
    """The attack distance and the total with the pre-onset span gated at several offsets before the
    onset (ms), the model and the other trombone against the take on the short window; the version's
    render kept as .npy (`<out>/renders-<ver>/`)."""
    import lip_trombone as LT
    import tb_swap26 as W
    rd = out / f"renders-{ver}"
    rd.mkdir(parents=True, exist_ok=True)
    for midi, dyn in cells:
        p = out / f"gatesens-{midi}-{dyn}.json"
        if p.exists():
            continue
        e = W.take(midi, dyn, ("tinysol-trombone",))
        ei = W.take(midi, dyn, ("iowa-trombone",))
        f = C.midi_hz(midi)
        xr, xo = C.read(e).astype(float), C.read(ei).astype(float)
        rp = rd / f"{midi}-{dyn}.npy"
        if rp.exists():
            ym = np.load(rp)
        else:
            ym = np.asarray(LT.tb_render(midi, dyn, W.DUR, version=ver)[0], float)
            np.save(rp, ym)
        _, Ln = W.aligned([xr, xo], 3.3)
        tn = min(2.5, Ln / SR - 0.35)
        row = {}
        for ms in offs:
            def g(y, ms=ms):
                y = np.array(y, float)
                i = max(onset(y) - int(ms / 1000 * SR), 0)
                r = int(0.002 * SR)
                a = max(i - r, 0)
                y[:a] = 0.0
                y[a:i] *= np.linspace(0.0, 1.0, i - a, endpoint=False)
                return y
            (a, b), _ = W.aligned([g(xr), g(xo)], Ln / SR)
            (a2, m2), _ = W.aligned([g(xr), g(ym)], Ln / SR)
            row[str(ms)] = {"real_vs_real": W.dist(W.features(a, f, tn), W.features(b, f, tn)),
                            "real_vs_model": W.dist(W.features(a2, f, tn), W.features(m2, f, tn))}
        p.write_text(json.dumps(C.jl(row)))
        print(f"{midi}-{dyn}: " + "  ".join(f"{ms} ms att {row[str(ms)]['real_vs_model']['att']:.1f}/{row[str(ms)]['real_vs_real']['att']:.1f}"
                                            for ms in offs), flush=True)
    rows = {p.stem[9:]: json.loads(p.read_text()) for p in sorted(out.glob("gatesens-*.json"))}
    for ms in offs:
        s = []
        for part in ("att", "total"):
            m = np.array([v[str(ms)]["real_vs_model"][part] for v in rows.values()])
            o = np.array([v[str(ms)]["real_vs_real"][part] for v in rows.values()])
            r = m / np.maximum(o, 1e-9)
            s.append(f"{part} {np.median(m):.1f}/{np.median(o):.1f} = {np.median(r):.2f} ({int((r > 1).sum())}/{len(r)})")
        print(f"  gated {ms:2d} ms before the onset: " + "  ".join(s), flush=True)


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
    if argv and argv[0] == "floor":     # python -I tb_attack29.py floor v74 [41-pp,...]
        cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2
                 else [(m, d) for m in C.INSTRUMENTS["trombone"]["targets"] for d in DYNS])
        floor_run(argv[1], cells, out)
        return 0
    if argv and argv[0] == "fit":       # python -I tb_attack29.py fit v74 46 tongue_gap 0,0.5,1.0
        fit_start(argv[1], int(argv[2]), argv[3], [float(u) for u in argv[4].split(",")], out)
        return 0
    if argv and argv[0] == "same":      # python -I tb_attack29.py same v85 v74
        same(argv[1], argv[2])
        return 0
    if argv and argv[0] == "gatesens":  # python -I tb_attack29.py gatesens v74 [41-pp,...]
        cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2
                 else [(m, d) for m in C.INSTRUMENTS["trombone"]["targets"] for d in DYNS])
        gatesens(argv[1], cells, out)
        return 0
    if argv and argv[0] == "floortable":
        floor_table(out)
        return 0
    if argv and argv[0] == "rank":
        notes = [int(u) for u in argv[2].split(",")] if len(argv) > 2 else list(C.INSTRUMENTS["trombone"]["targets"])
        rank(argv[1], notes, out)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
