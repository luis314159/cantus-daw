"""W2's reference catalogue (`references-w2.json`) and its notes table (`notes-w2.tsv`):
TinySOL, the Iowa MIS chromatic runs cut into notes, and Good-sounds' "good-sound" notes, for
the clarinet, flute, oboe, bassoon, trumpet, horn, trombone and tuba (`w2common.INSTRUMENTS`).

    python -I refs_w2.py catalogue [--only clarinet,flute]    # writes both beside this file
    python -I refs_w2.py retrim       # the Iowa notes re-cut at their tone (`tone_trim`), nothing re-measured

**Every note's pitch is measured** (subharmonic summation, `soundlab.octave.shs_f0`, refined on
the partials' peaks), and the nearest MIDI note kept with the cents off and the name the set
gave: the sets name notes by different conventions, and a measured note cannot be misnamed.

**The Iowa runs** (one file per dynamic and register: "BbClar.pp.D3B3.aiff", a chromatic run
with silence between the notes, anechoic) are cut where the level falls to the chamber's floor:
20 ms RMS every 10 ms; a note is a stretch over max(floor + 15, peak - 45) dB, gaps under
150 ms bridged, at least 0.35 s long and 0.45 of the run's median (the breaths and key noises
between the notes are much shorter); its cut starts where it first rose 6 dB over the floor
(at most 0.3 s before) and ends where it fell back (at most 1.5 s after, never into the next
note), so the release is kept; then `tone_trim` moves both ends to the tone itself (the level cut
is kept as `seg_level`). When the cut finds as many notes as the file's name spans,
note i is named the i-th semitone and measured within +-8 semitones of it. Fewer notes than the
name spans means legato (joined) notes: each stretch longer than the run's mean note is split at
its deepest level dips (3 dB or more, 0.8 s apart). Still a mismatch: each note is measured
within the name's span +-2.5 semitones and dropped outside it (+-1), the mismatch printed; a cut
over 9 s is dropped (more than one note). A note whose pitch
cannot be read is left out and said.
"""
import csv
import json
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
from soundlab import octave  # noqa: E402

SR = C.SR
SOURCES = HERE.parents[2] / "sound-refs" / "sources" / "winds"
NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
GS_DYN = {"p": "p", "mf": "mf", "f": "f", "pp": "pp", "ff": "ff"}
IOWA_CREDIT = "University of Iowa Electronic Music Studios (Lawrence Fritts)"
IOWA_LICENCE = "Iowa-MIS"


def name_midi(s):
    """'A#3', 'Bb3', 'Db7' -> MIDI (C4 = 60)."""
    m = re.fullmatch(r"([A-G])([#b]?)(-?\d)", s.strip())
    if not m:
        return None
    v = NAMES[m.group(1)] + {"#": 1, "b": -1, "": 0}[m.group(2)]
    return 12 * (int(m.group(3)) + 1) + v


def pitch(x, f_guess, semis=8.0, lo=None, hi=None):
    """(MIDI, cents, f0) of a held note, or None: SHS over the steady part, refined by the
    magnitude-weighted peaks of partials 1-6."""
    from soundlab.notes import onset_end, steady_window
    if len(x) < int(0.3 * SR) or not np.any(x):
        return None
    _, _, t_on, t_end, _ = onset_end(x / (np.max(np.abs(x)) or 1.0), SR)
    a, b = steady_window(x, SR, t_on, t_end)
    if b - a < 0.15:
        return None
    lo = lo or f_guess * 2 ** (-semis / 12)
    hi = hi or f_guess * 2 ** (semis / 12)
    f = octave.shs_f0(x, SR, lo=lo, hi=hi, t0=a, t1=b)
    if not np.isfinite(f):
        return None
    seg = x[int(a * SR):int(b * SR)]
    n = 1 << int(np.ceil(np.log2(len(seg) * 4)))
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n))
    fr = np.fft.rfftfreq(n, 1 / SR)
    est, wts = [], []
    for k in range(1, 7):
        sel = np.abs(fr - k * f) <= 0.03 * k * f
        if not sel.any() or k * f > SR / 2 - 1000:
            continue
        i = np.flatnonzero(sel)[np.argmax(S[sel])]
        if 0 < i < len(S) - 1:          # a parabola through the peak's bins (log magnitude)
            y0, y1, y2 = np.log(S[i - 1:i + 2] + 1e-30)
            d = 0.5 * (y0 - y2) / (y0 - 2 * y1 + y2) if (y0 - 2 * y1 + y2) != 0 else 0.0
            est.append((fr[i] + d * fr[1]) / k)
            wts.append(S[i])
    if est:
        f = float(np.average(est, weights=wts))
    m = 69 + 12 * np.log2(f / 440.0)
    return int(round(m)), float(100 * (m - round(m))), float(f)


