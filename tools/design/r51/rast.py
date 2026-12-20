"""Round 51 design: a small vectorised z-buffer rasteriser for the design sheets.

Not the product's renderer. The app draws its scenes through `crates/cantus-ui/src/scene/`
(ADR 0126: projected vectors, or the per-pixel backend). This is the designer's pencil: it
lets a sheet show the saxophone, its player and the stage with light good enough to judge a
direction by, in plain numpy.

Triangles are grouped by the size of their screen box and rasterised as many at once: each
triangle's box is a fixed grid of samples, the samples inside it become fragments, and the
nearest fragment per pixel wins. Barycentrics are perspective-correct. A material may be
alpha-tested against a texture (hair cards, lashes, brows).
"""
import numpy as np


class Camera:
    """A pinhole camera in cm: eye, target, vertical field of view in degrees."""

    def __init__(self, eye, at, fov=30.0, up=(0.0, 1.0, 0.0), shift=(0.0, 0.0)):
        self.eye = np.asarray(eye, float)
        self.at = np.asarray(at, float)
        f = self.at - self.eye
        self.f = f / np.linalg.norm(f)
        r = np.cross(self.f, np.asarray(up, float))
        self.r = r / np.linalg.norm(r)
        self.u = np.cross(self.r, self.f)
        self.fov = fov
        self.shift = shift

    def project(self, p, W, H):
        """World points (N,3) -> screen x, y (pixels) and view depth z."""
        rel = p - self.eye
        z = rel @ self.f
        zc = np.maximum(z, 1e-3)
        s = H / (2.0 * np.tan(np.radians(self.fov) * 0.5))
        sx = W * (0.5 + self.shift[0]) + (rel @ self.r) / zc * s
        sy = H * (0.5 + self.shift[1]) - (rel @ self.u) / zc * s
        return sx, sy, z

    def ray(self, W, H):
        """The view ray of every pixel centre (H,W,3), unit."""
        s = H / (2.0 * np.tan(np.radians(self.fov) * 0.5))
        xs = (np.arange(W) + 0.5 - W * (0.5 + self.shift[0])) / s
        ys = -(np.arange(H) + 0.5 - H * (0.5 + self.shift[1])) / s
        gx, gy = np.meshgrid(xs, ys)
        d = self.f[None, None, :] + gx[..., None] * self.r + gy[..., None] * self.u
        return d / np.linalg.norm(d, axis=-1, keepdims=True)


class Ortho:
    """An orthographic camera (the key light's shadow map)."""

    def __init__(self, eye, at, half, up=(0.0, 1.0, 0.0)):
        self.eye = np.asarray(eye, float)
        f = np.asarray(at, float) - self.eye
        self.f = f / np.linalg.norm(f)
        upv = np.asarray(up, float)
        if abs(self.f @ upv) > 0.95:
            upv = np.array([0.0, 0.0, 1.0])
        r = np.cross(self.f, upv)
        self.r = r / np.linalg.norm(r)
        self.u = np.cross(self.r, self.f)
        self.half = half

    def project(self, p, W, H):
        rel = p - self.eye
        z = rel @ self.f
        sx = W * 0.5 + (rel @ self.r) / self.half * W * 0.5
        sy = H * 0.5 - (rel @ self.u) / self.half * H * 0.5
        return sx, sy, z


