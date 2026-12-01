#!/usr/bin/env bash
# One short, from the app to the phone-ready mp4 (tools/video/shorts/README.md):
#
#   bash tools/video/shorts/make.sh <short> <lang> [film|titles|cut|all]
#
# film:   film.exe's scene for the short, vertical (a 1080 x 1350 picture, 2 px a point);
# titles: short.html's frames over it (render.mjs, the scene's JSON for its times);
# cut:    the picture under the titles at y 300, the scene's own sound at -14 LUFS, H.264.
# Everything lands in $WORK/shorts/<short>-<lang>/ ($WORK: F:/projects/video-work). The
# film exe is built by: bash tools/build/slot.sh cargo build --release -j 2 -p cantus-ui
# --example film -p cantus-ml --bins
set -euo pipefail
short=${1:?short id, e.g. stems}
lang=${2:?en or es}
what=${3:-all}
WORK=${WORK:-/f/projects/video-work}
FF=${FF:-$(ls "$WORK"/tools/ffmpeg/*/bin/ffmpeg.exe | head -1)}
here=$(cd "$(dirname "$0")/../../.." && pwd)
out="$WORK/shorts/$short-$lang"
scene="v-$short"
mkdir -p "$out"

# A narrated short: its lines' WAVs and lengths in $out/voice (voice/say.ps1 for a draft, the
# ElevenLabs takes for the real voice); the take paces its steps by them.
voice=""
[[ -f "$out/voice/voice.json" ]] && voice=$(cygpath -w "$out/voice/voice.json")
if [[ $what == film || $what == all ]]; then
  # The stems short's model runs in the ML helper; the film's exe is not beside it.
  CANTUS_SHORTS_VOICE="$voice" CANTUS_ML_EXE=$(cygpath -w "$here/target/release/cantus-ml.exe")   "$here/target/release/examples/film.exe" --out "$(cygpath -w "$out/film")" --scene "$scene" \
    --lang "$lang" --fps 30 --scale 2 --frame 1080x1350
fi
if [[ $what == titles || $what == all ]]; then
  rm -rf "$out/titles"
  node "$here/tools/video/shorts/render.mjs" "$out/titles" --short "$short" --lang "$lang" \
    --fps 30 --times "$out/film/$scene.json"
fi
if [[ $what == cut || $what == all ]]; then
  frames=$(python -c "import json,sys;print(json.load(open(sys.argv[1]))['frames'])" "$out/film/$scene.json")
  dur=$(python -c "print($frames/30)")
  # The sound to -14 LUFS by one gain (measured first: no dynamic levelling), its peaks held
  # under -1.5 dBFS, a 1.2 s fade at the end.
  sound="$out/film/$scene.wav"
  if [[ -n $voice ]]; then
    # The narration over the take's sound, the music ducked under it (voice/mix.py).
    python -I "$here/tools/video/shorts/voice/mix.py" "$FF" "$out/film/$scene.json" "$out/voice" "$sound" "$out/mix.wav"
    sound="$out/mix.wav"
  fi
  meas=$("$FF" -hide_banner -nostats -i "$sound" -af ebur128=peak=true -f null - 2>&1)
  I=$(echo "$meas" | grep -E "^\s+I:" | tail -1 | awk '{print $2}')
  gain=$(python -c "print(round(-14.0-($I),2))")
  "$FF" -hide_banner -loglevel warning -y     -f lavfi -i "color=c=0x181d22:s=1080x1920:r=30:d=$dur"     -framerate 30 -i "$out/film/$scene/%05d.png"     -framerate 30 -i "$out/titles/%05d.png"     -i "$sound"     -filter_complex "[0][1]overlay=0:300:eof_action=pass[a];[a][2]overlay=0:0:eof_action=pass,format=yuv420p[v];[3]volume=${gain}dB,alimiter=limit=0.84:level=false,afade=t=out:st=$(python -c "print($dur-1.2)"):d=1.2,aresample=48000[s]"     -map "[v]" -map "[s]" -fps_mode cfr -r 30 -c:v libx264 -preset slow -crf 17 -profile:v high -pix_fmt yuv420p     -c:a aac -b:a 192k -movflags +faststart -t "$dur" "$out/cantus-$short-$lang.mp4"
  echo "wrote $out/cantus-$short-$lang.mp4 (sound $I LUFS, gain $gain dB)"
fi
