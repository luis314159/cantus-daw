"""The owner's listening folder for the deep analysis: matched pairs of one note, the
recording, STK's baseline and the modal model (and, beside them, every step of the model), at
-23 LUFS, with a Spanish LEEME.md. Never in the repository; never in cantus-work/listen.

    python -I listen.py <out dir> [--model modal:v9] [--previous v7] [--steps v8,v9]

Round 2 (`docs/winds/analysis.md` 7): each folder holds `real`, `stk`, `anterior` (the
model the owner judged last, `--previous`) and `modelo` (the newest), and `pasos/paso-vN` for
this round's steps only (the earlier ones are in the first round's folder: the chat's zip has
to stay under 30 MB). `datos.js` gives the page (`escuchar.html`) the clips, their lengths and
the steps with their Spanish descriptions (`STEP_DESC`), so nothing about them is hard-coded
there.

Each pair is one reference take (anechoic Iowa or a close studio take, the rooms named in
LEEME) and the models rendered at the same note, dynamic and held length (the recording's from
onset to the start of its release). Every clip is matched to -23 LUFS integrated (BS.1770, the
lab's meter) and written as 24-bit WAV; a clip whose sample peak would pass -1 dBFS is turned
down and said so in `pairs.json`.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))

import deep  # noqa: E402
from soundlab import audio, loudness  # noqa: E402

SR = 48000
TARGET = -23.0
# (folder, group, midi, dyn, set, art): notes chosen where the reference is cleanest
PAIRS = [
    ("01-alto-LaB4-ff", "alto", 68, "ff", "iowa-alto-1997", "nonvib"),
    ("02-alto-DoS4-mf", "alto", 61, "mf", "tinysol-alto", "nonvib"),
    ("03-alto-DoS4-pp", "alto", 61, "pp", "tinysol-alto", "nonvib"),
    ("04-alto-LaB3-ff", "alto", 56, "ff", "iowa-alto-1997", "nonvib"),
    ("05-tenor-RE3-f", "tenor", 50, "f", "vcsl-tenor-brett", "nonvib"),
    # the player's vibrato (Iowa, anechoic) against the model's jaw vibrato (render(vib=True));
    # STK's is left plain: its vibrato is a sine on the pitch only, which is what is compared
    ("07-alto-LaB4-ff-vibrato", "alto", 68, "ff", "iowa-alto-1997", "vib"),
]


def match(y, target=TARGET):
    y = np.asarray(y, float)
    L = loudness.lufs(y, SR)
    g = 10 ** ((target - L) / 20)
    z = y * g
    pk = float(np.max(np.abs(z)))
    note = None
    if pk > 10 ** (-1 / 20):
        z *= 10 ** (-1 / 20) / pk
        note = f"bajado {20 * np.log10(pk) + 1:.1f} dB para no pasar -1 dBFS"
    return z, round(float(loudness.lufs(z, SR)), 2), note


def find_ref(group, midi, dyn, s, art):
    for r in deep.catalogue():
        if r["inst"] == s and r["note"] == midi and r["dyn"] == dyn and r["art"] == art:
            return r
    return None


# what each step adds, for the owner (Spanish): one measured difference each
STEP_DESC = {
    "v7": "El modelo de la vuelta anterior (el que escuchaste).",
    "v8": "Afinación que oye la octava: el modelo ya no puede tocar una nota una octava arriba "
          "(en v6-v7 La♭3 y el Re3 del tenor sonaban en el segundo registro).",
    "v9": "+ el color corregido como lo oye el oído: más cuerpo entre 315 y 630 Hz, menos dureza "
          "cerca de 800 Hz, 1.3 kHz y 5-6 kHz (medido contra grabaciones, a igual sonoridad).",
    "v10": "+ el final: los primeros 20 dB igual, y luego se apaga suave hasta -70 dB en vez de "
           "cortarse de golpe a -35 dB.",
    "v11": "+ el tubo como uno real medido (UNSW): las resonancias siguen la serie 1:2:3 solo "
           "hasta ~760 Hz (tenor) y ~1 kHz (alto); arriba quedan irregulares, como en el "
           "saxofón medido. Menos «brillo de metal» en los medios.",
    "v12": "+ el color vuelto a medir tras v11, ahora por dinámica: el pp del alto estaba "
           "7-11 dB más brillante que las grabaciones entre 1.8 y 3.6 kHz.",
}


def build(out, model="modal", steps=(), previous=None):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    made = []
    for folder, group, midi, dyn, s, art in PAIRS:
        r = find_ref(group, midi, dyn, s, art)
        if not r:
            print("  no reference for", folder)
            continue
        x, _ = audio.read(deep.ref_root() / r["path"], SR, channels=1)
        x = x[:, 0]
        t_on, t_end, *_ = deep.windows(x / np.max(np.abs(x)), SR)
        x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
        held = max(1.0, t_end - t_on - 0.15)
        # how long the player takes to let go, copied like the held length (v13 on; earlier
        # versions ignore it): the release's shape is the model's, its length the take's
        rel = deep.release_s(x)
        rel = rel if np.isfinite(rel) else None
        d = out / folder
        d.mkdir(exist_ok=True)
        clips = {"real": x}
        clips["stk"] = deep.renderer("stk")(midi, dyn, held)[0]
        vb = "+vib" if art == "vib" else ""
        if previous:
            clips["anterior"] = deep.renderer(f"modal:{previous}{vb}")(midi, dyn, held, inst=group, release_s=rel)[0]
        clips["modelo"] = deep.renderer(model + vb)(midi, dyn, held, inst=group, release_s=rel)[0] \
            if model.startswith("modal") else None
        latest = model.split(":", 1)[1] if ":" in model else None
        for st in (steps if art != "vib" else ()):
            if st != latest:                   # the newest step is `modelo` itself: no copy
                clips[f"paso-{st}"] = deep.renderer(f"modal:{st}")(midi, dyn, held, inst=group, release_s=rel)[0]
        info = {"folder": folder, "reference": r["path"], "credit": r.get("credit"), "licence": r.get("licence"),
                "note": midi, "dyn": dyn, "held_s": round(held, 2),
                "release_s": None if rel is None else round(rel, 3), "clips": {}}
        from soundlab import octave
        for name, y in clips.items():          # every clip sounds its note (analysis 7.1)
            if y is not None and name != "real" and name != "stk":
                ok, f0, oe = octave.sounds_throughout(np.asarray(y, float), SR, deep.midi_hz(midi), held)
                if not ok:
                    print(f"  WARNING {folder} {name}: shs {f0:.1f} Hz, odd/even {oe:+.1f} dB")
                info.setdefault("octave", {})[name] = {"sounds": ok, "shs_f0": round(f0, 2), "odd_even_db": round(oe, 2)}
        for name, y in clips.items():
            if y is None:
                continue
            z, L, note = match(y)
            sub = "" if not name.startswith("paso") else "pasos/"
            p = d / f"{sub}{name}.wav"
            p.parent.mkdir(exist_ok=True)
            audio.write(p, z[:, None], SR)
            info["clips"][name] = {"file": f"{sub}{name}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        if latest in steps and "modelo" in info["clips"] and art != "vib":
            info["clips"][f"paso-{latest}"] = dict(info["clips"]["modelo"])
        made.append(info)
        print("  ", folder, {k: v["lufs"] for k, v in info["clips"].items()})
    (out / "pairs.json").write_text(json.dumps(made, indent=1, ensure_ascii=False), encoding="utf-8")
    write_data(out, made, model, steps, previous)
    return made


def write_data(out, made, model, steps, previous):
    """datos.js: what the page needs, from pairs.json's records."""
    latest = model.split(":", 1)[1] if ":" in model else "modelo"
    data = {"latest": latest, "previous": previous or "",
            "steps": [{"key": f"paso-{st}", "version": st, "label": f"Paso {st}", "desc": STEP_DESC.get(st, "")}
                      for st in steps],
            "folders": {m["folder"]: {"dur": max(c["s"] for c in m["clips"].values()), "held": m["held_s"],
                                      "clips": {k: {"file": c["file"]} for k, c in m["clips"].items()},
                                      "octave": m.get("octave", {})} for m in made}}
    (out / "datos.js").write_text("// written by listen.py: the clips and the steps\nwindow.ESCUCHA_DATA = "
                                  + json.dumps(data, indent=1, ensure_ascii=False) + ";\n", encoding="utf-8")


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    model = argv[argv.index("--model") + 1] if "--model" in argv else "modal"
    steps = tuple(argv[argv.index("--steps") + 1].split(",")) if "--steps" in argv else ()
    previous = argv[argv.index("--previous") + 1] if "--previous" in argv else None
    if "--data-only" in argv:                  # datos.js again from pairs.json, nothing rendered
        made = json.loads((Path(argv[0]) / "pairs.json").read_text(encoding="utf-8"))
        write_data(Path(argv[0]), made, model, steps, previous)
        return 0
    build(argv[0], model, steps, previous)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
