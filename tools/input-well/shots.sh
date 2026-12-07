#!/usr/bin/env bash
# Round 46, `input-well` (ADR 0176): every picture of a strip's input — the insert panel's
# row, the inspector's row, the grouped menu, an instrument's strip, the strip well — in
# Night and Paper, English and Spanish, at 125 % (and 100 % with ZOOMS="1 1.25").
#
#   bash tools/input-well/shots.sh <out dir>
#
# Writes `<case>[-paper][-well]-<lang>-<zoom>.png` and its `-crop.png` (the panel's or the
# inspector's region at the picture's own pixels, never magnified).
set -eu
out=${1:?usage: shots.sh <out dir>}
here=$(cd "$(dirname "$0")/../.." && pwd)
cd "$here"
export PATH="$HOME/.cargo/bin:$PATH"
bash tools/build/slot.sh cargo build -q -p cantus-ui --example shoot_input_well
exe="${CARGO_TARGET_DIR:-target}/debug/examples/shoot_input_well"
for zoom in ${ZOOMS:-1.25}; do
  for lang in en es; do
    for paper in "" --paper; do
      "$exe" "$out" --crop --map --lang=$lang --zoom=$zoom $paper \
        panel panel-menu inspector inspector-menu inspector-delay panel-delay instrument
      "$exe" "$out" --crop --map --lang=$lang --zoom=$zoom $paper --well panel
    done
  done
done
