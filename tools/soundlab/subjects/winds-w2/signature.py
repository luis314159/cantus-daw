"""Each family's signature on W2's references, against the design study's claims
(`research/instruments-next/winds-design.md` 1.2-1.5), for `docs/winds/w2.md` section 2.

    python -I signature.py measure [--only clarinet]     # every catalogued note (cached)
    python -I signature.py tables [--out <file>]         # the tables, as markdown

One light reading per note (`sig`), on its steady window (`soundlab.notes`), each pinned in
`tests/test_w2.py` on a synthetic note of known answer (MODELLING M1):

- `h`: harmonics 1-20, each re the sum of all (dB), from a 4x zero-padded Hann spectrum's peak
  within 3 % of k f0;
- `odd_even`: partials 1, 3, 5, 7 re 2, 4, 6, 8 (dB; `soundlab.octave`'s definition), and
  `even_dip`: the mean over k = 2, 4, 6 of L_k less the mean of its odd neighbours (dB): the
  hollowness without h1's weight;
- `centroid` (Hz, harmonics 1-20 by power) and `slope` (dB an octave, a line through h1-h12 in
  log2 k);
- `peak_hz`: the frequency of the strongest partial above the first (a fixed formant keeps it
  in place while the note moves);
- `air`: the floor between the partials per band (0.2-1, 1-2, 2-4, 4-8 kHz) re all the partials
  (`battery.air_band`, round 4's AIR reading), and `between` the pooled 0.2-8 kHz one;
- the motion (`motion`): partial tracks every 10 ms; the pitch's and each partial's movement at
  3-9 Hz (the vibrato band) after a 0.4 s moving mean; `vib_rate` the pitch's strongest line at
  3-9 Hz; `am_h1`, `am_up` (median over h3-h8) in dB rms, `fm_cents` rms;
- the attack (`battery.attack_shape`): the peak over the steady level within 150 ms of -20 dB,
  and the -20 to -1 dB time; and `hi_lag_ms`: how much later the band above 5.5 f0 reaches -10 dB
  of its own steady level than the band under 2.5 f0 (the brass's late upper partials);
- `lufs_raw`: the steady part's loudness as recorded (the takes are not normalised), for the
  brightening against level where a set kept its gain across dynamics.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
from soundlab import battery, loudness  # noqa: E402
from soundlab.notes import onset_end, steady_window  # noqa: E402

SR = C.SR
NH = 20


def harm_levels(x, sr, f0, a, b, nh=NH):
    seg = x[int(a * sr):int(b * sr)]
    n = 4 * len(seg)
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n)) ** 2
    fr = np.fft.rfftfreq(n, 1 / sr)
    lv = []
    for k in range(1, nh + 1):
        sel = np.abs(fr - k * f0) <= 0.03 * k * f0
        lv.append(S[sel].max() if sel.any() and k * f0 < min(sr / 2 - 500, 16000) else np.nan)
    lv = np.array(lv)
    tot = np.nansum(lv)
    return 10 * np.log10(lv / tot)


def spectral(h, f0):
    p = 10 ** (h / 10)
    k = np.arange(1, len(h) + 1)
    ok = np.isfinite(p)
    cen = float(np.sum(k[ok] * f0 * p[ok]) / np.sum(p[ok]))
    odd = np.nansum(p[[0, 2, 4, 6]])
    even = np.nansum(p[[1, 3, 5, 7]])
    dips = [h[j] - 0.5 * (h[j - 1] + h[j + 1]) for j in (1, 3, 5) if np.isfinite(h[j - 1:j + 2]).all()]
    kk = slice(0, 12)
    sel = np.isfinite(h[kk])
    slope = float(np.polyfit(np.log2(k[kk][sel]), h[kk][sel], 1)[0]) if sel.sum() >= 4 else np.nan
    j = 1 + int(np.nanargmax(h[1:])) if np.isfinite(h[1:]).any() else 0
    return {"centroid": cen, "odd_even": float(10 * np.log10(odd / max(even, 1e-30))),
            "even_dip": float(np.mean(dips)) if dips else np.nan, "slope": slope,
            "peak_k": j + 1, "peak_hz": float((j + 1) * f0)}


def motion(x, sr, f0, a, b, n=2048, hop=480):
    """The vibrato band's motion (3-9 Hz) of the pitch and of each partial, over [a, b)."""
    w, N = np.hanning(n), 4 * n
    fr = np.fft.rfftfreq(N, 1 / sr)
    F, H = [], []
    for s0 in range(int(a * sr), int(b * sr) - n, hop):
        S = np.abs(np.fft.rfft(x[s0:s0 + n] * w, N))
        est = []
        for k in range(1, 4):
            sel = np.abs(fr - k * f0) <= 0.04 * k * f0
            i = np.flatnonzero(sel)[np.argmax(S[sel])]
            est.append((fr[i] / k, S[i]))
        f = sum(e * m for e, m in est) / max(sum(m for _, m in est), 1e-30)
        F.append(f)
        H.append([20 * np.log10(S[np.abs(fr - k * f) <= 0.025 * k * f + 3].max() + 1e-12) if k * f < sr / 2 - 500 else np.nan
                  for k in range(1, 9)])
    if len(F) < 60:
        return {}
    F, H = np.array(F), np.array(H)
    fs = sr / hop
    k = int(0.4 * fs)

    def band(v):
        v = v - np.convolve(np.r_[np.full(k, v[0]), v, np.full(k, v[-1])], np.ones(k) / k, "same")[k:-k]
        return v
    cents = band(1200 * np.log2(F / np.median(F)))
    sp = np.abs(np.fft.rfft(cents * np.hanning(len(cents)), 8 * len(cents)))
    ff = np.fft.rfftfreq(8 * len(cents), 1 / fs)
    sel = (ff >= 3) & (ff <= 9)
    rate = float(ff[sel][np.argmax(sp[sel])])
    am = [float(np.std(band(H[:, j]))) if np.isfinite(H[:, j]).all() else np.nan for j in range(8)]
    up = [am[j] for j in range(2, 8) if np.isfinite(am[j])]
    return {"fm_cents": float(np.std(cents)), "vib_rate": rate, "am_h1": am[0],
            "am_up": float(np.median(up)) if up else np.nan, "am": am}


