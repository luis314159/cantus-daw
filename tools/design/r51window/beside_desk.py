"""Round 51, desk: each approved board beside the app's shot of it, board above, app below.

    python tools/design/r51window/beside_desk.py <shots dir> <out dir>

`<shots dir>` holds the shooters' PNGs (`shoot_desk`, `shoot_arrange48`, at 100 % and, under
`x2/`, at 200 %); the boards are read from `docs/round51/window/`. Writes
`desk-<screen>-<look>.png` (and `desk-mixer-2x-<look>.png`) into `<out dir>`.
"""
import os
import sys

from PIL import Image, ImageDraw

BOARDS = os.path.join(os.path.dirname(__file__), "..", "..", "..", "docs", "round51", "window")
LOOKS = ("calm", "night", "paper")

# screen: (board file, board crop, app file, app crop) — crops as (left, top, right, bottom)
SCREENS = {
    "mixer-wide": ("mezclador-A-{l}.png", (20, 95, 1370, 1055), "mixer-wide-{l}-es.png", (0, 95, 1350, 1060)),
    "mixer-compact": ("mezclador-compacto-{l}.png", (20, 98, 1336, 572), "board51-window-playing-{l}-es.png", (0, 535, 1640, 1060)),
    "arrangement": ("arreglo-A-{l}.png", (20, 96, 1510, 584), "board51-playing-{l}-es.png", (0, 0, 856, 560)),
    "rack": ("rack-A-{l}.png", (20, 62, 712, 410), "rack-{l}-es.png", (0, 95, 1640, 725)),
}


def label(im, text):
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 8 * len(text) + 12, 18), fill=(0, 0, 0))
    d.text((6, 3), text, fill=(255, 255, 255))


def stack(a, b, la, lb):
    w = max(a.width, b.width)
    out = Image.new("RGB", (w, a.height + b.height + 8), (40, 40, 40))
    out.paste(a, (0, 0))
    out.paste(b, (0, a.height + 8))
    label(out, la)
    lab = out.crop((0, a.height + 8, w, a.height + 8 + b.height))
    label(lab, lb)
    out.paste(lab, (0, a.height + 8))
    return out


def main():
    shots, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    for name, (bf, bc, af, ac) in SCREENS.items():
        for l in LOOKS:
            bp, ap = os.path.join(BOARDS, bf.format(l=l)), os.path.join(shots, af.format(l=l))
            if not (os.path.exists(bp) and os.path.exists(ap)):
                continue
            board = Image.open(bp).convert("RGB").crop(bc)
            app = Image.open(ap).convert("RGB").crop(ac)
            stack(board, app, f"board {l}", f"app {l} 100 %").save(os.path.join(out, f"desk-{name}-{l}.png"))
    # 200 %: the A strips 4-8 of the 2x sheet beside the app's at 200 %.
    sheet = os.path.join(BOARDS, "mezclador-hoy-vs-A-2x.png")
    for l in LOOKS:
        ap = os.path.join(shots, "x2", f"mixer-wide-{l}-es.png")
        if os.path.exists(ap) and os.path.exists(sheet):
            board = Image.open(sheet).convert("RGB")
            board = board.crop((board.width // 2 + 20, 0, board.width, board.height))
            app = Image.open(ap).convert("RGB")
            # strips 4-8 at 200 %: the master (93 + 8) and three strips of 62 before them.
            x0 = (8 + 93 + 6 + 3 * 62) * 2
            app = app.crop((x0, 95 * 2, x0 + 5 * 62 * 2, 1060 * 2))
            stack(board, app, "board A 2x (calm)", f"app {l} 200 %").save(os.path.join(out, f"desk-mixer-2x-{l}.png"))


if __name__ == "__main__":
    main()
