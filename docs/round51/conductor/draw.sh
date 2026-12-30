#!/usr/bin/env bash
# Draws the conductor's score pictures: the engravings with the crate's own example, then the chrome.
#   draw.sh <work folder> <conductor_png.exe> <python with Pillow and numpy> [picture…]
S=$1; E=$2; PY=$3; shift 3
for t in "night e4e9f4 8fb4ff 93a0c4" "paper 161d2b 1f49d6 5a6788"; do
  read -r n ink sel dim <<< "$t"
  "$E" "$S/$n-all.png" 189 14 $ink $sel
  "$E" "$S/$n-sel.png" 189 14 $ink $sel 1006-1010 2004-2007 3016-3031
  "$E" "$S/$n-moved.png" 189 14 $ink $sel --moved=4 1006-1007 2004-2005 3016-3019
  "$E" "$S/$n-was.png" 189 14 ${ink}00 ${dim}a0 1006-1007 2004-2005 3016-3019
  "$E" "$S/$n-narrow.png" 85.5 14 $ink $sel
  "$E" "$S/$n-long.png" 189 14 $ink $sel --long
  "$E" "$S/$n-orq.png" 189 14 $ink $sel --orchestra
  "$E" "$S/$n-orq50.png" 378 7 $ink $sel --orchestra
done
"$PY" -I -X utf8 "$(dirname "$0")/compose2.py" "$S" "$@"
