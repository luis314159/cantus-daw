"""Shared plumbing for round 51's second batch of face mock-ups (design only, no Rust):
Aula, Anulus, Translatio, Phasis, Delay, Speculum, Discrimen, Nitor.

The way is the first batch's (tools/design/r51faces, read-only here): today's pictures come
from `shoot_skins --drawn` (Slate and Paper, 100 % and 200 %) and `--drawn --night` (Night);
set R51F2_SHOTS to that folder. Every board keeps the unit's real shell — header and footer,
taken from its 200 % shot in the same theme, halved — and redraws the body at the window's
own size. Boards are SVG (the kit can paint every element) rendered by Edge with the app's
fonts (tools/design/render.py).

Files: boards and sheets in docs/round51/faces2/, the SVGs and 2× renders in R51F2_WORK.
"""
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r51faces"))  # svgkit (read-only import)

from PIL import Image, ImageDraw, ImageFont  # noqa: E402

from svgkit import Svg  # noqa: E402

ROOT = HERE.parents[2]
OUT = ROOT / "docs" / "round51" / "faces2"
_SCR = pathlib.Path(os.environ.get("TEMP", "C:/Windows/Temp"))
SHOTS = pathlib.Path(os.environ.get("R51F2_SHOTS", _SCR / "r51f2-shots"))
WORK = pathlib.Path(os.environ.get("R51F2_WORK", _SCR / "r51f2-work"))
FONT = ROOT / "crates" / "cantus-ui" / "assets" / "fonts"
RENDER = ROOT / "tools" / "design" / "render.py"

# The window of each unit at 100 % (from its shot): width, height.
SIZE = {
    "aula": (1000, 640), "anulus": (1000, 640), "translatio": (1100, 640), "phasis": (1240, 640),
    "delay": (1000, 640), "speculum": (1000, 640), "discrimen": (1000, 640), "nitor": (1320, 690),
}
HEADER, FOOTER = 38, 24
THEMES = ("slate", "paper", "night")


def today(unit, theme="slate", scale=100):
    return SHOTS / f"{unit}-{theme}-{scale}.png"


def shell_parts(unit, theme="slate"):
    """The unit's real header and footer, from its 200 % shot in `theme`, halved (LANCZOS)."""
    big = Image.open(today(unit, theme, 200)).convert("RGB")
    w, h = big.size[0] // 2, big.size[1] // 2
    im = big.resize((w, h), Image.LANCZOS)
    WORK.mkdir(parents=True, exist_ok=True)
    hp = WORK / f"{unit}-{theme}-header.png"
    fp = WORK / f"{unit}-{theme}-footer.png"
    im.crop((0, 0, w, HEADER)).save(hp)
    im.crop((0, h - FOOTER, w, h)).save(fp)
    return (w, h), hp, fp


def frame(unit, deck, theme="slate"):
    """A new Svg the size of the unit's window, the deck painted, the real shell laid."""
    (w, h), hp, fp = shell_parts(unit, theme)
    s = Svg(w, h, deck)
    s.image(0, 0, w, HEADER, hp)
    s.image(0, h - FOOTER, w, FOOTER, fp)
    return s


def save(s, unit, tag):
    """Writes WORK/<unit>-<tag>.svg and renders OUT/<unit>-<tag>.png at 100 %."""
    return s.save(WORK / f"{unit}-{tag}.svg", png_out=OUT / f"{unit}-{tag}.png")


def font(size, face="IBMPlexSans-SemiBold.ttf"):
    return ImageFont.truetype(str(FONT / face), size)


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


def star(d, cx, cy, r, fill=(255, 214, 90)):
    """A five-pointed star drawn as a polygon (IBM Plex has no ★ glyph)."""
    import math
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        rr = r if i % 2 == 0 else r * 0.45
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    d.polygon(pts, fill=fill)


