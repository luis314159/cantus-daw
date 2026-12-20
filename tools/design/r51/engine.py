"""Round 51 design: a scene of meshes and its render (raster, shadow, occlusion, light,
reflection in the floor, bloom, depth of field, tone). Units are centimetres, y up.
"""
import os
import time

import numpy as np

import rast
import shade as sh


class Scene:
    def __init__(self):
        self.parts = []
        self.mats = {}

    def mat(self, name, m):
        self.mats[name] = m
        return name

    def add(self, pos, tris, mat, normals=None, uv=None, col=None, mirror=True, smooth=True):
        pos = np.asarray(pos, float)
        tris = np.asarray(tris, np.int64)
        if len(tris) == 0:
            return
        if not smooth:
            # flat facets: split vertices
            pos = pos[tris].reshape(-1, 3)
            if uv is not None:
                uv = np.asarray(uv)[tris].reshape(-1, 2)
            if col is not None:
                col = np.asarray(col)[tris].reshape(-1, 3)
            tris = np.arange(len(pos)).reshape(-1, 3)
            normals = None
        if normals is None:
            normals = rast.vnormals(pos, tris)
        self.parts.append(dict(pos=pos, tris=tris, n=np.asarray(normals, float), mat=mat,
                               uv=None if uv is None else np.asarray(uv, float),
                               col=None if col is None else np.asarray(col, float),
                               mirror=mirror))

    def merged(self, only_mirror=False, mirror_y=None):
        P, T, N, UV, C, M = [], [], [], [], [], []
        names = list(self.mats.keys())
        off = 0
        for p in self.parts:
            if only_mirror and not p["mirror"]:
                continue
            pos, tris, n = p["pos"], p["tris"], p["n"]
            if mirror_y is not None:
                pos = pos.copy()
                pos[:, 1] = 2 * mirror_y - pos[:, 1]
                n = n.copy()
                n[:, 1] = -n[:, 1]
                tris = tris[:, ::-1]
            P.append(pos)
            T.append(tris + off)
            N.append(n)
            UV.append(p["uv"] if p["uv"] is not None else np.zeros((len(pos), 2)))
            C.append(p["col"] if p["col"] is not None else np.ones((len(pos), 3)))
            M.append(np.full(len(tris), names.index(p["mat"])))
            off += len(pos)
        return (np.concatenate(P), np.concatenate(T), np.concatenate(N), np.concatenate(UV),
                np.concatenate(C), np.concatenate(M), names)


def sample_tex(tex, uv):
    h, w = tex.shape[:2]
    u = np.clip(uv[:, 0] % 1.0, 0, 1) * (w - 1)
    v = np.clip(1 - (uv[:, 1] % 1.0), 0, 1) * (h - 1)
    x0 = np.floor(u).astype(int)
    y0 = np.floor(v).astype(int)
    x1 = np.minimum(x0 + 1, w - 1)
    y1 = np.minimum(y0 + 1, h - 1)
    fx = (u - x0)
    fy = (v - y0)
    if tex.ndim == 3:
        fx, fy = fx[:, None], fy[:, None]
    return (tex[y0, x0] * (1 - fx) * (1 - fy) + tex[y0, x1] * fx * (1 - fy)
            + tex[y1, x0] * (1 - fx) * fy + tex[y1, x1] * fx * fy)


def _gbuffer(scene_arrays, cam, W, H, mats_obj, persp=True):
    P, T, N, UV, C, M, names = scene_arrays
    sx, sy, sz = cam.project(P, W, H)
    alpha_mats = [i for i, n in enumerate(names) if mats_obj[n].alpha_tex is not None]
    alpha_fn = None
    if alpha_mats:
        def alpha_fn(tt, b1, b2):
            keep = np.ones(len(tt), bool)
            mm = M[tt]
            for i in alpha_mats:
                s = mm == i
                if not s.any():
                    continue
                v = T[tt[s]]
                uv = (UV[v[:, 0]] * (1 - b1[s] - b2[s])[:, None] + UV[v[:, 1]] * b1[s][:, None]
                      + UV[v[:, 2]] * b2[s][:, None])
                a = sample_tex(mats_obj[names[i]].alpha_tex, uv)
                keep[s] = a > 0.5
            return keep
    depth, tri, b1, b2 = rast.raster(sx, sy, sz, T, W, H, persp=persp, alpha=alpha_fn)
    return depth, tri, b1, b2