def split_dips(L, i, j, parts):
    """Split frames [i, j) into `parts` notes at the deepest dips of the 100 ms-smoothed level
    (legato runs: the notes are joined, the level dips between them), each part >= 0.8 s."""
    sm = np.convolve(L[i:j], np.ones(10) / 10, "same")
    cand = [k for k in range(40, len(sm) - 40) if sm[k] == sm[k - 25:k + 26].min()]
    depth = {k: min(sm[max(0, k - 100):k].max(), sm[k:k + 100].max()) - sm[k] for k in cand}
    cuts = []
    for k in sorted(cand, key=lambda k: -depth[k]):
        if depth[k] < 3.0 or len(cuts) >= parts - 1:
            break
        if all(abs(k - c) >= 80 for c in cuts):
            cuts.append(k)
    b = [i] + [i + c for c in sorted(cuts)] + [j]
    return [[b[q], b[q + 1]] for q in range(len(b) - 1)]


def cut_run(x, expect=None):
    """[(t0, t1)] of the notes in an Iowa run (see the module's text)."""
    h, w = int(0.01 * SR), int(0.02 * SR)
    e = np.array([np.mean(x[i:i + w] ** 2) for i in range(0, len(x) - w, h)]) + 1e-20
    L = 10 * np.log10(e)
    floor, peak = np.percentile(L, 5), np.percentile(L, 99.5)
    thr = max(floor + 15.0, peak - 45.0)
    on = L > thr
    segs, i, n = [], 0, len(L)
    while i < n:
        if not on[i]:
            i += 1
            continue
        j = i
        while j < n and (on[j] or np.any(on[j:j + 15])):    # bridge gaps under 150 ms
            j += 1
        segs.append([i, j])
        i = j
    segs = [s for s in segs if (s[1] - s[0]) * 0.01 >= 0.35]
    if segs:                            # breaths and clicks between the notes: much shorter
        md = np.median([s[1] - s[0] for s in segs])
        segs = [s for s in segs if s[1] - s[0] >= 0.45 * md]
    if expect and 0 < len(segs) < expect:   # notes joined (legato): split the long stretches
        per = sum(s[1] - s[0] for s in segs) / expect
        out_s = []
        for s0 in segs:
            k = int(round((s0[1] - s0[0]) / per))
            out_s += split_dips(L, s0[0], s0[1], k) if k >= 2 else [s0]
        segs = out_s
    out = []
    for k, (i, j) in enumerate(segs):
        prev_end = segs[k - 1][1] if k else 0
        nxt = segs[k + 1][0] if k + 1 < len(segs) else n
        a = i
        while a > max(prev_end, i - 30) and L[a - 1] > floor + 6:
            a -= 1
        b = j
        while b < min(nxt - 5, j + 150) and L[b] > floor + 6:
            b += 1
        out.append((round(max(a - 2, 0) * 0.01, 3), round(min(b + 5, n) * 0.01 + 0.02, 3)))
    return out


def tone_trim(x, f0):
    """(start, end) in s within x, the note cut at its **tone**, not its level. The energy at
    partials 1-4 (2048-point frames, 5 ms hops) is sure tone within 20 dB of its peak; from the
    first and last sure frame the cut walks out while that energy stays 6 dB over the floor of
    the stretch outside (its 20th percentile), and keeps 10 ms before and 60 ms after. A level
    cut (`cut_run`) starts Iowa's notes at the breath and key noise before the tone, up to 1.3 s
    of it in some runs; the deep readings took that noise for the attack and the air."""
    n, hop = 2048, int(0.005 * SR)
    if len(x) < n + hop:
        return 0.0, len(x) / SR
    fr = np.fft.rfftfreq(n, 1 / SR)
    sel = np.zeros(len(fr), bool)
    for h in range(1, 5):
        sel |= np.abs(fr - h * f0) < max(1.5 * fr[1], 0.03 * h * f0)
    w = np.hanning(n)
    H = np.array([np.sum(np.abs(np.fft.rfft(x[i:i + n] * w))[sel] ** 2) for i in range(0, len(x) - n, hop)])
    H = 10 * np.log10(H + 1e-20)
    H = np.convolve(np.pad(H, 1, mode="edge"), np.ones(3) / 3, mode="valid")
    sure = np.flatnonzero(H > H.max() - 20)
    a, b = int(sure[0]), int(sure[-1])
    pre, post = H[:a], H[b + 1:]
    fa = np.percentile(pre, 20) if len(pre) >= 5 else H.min()
    fb = np.percentile(post, 20) if len(post) >= 5 else H.min()
    while a > 0 and H[a - 1] > fa + 6:
        a -= 1
    while b < len(H) - 1 and H[b + 1] > fb + 6:
        b += 1
    c = lambda i: (i * hop + n / 2) / SR       # noqa: E731  a frame's centre
    return max(0.0, c(a) - 0.01), min(len(x) / SR, c(b) + 0.06)


