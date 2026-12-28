"""Round 5's trombone probes (`docs/winds/w2-brass.md`): one cell rendered with one thing
switched, read with the ratio test's own readers (`deep.measure`, `deep_figs.FEATURES`) and the
listener's AIR bands (`battery.air_band` on `battery.readings`' steady window), side by side
with that cell's TinySOL and Iowa takes. Python, offline; nothing here is product code.

    python -I tb_probe.py refs                                  # every cell's takes, both sets
    python -I tb_probe.py cell <midi> <dyn> <version> [k=v ...] [| k=v ...]   # variants, one per |
    python -I tb_probe.py grid <version> [k=v ...] [--cells 41mf,55ff]       # several cells

A value `k=a,b` is a tuple; `lips=` takes `r:q:k:s/r:q:k:s`. Renders go nowhere (memory only).
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402
import deep  # noqa: E402
import deep_figs as F  # noqa: E402
from soundlab import battery  # noqa: E402

import os  # noqa: E402
SHOW_HELD = os.environ.get("TB_SHOW_HELD") == "1"    # round 5: size on TinySOL only, judge on Iowa
FEATS = {k: rd for k, l, u, rd, ro in F.FEATURES}
SHOW = ("build", "glide", "rise", "odd_even", "slope", "centroid", "noise_hi", "nhr", "crest", "coh_fm", "am_fast")
AIRK = ("air 1-2 kHz (dB)", "air 2-4 kHz (dB)", "air 4-8 kHz (dB)")


def parse(argv):
    over = {}
    for a in argv:
        if "=" not in a:
            continue
        k, v = a.split("=", 1)
        if k == "lips":
            over[k] = tuple(tuple(float(u) for u in m.split(":")) for m in v.split("/"))
        elif k in ("gamma", "overshoot", "overshoot_s", "noise", "steep_sigma", "steep_pa", "steep_shock", "steep_gain") and "," in v:
            over[k] = dict(zip(("pp", "mf", "ff"), (float(u) for u in v.split(","))))
        elif "," in v:
            over[k] = tuple(float(u) for u in v.split(","))
        elif v in ("lip", "bore", "both", "88h", "v1"):
            over[k] = v
        else:
            over[k] = float(v)
    return over


def readings(y, midi, extra=True):
    m = deep.measure(y, midi)
    out = {k: FEATS[k](m) for k in SHOW}
    out["t20"] = (m.get("attack") or {}).get("t20", [np.nan] * 6)[:6]
    out["oe_db"] = None
    if extra:
        b = battery.readings(np.asarray(y, float), C.SR, C.midi_hz(midi), anechoic=True)
        for k in AIRK:
            out[k] = b.get(k, np.nan)
        out["peak"] = b.get("atk peak re steady (dB)", np.nan)
    return out, m


_REFS = None


def take_rows(midi, dyn):
    """{set: (deep readings, battery readings)} for the cell's one take per set."""
    global _REFS
    import deep_w2 as D
    import listener_w2 as LW
    if _REFS is None:
        _REFS = D.refs("trombone", lambda *a: None)
    out = {}
    for r, m in _REFS:
        if r["midi"] == midi and C.DCLASS[r["dyn"]] == C.DCLASS[dyn]:
            e = next(e for e in C.catalogue("trombone") if e["path"] == r["path"] and e.get("seg") == r["seg"])
            b = LW.ref_readings(e)
            d = {k: FEATS[k](m) for k in SHOW}
            d["t20"] = (m.get("attack") or {}).get("t20", [np.nan] * 6)[:6]
            for k in AIRK:
                d[k] = b.get(k, np.nan)
            d["peak"] = b.get("atk peak re steady (dB)", np.nan)
            out[r["set"].split("-")[0]] = d
    return out


def line(tag, d):
    f = lambda v: "   nan" if v is None or not np.isfinite(v) else f"{v:6.1f}"  # noqa: E731
    t20 = " ".join("  nan" if not np.isfinite(v) else f"{v:5.0f}" for v in d["t20"][1:6])
    return (f"{tag:28s} build{f(d['build'])} glide{f(d['glide'])} rise{f(d['rise'])} oe{f(d['odd_even'])} slope{f(d['slope'])} "
            f"cent{f(d['centroid'])} nhi{f(d['noise_hi'])} nhr{f(d['nhr'])} air1{f(d.get(AIRK[0]))} air2{f(d.get(AIRK[1]))} "
            f"air4{f(d.get(AIRK[2]))} pk{f(d.get('peak'))} cohfm{f(d.get('coh_fm'))} am8{f(d.get('am_fast'))} | t20 {t20}")


def cell(midi, dyn, version, variants, log=print):
    import lip_trombone as T
    for s, d in take_rows(midi, dyn).items():
        if s == "iowa" and not SHOW_HELD:     # the held-out set is not looked at while sizing
            continue
        log(line(f"{midi} {dyn} {s}", d))
    res = []
    for over in variants:
        y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
        d, m = readings(y, midi)
        tag = f"{version} " + " ".join(f"{k}={v}" for k, v in over.items())
        log(line(tag[:28], d) + f"  ok={info['ok']} lipc={info['lip_cents'] if info['lip_cents'] is None else round(info['lip_cents'], 1)}"
            f" shock={info.get('shock_share', 0):.3f} closed={info['closed']:.2f} sweep={info.get('sweep_share', 0):.2f}")
        res.append((over, d, info, y))
    return res


