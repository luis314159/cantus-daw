#!/usr/bin/env python3
"""A section's head and the first label under it (round 51, faces batch 5: the coordinator's read
of Latitudo and Calor — knob names 4 points under OUTPUT, 10 under IMAGE).

    python tools/shots/check_titles.py <dir> [<dir>…] [--only <substring>] [--all]

Reads the `<name>.map.json` and `.ground.png` beside each shot (`shoot_polish --map`). Only words
inside the shot's unit window (its `focus`) that show (not covered by what was drawn after) count.

- A **head** is a word in tracked capitals (two letters or more, every letter a capital, its
  letters `TRACK` em apart on average), or, on a face whose heads are not capitals, one of the
  words `HEADS` lists for it (its largest setting in the shot).
- Its **first label** is the nearest word under it, within `REACH` em, starting no more than
  `BACK` em left or `SPAN` em right of the head's start, not a number (a scale's figure, a
  reading), not a meter's channel letter (`CHANNELS`), not set like the head.
- **The rule (one number for every face):** from the head's baseline to the label's cap height,
  `MIN_CAP` em of the head; and from the head's baseline to the label's highest ink (an accent on
  a capital, «Ó», «Á», or an ascender), `MIN_INK` em — an accent raises the ink, not the line, and
  a row is not moved for one language. The label's cap height is its unaccented capitals' and
  figures' top, else its baseline less `CAP` em.
- **Heads in one row share their gap:** heads set alike whose tops stand within `ROW_PX` px are
  a row, and each one's cap gap must be within `ROW_TOL` em of the row's widest (Calor's SALIDA →
  CALIDAD under CHORUS → MEZCLA). Only heads whose label stands right under them (cap gap up to
  `ROW_NEAR` em) are compared: where a knob or a switch stands between, there is no gap to share.

`EXEMPT` names what is left on purpose, with its reason. At the end, per case: the pairs
measured, the least cap gap and the heads that fail. `--all` prints every pair.
"""

import json
import pathlib
import re
import sys
import unicodedata
from collections import defaultdict

from PIL import Image

TRACK = 0.06  # mean letter gap, em: the boards track their heads 0.05–0.18
REACH = 3.0  # em of the head: farther, nothing stands under it as its label
SPAN = 6.0  # em right of the head's start where its first row's first label may begin
BACK = 2.0  # em left of it (a label centred under its knob starts a little left)
MIN_CAP = 0.5  # em of the head, its baseline to the label's cap height
MIN_INK = 0.3  # em of the head, its baseline to the label's highest ink (accents, ascenders)
CAP = 0.7  # the label's cap height in em of its size, where it has no capital or figure
ROW_PX = 2  # heads whose tops stand this close are one row
ROW_TOL = 0.1  # em: a head's gap within this of its row's widest
ROW_NEAR = 1.2  # em: only heads whose label stands right under them (a control between is no gap)

# Faces whose heads are not tracked capitals: their heads, as each language writes them.
HEADS = {
    "dev-space": ["Room", "Pre-delay", "Decay by frequency", "Early reflections", "Character",
                  "Ducking", "Output", "Decay band", "Sala", "Pre-retardo", "Caída por frecuencia",
                  "Reflexiones tempranas", "Carácter", "Atenuación", "Salida", "Banda de caída"],
    "dev-limiter": ["Style", "Output", "Estilo", "Salida"],
    "dev-fides": ["Exciter", "Resonator", "Body", "Output", "Macros", "Modulation", "Excitador",
                  "Resonador", "Cuerpo", "Salida", "Modulación"],
    "dev-lamina": ["Dampers and pedal", "Tine", "Preamp", "Tremolo", "Output", "Macros",
                   "Modulation", "Apagadores y pedal", "Púa", "Preamplificador", "Trémolo",
                   "Salida", "Modulación"],
}

# case substring, head regex, reason.
EXEMPT = [
    ("dev-flexus", r"^FLEXUS$", "the nameplate and its subtitle are one lockup, as the approved "
     "board draws them (Flexus's tube nameplate): no section head"),
]

