#!/usr/bin/env bash
# The Grooves panel's pictures (round 46, ADR 0178): every case of
# crates/cantus-ui/examples/shoot_grooves.rs (panel, drag, fills, save) in Slate Lapis Calm
# and Slate Lapis Paper, English and Spanish, at 100 % and 125 %.
#
# Usage (from the repository's root):
#   bash tools/grooves/shots.sh [<out dir>]      # default docs/round46/grooves
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
out=${1:-docs/round46/grooves}
bash tools/build/slot.sh cargo build -p cantus-ui --example shoot_grooves
for lang in en es; do
  for theme in night light; do
    for z in z1 z1.25; do
      args=("$out" "$z")
      [ "$lang" = es ] && args+=(es)
      [ "$theme" = light ] && args+=(light)
      bash tools/build/slot.sh cargo run -q -p cantus-ui --example shoot_grooves -- "${args[@]}"
    done
  done
done
