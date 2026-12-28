"""tb_swap26.py: what separates the trombone's real takes from the model, by analysis by synthesis
(the winds' hybrid-swap method of `winds-archive/rust-work/r25/tools/swap25.py`, ported here so the
trombone's tool lives in its repository; the method and the distances are unchanged).

    python -I tb_swap26.py rank v74 [cells] [--out DIR]     # cells "41-mf,46-ff" (default: all 21)
    python -I tb_swap26.py table [--out DIR]                 # the ranking from the cells done so far
    python -I tb_swap26.py attack v74 46-pp,60-ff            # the attack's course: take, other, model
    python -I tb_swap26.py var v74 46-pp,60-ff "settle=(0.3,60.0) | settle=(0.5,80.0)"   # variants

Per cell (target note x pp/mf/ff), the TinySOL take (Iowa stays held out: it is read only as the
yardstick below, never swapped) against the model's render (3.4 s, the cell's own seed). Both are
split the same way:
- the harmonic part: per partial k, the clip's spectrum within +-BW Hz of k f (a smooth mask) moved
  to base band, b_k(t); its held level A_k, its amplitude motion u_k = |b_k| / A_k, its phase motion
  d_k, its mean phase p_k (the relative phases p_k - k p_1 are the waveform's shape);
- the noise: the clip less the harmonic part;
- the attack: the first 80 ms after the onset; the rise: the first 200 ms (added here: the
  attack distance reads 150 ms).
Hybrids "real with the model's X" (fwd) and "model with the real's X" (rev), each at -23 LUFS:
env (the partials' held levels), motion (amplitude and phase micro-motion), amp, freq (each alone),
phase (relative phases), noise, attack, rise, harm (every harmonic component at once). Each is read by a
perceptual distance in JNDs (exc: held excitation pattern; att: the first 150 ms; fluct: the
envelopes' 1-16 Hz fluctuation; mf0: their modulation at f0; mod: the modulation filterbank), the
total their root sum of squares. A swap's share of the gap: fwd 1 - D(hybrid, model) / D(real,
model); rev 1 - D(hybrid, real) / D(real, model). The yardstick: D(TinySOL, Iowa), two real
trombones at the same cell, read on the shorter take's window.

Each cell's result is written as it ends (`<out>/cell-<midi>-<dyn>.json`): a cut costs one cell.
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
from soundlab import audio, loudness, modfb, octave, percept  # noqa: E402

SR = C.SR
BW = 40.0
DUR = 3.4
COMPS = ("env", "motion", "amp", "freq", "phase", "noise", "attack", "rise", "harm")
DYNS = ("pp", "mf", "ff")
OUT = Path(os.environ.get("TB_SWAP_OUT", "C:/projects/daw-winds/scratch-r26/swap"))


def onset(x):
    e = np.sqrt(np.convolve(x ** 2, np.ones(96) / 96, "same"))
    return int(np.flatnonzero(e >= 0.1 * np.percentile(e, 99))[0])


def match(y, target=-23.0):
    y = np.asarray(y, float)
    z = y * 10 ** ((target - loudness.lufs(y, SR)) / 20)
    pk = float(np.max(np.abs(z)))
    return z * (10 ** (-1 / 20) / pk if pk > 10 ** (-1 / 20) else 1.0)


def split(x, f):
    n = len(x)
    N = 1 << int(np.ceil(np.log2(n + 4096)))
    X = np.fft.rfft(x, N)
    fr = np.fft.rfftfreq(N, 1 / SR)
    t = np.arange(n) / SR
    K = int(min(8000.0, 0.45 * SR) / f)
    bw = min(BW, 0.3 * f)
    b, h = {}, np.zeros(n)
    for k in range(1, K + 1):
        d = np.abs(fr - k * f)
        m = np.where(d <= 0.6 * bw, 1.0, np.where(d <= bw, 0.5 + 0.5 * np.cos(np.pi * (d - 0.6 * bw) / (0.4 * bw)), 0.0))
        Z = np.zeros(N, complex)
        Z[:len(fr)] = 2 * X * m
        z = np.fft.ifft(Z)[:n]
        b[k] = z * np.exp(-2j * np.pi * k * f * t)
        h += np.real(z)
    return {"x": x, "f": f, "b": b, "h": h, "nz": x - h, "n": n}


def synth(b, f, n):
    t = np.arange(n) / SR
    return sum(np.real(c[:n] * np.exp(2j * np.pi * k * f * t)) for k, c in b.items())


def held(n):
    return slice(int(0.3 * SR), n - int(0.3 * SR))


def parts(b, n):
    hs = held(n)
    A, u, p, dps = {}, {}, {}, {}
    for k, c in b.items():
        a = np.abs(c)
        A[k] = float(np.sqrt(np.mean(a[hs] ** 2))) + 1e-12
        u[k] = a / A[k]
        ph = np.unwrap(np.angle(c))
        p[k] = float(np.mean(ph[hs]))
        dps[k] = ph - p[k]
    return A, u, p, dps


def hybrid(base, donor, comp):
    n = base["n"]
    bb, db = base["b"], donor["b"]
    K = [k for k in bb if k in db]
    if comp in ("attack", "rise"):
        g = np.sqrt(np.mean(base["x"][held(n)] ** 2) / np.mean(donor["x"][held(n)] ** 2))
        a, xf = int((0.08 if comp == "attack" else 0.2) * SR), int(0.01 * SR)
        w = np.ones(n)
        w[a:a + xf] = np.cos(0.5 * np.pi * np.arange(xf) / xf) ** 2
        w[a + xf:] = 0.0
        return w * donor["x"][:n] * g + (1 - w) * base["x"][:n]
    if comp == "noise":
        g = np.sqrt(np.mean(base["h"][held(n)] ** 2) / np.mean(donor["h"][held(n)] ** 2))
        return base["h"] + donor["nz"][:n] * g
    if comp == "harm":
        g = np.sqrt(np.mean(base["h"][held(n)] ** 2) / np.mean(donor["h"][held(n)] ** 2))
        hd = synth({k: db[k][:n] for k in K}, base["f"], n)
        return hd * g + base["nz"]
    Ab, ub, pb, db_ = parts(bb, n)
    Ad, ud, pd, dd = parts(db, n)
    sb = np.sqrt(sum(Ab[k] ** 2 for k in K))
    sd = np.sqrt(sum(Ad[k] ** 2 for k in K))
    tt = np.arange(n) / SR
    wm = np.clip((tt - 0.12) / 0.05, 0.0, 1.0)
    nb = {}
    for k in K:
        if comp == "env":
            nb[k] = bb[k] * (Ad[k] / sd) / (Ab[k] / sb)
        elif comp == "motion":
            nb[k] = Ab[k] * ((1 - wm) * ub[k] + wm * ud[k][:n]) * np.exp(1j * (pb[k] + (1 - wm) * db_[k] + wm * dd[k][:n]))
        elif comp == "amp":
            nb[k] = Ab[k] * ((1 - wm) * ub[k] + wm * ud[k][:n]) * np.exp(1j * (pb[k] + db_[k]))
        elif comp == "freq":
            nb[k] = Ab[k] * ub[k] * np.exp(1j * (pb[k] + (1 - wm) * db_[k] + wm * dd[k][:n]))
        elif comp == "phase":
            nb[k] = bb[k] * np.exp(1j * ((pd[k] - k * pd[1]) - (pb[k] - k * pb[1])))
    return synth(nb, base["f"], n) + base["nz"]


def features(y, f, t1):
    """t1: the held window's end (2.5 s on a full clip; less on a short take)."""
    y = match(y)
    sc = percept.spl_scale(y, SR)
    st = percept.steady(y, SR, 0.5, t1, scale=sc)
    tc = percept.timecourse(y[:int(0.4 * SR)], SR, scale=sc)
    i = (tc["t"] >= 0.0) & (tc["t"] < 0.15)
    env = percept.envelopes(y, SR, f, 0.5, t1, lo=max(200.0, 1.5 * f), hi=8000.0)
    mf = [np.nan if v is None else v for v in modfb.modulation(y, SR, 0.3, t1 + 0.3).get("depth_mean", [])]
    return {"fc": st["fc"], "E": st["E_db"], "tfc": tc["fc"], "tE": tc["E_db"][:, i], "fl": env["fluct_db"],
            "mf0": 20 * np.log10(np.maximum(env["m_f0"], 1e-3)), "mod": mf}


