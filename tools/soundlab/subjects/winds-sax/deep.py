"""The deep analysis of the saxophone: every reading of `partials`, `cycles`, `transients` and
the pitch-synchronous noise split, on matched real notes and on the models (W0's baselines and
the new modal model, `modal_sax.py`), for `docs/winds/analysis.md`.

    python -I deep.py refs <out>                  # measure the matched references (cached)
    python -I deep.py models <out> [--models stk,cyclone,modal:v3] [--shard i/n]   # render and measure
    python -I deep.py index <out> --models modal:v9     # a model's index from its caches (after shards)
    python -I deep.py figures <out>               # the PNGs (deep_figs.py)
    python -I deep.py table <out>                 # the ranked differences as text
    python -I deep.py calibrate <out> --from modal:v5 [--to vN]   # the radiation's calibration, partial levels (v6)
    python -I deep.py calibrate-ex <out> --from modal:v8 --to v9  # the same in the ear's domain (v9)
    python -I deep.py calibrate-ex <out> --from modal:v11 --to v12 --per-class  # and per dynamic class
    python -I deep.py calibrate-ex <out> --from modal:v45 --to v46 --per-class --pp-own --hold alto:224,tenor:178
    python -I deep.py calibrate-ex <out> --from modal:v47 --to v48lo --per-class --pp-own --min-pairs 3 \
        --notes tenor:46+50,alto:56+61 --hold alto:224,tenor:178   # a register's curve (round 17)
    python -I deep.py tilt <out> --from modal:v4        # the per-dynamic tilt and colour law (v5)
    python -I deep.py steps|vibrato <out>               # every model step side by side; the vibrato
    python -I deep.py audit <out>                       # the octave-aware check on every render measured

<out> is F:/projects/winds-analysis by default; nothing here is written to the repository.
Every measurement is cached in <out>/cache/<name>.json (delete it to measure again).

**The matched set** (`TARGETS`): six alto and six tenor notes over the range, each with every
reference take the catalogue has at that note (Iowa anechoic alto, TinySOL, Weresax, Good-sounds
alto; VCSL, SaxTimbre, Good-sounds tenor), every dynamic and articulation; the models at the
same notes at pp, mf and ff, 2.5 s held. Lengths: the readings are made on each note's own
steady window, so a longer take does not weigh more; levels are read re the note's own
fundamental or total, so loudness does not enter (the listening pairs are matched to -23 LUFS
separately, `listen.py`).
"""
import hashlib
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))

from soundlab import audio, psync, partials, cycles, transients, notes, core  # noqa: E402
from soundlab.features import Note, f_psync  # noqa: E402
from soundlab.subject import expand  # noqa: E402

SR = 48000
OUT = Path("F:/projects/winds-analysis")
ALTO = ("iowa-alto-1997", "tinysol-alto", "weresax-alto", "gs-alto-raul")
TENOR = ("vcsl-tenor-brett", "saxtimbre-tenor", "gs-tenor-raul")
TARGETS = {"alto": (56, 61, 66, 68, 73, 78), "tenor": (46, 50, 55, 60, 65, 70)}
DYNS = ("pp", "mf", "ff")


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def jl(v):
    """JSON-able."""
    if isinstance(v, dict):
        return {str(k): jl(u) for k, u in v.items()}
    if isinstance(v, (list, tuple)):
        return [jl(u) for u in v]
    if isinstance(v, np.ndarray):
        return [jl(u) for u in v.tolist()]
    if isinstance(v, (np.floating, float)):
        return None if not np.isfinite(v) else round(float(v), 5)
    if isinstance(v, (np.integer,)):
        return int(v)
    return v


def windows(x, sr):
    """(t_on, t_end, steady a, b, sustain a, b): the steady window is the lab's (at most
    1.6 s); the sustain is everything from 0.25 s after the onset to 0.2 s before the end,
    for the slow fluctuations."""
    _, _, t_on, t_end, _ = notes.onset_end(x, sr)
    a, b = notes.steady_window(x, sr, t_on, t_end)
    sa, sb = t_on + 0.25, t_end - 0.2
    if sb - sa < b - a:
        sa, sb = a, b
    return t_on, t_end, a, b, sa, sb


