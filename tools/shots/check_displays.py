#!/usr/bin/env python3
"""The units' display rules, measured on the shots (ADR 0175 §2; round 45, `polish`).

    cargo run -p cantus-ui --example shoot_polish -- <dir> --map --zoom=1.25 dev-eq …
    (every face is checked at 100, 125 and 200 %: tools/shots/shoot_units.sh's default)
    python tools/shots/check_displays.py <dir> [<dir>…] [--json out.json] [--crops <dir>]
                                         [--only <substring>] [--all] [--quiet]

Reads every `<name>.png` that has a `<name>.map.json` and a `<name>.ground.png` beside it
(`shoot_polish --map`: the words the frame painted, glyph by glyph, and the same frame painted
without its words). For each word inside the shot's region (a unit's window, or the screen):

- **contrast** — each glyph's ink as painted, composited on the median of the ground under
  its box; the word's reading is its worst glyph; text needs 4.5:1;
- **crossed** — a sharp edge in the ground under the word's glyphs (adjacent pixels at
  1.6:1 or more, three or more such pixels): a line, a tick or a fill's edge under or over it;
  a material's grain (specks of 1–2 px) is no line and is not counted (`SPECK`);
- **cut** — a «…», or a glyph that should show (2:1 or more on its ground) but whose pixels in
  the shot do not differ from the ground: clipped or covered;
- **collision** — two words' glyph boxes overlapping (an engraved word's shadow, the same
  string 1–2 px away, is one word);
- **crowded** — two neighbouring words on one line whose ink stands closer than `WORD_GAP`
  of an em (the smaller word's font height): «CharacterBrightness» read as one word; a
  number and its unit set as two words (a readout's well: the board's 3-pt gap) need only
  not touch: `UNIT_GAP` of an em and `UNIT_PX` pixels at 1× (round 51, Spatium's second
  pass — before it, any two words that did not overlap by 2 px passed, touching or not);
- **glued** — inside one word, a number's last digit and the unit right after it whose ink
  touches, or stands under `GLUED_GAP` of an em apart («100%», «+60%» written with no
  space). The kit's value text («120ms»: its unit a hair, 2 pt, after the number in the
  label face) renders 1–3 px apart and passes: at a small size its hair is as close as a
  glued pair (1 px at 9 px), so a stricter rule could not tell them apart. A kilo's «k»
  («1k») and a degree's «°» are written close by convention: no unit here (`UNITS_AFTER`).
- **ticked** — a small mark of the drawing (a knob's default tick) over or under a word's
  letters, closer than `TICK_GAP` of an em to its ink: a tick under a label's «N» read as a
  cedilla (round 51, Modulus's second pass). A mark is a piece of the ground at `TICK_INK`:1
  or more on the word's ground, of three pixels or more, lying whole within `TICK_REACH` of
  an em of the word, no wider or taller than `TICK_SIZE` of an em (lines, frames, rings,
  plots and knobs run past and are no marks), no wider than tall (a dash of a dashed line is
  none), wholly over or under the word's ink and inside its columns (a dot beside a word is
  its lamp, a notch beside a number its scale). A word
  that is a number is a scale's: its notch is its own.

Exemptions: `tools/shots/display_exempt.tsv` (case substring, kind, word regex, reason) —
each one also commented beside its painter. Exit status 1 when a finding remains.

`--json` writes every finding (for before/after counts), `--crops` a picture of each with its
box outlined (`--sheet <png>` stacks the first sixty in one picture), `--only` keeps shots whose name holds the substring, `--all` judges every word
on the screen (not only the unit's window), `--quiet` prints only the summary.
"""
import io
import json
import os
import re
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")
from statistics import median

from PIL import Image, ImageDraw

