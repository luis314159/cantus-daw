"""Round 51 design: the hands on the horn, contact first (the coordinator, 2026-12-19, pass 6:
«contact first, not angles first»).

Every finger has a place to be: a finger on a key has its pad's middle on its pearl; a finger
with no key rests its pad just over its pearl (or the little finger over its table); the
thumbs sit on their rest and under their hook. The fingers bend as a real one does on a
key (pass 7): arched, hard at the middle joint and less at the last, the tip coming down
onto its pearl from above (`PIP_BAND`, photos 26 and 36). The neighbours touch at their
middle joints. When those contacts cannot be met with natural angles it is the hand that
moves (round and onto the tube), never the fingers that bend further: `cost` scores a
placement of the hand, `solve_finger` lays one finger on its contact for a given hand.

The finger's bones run near its back (the rig's), so the pad is measured on the flesh: each
finger's last phalanx, at `PAD_AT` of its length, `depth` toward the palm side
(`profile`, from the rest mesh)."""

import numpy as np

import figure as F
import geo
import hand_rig as hr

# Pass 7 (the coordinator, 2026-12-19: «real fingers arch»): in photos 26 and 36 each finger
# bends hard at its middle joint and less at its last, the tip coming down onto its key from
# above, the hand domed over the tube. The bends are the photos' (`hands.py table` over
# photos 21, 26, 31, 22, 25, 20 and 36, 29, 07, 32, 34, 35): the middle joint 27-137 deg
# (medians 35-57; read off by eye on 26 and 36, 60-90), the last 5-64 (medians 18-43).
C_DIP = 0.5            # the last joint's bend for the middle one's, as the solver couples them
PIP_MAX = 100.0        # the middle joint at most (deg); the last then 50
PIP_BAND = (55.0, 95.0)  # the middle joint of a finger on its key, as the photos hold it
MCP_BAND = (30.0, 75.0)  # the knuckle of a finger on its key
PAD_AT = 0.55          # the pad's middle along the last phalanx
HOVER_PAD = 0.2        # cm: a finger with no key, its pad this far over its pearl
PRESS = 0.0            # cm: a pressing pad's middle on the pearl's face (the tip stays round)
GAP_MAX = 0.3          # cm: neighbours at their middle joints, at most this far apart
LITTLE_GAP_MAX = 0.8   # cm: the little finger, reaching for its own table, may part a little
FACE_MAX = 35.0        # deg: the pad faces its pearl within this
KNUCKLE_LINE = 20.0    # deg: the knuckles' line within this of the pearls' line


def _rest(fig, s):
    """Per finger (1-4): rest bone ways, their palm-side ways, lengths, the pad's depth below
    the last bone's line, and the finger's width at its middle joint (from the rest mesh)."""
    key = ("_grip", s)
    if key in fig:
        return fig[key]
    o = F.side(s)
    B = fig["bones"]
    P = fig["pos"]
    dom = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    pn = hr.palm_normal(fig, s)          # out of the palm (its face)
    out = {}
    for f in range(1, 5):
        us, vs, ls = [], [], []
        for k in range(3):
            b = B[o + 6 + f * 3 + k]
            u = geo.nrm(b[2] - b[1])
            us.append(u)
            vs.append(geo.nrm(pn - u * (pn @ u)))
            ls.append(float(np.linalg.norm(b[2] - b[1])))
        # the pad: the last phalanx's flesh, round its middle, toward the palm's side
        b = B[o + 6 + f * 3 + 2]
        q = P[dom == o + 6 + f * 3 + 2] - b[1]
        sa = q @ us[2]
        sel = (sa > 0.45 * ls[2]) & (sa < 0.65 * ls[2])
        depth = float((q[sel] @ vs[2]).max())
        # the width just before the middle joint (the proximal phalanx, across)
        b0 = B[o + 6 + f * 3]
        q = P[np.isin(dom, [o + 6 + f * 3, o + 6 + f * 3 + 1])] - b0[1]
        sa = q @ us[0]
        lat = np.cross(us[0], vs[0])
        sel = (sa > 0.55 * ls[0]) & (sa < 0.8 * ls[0])
        w = float((q[sel] @ lat).max() - (q[sel] @ lat).min())
        out[f] = dict(u=us, v=vs, L=ls, depth=depth, width=w)
    fig[key] = out
    return out


def _rot2(a):
    return np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]])


