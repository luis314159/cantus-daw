"""Round 51 design: the rooms behind the saxophone — the stage (curtain, boards, a spot), the
jazz club (brick, warm lamps) and the studio (wood slats, a rug) — and their props: a
microphone on its stand, a music stand, a chair."""
import numpy as np

import geo
from shade import Mat, lin


def _noise(h, w, seed, scale):
    rng = np.random.default_rng(seed)
    small = rng.random((max(2, h // scale), max(2, w // scale)))
    ys = np.linspace(0, small.shape[0] - 1, h)
    xs = np.linspace(0, small.shape[1] - 1, w)
    y0 = np.floor(ys).astype(int)
    x0 = np.floor(xs).astype(int)
    y1 = np.minimum(y0 + 1, small.shape[0] - 1)
    x1 = np.minimum(x0 + 1, small.shape[1] - 1)
    fy = (ys - y0)[:, None]
    fx = (xs - x0)[None, :]
    return (small[y0][:, x0] * (1 - fx) * (1 - fy) + small[y0][:, x1] * fx * (1 - fy)
            + small[y1][:, x0] * (1 - fx) * fy + small[y1][:, x1] * fx * fy)


def plank_tex(base, n=8, seed=1, size=1024):
    """Boards along v: each its own tone, a fine grain, dark joints."""
    h = w = size
    tex = np.zeros((h, w, 3))
    rng = np.random.default_rng(seed)
    grain = _noise(h, w, seed + 1, 3) * 0.5 + _noise(h, w, seed + 2, 40) * 0.5
    bw = w // n
    for i in range(n):
        tone = 0.75 + 0.45 * rng.random()
        col = np.array(base) * tone
        sl = slice(i * bw, (i + 1) * bw)
        g = grain[:, sl]
        streak = 0.85 + 0.3 * np.sin(np.linspace(0, 1, bw)[None, :] * 40 + g * 6 + i)
        tex[:, sl] = col[None, None, :] * (0.7 + 0.5 * g[..., None]) * streak[..., None]
        tex[:, i * bw:i * bw + 2] *= 0.35
        cut = rng.integers(0, h)
        tex[cut:cut + 2, sl] *= 0.4
    return tex


def brick_tex(size=1024, seed=3):
    h = w = size
    tex = np.zeros((h, w, 3))
    rng = np.random.default_rng(seed)
    n = _noise(h, w, seed, 4)
    rows = 16
    rh = h // rows
    bw = w // 4
    mortar = np.array(lin((70, 62, 56)))
    for r in range(rows):
        off = (r % 2) * bw // 2
        for c in range(-1, 5):
            col = np.array(lin((120, 58, 40))) * (0.65 + 0.6 * rng.random())
            x0 = max(0, c * bw + off)
            x1 = min(w, c * bw + off + bw)
            if x1 <= x0:
                continue
            tex[r * rh:(r + 1) * rh, x0:x1] = col
        tex[r * rh:r * rh + 5] = mortar
    for c in range(0, w, 1):
        pass
    for r in range(rows):
        off = (r % 2) * bw // 2
        for c in range(0, 5):
            x = c * bw + off
            if 0 <= x < w:
                tex[r * rh:(r + 1) * rh, x:x + 5] = mortar
    return tex * (0.75 + 0.5 * n[..., None])


def slat_tex(size=1024, seed=5):
    h = w = size
    n = _noise(h, w, seed, 3)
    tex = np.ones((h, w, 3)) * np.array(lin((128, 86, 52)))[None, None, :]
    tex *= (0.75 + 0.45 * n[..., None])
    for x in range(0, w, w // 24):
        tex[:, x:x + w // 60] *= 0.18
    return tex


def curtain_tex(size=1024, seed=9, colour="rojo"):
    """A stage's back curtain under its washes (u across 4.5 m, v the curtain's height; row 0
    is the top). «rojo», the default (the owner's pick: «Escenario, telón rojo, foco»): deep
    crimson velvet, a row of lights from the grid throwing warm cones down it. «indigo», a
    room of its own: indigo velvet under lapis and amber cones."""
    h = w = size
    v = np.linspace(0, 1, h)[:, None]            # 0 top … 1 bottom
    u = np.linspace(0, 1, w)[None, :]
    n = _noise(h, w, seed, 6) * 0.6 + _noise(h, w, seed + 1, 60) * 0.4
    if colour == "indigo":
        base = np.array(lin((12, 11, 24)))
        pools = ((0.16, lin((40, 62, 150)), 0.075), (0.5, lin((170, 110, 62)), 0.06),
                 (0.84, lin((40, 62, 150)), 0.075))
    else:
        base = np.array(lin((40, 7, 9)))
        pools = ((0.16, lin((150, 34, 26)), 0.075), (0.5, lin((190, 70, 40)), 0.065),
                 (0.84, lin((150, 34, 26)), 0.075))
    tex = np.ones((h, w, 3)) * base[None, None, :] * (0.7 + 0.5 * n[..., None])
    for cu, col, wd in pools:
        # a cone: narrow at the top, wider and dimmer as it falls
        spread = wd * (0.55 + 1.4 * v)
        g = np.exp(-((u - cu) / spread) ** 2) * (1.0 - 0.75 * v) ** 1.6
        tex = tex + g[..., None] * np.array(col)[None, None, :] * (0.85 + 0.3 * n[..., None])
    # the boards' shadow at the foot of the curtain
    tex *= (1.0 - 0.6 * np.clip((v - 0.82) / 0.18, 0, 1))[..., None]
    return tex


def plane(x0, x1, z0, z1, y=0.0, n=40, uv_scale=200.0):
    xs = np.linspace(x0, x1, n)
    zs = np.linspace(z0, z1, n)
    gx, gz = np.meshgrid(xs, zs)
    pos = np.stack([gx.ravel(), np.full(gx.size, y), gz.ravel()], 1)
    uv = np.stack([gx.ravel() / uv_scale, gz.ravel() / uv_scale], 1)
    tris = geo.grid_tris(n, n, wrap=False)
    nor = np.tile([0, 1.0, 0], (len(pos), 1))
    return pos, tris, nor, uv


def wall(x0, x1, z, h, folds=0.0, period=34.0, n=(160, 12), uv_scale=200.0):
    xs = np.linspace(x0, x1, n[0])
    ys = np.linspace(0, h, n[1])
    gx, gy = np.meshgrid(xs, ys)
    dz = folds * np.sin(gx / period * 2 * np.pi + 0.6 * np.sin(gx / 97.0))
    pos = np.stack([gx.ravel(), gy.ravel(), (z + dz).ravel()], 1)
    uv = np.stack([gx.ravel() / uv_scale, gy.ravel() / uv_scale], 1)
    tris = geo.grid_tris(n[1], n[0], wrap=False)
    return pos, tris, None, uv


def room(scene, kind="escenario", span=(-900, 900), back=-170.0, front=900.0, yaw=0.0):
    """Adds the room, its back wall square to a camera at azimuth `yaw`."""
    n0 = len(scene.parts)
    _room(scene, kind, span, back, front)
    R = geo.rot((0, 1, 0), yaw)
    for p in scene.parts[n0:]:
        p["pos"] = p["pos"] @ R.T
        p["n"] = p["n"] @ R.T


def _room(scene, kind, span, back, front):
    x0, x1 = span
    if kind in ("escenario", "indigo"):
        red = kind == "escenario"
        scene.mat("floor", Mat("diel", tex=plank_tex(lin((70, 46, 30)), seed=2), rough=0.3, f0=0.04, strips=False))
        scene.mat("wall", Mat("cloth", tex=curtain_tex(colour="rojo" if red else "indigo"), rough=0.9, f0=0.02,
                              spec=0.05, sheen=0.35, sheen_col=lin((170, 60, 50) if red else (90, 100, 170)),
                              emit=0.2, strips=False))
        folds = 9.0
    elif kind == "club":
        scene.mat("floor", Mat("diel", tex=plank_tex(lin((60, 36, 22)), seed=4, n=6), rough=0.28, f0=0.04, strips=False))
        scene.mat("wall", Mat("diel", tex=brick_tex(), rough=0.9, f0=0.02, spec=0.2, strips=False))
        folds = 0.0
    else:  # estudio
        scene.mat("floor", Mat("diel", tex=plank_tex(lin((150, 112, 74)), seed=6, n=10), rough=0.35, f0=0.04, strips=False))
        scene.mat("wall", Mat("diel", tex=slat_tex(), rough=0.7, f0=0.03, spec=0.3, strips=False))
        folds = 0.0
    p, t, n, uv = plane(x0, x1, back - 20, front, n=50)
    scene.add(p, t, "floor", normals=n, uv=uv, mirror=False)
    p, t, n, uv = wall(x0, x1, back, 520, folds=folds, n=(320, 12))
    if kind in ("escenario", "indigo"):
        uv = np.stack([p[:, 0] / 450.0 + 0.5, p[:, 1] / 530.0], 1)
    scene.add(p, t, "wall", uv=uv)
    if kind == "estudio":
        scene.mat("rug", Mat("cloth", albedo=lin((96, 40, 36)), rough=0.95, f0=0.02, spec=0.05, sheen=0.4,
                             sheen_col=lin((180, 120, 100))))
        p, t, n, uv = plane(-110, 110, -90, 110, y=0.4, n=8)
        scene.add(p, t, "rug", normals=n, uv=uv, mirror=False)
    if kind == "club":
        scene.mat("lamp", Mat("emit", albedo=(1.0, 0.72, 0.42), emit=9.0))
        for x in (-260, -90, 90, 260):
            scene.add(*geo.sphere((x, 230, back + 14), 7, n=10)[:2], "lamp")
            sc = geo.sweep([(x, 230, back + 2), (x, 230, back + 12)], 2.0, n=10)
            scene.add(sc[0], sc[1], "black", normals=sc[2])


def props_mats(scene):
    scene.mat("black", Mat("diel", albedo=lin((14, 14, 16)), rough=0.35, f0=0.05))
    scene.mat("chrome", Mat("metal", f0=lin((220, 222, 228)), rough=0.06))
    scene.mat("grille", Mat("metal", f0=lin((170, 172, 178)), rough=0.35))
    scene.mat("chairwood", Mat("diel", albedo=lin((60, 34, 20)), rough=0.3, f0=0.04))


def mic(scene, base, head, aim):
    """A small-diaphragm condenser on a boom stand: the base on the floor, the capsule at
    `head`, pointing along `aim`."""
    props_mats(scene)
    base = np.asarray(base, float)
    head = np.asarray(head, float)
    a = geo.nrm(aim)
    tail = head - a * 16.0
    top = np.array([base[0], tail[1] - 22.0, base[2]])
    for k in range(3):
        ang = np.radians(k * 120 + 20)
        foot = base + np.array([np.cos(ang) * 30, 0.6, np.sin(ang) * 30])
        m = geo.sweep([base + np.array([0, 20, 0]), foot], 0.7, n=8)
        scene.add(m[0], m[1], "black", normals=m[2])
    m = geo.sweep([base + np.array([0, 16, 0]), top], 1.0, n=10, cap1=True)
    scene.add(m[0], m[1], "black", normals=m[2])
    # the boom: from the stand's top up to the clip behind the microphone
    m = geo.sweep([top, tail - a * 3.0], 0.7, n=8, cap1=True)
    scene.add(m[0], m[1], "black", normals=m[2])
    body = geo.lathe([(0.01, 0), (1.05, 0.2), (1.1, 1.0), (1.1, 11.5), (1.18, 12.2), (1.18, 15.2),
                      (1.0, 15.8), (0.01, 16.0)], tail, a, 28)
    scene.add(body[0], body[1], "chrome", normals=body[2])
    grille = geo.sweep([tail + a * 12.3, tail + a * 15.1], 1.2, n=28)
    scene.add(grille[0], grille[1], "grille", normals=grille[2])


def music_stand(scene, base, height=110.0, face=(0, 0, 1)):
    props_mats(scene)
    base = np.asarray(base, float)
    f = geo.nrm(face)
    m = geo.sweep([base + np.array([0, 2, 0]), base + np.array([0, height, 0])], 1.0, n=8)
    scene.add(m[0], m[1], "black", normals=m[2])
    for a in range(3):
        ang = np.radians(a * 120 + 30)
        foot = base + np.array([np.cos(ang) * 26, 0.5, np.sin(ang) * 26])
        m = geo.sweep([base + np.array([0, 18, 0]), foot], 0.6, n=6)
        scene.add(m[0], m[1], "black", normals=m[2])
    c = base + np.array([0, height + 16, 0])
    R = geo.between((0, 0, 1), f) @ geo.rot((1, 0, 0), -25)
    b = geo.box((0, 0, 0), (50, 34, 0.6))
    scene.add(b[0] @ R.T + c, b[1], "black", normals=b[2] @ R.T)


def chair(scene, base, face=(0, 0, 1)):
    props_mats(scene)
    base = np.asarray(base, float)
    R = geo.between((0, 0, 1), geo.nrm(face))
    seat = geo.box((0, 46, 0), (42, 4, 40))
    scene.add(seat[0] @ R.T + base, seat[1], "chairwood", normals=seat[2] @ R.T)
    back = geo.box((0, 72, -19), (40, 30, 3))
    scene.add(back[0] @ R.T + base, back[1], "chairwood", normals=back[2] @ R.T)
    for dx in (-18, 18):
        for dz in (-17, 17):
            leg = geo.sweep([(dx, 0, dz), (dx, 45, dz)], 1.3, n=6)
            scene.add(leg[0] @ R.T + base, leg[1], "black", normals=leg[2] @ R.T)
