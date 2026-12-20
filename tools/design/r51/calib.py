"""Round 51 design: the figures calibrated against Arcus (the coordinator, 2026-12-19: «render
Arcus's own violinist scene with your renderer and tune exposure, key/fill temperature, skin
and hair until it matches the app capture; report a measured difference»).

python calib.py <work dir> woman|man [json overrides]
  <work dir>/ref-arcus-<who>.png   the app's Photographic picture at night, 592 x 428 (the
                                   round-42 sheet v13 crop, `today-arcus-real.png`'s source)
Writes <work dir>/calib/<who>.png (ours), <who>-pair.png (the app's | ours) and prints the
measures: the mean colour of the face's skin and of the hair (CIELAB, D65) and their
CIEDE2000 difference from the app's, the face's light (its mean luminance, its modelling:
skin p85 / p15) and the hair's sheen (p95 / p50).

The violin is not in this renderer: the figure stands as the violinist stands (the head
turned and tipped to the left shoulder, the camera of the app's picture) and only the face,
the hair and the neckline are compared — what the light, the skin and the hair materials do.
"""
import json
import os
import sys

import numpy as np
from PIL import Image

import engine
import figure as F
import player
import shade
from rast import Camera

W, H = 592, 428
# The app's regions (pixels of the 592 x 428 picture), read off gridded copies
REF = {
    "woman": dict(face=(172, 100, 250, 165), hair=(150, 40, 255, 92), neck=(160, 175, 235, 235)),
    "man": dict(face=(182, 100, 250, 160), hair=(150, 30, 262, 85), neck=(150, 150, 215, 190)),
}
# where the app's picture puts the face's centre and how tall the head is (pixels)
FACE_AT = {"woman": (215, 150, 130), "man": (222, 140, 140)}

# The light that matches the app's (the tuned values; `json` overrides any of them)
ARCUS = dict(
    key_az=-40.0, key_el=40.0, key=2.2, key_warm=0.30,
    fill_az=30.0, fill_el=10.0, fill=0.50, fill_warm=0.15,
    rim_az=150.0, rim_el=30.0, rim=1.2, rim_warm=0.25,
    sky=(0.06, 0.045, 0.03), ground=(0.09, 0.06, 0.035),
    exposure=0.9, bg=(0.16, 0.085, 0.045),
    head_cm=15.5, head_yaw=38.0, head_pitch=22.0, head_roll=-14.0, cam_az=8.0, cam_el=0.02,
)


def warm_col(w):
    """0 white … 1 tungsten (linear gains)."""
    return np.array([1.0, 1.0 - 0.18 * w, 1.0 - 0.45 * w])


def way(az, el, cam_az):
    """A direction toward a light: azimuth round the subject from the camera (positive to
    the camera's right), elevation over the horizontal."""
    a = np.radians(cam_az + az)
    e = np.radians(el)
    return np.array([np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)])


def arcus_light(p):
    L = shade.Light(key_dir=way(p["key_az"], p["key_el"], p["cam_az"]), key_col=warm_col(p["key_warm"]), key=p["key"],
                    fill_dir=way(p["fill_az"], p["fill_el"], p["cam_az"]), fill_col=warm_col(p["fill_warm"]), fill=p["fill"],
                    rim_dir=way(p["rim_az"], p["rim_el"], p["cam_az"]), rim_col=warm_col(p["rim_warm"]), rim=p["rim"],
                    sky=p["sky"], ground=p["ground"], strips=[])
    return L


# ----------------------------------------------------------------------------------------
# Colour


def srgb_to_lin(a):
    a = np.asarray(a, float) / 255.0
    return np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)