def dist(a, b):
    thr = percept.threshold_db(a["fc"]) + 10.0
    aud = np.maximum(a["E"], b["E"]) > thr
    exc = np.sqrt(np.mean((a["E"] - b["E"])[aud] ** 2)) / 1.5
    m = min(a["tE"].shape[1], b["tE"].shape[1])
    ta, tb = a["tE"][:, :m], b["tE"][:, :m]
    aud2 = np.maximum(ta, tb) > (percept.threshold_db(a["tfc"]) + 10.0)[:, None]
    att = np.sqrt(np.mean((ta - tb)[aud2] ** 2)) / 1.5
    fl = np.sqrt(np.nanmean((a["fl"] - b["fl"]) ** 2)) / 1.5
    mf0 = np.sqrt(np.nanmean((a["mf0"] - b["mf0"]) ** 2)) / 1.5
    out = {"exc": float(exc), "att": float(att), "fluct": float(fl), "mf0": float(mf0), "mod": 0.0}
    if a["mod"] and b["mod"]:
        da, dbm = np.array(a["mod"], float), np.array(b["mod"], float)
        ok = np.isfinite(da) & np.isfinite(dbm) & (da > 0) & (dbm > 0)
        out["mod"] = float(np.sqrt(np.mean((20 * np.log10(da[ok] / dbm[ok])) ** 2)) / 1.5) if ok.any() else 0.0
    out["held"] = float(np.sqrt(sum(v ** 2 for k, v in out.items() if k != "att")))
    out["total"] = float(np.sqrt(sum(v ** 2 for k, v in out.items() if k != "held")))
    return out


