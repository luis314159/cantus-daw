#!/bin/bash
# pv.sh <module> <code> <looks...>: render a board offline with headless Edge -> out/<code>-<look>.png
cd "$(dirname "$0")"
EDGE="/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
PY=F:/projects/cantus-refs/venv/Scripts/python.exe
m=$1; c=$2; shift 2
for l in "$@"; do
  r=$($PY preview.py $m $c $l) || exit 1
  f=$(echo $r | cut -d' ' -f1); W=$(echo $r | cut -d' ' -f2); H=$(echo $r | cut -d' ' -f3)
  w=$(cygpath -w "$f")
  "$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=$W,$H --force-device-scale-factor=${SCALE:-1} --screenshot="$(cygpath -w $PWD/out/$c-$l.png)" "file:///${w//\\//}" 2>/dev/null
  echo out/$c-$l.png
done
