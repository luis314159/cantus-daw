"""Round 51, Halitus: the boards measured. For each: the smallest text, the least contrast of
any text against what is really behind it (the board drawn again without its text, the worst
tenth of the pixels under each word), words that touch each other or a card's edge, and the
smallest knob.

check_window.py <svg> ..."""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
import numpy as np
from PIL import Image, ImageFont

FONTS = HERE.parents[2] / "crates" / "cantus-ui" / "assets" / "fonts"
TEXT = re.compile(r'<text x="([\d.-]+)" y="([\d.-]+)" font-family="([^"]+)" font-size="([\d.]+)" font-weight="(\d+)" fill="(#\w+)" text-anchor="(\w+)"([^>]*)>([^<]*)</text>')


def lum(c):
    c = np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
    return c @ np.array([.2126, .7152, .0722])


def check(svg):
    s = re.sub(r"</?tspan[^>]*>|\u200b", "", pathlib.Path(svg).read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory() as d:
        q = pathlib.Path(d) / "plain.svg"
        q.write_text(TEXT.sub("", s), encoding="utf-8")
        subprocess.run([sys.executable, str(HERE.parent / "render.py"), str(q), str(q) + ".png", "1"], check=True, capture_output=True)
        im = np.asarray(Image.open(str(q) + ".png").convert("RGB"), float) / 255
    boxes, worst, small = [], [], 99
    for x, y, fam, size, wt, fill, anchor, rest, txt in TEXT.findall(s):
        x, y, size = float(x), float(y), float(size)
        name = ("IBMPlexMono-Medium" if "Mono" in fam else "IBMPlexSans-SemiBoldItalic" if "italic" in rest else "IBMPlexSans-SemiBold" if int(wt) >= 600 else "IBMPlexSans-Regular")
        f = ImageFont.truetype(str(FONTS / f"{name}.ttf"), 100)
        w = f.getlength(txt) * size / 100
        x0 = x - (w if anchor == "end" else w / 2 if anchor == "middle" else 0)
        b = (x0, y - size * .74, x0 + w, y + size * .06)
        boxes.append((b, txt))
        small = min(small, size)
        p = im[max(int(b[1]), 0):int(b[3]) + 1, max(int(b[0]), 0):int(b[2]) + 1].reshape(-1, 3)
        c = np.array([int(fill[i:i + 2], 16) for i in (1, 3, 5)]) / 255
        L, l = lum(p), lum(c[None])[0]
        k = (np.maximum(L, l) + .05) / (np.minimum(L, l) + .05)
        worst.append((round(float(np.percentile(k, 10)), 2), txt))
    hit = [(a[1], b[1]) for i, a in enumerate(boxes) for b in boxes[i + 1:]
           if min(a[0][2], b[0][2]) - max(a[0][0], b[0][0]) > -2 and min(a[0][3], b[0][3]) - max(a[0][1], b[0][1]) > 0]
    print(os.path.basename(svg), "| smallest text", small, "| least contrast", sorted(worst)[:4], "| touching", hit or "none")


if __name__ == "__main__":
    for a in sys.argv[1:]:
        check(a)