def take(midi, dyn, sets):
    es = [e for e in C.catalogue("trombone") if e["note"] == midi and e["dyn"] == dyn and e["inst"] in sets]
    return es[0] if es else None


def aligned(xs, cap):
    """Each clip from 20 ms before its onset, all cut to the shortest (at most cap s)."""
    cut = []
    for x in xs:
        a = onset(x)
        cut.append(x[max(a - int(0.02 * SR), 0):])
    L = min(min(len(x) for x in cut), int(cap * SR))
    return [x[:L] for x in cut], L


def cell(midi, dyn, ver):
    import lip_trombone
    e = take(midi, dyn, ("tinysol-trombone",))
    if e is None:
        return {"error": "no TinySOL take"}
    xr = C.read(e).astype(float)
    ym, _ = lip_trombone.tb_render(midi, dyn, DUR, version=ver)
    (xr, xm), L = aligned([xr, np.asarray(ym, float)], 3.3)
    t1 = min(2.5, L / SR - 0.35)
    fn = C.midi_hz(midi)
    fr_ = octave.shs_f0(xr, SR, lo=0.8 * fn, hi=1.25 * fn, t0=0.5, t1=t1)
    fm_ = octave.shs_f0(xm, SR, lo=0.8 * fn, hi=1.25 * fn, t0=0.5, t1=t1)
    R, M = split(xr, fr_), split(xm, fm_)
    fR, fM = features(xr, fn, t1), features(xm, fn, t1)
    d0 = dist(fR, fM)
    row = {"take": e["path"], "len_s": L / SR, "t1": t1, "f_real": fr_, "f_model": fm_,
           "hn_real_db": float(10 * np.log10(np.mean(R["nz"] ** 2) / np.mean(R["h"] ** 2))),
           "hn_model_db": float(10 * np.log10(np.mean(M["nz"] ** 2) / np.mean(M["h"] ** 2))),
           "real_vs_model": d0, "fwd": {}, "rev": {}}
    for comp in COMPS:
        row["fwd"][comp] = dist(features(hybrid(R, M, comp), fn, t1), fM)
        row["rev"][comp] = dist(features(hybrid(M, R, comp), fn, t1), fR)
    ei = take(midi, dyn, ("iowa-trombone",))
    if ei is not None:      # the yardstick: two real trombones, on the shorter take's window
        (a, b), Ln = aligned([C.read(e).astype(float), C.read(ei).astype(float)], 3.3)
        tn = min(2.5, Ln / SR - 0.35)
        (a2, m2), _ = aligned([C.read(e).astype(float), np.asarray(ym, float)], Ln / SR)
        row["null"] = {"t1": tn, "real_vs_real": dist(features(a, fn, tn), features(b, fn, tn)),
                       "real_vs_model": dist(features(a2, fn, tn), features(m2, fn, tn))}
    return row


