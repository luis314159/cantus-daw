"""The deep analysis's figures and its ranked table (`deep.py figures|table <out>`).

Every figure is written to <out>/figs/*.png; the table to <out>/ranked-<model>.txt and
<out>/ranked.json. The references are pooled **per set** first (each set's median), so a set
with many takes does not outvote the others, and a difference counts as *consistent* only when
the model lies outside the range of the sets' medians (MODELLING.md M7: every number with its
selection).
"""
import json
import os
from collections import defaultdict
from pathlib import Path

import numpy as np

import deep

# WINDS_REF_SETS=a,b,... measures the model against those sets only (the held-out check: the
# model's EQ calibrated on the other sets; the null stays every set's), its tables written with the suffix WINDS_TAG
REF_SETS = tuple(os.environ["WINDS_REF_SETS"].split(",")) if os.environ.get("WINDS_REF_SETS") else deep.ALTO + deep.TENOR
TAG = os.environ.get("WINDS_TAG", "")
ALL_SETS = deep.ALTO + deep.TENOR      # the null (real against real) always uses every set
COL = {"iowa-alto-1997": "#1f77b4", "tinysol-alto": "#2ca02c", "weresax-alto": "#17becf", "gs-alto-raul": "#9467bd",
       "vcsl-tenor-brett": "#8c564b", "saxtimbre-tenor": "#bcbd22", "gs-tenor-raul": "#e377c2",
       "stk": "#d62728", "cyclone": "#7f7f7f"}
MODEL_COLS = ("#ff7f0e", "#000000", "#d62728")


def colour(s):
    if s in COL:
        return COL[s]
    return "#ff7f0e" if s.startswith("modal") else "#444444"


def get(m, path):
    v = m
    for p in path:
        try:
            v = v[p]
        except (KeyError, IndexError, TypeError):
            return np.nan
    return np.nan if v is None else v


def nmed(vals):
    a = np.array([v for v in vals if v is not None and np.isfinite(v)], float)
    return float(np.median(a)) if len(a) else np.nan


def fl_med(m, what, band, k0=0, k1=12):
    rows = (m.get("fluct") or {}).get(what) or []
    return nmed([r[band] for r in rows[k0:k1] if r])


# the features of the ranked table: (key, label, unit, reader, room-sensitive)
FEATURES = [
    ("slope", "harmonic slope", "dB/oct", lambda m: get(m, ["bright", "slope"]), False),
    ("centroid", "harmonic centroid", "Hz", lambda m: get(m, ["bright", "centroid"]), False),
    ("odd_even", "odd/even partials", "dB", lambda m: get(m, ["bright", "odd_even"]), False),
    ("law", "colour law within the note", "dB/dB", lambda m: get(m, ["bright", "law"]), False),
    ("coh_am", "level coherence across partials", "r", lambda m: get(m, ["coh_am", "r_med"]), True),
    ("coh_fm", "frequency coherence across partials", "r", lambda m: get(m, ["coh_fm", "r_med"]), False),
    ("am_slow", "level wander 0.5-3 Hz", "dB rms", lambda m: fl_med(m, "am_db", 0), False),
    ("am_mid", "level flutter 3-8 Hz", "dB rms", lambda m: fl_med(m, "am_db", 1), False),
    ("am_fast", "level flutter 8-20 Hz", "dB rms", lambda m: fl_med(m, "am_db", 2), False),
    ("fm_slow", "pitch wander 0.5-3 Hz", "cents rms", lambda m: fl_med(m, "fm_cents", 0, 0, 1), False),
    ("fm_fast", "pitch flutter 8-20 Hz", "cents rms", lambda m: fl_med(m, "fm_cents", 2, 0, 1), False),
    ("jitter", "jitter", "%", lambda m: get(m, ["cycles", "jitter_pct"]), False),
    ("shimmer", "shimmer", "dB", lambda m: get(m, ["cycles", "shimmer_db"]), False),
    ("phase_spread", "waveform-shape churn", "rad", lambda m: nmed((m.get("relphase") or {}).get("spread", [np.nan])[1:6]), True),
    ("crest", "period crest factor", "", lambda m: get(m, ["shape", "crest"]), True),
    ("rise", "fundamental rise 10-90 %", "ms", lambda m: get(m, ["attack", "t_h1_10_90"]), False),
    ("build", "partials 2-5 after the fundamental", "ms", lambda m: nmed((m.get("attack") or {}).get("t20", [np.nan])[1:5]), False),
    ("air", "breath before the tone", "dB", lambda m: get(m, ["attack", "air_db"]), False),
    ("glide", "pitch 20 ms into the note", "cents", lambda m: get(m, ["attack", "glide", "20"]), False),
    ("decay", "release decay, partials 1-4", "dB/s", lambda m: nmed(((m.get("release") or {}).get("decay_db_s") or [np.nan])[:4]), True),
    ("nhr", "noise to harmonics", "dB", lambda m: get(m, ["noise", "nhr_db"]), False),
    ("locked", "noise locked to the period", "share", lambda m: get(m, ["noise", "locked_share"]), False),
    ("noise_hi", "noise 2-8 kHz re harmonics", "dB", lambda m: noise_band(m, 2000, 8000), False),
    ("psd_pitch_slow", "pitch wander power 0.5-2 Hz", "dB re 1 cent^2/Hz", lambda m: psd_band(m, "cents", 0.5, 2.0), False),
    ("psd_pitch_fast", "pitch flutter power 10-30 Hz", "dB re 1 cent^2/Hz", lambda m: psd_band(m, "cents", 10.0, 30.0), False),
    ("psd_level_slow", "level wander power 0.5-2 Hz", "dB re 1 dB^2/Hz", lambda m: psd_band(m, "level", 0.5, 2.0), False),
    ("psd_level_fast", "level flutter power 10-30 Hz", "dB re 1 dB^2/Hz", lambda m: psd_band(m, "level", 10.0, 30.0), False),
    ("psd_level_peak", "level's strongest periodic peak 3-9 Hz", "dB over its neighbours", lambda m: psd_peak(m, "level"), False),
]


