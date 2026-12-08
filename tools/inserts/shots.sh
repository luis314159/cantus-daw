#!/usr/bin/env bash
# Round 47, `inserts` (ADR 0181): the insert panel and the inspector's channel sheet as the
# chain grows (0, 2, 9, 14 inserts; 32 for the scroll), each input-row look (lines,
# labelled, and round 46's compact one) and each slot look (grow; ten, the panel before
# round 47), in Night and Paper, English and Spanish, at scale 2 (ZOOMS="2 1.25" for more).
#
#   bash tools/inserts/shots.sh <out dir>
#
# Writes the example's `<case>-<n>-<slots>-<row>[-offset][-paper]-<lang>-<zoom>.png`, their
# `-crop.png`, and `sheet-<case>-…png`: the crops for 0, 2, 9 and 14 side by side.
set -eu
out=${1:?usage: shots.sh <out dir>}
here=$(cd "$(dirname "$0")/../.." && pwd)
cd "$here"
export PATH="$HOME/.cargo/bin:$PATH"
bash tools/build/slot.sh cargo build -q -p cantus-ui --example shoot_inserts
exe="${CARGO_TARGET_DIR:-target}/debug/examples/shoot_inserts"
for zoom in ${ZOOMS:-2}; do
  for lang in en es; do
    for paper in "" --paper; do
      for row in lines labelled; do
        "$exe" "$out" --lang=$lang --zoom=$zoom $paper --slots=grow --row=$row \
          sheet-panel sheet-inspector
        "$exe" "$out" --lang=$lang --zoom=$zoom $paper --slots=grow --row=$row --n=2 \
          --offset --crop panel
      done
      # Round 46's look, kept as a choice: ten slots, the one-line row.
      "$exe" "$out" --lang=$lang --zoom=$zoom $paper --slots=ten --row=compact \
        --ns=2,14 sheet-panel
      # The scroll: 32 inserts on a laptop's height.
      "$exe" "$out" --lang=$lang --zoom=$zoom $paper --slots=grow --row=lines --n=32 \
        --crop panel
    done
  done
done
