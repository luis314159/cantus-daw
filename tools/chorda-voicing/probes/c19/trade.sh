#!/usr/bin/env bash
# Round 44 (chorda-c19): the trade a softer felt makes, measured on both of its sides at once.
# A softer felt darkens the pp (the dynamic law: piano_law.py curve, the matched-loudness balance
# outside the grands' span) and also quietens the hammer's own noise between the partials
# (knockfit's between-partials score in the bass, round 42's: under candidate 18 1.56). Candidate
# 19's first strength took the bass's mf floor 9-16 dB under both grands at 1-4 kHz.
#   bash trade.sh "<tag>:<spec>" ...        (CHORDA_EXE: this branch's lab build)
set -eu
. "$(dirname "${BASH_SOURCE[0]}")/../../env.sh"
LAW=${LAWOUT:-$V/r44law}
unset CHORDA_PARTIALS CHORDA_LEVELS
tags=()
for t in "$@"; do
  tag=${t%%:*}; spec=${t#*:}; tags+=("$tag")
  CHORDA_PHRASES=vsweep "$CHORDA_EXE" lab "$LAW" "$tag" "$spec" >/dev/null
  CHORDA_PHRASES=notes_mf "$CHORDA_EXE" lab "$VW/notes5" "$tag" "$spec" >/dev/null
  echo "rendered $tag"
done
list=$(IFS=,; echo "${tags[*]}")
echo "== the law at a matched loudness (RMS dB outside the grands' span, C2-C6)"
"$PY" -I "$T/piano_law.py" curve --lab "$LAW" --src "s18,r64,$list" --notes C2,C3,C4,C5,C6 | tail -$((${#tags[@]} + 3))
echo "== the bass's floor between partials at mf (knockfit, keys 24-45, mf alone; candidate 18 and 19 first, as rendered)"
T="$T" "$PY" -I - "$VW/notes5/wav" c18r c19 "${tags[@]}" <<'PYEOF'
import os, sys
here = os.environ.get('T', '.')
sys.path[:0] = [os.path.join(here, 'probes', 'c17'), os.path.join(here, 'probes', 'c18'), here]
import knockfit
bass = [k for k in knockfit.KEYS if 24 <= k <= 45]
for tag in sys.argv[2:]:
    print('   %-8s %6.2f' % (tag, knockfit.between_score(os.path.join(sys.argv[1], tag), bass,
                                                       dyns=('mf',))))
PYEOF
echo "== a player's pp: velocity 30 against candidate 18 at the same velocity (dB under 2 kHz / balance)"
T="$T" "$PY" -I - "$LAW" s18 "${tags[@]}" <<'PYEOF'
import os, sys
here = os.environ.get('T', '.')
sys.path[:0] = [here]
import piano_law, nonlinear
lab, ref, tags = sys.argv[1], sys.argv[2], sys.argv[3:]
def rung30(tag, key):
    x, sr = nonlinear.read(os.path.join(lab, 'wav', tag, 'vsweep.wav'))
    segs, vels = piano_law.strokes(x, sr, key)
    return piano_law.rung(segs[vels.index(30)], sr, (0, 400))
for tag in tags:
    cells = []
    for name, key in (('C2', 36), ('C3', 48), ('C4', 60)):
        a, b = rung30(ref, key), rung30(tag, key)
        cells.append('%s %+5.1f / %+5.1f' % (name, b[0] - a[0], (b[1] - b[0]) - (a[1] - a[0])))
    print('   %-8s %s' % (tag, '    '.join(cells)))
PYEOF
