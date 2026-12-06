#!/usr/bin/env bash
# r45:roll — render the adaptive piano roll's techniques for the owner's ear (ADRs 0170, 0171):
# the nylon guitar's palm mute, dead note, harmonic, slide, bend, hammer-on, pull-off and strum,
# and Arcus's violin harmonic and col legno, each after the plain note it changes.
#
#   bash tools/roll/listen.sh [out]     # default: $CANTUS_WORK/listen/r45-roll
#
# Then open <out>/index.html (written by hand beside the WAVs: the steps and the references).
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
. "$here/tools/sound-refs/cantus_paths.sh"
out=${1:-$CANTUS_WORK/listen/r45-roll}
mkdir -p "$out"
cd "$here"
bash /f/projects/cantus/tools/build/slot.sh cargo run --release -q -p cantus-ui --example roll_listen -- "$out"
