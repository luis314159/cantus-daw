"""Round 5's trombone clips (`docs/winds/w2-brass.md`): per note the real take (Iowa, anechoic,
cut at its tone), the new model and v7, each matched to -23 LUFS exactly as the listening page's
generator does (`listen_w2.find_ref`, `tone_window`, `match`, the held length from the take), in
`<out>/<folder>/` with a short Spanish note. Nothing is written into the listening page itself.

    python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips trombone:v12 [trombone:v7]
    python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r6 trombone:v16 trombone:v15 --r6
    python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r7 trombone:v27 trombone:v22 --r7
    python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r8 trombone:v31 trombone:v27 --r8
    python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r9 trombone:v36 trombone:v27 --r9
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r10 trombone:v44 trombone:v27 --r10
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r11 trombone:v49 trombone:v27 --r11
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r11 trombone:v51 trombone:v27 --r11b
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r16 trombone:v62 trombone:v27 --r16
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r18 trombone:v70 trombone:v27 --r18
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r19 trombone:v73 trombone:v70 --r19
    python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r20 trombone:v74 trombone:v70 --r20
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
import deep_w2  # noqa: E402
import listen_w2 as LW  # noqa: E402
from soundlab import audio, octave  # noqa: E402

SR = C.SR
# (folder, midi, dyn, what to listen for)
CLIPS = [
    ("30-trombon-Sib2-mf", 46, "mf",
     "La misma nota que la carpeta 21. El nuevo trombón tiene el tubo de un trombón medido (un Conn 88H, "
     "de la tesis de Braden), y el «metal» se forma a lo largo de ese tubo con sus pérdidas."),
    ("31-trombon-Sol3-ff", 55, "ff",
     "Fuerte: el brillo metálico. En el anterior (v7) el tubo era aproximado y el brillo no perdía nada en el camino."),
    ("32-trombon-Fa4-pp", 65, "pp",
     "Suave y agudo."),
    ("33-trombon-Fa2-mf", 41, "mf",
     "La nota que el oyente artificial marcaba como «con aire» (AIRE entre los armónicos, 2-8 kHz). "
     "Escucha el siseo agudo entre los armónicos del anterior: en el nuevo debería haberse ido."),
    ("34-trombon-Do4-mf", 60, "mf",
     "La otra nota con «aire» en el anterior (4-8 kHz)."),
]
# round 6 (`docs/winds/w2-brass.md` section 6): the same notes, numbered 45-50, and G3 mf, the
# note whose start went sharp
CLIPS_R6 = [
    ("45-trombon-Sib2-mf", 46, "mf",
     "Mezzoforte grave. Escucha el comienzo: en el anterior la nota arrancaba un poco alta y bajaba; "
     "ahora la presión de los labios contra la boquilla sigue a la del aire y el ataque sale afinado."),
    ("46-trombon-Sol3-ff", 55, "ff",
     "Fuerte: el brillo metálico y el golpe del ataque."),
    ("47-trombon-Fa4-pp", 65, "pp",
     "Suave y agudo: el ataque y el color (en las tomas reales manda el segundo armónico)."),
    ("48-trombon-Fa2-mf", 41, "mf",
     "La nota más grave: el golpe del ataque y el color."),
    ("49-trombon-Do4-mf", 60, "mf",
     "Escucha los primeros 100 ms. El anterior arrancaba alto (+159 centésimas a los 20 ms); el nuevo "
     "arranca bajo (-95; la toma real de TinySOL +51). Do4 es la nota cuyo arranque sigue sin estar limpio: "
     "el modo interior del labio cae justo en la resonancia de arriba (ver w2-brass.md, sección 6)."),
    ("50-trombon-Sol3-mf", 55, "mf",
     "La nota del arranque desafinado: el anterior empezaba casi dos semitonos alto durante unos 50 ms "
     "(+182 centésimas a los 20 ms; la toma real de TinySOL +45); el nuevo, +15. Escucha el primer instante de cada uno."),
]


CLIPS_R7 = [
    ("60-trombon-Fa2-mf", 41, "mf",
     "Color del grave. Antes la campana radiaba como un punto (igual en todas direcciones); ahora radia como "
     "una boca abierta real vista a 30 grados de su eje: los armónicos de 500 Hz a 1,5 kHz salen 2-4 dB más. "
     "El centro de gravedad del sonido sube de 365 a 458 Hz (la toma real de TinySOL, 609). Sigue faltando: "
     "la fundamental del modelo pesa unos 15 dB de más en las notas graves."),
    ("61-trombon-Sib2-mf", 46, "mf",
     "Lo mismo en Si bemol 2: de 376 a 484 Hz (real 628). Escucha si el nuevo suena menos apagado, más a metal."),
    ("62-trombon-Re3-mf", 50, "mf",
     "Re3 mezzoforte: de 438 a 504 Hz (real 620)."),
    ("63-trombon-Sol3-ff", 55, "ff",
     "Fuerte: la campana nueva no debe volverlo chillón. Centro 953 -> 1014 Hz (real 1001)."),
    ("64-trombon-Fa4-pp", 65, "pp",
     "Suave y agudo: aquí la campana nueva lo hace más brillante de la cuenta (553 -> 658 Hz; real 557). "
     "En la toma real casi solo suenan los dos primeros armónicos; en el modelo los labios se cierran "
     "en cada ciclo también en piano (pendiente)."),
    ("65-trombon-Fa2-ff", 41, "ff",
     "El golpe del ataque fuerte en la nota más grave, aún corto: la toma real sube 3-5 dB por encima del "
     "sonido estable entre 80 y 140 ms (un acento del soplo); el modelo no. Escucha los primeros 200 ms."),
]


CLIPS_R8 = [
    ("66-trombon-Fa4-pp", 65, "pp",
     "Ojo: aquí «modelo» es un CANDIDATO (v31) que no adoptamos, y «modelo-anterior» es el actual (v27). "
     "El candidato hace que los labios pierdan energía al chocar (el tejido es blando) y que pase más aire "
     "entre ellos: en Fa4 piano baja el brillo (668 Hz contra 658; real 557) y el balance de armónicos "
     "impares/pares se acerca al real (+3.4 dB contra +5.0; real -18.5). Dinos cuál suena más a trombón."),
    ("67-trombon-Sib2-mf", 46, "mf",
     "Candidato v31 contra el actual v27 en Si bemol 2 mezzoforte: impares/pares -2.7 dB (actual -0.5, real -1.5)."),
    ("68-trombon-Sol3-ff", 55, "ff",
     "Candidato v31 contra el actual v27 en Sol3 fuerte: más brillante (1154 Hz contra 1014; real 1001)."),
    ("69-trombon-Do4-mf", 60, "mf",
     "Candidato v31 contra el actual v27 en Do4 mezzoforte. Las medidas de Iowa prefieren el candidato "
     "(1.04 contra 1.09); las de TinySOL y el oyente artificial prefieren el actual (0.88 contra 1.01; "
     "2 fallos en fuerte para el candidato). Tu oído decide."),
]

CLIPS_R9 = [
    ("70-trombon-Fa4-pp", 65, "pp",
     "Ojo: aquí «modelo» es un CANDIDATO (v36) que no adoptamos, y «modelo-anterior» es el actual (v27). "
     "El candidato tiene labios reconstruidos sobre las medidas de Boutin y colegas (2015): se abren el 90 % "
     "del ciclo como los reales (el actual, la mitad). En Fa4 piano el balance de armónicos impares/pares se "
     "acerca mucho al real (-10.8 dB contra +5.0; real -18.5) y el brillo también (518 Hz contra 658; real 557)."),
    ("71-trombon-Sib2-mf", 46, "mf",
     "Candidato v36 contra el actual v27 en Si bemol 2 mezzoforte, la nota que midieron Boutin y colegas: "
     "la presión en la boquilla del candidato es la medida (armónico 2 a -5 dB del 1; el actual a -18). "
     "Pero el sonido sale más oscuro que el real (432 Hz contra 484; real 628)."),
    ("72-trombon-Do4-mf", 60, "mf",
     "Candidato v36 contra el actual v27 en Do4 mezzoforte: impares/pares -6.8 dB (actual +5.5, real -1.3); "
     "más oscuro (497 Hz contra 690; real 707)."),
    ("73-trombon-Sol3-ff", 55, "ff",
     "Candidato v36 contra el actual v27 en Sol3 fuerte: aquí está su fallo. En fuerte los labios nuevos no "
     "vibran con regularidad y el sonido lleva aire y aspereza (el oyente artificial lo marca en casi todas "
     "las notas fuertes). Por eso no lo adoptamos todavía."),
]


CLIPS_R10 = [
    ("74-trombon-Sol3-ff", 55, "ff",
     "Ojo: «modelo» es un CANDIDATO (v44) que no adoptamos todavía, y «modelo-anterior» es el actual (v27). "
     "Son los labios nuevos de la ronda 9 (medidos por Boutin y colegas, 2015), ahora con un fuerte que vibra "
     "con regularidad: en la ronda 9 este Sol3 fuerte salía con aire y aspereza (carpeta 73). Brillo 1047 Hz "
     "(real de TinySOL 1001; actual 1014) e impares/pares -3.5 dB (real -2.7; actual +4.2). "
     "Pero el candidato da un chasquido al empezar (un pico de 12 dB sobre la nota sostenida, la onda que "
     "se empina de golpe en el ataque): por eso se oye 6.5 dB más bajo, para no pasar de -1 dBFS."),
    ("75-trombon-Fa4-pp", 65, "pp",
     "Candidato v44 contra el actual v27 en Fa4 piano: el balance de impares/pares se acerca al real "
     "(-12.5 dB; real -18.5; actual +5.0) y el brillo también (513 Hz; real 557; actual 658)."),
    ("76-trombon-Do4-mf", 60, "mf",
     "Candidato v44 contra el actual v27 en Do4 mezzoforte: aquí pierde. Sale más oscuro que el real "
     "(458 Hz; real 707; actual 690): en mezzoforte los labios nuevos dan un sonido demasiado redondo."),
    ("77-trombon-Sib2-mf", 46, "mf",
     "Candidato v44 contra el actual v27 en Si bemol 2 mezzoforte: el otro fallo que queda. La nota "
     "empieza baja (a los 20 ms, 115 cents por debajo; el real 13 por debajo, el actual 13 por encima) y "
     "el sonido es algo más oscuro (446 Hz; real 628; actual 484)."),
]


CLIPS_R11 = [
    ("78-trombon-Sib2-mf", 46, "mf",
     "Ojo: «modelo» es un CANDIDATO (v49) que no adoptamos todavía, y «modelo-anterior» es el actual (v27). "
     "Es la misma nota que la carpeta 77: el candidato de la ronda pasada empezaba bajo. Ahora la nota "
     "arranca más cerca de su altura (a los 20 ms, 40 cents por debajo; antes 115; el real 13 por debajo, "
     "el actual 13 por encima) y suena más brillante (557 Hz; antes 446; real 628; actual 484)."),
]

CLIPS_R11B = [   # round 11's second candidate, v51 (v49 with the steepening's peak held): `--r11b`
    ("79-trombon-Sol3-ff", 55, "ff",
     "Ojo: «modelo» es el CANDIDATO v51 (el v49 de la carpeta 78 con un límite al empinamiento de la onda) y "
     "«modelo-anterior» el actual (v27). Es la nota de la carpeta 74: el chasquido del principio (y el del "
     "final) ya no está. Pero este fuerte sale más oscuro que el real (689 Hz; real 1001; actual 1014): el "
     "brillo del fuerte, nota a nota, es lo que más le falta al candidato."),
]

CLIPS_R16 = [    # round 16: v62, the player fitted note by note on TinySOL: `--r16`
    ("80-trombon-Sib2-ff", 46, "ff",
     "Ojo: «v62 (por nota)» es el CANDIDATO de la ronda 16 (el soplo, el ataque y el brillo ajustados nota a "
     "nota sobre TinySOL) y «v27 (oficial)» el actual. Si♭2 fuerte: el candidato ataca con golpe (+7,6 dB "
     "sobre lo sostenido, como la toma de TinySOL) y su brillo es el de esa toma (896 Hz; TinySOL 899). Las "
     "mediciones no se ponen de acuerdo (TinySOL e Iowa: menos rasgos lejos con v62, pero la mediana prefiere "
     "v27): decide el oído."),
    ("81-trombon-Fa2-mf", 41, "mf",
     "Fa2 medio, en sexta posición: el candidato sopla más fuerte esta nota (la resonancia del tubo queda "
     "lejos y la nota se sostiene en las de arriba). Ataque como el real (+7,8 dB; TinySOL +7,6), pero todavía "
     "oscuro (349 Hz; TinySOL 609)."),
    ("82-trombon-Fa4-mf", 65, "mf",
     "Fa4 medio: el candidato ya no empuja el aire al soltar la lengua (la toma de TinySOL entra sin golpe, -0,1 dB; el "
     "candidato +2,4). Más brillante que TinySOL (790 Hz; TinySOL 686)."),
]


CLIPS_R18 = [    # round 18: v70, the open lips made steady, against v27: `--r18`
    ("70-trombon-Fa4-mf", 65, "mf",
     "Ojo: «v70 (oficial nuevo)» es el trombón NUEVO: gana al oficial (v27) en TinySOL y en Iowa con las dos "
     "medidas y sin fallos del oyente automático, así que pasa a oficial salvo que el oído diga otra cosa. "
     "Fa4 medio: los labios ya no se cierran medio ciclo, y el sonido pierde el carácter «cuadrado» de "
     "armónicos impares (impares contra pares -4,5 dB; Iowa -4,4, TinySOL -9,0; v27 +3,7). Algo más "
     "brillante (910 Hz; Iowa 825, TinySOL 686)."),
    ("71-trombon-Do4-ff", 60, "ff",
     "Do4 fuerte: el brillo del fuerte ajustado sobre TinySOL corregido por la sala (1017 Hz; TinySOL 902, "
     "Iowa 1346) y los pares ya a la par de los impares (-1,2 dB; las tomas -0,4 y +0,4; v27 +3,9)."),
    ("72-trombon-Re3-pp", 50, "pp",
     "Re3 suave: el soplo se mueve ahora también deprisa (por encima de 3 Hz), como el de las tomas: el "
     "nivel tiembla 0,31 dB a 3-8 Hz (TinySOL 0,40, Iowa 0,15; v27 0,12). ¿Suena vivo o inestable?"),
    ("73-trombon-Sib4-pp", 70, "pp",
     "Si♭4 suave: pares e impares como las tomas (-12,2 dB; Iowa -12,1, TinySOL -12,4; v27 +3,4), pero "
     "más brillante que ellas (814 Hz; Iowa 524, TinySOL 538) y con la afinación de los armónicos menos "
     "unida (coherencia 0,48; tomas 0,82-0,84). La nota más débil del candidato."),
]


CLIPS_R19 = [    # round 19: v73 against the official v70: `--r19` (60-63: 74-79 hold older clips)
    ("60-trombon-Sol3-ff", 55, "ff",
     "Ojo: «v73 (ronda 19)» es un CANDIDATO y «v70 (oficial nuevo)» el trombón oficial. Las mediciones no se "
     "ponen de acuerdo: en TinySOL v73 gana con las dos medidas; en Iowa tiene menos rasgos lejos (6 contra "
     "7) pero peor mediana (1,23 contra 1,06). Decide el oído. Sol3 fuerte: los labios ya no se cierran "
     "medio ciclo, y el sonido pierde el carácter de armónicos impares (impares contra pares -1,6 dB; "
     "TinySOL -1,5; v70 +7,1). Brillo 1047 Hz (TinySOL 1001; v70 1149)."),
    ("61-trombon-Sol3-mf", 55, "mf",
     "Sol3 medio: los labios abiertos (impares contra pares -2,8 dB; TinySOL -2,4; v70 +3,3), y el brillo "
     "sube y baja con el soplo como en las tomas (3,1 dB arriba por dB abajo; TinySOL 4,1; v70 1,3)."),
    ("62-trombon-Sib4-ff", 70, "ff",
     "Si♭4 fuerte: el brillo sigue al soplo dentro de la nota (2,5 dB arriba por dB abajo; TinySOL 2,5; "
     "v70 1,8). ¿Suena vivo o inestable?"),
    ("63-trombon-Fa2-mf", 41, "mf",
     "Fa2 medio: la lengua suelta el aire en 30 ms y la nota entra menos aguda (+163 cents a los 20 ms; "
     "v70 +224; la toma +8). Sigue oscura (349 Hz; TinySOL 581): el arranque real crece en unos 40 ms, "
     "el modelo todavía no."),
]


CLIPS_R20 = [    # round 20: v74 (v73 with a slower following) against the official v70: `--r20`
    ("64-trombon-Re3-ff", 50, "ff",
     "Ojo: «v74 (ronda 20)» es un CANDIDATO (v73 de las carpetas 60-63 con el brillo siguiendo solo el "
     "movimiento lento del soplo) y «v70 (oficial nuevo)» el oficial. En TinySOL gana con las dos medidas "
     "(0,80 contra 0,87); en Iowa tiene menos rasgos lejos (6 contra 7) pero peor mediana (1,21 contra "
     "1,06). Decide el oído. Re3 fuerte: los labios ya no se cierran medio ciclo (impares contra pares "
     "-1,3 dB; TinySOL +0,1; v70 +2,9)."),
    ("65-trombon-Fa4-ff", 65, "ff",
     "Fa4 fuerte: el brillo sube y baja con el soplo como en las tomas (2,3 dB arriba por dB abajo; "
     "TinySOL 2,4; v70 1,9), sin temblar más (temblor 3-8 Hz 0,17 dB; v70 0,18)."),
]


def build(out, new_m, prev_m="trombone:v7", clips=None):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    made = []
    for folder, midi, dyn, focus in (clips or CLIPS):
        e = LW.find_ref("trombone", midi, dyn, "iowa-trombone")
        x = C.read(e)
        t_on, t_end = LW.tone_window(x, C.midi_hz(midi) * 2 ** (e["cents"] / 1200))
        x = x[max(0, int((t_on - 0.08) * SR)):int(min(len(x) / SR, t_end + 0.5) * SR)]
        held = max(1.0, t_end - t_on - 0.15)
        d = out / folder
        d.mkdir(exist_ok=True)
        clips = {"real": x, "modelo": deep_w2.renderer(new_m)(midi, dyn, held)[0],
                 "modelo-anterior": deep_w2.renderer(prev_m)(midi, dyn, held)[0]}
        info = {"folder": folder, "note": midi, "dyn": e["dyn"], "reference": e["path"], "seg": e.get("seg"),
                "credit": e["credit"], "licence": e["licence"], "held_s": round(held, 2), "model": new_m,
                "previous": prev_m, "clips": {}}
        for name, y in clips.items():
            if name != "real":
                ok, f0, _ = octave.sounds_throughout(np.asarray(y, float), SR, C.midi_hz(midi), held)
                info.setdefault("octave", {})[name] = {"sounds": bool(ok), "shs_f0": round(float(f0), 2)}
            z, L, note = LW.match(y)
            audio.write(d / f"{name}.wav", z[:, None], SR)
            info["clips"][name] = {"file": f"{name}.wav", "lufs": L, "note": note, "s": round(len(z) / SR, 2)}
        vn, vp = new_m.split(":")[1], prev_m.split(":")[1]
        txt = [f"# Trombón · {LW.note_es(midi)} · {LW.DYN_ES[e['dyn']]}", "",
               f"- `real.wav`: la toma real (Universidad de Iowa, cámara anecoica, cortada en su tono; {e['credit']}).",
               f"- `modelo.wav`: el modelo nuevo ({vn}).",
               f"- `modelo-anterior.wav`: el modelo anterior ({vp}).",
               "- Los tres a -23 LUFS, como en la página de escucha; la nota dura lo que la real.", "",
               focus, ""]
        bad = [k for k, v in info["octave"].items() if not v["sounds"]]
        if bad:
            txt.append("Ojo: la medición dice que " + " y ".join(bad) + " no suena bien su nota aquí.")
        (d / "NOTA.md").write_text("\n".join(txt) + "\n", encoding="utf-8")
        made.append(info)
        print("  ", folder, {k: v["lufs"] for k, v in info["clips"].items()}, info["octave"], flush=True)
    cj = out / "clips.json"         # round 11: two candidates in one folder, each run keeps the other's
    keep = [c for c in (json.loads(cj.read_text(encoding="utf-8")) if cj.exists() else [])
            if c["folder"] not in {m["folder"] for m in made}]
    cj.write_text(json.dumps(sorted(keep + made, key=lambda c: c["folder"]), indent=1, ensure_ascii=False),
                  encoding="utf-8")


if __name__ == "__main__":
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(2)
    build(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else "trombone:v7",
          CLIPS_R20 if "--r20" in sys.argv else CLIPS_R19 if "--r19" in sys.argv else CLIPS_R18 if "--r18" in sys.argv else CLIPS_R16 if "--r16" in sys.argv else CLIPS_R11B if "--r11b" in sys.argv else CLIPS_R11 if "--r11" in sys.argv else CLIPS_R10 if "--r10" in sys.argv else CLIPS_R9 if "--r9" in sys.argv else CLIPS_R8 if "--r8" in sys.argv else CLIPS_R7 if "--r7" in sys.argv
          else CLIPS_R6 if "--r6" in sys.argv else None)
