"""Round 6's trombone probes (`docs/winds/w2-brass.md` section 6): the attack's pitch and level
course, the lip's open share and the flow's spectrum, the coherence on a periodic render. Sized on
TinySOL only (Iowa rows hidden unless TB_SHOW_HELD=1). Python, offline; nothing here is product code.

    python -I tb_probe6.py attack <version> <cells> [k=v ...] [| k=v ...]   # glide + envelope, takes vs variants
    python -I tb_probe6.py flow <version> <cells> [k=v ...] [| k=v ...]     # open share, flow / radiated harmonics
    python -I tb_probe6.py coh <version> <cells> [k=v ...] [| k=v ...]      # frequency coherence, its partials' sd

`cells` is like 55mf,41pp. Values as `tb_probe.parse`.
"""
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402
import deep  # noqa: E402
from soundlab import battery, notes  # noqa: E402
import tb_probe as TP  # noqa: E402

SHOW_HELD = os.environ.get("TB_SHOW_HELD") == "1"
GL = ("5", "10", "20", "40", "80")


def env_course(x, midi, step_ms=10, n=16):
    """The attack's peak (battery's reading) and a 10 ms RMS course re the steady level from the
    -20 dB crossing on (dB)."""
    x = np.asarray(x, float)
    sr = C.SR
    _, _, t_on, t_end, _ = notes.onset_end(x, sr)
    a, b = notes.steady_window(x, sr, t_on, t_end)
    pk, _ = battery.attack_shape(x, sr, t_on, a, b)
    st = np.sqrt(np.mean(x[int(a * sr):int(b * sr)] ** 2))
    w = int(0.002 * sr)
    i0 = max(int((t_on - 0.05) * sr), 0)
    e = np.sqrt(np.convolve(x[i0:int((t_on + 0.6) * sr)] ** 2, np.ones(w) / w, "same"))
    k20 = int(np.flatnonzero(20 * np.log10(e / st + 1e-12) >= -20)[0])
    W = int(step_ms / 1000 * sr)
    seg = x[i0 + k20:i0 + k20 + W * n]
    c = [20 * np.log10(np.sqrt(np.mean(seg[j * W:(j + 1) * W] ** 2)) / st + 1e-12) for j in range(n)]
    return pk, c


def take_signals(midi, dyn):
    out = {}
    for e in C.catalogue("trombone"):
        if e["note"] == midi and C.DCLASS.get(e["dyn"]) == C.DCLASS[dyn] and e["art"] != "vib":
            s = e["inst"].split("-")[0]
            if s == "iowa" and not SHOW_HELD:
                continue
            out.setdefault(s, (e, C.read(e)))
    return out


def attack_line(tag, x, midi, m=None):
    m = m or deep.measure(x, midi)
    g = (m.get("attack") or {}).get("glide") or {}
    pk, c = env_course(x, midi)
    gl = " ".join(f"{g.get(k, g.get(int(k), np.nan)) or np.nan:+6.0f}" for k in GL)
    t20 = [v for v in ((m.get("attack") or {}).get("t20") or [])[1:5] if v is not None]
    bd = float(np.median(t20)) if t20 else np.nan
    return (f"{tag:30s} glide 5/10/20/40/80 ms {gl} | peak {pk:+5.1f} | build {bd:+4.0f} | env10ms "
            + " ".join(f"{v:+4.0f}" for v in c[:15]))


def attack(version, cells, variants, log=print):
    import lip_trombone as T
    for cell in cells:
        midi, dyn = int(cell[:2]), cell[2:]
        for s, (e, x) in take_signals(midi, dyn).items():
            log(attack_line(f"{midi} {dyn} {s}", x, midi))
        for over in variants:
            y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
            log(attack_line(f"{version} " + " ".join(f"{k}={v}" for k, v in over.items()), y, midi)
                + f"  ok={info['ok']}")


def hlev(x, f, a, b, K=12):
    seg = np.asarray(x[a:b], float)
    sp = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    fr = np.fft.rfftfreq(len(seg), 1 / C.SR)
    sel = np.abs(fr - f) < 0.05 * f
    f1 = fr[sel][np.argmax(sp[sel])]
    lv = np.array([10 * np.log10(sp[np.abs(fr - k * f1) < 0.3 * f1].sum() + 1e-30) for k in range(1, K + 1)])
    return lv - lv[0]