def share(row, comp):
    d0 = row["real_vs_model"]["total"]
    return 1 - row["fwd"][comp]["total"] / d0, 1 - row["rev"][comp]["total"] / d0


def show(key, row):
    d0 = row["real_vs_model"]
    s = f"{key}: real vs model " + " ".join(f"{k} {v:.1f}" for k, v in d0.items())
    if "null" in row:
        n = row["null"]
        s += f" | short window: model {n['real_vs_model']['total']:.1f}, another trombone {n['real_vs_real']['total']:.1f}"
    lines = [s]
    for comp in COMPS:
        f, r = share(row, comp)
        lines.append(f"  {comp:7s} closes {f:+.0%} / {r:+.0%}   fwd (" + " ".join(f"{k} {row['fwd'][comp][k]:.1f}" for k in d0 if k not in ("held", "total"))
                     + ")")
    return "\n".join(lines)


def table(out):
    rows = {p.stem[5:]: json.loads(p.read_text()) for p in sorted(out.glob("cell-*.json"))}
    rows = {k: v for k, v in rows.items() if "error" not in v}
    if not rows:
        print("no cells yet")
        return
    for k, v in rows.items():
        print(show(k, v))
    print(f"\n{len(rows)} cells")
    tot = np.array([v["real_vs_model"]["total"] for v in rows.values()])
    print(f"v-model vs the take, total: median {np.median(tot):.1f} JND (range {tot.min():.1f}-{tot.max():.1f})")
    nl = [(v["null"]["real_vs_model"]["total"], v["null"]["real_vs_real"]["total"]) for v in rows.values() if "null" in v]
    if nl:
        a = np.array(nl)
        print(f"on the short window: model {np.median(a[:, 0]):.1f}, another real trombone {np.median(a[:, 1]):.1f} "
              f"(median ratio {np.median(a[:, 0] / a[:, 1]):.2f}, {int((a[:, 0] > a[:, 1]).sum())}/{len(a)} cells farther than the other trombone)")
    for part in ("exc", "att", "fluct", "mf0", "mod"):
        v = np.array([r["real_vs_model"][part] for r in rows.values()])
        print(f"  {part:5s} median {np.median(v):.1f}")
    print("\nranking (mean share of the gap closed, over cells; fwd = real with the model's X, rev = model with the real's X):")
    res = []
    for comp in COMPS:
        s = np.array([share(v, comp) for v in rows.values()])
        res.append((np.mean(s[:, 0]) + np.mean(s[:, 1]), comp, s))
    for _, comp, s in sorted(res, reverse=True):
        lo = [share(v, comp)[0] for k, v in rows.items() if int(k.split("-")[0]) < 55]
        hi = [share(v, comp)[0] for k, v in rows.items() if int(k.split("-")[0]) >= 55]
        by = {d: np.mean([share(v, comp)[0] for k, v in rows.items() if k.endswith(d)] or [np.nan]) for d in DYNS}
        print(f"  {comp:7s} fwd {np.mean(s[:, 0]):+.0%} (median {np.median(s[:, 0]):+.0%}) rev {np.mean(s[:, 1]):+.0%}"
              f"  | low {np.mean(lo) if lo else np.nan:+.0%} high {np.mean(hi) if hi else np.nan:+.0%}"
              f"  | pp {by['pp']:+.0%} mf {by['mf']:+.0%} ff {by['ff']:+.0%}")


def attack_course(x, f):
    """The first 150 ms as the att distance reads it (t 0 is 20 ms before the onset): the short-term
    loudness re the held part's (dB) and the specific loudness's centroid (ERB-number), per 10 ms."""
    y = match(x)
    tc = percept.timecourse(y[:int(1.2 * SR)], SR, scale=percept.spl_scale(y, SR))
    hold = (tc["t"] >= 0.5) & (tc["t"] < 1.0)
    Nh = float(np.mean(tc["N"][hold]))
    en = percept.erb_number(tc["fc"])
    hc = float(np.sum(en[:, None] * tc["N1"][:, hold]) / np.sum(tc["N1"][:, hold]))
    rows = []
    for t in np.arange(0.0, 0.151, 0.01):
        j = int(np.argmin(np.abs(tc["t"] - t)))
        n1 = tc["N1"][:, j]
        rows.append((t, 10 * np.log10(max(tc["N"][j], 1e-6) / Nh), float(np.sum(en * n1) / max(np.sum(n1), 1e-9)) - hc))
    return rows