TEXT = 4.5
EDGE = 1.6
EDGE_PIXELS = 3
# A mark under a word is a line or a tick when it runs this many pixels or more; less is grain.
SPECK = 3
# Round 51 (Spatium's second pass): the least room between two words on one line, in ems of
# the smaller word's font height, ink to ink. Measured on the units' shots at 100 %: words
# the boards part stand 0.28 em apart or more (Comprimo's «dBFS −20», Delay's «PULSO 1.1»),
# Spatium's «Character Brightness» stood 0.13 em apart (2 px at 15.6 px) before its fix.
WORD_GAP = 0.2
# A number and its unit: the boards set them close (a well's 3-pt gap: 0.14–0.21 em, 2–3 px
# at 100 %; the kit's value text, a 2-pt hair: 2–3 px). Glued is under both of these.
UNIT_GAP = 0.1
UNIT_PX = 1.5
# Inside one word: a number and its unit's ink at least a pixel and GLUED_GAP of an em apart.
GLUED_GAP = 0.06
# What may follow a number as its unit (a word that starts so, then no other letter).
UNITS_AFTER = re.compile(r"(dBFS|dBTP|dB|kHz|Hz|ms|µs|ns|s|%|ct|st|cm|rpm|bpm|smp|MiB|KiB|GB|MB)(?![A-Za-z])")
# Set after a number in a well as its unit, though written close inside a word («120°»,
# «2×»): two words' rule only.
CLOSE_AFTER = re.compile(r"(°|×|Q(?![A-Za-z]))")
INK = 32
# Round 51 (Modulus's second pass): a mark's least room from a word's ink, in ems of the
# word's font height. Measured on the units' shots at 100 %: a small knob's default tick
# stands 0.30 em or more under its label (Modulus's Attack: 3.5 px at 11.5 px); the big
# knobs' stood 0.08 em under BRIGHTNESS (1 px) and read as a cedilla.
TICK_GAP = 0.2
TICK_REACH = 0.6
TICK_SIZE = 0.6
TICK_INK = 2.0
NUMBER = re.compile(r"[−+\-]?[\d.,:/ ]+\s*(dB|%|Hz|kHz|ms|s|st|ct|°|×)?")
HERE = os.path.dirname(os.path.abspath(__file__))
EXEMPT = os.path.join(HERE, "display_exempt.tsv")


def lin(v):
    v /= 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


LUT = [lin(i) for i in range(256)]


def lum(c):
    return 0.2126 * LUT[c[0]] + 0.7152 * LUT[c[1]] + 0.0722 * LUT[c[2]]


def ratio_l(la, lb):
    hi, lo = (la, lb) if la > lb else (lb, la)
    return (hi + 0.05) / (lo + 0.05)


def ratio(a, b):
    return ratio_l(lum(a), lum(b))


def over(ink, ground):
    """egui's premultiplied ink (gamma space) over an opaque ground."""
    r, g, b, a = ink
    k = 1.0 - a / 255.0
    return tuple(min(255, int(round(c + gc * k))) for c, gc in zip((r, g, b), ground))


def load_exempt():
    out = []
    if os.path.exists(EXEMPT):
        for line in open(EXEMPT, encoding="utf-8"):
            if not line.strip() or line.startswith("#"):
                continue
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 4:
                out.append((parts[0], parts[1], re.compile(parts[2]), parts[3]))
    return out


def written_ellipses():
    """Every locale value that ends in «…» as written: a button that opens a dialog ("Manage…"),
    not a word the layout cut. (`WRITTEN_IN` keeps the values with a «…» inside: a line of a
    wrapped note that holds one, "C D E… o Do Re", is the note's own words — round 47.)"""
    out = set()
    base = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "locales")
    for root, _, files in os.walk(base):
        for f in files:
            if f.endswith(".txt"):
                for line in open(os.path.join(root, f), encoding="utf-8"):
                    if " = " in line and line.rstrip().endswith("…"):
                        v = line.split(" = ", 1)[1].strip()
                        out.add(v)
                        out.add(v.upper())
                    if " = " in line and "…" in line.split(" = ", 1)[1]:
                        WRITTEN_IN.append(line.split(" = ", 1)[1].strip())
    return out


WRITTEN_IN = []
WRITTEN = written_ellipses()


def written(s):
    """«…» as the words were written: a whole value, or a piece of one that holds it (a
    wrapped line: the layout's cut would put a «…» where the value has none)."""
    return s in WRITTEN or (len(s) > 8 and any(s in v for v in WRITTEN_IN))


