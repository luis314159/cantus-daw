"""Writes the `listening` section of the four Arcus subjects (`tools/soundlab/subjects/arcus-*`):
the blind kits of round 43 (abx-arcus), one per instrument, made by `tools/arcus/abx_kits.sh`.

    python -I tools/arcus/abx_subjects.py

Every kit sets Arcus at this build beside a recording of the same notes, both rendered or cut
by `abx_kits.sh` into `$SOUNDLAB_LISTEN/arcus-abx/`:

- **phrase** and **pizz** (violin, cello, bass): `tools/arcus/abx_phrase.mid`'s legato phrase
  and its plucked bar, the recorded side a CC0 sample library played by Cantus's sampler from
  the same MIDI (`strings_listen`), Arcus at its factory preset through the engine (the
  playback's look-ahead included) — the seconds of each are cut from the one render (`window`);
- **notes**: a recorded single note and Arcus on the same key, dynamic and length
  (`arcus_upper_listen`'s pairs; the cello's and the bass's let go where the recording's bow
  stops), Arcus at its defaults.

Three parts: ABX (16 trials), MUSHRA (four items; hidden reference, anchors at 3.5 and 7 kHz)
and preferences (each item, two catch questions). The reference recordings are CC0, CC BY 4.0
or the Iowa MIS's "without restrictions" (ADR 0042).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "tools" / "soundlab" / "subjects"
L = "$SOUNDLAB_LISTEN/arcus-abx"
PHRASE_WINDOW = [13.2, 31.6]   # bar 5 (13.33 s at 72 BPM) to the phrase's end (30 s) + its ring
PIZZ_WINDOW = [33.2, 39.0]     # the plucked bar (33.33-36.67 s) + its ring

ITEM_NAMES = {
    "es": {"phrase": "Una frase legato", "pizz": "Pizzicato (pulsado)",
           "note_pp": "Una nota larga, pianissimo", "note_p": "Una nota larga, piano",
           "note_mf": "Una nota larga, mezzoforte", "note_f": "Una nota larga, forte",
           "note_ff": "Una nota larga, fortissimo", "note_low": "Una nota larga, grave",
           "note_high": "Una nota larga, aguda"},
    "en": {"phrase": "A legato phrase", "pizz": "Pizzicato (plucked)",
           "note_pp": "A long note, pianissimo", "note_p": "A long note, piano",
           "note_mf": "A long note, mezzo-forte", "note_f": "A long note, forte",
           "note_ff": "A long note, fortissimo", "note_low": "A long note, low",
           "note_high": "A long note, high"},
}

LINKS = {
    "vsco": ["VSCO 2 Community Edition", "https://vis.versilstudios.com/vsco-community.html"],
    "tinysol": ["TinySOL (IRCAM)", "https://zenodo.org/record/3685367"],
    "iowa": ["University of Iowa MIS", "https://theremin.music.uiowa.edu/MIS.html"],
    "karoryfer": ["Karoryfer Samples", "https://www.karoryfer.com/karoryfer-samples"],
    "smolken": ["D. Smolken double bass", "https://github.com/sfzinstruments/dsmolken.double-bass"],
    "cc0": ["CC0 1.0", "https://creativecommons.org/publicdomain/zero/1.0/"],
    "ccby": ["CC BY 4.0", "https://creativecommons.org/licenses/by/4.0/"],
    "cantus": ["Cantus", "https://cantusdaw.com"],
}

HIDE_DATA = ["arcus", "karoryfer", "bigcat", "vsco", "tinysol", "iowa", "smolken", "record", "grabac",
             "model", "cantus", "beta", "round", "ronda", "luis"]
HIDE_SCREEN = "arcus|karoryfer|bigcat|vsco|tinysol|iowa|smolken|cantus|modelad|modelled|grabad|recorded"
HIDE_README = ["cargo", "Arcus", "Karoryfer", "Bigcat", "VSCO", "TinySOL", "Iowa", "Smolken", "ronda",
               "round", "Luis", "modelo", "model"]

# id: (es name, es article phrase, en name, items, mushra items, arcus files, recording files,
#      credit es, credit en, links, licence)
INST = {
    "violin": dict(
        es="violín", es_pl="violines", en="violin", en_pl="violins", prefix="strings2-vn",
        items=["phrase", "note_pp", "note_mf", "note_ff", "note_low", "note_high", "pizz"],
        mushra=["phrase", "note_pp", "note_mf", "note_ff"],
        arcus={"phrase": "strings/arcus-abx-violin.wav",
               "note_pp": "upper/ref/violin-A4-tinysol-pp-arcus-lufs23.wav",
               "note_mf": "upper/ref/violin-A4-tinysol-mf-arcus-lufs23.wav",
               "note_ff": "upper/ref/violin-A4-tinysol-ff-arcus-lufs23.wav",
               "note_low": "upper/ref/violin-G3-f-arcus-lufs23.wav",
               "note_high": "upper/ref/violin-E5-f-arcus-lufs23.wav",
               "pizz": "upper/ref/violin-A4-pizz-arcus-lufs23.wav"},
        rec={"phrase": "strings/abx-violin.wav",
             "note_pp": "upper/ref/violin-A4-tinysol-pp-rec-lufs23.wav",
             "note_mf": "upper/ref/violin-A4-tinysol-mf-rec-lufs23.wav",
             "note_ff": "upper/ref/violin-A4-tinysol-ff-rec-lufs23.wav",
             "note_low": "upper/ref/violin-G3-f-rec-lufs23.wav",
             "note_high": "upper/ref/violin-E5-f-rec-lufs23.wav",
             "pizz": "upper/ref/violin-A4-pizz-rec-lufs23.wav"},
        window={"phrase": PHRASE_WINDOW},
        licence="CC0-1.0 (VSCO 2 CE), CC-BY-4.0 (TinySOL), Iowa-MIS",
        credit_es="Los violines grabados: el violín solista de VSCO 2 Community Edition (CC0 1.0; en la frase, sus muestras tocadas por el sampler de Cantus con el mismo MIDI; las notas Sol3 y Mi5), el violín de TinySOL del IRCAM (CC BY 4.0; el La4 en pp, mf y ff) y el de los Musical Instrument Samples de la Universidad de Iowa (el pizzicato La4; «sin restricciones»).",
        credit_en="The recorded violins: VSCO 2 Community Edition's solo violin (CC0 1.0; in the phrase, its samples played by Cantus's sampler from the same MIDI; the G3 and E5 notes), IRCAM's TinySOL violin (CC BY 4.0; the A4 at pp, mf and ff) and the University of Iowa Musical Instrument Samples' violin (the A4 pizzicato; \"without restrictions\").",
        links=["vsco", "cc0", "tinysol", "ccby", "iowa", "cantus"]),
    "viola": dict(
        es="viola", es_pl="violas", en="viola", en_pl="violas", prefix="strings2-va",
        items=["note_pp", "note_mf", "note_ff", "note_low", "note_high", "pizz"],
        mushra=["note_pp", "note_mf", "note_ff", "note_low"],
        arcus={"note_pp": "upper/ref/viola-D4-tinysol-pp-arcus-lufs23.wav",
               "note_mf": "upper/ref/viola-D4-tinysol-mf-arcus-lufs23.wav",
               "note_ff": "upper/ref/viola-D4-tinysol-ff-arcus-lufs23.wav",
               "note_low": "upper/ref/viola-C3-mf-arcus-lufs23.wav",
               "note_high": "upper/ref/viola-A4-ff-arcus-lufs23.wav",
               "pizz": "upper/ref/viola-D4-pizz-arcus-lufs23.wav"},
        rec={"note_pp": "upper/ref/viola-D4-tinysol-pp-rec-lufs23.wav",
             "note_mf": "upper/ref/viola-D4-tinysol-mf-rec-lufs23.wav",
             "note_ff": "upper/ref/viola-D4-tinysol-ff-rec-lufs23.wav",
             "note_low": "upper/ref/viola-C3-mf-rec-lufs23.wav",
             "note_high": "upper/ref/viola-A4-ff-rec-lufs23.wav",
             "pizz": "upper/ref/viola-D4-pizz-rec-lufs23.wav"},
        window={},
        licence="CC-BY-4.0 (TinySOL), Iowa-MIS",
        credit_es="Las violas grabadas: la viola de TinySOL del IRCAM (CC BY 4.0; el Re4 en pp, mf y ff) y la de los Musical Instrument Samples de la Universidad de Iowa (Do3, La4 y el pizzicato Re4; «sin restricciones»). No hay una frase: no encontramos una viola solista grabada nota a nota con una licencia libre.",
        credit_en="The recorded violas: IRCAM's TinySOL viola (CC BY 4.0; the D4 at pp, mf and ff) and the University of Iowa Musical Instrument Samples' viola (C3, A4 and the D4 pizzicato; \"without restrictions\"). There is no phrase: we found no solo viola sampled note by note under a free licence.",
        links=["tinysol", "ccby", "iowa", "cantus"]),
    "cello": dict(
        es="violonchelo", es_pl="violonchelos", en="cello", en_pl="cellos", prefix="strings2-vc",
        items=["phrase", "note_p", "note_mf", "note_f", "note_ff", "pizz"],
        mushra=["phrase", "note_p", "note_mf", "note_f"],
        arcus={"phrase": "strings/arcus-abx-cello.wav", "pizz": "strings/arcus-abx-cello.wav",
               "note_p": "lower/ref/cello-A3-p-arcus-lufs23.wav",
               "note_mf": "lower/ref/cello-A3-mf-arcus-lufs23.wav",
               "note_f": "lower/ref/cello-A3-f-arcus-lufs23.wav",
               "note_ff": "lower/ref/cello-A3-tinysol-ff-arcus-lufs23.wav"},
        rec={"phrase": "strings/abx-cello.wav", "pizz": "strings/abx-cello.wav",
             "note_p": "lower/ref/cello-A3-p-rec-lufs23.wav",
             "note_mf": "lower/ref/cello-A3-mf-rec-lufs23.wav",
             "note_f": "lower/ref/cello-A3-f-rec-lufs23.wav",
             "note_ff": "lower/ref/cello-A3-tinysol-ff-rec-lufs23.wav"},
        window={"phrase": PHRASE_WINDOW, "pizz": PIZZ_WINDOW},
        licence="CC0-1.0 (Karoryfer Bigcat cello), CC-BY-4.0 (TinySOL)",
        credit_es="Los violonchelos grabados: el Bigcat cello de Karoryfer Samples (CC0 1.0; en la frase y el pizzicato, sus muestras tocadas por el sampler de Cantus con el mismo MIDI; sus notas largas de La3 en p, mf y f) y el violonchelo de TinySOL del IRCAM (CC BY 4.0; el La3 en ff).",
        credit_en="The recorded cellos: Karoryfer Samples' Bigcat cello (CC0 1.0; in the phrase and the pizzicato, its samples played by Cantus's sampler from the same MIDI; its long A3 notes at p, mf and f) and IRCAM's TinySOL cello (CC BY 4.0; the A3 at ff).",
        links=["karoryfer", "cc0", "tinysol", "ccby", "cantus"]),
    "bass": dict(
        es="contrabajo", es_pl="contrabajos", en="double bass", en_pl="double basses", prefix="strings2-cb",
        items=["phrase", "note_p", "note_mf", "note_f", "note_ff", "pizz"],
        mushra=["phrase", "note_p", "note_mf", "note_f"],
        arcus={"phrase": "strings/arcus-abx-bass.wav", "pizz": "strings/arcus-abx-bass.wav",
               "note_p": "lower/ref/bass-D2-p-arcus-lufs23.wav",
               "note_mf": "lower/ref/bass-D2-mf-arcus-lufs23.wav",
               "note_f": "lower/ref/bass-D2-f-arcus-lufs23.wav",
               "note_ff": "lower/ref/bass-D2-tinysol-ff-arcus-lufs23.wav"},
        rec={"phrase": "strings/abx-bass.wav", "pizz": "strings/abx-bass.wav",
             "note_p": "lower/ref/bass-D2-p-rec-lufs23.wav",
             "note_mf": "lower/ref/bass-D2-mf-rec-lufs23.wav",
             "note_f": "lower/ref/bass-D2-f-rec-lufs23.wav",
             "note_ff": "lower/ref/bass-D2-tinysol-ff-rec-lufs23.wav"},
        window={"phrase": PHRASE_WINDOW, "pizz": PIZZ_WINDOW},
        licence="CC0-1.0 (Smolken double bass), CC-BY-4.0 (TinySOL)",
        credit_es="Los contrabajos grabados: el contrabajo de D. Smolken (CC0 1.0; en la frase y el pizzicato, sus muestras tocadas por el sampler de Cantus con el mismo MIDI; sus notas largas de Re2 en p, mf y f) y el contrabajo de TinySOL del IRCAM (CC BY 4.0; el Re2 en ff).",
        credit_en="The recorded double basses: D. Smolken's double bass (CC0 1.0; in the phrase and the pizzicato, its samples played by Cantus's sampler from the same MIDI; its long D2 notes at p, mf and f) and IRCAM's TinySOL double bass (CC BY 4.0; the D2 at ff).",
        links=["smolken", "cc0", "tinysol", "ccby", "cantus"]),
}

ABX_TRIALS, SECS = 16, {"abx": 30, "pref": 20, "mushra": 120}


def minutes(c):
    s = ABX_TRIALS * SECS["abx"] + len(c["mushra"]) * SECS["mushra"] + (len(c["items"]) + 2) * SECS["pref"]
    return round(s / 60)


def section(key, c):
    m = minutes(c)
    es, en = c["es"], c["en"]
    art_es = "una" if key == "viola" else "un"
    has_phrase = "phrase" in c["items"]
    what_es = ("una frase, notas largas y un pizzicato" if has_phrase else "notas largas y un pizzicato")
    what_en = ("a phrase, long notes and a pizzicato" if has_phrase else "long notes and a pizzicato")
    text = {
        "es": {
            "lead": f"Vas a escuchar {what_es} de {es}, cada uno sonado de dos maneras distintas, y a responder tres cosas: si distingues las dos, cuánto se parece cada muestra a una referencia y cuál te suena mejor. No hay respuestas correctas ni incorrectas en tus gustos.",
            "howlong": f"Dura unos {m} minutos. Puedes pararla cuando quieras: tus respuestas se guardan en este navegador y, al volver a abrir la página, sigues donde lo dejaste.",
            "q_strings": "¿Tocas un instrumento de cuerda frotada?",
            "strings_no": "No", "strings_some": "Un poco", "strings_yes": "Sí",
            "abx_help": f"A y B son dos {c['es_pl']} distintos. X es uno de los dos, elegido al azar. Escucha A, B y X cuantas veces quieras: si cambias mientras suena, sigue desde el mismo punto (pulsar otra vez el que suena vuelve al principio). Luego di cuál es X. Si no lo distingues, elige al azar: también es un resultado.",
            "pref_help": f"Dos clips de lo mismo. ¿Cuál suena más a {art_es} buen{'a' if key == 'viola' else ''} {es} de verdad, bien grabad{'a' if key == 'viola' else 'o'}? Elige uno o di que no tienes preferencia. Una palabra sobre el porqué ayuda mucho (opcional).",
            "note": "¿Por qué? (opcional: artificial, áspero, apagado, sin cuerpo, sin arco, ataque, final, vibrato, natural…)",
            "main_done_2": "Has terminado la prueba. Mira tus resultados y descarga el archivo para enviarlo.",
            "reveal": "Qué sonido era cada uno",
            "credit_rec": c["credit_es"],
            "credit_cantus": f"El otro sonido es Arcus, la cuerda frotada modelada de Cantus, un estudio de música libre y gratuito (la versión del 30 de noviembre de 2026). Los clips se igualaron en sonoridad (ITU-R BS.1770) y en duración, y su primera nota se alineó; no se les hizo nada más. Las anclas son la grabación con paso bajo (ITU-R BS.1534).",
            "voice_arcus": "Arcus (modelado)",
            "voice_recording": f"{es[0].upper() + es[1:]} grabad{'a' if key == 'viola' else 'o'}",
        },
        "en": {
            "lead": f"You will hear {what_en} on a {en}, each sounded two different ways, and answer three things: whether you can tell the two apart, how close each sample is to a reference, and which one sounds better to you. There are no right or wrong answers about taste.",
            "howlong": f"It takes about {m} minutes. You can stop whenever you like: your answers are kept in this browser, and when you open the page again you carry on where you left off.",
            "q_strings": "Do you play a bowed string instrument?",
            "strings_no": "No", "strings_some": "A little", "strings_yes": "Yes",
            "abx_help": f"A and B are two different {c['en_pl']}. X is one of them, picked at random. Listen to A, B and X as often as you like: switching while it plays carries on from the same point (pressing the one playing goes back to the start). Then say which one X is. If you cannot tell, pick at random: that is a result too.",
            "pref_help": f"Two clips of the same thing. Which sounds more like a fine real {en}, well recorded? Choose one, or say you have no preference. A word on why helps a lot (optional).",
            "note": "Why? (optional: artificial, harsh, dull, thin, no bow, attack, ending, vibrato, natural…)",
            "main_done_2": "You have finished the test. See your results and download the file to send it.",
            "reveal": "Which sound was which",
            "credit_rec": c["credit_en"],
            "credit_cantus": "The other sound is Arcus, the modelled bowed string of Cantus, a free and open music studio (the version of 30 November 2026). The clips were matched in loudness (ITU-R BS.1770) and length, and their first note aligned; nothing else was done to them. The anchors are the recording low-passed (ITU-R BS.1534).",
            "voice_arcus": "Arcus (modelled)",
            "voice_recording": f"Recorded {en}",
        },
    }
    readme = {
        "es": f"# Prueba de escucha: {es}\n\n1. Descomprime la carpeta y abre `index.html` con el navegador (doble clic). Funciona sin internet.\n2. Usa auriculares o buenos altavoces, en un lugar silencioso. Ajusta el volumen con el primer clip y no lo cambies: los clips de cada pregunta tienen la misma sonoridad.\n3. Tres partes: distinguir dos sonidos (A, B y X), puntuar de 0 a 100 cuánto se parecen varias muestras a una referencia, y elegir el que prefieres. Unos {m} minutos.\n4. Puedes parar cuando quieras: las respuestas se guardan en el navegador.\n5. Al terminar, pulsa «Descargar resultados (JSON)» y envía ese archivo a quien te pasó la prueba.\n",
        "en": f"# Listening test: {en}\n\n1. Unzip the folder and open `index.html` in a browser (double-click). It works offline.\n2. Use headphones or good speakers somewhere quiet. Set the volume on the first clip and leave it: the clips of each question have the same loudness.\n3. Three parts: telling two sounds apart (A, B and X), rating from 0 to 100 how close several samples are to a reference, and choosing the one you prefer. About {m} minutes.\n4. You can stop whenever you like: your answers are kept in the browser.\n5. When you finish, press \"Download results (JSON)\" and send that file to whoever gave you the test.\n",
    }
    items = c["items"]
    return {
        "kit_prefix": c["prefix"],
        "made_by": "python -I tools/arcus/abx_subjects.py; bash tools/arcus/abx_kits.sh (r43 abx-arcus)",
        "items": items,
        "voices": {
            "arcus": {"dir": L, "files": {it: c["arcus"][it] for it in items},
                      "what": "Arcus at this build: the phrase and its plucked bar through the engine at its factory preset (strings_listen), the notes at its defaults on the recording's key, dynamic and length (arcus_upper_listen)"},
            "recording": {"dir": L, "files": {it: c["rec"][it] for it in items},
                          "licence": c["licence"], "credit": c["credit_en"]},
        },
        "window": c["window"],
        "parts": ["abx", "mushra", "pref"],
        "abx": ["arcus", "recording"],
        "extra": None,
        "pref": [["arcus", "recording"]],
        "catch": 2,
        "mushra": {"reference": "recording", "conditions": ["arcus"], "anchors": [3500, 7000],
                   "items": c["mushra"]},
        "target_lufs": -23.0, "ceiling_db": -1.0, "fade_s": 0.1, "pre_roll_s": 0.08, "max_s": 19.0,
        "readme": readme,
        "page": {
            "id": "arcus", "play": "strings",
            "trials": {"abx": ABX_TRIALS, "extra": 0},
            "secs": SECS,
            "pairs": [["arcus", "recording"]],
            "hide": {"data": HIDE_DATA, "screen": HIDE_SCREEN, "readme": HIDE_README},
            "items": {lang: {it: ITEM_NAMES[lang][it] for it in items} for lang in ("es", "en")},
            "credits": {"text": ["credit_rec", "credit_cantus"], "links": [LINKS[k] for k in c["links"]]},
            "text": text,
        },
    }


def main():
    for key, c in INST.items():
        p = HERE / f"arcus-{key}" / "subject.json"
        raw = p.read_text(encoding="utf-8").rstrip()
        # The rest of the file as it is written: the section replaced (or added) last.
        at = raw.find(',\n "listening":')
        head = raw[:at] if at >= 0 else raw[:-1].rstrip()
        body = json.dumps(section(key, c), indent=1, ensure_ascii=False).replace("\n", "\n ")
        text = head + ',\n "listening": ' + body + "\n}\n"
        json.loads(text)
        p.write_text(text, encoding="utf-8", newline="\n")
        print(f"{p}: {len(c['items'])} items, about {minutes(c)} min")


if __name__ == "__main__":
    main()
