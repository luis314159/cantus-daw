"""The owner's listening folder for the deep analysis: matched pairs of one note, the
recording, STK's baseline and the modal model (and, beside them, every step of the model), at
-23 LUFS, with a Spanish LEEME.md. Never in the repository; never in cantus-work/listen.

    python -I listen.py <out dir> [--model modal:v9] [--previous v7] [--steps v8,v9] [--aire 02:9]
                        [--motor <folder of the engine's renders, <pair>.wav>] [--no-stk]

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
    "v14": "+ el pp con su propia medida: comparado solo con pp reales (antes se mezclaba con p "
           "más brillantes), queda más oscuro arriba de 1 kHz, como un pp de verdad. Y el final "
           "de v10 con 0.6 s de cola.",
    "v15": "+ el tubo corregido en el registro grave: la resonancia de la nota 1.3 dB más fuerte "
           "frente a la de la octava, como en el tenor medido (UNSW). La nota ya no necesita "
           "soplar más suave para no saltar a la octava, y el ataque grave sale más rápido "
           "(La♭3 ff: de 156 a 74 ms).",
    "v16": "+ menos soplo entre los armónicos («aeroso»): el temblor rápido de nivel y de "
           "afinación que se oía como ruido, quitado, y el soplo del alto fuerte 6 dB más bajo "
           "desde Fa♯4 hacia arriba (en las notas graves ya estaba como en las grabaciones). En "
           "La♭4 (01) el ruido entre armónicos pasó de 6-9 dB de más a 1-3 dB.",
    "v17": "+ la nota sostenida como la de un músico («plano»): en las grabaciones el volumen casi "
           "no se mueve y el color (el peso de cada armónico) se mueve todo el tiempo; el modelo "
           "lo hacía al revés. Ahora el soplo varía lento y poco, y el labio sobre la caña mueve "
           "el color.",
    "v18": "+ el ataque fuerte más de golpe: la lengua sostiene la caña mientras sube la presión "
           "y la suelta (f y ff), y en el registro grave del alto (hasta Si♭3) la nota arranca con "
           "un acento como en las grabaciones (3-5 dB sobre el sostenido).",
    "v19": "+ más cuerpo («más gravecito y dulce»): el color del alto fuerte medido contra la "
           "grabación anecoica de Iowa, la que escuchas en 01, 04 y 07: +2 dB entre 220 y 450 Hz, "
           "-1 dB entre 1.8 y 4.5 kHz.",
    "v20": "+ la forma lenta de la nota: en las grabaciones el volumen de una nota larga sube o "
           "baja muy despacio (0.2-1 dB por segundo), como lo lleva el músico; el modelo la "
           "dejaba quieta. Ahora deriva así, sin vibrato y sin tocar la caña.",
    "v21": "+ un soplo más firme en el registro agudo suave (Do♯5 y Fa♯5 del alto en pp y mf): "
           "esas notas estaban justo en el umbral de la caña, el volumen temblaba (3-6 veces "
           "más que en las grabaciones) y sonaban con ruido. Ahora la nota se sostiene. En las "
           "carpetas no cambia nada: ninguna de sus notas es de esas.",
    "v22": "+ el soplo nota por nota: cada nota con su cantidad de aire medida contra sus "
           "grabaciones. El Do♯5 del alto tenía 12-45 dB de aire de más; el pp (03) tenía de "
           "más abajo de 1 kHz; La♭3 (04) y Fa♯5 fuertes quedaron secos en la vuelta anterior y "
           "lo recuperan; 01 queda con un poco menos de aire. Este paso solo deja el pp (03) "
           "seco arriba de 1 kHz: lo completa el paso siguiente.",
    "v23": "+ el aire que se escapa por los labios y la boquilla, el que se oye al lado de la "
           "nota y no dentro del tubo: un siseo agudo en los pp (03 ya no queda seco arriba de "
           "1 kHz) y un soplo grave bajo la nota en las notas agudas fuertes y en el Re3 del "
           "tenor (05).",
    "v24": "+ el movimiento de cada nota como el de las grabaciones: el volumen se movía 2-4 "
           "veces más rápido de lo real («plano» y tembloroso a la vez) y el color casi no se "
           "movía por sí mismo. Ahora el volumen se mueve poco y el color (el peso de cada "
           "armónico) se mueve lento y rápido, nota por nota, como en las grabaciones. Y la nota "
           "sostenida baja muy despacio (0.3 dB por segundo), como baja en el 83 % de las "
           "grabaciones: la deriva de antes subía en algunas notas y eso sonaba a «hincharse». "
           "Es lo que más hay que escuchar aquí.",
    "v25": "+ el tubo sin ningún dato de UNSW (cuyas medidas no tienen licencia): dos números "
           "que venían de ahí se volvieron a medir solo contra las grabaciones libres. Solo cambia "
           "el alto, y muy poco (el tenor quedó igual): el oyente artificial no distingue este "
           "paso del anterior.",
    "v26": "+ un pp en que la caña no llega a cerrarse (no «bate»): una caña que se endurece "
           "al acercarse a la boquilla. Ningún modelo publicado lo tiene. El oyente artificial "
           "no lo encuentra más cerca de los pp reales, por eso el paso siguiente lo quita; "
           "está aquí para tu oído. Solo cambia 03.",
    "v27": "+ el final de la nota como en las grabaciones sin sala (Iowa): el saxofonista "
           "afloja durante medio segundo (baja 1-5 dB) y luego la nota se corta en unos 50 ms. "
           "Antes el modelo se cortaba de golpe, sin aflojar. Sale de v25 (sin el pp de v26); "
           "la nota sostenida es la de v25, solo cambia el final.",
}


def aire_step(db):
    return {"key": "paso-aire", "version": "aire", "label": f"Modelo con más aire (+{db:g} dB)",
            "desc": f"El mismo modelo con el control «Aire» a +{db:g} dB: más soplo en la lengüeta, "
                    "como pediste («más aeroso si se quiere»). Es un ajuste del músico, no un paso."}


MOTOR_LABEL = "Motor actual (Halitus)"


def build(out, model="modal", steps=(), previous=None, aire=None, motor=None, stk=True):
    """`motor`: a folder of the engine's renders, `<folder>.wav` each, shown as the column
    "motor" (round 4: the owner judged the engine's Halitus); `stk=False` leaves STK out."""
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
        if stk:
            clips["stk"] = deep.renderer("stk")(midi, dyn, held)[0]
        if motor and (Path(motor) / f"{folder}.wav").exists():
            clips["motor"] = audio.read(Path(motor) / f"{folder}.wav", SR, channels=1)[0][:, 0]
        vb = "+vib" if art == "vib" else ""
        if previous:
            clips["anterior"] = deep.renderer(f"modal:{previous}{vb}")(midi, dyn, held, inst=group, release_s=rel)[0]
        clips["modelo"] = deep.renderer(model + vb)(midi, dyn, held, inst=group, release_s=rel)[0] \
            if model.startswith("modal") else None
        latest = model.split(":", 1)[1] if ":" in model else None
        for st in (steps if art != "vib" else ()):
            if st != latest:                   # the newest step is `modelo` itself: no copy
                clips[f"paso-{st}"] = deep.renderer(f"modal:{st}")(midi, dyn, held, inst=group, release_s=rel)[0]
        if aire and folder.startswith(aire[0]):    # the «Aire» control turned up, one example
            clips["paso-aire"] = deep.renderer(model)(midi, dyn, held, inst=group, release_s=rel, aire_db=aire[1])[0]
        info = {"folder": folder, "reference": r["path"], "credit": r.get("credit"), "licence": r.get("licence"),
                "note": midi, "dyn": dyn, "held_s": round(held, 2),
                "release_s": None if rel is None else round(rel, 3), "clips": {}}
        from soundlab import octave
        for name, y in clips.items():          # every clip sounds its note (analysis 7.1)
            if y is not None and name not in ("real", "stk", "motor"):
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
    write_data(out, made, model, steps, previous, [aire_step(aire[1])] if aire else ())
    return made


# each folder's words for the page (Spanish): the take, its room, what to listen for
FOLDER_TEXT = {
    "01-alto-LaB4-ff": dict(title="Alto · La♭4 · ff", ref="Iowa 1997", room="anecoica, sin sala",
                            focus="Aquí pediste menos aire y más cuerpo y dulzura. Frente a v20 («anterior»), v22 le "
                                  "quita un poco más de aire y v24 deja el volumen quieto como el real (el color se "
                                  "mueve algo menos que en el real). La grabación es sin sala: escucha el final de la "
                                  "nota en v27."),
    "02-alto-DoS4-mf": dict(title="Alto · Do♯4 · mf", ref="TinySOL (IRCAM)", room="estudio, sala corta",
                            focus="Nota larga: la vida de la nota. v22 le devuelve el aire de 1-4 kHz que le faltaba "
                                  "frente a su grabación y v24 el movimiento del color. El control «Aire» sigue: aquí "
                                  "está el modelo con más aire, para quien lo quiera."),
    "03-alto-DoS4-pp": dict(title="Alto · Do♯4 · pp", ref="TinySOL (IRCAM)", room="estudio, sala corta",
                            extra={"id": "pp", "label": "¿El pp del modelo suena a un pp real?", "opts": ["sí", "casi", "no"]},
                            focus="El pp: v22 le quita el aire de más que tenía abajo de 1 kHz y v23 le pone el "
                                  "siseo agudo que tiene un pp real (antes le faltaba por completo). v26 es el pp con "
                                  "la caña que no bate: dime si lo prefieres."),
    "04-alto-LaB3-ff": dict(title="Alto · La♭3 · ff (grave)", ref="Iowa 1997", room="anecoica, sin sala",
                            focus="Nota grave y fuerte, sin sala. Con v16 había quedado más seca que su grabación; "
                                  "v22 le devuelve el soplo. El ataque «de golpe» de v18 sigue igual. Sin sala, el "
                                  "final de la nota (v27) se oye limpio."),
    "05-tenor-RE3-f": dict(title="Tenor · Re3 · f", ref="VCSL (Brett)", room="con sala",
                           focus="El tenor, el que no distinguiste del real. v22-v23 ajustan su aire a la grabación "
                                 "(tenía de más en 2-4 kHz) y v24 su temblor de volumen (el doble del real). Dime si "
                                 "algún paso lo empeora."),
    "07-alto-LaB4-ff-vibrato": dict(title="Alto · La♭4 · ff · vibrato", ref="Iowa 1997", room="anecoica, sin sala",
                                    extra={"id": "vib", "label": "¿El vibrato del modelo se parece al real?", "opts": ["sí", "casi", "no"]},
                                    focus="El vibrato real mueve sobre todo el color, muy poco la afinación."),
}


def write_data(out, made, model, steps, previous, extra_steps=()):
    """datos.js in the listening page's schema (`tools/listen/README.md`), from pairs.json's
    records: every word about this instrument is here, none in the page."""
    latest = model.split(":", 1)[1] if ":" in model else "modelo"
    folders = []
    for m in made:
        o = m.get("octave", {})
        warn = ""
        if o.get("anterior") and not o["anterior"]["sounds"]:
            warn = f"Aquí el modelo anterior ({previous}) no suena en su nota."
        if o.get("modelo") and not o["modelo"]["sounds"]:
            warn = (warn + " " if warn else "") + "Ojo: el modelo nuevo tampoco suena bien su nota aquí."
        tx = FOLDER_TEXT.get(m["folder"], {})
        folders.append(dict(id=m["folder"], title=tx.get("title", m["folder"]), ref=tx.get("ref", ""),
                            room=tx.get("room", ""), focus=tx.get("focus", ""), extra=tx.get("extra"),
                            steps=not m["folder"].endswith("vibrato"), warn=warn,
                            dur=max(c["s"] for c in m["clips"].values()), held=m["held_s"],
                            clips={k: {"file": c["file"]} for k, c in m["clips"].items()}))
    data = {
        "title": "Escucha de vientos",
        "subtitle": " · ".join(lab for key, lab in (("real", "Saxofón real"), ("stk", "STK"), ("motor", "motor actual"),
                                                    ("anterior", "modelo anterior"), ("modelo", "modelo nuevo"))
                               if any(key in m["clips"] for m in made)),
        "storage_key": f"winds-escucha-{latest}", "reference": "real",
        "columns": [c for c in [{"key": "real", "label": "Real", "kbd": "R"},
                                {"key": "stk", "label": "STK (referencia vieja)", "kbd": "S"},
                                {"key": "motor", "label": MOTOR_LABEL, "kbd": "E"},
                                {"key": "anterior", "label": f"Modelo anterior ({previous})", "kbd": "V"},
                                {"key": "modelo", "label": f"Modelo nuevo ({latest}, Python)", "kbd": "M"}]
                    if any(c["key"] in m["clips"] for m in made)],
        "blind": [k for k in ("modelo", "motor", "anterior", "stk") if any(k in m["clips"] for m in made)],
        "rate_question": "¿Cuánto suena a saxo real?",
        "steps_title": "Los pasos de esta vuelta",
        "steps_help": "cada uno arregla una sola diferencia medida; ¿alguno empeora?",
        "best_question": "¿Qué versión del modelo te suena mejor?",
        "best_from": [k for k in ("motor", "anterior") if any(k in m["clips"] for m in made)],
        "steps": [{"key": f"paso-{st}", "version": st, "label": f"Paso {st}", "desc": STEP_DESC.get(st, "")}
                  for st in steps] + list(extra_steps),
        "questions": [{"id": "atk", "label": "El ataque del modelo (el arranque de la nota)", "opts": ["natural", "casi", "artificial"]},
                      {"id": "rel", "label": "El final del modelo (cómo se apaga)", "opts": ["natural", "casi", "artificial"]}],
        "general": [{"id": "g_sax", "label": "En general, ¿el modelo suena a saxofón?", "opts": ["sí", "casi", "no"]},
                    {"id": "g_prev", "label": "¿El modelo nuevo frente al " + ("motor actual?" if any("motor" in m["clips"] for m in made) else "modelo anterior?"),
                     "opts": ["mucho mejor", "mejor", "igual", "peor"]},
                    {"id": "g_next", "label": "¿Qué sigue?", "opts": ["pasar los pasos al motor", "otra vuelta de sonido primero"]}],
        "general_placeholder": "Lo que más le falta al modelo para sonar a saxofón…",
        "folders": folders}
    (out / "datos.js").write_text("// written by listen.py (the page's schema: tools/listen/README.md)\nwindow.ESCUCHA_DATA = "
                                  + json.dumps(data, indent=1, ensure_ascii=False) + ";\n", encoding="utf-8")
    page = HERE.parents[2] / "listen"
    for f in ("escuchar.html", "escuchar.js"):
        (out / f).write_bytes((page / f).read_bytes())


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    model = argv[argv.index("--model") + 1] if "--model" in argv else "modal"
    steps = tuple(argv[argv.index("--steps") + 1].split(",")) if "--steps" in argv else ()
    previous = argv[argv.index("--previous") + 1] if "--previous" in argv else None
    motor = argv[argv.index("--motor") + 1] if "--motor" in argv else None
    stk = "--no-stk" not in argv
    aire = None
    if "--aire" in argv:                       # --aire 02:9 : folder 02 with «Aire» at +9 dB
        a, d = argv[argv.index("--aire") + 1].split(":")
        aire = (a, float(d))
    if "--data-only" in argv:                  # datos.js again from pairs.json, nothing rendered
        made = json.loads((Path(argv[0]) / "pairs.json").read_text(encoding="utf-8"))
        write_data(Path(argv[0]), made, model, steps, previous, [aire_step(aire[1])] if aire else ())
        return 0
    build(argv[0], model, steps, previous, aire, motor, stk)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
