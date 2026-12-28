"""Round 51, second batch: put fresh shots into a built sheet's first four rows.

    python tools/design/r51faces2/repatch.py <shots-dir> <unit> [<unit> …]

`built.py` (tools/design/r51faces) lays a sheet as rows of the board (left) and the shot
(right), then a 200 % detail, then the extra states each builder shot with `--set`/`--tag`.
After a change shared by every face (the shots' window placed at the canvas's corner; the
palettes' room taken from the installed theme) the first rows are re-made from new
`shoot_skins --drawn` / `--drawn --night` shots and pasted where the old ones were; the
extra rows (states only their builder shot) are kept as they were. The geometry is
built.py's: PAD 24, a 44-point title, each row a 32-point label then the images at W 1000.
"""
import os
import pathlib
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
# R51_BOARDS names another batch's boards folder (docs/round51/facesN), as built.py's does.
OUT = pathlib.Path(os.environ.get("R51_BOARDS", HERE.parents[2] / "docs" / "round51" / "faces2")) / "built"
BOARDS = OUT.parent
W, PAD = 1000, 24


def fit(img, width):
    h = round(img.height * width / img.width)
    return img.convert("RGB").resize((width, h), Image.LANCZOS)


def patch(shots, unit):
    sheet = Image.open(OUT / f"{unit}.jpg").convert("RGB")
    y = PAD + 44
    names = {"slate": f"{unit}-A.png", "paper": f"{unit}-A-paper.png", "night": f"{unit}-A-night.png"}
    for theme in ("slate", "paper", "night"):
        board = fit(Image.open(BOARDS / names[theme]), W)
        shot = fit(Image.open(shots / f"{unit}-{theme}-100.png"), W)
        y += PAD + 32
        sheet.paste(shot, (PAD * 2 + W, y))
        y += max(board.height, shot.height)
    big = Image.open(shots / f"{unit}-slate-200.png")
    crop = fit(big.crop((0, 0, big.width // 2, big.height // 2)), W)
    y += PAD + 32
    sheet.paste(crop, (PAD, y))
    sheet.save(OUT / f"{unit}.jpg", quality=88)
    print(OUT / f"{unit}.jpg")


if __name__ == "__main__":
    for u in sys.argv[2:]:
        patch(pathlib.Path(sys.argv[1]), u)