def psd_band(m, what, lo, hi):
    ps = m.get("psd")
    if not ps:
        return np.nan
    f, v = np.array(ps["f"], float), np.array(ps[what], float)
    sel = (f >= lo) & (f <= hi) & np.isfinite(v)
    return float(10 * np.log10(np.mean(10 ** (v[sel] / 10)))) if sel.any() else np.nan


def psd_peak(m, what):
    """How far the strongest line of 3-9 Hz stands over a line fitted to 2-12 Hz: a periodic
    wobble (STK's breath vibrato) reads high, a 1/f wander low. Vibrato takes read high too:
    `paired` compares like with like (the models play without vibrato; the vib takes are left
    out of this one)."""
    ps = m.get("psd")
    if not ps:
        return np.nan
    f, v = np.array(ps["f"], float), np.array(ps[what], float)
    b = (f >= 2) & (f <= 12) & np.isfinite(v)
    if b.sum() < 5:
        return np.nan
    # over a line fitted in log frequency (a 1/f wander's spectrum falls steeply: its slope is
    # not a peak)
    c = np.polyfit(np.log(f[b]), v[b], 1)
    a = (f >= 3) & (f <= 9) & np.isfinite(v)
    return float(np.max(v[a] - np.polyval(c, np.log(f[a]))))


def noise_band(m, lo, hi):
    ns = m.get("noise_spec")
    if not ns:
        return np.nan
    fc, db = np.array(ns["fc"], float), np.array(ns["db"], float)
    sel = (fc >= lo) & (fc <= hi)
    return float(10 * np.log10(np.sum(10 ** (db[sel] / 10)))) if sel.any() else np.nan


def attack_usable(r, m):
    """SaxTimbre's long tones start inside the note (every partial at once, 1 ms after the
    first sound): their attack readings are left out."""
    return not r["set"].startswith("saxtimbre")


def per_set(rows, key, reader):
    """{(group, set): median of reader over the set's takes} (models: over their notes)."""
    acc = defaultdict(list)
    for r, m in rows:
        if key in ("rise", "build", "air", "glide") and not attack_usable(r, m):
            continue
        acc[(r["group"], r["set"])].append(reader(m))
    return {k: nmed(v) for k, v in acc.items()}


