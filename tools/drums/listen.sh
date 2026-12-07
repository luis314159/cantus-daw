#!/usr/bin/env bash
# Round 46, drum-song (ADR 0179): render the song blocks' e2e song — intro, verse and chorus
# laid from sections on Tympanum's studio kit, the verse with Vary +2 and a fill every 4 bars,
# the chorus Vary −1 with one clip edited by hand — to a WAV for listening.
#
# Usage:
#   bash tools/drums/listen.sh <out.wav>
#
# Runs `drum_song_e2e` with CANTUS_DRUM_SONG_WAV set (through tools/build/slot.sh, with the
# caller's CARGO_TARGET_DIR). The WAV is 48 kHz 16-bit stereo, peak-normalised to −1 dBFS.
set -euo pipefail
out=${1:?usage: listen.sh <out.wav>}
case "$out" in /*|?:*) ;; *) out="$PWD/$out" ;; esac
here=$(cd "$(dirname "$0")/../.." && pwd)
cd "$here"
CANTUS_DRUM_SONG_WAV="$out" bash /f/projects/cantus/tools/build/slot.sh \
  cargo test -p cantus-ui --test drum_song_e2e a_drum_part_from_sections -- --nocapture 2>&1 | tail -3
ls -la "$out"
