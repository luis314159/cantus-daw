"""Quick look at a player (a designer's check): python try_player.py who inst note out.png [az] [close]"""
import sys

import numpy as np
from PIL import Image

import engine
import mats
import player
from rast import Camera
from shade import Light

who, inst, note, out = sys.argv[1:5]
az = float(sys.argv[5]) if len(sys.argv) > 5 else 20.0
close = len(sys.argv) > 6 and sys.argv[6] == "close"
s = engine.Scene()
mats.room_mats(s, "escenario")
pts = player.build(s, who, inst, note)
if close:
    c = (pts["mouth"] + pts["bow"]) / 2
    dist = 150
    fov = 30
else:
    c = np.array([0, pts["height"] * 0.55, 0])
    dist = 420
    fov = 30
eye = c + dist * np.array([np.sin(np.radians(az)), 0.12, np.cos(np.radians(az))])
cam = Camera(eye, c, fov=fov)
img, _ = engine.render(s, cam, 700, 900, Light(), ss=2, shadow_center=c, shadow_half=110,
                       bg=(0.02, 0.022, 0.03), ao_radius=2.0)
Image.fromarray(img).save(out)
print(out)