def attack(ver, cells):
    """Per cell: the take's, the other trombone's and the model's attack course."""
    import lip_trombone
    for midi, dyn in cells:
        e = take(midi, dyn, ("tinysol-trombone",))
        ei = take(midi, dyn, ("iowa-trombone",))
        ym, _ = lip_trombone.tb_render(midi, dyn, DUR, version=ver)
        clips = {"take": C.read(e).astype(float), "model": np.asarray(ym, float)}
        if ei is not None:
            clips["other"] = C.read(ei).astype(float)
        fn = C.midi_hz(midi)
        cs = {}
        for k, x in clips.items():
            (x,), _ = aligned([x], 3.3)
            cs[k] = attack_course(x, fn)
        print(f"{midi}-{dyn}  loudness re held (dB) | centroid re held (ERB)", flush=True)
        for i, t in enumerate(cs["take"]):
            print(f"  {1000 * t[0]:4.0f} ms  " + "  ".join(f"{k} {cs[k][i][1]:+6.1f}" for k in cs) + "  |  "
                  + "  ".join(f"{k} {cs[k][i][2]:+5.2f}" for k in cs), flush=True)


def variants(ver, cells, specs, out):
    """Each variant ('k=v k2=v2', values Python literals, ' | ' between variants) against the take:
    the distance as in `rank` (the as-is row read from the cell's json) and the attack's course."""
    import ast
    import lip_trombone
    vs = []
    for s in specs.split("|"):
        kw = {}
        for a in s.split():
            k, v = a.split("=", 1)
            kw[k] = ast.literal_eval(v)
        vs.append((s.strip(), kw))
    for midi, dyn in cells:
        e = take(midi, dyn, ("tinysol-trombone",))
        fn = C.midi_hz(midi)
        p0 = out / f"cell-{midi}-{dyn}.json"
        if p0.exists():
            d0 = json.loads(p0.read_text())["real_vs_model"]
            print(f"{midi}-{dyn} as is: " + " ".join(f"{k} {v:.1f}" for k, v in d0.items()), flush=True)
        for s, kw in vs:
            ym, _ = lip_trombone.tb_render(midi, dyn, DUR, version=ver, **kw)
            (xr, xm), L = aligned([C.read(e).astype(float), np.asarray(ym, float)], 3.3)
            t1 = min(2.5, L / SR - 0.35)
            d = dist(features(xr, fn, t1), features(xm, fn, t1))
            ok, f0, oe = octave.sounds_at(np.asarray(ym, float), SR, fn)
            ac = attack_course(xm, fn)
            print(f"  {s}: " + " ".join(f"{k} {v:.1f}" for k, v in d.items())
                  + f" | sounds {ok} | at 30/60/100 ms {ac[3][1]:+.1f}/{ac[6][1]:+.1f}/{ac[10][1]:+.1f} dB, "
                  f"{ac[3][2]:+.1f}/{ac[6][2]:+.1f}/{ac[10][2]:+.1f} ERB", flush=True)


def main(argv):
    out = OUT
    if "--out" in argv:
        i = argv.index("--out")
        out = Path(argv[i + 1])
        argv = argv[:i] + argv[i + 2:]
    out.mkdir(parents=True, exist_ok=True)
    if argv[0] == "table":
        table(out)
        return
    ver = argv[1]
    if argv[0] == "attack":
        attack(ver, [(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")])
        return
    if argv[0] == "var":
        variants(ver, [(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")], argv[3], out)
        return
    cells = ([(int(c.split("-")[0]), c.split("-")[1]) for c in argv[2].split(",")] if len(argv) > 2
             else [(m, d) for m in C.INSTRUMENTS["trombone"]["targets"] for d in DYNS])
    for midi, dyn in cells:
        p = out / f"cell-{midi}-{dyn}.json"
        if p.exists():
            continue
        row = cell(midi, dyn, ver)
        row["version"] = ver
        p.write_text(json.dumps(C.jl(row), indent=1))
        if "error" in row:
            print(f"{midi}-{dyn}: {row['error']}", flush=True)
        else:
            print(show(f"{midi}-{dyn}", row), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