def run_span(name):
    """'BbClar.pp.D3B3.aiff' -> (first MIDI, last MIDI); 'TenorTrombone.mf.C5.aiff' -> (72, 72)."""
    stem = name.rsplit(".", 1)[0].replace(" ", "")
    last = stem.split(".")[-1]
    ns = re.findall(r"[A-G][b#]?\d", last)
    if not ns:
        return None
    a = name_midi(ns[0])
    return a, name_midi(ns[-1]) if len(ns) > 1 else a


def run_meta(name):
    """(dynamic, articulation) from an Iowa run's name."""
    parts = name.replace(" ", "").split(".")
    dyn = next((p for p in parts if p in ("pp", "mf", "ff")), "mf")
    low = [p.lower() for p in parts]
    art = "vib" if "vib" in low else ("nonvib" if ("nonvib" in low or "novib" in low) else "plain")
    return dyn, art


def tsv_rows(set_id):
    p = SOURCES / set_id / "notes.tsv"
    lines = [ln for ln in p.read_text(encoding="utf-8").splitlines() if not ln.startswith("#")]
    return list(csv.DictReader(lines, delimiter="\t"))


def entry(inst, set_id, path, seg, art, dyn, got, named, anechoic, licence, credit, source):
    note, cents, f = got
    return {"path": path, "seg": seg, "inst": set_id, "instrument": inst, "art": art, "dyn": dyn,
            "note": note, "cents": round(cents, 1), "f0_hz": round(f, 2), "note_named": named,
            "anechoic": anechoic, "licence": licence, "credit": credit, "source": source}


def picks_iowa(inst, spec, log):
    d = C.REFS / "winds" / "iowa" / spec["iowa"]
    out = []
    if not d.exists():
        log(f"  {inst}: no Iowa folder {d}")
        return out
    for p in sorted(d.glob("*.aif*")):
        if "ambient" in p.name.lower():
            continue
        dyn, art = run_meta(p.name)
        if art == "vib" and dyn != "mf":
            continue                    # the vibrato runs: mf only (the flute's AM, W2 section 1)
        span = run_span(p.name)
        x = C.read_file(p)
        expect = span[1] - span[0] + 1 if span else -1
        segs = cut_run(x, expect if expect > 0 else None)
        match = len(segs) == expect
        if not match:
            log(f"  {p.name}: cut {len(segs)} notes, the name spans {expect}: each measured over the range")
        for k, (t0, t1) in enumerate(segs):
            y = x[int(t0 * SR):int(t1 * SR)]
            if match:
                got = pitch(y, C.midi_hz(span[0] + k))
                named = C.note_name(span[0] + k)
            else:
                got = pitch(y, 0, lo=C.midi_hz(span[0] - 2.5), hi=C.midi_hz(span[1] + 2.5)) if span else None
                named = "?"
                if got and not (span[0] - 1 <= got[0] <= span[1] + 1):
                    got = None
            if got is not None and t1 - t0 > 9.0:
                log(f"  left out (a cut of {t1 - t0:.1f} s holds more than one note): {p.name} [{t0}, {t1}]")
                continue
            if got is None:
                log(f"  left out (no pitch): {p.name} [{t0}, {t1}]")
                continue
            a, b = tone_trim(y, got[2])
            rel = f"winds/iowa/{spec['iowa']}/{p.name}"
            out.append(entry(inst, f"iowa-{inst}", rel, [round(t0 + a, 3), round(t0 + b, 3)], art, dyn, got, named, True,
                             IOWA_LICENCE, IOWA_CREDIT, f"Iowa MIS {inst} (pre-2012 runs, anechoic)"))
            out[-1]["seg_level"] = [t0, t1]
    return out


