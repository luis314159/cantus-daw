"""Round 51, Halitus: the stage behind the saxophone — a red velvet curtain, one spot from
above and the instrument's own shadow in its folds. Two pictures of the same place: `noche`
(the house dark, the spot alone) and `papel` (the house lights up). It is soft everywhere, so
the app keeps it at half size and lets it be stretched.

curtain.py <alto|tenor> <noche|papel> <out.png> [spp]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402

import render_sax as rs  # noqa: E402  (sets the variant)
import mitsuba as mi  # noqa: E402

import sax_build  # noqa: E402
import tone  # noqa: E402

Z = -34.0


def folds(x):
    """The curtain's depth across: deep even pleats, no two alike."""
    w = x / 7.4 + .32 * np.sin(x / 19.0) + .18 * np.sin(x / 8.3 + 1.0)
    s = np.sin(2 * np.pi * w)
    return 2.6 * np.sign(s) * np.abs(s) ** .72 + .55 * np.sin(2 * np.pi * w * 2.0 + .8) + .35 * np.sin(x / 2.1)


def curtain():
    x = np.linspace(-95, 115, 2200)
    y = np.linspace(-45, 110, 60)
    X, Y = np.meshgrid(x, y)
    sway = .9 * np.sin(Y / 31.0 + X / 27.0)
    Zz = Z + folds(X + sway) * (1.0 + .10 * np.sin(Y / 40 + X / 15))
    pos = np.stack([X, Y, Zz], -1).reshape(-1, 3)
    n = len(x)
    i = np.arange((len(y) - 1) * (n)).reshape(len(y) - 1, n)[:, :-1].ravel()
    tris = np.concatenate([np.stack([i, i + 1, i + n], 1), np.stack([i + 1, i + n + 1, i + n], 1)])
    gz = np.gradient(Zz, x, axis=1)
    gy = np.gradient(Zz, y, axis=0)
    nor = np.stack([-gz, -gy, np.ones_like(gz)], -1)
    nor /= np.linalg.norm(nor, axis=-1, keepdims=True)
    return pos, tris, nor.reshape(-1, 3), np.zeros((len(pos), 2))


def picture(inst, room, spp=1024, scale=.5):
    W, H = int(442 * scale), int(526 * scale)
    cam = rs.CAMS[inst]
    b = sax_build.build(inst)
    velvet = mi.load_dict({"type": "twosided", "b": {"type": "principled", "base_color": {"type": "rgb", "value": [.34, .014, .020]},
                                                     "roughness": .85, "sheen": 1.0, "sheen_tint": .8, "specular": .15}})
    dark = mi.load_dict({"type": "diffuse", "reflectance": {"type": "rgb", "value": [.02, .012, .006]}})
    k = cam[2] / 69.0
    aim = [cam[0] - 7 * k, cam[1] + 1, Z]
    d = {"type": "scene", "integrator": {"type": "path", "max_depth": 5},
         "curtain": rs.mesh("curtain", curtain(), velvet),
         "sax": rs.mesh("sax", rs.merge([m for _, _, m in b.out]), dark),
         "sensor": rs.cam_dict(cam, W, H, spp),
         "spot": {"type": "spot", "to_world": mi.ScalarTransform4f().look_at(origin=[aim[0] - 95, aim[1] + 175, 210], target=aim, up=[0, 1, 0]),
                  "intensity": {"type": "rgb", "value": [v * (3.4e5 if room == "noche" else 3.0e5) for v in (1.0, .93, .80)]},
                  "cutoff_angle": 9.6 * k, "beam_width": 2.2 * k},
         "house": {"type": "constant", "radiance": {"type": "rgb", "value": [.055, .050, .060] if room == "noche" else [1.05, .98, .92]}}}
    sc = mi.load_dict(d)
    im = sum(np.array(mi.render(sc, spp=128, seed=i)) for i in range(max(1, spp // 128))) / max(1, spp // 128)
    # where the instrument stands in front, what is behind it: spread the curtain in
    only = {"type": "scene", "integrator": {"type": "path", "max_depth": 2}, "sax": d["sax"], "sensor": d["sensor"],
            "l": {"type": "point", "position": [0, 0, 300], "intensity": 1.0}}
    a = np.array(mi.render(mi.load_dict(only), spp=64))[..., 3]
    from scipy import ndimage as nd
    hole = nd.binary_dilation(a > .002, iterations=2)
    out = im[..., :3].copy()
    w = (~hole).astype(float)
    acc, ww = out * w[..., None], w.copy()
    fill, have = np.zeros_like(out), np.zeros(w.shape)
    for s in (1.5, 3, 6, 12, 24, 48):
        g = nd.gaussian_filter(ww, s)
        c = np.stack([nd.gaussian_filter(acc[..., i], s) for i in range(3)], -1) / np.maximum(g, 1e-9)[..., None]
        t = np.clip(g / .02, 0, 1) * (1 - have)
        fill += c * t[..., None]
        have += t
    out = np.where(hole[..., None], fill / np.maximum(have, 1e-6)[..., None], out)
    return np.dstack([out, np.ones(out.shape[:2])])


if __name__ == "__main__":
    inst, room, out = sys.argv[1:4]
    im = picture(inst, room, int(sys.argv[4]) if len(sys.argv) > 4 else 512)
    np.save(out.replace(".png", ".npy"), im.astype(np.float32))
    tone.save(im, out)
    print("curtain", inst, room, im.shape)