def hi_lag(x, sr, f0, t_on, a, b):
    """ms the band over 5.5 f0 takes beyond the band under 2.5 f0 to reach -10 dB of steady."""
    from scipy import signal
    if 5.5 * f0 > 0.45 * sr:
        return np.nan
    lo = signal.sosfiltfilt(signal.butter(4, 2.5 * f0, fs=sr, output="sos"), x)
    hi = signal.sosfiltfilt(signal.butter(4, min(5.5 * f0, 0.45 * sr), btype="high", fs=sr, output="sos"), x)
    h = int(0.001 * sr)
    out = []
    for y in (lo, hi):
        e = np.sqrt(np.convolve(y ** 2, np.ones(2 * h) / (2 * h), "same"))
        st = np.sqrt(np.mean(y[int(a * sr):int(b * sr)] ** 2))
        i0 = max(int((t_on - 0.05) * sr), 0)
        k = np.flatnonzero(e[i0:int((t_on + 0.6) * sr)] >= st * 10 ** (-10 / 20))
        out.append(k[0] / sr * 1000 if len(k) else np.nan)
    return float(out[1] - out[0])


def sig(x, f0):
    x = np.asarray(x, float)
    raw = x.copy()
    x = x / (np.max(np.abs(x)) or 1.0)
    _, _, t_on, t_end, _ = onset_end(x, SR)
    a, b = steady_window(x, SR, t_on, t_end)
    h = harm_levels(x, SR, f0, a, b)
    out = {"h": h, **spectral(h, f0), "t_on": t_on, "dur": t_end - t_on}
    for lo, hi in battery.AIR_BANDS:
        out[f"air_{lo}"] = battery.air_band(x, SR, f0, a, b, lo, hi)
    out["between"] = battery.between_db(x, SR, f0, a, b)
    out.update(motion(x, SR, f0, a, b))
    pk, t = battery.attack_shape(x, SR, t_on, a, b)
    out["atk_peak"], out["atk_ms"] = pk, t
    out["hi_lag_ms"] = hi_lag(x, SR, f0, t_on, a, b)
    seg = raw[int(a * SR):int(b * SR)]
    out["lufs_raw"] = float(loudness.lufs(np.tile(seg, max(1, int(np.ceil(0.8 * SR / len(seg))))), SR))
    return out


def key(e):
    import hashlib
    return "sig-" + hashlib.sha256((e["path"] + str(e.get("seg"))).encode()).hexdigest()[:14]