DESCENDERS = set("gjpqyQJ,;()[]")


def load(p):
    with open(p, encoding="utf-8") as f:
        return json.load(f)


def chars(t):
    """The word's characters, one per glyph box, or None when they do not pair up."""
    cs = [c for c in t["s"] if not c.isspace()]
    return cs if len(cs) == len(t["g"]) else None


def ink(t):
    g = t["g"]
    return (min(b[0] for b in g), min(b[1] for b in g), max(b[2] for b in g), max(b[3] for b in g))


def baseline(t):
    cs = chars(t)
    bs = [b[3] for c, b in zip(cs, t["g"]) if c not in DESCENDERS] if cs else []
    return max(bs) if bs else ink(t)[3]


def plain_cap(c):
    return (c.isupper() or c.isdigit()) and len(unicodedata.normalize("NFD", c)) == 1


def cap_top(t):
    cs = chars(t)
    tops = [b[1] for c, b in zip(cs, t["g"]) if plain_cap(c)] if cs else []
    return min(tops) if tops else baseline(t) - CAP * t["pt"]


def colour(t):
    return tuple(t["g"][0][4:7])


def tracked_caps(t):
    s = t["s"]
    letters = [c for c in s if c.isalpha()]
    if len(letters) < 2 or any(not c.isupper() for c in letters) or len(t["g"]) < 2:
        return False
    g = sorted(t["g"], key=lambda b: b[0])
    gaps = [max(0, b[0] - a[2]) for a, b in zip(g, g[1:]) if a[2] > a[0] and b[2] > b[0]]
    return bool(gaps) and sum(gaps) / len(gaps) >= TRACK * t["pt"]


def same_set(a, b):
    return abs(a["pt"] - b["pt"]) < 0.6 and max(abs(x - y) for x, y in zip(colour(a), colour(b))) <= 12


def number(s):
    """A scale's figure or a reading («200 %», «6 dB», «−12»): it starts with a figure."""
    t = s.strip().lstrip("+-−±")
    return bool(t) and (t[0].isdigit() or t[0] in ".,")


# A meter's channel letters (L R, M S, I D for izquierda/derecha, C): marks of a meter's scale,
# not a control's label — by kind, on every face (Spatium's output meter, the first case).
CHANNELS = {"L", "R", "M", "S", "I", "D", "C", "LR", "MS"}


def channel(s):
    return s.strip().replace(" ", "") in CHANNELS


def inside(t, focus):
    """The word stands in the unit's window and was painted by it: its clip lies within the
    window too (the desk beside a window larger than the screen keeps words inside `focus`)."""
    x0, y0, x1, y1 = ink(t)
    c = t.get("clip") or [x0, y0, x1, y1]
    return (focus[0] <= x0 and x1 <= focus[2] and focus[1] <= y0 and y1 <= focus[3]
            and focus[0] - 12 <= c[0] and c[2] <= focus[2] + 12
            and focus[1] - 12 <= c[1] and c[3] <= focus[3] + 12)


def shows(t, shot, ground):
    """Whether the word is painted where it stands (the desk behind a unit's window keeps its
    words in the map)."""
    n = seen = 0
    for b in t["g"]:
        for y in range(b[1], b[3]):
            for x in range(b[0], b[2]):
                n += 1
                a, g = shot[x, y], ground[x, y]
                if max(abs(a[i] - g[i]) for i in range(3)) > 24:
                    seen += 1
    return n and seen * 8 >= n


def exempt(case, head):
    for c, rx, _ in EXEMPT:
        if c in case and re.search(rx, head):
            return True
    return False


def heads_of(case, texts):
    named = HEADS.get(case)
    if named is None:
        return [t for t in texts if tracked_caps(t)]
    big = {}
    for t in texts:
        if t["s"] in named and t["pt"] >= big.get(t["s"], 0):
            big[t["s"]] = t["pt"]
    return [t for t in texts if t["s"] in named and t["pt"] == big[t["s"]]]