def ranked(rows, model):
    """The ranked differences of one model against the reference sets."""
    out = []
    for key, label, unit, reader, room in FEATURES:
        ps = per_set(rows, key, reader)
        refs = [v for (g, s), v in ps.items() if s in REF_SETS and np.isfinite(v)]
        mod = nmed([v for (g, s), v in ps.items() if s == model])
        if len(refs) < 2 or not np.isfinite(mod):
            continue
        lo, hi, med = min(refs), max(refs), float(np.median(refs))
        spread = max(hi - lo, 1e-9)
        outside = mod < lo or mod > hi
        dist = (lo - mod if mod < lo else mod - hi if mod > hi else 0.0) / spread
        out.append({"key": key, "label": label, "unit": unit, "ref_median": med, "ref_lo": lo, "ref_hi": hi,
                    "model": mod, "outside": outside, "excess": dist, "room_sensitive": room})
    out.sort(key=lambda d: -d["excess"])
    return out


def table(out):
    rows = deep.load_all(out)
    models = sorted({r["set"] for r, _ in rows if r["art"] == "model"})
    allr = {}
    for model in models:
        rk = ranked(rows, model)
        allr[model] = rk
        lines = [f"{model}: the differences, largest first (excess = distance outside the sets' range / that range)",
                 f"{'feature':40s} {'refs (lo..hi, median)':>30s} {'model':>9s} {'excess':>7s}"]
        for d in rk:
            lines.append(f"{d['label'] + ' (' + d['unit'] + ')':40s} {d['ref_lo']:9.2f}..{d['ref_hi']:<9.2f} {d['ref_median']:9.2f} "
                         f"{d['model']:9.2f} {d['excess']:7.2f}{'  room?' if d['room_sensitive'] else ''}")
        (Path(out) / f"ranked-{model.replace(':', '-')}.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
        print("\n".join(lines[:14]))
    (Path(out) / "ranked.json").write_text(json.dumps(allr, indent=1), encoding="utf-8")
    return 0


def main(cmd, out):
    if cmd == "vibrato":
        vibrato_table(out)
        return 0
    if cmd == "steps":
        steps_table(out)
        return 0
    if cmd == "table":
        table(out)
        return table2(out)
    import deep_plots
    deep_plots.all_figures(out)
    table(out)
    return table2(out)


DCLASS = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}


def paired(rows, model):
    """The matched comparison (the ranking the analysis reports). For every feature:
    - the **null**: |difference| between two reference takes of *different sets* (horns,
      players, rooms) at the same note and dynamic class (soft pp/p, mid mf, loud f/ff);
    - the **model**: model - reference at the same note and class, for every reference take;
    - `ratio` = median |model - ref| / median |ref - ref|: over 1, the model is further from a
      real horn than two real horns are from each other; `consistency` the share of pairs whose
      difference has the median's sign (1: always the same way).
    Plus the dynamic law across a ladder: log2(centroid loud / soft) and slope loud - soft per
    (set, note) with both classes, against the model's."""
    by = defaultdict(list)
    for r, m in rows:
        by[(r["group"], r["midi"], DCLASS.get(r["dyn"], "mid"))].append((r, m))
    out = []
    for key, label, unit, reader, room in FEATURES:
        rr, mr = [], []
        for k, items in by.items():
            refs = [(r, reader(m)) for r, m in items if r["set"] in ALL_SETS
                    and not (key == "psd_level_peak" and r["art"] == "vib")]
            if key in ("rise", "build", "air", "glide"):
                refs = [(r, v) for r, v in refs if attack_usable(r, None)]
            refs = [(r, v) for r, v in refs if np.isfinite(v)]
            mods = [reader(m) for r, m in items if r["set"] == model]
            mods = [v for v in mods if np.isfinite(v)]
            for i in range(len(refs)):
                for j in range(i + 1, len(refs)):
                    if refs[i][0]["set"] != refs[j][0]["set"]:
                        rr.append(abs(refs[i][1] - refs[j][1]))
            for v in mods:
                for r, w in refs:
                    if r["set"] in REF_SETS:      # the judges (all sets, or the held-out ones)
                        mr.append(v - w)
        if len(rr) < 3 or len(mr) < 3:
            continue
        mr = np.array(mr)
        med = float(np.median(mr))
        out.append({"key": key, "label": label, "unit": unit, "null": float(np.median(rr)),
                    "diff": med, "absdiff": float(np.median(np.abs(mr))),
                    "ratio": float(np.median(np.abs(mr)) / max(np.median(rr), 1e-9)),
                    "consistency": float(np.mean(np.sign(mr) == np.sign(med))) if med != 0 else 0.5,
                    "pairs": int(len(mr)), "null_pairs": int(len(rr)), "room_sensitive": room})
    out += dynamic_law(rows, model)
    out.sort(key=lambda d: -d["ratio"])
    return out