def measure(only=None, log=print):
    cat = [e for e in C.catalogue() if not only or e["instrument"] in only]
    rows = []
    for i, e in enumerate(cat):
        m = C.cached(key(e), lambda e=e: sig(C.read(e), C.midi_hz(e["note"]) * 2 ** (e["cents"] / 1200)), sub="sig")
        rows.append((e, m))
        if i % 50 == 0:
            log(f"  {i}/{len(cat)} {e['instrument']} {e['inst']} {e['note']} {e['dyn']}")
    return rows


def load(only=None):
    out = []
    for e in C.catalogue():
        if only and e["instrument"] not in only:
            continue
        p = C.OUT / "sig" / (key(e) + ".json")
        if p.exists():
            m = json.loads(p.read_text(encoding="utf-8"))
            if "error" not in m:
                out.append((e, m))
    return out


def med(v):
    v = [u for u in v if u is not None and np.isfinite(u)]
    return float(np.median(v)) if v else np.nan


def iqr(v):
    v = [u for u in v if u is not None and np.isfinite(u)]
    return (float(np.percentile(v, 25)), float(np.percentile(v, 75))) if len(v) >= 2 else (np.nan, np.nan)


def f(v, d=1):
    return "-" if v is None or not np.isfinite(v) else f"{v:.{d}f}"


REG_CL = (("chalumeau 50-64", 50, 64), ("throat 65-68", 65, 68), ("clarion 69-82", 69, 82), ("altissimo 83+", 83, 120))


def register_rows(rows, regs):
    out = []
    for name, lo, hi in regs:
        out.append((name, [(e, m) for e, m in rows if lo <= e["note"] <= hi]))
    return out


def by_set_class(rows):
    acc = defaultdict(list)
    for e, m in rows:
        acc[(e["inst"], C.DCLASS.get(e["dyn"], "mid"))].append((e, m))
    return acc


def t_clarinet(rows):
    L = ["### Clarinet: odd against even partials by register",
         "",
         "odd/even = partials 1, 3, 5, 7 re 2, 4, 6, 8 (dB); even dip = h2, h4, h6 each re the mean of its odd "
         "neighbours (dB, negative: the even ones are missing). Median over the notes (n), per set and dynamic class.",
         "",
         "| register | set | class | n | odd/even dB | even dip dB | h2 re h1 dB | h3 re h1 dB |",
         "|---|---|---|---|---|---|---|---|"]
    for name, rr in register_rows(rows, REG_CL):
        for (s, c), items in sorted(by_set_class(rr).items(), key=lambda kv: (kv[0][0], ("soft", "mid", "loud").index(kv[0][1]))):
            L.append(f"| {name} | {s} | {c} | {len(items)} | {f(med([m['odd_even'] for _, m in items]))} | "
                     f"{f(med([m['even_dip'] for _, m in items]))} | {f(med([m['h'][1] - m['h'][0] for _, m in items]))} | "
                     f"{f(med([m['h'][2] - m['h'][0] for _, m in items]))} |")
    return L


def envelope(items, edges):
    """The median partial level re the note's total per band of partial frequency (each note
    gives its partials; the median over notes per band)."""
    acc = defaultdict(list)
    for e, m in items:
        f0 = C.midi_hz(e["note"])
        for k, v in enumerate(m["h"], 1):
            if v is None or not np.isfinite(v):
                continue
            b = np.searchsorted(edges, k * f0) - 1
            if 0 <= b < len(edges) - 1:
                acc[b].append(v)
    return [med(acc.get(b, [])) for b in range(len(edges) - 1)]


def formants(env, fc, min_prom=2.0):
    """The envelope's local maxima over their neighbours (dB) within one band either side."""
    out = []
    for i in range(1, len(env) - 1):
        if np.isfinite(env[i - 1:i + 2]).all() and env[i] >= env[i - 1] and env[i] >= env[i + 1]:
            lo = min(env[max(0, i - 3):i])
            hi = min(env[i + 1:i + 4])
            prom = env[i] - max(lo, hi)
            if prom >= min_prom:
                out.append((fc[i], env[i], prom))
    return out