def unit_sheet(unit, title, rows, out, note=None):
    """Rows of captioned pictures, every picture at its own pixels. A caption holding «★» is
    marked green (the pick). JPG."""
    ims = [[Image.open(p).convert("RGB") for _, p in panels] for _, panels in rows]
    w = max(i.width for r in ims for i in r)
    h = max(i.height for r in ims for i in r)
    ncol = max(len(r) for r in ims)
    gap, top, pad, lab, rgap = 24, 70, 24, 60, 30
    W = pad * 2 + ncol * w + (ncol - 1) * gap
    H = top + len(rows) * (lab + h + rgap) + (34 if note else 0)
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((pad, 16), title, fill=(20, 24, 30), font=font(26))
    y = top
    for (rlab, panels), rims in zip(rows, ims):
        d.text((pad, y), rlab, fill=(20, 24, 30), font=font(17))
        for k, ((cap, _), im) in enumerate(zip(panels, rims)):
            x = pad + k * (w + gap)
            pick = "★" in cap
            d.rectangle([x, y + lab - 30, x + w, y + lab - 4], fill=(32, 140, 84) if pick else (52, 58, 68))
            tx = x + 10
            if pick:  # the font has no ★: draw it
                star(d, x + 20, y + lab - 17, 9)
                tx = x + 34
                cap = " ".join(cap.replace("★", "").split())
            d.text((tx, y + lab - 28), cap, fill=(255, 255, 255), font=font(18))
            S.paste(im, (x, y + lab))
        y += lab + h + rgap
    if note:
        d.text((pad, y - 6), note, fill=(60, 66, 76), font=font(16, "IBMPlexSans-Regular.ttf"))
    S.save(out, quality=88)
    return out


def detail_sheet(title, items, out):
    """Several 200 % details (PIL images) in a row, each with its caption. JPG."""
    gap, top, pad = 20, 84, 20
    W = pad * 2 + sum(i.width for _, i in items) + gap * (len(items) - 1)
    H = top + max(i.height for _, i in items) + pad
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((pad, 14), title, fill=(20, 24, 30), font=font(22))
    x = pad
    for cap, im in items:
        d.text((x, top - 26), cap, fill=(52, 58, 68), font=font(16))
        S.paste(im, (x, top))
        x += im.width + gap
    S.save(out, quality=88)
    return out


def standard_sheets(unit, name_es, pick, other, dirs, details, note=None):
    """The unit's two sheets, as the brief asks:
    <unit>-sheet.jpg — Slate: today | A | B (the pick marked ★); Paper: today | pick;
    Night: today | pick. <unit>-200.jpg — crops of the pick's 2× renders.
    `dirs` maps "A"/"B" to its title (e.g. «Placa de la sala»); `details` is a list of
    (theme, box, caption)."""
    cap = lambda k: f"{k} {dirs[k]}" + (" ★ recomendada" if k == pick else "")
    rows = [
        ("Slate Lapis (tema por defecto), 100 %", [("Hoy", today(unit)), (cap("A"), OUT / f"{unit}-A.png"),
                                                  (cap("B"), OUT / f"{unit}-B.png")]),
        ("Paper (claro), 100 %", [("Hoy, Paper", today(unit, "paper")),
                                  (f"{pick} ★ en Paper", OUT / f"{unit}-{pick}-paper.png")]),
        ("Night (oscuro), 100 %", [("Hoy, Night", today(unit, "night")),
                                   (f"{pick} ★ en Night", OUT / f"{unit}-{pick}-night.png")]),
    ]
    unit_sheet(unit, f"{name_es} — hoy y dos direcciones", rows, OUT / f"{unit}-sheet.jpg", note)
    items = []
    for theme, box, c in details:
        tag = pick if theme == "slate" else f"{pick}-{theme}"
        items.append((c, crop2x(unit, tag, box)))
    detail_sheet(f"{name_es} — {pick} al 200 % (render vectorial a 2×)", items, OUT / f"{unit}-200.jpg")


def data_open(s):
    """Opens the group measure2 treats as drawn data (curves, bars, bursts — not grids or axes)."""
    s.raw('<g data-role="data">')


def data_close(s):
    s.raw("</g>")
