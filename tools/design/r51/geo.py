"""Round 51 design: mesh primitives in cm (tubes swept along a path, lathes, boxes, discs)."""
import numpy as np


def nrm(v):
    v = np.asarray(v, float)
    return v / max(np.linalg.norm(v), 1e-12)


def rot(axis, deg):
    u = nrm(axis)
    a = np.radians(deg)
    K = np.array([[0, -u[2], u[1]], [u[2], 0, -u[0]], [-u[1], u[0], 0]])
    return np.eye(3) + np.sin(a) * K + (1 - np.cos(a)) * K @ K


def between(a, b):
    a, b = nrm(a), nrm(b)
    ax = np.cross(a, b)
    c = np.clip(a @ b, -1, 1)
    if np.linalg.norm(ax) < 1e-8:
        if c > 0:
            return np.eye(3)
        p = np.cross(a, [1, 0, 0])
        if np.linalg.norm(p) < 1e-6:
            p = np.cross(a, [0, 1, 0])
        return rot(p, 180)
    return rot(ax, np.degrees(np.arccos(c)))


def grid_tris(rows, cols, wrap=True):
    """Quads between `rows` rings of `cols` points (wrapping around)."""
    t = []
    cc = cols if wrap else cols - 1
    for i in range(rows - 1):
        for j in range(cc):
            a = i * cols + j
            b = i * cols + (j + 1) % cols
            c = (i + 1) * cols + j
            d = (i + 1) * cols + (j + 1) % cols
            t.append((a, c, b))
            t.append((b, c, d))
    return np.array(t, np.int64).reshape(-1, 3)


def frames(path, up=None):
    """Parallel-transport frames along a polyline: tangents, normals, binormals."""
    path = np.asarray(path, float)
    n = len(path)
    tan = np.zeros_like(path)
    tan[1:-1] = path[2:] - path[:-2]
    tan[0] = path[1] - path[0]
    tan[-1] = path[-1] - path[-2]
    tan = tan / np.linalg.norm(tan, axis=1, keepdims=True)
    u = np.asarray(up if up is not None else (0, 0, 1), float)
    if abs(u @ tan[0]) > 0.95:
        u = np.array([1.0, 0, 0])
    nn = np.zeros_like(path)
    nn[0] = nrm(u - tan[0] * (u @ tan[0]))
    for i in range(1, n):
        R = between(tan[i - 1], tan[i])
        v = R @ nn[i - 1]
        nn[i] = nrm(v - tan[i] * (v @ tan[i]))
    bb = np.cross(tan, nn)
    return tan, nn, bb


def sweep(path, radii, n=32, up=None, cap0=False, cap1=False, squash=None, phase=0.0):
    """A tube along `path` (K,3) with radius per point; `squash` (K,) scales the normal axis
    (an oval section). Returns pos, tris, normals, uv."""
    path = np.asarray(path, float)
    radii = np.broadcast_to(np.asarray(radii, float), (len(path),))
    tan, nn, bb = frames(path, up)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False) + phase
    ca, sa = np.cos(a), np.sin(a)
    sq = np.ones(len(path)) if squash is None else np.broadcast_to(np.asarray(squash, float), (len(path),))
    pos = (path[:, None, :] + radii[:, None, None] * (ca[None, :, None] * nn[:, None, :] * sq[:, None, None]
                                                      + sa[None, :, None] * bb[:, None, :]))
    nor = ca[None, :, None] * nn[:, None, :] / np.maximum(sq[:, None, None], 1e-3) + sa[None, :, None] * bb[:, None, :]
    # account for the radius changing along the path (a cone's normals lean)
    dr = np.gradient(radii)
    seg = np.linalg.norm(np.gradient(path, axis=0), axis=1)
    slope = (dr / np.maximum(seg, 1e-6))[:, None, None]
    nor = nor - slope * tan[:, None, :]
    nor = nor / np.linalg.norm(nor, axis=2, keepdims=True)
    K = len(path)
    pos = pos.reshape(-1, 3)
    nor = nor.reshape(-1, 3)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    uv = np.stack(np.meshgrid(np.arange(n) / n, s / 10.0), -1).reshape(-1, 2)
    tris = grid_tris(K, n)
    if cap0 or cap1:
        extra_p, extra_n, extra_t, extra_uv = [], [], [], []
        base = len(pos)
        for end, flag, sign in ((0, cap0, -1), (K - 1, cap1, 1)):
            if not flag:
                continue
            c = base + len(extra_p)
            extra_p.append(path[end])
            extra_n.append(tan[end] * sign)
            extra_uv.append((0, 0))
            ring0 = end * n
            for j in range(n):
                extra_p.append(pos[ring0 + j])
                extra_n.append(tan[end] * sign)
                extra_uv.append((0, 0))
            for j in range(n):
                a_, b_ = c + 1 + j, c + 1 + (j + 1) % n
                extra_t.append((c, a_, b_) if sign > 0 else (c, b_, a_))
        pos = np.concatenate([pos, np.array(extra_p)])
        nor = np.concatenate([nor, np.array(extra_n)])
        uv = np.concatenate([uv, np.array(extra_uv, float)])
        tris = np.concatenate([tris, np.array(extra_t, np.int64)])
    return pos, tris, nor, uv


