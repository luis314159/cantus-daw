"""Hand pose gate: MediaPipe hand landmarks -> per-joint angles, photos vs renders.

Round 51 (the owner, 2026-12-19: «Las manos siguen viéndose muy raras. Fíjate bien.»).
We stop eyeballing hands: a landmark detector measures the reference photos and our renders
the same way, and every joint of ours must sit inside the photos' spread.

Runs in a venv with mediapipe (>= 0.10, the Tasks API), numpy and pillow, and the model
`hand_landmarker.task` (https://storage.googleapis.com/mediapipe-models/hand_landmarker/
hand_landmarker/float16/latest/hand_landmarker.task). Photos are outside files: run with -I.

    python -I hands.py detect <model> <out.json> <spec.json>
        spec: {"name": {"image": path, "crops": [[x0,y0,x1,y1,"upper"|"lower"|"auto"], ...]}}
        every crop is upscaled to ~512 px and searched for hands; "auto" names a hand by its
        height in the image (the upper hand on a sax is the player's left).
    python -I hands.py table <out.json> [<other.json> ...]
        prints the per-joint medians and spreads per hand (upper/lower), and, for more files,
        each one's difference from the first, flagging joints outside the first's spread.
    python hands.py rig <out.json> woman:alto:D4 [man:tenor:G4 ...]
        the rig's own angles (no detector: the posed joints themselves), as a table column.
    python -I hands.py gate <photos.json> <before.json> <after.json> <gate.json>
        the gate: per hand and joint, the photos' median and range, and the median of the
        detector's readings over our renders before and after; prints the joints outside.
    python -I hands.py draw <out.json> <dir>
        writes each crop with its landmarks drawn, to check what was measured.

Angles (degrees, from the 3-D world landmarks):
    mcp/pip/dip_<finger>  flexion: the angle between successive bones (wrist->MCP is the
                          metacarpal), 0 = straight.
    abd_<a>_<b>           abduction: the angle between the proximal phalanges of neighbours,
                          in the palm's plane.
    th_mcp, th_ip         thumb flexion; th_open the angle of the thumb's metacarpal from the
                          index's; th_reach the thumb tip's distance to the index MCP in palm
                          lengths (wrist -> middle MCP).
"""
import json
import os
import sys

import numpy as np

FINGERS = {"index": (5, 6, 7, 8), "middle": (9, 10, 11, 12), "ring": (13, 14, 15, 16),
           "pinky": (17, 18, 19, 20)}
NEIGH = [("index", "middle"), ("middle", "ring"), ("ring", "pinky")]
CHAINS = [(0, 1, 2, 3, 4), (0, 5, 6, 7, 8), (0, 9, 10, 11, 12), (0, 13, 14, 15, 16),
          (0, 17, 18, 19, 20), (5, 9, 13, 17)]


def _ang(a, b):
    a = a / (np.linalg.norm(a) + 1e-9)
    b = b / (np.linalg.norm(b) + 1e-9)
    return float(np.degrees(np.arccos(np.clip(a @ b, -1.0, 1.0))))


def angles(P):
    """P: 21x3 landmarks (world metres or any isotropic units)."""
    P = np.asarray(P, float)
    out = {}
    for f, (m, p, d, t) in FINGERS.items():
        out["mcp_" + f] = _ang(P[m] - P[0], P[p] - P[m])
        out["pip_" + f] = _ang(P[p] - P[m], P[d] - P[p])
        out["dip_" + f] = _ang(P[d] - P[p], P[t] - P[d])
    n = np.cross(P[5] - P[0], P[17] - P[0])
    n /= np.linalg.norm(n) + 1e-9
    for a, b in NEIGH:
        va = P[FINGERS[a][1]] - P[FINGERS[a][0]]
        vb = P[FINGERS[b][1]] - P[FINGERS[b][0]]
        va = va - n * (va @ n)
        vb = vb - n * (vb @ n)
        out["abd_%s_%s" % (a, b)] = _ang(va, vb)
    out["th_mcp"] = _ang(P[2] - P[1], P[3] - P[2])
    out["th_ip"] = _ang(P[3] - P[2], P[4] - P[3])
    out["th_open"] = _ang(P[2] - P[1], P[5] - P[0])
    palm = np.linalg.norm(P[9] - P[0]) + 1e-9
    out["th_reach"] = float(np.linalg.norm(P[4] - P[5]) / palm)
    return out


