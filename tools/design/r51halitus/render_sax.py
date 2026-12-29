"""Round 51, Halitus: path-traces the saxophone (Mitsuba 3, no denoiser, no picture from
anywhere: geometry, measured metal constants and lamps). MITSUBA_LIB names the folder the
package is installed in when it is not in the interpreter's own.

render_sax.py <alto|tenor> <rest|active|a sounding MIDI note|down,elem,...> <out prefix> [scale] [spp] [x0,y0,x1,y1]
"""
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
if os.environ.get("MITSUBA_LIB"):
    sys.path.insert(0, os.environ["MITSUBA_LIB"])
import numpy as np  # noqa: E402

import mitsuba as mi  # noqa: E402

mi.set_variant("cuda_ad_rgb")
import light  # noqa: E402
import sax_build  # noqa: E402


def mat(d):
    return mi.load_dict(d)


def materials():
    lac = lambda a: {"type": "roughconductor", "material": "none", "alpha": a}
    out = dict(
        tube=light.lacquer(.030), body=light.lacquer(.022), key=light.lacquer(.014), inner=light.lacquer(.045, deep=True),
        pad={"type": "twosided", "b": {"type": "roughplastic", "diffuse_reflectance": {"type": "rgb", "value": [.20, .095, .045]}, "alpha": .35}},
        rubber={"type": "twosided", "b": {"type": "roughplastic", "diffuse_reflectance": {"type": "rgb", "value": [.012, .012, .013]}, "alpha": .13}},
        cork={"type": "twosided", "b": {"type": "diffuse", "reflectance": {"type": "rgb", "value": [.46, .27, .15]}}},
        reed={"type": "twosided", "b": {"type": "roughplastic", "diffuse_reflectance": {"type": "rgb", "value": [.72, .52, .24]}, "alpha": .3}},
        pearl={"type": "twosided", "b": {"type": "roughplastic", "diffuse_reflectance": {"type": "rgb", "value": [.80, .77, .72]}, "alpha": .06, "nonlinear": True}},
        steel={"type": "twosided", "b": {"type": "principled", "base_color": {"type": "rgb", "value": [.035, .036, .04]}, "roughness": .32, "specular": .5}},
    )
    out["satin"] = light.lacquer(.15, k=.85)
    out["plate"] = light.lacquer(.040, k=.56)
    out["shut"] = light.lacquer(.030, k=.42)
    out["bell"] = light.engraved()
    out["pearl"] = light.nacre()
    del lac
    return {k: mat(v) for k, v in out.items()}


def mesh(name, m, bsdf):
    p, t, n, uv = m
    f32 = lambda q: mi.TensorXf(np.ascontiguousarray(np.asarray(q, np.float32)))
    me = mi.Mesh(name, mi.TensorXu(np.ascontiguousarray(np.asarray(t, np.uint32))), f32(p), f32(n), f32(uv))
    me.set_bsdf(bsdf)
    return me


def merge(ms):
    import geo
    return geo.concat([(np.asarray(a, float), np.asarray(b, np.int64), np.asarray(c, float), np.asarray(d, float)) for a, b, c, d in ms])


ACTIVE = ("hFs pF pE pEb pD smC B bis A G Gs Fs F E D Eb C Cs lB lBb sC sBb oct1 oct2 "
          "t1 tbis t2 t3 tGs tCs tB tBb r1 r2 r3 tEb tC palmD palmEb palmF sideE sideC sideBb tOct").split()


SHUTS = tuple("smC B bis A G Fs F E D C lB lBb".split())     # the cups that stand open until they are closed


def scene_of(inst, down, W, H, cam, spp):
    b = sax_build.build(inst, down)
    M = materials()
    groups = {}
    for elem, mt, m in b.out:
        if elem in ("guard", "tEb", "tC") and mt in ("body", "key"):
            mt = "plate"            # flat to the lamp: a softer, deeper lacquer, or they burn out
        if elem == "tFs" and mt == "key":
            mt = "satin"
        if mt == "key" and elem in down and elem in SHUTS:
            mt = "shut"             # a cup a finger has closed goes into the shade: said louder than life
        groups.setdefault((elem, mt), []).append(m)
    d = {"type": "scene", "integrator": {"type": "aov", "aovs": "si:shape_index,dd:depth", "img": {"type": "path", "max_depth": 9}}}
    keys = []
    for (elem, mt), ms in groups.items():
        keys.append((elem, mt))
        d[f"s{len(keys):03d}_{elem}_{mt}"] = mesh(f"{elem}_{mt}", merge(ms), M[mt])
    d["env"] = light.env()
    d["sensor"] = cam_dict(cam, W, H, spp)
    return b, d, keys


