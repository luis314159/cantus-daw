"""The owner's listening folder for W2 (`tools/listen/README.md`'s page, the saxophone's
`listen.py` as the model): per note, the real take beside the model, every clip at -23 LUFS,
a blind A/B against the real take, the model's steps, and the Spanish texts. Never in the
repository.

    python -I listen_w2.py <out dir> [--steps clarinet:v1,...,clarinet:v5] [--model clarinet:v4] [--flute flute:v2]

Each folder is one reference take (the anechoic Iowa take where there is one: M6, M50) and the
models rendered at its note and dynamic for its held length. The newest clarinet version is
"modelo"; the earlier ones are steps. The flute folders, if asked, carry the flute's model.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
import w2common as C  # noqa: E402
import deep  # noqa: E402
import deep_w2  # noqa: E402
from soundlab import audio, loudness, octave  # noqa: E402

SR = C.SR
TARGET = -23.0
NOTE_ES = ("Do", "Do♯", "Re", "Mi♭", "Mi", "Fa", "Fa♯", "Sol", "La♭", "La", "Si♭", "Si")
DYN_ES = {"pp": "pp", "p": "p", "mf": "mf", "f": "f", "ff": "ff"}
SET_ES = {"iowa": ("Iowa (anecoica)", "anecoica, sin sala"), "tinysol": ("TinySOL (IRCAM)", "estudio, sala corta"),
          "gs": ("Good-sounds (MTG)", "estudio")}
INST_ES = {"clarinet": "Clarinete", "flute": "Flauta"}
# (folder, instrument, midi, dyn, set, what to listen for)
PAIRS = [
    ("01-clarinete-Sol3-mf", "clarinet", 55, "mf", "iowa-clarinet",
     "Registro grave (chalumeau): el clarinete real casi no tiene armónicos pares (2.º, 4.º): por eso suena «hueco». "
     "¿El modelo tiene ese hueco?"),
    ("02-clarinete-Sib3-ff", "clarinet", 58, "ff", "iowa-clarinet",
     "Grave y fuerte: los impares (3.º, 5.º) casi tan fuertes como el primero. Escucha el ataque y el brillo."),
    ("03-clarinete-Re4-pp", "clarinet", 62, "pp", "iowa-clarinet",
     "Un pp: casi solo el primer armónico. ¿El modelo es tan dulce y tan quieto?"),
    ("04-clarinete-Sol4-mf", "clarinet", 67, "mf", "tinysol-clarinet",
     "Notas de garganta (throat): en el clarinete real suenan menos llenas que el resto."),
    ("05-clarinete-Mi5-mf", "clarinet", 76, "mf", "iowa-clarinet",
     "Registro clarín (con la llave de registro, sonando la duodécima): aquí los pares vuelven; "
     "el color cambia respecto al grave."),
    ("06-clarinete-La5-ff", "clarinet", 81, "ff", "iowa-clarinet",
     "Clarín agudo y fuerte."),
]
FLUTE_PAIRS = [
    ("07-flauta-Re4-mf", "flute", 62, "mf", "iowa-flute",
     "La flauta: mucho más soplo que una caña, y el soplo es parte del sonido."),
    ("08-flauta-Fa5-mf", "flute", 77, "mf", "iowa-flute", "Segunda octava (soplando más rápido)."),
]


def note_es(m):
    return f"{NOTE_ES[m % 12]}{m // 12 - 1}"


def match(y):
    y = np.asarray(y, float)
    L = loudness.lufs(y, SR)
    z = y * 10 ** ((TARGET - L) / 20)
    pk = float(np.max(np.abs(z)))
    note = None
    if pk > 10 ** (-1 / 20):
        z *= 10 ** (-1 / 20) / pk
        note = f"bajado {20 * np.log10(pk) + 1:.1f} dB para no pasar -1 dBFS"
    return z, round(float(loudness.lufs(z, SR)), 2), note


def find_ref(inst, midi, dyn, s):
    for e in C.catalogue(inst):
        if e["inst"] == s and e["note"] == midi and e["dyn"] == dyn and e["art"] != "vib":
            return e
    for e in C.catalogue(inst):       # the nearest dynamic of the same set
        if e["inst"] == s and e["note"] == midi and C.DCLASS[e["dyn"]] == C.DCLASS[dyn] and e["art"] != "vib":
            return e
    return None


def tone_window(x, f0):
    """(t_on, t_end) of the tone itself: the energy at partials 1-4 (10 ms hops) within 20 dB of
    its peak. A level threshold (`deep.windows`) starts Iowa's run notes at the breath and key
    noise before the tone (up to half a second in 01), which made the real clip's held note
    shorter than the model's, a giveaway in the blind test."""
    hop, n = int(0.01 * SR), 4096
    fr = np.fft.rfftfreq(n, 1 / SR)
    sel = np.zeros(len(fr), bool)
    for h in range(1, 5):
        sel |= np.abs(fr - h * f0) < max(12.0, 0.03 * f0)
    w = np.hanning(n)
    e = []
    for i in range(0, max(len(x) - n, 1), hop):
        X = np.abs(np.fft.rfft(x[i:i + n] * w)) if i + n <= len(x) else np.zeros(len(fr))
        e.append(float(np.sum(X[sel] ** 2)))
    e = 10 * np.log10(np.array(e) + 1e-20)
    on = np.nonzero(e > e.max() - 20)[0]
    return (on[0] * hop + n / 2) / SR, (on[-1] * hop + n / 2) / SR