def t_formants(rows_by_inst):
    edges = 2 ** np.arange(np.log2(100), np.log2(8000), 1 / 6)
    fc = np.sqrt(edges[:-1] * edges[1:])
    L = ["### The double reeds' formants (and the others' for contrast)",
         "",
         "The median partial level re the note's total per sixth of an octave of partial frequency, over every note "
         "of the set at mf (TinySOL, Iowa) or as played (Good-sounds); a formant is a local maximum standing 2 dB or more "
         "over the envelope within half an octave either side. And the strongest partial above the first: where a fixed "
         "formant rules it, its frequency stays put while the note moves (its spread across the notes is small in Hz and "
         "its harmonic number falls).",
         "",
         "| instrument | set | notes | maxima: Hz (dB re total, prominence dB) | strongest partial >= 2: median Hz [IQR] | its number at the bottom / top third of the range |",
         "|---|---|---|---|---|---|"]
    for inst, rows in rows_by_inst.items():
        for s in sorted({e["inst"] for e, _ in rows}):
            items = [(e, m) for e, m in rows if e["inst"] == s and e["dyn"] in ("mf", "f") and e["note"] < C.INSTRUMENTS[inst]["hi"] - 5]
            if len(items) < 6:
                continue
            env = envelope(items, edges)
            fm = formants(np.array(env), fc)
            pk = [m["peak_hz"] for _, m in items]
            q = iqr(pk)
            notes = sorted(e["note"] for e, _ in items)
            lo_t, hi_t = np.percentile(notes, 33), np.percentile(notes, 67)
            k_lo = med([m["peak_k"] for e, m in items if e["note"] <= lo_t])
            k_hi = med([m["peak_k"] for e, m in items if e["note"] >= hi_t])
            L.append(f"| {inst} | {s} | {len(items)} | " + ", ".join(f"{x:.0f} ({y:.0f}, {p:.0f})" for x, y, p in fm[:4]) +
                     f" | {f(med(pk), 0)} [{f(q[0], 0)}-{f(q[1], 0)}] | {f(k_lo, 0)} / {f(k_hi, 0)} |")
    return L


def t_air(rows_by_inst):
    L = ["### Breath: the floor between the partials, per band, every instrument",
         "",
         "dB re all the partials (`battery.air_band`, round 4's AIR reading); median per set and dynamic class. The flute's "
         "share should stand out; Iowa's anechoic chamber has the lowest room noise, TinySOL and Good-sounds are studios.",
         "",
         "| instrument | set | class | n | 0.2-1 kHz | 1-2 kHz | 2-4 kHz | 4-8 kHz | pooled 0.2-8 kHz (between) |",
         "|---|---|---|---|---|---|---|---|---|"]
    for inst, rows in rows_by_inst.items():
        for (s, c), items in sorted(by_set_class(rows).items(), key=lambda kv: (kv[0][0], ("soft", "mid", "loud").index(kv[0][1]))):
            L.append(f"| {inst} | {s} | {c} | {len(items)} | " + " | ".join(f(med([m.get(f'air_{lo}') for _, m in items])) for lo in (200, 1000, 2000, 4000))
                     + f" | {f(med([m['between'] for _, m in items]))} |")
    return L


def t_vibrato(rows):
    L = ["### The flute's vibrato: amplitude of the upper partials or pitch?",
         "",
         "The 3-9 Hz band (after a 0.4 s moving mean): the pitch's movement (cents rms), the first partial's level "
         "(dB rms) and the median of partials 3-8 (dB rms); the rate is the pitch's strongest line at 3-9 Hz. Per set "
         "and articulation (Iowa's vibrato runs at mf; Good-sounds' flutist as she plays; the non-vibrato takes as the control).",
         "",
         "| set | art | class | n | rate Hz | pitch cents rms | h1 dB rms | h3-8 dB rms | h3-8 over h1 |",
         "|---|---|---|---|---|---|---|---|---|"]
    acc = defaultdict(list)
    for e, m in rows:
        acc[(e["inst"], e["art"], C.DCLASS.get(e["dyn"], "mid"))].append(m)
    for (s, a, c), ms in sorted(acc.items()):
        L.append(f"| {s} | {a} | {c} | {len(ms)} | {f(med([m.get('vib_rate') for m in ms]), 2)} | {f(med([m.get('fm_cents') for m in ms]), 1)} | "
                 f"{f(med([m.get('am_h1') for m in ms]), 2)} | {f(med([m.get('am_up') for m in ms]), 2)} | "
                 f"{f(med([m.get('am_up', np.nan) / max(m.get('am_h1', np.nan), 1e-3) for m in ms]), 1)} |")
    return L


