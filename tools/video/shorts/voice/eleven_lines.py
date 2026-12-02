"""A short's narration with ElevenLabs, line by line, in place of the draft voice (say.ps1):

    python -I tools/video/shorts/voice/eleven_lines.py --lines tools/video/shorts/voice/shido.json \
        --lang es --out F:/projects/video-work/shorts/shido-es/voice [--voice <id>] [--budget 6000]

Writes <out>/<nn>-<key>.wav (48 kHz) and <out>/voice.json, as say.ps1 does, so make.sh paces
and mixes the take by it unchanged. Each call goes through tools/video/voice/eleven-api.ps1,
which reads the key from Windows Credential Manager at the moment of use: it is never on a
command line, in a log or in a file here. The characters are added to the launch video's
ledger (F:/projects/video-work/voice/eleven/ledger.json) before each call, and a call that
would pass --budget is not made. A line already made is never paid for twice. The voices are
library voices on the owner's plan: Alejandro (Mexican narrator) in Spanish, Jon in English.
The settings are livelier than the launch video's calm narrator: a fun how-to.
"""

import argparse
import json
import subprocess
import sys
import wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
API = HERE.parent.parent / "voice" / "eleven-api.ps1"
sys.path.insert(0, str(HERE.parent.parent / "voice"))
from takes import spoken  # noqa: E402  (Kantus, Korda, Timpanum: the names as they are said)

MODEL = "eleven_multilingual_v2"
VOICES = {"es": ("NWqMOQLlMBaUbjKYdhbW", "Alejandro"), "en": ("MFZUKuGQUsGJPQjTS4wC", "Jon")}
SETTINGS = {"stability": 0.32, "similarity_boost": 0.8, "style": 0.45, "use_speaker_boost": True, "speed": 1.06}
SEED = 31
LEDGER = Path("F:/projects/video-work/voice/eleven/ledger.json")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--lines", required=True)
    ap.add_argument("--lang", choices=["es", "en"], required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--voice", default=None)
    ap.add_argument("--budget", type=int, default=6000, help="characters this run may spend")
    a = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    voice_id, name = (a.voice, a.voice) if a.voice else VOICES[a.lang]
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    script = json.loads(Path(a.lines).read_text(encoding="utf-8"))
    ledger = json.loads(LEDGER.read_text(encoding="utf-8")) if LEDGER.exists() else {"spent": 0, "calls": []}
    spent_here = 0
    done = []
    for n, line in enumerate(script["lines"], start=1):
        text = line[a.lang]
        said = spoken(text, a.lang)
        wav = out / f"{n:02d}-{line['key']}.wav"
        mark = out / f"{n:02d}-{line['key']}.eleven.json"
        fresh = mark.exists() and json.loads(mark.read_text(encoding="utf-8")).get("spoken") == said
        if not fresh:
            if spent_here + len(said) > a.budget:
                sys.exit(f"budget: {spent_here} spent here, {wav.name} ({len(said)}) would pass {a.budget}")
            body = out / "body.json"
            body.write_text(json.dumps({"text": said, "model_id": MODEL, "voice_settings": SETTINGS, "seed": SEED},
                                       ensure_ascii=False), encoding="utf-8")
            subprocess.run(["pwsh", "-NoProfile", "-File", str(API), "POST",
                            f"v1/text-to-speech/{voice_id}?output_format=wav_48000",
                            "-BodyFile", str(body), "-OutFile", str(wav)], check=True, capture_output=True, text=True)
            body.unlink()
            spent_here += len(said)
            ledger["spent"] += len(said)
            ledger["calls"].append({"take": f"short-{a.lang}-{wav.stem}", "chars": len(said)})
            LEDGER.write_text(json.dumps(ledger, indent=1), encoding="utf-8")
            mark.write_text(json.dumps({"spoken": said, "voice": name, "voice_id": voice_id, "model": MODEL,
                                        "settings": SETTINGS, "seed": SEED}, ensure_ascii=False, indent=1),
                            encoding="utf-8")
            print(wav.name, len(said), "chars", flush=True)
        with wave.open(str(wav)) as w:
            seconds = w.getnframes() / w.getframerate()
        done.append({"key": line["key"], "file": wav.name, "seconds": round(seconds, 3), "text": text})
    (out / "voice.json").write_text(json.dumps({"voice": f"ElevenLabs {name}", "lang": a.lang, "lines": done},
                                               ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{name}: {len(done)} lines -> {out} ({spent_here} chars this run, {ledger['spent']} on the ledger)")


main()