def shadow_map(arrays, light, center, half, res=2048):
    P, T = arrays[0], arrays[1]
    oc = rast.Ortho(np.asarray(center) + light.key_dir * 600.0, center, half)
    sx, sy, sz = oc.project(P, res, res)
    depth, _, _, _ = rast.raster(sx, sy, sz, T, res, res, persp=False)
    return oc, depth


def shadow_lookup(oc, smap, Pw, res, bias=0.6, soft=1.5):
    sx, sy, sz = oc.project(Pw, res, res)
    lit = np.zeros(len(Pw))
    taps = [(-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1),
            (-2, 0), (2, 0), (0, -2), (0, 2)]
    for dx, dy in taps:
        x = np.clip((sx + dx * soft).astype(int), 0, res - 1)
        y = np.clip((sy + dy * soft).astype(int), 0, res - 1)
        lit += (sz - bias <= smap[y, x]).astype(float)
    inside = (sx >= 0) & (sx < res) & (sy >= 0) & (sy < res)
    return np.where(inside, lit / len(taps), 1.0)


def ssao(depth, cam, H, radius=6.0, k=12, strength=1.0):
    """Ambient occlusion from the view depth (a cheap screen-space estimate)."""
    Hh, Ww = depth.shape
    focal = Hh / (2.0 * np.tan(np.radians(cam.fov) * 0.5))
    z = np.where(np.isfinite(depth), depth, 1e6)
    rng = np.random.default_rng(7)
    occ = np.zeros_like(z)
    ys, xs = np.mgrid[0:Hh, 0:Ww]
    rpx = np.clip(radius * focal / z, 1.5, 60.0)
    for i in range(k):
        a = 2 * np.pi * (i + rng.random()) / k
        rr = (0.3 + 0.7 * ((i * 7) % k) / k)
        dx = (np.cos(a) * rr * rpx).astype(int)
        dy = (np.sin(a) * rr * rpx).astype(int)
        sx_ = np.clip(xs + dx, 0, Ww - 1)
        sy_ = np.clip(ys + dy, 0, Hh - 1)
        zs = z[sy_, sx_]
        dz = z - zs
        occ += ((dz > 0.4) & (dz < radius * 2.5)).astype(float) * np.clip(1 - dz / (radius * 3), 0, 1)
    ao = 1 - strength * occ / k
    return np.clip(ao, 0.25, 1.0)


def shade_pass(arrays, tri, b1, b2, cam, W, H, scene, light, shadow=None, ao_img=None):
    P, T, N, UV, C, M, names = arrays
    m = tri >= 0
    t = tri[m]
    v = T[t]
    w1 = b1[m][:, None]
    w2 = b2[m][:, None]
    w0 = 1 - w1 - w2
    Pw = P[v[:, 0]] * w0 + P[v[:, 1]] * w1 + P[v[:, 2]] * w2
    Nw = sh.nrm(N[v[:, 0]] * w0 + N[v[:, 1]] * w1 + N[v[:, 2]] * w2)
    Vw = sh.nrm(cam.eye[None, :] - Pw)
    flip = (Nw * Vw).sum(-1) < 0
    Nw[flip] = -Nw[flip]
    UVw = UV[v[:, 0]] * w0 + UV[v[:, 1]] * w1 + UV[v[:, 2]] * w2
    Cw = C[v[:, 0]] * w0 + C[v[:, 1]] * w1 + C[v[:, 2]] * w2
    mm = M[t]
    # looked up half a centimetre out along the normal: a face's curves no longer shadow
    # themselves in blotches (acne) where the key grazes them
    lit = np.ones(len(t)) if shadow is None else shadow(Pw + Nw * 0.5)
    ao = np.ones(len(t)) if ao_img is None else ao_img[m]
    out = np.zeros((len(t), 3))
    for i, name in enumerate(names):
        s = mm == i
        if not s.any():
            continue
        mat = scene.mats[name]
        alb = None
        if mat.tex is not None:
            alb = sample_tex(mat.tex, UVw[s]) * Cw[s]
        elif (Cw[s] != 1).any():
            alb = mat.albedo[None, :] * Cw[s]
        out[s] = sh.shade(Pw[s], Nw[s], Vw[s], mat, light, lit[s], ao[s], albedo=alb)
    img = np.zeros((H, W, 3))
    img[m] = out
    return img, m, Pw, mm


