"""Halitus's tuning table (plan §2: the engine has no varispeed, so the tuning is found before
the note): for each instrument, note and dynamic, the search `modal_sax.render`
does per render, run on the **Rust** voice (`examples/halitus_render.rs`) and judged by the same
Python estimators.

- the modes' scale corrected on 0.8 s renders until within 0.5 cent (four corrections at most);
- the mouth pressure's scale tried in `GAMMA_TRIES`' order until the tuned short render is
  periodic, on its note (`judge_note`) and in its octave (`octave.sounds_at`);
- the full note (3 s held) rendered; what is left of its pitch folded back into the scale and
  rendered again until within 0.5 cent; then the whole note must sound in its octave
  (`octave.sounds_throughout`, with round 12's per-note floor on the odd partials,
  `modal_sax.PARITY_FLOOR`), else the next breath scale is tried;
- every seed: the breath scale must also hold the octave for 8 s on six other noise seeds
  (`ROBUST_SEEDS`), since the engine seeds each note anew; when none does, the most robust is
  kept and the entry named failed with its count;
- the level: the dB that puts the held note at the dynamic's loudness (`TARGET_LUFS`: the real
  saxophones' law, TinySOL alto and SaxTimbre tenor, pp -8 / p -3 / mf 0 / f +3 / ff +6 dB re
  mf, the mf at -18 LUFS);
- round 5: every search render is made with v24's sag and v23's lip leak off (the reference's
  own search is), and from the held note found (level applied) the two numbers the engine
  reads beside it: the held level (dB re full scale; the leak is relative to it) and its
  power-weighted octave over the fundamental (`tilt_bands`' squared weights; v24's colour
  wander turns about it). The mouth pressure's scale multiplies the dynamic's gamma with v21's
  offset (`gamma_offset`), as the engine's `by_dynamic` does.

    python -I tools/soundlab/subjects/winds-sax/port/tune_halitus.py <work dir> [--jobs 4]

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
import engine_stamp  # noqa: E402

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
# Round 6: where the modes' scale search starts, as multiples of the note's own mode
# (`--starts`; the own mode alone by default). Tenor E-flat 5 (75) does not speak on its own
# mode at any breath (the palm key's mode sits at the tenor's voicing top), and its search never
# reached the scaled bore's lower mode that tenor 74 and alto 77-80 sound on (x1.7-1.8): a start
# there finds it.
STARTS = (1.0,)
# Round 13: how far the scale search may move from its start (`--keep-start`, a fraction; None:
# anywhere). A note that sounds the bore's lower mode at its own mode reads ~0.6 of its pitch and
# the correction then lands it on the scaled bore (alto F#5 from 1.0 to 1.66): with a bound the
# start's breath is passed over instead, and the next is tried.
KEEP_START = None
# Round 31: the embouchure's bend (`--bend DOWN,UP`, cents; None: no limit, every search as before, to
# the bit). The tube may move from its own place (1200 log2 of the scale) at most DOWN cents down (the
# bore sharp: the player lowers, which is easy) and UP cents up (the bore flat: the player raises, which
# is hard). From Ukshini & Dirckx 2023 (Applied Acoustics 206, 109309: on a Selmer alto under an
# artificial mouth a fingering's pitch spans ~60 c over the whole playable lip force and pressure,
# C#5 -80 to -20 c, D5 0 to +40) and Chen, Smith & Wolfe 2011 (JASA 129, 415: players lower far
# more easily than they raise): -50 / +25. A search that wants more stops at the bound and the entry
# says so (`clamped`, the cents left in `cents`): never another start, never another mode.
BEND = None


def bent(sc):
    """(the scale within BEND, whether a bound holds it)."""
    if BEND is None:
        return sc, False
    lo, hi = 2 ** (-BEND[0] / 1200), 2 ** (BEND[1] / 1200)
    return float(min(max(sc, lo), hi)), not (lo < sc < hi)


def in_tune(c, clamped):
    """The search's pitch test: within 3 cents, or held at the bend's bound (what is left is reported)."""
    return c is not None and (abs(c) < 3.0 or clamped)


class Renderer:
    """One Rust process serving render requests."""

    def __init__(self, exe=EXE):
        engine_stamp.check(exe)   # round 34: never a binary built from other sources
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


def gamma_of(inst, midi, dyn):
    """The dynamic's mouth pressure with v21's offset for the note, times v64's rest opening (what the
    scale multiplies, as the engine's `by_dynamic` does)."""
    p = m.params(m.LATEST)
    return (p["gamma"][dyn] + m.gamma_offset(p, midi, inst, dyn)) * m.rest_open(p, inst, midi, dyn)


