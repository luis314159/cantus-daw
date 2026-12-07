#!/usr/bin/env bash
# Round 46, `input-well` (ADR 0176): the strip input on the real interface, for the driver
# checks (docs/beta-checklist.md, "Ronda 46 — input-well").
#
#   bash tools/input-well/check.sh list
#   bash tools/input-well/check.sh record 1,2,3-4 [--seconds=4] [--out=<dir>]
#       [--driver=ASIO|WASAPI] [--device=<output>] [--input-device=<input>]
#
# `list` prints the open device's inputs as the input menu groups them; `record` puts each
# input given on a strip of its own (one armed audio track each, as *Add inputs…* does),
# records through the app's record button and prints each take's level and file. It opens
# the device Cantus's settings name (or the one given) and never writes the user's files.
# Run it with the interface that is plugged in; never name an ASIO driver whose interface
# is unplugged (CLAUDE.md).
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
cd "$here"
export PATH="$HOME/.cargo/bin:$PATH"
# ASIO is a feature (as the app's `cantus-app` turns it on by default): without it the engine
# offers WASAPI only and an asked ASIO driver quietly opens WASAPI's default (r46 integration).
features=()
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) features=(--features asio) ;; esac
exec bash tools/build/slot.sh cargo run -q -p cantus-ui "${features[@]}" --example input_well_check -- "$@"
