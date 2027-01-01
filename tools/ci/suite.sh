#!/usr/bin/env bash
# The whole workspace suite on a hosted runner whose disk cannot hold every test program at
# once (release.yml's three systems, ci.yml's Linux): every crate but cantus-ui in one run,
# then cantus-ui — its library, its 550 integration tests in batches, its doc tests — with
# each part's programs deleted before the next is built. Nothing is skipped and nothing stops
# at a failure (RELEASING L2): every part runs, and the script fails at the end if any did.
#
#   bash tools/ci/suite.sh                 everything, one part after another
#   bash tools/ci/suite.sh crates          every crate but cantus-ui
#   bash tools/ci/suite.sh "ui 1/2"        the first of cantus-ui's two shares
#   bash tools/ci/suite.sh "ui 2/2"        the second
#
# CANTUS_SUITE_BATCH sets the batch (60); CANTUS_SUITE_DRY=1 prints each command and runs none.
#
# The release runs `crates` and the shares as jobs of their own, at once: one after another
# they took 235 of GitHub's 360 minutes on Linux in round 51 (the crates 84, cantus-ui 151).
# A share takes every Nth test by name, so neighbours that are slow for the same reason
# (one batch took 36 minutes, another 4) fall on different runners. The last share also has
# the library and the doc tests. xtask's `package_ci_tests` holds the jobs to the whole.
#
# Paid for: round 51's first rehearsal (52668681014, 2026-12-29). `cargo test --workspace`
# filled Linux's disk while it was still building; the runner died with its own log unwritten.
# cantus-ui had 476 test programs when that last fitted and 548 now, about 100 MB each, and a
# plain `cargo test` links its examples as well (clippy --all-targets has compiled those).
#
# Bash 3.2 (the Mac's own) is enough, and Git's on Windows. tools/test/ui-batches.sh is its cousin for a PC: it keeps
# only the failing lines, this one leaves cargo's whole output in the job's log.
set -u
what="${1:-all}"
size="${CANTUS_SUITE_BATCH:-60}"
share=1
shares=1
case "$what" in
  all | crates) ;;
  "ui "[1-9]/[1-9])
    share="${what#ui }"
    shares="${share#*/}"
    share="${share%/*}"
    if [ "$share" -gt "$shares" ]; then
      echo "there is no share $share of $shares"
      exit 2
    fi
    ;;
  *)
    echo "suite.sh knows: all, crates, \"ui K/N\" (not \"$what\")"
    exit 2
    ;;
esac
target="${CARGO_TARGET_DIR:-target}"
tests=crates/cantus-ui/tests
failed=""

run() { # run <what it is> <command...>
  local part="$1"
  shift
  echo "== $part: $(date +%T), $(df -Pm . | awk 'NR==2 {print $4}') MB free"
  if [ "${CANTUS_SUITE_DRY:-}" = 1 ]; then
    echo "$*"
    return 0
  fi
  "$@" || failed="$failed
  $part"
}

# The programs a finished part leaves: files that run and are no library (the proc-macros'
# .so, .dylib and .dll stay, cargo would build their crates again).
sweep() {
  [ "${CANTUS_SUITE_DRY:-}" = 1 ] && return 0
  find "$target/debug/deps" "$target/debug/examples" -maxdepth 1 -type f -perm -u+x \
    ! -name '*.so' ! -name '*.dylib' ! -name '*.dll' -delete 2>/dev/null
}

finish() {
  if [ -n "$failed" ]; then
    echo "FAILED:$failed"
    exit 1
  fi
  exit 0
}

if [ "$what" = all ] || [ "$what" = crates ]; then
  run "every crate but cantus-ui" cargo test --workspace --no-fail-fast --exclude cantus-ui
  sweep
fi
if [ "$what" = crates ]; then
  echo "== the end: $(date +%T)"
  finish
fi
if [ "$share" -eq "$shares" ]; then
  run "cantus-ui's library and programs" cargo test -p cantus-ui --lib --bins --no-fail-fast
  sweep
fi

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
seen=0
total=0
for f in "$tests"/*.rs; do
  [ -e "$f" ] || continue
  seen=$((seen + 1))
  [ $(((seen - 1) % shares)) -eq $((share - 1)) ] || continue
  name="${f##*/}"
  args+=(--test "${name%.rs}")
  count=$((count + 1))
  total=$((total + 1))
  [ "$count" -ge "$size" ] && flush
done
flush
if [ "$share" -eq "$shares" ]; then
  run "cantus-ui's doc tests" cargo test -p cantus-ui --doc --no-fail-fast
fi

echo "== the end: $(date +%T), $total of cantus-ui's $seen test programs in $batch batches"
if [ "$total" -eq 0 ]; then
  echo "no test found in $tests: run it from the repository's root"
  exit 1
fi
finish
