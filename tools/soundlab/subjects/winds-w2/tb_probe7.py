"""Round 7's trombone probes (`docs/winds/w2-brass.md` section 7). Sized on TinySOL only (Iowa rows
hidden unless TB_SHOW_HELD=1). Python, offline; nothing here is product code.

    python -I tb_probe7.py colour <model-tag> [<model-tag> ...]   # model - take per harmonic, by frequency
    python -I tb_probe7.py axis <model-tag> <deg,deg,...>          # a render's harmonics through the bell's gain
    python -I tb_probe7.py cells <model-tag> [<model-tag> ...]    # per cell: build, centroid, odd/even vs takes

`colour` reads only the cached measurements (`deep_w2.py models` writes them): each cell's
harmonics re the total, the model's minus the takes' median, binned by frequency per dynamic.
A linear stage (the radiation, the bell's directivity) leaves the same difference at the same
frequency at every dynamic; the source (the lip's flow, the steepening) leaves it by harmonic
number and by dynamic.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402

SHOW_HELD = os.environ.get("TB_SHOW_HELD") == "1"
NOTES = (41, 46, 50, 55, 60, 65, 70)
DYNS = ("pp", "mf", "ff")
BANDS = (88.0, 125.0, 177.0, 250.0, 354.0, 500.0, 707.0, 1000.0, 1414.0, 2000.0, 2828.0, 4000.0)
KMAX = 24


def take_levels():
    """{(midi, dyn): [rel_total_db arrays]} from the cached deep readings of the takes."""
    out = {}
    for e in C.catalogue("trombone"):
        if e["note"] not in NOTES or e["art"] == "vib":
            continue
        s = e["inst"].split("-")[0]
        if s == "iowa" and not SHOW_HELD:
            continue
        k = "deep-" + e["path"].replace("/", "_")[-60:] + ("" if not e.get("seg") else f"-{e['seg'][0]}")
        p = C.OUT / "cache" / (k + ".json")
        if not p.exists():
            continue
        m = json.loads(p.read_text(encoding="utf-8"))
        if "error" in m:
            continue
        lv = np.array([np.nan if v is None else v for v in m["rel_total_db"]], float)[:KMAX]
        out.setdefault((e["note"], C.DCLASS[e["dyn"]]), []).append((s, lv))
    return out


def model_levels(tag):
    out = {}
    for midi in NOTES:
        for dyn in DYNS:
            p = C.OUT / "cache" / f"model-{tag}-trombone-{midi}-{dyn}.json"
            if not p.exists():
                continue
            m = json.loads(p.read_text(encoding="utf-8"))
            if "error" in m:
                continue
            out[(midi, dyn)] = np.array([np.nan if v is None else v for v in m["rel_total_db"]], float)[:KMAX]
    return out


def pad(v, n=KMAX):
    return np.concatenate([v, np.full(max(n - len(v), 0), np.nan)])[:n]


def colour(tags, log=print):
    takes = take_levels()
    for tag in tags:
        mod = model_levels(tag)
        log(f"== {tag}: model - takes' median, dB per harmonic re the total; then by band (per-cell shape:")
        log("   the cell's mean over harmonics 1-8 taken out)")
        band = {d: [[] for _ in BANDS] for d in DYNS}
        for (midi, dyn), lv in sorted(mod.items()):
            tk = takes.get((midi, C.DCLASS[dyn]))
            if not tk:
                continue
            tm = np.nanmedian(np.stack([pad(v) for s, v in tk]), axis=0)
            d = pad(lv) - tm
            sh = d - np.nanmean(d[:8])
            f0 = C.midi_hz(midi)
            log(f"{midi} {dyn} h1-12 " + " ".join(f"{v:+4.0f}" for v in d[:12]) + "   shape "
                + " ".join(f"{v:+4.0f}" for v in sh[:12]))
            for k in range(KMAX):
                if np.isnan(sh[k]):
                    continue
                fk = (k + 1) * f0
                j = int(np.argmin(np.abs(np.log2(np.array(BANDS) / fk))))
                if abs(np.log2(BANDS[j] / fk)) <= 0.25:
                    band[dyn][j].append(sh[k])
        log("band Hz      " + " ".join(f"{b:6.0f}" for b in BANDS))
        for dyn in DYNS:
            log(f"shape {dyn:4s}   " + " ".join(f"{np.mean(v):+6.1f}" if v else "     ." for v in band[dyn]))
        log("")


def axis(tag, degs, log=print):
    """The bell's gain (`lip_trombone.bell_gain`, at each angle off the axis) applied to an
    existing render (it is linear and comes last but for the breath), measured with deep's reading
    and cached as `<tag>ax<deg>`, so `colour` and the centroids can be read before a version is
    rendered. A probe: the ladder's versions are rendered whole."""
    import lip_trombone as T
    import deep
    from scipy import signal
    from soundlab import audio
    pv = T.tb_params(T.TB_LATEST)
    r = T.voice(46, pv.get("geo", "v1"), pv.get("cup_v")).bore.r[-1]     # the bell's mouth: one for all notes
    log(f"bell mouth radius {r:.4f} m")
    for d in degs:
        h = T.bell_fir(r, 1.0, float(d))
        for midi in NOTES:
            for dyn in DYNS:
                wav = C.OUT / "renders" / tag / f"trombone-{midi}-{dyn}.wav"
                if not wav.exists():
                    continue
                x = audio.read(str(wav), C.SR, channels=1)[0][:, 0]
                y = signal.fftconvolve(x, h, "same")
                C.cached(f"model-{tag}ax{d}-trombone-{midi}-{dyn}", lambda y=y, midi=midi: deep.measure(y, midi))
        mods = model_levels(f"{tag}ax{d}")
        cen = []
        for midi in NOTES:
            for dyn in DYNS:
                p_ = C.OUT / "cache" / f"model-{tag}ax{d}-trombone-{midi}-{dyn}.json"
                if p_.exists():
                    m = json.loads(p_.read_text(encoding="utf-8"))
                    cen.append(f"{midi}{dyn} {m['bright']['centroid']:.0f}/{m['bright']['odd_even']:+.1f}")
        log(f"{tag} at {d} deg: centroid/odd-even " + "  ".join(cen))
        del mods


