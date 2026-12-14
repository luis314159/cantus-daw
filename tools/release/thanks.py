#!/usr/bin/env python3
"""The release notes' "Thanks / Gracias" lines (docs/RELEASING.md step 1, COMMUNITY.md).

Every person whose issue, idea or question a release answers is named in its notes by their
public GitHub handle (never a name or an address), with a link to what they opened. This
prints those lines, English then Spanish, from the issues' own authors on cantus-daw:

    python tools/release/thanks.py 4 12 15            # issue numbers, as given
    python tools/release/thanks.py --log v0.1.0-beta.23..HEAD
                                                      # every "#N" the commits in a range name

The handles in COMMUNITY.md's "Not to be named" list are left out. The API is GitHub's
public one, read without a token (60 requests an hour is plenty for one release); behind a
proxy that holds a request, run it again later.
"""

import json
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
    """The handles COMMUNITY.md says not to name, lowercased."""
    text = (ROOT / "COMMUNITY.md").read_text(encoding="utf-8")
    part = text.split("## Not to be named", 1)
    if len(part) < 2:
        return set()
    block = part[1].split("\n## ", 1)[0]
    return {h.lower() for h in re.findall(r"@([A-Za-z0-9-]+)", block)}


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
