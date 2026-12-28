#!/usr/bin/env bash
# Every unit's editor shot with its map, for the display checker (round 45, `polish`; ADR 0175):
# the 43 effects and the 13 instruments, in a theme pair (the default's night and its paper),
# at the zooms asked, in English and Spanish.
#
#   bash tools/shots/shoot_units.sh <out-dir> [zoom…]        (default zooms: 1 1.25 2 — every batch since round 51's batch 5)
#   THEME=<preset id> bash tools/shots/shoot_units.sh …       another pair's night (and PAPER_THEME= its day)
#   UNITS="dev-eq dev-comp" bash tools/shots/shoot_units.sh … only those
#   python tools/shots/check_displays.py <out-dir>/night <out-dir>/paper
#
# Builds through tools/build/slot.sh at -j 2. Writes <out-dir>/{night,paper}/<case>-…png with
# their .map.json and .ground.png beside them.
set -u
out=${1:?out dir}
shift
zooms=${*:-1 1.25 2}
here=$(cd "$(dirname "$0")/../.." && pwd)
units=${UNITS:-"dev-eq dev-comp dev-limiter dev-space dev-multiband dev-deesser dev-gate dev-latitudo dev-culmen dev-fervor dev-concentus dev-flexus dev-phasis dev-tremor dev-vibrans dev-anulus dev-translatio dev-fluctus dev-tonsor dev-impetus dev-discrimen dev-speculum dev-tonus dev-aula dev-cribrum dev-fragor dev-lapsus dev-vetus dev-libra dev-tabula dev-saltus dev-rota dev-arca dev-loquax dev-fractus dev-caelum dev-vinculum dev-lenis dev-cedo dev-purus dev-comparatio dev-nitor dev-delay dev-unda dev-calor dev-modulus dev-exemplar dev-gravis dev-lamina dev-organum dev-chorda dev-saltator dev-tympanum dev-fides dev-arcus dev-pulsus"}
mkdir -p "$out/night" "$out/paper"
cd "$here" || exit 1
night=${THEME:+--theme=$THEME}
paper=${PAPER_THEME:+--theme=$PAPER_THEME}
for z in $zooms; do
  # shellcheck disable=SC2086
  bash tools/build/slot.sh cargo run -q -j 2 -p cantus-ui --example shoot_polish -- \
    "$out/night" --map --zoom="$z" $night $units > "$out/night-$z.log" 2>&1
  echo "night $z: $?"
  # shellcheck disable=SC2086
  bash tools/build/slot.sh cargo run -q -j 2 -p cantus-ui --example shoot_polish -- \
    "$out/paper" --map --zoom="$z" --paper $paper $units > "$out/paper-$z.log" 2>&1
  echo "paper $z: $?"
done
