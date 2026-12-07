"""Round 46, `clip-make`: the built *Make…* panel beside its mock-up, in one picture, for the
owner's and the integrator's eyes.

Usage:
    python tools/clip_make/compare.py <built.png> <mock.png> <out.png> [--zoom 1.25]

`built.png` is a whole-window shot from `shoot_clip_make … panel` (the panel at its default
size, centred: `views::clip_make_panel::SIZE`); `mock.png` the mock-up's panel alone
(`make-panel-only-*.png`). The built panel is cropped from the window (with a margin) and the
two are laid one above the other at 1:1, each with its caption — no scaling, so what is
compared is what each draws.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(HERE, "..", "..", "crates", "cantus-ui", "assets", "fonts",
                    "BarlowSemiCondensed-SemiBold.ttf")
SIZE = (1150.0, 660.0)  # the panel's default size, points (clip_make_panel::SIZE)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(args) != 3:
        print(__doc__)
        sys.exit(2)
    zoom = 1.25
    if "--zoom" in sys.argv:
        zoom = float(sys.argv[sys.argv.index("--zoom") + 1])
    built, mock, out = args
    b = Image.open(built).convert("RGB")
    m = Image.open(mock).convert("RGB")
    w, h = SIZE[0] * zoom, SIZE[1] * zoom
    x0 = (b.width - w) / 2 - 12
    y0 = (b.height - h) / 2 - 12
    crop = b.crop((int(max(0, x0)), int(max(0, y0)), int(min(b.width, x0 + w + 24)),
                   int(min(b.height, y0 + h + 24))))
    cap = 56
    width = max(crop.width, m.width) + 40
    sheet = Image.new("RGB", (width, cap * 2 + crop.height + m.height + 40), (24, 27, 32))
    d = ImageDraw.Draw(sheet)
    f = ImageFont.truetype(FONT, 30)
    d.text((20, 12), "Construido (la app, render real)", font=f, fill=(225, 230, 236))
    sheet.paste(crop, (20, cap))
    y = cap + crop.height + 20
    d.text((20, y + 12), "Maqueta (lo que el dueño aprobó mirar)", font=f, fill=(225, 230, 236))
    sheet.paste(m, (20, y + cap))
    sheet.save(out)
    print("wrote", out)


if __name__ == "__main__":
    main()
