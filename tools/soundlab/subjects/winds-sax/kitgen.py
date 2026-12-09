"""The saxophone's blind kits (winds W0), through the lab's `kit.py` (ADR 0160's guarantees:
loudness-matched, random file names, a veiled table, catch questions, the key beside the kit).

    python -I kitgen.py calibration <root> [--notes 3] [--cues noise,tilt] [--no-baselines]
    python -I kitgen.py calibration <root> --from-stage      # the kit again from the staged clips
    python -I kitgen.py gate <root> --model stk|cyclone|<dir of sax-<midi>-<dyn>.wav>
    python -I kitgen.py judge <root>/calibration-kit-key <results.json>... [--stage <dir>]

**calibration** — the owner's first session (winds-design.md §5.1): a few real notes from the
subject's references, each made worse in one cue at a time by the degradation ladder
(`soundlab/ladder.py`, every step of every cue), and the two baselines (`baselines.py`: STK's
Saxofony and the cyclone bore) on the same notes; every trial is a pair "the variant" / "the
recording", asked "which one is the recording?". The trials' ids are drawn at random and the page
shuffles them, so nothing on screen or in a file name tells a cue. Writes
`<root>/stage-calibration/{variant,recording}/` (the clips before matching), the kit in
`<root>/calibration-kit/` and its key in `<root>/calibration-kit-key/`: kit.py's `key.json`
and `ladder.json` (each trial: its note, its cue and step or its baseline, and the lab's reading
of the cue before and after) — what `soundlab/judge.py` reads with the owner's results.

**gate** — the subject's `listening` section: 16 notes (8 alto, 8 tenor, across the range and
the dynamics) of a model against the recording, staged where the subject names them
(`$SOUNDLAB_LISTEN/winds-w0/gate/`), the kit in `<root>/gate-kit/`. W1's model renders the notes
`gate.json` (in the key folder) lists; `--model stk` or `cyclone` is the dry run.

No audio goes into the repository: every folder here is under `<root>` (the work folder).
"""
import json
import secrets
import shutil
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))

import baselines as B  # noqa: E402
from soundlab import audio, kit, ladder  # noqa: E402
from soundlab.notes import onset_end  # noqa: E402
from soundlab.subject import Subject, expand  # noqa: E402

SR = 48000
LEAD_S = 0.15       # kept before the onset
NOTE_S = 3.4        # kept after it (the kit cuts at max_s = 3 s)
TAIL_S = 0.2        # the cut's fade
# the calibration's notes, in order of choice: (instrument, articulation, dynamic, MIDI wanted)
CAL_PICKS = [("iowa-alto-1997", "nonvib", "ff", 67), ("vcsl-tenor-brett", "vib", "mf", 58),
             ("iowa-alto-1997", "vib", "ff", 74), ("vcsl-tenor-brett", "nonvib", "mf", 62),
             ("vcsl-tenor-brett", "nonvib", "f", 52)]
DYN_MODEL = {"pp": "pp", "p": "p", "mf": "mf", "f": "f", "ff": "ff"}


def subject():
    return Subject(HERE / "subject.json")


def refs(s):
    return s.catalogue()


def pick(cat, inst, art, dyn, midi, taken=()):
    """The catalogue entry of that instrument, articulation and dynamic nearest to `midi` (the
    dynamic relaxed if none has it), not already taken."""
    for strict in (True, False):
        c = [e for e in cat if e["inst"] == inst and e["art"] == art and (e["dyn"] == dyn or not strict)
             and e["path"] not in taken]
        if c:
            return min(c, key=lambda e: (abs(e["note"] - midi), e["path"]))
    return None


def load_note(s, e):
    """The reference as the kit hears it: mono (the channels' mean), 48 kHz, from LEAD_S before
    its onset to NOTE_S after, the cut faded over TAIL_S."""
    x, sr = audio.read(s.ref_root() / e["path"], SR)
    m = x.mean(axis=1) if x.ndim == 2 else x
    _, _, t_on, _, _ = onset_end(m, SR)
    a = max(int((t_on - LEAD_S) * SR), 0)
    y = m[a:int((t_on + NOTE_S) * SR)].copy()
    n = int(TAIL_S * SR)
    if len(y) > (NOTE_S + LEAD_S - 0.05) * SR:
        y[-n:] *= np.cos(0.5 * np.pi * np.arange(n) / n) ** 2
    return y