def flow(version, cells, variants, log=print):
    """The lip's open share over the steady part, the flow's harmonics re h1 and the radiated
    odd/even (deep's reading) with the TinySOL take's."""
    import lip_trombone as T
    import modal_sax as S
    for cell in cells:
        midi, dyn = int(cell[:2]), cell[2:]
        for s, (e, x) in take_signals(midi, dyn).items():
            m = deep.measure(x, midi)
            log(f"{midi} {dyn} {s:24s} odd/even {m['bright']['odd_even']:+5.1f} centroid {m['bright']['centroid']:5.0f} "
                f"rel h1-8 " + " ".join(f"{v:+4.0f}" for v in m["rel_total_db"][:8]))
        for over in variants:
            y, info = T.tb_render(midi, dyn, 2.5, version=version, _debug=1, **over)
            m = deep.measure(y, midi)
            a, b = int((S.PRE + 0.8) * C.SR), int((S.PRE + 2.2) * C.SR)
            h = info.get("h_open")
            op = float(np.mean(h[a:b] > 0)) if h is not None else np.nan
            fl = hlev(info["u_lip"], C.midi_hz(midi), a, b) if "u_lip" in info else np.full(12, np.nan)
            tag = f"{version} " + " ".join(f"{k}={v}" for k, v in over.items())
            cup = hlev(info["pm"], C.midi_hz(midi), a // T.OS if False else a, b) if "pm" in info else np.full(12, np.nan)
            pv = T.tb_params(version)
            pv.update(over)
            g_ = pv["gamma"][dyn]
            amp = (np.percentile(info["pm"][a:b], 99) - np.percentile(info["pm"][a:b], 1)) / 2 / g_ if "pm" in info else np.nan
            log(f"{tag[:34]:34s} odd/even {m['bright']['odd_even']:+5.1f} centroid {m['bright']['centroid']:5.0f} "
                f"rel h1-8 " + " ".join(f"{v:+4.0f}" for v in m["rel_total_db"][:8]) + f" | open {op:.2f} flow h2-8 "
                + " ".join(f"{v:+4.0f}" for v in fl[1:8]) + " | cup h2-4 " + " ".join(f"{v:+4.0f}" for v in cup[1:4])
                + f" amp/gamma {amp:.2f} ok={info['ok']}")


def coh(version, cells, variants, log=print):
    """The frequency coherence (deep's reading) and, per partial, the frequency track's sd
    (cents, 0.5-20 Hz) and its correlation with partial 1."""
    import lip_trombone as T
    from soundlab import partials, psync
    for cell in cells:
        midi, dyn = int(cell[:2]), cell[2:]
        f = C.midi_hz(midi)

        def show(tag, x):
            x = np.asarray(x, float)
            x = x / np.max(np.abs(x))
            m = deep.measure(x, midi)
            sp = psync.split(x, C.SR, f_range=(f * 2 ** (-5 / 12), f * 2 ** (5 / 12)))
            tr = partials.tracks(x, C.SR, sp=sp, kmax=40, f_hi=12000.0)
            sa, sb = m["sustain"]
            c = partials.coherence(tr, sa, sb, what="fm")
            if c is None:
                log(f"{tag:30s} coherence: none")
                return
            r1 = c["r"][0]
            log(f"{tag:30s} coh_fm {c['r_med']:.2f} pc1 {c['pc1']:.2f} | k " + " ".join(f"{k:5d}" for k in c["ks"]))
            log(f"{'':30s} sd cents            | " + " ".join(f"{v:5.2f}" for v in c["sd"]))
            log(f"{'':30s} r with the lowest   | " + " ".join(f"{v:5.2f}" for v in r1))
        for s, (e, x) in take_signals(midi, dyn).items():
            show(f"{midi} {dyn} {s}", x)
        for over in variants:
            y, info = T.tb_render(midi, dyn, 2.5, version=version, **over)
            show(f"{version} " + " ".join(f"{k}={v}" for k, v in over.items())[:20], y)


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    cmd, ver, cells = argv[0], argv[1], argv[2].split(",")
    rest = " ".join(argv[3:]).split("|")
    variants = [TP.parse(r.split()) for r in rest] if argv[3:] else [{}]
    {"attack": attack, "flow": flow, "coh": coh}[cmd](ver, cells, variants)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
