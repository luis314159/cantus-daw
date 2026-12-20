"""Round 51 design: the hands' shape as the eye sees it (pass 7; the coordinator: «compare the
SHAPE»). For each reference photo's hand and our render from the photo's camera, the
detector's 21 landmarks (`hands.py detect`), aligned in 2-D by a similarity (Procrustes:
scale, turn, shift; no mirror), and the mean landmark error as a share of the photo's
wrist-to-middle-knuckle length.

    python -I shape.py <photos.json> <ours.json> <out.json> 26:h26:upper 36:h36:lower ...
        `ours.json` from `hands.py detect` over our close-ups; also our rig's own landmarks
        projected (`match.py` writes them beside each close-up as <name>.json) when the
        detector misses or misreads ours.
    python -I shape.py draw <out.json> <photos dir> <close-ups dir> <out.png>
        per pair: the photo's crop with both sets drawn (the photo's white, ours aligned onto
        it gold), and our render's crop with its own.
"""
import json
import os
import sys

import numpy as np

BONES = [(0, 1), (1, 2), (2, 3), (3, 4), (0, 5), (5, 6), (6, 7), (7, 8), (5, 9), (9, 10), (10, 11),
         (11, 12), (9, 13), (13, 14), (14, 15), (15, 16), (13, 17), (0, 17), (17, 18), (18, 19),
         (19, 20)]


def procrustes(A, B):
    """B aligned onto A by the similarity that minimises the squared distances: (B', s, R, t)."""
    ca, cb = A.mean(0), B.mean(0)
    a, b = A - ca, B - cb
    U, S, Vt = np.linalg.svd(b.T @ a)
    d = np.sign(np.linalg.det(U @ Vt))
    D = np.diag([1.0, d])
    R = U @ D @ Vt
    s = (S * np.diag(D)).sum() / (b ** 2).sum()
    return b @ R * s + ca, s, R, ca - cb @ R * s


def err(A, B):
    """Mean landmark distance after the alignment, over the wrist -> middle MCP length of A."""
    Bp = procrustes(A, B)[0]
    L = np.linalg.norm(A[9] - A[0])
    per = np.linalg.norm(A - Bp, axis=1) / L
    return float(per.mean()), per, Bp


def _hand(d, name, side):
    hs = [h for h in d.get(name, {}).get("hands", []) if h.get("side") == side]
    return np.array(hs[0]["px"], float)[:, :2] if hs else None


def compare(photos, ours, out, pairs, close_dir=None):
    P = json.load(open(photos, encoding="utf-8"))
    O = json.load(open(ours, encoding="utf-8"))
    res = {}
    for pr in pairs:
        ph, nm, side = pr.split(":")
        A = _hand(P, ph, side)
        B = _hand(O, nm, side)
        row = dict(photo=ph, ours=nm, side=side)
        if A is not None and B is not None:
            e, per, _ = err(A, B)
            row["detector"] = e
            row["per"] = per.tolist()
        if A is not None and close_dir and os.path.exists(os.path.join(close_dir, nm + ".json")):
            rig = np.array(json.load(open(os.path.join(close_dir, nm + ".json")))["landmarks"], float)
            row["rig"] = err(A, rig)[0]
        res[nm] = row
        print("%-4s %-4s %-5s detector %s  rig %s" % (
            ph, nm, side, "%.1f %%" % (100 * row["detector"]) if "detector" in row else "  -  ",
            "%.1f %%" % (100 * row["rig"]) if "rig" in row else "-"))
    json.dump(res, open(out, "w"), indent=1)


def draw(out_json, photos_json, ours_json, photo_dir, close_dir, png, size=420):
    from PIL import Image, ImageDraw
    R = json.load(open(out_json))
    P = json.load(open(photos_json, encoding="utf-8"))
    O = json.load(open(ours_json, encoding="utf-8"))
    tiles = []
    for nm, row in R.items():
        A = _hand(P, row["photo"], row["side"])
        B = _hand(O, nm, row["side"])
        if B is None:
            B = np.array(json.load(open(os.path.join(close_dir, nm + ".json")))["landmarks"], float)
        Bp = procrustes(A, B)[0]
        im = Image.open(os.path.join(photo_dir, row["photo"] + ".jpg")).convert("RGB")
        x0, y0 = A.min(0)
        x1, y1 = A.max(0)
        h = max(x1 - x0, y1 - y0) * 0.75
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        box = (cx - h, cy - h, cx + h, cy + h)
        k = size / (2 * h)
        t = im.crop(tuple(int(v) for v in box)).resize((size, size))
        d = ImageDraw.Draw(t)

        def pt(p):
            return ((p[0] - box[0]) * k, (p[1] - box[1]) * k)
        for pts, col, w in ((A, (255, 255, 255), 3), (Bp, (232, 184, 74), 3)):
            for a, b in BONES:
                d.line([pt(pts[a]), pt(pts[b])], fill=col, width=w)
            for p in pts:
                q = pt(p)
                d.ellipse([q[0] - 4, q[1] - 4, q[0] + 4, q[1] + 4], fill=col)
        tiles.append(t)
    o = Image.new("RGB", (size * len(tiles), size))
    for i, t in enumerate(tiles):
        o.paste(t, (size * i, 0))
    o.save(png)
    print(png)


if __name__ == "__main__":
    if sys.argv[1] == "draw":
        draw(*sys.argv[2:8])
    else:
        close = os.environ.get("SHAPE_CLOSE")
        compare(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:], close)
