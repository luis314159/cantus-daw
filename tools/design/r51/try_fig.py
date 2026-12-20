"""Quick look at a figure at rest (a designer's check)."""
import sys

import numpy as np
from PIL import Image

import engine
import figure as F
from rast import Camera
from shade import Light

who = sys.argv[1]
out = sys.argv[2]
fig = F.load(who)
pose = F.Pose(fig)
pose.root = np.array([0, -fig["sole"], 0])
G, H = pose.fk()
P = F.skin(fig, G, H)
s = engine.Scene()
mm = F.materials(s, who)
for pos, t, name, uv, col, _n in F.mesh_parts(fig, P, mm):
    s.add(pos, t, name, uv=uv, col=col)
top = P[:, 1].max()
c = np.array([0, top * 0.55, 0])
cam = Camera(c + np.array([60, 30, 380]), c, fov=30)
img, _ = engine.render(s, cam, 600, 900, Light(), ss=2, shadow_center=c, shadow_half=110,
                       bg=(0.02, 0.022, 0.03), ao_radius=3.0)
Image.fromarray(img).save(out)
# a face close-up
eyes = (fig["marks"]["eye.L"] + fig["marks"]["eye.R"]) / 2 + pose.root
cam = Camera(eyes + np.array([25, 0, 70]), eyes - np.array([0, 4, 0]), fov=22)
img, _ = engine.render(s, cam, 500, 500, Light(), ss=2, shadow_center=c, shadow_half=110,
                       bg=(0.02, 0.022, 0.03), ao_radius=0.8)
Image.fromarray(img).save(out.replace(".png", "_face.png"))
