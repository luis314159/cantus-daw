"""Round 51, Halitus: the saxophone put together (see sax_model.py for the measures)."""
import numpy as np

import geo
import plates
from sax_model import Build, needle, nrm, rbody, spline


def tube_path(I, fr):
    """The bore's outside: body, bow and bell as one path with its radius."""
    top = fr(I["ax0"][0], I["top"])[1]
    P, R = [], []
    for y in np.linspace(top, 0, 90):
        P.append((0, y, 0))
        R.append(rbody(I, fr, y))
    X = I["bow_x"] / I["k"]
    c = X / 2
    for a in np.linspace(0, np.pi, 60)[1:]:
        P.append((c - c * np.cos(a), -c * np.sin(a) * 1.02, 0))
        t = a / np.pi
        R.append(I["r_bot"] + (I["r_bow"] - I["r_bot"]) * (3 * t * t - 2 * t ** 3))
    # the bell: straight up, then out and forward to the rim
    yb = fr(I["ax1"][0] + I["bow_x"], I["bell_y"])[1]
    rc = fr(*I["rim"])
    n = nrm(I["rim_n"])
    L = np.linalg.norm(rc - np.array([X, yb, 0]))
    ys = np.linspace(0, yb, 40)[1:]
    for y in ys:
        P.append((X, y, 0))
        t = y / yb
        R.append(I["r_bow"] + (I["r_bell"] - I["r_bow"]) * t ** 1.2)
    bz = geo.bezier([(X, yb, 0), (X, yb + L * .40, 0), rc - n * L * .30, rc], 80)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(bz, axis=0), axis=1))])
    s /= s[-1]
    sl = (I["r_bell"] - I["r_bow"]) * 1.2 / yb * s * L        # carry the bell tube's own cone on
    g = .56 * (np.exp(9.0 * s ** 1.15) - 1) / (np.exp(9.0) - 1) + .34 * s ** 4 + .10 * s ** 2
    rad = I["r_bell"] + sl * (1 - g) + (I["R_rim"] - .80 * b_lip(I) - I["r_bell"]) * g
    for p, r in zip(bz[1:], rad[1:]):
        P.append(tuple(p))
        R.append(r)
    return np.array(P, float), np.array(R, float), rc, n


def b_lip(I):
    return .95 * I.get("S", 1.0)


