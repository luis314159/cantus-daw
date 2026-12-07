#!/usr/bin/env bash
# The groove library's validator (round 46, ADR 0178): every built-in groove file under
# crates/cantus-core/grooves/ parses, carries its CC0 line, has the set a song needs
# (intro, two verses, chorus, bridge, ending, fills of a beat, a half bar, a bar and two),
# complete metadata, fills that end on the bar, and four limbs can play every groove at the
# top of its tempo range. It runs the library's unit tests (cantus-core, `drumgroove`).
#
# Usage:
#   bash tools/grooves/check.sh            # from the repository's root
#
# A failure lists each problem as `<groove id>: <what>`; fix the file, run it again.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
slot=tools/build/slot.sh
if [ -f "$slot" ]; then
  exec bash "$slot" cargo test -p cantus-core --lib drumgroove -- --test-threads=4
else
  exec cargo test -p cantus-core --lib drumgroove -- --test-threads=4
fi
