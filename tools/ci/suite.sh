#!/usr/bin/env bash
# The whole workspace suite on a hosted runner whose disk cannot hold every test program at
# once (release.yml's and ci.yml's Linux, release.yml's Mac): every crate but cantus-ui in one
# run, then cantus-ui — its library, its 548 integration tests in batches, its doc tests — with
# each part's programs deleted before the next is built. Nothing is skipped and nothing stops
# at a failure (RELEASING L2): every part runs, and the script fails at the end if any did.
#
#   bash tools/ci/suite.sh [batch size, default 60]
#
# Paid for: round 51's first rehearsal (52668681014, 2026-12-29). `cargo test --workspace`
# filled Linux's disk while it was still building; the runner died with its own log unwritten.
# cantus-ui had 476 test programs when that last fitted and 548 now, about 100 MB each, and a
# plain `cargo test` links its examples as well (clippy --all-targets has compiled those).
#
# Bash 3.2 (the Mac's own) is enough. tools/test/ui-batches.sh is its cousin for a PC: it keeps
# only the failing lines, this one leaves cargo's whole output in the job's log.
set -u
size="${1:-60}"
target="${CARGO_TARGET_DIR:-target}"
tests=crates/cantus-ui/tests
failed=""

run() { # run <what it is> <command...>
  local what="$1"
  shift
  echo "== $what: $(date +%T), $(df -Pm . | awk 'NR==2 {print $4}') MB free"
  "$@" || failed="$failed
  $what"
}

# The programs a finished part leaves: files that run and are no library (the proc-macros'
# .so and .dylib stay, cargo would build their crates again).
sweep() {
  find "$target/debug/deps" "$target/debug/examples" -maxdepth 1 -type f -perm -u+x \
    ! -name '*.so' ! -name '*.dylib' -delete 2>/dev/null
}

run "every crate but cantus-ui" cargo test --workspace --no-fail-fast --exclude cantus-ui
sweep
run "cantus-ui's library and programs" cargo test -p cantus-ui --lib --bins --no-fail-fast
sweep

count=0
batch=0
args=()
flush() {
  [ "$count" -gt 0 ] || return 0
  batch=$((batch + 1))
  run "cantus-ui's tests, batch $batch ($count)" cargo test -p cantus-ui --no-fail-fast "${args[@]}"
  sweep
  count=0
  args=()
}
total=0
for f in "$tests"/*.rs; do
  name="${f##*/}"
  args+=(--test "${name%.rs}")
  count=$((count + 1))
  total=$((total + 1))
  [ "$count" -ge "$size" ] && flush
done
flush
run "cantus-ui's doc tests" cargo test -p cantus-ui --doc --no-fail-fast

echo "== the end: $(date +%T), $total test programs of cantus-ui in $batch batches"
if [ "$total" -eq 0 ]; then
  echo "no test found in $tests: run it from the repository's root"
  exit 1
fi
if [ -n "$failed" ]; then
  echo "FAILED:$failed"
  exit 1
fi
