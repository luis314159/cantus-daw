"""Halitus's tuning table (plan §2: the engine has no varispeed, so the tuning is found before
the note): for each bore source, instrument, note and dynamic, the search `modal_sax.render`
does per render, run on the **Rust** voice (`examples/halitus_render.rs`) and judged by the same
Python estimators.

- the modes' scale corrected on 0.8 s renders until within 0.5 cent (four corrections at most);
- the mouth pressure's scale tried in `GAMMA_TRIES`' order until the tuned short render is
  periodic, on its note (`judge_note`) and in its octave (`octave.sounds_at`);
- the full note (3 s held) rendered; what is left of its pitch folded back into the scale and
  rendered again until within 0.5 cent; then the whole note must sound in its octave
  (`octave.sounds_throughout`), else the next breath scale is tried;
- every seed: the breath scale must also hold the octave for 8 s on six other noise seeds
  (`ROBUST_SEEDS`), since the engine seeds each note anew; when none does, the most robust is
  kept and the entry named failed with its count;
- the level: the dB that puts the held note at the dynamic's loudness (`TARGET_LUFS`: the real
  saxophones' law, TinySOL alto and SaxTimbre tenor, pp -8 / p -3 / mf 0 / f +3 / ff +6 dB re
  mf, the mf at -18 LUFS).

    python -I tools/soundlab/subjects/winds-sax/port/tune_halitus.py <work dir> [--jobs 4] [--source unsw,fallback]

Writes <work dir>/tuning.json (with each entry's verdict) and `halitus_tuning.rs` through
`halitus_tuning_rs.py`. A note that passes nothing is written with its first full render's
values and named in the JSON's `failed` (MODELLING M38: never hidden).
"""
import argparse
import json
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import soundfile as sf

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parents[2]))
import baselines  # noqa: E402
import modal_sax as m  # noqa: E402
from soundlab import loudness, octave  # noqa: E402
from emit_halitus import RANGE, DYNS, ROOT  # noqa: E402
import halitus_tuning_rs  # noqa: E402

EXE = Path("C:/projects/daw-r51-targets/sax/release/examples/halitus_render.exe")
TARGET_LUFS = {"pp": -26.0, "p": -21.0, "mf": -18.0, "f": -15.0, "ff": -12.0}
HELD = 3.0
# The engine seeds every note anew (`note_seed`: the instance's seed, the key, the note's id),
# where the Python searches its breath on each render's own seed. A breath scale is taken only
# when the note holds its octave for ROBUST_HELD seconds on every one of these seeds too (the
# round-51 finding: alto 56 ff, tuned on one seed, played the octave above on six seeds of
# eight at 8 s, and tenor 50 f on four).
ROBUST_SEEDS = (1001, 2002, 3003, 4004, 5005, 6006)
ROBUST_HELD = 8.0
# The seeds whose mean pitch the scale is fine-tuned on (the note's own first): a soft high
# note's pitch moves a few cents from seed to seed (alto 78 pp: 3.8 cents across eight), and
# the gate asks 3 cents of each, so the scale aims at their middle, not at one of them.
PITCH_SEEDS = (0,)
# Appended to every request (`--extra "gdip=0.7"`: a trial of the example's dev keys).
EXTRA = ""
# The mouth pressure's scales tried, in order (`--gammas`; the Python's own by default). Round 4:
# alto F#5 mf held its octave but not G8's periodicity at 0.97 and its pitch at 0.94 and 0.96
# was the breath between them (`--gammas 0.96 --only alto:78:mf`).
GAMMAS = m.GAMMA_TRIES


