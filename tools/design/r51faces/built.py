"""Round 51: each face as built beside the board it was built from.

    python built.py <shots-dir> <unit> [<unit> …] [--extra <tag> …]

For each unit, one sheet `docs/round51/faces/built/<unit>.jpg`: a row per theme (Slate, Paper,
Night), the approved board on the left and the app's shot at 100 % on the right, both at the
same width; then the 200 % shot of Slate cropped to its top-left quarter (the detail at the
size a HiDPI screen shows it); then any `--extra` shots (`<unit>-slate-100-<tag>.png`, e.g.
the Sync note values `dotted` and `triplet`). The shots are `shoot_skins`'s
(`cargo run -p cantus-ui --example shoot_skins -- <dir> <unit>` and again with `--night`).
"""
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
BOARDS = HERE.parents[2] / "docs" / "round51" / "faces"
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


def main():
    args = sys.argv[1:]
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
