#!/usr/bin/env bash
# Round 44 (chorda-c19): candidate 19's gates, as round 42 ran candidate 18's, against both
# recorded grands — the references fresh (the lab had been trimmed of its single notes), candidate
# 18 and 19 through the lab by name, then:
#   - table18.py  (round 42's own before -> after: the top keys' mechanics, the knock's fit, the
#                  bass's rise, middle C's partials) — candidate 19 must not undo candidate 18;
#   - tuning.py   (the tuning gate, every key at mf: the first partial within 10 cents of the
#                  reference's stretch) — a softer felt and a faster slowest hammer move the strike;
#   - the shipped check: the spec file and `base=shipped` must render the same bits.
#   bash run19.sh            (CHORDA_EXE: a lab build of this branch, which names base=c18)
set -eu
. "$(dirname "${BASH_SOURCE[0]}")/../../env.sh"
D=${CHORDA_DOWNLOADS:-$CANTUS_REFS/piano}
PH=middle_c,soft_chords,fast_run,ballad,ff_chord,bass,top,triad
NOTES=notes_pp,notes_mf,notes_ff
BK=bitklavier=pack:bitklavier-grand-stage-lid-ortf:grand
C19=$(head -1 "$T/candidates/c19/spec.txt")
unset CHORDA_PARTIALS CHORDA_LEVELS
if [ "${REFS:-1}" = 1 ]; then  # REFS=0: the grands are already rendered in this lab
  echo "== references (the two grands through the engine)"
  CHORDA_PHRASES=$NOTES "$CHORDA_EXE" render "$D" "$VW/notes5" salamander "$BK" >/dev/null
  CHORDA_PHRASES=$PH "$CHORDA_EXE" render "$D" "$VW/eng40" salamander "$BK" >/dev/null
  CHORDA_PHRASES=keys_mf "$CHORDA_EXE" render "$D" "$VW/keys" salamander >/dev/null
fi
echo "== candidates 18 and 19 through the lab"
for t in "c18r:base=c18" "c19:$C19"; do
  tag=${t%%:*}; spec=${t#*:}
  CHORDA_PHRASES=$PH "$CHORDA_EXE" lab "$VW/eng40" "$tag" "$spec" >/dev/null
  CHORDA_PHRASES=$NOTES "$CHORDA_EXE" lab "$VW/notes5" "$tag" "$spec" >/dev/null
  CHORDA_PHRASES=keys_mf "$CHORDA_EXE" lab "$VW/keys" "$tag" "$spec" >/dev/null
done
CHORDA_PHRASES=keys_mf "$CHORDA_EXE" lab "$VW/keys" c19s "base=shipped" >/dev/null
echo "== the spec file is what ships"
"$PY" -I - "$VW/keys/wav/c19/keys_mf.wav" "$VW/keys/wav/c19s/keys_mf.wav" <<'PYEOF'
import sys, numpy as np, soundfile as sf
a, _ = sf.read(sys.argv[1]); b, _ = sf.read(sys.argv[2])
n = min(len(a), len(b))
print('   samples %d, identical: %s, max |d| %.3g' % (n, bool(np.array_equal(a[:n], b[:n])),
      float(np.abs(a[:n] - b[:n]).max())))
PYEOF
echo "== table18 (round 42's), candidate 18 against 19"
"$PY" -I "$T/probes/c18/table18.py" c18r c19
for tag in c18r c19; do
  echo "== the tuning gate, $tag"
  "$PY" -I "$T/ana2/tuning.py" "$VW/keys/wav/$tag/keys_mf.wav" "$VW/keys/$tag-tuning.log" \
    >/dev/null 2>&1 && echo "   gate: pass" || echo "   gate: FAIL (exit $?)"
  head -12 "$VW/keys/$tag-tuning.log"
done
