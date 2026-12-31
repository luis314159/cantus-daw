"""Round 51, Halitus: cut plates (guards, spatulas, palm keys) — a 2-D outline with holes,
triangulated by ear clipping, given a thickness and a rounded edge; optionally domed."""
import numpy as np

import geo


def _area(p):
    x, y = p[:, 0], p[:, 1]
    return .5 * np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y)


def triangulate(outer, holes=()):
    """Ear clipping with the holes bridged in; returns points and triangles."""
    outer = np.asarray(outer, float)
    if _area(outer) < 0:
        outer = outer[::-1]
    poly = [tuple(p) for p in outer]
    hs = []
    for h in holes:
        h = np.asarray(h, float)
        if _area(h) > 0:
            h = h[::-1]
        hs.append(h)
    for h in sorted(hs, key=lambda q: -q[:, 0].max()):
        i = int(np.argmax(h[:, 0]))
        m = h[i]
        # the nearest outer vertex to the right that sees m: try by distance
        order = np.argsort([np.hypot(p[0] - m[0], p[1] - m[1]) + (1e3 if p[0] < m[0] else 0) for p in poly])
        for j in order:
            q = poly[j]
            ok = True
            for a in range(len(poly)):
                b = (a + 1) % len(poly)
                if a == j or b == j:
                    continue
                if _cross(m, q, poly[a], poly[b]):
                    ok = False
                    break
            if ok:
                break
        hl = [tuple(h[(i + t) % len(h)]) for t in range(len(h) + 1)]
        poly = poly[:j + 1] + hl + poly[j:]
    pts = np.array(poly)
    idx = np.arange(len(pts))
    tris = []
    while len(idx) > 3:
        A, B, C = pts[np.roll(idx, 1)], pts[idx], pts[np.roll(idx, -1)]
        cr = (B[:, 0] - A[:, 0]) * (C[:, 1] - A[:, 1]) - (B[:, 1] - A[:, 1]) * (C[:, 0] - A[:, 0])
        e = np.hypot(*(C - A).T) + np.where(cr <= 1e-10, 1e9, 0)
        pick = None
        P = pts[idx]
        for t in np.argsort(e):
            if e[t] >= 1e9:
                break
            a_, b_, c_ = A[t], B[t], C[t]

            def side(u, v):
                return (P[:, 0] - v[0]) * (u[1] - v[1]) - (u[0] - v[0]) * (P[:, 1] - v[1])
            d1, d2, d3 = side(a_, b_), side(b_, c_), side(c_, a_)
            neg = (d1 < -1e-12) | (d2 < -1e-12) | (d3 < -1e-12)
            pos = (d1 > 1e-12) | (d2 > 1e-12) | (d3 > 1e-12)
            same = np.zeros(len(P), bool)
            for q in (a_, b_, c_):
                same |= np.hypot(P[:, 0] - q[0], P[:, 1] - q[1]) < 1e-9
            if not np.any(~(neg & pos) & ~same):
                pick = t
                break
        if pick is None:
            pick = int(np.argmin(e))
        tris.append((idx[pick - 1], idx[pick], idx[(pick + 1) % len(idx)]))
        idx = np.delete(idx, pick)
    tris.append(tuple(idx))
    return pts, np.array(tris, np.int64)


def _cross(a, b, c, d):
    def o(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    return (o(a, b, c) > 0) != (o(a, b, d) > 0) and (o(c, d, a) > 0) != (o(c, d, b) > 0)


def smooth(ctrl, k=8):
    """A closed Catmull-Rom outline through the control points."""
    P = np.asarray(ctrl, float)
    n = len(P)
    out = []
    for i in range(n):
        p0, p1, p2, p3 = P[i - 1], P[i], P[(i + 1) % n], P[(i + 2) % n]
        for t in np.linspace(0, 1, k, endpoint=False):
            out.append(.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                             + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    return np.array(out)


def rrect(w, h, r, n=7):
    out = []
    for cx, cy, a0 in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180),
                       (w / 2 - r, -h / 2 + r, 270)):
        for a in np.radians(np.linspace(a0, a0 + 90, n)):
            out.append((cx + r * np.cos(a), cy + r * np.sin(a)))
    return np.array(out)


def circle(cx, cy, r, n=28):
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.stack([cx + r * np.cos(a), cy + r * np.sin(a)], 1)


def plate(outline, frame, th=.16, holes=(), bulge=0.0):
    """Meshes of the plate: its two faces and a round edge along every outline."""
    o, e1, e2 = [np.asarray(v, float) for v in frame]
    n = geo.nrm(np.cross(e1, e2))
    outline = np.asarray(outline, float)
    R = max(np.abs(outline).max(), 1e-6)

    def z(p):
        return bulge * (1 - np.clip(np.sum((p / R) ** 2, axis=1), 0, 1))

    def world(p, h):
        return o + p[:, :1] * e1 + p[:, 1:2] * e2 + (z(p) + h)[:, None] * n

    pts, tris = triangulate(outline, holes)
    top = world(pts, np.full(len(pts), th / 2))
    bot = world(pts, np.full(len(pts), -th / 2))
    nor = np.tile(n, (len(pts), 1))
    if bulge:
        nor = nor + (pts[:, :1] * e1 + pts[:, 1:2] * e2) * (2 * bulge / R ** 2)
        nor /= np.linalg.norm(nor, axis=1, keepdims=True)
    uv = np.zeros((len(pts), 2))
    out = [(top, tris, nor, uv), (bot, tris[:, ::-1], -nor, uv)]
    for loop in (outline, *[np.asarray(h, float) for h in holes]):
        q = world(loop, np.zeros(len(loop)))
        q = np.vstack([q, q[:1]])
        out.append(geo.sweep(q, th / 2, n=10, up=n))
    return out
