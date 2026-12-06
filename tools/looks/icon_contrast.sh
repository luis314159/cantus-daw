#!/usr/bin/env bash
# Round 45, `looks` (ADR 0177 §5): the strips' icons measured on the glyph's body in every
# shipped theme, at 100 % and 125 % — each head's icon rectangle as `shoot_looks
# --icons-report` prints it, its ground and ink through `tools/polish/contrast.py`. An icon
# is non-text: 3:1. Run from the repository's root:
#
#   bash tools/looks/icon_contrast.sh <out dir> [python]
#
# Writes <out dir>/mixer-<theme>-…png and prints one line per icon, then the lowest ratio
# per theme and zoom (`MIN <theme> <zoom> <ratio>`).
set -eu
out="${1:?usage: icon_contrast.sh <out dir> [python]}"
py="${2:-python}"
mkdir -p "$out"
themes=$(sed -n '/^pub const PRESETS/,/^];/p' crates/cantus-ui/src/kit/appearance.rs | grep -o '("[a-z_]*"' | tr -d '("')
for t in $themes; do
  for z in 1 1.25; do
    log=$(cargo run -q -j 3 -p cantus-ui --example shoot_looks -- "$out" --theme="$t" --zoom="$z" --icons-report mixer)
    png=$(echo "$log" | grep -v '^ICON' | tail -1)
    specs=$(echo "$log" | awk '/^ICON/ { id = $4; gsub(":", "_", id); print "s" $2 "-" id ":" $3 }')
    [ -n "$specs" ] || { echo "MIN $t $z (no icons)"; continue; }
    res=$("$py" -I tools/polish/contrast.py "$png" $specs)
    echo "$res" | sed "s/^/$t $z /"
    echo "$res" | awk -v t="$t" -v z="$z" '{ r = $NF; sub(":1", "", r); if (min == "" || r + 0 < min) min = r + 0 } END { print "MIN", t, z, min }'
  done
done
