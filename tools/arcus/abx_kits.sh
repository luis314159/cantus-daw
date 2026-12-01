#!/usr/bin/env bash
# Arcus's blind kits (round 43, abx-arcus): one offline kit per instrument — violin, viola,
# cello, double bass — from this build, by the sound lab (`tools/soundlab/lab.py kit`, ADR 0160)
# on the subjects' `listening` sections (`tools/arcus/abx_subjects.py` writes them), then each
# kit's page in real browsers and one zip for the listener with a Spanish LEEME.md on top.
#
#   bash tools/arcus/abx_kits.sh <out dir> [<zip>]
#
# <out dir>/<instrument>/ is what a listener receives, <out dir>/<instrument>-key/ the key
# (never sent). The renders go to $SOUNDLAB_LISTEN/arcus-abx/ (default $CANTUS_WORK/listen):
#   upper/   arcus_upper_listen's notes and pairs (TinySOL, VSCO 2 CE, Iowa MIS references)
#   lower/   arcus_upper_listen's cello and bass pairs (Karoryfer, Smolken, TinySOL)
#   strings/ strings_listen: tools/arcus/abx_phrase.mid by the CC0 sample libraries through
#            Cantus's sampler and by Arcus through the engine
# PW_DIR=<folder with node_modules/playwright-core> runs the browser check on every kit (its log
# in the key folder; playwright-core 1.49 matches the installed Firefox 1466);
# SKIP_RENDER=1 reuses the renders; SKIP_KITS=1 the kits too (only the checks and the zip).
set -euo pipefail
here=$(cd "$(dirname "$0")/../.." && pwd)
. "$here/tools/sound-refs/cantus_paths.sh"  # CANTUS_REFS, CANTUS_WORK, CANTUS_PY
out=${1:?usage: abx_kits.sh <out dir> [<zip>]}
zip=${2:-}
slot=${SLOT:-$here/tools/build/slot.sh}
export SOUNDLAB_LISTEN=${SOUNDLAB_LISTEN:-$CANTUS_WORK/listen}
export SOUNDLAB_REFS=${SOUNDLAB_REFS:-$CANTUS_REFS}
r=$SOUNDLAB_LISTEN/arcus-abx
cd "$here"
if [ "${SKIP_RENDER:-0}" != "1" ]; then
  bash "$slot" cargo build -j 2 --release -p cantus-dsp --example arcus_upper_listen
  bash "$slot" cargo build -j 2 --release -p cantus-ui --example strings_listen
  bin=${CARGO_TARGET_DIR:-$here/target}/release/examples
  mkdir -p "$r"
  "$bin/arcus_upper_listen" "$r/upper" "$CANTUS_REFS/arcus-upper/refs"
  "$bin/arcus_upper_listen" "$r/lower" lower "$CANTUS_REFS/arcus"
  "$bin/strings_listen" "$CANTUS_REFS/strings-rec" "$r/strings" tools/arcus/abx_phrase.mid
fi
mkdir -p "$out"
if [ "${SKIP_KITS:-0}" != "1" ]; then
  for i in violin viola cello bass; do
    "$CANTUS_PY" -I tools/soundlab/lab.py kit "tools/soundlab/subjects/arcus-$i/subject.json" "$out/$i"
  done
fi
if [ -n "${PW_DIR:-}" ]; then
  for i in violin viola cello bass; do
    echo "== browser check: $i"
    node crates/cantus-ui/examples/abx_kit/abx_browser_check.mjs "$out/$i" > "$out/$i-key/browser-check.log" 2>&1 \
      || echo "FAILED: $out/$i-key/browser-check.log"
    tail -1 "$out/$i-key/browser-check.log"
  done
fi
[ -n "$zip" ] || exit 0
"$CANTUS_PY" -I - "$out" "$zip" <<'PYX'
import sys, zipfile
from pathlib import Path
out, zp = Path(sys.argv[1]), Path(sys.argv[2])
order = [("violin", "1-violin"), ("viola", "2-viola"), ("cello", "3-chelo"), ("bass", "4-contrabajo")]
def mins(d):
    import re
    t = (d / "LEEME.md").read_text(encoding="utf-8")
    m = re.search(r"Unos (\d+) minutos", t)
    return m.group(1) if m else "20"
m = {k: mins(out / k) for k, _ in order}
leeme = f"""# Pruebas de escucha a ciegas: cuerda frotada

Cuatro pruebas, una por instrumento. Hazlas en este orden (puedes hacer una hoy y otra mañana):

1. `1-violin` — violín, unos {m['violin']} minutos
2. `2-viola` — viola, unos {m['viola']} minutos
3. `3-chelo` — violonchelo, unos {m['cello']} minutos
4. `4-contrabajo` — contrabajo, unos {m['bass']} minutos

En cada carpeta, abre `index.html` con el navegador (doble clic; funciona sin internet) y sigue
las instrucciones de la página. Usa auriculares o buenos altavoces en un lugar silencioso.
Cada prueba tiene tres partes: distinguir dos sonidos (A, B y X), puntuar de 0 a 100 cuánto se
parecen a una referencia y elegir el que prefieres.

Al terminar cada una, pulsa «Descargar resultados (JSON)» y envía **cada uno de los cuatro
archivos de resultados** a quien te pasó la prueba.
"""
zp.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(zp, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("LEEME.md", leeme)
    for k, name in order:
        for f in sorted((out / k).rglob("*")):
            if f.is_file():
                z.write(f, f"{name}/{f.relative_to(out / k).as_posix()}")
print(zp, f"{zp.stat().st_size / 1e6:.1f} MB")
PYX
