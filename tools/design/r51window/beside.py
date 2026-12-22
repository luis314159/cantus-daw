"""Round 51, the panels builder: an app shot beside its board.

    python tools/design/r51window/beside.py <shots-dir> <out-dir>

For every `panels-<case>-<look>-<pct>-<lang>.png` that `shoot_panels51` wrote (and its
`.png.json` naming the element's rect), cut the element and set it beside the approved board
(`docs/round51/window/<board>-<look>.png`), both at the same height, under a caption:
`<out-dir>/panels-<case>-<look>-<pct>.png`.
"""
import json
import os
import re
import sys

from PIL import Image, ImageDraw

BOARDS = {
    "look": "ajustes-A",
    "logo": "peticion-logo",
    "logo-own": "peticion-logo",
    "matrix": "matriz-A",
    "session": "sesion-A",
    "record": "dialogos-A",
    "mastering": "dialogos-A",
    "menu": "menus-A",
}
HERE = os.path.dirname(os.path.abspath(__file__))
BOARD_DIR = os.path.normpath(os.path.join(HERE, "..", "..", "..", "docs", "round51", "window"))


def main(shots, out):
    os.makedirs(out, exist_ok=True)
    pat = re.compile(r"panels-(.+)-(calm|night|paper)-(\d+)-(en|es)\.png$")
    for name in sorted(os.listdir(shots)):
        m = pat.match(name)
        if not m:
            continue
        case, look, pct, lang = m.groups()
        shot = Image.open(os.path.join(shots, name)).convert("RGB")
        side = os.path.join(shots, name + ".json")
        if os.path.exists(side):
            rects = json.load(open(side))
            if "element" in rects:
                x, y, w, h = rects["element"]
                shot = shot.crop((x, y, x + w, y + h))
        board_name = BOARDS.get(case, "dialogos-A" if case.startswith("dlg-") else None)
        board_path = os.path.join(BOARD_DIR, f"{board_name}-{look}.png")
        board = Image.open(board_path).convert("RGB")
        hgt = max(shot.height, 400)
        def fit(im):
            k = hgt / im.height
            return im.resize((max(1, round(im.width * k)), hgt), Image.LANCZOS)
        a, b = fit(board), (shot if shot.height == hgt else fit(shot))
        pad, cap = 16, 28
        canvas = Image.new("RGB", (a.width + b.width + 3 * pad, hgt + cap + 2 * pad), (24, 26, 32))
        canvas.paste(a, (pad, cap + pad))
        canvas.paste(b, (a.width + 2 * pad, cap + pad))
        d = ImageDraw.Draw(canvas)
        d.text((pad, 8), f"board {board_name}-{look}", fill=(200, 205, 215))
        d.text((a.width + 2 * pad, 8), f"app: {case} · {look} · {pct} % · {lang}", fill=(200, 205, 215))
        dst = os.path.join(out, f"panels-{case}-{look}-{pct}{'' if lang == 'en' else '-' + lang}.png")
        canvas.save(dst)
        print(dst)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
