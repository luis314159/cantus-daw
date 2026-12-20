"""Round 51 design: the players rendered as the reference photos were taken (sheet 09), and
the hands close.

python match.py <code dir> <out dir> [name…]

`code dir` is this folder, or an older copy of it (the sheet's «antes»): the same cameras
over either. Each camera is the photo's, judged by eye: its azimuth from the player's front
(+ toward the player's left), its height and its framing.
"""
import json
import os
import sys

code = os.path.abspath(sys.argv[1])
sys.path.insert(0, code)
import numpy as np  # noqa: E402
from PIL import Image  # noqa: E402

import engine  # noqa: E402
import player  # noqa: E402
import stage  # noqa: E402
from renders import cam_az, stage_light  # noqa: E402

OUT = sys.argv[2]
ONLY = sys.argv[3:]

# name: who, instrument, note, camera azimuth, elevation, distance, aim height, W, H
SHOTS = {
    # photo 26: the alto from the player's left front, the camera at the chest. Pass 10: the
    # azimuth judged by eye (58) was the player's; the horn's own turn is read off its bell,
    # whose rim the photo shows as an ellipse of aspect about 0.85 (rim to rim 133 x 142 px,
    # tilted): from 58 ours showed 0.47 (the bell's axis 62 deg off the lens), from 23 and a
    # little higher 0.86 (31 deg). From 58 the pearls lay on the far silhouette, so the fingers
    # on them crossed it by their own thickness, where the photo's stop at it.
    "m26": ("woman", "alto", "G4", 23, 0.17, 205, 112, 560, 840),
    # photo 21: the alto from the player's left, the camera a little low
    "m21": ("woman", "alto", "G4", 74, -0.04, 215, 110, 560, 840),
    # photo 36: the tenor from the front, the camera a little above the hands
    "m36": ("man", "tenor", "D4", 6, 0.05, 215, 116, 560, 840),
    # photo 25: the tenor from the player's left front
    "m25": ("man", "tenor", "D4", 38, 0.02, 225, 112, 560, 840),
    # photo 32: from the player's right front, a little low (her right hand on its keys)
    "m32": ("woman", "alto", "D4", -34, -0.02, 215, 104, 560, 840),
}


def scene_for(who, inst, note):
    s = engine.Scene()
    stage.props_mats(s)
    stage.room(s, "escenario")
    pts = player.build(s, who, inst, note)
    return s, pts


def shot(name):
    who, inst, note, az, el, dist, ty, W, H = SHOTS[name]
    s, pts = scene_for(who, inst, note)
    # framed on the player and the horn together, as the photos are
    c = (pts["head"] + pts["bell"]) / 2 + np.array([0.0, ty - 112, 0.0])
    cam = cam_az(c, az, dist, el=el, fov=28)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    img, _ = engine.render(s, cam, W, H, L, ss=2, shadow_center=(0, 100, 10), shadow_half=110,
                           bg=(0.02, 0.02, 0.03), ao_radius=2.0, verbose=False)
    save(name, img)


def hands(name, who, inst, note):
    """Each hand close, seen from its own side and from the front."""
    s, pts = scene_for(who, inst, note)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    tiles = []
    for hand, azs in ((0, (66, 14)), (1, (-62, -12))):
        w, tips = pts["hands"][hand]
        c = (np.mean(tips, 0) + w) / 2
        for az in azs:
            cam = cam_az(c, az, 46 if inst == "alto" else 52, el=0.15, fov=30)
            img, _ = engine.render(s, cam, 380, 380, L, ss=2, shadow_center=(0, 100, 0),
                                   shadow_half=80, bg=(0.02, 0.02, 0.03), ao_radius=0.8,
                                   verbose=False)
            tiles.append(Image.fromarray(img))
    o = Image.new("RGB", (380 * len(tiles), 380))
    for i, t in enumerate(tiles):
        o.paste(t, (380 * i, 0))
    p = os.path.join(OUT, name + ".png")
    o.save(p)
    print(p)


# the hand close, from the matched photo's camera (its azimuth and height, the same
# distance; a narrow lens on the hand): (matched shot, hand 0 = left/upper, 1 = right/lower)
HAND_SHOTS = {"h26": ("m26", 0), "h21": ("m21", 0), "h25": ("m25", 0), "h36": ("m36", 1),
              "h32": ("m32", 1)}


def hand_shot(name):
    base, hand = HAND_SHOTS[name]
    who, inst, note, az, el, dist, ty, W, H = SHOTS[base]
    s, pts = scene_for(who, inst, note)
    lm = pts["landmarks"][hand]
    c = lm.mean(0)
    cam = cam_az(c, az, dist, el=el, fov=8)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    img, _ = engine.render(s, cam, 1000, 1000, L, ss=2, shadow_center=(0, 100, 10),
                           shadow_half=110, bg=(0.02, 0.02, 0.03), ao_radius=1.0, verbose=False)
    save(name, img)
    sx, sy, _ = cam.project(lm, 1000, 1000)
    json.dump({"landmarks": np.stack([sx, sy], 1).tolist(), "who": who, "hand": hand},
              open(os.path.join(OUT, name + ".json"), "w"))


def portrait(name, who, inst, az, dist):
    """Head and shoulders, as the Arcus scene's picture is framed."""
    s, pts = scene_for(who, inst, "G4")
    c = pts["head"] + np.array([0, -14, 0])
    cam = cam_az(c, az, dist, el=0.03, fov=28)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    img, _ = engine.render(s, cam, 592, 425, L, ss=2, shadow_center=(0, 120, 0), shadow_half=90,
                           bg=(0.02, 0.02, 0.03), ao_radius=1.5, verbose=False)
    save(name, img)


def save(name, img):
    p = os.path.join(OUT, name + ".png")
    Image.fromarray(img).save(p)
    print(p)


def main():
    os.makedirs(OUT, exist_ok=True)
    jobs = {k: (lambda k=k: shot(k)) for k in SHOTS}
    for k in HAND_SHOTS:
        jobs[k] = (lambda k=k: hand_shot(k))
    jobs["hands-alto"] = lambda: hands("hands-alto", "woman", "alto", "D4")
    jobs["hands-tenor"] = lambda: hands("hands-tenor", "man", "tenor", "D4")
    jobs["portrait-woman"] = lambda: portrait("portrait-woman", "woman", "alto", 42, 120)
    jobs["portrait-man"] = lambda: portrait("portrait-man", "man", "tenor", 30, 125)
    for k, f in jobs.items():
        if ONLY and not any(o == k for o in ONLY):
            continue
        f()


if __name__ == "__main__":
    main()