def dynamic_law(rows, model):
    """log2(centroid loud / soft) and harmonic slope loud - soft, per (set, note)."""
    def ladder(sel):
        acc = defaultdict(dict)
        for r, m in rows:
            if sel(r):
                c = DCLASS.get(r["dyn"])
                acc[(r["set"], r["group"], r["midi"])].setdefault(c, []).append(m)
        res = {}
        for k, d in acc.items():
            if "soft" in d and "loud" in d:
                cs = nmed([get(m, ["bright", "centroid"]) for m in d["soft"]])
                cl = nmed([get(m, ["bright", "centroid"]) for m in d["loud"]])
                ss = nmed([get(m, ["bright", "slope"]) for m in d["soft"]])
                sl = nmed([get(m, ["bright", "slope"]) for m in d["loud"]])
                res[k] = (np.log2(cl / cs) if cs > 0 and cl > 0 else np.nan, sl - ss)
        return res
    refs = ladder(lambda r: r["set"] in REF_SETS)
    mods = ladder(lambda r: r["set"] == model)
    out = []
    for i, (key, label, unit) in enumerate((("law_centroid", "brightening soft to loud", "octaves of centroid"),
                                            ("law_slope", "slope change soft to loud", "dB/oct"))):
        rv = [v[i] for v in refs.values() if np.isfinite(v[i])]
        mv = [v[i] for v in mods.values() if np.isfinite(v[i])]
        if len(rv) < 3 or not mv:
            continue
        rr = [abs(a - b) for j, a in enumerate(rv) for b in rv[j + 1:]]
        mr = np.array([a - b for a in mv for b in rv])
        med = float(np.median(mr))
        out.append({"key": key, "label": label, "unit": unit, "null": float(np.median(rr)), "diff": med,
                    "absdiff": float(np.median(np.abs(mr))), "ratio": float(np.median(np.abs(mr)) / max(np.median(rr), 1e-9)),
                    "consistency": float(np.mean(np.sign(mr) == np.sign(med))), "pairs": int(len(mr)),
                    "null_pairs": len(rr), "room_sensitive": False, "ref_median": float(np.median(rv)),
                    "model_median": float(np.median(mv))})
    return out


