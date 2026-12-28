"""Round 22 (`docs/winds/w2-brass.md` section 22): F2's start as one search, with the note's regime
watched directly.

The held lip (`start_damp`), the push after it (`overshoot` at `overshoot_delay`) and the press
course (`press_course` end, ms) are searched together on a small grid per dynamic. Every point is
rendered (2.5 s, as tb_fit16 renders), measured against the TinySOL neighbours' median (`--nb`'s
target), passed through the listener's gates and through a regime check:

  regime  the fundamental tracked at 5 ms hops (a harmonic sum, weights 0.85^k over k = 1..8, on a
          grid of +-600 cents round the note in 2-cent steps, a window of four periods, at least
          30 ms; a frame whose odd partials 1, 3, 5 sit 20 dB under the even 2, 4, 6 is read as the
          octave above), from 30 ms after the onset to 100 ms before the end; the point keeps its regime
          when 95 % of those hops sit within +-50 cents of the note and their median within +-50

A point counts only when the gates and the regime both pass; among those the distance to the
takes |g20| / 50 + |pk| / 2 + |oe| / 3 + |cen| / 200 orders them.

    python -I tb_search22.py v74 41mf push=2.5,3.5,4.5 end=0.56,0.75 ms=80,160 damp=6,50 delay=40
    python -I tb_search22.py v74 41mf damp_f=2,4 damp_ms=20,35 push=2.5,4 end=0.9,0.56 ms=80   # round 23: the lip's
        # own damping searched too (factor, ms of `start_damp`)
    python -I tb_search22.py v74 41mf ... coh_min=0.94       # round 24: the coherence as a constraint too
    python -I tb_search22.py regime v74 41mf start_damp=6,50 overshoot_delay=40   # one point's track
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[0] / "winds-sax"))

import tb_fit16 as F   # noqa: E402

TOL_C = 50.0
SHARE = 0.95


def f0_track(y, sr, f_note, hop_s=0.005):
    """(t, cents re f_note) per hop: the harmonic sum's best f on +-600 cents round the note."""
    y = np.asarray(y, float)
    n_win = max(int(4 * sr / f_note), int(0.03 * sr))
    hop = int(hop_s * sr)
    nfft = 1 << int(np.ceil(np.log2(n_win * 4)))
    win = np.hanning(n_win)
    grid_c = np.arange(-600.0, 601.0, 2.0)
    fg = f_note * 2 ** (grid_c / 1200.0)
    ks = np.arange(1, 9)
    wk = 0.85 ** (ks - 1)
    freqs = np.fft.rfftfreq(nfft, 1.0 / sr)
    ts, cs, lv = [], [], []
    for i0 in range(0, len(y) - n_win, hop):
        seg = y[i0:i0 + n_win] * win
        mag = np.abs(np.fft.rfft(seg, nfft))
        hs = np.zeros(len(fg))
        for k, w in zip(ks, wk):
            hs += w * np.interp(k * fg, freqs, mag, right=0.0)
        ts.append((i0 + n_win / 2) / sr)
        j = int(np.argmax(hs))
        odd = sum(np.interp(k * fg[j], freqs, mag) ** 2 for k in (1, 3, 5))
        even = sum(np.interp(k * fg[j], freqs, mag) ** 2 for k in (2, 4, 6))
        # the octave above sits on the even harmonics with nothing on the odd: a frame whose
        # odd partials are 20 dB under the even is read as that octave (+1200)
        cs.append(grid_c[j] + (1200.0 if odd < 0.01 * even else 0.0))
        lv.append(float(np.sqrt(np.mean(seg ** 2))))
    return np.array(ts), np.array(cs), np.array(lv)


def regime(y, sr, f_note):
    """(ok, share within +-50 c, median cents, worst cents) from 30 ms after the onset."""
    t, c, lv = f0_track(y, sr, f_note)
    if not len(t):
        return False, 0.0, np.nan, np.nan
    on = np.flatnonzero(lv > 10 ** (-30 / 20) * lv.max())
    if not len(on):
        return False, 0.0, np.nan, np.nan
    t_on = t[on[0]]
    t_end = t[on[-1]]
    sel = (t >= t_on + 0.03) & (t <= t_end - 0.1)
    if sel.sum() < 5:
        return False, 0.0, np.nan, np.nan
    cc = c[sel]
    share = float(np.mean(np.abs(cc) <= TOL_C))
    med = float(np.median(cc))
    return (share >= SHARE and abs(med) <= TOL_C), share, med, float(cc[np.argmax(np.abs(cc))])


