"""Shared plumbing for round 51's face mock-ups: today's shots, the shell, the sheets.

Today's pictures come from `shoot_skins --quick --drawn` (Slate Lapis, 100 %) and the full
run (100 % and 200 %); set R51_SHOTS to that folder. Every mock keeps the unit's real
shell (header and footer, taken from its 200 % shot, halved) and redraws the body only.
"""
import os
import pathlib

from PIL import Image, ImageDraw, ImageFont

from svgkit import Svg, SANS, COND, MONO

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "docs" / "round51" / "faces"
SHOTS = pathlib.Path(os.environ.get("R51_SHOTS", ROOT / "target" / "shots" / "r51faces"))
WORK = pathlib.Path(os.environ.get("R51_WORK", OUT / "_work"))
FONT = ROOT / "crates" / "cantus-ui" / "assets" / "fonts"


def today(unit, theme="slate", scale=100):
    return SHOTS / f"{unit}-{theme}-{scale}.png"


def shell_parts(unit, header_h=38, footer_h=24, theme="slate"):
    """The unit's real header and footer, from its 200 % shot in `theme`, halved (LANCZOS)."""
    big = Image.open(today(unit, theme, 200)).convert("RGB")
    w, h = big.size[0] // 2, big.size[1] // 2
    im = big.resize((w, h), Image.LANCZOS)
    WORK.mkdir(parents=True, exist_ok=True)
    tag = "" if theme == "slate" else f"-{theme}"
    hp = WORK / f"{unit}{tag}-header.png"
    fp = WORK / f"{unit}{tag}-footer.png"
    im.crop((0, 0, w, header_h)).save(hp)
    im.crop((0, h - footer_h, w, h)).save(fp)
    return (w, h), hp, fp


def frame(unit, deck, header_h=38, footer_h=24, theme="slate"):
    """A new Svg the size of the unit's window, the deck painted, the real shell laid."""
    (w, h), hp, fp = shell_parts(unit, header_h, footer_h, theme)
    s = Svg(w, h, deck)
    s.image(0, 0, w, header_h, hp)
    s.image(0, h - footer_h, w, footer_h, fp)
    return s


def font(size, face="IBMPlexSans-SemiBold.ttf"):
    return ImageFont.truetype(str(FONT / face), size)


def sheet(unit, title, panels, out, note=None):
    """Today | A | B | C side by side at their own pixels, a caption over each."""
    ims = [Image.open(p).convert("RGB") for _, p in panels]
    w = max(i.width for i in ims)
    h = max(i.height for i in ims)
    gap, top, pad = 24, 96, 24
    W = pad * 2 + len(ims) * w + (len(ims) - 1) * gap
    H = top + h + pad + (28 if note else 0)
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((pad, 16), title, fill=(20, 24, 30), font=font(26))
    for k, ((cap, _), im) in enumerate(zip(panels, ims)):
        x = pad + k * (w + gap)
        rec = "★" in cap
        cap = cap.replace(" ★", "").replace("★", "") + ("  ·  recomendada" if rec else "")
        d.rectangle([x, top - 30, x + w, top - 4], fill=(32, 140, 84) if rec else (52, 58, 68))
        d.text((x + 10, top - 28), cap, fill=(255, 255, 255), font=font(18))
        S.paste(im, (x, top))
    if note:
        d.text((pad, top + h + 8), note, fill=(60, 66, 76), font=font(16, "IBMPlexSans-Regular.ttf"))
    S.save(out, quality=92)
    return out


def detail(src, box, k, out):
    """An enlarged detail: with k = 2 the mock's SVG (beside its PNG in WORK, same stem) is
    rendered again at 2× and cropped, so the detail is sharp, not upscaled."""
    import subprocess
    import sys
    src = pathlib.Path(src)
    svg = WORK / (src.stem + ".svg")
    if k == 2 and svg.exists():
        big = WORK / (src.stem + "@2x.png")
        if not big.exists() or big.stat().st_mtime < svg.stat().st_mtime:
            subprocess.run([sys.executable, str(ROOT / "tools" / "design" / "render.py"), str(svg), str(big), "2"],
                           check=True, capture_output=True)
        im = Image.open(big).convert("RGB").crop(tuple(v * 2 for v in box))
    else:
        im = Image.open(src).convert("RGB").crop(box)
        im = im.resize((im.width * k, im.height * k), Image.LANCZOS)
    im.save(out)
    return out


def details_sheet(title, items, out):
    """Several enlarged details in a row, each with its caption."""
    ims = [Image.open(p).convert("RGB") for _, p in items]
    gap, top, pad = 20, 84, 20
    W = pad * 2 + sum(i.width for i in ims) + gap * (len(ims) - 1)
    H = top + max(i.height for i in ims) + pad
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((pad, 14), title, fill=(20, 24, 30), font=font(22))
    x = pad
    for (cap, _), im in zip(items, ims):
        d.text((x, top - 26), cap, fill=(52, 58, 68), font=font(16))
        S.paste(im, (x, top))
        x += im.width + gap
    S.save(out, quality=92)
    return out


def grid_sheet(title, rows, out, note=None):
    """The polish sheet: rows of panels (each row a label and its captioned pictures), every
    picture at its own pixels. A caption with «pulida» is marked green."""
    ims = [[Image.open(p).convert("RGB") for _, p in panels] for _, panels in rows]
    w = max(i.width for r in ims for i in r)
    h = max(i.height for r in ims for i in r)
    ncol = max(len(r) for r in ims)
    gap, top, pad, lab, rgap = 24, 70, 24, 60, 30
    W = pad * 2 + ncol * w + (ncol - 1) * gap
    H = top + len(rows) * (lab + h + rgap) + (30 if note else 0)
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((pad, 16), title, fill=(20, 24, 30), font=font(26))
    y = top
    for (rlab, panels), rims in zip(rows, ims):
        d.text((pad, y), rlab, fill=(20, 24, 30), font=font(17))
        for k, ((cap, _), im) in enumerate(zip(panels, rims)):
            x = pad + k * (w + gap)
            good = "pulida" in cap
            d.rectangle([x, y + lab - 30, x + w, y + lab - 4], fill=(32, 140, 84) if good else (52, 58, 68))
            d.text((x + 10, y + lab - 28), cap, fill=(255, 255, 255), font=font(18))
            S.paste(im, (x, y + lab))
        y += lab + h + rgap
    if note:
        d.text((pad, y - 6), note, fill=(60, 66, 76), font=font(16, "IBMPlexSans-Regular.ttf"))
    S.save(out, quality=90)
    return out


def polish_rows(unit, polished):
    """The rows the coordinator asked for: today | approved A | polished A (Slate), then
    today | polished A in Paper, then in Night. `polished` maps theme → PNG."""
    appr = OUT / f"{unit}-A-aprobada.png"
    return [
        ("Slate Lapis (tema por defecto)", [("Hoy", today(unit)), ("A aprobada (19/12)", appr),
                                            ("A pulida", polished["slate"])]),
        ("Paper (claro)", [("Hoy, Paper", today(unit, "paper")), ("A pulida, Paper", polished["paper"])]),
        ("Night (oscuro)", [("Hoy, Night", today(unit, "night")), ("A pulida, Night", polished["night"])]),
    ]