def held_terms(y, f, lv):
    """The held note's level (dB re full scale, with the level `lv` applied) over 0.3 s to the
    note-off, and its power-weighted octave over the fundamental: `tilt_bands`' triangular
    weights in log2(f / f0), each band's cross-power with the whole from v29 (squared, a
    band's own power, before), as `synth`'s pivot."""
    a, b = int((m.PRE + 0.3) * m.SR), int((m.PRE + HELD) * m.SR)
    seg = y[a:b] * 10 ** (lv / 20)
    held_db = 10 * np.log10(np.mean(seg ** 2) + 1e-30)
    P = np.abs(np.fft.rfft(seg)) ** 2
    fr = np.arange(len(P)) * m.SR / len(seg)
    x = np.log2(np.clip(fr, f, max(m.TILT_TOP, f)) / f)
    top = int(np.ceil(x.max()))
    num = den = 0.0
    for L in range(top + 1):
        wgt = np.clip(1.0 - np.abs(x - L), 0.0, 1.0)
        if L == top:
            wgt = np.where(x >= L, 1.0, wgt)
        # v29: each band's cross-power with the whole (the bands overlap), so a tilt about the
        # pivot holds the power to first order; v24-v28's squared bands put it 0.1-0.4 octave off
        pw = float(np.sum(P * (wgt if m.params(m.LATEST)["piv_cross"] else wgt ** 2)))
        num += L * pw
        den += pw
    return float(held_db), float(num / max(den, 1e-30))


def finish(y, f, dyn, **kw):
    """An entry: the level that puts the held note at the dynamic's loudness, and the held
    note's two numbers there."""
    lv = TARGET_LUFS[dyn] - loudness.lufs(y, m.SR) if np.max(np.abs(y)) > 0 else 0.0
    held_db, piv = held_terms(y, f, lv) if np.max(np.abs(y)) > 0 else (-200.0, 0.0)
    return dict(kw, level=float(lv), held_db=held_db, piv=piv)


def tune_one(rend, work, inst, midi, dyn):
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = m.voice(midi, inst, m.params(m.LATEST))
    g0 = gamma_of(inst, midi, dyn)
    out = str(work / f"t-{inst}-{midi}-{dyn}.wav")

    def run(sc, gs, held, level=0.0, seed=None):
        seed = midi if seed is None else seed
        return rend(f"{inst} {midi} {dyn} {held} {out} scale={float(sc)!r} gamma={float(g0 * gs)!r} "
                    f"level={float(level)!r} seed={seed} sag=0 leak=0")

    def robust(sc, gs):
        n = 0
        for s in ROBUST_SEEDS:
            yr = run(sc, gs, ROBUST_HELD, seed=s)
            if not m.in_octave(octave.sounds_throughout(yr, m.SR, f, m.PRE + ROBUST_HELD), m.params(m.LATEST), inst, midi):
                break  # the seeds held before the first that does not (the search's measure)
            # and periodic as G8 asks (round 4: v17's embouchure wander made alto F#5 at the
            # scaled bore aperiodic over 0.4-1.2 s on three seeds of four at the old breath)
            if baselines.judge_note(yr, f)[1] <= -3.0:
                break
            n += 1
        return n

    first = None
    kept = None  # (seeds held, sc, gs, y, c): the most robust that passed on its own seed
    for start, gs in ((st, g) for st in STARTS for g in GAMMAS):
        sc, held = bent(start * f / v.f_mode)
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
            sc2, held = bent(sc / 2 ** (c / 1200))
            if sc2 == sc:
                break             # held at the bound: no further to go
            sc = sc2
            y = run(sc, gs, 0.8)
        if best is None:
            continue
        sc = best[0]
        held = bent(sc / 2 ** (best[1] / 1200))[1] and BEND is not None
        if KEEP_START is not None and abs(sc / (start * f / v.f_mode) - 1.0) > KEEP_START:
            continue
        yt = run(sc, gs, 0.8)
        c, h, f1 = baselines.judge_note(yt, f)
        if not (in_tune(c, held) and h > -3.0 and f1 > -30.0):
            continue
        if not m.in_octave(octave.sounds_at(yt, m.SR, f), m.params(m.LATEST), inst, midi):
            continue
        # the full note: what is left folded into the scale (no varispeed in the engine)
        for _ in range(4):
            y, c = mean_cents(run, sc, gs, f, midi)
            if c is None or abs(c) < 0.5:
                break
            sc2, held = bent(sc / 2 ** (c / 1200))
            if sc2 == sc:
                break
            sc = sc2
        c, h, f1 = baselines.judge_note(y, f)
        held = BEND is not None and c is not None and bent(sc / 2 ** (c / 1200))[1]
        if first is None:
            first = (sc, gs, y, c)
        ok = in_tune(c, held) and h > -3.0 and f1 > -30.0
        ok = ok and m.in_octave(octave.sounds_throughout(y, m.SR, f, m.PRE + HELD), m.params(m.LATEST), inst, midi)
        if ok:
            n = robust(sc, gs)
            if n == len(ROBUST_SEEDS):
                return finish(y, f, dyn, scale=float(sc), gs=float(gs),
                              cents=None if c is None else float(c), ok=True, seeds=n, **bend_terms(sc, held))
            if kept is None or n > kept[0]:
                kept = (n, sc, gs, y, c, held)
    if kept is not None:
        n, sc, gs, y, c, held = kept
        return finish(y, f, dyn, scale=float(sc), gs=float(gs),
                      cents=None if c is None else float(c), ok=False, seeds=n, **bend_terms(sc, held))
    if first is None:
        sc, gs = f / v.f_mode, 1.0
        y = run(sc, gs, HELD)
        c = cents_of(y, f)
    else:
        sc, gs, y, c = first
    return finish(y, f, dyn, scale=float(sc), gs=float(gs), cents=None if c is None else float(c), ok=False, seeds=0,
                  **bend_terms(sc, False))