def _read(p):
    m = json.loads(p.read_text(encoding="utf-8"))
    return None if "error" in m else m


def _build(m):
    t = (m.get("attack") or {}).get("t20") or []
    v = [x for x in t[1:5] if x is not None]
    return float(np.median(v)) if v else np.nan


def cells(tags, log=print):
    """Each cell's partials 2-5 build (ms after the fundamental, deep's t20), centroid and odd/even:
    the takes' (TinySOL unless TB_SHOW_HELD=1) median and each model's."""
    takes = {}
    for e in C.catalogue("trombone"):
        if e["note"] not in NOTES or e["art"] == "vib":
            continue
        if e["inst"].startswith("iowa") and not SHOW_HELD:
            continue
        k = "deep-" + e["path"].replace("/", "_")[-60:] + ("" if not e.get("seg") else f"-{e['seg'][0]}")
        p_ = C.OUT / "cache" / (k + ".json")
        m = _read(p_) if p_.exists() else None
        if m:
            takes.setdefault((e["note"], C.DCLASS[e["dyn"]]), []).append(m)
    log("cell    build ms (takes | " + " | ".join(tags) + ")   centroid   odd/even")
    for midi in NOTES:
        for dyn in DYNS:
            tk = takes.get((midi, C.DCLASS[dyn]), [])
            row = [(np.nanmedian([_build(m) for m in tk]) if tk else np.nan,
                    np.nanmedian([m["bright"]["centroid"] for m in tk]) if tk else np.nan,
                    np.nanmedian([m["bright"]["odd_even"] for m in tk]) if tk else np.nan)]
            for tag in tags:
                p_ = C.OUT / "cache" / f"model-{tag}-trombone-{midi}-{dyn}.json"
                m = _read(p_) if p_.exists() else None
                row.append((_build(m), m["bright"]["centroid"], m["bright"]["odd_even"]) if m else (np.nan,) * 3)
            log(f"{midi} {dyn:3s} " + "  ".join(f"{b:5.0f}" for b, c, o in row) + "   "
                + "  ".join(f"{c:5.0f}" for b, c, o in row) + "   " + "  ".join(f"{o:+5.1f}" for b, c, o in row))


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    if argv[0] == "colour":
        colour(argv[1:])
    elif argv[0] == "cells":
        cells(argv[1:])
    elif argv[0] == "axis":
        axis(argv[1], argv[2].split(","))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