def smooth_r(R, w=9):
    k = np.ones(w) / w
    return np.convolve(np.pad(R, w // 2, mode="edge"), k, mode="valid")


def shell(b):
    I, fr, S = b.I, b.fr, b.S
    P, R, rc, n = tube_path(I, fr)
    m = len(P)
    R2 = R.copy()
    R2[:m - 40] = smooth_r(R)[:m - 40]
    kb = m - 116                                    # where the bell's own part begins
    b.add(geo.sweep(P[:kb + 1], R2[:kb + 1], n=160, up=(0, 0, 1)), "tube", "body")
    bp, bt, bn, uv = geo.sweep(P[kb:], R2[kb:], n=160, up=(0, 0, 1))
    uv = np.stack([(uv[:, 0] + .5) % 1.0, uv[:, 1] / uv[:, 1].max()], 1)
    b.add((bp, bt, bn, uv), "bell", "body")
    # inside of the bell: the same path a wall's thickness in, its normals turned
    k0 = m - 112
    pin, tr, no, uv = geo.sweep(P[k0:], R2[k0:] - .07, n=160, up=(0, 0, 1))
    b.add((pin, tr[:, ::-1], -no, uv), "inner", "body")
    # the lip: past the flare the metal rolls outward, flat to the audience, then back
    lip = .95 * S
    r0, sl = R2[-1] - .07, (R2[-1] - R2[-4]) / np.linalg.norm(P[-1] - P[-4])
    t0 = np.arctan2(1.0, sl)                        # the flare's own lean where it ends
    q = np.linspace(0, 1, 36)
    lean = t0 * (1 - q) ** 1.1 - 1.15 * q ** 5
    dr = np.cumsum(np.cos(lean))
    dh = np.cumsum(np.sin(lean)) - np.sin(lean[0])
    f = lip / dr[-1]
    prof = [(r0 + (a - dr[0]) * f, h * f) for a, h in zip(dr, dh)]
    b.add(geo.lathe(prof, rc, n, 200), "body", "body")
    # the rolled rim
    ref = nrm(np.cross(n, (0, 0, 1)))
    e2 = np.cross(n, ref)
    a = np.linspace(0, 2 * np.pi, 181)
    ring = rc + n * (prof[-1][1] - .10) + (prof[-1][0] + .02) * (np.cos(a)[:, None] * ref + np.sin(a)[:, None] * e2)
    b.add(geo.sweep(ring, .15 * S, n=18), "tube", "body")
    b.pts["rim"], b.pts["rim_n"], b.pts["path"], b.pts["radius"] = rc, n, P, R2
    # bands: body to bow, bow to bell
    yb = fr(I["ax1"][0], I["band_y"])[1]
    X = I["bow_x"] / I["k"]
    for x, r in ((0, rbody(I, fr, yb)), (X, I["r_bow"] + .02)):
        for y0, y1, dr in ((-.62, .62, .09), (-.74, -.58, .19), (.58, .74, .19), (-.20, -.10, .13), (.10, .20, .13)):
            b.add(geo.sweep([(x, yb + y0 * S, 0), (x, yb + y1 * S, 0)], r + dr, n=120, cap0=True, cap1=True), "body", "body")
    # the socket: two bands and the clamp with its screw
    top = fr(I["ax0"][0], I["top"])[1]
    for y0, y1, dr in ((-1.35, 0, .07), (-.12, .02, .13), (-1.42, -1.30, .12), (-3.6, -3.5, .04), (-2.4, -2.33, .04)):
        b.add(geo.sweep([(0, top + y0 * S, 0), (0, top + y1 * S, 0)], I["r_top"] + dr, n=96, cap0=True, cap1=True), "body", "body")
    yq = top - .55 * S
    zq = I["r_top"] + .32
    for x in (-.25, .75):
        b.add(geo.box((x * S, yq, zq), (.34 * S, .85 * S, .62 * S)), "key", "body")
    b.add(geo.sweep([(-1.0 * S, yq, zq + .05), (1.9 * S, yq, zq + .05)], .14 * S, n=18, cap0=True, cap1=True), "key", "body")
    b.add(geo.lathe([(.01, -.09), (.40, -.09), (.45, -.04), (.45, .04), (.40, .09), (.01, .09)], (-1.0 * S, yq, zq + .1), (.25, 0, 1), 40), "key", "body")
    b.add(geo.lathe([(.01, 0), (.17, 0), (.20, .05), (.20, .4), (.14, .5), (.01, .52)], (1.55 * S, yq, zq + .05), (1, 0, 0), 28), "key", "body")
    # the ring that braces the bell to the body
    yr = fr(I["ax0"][0], I["brace_y"])[1]
    x0, x1 = rbody(I, fr, yr), X - I["r_bell"]
    cx = (x0 + x1) / 2 - .15
    rr = max((x1 - x0) / 2 - .35, .8)
    a = np.linspace(0, 2 * np.pi, 80)
    b.add(geo.sweep(np.stack([cx + rr * np.cos(a), yr + rr * np.sin(a), 0 * a - .3], 1), .22 * S, n=14, squash=.7), "key", "body")
    b.add(geo.sweep([(cx + rr, yr, -.3), (x1 + .3, yr, -.3)], .24 * S, n=14), "key", "body")
    b.ball((cx + rr + .28, yr, -.3), .36 * S, "body")


def neck(b):
    I, fr, S = b.I, b.fr, b.S
    ctrl = np.array([fr(*p[:2], p[2] * 1.0) for p in I["neck"]])
    N = spline(ctrl, 120)
    r = I["r_neck"][0] + (I["r_neck"][1] - I["r_neck"][0]) * np.linspace(0, 1, len(N)) ** .9
    b.add(geo.sweep(N, r, n=96, up=(0, 0, 1), cap1=True), "tube", "body")
    b.add(geo.sweep(N[:4], r[:4] + .11, n=96, cap0=True, cap1=True), "body", "body")
    # the brace under the bend: a slim rib
    k0, k1 = int(len(N) * .22), int(len(N) * .66)
    T = np.gradient(N, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    under = np.cross(T, (0, 0, 1.0))
    under *= np.sign(-(under[:, 1] + .2 * under[:, 0]) + 1e-9)[:, None]
    under = np.where((under @ np.array([-.75, -.66, 0]))[:, None] < 0, -under, under)
    rib = N[k0:k1] + under[k0:k1] * (r[k0:k1, None] + .02)
    w = .22 * S * np.sin(np.linspace(0.05, np.pi - .05, k1 - k0)) ** .5
    b.add(geo.sweep(rib, w, n=12, squash=.6), "body", "body")
    tn = nrm(N[-1] - N[-6])
    e = N[-1]
    b.pts["neck"], b.pts["neck_r"] = N, r
    # the cork and the mouthpiece on it
    L, mr = I["mp"]
    cl = I["cork"]
    b.add(geo.sweep([e - tn * .15, e + tn * cl], [r[-1] + .10, r[-1] + .07], n=64, cap0=True, cap1=True), "cork", "cork")
    b.pts["cork0"], b.pts["mp_dir"] = e - tn * .15, tn
    mouthpiece(b, e + tn * (cl * .42), tn, L, mr)
    # the octave lever: its pad on the neck's pip, its bow round the neck
    up = -under
    k = int(len(N) * .80)
    up8 = "oct2" in b.down
    pad = N[k] + up[k] * (r[k] + .30 * S + (.32 if up8 else 0))
    b.add(geo.sweep([N[k], N[k] + up[k] * (r[k] + .24 * S)], .20 * S, n=20, cap1=True), "body", "body")
    b.add(geo.lathe([(.01, 0), (.36, 0), (.42, .05), (.42, .26), (.34, .33), (.01, .34)], pad, up[k], 36), "key", "oct2")
    b.pts["cup_oct2"] = pad + up[k] * .3
    j = int(len(N) * .40)
    saddle = N[j] + up[j] * (r[j] + .30 * S)
    mid = N[int(len(N) * .60)] + up[int(len(N) * .60)] * (r[int(len(N) * .60)] + .62 * S)
    bow = spline([pad + up[k] * .22, mid, saddle + up[j] * .28], 24)
    b.add(geo.sweep(bow, .20 * S, n=14, up=up[k], squash=.45, cap0=True, cap1=True), "key", "oct2")
    b.add(geo.sweep([saddle + (0, 0, -.75 * S), saddle + (0, 0, .75 * S)], .17 * S, n=16, cap0=True, cap1=True), "key", "body")
    b.ball(saddle + np.array([0, 0, .8 * S]), .22 * S, "body")
    b.ball(saddle - np.array([0, 0, .8 * S]), .22 * S, "body")
    # its two arms come down either side of the neck and meet under it
    j2 = int(len(N) * .10)
    foot = N[j2] + under[j2] * (r[j2] + .75 * S)
    for side in (1, -1):
        c = N[int(len(N) * .22)]
        mid1 = saddle * .45 + c * .55 + np.array([.45 * S, 0, side * (r[j] + .62) * 1.08])
        loop = spline([saddle + up[j] * .28 + (0, 0, side * .22), saddle * .8 + c * .2 + np.array([.55 * S, .1, side * r[j] * .95]),
                       mid1, foot + (0, .25, side * .55), foot], 50)
        b.add(geo.sweep(loop, .15 * S, n=12, squash=.75), "key", "oct2")


def mouthpiece(b, m0, tn, L, R):
    """Hard rubber: the shank with its bead, the barrel, the beak's wedge; the reed on the
    table below, the ligature round both, its two screws under."""
    S = b.S
    z = np.array([0, 0, 1.0])
    down = np.cross(tn, z)
    down = down if down[1] < 0 else -down
    n = 60
    u = np.linspace(0, 1, n)
    # outline above and below the axis, and half-width, along the length
    top = np.interp(u, [0, .02, .10, .12, .16, .55, .60, .97, 1], [.80, .92, .92, .84, .98, .92, .88, -.10, -.18]) * R
    bot = np.interp(u, [0, .02, .10, .12, .16, .30, .97, 1], [.80, .92, .92, .84, .98, .86, .62, .60]) * R * .0 + \
        np.interp(u, [0, .02, .10, .12, .16, .24, .97, 1], [.80, .92, .92, .84, .98, .74, .56, .54]) * R
    wid = np.interp(u, [0, .02, .10, .12, .16, .55, .97, 1], [.80, .92, .92, .84, .98, .92, .66, .60]) * R
    a = np.linspace(0, 2 * np.pi, 72, endpoint=False)
    rows = []
    for i in range(n):
        h = (top[i] + bot[i]) / 2
        c = m0 + tn * L * u[i] - down * (top[i] - bot[i]) / 2
        ca, sa = np.cos(a), np.sin(a)
        flat = np.clip((u[i] - .18) / .08, 0, 1)            # the table is flat under the reed
        yy = -ca * h
        yy = np.where(yy > 0, yy * (1 - flat) + flat * h * np.minimum(1, 1.9 * np.abs(ca) ** .8), yy)
        rows.append(c + wid[i] * sa[:, None] * z + yy[:, None] * down)
    pos = np.array(rows).reshape(-1, 3)
    tris = geo.grid_tris(n, 72)
    mesh = _with_normals(pos, tris)
    b.add(mesh, "rubber", "mouthpiece")
    b.add(geo.disc(m0, -tn, R * .8, 40), "rubber", "mouthpiece")
    tip = m0 + tn * L * 1.0 - down * (top[-1] - bot[-1]) / 2
    b.add(geo.disc(tip, tn, .12, 12), "rubber", "mouthpiece")
    b.pts["mouth"] = tip
    b.pts["mp0"], b.pts["mp_down"], b.pts["mp_L"], b.pts["mp_R"] = m0, down, L, R
    # the reed: flat, thinned to its tip
    e = np.linspace(.20, .985, 26)
    th = np.interp(e, [.2, .52, .985], [.30, .28, .035])
    c = np.array([m0 + tn * L * q + down * (np.interp(q, u, bot) + t / 2 + .02) for q, t in zip(e, th)])
    w = np.interp(e, [.2, .985], [.50, .64]) * R * 1.12
    P = []
    for i in range(len(e)):
        t = th[i]
        P.append([c[i] - z * w[i] - down * t / 2, c[i] + z * w[i] - down * t / 2, c[i] + z * w[i] * .93 + down * t / 2, c[i] - z * w[i] * .93 + down * t / 2])
    pos = np.array(P).reshape(-1, 3)
    tr = geo.grid_tris(len(e), 4)
    p2 = pos[tr].reshape(-1, 3)
    fn = np.cross(p2[1::3] - p2[0::3], p2[2::3] - p2[0::3])
    fn /= np.maximum(np.linalg.norm(fn, axis=1, keepdims=True), 1e-12)
    out = np.repeat(np.repeat(c[:, None], 4, 1).reshape(-1, 3)[tr[:, :1]], 1, 1).reshape(-1, 3)
    s = np.sign(np.sum(fn * (p2[0::3] - out), axis=1))
    s[s == 0] = 1
    b.add((p2, np.arange(len(p2)).reshape(-1, 3), np.repeat(fn * s[:, None], 3, 0), np.zeros((len(p2), 2))), "reed", "mouthpiece")
    b.pts["reed"] = c
    # the ligature
    for s0, s1 in ((.215, .275), (.375, .435)):
        ring = []
        for s in np.linspace(s0, s1, 4):
            tp, bt, wd = (np.interp(s, u, q) for q in (top, bot, wid))
            cc = m0 + tn * L * s - down * (tp - bt - .34) / 2
            h = (tp + bt + .34) / 2 + .075
            ring.append(cc + (wd + .085) * np.sin(a)[:, None] * z - h * np.cos(a)[:, None] * down)
        b.add(_with_normals(np.array(ring).reshape(-1, 3), geo.grid_tris(4, 72)), "key", "mouthpiece")
        for rr in (ring[0], ring[-1]):
            b.add(geo.sweep(np.vstack([rr, rr[:1]]), .055, n=8), "key", "mouthpiece")
    for s in (.245, .405):
        bt = np.interp(s, u, bot)
        p = m0 + tn * L * s + down * (bt + .62)
        b.add(geo.sweep([p - z * .85, p + z * .95], .12, n=14, cap0=True, cap1=True), "key", "mouthpiece")
        b.add(geo.sphere(p + z * .55, .20, 14), "key", "mouthpiece")
        b.add(geo.sphere(p - z * .25, .20, 14), "key", "mouthpiece")
        q = p + z * 1.0
        b.add(geo.lathe([(.01, -.06), (.27, -.06), (.31, 0), (.27, .06), (.01, .06)], q + down * .22, (.95, 0, .3), 24), "key", "mouthpiece")
    # the two bars between the bands
    for zz in (.62, -.62):
        p0 = m0 + tn * L * .275 + z * R * .98 * np.sign(zz) * .92 + down * .05
        p1 = m0 + tn * L * .375 + z * R * .96 * np.sign(zz) * .92 + down * .05
        b.add(geo.sweep([p0, p1], .26, n=12, up=z, squash=.28), "key", "mouthpiece")


def _with_normals(pos, tris):
    fn = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
    nor = np.zeros_like(pos)
    for i in range(3):
        np.add.at(nor, tris[:, i], fn)
    nor /= np.maximum(np.linalg.norm(nor, axis=1, keepdims=True), 1e-12)
    c = pos.mean(axis=0)
    if np.sum(nor * (pos - c)) < 0:
        nor = -nor
        tris = tris[:, ::-1]
    return pos, tris, nor, np.zeros((len(pos), 2))


def works(b):
    """The cups, the touches, the rods and the guards."""
    I, fr, S = b.I, b.fr, b.S
    X = I["bow_x"] / I["k"]
    C = I["cups"]
    sx, sx2 = I["stack_x"]
    yc = {k: v[1] for k, v in C.items()}
    zs = 1.75 * S                                  # the stacks' rod stands this far forward
    # the upper stack's rod and the lower's
    step = (C["A"][1] - C["B"][1]) / 2
    up0, up1 = C["smC"][1] - .8 * step, C["G"][1] + .45 * step
    lo0, lo1 = C["Gs"][1] - .55 * step, C["D"][1] + .35 * step
    a, bb = b.rod(sx2, up0, up1, zs, posts=(up0, yc["bis"] - .5 * step, up1), x1=sx2 + 6)
    a2, b2 = b.rod(sx2 + 6, lo0, lo1, zs, posts=(lo0, yc["Fs"] + .52 * step, yc["E"] + .55 * step, lo1), x1=sx2 + 14)

    def on(p, q, y):
        yy = fr(0, y)[1]
        t = (yy - p[1]) / (q[1] - p[1])
        return p + (q - p) * t

    kk = I["k"]
    order = [("smC", a, bb), ("B", a, bb), ("bis", a, bb), ("A", a, bb), ("G", a, bb),
             ("Fs", a2, b2), ("F", a2, b2), ("E", a2, b2), ("D", a2, b2)]
    for name, p, q in order:
        x, y, r, phi = C[name]
        h = on(p, q, y)
        b.body_cup(name, x, y, r, phi, h)
        hh = r * kk * .55
        b.sleeve(p, q, fr(0, y - hh)[1], fr(0, y + hh)[1], elem=name)
    # G sharp: from its own rod, on the bell's side of it
    x, y, r, phi = C["Gs"]
    b.body_cup("Gs", x, y, r, phi, on(a2, b2, y))
    b.sleeve(a2, b2, fr(0, y - r * kk * .4)[1], fr(0, y + r * kk * .4)[1], elem="Gs")

    # the left rods: high F sharp, E, C and B flat, from the side keys up
    lx = I["rods_x"]
    names = (("pE", lx[1], "sideE", I["side"][0]), ("sC", lx[2], "sideC", I["side"][1]), ("sBb", lx[0], "sideBb", I["side"][2]))
    for (cup, xr, touch, sd), zz in zip(names, (.95 * S, .45 * S, 1.35 * S)):
        ytop = yc[cup] - (8 if cup == "pE" else 0)
        p, q = b.rod(xr, ytop - 10, sd[1] + 6, zz, r=.165, elem="works", x1=xr + 2)
        b.sleeve(p, q, fr(0, ytop - 4)[1], fr(0, ytop + 22)[1], elem=cup)
        b.sleeve(p, q, fr(0, sd[1] - 24)[1], fr(0, sd[1] + 4)[1], elem=touch)
        x, y, r, phi = C[cup]
        b.body_cup(cup, x, y, r, phi, on(p, q, y))
        # the touch: a rounded bar on the player's side
        X0, Y0, hgt = sd
        c = fr(X0, Y0, 1.25 * S)
        if touch in b.down:
            c = c + np.array([.42, 0, -.30]) * S
        e1 = nrm(np.array([.90, .0, -.44]))
        w = I["side_w"]
        b.plate(touch, plates.rrect(w * 2.75 * S, hgt * 1.62, .28, 8), (c, e1, np.array([0, 1.0, 0])), th=.24 * S, bulge=.06)
        b.add(needle(on(p, q, Y0 - 6), c - np.array([0, 0, .1]), .17 * S, .14 * S, (0, 0, 1), .8), "key", touch)
    top = yc["hFs"] - 2
    b.rod(lx[0] - 2, top, I["side"][0][1] - 30, .9 * S, r=.14, posts=(top, I["side"][0][1] - 34), x1=lx[0] + 2)
    b.rod(lx[2] + 4, top + 2, yc["bis"], .6 * S, r=.14, posts=(top + 2, yc["pE"] + 2 * step * .6, yc["bis"] - 6))
    # high F sharp's cup, its rod between the two, and its touch by the right hand
    p, q = b.rod(sx, top + 2, I["hf"][1] - 44, 1.45 * S, r=.165, posts=(top + 2, yc["bis"] + step * .9, yc["Fs"] - 6), x1=sx + 6)
    x, y, r, phi = C["hFs"]
    b.body_cup("hFs", x, y, r, phi, on(p, q, y + 14))
    hx, hy = I["hf"]
    ctl = np.array([(-.42, 1.6), (.35, 1.75), (.55, .9), (.52, -.2), (.30, -1.5), (-.25, -1.7), (-.72, -1.25), (-.35, -.2), (-.30, .8)]) * (.92 if S == 1 else 1.02)
    b.plate("tFs", plates.smooth(ctl, 7), (fr(hx, hy, I["r_bot"] + .75 * S), nrm((1, 0, .25)), (0, 1, 0)), th=.22 * S, bulge=.05)
    b.add(needle(on(p, q, hy - 44), fr(hx + 6, hy - 22, I["r_bot"] + .5), .16 * S, .15 * S, (0, 0, 1), .8), "key", "tFs")
    # the alternate F sharp: an oval of pearl
    ax, ay = I["alt"]
    pc = fr(ax, ay, I["r_bot"] + .55 * S)
    e1, e2 = nrm((1, -.16, .32)), nrm((.16, 1, 0))
    ov = plates.circle(0, 0, 1, 48) * np.array([1.15, .56]) * S
    b.plate("tAlt", ov * 1.06, (pc, e1, e2), th=.20, bulge=0)
    b.plate("tAlt", ov * .93, (pc + np.cross(e1, e2) * .10, e1, e2), th=.10, mat="pearl", bulge=.07)

    # pearls: the left hand's on the upper rod, the right hand's on the lower
    zp = {"t1": 3.15, "tbis": 2.95, "t2": 3.2, "t3": 3.05, "r1": 4.30, "r2": 4.55, "r3": 4.65}
    drop = {"t1": 0, "tbis": 2, "t2": 6, "t3": 0, "r1": 0, "r2": 0, "r3": 0}
    for name, (x, y, r) in I["pearls"].items():
        z = zp[name] * (1.0 if S == 1 else 1.20)
        if name[0] == "t":
            h = on(a, bb, y + drop[name])
        else:
            cup = {"r1": "F", "r2": "E", "r3": "D"}[name]
            h = b.pts["cup_" + cup] + np.array([.35, -.1, .06])
        b.pearl(name, x, y, r, z, h)

    # the rods between the body and the bell: G sharp's table down to C sharp, B and B flat
    lw = I["low_x"]
    tx, ty = I["table"]
    ylo = I["bcups"]["lBb"][1]
    for i, (x, yend) in enumerate(zip(lw, (ylo + 45, ylo - 30, I["bcups"]["lB"][1] - 10))):
        b.rod(x - 16, ty - 4, yend, (1.0 - .55 * i) * S, r=.17, elem="works", x1=x + 2)
    b.rod(lw[0] - 14, ty + 8, I["bcups"]["Cs"][1] - 40, 1.65 * S, r=.15, posts=(ty + 10, ylo - 60, ylo + 85, I["bcups"]["Cs"][1] - 46), x1=lw[1] + 3)
    # the low cups, their arms from those rods
    low_h = dict(Cs=fr(lw[2] + 8, I["bcups"]["Cs"][1] - 62, 2.0 * S), lB=fr(lw[1] + 4, I["bcups"]["lB"][1] - 66, 2.1 * S),
                 lBb=fr(lw[1] - 4, I["bcups"]["lBb"][1] - 66, 2.1 * S), C=fr(sx - 38 if S == 1 else sx - 30, I["bcups"]["C"][1] - 96, 1.6 * S))
    for name, (x, y, r, n) in I["bcups"].items():
        n = nrm(n)
        p = fr(x, y)
        if name in ("lB", "lBb"):
            t = p[1] / fr(0, I["bell_y"])[1]
            rad = I["r_bow"] + (I["r_bell"] - I["r_bow"]) * t
            base = np.array([X, p[1], 0]) + n * (rad - .12)
            # keep the measured place across: slide along the wall
            base[0] += (p[0] - (base + n * 1.0)[0]) * .5
        else:
            c = X / 2
            v = np.array([p[0] - c, p[1], 0])
            v = v / max(np.linalg.norm(v), 1e-6) * c
            axis = np.array([c, 0, 0]) + v
            base = np.array([p[0], p[1], 0]) + n * (I["r_bow"] - .05) * np.array([.3, .3, 1])
            base[:2] = axis[:2] * .55 + p[:2] * .45
        b.hole(name, base, n, r, low_h[name], h=.50 * S)
    # the right little finger: E flat over C, their rollers, their rod
    px, py = I["pinky"]
    k = 1.0 if S == 1 else 1.12
    e1, e2 = nrm((1, 0, .35)), np.array([0, 1.0, 0])
    zpk = I["r_bot"] + .9 * S
    rodx = sx - 34 if S == 1 else sx - 26
    hw = 1.15 * k
    for name, sy in (("tEb", 1), ("tC", -1)):
        c = fr(px, py, zpk)
        if name in b.down:
            c = c + np.array([0, 0, -.42]) * S
        ol = np.array([(-hw, .16), (-hw * .1, .24), (hw * .75, .16), (hw, .42), (hw * .98, 1.0), (hw * .62, 1.62), (-hw * .1, 1.72), (-hw * .8, 1.60), (-hw * 1.06, 1.0)]) * np.array([1, sy]) * k
        b.plate(name, plates.smooth(ol, 6), (c, e1, e2), th=.22 * S, bulge=.05)
        rl = c + e2 * sy * .15 * k
        b.add(geo.sweep([rl - e1 * hw * .78, rl + e1 * hw * .78], .21 * k, n=20, cap0=True, cap1=True), "rubber", name)
        b.pts[name] = c + e2 * sy * .95 * k + np.cross(e1, e2) * .15
    pp, pq = b.rod(rodx, py - 70 * kk / 32.5, I["bcups"]["C"][1] - 50 * kk / 32.5, 1.6 * S, r=.18, posts=(py - 70 * kk / 32.5, I["bcups"]["C"][1] - 50 * kk / 32.5))
    x, y, r, phi = C["Eb"]
    b.body_cup("Eb", x, y, r, phi, fr(rodx, y, 1.6 * S))
    table(b)
    palm(b, on, a, bb)
    guards(b)
    # the body's octave vent
    vy = C["pE"][1] + 1.9 * step * .5
    b.rod(sx - 20, vy - 22, vy + 26, .2, r=.13, posts=(vy + 26,))
    n8 = nrm((-.85, 0, .52))
    base = np.array([0, fr(0, vy)[1], 0]) + n8 * rbody(I, fr, fr(0, vy)[1])
    op = .28 * S if "oct1" in b.down else 0
    b.add(geo.lathe([(.22, -.2), (.22, .28)], base, n8, 20), "body", "body")
    b.add(geo.lathe([(.01, 0), (.36, 0), (.40, .05), (.40, .24), (.33, .30), (.01, .31)], base + n8 * (.32 + op), n8, 30), "key", "oct1")
    b.pts["cup_oct1"] = base + n8 * .7


def table(b):
    """The left little finger's table: G sharp's pearl leaf, C sharp, B and B flat."""
    I, fr, S = b.I, b.fr, b.S
    tx, ty = I["table"]
    k = 1.0 if S == 1 else 1.10
    e1, e2 = nrm((1, -.25, -.55)), nrm((.25, 1, .0))
    n = np.cross(e1, e2)
    z = 2.35 * S
    parts = dict(
        tGs=((-26, -57), [(-.42, -.78), (.30, -.86), (.62, .1), (.45, .86), (-.18, .98), (-.62, .2)], "pearl"),
        tCs=((-12, -18), [(-.62, -.62), (.52, -.62), (.60, .62), (-.52, .70)], "key"),
        tB=((14, -22), [(-.42, -1.25), (.40, -1.35), (.62, 1.1), (-.30, 1.35)], "key"),
        tBb=((-4, 24), [(-.95, -.52), (.85, -.60), (1.0, .42), (-.80, .62)], "key"))
    q = I["k"] / 32.5 * k
    for name, ((dx, dy), ol, mat) in parts.items():
        c = fr(tx + dx * q, ty + dy * q, z)
        if name in b.down:
            c = c - n * .40 * S
        o = plates.smooth(np.array(ol) * k, 7)
        b.plate(name, o, (c, e1, e2), th=.20 * S, bulge=.05)
        if mat == "pearl":
            b.plate(name, o * .86, (c + n * .09, e1, e2), th=.10, mat="pearl", bulge=.08)
        b.pts[name] = c + n * .16
        b.add(needle(fr(I["low_x"][0] - 10 * q, ty + (18 + 9 * (name == "tBb")) * q, 1.4 * S), c - n * .12, .16 * S, .13 * S, n, .8), "key", name)
    c = fr(tx - 4 * q, ty + 2 * q, z + .06)
    c = c + n * .20
    b.add(geo.sweep([c - e1 * .72 * k, c + e1 * .62 * k], .21 * k, n=18, cap0=True, cap1=True), "rubber", "tBb")
    c = fr(tx + 3 * q, ty - 24 * q, z) + n * .26
    b.add(geo.sweep([c - e2 * .78 * k, c + e2 * .70 * k], .17 * k, n=18, cap0=True, cap1=True), "rubber", "tCs")


def palm(b, on, a, bb):
    """The palm keys D, E flat and F: leaves on the bell's side of the upper body, their
    stems up to their cups; and the front F's drop above the first pearl."""
    I, fr, S = b.I, b.fr, b.S
    C = I["cups"]
    kk = I["k"]
    (x1, y1), (x2, y2), _ = I["palm"]
    q = kk / 32.5 * (1 if S == 1 else 1.12)
    specs = (
        ("palmF", "pF", (x1 - 34 * q, y1 - 58 * q), (x1 + 6 * q, y1 + 4 * q), 1.05, 13, .6),
        ("palmEb", "pEb", (x1 - 30 * q, y1 - 34 * q), (x2 - 4 * q, y2 + 14 * q), 1.25, 16, 1.0),
        ("palmD", "pD", (x1 - 44 * q, y1 + 14 * q), (x2 - 14 * q, y2 - 30 * q), 1.0, 14, -.15),
    )
    for touch, cup, elbow, tip, w, _, zz in specs:
        x, y, r, phi = C[cup]
        rb = rbody(I, fr, fr(x, y)[1])
        n = np.array([np.sin(np.radians(phi)), 0, np.cos(np.radians(phi))])
        hinge = fr(elbow[0], elbow[1], zz)
        base = np.array([0, fr(x, y)[1], 0]) + n * rb
        c, nn = b.hole(cup, base, n, r, hinge, h=.34 * S, arm=False)
        press = np.array([-.34, 0, -.1]) * S if touch in b.down else np.zeros(3)
        t3 = fr(tip[0], tip[1], zz * .8) + press
        e3 = fr(elbow[0], elbow[1], zz)
        head = c + nn * .42 * S
        path = spline([head, head * .55 + e3 * .45 + np.array([.42, .2, 0]) * S, e3, (e3 + t3) / 2 + np.array([.06, -.02, .05]), t3], 60)
        s = np.linspace(0, 1, len(path))
        wid = np.interp(s, [0, .08, .5, .60, .82, .96, 1], [.26, .20, .24, .22, .52 * w, .42 * w, .10]) * S
        sq = np.interp(s, [0, .5, .65, 1], [.60, .60, .34, .30])
        b.add(geo.sweep(path, wid, n=22, up=(.8, 0, .6), squash=sq, cap0=True, cap1=True), "key", touch)
        b.pts[touch] = path[int(len(path) * .86)] + np.array([.1, 0, .25]) * S
        b.post(e3 + np.array([-.18, .3, 0]) * S, S=S * .9)
    fx, fy = I["front"]
    c = fr(fx, fy, 3.15 * S)
    ol = plates.smooth(np.array([(.62, 1.15), (.72, .4), (.38, -.55), (-.32, -1.18), (-.72, -.95), (-.60, -.1), (-.05, .75)]) * S, 7)
    b.plate("tfF", ol, (c, nrm((1, 0, -.12)), (0, 1, 0)), th=.24 * S, bulge=.14)
    h = on(a, bb, fy - 26 * q)
    b.add(geo.sweep(spline([h, fr(fx - 6 * q, fy - 66 * q, 2.8 * S), fr(fx + 20 * q, fy - 40 * q, 3.0 * S), c + np.array([.45, .75, -.05]) * S], 30), .14 * S, n=12), "key", "tfF")


def guards(b):
    """The two pierced guards: over B and B flat on the bell, and over low C on the bow; the
    adjusting screws with their black hubs in each."""
    I, fr, S = b.I, b.fr, b.S
    up, lo = b.pts["rest_lBb"], b.pts["rest_lB"]
    n = nrm((-.36, 0, .93))
    e2 = nrm(up - lo - n * ((up - lo) @ n))
    e1 = np.cross(e2, n)
    D = np.linalg.norm(up - lo)
    o = (up + lo) / 2 + n * .72 * S + e1 * .55 * S
    k = S
    h = D / 2
    ol = plates.smooth([(-.95 * k, h + 1.15 * k), (.1 * k, h + 1.75 * k), (1.35 * k, h + .85 * k), (1.70 * k, h - .6 * k), (1.55 * k, .6 * k), (1.62 * k, -.6 * k),
                        (1.75 * k, -h + .4 * k), (1.62 * k, -h - 1.3 * k), (.5 * k, -h - 2.35 * k), (-.75 * k, -h - 2.15 * k), (-.85 * k, -h - 1.1 * k), (-1.10 * k, -h * 1.0),
                        (-.55 * k, -h + 1.05 * k), (.35 * k, -.6 * k), (.35 * k, .6 * k), (-.55 * k, h - 1.05 * k), (-1.15 * k, h)], 7)
    holes = [plates.circle(-.12 * k, h * .985, .36 * k, 26), plates.circle(-.12 * k, -h * 1.0, .36 * k, 26),
             plates.smooth([(.95 * k, .70 * k), (1.22 * k, .1 * k), (1.10 * k, -.75 * k), (.80 * k, -.1 * k)], 7),
             plates.smooth([(-.45 * k, h + .85 * k), (.25 * k, h + 1.15 * k), (.62 * k, h + .72 * k), (-.1 * k, h + .62 * k)], 6),
             plates.smooth([(.1 * k, -h - .72 * k), (.95 * k, -h - .82 * k), (.75 * k, -h - 1.40 * k), (.15 * k, -h - 1.35 * k)], 6)]
    b.plate("body", ol, (o, e1, e2), th=.17 * S, holes=holes, elem="guard", bulge=.30 * S)
    for yy in (h * .985, -h):
        hub(b, o + e1 * -.12 * k + e2 * yy + n * .19 * S, n, k)
    wall = np.array([I["bow_x"] / I["k"], 0, 0])
    for u, v in ((.1, h + 1.6), (1.45, 0), (-.05, -h - 2.1)):
        p = o + e1 * u * k + e2 * v
        w = np.array([wall[0] + .9, p[1], 0]) if u > 1 else np.array([wall[0] - .6, p[1], 0])
        d = nrm(w - p)
        L = np.linalg.norm(w - p) - (I["r_bow"] + I["r_bell"]) / 2 * .98
        b.add(geo.sweep([p, p + d * max(L, .3)], .20 * S, n=16), "key", "guard")
        b.ball(p + n * .02, .27 * S, "guard")
    # low C
    c, nn = b.pts["rest_C"], b.pts["rest_n_C"]
    e2 = nrm(np.array([.34, 1, 0]) - nn * (np.array([.34, 1, 0]) @ nn))
    e1 = np.cross(e2, nn)
    o = c + nn * .62 * S - e2 * 1.25 * S - e1 * .55 * S
    ol = plates.smooth([(-2.35 * k, 1.05 * k), (-1.55 * k, .82 * k), (-.75 * k, .98 * k), (0, 1.02 * k), (.75 * k, .98 * k), (1.55 * k, .82 * k), (2.45 * k, 1.12 * k),
                        (2.40 * k, .1 * k), (1.60 * k, -1.05 * k), (0, -1.62 * k), (-1.60 * k, -1.05 * k), (-2.40 * k, .1 * k)], 7)
    holes = [plates.circle(0, .05 * k, .36 * k, 26),
             plates.smooth([(-1.95 * k, .62 * k), (-1.10 * k, .30 * k), (-1.05 * k, -.45 * k), (-1.75 * k, .0 * k)], 7),
             plates.smooth([(1.95 * k, .62 * k), (1.10 * k, .30 * k), (1.05 * k, -.45 * k), (1.75 * k, .0 * k)], 7)]
    b.plate("body", ol, (o, e1, e2), th=.17 * S, holes=holes, elem="guard", bulge=.30 * S)
    hub(b, o + e2 * .05 * k + nn * .30 * S, nn, k)
    for u in (-2.2, 2.2):
        p = o + e1 * u * k + e2 * .85 * k
        b.add(geo.sweep([p, p - nn * 1.5 * S], .18 * S, n=14), "key", "guard")
        b.ball(p, .24 * S, "guard")


def hub(b, p, n, k):
    b.add(geo.lathe([(.33, .02), (.36, .12), (.52, .16), (.62, .10), (.64, .0)], p, n, 40), "key", "guard")
    b.add(geo.lathe([(.34, -.25), (.33, .06), (.01, .02)], p, n, 30), "rubber", "guard")


def hardware(b):
    """The small parts a saxophone is full of: the feet of the stack's keys with their
    adjusting screws, the blued needle springs, the second rod behind each stack, the lugs
    that hold the long rods together."""
    I, fr, S = b.I, b.fr, b.S
    C = I["cups"]
    kk = I["k"]
    sx, sx2 = I["stack_x"]
    upper, lower = ("smC", "B", "bis", "A", "G"), ("Gs", "Fs", "F", "E", "D")
    for names, x0 in ((upper, sx2), (lower, sx2 + 8)):
        ys = [C[n][1] for n in names]
        # the second rod, a little behind and to the player's side of the first
        b.rod(x0 - .42 * kk * S, ys[0] - .5 * kk, ys[-1] + .7 * kk, 1.25 * S, r=.125,
              posts=(ys[0] - .5 * kk, (ys[1] + ys[2]) / 2, ys[-1] + .7 * kk), x1=x0 + 4 - .42 * kk * S)
        for i, n in enumerate(names[:-1]):
            r = C[n][2]
            y = C[n][1] + (r * .5 + .55) * kk * (1 if r > 1.2 else 1.1)
            a, e = fr(x0 + 2, y, 1.80 * S), fr(x0 + 2 + (1.05 + .25 * (i % 2)) * kk * S, y + 2, 2.00 * S)
            b.add(geo.sweep([a, e], .13 * S, n=14, up=(0, 0, 1), squash=.6, cap0=True, cap1=True), "key", "works")
            b.add(geo.lathe([(.01, -.16), (.17, -.16), (.19, -.12), (.19, .14), (.15, .19), (.01, .19)], e, (.25, .05, 1), 24), "key", "works")
            b.add(geo.lathe([(.01, 0), (.085, 0), (.085, .05), (.01, .05)], e + np.array([.25, .05, 1]) * .17, (.25, .05, 1), 16), "rubber", "works")
            # its needle spring, from the post up along the rod
            s0 = fr(x0 - 4, y + .5 * kk, 1.50 * S)
            b.add(geo.sweep(spline([s0, s0 + np.array([-.10, .8, .12]) * S, s0 + np.array([.06, 1.7, .22]) * S], 14), .042 * S, n=8), "steel", "works")
    # the lugs across the left rods and across the rods beside the bell
    lx = I["rods_x"]
    for y in (C["pEb"][1] + 1.0 * kk, C["bis"][1] - .6 * kk, C["Gs"][1] - .6 * kk):
        p, q = fr(lx[0] - 5, y, 1.0 * S), fr(sx - 6, y, .9 * S)
        b.add(geo.sweep([p, q], .12 * S, n=14, cap0=True, cap1=True), "key", "works")
        for x in lx:
            b.add(geo.sphere(fr(x + 1, y, 1.1 * S), .235 * S, n=14), "key", "works")
    lw = I["low_x"]
    b0, b1 = I["table"][1] + 1.7 * kk, I["bcups"]["lBb"][1] + 1.5 * kk
    b.rod(lw[2] - 4, b0 - .8 * kk, b1 + 3 * kk, .2 * S, r=.14, x1=lw[2] + 8)
    for t in (.12, .46, .80):
        y = b0 + (b1 - b0) * t
        p, q = fr(lw[0] - 24, y, 1.15 * S), fr(lw[2] + 8, y, .8 * S)
        b.add(geo.sweep([p, q], .12 * S, n=14, cap0=True, cap1=True), "key", "works")
        for x, z in ((lw[0] - 10, 1.45), (lw[1] - 6, 1.0), (lw[2] + 4, .6)):
            b.add(geo.sphere(fr(x, y, z * S), .24 * S, n=14), "key", "works")


def thumb(b):
    """The left thumb's: the octave key's plate over its black rest. They stand behind the
    tube, on the player's side, and are seen past its edge between the two side cups."""
    I, fr, S = b.I, b.fr, b.S
    C = I["cups"]
    kk = I["k"]
    y = (C["sC"][1] + C["sBb"][1]) / 2 - .10 * kk
    yy = fr(0, y)[1]
    n = nrm((-.80, 0, .60))
    r = rbody(I, fr, yy)
    e2 = np.array([0, 1.0, 0])
    e1 = np.cross(e2, n)
    c = np.array([0, yy, 0]) + n * (r + .62 * S)
    if "tOct" in b.down:
        c = c - n * .30 * S
    b.plate("tOct", plates.rrect(1.35 * S, 1.55 * S, .52 * S, 9), (c, e1, e2), th=.22 * S, bulge=.12)
    top = b.pts["cup_oct1"]
    b.add(geo.sweep(spline([c + e2 * .7 * S, c + e2 * 1.5 * S + n * .15, (c + top) / 2 + n * .30 * S, top - e2 * .3], 30), .15 * S, n=14, cap0=True, cap1=True), "key", "tOct")
    d = np.array([0, yy - 1.35 * S, 0]) + n * (r + .02)
    b.add(geo.lathe([(.01, .42), (.30, .42), (.42, .34), (.44, .20), (.44, -.1)], d, n, 30), "rubber", "body")
    b.pts["tOct"] = c + n * .15


def stand(b):
    """What holds it: a cradle under the bow and a yoke behind the body, on one post."""
    I, S = b.I, b.S
    X = I["bow_x"] / I["k"]
    c = X / 2
    r = I["r_bow"]
    ybot = -c * 1.02 - r
    a = np.linspace(np.radians(200), np.radians(340), 40)
    R = c + r + .32
    arc = np.stack([c + R * np.cos(a), R * np.sin(a) * 1.0, 0 * a], 1)
    b.add(geo.sweep(arc, .30 * S, n=20, cap0=True, cap1=True), "steel", "stand")
    for e in (arc[0], arc[-1]):
        b.add(geo.sweep([e, e + (0, 1.1 * S, .1)], .40 * S, n=20, cap0=True, cap1=True), "rubber", "stand")
    b.add(geo.sweep([(c, ybot - .3, 0), (c, ybot - 22, 0)], .42 * S, n=28), "steel", "stand")
    b.add(geo.sweep([(c, ybot - .2, 0), (c, ybot - 1.6 * S, 0)], .62 * S, n=28, cap1=True), "rubber", "stand")


def build(inst, down=(), with_stand=True):
    b = Build(inst, down)
    shell(b)
    neck(b)
    works(b)
    hardware(b)
    thumb(b)
    if with_stand:
        stand(b)
    return b