def bend_terms(sc, held):
    """With a bend limit: the tube's move (cents) and whether the bound holds it; nothing without one
    (the entries as before)."""
    if BEND is None:
        return {}
    return {"move": float(1200 * np.log2(sc)), "clamped": bool(held)}


def repair_one(rend, work, inst, midi, dyn, entries):
    """A dynamic of a note that holds at no breath of its own: the breath of the nearest dynamic
    of the same note that does (its pressure and its scale; this dynamic's radiation, tilt and
    level), tried in order of distance, kept when it passes the same checks (`borrowed`). A
    note played a little louder in colour than its dynamic, on its pitch, beats one on the
    wrong pitch; the reference has no such case because it re-renders until it holds."""
    f = 440.0 * 2 ** ((midi - 69) / 12)
    g_this = gamma_of(inst, midi, dyn)
    i = DYNS.index(dyn)
    out = str(work / f"r-{inst}-{midi}-{dyn}.wav")
    others = sorted((d for d in DYNS if d != dyn), key=lambda d: (abs(DYNS.index(d) - i), -DYNS.index(d)))
    # this note's other dynamics first; then the neighbour notes' breath at each dynamic (this
    # note's own modes, its scale searched again from the stored start)
    cands = [(midi, d) for d in others] + [(k, d) for k in (midi - 1, midi + 1) for d in [dyn] + others]
    for k, d in cands:
        e = entries.get(f"{inst}/{k}/{d}")
        if not e or not e["ok"] or e.get("borrowed"):
            continue
        gs = gamma_of(inst, k, d) * e["gs"] / g_this
        own = entries[f"{inst}/{midi}/{dyn}"]
        sc = e["scale"] if k == midi else own["scale"]

        def run(sc, held, seed=midi):
            return rend(f"{inst} {midi} {dyn} {held} {out} scale={float(sc)!r} "
                        f"gamma={float(g_this * gs)!r} level=0.0 seed={seed} sag=0 leak=0")
        for _ in range(4):
            y, c = mean_cents(lambda q, _g, held, seed: run(q, held, seed), sc, None, f, midi)
            if c is None or abs(c) < 0.5:
                break
            sc = sc / 2 ** (c / 1200)
        c, h, f1 = baselines.judge_note(y, f)
        ok = c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0
        ok = ok and m.in_octave(octave.sounds_throughout(y, m.SR, f, m.PRE + HELD), m.params(m.LATEST), inst, midi)
        if not ok:
            continue
        def holds(yr):
            return m.in_octave(octave.sounds_throughout(yr, m.SR, f, m.PRE + ROBUST_HELD), m.params(m.LATEST), inst, midi) and baselines.judge_note(yr, f)[1] > -3.0
        n = sum(bool(holds(run(sc, ROBUST_HELD, s))) for s in ROBUST_SEEDS)
        if n == len(ROBUST_SEEDS):
            return finish(y, f, dyn, scale=float(sc), gs=float(gs), cents=float(c), ok=True,
                          seeds=n, borrowed=d if k == midi else f"{k}/{d}")
    return None