def exempt(rules, case, kind, word):
    return any(c in case and (k == "*" or k == kind) and rx.search(word) for c, k, rx, _ in rules)


def box_of(gs):
    return (min(g[0] for g in gs), min(g[1] for g in gs), max(g[2] for g in gs), max(g[3] for g in gs))


def inside(b, f):
    cx, cy = (b[0] + b[2]) / 2, (b[1] + b[3]) / 2
    return f[0] <= cx <= f[2] and f[1] <= cy <= f[3]


class Shot:
    def __init__(self, png):
        stem = png[:-4]
        self.name = os.path.basename(stem)
        self.map = json.load(open(stem + ".map.json", encoding="utf-8"))
        self.img = Image.open(png).convert("RGB")
        self.gnd = Image.open(stem + ".ground.png").convert("RGB")
        self.w, self.h = self.img.size
        self.ip = self.img.load()
        self.gp = self.gnd.load()

    def clamp(self, b):
        return (max(0, b[0]), max(0, b[1]), min(self.w, b[2]), min(self.h, b[3]))

    def ground_under(self, b):
        x0, y0, x1, y1 = self.clamp(b)
        px = [self.gp[x, y] for y in range(y0, y1) for x in range(x0, x1)]
        if not px:
            return None
        return tuple(int(median(p[i] for p in px)) for i in range(3))

    def edges(self, b):
        """Sharp edges in the ground inside the box: adjacent pixels at EDGE:1 or more, counted
        only where the odd pixel of the pair (the one farther from the box's median) belongs
        to a mark of SPECK px or more in extent. A material's grain (a paper's 1–2 px specks)
        has edges of its own but draws nothing through a word; a line, a tick or a fill's
        edge does (round 51, the batch-5 check: Discrimen's and Speculum's Paper grain)."""
        x0, y0, x1, y1 = self.clamp(b)
        if x1 <= x0 or y1 <= y0:
            return 0
        # A mark's extent is measured SPECK px past the box too (a dash cut by a glyph's box).
        X0, Y0, X1, Y1 = self.clamp((x0 - SPECK, y0 - SPECK, x1 + SPECK, y1 + SPECK))
        ls = {(x, y): lum(self.gp[x, y]) for y in range(Y0, Y1) for x in range(X0, X1)}
        mid = median(ls.values())
        pairs = []
        for (x, y), l0 in ls.items():
            for q in ((x + 1, y), (x, y + 1)):
                l1 = ls.get(q)
                if l1 is not None and ratio_l(l0, l1) >= EDGE:
                    odd = (x, y) if abs(l0 - mid) >= abs(l1 - mid) else q
                    pairs.append(((x, y), odd))
        marked = {o for _, o in pairs}
        extent = {}
        for start in marked:
            if start in extent:
                continue
            comp, todo = [start], [start]
            extent[start] = None
            while todo:
                cx, cy = todo.pop()
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        nq = (cx + dx, cy + dy)
                        if nq in marked and nq not in extent:
                            extent[nq] = None
                            comp.append(nq)
                            todo.append(nq)
            xs = [c[0] for c in comp]
            ys = [c[1] for c in comp]
            e = max(max(xs) - min(xs), max(ys) - min(ys)) + 1
            for c in comp:
                extent[c] = e
        inside = lambda c: x0 <= c[0] < x1 and y0 <= c[1] < y1  # noqa: E731
        return sum(1 for a, o in pairs if inside(a) and extent[o] >= SPECK)

    def ink_edge(self, b, right):
        """The glyph box's last (right) or first ink column: where the shot leaves its
        ground by more than INK in a channel; the box's own edge when nothing does."""
        x0, y0, x1, y1 = self.clamp(b)
        for x in (range(x1 - 1, x0 - 1, -1) if right else range(x0, x1)):
            for y in range(y0, y1):
                a, g = self.ip[x, y], self.gp[x, y]
                if max(abs(a[0] - g[0]), abs(a[1] - g[1]), abs(a[2] - g[2])) > INK:
                    return x + 1 if right else x
        return b[2] if right else b[0]

    def ink_gap(self, g, h):
        """Ink to ink, glyph `g` on the left, `h` on the right (their boxes' gap when they
        overlap: touching)."""
        if h[0] < g[2]:
            return h[0] - g[2]
        return self.ink_edge(h[:4], False) - self.ink_edge(g[:4], True)

    def shows(self, b):
        """The largest difference, per channel, between the shot and its ground in the box."""
        x0, y0, x1, y1 = self.clamp(b)
        best = 0
        for y in range(y0, y1):
            for x in range(x0, x1):
                a, g = self.ip[x, y], self.gp[x, y]
                best = max(best, abs(a[0] - g[0]), abs(a[1] - g[1]), abs(a[2] - g[2]))
        return best


