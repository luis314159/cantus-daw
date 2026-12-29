#!/bin/bash
# Whether Cantus's main window can be larger than the 520 x 320 splash it starts as, on a real
# X11 server (public discussion #7, "Make the window resizable"; mended in da54c4aa3,
# crates/cantus-ui/src/boot.rs). A unit test holds the commands sent; only an X server shows the
# limits winit really wrote, in WM_NORMAL_HINTS.
#
#   wsl -d Ubuntu-24.04 -- bash /mnt/f/projects/cantus/tools/wsl/check-window.sh <cantus>
#   ... check-window.sh --before <cantus>   # a version before the fix: OK when the fault shows
#   ... check-window.sh --self-test         # no Cantus: two pretend windows, never shown
#
# <cantus> is a built program or an AppImage, for example, after `check.sh <ref> clippy` has the
# ref checked out in ~/cantus-ci:
#   the fix:     cargo build -p cantus                   -> target/debug/cantus
#   before it:   the same at da54c4aa3^, or beta.24's AppImage from the public release, as it is
#
# It needs python3 and libX11 (both come with Ubuntu; xprop and xdotool are not used) and an X
# server: Xvfb if it is installed, else the one named by DISPLAY. Under WSL that is WSLg's, so
# Cantus shows on the Windows desktop for some seconds: not while a suite runs (cantus-host's
# clap_window asks which window is on top) nor under the user's hands.
#
# The program runs on a data folder of its own, removed at the end, in a session of its own;
# only that session's processes are ended, and only the Xvfb started here.
#
# CANTUS_CHECK_SIZE="1440 900": the size asked for. CANTUS_CHECK_SECONDS=90: how long to wait
# for the main window. Exit: 0 as expected, 1 not, 2 it could not be checked.
set -u
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
x11="$here/x11_window.py"
size="${CANTUS_CHECK_SIZE:-1440 900}"
seconds="${CANTUS_CHECK_SECONDS:-90}"
mode=fixed
program=
self=
for a in "$@"; do
  case "$a" in
    --before) mode=before ;;
    --self-test) self=1 ;;
    -h | --help) sed -n '2,/^set -u/p' "$0" | sed '$d; s/^# \{0,1\}//'; exit 0 ;;
    -*) echo "unknown option $a (see --help)" >&2; exit 2 ;;
    *) program="$a" ;;
  esac
done
cannot() { echo "check-window: $*" >&2; exit 2; }

command -v python3 > /dev/null || cannot "python3 is needed (Ubuntu's package python3)"
python3 -c 'import ctypes; ctypes.CDLL("libX11.so.6")' 2> /dev/null ||
  cannot "libX11.so.6 is needed (Ubuntu's package libx11-6)"

scratch="$(mktemp -d "${TMPDIR:-/tmp}/cantus-window.XXXXXX")" || cannot "no scratch folder"
sid=
xvfb=
in_session() { ps -o pid= -s "$1" 2> /dev/null; }
end_session() { # the program's session, politely and then not
  [ -n "$sid" ] || return 0
  local pids
  pids="$(in_session "$sid")"
  [ -z "$pids" ] || kill -TERM $pids 2> /dev/null
  for _ in $(seq 30); do
    [ -n "$(in_session "$sid")" ] || break
    sleep 0.1
  done
  pids="$(in_session "$sid")"
  [ -z "$pids" ] || kill -KILL $pids 2> /dev/null
  wait "$sid" 2> /dev/null
  sid=
}
finish() {
  end_session
  [ -z "$xvfb" ] || { kill "$xvfb" 2> /dev/null; wait "$xvfb" 2> /dev/null; }
  rm -rf "$scratch"
}
trap finish EXIT
trap 'exit 2' INT TERM

