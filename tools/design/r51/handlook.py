"""Round 51: the hands' colour against the face's, measured (the owner, 2026-12-19: the hands
read flat orange-pink, more saturated than the calibrated face, with a glow at medium shot).

python handlook.py <out dir> [woman|man ...] [json look overrides]

Renders the medium shot (`renders.py`'s view: 1208 x 848, the stage light) with material ids
and prints, per figure: the mean CIELAB of the face's skin and of the hands' skin, their
CIEDE2000 difference (the gate: <= 3), the nails' difference from the hands' skin, and the
hands' rim: the mean luminance of the hands' outermost pixels over their inner ones (a glow
reads > 1). Writes <out>/handlook-<who>.png.
"""
import json
import os
import sys

import numpy as np
from PIL import Image

import calib
import engine
import figure as F
import player
import stage
from renders import cam_az, stage_light

W, H = 1208, 848
SHOT = {"woman": ("alto", "G4"), "man": ("tenor", "G4")}


def shrink(m, n=1):
    for _ in range(n):
        m = m & np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1)
    return m


def measure(who, out):
    inst, note = SHOT[who]
    s = engine.Scene()
    stage.props_mats(s)
    stage.room(s, "escenario", yaw=28)
    pts = player.build(s, who, inst, note)
    c = np.array([pts["bow"][0] * 0.3, 104 if who == "woman" else 108, 0])
    cam = cam_az(c, 28, 250, el=0.05, fov=30)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    img, (idmap, names) = engine.render(s, cam, W, H, L, ss=2, shadow_center=(0, 90, 20),
                                        shadow_half=150, floor=(0.0, 0.32, 3), dof=(250, 0.7),
                                        bg=(0.01, 0.01, 0.014), ao_radius=3.0, bloom=0.06,
                                        verbose=False, ids=True)
    Image.fromarray(img).save(os.path.join(out, f"handlook-{who}.png"))
    lin = calib.srgb_to_lin(img)
    nm = np.array(list(names) + ["-"])
    lab = nm[idmap]
    pre = who + "_"
    # the face: the skin within a head's height of the head's point
    sx, sy, _ = cam.project(np.array([pts["head"] + np.array([0, 4.0, 4.0])]), W, H)
    yy, xx = np.mgrid[0:H, 0:W]
    head_px = 60
    face = (lab == pre + "skin") & (np.hypot(xx - sx[0], yy - sy[0]) < head_px)
    hand = lab == pre + "skin_hand"
    nail = lab == pre + "nail"
    res = {}
    for k, m in (("face", face), ("hand", hand), ("nail", nail)):
        m2 = shrink(m, 1) if m.sum() > 200 else m
        res[k] = calib.stats(lin[m2]) if m2.sum() else None
    d_hf = calib.de2000(res["face"]["lab"], res["hand"]["lab"])
    d_nh = calib.de2000(res["hand"]["lab"], res["nail"]["lab"]) if res["nail"] else float("nan")
    inner = shrink(hand, 2)
    rim = hand & ~shrink(hand, 1)
    y = calib.lum(lin)
    glow = float(y[rim].mean() / max(y[inner].mean(), 1e-6))
    fy = float(y[shrink(face, 2) & ~shrink(face, 3)].mean() / max(y[shrink(face, 3)].mean(), 1e-6))
    print(f"{who}: face L {res['face']['lab'][0]:.1f} a {res['face']['lab'][1]:.1f} b {res['face']['lab'][2]:.1f}"
          f" | hand L {res['hand']['lab'][0]:.1f} a {res['hand']['lab'][1]:.1f} b {res['hand']['lab'][2]:.1f}"
          f" | dE00 hand-face {d_hf:.2f} | nail-hand {d_nh:.2f} | rim/inner hand {glow:.2f} (face {fy:.2f})"
          f" | px face {face.sum()} hand {hand.sum()} nail {nail.sum()}")
    return dict(face=res["face"]["lab"].tolist(), hand=res["hand"]["lab"].tolist(),
                de_hand_face=d_hf, de_nail_hand=d_nh, rim_hand=glow, rim_face=fy)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    whos = [a for a in sys.argv[2:] if a in SHOT] or ["woman", "man"]
    js = [a for a in sys.argv[2:] if a.startswith("{")]
    if js:
        for k, v in json.loads(js[0]).items():
            for w in whos:
                F.LOOK[w][k] = tuple(v) if isinstance(v, list) else v
    res = {w: measure(w, out) for w in whos}
    json.dump(res, open(os.path.join(out, "handlook.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
