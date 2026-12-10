#!/usr/bin/env bash
# Run tools/wsl/check.sh <ref> <mode> in WSL while the drives it grows on stay above a floor;
# under it, WSL is shut down and the run reported as stopped.
#   bash tools/wsl/guarded.sh <ref> clippy|test [floor-GB, default 4]
# Why: Windows' paging file lives on C:, and a WSL build's memory can push it until C: is
# full (2026-11-21). The WSL disk (ext4.vhdx) grows 30-40 GB during a full test build and
# never shrinks; on the owner's PC it moved from C: to F:\wsl\Ubuntu-24.04 (2026-11-26), so
# both drives are watched (CANTUS_WSL_DRIVES, default "c f"). The log goes to
# $CANTUS_LOG_DIR (default /tmp).
ref=$1; mode=$2; floor=${3:-4}
drives=${CANTUS_WSL_DRIVES:-c f}
# Round 47: the check script of one's own worktree (CANTUS_CHECK, a /mnt path; default the
# main tree's), and the test mode package by package (CANTUS_PER_PACKAGE=1, check.sh) with
# CARGO_BUILD_JOBS passed into WSL.
check=${CANTUS_CHECK:-/mnt/f/projects/cantus/tools/wsl/check.sh}
env="CANTUS_PER_PACKAGE=${CANTUS_PER_PACKAGE:-0} CANTUS_FROM=${CANTUS_FROM:-} CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}"
free_gb() { df -BG "/$1" | tail -1 | awk '{gsub("G","",$4); print $4}'; }
report() { for d in $drives; do printf '%s: %s GB free  ' "${d^^}" "$(free_gb "$d")"; done; echo; }
echo "at start: $(report)"
wsl -d Ubuntu-24.04 -- bash -lc "$env bash $check $ref $mode" > "${CANTUS_LOG_DIR:-/tmp}/wsl-$mode.log" 2>&1 &
pid=$!
while kill -0 $pid 2>/dev/null; do
  for d in $drives; do
    if [ "$(free_gb "$d")" -lt "$floor" ]; then
      echo "STOPPED: ${d^^}: under $floor GB"
      # Round 47: stop the build, not WSL — Docker in it (Penpot) keeps running.
      # check.sh goes with it (it would start the next package or batch, unguarded); --exec,
      # because `wsl --` hands the line to a shell, which would read the | as a pipe.
      wsl -d Ubuntu-24.04 --exec pkill -f 'wsl/check.sh|cargo|rustc'
      exit 2
    fi
  done
  sleep 20
done
wait $pid; rc=$?
echo "at end: $(report)check exit $rc"
tail -25 "${CANTUS_LOG_DIR:-/tmp}/wsl-$mode.log"