def cut_out(acc, d, spp):
    """The instrument alone, light times cover: the lamps seen past it are taken away with a
    second pass of cover only (no lamp: a ray that meets nothing has no alpha) and the
    lamps' own picture."""
    e = {k: v for k, v in d.items() if k != "env"}
    e["integrator"] = {"type": "path", "max_depth": 2}
    e["dark"] = {"type": "point", "position": [0, 0, 300], "intensity": 1.0}
    sc = mi.load_dict(e)
    n = max(1, spp // 64)
    a = sum(np.array(mi.render(sc, spp=min(spp, 64), seed=i))[..., 3] for i in range(n)) / n
    sky = np.array(mi.render(mi.load_dict({"type": "scene", "integrator": {"type": "path", "max_depth": 2}, "env": d["env"], "sensor": d["sensor"]}), spp=16))
    a = np.clip(a, 0, 1)
    acc[..., :3] = np.maximum(acc[..., :3] - (1 - a[..., None]) * sky[..., :3], 0)
    acc[..., :3] *= (a > 1e-3)[..., None]
    acc[..., 3] = a
    return acc


def owners(d, passes=9):
    """Whose pixel each is: the shape most rays of the pixel meet first (-1: none)."""
    e = {k: v for k, v in d.items() if k != "env"}
    e["integrator"] = {"type": "aov", "aovs": "si:shape_index,dd:depth"}
    e["sensor"] = dict(d["sensor"], film=dict(d["sensor"]["film"], rfilter={"type": "box"}))
    sc = mi.load_dict(e)
    v = []
    for i in range(passes):
        im = np.array(mi.render(sc, spp=1, seed=100 + i))
        hit = im[..., -1] > 0
        v.append(np.where(hit, np.round(im[..., -2]) - 1, -1).astype(np.int16))
    v = np.sort(np.stack(v), 0)
    best, cnt = v[0].copy(), np.zeros(v[0].shape, int)
    for i in range(passes):
        c = (v == v[i]).sum(0)
        best = np.where(c > cnt, v[i], best)
        cnt = np.maximum(c, cnt)
    return best


def cam_dict(cam, W, H, spp):
    """Seen from far (a long lens): `cam` = (centre x, centre y, height in cm, lean deg)."""
    cx, cy, hcm, lean = cam
    dist = 420.0
    T = mi.ScalarTransform4f
    a = np.radians(lean)
    up = [float(np.sin(a)), float(np.cos(a)), 0.0]
    fov = 2 * np.degrees(np.arctan(hcm / 2 / dist))
    return {"type": "perspective", "fov": float(fov), "fov_axis": "y", "near_clip": 10.0, "far_clip": 2000.0,
            "to_world": T().look_at(origin=[cx + 0, cy + 0, dist], target=[cx, cy, 0], up=up),
            "film": {"type": "hdrfilm", "width": W, "height": H, "pixel_format": "rgba", "rfilter": {"type": "gaussian"}},
            "sampler": {"type": "independent", "sample_count": spp}}


CAMS = dict(alto=(8.4, 25.3, 69.0, 0.0), tenor=(12.1, 33.6, 89.2, 0.0))


def main():
    inst, state, out = sys.argv[1:4]
    scale = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    spp = int(sys.argv[5]) if len(sys.argv) > 5 else 64
    down = () if state == "rest" else (ACTIVE if state == "active" else state.split(","))
    W, H = int(442 * scale), int(526 * scale)
    crop = [float(q) for q in sys.argv[6].split(",")] if len(sys.argv) > 6 else None
    t = time.time()
    if state.isdigit():                 # a sounding note: its fingering
        import fingering
        down = tuple(sorted(fingering.of(inst, int(state))["down"]))
    b, d, keys = scene_of(inst, down, W, H, CAMS[inst], spp)
    if crop:
        f = d["sensor"]["film"]
        x0, y0, x1, y1 = crop
        f["crop_offset_x"], f["crop_offset_y"] = int(x0 * W), int(y0 * H)
        f["crop_width"], f["crop_height"] = int((x1 - x0) * W), int((y1 - y0) * H)
    sc = mi.load_dict(d)
    print("built", round(time.time() - t, 1), "s;", len(keys), "shapes", flush=True)
    acc = None
    n = max(1, spp // 64)
    for i in range(n):
        im = np.array(mi.render(sc, spp=min(spp, 64), seed=i))
        acc = im if acc is None else acc + im
    acc /= n
    acc = cut_out(acc, d, spp)
    own = owners(d) if not crop else np.zeros(1)
    np.savez_compressed(out + ".npz", im=acc[..., :4].astype(np.float16), own=own, keys=np.array([f"{a}|{m}" for a, m in keys]))
    import tone
    tone.save(acc, out + ".png")
    print("done", round(time.time() - t, 1), "s", acc.shape, flush=True)


if __name__ == "__main__":
    main()