def point(env, cell, version, over):
    """tb_fit16's readings plus the regime check, from one render."""
    T = env[0]
    import w2common as C
    y, info = T.tb_render(cell.midi, cell.dyn, 2.5, version=version, **over)
    ok, share, med, worst = regime(y, T.SR, C.midi_hz(cell.midi))
    o = F.measure_y(env, cell, y, info)
    o.update(reg_ok=ok, reg_share=share, reg_med=med, reg_worst=worst)
    return o


def distance(o, t):
    return (abs(o["g20"] - t["g20"]) / 50.0 + abs(o["pk"] - t["pk"]) / 2.0 + abs(o["oe"] - t["oe"]) / 3.0
            + abs(o["cen"] - t["cen"]) / 200.0)


def line(o):
    return (f"g20 {o['g20']:+5.0f} pk {o['pk']:+5.1f} oe {o['oe']:+5.1f} cen {o['cen']:5.0f} grain {o['grain']:.2f} "
            f"| regime {'ok' if o['reg_ok'] else 'OFF'} {o['reg_share']:.2f} med {o['reg_med']:+4.0f} worst "
            f"{o['reg_worst']:+5.0f} | coh {o['coh']:.2f} churn {o['churn']:.2f} | {o['gates']}")


def search(version, c, push, end, ms, damp, delay, damp_f=None, damp_ms=None, coh_min=None):
    F.NEIGH = True
    env = F._env()
    T = env[0]
    takes = env[3].refs("trombone", log=lambda *a: None)
    cell = F.Cell(env, takes, c)
    t = cell.target
    print(f"{c} {cell.line()}", flush=True)
    base = point(env, cell, version, {})
    print(f"  {'(as is)':44s} {line(base)}  d {distance(base, t):.2f}", flush=True)
    rows = []
    damps = [(f_, m2) for f_ in (damp_f or [damp[0]]) for m2 in (damp_ms or [damp[1]])]   # round 23
    for dmp in damps:
        for pu in push:
            for en in end:
                for m_ in ms:
                    over = F.with_entry(T, version, {}, "overshoot", cell.dyn, cell.midi, pu)
                    over.update(start_damp=tuple(dmp), overshoot_delay=delay, press_course=(en, m_))
                    o = point(env, cell, version, over)
                    d = distance(o, t)
                    passed = o["reg_ok"] and o["gates"] == "ok"
                    if coh_min is not None:     # round 24: the frequency coherence as a constraint
                        passed = passed and np.isfinite(o["coh"]) and o["coh"] >= coh_min
                    rows.append((passed, d, pu, en, m_, dmp))
                    print(f"  damp {dmp[0]:3.1f}/{dmp[1]:3.0f} push {pu:3.1f} end {en:4.2f} ms {m_:3.0f} "
                          f"{'PASS' if passed else 'fail':4s} {line(o)}  d {d:.2f}", flush=True)
    ok = sorted(r for r in rows if r[0])
    print(f"  base passes: {base['reg_ok'] and base['gates'] == 'ok'}, d {distance(base, t):.2f}", flush=True)
    if ok:
        p_, d_, pu, en, m_, dmp = ok[0]
        print(f"  -> best passing point: damp {dmp} push {pu} end {en} ms {m_} (d {d_:.2f})", flush=True)
    else:
        print("  -> no point passes every gate and the regime", flush=True)


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    if argv[0] == "regime":
        import tb_probe as TP
        F.NEIGH = True
        env = F._env()
        takes = env[3].refs("trombone", log=lambda *a: None)
        cell = F.Cell(env, takes, argv[2])
        o = point(env, cell, argv[1], TP.parse(argv[3:]))
        print(f"{argv[2]} {line(o)}", flush=True)
        return 0
    kv = {a.split("=")[0]: [float(x) for x in a.split("=")[1].split(",")] for a in argv[2:] if "=" in a}
    search(argv[0], argv[1], kv.get("push", [2.5]), kv.get("end", [0.56]), kv.get("ms", [80.0]),
           kv.get("damp", [6.0, 50.0]), kv.get("delay", [40.0])[0], kv.get("damp_f"), kv.get("damp_ms"),
           kv.get("coh_min", [None])[0])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