KEYS = (["mcp_" + f for f in FINGERS] + ["pip_" + f for f in FINGERS]
        + ["dip_" + f for f in FINGERS] + ["abd_%s_%s" % ab for ab in NEIGH]
        + ["th_mcp", "th_ip", "th_open", "th_reach"])


def detector(model):
    import mediapipe as mp
    from mediapipe.tasks.python import BaseOptions, vision
    opt = vision.HandLandmarkerOptions(base_options=BaseOptions(model_asset_path=model),
                                       num_hands=2, min_hand_detection_confidence=0.2,
                                       min_hand_presence_confidence=0.2)
    det = vision.HandLandmarker.create_from_options(opt)

    def run(im):
        r = det.detect(mp.Image(image_format=mp.ImageFormat.SRGB,
                                data=np.ascontiguousarray(im)))
        hands = []
        for i, lm in enumerate(r.hand_landmarks):
            img = np.array([[q.x, q.y, q.z] for q in lm])
            wld = np.array([[q.x, q.y, q.z] for q in r.hand_world_landmarks[i]])
            hd = r.handedness[i][0]
            hands.append({"img": img.tolist(), "world": wld.tolist(),
                          "label": hd.category_name, "score": float(hd.score)})
        return hands
    return run


def detect(model, out, spec):
    from PIL import Image
    run = detector(model)
    spec = json.load(open(spec, encoding="utf-8"))
    res = {}
    for name, s in spec.items():
        im = Image.open(s["image"]).convert("RGB")
        W, H = im.size
        crops = s.get("crops") or [[0, 0, W, H, "auto"]]
        found = []
        for c in crops:
            cx0, cy0, cx1, cy1, side = c
            # The crop first, then wider views of it (the palm detector needs context):
            # a hand counts when its centre lies inside the asked crop.
            for grow in (0.0, 0.5, 1.0, 3.0):
                gx, gy = (cx1 - cx0) * grow / 2, (cy1 - cy0) * grow / 2
                x0, y0 = int(max(0, cx0 - gx)), int(max(0, cy0 - gy))
                x1, y1 = int(min(W, cx1 + gx)), int(min(H, cy1 + gy))
                sub = im.crop((x0, y0, x1, y1))
                k = 512.0 / max(sub.size)
                if k > 1.0:
                    sub = sub.resize((int(sub.size[0] * k), int(sub.size[1] * k)),
                                     Image.LANCZOS)
                hs = run(np.asarray(sub))
                got = []
                for h in hs:
                    im_xy = np.array(h["img"])[:, :2] * [x1 - x0, y1 - y0] + [x0, y0]
                    ctr = im_xy.mean(0)
                    if not (cx0 <= ctr[0] <= cx1 and cy0 <= ctr[1] <= cy1):
                        continue
                    h["px"] = im_xy.tolist()
                    h["crop"] = [cx0, cy0, cx1, cy1]
                    h["side"] = side
                    h["angles"] = angles(h["world"])
                    got.append(h)
                if got:
                    found += got
                    break
        # One hand per crop with a side; "auto" crops name hands by height.
        autos = [h for h in found if h["side"] == "auto"]
        autos.sort(key=lambda h: np.mean(np.array(h["px"])[:, 1]))
        if len(autos) == 2:
            autos[0]["side"], autos[1]["side"] = "upper", "lower"
        elif len(autos) == 1:
            autos[0]["side"] = s.get("single", "unknown")
        keep = []
        for side in ("upper", "lower", "unknown"):
            hs = [h for h in found if h["side"] == side]
            if hs and side != "unknown":
                hs = [max(hs, key=lambda h: h["score"])]
            keep += hs
        res[name] = {"image": s["image"], "size": [W, H], "hands": keep}
        print(name, [(h["side"], h["label"], round(h["score"], 2)) for h in keep])
    json.dump(res, open(out, "w", encoding="utf-8"), indent=1)


def collect(path, skip=()):
    d = json.load(open(path, encoding="utf-8"))
    by = {"upper": [], "lower": []}
    for name, r in d.items():
        if name in skip:
            continue
        for h in r["hands"]:
            if h["side"] in by:
                by[h["side"]].append((name, h["angles"]))
    return by


def summary(rows):
    if not rows:
        return {}
    out = {}
    for k in KEYS:
        v = np.array([a[k] for _, a in rows])
        out[k] = (float(np.median(v)), float(v.min()), float(v.max()), len(v))
    return out