def _chain(K, ua, v0, L, t1, t2, t3):
    """The joints for absolute bends in the plane (ua, v0): flexion turns ua toward v0."""
    pts = [K]
    acc = 0.0
    dirs = []
    for ang, l in ((t1, L[0]), (t2, L[1]), (t3, L[2])):
        acc += ang
        d = np.cos(acc) * ua + np.sin(acc) * v0
        dirs.append(d)
        pts.append(pts[-1] + d * l)
    return pts, dirs


def _pad(R, pr, pts, dirs):
    """The pad's middle on the flesh, as the skin will put it (pose_fingers turns each bone
    by the least rotation from its rest way, so its palm side follows that turn)."""
    u2, v2 = R @ pr["u"][2], R @ pr["v"][2]
    vol = hr.between(u2, dirs[2]) @ v2
    return pts[2] + dirs[2] * pr["L"][2] * PAD_AT + vol * pr["depth"], vol


def solve_finger(K, R, pr, T):
    """One finger from its knuckle `K` (the hand turned by `R`) with its pad's middle on `T`:
    the abduction that brings `T` into the finger's bending plane, then the middle joint
    (the last coupled to it) for the reach and the knuckle for the aim. Returns the joints
    [K, PIP, DIP, tip], the bends (MCP, PIP, DIP, abduction; deg), the pad's miss (cm) and
    the pad's palm-side way."""
    u0 = R @ pr["u"][0]
    v0 = geo.nrm(R @ pr["v"][0] - u0 * ((R @ pr["v"][0]) @ u0))
    l0 = np.cross(u0, v0)
    L = pr["L"]
    Tt = np.array(T, float)
    for _ in range(4):
        d = Tt - K
        a = np.arctan2(d @ l0, d @ u0)
        ua = np.cos(a) * u0 + np.sin(a) * l0
        t2d = np.array([d @ ua, d @ v0])
        # in the plane: the pad as the middle bend `b` sets it (the knuckle at 0)
        dep = pr["depth"]

        def pad2(b, t1=0.0):
            e = np.array([1.0, 0.0])
            n = np.array([0.0, 1.0])
            p = _rot2(t1) @ e * L[0]
            p = p + _rot2(t1 + b) @ e * L[1]
            a3 = t1 + b + C_DIP * b
            p = p + _rot2(a3) @ (e * L[2] * PAD_AT + n * dep)
            return p
        want = float(np.linalg.norm(t2d))
        lo, hi = 0.0, np.radians(PIP_MAX)       # never past: the hand moves instead
        if np.linalg.norm(pad2(lo)) <= want:
            b = lo
        elif np.linalg.norm(pad2(hi)) >= want:
            b = hi
        else:
            for _ in range(28):
                m = 0.5 * (lo + hi)
                if np.linalg.norm(pad2(m)) > want:
                    lo = m
                else:
                    hi = m
            b = 0.5 * (lo + hi)
        p0 = pad2(b)
        t1 = np.arctan2(t2d[1], t2d[0]) - np.arctan2(p0[1], p0[0])
        pts, dirs = _chain(K, ua, v0, L, t1, b, C_DIP * b)
        pad, vol = _pad(R, pr, pts, dirs)
        err = pad - T
        if np.linalg.norm(err) < 0.005:
            break
        Tt = Tt - err
    ang = (np.degrees(t1), np.degrees(b), np.degrees(C_DIP * b), np.degrees(a))
    return pts, ang, float(np.linalg.norm(pad - T)), vol, pad


def contacts(sp, keys, pressed, W, Wd, S):
    """Per finger (index, middle, ring, little) the pad's target and its face's way out:
    on the pearl when the key is down, just over it when not; the little finger free (it
    has no key in these fingerings: `lay` rests it on the horn)."""
    out = []
    for k in keys:
        n = geo.nrm(Wd(sp["n_" + k]))
        c = W(sp["touch_" + k])
        out.append((c - n * PRESS * S if k in pressed else c + n * HOVER_PAD * S, n, k in pressed, c))
    out.append((None, None, False, None))      # the little finger: free (`lay`)
    return out


def _seg_dist(p, a, b):
    ab = b - a
    t = np.clip((p - a) @ ab / max(ab @ ab, 1e-9), 0.0, 1.0)
    return float(np.linalg.norm(p - (a + ab * t)))


def side_gap(ci, cj, wi, wj):
    """The gap between two neighbouring fingers at their middle joints: each one's middle
    joint to the other's bones from knuckle to last joint (the nearer), less their half
    widths (side by side, not where along the finger)."""
    d = min(min(_seg_dist(ci[1], cj[k], cj[k + 1]) for k in range(2)),
            min(_seg_dist(cj[1], ci[k], ci[k + 1]) for k in range(2)))
    return d - 0.5 * (wi + wj)