def lathe(profile, origin=(0, 0, 0), axis=(0, 1, 0), n=48, ref=None, smooth_normals=True):
    """Revolve a profile [(r, h), …] about an axis through origin."""
    prof = np.asarray(profile, float)
    ax = nrm(axis)
    r0 = np.asarray(ref if ref is not None else (1, 0, 0), float)
    if abs(r0 @ ax) > 0.9:
        r0 = np.array([0.0, 0, 1])
    e1 = nrm(r0 - ax * (r0 @ ax))
    e2 = np.cross(ax, e1)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    ring = np.cos(a)[:, None] * e1 + np.sin(a)[:, None] * e2
    pos = (np.asarray(origin, float)[None, None, :] + prof[:, 1][:, None, None] * ax
           + prof[:, 0][:, None, None] * ring[None, :, :])
    # profile normals
    d = np.gradient(prof, axis=0)
    pn = np.stack([d[:, 1], -d[:, 0]], 1)
    pn = pn / np.maximum(np.linalg.norm(pn, axis=1, keepdims=True), 1e-9)
    nor = pn[:, 0][:, None, None] * ring[None] + pn[:, 1][:, None, None] * ax
    uv = np.stack(np.meshgrid(np.arange(n) / n, np.arange(len(prof)) / max(len(prof) - 1, 1)), -1)
    return pos.reshape(-1, 3), grid_tris(len(prof), n), nor.reshape(-1, 3), uv.reshape(-1, 2)


def box(center, size, R=None):
    c = np.asarray(center, float)
    sx, sy, sz = np.asarray(size, float) / 2
    R = np.eye(3) if R is None else R
    faces = []
    P, T, N = [], [], []
    for axis in range(3):
        for sgn in (-1, 1):
            nvec = np.zeros(3)
            nvec[axis] = sgn
            u = np.zeros(3)
            u[(axis + 1) % 3] = 1
            v = np.cross(nvec, u)
            half = np.array([sx, sy, sz])
            corners = []
            for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                p = nvec * half + u * half * a + v * half * b
                corners.append(c + R @ p)
            base = len(P)
            P += corners
            N += [R @ nvec] * 4
            T += [(base, base + 1, base + 2), (base, base + 2, base + 3)]
    del faces
    return np.array(P), np.array(T, np.int64), np.array(N), np.zeros((len(P), 2))


def disc(center, normal, radius, n=40, ref=None):
    c = np.asarray(center, float)
    ax = nrm(normal)
    r0 = np.asarray(ref if ref is not None else (1, 0, 0), float)
    if abs(r0 @ ax) > 0.9:
        r0 = np.array([0.0, 1, 0])
    e1 = nrm(r0 - ax * (r0 @ ax))
    e2 = np.cross(ax, e1)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    P = [c] + [c + radius * (np.cos(t) * e1 + np.sin(t) * e2) for t in a]
    T = [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)]
    return np.array(P), np.array(T, np.int64), np.tile(ax, (n + 1, 1)), np.zeros((n + 1, 2))


def sphere(center, radius, n=16, scale=(1, 1, 1)):
    prof = [(radius * np.sin(t), -radius * np.cos(t)) for t in np.linspace(0, np.pi, n)]
    p, t, nn, uv = lathe(prof, center, (0, 1, 0), n * 2)
    p = np.asarray(center) + (p - np.asarray(center)) * np.asarray(scale)
    return p, t, nn, uv


def bezier(pts, k=40):
    pts = np.asarray(pts, float)
    t = np.linspace(0, 1, k)[:, None]
    n = len(pts) - 1
    from math import comb
    out = np.zeros((k, pts.shape[1]))
    for i, p in enumerate(pts):
        out += comb(n, i) * (1 - t) ** (n - i) * t ** i * p
    return out


def resample(path, step):
    path = np.asarray(path, float)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    m = max(2, int(np.ceil(s[-1] / step)) + 1)
    ss = np.linspace(0, s[-1], m)
    return np.stack([np.interp(ss, s, path[:, k]) for k in range(path.shape[1])], 1), ss / s[-1]


def xform(mesh, R=None, t=None, s=1.0):
    p, tr, n, uv = mesh
    R = np.eye(3) if R is None else R
    t = np.zeros(3) if t is None else np.asarray(t, float)
    return (p * s) @ R.T + t, tr, n @ R.T, uv


def concat(meshes):
    P, T, N, UV = [], [], [], []
    off = 0
    for p, t, n, uv in meshes:
        P.append(p)
        T.append(t + off)
        N.append(n)
        UV.append(uv)
        off += len(p)
    return np.concatenate(P), np.concatenate(T), np.concatenate(N), np.concatenate(UV)