def words_of(shot, judge_all):
    focus = shot.map["focus"] if not judge_all else [0, 0, shot.w, shot.h]
    if not judge_all:
        # The window's area holds its shadow too: judge inside its frame.
        focus = [focus[0] + 10, focus[1] + 10, focus[2] - 10, focus[3] - 10]
    texts = []
    # Painted before the region's own frame: under the unit's window (the desk), not judged.
    start = 0 if judge_all else shot.map.get("from", 0)
    for i, t in enumerate(shot.map["texts"]):
        if t.get("at", start) < start:
            continue
        gs = t["g"]
        b = box_of(gs)
        # The whole word inside the region judged (a desk word half under a unit's window is
        # the desk's, not the unit's).
        if not (focus[0] <= b[0] and b[2] <= focus[2] and focus[1] <= b[1] and b[3] <= focus[3]):
            continue
        texts.append({"i": i, "s": t["s"], "pt": t["pt"], "clip": t["clip"], "g": gs, "box": b})
    # An engraved word: the same string drawn 1–2 px away beneath it is its shadow.
    keep = []
    for t in texts:
        shadow = False
        for u in texts:
            if u["i"] > t["i"] and u["s"] == t["s"] and abs(u["box"][0] - t["box"][0]) <= 2 \
                    and abs(u["box"][1] - t["box"][1]) <= 2:
                shadow = True
                break
        if not shadow:
            keep.append(t)
    return keep


def judge(shot, judge_all):
    found = []
    words = words_of(shot, judge_all)
    judged = []
    for t in words:
        s = t["s"].strip()
        if not s:
            continue
        worst = None
        hidden = 0
        visible = 0
        clipped = 0
        clip = t["clip"]
        gs = []
        for g in t["g"]:
            b = g[:4]
            # Wholly outside its clip: scrolled out of view, not on screen — not judged.
            if b[2] <= clip[0] or b[0] >= clip[2] or b[3] <= clip[1] or b[1] >= clip[3]:
                continue
            # Partly outside: a cut glyph.
            if b[0] < clip[0] - 1 or b[2] > clip[2] + 1 or b[1] < clip[1] - 1 or b[3] > clip[3] + 1:
                clipped += 1
            gs.append(g)
        if not gs:
            continue
        for g in gs:
            b = g[:4]
            gr = shot.ground_under(b)
            if gr is None:
                hidden += 1
                continue
            ink = over(g[4:8], gr)
            r = ratio(ink, gr)
            if worst is None or r < worst[0]:
                worst = (r, ink, gr)
            if r >= 2.0:
                visible += 1
                if shot.shows(b) < 12:
                    hidden += 1
        # Half its glyphs or more covered: the word lies under another window (the desk
        # behind a unit's editor), not in what is judged.
        if visible and hidden * 2 >= len(gs):
            continue
        judged.append(t)
        dis = shot.map.get("disabled")
        drawn_disabled = dis and all(
            max(abs(g[4 + i] - dis[i]) for i in range(3)) <= 8 for g in gs)
        if worst and worst[0] < TEXT and drawn_disabled:
            found.append(("disabled", t, f"{worst[0]:.2f}:1 in the theme's disabled ink"))
        elif worst and worst[0] < TEXT:
            found.append(("contrast", t, f"{worst[0]:.2f}:1 ink #{'%02x%02x%02x' % worst[1]} "
                                         f"on #{'%02x%02x%02x' % worst[2]}"))
        n = sum(shot.edges(g[:4]) for g in gs)
        if n >= EDGE_PIXELS:
            found.append(("crossed", t, f"{n} edge pixels under the word"))
        if "…" in s and not written(s):
            found.append(("cut", t, "elided"))
        elif clipped:
            found.append(("cut", t, f"{clipped} of {len(gs)} glyphs cut by the clip"))
        elif hidden and visible:
            found.append(("cut", t, f"{hidden} of {len(gs)} glyphs covered by what is drawn after"))
    # Collisions: glyph boxes of two words overlapping by 2 px or more each way.
    for a_i, a in enumerate(judged):
        for b in judged[a_i + 1:]:
            ba, bb = a["box"], b["box"]
            if ba[2] - 2 <= bb[0] or bb[2] - 2 <= ba[0] or ba[3] - 2 <= bb[1] or bb[3] - 2 <= ba[1]:
                continue
            hit = any(not (g[2] - 1 <= h[0] or h[2] - 1 <= g[0] or g[3] - 1 <= h[1] or h[3] - 1 <= g[1])
                      for g in a["g"] for h in b["g"])
            if hit:
                found.append(("collision", a, f"with «{b['s'].strip()}»"))
    found += crowded(shot, judged)
    found += glued(shot, judged)
    found += ticked(shot, judged)
    return found


