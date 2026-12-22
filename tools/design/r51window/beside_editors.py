"""Round 51, the editors builder: each board beside the app's shot of it.

The app's shots come from `cargo run -p cantus-ui --example shoot_editors51 -- <shots>`
(`editors-<screen>-<theme>-<100|200>.png`); the boards are in `docs/round51/window/`. Each
sheet is the board's own crop (the scripts' geometry: `roll51.py`, `insp51.py` variant A,
`browse51.py` A, `extras51.py` W8/W9) on the left or on top and the app's shot beside it, at
100 %, for Calm, Night and Paper; the 200 % shots are copied beside them.

    python tools/design/r51window/beside_editors.py <shots> [<out>]

`<out>` defaults to `docs/round51/window/built/`.
"""
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
BOARDS = ROOT / "docs" / "round51" / "window"

# screen: (board file stem, the board's crop (x, y, w, h), side by side or stacked)
SCREENS = {
    "roll": ("pianoroll-A", (20, 70, 1240, 640), "stack"),
    "inspector": ("inspector-AB", (20, 72, 300, 900), "side"),
    "browser": ("navegador-AB", (20, 72, 300, 1000), "side"),
    "topbar": ("barra-AB", (0, 140, 1920, 44), "stack"),
    "keys": ("peticion-teclado", (0, 50, 520, 470), "side"),
}
TEMPO = ("peticion-tempo", (0, 50, 1240, 300))
PARTS = ["rest", "whole", "d1", "d2", "d3", "num", "den"]
GAP, HEAD = 16, 22
INK, GROUND = (230, 232, 235), (16, 19, 26)


def label(img, x, y, words):
    ImageDraw.Draw(img).text((x, y), words, fill=INK)


def sheet(board, shot, how):
    if how == "side":
        w = board.width + GAP + shot.width
        h = HEAD + max(board.height, shot.height)
        out = Image.new("RGB", (w, h), GROUND)
        out.paste(board, (0, HEAD))
        out.paste(shot, (board.width + GAP, HEAD))
        label(out, 4, 4, "board")
        label(out, board.width + GAP + 4, 4, "built")
    else:
        w = max(board.width, shot.width)
        h = 2 * HEAD + board.height + GAP + shot.height
        out = Image.new("RGB", (w, h), GROUND)
        out.paste(board, (0, HEAD))
        label(out, 4, 4, "board")
        y = HEAD + board.height + GAP
        label(out, 4, y + 4, "built")
        out.paste(shot, (0, y + HEAD))
    return out


def main():
    shots = Path(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else BOARDS / "built"
    out.mkdir(parents=True, exist_ok=True)
    for theme in ("calm", "night", "paper"):
        for screen, (stem, (x, y, w, h), how) in SCREENS.items():
            shot = shots / f"editors-{screen}-{theme}-100.png"
            if not shot.exists():
                print("missing", shot)
                continue
            board = Image.open(BOARDS / f"{stem}-{theme}.png").convert("RGB").crop((x, y, x + w, y + h))
            sheet(board, Image.open(shot).convert("RGB"), how).save(out / f"editors-{screen}-{theme}.png")
            big = shots / f"editors-{screen}-{theme}-200.png"
            if big.exists():
                shutil.copy(big, out / f"editors-{screen}-{theme}-200.png")
        # The tempo: the board's six states over the app's well with the pointer on each part.
        stem, (x, y, w, h) = TEMPO
        board = Image.open(BOARDS / f"{stem}-{theme}.png").convert("RGB").crop((x, y, x + w, y + h))
        wells = [Image.open(shots / f"editors-tempo-{p}-{theme}-100.png").convert("RGB")
                 for p in PARTS if (shots / f"editors-tempo-{p}-{theme}-100.png").exists()]
        if wells:
            ww = sum(i.width for i in wells) + GAP * (len(wells) - 1)
            row = Image.new("RGB", (ww, max(i.height for i in wells)), GROUND)
            cx = 0
            for i in wells:
                row.paste(i, (cx, 0))
                cx += i.width + GAP
            sheet(board, row, "stack").save(out / f"editors-tempo-{theme}.png")
    print("wrote", out)


if __name__ == "__main__":
    main()
