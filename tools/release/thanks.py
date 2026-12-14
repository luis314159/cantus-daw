#!/usr/bin/env python3
"""The release notes' "Thanks / Gracias" lines (docs/RELEASING.md step 1, COMMUNITY.md).

Every person whose issue, idea or question a release answers is named in its notes by their
public GitHub handle (never a name or an address), with a link to what they opened. This
prints those lines, English then Spanish, from the issues' own authors on cantus-daw:

    python tools/release/thanks.py 4 12 15            # issue numbers, as given
    python tools/release/thanks.py --log v0.1.0-beta.23..HEAD
                                                      # every "#N" the commits in a range name

The handles of those who asked not to be named are left out: one @handle a line in a private
file outside the repository (`~/.cantus-tools/unnamed.txt`, or `$CANTUS_UNNAMED`) — never in
COMMUNITY.md, which is public, so the opt-out itself names no one. The API is GitHub's
public one, read without a token (60 requests an hour is plenty for one release); behind a
proxy that holds a request, run it again later.
"""

import json
import os
import re
import subprocess
import sys
import urllib.request
from pathlib import Path

REPO = "luis314159/cantus-daw"
ROOT = Path(__file__).resolve().parents[2]


def issue(n: int) -> dict:
    req = urllib.request.Request(
        f"https://api.github.com/repos/{REPO}/issues/{n}",
        headers={"Accept": "application/vnd.github+json", "User-Agent": "cantus-release-tools"},
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        body = r.read()
    if not body.lstrip().startswith(b"{"):
        raise SystemExit(f"issue #{n}: the answer is not GitHub's JSON (a proxy page?); try again later")
    return json.loads(body)


def unnamed() -> set:
    """The handles not to name (the private list), lowercased."""
    path = Path(os.environ.get("CANTUS_UNNAMED", Path.home() / ".cantus-tools" / "unnamed.txt"))
    if not path.is_file():
        return set()
    return {h.lower() for h in re.findall(r"@?([A-Za-z0-9-]+)", path.read_text(encoding="utf-8"))}


def from_log(span: str) -> list:
    out = subprocess.run(
        ["git", "log", "--format=%B", span], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout
    return sorted({int(n) for n in re.findall(r"(?<![\w/])#(\d+)\b", out)})


def main(argv: list) -> None:
    sys.stdout.reconfigure(encoding="utf-8")  # the dashes and accents, on any console
    if not argv:
        raise SystemExit(__doc__)
    numbers = from_log(argv[1]) if argv[0] == "--log" else [int(a.lstrip("#")) for a in argv]
    skip = unnamed()
    lines = []
    for n in numbers:
        it = issue(n)
        who = it["user"]["login"]
        if who.lower() in skip or it["user"].get("type") == "Bot":
            continue
        kind = "pull request" if "pull_request" in it else "issue"
        title = re.sub(r"^\[[^\]]*\]\s*", "", it["title"].strip())  # the form's "[Idea] " tag
        lines.append((who, n, title, kind, it["html_url"]))
    if not lines:
        print("(no one to thank in these issues)")
        return
    print("## Thanks\n")
    print("This release answers what these people asked for, reported or asked about:\n")
    for who, n, title, kind, url in lines:
        print(f"- @{who} — [{title}]({url}) (#{n})")
    print("\n### Gracias\n")
    print("Esta versión responde a lo que estas personas pidieron, reportaron o preguntaron:\n")
    for who, n, title, kind, url in lines:
        print(f"- @{who} — [{title}]({url}) (#{n})")


if __name__ == "__main__":
    main(sys.argv[1:])
