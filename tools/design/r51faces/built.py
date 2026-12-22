"""Round 51: each face as built beside the board it was built from.

    python built.py <shots-dir> <unit> [<unit> …] [--extra <tag> …]
    python built.py --spanish <es-shots-dir> <unit> [<unit> …]

For each unit, one sheet `docs/round51/faces/built/<unit>.jpg`: a row per theme (Slate, Paper,
Night), the approved board on the left and the app's shot at 100 % on the right, both at the
same width; then the 200 % shot of Slate cropped to its top-left quarter (the detail at the
size a HiDPI screen shows it); then any `--extra` shots (`<unit>-slate-100-<tag>.png`, e.g.
the Sync note values `dotted` and `triplet`). The shots are `shoot_skins`'s
(`cargo run -p cantus-ui --example shoot_skins -- <dir> <unit>` and again with `--night`).

`--spanish` (the polish, 20/12): one sheet `built/espanol.jpg`, a row per unit, its Spanish
face at 100 % in Slate beside the same at the smallest window (75 %) in Paper — from
`shoot_skins <dir> --drawn --es --scales 0.75,1,2 <unit…>`.
"""
import os
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
# The boards' folder; the second batch sets R51_BOARDS=docs/round51/faces2 (sheets into its built/).
BOARDS = pathlib.Path(os.environ.get("R51_BOARDS", HERE.parents[2] / "docs" / "round51" / "faces"))
OUT = BOARDS / "built"
W = 1000  # each side's width
PAD = 24
INK = (230, 232, 236)
GROUND = (28, 30, 36)


def font(size):
    for name in ("segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def fit(img, width):
    h = round(img.height * width / img.width)
    return img.convert("RGB").resize((width, h), Image.LANCZOS)


def board(unit, theme):
    name = {"slate": f"{unit}-A.png", "paper": f"{unit}-A-paper.png", "night": f"{unit}-A-night.png"}[theme]
    return Image.open(BOARDS / name)


def sheet(shots, unit, extras):
    rows = []
    for theme in ("slate", "paper", "night"):
        left = fit(board(unit, theme), W)
        right = fit(Image.open(shots / f"{unit}-{theme}-100.png"), W)
        rows.append((f"{theme.capitalize()} — board (left), built at 100 % (right)", [left, right]))
    big = Image.open(shots / f"{unit}-slate-200.png")
    crop = big.crop((0, 0, big.width // 2, big.height // 2))
    rows.append(("Slate at 200 % — the top-left quarter, pixel for pixel", [fit(crop, W)]))
    for tag in extras:
        for theme in ("slate", "paper", "night"):
            path = shots / f"{unit}-{theme}-100-{tag}.png"
            if path.exists():
                # A state the designer drew too (`<unit>-A-<tag>.png`, Slate): beside its board.
                drawn = BOARDS / f"{unit}-A-{tag}.png"
                if theme == "slate" and drawn.exists():
                    rows.append((f"{tag.capitalize()} — board (left), built at 100 % (right)",
                                 [fit(Image.open(drawn), W), fit(Image.open(path), W)]))
                    continue
                rows.append((f"{theme.capitalize()} at 100 % — {tag}", [fit(Image.open(path), W)]))
    # Extras pair up two to a row.
    packed, pending = [], None
    for title, imgs in rows:
        if len(imgs) == 1 and title.endswith(tuple(extras)) and extras:
            if pending is None:
                pending = (title, imgs)
                continue
            packed.append((pending[0] + "   |   " + title, pending[1] + imgs))
            pending = None
        else:
            packed.append((title, imgs))
    if pending:
        packed.append(pending)
    head = font(26)
    label = font(20)
    width = PAD * 3 + W * 2
    height = PAD + 44 + sum(PAD + 32 + max(i.height for i in imgs) for _, imgs in packed) + PAD
    out = Image.new("RGB", (width, height), GROUND)
    d = ImageDraw.Draw(out)
    d.text((PAD, PAD), f"{unit.capitalize()} — the approved board beside the face as built", font=head, fill=INK)
    y = PAD + 44
    for title, imgs in packed:
        y += PAD
        d.text((PAD, y), title, font=label, fill=INK)
        y += 32
        x = PAD
        for img in imgs:
            out.paste(img, (x, y))
            x += W + PAD
        y += max(i.height for i in imgs)
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{unit}.jpg"
    out.save(path, quality=88)
    print(path)


def spanish(shots, units):
    head = font(26)
    label = font(20)
    rows = []
    for unit in units:
        left = fit(Image.open(shots / f"{unit}-slate-100.png"), W)
        right = Image.open(shots / f"{unit}-paper-75.png").convert("RGB")
        rows.append((f"{unit.capitalize()} — Slate at 100 % (left), Paper at 75 %, the smallest window (right, pixel for pixel)", [left, right]))
    width = PAD * 3 + W * 2
    height = PAD + 44 + sum(PAD + 32 + max(i.height for i in imgs) for _, imgs in rows) + PAD
    out = Image.new("RGB", (width, height), GROUND)
    d = ImageDraw.Draw(out)
    d.text((PAD, PAD), "The five faces in Spanish", font=head, fill=INK)
    y = PAD + 44
    for title, imgs in rows:
        y += PAD
        d.text((PAD, y), title, font=label, fill=INK)
        y += 32
        x = PAD
        for img in imgs:
            out.paste(img, (x, y))
            x += W + PAD
        y += max(i.height for i in imgs)
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "espanol.jpg"
    out.save(path, quality=88)
    print(path)


def main():
    args = sys.argv[1:]
    if args and args[0] == "--spanish":
        spanish(pathlib.Path(args[1]), args[2:])
        return
    extras = []
    if "--extra" in args:
        i = args.index("--extra")
        extras = args[i + 1:]
        args = args[:i]
    shots = pathlib.Path(args[0])
    for unit in args[1:]:
        sheet(shots, unit, extras)


if __name__ == "__main__":
    main()
