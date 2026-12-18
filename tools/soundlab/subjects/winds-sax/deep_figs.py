"""The deep analysis's figures and its ranked table (`deep.py figures|table <out>`).

Every figure is written to <out>/figs/*.png; the table to <out>/ranked-<model>.txt and
<out>/ranked.json. The references are pooled **per set** first (each set's median), so a set
with many takes does not outvote the others, and a difference counts as *consistent* only when
the model lies outside the range of the sets' medians (MODELLING.md M7: every number with its
selection).
"""
import json
from collections import defaultdict
from pathlib import Path

import numpy as np

import deep

REF_SETS = deep.ALTO + deep.TENOR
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
]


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
    if cmd == "table":
        return table(out)
    import deep_plots
    deep_plots.all_figures(out)
    return table(out)