def welch_db(v, fs, nper):
    from scipy import signal
    f, p = signal.welch(v - np.mean(v), fs, nperseg=min(nper, len(v)))
    return f, 10 * np.log10(p + 1e-20)


def measure(x, midi, sr=SR):
    """Every reading of one note (mono, sr), as a JSON-able dict."""
    x = np.asarray(x, float)
    x = x / (np.max(np.abs(x)) or 1.0)
    f = midi_hz(midi)
    t_on, t_end, a, b, sa, sb = windows(x, sr)
    sp = psync.split(x, sr, f_range=(f * 2 ** (-5 / 12), f * 2 ** (5 / 12)))
    tr = partials.tracks(x, sr, sp=sp, kmax=40, f_hi=12000.0)
    out = {"midi": midi, "f_med": tr["f_med"], "cents": 1200 * np.log2(tr["f_med"] / f),
           "t_on": t_on, "t_end": t_end, "steady": [a, b], "sustain": [sa, sb], "bw": tr["bw"]}
    lv, snr = partials.levels(tr, a, b)
    out["level_db"], out["snr_db"] = lv, snr
    tot = 10 * np.log10(np.sum(10 ** (lv / 10)))
    out["rel_total_db"] = lv - tot
    br = partials.brightness(tr, a, b)
    out["bright"] = {k: br[k] for k in ("slope", "centroid", "odd_even", "law", "law_r")}
    fl = partials.fluct(tr, sa, sb)
    out["fluct"] = {"bands": partials.MOD_BANDS, "am_db": fl["am_db"][:12], "fm_cents": fl["fm_cents"][:12]}
    for what in ("am", "fm"):
        c = partials.coherence(tr, sa, sb, what=what)
        out["coh_" + what] = None if c is None else {"r_med": c["r_med"], "pc1": c["pc1"], "ks": c["ks"]}
    sv = partials.spectral_vibrato(tr, sa, sb)
    out["sv"] = None if sv is None else {k: sv[k] for k in ("rate", "fm_cents", "slope", "r", "am_db")}
    rp = partials.relphase_stability(tr, a, b)
    out["relphase"] = {"mean": rp["mean"], "spread": rp["spread"]}
    shp = partials.period_shape(tr, a, b)
    out["shape"] = {"wave": shp["wave"][::4], "crest": shp["crest"]}
    out["cycles"] = cycles.jitter_shimmer(x, sr, sp, a, b)
    at = transients.attack(tr, x, sr, a, b)
    out["attack"] = at
    rl = transients.release(tr, a, b)
    out["release"] = rl
    if rl:
        hs = 10 * np.log10(np.mean(x[int(a * sr):int(b * sr)] ** 2))
        fall = rl["t_release"] + rl["t_rel_ms"] / 1000 if np.isfinite(rl["t_rel_ms"]) else None
        out["room"] = transients.room(x, sr, rl["t_release"], hs, fall)
    n = Note(x[:, None], sr, "sustained", (f / 1.5, f * 1.5), nominal=midi)
    try:
        out["noise"] = f_psync(n)
    except (ValueError, IndexError):
        out["noise"] = {}
    # the residual's third-octave spectrum over the steady window re the harmonic power
    s = slice(int(a * sr), int(b * sr))
    fc, pr = core.band_powers(sp["r"][s], sr, per_oct=3, fc_lo=100.0, fc_hi=16000.0)
    hp = np.mean(sp["h"][s] ** 2)
    out["noise_spec"] = {"fc": fc, "db": 10 * np.log10(np.maximum(pr, 1e-30) / hp)}
    # time courses, for the figures: partials 1-10 re steady (2 ms), the pitch (5 ms)
    ref = transients.steady_ref(tr, a, b)
    sel = (tr["t"] >= t_on - 0.05) & (tr["t"] < t_on + 0.45)
    K = min(10, tr["K"])
    out["onset_db"] = {"t": tr["t"][sel][::2] - t_on,
                       "db": 20 * np.log10(np.maximum(tr["a"][:K, sel][:, ::2], 1e-9) / ref[:K, None])}
    if rl:
        sel = (tr["t"] >= rl["t_release"] - 0.05) & (tr["t"] < rl["t_release"] + 0.35)
        out["release_db"] = {"t": tr["t"][sel][::2] - rl["t_release"],
                             "db": 20 * np.log10(np.maximum(tr["a"][:K, sel][:, ::2], 1e-9) / ref[:K, None])}
    ss = (tr["t"] >= sa) & (tr["t"] < sb)
    cents = 1200 * np.log2(tr["f"][ss] / tr["f_med"])          # the carrier: robust on a weak fundamental
    Lt = 10 * np.log10(np.sum(tr["a"][:, ss] ** 2, axis=0) + 1e-30)
    fs = 1.0 / (tr["t"][1] - tr["t"][0])
    fq, pc = welch_db(cents, fs, int(2 * fs))
    _, pl = welch_db(Lt, fs, int(2 * fs))
    keep = fq <= 40
    out["psd"] = {"f": fq[keep], "cents": pc[keep], "level": pl[keep]}
    out["pitch_trace"] = {"t": tr["t"][::5], "cents": 1200 * np.log2(tr["f"][::5] / tr["f_med"])}
    out["psi_trace"] = {"t": tr["t"][ss][::10], "psi": tr["psi"][1:6, ss][:, ::10]}
    return jl(out)