RECEIVE = ("brass", "nickel", "pearl", "pad", "rubber", "cork", "reed", "lacquer")


def contact_shadow(arrays, tri, b1, b2, m, Pw, mm, Hs, Ws, R=1.4, stride=4, k=16):
    """Pass 10 (the coordinator: the right hand «looks pasted on»): the fingers' contact shadow
    on the horn. Per pixel of a metal, a pearl or a pad within `R` cm of a hand, the share of
    its hemisphere the hand's skin leaves open (rays through an occupancy grid of the hands,
    `cavity.vertex_ao`), on a grid of every `stride` pixels, spread back by a blur. Returns a
    factor (Hs,Ws) that multiplies the whole colour, reflections included (the brass under a
    finger reflects the finger, not the room's light), or None when no hand is near."""
    import cavity
    P, T, N, _, _, M, names = arrays
    occ = [i for i, n in enumerate(names) if n.endswith("skin_hand") or n.endswith("_nail")]
    rec = [i for i, n in enumerate(names) if n in RECEIVE]
    if not occ or not rec:
        return None
    Th = T[np.isin(M, occ)]
    hp = P[np.unique(Th)]
    lo, hi = hp.min(0) - R, hp.max(0) + R
    yy, xx = np.nonzero(m)
    sel = np.isin(mm, rec) & (yy % stride == 0) & (xx % stride == 0)
    sel &= ((Pw >= lo) & (Pw <= hi)).all(1)
    idx = np.nonzero(sel)[0]
    if len(idx) == 0:
        return None
    t = tri[yy[idx], xx[idx]]
    v = T[t]
    w1 = b1[yy[idx], xx[idx]][:, None]
    w2 = b2[yy[idx], xx[idx]][:, None]
    Nw = sh.nrm(N[v[:, 0]] * (1 - w1 - w2) + N[v[:, 1]] * w1 + N[v[:, 2]] * w2)
    q = Pw[idx]
    ao = np.ones(len(idx))
    # bins of 5 cm: each its own small grid (two hands apart would make one huge one)
    key = np.floor((q - lo) / 5.0).astype(int)
    _, inv = np.unique(key, axis=0, return_inverse=True)
    for b in range(inv.max() + 1):
        j = np.nonzero(inv.ravel() == b)[0]
        ao[j] = cavity.vertex_ao(q[j], Nw[j], [(P, Th)], R=R, voxel=0.07, k=k)
    if ao.min() > 0.999:
        return None
    acc = np.zeros((Hs, Ws))
    wt = np.zeros((Hs, Ws))
    acc[yy[idx], xx[idx]] = 1.0 - ao
    wt[yy[idx], xx[idx]] = 1.0
    sg = stride * 0.9
    occl = sh.blur(acc, sg) / np.maximum(sh.blur(wt, sg), 1e-6)
    f = np.ones((Hs, Ws))
    rm = np.zeros((Hs, Ws), bool)
    rm[m] = np.isin(mm, rec)
    f[rm] = np.clip(1.0 - 1.25 * occl[rm], 0.3, 1.0)
    return f


