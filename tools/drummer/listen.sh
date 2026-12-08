#!/usr/bin/env bash
# The drummer's listening page (round 47, ADR 0183): each rudiment at two tempos through
# Tympanum and a General MIDI kit, a row's swing, humanise at two Variations, note repeat
# with a ramp and the hi-hat openness lane — WAVs rendered offline and index.html (Spanish)
# with one line of what to listen for under each player.
#
# Usage (from the repository's root):
#   bash tools/drummer/listen.sh [<out dir>]
# <out dir> defaults to $CANTUS_WORK/listen/r47-drummer (F:/projects/cantus-work/... when
# CANTUS_WORK is not set).
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
work=${CANTUS_WORK:-F:/projects/cantus-work}
out=${1:-$work/listen/r47-drummer}
exec bash tools/build/slot.sh cargo run -p cantus-ui --example drummer_listen -- "$out"