def picks_tinysol(inst, spec, log):
    out = []
    for r in tsv_rows("tinysol"):
        if not r["path"].startswith(spec["tinysol"] + "/") or not r["articulation"].startswith("ordinario"):
            continue
        m = name_midi(r["note"])
        if m is None:
            continue
        rel = f"winds/tinysol/{r['path']}"
        p = C.REFS / rel
        if not p.exists():
            continue
        got = pitch(C.read_file(p), C.midi_hz(m))
        if got is None:
            log(f"  left out (no pitch): {rel}")
            continue
        art = "nonvib-retuned" if "retuned" in r["articulation"] else "nonvib"
        out.append(entry(inst, f"tinysol-{inst}", rel, None, art, r["dynamic"], got, r["note"], False,
                         "CC-BY-4.0", r["credit"], r["instrument"]))
    return out


def picks_gs(inst, spec, log):
    out = []
    if not spec.get("gs"):
        return out
    for r in tsv_rows("good-sounds"):
        if r["kind"] != spec["gs"] or not r["articulation"].startswith("good-sound"):
            continue
        m = name_midi(r["note"])
        if m is None:
            continue
        rel = f"winds/good-sounds/{r['path']}"
        p = C.REFS / rel
        if not p.exists():
            continue
        got = pitch(C.read_file(p), C.midi_hz(m))
        if got is None:
            log(f"  left out (no pitch): {rel}")
            continue
        out.append(entry(inst, f"gs-{inst}", rel, None, "plain", GS_DYN.get(r["dynamic"], "mf"), got, r["note"],
                         False, "CC-BY-4.0", r["credit"], r["instrument"]))
    return out


def build(only=None, log=print):
    old = [e for e in C.catalogue() if only and e["instrument"] not in only]
    cat = list(old)
    for inst in C.ORDER:
        if only and inst not in only:
            continue
        spec = C.INSTRUMENTS[inst]
        got = picks_tinysol(inst, spec, log) + picks_iowa(inst, spec, log) + picks_gs(inst, spec, log)
        off = sum(1 for e in got if e["note_named"] != "?" and name_midi(e["note_named"]) != e["note"])
        per = ", ".join(f"{s} {sum(e['inst'] == s for e in got)}" for s in sorted({e["inst"] for e in got}))
        log(f"{inst}: {len(got)} notes ({per}); {off} measured off their name")
        cat += got
    cat.sort(key=lambda e: (C.ORDER.index(e["instrument"]), e["inst"], e["note"], e["dyn"], e["path"]))
    C.CATALOGUE.write_text(json.dumps(cat, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    write_tsv(cat)
    return cat


def write_tsv(cat):
    """notes-w2.tsv: one row per note, the catalogue's fields a reader wants at a glance."""
    keys = ("instrument", "inst", "note", "dyn", "art", "cents", "f0_hz", "note_named", "anechoic", "path", "seg",
            "licence", "credit")
    lines = ["# W2's reference notes (refs_w2.py): note = measured MIDI (C4 = 60); seg = the note's span in the file (s)",
             "\t".join(keys)]
    for e in cat:
        lines.append("\t".join("" if e.get(k) is None else (f"{e[k][0]}-{e[k][1]}" if k == "seg" else str(e[k])) for k in keys))
    (HERE / "notes-w2.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def retrim(log=print):
    """Re-cut the catalogue's Iowa notes at their tone (`tone_trim`) without measuring anything
    again: the level cut is kept as `seg_level`, `seg` becomes the tone's span. A whole
    `catalogue` build gives the same cuts."""
    cat = C.catalogue()
    moved = []
    for e in cat:
        if not e["inst"].startswith("iowa-"):
            continue
        t0, t1 = e.get("seg_level") or e["seg"]
        y = C.read_file(C.REFS / e["path"])[int(t0 * SR):int(t1 * SR)]
        a, b = tone_trim(y, e["f0_hz"])
        e["seg_level"], e["seg"] = [t0, t1], [round(t0 + a, 3), round(t0 + b, 3)]
        moved.append((e["instrument"], a, t1 - t0 - b))
    C.CATALOGUE.write_text(json.dumps(cat, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    write_tsv(cat)
    for inst in C.ORDER:
        v = np.array([(a, z) for i, a, z in moved if i == inst])
        if len(v):
            log(f"{inst}: {len(v)} Iowa notes; start moved median {np.median(v[:, 0]):.3f} s, 90th pct "
                f"{np.percentile(v[:, 0], 90):.3f}, max {v[:, 0].max():.3f}; end moved median {np.median(v[:, 1]):.3f} s, "
                f"max {v[:, 1].max():.3f}")
    return cat


def main(argv):
    if argv and argv[0] == "retrim":
        retrim()
        return 0
    if argv and argv[0] == "catalogue":
        only = tuple(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
        cat = build(only)
        print(f"{len(cat)} references -> {C.CATALOGUE}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
