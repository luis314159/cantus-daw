#!/usr/bin/env bash
# The version, from the workspace's to the one given, in every place a release changes it by hand
# (docs/RELEASING.md, step 1). Edits files and nothing else: no build, no commit, no tag.
#
#   bash tools/release/bump-version.sh 0.1.0-beta.26 --dry-run    # each file and line, nothing written
#   bash tools/release/bump-version.sh 0.1.0-beta.26
#
# What it changes, as every bump since beta.18 did (878b31318 is beta.25's):
#   Cargo.toml                            [workspace.package] version
#   Cargo.lock                            the workspace's own packages (no `source` line)
#   crates/cantus-host/src/clap/host.rs   the doc comment that quotes it
# The rest reads Cargo.toml: the app, the installers, the plug-ins, the site (web/build.rs).
# It then names what a bump needs besides, and any other line that still says the old version.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
new="${1:?usage: bump-version.sh <version> [--dry-run]}"
dry="${2:-}"
[ -z "$dry" ] || [ "$dry" = --dry-run ] || { echo "unknown option $dry" >&2; exit 2; }
[[ "$new" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-z]+\.[0-9]+)?$ ]] || { echo "not a version: $new (without the v)" >&2; exit 2; }

old="$(tr -d '\r' < Cargo.toml | sed -nE '/^\[workspace\.package\]/,/^version/s/^version = "([^"]+)".*/\1/p')"
# One that runs: on Windows `python3` may be the Store's stand-in, which only prints an advert.
python=
for p in python3 python; do
  if "$p" -c '' > /dev/null 2>&1; then python="$p"; break; fi
done
[ -n "$python" ] || { echo "python is needed" >&2; exit 2; }
# Bytes, not text: a checkout with core.autocrlf keeps its line ends.
"$python" -I - "$new" "$dry" <<'PY'
import re
import sys

new, dry = sys.argv[1].encode(), sys.argv[2] == "--dry-run"
files = {p: open(p, "rb").read() for p in
         ("Cargo.toml", "Cargo.lock", "crates/cantus-host/src/clap/host.rs")}
at = re.search(rb'^\[workspace\.package\]\r?\nversion = "([^"]+)"', files["Cargo.toml"], re.M)
if not at:
    sys.exit("Cargo.toml: no [workspace.package] version where it is looked for")
old = at[1]
if old == new:
    sys.exit(f"the workspace is {new.decode()} already")
spots = {"Cargo.toml": [at.start(1)], "Cargo.lock": [], "crates/cantus-host/src/clap/host.rs": []}
lock = files["Cargo.lock"]
for m in re.finditer(rb'^\[\[package\]\]\r?\nname = "[^"]+"\r?\nversion = "([^"]+)"\r?\n(source = )?', lock, re.M):
    if m[1] == old and not m[2]:
        spots["Cargo.lock"].append(m.start(1))
host = files["crates/cantus-host/src/clap/host.rs"]
m = re.search(rb"The workspace's version \(`" + re.escape(old) + rb"`\)", host)
if m:
    spots["crates/cantus-host/src/clap/host.rs"].append(host.index(old, m.start()))
for path, where in spots.items():
    if not where:
        sys.exit(f"{path}: {old.decode()} is not where it is looked for; nothing was written")
for path, where in spots.items():
    data = files[path]
    lines = [data.count(b"\n", 0, i) + 1 for i in where]
    print(f"{path}: {len(lines)} ({', '.join(map(str, lines))})")
    if not dry:
        for i in reversed(where):
            data = data[:i] + new + data[i + len(old):]
        with open(path, "wb") as f:
            f.write(data)
print(f"{old.decode()} -> {new.decode()}" + (" (dry run: nothing written)" if dry else ""))
PY

echo
echo "By hand, in the same commit or before it:"
[ -f "docs/releases/v$new.md" ] && echo "- docs/releases/v$new.md is there: check its claims" ||
  echo "- docs/releases/v$new.md is missing: from docs/releases/TEMPLATE.md"
echo "- COMMUNITY.md and crates/cantus-ui/src/views/about_community.rs name v$new for what it brings"
echo "- the site's manual made again (web/build-manual.ps1) if a page changed: its foot names the version"
echo "- cargo metadata --locked --offline --format-version 1 > /dev/null   # the lock still fits"
rest="$(git grep -nIF "$old" -- . ':!Cargo.toml' ':!Cargo.lock' \
  ':!crates/cantus-host/src/clap/host.rs' ':!docs' | tr -d '\r' | cut -c1-160 || true)"
[ -z "$rest" ] || printf -- '- still saying the old version (history stays; what a user reads changes):\n%s\n' "$rest"