def harmonics(x, f, t0=0.8, t1=2.2, K=40):
    """Harmonic levels (dB re the strongest) of x over [t0, t1] s after the note's start."""
    import modal_sax as S
    a, b = int((S.PRE + t0) * C.SR), int((S.PRE + t1) * C.SR)
    seg = np.asarray(x[a:b], float)
    sp = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    fr = np.fft.rfftfreq(len(seg), 1 / C.SR)
    # follow the played pitch: the strongest bin near the fundamental
    sel = np.abs(fr - f) < 0.05 * f
    f1 = fr[sel][np.argmax(sp[sel])]
    lv = []
    for k in range(1, K + 1):
        s = np.abs(fr - k * f1) < 0.3 * f1
        lv.append(10 * np.log10(sp[s].sum() + 1e-30) if s.any() else -300.0)
    lv = np.array(lv)
    return lv - lv.max()


def wave(midi, dyn, version, over, log=print):
    """The cup pressure, the forward wave, the radiated linear and steepened parts: harmonic
    levels (dB re each one's strongest) and the lip's closed share."""
    import lip_trombone as T
    y, info = T.tb_render(midi, dyn, 2.5, version=version, _debug=1, **over)
    f = C.midi_hz(midi)
    out = {}
    for k in ("pm", "pf", "y_lin", "y_add"):
        if k in info:
            out[k] = harmonics(info[k], f)
    out["y"] = harmonics(y, f)
    if "y_lin" in info:
        import modal_sax as S
        a, b = int((S.PRE + 0.8) * C.SR), int((S.PRE + 2.2) * C.SR)
        out["add_re_lin_db"] = 10 * np.log10(np.mean(info["y_add"][a:b] ** 2) / np.mean(info["y_lin"][a:b] ** 2))
    log(f"{midi} {dyn} {version} {over}: closed {info['closed']:.2f} shock {info.get('shock_share', 0):.3f} "
        f"add/lin {out.get('add_re_lin_db', np.nan):+.1f} dB, pf peak {np.max(np.abs(info.get('pf', [0]))):.0f} Pa")
    for k in ("pm", "pf", "y_lin", "y_add", "y"):
        if k in out:
            log(f"  {k:6s} " + " ".join(f"{v:5.0f}" for v in out[k][:16]))
    return out, info


def lipscan(midi, dyn, version, over, scales, log=print):
    """Where the lip locks: 0.8 s renders on the untuned bore with the lip's modes scaled."""
    import lip_trombone as T
    import baselines
    from soundlab import octave
    import modal_sax as S
    p = T.tb_params(version)
    p.update(over)
    v = T.voice(midi, p.get("geo", "v1"), p.get("cup_v"))
    f = C.midi_hz(midi)
    sc0 = f / float(v.w[v.i_note] / (2 * np.pi))
    for ls in scales:
        q = dict(p, lips=tuple((r * ls, a, b, c) for r, a, b, c in p["lips"]))
        y, info = T.tb_synth(midi, dyn, 0.8, q, sc0, 1)
        fm = baselines.pitch_of(y, f)
        ok, f0, _ = octave.sounds_at(y, C.SR, f)
        a = int((S.PRE + 0.4) * C.SR)
        lev = 10 * np.log10(np.mean(y[a:] ** 2) + 1e-30)
        log(f"  {midi} {dyn} lips x{ls:.2f} (outward {p['lips'][0][0] * ls:.2f}): "
            f"{'-' if not fm else f'{1200 * np.log2(fm / f):+7.1f}'} cents, shs {f0:7.1f} Hz, sounds {ok}, "
            f"closed {info['closed']:.2f}, shock {info.get('shock_share', 0):.3f}, level {lev:.1f} dB")


def main(argv):
    if argv and argv[0] == "lipscan":
        sc = [float(u) for u in argv[4].split(",")]
        lipscan(int(argv[1]), argv[2], argv[3], parse(argv[5:]), sc)
        return 0
    if argv and argv[0] == "wave":
        rest = " ".join(argv[4:]).split("|")
        for r in (rest if argv[4:] else [""]):
            wave(int(argv[1]), argv[2], argv[3], parse(r.split()))
        return 0
    if not argv:
        print(__doc__)
        return 2
    if argv[0] == "refs":
        for midi in C.INSTRUMENTS["trombone"]["targets"]:
            for dyn in ("pp", "mf", "ff"):
                for s, d in take_rows(midi, dyn).items():
                    print(line(f"{midi} {dyn} {s}", d))
        return 0
    if argv[0] == "cell":
        midi, dyn, ver = int(argv[1]), argv[2], argv[3]
        rest = " ".join(argv[4:]).split("|")
        variants = [parse(r.split()) for r in rest] if argv[4:] else [{}]
        cell(midi, dyn, ver, variants)
        return 0
    if argv[0] == "grid":
        ver = argv[1]
        cells = argv[argv.index("--cells") + 1].split(",") if "--cells" in argv else \
            [f"{m}{d}" for m in C.INSTRUMENTS["trombone"]["targets"] for d in ("pp", "mf", "ff")]
        over = parse([a for a in argv[2:] if a != "--cells"])
        for c in cells:
            cell(int(c[:2]), c[2:], ver, [over])
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
