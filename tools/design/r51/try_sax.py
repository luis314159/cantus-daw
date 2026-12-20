"""Quick look at the saxophone alone (a designer's check, not a sheet)."""
import sys

import numpy as np
from PIL import Image

import engine
import mats
import sax
from rast import Camera
from shade import Light

inst = sys.argv[1] if len(sys.argv) > 1 else "alto"
out = sys.argv[2] if len(sys.argv) > 2 else "sax.png"
az = float(sys.argv[3]) if len(sys.argv) > 3 else 25.0
s = engine.Scene()
mats.sax_mats(s, sys.argv[4] if len(sys.argv) > 4 else "oro")
parts, pts, I = sax.build(inst, pressed=("B", "A", "G"))
for (p, t, n, uv), m in parts:
    s.add(p, t, m, normals=n, uv=uv)
c = np.array([2.0, I["top"] * 0.62, 0])
d = I["top"] * 2.75
eye = c + d * np.array([np.sin(np.radians(az)), 0.12, np.cos(np.radians(az))])
cam = Camera(eye, c, fov=28)
img, _ = engine.render(s, cam, 700, 900, Light(), ss=2, shadow_center=c, shadow_half=60,
                       bg=(0.02, 0.022, 0.03), ao_radius=1.0)
Image.fromarray(img).save(out)
print(out)