def lay(fig, s, wrist, fingers, targets, rest_on=None):
    """The four fingers on their targets for this hand placement: (chains, bends, misses,
    pad ways, pads, middle-joint gaps, the targets met). A free finger (its target None:
    the little one, with no key in the fingering) curls as its neighbour does and rests its
    pad on the horn where it falls (`rest_on(p)`: the body's surface point and way out
    nearest `p`), `HOVER_PAD` over it."""
    o = F.side(s)
    B = fig["bones"]
    rest = _rest(fig, s)
    R = hr.hand_turn(fig, s, fingers, wrist)
    wr = B[o + F.HAND][1]
    chains, angs, miss, vols, pads, tg = [], [], [], [], [], []
    for f in range(1, 5):
        K = wrist + R @ (B[o + 6 + f * 3][1] - wr)
        t = targets[f - 1]
        if t[0] is None:
            # the free finger: its neighbour's bends, then down onto the horn
            pr = rest[f]
            u0 = R @ pr["u"][0]
            v0 = geo.nrm(R @ pr["v"][0] - u0 * ((R @ pr["v"][0]) @ u0))
            l0 = np.cross(u0, v0)
            t1, t2, _, a = np.radians(angs[-1])
            ua = np.cos(a) * u0 + np.sin(a) * l0
            pts, dirs = _chain(K, ua, v0, pr["L"], t1, t2, C_DIP * t2)
            p0 = _pad(R, pr, pts, dirs)[0]
            c, n = rest_on(p0)
            t = (c + n * HOVER_PAD, n, False, c)
        pts, ang, m, vol, pad = solve_finger(K, R, rest[f], t[0])
        chains.append(pts)
        angs.append(ang)
        miss.append(m)
        vols.append(vol)
        pads.append(pad)
        tg.append(t)
    gaps = [side_gap(chains[i], chains[i + 1], rest[i + 1]["width"], rest[i + 2]["width"])
            for i in range(3)]
    return chains, angs, miss, vols, pads, gaps, tg


def authored(fig, s, wrist, fingers, angs):
    """Pass 8 (the coordinator, 2026-12-19: «pose the left hand as an animator would»): the
    four fingers at explicit bends, per finger (MCP, PIP, DIP, abduction; deg), for this hand
    placement. Returns (chains, bends, pads, pad ways, middle-joint gaps) as `lay` does."""
    o = F.side(s)
    B = fig["bones"]
    rest = _rest(fig, s)
    R = hr.hand_turn(fig, s, fingers, wrist)
    wr = B[o + F.HAND][1]
    chains, pads, vols = [], [], []
    for f in range(1, 5):
        K = wrist + R @ (B[o + 6 + f * 3][1] - wr)
        pr = rest[f]
        u0 = R @ pr["u"][0]
        v0 = geo.nrm(R @ pr["v"][0] - u0 * ((R @ pr["v"][0]) @ u0))
        l0 = np.cross(u0, v0)
        t1, t2, t3, a = np.radians(angs[f - 1])
        ua = np.cos(a) * u0 + np.sin(a) * l0
        pts, dirs = _chain(K, ua, v0, pr["L"], t1, t2, t3)
        pad, vol = _pad(R, pr, pts, dirs)
        chains.append(pts)
        pads.append(pad)
        vols.append(vol)
    gaps = [side_gap(chains[i], chains[i + 1], rest[i + 1]["width"], rest[i + 2]["width"])
            for i in range(3)]
    return chains, [tuple(a) for a in angs], pads, vols, gaps


SLOPE_MAX = 15.0       # deg: a finger on its key runs round the tube, square to its length


