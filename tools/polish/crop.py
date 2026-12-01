#!/usr/bin/env python3
"""Cut a rectangle out of a picture and enlarge it, for the visual audit (round 43, polish).

    python tools/polish/crop.py <src.png> <out.png> <x> <y> <w> <h> [scale]

The rectangle is in the source's pixels; `scale` (default 2) enlarges it with nearest-neighbour
sampling, so a pixel stays a pixel and no softness is added that the program did not draw.
`python tools/polish/crop.py --pair <a.png> <b.png> <out.png> [label_a label_b]` stacks two
pictures of the same width, one above the other with a label strip, for before and after.
"""
import sys
from PIL import Image, ImageDraw


def crop(src, out, x, y, w, h, scale=2.0):
    im = Image.open(src).convert("RGB")
    box = (int(x), int(y), min(int(x + w), im.width), min(int(y + h), im.height))
    cut = im.crop(box)
    if scale != 1:
        cut = cut.resize((round(cut.width * scale), round(cut.height * scale)), Image.NEAREST)
    cut.save(out)
    print(out, cut.size)


def pair(a, b, out, la="before", lb="after"):
    ia, ib = Image.open(a).convert("RGB"), Image.open(b).convert("RGB")
    band = 22
    w = max(ia.width, ib.width)
    sheet = Image.new("RGB", (w, ia.height + ib.height + 2 * band), (16, 18, 22))
    d = ImageDraw.Draw(sheet)
    d.text((6, 4), la, fill=(230, 230, 230))
    sheet.paste(ia, (0, band))
    d.text((6, band + ia.height + 4), lb, fill=(230, 230, 230))
    sheet.paste(ib, (0, 2 * band + ia.height))
    sheet.save(out)
    print(out, sheet.size)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "--pair":
        pair(*a[1:])
    else:
        crop(a[0], a[1], *[float(v) for v in a[2:]])