def write(path, y):
    path.parent.mkdir(parents=True, exist_ok=True)
    audio.write(path, np.asarray(y, float)[:, None], SR)



def opaque_ids(n, prefix):
    """n trial ids in a random order: the id says nothing of the trial."""
    ids = [f"{prefix}{i:02d}" for i in range(1, n + 1)]
    secrets.SystemRandom().shuffle(ids)
    return ids


def listening_for(s, items, stage, kit_prefix, n_lang_name, voices=("variant", "recording")):
    """The subject's listening section with these items, the voices read from `stage/<voice>`
    (the first voice standing in for the subject's "model")."""
    L = json.loads(json.dumps(s.d["listening"]))
    L["kit_prefix"] = kit_prefix
    L["items"] = items
    L["voices"] = {v: {"dir": str(stage / v), "files": {it: f"{it}.wav" for it in items}} for v in voices}
    L["pref"] = [list(voices)]
    L["page"]["pairs"] = [list(voices)]
    for lang in ("es", "en"):
        t = L["page"]["text"][lang]
        t[f"voice_{voices[0]}"] = t.pop("voice_model")
    L["page"]["items"] = {lang: {it: n_lang_name[lang].format(i=i) for i, it in enumerate(sorted(items), 1)}
                          for lang in ("es", "en")}
    return L


def build_kit(s, L, out, log):
    s.d = dict(s.d, listening=L)
    out = Path(out)
    shutil.rmtree(out, ignore_errors=True)
    return kit.build(s, out, flac=True, log=log)


def calibration(root, n_notes=3, cues=None, with_baselines=True, log=print):
    s = subject()
    cat = refs(s)
    root = Path(root)
    stage = root / "stage-calibration"
    shutil.rmtree(stage, ignore_errors=True)
    notes, taken = [], set()
    for inst, art, dyn, midi in CAL_PICKS:
        if len(notes) == n_notes:
            break
        e = pick(cat, inst, art, dyn, midi, taken)
        if e:
            notes.append(e)
            taken.add(e["path"])
    trials = []          # (variant y, recording y, key entry)
    for e in notes:
        x = load_note(s, e)
        log(f"note {e['path']} ({e['note']}, {e['dyn']}, {e['art']}): the ladder")
        ctx = ladder.Ctx(x, SR, s.f_range, e["note"])
        for cue, step, tag, y, k in ladder.build(ctx, cues):
            trials.append((y, x, dict(k, kind="ladder", tag=tag, note=e)))
        if with_baselines:
            for model in ("stk", "cyclone"):
                y, info = B.MODELS[model](e["note"], DYN_MODEL.get(e["dyn"], "mf"), NOTE_S - 0.4)
                y = np.concatenate([np.zeros(int(LEAD_S * SR)), y])
                trials.append((y, x, {"kind": "baseline", "model": model, "info": info, "note": e,
                                      "tag": f"baseline-{model}"}))
    ids = opaque_ids(len(trials), "c")
    key = {}
    for it, (y, x, k) in zip(ids, trials):
        write(stage / "variant" / f"{it}.wav", y)
        write(stage / "recording" / f"{it}.wav", x)
        key[it] = k
    (stage / "trials.json").write_text(json.dumps({"cues": {c: [None if np.isneginf(v) else v for v in st]
                                                            for c, st in (cues or ladder.CUES).items()},
                                                   "trials": key}, indent=1, ensure_ascii=False, default=float),
                                       encoding="utf-8")
    return calibration_kit(root, log)


