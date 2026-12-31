#!/usr/bin/env bash
# The timing tests of the core, the engine and the model helper looped, the way docs/RELEASING.md L12 asks for a
# test that fails only sometimes: each one alone, then its whole binary, then its whole binary
# with --test-threads=1, N times each, and a count of the passes and failures.
#
#   bash tools/test/loop-timing.sh [N, default 30] [name-part]...
#
# It builds nothing: it runs the test executables already in the target folder, the newest of
# each name, and prints their dates — build them first, or the count is about older code:
#
#   cargo test --no-run -p cantus-core --test tempo_keep_groups
#   cargo test --no-run -p cantus-engine --lib --test inst_chorda --test inst_stream_review \
#     --test inst_stream_review2
#   cargo test --no-run -p cantus-ml --test transcribe_helper
#
# With name-parts only the tests whose binary or name holds one of them run. MODES chooses the
# ways ("alone whole serial" by default; the engine's lib binary is long as a whole).
# CARGO_TARGET_DIR is honoured (one per worktree: DEVELOPING §4); OUT is where each failing
# run's output is kept (default <target>/loop-timing). Exits 1 when a run failed or an
# executable was missing. In Git Bash and in WSL alike.
set -u
root="$(cd "$(dirname "$0")/../.." && pwd)"
n=30
if [[ "${1:-}" =~ ^[0-9]+$ ]]; then
  n="$1"
  shift
fi
target="${CARGO_TARGET_DIR:-$root/target}"
case "$target" in
  /* | [A-Za-z]:*) ;;
  *) target="$root/$target" ;;
esac
deps="$target/debug/deps"
modes="${MODES:-alone whole serial}"
out="${OUT:-$target/loop-timing}"
mkdir -p "$out" || exit 1
out="$(cd "$out" && pwd)"
# crate, binary, test
tests=(
  "cantus-core tempo_keep_groups a_drag_over_two_thousand_windows_keeps_to_its_budget"
  "cantus-core tempo_keep_groups laying_a_large_selection_keeps_to_its_budget"
  "cantus-engine cantus_engine transport::sync::tests::the_filter_costs_little_per_block"
  "cantus-engine inst_chorda a_dragged_tuning_designs_only_where_it_settles"
  "cantus-engine inst_chorda a_unit_never_waits_for_its_keyboard"
  "cantus-engine inst_stream_review a_late_start_is_kept_ready_and_plays_in_real_time"
  "cantus-engine inst_stream_review a_late_start_two_or_three_octaves_up_is_kept_ready_at_its_level"
  "cantus-engine inst_stream_review2 start_edits_never_make_a_playing_voice_late"
  "cantus-engine inst_stream_review2 fast_fresh_notes_stream_in_real_time_as_in_memory"
  "cantus-engine inst_stream_review2 a_voices_wake_brings_the_reader"
  "cantus-engine inst_stream_review2 a_start_drag_never_blocks_the_compile"
  "cantus-engine inst_stream_review2 a_snapshot_waits_beside_for_its_starts"
  "cantus-engine inst_stream_review2 a_start_drag_never_holds_back_the_rest_of_the_project"
  "cantus-ml transcribe_helper a_long_drum_take_keeps_the_helper_alive"
)

# The newest executable of a test binary (cargo adds 16 hex digits to its name).
newest() {
  local f best=""
  for f in "$deps/$1"-????????????????.exe "$deps/$1"-????????????????; do
    [ -f "$f" ] && [ -x "$f" ] || continue
    if [ -z "$best" ] || [ "$f" -nt "$best" ]; then
      best="$f"
    fi
  done
  echo "$best"
}

failed=0
# One way of running one executable, N times: label, crate folder, executable, arguments.
# With `one` set, a run that ran no test (a renamed one) counts as a failure too.
loop() {
  local label="$1" dir="$2" exe="$3"
  shift 3
  local pass=0 fail=0 i log
  log="$out/$(echo "$label" | tr -c 'A-Za-z0-9_\n' '-')"
  rm -f "$log"-*.txt
  for ((i = 1; i <= n; i++)); do
    if (cd "$dir" && CARGO_MANIFEST_DIR="$dir" "$exe" "$@") > "$log.txt" 2>&1 &&
      { [ -z "${one:-}" ] || grep -q '^test result: ok\. 1 passed' "$log.txt"; }; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      mv "$log.txt" "$log-$i.txt"
    fi
  done
  rm -f "$log.txt"
  printf '%4d passed %4d failed  %s\n' "$pass" "$fail" "$label"
  if [ "$fail" -gt 0 ]; then
    failed=1
    grep -h '^test .*FAILED' "$log"-*.txt | sort | uniq -c
    echo "     output: $log-*.txt"
  fi
}

seen=" "
for entry in "${tests[@]}"; do
  read -r crate bin test <<< "$entry"
  if [ "$#" -gt 0 ]; then
    chosen=0
    for part in "$@"; do
      [[ "$bin $test" == *"$part"* ]] && chosen=1
    done
    [ "$chosen" = 1 ] || continue
  fi
  exe="$(newest "$bin")"
  if [ -z "$exe" ]; then
    echo "no executable of $bin in $deps: build it first"
    failed=1
    continue
  fi
  dir="$root/crates/$crate"
  first=1
  [[ "$seen" == *" $bin "* ]] && first=0
  seen="$seen$bin "
  [ "$first" = 1 ] && echo "== $(basename "$exe"), built $(date -r "$exe" '+%F %T')"
  for mode in $modes; do
    case "$mode" in
      alone) one=1 loop "$test, alone" "$dir" "$exe" --exact "$test" ;;
      # A binary's two whole ways once, whichever of its tests are looped.
      whole) [ "$first" = 1 ] && one="" loop "$bin, whole" "$dir" "$exe" ;;
      serial) [ "$first" = 1 ] && one="" loop "$bin, one thread" "$dir" "$exe" --test-threads=1 ;;
      *) echo "unknown mode $mode" && exit 1 ;;
    esac
  done
done
exit "$failed"