def raster(sx, sy, sz, tris, W, H, persp=True, cull=None, alpha=None, chunk=6_000_000):
    """Rasterise triangles (M,3 vertex indices). Returns (depth, tri, b1, b2): depth (H,W)
    (inf where empty), the triangle per pixel (-1 empty), and the perspective-correct
    barycentrics of vertices 1 and 2 (vertex 0's is 1 - b1 - b2).

    `cull`: None, or a boolean per triangle (True = skip). `alpha`: None or a function
    (tri_ids, b1, b2) -> keep mask, applied to fragments before the depth test."""
    depth = np.full(H * W, np.inf)
    tri_px = np.full(H * W, -1, np.int64)
    b1_px = np.zeros(H * W)
    b2_px = np.zeros(H * W)
    X = sx[tris]
    Y = sy[tris]
    Z = sz[tris]
    ok = (Z > 1e-2).all(1)
    if cull is not None:
        ok &= ~cull
    x0 = np.floor(X.min(1)).astype(np.int64)
    x1 = np.ceil(X.max(1)).astype(np.int64)
    y0 = np.floor(Y.min(1)).astype(np.int64)
    y1 = np.ceil(Y.max(1)).astype(np.int64)
    ok &= (x1 >= 0) & (y1 >= 0) & (x0 < W) & (y0 < H)
    den = (Y[:, 1] - Y[:, 2]) * (X[:, 0] - X[:, 2]) + (X[:, 2] - X[:, 1]) * (Y[:, 0] - Y[:, 2])
    ok &= np.abs(den) > 1e-12
    x0 = np.clip(x0, 0, W - 1)
    y0 = np.clip(y0, 0, H - 1)
    x1 = np.clip(x1, 0, W - 1)
    y1 = np.clip(y1, 0, H - 1)
    ext = np.maximum(x1 - x0, y1 - y0) + 1
    idx_all = np.nonzero(ok)[0]
    sizes = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192]
    lo = 0
    for S in sizes:
        sel = idx_all[(ext[idx_all] > lo) & (ext[idx_all] <= S)]
        lo = S
        if len(sel) == 0:
            continue
        per = max(1, chunk // (S * S))
        for c0 in range(0, len(sel), per):
            t = sel[c0:c0 + per]
            if S > 512:
                # One at a time: a floor or a wall seen close.
                for ti in t:
                    _frag(np.array([ti]), S, X, Y, Z, x0, y0, x1, y1, den, W, persp, alpha,
                          depth, tri_px, b1_px, b2_px, tiles=True)
                continue
            _frag(t, S, X, Y, Z, x0, y0, x1, y1, den, W, persp, alpha,
                  depth, tri_px, b1_px, b2_px)
    return (depth.reshape(H, W), tri_px.reshape(H, W), b1_px.reshape(H, W),
            b2_px.reshape(H, W))


def _frag(t, S, X, Y, Z, x0, y0, x1, y1, den, W, persp, alpha, depth, tri_px, b1_px, b2_px,
          tiles=False):
    if tiles:
        ti = t[0]
        # Walk a big triangle's box in tiles of 512 rows to bound memory.
        for ys in range(int(y0[ti]), int(y1[ti]) + 1, 512):
            ye = min(ys + 511, int(y1[ti]))
            gx, gy = np.meshgrid(np.arange(x0[ti], x1[ti] + 1), np.arange(ys, ye + 1))
            _emit(np.full(gx.size, ti), gx.ravel(), gy.ravel(), X, Y, Z, den, W, persp,
                  alpha, depth, tri_px, b1_px, b2_px)
        return
    d = np.arange(S)
    gx = x0[t][:, None, None] + d[None, None, :]
    gy = y0[t][:, None, None] + d[None, :, None]
    gx = np.broadcast_to(gx, (len(t), S, S))
    gy = np.broadcast_to(gy, (len(t), S, S))
    inside = (gx <= x1[t][:, None, None]) & (gy <= y1[t][:, None, None])
    tt = np.broadcast_to(t[:, None, None], (len(t), S, S))[inside]
    _emit(tt, gx[inside], gy[inside], X, Y, Z, den, W, persp, alpha, depth, tri_px, b1_px, b2_px)


def _emit(tt, px, py, X, Y, Z, den, W, persp, alpha, depth, tri_px, b1_px, b2_px):
    cx = px + 0.5
    cy = py + 0.5
    Xa, Xb, Xc = X[tt, 0], X[tt, 1], X[tt, 2]
    Ya, Yb, Yc = Y[tt, 0], Y[tt, 1], Y[tt, 2]
    dn = den[tt]
    l0 = ((Yb - Yc) * (cx - Xc) + (Xc - Xb) * (cy - Yc)) / dn
    l1 = ((Yc - Ya) * (cx - Xc) + (Xa - Xc) * (cy - Yc)) / dn
    l2 = 1.0 - l0 - l1
    m = (l0 >= -1e-9) & (l1 >= -1e-9) & (l2 >= -1e-9)
    if not m.any():
        return
    tt, px, py, l0, l1, l2 = tt[m], px[m], py[m], l0[m], l1[m], l2[m]
    za, zb, zc = Z[tt, 0], Z[tt, 1], Z[tt, 2]
    if persp:
        w0, w1, w2 = l0 / za, l1 / zb, l2 / zc
        s = w0 + w1 + w2
        z = 1.0 / s
        b1, b2 = w1 / s, w2 / s
    else:
        z = l0 * za + l1 * zb + l2 * zc
        b1, b2 = l1, l2
    if alpha is not None:
        keep = alpha(tt, b1, b2)
        if not keep.all():
            tt, px, py, z, b1, b2 = tt[keep], px[keep], py[keep], z[keep], b1[keep], b2[keep]
            if len(tt) == 0:
                return
    pix = py * W + px
    order = np.lexsort((z, pix))
    pix, z, tt, b1, b2 = pix[order], z[order], tt[order], b1[order], b2[order]
    first = np.ones(len(pix), bool)
    first[1:] = pix[1:] != pix[:-1]
    pix, z, tt, b1, b2 = pix[first], z[first], tt[first], b1[first], b2[first]
    win = z < depth[pix]
    pix = pix[win]
    depth[pix] = z[win]
    tri_px[pix] = tt[win]
    b1_px[pix] = b1[win]
    b2_px[pix] = b2[win]


def vnormals(pos, tris):
    n = np.zeros_like(pos)
    a, b, c = pos[tris[:, 0]], pos[tris[:, 1]], pos[tris[:, 2]]
    fn = np.cross(b - a, c - a)
    for k in range(3):
        np.add.at(n, tris[:, k], fn)
    ln = np.linalg.norm(n, axis=1, keepdims=True)
    return n / np.maximum(ln, 1e-12)


def interp(attr, tris, tri_px, b1, b2):
    """Interpolate a per-vertex attribute (N,k) over the covered pixels -> (P,k) for the
    pixels where tri_px >= 0 (in raster order of np.nonzero)."""
    m = tri_px >= 0
    t = tri_px[m]
    v = tris[t]
    bb1 = b1[m][:, None]
    bb2 = b2[m][:, None]
    return attr[v[:, 0]] * (1 - bb1 - bb2) + attr[v[:, 1]] * bb1 + attr[v[:, 2]] * bb2