def render(scene, cam, W, H, light, ss=2, shadow_center=(0, 80, 0), shadow_half=120.0,
           ao=True, ao_radius=5.0, bg=None, floor=None, bloom=0.35, dof=None, vignette=0.35,
           exposure=1.0, verbose=True, grade=None, ids=False, contact=True):
    """The picture as sRGB uint8 (H,W,3). `floor`: (y, reflectivity, blur px) to mirror the
    scene in a glossy floor. `dof`: (focus depth cm, strength) for a soft background.
    `bg`: a function (rays (H,W,3)) -> linear colour, or a colour."""
    t0 = time.time()
    Ws, Hs = W * ss, H * ss
    arrays = scene.merged()
    depth, tri, b1, b2 = _gbuffer(arrays, cam, Ws, Hs, scene.mats)
    if verbose:
        print(f"  raster {time.time() - t0:.1f}s, {len(arrays[1])} tris")
    # alpha-tested cards (hair, brows, lashes) cast no shadow: whole quads in the map, they
    # threw hard shapes over the face (the app lights a head of hair as one smooth shell)
    names0 = arrays[6]
    amats = [i for i, n in enumerate(names0) if scene.mats[n].alpha_tex is not None]
    sh_arr = (arrays[0], arrays[1][~np.isin(arrays[5], amats)]) if amats else arrays
    oc, smap = shadow_map(sh_arr, light, np.asarray(shadow_center, float), shadow_half)

    def shadow(Pw):
        return shadow_lookup(oc, smap, Pw, 2048, bias=0.9 * shadow_half / 120.0, soft=2.4)
    # the occlusion smoothed a little: raw, its samples blotch a face seen close
    ao_img = np.clip(sh.blur(ssao(depth, cam, Hs, radius=ao_radius * 1.0), 1.5 * ss), 0.25, 1.0) if ao else None
    img, m, Pw, mm = shade_pass(arrays, tri, b1, b2, cam, Ws, Hs, scene, light, shadow, ao_img)
    if contact and not os.environ.get("R51_NO_CONTACT"):
        cf = contact_shadow(arrays, tri, b1, b2, m, Pw, mm, Hs, Ws)
        if cf is not None:
            img = img * cf[..., None]
            if verbose:
                print(f"  contact {time.time() - t0:.1f}s")
    if ids:
        idmap = np.full((Hs, Ws), -1, int)
        idmap[m] = mm
        idmap = (idmap[::ss, ::ss], list(arrays[6]))
    if verbose:
        print(f"  shade {time.time() - t0:.1f}s")
    if floor is not None:
        fy, refl, fblur = floor
        names = arrays[6]
        is_floor = np.zeros((Hs, Ws), bool)
        floor_ids = [i for i, n in enumerate(names) if n.startswith("floor")]
        is_floor[m] = np.isin(mm, floor_ids)
        marr = scene.merged(only_mirror=True, mirror_y=fy)
        # keep only what is above the floor (the mirrored copies of things below are dropped)
        d2, t2, c1, c2 = _gbuffer(marr, cam, Ws, Hs, scene.mats)
        mimg, mm2, _, _ = shade_pass(marr, t2, c1, c2, cam, Ws, Hs, scene, light, None, None)
        valid = mm2 & is_floor & (d2 > depth)
        # the mirrored brass's sharpest glints held down: unblurred by the floor's own
        # roughness they came through as bright specks on the boards
        mimg = np.minimum(mimg, 0.3)
        mimg = sh.blur(mimg * valid[..., None], fblur * ss)
        wv = sh.blur(valid.astype(float), fblur * ss)[..., None]
        mimg = mimg / np.maximum(wv, 1e-3) * np.clip(wv * 1.5, 0, 1)
        img = img + mimg * refl * is_floor[..., None]
        if verbose:
            print(f"  mirror {time.time() - t0:.1f}s")
    if bg is not None:
        if callable(bg):
            back = bg(cam.ray(Ws, Hs))
        else:
            back = np.broadcast_to(np.array(bg, float), (Hs, Ws, 3))
        img[~m] = back[~m]
    if dof is not None:
        fz, strength = dof
        zz = np.where(np.isfinite(depth), depth, 5000.0)
        coc = np.clip(np.abs(zz - fz) / fz * strength, 0, 1)
        # the out-of-focus pixels blurred among themselves only (weighted by their own
        # blur): a sharp hand in front of a soft curtain lends it none of its colour, so no
        # halo rings the hand (sheet 09, pass 6)
        w = coc[..., None]
        num = sh.blur(img * w, 6 * ss)
        den = sh.blur(np.repeat(w, 3, axis=2), 6 * ss)
        b = np.where(den > 1e-3, num / np.maximum(den, 1e-3), img)
        img = img * (1 - w) + b * w
    img = img * exposure
    if bloom > 0:
        hi = np.clip(img - 1.0, 0, None)
        img = img + (sh.blur(hi, 4 * ss) * 0.6 + sh.blur(hi, 16 * ss) * 0.4) * bloom
    if grade is not None:
        img = grade(img)
    img = sh.downsample(img, ss)
    if vignette > 0:
        yy, xx = np.mgrid[0:H, 0:W]
        r = np.hypot((xx - W / 2) / (W / 2), (yy - H / 2) / (H / 2))
        img = img * (1 - vignette * sh.smooth(0.55, 1.45, r))[..., None]
    out = sh.to_srgb(sh.aces(img))
    if verbose:
        print(f"  done {time.time() - t0:.1f}s")
    if ids:
        return (out * 255 + 0.5).astype(np.uint8), idmap
    return (out * 255 + 0.5).astype(np.uint8), sh.downsample(depth, ss) if True else None
