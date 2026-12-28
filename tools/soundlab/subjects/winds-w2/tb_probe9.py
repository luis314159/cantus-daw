"""Round 9's lip probe (`docs/winds/w2-brass.md` section 9): the lip against Boutin, Fletcher,
Smith & Wolfe 2015 (JASA 137, trombone, one advanced player, mp) before any sound is judged.
One short render per cell on the bore with its note's resonance at the note (no player, no
tuning), read in the steady part:

- open: the share of the cycle the lips are apart (Boutin: 0.90 at B-flat 2, 0.94 at F4)
- cup h2 h3: the mouthpiece pressure's harmonics re h1, dB (Boutin: h2 -5.0 at B-flat 2, -14.0 at F4)
- flow h2 h3: the total flow's harmonics re h1, dB; Boutin's cup h2 less our bore's |Z(2f)| / |Z(f)|
  at 1.1 % above its resonance (-4.0 dB at B-flat 2, -8.0 at F4) gives about -1 at B-flat 2, -6 at F4
- sw/tot: the swept flow's peak to peak over the total flow's (Boutin B-flat 2: 180 / 400 = 0.45)
- umin: the total flow's minimum over its mean (Boutin B-flat 2: briefly negative)
- cup+ / cup-: the cup pressure's maximum and minimum over the mouth pressure (Fletcher &
  Tarnopolsky 1999: it rises each cycle to nearly the blowing pressure)
- cents: the playing frequency re the bore's resonance (Boutin: about +19, 1.1 % above)
- cup+ / cup- targets read off Boutin et al.'s Figs. 6 and 8: B-flat 2 (mouth 1.4 kPa) about +1.0 / -2.4,
  a plateau near the mouth pressure while the lips are open and a deep dip while they are shut;
  F4 (mouth about 2.9 kPa) about +0.86 / -0.97, nearly sinusoidal, the aperture flat-topped
- ph sw / ph h: the phase of the swept flow's and the opening's fundamentals re the total flow's,
  degrees (Boutin B-flat 2: the swept flow ahead of the total flow, the opening behind it)

    python -I tb_probe9.py lip <version> <cells> [k=v ...] [| k=v ...]
    python -I tb_probe9.py law <version> 46,65 [k=v ...]                  # level against mouth pressure
    python -I tb_probe9.py gate <version> 46mf,70mf [k=v ...] [| k=v ...]   # the listener's gates, fresh renders
    python -I tb_probe9.py look <version> 46mf,70mf [k=v ...] [| k=v ...]   # round 11: gates + colour, law, start
    python -I tb_probe9.py robust <version> <cells like 41mf,65pp> [k=v ...] [| k=v ...]

`cells` like 46:0.58,65:0.58 (midi:gamma); values as `tb_probe.parse`. Python, offline.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tb_probe as TP  # noqa: E402


def fund(x, f, sr):
    """The complex fundamental (and the levels of h1-h4, dB re h1) of a steady segment."""
    n = len(x)
    t = np.arange(n) / sr
    w = np.hanning(n)
    c = [np.sum(w * x * np.exp(-2j * np.pi * k * f * t)) for k in range(1, 5)]
    lv = 20 * np.log10(np.abs(c) + 1e-30)
    return c[0], lv - lv[0]


def refine_f(x, f0, sr):
    seg = np.asarray(x, float) * np.hanning(len(x))
    nf = 1 << 20
    sp = np.abs(np.fft.rfft(seg, nf))
    fr = np.fft.rfftfreq(nf, 1 / sr)
    sel = np.abs(fr - f0) < 0.06 * f0
    return float(fr[sel][np.argmax(sp[sel])])


def run(T, S, midi, g, p, lip_s=1.0):
    """One short render of the cell; the readings as a dict (None when silent)."""
    sr = T.SR
    f = 440.0 * 2 ** ((midi - 69) / 12)
    q = dict(p, lips=tuple((r * lip_s, a, b_, c) for r, a, b_, c in p["lips"]))
    v = T.voice(midi, q.get("geo", "v1"), q.get("cup_v"))
    sc0 = f / float(v.w[v.i_note] / (2 * np.pi))
    y, info = T.tb_synth(midi, "mf", 1.6, q, sc0, 1)
    a, b = int((S.PRE + 0.7) * sr), int((S.PRE + 1.5) * sr)
    pm, ut, us, h = info["pm"][a:b], info["u_lip"][a:b], info["u_sw"][a:b], info["h_open"][a:b]
    if np.max(np.abs(pm)) < 1e-4 * g:
        return None
    fp = refine_f(pm, f, sr)
    cu, cl = fund(pm, fp, sr)
    ct, fl = fund(ut, fp, sr)
    cs, _ = fund(us, fp, sr)
    ch, _ = fund(h, fp, sr)
    span = lambda z: np.percentile(z, 99.5) - np.percentile(z, 0.5)  # noqa: E731
    ph = lambda c: float(np.degrees(np.angle(c / ct)))  # noqa: E731
    return dict(open=float(np.mean(h > 0)), cup2=cl[1], cup3=cl[2], fl2=fl[1], fl3=fl[2],
                sw=span(us) / (span(ut) + 1e-30), umin=float(np.min(ut) / (np.mean(ut) + 1e-30)),
                cmax=float(np.max(pm) / g), cmin=float(np.min(pm) / g), cents=1200 * np.log2(fp / f),
                phs=ph(cs), phh=ph(ch), lip_s=lip_s)


def lip(version, cells, variants, log=print):
    """`aim=19` in a variant: the lip's frequencies scaled (secant, up to 6 renders) until the
    note plays that many cents above the bore's resonance, as Boutin et al.'s players did."""
    import lip_trombone as T
    import modal_sax as S
    for cell in cells:
        midi, g = cell.split(":")
        midi, g = int(midi), float(g)
        for over in variants:
            over = dict(over)
            aim = over.pop("aim", None)
            p = T.tb_params(version)
            p.update(over)
            p["gamma"] = dict(p["gamma"], mf=g)
            p["_debug"] = 1
            if not p.get("p_ref") and not p.get("ft_ref"):
                p["p_ref"] = 6000.0
            m = run(T, S, midi, g, p)
            if aim is not None and m is not None:
                s0, c0 = 1.0, m["cents"]
                s1 = 0.9 if c0 > aim else 1.1
                for _ in range(6):
                    m1 = run(T, S, midi, g, p, s1)
                    if m1 is None:
                        s1 = 0.5 * (s0 + s1)
                        continue
                    m = m1
                    if abs(m1["cents"] - aim) < 3:
                        break
                    c1 = m1["cents"]
                    s2 = s1 + (aim - c1) * (s1 - s0) / (c1 - c0) if c1 != c0 else s1 * 0.95
                    s0, c0, s1 = s1, c1, float(np.clip(s2, 0.4, 1.6))
            tag = f"{midi} g{g:.2f} " + " ".join(
                f"{k}={v_}" for k, v_ in over.items() if k != "lips") + (" L" + "/".join(
                    f"{r:.2f}" for r, *_ in over["lips"]) if "lips" in over else "") + (f" aim{aim:.0f}" if aim is not None else "")
            if m is None:
                log(f"{tag[:52]:52s} silent")
                continue
            log(f"{tag[:52]:52s} open {m['open']:.2f} | cup h2 {m['cup2']:+5.1f} h3 {m['cup3']:+5.1f} | flow h2 {m['fl2']:+5.1f}"
                f" h3 {m['fl3']:+5.1f} | sw/tot {m['sw']:.2f} umin {m['umin']:+5.2f} | cup+ {m['cmax']:+5.2f}"
                f" cup- {m['cmin']:+5.2f} | cents {m['cents']:+5.1f} (lip x{m['lip_s']:.3f}) | ph sw {m['phs']:+4.0f}"
                f" ph h {m['phh']:+4.0f}")


def robust(version, cells, variants, log=print):
    """Whether each cell speaks through `tb_render` (the player's search and slide) and where:
    ok, the lip's cents above the resonance, the slide's move, the open share."""
    import lip_trombone as T
    for over in variants:
        tag = " ".join(f"{k}={v_}" for k, v_ in over.items())
        row = []
        n_ok = 0
        for cell in cells:
            midi, dyn = int(cell[:2]), cell[2:]
            y, info = T.tb_render(midi, dyn, 1.0, version=version, **over)
            n_ok += bool(info["ok"])
            lc = info["lip_cents"]
            row.append(f"{cell} {'ok' if info['ok'] else 'NO'} {'-' if lc is None else round(lc):>4} "
                       f"{info['slide_cents']:+4.0f} {1 - info['closed']:.2f}")
        log(f"{tag[:60]:60s} ok {n_ok}/{len(cells)} | " + " | ".join(row))


def law(version, cells, variants, log=print):
    """Fletcher & Tarnopolsky 1999's law against the model: the steady radiated level (dB, one
    scale for the instrument) at mouth pressures gamma = 0.3 ... 3.2 (doubling steps of 2^0.5),
    with no player (no overshoot, gap, noise or wander), and the level's rise per doubling.
    F&T (trumpet): a threshold, then about 15 dB per doubling, then about 3 dB (saturation).
    `cells`: midi numbers."""
    import lip_trombone as T
    import modal_sax as S
    gs = 0.3 * 2 ** (np.arange(8) / 2)
    for cell in cells:
        midi = int(cell)
        for over in variants:
            lv = []
            for g in gs:
                q = dict(over, overshoot={"pp": 0.0, "mf": 0.0, "ff": 0.0}, tongue_gap=0.0, noise=0.0,
                         fluct_gamma=0.0, fluct_cents=0.0, flutter_cents=0.0, jitter_cents=0.0,
                         gamma={"pp": g, "mf": g, "ff": g}, ff_tilt=0.0)
                y, info = T.tb_render(midi, "mf", 1.2, version=version, **q)
                a, b = int((S.PRE + 0.5) * T.SR), int((S.PRE + 1.1) * T.SR)
                ok = info["ok"]
                lv.append(20 * np.log10(np.sqrt(np.mean(y[a:b] ** 2)) + 1e-12) if ok else np.nan)
            d = np.diff(lv) * 2
            tag = f"{midi} " + " ".join(f"{k}={v_}" for k, v_ in over.items())
            log(f"{tag[:40]:40s} gamma " + " ".join(f"{g:5.2f}" for g in gs))
            log(f"{'':40s} dB    " + " ".join(f"{v_:+5.1f}" for v_ in lv))
            log(f"{'':40s} dB/doubling " + " ".join(f"{v_:+5.1f}" for v_ in d))


def gate(version, cells, variants, log=print):
    """The artificial listener's gates on one fresh render per cell (`listener_w2`'s cells, refs
    and `battery.gates`, the saxophone's thresholds): the failures, the grain over the takes'
    largest (GRAIN fires over 2) and the largest AIR margin (dB over every take; fires over 3)."""
    import lip_trombone as T
    import listener_w2 as LW
    import w2common as C
    from soundlab import battery
    cls = {"pp": "soft", "mf": "mid", "ff": "loud"}
    cl = LW.cells("trombone")
    for over in variants:
        tag = " ".join(f"{k}={v_}" for k, v_ in over.items())
        row, nf = [], 0
        for cell in cells:
            midi, dyn = int(cell[:2]), cell[2:]
            es = sorted(cl[(midi, cls[dyn])], key=lambda e: (not e["anechoic"], e["inst"]))
            refs = [r for r in (LW.ref_readings(e) for e in es) if "error" not in r]
            y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
            y = 0.5 * np.asarray(y, float) / (np.max(np.abs(y)) or 1.0)
            m = battery.readings(y, T.SR, C.midi_hz(midi), anechoic=any(e["anechoic"] for e in es))
            fs = battery.gates(m, refs, C.midi_hz(midi))
            mg = LW.margins(m, refs)
            air = max([v_ for k, v_ in mg.items() if k.startswith("AIR")] or [np.nan])
            nf += len(fs)
            g = {x.split(":")[0] for x in fs}
            row.append(f"{cell} gr {mg.get('GRAIN_ratio', np.nan):4.1f} air {air:+5.1f} {'/'.join(sorted(g)) or 'ok'}")
        log(f"{tag[:50]:50s} fails {nf:2d} | " + " | ".join(row))


def look(version, cells, variants, log=print):
    """Round 11: per fresh render the listener's failures and AIR margin with the deep readings
    the sizing is short of: centroid (Hz), odd/even (dB), the colour law within the note (dB/dB),
    the pitch at 20 ms (cents), the attack's peak (dB over the steady); the TinySOL take's
    median on the line above each variant's row."""
    import lip_trombone as T
    import listener_w2 as LW
    import w2common as C
    import deep_w2 as D
    from soundlab import battery
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "winds-sax"))
    import deep
    import tb_probe6 as P6
    cls = {"pp": "soft", "mf": "mid", "ff": "loud"}
    cl = LW.cells("trombone")
    takes = D.refs("trombone", log=lambda *a: None)

    def rd(m, x, midi):
        b = m["bright"]
        gl = ((m.get("attack") or {}).get("glide") or {})
        g20 = gl.get("20", gl.get(20))
        pk = P6.env_course(x, midi)[0]
        return (f"cen {b['centroid']:5.0f} oe {b['odd_even']:+5.1f} law {b['law'] if b['law'] is not None else np.nan:+5.2f} "
                f"g20 {g20 if g20 is not None else np.nan:+5.0f} pk {pk:+5.1f}")

    for cell in cells:
        midi, dyn = int(cell[:2]), cell[2:]
        tk = [(r, m) for r, m in takes if r["midi"] == midi and r["dyn"] == dyn and "tinysol" in r["set"]]
        if tk:
            m = tk[0][1]
            b = m["bright"]
            gl = ((m.get("attack") or {}).get("glide") or {})
            log(f"{cell} TinySOL{'':41s} cen {b['centroid']:5.0f} oe {b['odd_even']:+5.1f} law {b['law']:+5.2f} "
                f"g20 {gl.get('20', np.nan) or np.nan:+5.0f}")
        es = sorted(cl[(midi, cls[dyn])], key=lambda e: (not e["anechoic"], e["inst"]))
        refs = [r for r in (LW.ref_readings(e) for e in es) if "error" not in r]
        for over in variants:
            tag = " ".join(f"{k}={v_}" for k, v_ in over.items())
            y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
            y = 0.5 * np.asarray(y, float) / (np.max(np.abs(y)) or 1.0)
            mb = battery.readings(y, T.SR, C.midi_hz(midi), anechoic=any(e["anechoic"] for e in es))
            fs = battery.gates(mb, refs, C.midi_hz(midi))
            mg = LW.margins(mb, refs)
            air = max([v_ for k, v_ in mg.items() if k.startswith("AIR")] or [np.nan])
            g = {x_.split(":")[0] for x_ in fs}
            log(f"{cell} {tag[:36]:36s} {len(fs):2d} {'/'.join(sorted(g)) or 'ok':10s} air {air:+5.1f} "
                + rd(deep.measure(y, midi), y, midi))


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    cmd, ver, cells = argv[0], argv[1], argv[2].split(",")
    rest = " ".join(argv[3:]).split("|")
    variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
    {"lip": lip, "robust": robust, "law": law, "gate": gate, "look": look}[cmd](ver, cells, variants)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
