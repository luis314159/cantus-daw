"""Designer's check of how a player holds the horn: front, three-quarter and side views.

python try_hold.py <who> <inst> <out.png> [note]
"""
import sys

import numpy as np
from PIL import Image

import engine
import player
import stage
from renders import cam_az, stage_light

who, inst, out = sys.argv[1:4]
note = sys.argv[4] if len(sys.argv) > 4 else "G4"
s = engine.Scene()
stage.props_mats(s)
pts = player.build(s, who, inst, note)
c = np.array([0, pts["height"] * 0.62, 0])
L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
tiles = []
for az in (0, -35, 35, 90):
    cam = cam_az(c, az, 260, el=0.06, fov=30)
    img, _ = engine.render(s, cam, 420, 620, L, ss=1, shadow_center=(0, 100, 0), shadow_half=110,
                           bg=(0.03, 0.03, 0.04), ao_radius=2.0, verbose=False)
    tiles.append(Image.fromarray(img))
o = Image.new("RGB", (420 * len(tiles), 620))
for i, t in enumerate(tiles):
    o.paste(t, (420 * i, 0))
o.save(out)
print(out)