def cost(fig, s, wrist, fingers, targets, clear, rest_on, terms=None, axis=None):
    """A hand placement's badness: the pads off their marks, bends outside a real finger's
    on a key, the pads not facing their pearls, neighbours apart (a rake) or through each
    other, a joint or the wrist inside the horn and its keys (`clear(p, m)`: how far `p` is
    nearer the body's surface than `m` cm, in the horn's scale)."""
    chains, angs, miss, vols, pads, gaps, targets = lay(fig, s, wrist, fingers, targets, rest_on)
    t = dict(miss=0.0, mcp=0.0, pip=0.0, abd=0.0, face=0.0, inside=0.0, gap=0.0, line=0.0, slope=0.0)
    for i, (t1, t2, t3, a) in enumerate(angs):
        t["miss"] += 400.0 * miss[i] ** 2
        # the knuckle bent too (photos: 34-105 deg, medians 41-55): the hand domed over
        # the tube, not the fingers sticking out straight from it
        t["mcp"] += 0.03 * (max(0.0, MCP_BAND[0] - t1) ** 2 + max(0.0, t1 - MCP_BAND[1]) ** 2)
        t["pip"] += 0.05 * (max(0.0, PIP_BAND[0] - t2) ** 2 + max(0.0, t2 - PIP_BAND[1]) ** 2)
        t["abd"] += 0.03 * max(0.0, abs(a) - 15.0) ** 2
        face = np.degrees(np.arccos(np.clip(-(vols[i] @ targets[i][1]), -1, 1)))
        t["face"] += 0.01 * max(0.0, face - FACE_MAX) ** 2
        if axis is not None and targets[i][2]:
            # photos 26, 21, 36: each finger on a key square to the tube, its knuckle level with
            # its pearl (the hand's knuckles along the tube, not below the pearls)
            d = geo.nrm(pads[i] - chains[i][0])
            sl = np.degrees(np.arcsin(np.clip(abs(d @ axis), 0, 1)))
            t["slope"] += 0.05 * max(0.0, sl - SLOPE_MAX) ** 2
        for j, p in enumerate(chains[i][:3]):
            t["inside"] += 50.0 * clear(p, 1.5 if j == 0 else 1.3) ** 2
    for i, g in enumerate(gaps):
        top = GAP_MAX if i < 2 else LITTLE_GAP_MAX
        # side by side: touching, never through each other
        t["gap"] += 400.0 * (max(0.0, g - top) ** 2 + max(0.0, -0.03 - g) ** 2)
    t["inside"] += 50.0 * clear(wrist, 2.5) ** 2
    # the knuckles in a line along the pearls (the fingers side by side, not fanned out)
    kl, pl = chains[0][0] - chains[2][0], targets[0][0] - targets[2][0]
    ang = np.degrees(np.arccos(np.clip(geo.nrm(kl) @ geo.nrm(pl), -1, 1)))
    t["line"] = 0.05 * max(0.0, ang - KNUCKLE_LINE) ** 2
    if terms is not None:
        terms.update(t)
    return sum(t.values())


def report(fig, s, P, chains, targets, S, laid=None):
    """Measured on the skinned mesh: per finger the pad's middle (the last phalanx's flesh
    nearest the pearl's face) to the target's contact point (3-D, cm), the last/middle
    joint ratio and the last joint (deg); the neighbour gaps at the middle joints."""
    o = F.side(s)
    dom = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    rest = _rest(fig, s)
    rows = []
    if laid:
        targets = laid[6]
    for f in range(1, 5):
        T, n, down, c = targets[f - 1]
        # the pad's middle on the mesh: the last phalanx's flesh round `PAD_AT` of its
        # length, its outermost on the palm's side
        ch = chains[f - 1]
        u = geo.nrm(ch[3] - ch[2])
        L3 = float(np.linalg.norm(ch[3] - ch[2]))
        vol = laid[3][f - 1] if laid else -n
        q = P[dom == o + 6 + f * 3 + 2] - ch[2]
        sa = q @ u
        band = (sa > (PAD_AT - 0.15) * L3) & (sa < (PAD_AT + 0.15) * L3)
        va = q[band] @ vol
        pad = ch[2] + q[band][va > va.max() - 0.12].mean(0)
        hmin = float((pad - c) @ n)
        b1 = np.degrees(np.arccos(np.clip(geo.nrm(ch[2] - ch[1]) @ geo.nrm(ch[1] - ch[0]), -1, 1)))
        b2 = np.degrees(np.arccos(np.clip(geo.nrm(ch[3] - ch[2]) @ geo.nrm(ch[2] - ch[1]), -1, 1)))
        rows.append(dict(down=bool(down), pad_to_pearl=float(np.linalg.norm(pad - c)),
                         height=hmin, lateral=float(np.linalg.norm((pad - c) - ((pad - c) @ n) * n)),
                         pip=float(b1), dip=float(b2), ratio=float(b2 / max(b1, 1e-6)),
                         solver_miss=float(laid[2][f - 1]) if laid else None,
                         abd=float(laid[1][f - 1][3]) if laid else None,
                         mcp=float(laid[1][f - 1][0]) if laid else None,
                         solver_pad=float(np.linalg.norm(laid[4][f - 1] - c)) if laid else None))
    gaps = [side_gap(chains[i], chains[i + 1], rest[i + 1]["width"], rest[i + 2]["width"])
            for i in range(3)]
    return dict(fingers=rows, gaps=gaps)
