"""The narration laid over a short's own sound (tools/video/shorts/README.md):

    python -I tools/video/shorts/voice/mix.py <ffmpeg> <scene.json> <voice-dir> <film.wav> <out.wav>

Each line of `<voice-dir>/voice.json` starts at the take's note of the same key (the scene's
JSON), a little after it (LEAD). The film's sound is ducked under the voice by a sidechain
compressor (about 7 dB while a line is said), and the two are summed. The result is 48 kHz
stereo float, for make.sh's loudness step.
"""

import json
import subprocess
import sys
from pathlib import Path

LEAD = 0.15  # seconds after the moment the line belongs to


def main() -> None:
    ff, scene, voice_dir, film, out = sys.argv[1:6]
    times = json.loads(Path(scene).read_text(encoding="utf-8"))
    # The voice padded with silence to the film's end: the sidechain ends with its key, and
    # the music with it (the first draft lost its last 12 s so).
    length = times["frames"] / times["fps"]
    voice_dir = Path(voice_dir)
    lines = json.loads((voice_dir / "voice.json").read_text(encoding="utf-8-sig"))["lines"]
    args = [ff, "-hide_banner", "-loglevel", "warning", "-y", "-i", film]
    parts = []
    used = 0
    for line in lines:
        at = times.get(line["key"])
        if not isinstance(at, (int, float)):
            print(f"mix: no time for {line['key']}: left out", file=sys.stderr)
            continue
        args += ["-i", str(voice_dir / line["file"])]
        used += 1
        ms = int(round((at + LEAD) * 1000))
        parts.append(f"[{used}]aresample=48000,aformat=channel_layouts=stereo,adelay={ms}|{ms}[v{used}]")
    if not used:
        sys.exit("mix: no line has a time")
    voices = "".join(f"[v{i}]" for i in range(1, used + 1))
    graph = ";".join(parts + [
        f"{voices}amix=inputs={used}:normalize=0,volume=1.0,apad=whole_dur={length:.3f}[voice]",
        "[voice]asplit=2[vk][vo]",
        "[0]aresample=48000[music]",
        "[music][vk]sidechaincompress=threshold=0.02:ratio=6:attack=15:release=350:makeup=1[duck]",
        "[duck][vo]amix=inputs=2:normalize=0:duration=first[out]",
    ])
    args += ["-filter_complex", graph, "-map", "[out]", "-c:a", "pcm_f32le", out]
    subprocess.run(args, check=True)
    print(f"mix: {used} lines over {Path(film).name} -> {out}")


main()