def ladder(rows):
    """Per (set, note) with pp and ff: (log2 centroid ff / pp, lufs_raw ff - pp, slope change)."""
    acc = defaultdict(dict)
    for e, m in rows:
        if e["dyn"] in ("pp", "ff", "p", "f") and e["art"].startswith(("nonvib", "plain")):
            acc[(e["inst"], e["note"])].setdefault("lo" if e["dyn"] in ("pp", "p") else "hi", []).append(m)
    out = {}
    for k, d in acc.items():
        if "lo" in d and "hi" in d:
            lo, hi = d["lo"][0], d["hi"][0]
            out[k] = (np.log2(hi["centroid"] / lo["centroid"]), hi["lufs_raw"] - lo["lufs_raw"], hi["slope"] - lo["slope"])
    return out


def t_dynamics(rows_by_inst):
    L = ["### The brightening with dynamics (the brass's signature, every instrument for contrast)",
         "",
         "Per note with a soft (pp/p) and a loud (ff/f) take in one set: the centroid's rise (octaves), the recorded "
         "level's rise (dB, meaningful only where the set kept its gain: the column says whether the median rise is "
         "over 10 dB), the harmonic slope's change (dB an octave), and the centroid's rise per 10 dB of level. Medians.",
         "",
         "| instrument | set | notes | centroid rise, oct | level rise, dB | slope change, dB/oct | oct per 10 dB |",
         "|---|---|---|---|---|---|---|"]
    for inst, rows in rows_by_inst.items():
        lad = ladder(rows)
        for s in sorted({k[0] for k in lad}):
            v = [x for k, x in lad.items() if k[0] == s]
            lvl = med([x[1] for x in v])
            per = med([10 * x[0] / x[1] for x in v if x[1] > 3]) if lvl > 10 else np.nan
            L.append(f"| {inst} | {s} | {len(v)} | {f(med([x[0] for x in v]), 2)} | {f(lvl)} | {f(med([x[2] for x in v]))} | {f(per, 2)} |")
    return L


def t_attack(rows_by_inst):
    L = ["### The attack by family and dynamic",
         "",
         "The peak over the steady level within 150 ms of -20 dB (dB), the -20 to -1 dB time (ms), and how much later "
         "the band over 5.5 f0 reaches -10 dB of its steady level than the band under 2.5 f0 (ms; the brass's upper "
         "partials arrive late). Medians [IQR] per instrument and class, every set pooled (TinySOL's and Iowa's takes "
         "are separate notes, each tongued).",
         "",
         "| instrument | class | n | peak dB | -20 to -1 dB, ms | high band's lag, ms |",
         "|---|---|---|---|---|---|"]
    for inst, rows in rows_by_inst.items():
        acc = defaultdict(list)
        for e, m in rows:
            acc[C.DCLASS.get(e["dyn"], "mid")].append(m)
        for c in ("soft", "mid", "loud"):
            ms = acc.get(c, [])
            if not ms:
                continue
            q1, q2, q3 = (iqr([m.get(k) for m in ms]) for k in ("atk_peak", "atk_ms", "hi_lag_ms"))
            L.append(f"| {inst} | {c} | {len(ms)} | {f(med([m.get('atk_peak') for m in ms]))} [{f(q1[0])}, {f(q1[1])}] | "
                     f"{f(med([m.get('atk_ms') for m in ms]), 0)} [{f(q2[0], 0)}, {f(q2[1], 0)}] | "
                     f"{f(med([m.get('hi_lag_ms') for m in ms]), 0)} [{f(q3[0], 0)}, {f(q3[1], 0)}] |")
    return L


def tables(out=None):
    by = {inst: load((inst,)) for inst in C.ORDER}
    by = {k: v for k, v in by.items() if v}
    L = []
    if "clarinet" in by:
        L += t_clarinet(by["clarinet"]) + [""]
    L += t_formants({k: by[k] for k in by}) + [""]
    L += t_air(by) + [""]
    if "flute" in by:
        L += t_vibrato(by["flute"]) + [""]
    L += t_dynamics(by) + [""]
    L += t_attack(by) + [""]
    txt = "\n".join(L) + "\n"
    (Path(out) if out else C.OUT / "signature-tables.md").write_text(txt, encoding="utf-8")
    return txt


def main(argv):
    only = tuple(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    if argv and argv[0] == "measure":
        measure(only)
        return 0
    if argv and argv[0] == "tables":
        print(tables(argv[argv.index("--out") + 1] if "--out" in argv else None))
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