def tick_gaps(shot, t):
    """Each small mark near word `t` and its gap to the word's ink in px (`ticked`)."""
    ppp = shot.map.get("ppp", 1.0)
    em = t["pt"] * ppp
    reach = max(2, int(round(TICK_REACH * em)))
    size = TICK_SIZE * em
    b = t["box"]
    gm = shot.ground_under(b)
    if gm is None:
        return []
    lg = lum(gm)
    x0, y0, x1, y1 = shot.clamp((b[0] - reach, b[1] - reach, b[2] + reach, b[3] + reach))
    boxes = [g[:4] for g in t["g"]]

    def in_glyph(x, y):
        return any(g[0] <= x < g[2] and g[1] <= y < g[3] for g in boxes)

    mark = set()
    for y in range(y0, y1):
        for x in range(x0, x1):
            if not in_glyph(x, y) and ratio_l(lum(shot.gp[x, y]), lg) >= TICK_INK:
                mark.add((x, y))
    ink = []
    for g in boxes:
        gx0, gy0, gx1, gy1 = shot.clamp(g)
        for y in range(gy0, gy1):
            for x in range(gx0, gx1):
                a, q = shot.ip[x, y], shot.gp[x, y]
                if max(abs(a[0] - q[0]), abs(a[1] - q[1]), abs(a[2] - q[2])) > INK:
                    ink.append((x, y))
    if not ink:
        return []
    ix0, ix1 = min(i[0] for i in ink), max(i[0] for i in ink)
    iy0, iy1 = min(i[1] for i in ink), max(i[1] for i in ink)
    out = []
    seen = set()
    for start in mark:
        if start in seen:
            continue
        comp, stack = [], [start]
        seen.add(start)
        while stack:
            x, y = stack.pop()
            comp.append((x, y))
            for n in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if n in mark and n not in seen:
                    seen.add(n)
                    stack.append(n)
        xs = [c[0] for c in comp]
        ys = [c[1] for c in comp]
        # Run past the window: a line, a frame, a ring or a knob, not a mark.
        if min(xs) <= x0 or max(xs) >= x1 - 1 or min(ys) <= y0 or max(ys) >= y1 - 1:
            continue
        if len(comp) < 3 or max(xs) - min(xs) + 1 > size or max(ys) - min(ys) + 1 > size:
            continue
        # A tick stands up (a dash of a dashed line lies flat), over or under the letters,
        # inside their columns.
        if max(xs) - min(xs) > max(ys) - min(ys):
            continue
        cx = (min(xs) + max(xs)) / 2
        if not (ix0 <= cx <= ix1) or not (max(ys) < iy0 or min(ys) > iy1):
            continue
        gap = min(max(abs(cx - ix), abs(cy - iy)) for cx, cy in comp for ix, iy in ink) - 1
        out.append((gap, (min(xs), min(ys), max(xs) + 1, max(ys) + 1)))
    return out


