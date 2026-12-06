#!/usr/bin/env bash
# Round 45, `looks` (ADR 0177): every look under each of its choices, for the owner and the
# reviews, through the `shoot_looks` example (1920 x 1080, the interface at 125 %, Night,
# English unless LANG_SHOT=es). Run from the repository's root:
#
#   bash tools/looks/shots.sh <out dir>
#
# Writes one PNG per case and choice into <out dir> (see `shoot_looks`'s header for names).
set -eu
out="${1:?usage: shots.sh <out dir>}"
lang="--lang=${LANG_SHOT:-en}"
run() { cargo run -q -j 3 -p cantus-ui --example shoot_looks -- "$out" "$lang" "$@"; }
for h in equal band classic; do run --head=$h mixer; done
for i in track chosen; do run --icons=$i mixer; done
for m in knob hidden; do run --mix=$m inspector; done
for t in calm full; do run --title=$t dev-comp dev-comp-hover; done
for c in sections original; do run --culmen=$c dev-culmen; done
for n in hero original; do run --nitor=$n dev-nitor; done
for c in faces drawings; do run --cards=$c picker-fx; done
for s in 0 900 1800 2700 3600 4500; do run --scroll=$s settings-appearance; mv "$out/settings-appearance-${LANG_SHOT:-en}-125.png" "$out/settings-appearance-at$s-${LANG_SHOT:-en}-125.png"; done
# Round 45's second answers.
for c in sections original; do run --comprimo=$c dev-comp; run --multiplex=$c dev-multiband; done
for n in letters solfege; do run --notes=$n dev-tonus dev-anulus inspector; done
