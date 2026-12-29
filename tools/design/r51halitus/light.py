"""Round 51, Halitus: the lacquer and the lamps. The metal's look is what it reflects: two
tall soft boxes and a top light in a dark hall, black flags between them for the dark lines
that give brass its shape, the curtain's red low on the sides, the boards' warmth under."""
import numpy as np

import mitsuba as mi


def lacquer(a, deep=False, k=None):
    k = k or (.80 if deep else 1.0)
    # gold lacquer over brass: reflectance at normal incidence, measured off no photograph,
    # chosen between Cu-Zn's own (0.89, 0.79, 0.43) and a gold-tinted lacquer over it
    return {"type": "twosided", "b": {"type": "principled", "base_color": {"type": "rgb", "value": [.96 * k, .655 * k, .205 * k]},
                                      "metallic": 1.0, "roughness": float(np.sqrt(a)), "specular": .5,
                                      "clearcoat": .35, "clearcoat_gloss": .97}}


def env(W=1024, H=512):
    """Latitude-longitude radiance, y up; the audience is at +z."""
    u = (np.arange(W) + .5) / W
    v = (np.arange(H) + .5) / H
    # mitsuba envmap: direction from uv
    phi = u * 2 * np.pi
    th = v * np.pi
    d = np.stack([np.sin(phi)[None] * np.sin(th)[:, None], np.repeat(np.cos(th)[:, None], W, 1), -np.cos(phi)[None] * np.sin(th)[:, None]], -1)
    x, y, z = d[..., 0], d[..., 1], d[..., 2]
    az = np.degrees(np.arctan2(x, z))        # 0 = the audience, + = right
    el = np.degrees(np.arcsin(np.clip(y, -1, 1)))
    im = np.zeros((H, W, 3))

    def sm(a, b, t):
        s = np.clip((t - a) / (b - a), 0, 1)
        return s * s * (3 - 2 * s)

    def lamp(a0, a1, e0, e1, soft, col, soft_e=None, fall=1.0):
        se = soft_e or soft
        w = sm(a0 - soft, a0 + soft, az) * (1 - sm(a1 - soft, a1 + soft, az)) * sm(e0 - se, e0 + se, el) * (1 - sm(e1 - se, e1 + se, el))
        im[...] = im + (w * fall)[..., None] * np.array(col)

    # the hall: dark, warm toward the floor, the curtain's red behind the audience's edges
    im += np.array([.045, .034, .030])
    im += (sm(20, -60, el) * 1.0)[..., None] * np.array([.10, .055, .030])
    im += (sm(55, 100, np.abs(az)) * sm(-60, 0, el) * sm(70, 20, el))[..., None] * np.array([.22, .030, .026])
    # key: a tall box from the left front, brighter at its top and toward its inner edge;
    # fill: a broad dim one on the right; two behind that draw the edges
    fall = (.30 + .70 * sm(-45, 60, el))
    lamp(-66, -34, -42, 64, 5, (4.4, 4.15, 3.8), fall=fall * (.45 + .55 * sm(-66, -36, az)))
    lamp(-24, -18, -30, 60, 2, (1.5, 1.42, 1.32), fall=fall)
    lamp(28, 66, -36, 56, 9, (1.9, 1.8, 1.68), fall=fall * (.35 + .65 * sm(66, 30, az)))
    lamp(-152, -120, -40, 60, 5, (5.0, 4.6, 4.2), fall=fall)
    lamp(116, 146, -40, 60, 5, (4.2, 3.7, 3.2), fall=fall)
    # the spot, high in front
    lamp(-30, 30, 56, 80, 6, (6.5, 6.0, 5.2))
    # the front of the hall: a soft glow, so that flat cups read gold, not black
    lamp(-12, 24, -30, 44, 9, (1.05, 1.0, .92), 12, fall=.42 + .8 * sm(-6, 34, el))
    # the hall's own dark line across, at the height of the eyes: what a polished cup shows low on its face
    im *= (1 - .50 * sm(-34, -20, el) * (1 - sm(-14, -7, el)) * sm(-60, -20, az) * (1 - sm(40, 70, az)))[..., None]
    # black flags: the dark lines that give a polished tube its roundness
    for a0, a1, q in ((3, 10, .88), (-31, -26, .75), (70, 84, .8)):
        im *= (1 - q * sm(a0 - 2, a0 + 2, az) * (1 - sm(a1 - 2, a1 + 2, az)) * sm(-50, -30, el) * (1 - sm(46, 60, el)))[..., None]
    return {"type": "envmap", "bitmap": mi.Bitmap(im.astype(np.float32)), "scale": 1.0,
            "to_world": mi.ScalarTransform4f()}


def engraved():
    """The bell's hand engraving: a scroll of leaves and the maker's name, cut through the
    lacquer's shine (rougher and a little darker in the lines). Drawn here, line by line."""
    import engraving
    w = engraving.draw()[::-1].copy()          # v grows from the foot up
    cut = {"type": "twosided", "b": {"type": "principled", "base_color": {"type": "rgb", "value": [.34, .20, .06]},
                                     "metallic": 1.0, "roughness": .50, "specular": .5}}
    tex = {"type": "bitmap", "bitmap": mi.Bitmap(w[..., None].astype(np.float32)), "raw": True, "wrap_mode": "clamp"}
    return {"type": "twosided", "b": {"type": "blendbsdf", "weight": tex, "a": inner(lacquer(.030)), "c": inner(cut)}}


def inner(d):
    return d["b"]


def nacre():
    """Mother-of-pearl: slow bands of rose, green and blue over white, under a gloss."""
    rng = np.random.default_rng(7)
    n = 512
    y, x = np.mgrid[0:n, 0:n] / n * 2 * np.pi
    f = np.zeros((n, n))
    for k in range(1, 5):
        kx, ky = rng.integers(-k - 1, k + 2), rng.integers(1, k + 2)
        f += np.sin(kx * x + ky * y + rng.uniform(0, 6.28)) / k ** .8
    p = f * 1.5
    t = np.stack([.93 + .050 * np.sin(p), .845 + .055 * np.sin(p + 1.6), .790 + .060 * np.sin(p + 3.4)], -1)
    return {"type": "twosided", "b": {"type": "roughplastic", "alpha": .05, "nonlinear": True,
                                      "diffuse_reflectance": {"type": "bitmap", "bitmap": mi.Bitmap(t.astype(np.float32)), "raw": True}}}