def table(paths):
    base = collect(paths[0])
    others = [(p, collect(p)) for p in paths[1:]]
    report = {}
    for side in ("upper", "lower"):
        sb = summary(base[side])
        print("\n== %s hand (%s): %s" % (side, "left" if side == "upper" else "right",
                                         ", ".join(n for n, _ in base[side])))
        head = "%-18s %18s" % ("joint", "photos med [min..max]")
        for p, o in others:
            for n, _ in o[side]:
                head += " %12s" % n[-12:]
        print(head)
        rep = {}
        for k in KEYS:
            if k not in sb:
                continue
            m, lo, hi, cnt = sb[k]
            fmt = "%.2f" if k == "th_reach" else "%.0f"
            line = "%-18s %18s" % (k, (fmt + " [" + fmt + ".." + fmt + "]") % (m, lo, hi))
            line = line[:18] + line[18:].rjust(19)
            rep[k] = {"photos": [m, lo, hi]}
            for p, o in others:
                for n, a in o[side]:
                    v = a[k]
                    flag = "" if lo <= v <= hi else ("+" if v > hi else "-")
                    line += " %12s" % ((fmt % v) + flag)
                    rep[k][os.path.basename(p) + ":" + n] = v
            print(line)
        for p, o in others:
            for n, a in o[side]:
                bad = [k for k in KEYS if k in sb and not sb[k][1] <= a[k] <= sb[k][2]]
                print("  %-14s outside the photos' range: %s" % (n, ", ".join(bad) or "none"))
        report[side] = rep
    return report


def gate(photos, before, after, out):
    P = collect(photos)
    sides = {}
    for side in ("upper", "lower"):
        sp = summary(P[side])
        rows = {}
        for lab, path in (("before", before), ("after", after)):
            C = collect(path)[side]
            for k in KEYS:
                v = [a[k] for _, a in C]
                rows.setdefault(k, {"photos": sp[k][:3]})[lab] = float(np.median(v)) if v else None
                rows[k][lab + "_views"] = v
        bad = {lab: [k for k in KEYS if rows[k][lab] is not None
                     and not rows[k]["photos"][1] <= rows[k][lab] <= rows[k]["photos"][2]]
               for lab in ("before", "after")}
        print("%s: outside the photos' range — before %d %s; after %d %s" % (
            side, len(bad["before"]), bad["before"], len(bad["after"]), bad["after"]))
        sides[side] = {"rows": rows, "outside": bad,
                       "photos": [n for n, _ in P[side]]}
    json.dump(sides, open(out, "w", encoding="utf-8"), indent=1)


def draw(path, outdir):
    from PIL import Image, ImageDraw
    d = json.load(open(path, encoding="utf-8"))
    os.makedirs(outdir, exist_ok=True)
    for name, r in d.items():
        im = Image.open(r["image"]).convert("RGB")
        g = ImageDraw.Draw(im)
        for h in r["hands"]:
            px = np.array(h["px"])
            col = (255, 220, 0) if h["side"] == "upper" else (0, 220, 255)
            for ch in CHAINS:
                g.line([tuple(px[i]) for i in ch], fill=col, width=2)
            for q in px:
                g.ellipse([q[0] - 2, q[1] - 2, q[0] + 2, q[1] + 2], fill=(255, 40, 40))
        boxes = [h["crop"] for h in r["hands"]]
        if boxes:
            b = np.array(boxes)
            x0, y0 = b[:, 0].min(), b[:, 1].min()
            x1, y1 = b[:, 2].max(), b[:, 3].max()
            im = im.crop((x0, y0, x1, y1))
        im.save(os.path.join(outdir, name + ".png"))


def rig(out, cases):
    """The posed rig's landmarks (`figure.landmarks`) for each who:inst:note."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import engine
    import player
    res = {}
    for c in cases:
        who, inst, note = c.split(":")[:3]
        pts = player.build(engine.Scene(), who, inst, note)
        hs = []
        for s, side in ((0, "upper"), (1, "lower")):
            P = pts["landmarks"][s]
            hs.append({"side": side, "angles": angles(P), "world": P.tolist()})
        res["rig-%s-%s" % (who[0], inst)] = {"image": "", "hands": hs}
    json.dump(res, open(out, "w", encoding="utf-8"), indent=1)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "detect":
        detect(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "table":
        rep = table(sys.argv[2:])
    elif cmd == "gate":
        gate(*sys.argv[2:6])
    elif cmd == "rig":
        rig(sys.argv[2], sys.argv[3:])
    elif cmd == "draw":
        draw(sys.argv[2], sys.argv[3])
    else:
        print(__doc__)