def build(out, model, steps=(), flute=None, step_desc=None, flute_desc=""):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    made = []
    pairs = list(PAIRS) + (list(FLUTE_PAIRS) if flute else [])
    for folder, inst, midi, dyn, s, focus in pairs:
        e = find_ref(inst, midi, dyn, s)
        if not e:
            print("  no reference for", folder)
            continue
        x = C.read(e)
        t_on, t_end = tone_window(x, C.midi_hz(midi) * 2 ** (e["cents"] / 1200))
        x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
        held = max(1.0, t_end - t_on - 0.15)
        d = out / folder
        d.mkdir(exist_ok=True)
        mdl = flute if inst == "flute" else model
        clips = {"real": x, "modelo": deep_w2.renderer(mdl)(midi, dyn, held)[0]}
        for st in (steps if inst == "clarinet" else ()):
            # the newest is a step too (the page asks which version is best); the same render
            clips[f"paso-{st.split(':')[1]}"] = clips["modelo"] if st == model else deep_w2.renderer(st)(midi, dyn, held)[0]
        info = {"folder": folder, "inst": inst, "reference": e["path"], "seg": e.get("seg"), "credit": e["credit"],
                "licence": e["licence"], "note": midi, "dyn": e["dyn"], "held_s": round(held, 2), "focus": focus,
                "set": s, "model": mdl, "clips": {}}
        for name, y in clips.items():
            if name != "real":
                ok, f0, oe = octave.sounds_throughout(np.asarray(y, float), SR, C.midi_hz(midi), held)
                info.setdefault("octave", {})[name] = {"sounds": ok, "shs_f0": round(f0, 2)}
                if not ok:
                    print(f"  WARNING {folder} {name}: shs {f0:.1f} Hz")
            z, L, note = match(y)
            sub = "pasos/" if name.startswith("paso") else ""
            p = d / f"{sub}{name}.wav"
            p.parent.mkdir(exist_ok=True)
            audio.write(p, z[:, None], SR)
            info["clips"][name] = {"file": f"{sub}{name}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        made.append(info)
        print("  ", folder, {k: v["lufs"] for k, v in info["clips"].items()})
    (out / "pairs.json").write_text(json.dumps(made, indent=1, ensure_ascii=False), encoding="utf-8")
    write_data(out, made, model, steps, step_desc or {}, flute, flute_desc)
    return made


def write_data(out, made, model, steps, step_desc, flute, flute_desc):
    folders = []
    for m in made:
        ref, room = SET_ES[m["set"].split("-")[0]]
        warn = "" if all(v["sounds"] for v in m.get("octave", {}).values()) else \
            "Ojo: aquí algún modelo no suena bien su nota (lo dice la medición)."
        title = f"{INST_ES[m['inst']]} · {note_es(m['note'])} · {DYN_ES[m['dyn']]}"
        focus = m["focus"] + (" — " + flute_desc if m["inst"] == "flute" and flute_desc else "")
        folders.append(dict(id=m["folder"], title=title, ref=ref, room=room, focus=focus, extra=None,
                            steps=m["inst"] == "clarinet" and len(steps) > 1, warn=warn,
                            dur=max(c["s"] for c in m["clips"].values()), held=m["held_s"],
                            clips={k: {"file": c["file"]} for k, c in m["clips"].items()}))
    latest = model.split(":")[1]
    data = {
        "title": "Escucha de vientos · W2",
        "subtitle": f"Real contra modelo · clarinete {latest}" + (f" · flauta {flute.split(':')[1]} (primer paso)" if flute else ""),
        "storage_key": f"winds-escucha-w2-{latest}",
        "reference": "real",
        "columns": [{"key": "real", "label": "Real", "kbd": "R"},
                    {"key": "modelo", "label": "Modelo (Python)", "kbd": "M"}],
        "blind": ["modelo"],
        "rate_question": "¿Cuánto suena a un instrumento real?",
        "steps_title": "Los pasos del clarinete",
        "steps_help": "cada uno arregla una sola diferencia medida; ¿alguno empeora?",
        "best_question": "¿Qué versión del modelo te suena mejor?",
        "best_from": [],
        "steps": [{"key": f"paso-{st.split(':')[1]}", "version": st.split(":")[1], "label": f"Paso {st.split(':')[1]}",
                   "desc": step_desc.get(st.split(":")[1], "")} for st in steps],
        "questions": [{"id": "atk", "label": "El ataque del modelo (el arranque de la nota)", "opts": ["natural", "casi", "artificial"]},
                      {"id": "rel", "label": "El final del modelo (cómo se apaga)", "opts": ["natural", "casi", "artificial"]},
                      {"id": "col", "label": "El color (hueco del grave, brillo del fuerte)", "opts": ["como el real", "casi", "distinto"]}],
        "general": [{"id": "g_cl", "label": "En general, ¿el modelo suena a clarinete?", "opts": ["sí", "casi", "no"]},
                    {"id": "g_fl", "label": "¿Y la flauta (si la escuchaste)?", "opts": ["sí", "casi", "no", "no la escuché"]},
                    {"id": "g_next", "label": "¿Qué sigue?", "opts": ["otra vuelta de sonido del clarinete", "pasar a oboe y fagot",
                                                                       "la flauta primero"]}],
        "general_placeholder": "Lo que más le falta al modelo para sonar real…",
        "folders": folders}
    (out / "datos.js").write_text("// written by listen_w2.py (the page's schema: tools/listen/README.md)\nwindow.ESCUCHA_DATA = "
                                  + json.dumps(data, indent=1, ensure_ascii=False) + ";\n", encoding="utf-8")
    page = HERE.parents[2] / "listen"
    for f in ("escuchar.html", "escuchar.js"):
        (out / f).write_bytes((page / f).read_bytes())


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    steps = tuple(argv[argv.index("--steps") + 1].split(",")) if "--steps" in argv else ()
    model = argv[argv.index("--model") + 1] if "--model" in argv else (steps[-1] if steps else "clarinet:v4")
    flute = argv[argv.index("--flute") + 1] if "--flute" in argv else None
    desc = json.loads((HERE / "steps_es.json").read_text(encoding="utf-8")) if (HERE / "steps_es.json").exists() else {}
    build(argv[0], model, steps, flute, desc.get("clarinet", {}), desc.get("flute", ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
