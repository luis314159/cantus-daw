#!/usr/bin/env bash
# The groove library's listening pages (round 46, ADR 0178): every built-in groove rendered
# through Tympanum's studio kit and a General MIDI kit (Pulsus Studio), one MP3 per style and
# kit, a page per style with a player per groove, and index.html.
#
# Usage (from the repository's root):
#   bash tools/grooves/listen.sh [<out dir>] [style …]
# <out dir> defaults to $CANTUS_WORK/listen/r46-grooves (F:/projects/cantus-work/... when
# CANTUS_WORK is not set). Styles default to all 25.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
work=${CANTUS_WORK:-F:/projects/cantus-work}
out=${1:-$work/listen/r46-grooves}
shift || true
exec bash tools/build/slot.sh cargo run -p cantus-ui --example grooves_listen -- "$out" "$@"
