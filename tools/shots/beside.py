#!/usr/bin/env python3
"""A design board beside the app's own shot (round 48's gate: the design is the specification).

    python tools/shots/beside.py <board.png> <shot.png> <out.png> [--crop=x,y,w,h] [--shot=x,y]
                                 [--x=N]

Puts the board on the left and the shot on the right at their own pixels (`--x=2` doubles
them, nearest), the same crop of both — the shot's from `--shot`'s corner where its place in the shot is
another — and prints how many pixels of the overlap differ by more than 12 levels in a
channel. Needs Pillow.
"""
import sys

from PIL import Image, ImageChops


def main(argv):
    opts = dict(a[2:].split("=", 1) for a in argv if a.startswith("--"))
    board, shot, out = [a for a in argv if not a.startswith("--")]
    a, b = (Image.open(p).convert("RGB") for p in (board, shot))
    if "shot" in opts and "crop" in opts:
        x, y, cw, ch = (int(v) for v in opts.pop("crop").split(","))
        sx, sy = (int(v) for v in opts["shot"].split(","))
        a = a.crop((x, y, x + cw, y + ch))
        b = b.crop((sx, sy, sx + cw, sy + ch))
    w, h = min(a.width, b.width), min(a.height, b.height)
    diff = ImageChops.difference(a.crop((0, 0, w, h)), b.crop((0, 0, w, h)))
    r, g, bl = diff.split()
    worst = ImageChops.lighter(ImageChops.lighter(r, g), bl)
    moved = sum(worst.histogram()[13:])
    print(f"{moved / (w * h):.1%} of {w} x {h} differ: {shot}")
    if "crop" in opts:
        x, y, cw, ch = (int(v) for v in opts["crop"].split(","))
        a, b = (i.crop((x, y, x + cw, y + ch)) for i in (a, b))
    k = int(opts.get("x", "1"))
    if k > 1:
        a, b = (i.resize((i.width * k, i.height * k), Image.NEAREST) for i in (a, b))
    gap = 12
    sheet = Image.new("RGB", (a.width + gap + b.width, max(a.height, b.height)), (128, 128, 128))
    sheet.paste(a, (0, 0))
    sheet.paste(b, (a.width + gap, 0))
    sheet.save(out)


if __name__ == "__main__":
    if len([a for a in sys.argv[1:] if not a.startswith("--")]) != 3:
        sys.exit(__doc__)
    main(sys.argv[1:])
