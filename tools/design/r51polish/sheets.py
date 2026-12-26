"""The build sheets' measured tables, taken from the boards themselves so they cannot drift.

Fills, in docs/round51/polish/<unit>-build.md, what stands between `<!-- words -->` and
`<!-- /words -->` (every word: its place, size and colour, in both languages) and between
`<!-- colours -->` and `<!-- /colours -->` (every colour of the board in the three rooms, beside
the token of `kit/skin/boards_<unit>.rs` that has it today, or "new").

    python sheets.py delay impetus tonsor ...
"""
import colorsys
import importlib
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from polishkit import OUT, ROOT, tw  # noqa: E402

ROOMS = (("slate", "SLATE"), ("night", "NIGHT"), ("paper", "PAPER"))
SKIP = {"GLOW", "SHADE", "PIN", "LEG", "DARK"}


def words(svg):
    out = []
    for m in re.finditer(r"<text ([^>]*)>([^<]*)</text>", svg):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', m.group(1)))
        if "data-shell" not in a:
            out.append((a, m.group(2).replace("&amp;", "&")))
    return out


def tokens(mod, theme):
    """hex -> the board's names for it."""
    names = {}
    for k, v in vars(mod).items():
        if k.isupper() and isinstance(v, str) and v.startswith("#"):
            names.setdefault(v.lower(), []).append(k)
        if k.isupper() and isinstance(v, tuple) and all(isinstance(q, str) and q.startswith("#") for q in v):
            for i, q in enumerate(v):
                names.setdefault(q.lower(), []).append(f"{k}[{i}]")
    for k, v in mod.THEMES[theme].items():
        for i, q in enumerate(v if isinstance(v, tuple) else (v,)):
            if isinstance(q, str) and q.startswith("#"):
                names.setdefault(q.lower(), []).append(k if not isinstance(v, tuple) else f"{k}[{i}]")
    return names


def word_table(mod):
    en, es = words(mod.board("slate", "en").svg()), words(mod.board("slate", "es").svg())
    paper = words(mod.board("paper", "en").svg())
    names, light = tokens(mod, "slate"), tokens(mod, "paper")
    same = len(en) == len(es)
    rows = ["| x | baseline | from | type | colour | English | Spanish |", "|---|---|---|---|---|---|---|"]
    for i, (a, t) in enumerate(en):
        b, u = es[i] if same else ({}, "")
        fam = "mono" if "Mono" in a["font-family"] else "sans"
        ls = float(a.get("letter-spacing", 0)) / float(a["font-size"])
        typ = f"{fam} {float(a['font-size']):g}/{a['font-weight']}" + (f" +{ls:.2f}em" if ls else "")
        # the token that gives this word its colour both on Slate and on Paper, not a look-alike
        one, two = a["fill"].lower(), paper[i][0]["fill"].lower() if len(paper) == len(en) else a["fill"].lower()
        both = [n for n in names.get(one, []) if n in light.get(two, [])]
        ink = both[0] if both else one if one == two else f"{names.get(one, [one])[0]}; Paper {light.get(two, [two])[0]}"
        x = f"{float(a['x']):.1f}"
        if same and abs(float(b["x"]) - float(a["x"])) > 0.05:
            x += f" (es {float(b['x']):.1f})"
        rows.append(f"| {x} | {float(a['y']):.1f} | {a.get('text-anchor', 'start')} | {typ} | {ink} | {t} | {'=' if u == t else u} |")
    return "\n".join(rows)


def rust(unit):
    """The unit's tokens today, a hex per room."""
    f = ROOT / "crates" / "cantus-ui" / "src" / "kit" / "skin" / f"boards_{unit}.rs"
    out = {}
    if not f.exists():
        return out
    t = f.read_text(encoding="utf-8")
    for _, room in ROOMS:
        m = re.search(rf"pub const {unit.upper()}_{room}\b.*?= \w+ \{{(.*?)\n\}};", t, re.S)
        for n, h, s, l in re.findall(r"(\w+): hsl\(([\d.]+), ([\d.]+), ([\d.]+)\)", m.group(1)) if m else ():
            r, g, b = colorsys.hls_to_rgb(float(h) / 360, float(l), float(s))
            out.setdefault(n, []).append((r * 255, g * 255, b * 255))
    return out


def colour_table(mod, unit):
    now = rust(unit)
    rgb = lambda c: tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))  # noqa: E731
    rows = ["| board | Slate | Night | Paper | token today |", "|---|---|---|---|---|"]

    def add(name, cs):
        best = None
        for t, vs in now.items():
            if len(vs) == 3:
                d = max(abs(p - q) for c, v in zip(cs, vs) for p, q in zip(rgb(c), v))
                if best is None or d < best[0]:
                    best = (d, t)
        tok = "new" if best is None or best[0] > 2.6 else f"`{best[1]}`"
        rows.append(f"| {name} | {cs[0]} | {cs[1]} | {cs[2]} | {tok} |")
    for k, v in vars(mod).items():
        if k.isupper() and isinstance(v, str) and re.fullmatch(r"#[0-9a-fA-F]{6}", v):
            add(k, (v, v, v))
        elif k.isupper() and isinstance(v, tuple) and v and all(isinstance(q, str) and re.fullmatch(r"#[0-9a-fA-F]{6}", q) for q in v):
            for i, q in enumerate(v):
                add(f"{k}[{i}]", (q, q, q))
    for k, v in mod.THEMES["slate"].items():
        if k in SKIP:
            continue
        vs = [mod.THEMES[r][k] for r, _ in ROOMS]
        if isinstance(v, tuple) and all(isinstance(q, str) for q in v):
            for i in range(len(v)):
                add(f"{k}[{i}]", [q[i] for q in vs])
        elif isinstance(v, str):
            add(k, vs)
    nums = [k for k, v in mod.THEMES["slate"].items() if isinstance(v, (int, float))]
    for k in nums:
        rows.append(f"| {k} (number) | " + " | ".join(str(mod.THEMES[r][k]) for r, _ in ROOMS) + " | |")
    return "\n".join(rows)


def fill(unit):
    mod = importlib.import_module(unit)
    f = OUT / f"{unit}-build.md"
    t = f.read_text(encoding="utf-8")
    for mark, body in (("words", word_table(mod)), ("colours", colour_table(mod, unit))):
        t, n = re.subn(rf"(<!-- {mark} -->\n).*?(<!-- /{mark} -->)", lambda m, b=body: m.group(1) + b + "\n" + m.group(2), t, flags=re.S)
        if n != 1:
            print(f"  {unit}: no place for {mark}")
    f.write_text(t, encoding="utf-8", newline="\n")
    print(f)


if __name__ == "__main__":
    for u in sys.argv[1:]:
        fill(u)
