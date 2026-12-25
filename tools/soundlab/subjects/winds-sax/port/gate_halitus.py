"""Halitus's gates against the reference (port plan §5; MODELLING G8, G9): the Rust voice
(`examples/halitus_render.rs`, the shipped tuning table, no overrides) measured by the same
Python estimators the model was judged with.

- **G8, the ladder**: the 36 notes of `test_winds_modal.Ladder` (alto 56 61 66 68 73 78, tenor
  46 50 55 60 65 70 at pp, mf, ff) and the same notes at p and f, 3 s held: each must sound its
  note within 3 cents (`baselines.judge_note`) and in its octave on every second of it
  (`octave.sounds_throughout`). The reference's own exceptions (alto 73 pp, tenor 70 pp: no
  note at any breath) are reported, not hidden.
- **The listening set and G9**: the seven clips of `escucha5\\` (round 5) rendered at their
  takes' held lengths (07 with the jaw's vibrato, 02 a second time with «Aire» at +9 dB), read by
  `lab.py listen`'s battery against the same takes as `battery-v20.json` (its gates: the pitch,
  the attack's rise, round 4's AIR, GRAIN and BLUNT, round 5's DRY), and each reading of the Rust
  render against the Python's fixed v27 renders (`escucha5`'s `modelo.wav` and «Aire» step) in
  JNDs: the port's distance.
- **The Rust listening set**: the seven renders matched to -23 LUFS (peak at most -1 dBFS),
  24-bit, in `<escucha-rust>`, for the owner's ear.

    python -I tools/soundlab/subjects/winds-sax/port/gate_halitus.py <work dir> [--escucha <dir>]
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parents[2]))
import baselines  # noqa: E402
import modal_sax as m  # noqa: E402
from soundlab import audio, battery, loudness, octave  # noqa: E402
from tune_halitus import Renderer  # noqa: E402

LADDER = {"alto": [56, 61, 66, 68, 73, 78], "tenor": [46, 50, 55, 60, 65, 70]}
REFERENCE_FAILS = {("alto", 73, "pp"), ("tenor", 70, "pp")}
HELD = 3.0
SEEDS = []
ANALYSIS = Path("F:/projects/winds-analysis")
# The takes the port is read against (`battery-v20.json`: the pairs' takes), and the Python
# reference's renders: round 5's listening folder (`escucha5\\`, v27: each clip's `modelo.wav`
# and the «Aire» step's `pasos/paso-aire.wav`)
SPEC = "battery-v20.json"
ESCUCHA_PY = ANALYSIS / "escucha5"
LISTEN = [  # name, folder (the take's), inst, midi, dyn, vibrato, «Aire» dB
    ("01-alto-LaB4-ff", "01-alto-LaB4-ff", "alto", 68, "ff", False, 0.0),
    ("02-alto-DoS4-mf", "02-alto-DoS4-mf", "alto", 61, "mf", False, 0.0),
    ("02-alto-DoS4-mf-aire", "02-alto-DoS4-mf", "alto", 61, "mf", False, 9.0),
    ("03-alto-DoS4-pp", "03-alto-DoS4-pp", "alto", 61, "pp", False, 0.0),
    ("04-alto-LaB3-ff", "04-alto-LaB3-ff", "alto", 56, "ff", False, 0.0),
    ("05-tenor-RE3-f", "05-tenor-RE3-f", "tenor", 50, "f", False, 0.0),
    ("07-alto-LaB4-ff-vibrato", "07-alto-LaB4-ff-vibrato", "alto", 68, "ff", True, 0.0),
]


TABLE = {}


def over(inst, midi, dyn):
    """With `--table <tuning.json>`, the entry as the example's override (the same numbers the
    shipped table holds, without rebuilding the example); else nothing."""
    e = TABLE.get(f"{inst}/{midi}/{dyn}")
    if not e:
        return ""
    p = m.params(m.LATEST)
    g = (p["gamma"][dyn] + m.gamma_offset(p, midi, inst, dyn)) * m.rest_open(p, inst, midi, dyn) * e["gs"]
    return (f" scale={e['scale']!r} gamma={g!r} level={e['level']!r} held={e.get('held_db', -200.0)!r}"
            f" piv={e.get('piv', 0.0)!r}")


def ladder(rend, work):
    rows, fails = [], []
    for inst, notes in LADDER.items():
        for midi in notes:
            f = 440.0 * 2 ** ((midi - 69) / 12)
            for dyn in ("pp", "p", "mf", "f", "ff"):
                out = work / f"g8-{inst}-{midi}-{dyn}.wav"
                ok = True
                for seed in (SEEDS or [midi]):
                    y = rend(f"{inst} {midi} {dyn} {HELD} {out} seed={seed}" + over(inst, midi, dyn))
                    c, h, f1 = baselines.judge_note(y, f)
                    r8 = octave.sounds_throughout(y, m.SR, f, m.PRE + HELD)
                    # round 12: with the reference's per-note floor on the odd partials
                    thr, f_heard = m.in_octave(r8, m.params(m.LATEST), inst, midi), r8[1]
                    ok = ok and c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0 and thr
                    if not ok:
                        break
                core = dyn in ("pp", "mf", "ff")
                rows.append((inst, midi, dyn, core, ok, c, f_heard))
                if not ok:
                    fails.append((inst, midi, dyn, core))
    lines = [f"G8, the ladder (Rust voice, shipped tuning; {HELD:.0f} s held, seeds {SEEDS or 'the key'}; "
             "* = one of the 36 core notes)"]
    for inst, midi, dyn, core, ok, c, fh in rows:
        cs = "  --  " if c is None else f"{c:+6.2f}"
        mark = "*" if core else " "
        ref = "  (the reference fails it too)" if (inst, midi, dyn) in REFERENCE_FAILS else ""
        lines.append(f"  {mark} {inst:5s} {midi:3d} {dyn:2s}  {cs} ct  heard {fh:8.2f} Hz  {'ok' if ok else 'FAIL'}{ref}")
    core_fail = [x for x in fails if x[3]]
    core_new = [x for x in core_fail if x[:3] not in REFERENCE_FAILS]
    lines.append(f"  core 36: {36 - len(core_fail)} pass; failing {[x[:3] for x in core_fail]}; "
                 f"beyond the reference's two: {[x[:3] for x in core_new]}")
    lines.append(f"  all 60: {60 - len(fails)} pass")
    return lines, core_new


def listening(rend, work, escucha):
    pairs = {p["folder"]: p for p in json.loads((ANALYSIS / "escucha" / "pairs.json").read_text(encoding="utf-8"))}
    spec = json.loads((ANALYSIS / SPEC).read_text(encoding="utf-8"))
    by_name = {n["name"]: n for n in spec["notes"]}
    notes, lines = [], ["", "The listening set: each reading, Rust against the Python renders of escucha5 (v27, fixed; JNDs: the port's distance)"]
    escucha.mkdir(parents=True, exist_ok=True)
    for name, folder, inst, midi, dyn, vib, aire in LISTEN:
        held = pairs[folder]["held_s"]
        out = work / f"listen-{name}.wav"
        extra = f" vib={m.VIB['vib_cents']} rate={m.VIB['vib_rate']}" if vib else ""
        extra += f" aire={aire!r}" if aire else ""
        y = rend(f"{inst} {midi} {dyn} {held} {out} seed=0{extra}" + over(inst, midi, dyn))
        z, lufs, note = match(y)
        audio.write(escucha / f"{name}.wav", z, m.SR, subtype="PCM_24")
        if aire:  # the same note with «Aire»: the Python's own step render, the same takes
            n = dict(by_name[folder], name=name)
            py_path = str(ESCUCHA_PY / folder / "pasos" / "paso-aire.wav")
        elif folder in by_name:
            n = dict(by_name[folder])
            py_path = str(ESCUCHA_PY / folder / "modelo.wav")
        else:  # 07: the vibrato's take alone (Iowa, anechoic), the Python's render from escucha4
            ref = Path("F:/projects/cantus-refs") / pairs[folder]["reference"]
            n = {"name": folder, "midi": midi, "refs": [str(ref)], "anechoic": [True]}
            py_path = str(ESCUCHA_PY / folder / "modelo.wav")
        n["model"] = str(out)
        notes.append(n)
        f0 = 440.0 * 2 ** ((midi - 69) / 12)
        rr = battery.readings(y, m.SR, f0, anechoic=True)
        rp = battery.readings(audio.read(py_path, m.SR, channels=1)[0][:, 0], m.SR, f0, anechoic=True)
        d = {k: battery.jnd(k, rr[k], rp[k]) for k in rr if not k.startswith("_") and k in rp}
        d = {k: v for k, v in d.items() if np.isfinite(v)}
        worst = sorted(d.items(), key=lambda kv: -kv[1])[:4]
        lines.append(f"  {name:26s} median {np.median(list(d.values())):4.2f} JND, rise Rust {rr['rise_ms']:.0f} ms / "
                     f"Python {rp['rise_ms']:.0f} ms; worst " + ", ".join(f"{k} {v:.1f}" for k, v in worst)
                     + f"; -23 LUFS: {lufs}{' (' + note + ')' if note else ''}")
    man = work / "battery-rust.json"
    man.write_text(json.dumps({"notes": notes}, indent=1), encoding="utf-8")
    txt, fails, _ = battery.run(man, work / "battery-rust.txt")
    lines += ["", f"lab.py listen on the Rust renders (the same takes as {SPEC}):"]
    lines += ["  " + x for x in txt.splitlines()[:40]]
    return lines, fails


def match(y, target=-23.0):
    y = np.asarray(y, float)
    z = y * 10 ** ((target - loudness.lufs(y, m.SR)) / 20)
    pk = float(np.max(np.abs(z)))
    note = None
    if pk > 10 ** (-1 / 20):
        z *= 10 ** (-1 / 20) / pk
        note = f"lowered {20 * np.log10(pk) + 1:.1f} dB to stay under -1 dBFS"
    return z, round(float(loudness.lufs(z, m.SR)), 2), note


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--escucha", default=str(ANALYSIS / "escucha-rust"))
    ap.add_argument("--skip-ladder", action="store_true")
    ap.add_argument("--table", default=None, help="tuning.json: its entries as overrides")
    ap.add_argument("--seeds", type=int, default=1, help="the ladder at this many seeds (8 s held)")
    ap.add_argument("--exe", default=None, help="another halitus_render.exe (a copy, so a build can run meanwhile)")
    a = ap.parse_args(argv)
    if a.table:
        TABLE.update(json.loads(Path(a.table).read_text(encoding="utf-8"))["entries"])
    global HELD, SEEDS
    if a.seeds > 1:
        HELD, SEEDS = 8.0, list(range(a.seeds))
    work = Path(a.work)
    work.mkdir(parents=True, exist_ok=True)
    rend = Renderer(Path(a.exe)) if a.exe else Renderer()
    try:
        lines, core_new = ([], []) if a.skip_ladder else ladder(rend, work)
        (work / "gates-ladder.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
        more, fails = listening(rend, work, Path(a.escucha))
    finally:
        rend.close()
    txt = "\n".join(lines + more) + "\n"
    (work / "gates.txt").write_text(txt, encoding="utf-8")
    print(txt)
    return 1 if core_new or fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
