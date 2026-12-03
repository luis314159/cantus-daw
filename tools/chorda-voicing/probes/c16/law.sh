#!/usr/bin/env bash
# Round 44: does Chorda's dynamic law answer the felt?  bash law.sh <tag> "<extra knobs>"
#
# A real piano opens about two decibels of top for every decibel of body (2.4-3.4 from C2 to C4,
# `docs/round44/piano-dynamic-law.md`) and the shipped voicing opens one (1.87-2.21). The felt is
# where that lives: `felt_p` moves the exponent of Stulov's `F = K*u^p` and ships at 0, and
# `felt_soft` softens the felt for soft and mezzo strikes alone - a darker pp, which is the shape
# of the gap - and ships at 1.0, which is off.
#
# Renders the velocity sweep for candidate 16 plus whatever is passed, then prints the law of
# every note beside the base's. Set BASE to another spec, EXE to another build.
set -u
. "$(dirname "${BASH_SOURCE[0]}")/../../env.sh"
export CHORDA_PARTIALS=${CHORDA_PARTIALS:-$C16_PARTIALS}
export CHORDA_LEVELS=${CHORDA_LEVELS:-$C16_LEVELS}
out=${LAWOUT:-$V/r44law}
spec="$(head -1 "${BASE:-$C16_SPEC}")${2:+,$2}"
CHORDA_PHRASES=vsweep "${EXE:-$CHORDA_EXE}" lab "$out" "$1" "$spec" >"$out.$1.log" 2>&1 || {
  echo "== $1: RENDER FAILED, see $out.$1.log"; tail -3 "$out.$1.log"; exit 1; }
echo "== $1: ${2:-base (candidate 16 as shipped)}"
"$PY" -I "$T/piano_law.py" engine --lab "$out" --src "$1" \
  | grep -E "through the engine, C|^      0-400 ms"
