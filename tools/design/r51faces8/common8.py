"""Shared plumbing for round 51's eighth batch of face mock-ups (design only, no Rust):
Concentus, Fragor, Tympanum (the round-49 faces, polished).

The way is the second batch's (tools/design/r51faces2, read-only here, imported): today's
pictures come from `shoot_skins --drawn` (Slate and Paper, 100 % and 200 %) and
`--drawn --night` (Night); set R51F8_SHOTS to that folder. Every board keeps the unit's real
shell — header and footer, taken from its 200 % shot in the same theme, halved — and redraws
the body at the window's own size. Boards are SVG (the kit can paint every element) rendered
by Edge with the app's fonts (tools/design/render.py).

Files: boards and sheets in docs/round51/faces8/, the SVGs and 2× renders in R51F8_WORK
(a scratch folder on C:, never committed).
"""
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r51faces"))   # svgkit (read-only import)
sys.path.insert(1, str(HERE.parent / "r51faces2"))  # measure2, common2's sheet painters (read-only)
sys.path.insert(2, str(HERE))  # the unit modules (python -I drops the script's folder)

from PIL import Image  # noqa: E402

from svgkit import Svg  # noqa: E402
import common2  # noqa: E402
from common2 import font, unit_sheet, detail_sheet, data_open, data_close  # noqa: E402,F401

ROOT = HERE.parents[2]
OUT = ROOT / "docs" / "round51" / "faces8"
_SCR = pathlib.Path(os.environ.get("TEMP", "C:/Windows/Temp")) / "r51f8"
SHOTS = pathlib.Path(os.environ.get("R51F8_SHOTS", _SCR / "shots"))
WORK = pathlib.Path(os.environ.get("R51F8_WORK", _SCR / "work"))
RENDER = ROOT / "tools" / "design" / "render.py"
HEADER, FOOTER = common2.HEADER, common2.FOOTER
THEMES = ("slate", "paper", "night")
UNITS = ("concentus", "fragor", "tympanum")


def today(unit, theme="slate", scale=100):
    return SHOTS / f"{unit}-{theme}-{scale}.png"


def size(unit):
    """The unit's window at 100 % (its 200 % shot, halved)."""
    w, h = Image.open(today(unit, "slate", 200)).size
    return w // 2, h // 2


def shell_parts(unit, theme="slate", header=HEADER, footer=FOOTER):
    """The unit's real header and footer, from its 200 % shot in `theme`, halved (LANCZOS)."""
    big = Image.open(today(unit, theme, 200)).convert("RGB")
    w, h = big.size[0] // 2, big.size[1] // 2
    im = big.resize((w, h), Image.LANCZOS)
    WORK.mkdir(parents=True, exist_ok=True)
    hp = WORK / f"{unit}-{theme}-header.png"
    fp = WORK / f"{unit}-{theme}-footer.png"
    im.crop((0, 0, w, header)).save(hp)
    im.crop((0, h - footer, w, h)).save(fp)
    return (w, h), hp, fp


def frame(unit, deck, theme="slate", header=HEADER, footer=FOOTER):
    """A new Svg the size of the unit's window, the deck painted, the real shell laid."""
    (w, h), hp, fp = shell_parts(unit, theme, header, footer)
    s = Svg(w, h, deck)
    s.image(0, 0, w, header, hp)
    s.image(0, h - footer, w, footer, fp)
    return s


def save(s, unit, tag):
    """Writes WORK/<unit>-<tag>.svg and renders OUT/<unit>-<tag>.png at 100 %."""
    OUT.mkdir(parents=True, exist_ok=True)
    return s.save(WORK / f"{unit}-{tag}.svg", png_out=OUT / f"{unit}-{tag}.png")


def render2x(unit, tag):
    """The board's SVG rendered again at 2× (sharp, not upscaled)."""
    svg = WORK / f"{unit}-{tag}.svg"
    big = WORK / f"{unit}-{tag}@2x.png"
    if not big.exists() or big.stat().st_mtime < svg.stat().st_mtime:
        subprocess.run([sys.executable, str(RENDER), str(svg), str(big), "2"], check=True, capture_output=True)
    return big


def crop2x(unit, tag, box):
    """A 200 % detail: the region `box` (100 % pixels) cut from the 2× render."""
    im = Image.open(render2x(unit, tag)).convert("RGB")
    return im.crop(tuple(v * 2 for v in box))


def standard_sheets(unit, name_es, pick, dirs, details, note=None):
    """The unit's two sheets:
    <unit>-sheet.jpg — Slate: today | A | B (the pick marked ★); Paper: today | pick;
    Night: today | pick. <unit>-200.jpg — crops of the pick's 2× renders.
    `details` is a list of (theme, box, caption)."""
    cap = lambda k: f"{k} {dirs[k]}" + (" ★ recomendada" if k == pick else "")
    # batch 8 polishes approved faces: B is drawn only when a real alternative exists
    slate = [("Hoy", today(unit)), (cap("A"), OUT / f"{unit}-A.png")]
    if "B" in dirs and (OUT / f"{unit}-B.png").exists():
        slate.append((cap("B"), OUT / f"{unit}-B.png"))
    rows = [
        ("Slate Lapis (tema por defecto), 100 %", slate),
        ("Paper (claro), 100 %", [("Hoy, Paper", today(unit, "paper")),
                                  (f"{pick} ★ en Paper", OUT / f"{unit}-{pick}-paper.png")]),
        ("Night (oscuro), 100 %", [("Hoy, Night", today(unit, "night")),
                                   (f"{pick} ★ en Night", OUT / f"{unit}-{pick}-night.png")]),
    ]
    unit_sheet(unit, f"{name_es} — hoy y la cara pulida", rows, OUT / f"{unit}-sheet.jpg", note)
    items = []
    for theme, box, c in details:
        tag = pick if theme == "slate" else f"{pick}-{theme}"
        items.append((c, crop2x(unit, tag, box)))
    detail_sheet(f"{name_es} — {pick} al 200 % (render vectorial a 2×)", items, OUT / f"{unit}-200.jpg")


def tw(text, size_, family, weight, track=0.0):
    """A text's width with the real font (measure2's measure); `track` in em."""
    from measure2 import text_box
    b = text_box(0, 0, text, size_, family, weight, "start", track * size_)
    return b[2] - b[0]


def measure(mod, theme="slate", quiet=False):
    """measure2's three questions on the module's A board in `theme` (renders it first, into
    this batch's folders — never measure2.report, which writes the second batch's)."""
    import measure2
    s = mod.option_a(theme)
    tag = "A" if theme == "slate" else f"A-{theme}"
    png = save(s, mod.UNIT, tag)
    r = measure2.measure(s, png)
    if not quiet:
        print(f"== {mod.UNIT} ({theme}) data points {r['data_points']}, smallest text {r['smallest_text']}")
        print("1. covered:", "none" if not r["covered"] else "")
        for kind, txt, box, n in r["covered"]:
            print(f"   {kind:4} {txt[:40]!r:44} {box} hides {n} data points")
        print("2. knobs (body / visible px):")
        for k in r["knobs"]:
            flag = "" if k["visible"] >= 36 else "  < 36"
            print(f"   at ({k['cx']},{k['cy']}): {k['body']} / {k['visible']}{flag}")
        (n, x, y), med = r["density"]
        print(f"3. densest 200x200: {n} items at ({x},{y}); median cell {med}")
    return r


if __name__ == "__main__":
    import importlib
    which = sys.argv[1:] or UNITS
    for u in which:
        m = importlib.import_module(u)
        for th in THEMES:
            measure(m, th)