def ticked(shot, judged):
    """A small mark of the drawing too close to a word's ink."""
    out = []
    ppp = shot.map.get("ppp", 1.0)
    for t in judged:
        if NUMBER.fullmatch(t["s"].strip()):
            continue
        em = t["pt"] * ppp
        near = [g for g in tick_gaps(shot, t) if g[0] < TICK_GAP * em]
        if near:
            gap, mb = min(near)
            out.append(("ticked", t, f"a mark at {mb[0]} {mb[1]} {gap} px from its ink, "
                                     f"{TICK_GAP * em:.1f} px wanted ({gap / em:.2f} em)"))
    return out


def unit_follows(left, right):
    """`left` ends in a digit and `right` starts with a unit, or with what a readout's well
    sets after its number as one (`CLOSE_AFTER`: Rota's «120 °», Comprimo's «1.20 Q»)."""
    left, right = left.rstrip(), right.lstrip()
    return bool(left) and left[-1].isdigit() and bool(
        UNITS_AFTER.match(right) or CLOSE_AFTER.match(right))


def crowded(shot, judged):
    """Each word and its nearest neighbour to the right on its line, ink to ink."""
    out = []
    ppp = shot.map.get("ppp", 1.0)
    for a in judged:
        ba = a["box"]
        best = None
        for b in judged:
            bb = b["box"]
            if b is a or bb[0] <= ba[0]:
                continue
            ov = min(ba[3], bb[3]) - max(ba[1], bb[1])
            if ov < 0.6 * min(ba[3] - ba[1], bb[3] - bb[1]):
                continue
            gap = bb[0] - ba[2]
            # Two px or more into each other: a collision's, judged above.
            if gap <= -2:
                continue
            if best is None or gap < best[0]:
                best = (gap, b)
        if best is None:
            continue
        b = best[1]
        g = max(a["g"], key=lambda q: q[2])
        h = min(b["g"], key=lambda q: q[0])
        ink = shot.ink_gap(g, h)
        em = min(a["pt"], b["pt"]) * ppp
        if unit_follows(a["s"], b["s"]):
            need = max(UNIT_GAP * em, UNIT_PX * ppp)
        else:
            need = WORD_GAP * em
        if ink < need:
            out.append(("crowded", a, f"«{b['s'].strip()[:24]}» {ink} px after it, "
                                      f"{need:.1f} px wanted ({ink / em:.2f} em)"))
    return out


def glued(shot, judged):
    """A digit and the unit right after it, no space between, inside one word."""
    out = []
    ppp = shot.map.get("ppp", 1.0)
    for t in judged:
        s = t["s"]
        # The map lists the glyphs that show; the spaces have none.
        idx = [i for i, c in enumerate(s) if not c.isspace()]
        if len(idx) != len(t["g"]):
            continue
        for k in range(len(idx) - 1):
            i = idx[k]
            if not s[i].isdigit() or idx[k + 1] != i + 1 or not UNITS_AFTER.match(s[i + 1:]):
                continue
            ink = shot.ink_gap(t["g"][k], t["g"][k + 1])
            em = t["pt"] * ppp
            need = max(GLUED_GAP * em, 1.0)
            if ink < need:
                out.append(("glued", t, f"{s[max(0, i - 3):i + 4].strip()}: {ink} px between the "
                                        f"number and its unit, {need:.1f} px wanted"))
                break
    return out


def unit_of(name):
    m = re.match(r"(dev-[a-z]+|[a-z-]+?)-(paper-|)", name)
    return m.group(1) if m else name