def lin_to_lab(c):
    M = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = np.asarray(c, float) @ M.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def de2000(a, b):
    L1, a1, b1 = a
    L2, a2, b2 = b
    C1, C2 = np.hypot(a1, b1), np.hypot(a2, b2)
    Cm = (C1 + C2) / 2
    G = 0.5 * (1 - np.sqrt(Cm ** 7 / (Cm ** 7 + 25 ** 7)))
    a1p, a2p = a1 * (1 + G), a2 * (1 + G)
    C1p, C2p = np.hypot(a1p, b1), np.hypot(a2p, b2)
    h1p, h2p = np.degrees(np.arctan2(b1, a1p)) % 360, np.degrees(np.arctan2(b2, a2p)) % 360
    dLp, dCp = L2 - L1, C2p - C1p
    dh = h2p - h1p
    if C1p * C2p == 0:
        dh = 0
    elif dh > 180:
        dh -= 360
    elif dh < -180:
        dh += 360
    dHp = 2 * np.sqrt(C1p * C2p) * np.sin(np.radians(dh / 2))
    Lm, Cmp = (L1 + L2) / 2, (C1p + C2p) / 2
    hm = (h1p + h2p) / 2 if abs(h1p - h2p) <= 180 else (h1p + h2p + 360) / 2
    T = (1 - 0.17 * np.cos(np.radians(hm - 30)) + 0.24 * np.cos(np.radians(2 * hm))
         + 0.32 * np.cos(np.radians(3 * hm + 6)) - 0.20 * np.cos(np.radians(4 * hm - 63)))
    dth = 30 * np.exp(-((hm - 275) / 25) ** 2)
    Rc = 2 * np.sqrt(Cmp ** 7 / (Cmp ** 7 + 25 ** 7))
    Sl = 1 + 0.015 * (Lm - 50) ** 2 / np.sqrt(20 + (Lm - 50) ** 2)
    Sc, Sh = 1 + 0.045 * Cmp, 1 + 0.015 * Cmp * T
    Rt = -np.sin(np.radians(2 * dth)) * Rc
    return float(np.sqrt((dLp / Sl) ** 2 + (dCp / Sc) ** 2 + (dHp / Sh) ** 2 + Rt * (dCp / Sc) * (dHp / Sh)))


def lum(c):
    return c[..., 0] * 0.2126 + c[..., 1] * 0.7152 + c[..., 2] * 0.0722


def skin_like(c):
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    return (r > g * 1.05) & (g > b * 0.95) & (lum(c) > 0.01)


def stats(pix):
    """Linear pixels (N,3) → their mean's Lab, mean Y, p85/p15 and p95/p50 of Y."""
    y = lum(pix)
    return dict(lab=lin_to_lab(pix.mean(0)), y=float(y.mean()),
                model=float(np.percentile(y, 85) / max(np.percentile(y, 15), 1e-5)),
                sheen=float(np.percentile(y, 95) / max(np.percentile(y, 50), 1e-5)), n=len(pix))


def ref_regions(img, who):
    c = srgb_to_lin(img)
    out = {}
    for k, (x0, y0, x1, y1) in REF[who].items():
        reg = c[y0:y1, x0:x1].reshape(-1, 3)
        if k in ("face", "neck"):
            reg = reg[skin_like(reg)]
        else:  # the hair: off the background's warm brown (its saturation)
            lab = lin_to_lab(reg)
            bgl = lin_to_lab(np.array(ARCUS["bg"]))
            far = np.hypot(lab[:, 1] - bgl[1], lab[:, 2] - bgl[2]) + np.abs(lab[:, 0] - bgl[0])
            reg = reg[far > 12]
        out[k] = stats(reg)
    return out


def our_regions(img, idmap, names, who, face_c, head_r):
    c = srgb_to_lin(img)
    yy, xx = np.mgrid[0:H, 0:W]
    near = np.hypot(xx - face_c[0], yy - face_c[1]) < head_r
    pre = who + "_"
    nm = np.array(names + ["-"])
    lab = nm[idmap]
    out = {}
    skin = (lab == pre + "skin")
    hair = np.isin(lab, [pre + "hair_shell", pre + "hair"])
    out["face"] = stats(c[skin & near & (yy < face_c[1] + head_r * 0.45) & (xx > face_c[0] - head_r * 0.55)])
    out["hair"] = stats(c[hair])
    out["neck"] = stats(c[skin & (yy > face_c[1] + head_r * 0.6) & (yy < face_c[1] + head_r * 2.0)
                          & (np.abs(xx - face_c[0]) < head_r * 1.2)])
    return out