def catalogue():
    return json.loads((HERE / "references.json").read_text(encoding="utf-8"))


def ref_root():
    return Path(expand("$SOUNDLAB_REFS"))


def matched():
    """[(group, midi, ref entry)] for every target note."""
    out = []
    for r in catalogue():
        for g, insts in (("alto", ALTO), ("tenor", TENOR)):
            if r["inst"] in insts and r["note"] in TARGETS[g]:
                out.append((g, r["note"], r))
    return out


def cached(out, key, fn):
    p = Path(out) / "cache" / (key + ".json")
    if p.exists():
        return json.loads(p.read_text(encoding="utf-8"))
    p.parent.mkdir(parents=True, exist_ok=True)
    try:
        m = fn()
    except (ValueError, IndexError, np.linalg.LinAlgError) as e:
        m = {"error": str(e)}
    p.write_text(json.dumps(m), encoding="utf-8")
    return m


def ref_key(r):
    return "ref-" + hashlib.sha256(r["path"].encode()).hexdigest()[:12]


def measure_refs(out, log=print):
    rows = []
    root = ref_root()
    for g, midi, r in matched():
        def fn(r=r, midi=midi):
            x, _ = audio.read(root / r["path"], SR, channels=1)
            return measure(x[:, 0], midi)
        m = cached(out, ref_key(r), fn)
        rows.append({"group": g, "midi": midi, "set": r["inst"], "dyn": r["dyn"], "art": r["art"],
                     "path": r["path"], "key": ref_key(r), "ok": "error" not in m})
        log(f"  {g} {midi} {r['inst']} {r['dyn']} {r['art']}: {'ok' if 'error' not in m else m['error']}")
    (Path(out) / "refs.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
    return rows


def renderer(name):
    """name -> fn(midi, dyn, dur) -> (y, info). 'stk', 'cyclone' (W0's baselines) or
    'modal:<version>' (modal_sax.py)."""
    import baselines
    if name in baselines.MODELS:
        return baselines.MODELS[name]
    if name.startswith("modal"):
        import modal_sax
        vib = name.endswith("+vib")
        name = name.replace("+vib", "")
        ver = name.split(":", 1)[1] if ":" in name else modal_sax.LATEST
        return lambda midi, dyn, dur, tune=True, inst="alto", release_s=None, aire_db=None: modal_sax.render(
            midi, dyn, dur, version=ver, tune=tune, inst=inst, vib=vib, release_s=release_s, aire_db=aire_db)
    raise KeyError(name)


def release_s(x, sr=SR, to_db=40.0):
    """How long a take takes to let go: seconds from its last 20 ms frame (5 ms hop) within
    1 dB of the steady level to its first under -`to_db` dB (nan if it never gets there). The
    player's, like the held length: `listen.py` gives it to v13's release curve."""
    x = np.asarray(x, float)
    h = int(0.02 * sr)
    e = np.array([np.mean(x[i:i + h] ** 2) for i in range(0, len(x) - h, h // 4)]) + 1e-20
    L = 10 * np.log10(e)
    t = np.arange(len(L)) * (h // 4) / sr
    _, _, a, b, *_ = windows(x / (np.max(np.abs(x)) or 1.0), sr)
    s = (t >= a) & (t < b)
    Ls = 10 * np.log10(np.mean(e[s]))
    late = np.nonzero((L >= Ls - 1.0) & (t > a))[0]
    if not len(late):
        return float("nan")
    i = late[-1]
    j = np.nonzero(L[i:] < Ls - to_db)[0]
    return float(t[i + j[0]] - t[i]) if len(j) else float("nan")


def model_notes(model):
    if model.endswith("+vib"):        # against Iowa's anechoic vibrato takes: alto, ff
        return [("alto", m, "ff") for m in TARGETS["alto"]]
    out = []
    for g, ms in TARGETS.items():
        for m in ms:
            for d in (DYNS if model != "cyclone" else ("mf",)):
                out.append((g, m, d))
    return out


def measure_models(out, models, log=print, shard=None):
    """Render and measure; `shard` = (i, n) does every n-th note from the i-th (several
    processes at once; `index` then writes the model's index from the caches)."""
    rows = []
    wav = Path(out) / "renders"
    wav.mkdir(parents=True, exist_ok=True)
    for model in models:
        fn = renderer(model)
        for j, (g, midi, dyn) in enumerate(model_notes(model)):
            if shard and j % shard[1] != shard[0]:
                continue
            tag = f"{model.replace(':', '-')}-{g}-{midi}-{dyn}"
            p = wav / f"{tag}.wav"

            def go(midi=midi, dyn=dyn, p=p, g=g):
                y, info = fn(midi, dyn, 2.5) if g == "alto" or not model.startswith("modal") else \
                    fn(midi, dyn, 2.5, inst="tenor")
                y = np.asarray(y, float)
                audio.write(p, (0.5 * y / (np.max(np.abs(y)) or 1.0))[:, None], SR)
                m = measure(y, midi)
                m["info"] = jl({k: v for k, v in info.items() if not isinstance(v, (np.ndarray, list))})
                from soundlab import octave
                ok, f0, oe = octave.sounds_at(y, SR, midi_hz(midi))
                m["octave"] = {"sounds": ok, "shs_f0": round(f0, 2), "odd_even_db": round(oe, 2)}
                return m
            m = cached(out, "model-" + tag, go)
            rows.append({"group": g, "midi": midi, "set": model, "dyn": dyn,
                         "art": "model-vib" if model.endswith("+vib") else "model",
                         "key": "model-" + tag, "ok": "error" not in m, "wav": str(p)})
            log(f"  {tag}: {'ok' if 'error' not in m else m['error']}")
    if not shard:
        for model in models:     # one index per model: several models can be measured at once
            write_index(out, model)
    return rows


def write_index(out, model):
    """models-<model>.json from the caches of every note the model plays."""
    rows = []
    for g, midi, dyn in model_notes(model):
        tag = f"{model.replace(':', '-')}-{g}-{midi}-{dyn}"
        c = Path(out) / "cache" / f"model-{tag}.json"
        if c.exists():
            m = json.loads(c.read_text(encoding="utf-8"))
            rows.append({"group": g, "midi": midi, "set": model, "dyn": dyn,
                         "art": "model-vib" if model.endswith("+vib") else "model",
                         "key": "model-" + tag, "ok": "error" not in m, "wav": str(Path(out) / "renders" / f"{tag}.wav")})
    (Path(out) / f"models-{model.replace(':', '-')}.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
    return rows


def sounds(m):
    """Whether a model's render sounds its note: the render's own verdict (tuned, periodic,
    its fundamental present) and the octave-aware one (`audit`, or v8's render info). A render
    that does not is not that note and is left out of every comparison (analysis 7.1: v6-v7's
    alto 56 and tenor 50 played the octave and had been measured as the note)."""
    inf = m.get("info") or {}
    oc = m.get("octave") or {}
    return bool(inf.get("ok", True)) and bool(oc.get("sounds", inf.get("sounds_at_note", True)))


def load_all(out, keep_failed=False):
    """[(row, measurement)] of every reference and model measured; model renders that do not
    sound their note are left out unless keep_failed."""
    rows = []
    for p in [Path(out) / "refs.json"] + sorted(Path(out).glob("models-*.json")):
        if p.exists():
            rows += json.loads(p.read_text(encoding="utf-8"))
    res = []
    for r in rows:
        c = Path(out) / "cache" / (r["key"] + ".json")
        if r["ok"] and c.exists():
            m = json.loads(c.read_text(encoding="utf-8"))
            if keep_failed or r["key"].startswith("ref-") or sounds(m):
                res.append((r, m))
    return res


def audit(out, log=print):
    """The octave-aware check (`soundlab.octave.sounds_at`) on every model render already
    measured, written into its cache entry as `octave`; prints the ones that fail."""
    from soundlab import octave
    for p in sorted(Path(out).glob("models-*.json")):
        for r in json.loads(p.read_text(encoding="utf-8")):
            c = Path(out) / "cache" / (r["key"] + ".json")
            if not c.exists() or not r.get("wav") or not Path(r["wav"]).exists():
                continue
            m = json.loads(c.read_text(encoding="utf-8"))
            y, _ = audio.read(r["wav"], SR, channels=1)
            ok, f0, oe = octave.sounds_at(y[:, 0], SR, midi_hz(r["midi"]))
            m["octave"] = {"sounds": ok, "shs_f0": round(f0, 2), "odd_even_db": round(oe, 2)}
            c.write_text(json.dumps(m), encoding="utf-8")
            if not sounds(m):
                log(f"  {r['key']}: shs {f0:.1f} Hz, odd/even {oe:+.1f} dB, render ok {(m.get('info') or {}).get('ok')}")


def envelope(rows, sel, edges):
    """The median partial level re the note's total per band of partial frequency, each set's
    (or model's) takes pooled first, then the median across sets."""
    from collections import defaultdict
    per = defaultdict(lambda: defaultdict(list))
    for r, m in rows:
        if not sel(r):
            continue
        lv = np.array([np.nan if v is None else v for v in m["rel_total_db"]], float)
        snr = np.array([np.nan if v is None else v for v in m["snr_db"]], float)
        fk = m["f_med"] * np.arange(1, len(lv) + 1)
        for f, l, q in zip(fk, lv, snr):
            j = np.searchsorted(edges, f) - 1
            if np.isfinite(l) and q > 10 and 0 <= j < len(edges) - 1:
                per[r["set"]][j].append(l)
    out = np.full(len(edges) - 1, np.nan)
    for j in range(len(edges) - 1):
        vals = [np.median(d[j]) for d in per.values() if d.get(j)]
        if vals:
            out[j] = np.median(vals)
    return out


# the sets the model's colour is calibrated on (WINDS_CAL_SETS=a,b,...; default all): the rest
# are then a held-out judge (deep_figs.py, WINDS_REF_SETS)
CAL_SETS = tuple(os.environ["WINDS_CAL_SETS"].split(",")) if os.environ.get("WINDS_CAL_SETS") else ALTO + TENOR


def calibrate(out, model, to=True):
    """modal_sax_eq.json: per instrument, the references' envelope (mf and loud takes) less the
    model's at the same notes and dynamics, per third of an octave of partial frequency,
    smoothed over three bands, held flat beyond the data, clipped to +-18 dB. It is added to
    whatever correction the measured model already had (so a second pass refines the first)."""
    import modal_sax
    rows = load_all(out)
    edges = 2 ** np.arange(np.log2(100), np.log2(12000), 1 / 3)
    fc = np.sqrt(edges[:-1] * edges[1:])
    src = modal_sax.eq_file(modal_sax.params(model.split(":", 1)[1])["eq"] or True)
    old = json.loads(src.read_text(encoding="utf-8")) if src.exists() else {}
    res = {}
    for g in ("alto", "tenor"):
        cls = ("mf", "f", "ff")
        ref = envelope(rows, lambda r: r["group"] == g and r["set"] in CAL_SETS and r["dyn"] in cls, edges)
        mod = envelope(rows, lambda r: r["group"] == g and r["set"] == model and r["dyn"] in cls, edges)
        d = ref - mod
        ok = np.isfinite(d)
        if ok.sum() < 3:
            continue
        idx = np.nonzero(ok)[0]
        d = np.interp(np.arange(len(d)), idx, d[ok])
        # beyond the data (alto: under its lowest fundamental) the edge's value fades to 0 dB over
        # an octave: held flat, the first calibration lifted everything under 200 Hz by 16 dB and
        # with it the air before the tone (+13.7 dB against the references)
        j = np.arange(len(d))
        far = np.maximum(idx[0] - j, j - idx[-1]).clip(0)
        d = d * np.clip(1.0 - far / 3.0, 0.0, 1.0)
        d = np.convolve(np.pad(d, 1, mode="edge"), np.ones(3) / 3, mode="valid")
        prev = np.interp(np.log2(fc), np.log2(old[g]["fc"]), old[g]["db"]) if g in old else 0.0
        res[g] = {"fc": [round(float(v), 2) for v in fc], "db": [round(float(v), 2) for v in np.clip(d + prev, -18, 18)],
                  "from": model}
        print(g, " ".join(f"{f:.0f}:{v:+.1f}" for f, v in zip(fc, res[g]["db"])))
    modal_sax.eq_file(to).write_text(json.dumps(res, indent=1), encoding="utf-8")


def exc_pattern(x, fc):
    """The note's excitation pattern (`soundlab.percept`, played at -23 LUFS) summed per third
    of an octave around each fc, re its total (dB): what reaches the ear, partials and what
    lies between them, weighted by the ear's transfer."""
    from soundlab import percept, loudness
    x = np.asarray(x, float)
    x = x * 10 ** ((-23.0 - loudness.lufs(x, SR)) / 20)
    _, _, a, b, *_ = windows(x / np.max(np.abs(x)), SR)
    st = percept.steady(x, SR, a, b)
    E = 10 ** (st["E_db"] / 10)
    E = E / E.sum()
    return np.array([10 * np.log10(E[(st["fc"] >= f * 2 ** (-1 / 6)) & (st["fc"] < f * 2 ** (1 / 6))].sum() + 1e-12)
                     for f in fc])


def calibrate_excitation(out, model, to, per_class=False, min_pairs=8, pp_own=False, pp_min=5, hold=None,
                         notes=None):
    """The radiation's calibration in the ear's domain (v9): per instrument, minus the median
    over the calibration sets (CAL_SETS) of each set's median (model - take) excitation
    difference per third of an octave, every take at the model's note and dynamic class, the
    renders that do not sound their note left out; smoothed over three bands, added to the
    curve the model already had, clipped to +-18 dB. (The partial-level calibration, v6's,
    asked for +2 dB above 450 Hz where the ear's domain on every set, held-out ones included,
    read the model 4-7 dB loud at 800 Hz and 1.5-4 dB short at 315-630: analysis 7.3.)

    per_class (v12): a curve per dynamic class as well (soft pp/p, mid mf, loud f/ff), the same
    median over the sets of the class's pairs, where the class has `min_pairs` pairs or more;
    v8 read the alto's soft renders 6-12 dB brighter at 1-4 kHz than its mid and loud ones
    against the same sets, which one pooled curve cannot answer (analysis 7.7).

    pp_own (v14): pp is its own class, matched only against pp takes (TinySOL's alto, SaxTimbre's
    tenor), with `pp_min` pairs (5: one pp set per instrument). The soft class had pooled
    TinySOL's pp with Weresax's p, and the two sat on either side of the model: TinySOL pp
    12-19 dB darker than v12 from 1.26 to 8 kHz, Weresax p 6-19 dB brighter (analysis 8.2).

    hold (round 15, MODELLING M75): {inst: Hz}; under the band nearest Hz the change is that band's,
    pooled and per class, so a curve held there (v41's tenor under 178 Hz) stays as it was shaped,
    and bands under every calibration note's fundamental (the alto's under 224 Hz) take no fitted
    number of their own.

    notes (round 17): {inst: set of MIDI}: fit on those calibration notes alone (a register's curve,
    `register_eq`)."""
    import modal_sax
    from collections import defaultdict
    edges = 2 ** np.arange(np.log2(100), np.log2(12000), 1 / 3)
    fc = np.sqrt(edges[:-1] * edges[1:])
    dc = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}
    root = ref_root()

    def cl(dyn):
        return "pp" if pp_own and dyn == "pp" else dc[dyn]

    def pat(key, load):
        p = Path(out) / "cache" / f"ex3-{key}.json"
        if p.exists():
            return np.array(json.loads(p.read_text(encoding="utf-8")))
        v = exc_pattern(load(), fc)
        p.write_text(json.dumps(v.tolist()), encoding="utf-8")
        return v
    refs = defaultdict(list)
    for g, midi, r in matched():
        if r["art"] != "vib" and r["inst"] in CAL_SETS:
            refs[(g, midi, cl(r["dyn"]))].append((r["inst"], pat(ref_key(r), lambda r=r: audio.read(
                root / r["path"], SR, channels=1)[0][:, 0])))
    src = modal_sax.eq_file(modal_sax.params(model.split(":", 1)[1])["eq"] or True)
    old = json.loads(src.read_text(encoding="utf-8")) if src.exists() else {}
    rows = json.loads((Path(out) / f"models-{model.replace(':', '-')}.json").read_text(encoding="utf-8"))
    res = {}

    def curve(per, prev):
        d = -np.median([np.median(np.array(v), axis=0) for v in per.values()], axis=0)
        d = np.convolve(np.pad(d, 1, mode="edge"), np.ones(3) / 3, mode="valid")
        return d, np.clip(d + prev, -18, 18)
    for g in ("alto", "tenor"):
        per = defaultdict(list)
        cls = defaultdict(lambda: defaultdict(list))
        for r in rows:
            if r["group"] != g or (notes and g in notes and r["midi"] not in notes[g]):
                continue
            m = json.loads((Path(out) / "cache" / (r["key"] + ".json")).read_text(encoding="utf-8"))
            if not sounds(m):
                continue
            v = pat(r["key"], lambda r=r: audio.read(r["wav"], SR, channels=1)[0][:, 0])
            for inst, rv in refs.get((g, r["midi"], cl(r["dyn"])), []):
                per[inst].append(v - rv)
                cls[cl(r["dyn"])][inst].append(v - rv)
        if not per:
            continue
        prev = np.interp(np.log2(fc), np.log2(old[g]["fc"]), old[g]["db"]) if g in old else 0.0
        d, db = curve(per, prev)
        res[g] = {"fc": [round(float(v), 2) for v in fc], "db": [round(float(v), 2) for v in db],
                  "from": model, "domain": "excitation", "sets": sorted(per)}
        print(g, "change", " ".join(f"{f:.0f}:{v:+.1f}" for f, v in zip(fc, d)))
        if per_class:
            res[g]["by_class"], res[g]["pairs"] = {}, {}
            for c, pc in sorted(cls.items()):
                n = sum(len(v) for v in pc.values())
                res[g]["pairs"][c] = n
                if n < (pp_min if c == "pp" else min_pairs):
                    print(g, c, f"{n} pairs: the pooled curve")
                    continue
                # a file that already has the class's curve (a second pass) moves that one
                # (pp's own falls back to the soft curve the model played it with)
                obc = old.get(g, {}).get("by_class") or {}
                oc = c if c in obc else ("soft" if c == "pp" and "soft" in obc else None)
                pc_prev = np.interp(np.log2(fc), np.log2(old[g]["fc"]), obc[oc]) if oc else prev
                dc_, dbc = curve(pc, pc_prev)
                res[g]["by_class"][c] = [round(float(v), 2) for v in dbc]
                print(g, c, f"{n} pairs, change", " ".join(f"{f:.0f}:{v:+.1f}" for f, v in zip(fc, dc_)))
    for g, hz in (hold or {}).items():
        k = int(np.argmin(np.abs(np.array(res[g]["fc"]) - hz)))

        def held(o, n):
            ch = n[k] - o[k]
            return [round(o[i] + ch, 2) if i < k else n[i] for i in range(len(n))]
        o_db = np.interp(np.log2(fc), np.log2(old[g]["fc"]), old[g]["db"]).tolist()
        res[g]["db"] = held(o_db, res[g]["db"])
        obc = old[g].get("by_class") or {}
        for c, cur in (res[g].get("by_class") or {}).items():
            oc = c if c in obc else ("soft" if c == "pp" and "soft" in obc else None)
            o_c = np.interp(np.log2(fc), np.log2(old[g]["fc"]), obc[oc]).tolist() if oc else o_db
            res[g]["by_class"][c] = held(o_c, cur)
        res[g]["hold"] = f"the change under {res[g]['fc'][k]:.0f} Hz held at that band's (M75)"
        print(g, f"held under {res[g]['fc'][k]:.0f} Hz")
    modal_sax.eq_file(to).write_text(json.dumps(res, indent=1), encoding="utf-8")


def tilt_report(out, model):
    """What the per-dynamic tilt (modal_sax's `tilt`, dB an octave) should change by: per
    instrument and dynamic, the median over notes of (the calibration sets' per-set median slope
    - the model's slope), and the same for the within-note colour law (dB above 1.5 kHz per dB
    under it). Printed; the values are copied into modal_sax.py by hand (the model's file stays
    plain constants)."""
    rows = load_all(out)
    for g in ("alto", "tenor"):
        for dyn in ("pp", "mf", "ff"):
            cls = {"pp": ("pp", "p"), "mf": ("mf",), "ff": ("f", "ff")}[dyn]
            ds, dl = [], []
            for midi in TARGETS[g]:
                def per_set(key):
                    by = {}
                    for r, m in rows:
                        if r["group"] == g and r["midi"] == midi and r["set"] in CAL_SETS and r["dyn"] in cls \
                                and r["art"] != "vib" and m.get("bright"):
                            v = m["bright"].get(key)
                            if v is not None and np.isfinite(v):
                                by.setdefault(r["set"], []).append(v)
                    return [float(np.median(v)) for v in by.values()]
                mods = [m for r, m in rows if r["set"] == model and r["group"] == g and r["midi"] == midi
                        and r["dyn"] == dyn and m.get("bright")]
                if not mods:
                    continue
                rs = per_set("slope")
                if rs and mods[0]["bright"].get("slope") is not None:
                    ds.append(float(np.median(rs)) - mods[0]["bright"]["slope"])
                rl = per_set("law")
                ml = mods[0]["bright"].get("law")
                if rl and ml is not None and np.isfinite(ml):
                    dl.append((float(np.median(rl)), ml))
            law = (f"law ref {np.median([a for a, _ in dl]):.2f} model {np.median([b for _, b in dl]):.2f}"
                   if dl else "law -")
            print(f"{g:5s} {dyn:2s} slope ref-model {np.median(ds) if ds else np.nan:+6.2f} dB/oct "
                  f"(n {len(ds)}, spread {np.ptp(ds) if ds else np.nan:.1f})  {law}")


def main(argv):
    out = Path(argv[1]) if len(argv) > 1 and not argv[1].startswith("--") else OUT
    if argv and argv[0] == "refs":
        measure_refs(out)
        return 0
    if argv and argv[0] == "models":
        models = ("stk", "cyclone")
        if "--models" in argv:
            models = tuple(argv[argv.index("--models") + 1].split(","))
        sh = None
        if "--shard" in argv:
            i, n = argv[argv.index("--shard") + 1].split("/")
            sh = (int(i), int(n))
        measure_models(out, models, shard=sh)
        return 0
    if argv and argv[0] == "index":
        for m in argv[argv.index("--models") + 1].split(","):
            print(m, len(write_index(out, m)), "notes")
        return 0
    if argv and argv[0] == "audit":
        audit(out)
        return 0
    if argv and argv[0] == "calibrate-ex":
        calibrate_excitation(out, argv[argv.index("--from") + 1], argv[argv.index("--to") + 1],
                             per_class="--per-class" in argv, pp_own="--pp-own" in argv,
                             hold={k: float(v) for k, v in (h.split(":") for h in
                                   argv[argv.index("--hold") + 1].split(","))} if "--hold" in argv else None,
                             min_pairs=int(argv[argv.index("--min-pairs") + 1]) if "--min-pairs" in argv else 8,
                             notes={k: {int(x) for x in v.split("+")} for k, v in (h.split(":") for h in
                                    argv[argv.index("--notes") + 1].split(","))} if "--notes" in argv else None)
        return 0
    if argv and argv[0] == "calibrate":
        calibrate(out, argv[argv.index("--from") + 1], argv[argv.index("--to") + 1] if "--to" in argv else True)
        return 0
    if argv and argv[0] == "tilt":
        tilt_report(out, argv[argv.index("--from") + 1])
        return 0
    if argv and argv[0] in ("figures", "table", "vibrato", "steps"):
        import deep_figs
        return deep_figs.main(argv[0], out)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
