"""The owner's listening folder for W2 (`tools/listen/README.md`'s page, the saxophone's
`listen.py` as the model): per note, the real take beside the model, every clip at -23 LUFS,
a blind A/B against the real take, the model's steps, and the Spanish texts. Never in the
repository.

    python -I listen_w2.py <out dir> [--steps clarinet:v1,...,clarinet:v5] [--model clarinet:v4] [--flute flute:v2]
    python -I listen_w2.py <out dir> --add clarinet:v6 [--vib flute:v4 77]   # a new column; the clips there stay
    python -I listen_w2.py <out dir> --reed oboe --model oboe:v3 --steps oboe:v1,oboe:v2,oboe:v3   # new folders; the clips there stay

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


def read_data(out):
    t = (Path(out) / "datos.js").read_text(encoding="utf-8")
    return json.loads(t[t.index("=") + 1:].rstrip().rstrip(";"))


def save_data(out, data):
    (Path(out) / "datos.js").write_text("// written by listen_w2.py (the page's schema: tools/listen/README.md)\nwindow.ESCUCHA_DATA = "
                                        + json.dumps(data, indent=1, ensure_ascii=False) + ";\n", encoding="utf-8")


def add_column(out, model, label, desc="", step_desc=None):
    """A newer version as a **new column** of an existing folder: every clip already there is
    kept as it is; the new version is rendered at each of its instrument's folders' note,
    dynamic and held length (`pairs.json`), matched to -23 LUFS, written as `modelo-<v>.wav`,
    added to the blind test and to the steps (the same file), and the storage key moved on."""
    out = Path(out)
    made = json.loads((out / "pairs.json").read_text(encoding="utf-8"))
    data = read_data(out)
    inst, ver = model.split(":")
    key = f"modelo-{ver}"
    by_id = {f["id"]: f for f in data["folders"]}
    for info in made:
        if info["inst"] != inst:
            continue
        y = deep_w2.renderer(model)(info["note"], info["dyn"], info["held_s"])[0]
        ok, f0, _ = octave.sounds_throughout(np.asarray(y, float), SR, C.midi_hz(info["note"]), info["held_s"])
        info.setdefault("octave", {})[key] = {"sounds": ok, "shs_f0": round(f0, 2)}
        if not ok:
            print(f"  WARNING {info['folder']} {key}: shs {f0:.1f} Hz")
        z, L, note = match(y)
        audio.write(out / info["folder"] / f"{key}.wav", z[:, None], SR)
        info["clips"][key] = {"file": f"{key}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        by_id[info["folder"]]["clips"][key] = {"file": f"{key}.wav"}
        by_id[info["folder"]]["clips"][f"paso-{ver}"] = {"file": f"{key}.wav"}
        print("  ", info["folder"], key, L)
    if key not in [c["key"] for c in data["columns"]]:
        data["columns"].append({"key": key, "label": label, "kbd": "U"})       # N and P move between folders
        data["blind"].append(key)
    steps = [st for st in data["steps"] if st["key"] != f"paso-{ver}"]
    steps.append({"key": f"paso-{ver}", "version": ver, "label": f"Paso {ver}", "desc": desc})
    data["steps"] = steps
    for st in data["steps"]:
        if step_desc and st["version"] in step_desc:
            st["desc"] = step_desc[st["version"]]
    data["storage_key"] = f"winds-escucha-w2-{ver}"
    (out / "pairs.json").write_text(json.dumps(made, indent=1, ensure_ascii=False), encoding="utf-8")
    save_data(out, data)


def add_vibrato(out, model, midi, title, focus):
    """A folder with Iowa's vibrato run at the note (mf) beside the flute's model with its
    vibrato on (`jet_flute.VIB`): the vibrato is off in every other render."""
    out = Path(out)
    e = next((e for e in C.catalogue("flute") if e["inst"] == "iowa-flute" and e["art"] == "vib" and e["note"] == midi), None)
    if not e:
        print("  no vibrato take at", midi)
        return
    x = C.read(e)
    t_on, t_end = tone_window(x, C.midi_hz(midi) * 2 ** (e["cents"] / 1200))
    x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
    held = max(1.0, t_end - t_on - 0.15)
    fid = f"09-flauta-{note_es(midi).replace('♯', 's').replace('♭', 'b')}-mf-vibrato"
    d = out / fid
    d.mkdir(exist_ok=True)
    y = deep_w2.renderer(model)(midi, "mf", held, vib=True)[0]
    clips = {}
    for name, v in (("real", x), ("modelo", y)):
        z, L, _ = match(v)
        audio.write(d / f"{name}.wav", z[:, None], SR)
        clips[name] = {"file": f"{name}.wav"}
        print("  ", fid, name, L)
    data = read_data(out)
    data["folders"] = [f for f in data["folders"] if f["id"] != fid] + [dict(
        id=fid, title=f"Flauta · {note_es(midi)} · mf · con vibrato", ref=SET_ES["iowa"][0], room=SET_ES["iowa"][1],
        focus=focus, extra=None, steps=False, warn="", dur=round(len(x) / SR, 2), held=round(held, 2), clips=clips)]
    data["subtitle"] = title
    save_data(out, data)


INST_ES.update({"oboe": "Oboe", "bassoon": "Fagot"})
# the double reeds' folders (section 11): (folder, instrument, midi, dyn, set, what to listen for)
REED_PAIRS = [
    ("10-oboe-Fa4-mf", "oboe", 65, "mf", "iowa-oboe",
     "El oboe: un color «nasal» que no cambia de nota a nota (un formante fijo cerca de 1,4 kHz). ¿Lo tiene el modelo?"),
    ("11-oboe-Re5-mf", "oboe", 74, "mf", "iowa-oboe", "Segunda octava (llave de octava)."),
    ("12-oboe-Sol5-ff", "oboe", 79, "ff", "iowa-oboe", "Agudo y fuerte."),
    ("13-fagot-Sib2-mf", "bassoon", 46, "mf", "iowa-bassoon",
     "El fagot: un color fijo cerca de 500 Hz en todo el registro. Ojo: para el fagot solo hay dos juegos de "
     "grabaciones (Iowa y TinySOL), así que la medición es más débil que la del clarinete o el oboe."),
    ("14-fagot-Re3-pp", "bassoon", 50, "pp", "iowa-bassoon", "Un pp grave."),
    ("15-fagot-Do4-mf", "bassoon", 60, "mf", "iowa-bassoon", "Segunda octava del fagot."),
]


def add_instrument(out, inst, model, steps, step_desc, title=None):
    """The instrument's folders (`REED_PAIRS`) added to an existing page: the real take cut at
    its tone, the model, its steps (keys `<inst>-<v>`, so they never mix with the clarinet's),
    the blind test against "modelo"; every clip already there is left alone, the storage key
    moved on."""
    out = Path(out)
    made = json.loads((out / "pairs.json").read_text(encoding="utf-8"))
    data = read_data(out)
    for folder, i2, midi, dyn, st_set, focus in [r for r in REED_PAIRS if r[1] == inst]:
        e = find_ref(inst, midi, dyn, st_set)
        if not e:
            print("  no reference for", folder)
            continue
        x = C.read(e)
        t_on, t_end = tone_window(x, C.midi_hz(midi) * 2 ** (e["cents"] / 1200))
        x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
        held = max(1.0, t_end - t_on - 0.15)
        d = out / folder
        d.mkdir(exist_ok=True)
        clips = {"real": x, "modelo": deep_w2.renderer(model)(midi, dyn, held)[0]}
        for stp in steps:
            v = stp.split(":")[1]
            clips[f"{inst}-{v}"] = clips["modelo"] if stp == model else deep_w2.renderer(stp)(midi, dyn, held)[0]
        info = {"folder": folder, "inst": inst, "reference": e["path"], "seg": e.get("seg"), "credit": e["credit"],
                "licence": e["licence"], "note": midi, "dyn": e["dyn"], "held_s": round(held, 2), "focus": focus,
                "set": st_set, "model": model, "clips": {}}
        for name, y in clips.items():
            if name != "real":
                ok, f0, _ = octave.sounds_throughout(np.asarray(y, float), SR, C.midi_hz(midi), held)
                info.setdefault("octave", {})[name] = {"sounds": ok, "shs_f0": round(f0, 2)}
                if not ok:
                    print(f"  WARNING {folder} {name}: shs {f0:.1f} Hz")
            z, L, note = match(y)
            sub = "pasos/" if name != "real" and name != "modelo" else ""
            p = d / f"{sub}{name}.wav"
            p.parent.mkdir(exist_ok=True)
            audio.write(p, z[:, None], SR)
            info["clips"][name] = {"file": f"{sub}{name}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        made = [m for m in made if m["folder"] != folder] + [info]
        ref, room = SET_ES[st_set.split("-")[0]]
        warn = "" if all(v["sounds"] for v in info.get("octave", {}).values()) else \
            "Ojo: aquí algún modelo no suena bien su nota (lo dice la medición)."
        data["folders"] = [f for f in data["folders"] if f["id"] != folder] + [dict(
            id=folder, title=f"{INST_ES[inst]} · {note_es(midi)} · {DYN_ES[info['dyn']]}", ref=ref, room=room, focus=focus,
            extra=None, steps=len(steps) > 1, warn=warn, dur=max(c["s"] for c in info["clips"].values()), held=info["held_s"],
            clips={k: {"file": c["file"]} for k, c in info["clips"].items()})]
        print("  ", folder, {k: v["lufs"] for k, v in info["clips"].items()})
    keys = [st["key"] for st in data["steps"]]
    for stp in steps:
        v = stp.split(":")[1]
        if f"{inst}-{v}" not in keys:
            data["steps"].append({"key": f"{inst}-{v}", "version": f"{inst}-{v}", "label": f"{INST_ES[inst]} {v}",
                                  "desc": (step_desc or {}).get(v, "")})
    data["steps_title"] = "Los pasos de cada modelo"
    data["folders"].sort(key=lambda f: f["id"])
    if title:
        data["subtitle"] = title
    data["storage_key"] = data["storage_key"].split("-r")[0] + f"-r{int(data['storage_key'].split('-r')[1]) + 1 if '-r' in data['storage_key'] else 2}"
    (out / "pairs.json").write_text(json.dumps(made, indent=1, ensure_ascii=False), encoding="utf-8")
    save_data(out, data)


INST_ES["trombone"] = "Trombón"
# round 4's folders (`docs/winds/w2.md` §12.4): (folder, instrument, midi, dyn, set, the new
# model, the previous one or None, what to listen for). Iowa's anechoic takes.
R4_PAIRS = [
    ("16-oboe-Do4-mf", "oboe", 60, "mf", "iowa-oboe", "oboe:{oboe}", "oboe:v6",
     "Do4, la nota más grave que medimos: el oboe anterior (v6) no la tocaba (salía otra altura, cerca de 360 Hz). "
     "El nuevo sí, y su color «nasal» ya no es una ecualización: sale del volumen de la caña contra el tudel."),
    ("17-oboe-Re5-mf", "oboe", 74, "mf", "iowa-oboe", "oboe:{oboe}", "oboe:v6",
     "La misma nota que la carpeta 11: compara el formante dibujado (anterior, v6) con el que sale de la física (nuevo)."),
    ("18-oboe-Fa6-pp", "oboe", 89, "pp", "iowa-oboe", "oboe:{oboe}", "oboe:v6",
     "Fa6, lo más agudo que medimos: el anterior no lo tocaba."),
    ("19-fagot-Sib2-mf", "bassoon", 46, "mf", "iowa-bassoon", "bassoon:{bassoon}", "bassoon:v5",
     "La misma nota que la carpeta 13: el soplo ahora nace en la caña (va pegado a la vibración), "
     "la lengua suelta la caña de golpe y el músico se mueve como el fagotista de Iowa."),
    ("20-fagot-Sol3-ff", "bassoon", 55, "ff", "iowa-bassoon", "bassoon:{bassoon}", "bassoon:v5",
     "Segunda octava y fuerte."),
    ("21-trombon-Sib2-mf", "trombone", 46, "mf", "iowa-trombone", "trombone:{trombone}", "trombone:v1",
     "El trombón (nuevo): labios con dos modos, la vara que afina, y el «metal» de la onda que se empina en el tubo. "
     "El anterior es el boceto de la ronda 3 (un solo modo de labio): en esta nota tocaba 73 cents alto "
     "y aquí está bajado con varispeed, no afinado con la vara."),
    ("22-trombon-Sol3-ff", "trombone", 55, "ff", "iowa-trombone", "trombone:{trombone}", "trombone:v1",
     "Fuerte: aquí debe oírse el brillo metálico, que en el modelo sale de la onda de presión que se empina "
     "a lo largo de la vara (no de un filtro)."),
    ("23-trombon-Fa4-pp", "trombone", 65, "pp", "iowa-trombone", "trombone:{trombone}", "trombone:v1",
     "Suave y agudo: el mismo instrumento sin el brillo del fuerte."),
]


def add_r4(out, latest, key="winds-escucha-w2-v6-r4", subtitle=None, note_es_=None):
    """Round 4's folders (`R4_PAIRS`): per folder the real take cut at its tone, `modelo` (the
    instrument's newest version) and `modelo-anterior` (the version the page or the round had
    before); the blind test against either. Every clip already on the page is left alone; one
    new column ("Modelo anterior", key V), the storage key moved to `key`."""
    out = Path(out)
    made = json.loads((out / "pairs.json").read_text(encoding="utf-8"))
    data = read_data(out)
    for folder, inst, midi, dyn, st_set, new_m, prev_m, focus in R4_PAIRS:
        new_m = new_m.format(**latest)
        e = find_ref(inst, midi, dyn, st_set)
        if not e:
            print("  no reference for", folder)
            continue
        x = C.read(e)
        t_on, t_end = tone_window(x, C.midi_hz(midi) * 2 ** (e["cents"] / 1200))
        x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
        held = max(1.0, t_end - t_on - 0.15)
        d = out / folder
        d.mkdir(exist_ok=True)
        clips = {"real": x, "modelo": deep_w2.renderer(new_m)(midi, dyn, held)[0]}
        if prev_m:
            clips["modelo-anterior"] = deep_w2.renderer(prev_m)(midi, dyn, held)[0]
        info = {"folder": folder, "inst": inst, "reference": e["path"], "seg": e.get("seg"), "credit": e["credit"],
                "licence": e["licence"], "note": midi, "dyn": e["dyn"], "held_s": round(held, 2), "focus": focus,
                "set": st_set, "model": new_m, "previous": prev_m, "clips": {}}
        for name, y in clips.items():
            if name != "real":
                ok, f0, _ = octave.sounds_throughout(np.asarray(y, float), SR, C.midi_hz(midi), held)
                info.setdefault("octave", {})[name] = {"sounds": ok, "shs_f0": round(f0, 2)}
                if not ok:
                    print(f"  WARNING {folder} {name}: shs {f0:.1f} Hz")
            z, L, note = match(y)
            audio.write(d / f"{name}.wav", z[:, None], SR)
            info["clips"][name] = {"file": f"{name}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        made = [m for m in made if m["folder"] != folder] + [info]
        ref, room = SET_ES[st_set.split("-")[0]]
        bad = [k for k, v in info.get("octave", {}).items() if not v["sounds"]]
        warn = "" if not bad else ("Ojo: " + " y ".join("el modelo nuevo" if k == "modelo" else "el modelo anterior" for k in bad)
                                    + " no suena bien su nota aquí (lo dice la medición).")
        vers = f"nuevo {new_m.split(':')[1]}" + (f", anterior {prev_m.split(':')[1]}" if prev_m else "")
        data["folders"] = [f for f in data["folders"] if f["id"] != folder] + [dict(
            id=folder, title=f"{INST_ES[inst]} · {note_es(midi)} · {DYN_ES[info['dyn']]} ({vers})", ref=ref, room=room,
            focus=focus, extra=None, steps=False, warn=warn, dur=max(c["s"] for c in info["clips"].values()),
            held=info["held_s"], clips={k: {"file": c["file"]} for k, c in info["clips"].items()})]
        print("  ", folder, {k: v["lufs"] for k, v in info["clips"].items()}, flush=True)
    if "modelo-anterior" not in [c["key"] for c in data["columns"]]:
        data["columns"].append({"key": "modelo-anterior", "label": "Modelo anterior", "kbd": "V"})
        data["blind"].append("modelo-anterior")
    for c in data["columns"]:       # N and P move between folders: round 3's "N" never played its clip
        if c.get("kbd", "").upper() in ("N", "P"):
            c["kbd"] = "U"
    data["folders"].sort(key=lambda f: f["id"])
    if subtitle:
        data["subtitle"] = subtitle
    data["storage_key"] = key
    (out / "pairs.json").write_text(json.dumps(made, indent=1, ensure_ascii=False), encoding="utf-8")
    save_data(out, data)


def main(argv):
    if argv and "--r4" in argv:       # python -I listen_w2.py <dir> --r4 oboe=v10,bassoon=v9,trombone=v4
        latest = dict(a.split("=") for a in argv[argv.index("--r4") + 1].split(","))
        desc = json.loads((HERE / "steps_es.json").read_text(encoding="utf-8"))
        add_r4(argv[0], latest, subtitle=desc.get("subtitle_r4"))
        return 0
    if argv and "--reed" in argv:
        inst = argv[argv.index("--reed") + 1]
        steps = tuple(argv[argv.index("--steps") + 1].split(",")) if "--steps" in argv else ()
        model = argv[argv.index("--model") + 1]
        desc = json.loads((HERE / "steps_es.json").read_text(encoding="utf-8"))
        add_instrument(argv[0], inst, model, steps, desc.get(inst, {}), desc.get("subtitle"))
        return 0
    if not argv:
        print(__doc__)
        return 2
    if "--add" in argv:
        model = argv[argv.index("--add") + 1]
        desc = json.loads((HERE / "steps_es.json").read_text(encoding="utf-8"))
        cl = desc.get("clarinet", {})
        add_column(argv[0], model, f"Modelo nuevo ({model.split(':')[1]})", cl.get(model.split(":")[1], ""), cl)
        if "--vib" in argv:
            add_vibrato(argv[0], argv[argv.index("--vib") + 1], int(argv[argv.index("--vib") + 2]),
                        desc.get("subtitle", ""), desc.get("flute_vib", ""))
        return 0
    steps = tuple(argv[argv.index("--steps") + 1].split(",")) if "--steps" in argv else ()
    model = argv[argv.index("--model") + 1] if "--model" in argv else (steps[-1] if steps else "clarinet:v4")
    flute = argv[argv.index("--flute") + 1] if "--flute" in argv else None
    desc = json.loads((HERE / "steps_es.json").read_text(encoding="utf-8")) if (HERE / "steps_es.json").exists() else {}
    build(argv[0], model, steps, flute, desc.get("clarinet", {}), desc.get("flute", ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
