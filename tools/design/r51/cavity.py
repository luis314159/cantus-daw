"""Round 51 design: the hands' crevice occlusion (pass 7; the coordinator: «no darkening between
the fingers, or where finger meets palm or tube; real hands have deep occlusion in every
crevice»).

Per vertex of the posed hands, the share of the sky its skin sees: rays over the hemisphere
round its normal, marched through an occupancy grid of every surface near the hands (the
figure's own and the horn's), each hit weighed by how near it is. The result multiplies the
vertex colour, as the app's figures carry theirs (`skin_at`'s lum per vertex): it is worked
out once per pose, on the CPU, when the fingering changes (the scene does not redraw at rest,
ADR 0126), so it costs nothing per frame. The screen-space occlusion this renderer also has
(`engine.ssao`) is too coarse at a finger's scale; the app has none.
"""
import numpy as np


def _hemi_dirs(k=32, seed=7):
    """`k` cosine-weighted directions round +z (a fixed set: the same pose, the same shade)."""
    rng = np.random.default_rng(seed)
    u1, u2 = rng.random(k), rng.random(k)
    # stratified a little: sort into rings
    u1 = (np.argsort(np.argsort(u1)) + rng.random(k)) / k
    r = np.sqrt(u1)
    a = 2 * np.pi * u2
    return np.stack([r * np.cos(a), r * np.sin(a), np.sqrt(np.maximum(0.0, 1 - u1))], 1)


def _frames(n):
    """Per normal an orthonormal frame (t, b, n)."""
    a = np.where(np.abs(n[:, 0:1]) < 0.9, np.array([[1.0, 0, 0]]), np.array([[0, 1.0, 0]]))
    t = np.cross(n, a)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    b = np.cross(n, t)
    return t, b


def _mark_tris(occ, lo, voxel, P, T, hi, step):
    """Marks in `occ` the cells the triangles inside the box [lo, hi] pass through (points
    over each, no two further apart than about `step`), a group at a time (little memory)."""
    dims = np.array(occ.shape)
    tri = P[T]
    inside = ((tri.max(1) >= lo) & (tri.min(1) <= hi)).all(1)
    tri = tri[inside]
    if len(tri) == 0:
        return
    e = np.max(np.linalg.norm(tri - np.roll(tri, 1, axis=1), axis=2), axis=1)
    m = np.clip(np.ceil(e / step), 1, 60).astype(int)

    def mark(pts):
        ijk = np.floor((pts - lo) / voxel).astype(int)
        ok = ((ijk >= 0) & (ijk < dims)).all(1)
        occ[tuple(ijk[ok].T)] = True
    for mm in np.unique(m):
        t = tri[m == mm]
        ij = [(i, j) for i in range(mm + 1) for j in range(mm + 1 - i)]
        w = np.array([(i / mm, j / mm, 1 - (i + j) / mm) for i, j in ij])
        per = max(1, 200000 // len(w))
        for c0 in range(0, len(t), per):
            mark(np.einsum("kw,nwd->nkd", w, t[c0:c0 + per]).reshape(-1, 3))


def vertex_ao(P, N, occluders, R=1.3, voxel=0.07, k=32, chunk=2000):
    """Per point of `P` (normals `N`) the light it gets from its hemisphere, 0..1: 1 open sky.
    `occluders`: [(pos, tris)] — every surface that may shade the points (their own too)."""
    lo = P.min(0) - R - voxel
    hi = P.max(0) + R + voxel
    dims = np.ceil((hi - lo) / voxel).astype(int) + 1
    occ = np.zeros(dims, bool)
    for p, t in occluders:
        _mark_tris(occ, lo, voxel, p, t, hi, voxel * 0.7)
    dirs = _hemi_dirs(k)
    steps = np.arange(2.2 * voxel, R, 0.6 * voxel)
    fall = (1.0 - steps / R) ** 1.5          # a near wall shades more than a far one
    out = np.ones(len(P))
    for c0 in range(0, len(P), chunk):
        p = P[c0:c0 + chunk]
        n = N[c0:c0 + chunk]
        t, b = _frames(n)
        d = (dirs[None, :, 0:1] * t[:, None, :] + dirs[None, :, 1:2] * b[:, None, :]
             + dirs[None, :, 2:3] * n[:, None, :])                                   # (m, k, 3)
        hit_w = np.zeros(d.shape[:2])
        alive = np.ones(d.shape[:2], bool)
        for s, f in zip(steps, fall):
            q = p[:, None, :] + d * s
            g = np.floor((q - lo) / voxel).astype(int)
            g = np.clip(g, 0, dims - 1)
            h = occ[g[..., 0], g[..., 1], g[..., 2]] & alive
            hit_w[h] = f
            alive &= ~h
        out[c0:c0 + chunk] = 1.0 - hit_w.mean(1)
    return out


def normals(P, T):
    n = np.zeros_like(P)
    fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    for j in range(3):
        np.add.at(n, T[:, j], fn)
    L = np.linalg.norm(n, axis=1, keepdims=True)
    n = np.where(L > 1e-12, n / np.maximum(L, 1e-12), np.array([[0.0, 0.0, 1.0]]))
    return n