def main(argv):
    dirs, opts = [], {}
    it = iter(argv)
    for a in it:
        if a in ("--json", "--crops", "--only", "--sheet"):
            opts[a] = next(it)
        elif a.startswith("--"):
            opts[a] = True
        else:
            dirs.append(a)
    rules = load_exempt()
    pngs = []
    for d in dirs:
        for f in sorted(os.listdir(d)):
            if f.endswith(".png") and not f.endswith(".ground.png") \
                    and os.path.exists(os.path.join(d, f[:-4] + ".map.json")):
                if "--only" in opts and opts["--only"] not in f:
                    continue
                pngs.append(os.path.join(d, f))
    allf = []
    per = {}
    exempted = 0
    for p in pngs:
        shot = Shot(p)
        found = judge(shot, "--all" in opts)
        kept = []
        for kind, t, why in found:
            if exempt(rules, shot.name, kind, t["s"]):
                exempted += 1
                continue
            kept.append((kind, t, why))
        u = unit_of(shot.name)
        c = per.setdefault(u, {"contrast": 0, "crossed": 0, "cut": 0, "collision": 0, "crowded": 0,
                               "glued": 0, "ticked": 0, "disabled": 0, "shots": 0})
        c["shots"] += 1
        for kind, t, why in kept:
            c[kind] += 1
            if kind == "disabled":
                continue
            b = t["box"]
            allf.append({"shot": shot.name, "kind": kind, "word": t["s"], "box": b, "why": why})
            if "--quiet" not in opts:
                print(f"{shot.name}: {kind:9s} «{t['s'].strip()[:40]}» {b[0]} {b[1]} {b[2]} {b[3]} · {why}")
        if "--crops" in opts and kept:
            os.makedirs(opts["--crops"], exist_ok=True)
            for n, (kind, t, why) in enumerate(kept):
                b = t["box"]
                pad = 40
                box = (max(0, b[0] - pad), max(0, b[1] - pad), min(shot.w, b[2] + pad), min(shot.h, b[3] + pad))
                im = shot.img.crop(box).resize(((box[2] - box[0]) * 3, (box[3] - box[1]) * 3), Image.NEAREST)
                d = ImageDraw.Draw(im)
                d.rectangle(((b[0] - box[0]) * 3 - 2, (b[1] - box[1]) * 3 - 2,
                             (b[2] - box[0]) * 3 + 2, (b[3] - box[1]) * 3 + 2), outline=(255, 0, 255))
                im.save(os.path.join(opts["--crops"], f"{shot.name}-{n:02d}-{kind}.png"))
    if "--sheet" in opts and "--crops" in opts and os.path.isdir(opts["--crops"]):
        # Every crop stacked in one picture, for a look at a glance.
        files = sorted(os.listdir(opts["--crops"]))
        ims = [Image.open(os.path.join(opts["--crops"], f)) for f in files[:60]]
        if ims:
            w = max(i.width for i in ims)
            sheet = Image.new("RGB", (w, sum(i.height + 4 for i in ims)), (0, 0, 0))
            y = 0
            for i in ims:
                sheet.paste(i, (0, y))
                y += i.height + 4
            sheet.save(opts["--sheet"])
    print()
    kinds = ("contrast", "crossed", "cut", "collision", "crowded", "glued", "ticked")
    print(f"{'case':24s} shots contrast crossed cut collision crowded glued ticked (disabled)")
    tot = {k: 0 for k in kinds + ("disabled", "shots")}
    for u in sorted(per):
        c = per[u]
        for k in tot:
            tot[k] += c[k]
        if any(c[k] for k in kinds) or "--quiet" not in opts:
            print(f"{u:24s} {c['shots']:5d} {c['contrast']:8d} {c['crossed']:7d} {c['cut']:3d} {c['collision']:9d}"
                  f" {c['crowded']:7d} {c['glued']:5d} {c['ticked']:6d} ({c['disabled']})")
    print(f"{'all':24s} {tot['shots']:5d} {tot['contrast']:8d} {tot['crossed']:7d} {tot['cut']:3d} "
          f"{tot['collision']:9d} {tot['crowded']:7d} {tot['glued']:5d} {tot['ticked']:6d} ({tot['disabled']})"
          f"   ({exempted} exempted)")
    if "--json" in opts:
        json.dump({"totals": tot, "per": per, "findings": allf}, open(opts["--json"], "w", encoding="utf-8"),
                  ensure_ascii=False, indent=1)
    return 1 if any(f["kind"] != "disabled" for f in allf) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
