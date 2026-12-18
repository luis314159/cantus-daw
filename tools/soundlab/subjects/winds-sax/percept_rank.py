"""What tells a model apart from the real note, weighed by what a listener hears
(`docs/winds/analysis.md` 7.2): on the listening pairs (`listen.PAIRS`), each clip at -23 LUFS
through `soundlab.percept`, every perceptual reading of the model against the pair's real take
and against the other real takes at the same note and dynamic class (the null: two real horns),
each difference in just-noticeable differences (`percept.JND`).

    python -I percept_rank.py <out> [--models v7,v8] [--folders 01,04,05,07]

<out>/percept-<model>.txt: per note, per reading: the real take's value, the model's, the
difference in JNDs, and the median difference between two real horns in JNDs; then the ranking
over the notes: `excess` = the model's JNDs - the null's, median over the notes (over 0: the
model is further from the take than another real horn is, by that many JNDs).
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))

import deep  # noqa: E402
import listen  # noqa: E402
from soundlab import audio, loudness, percept as P  # noqa: E402

SR = 48000
REGIONS = (("fund", None, None), ("body 250-700 Hz", 250.0, 700.0), ("low-mid 0.7-1.5 kHz", 700.0, 1500.0),
           ("upper-mid 1.5-3 kHz", 1500.0, 3000.0), ("presence 3-5 kHz", 3000.0, 5000.0),
           ("top 5-12 kHz", 5000.0, 12000.0))
AIR_FLOOR = -60.0
DCLASS = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}


def readings(x, midi):
    """Every perceptual reading of one note (mono, SR), played at -23 LUFS."""
    x = np.asarray(x, float)
    x = x * 10 ** ((-23.0 - loudness.lufs(x, SR)) / 20)
    f0 = deep.midi_hz(midi)
    t_on, t_end, a, b, sa, sb = deep.windows(x / np.max(np.abs(x)), SR)
    st = P.steady(x, SR, a, b)
    E = 10 ** (st["E_db"] / 10)
    tot = np.sum(E)
    out = {"sharp": P.sharpness(st), "N": st["N"]}
    for name, lo, hi in REGIONS:
        if lo is None:
            lo, hi = f0 * 2 ** (-0.25), f0 * 2 ** 0.25
        sel = (st["fc"] >= lo) & (st["fc"] < hi)
        out["E:" + name] = float(10 * np.log10(np.sum(E[sel]) / tot))
    tc = P.timecourse(x, SR)
    ar = P.attack_release(tc, a, b)
    for k in ("low_t50", "high_t50", "order", "air_db", "low_fall", "high_fall", "tail"):
        out["t:" + k] = ar[k]
    # under ~0.01 sone the air before the tone is silence to this front end (its log runs to
    # -250 dB): held at AIR_FLOOR re the note
    if not np.isfinite(out["t:air_db"]) or out["t:air_db"] < AIR_FLOOR:
        out["t:air_db"] = AIR_FLOOR
    env = P.envelopes(x, SR, f0, sa, sb, lo=max(500.0, 2.2 * f0), hi=10000.0)
    hi = env["fc"] >= 1500
    out["fluct_db"] = float(np.median(env["fluct_db"]))
    out["m_f0_db"] = float(20 * np.log10(np.median(env["m_f0"][hi]) + 1e-6)) if hi.any() else np.nan
    out["_pattern"] = {"fc": st["fc"][::2].tolist(), "E_db": (st["E_db"][::2] - 10 * np.log10(tot)).tolist()}
    return out


def jnds(key, u, v):
    """|u - v| in just-noticeable differences."""
    u, v = (np.nan if u is None else u), (np.nan if v is None else v)
    if not (np.isfinite(u) and np.isfinite(v)):
        return np.nan
    if key == "sharp":
        return abs(u - v) / (P.JND["sharp_rel"] * min(u, v))
    if key.startswith("E:"):
        return abs(u - v) / P.JND["E_db"]
    if key in ("t:air_db",):
        return abs(u - v) / P.JND["E_db"]
    if key == "t:order":
        return abs(u - v) / 5.0          # ms: an onset asynchrony of ~5 ms is the order's floor
    if key.startswith("t:"):
        return abs(u - v) / (P.JND["time_rel"] * max(min(abs(u), abs(v)), 10.0))
    if key == "fluct_db":
        uu, vv = max(u, P.AM_DETECT_DB), max(v, P.AM_DETECT_DB)
        return abs(uu - vv) / P.JND["fluct_db"]
    if key == "m_f0_db":
        return abs(u - v) / P.JND["m_db"]
    if key == "N":
        return abs(10 / P.ALPHA * np.log10(u / v)) / P.JND["loud_db"]
    return np.nan


def ref_clip(r):
    x, _ = audio.read(deep.ref_root() / r["path"], SR, channels=1)
    x = x[:, 0]
    t_on, t_end, *_ = deep.windows(x / np.max(np.abs(x)), SR)
    return x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]


def cached(out, key, fn):
    p = Path(out) / "cache" / ("pc-" + key + ".json")
    if p.exists():
        return json.loads(p.read_text(encoding="utf-8"))
    m = deep.jl(fn())
    p.write_text(json.dumps(m), encoding="utf-8")
    return m


def model_clip(out, model, folder, midi, dyn, group, held, vib, release_s=None):
    """The model's clip, rendered as `listen.py` renders it (the take's held length and, from
    v13, its release length) and kept under <out>/renders/pc-*.wav."""
    import modal_sax
    p = Path(out) / "renders" / f"pc-{model}-{folder}.wav"
    if not p.exists():
        y, info = modal_sax.render(midi, dyn, held, version=model, inst=group, vib=vib, release_s=release_s)
        audio.write(p, (0.5 * y / np.max(np.abs(y)))[:, None], SR)
    return audio.read(p, SR, channels=1)[0][:, 0]


def rank(out, models, folders):
    res = {}
    for folder, group, midi, dyn, s, art in listen.PAIRS:
        if folders and folder[:2] not in folders:
            continue
        r0 = listen.find_ref(group, midi, dyn, s, art)
        real = cached(out, deep.ref_key(r0), lambda: readings(ref_clip(r0), midi))
        def pick(strict):
            return [r for g, m_, r in deep.matched()
                    if g == group and m_ == midi and r["inst"] != r0["inst"]
                    and (not strict or (DCLASS.get(r["dyn"]) == DCLASS[dyn] and (r["art"] == "vib") == (art == "vib")))]
        # the null: other sets at the note and class; where there are none (tenor D3 f, the
        # vibrato) every other set's take at the note, any class and articulation (widened)
        sel = pick(True)
        widened = not sel
        others = [cached(out, deep.ref_key(r), lambda r=r: readings(ref_clip(r), midi)) for r in (sel or pick(False))]
        t_on, t_end, *_ = deep.windows(ref_clip(r0) / np.max(np.abs(ref_clip(r0))), SR)
        held = max(1.0, t_end - t_on - 0.15)
        rel = deep.release_s(ref_clip(r0))
        rel = rel if np.isfinite(rel) else None
        res[folder] = {"real": real, "others": others, "widened": widened, "models": {}}
        for mv in models:
            res[folder]["models"][mv] = cached(out, f"{mv}-{folder}", lambda mv=mv: readings(
                model_clip(out, mv, folder, midi, dyn, group, held, art == "vib", rel), midi))
    return res


def report(res, model):
    keys = [k for k in next(iter(res.values()))["real"] if not k.startswith("_")]
    lines = [f"{model}: perceptual readings on the listening pairs (each clip at -23 LUFS, 70 dB SPL).",
             "per note: real take | model | model-real in JNDs | median real-real in JNDs (the other sets at the note and class)", ""]
    exc = {k: [] for k in keys}
    for folder, d in res.items():
        m = d["models"].get(model)
        if not m:
            continue
        lines.append(f"== {folder} (null: {len(d['others'])} other takes{', any class: widened' if d['widened'] else ''})")
        for k in keys:
            u, v = (np.nan if d["real"][k] is None else d["real"][k]), (np.nan if m[k] is None else m[k])
            j = jnds(k, v, u)
            nulls = [jnds(k, o[k], u) for o in d["others"]]
            nulls += [jnds(k, a[k], b[k]) for i, a in enumerate(d["others"]) for b in d["others"][i + 1:]]
            nulls = [n for n in nulls if np.isfinite(n)]
            nj = float(np.median(nulls)) if nulls else np.nan
            if np.isfinite(j):
                exc[k].append(j - (nj if np.isfinite(nj) else 0.0))
            lines.append(f"  {k:28s} {u:9.2f} {v:9.2f}  {v - u:+8.2f}  {j:6.1f} JND  null {nj:5.1f}")
    lines += ["", "ranking: excess JNDs (model - null), median over the notes, largest first"]
    order = sorted(keys, key=lambda k: -np.median(exc[k]) if exc[k] else 0)
    for k in order:
        if exc[k]:
            lines.append(f"  {k:28s} {np.median(exc[k]):+6.1f}   per note " + " ".join(f"{e:+.1f}" for e in exc[k]))
    return "\n".join(lines) + "\n"


def main(argv):
    out = Path(argv[0]) if argv and not argv[0].startswith("--") else deep.OUT
    models = argv[argv.index("--models") + 1].split(",") if "--models" in argv else ["v7"]
    folders = argv[argv.index("--folders") + 1].split(",") if "--folders" in argv else None
    res = rank(out, models, folders)
    for mv in models:
        txt = report(res, mv)
        (Path(out) / f"percept-{mv}.txt").write_text(txt, encoding="utf-8")
        print(txt)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
