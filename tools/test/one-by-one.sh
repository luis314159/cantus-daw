#!/usr/bin/env bash
# cantus-ui test binaries one at a time, each built, run and then deleted — the executable
# and its .pdb together. On Windows every test executable leaves a ~32 MB .pdb beside it
# even with debug info off; deleting only the .exe left 739 of them (12 GB) in one
# integrator's target in round 51. Run from the repository's root, inside a build slot:
#
#   bash tools/build/slot.sh bash tools/test/one-by-one.sh <test-name|lib>...
#
# JOBS (default 2) is cargo's -j; CARGO_TARGET_DIR is honoured. Prints each binary's result
# lines, its failures and the target drive's free space after it.
set -u
target="${CARGO_TARGET_DIR:-target}"
jobs="${JOBS:-2}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
keep='^test .*FAILED|^test result|panicked|^error(\[|:)|left:|right:'
gone() {
  rm -f "$target"/debug/deps/"$1"-????????????????{,.exe,.pdb}
}
for t in "$@"; do
  echo "=== $t"
  if [ "$t" = lib ]; then
    cargo test -j "$jobs" -p cantus-ui --lib 2>&1 | grep -E "$keep" | head -40
    gone cantus_ui
  else
    cargo test -j "$jobs" -p cantus-ui --test "$t" 2>&1 | grep -E "$keep" | head -40
    gone "$t"
  fi
  echo "$(df -h "$target" | tail -1 | awk '{print $4}') free"
done