class Renderer:
    """One Rust process serving render requests."""

    def __init__(self, exe=EXE):
        self.p = subprocess.Popen([str(exe)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

    def __call__(self, line):
        self.p.stdin.write(line + EXTRA + "\n")
        self.p.stdin.flush()
        r = self.p.stdout.readline().strip()
        if not r.startswith("ok "):
            raise RuntimeError(f"{line}: {r}")
        y, sr = sf.read(r[3:])
        return np.asarray(y, float)

    def close(self):
        try:
            self.p.stdin.write("quit\n")
            self.p.stdin.flush()
        except OSError:
            pass
        self.p.wait(timeout=10)


def cents_of(y, f):
    fm = baselines.pitch_of(y, f)
    return None if not fm else 1200 * np.log2(fm / f)


def mean_cents(run, sc, gs, f, midi):
    """The full note's pitch at `sc`: its own render (returned for the rest of the checks) and
    the mean of its cents over PITCH_SEEDS (`None` if any has no pitch)."""
    y, cs = None, []
    for k in PITCH_SEEDS:
        yk = run(sc, gs, HELD, seed=midi + 1000 * k)
        y = yk if y is None else y
        c = cents_of(yk, f)
        if c is None:
            return y, None
        cs.append(c)
    return y, float(np.mean(cs))


def tune_one(rend, work, source, inst, midi, dyn):
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = m.voice(midi, inst)
    g0 = m.params(m.LATEST)["gamma"][dyn]
    out = str(work / f"t-{source}-{inst}-{midi}-{dyn}.wav")

    def run(sc, gs, held, level=0.0, seed=None):
        seed = midi if seed is None else seed
        return rend(f"{inst} {midi} {dyn} {held} {out} source={source} scale={float(sc)!r} gamma={float(g0 * gs)!r} level={float(level)!r} seed={seed}")

    def robust(sc, gs):
        n = 0
        for s in ROBUST_SEEDS:
            yr = run(sc, gs, ROBUST_HELD, seed=s)
            if not octave.sounds_throughout(yr, m.SR, f, m.PRE + ROBUST_HELD)[0]:
                break  # the seeds held before the first that does not (the search's measure)
            # and periodic as G8 asks (round 4: v17's embouchure wander made alto F#5 at the
            # scaled bore aperiodic over 0.4-1.2 s on three seeds of four at the old breath)
            if baselines.judge_note(yr, f)[1] <= -3.0:
                break
            n += 1
        return n

    first = None
    kept = None  # (seeds held, sc, gs, y, c): the most robust that passed on its own seed
    for gs in GAMMAS:
        sc = f / v.f_mode
        best = None
        y = run(sc, gs, 0.8)
        for _ in range(5):
            c = cents_of(y, f)
            if c is None:
                break
            if best is None or abs(c) < abs(best[1]):
                best = (sc, c)
            if abs(c) < 0.5:
                break
            sc = sc / 2 ** (c / 1200)
            y = run(sc, gs, 0.8)
        if best is None:
            continue
        sc = best[0]
        yt = run(sc, gs, 0.8)
        c, h, f1 = baselines.judge_note(yt, f)
        if not (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0):
            continue
        if not octave.sounds_at(yt, m.SR, f)[0]:
            continue
        # the full note: what is left folded into the scale (no varispeed in the engine)
        for _ in range(4):
            y, c = mean_cents(run, sc, gs, f, midi)
            if c is None or abs(c) < 0.5:
                break
            sc = sc / 2 ** (c / 1200)
        c, h, f1 = baselines.judge_note(y, f)
        if first is None:
            first = (sc, gs, y, c)
        ok = c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0
        ok = ok and octave.sounds_throughout(y, m.SR, f, m.PRE + HELD)[0]
        if ok:
            n = robust(sc, gs)
            if n == len(ROBUST_SEEDS):
                lv = TARGET_LUFS[dyn] - loudness.lufs(y, m.SR)
                return dict(scale=float(sc), gs=float(gs), level=float(lv), cents=None if c is None else float(c),
                            ok=True, seeds=n)
            if kept is None or n > kept[0]:
                kept = (n, sc, gs, y, c)
    if kept is not None:
        n, sc, gs, y, c = kept
        lv = TARGET_LUFS[dyn] - loudness.lufs(y, m.SR)
        return dict(scale=float(sc), gs=float(gs), level=float(lv), cents=None if c is None else float(c),
                    ok=False, seeds=n)
    if first is None:
        sc, gs = f / v.f_mode, 1.0
        y = run(sc, gs, HELD)
        c = cents_of(y, f)
    else:
        sc, gs, y, c = first
    lv = TARGET_LUFS[dyn] - loudness.lufs(y, m.SR) if np.max(np.abs(y)) > 0 else 0.0
    return dict(scale=float(sc), gs=float(gs), level=float(lv), cents=None if c is None else float(c), ok=False, seeds=0)


def repair_one(rend, work, source, inst, midi, dyn, entries):
    """A dynamic of a note that holds at no breath of its own: the breath of the nearest dynamic
    of the same note that does (its pressure and its scale; this dynamic's radiation, tilt and
    level), tried in order of distance, kept when it passes the same checks (`borrowed`). A
    note played a little louder in colour than its dynamic, on its pitch, beats one on the
    wrong pitch; the reference has no such case because it re-renders until it holds."""
    f = 440.0 * 2 ** ((midi - 69) / 12)
    g_this = m.params(m.LATEST)["gamma"][dyn]
    i = DYNS.index(dyn)
    out = str(work / f"r-{source}-{inst}-{midi}-{dyn}.wav")
    others = sorted((d for d in DYNS if d != dyn), key=lambda d: (abs(DYNS.index(d) - i), -DYNS.index(d)))
    # this note's other dynamics first; then the neighbour notes' breath at each dynamic (this
    # note's own modes, its scale searched again from the stored start)
    cands = [(midi, d) for d in others] + [(k, d) for k in (midi - 1, midi + 1) for d in [dyn] + others]
    for k, d in cands:
        e = entries.get(f"{source}/{inst}/{k}/{d}")
        if not e or not e["ok"] or e.get("borrowed"):
            continue
        gs = m.params(m.LATEST)["gamma"][d] * e["gs"] / g_this
        own = entries[f"{source}/{inst}/{midi}/{dyn}"]
        sc = e["scale"] if k == midi else own["scale"]

        def run(sc, held, seed=midi):
            return rend(f"{inst} {midi} {dyn} {held} {out} source={source} scale={float(sc)!r} "
                        f"gamma={float(g_this * gs)!r} level=0.0 seed={seed}")
        for _ in range(4):
            y, c = mean_cents(lambda q, _g, held, seed: run(q, held, seed), sc, None, f, midi)
            if c is None or abs(c) < 0.5:
                break
            sc = sc / 2 ** (c / 1200)
        c, h, f1 = baselines.judge_note(y, f)
        ok = c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0
        ok = ok and octave.sounds_throughout(y, m.SR, f, m.PRE + HELD)[0]
        if not ok:
            continue
        def holds(yr):
            return octave.sounds_throughout(yr, m.SR, f, m.PRE + ROBUST_HELD)[0] and baselines.judge_note(yr, f)[1] > -3.0
        n = sum(bool(holds(run(sc, ROBUST_HELD, s))) for s in ROBUST_SEEDS)
        if n == len(ROBUST_SEEDS):
            lv = TARGET_LUFS[dyn] - loudness.lufs(y, m.SR)
            return dict(scale=float(sc), gs=float(gs), level=float(lv), cents=float(c), ok=True,
                        seeds=n, borrowed=d if k == midi else f"{k}/{d}")
    return None


def main(argv):
    global ROBUST_SEEDS, HELD, PITCH_SEEDS, EXTRA, GAMMAS
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--source", default="unsw,fallback")
    ap.add_argument("--only", default=None,
                    help="inst:midi[:dyn][,...] for a trial (a dynamic given: that dynamic alone)")
    ap.add_argument("--gammas", default=None, help="the mouth pressure's scales to try, comma-separated")
    ap.add_argument("--robust", type=int, default=len(ROBUST_SEEDS),
                    help="how many seeds a breath must hold on (1001, 2002, ...; not the gate's 0..3)")
    ap.add_argument("--held", type=float, default=HELD,
                    help="the held length the scale is fine-tuned on (the gate holds 8 s)")
    ap.add_argument("--pitch-seeds", type=int, default=len(PITCH_SEEDS),
                    help="how many seeds' mean pitch the scale is fine-tuned on")
    ap.add_argument("--extra", default="", help="key=value ... appended to every render request")
    ap.add_argument("--write", action="store_true", help="write halitus_tuning.rs even with --only")
    ap.add_argument("--repair", action="store_true",
                    help="only the failed entries of <work>/tuning.json, from a neighbour dynamic's breath")
    a = ap.parse_args(argv)
    ROBUST_SEEDS = tuple(1001 * k for k in range(1, a.robust + 1))
    HELD = a.held
    PITCH_SEEDS = tuple(range(a.pitch_seeds))
    EXTRA = (" " + a.extra) if a.extra else ""
    if a.gammas:
        GAMMAS = tuple(float(x) for x in a.gammas.split(","))
    only = a.only.split(",") if a.only else []

    def wanted(inst, midi, dyn):
        return not only or f"{inst}:{midi}" in only or f"{inst}:{midi}:{dyn}" in only
    work = Path(a.work)
    work.mkdir(parents=True, exist_ok=True)
    out_json = work / "tuning.json"
    prev = json.loads(out_json.read_text(encoding="utf-8")) if out_json.exists() else {"entries": {}}
    entries = prev["entries"]
    jobs = []
    if a.repair:
        jobs = [tuple(k.split("/")) for k, r in entries.items() if not r["ok"] and r.get("seeds", 0) == 0]
        jobs = [(s_, i_, int(m_), d_) for s_, i_, m_, d_ in jobs if s_ in a.source.split(",")
                and wanted(i_, m_, d_)]
    for source in ([] if a.repair else a.source.split(",")):
        for inst in ("alto", "tenor"):
            lo, hi = RANGE[inst]
            for midi in range(lo, hi + 1):
                for dyn in DYNS:
                    if wanted(inst, midi, dyn):
                        jobs.append((source, inst, midi, dyn))
    rends = [Renderer() for _ in range(a.jobs)]
    t0 = time.time()

    def go(i_job):
        i, (source, inst, midi, dyn) = i_job
        if a.repair:
            r = repair_one(rends[i % len(rends)], work, source, inst, midi, dyn, entries)
            r = r or entries[f"{source}/{inst}/{midi}/{dyn}"]
            print(f"repair {source} {inst} {midi} {dyn}: {'from ' + r['borrowed'] if r.get('borrowed') else 'none holds'}",
                  flush=True)
            return (source, inst, midi, dyn), r
        r = tune_one(rends[i % len(rends)], work, source, inst, midi, dyn)
        print(f"{source} {inst} {midi} {dyn}: scale {r['scale']:.6f} gs {r['gs']} level {r['level']:+.1f} "
              f"cents {r['cents']} seeds {r['seeds']}/{len(ROBUST_SEEDS)} {'ok' if r['ok'] else 'FAILED'} "
              f"({time.time() - t0:.0f} s)", flush=True)
        return (source, inst, midi, dyn), r

    # one renderer per worker: give each worker its own slice
    with ThreadPoolExecutor(a.jobs) as ex:
        slices = [[(k, j) for k, j in enumerate(jobs) if k % a.jobs == w] for w in range(a.jobs)]
        results = list(ex.map(lambda sl: [go(x) for x in sl], slices))
    for sl in results:
        for (source, inst, midi, dyn), r in sl:
            entries[f"{source}/{inst}/{midi}/{dyn}"] = r
    for r in rends:
        r.close()
    failed = sorted(k for k, r in entries.items() if not r["ok"])
    table = halitus_tuning_rs.start_table()
    for k, r in entries.items():
        source, inst, midi, dyn = k.split("/")
        lo = RANGE[inst][0]
        table[f"{source}/{inst}"][int(midi) - lo][DYNS.index(dyn)] = [r["scale"], r["gs"], r["level"]]
    out_json.write_text(json.dumps({"entries": entries, "failed": failed}, indent=1), encoding="utf-8")
    note = ("Failed (played as their first full render): " + ", ".join(failed)) if failed else "Every entry passed."
    if a.write or not a.only:
        halitus_tuning_rs.write(table, "tuned on the Rust voice by tune_halitus.py", note)
    print(f"{len(entries)} entries, {len(failed)} failed: {failed}")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