def table2(out):
    rows = deep.load_all(out)
    models = sorted({r["set"] for r, _ in rows if r["art"] == "model"})
    allr = {}
    for model in models:
        rk = paired(rows, model)
        allr[model] = rk
        lines = [f"{model}: matched differences, largest first. ratio = median |model - ref| / median |ref - ref|",
                 "(two real horns at the same note and dynamic class); cons = share of pairs with the median's sign",
                 f"{'feature':44s} {'ref-ref':>8s} {'model-ref':>10s} {'ratio':>6s} {'cons':>5s} {'pairs':>6s}"]
        for d in rk:
            lines.append(f"{d['label'] + ' (' + d['unit'] + ')':44s} {d['null']:8.3f} {d['diff']:+10.3f} {d['ratio']:6.2f} "
                         f"{d['consistency']:5.2f} {d['pairs']:6d}{'  room?' if d['room_sensitive'] else ''}")
        (Path(out) / f"matched-{model.replace(':', '-')}{TAG}.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
        print("\n".join(lines[:16]))
    (Path(out) / f"matched{TAG}.json").write_text(json.dumps(allr, indent=1), encoding="utf-8")
    return 0


def vibrato_table(out):
    """The spectral vibrato against Iowa's anechoic vibrato takes (alto ff), note by note: the
    rate and pitch depth, the fundamental's AM, the median AM of partials 2-8, the share of
    partials 2-8 falling as the pitch rises, and the correlation of the slope pattern (dB per
    cent by partial) with Iowa's at the same note."""
    rows = deep.load_all(out)
    iowa = {r["midi"]: m for r, m in rows if r["set"] == "iowa-alto-1997" and r["art"] == "vib" and m.get("sv")}
    sets = sorted({r["set"] for r, _ in rows if r["art"] == "model-vib"})

    def arr(v):
        return np.array([np.nan if q is None else q for q in v], float)

    lines = ["the spectral vibrato against Iowa's anechoic vibrato takes (alto ff)",
             f"{'who':22s} {'note':>4s} {'rate':>5s} {'cents':>6s} {'h1 AM':>6s} {'h2-8 AM':>8s} {'falling':>8s} {'r vs Iowa':>9s}"]
    summary = {}
    for who in ["iowa-alto-1997"] + sets:
        acc = []
        for midi in sorted(iowa):
            if who == "iowa-alto-1997":
                m = iowa[midi]
            else:
                ms = [mm for r, mm in rows if r["set"] == who and r["midi"] == midi and r["dyn"] == "ff"]
                m = ms[0] if ms else None
            if not m:
                continue
            sv = m.get("sv")
            if not sv:
                lines.append(f"{who:22s} {midi:4d}   (the pitch does not move: no vibrato to read)")
                continue
            sl, am = arr(sv["slope"]), arr(sv["am_db"])
            ref = arr(iowa[midi]["sv"]["slope"])
            k = slice(1, 8)
            ok = np.isfinite(sl[k]) & np.isfinite(ref[k])
            rc = float(np.corrcoef(sl[k][ok], ref[k][ok])[0, 1]) if ok.sum() >= 3 else np.nan
            fall = float(np.mean(sl[k][np.isfinite(sl[k])] < 0)) if np.isfinite(sl[k]).any() else np.nan
            row = (sv["rate"], sv["fm_cents"], am[0], float(np.nanmedian(am[k])), fall, rc)
            acc.append(row)
            lines.append(f"{who:22s} {midi:4d} {row[0]:5.2f} {row[1]:6.1f} {row[2]:6.2f} {row[3]:8.2f} {row[4]:8.2f} {row[5]:9.2f}")
        if acc:
            summary[who] = [float(np.nanmedian([a[i] for a in acc])) for i in range(6)]
    lines.append("medians: rate, cents, h1 AM dB, h2-8 AM dB, share falling, r vs Iowa")
    for who, v in summary.items():
        lines.append(f"{who:22s} " + " ".join(f"{x:7.2f}" for x in v))
    (Path(out) / "vibrato.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines[-1 - len(summary):]))
    return summary


def steps_table(out):
    """Every feature's ratio (model distance / real-real null) and signed difference, one column
    per model, in STK's ranking order: the model's steps side by side (steps.txt)."""
    d = json.loads((Path(out) / f"matched{TAG}.json").read_text(encoding="utf-8"))
    order = ["stk", "cyclone"] + sorted((k for k in d if k.startswith("modal")),
                                        key=lambda k: (int("".join(c for c in k.split("+")[0] if c.isdigit()) or 0), k))
    order = [k for k in order if k in d]
    base = {r["key"]: r for r in d.get("stk", [])}
    keys = sorted(base, key=lambda k: -base[k]["ratio"]) + sorted({r["key"] for m in order for r in d[m]} - set(base))
    lab = {r["key"]: r["label"] + " (" + r["unit"] + ")" for m in order for r in d[m]}
    lines = [f"ratio = median |model - real| / median |real - real| ({'held-out sets ' + ','.join(REF_SETS) if TAG else 'all sets'}); "
             "signed median difference in brackets",
             f"{'feature':46s}" + "".join(f"{m.replace('modal:', ''):>16s}" for m in order)]
    for k in keys:
        row = f"{lab.get(k, k)[:46]:46s}"
        for m in order:
            r = next((r for r in d[m] if r["key"] == k), None)
            row += f"{r['ratio']:7.2f} ({r['diff']:+7.2f})" if r else f"{'-':>16s}"
        lines.append(row)
    over = {m: sum(1 for r in d[m] if r["ratio"] > 1.5) for m in order}
    med = {m: float(np.median([r["ratio"] for r in d[m]])) for m in order}
    lines.append(f"{'features with ratio over 1.5':46s}" + "".join(f"{over[m]:>16d}" for m in order))
    lines.append(f"{'median ratio':46s}" + "".join(f"{med[m]:>16.2f}" for m in order))
    (Path(out) / f"steps{TAG}.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
