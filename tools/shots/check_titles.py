#!/usr/bin/env python3
"""A section's title and the first label under it (round 51, faces batch 5: the coordinator's
read of Latitudo and Calor — knob names 4 points under OUTPUT, 10 under IMAGE).

    python tools/shots/check_titles.py <dir> [<dir>…] [--min <em>] [--only <substring>] [--step] [--all]

Reads the `<name>.map.json` and `.ground.png` beside each shot (`shoot_polish --map`); a word
whose glyphs do not show (covered) is not read. Only words inside the shot's unit window (its `focus`) count. A *title* is a word in
tracked capitals (two letters or more, every letter a capital, its letters set apart by
`TRACK` of an em or more on average) — the faces' section heads. Its *first label* is the
nearest word under it, within `REACH` em, whose ink starts inside the title's columns or up
to `SPAN` em right of its start (or `BACK` em left of it), not a number (a scale's), and which is not set like the title (another title, its
own second line). The gap is measured ink to ink, in ems of the title (its font's height in the map), and
reported where it is under `--min` (default `MIN_GAP`); with `--step`, also where it is out of
step with the shot's other pairs (tighter than their median by more than `SPREAD` em: one face,
one gap — noisy, since a tracked-caps label over its control counts as a title too); `--all`
prints every pair.
At the end, per case: the pairs measured, the smallest gap, and the titles under the minimum.
"""

import json
import pathlib
import sys
from collections import defaultdict

from PIL import Image

TRACK = 0.06  # mean letter gap, em: the boards track their heads 0.05–0.18
REACH = 3.0  # em of the title: farther, nothing stands under it as its label
SPAN = 6.0  # em right of the title's start where its first row's first label may begin
BACK = 2.0  # em left of it (a label centred under its knob starts a little left)
MIN_GAP = 0.5  # em of the title between its ink and its first label's
SPREAD = 0.15  # em: a title tighter than its shot's usual (median) gap by more is out of step


def load(p):
    with open(p, encoding="utf-8") as f:
        return json.load(f)


def ink(t):
    g = t["g"]
    return (min(b[0] for b in g), min(b[1] for b in g), max(b[2] for b in g), max(b[3] for b in g))


def colour(t):
    return tuple(t["g"][0][4:7])


def is_title(t):
    s = t["s"]
    letters = [c for c in s if c.isalpha()]
    if len(letters) < 2 or any(not c.isupper() for c in letters) or len(t["g"]) < 2:
        return False
    em = t["pt"]
    g = sorted(t["g"], key=lambda b: b[0])
    gaps = [max(0, b[0] - a[2]) for a, b in zip(g, g[1:]) if a[2] - a[0] > 0 and b[2] - b[0] > 0]
    return bool(gaps) and sum(gaps) / len(gaps) >= TRACK * em


def same_set(a, b):
    return abs(a["pt"] - b["pt"]) < 0.6 and max(abs(x - y) for x, y in zip(colour(a), colour(b))) <= 12


def number(s):
    """A scale's figure or a reading («200 %», «6 dB», «−12»): it starts with a figure."""
    t = s.strip().lstrip("+-−±")
    return bool(t) and (t[0].isdigit() or t[0] in ".,")


def inside(t, focus):
    x0, y0, x1, y1 = ink(t)
    return focus[0] <= x0 and x1 <= focus[2] and focus[1] <= y0 and y1 <= focus[3]


def shows(t, shot, ground):
    """Whether the word is painted where it stands (not under what was drawn after: the desk
    behind a unit's window keeps its words in the map)."""
    n = seen = 0
    for b in t["g"]:
        for y in range(b[1], b[3]):
            for x in range(b[0], b[2]):
                n += 1
                a, g = shot[x, y], ground[x, y]
                if max(abs(a[i] - g[i]) for i in range(3)) > 24:
                    seen += 1
    return n and seen * 8 >= n


def pairs(m, shot, ground):
    focus = m.get("focus") or [0, 0, 10**6, 10**6]
    texts = [t for t in m["texts"] if t.get("g") and inside(t, focus) and shows(t, shot, ground)]
    out = []
    for t in texts:
        if not is_title(t):
            continue
        x0, y0, x1, y1 = ink(t)
        em = t["pt"]
        best = None
        for w in texts:
            if w is t or same_set(w, t) or number(w["s"]):
                continue
            a0, b0, a1, b1 = ink(w)
            if b0 < y1 or b0 - y1 > REACH * em:
                continue
            if a0 < x0 - BACK * em or a0 > x0 + SPAN * em:
                continue
            if best is None or b0 < best[1]:
                best = (w, b0)
        if best:
            out.append((t["s"], best[0]["s"], (best[1] - y1) / em, (x0, y0)))
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    least = MIN_GAP
    only = None
    show_all = "--all" in args
    check_step = "--step" in args
    dirs = []
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--min":
            least = float(args[i + 1])
            i += 1
        elif a == "--only":
            only = args[i + 1]
            i += 1
        elif not a.startswith("--"):
            dirs.append(pathlib.Path(a))
        i += 1
    per = defaultdict(lambda: [0, None, set()])
    for d in dirs:
        for mp in sorted(d.glob("*.map.json")):
            name = mp.name[: -len(".map.json")]
            if only and only not in name:
                continue
            case = name.split("-")[0] + "-" + name.split("-")[1]
            shot = Image.open(mp.with_name(name + ".png")).convert("RGB").load()
            ground = Image.open(mp.with_name(name + ".ground.png")).convert("RGB").load()
            found = pairs(load(mp), shot, ground)
            usual = sorted(g for _, _, g, _ in found)[len(found) // 2] if found else 0
            for title, label, gap, at in found:
                c = per[case]
                c[0] += 1
                c[1] = gap if c[1] is None else min(c[1], gap)
                short = gap < least
                step = check_step and gap < usual - SPREAD
                if short or step:
                    c[2].add(title)
                if show_all or short or step:
                    why = ("under the minimum" if short else "") + (
                        (", " if short else "") + f"out of step (usual {usual:.2f})" if step else "")
                    print(f"{name}: «{title}» → «{label}» {gap:.2f} em (at {at[0]},{at[1]}) {why}")
    print(f"\n{'case':24s} pairs  least  titles under {least:g} em or out of step")
    for case in sorted(per):
        n, lo, under = per[case]
        print(f"{case:24s} {n:5d} {lo:6.2f}  {', '.join(sorted(under))}")


if __name__ == "__main__":
    main()