if command -v Xvfb > /dev/null; then
  # -displayfd: the first free number, written once it answers. No window manager in it.
  Xvfb -displayfd 3 -screen 0 1920x1200x24 -nolisten tcp 3> "$scratch/display" 2> "$scratch/xvfb.log" &
  xvfb=$!
  for _ in $(seq 100); do
    [ ! -s "$scratch/display" ] || break
    sleep 0.1
  done
  [ -s "$scratch/display" ] || { cat "$scratch/xvfb.log" >&2; cannot "Xvfb did not start"; }
  export DISPLAY=":$(cat "$scratch/display")"
  unset XAUTHORITY
  server="Xvfb on $DISPLAY"
elif [ -n "${DISPLAY:-}" ]; then
  server="the X server on $DISPLAY"
else
  cannot "no X server: start WSL with WSLg, or install Ubuntu's package xvfb"
fi

# What the program needs from the real home, before it gets one of its own: the libraries
# check.sh's builds link against, and the X server's key.
root="$HOME/linux-deps/root/usr/lib/x86_64-linux-gnu"
[ ! -d "$root" ] || export LD_LIBRARY_PATH="$root${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
[ -n "${XAUTHORITY:-}" ] || [ ! -f "$HOME/.Xauthority" ] || export XAUTHORITY="$HOME/.Xauthority"

# The program's own folders, new, and its environment: nothing of the user's is read or written.
fresh_home() {
  local home="$scratch/home"
  rm -rf "$home"
  mkdir -p "$home/data" "$home/config" "$home/share" "$home/cache"
  mkdir -m 700 "$home/run"
  # Past the first run's questions, so the window is the plain main one.
  echo '{"audio_setup":{"setup_done":true},"start_page_at_start":false}' > "$home/data/settings.json"
  # Not Wayland: the fault is winit's on X11. Mesa's software driver: the same on every machine.
  # An AppImage without FUSE unpacks itself (into the scratch folder: TMPDIR).
  apart=(-u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u CANTUS_WAYLAND -u CANTUS_GRAPHICS
    HOME="$home" CANTUS_DATA_DIR="$home/data" XDG_CONFIG_HOME="$home/config"
    XDG_DATA_HOME="$home/share" XDG_CACHE_HOME="$home/cache" XDG_RUNTIME_DIR="$home/run"
    TMPDIR="$home/cache" LIBGL_ALWAYS_SOFTWARE=1 APPIMAGE_EXTRACT_AND_RUN=1)
}

run_one() { # <expected: fixed|before> [checker's flags] -- <program> [arguments]
  local want="$1" flags=() rc
  shift
  while [ "$1" != -- ]; do flags+=("$1"); shift; done
  shift
  fresh_home
  setsid env "${apart[@]}" "$@" > "$scratch/program.log" 2>&1 < /dev/null &
  sid=$!
  python3 "$x11" check --session "$sid" --size $size --timeout "$seconds" "${flags[@]}" \
    > "$scratch/check.log" 2>&1
  rc=$?
  [ "$rc" != 2 ] || { echo "-- the program's log:"; tail -25 "$scratch/program.log"; }
  cat "$scratch/check.log"
  end_session
  case "$want:$rc" in
    fixed:0) echo "PASS: the main window can be made larger"; return 0 ;;
    before:1) echo "PASS: the check sees the fault in the version before the fix"; return 0 ;;
    fixed:1) echo "FAIL: the main window cannot be made larger"; return 1 ;;
    before:0) echo "FAIL: this version was to show the fault, and does not"; return 1 ;;
    *) echo "NOT CHECKED"; return 2 ;;
  esac
}

echo "check-window: $server"
if [ -n "$self" ]; then
  seconds=20
  worst=0
  for kind in fixed before; do
    echo "== a pretend window, as $kind"
    run_one "$kind" --unmapped -- python3 "$x11" pretend --as "$kind"
    rc=$?
    [ "$rc" -le "$worst" ] || worst=$rc
  done
  exit "$worst"
fi
[ -n "$program" ] || cannot "which program? (see --help)"
[ -x "$program" ] || cannot "$program is not there, or cannot be run"
program="$(realpath "$program")"
fresh_home # `--version` opens its log first
echo "check-window: $(env "${apart[@]}" "$program" --version 2> /dev/null < /dev/null | tail -1) ($program)"
run_one "$mode" -- "$program" --window 1280 800