def calibration_kit(root, log=print):
    """The calibration kit from a staged calibration (`<root>/stage-calibration`, its
    `trials.json`): kit.py's matching and blinding, the ladder's key beside kit.py's."""
    s = subject()
    root = Path(root)
    stage = root / "stage-calibration"
    staged = json.loads((stage / "trials.json").read_text(encoding="utf-8"))
    ids = sorted(staged["trials"])
    L = listening_for(s, ids, stage, "sax-cal", {"es": "Nota {i}", "en": "Note {i}"})
    for lang in ("es", "en"):
        L["page"]["text"][lang]["howlong"] = {"es": "Dura unos {m} minutos. Tus respuestas se guardan en este navegador.",
                                              "en": "It takes about {m} minutes. Your answers are kept in this browser."}[lang].format(
            m=int(round((len(ids) + L.get("catch", 2)) * L["page"]["secs"]["pref"] / 60.0)))
    out = root / "calibration-kit"
    kit_id = build_kit(s, L, out, log)
    key_dir = Path(str(out) + "-key")
    (key_dir / "ladder.json").write_text(json.dumps(dict(staged, kit=kit_id), indent=1, ensure_ascii=False),
                                         encoding="utf-8")
    log(f"{len(ids)} trials + {L.get('catch', 2)} catches; the ladder's key in {key_dir / 'ladder.json'}")
    return out


# the gate's 16 notes: 8 alto, 8 tenor, across the range and the dynamics
GATE_PICKS = ([("iowa-alto-1997", ("nonvib", "vib")[i % 2], "ff", m) for i, m in enumerate((52, 56, 60, 64, 68, 72, 76, 79))] +
              [("vcsl-tenor-brett", a, d, m) for a, d, m in (("nonvib", "mf", 46), ("vib", "mf", 50), ("nonvib", "f", 54),
                                                             ("vib", "mf", 58), ("nonvib", "mf", 62), ("nonvib", "f", 66),
                                                             ("vib", "mf", 70), ("nonvib", "f", 74))])


def gate(root, model, log=print):
    s = subject()
    cat = refs(s)
    L = s.d["listening"]
    items = L["items"]
    dirs = {v: Path(expand(L["voices"][v]["dir"], s)) for v in L["voices"]}
    for d in dirs.values():
        shutil.rmtree(d, ignore_errors=True)
    taken, plan = set(), {}
    for it, (inst, art, dyn, midi) in zip(items, GATE_PICKS):
        e = pick(cat, inst, art, dyn, midi, taken)
        if e is None:
            raise SystemExit(f"no reference for {inst} {art} {dyn} near {midi}")
        taken.add(e["path"])
        x = load_note(s, e)
        write(dirs["recording"] / L["voices"]["recording"]["files"][it], x)
        if model in B.MODELS:
            y, _ = B.MODELS[model](e["note"], DYN_MODEL.get(e["dyn"], "mf"), NOTE_S - 0.4)
            y = np.concatenate([np.zeros(int(LEAD_S * SR)), y])
        else:
            y, _ = audio.read(Path(model) / f"sax-{e['note']}-{e['dyn']}.wav", SR, channels=1)
            y = y[:, 0]
        write(dirs["model"] / L["voices"]["model"]["files"][it], y)
        plan[it] = {"note": e, "render": f"sax-{e['note']}-{e['dyn']}.wav"}
        log(f"  {it}: {e['path']} ({e['note']}, {e['dyn']})")
    out = Path(root) / "gate-kit"
    kit_id = build_kit(s, L, out, log)
    (Path(str(out) + "-key") / "gate.json").write_text(json.dumps({"kit": kit_id, "model": str(model), "items": plan},
                                                                  indent=1, ensure_ascii=False), encoding="utf-8")
    return out


def main(argv):
    if len(argv) >= 2 and argv[0] == "calibration" and "--from-stage" in argv:
        calibration_kit(argv[1])
        return 0
    if len(argv) >= 2 and argv[0] == "calibration":
        n = int(argv[argv.index("--notes") + 1]) if "--notes" in argv else 3
        cues = None
        if "--cues" in argv:
            cues = {c: ladder.CUES[c] for c in argv[argv.index("--cues") + 1].split(",")}
        calibration(argv[1], n, cues, "--no-baselines" not in argv)
        return 0
    if len(argv) >= 2 and argv[0] == "gate":
        if "--model" not in argv:
            print("gate: --model stk|cyclone|<dir>")
            return 2
        gate(argv[1], argv[argv.index("--model") + 1])
        return 0
    if len(argv) >= 3 and argv[0] == "judge":
        from soundlab import judge
        return judge.main(argv[1:])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