def pairs(case, m, shot, ground):
    """(head, label, cap gap em, ink gap em, head word) for each head with a label under it."""
    focus = m.get("focus") or [0, 0, 10**6, 10**6]
    texts = [t for t in m["texts"] if t.get("g") and inside(t, focus) and shows(t, shot, ground)]
    out = []
    for t in heads_of(case, texts):
        if exempt(case, t["s"]):
            continue
        x0, _, _, _ = ink(t)
        base = baseline(t)
        em = t["pt"]
        best = None
        # Painted by the head's own layer: not before the first word that shares its clip (a
        # word of the desk under the unit's window was painted before the window).
        first = min(w["at"] for w in texts if w.get("clip") == t.get("clip"))
        for w in texts:
            if w.get("at", first) < first:
                continue
            if (w is t or same_set(w, t) or number(w["s"]) or channel(w["s"])
                    or not any(c.isalpha() for c in w["s"])):
                continue
            a0, b0, _, _ = ink(w)
            if b0 < base or b0 - base > REACH * em:
                continue
            if a0 < x0 - BACK * em or a0 > x0 + SPAN * em:
                continue
            if best is None or b0 < ink(best)[1]:
                best = w
        if best is not None:
            out.append((t["s"], best["s"], (cap_top(best) - base) / em,
                        (ink(best)[1] - base) / em, t))
    return out


def judge(found):
    """The failures among one shot's pairs: (head, label, cap, ink, why)."""
    bad = []
    rows = []
    for p in found:
        if p[2] > ROW_NEAR:
            continue
        for r in rows:
            q = r[0][4]
            if same_set(q, p[4]) and abs(ink(q)[1] - ink(p[4])[1]) <= ROW_PX:
                r.append(p)
                break
        else:
            rows.append([p])
    widest = {}
    for r in rows:
        w = max(p[2] for p in r)
        for p in r:
            widest[id(p)] = (w, len(r))
    for p in found:
        why = []
        if p[2] < MIN_CAP:
            why.append(f"cap {p[2]:.2f} < {MIN_CAP}")
        if p[3] < MIN_INK:
            why.append(f"ink {p[3]:.2f} < {MIN_INK}")
        w, n = widest.get(id(p), (p[2], 1))
        if n > 1 and p[2] < w - ROW_TOL:
            why.append(f"row: {p[2]:.2f} where its row has {w:.2f}")
        bad.append((p, why))
    return bad


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    only = None
    show_all = "--all" in args
    dirs = []
    i = 0
    while i < len(args):
        if args[i] == "--only":
            only = args[i + 1]
            i += 1
        elif not args[i].startswith("--"):
            dirs.append(pathlib.Path(args[i]))
        i += 1
    per = defaultdict(lambda: [0, None, set()])
    for d in dirs:
        for mp in sorted(d.glob("*.map.json")):
            name = mp.name[: -len(".map.json")]
            if only and only not in name:
                continue
            case = "-".join(name.split("-")[:2])
            shot = Image.open(mp.with_name(name + ".png")).convert("RGB").load()
            ground = Image.open(mp.with_name(name + ".ground.png")).convert("RGB").load()
            for p, why in judge(pairs(case, load(mp), shot, ground)):
                c = per[case]
                c[0] += 1
                c[1] = p[2] if c[1] is None else min(c[1], p[2])
                if why:
                    c[2].add(p[0])
                if show_all or why:
                    at = ink(p[4])
                    print(f"{name}: «{p[0]}» → «{p[1]}» cap {p[2]:.2f} em, ink {p[3]:.2f} em "
                          f"(at {at[0]},{at[1]}) {'; '.join(why)}")
    print(f"\n{'case':24s} pairs  least  heads that fail (cap {MIN_CAP}, ink {MIN_INK}, rows)")
    for case in sorted(per):
        n, lo, bad = per[case]
        print(f"{case:24s} {n:5d} {lo:6.2f}  {', '.join(sorted(bad))}")
    for c, rx, why in EXEMPT:
        print(f"exempt: {c} {rx} — {why}")


if __name__ == "__main__":
    main()