# ----------------------------------------------------------------------------------------


def render(who, p, ss=2):
    s = engine.Scene()
    pts = player.build(s, who, "alto", "G4", hold=dict(head_yaw=p["head_yaw"], head_pitch=p["head_pitch"],
                                                      head_roll=p["head_roll"]))
    s.parts = [q for q in s.parts if q["mat"].startswith(who + "_")]
    # the face's centre: a little under the eyes
    eyes = [q for q in s.parts if q["mat"] == who + "_eye"][0]
    face = eyes["pos"][np.unique(eyes["tris"])].mean(0) + np.array([0, -3.0, 0])
    fx, fy, fh = FACE_AT[who]
    dist = p["head_cm"] / (fh / H) / (2 * np.tan(np.radians(15)))
    a, e = np.radians(p["cam_az"]), p["cam_el"]
    eye = face + dist * np.array([np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)])
    cam = Camera(eye, face, fov=30, shift=(fx / W - 0.5, fy / H - 0.5))
    L = arcus_light(p)
    img, (idmap, names) = engine.render(s, cam, W, H, L, ss=ss, shadow_center=tuple(face - [0, 20, 0]),
                                        shadow_half=60, bg=tuple(p["bg"]), ao_radius=2.0, bloom=0.05,
                                        vignette=0.0, exposure=p["exposure"], verbose=False, ids=True)
    sx, sy, _ = cam.project(face[None, :], W, H)
    return img, idmap, names, (float(sx[0]), float(sy[0])), fh * 0.5


def main():
    work, who = sys.argv[1], sys.argv[2]
    p = dict(ARCUS)
    if len(sys.argv) > 3:
        o = json.loads(sys.argv[3])
        for k, v in o.items():
            if k.startswith("look."):
                F.LOOK[who][k[5:]] = tuple(v) if isinstance(v, list) else v
            else:
                p[k] = v
    os.makedirs(os.path.join(work, "calib"), exist_ok=True)
    ref = np.asarray(Image.open(os.path.join(work, f"ref-arcus-{who}.png")).convert("RGB"))[:H, :W]
    img, idmap, names, fc, hr_ = render(who, p)
    Image.fromarray(img).save(os.path.join(work, "calib", f"{who}.png"))
    pair = np.concatenate([ref, img], 1)
    Image.fromarray(pair).save(os.path.join(work, "calib", f"{who}-pair.png"))
    a, b = ref_regions(ref, who), our_regions(img, idmap, names, who, fc, hr_)
    res = {}
    for k in ("face", "hair", "neck"):
        d = de2000(a[k]["lab"], b[k]["lab"])
        res[k] = d
        print(f"{k:5s} app L {a[k]['lab'][0]:5.1f} a {a[k]['lab'][1]:5.1f} b {a[k]['lab'][2]:5.1f}"
              f" | ours L {b[k]['lab'][0]:5.1f} a {b[k]['lab'][1]:5.1f} b {b[k]['lab'][2]:5.1f}"
              f" | dE00 {d:5.2f} | model {a[k]['model']:.2f}/{b[k]['model']:.2f}"
              f" sheen {a[k]['sheen']:.2f}/{b[k]['sheen']:.2f} | n {a[k]['n']}/{b[k]['n']}")
    print(f"mean dE00 {np.mean(list(res.values())):.2f}")
    with open(os.path.join(work, "calib", f"{who}.json"), "w") as f:
        json.dump(dict(params=p, look=F.LOOK[who], dE=res, app={k: dict(lab=list(map(float, v["lab"])), model=v["model"]) for k, v in a.items()},
                       ours={k: dict(lab=list(map(float, v["lab"])), model=v["model"]) for k, v in b.items()}), f, indent=1)


if __name__ == "__main__":
    main()