def main(argv):
    global ROBUST_SEEDS, HELD, PITCH_SEEDS, EXTRA, GAMMAS, STARTS, EXE, KEEP_START, BEND
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--only", default=None,
                    help="inst:midi[:dyn][,...] for a trial (a dynamic given: that dynamic alone)")
    ap.add_argument("--gammas", default=None, help="the mouth pressure's scales to try, comma-separated")
    ap.add_argument("--starts", default=None,
                    help="the scale search's starts, multiples of the note's own mode, comma-separated (default 1)")
    ap.add_argument("--keep-start", type=float, default=None,
                    help="the farthest the scale may move from its start, a fraction (round 13)")
    ap.add_argument("--bend", default=None,
                    help="DOWN,UP: the farthest the tube may move from its own place, cents (round 31; -50/+25 is "
                         "'50,25'); entries held at a bound are reported, with the cents left")
    ap.add_argument("--exe", default=None, help="another halitus_render.exe (a copy, so a build can run meanwhile)")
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
    if a.starts:
        STARTS = tuple(float(x) for x in a.starts.split(","))
    if a.exe:
        EXE = Path(a.exe)
    KEEP_START = a.keep_start
    if a.bend:
        BEND = tuple(float(x) for x in a.bend.split(","))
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
        # every failed entry, not only those that held on no seed (round 6: alto F#5 p held on
        # 2 of 16, tenor G4 p on 1; a neighbour dynamic's breath that holds on all 16 is the
        # better note — `repair_one` keeps the entry as it was when none does)
        jobs = [tuple(k.split("/")) for k, r in entries.items() if not r["ok"]]
        jobs = [(i_, int(m_), d_) for i_, m_, d_ in jobs if wanted(i_, m_, d_)]
    else:
        for inst in ("alto", "tenor"):
            lo, hi = RANGE[inst]
            for midi in range(lo, hi + 1):
                for dyn in DYNS:
                    if wanted(inst, midi, dyn):
                        jobs.append((inst, midi, dyn))
    rends = [Renderer(EXE) for _ in range(a.jobs)]
    t0 = time.time()

    def go(i_job):
        i, (inst, midi, dyn) = i_job
        if a.repair:
            r = repair_one(rends[i % len(rends)], work, inst, midi, dyn, entries)
            r = r or entries[f"{inst}/{midi}/{dyn}"]
            print(f"repair {inst} {midi} {dyn}: {'from ' + r['borrowed'] if r.get('borrowed') else 'none holds'}",
                  flush=True)
            return (inst, midi, dyn), r
        r = tune_one(rends[i % len(rends)], work, inst, midi, dyn)
        print(f"{inst} {midi} {dyn}: scale {r['scale']:.6f} gs {r['gs']} level {r['level']:+.1f} "
              f"held {r['held_db']:+.1f} piv {r['piv']:.2f} cents {r['cents']} "
              f"seeds {r['seeds']}/{len(ROBUST_SEEDS)} {'ok' if r['ok'] else 'FAILED'} "
              f"{'' if BEND is None else ('move %+.1f c%s ' % (r['move'], ' CLAMPED' if r['clamped'] else ''))}"
              f"({time.time() - t0:.0f} s)", flush=True)
        return (inst, midi, dyn), r

    # one renderer per worker: give each worker its own slice
    with ThreadPoolExecutor(a.jobs) as ex:
        slices = [[(k, j) for k, j in enumerate(jobs) if k % a.jobs == w] for w in range(a.jobs)]
        results = list(ex.map(lambda sl: [go(x) for x in sl], slices))
    for sl in results:
        for (inst, midi, dyn), r in sl:
            entries[f"{inst}/{midi}/{dyn}"] = r
    for r in rends:
        r.close()
    failed = sorted(k for k, r in entries.items() if not r["ok"])
    table = halitus_tuning_rs.from_entries(entries)
    out_json.write_text(json.dumps({"entries": entries, "failed": failed}, indent=1), encoding="utf-8")
    note = ("Failed (played as their first full render): " + ", ".join(failed)) if failed else "Every entry passed."
    if a.write or not a.only:
        halitus_tuning_rs.write(table, "tuned on the Rust voice by tune_halitus.py", note)
    print(f"{len(entries)} entries, {len(failed)} failed: {failed}")
    if BEND is not None:
        held = sorted(k for k, r in entries.items() if r.get("clamped"))
        print(f"bend -{BEND[0]:g} / +{BEND[1]:g} c: {len(held)} held at a bound (cents left): "
              + ", ".join(f"{k} {entries[k]['cents']:+.1f}" if entries[k]["cents"] is not None else f"{k} -" for k in held))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
