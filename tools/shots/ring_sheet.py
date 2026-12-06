#!/usr/bin/env python3
"""The light themes' ring of light, as it was and crisp, side by side (round 45, `polish`;
BACKLOG §6l.G item 45; ADR 0175 §4): one row per theme, a crop of the mixer's knobs from each
look, for the owner to choose.

    for t in slate_lapis_paper violet_paper …; do
      cargo run -p cantus-ui --example shoot_polish -- <dir>/glow  --paper --theme=$t --lang=en --zoom=1.25 mixer
      cargo run -p cantus-ui --example shoot_polish -- <dir>/crisp --paper --theme=$t --lang=en --zoom=1.25 --ring=crisp mixer
    done
    python tools/shots/ring_sheet.py <dir> <out.png> --box=x0,y0,x1,y1 [--scale=2]

Each crop is shown at `--scale` (nearest neighbour, so the pixels are the screen's).
"""
import os
import re
import sys

from PIL import Image, ImageDraw, ImageFont


def font(size):
    for f in ("C:/Windows/Fonts/segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def main(argv):
    d, out = argv[0], argv[1]
    opts = dict(a[2:].split("=", 1) for a in argv[2:] if a.startswith("--"))
    box = tuple(int(v) for v in opts["box"].split(","))
    scale = int(opts.get("scale", "2"))
    rows = []
    for f in sorted(os.listdir(os.path.join(d, "glow"))):
        m = re.match(r"mixer-paper-(.+)-en-125\.png$", f)
        crisp = os.path.join(d, "crisp", f)
        if m and os.path.exists(crisp):
            rows.append((m.group(1), os.path.join(d, "glow", f), crisp))
    cw, ch = (box[2] - box[0]) * scale, (box[3] - box[1]) * scale
    pad, head, label = 24, 70, 220
    sheet = Image.new("RGB", (label + 2 * cw + 3 * pad, head + len(rows) * (ch + pad) + pad), (24, 26, 30))
    dr = ImageDraw.Draw(sheet)
    big, small = font(26), font(18)
    dr.text((pad, 14), "Ring of light on light themes", fill=(235, 235, 235), font=big)
    dr.text((label + pad, head - 26), "Glow (as it was, the default)", fill=(200, 200, 200), font=small)
    dr.text((label + 2 * pad + cw, head - 26), "Crisp", fill=(200, 200, 200), font=small)
    for i, (name, g, c) in enumerate(rows):
        y = head + i * (ch + pad)
        dr.text((pad, y + ch // 2 - 10), name.replace("_", " "), fill=(220, 220, 220), font=small)
        for j, p in enumerate((g, c)):
            im = Image.open(p).convert("RGB").crop(box).resize((cw, ch), Image.NEAREST)
            sheet.paste(im, (label + pad + j * (cw + pad), y))
    sheet.save(out)
    print(out, len(rows), "themes")


if __name__ == "__main__":
    main(sys.argv[1:])
