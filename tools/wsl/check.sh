#!/bin/bash
# GitHub Actions' Linux checks (RUSTFLAGS=-D warnings), on this Windows machine through WSL
# Ubuntu 24.04, without sudo: the -dev packages the build scripts need come from
# ~/linux-deps/root (tools/wsl/fetch-deps.sh, once). The repository is cloned into
# ~/cantus-ci (a Linux file system, fast; CANTUS_CI_DIR for another) and the given ref
# checked out.
#
#   wsl -d Ubuntu-24.04 -- bash -lc 'bash /mnt/f/projects/cantus/tools/wsl/check.sh <ref> [clippy|test]'
#
# <ref> is a branch or commit of the main repository (/mnt/f/projects/cantus; a worktree's
# .git points at Windows paths, so clone from the main one).
set -o pipefail
ref="${1:-master}"
what="${2:-clippy}"
src="${CANTUS_SRC:-/mnt/f/projects/cantus}"
root="$HOME/linux-deps/root"
export PATH="$HOME/.cargo/bin:$root/usr/bin:$PATH"
export LD_LIBRARY_PATH="$root/usr/lib/x86_64-linux-gnu"
export PKG_CONFIG_PATH="$root/usr/lib/x86_64-linux-gnu/pkgconfig:$root/usr/share/pkgconfig"
export PKG_CONFIG_SYSROOT_DIR="$root"
export OPENSSL_DIR="$root/usr"
# bindgen (pipewire-sys, libspa-sys: the PipeWire host, ADR 0065) loads libclang from here.
export LIBCLANG_PATH="$root/usr/lib/llvm-18/lib"
# libclang loaded from outside /usr does not find its own headers (stdbool.h, stddef.h).
export BINDGEN_EXTRA_CLANG_ARGS="-I$root/usr/lib/llvm-18/lib/clang/18/include"
export OPENSSL_LIB_DIR="$root/usr/lib/x86_64-linux-gnu"
export OPENSSL_INCLUDE_DIR="$root/usr/include"
export RUSTFLAGS="-D warnings"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
# As ci.yml: no debug info, no incremental cache. With them the target folder reached
# 126 GB inside the WSL disk image, which lives on C: and filled it (2026-10-14).
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_INCREMENTAL=0
# CANTUS_CI_DIR: a clone of one's own (several builders at once must not share one: a
# checkout under another's build mixes branches, and their test plug-ins share names).
ci="${CANTUS_CI_DIR:-$HOME/cantus-ci}"
if [ ! -d "$ci/.git" ]; then
  git clone -q "$src" "$ci" || exit 1
fi
cd "$ci" || exit 1
# The ref keeps what was fetched: a detached HEAD alone is not offered to the next fetch as
# something the clone has, so each one brought the whole history again (47 packs, 34 GB, r51).
git fetch -q "$src" "+$ref:refs/ci/last" && git checkout -q --force refs/ci/last || exit 1
git log --oneline -1
if [ "$what" = "test" ] && [ "${CANTUS_PER_PACKAGE:-0}" = 1 ]; then
  # Package by package, each package's test programs deleted after it (round 47: the whole
  # workspace's 572 test programs, 39.5 GB, grew the WSL disk image on F: until F: was full
  # and WSL could not start). Run it under tools/wsl/guarded.sh all the same.
  # CANTUS_FROM=<package> resumes a stopped run at that package, keeping the earlier results.
  package_tests() {
    cargo metadata --no-deps --format-version 1 | python3 -c "
import json, sys
for p in json.load(sys.stdin)['packages']:
    if p['name'] == sys.argv[1]:
        print(*sorted(t['name'] for t in p['targets'] if t['kind'] == ['test'] and t['test']))" "$1"
  }
  run_tests() { # <package> [cargo test's target flags]
    cargo test -p "$1" --no-fail-fast "${@:2}" 2>&1 |
      grep -E "^test result|panicked|^error|FAILED" >> "$ci/test-results.txt"
    [ "${PIPESTATUS[0]}" = 0 ] || code=1
    # The test programs go; the .so files stay (the procedural macros: without them the
    # next cargo run builds everything that uses one again).
    find target/debug/deps -maxdepth 1 -type f -executable ! -name '*.so' -delete
    rm -rf target/debug/examples
  }
  from=${CANTUS_FROM:-}
  [ -n "$from" ] || : > "$ci/test-results.txt"
  code=0
  for p in $(cargo metadata --no-deps --format-version 1 |
    python3 -c "import json,sys; [print(p['name']) for p in json.load(sys.stdin)['packages']]"); do
    if [ -n "$from" ]; then
      [ "$p" = "$from" ] || { echo "-- $p skipped (CANTUS_FROM=$from)"; continue; }
      from=
    fi
    echo "-- $p $(date +%T)"
    tests=($(package_tests "$p"))
    if [ "${#tests[@]}" -le 30 ]; then
      run_tests "$p"
    else
      # A big package (cantus-ui: 455 test programs) in batches of 15, so the disk image
      # holds one batch at a time. Naming the tests also leaves its 168 examples unbuilt
      # (49 GB); clippy's --all-targets is what checks those.
      run_tests "$p" --lib --bins
      for ((i = 0; i < ${#tests[@]}; i += 15)); do
        echo "   tests $((i + 1)) to $((i + 15)) of ${#tests[@]} $(date +%T)"
        names=()
        for t in "${tests[@]:i:15}"; do names+=(--test "$t"); done
        run_tests "$p" "${names[@]}"
      done
      run_tests "$p" --doc
    fi
  done
  tail -60 "$ci/test-results.txt"
  awk '/^test result/ { p += $4; f += $6; i += $8 } END { print "TOTAL passed", p, "failed", f, "ignored", i }' "$ci/test-results.txt"
  echo "TEST EXIT $code"
elif [ "$what" = "test" ]; then
  cargo test --workspace --no-fail-fast 2>&1 | grep -E "^test result|panicked|^error|FAILED" > "$ci/test-results.txt"
  code=${PIPESTATUS[0]}
  tail -60 "$ci/test-results.txt"
  # The totals STATUS records, summed over every test binary.
  awk '/^test result/ { p += $4; f += $6; i += $8 } END { print "TOTAL passed", p, "failed", f, "ignored", i }' "$ci/test-results.txt"
  echo "TEST EXIT $code"
else
  # The format check CI runs first (release.yml's `fmt`): beta.20's first rehearsal failed
  # on it after a green clippy here, and on Windows `cargo fmt --all` cannot run (os error 206).
  cargo fmt --all -- --check 2>&1 | grep -E "^Diff in" | head -40
  fmt=${PIPESTATUS[0]}
  echo "FMT EXIT $fmt"
  cargo clippy --workspace --all-targets --keep-going 2>&1 | grep -E "^(error|warning)|-->" | head -120
  clippy=${PIPESTATUS[0]}
  echo "CLIPPY EXIT $clippy"
  # xtask (perf, null hashes, packaging) builds the plug-ins without their editor.
  cargo clippy -p cantus-plugins --no-default-features --all-targets 2>&1 | grep -E "^(error|warning)|-->" | head -40
  plugins=${PIPESTATUS[0]}
  echo "PLUGINS WITHOUT EDITOR EXIT $plugins"
  [ "$fmt" = 0 ] && [ "$clippy" = 0 ] && [ "$plugins" = 0 ]
fi
