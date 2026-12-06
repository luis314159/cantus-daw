"""r45:roll — the technique marks' contrast measured on the design sheet's shots (ADR 0170).

    $CANTUS_PY -I tools/roll/contrast.py docs/round45/roll [--min 3.0]

For each `roll-*.png`: the technique lane (the band under the velocity lane, from its title's
row to the bottom) is cut out; its background is the most common colour; every mark is a
connected component of pixels that differ from it; a mark's body is the 90th percentile of its
pixels' contrast with the background (WCAG 2 contrast; the antialiased rim is lower, the body
is what is read). Prints each shot's weakest mark and fails (exit 1) when one is under --min.
Needs numpy and Pillow (tools/sound-refs/requirements.txt).
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image


def lum(rgb):
    c = rgb / 255.0
    c = np.where(c <= 0.03928, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 0.2126 * c[..., 0] + 0.7152 * c[..., 1] + 0.0722 * c[..., 2]


def contrast(l1, l2):
    hi, lo = np.maximum(l1, l2), np.minimum(l1, l2)
    return (hi + 0.05) / (lo + 0.05)


def components(mask):
    """4-connected components of a boolean mask, as lists of (y, x)."""
    seen = np.zeros_like(mask, dtype=bool)
    out = []
    h, w = mask.shape
    for y0, x0 in zip(*np.nonzero(mask)):
        if seen[y0, x0]:
            continue
        stack, comp = [(y0, x0)], []
        seen[y0, x0] = True
        while stack:
            y, x = stack.pop()
            comp.append((y, x))
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                yy, xx = y + dy, x + dx
                if 0 <= yy < h and 0 <= xx < w and mask[yy, xx] and not seen[yy, xx]:
                    seen[yy, xx] = True
                    stack.append((yy, xx))
        out.append(comp)
    return out


def lane(img):
    """The technique lane: the bottom 9 % of the shot, past the lane's left margin."""
    a = np.asarray(img.convert("RGB")).astype(np.float64)
    h, w, _ = a.shape
    return a[int(h * 0.91) : h - 2, int(w * 0.07) : w - 30]


def main():
    folder = Path(sys.argv[1])
    floor = float(sys.argv[sys.argv.index("--min") + 1]) if "--min" in sys.argv else 3.0
    worst_all = None
    for png in sorted(folder.glob("roll-*.png")):
        a = lane(Image.open(png))
        flat = a.reshape(-1, 3)
        vals, counts = np.unique(flat.astype(np.uint8), axis=0, return_counts=True)
        bg = vals[np.argmax(counts)].astype(np.float64)
        lb = lum(bg[None, None, :])[0, 0]
        cr = contrast(lum(a), lb)
        marks = [c for c in components(cr > 1.3) if len(c) >= 6]
        bodies = [float(np.percentile([cr[y, x] for y, x in c], 90)) for c in marks]
        worst = min(bodies) if bodies else None
        print(f"{png.name}: {len(marks)} marks, weakest {worst:.2f}:1" if worst else f"{png.name}: no marks")
        if worst is not None and (worst_all is None or worst < worst_all[0]):
            worst_all = (worst, png.name)
    if worst_all:
        print(f"weakest of all: {worst_all[0]:.2f}:1 ({worst_all[1]})")
        if worst_all[0] < floor:
            sys.exit(1)


if __name__ == "__main__":
    main()
