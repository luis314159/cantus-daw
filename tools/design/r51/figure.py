"""Round 51 design: the app's realistic figures (ADR 0159, `assets/figures/*.fig`) posed to
play a saxophone, for the design sheets.

The body is posed by forward kinematics (each bone turned in its parent's frame), the arms
by a two-bone reach to the wrist with the elbow's plane kept (no candy-wrapper twist), the
hands and fingers by `tools/arcus-figures/hand_rig.py::pose_joints` (the Python mirror of
`scene/figure/fingers.rs::curl` and `bowed_human::arm_aims`). Skinning is linear blend, as the
app's. The app's own posing will be a PlayRig (ADR 0159) filled by the winds; this is its
sketch.
"""
import os
import struct
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
FIGS = os.path.join(ROOT, "crates", "cantus-ui", "assets", "figures")
sys.path.insert(0, os.path.join(ROOT, "tools", "arcus-figures"))
import hand_rig as hr  # noqa: E402

import geo  # noqa: E402
from shade import Mat, lin  # noqa: E402

HIPS, SPINE, CHEST, NECK, HEAD = range(5)
SKIN, LIPS, HAIR, VELVET, WOOL, SHIRT, TIE, SHOES, EYE, IRIS, LASH, NAIL, JEWEL = range(13)
CARD_HAIR, CARD_BROW, CARD_LASH, SHELL, SCALP = 13, 14, 15, 16, 17


def side(s):
    return 5 + 24 * s


CLAV, UP1, UP2, FO1, FO2, HAND = range(6)
THIGH, SHIN, FOOT = 21, 22, 23


def read_uv(path):
    b = open(path, "rb").read()
    o = 4 + 2
    nb, = struct.unpack_from("<H", b, o)
    o += 2 + nb * struct.calcsize("<h9f")
    nm, = struct.unpack_from("<H", b, o)
    o += 2
    for _ in range(nm):
        l = b[o]
        o += 1 + l + 12
    nv, = struct.unpack_from("<I", b, o)
    o += 4
    dt = np.dtype([("p", "<i2", 3), ("i", "u1", 4), ("w", "u1", 4), ("lum", "u1"), ("red", "i1"),
                   ("uv", "<f2", 2)])
    arr = np.frombuffer(b, dt, nv, o)
    return arr["uv"].astype(float), arr["lum"].astype(float), arr["red"].astype(float)


def load(who):
    path = os.path.join(FIGS, f"{who}.fig")
    fig = hr.read_fig(path)
    uv, lum, red = read_uv(path)
    fig["uv"] = uv
    fig["lum"] = 0.35 + lum / 255.0
    fig["red"] = red / 100.0
    fig["who"] = who
    fig["sole"] = fig["marks"]["sole"][1]
    hand_detail(fig)
    return fig


# ----------------------------------------------------------------------------------------
# The hands' detail (the owner, 2026-12-19: «Las manos siguen viéndose muy raras»: rubber
# fingers, no knuckles, no creases). Done on the rest mesh before posing, so it bends with
# the fingers: the hands' triangles split once (a finer net for the detail), each finger's
# joints a little fuller than the shafts between them and more so on the back (the
# knuckles), the back of the hand raised over the four MCP heads, the fingers narrowing
# a little to the tip; creases drawn in the vertex colour across the palm side of the
# middle and last joints and at the finger's root, fine wrinkles over the back knuckles.
# Pass 9 (the owner: «los dedos se ven muy gruesos»; the coordinator: lumpy knuckles): the
# knuckles lower and broader (relief, not lumps), the phalanges' swell and the last pad less
# full (they made each phalanx a sausage and the tip a ball).
HAND_DETAIL = dict(
    pip=(0.09, 0.36), dip=(0.06, 0.28), mcp=(0.13, 0.42),     # back knuckles (radial cm, along σ cm)
    pinch=0.05, pinch_w=0.22,                                # the palm side and sides narrow at a joint
    swell=0.04,                                              # ... and swell between (the phalanx pads)
    taper=0.14,                                              # radius lost root -> tip
    pad=0.035,                                               # the last pad fuller (cm)
    crease=0.40, crease_w=0.06,                              # palm-side creases (darker)
    wrinkle=0.34, wrinkle_w=0.2,                             # over the back knuckles
    red_knuckle=0.24, red_tip=0.27, red_nail=0.16,           # redder skin (vertex colour)
    pale=0.10, free_edge=0.07,                               # the palm's edge paler; the nail's free edge (cm)
    wrist_wide=0.09, wrist_len=2.6, ulna=0.22,               # the wrist's width, its ulna
    flat=0.35, flat_pct=55,                                  # the back's dome lowered above this
    ulnar=0.30,                                              # the little finger's side drawn in
    smooth=6,                                                # Taubin passes over the hands
)


def _hand_bones(s):
    o = side(s)
    return [o + HAND] + [o + 6 + f * 3 + k for f in range(5) for k in range(3)]


def _subdivide(fig, tri_mask):
    """Each masked triangle into four (edge midpoints shared); every per-vertex array
    carried, the bone weights merged (the four strongest kept)."""
    T = fig["tris"]
    sel = np.where(tri_mask)[0]
    edges = {}
    nv = len(fig["pos"])
    new_pairs = []

    def mid(a, b):
        key = (a, b) if a < b else (b, a)
        if key not in edges:
            edges[key] = nv + len(new_pairs)
            new_pairs.append(key)
        return edges[key]
    new_tris = []
    for i in sel:
        a, b, c = T[i]
        ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
        new_tris += [(a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca)]
    pr = np.array(new_pairs)
    # each new midpoint and its edge (`_snap_hanging`: where the edge's other triangle stays
    # whole, the midpoint must stay on its line)
    fig.setdefault("mids", []).append((np.arange(nv, nv + len(pr)), pr))
    for k in ("pos", "uv", "det", "lum", "red"):
        v = fig[k]
        fig[k] = np.concatenate([v, (v[pr[:, 0]] + v[pr[:, 1]]) * 0.5])
    ids, ws = fig["ids"], fig["ws"]
    ni = np.zeros((len(pr), 4), ids.dtype)
    nw = np.zeros((len(pr), 4))
    for n, (a, b) in enumerate(pr):
        acc = {}
        for j in range(4):
            acc[ids[a, j]] = acc.get(ids[a, j], 0.0) + ws[a, j] * 0.5
            acc[ids[b, j]] = acc.get(ids[b, j], 0.0) + ws[b, j] * 0.5
        top = sorted(acc.items(), key=lambda kv: -kv[1])[:4]
        tot = sum(w for _, w in top) or 1.0
        for j, (bi, w) in enumerate(top):
            ni[n, j], nw[n, j] = bi, w / tot
    fig["ids"] = np.concatenate([ids, ni])
    fig["ws"] = np.concatenate([ws, nw])
    keep = ~tri_mask
    rep = np.repeat(sel, 4)
    fig["tris"] = np.concatenate([T[keep], np.array(new_tris, T.dtype)])
    fig["mat"] = np.concatenate([fig["mat"][keep], fig["mat"][rep]])
    fig["part"] = np.concatenate([fig["part"][keep], fig["part"][rep]])


def _seg_param(P, pts):
    """Each point's nearest place on the polyline `pts`: (arc length, foot, segment)."""
    best = np.full(len(P), np.inf)
    s_out = np.zeros(len(P))
    foot = np.zeros_like(P)
    seg = np.zeros(len(P), int)
    acc = 0.0
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        L = np.linalg.norm(b - a)
        u = (b - a) / L
        t = np.clip((P - a) @ u, 0, L)
        f = a + np.outer(t, u)
        d = np.linalg.norm(P - f, axis=1)
        m = d < best
        best[m], s_out[m], foot[m], seg[m] = d[m], acc + t[m], f[m], i
        acc += L
    return s_out, foot, seg


# The fingers' proportions (the coordinator, 2026-12-19: spidery fingers). Measured as finger
# width over the index-to-little knuckle span: photos 26 and 36 0.31 and 0.27 (finger
# 27 and 22 px over 86 and 82 px); ours were 0.24 (hers) and 0.26 (his). So the flesh of
# each finger is widened about its own middle line.
#
# Pass 9 (the owner, 2026-12-19: «los dedos se ven muy gruesos»): each finger straightened
# along its joints on photos 25, 32 and 36 and on ours from the same cameras (grip/straight.py)
# and read on a grid in units of its length to the flesh's end. Ours were wider than the
# photos at the middle joint (+7 … +31 %, median +10 %) and more so across the last phalanx
# (+15 … +34 %, median +20 %), and the last phalanx was short: from the last joint to the
# flesh's end the photos give 0.97 of the middle phalanx (0.82 … 1.05, eight fingers), ours
# 0.72 … 0.79 (pass 5 had shortened it by 10 %, against the bones' ratio, but a fingertip's
# pad reaches past its bone). So: the last phalanx lengthened per finger to 0.95 of the middle
# one, the width 7 % under pass 5's, and the finger narrowing past the middle joint (to 0.94
# across the last phalanx's middle, 0.91 at the end) so the tip is no ball: measured again
# from the same cameras, the last phalanx then 0.69 … 0.76 of the middle joint's width, the
# photos 0.64 … 0.86 (median 0.715; 0.15 here gave 0.63 … 0.76). `R51_FINGER_W`
# scales every finger's width (the sheet's variants B and C: 0.92 and 1.08).
FINGER_WIDEN = {"woman": 1.12, "man": 1.08}
THUMB_WIDEN = {"woman": 1.1, "man": 1.08}
DISTAL = {1: 1.13, 2: 1.18, 3: 1.08, 4: 1.0}      # the last phalanx's length, per finger
TIP_TAPER = 0.09
# Pass 10 (the coordinator: «the thumb is long»): the thumb's proximal phalanx against the
# index's, 0.91 here where hands measure about 0.8 (proximal phalanges about 31 and 39 mm in
# an adult hand); 0.9 of it brings the thumb's MCP-to-tip to 0.69 of the index's MCP-to-tip,
# a hand's own ratio
THUMB_PP = 0.9
# Pass 10 (the coordinator: the fingers «spread like a rake»): the rig's index knuckle stood
# 2.41 cm from the middle's (2.64 his) where the middle-ring pair is 1.69 (1.95) and a hand's
# index-middle is about 1.9 to 2.0 (2.1 to 2.2): a 7 mm gap at the root, so the index stood
# apart in every pose; the little's, 1.93 (2.16) from the ring's, likewise. Each moved toward
# its neighbour by this (cm), the palm's edge on its side with it, fading to nothing at the
# wrist: index-middle 1.99 (2.19), ring-little 1.65 (1.86). The flesh beyond the moved
# knuckle follows by a quarter only: a hand's edge stands about 1.1 cm off its outer
# knuckles, ours 0.8, so the breadth over the length stays near ANSUR II's means (0.44, 0.46).
FINGER_IN = {"woman": {1: 0.42, 4: 0.28}, "man": {1: 0.45, 4: 0.30}}                                  # width lost from the middle joint to the end


def _centre_line(P, dom, B, o, f):
    pts = [B[o + 6 + f * 3][1], B[o + 7 + f * 3][1], B[o + 8 + f * 3][1], B[o + 8 + f * 3][2]]
    offs = []
    for k in range(3):
        bv = np.where(dom == o + 6 + f * 3 + k)[0]
        u = geo.nrm(pts[k + 1] - pts[k])
        q = P[bv].mean(0) - pts[k]
        offs.append(q - u * (q @ u))
    return [pts[0] + offs[0], pts[1] + (offs[0] + offs[1]) / 2, pts[2] + (offs[1] + offs[2]) / 2,
            pts[3] + offs[2]], offs


def hand_proportions(fig):
    who = fig.get("who", "woman")
    B = fig["bones"]
    P = fig["pos"].copy()
    dom = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    for s in (0, 1):
        o = side(s)
        for f_, amt in FINGER_IN.get(who, {}).items():
            nb = 2 if f_ == 1 else 3
            hi = np.asarray(B[o + 6 + f_ * 3][1], float)
            hm = np.asarray(B[o + 6 + nb * 3][1], float)
            u = geo.nrm(hm - hi)
            dv = u * amt
            wr = np.asarray(B[o + HAND][1], float)
            ax = geo.nrm((hi + hm) / 2 - wr)
            hv = dom == o + HAND
            dd = np.linalg.norm(hi - hm)
            lv = (P[hv] - hm) @ -u
            wl = np.clip(lv / dd, 0, 1) * (1 - 0.75 * np.clip((lv - dd) / 0.8, 0, 1))
            wa = np.clip(((P[hv] - wr) @ ax) / ((hi - wr) @ ax), 0, 1) ** 1.5
            P[hv] += np.outer(wl * wa, dv)
            iv = np.isin(dom, [o + 6 + f_ * 3 + k for k in range(3)])
            P[iv] += dv
            for k in range(3):
                b = B[o + 6 + f_ * 3 + k]
                B[o + 6 + f_ * 3 + k] = (b[0], np.asarray(b[1]) + dv, np.asarray(b[2]) + dv, b[3])
        for f in range(5):
            kw = (THUMB_WIDEN if f == 0 else FINGER_WIDEN)[who] * float(os.environ.get("R51_FINGER_W", "1"))
            cl, offs = _centre_line(P, dom, B, o, f)
            Ls = np.cumsum([0] + [np.linalg.norm(cl[i + 1] - cl[i]) for i in range(3)])
            fv = np.where(np.isin(dom, [o + 6 + f * 3 + k for k in range(3)]))[0]
            sv, foot, seg = _seg_param(P[fv], cl)
            rv = P[fv] - foot
            # full width from a little past the knuckle (the web stays where it joins)
            k = 1.0 + (kw - 1.0) * np.clip((sv - 0.1) / 0.7, 0, 1)
            nf = foot.copy()
            if f == 0 and THUMB_PP != 1.0:
                bp_, bd_ = B[o + 7], B[o + 8]
                dl = (np.asarray(bp_[2]) - np.asarray(bp_[1])) * (1.0 - THUMB_PP)
                mid = (sv > Ls[1]) & (sv <= Ls[2])
                nf[mid] = cl[1] + (foot[mid] - cl[1]) * THUMB_PP
                nf[sv > Ls[2]] = foot[sv > Ls[2]] - dl
                B[o + 7] = (bp_[0], bp_[1], np.asarray(bp_[2]) - dl, bp_[3])
                B[o + 8] = (bd_[0], np.asarray(bd_[1]) - dl, np.asarray(bd_[2]) - dl, bd_[3])
            if f > 0:
                # narrower past the middle joint, most at the tip
                u = np.clip((sv - Ls[1]) / (Ls[3] - Ls[1]), 0, 1)
                k = k * (1.0 - TIP_TAPER * u ** 1.3)
                dist = sv > Ls[2]
                nf[dist] = cl[2] + (foot[dist] - cl[2]) * DISTAL[f]
            P[fv] = nf + rv * k[:, None]
            if f > 0:
                b = B[o + 8 + f * 3]
                B[o + 8 + f * 3] = (b[0], b[1], b[1] + (b[2] - b[1]) * DISTAL[f], b[3])
    fig["pos"] = P


def hand_detail(fig, D=HAND_DETAIL):
    B = fig["bones"]
    dom = fig["ids"][np.arange(len(fig["pos"])), fig["ws"].argmax(1)]
    hand_v = np.isin(dom, _hand_bones(0) + _hand_bones(1))
    _subdivide(fig, hand_v[fig["tris"]].all(1))
    # pass 7: the fingers split once more (about 1 mm apart), fine enough for the folds over
    # the knuckles and the creases
    dom = fig["ids"][np.arange(len(fig["pos"])), fig["ws"].argmax(1)]
    fing = np.isin(dom, [side(s) + 6 + f * 3 + k for s in (0, 1) for f in range(5) for k in range(3)])
    _subdivide(fig, fing[fig["tris"]].all(1))
    hand_proportions(fig)
    P = fig["pos"]
    dom = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    fig["hand_v"] = np.isin(dom, _hand_bones(0) + _hand_bones(1))
    disp = np.zeros_like(P)
    shade_ = np.ones((len(P), 3))
    nail_v = np.zeros(len(P), bool)
    nail_v[np.unique(fig["tris"][fig["mat"] == NAIL])] = True
    g = lambda x, w: np.exp(-(x / w) ** 2)
    for s in (0, 1):
        o = side(s)
        mcp_heads = []
        backs = []
        for f in range(1, 5):
            bs = [B[o + 6 + f * 3 + k] for k in range(3)]
            pts = [bs[0][1], bs[1][1], bs[2][1], bs[2][2]]
            mcp_heads.append(pts[0])
            fv = np.where(np.isin(dom, [o + 6 + f * 3 + k for k in range(3)]))[0]
            # the bones run near the back of the finger: the finger's own middle line is
            # each bone's line moved to its flesh's centroid
            offs = []
            for k in range(3):
                bv = np.where(dom == o + 6 + f * 3 + k)[0]
                u = geo.nrm(pts[k + 1] - pts[k])
                q = P[bv].mean(0) - pts[k]
                offs.append(q - u * (q @ u))
            pts = [pts[0] + offs[0], pts[1] + (offs[0] + offs[1]) / 2,
                   pts[2] + (offs[1] + offs[2]) / 2, pts[3] + offs[2]]
            Ls = np.cumsum([0] + [np.linalg.norm(pts[i + 1] - pts[i]) for i in range(3)])
            # the back: the way from the last bone's middle line to its nail
            nv = fv[nail_v[fv]]
            a, b = pts[2], pts[3]
            u = (b - a) / np.linalg.norm(b - a)
            back = P[nv].mean(0) - a if len(nv) else -hr.palm_normal(fig, s)
            back = back - u * (back @ u)
            back /= np.linalg.norm(back)
            backs.append(back)
            sv, foot, seg = _seg_param(P[fv], pts)
            rv = P[fv] - foot
            rho = np.maximum(np.linalg.norm(rv, axis=1), 1e-6)
            rh = rv / rho[:, None]
            c = rh @ back                       # +1 on the back, -1 on the palm side
            dor = np.clip(c, 0, 1)
            pal = np.clip(-c, 0, 1)
            dr = np.zeros(len(fv))
            # pass 7 (the coordinator: «fingers like tubes of equal thickness»): the joints
            # stand out on the back (the knuckles) and pinch in on the palm side and the
            # sides, where the creases are; between them the phalanges swell, their pads
            # fullest on the palm side
            for (amp, w), sj in ((D["pip"], Ls[1]), (D["dip"], Ls[2])):
                dr += amp * g(sv - sj, w) * dor ** 1.5
                dr -= D["pinch"] * g(sv - sj, D["pinch_w"]) * (1.0 - dor) * (0.7 if sj == Ls[2] else 1.0)
            dr += D["mcp"][0] * 0.5 * g(sv, D["mcp"][1]) * dor ** 2
            for k in range(3):
                inb = (sv >= Ls[k]) & (sv < Ls[k + 1])
                ph = np.clip((sv - Ls[k]) / (Ls[k + 1] - Ls[k]), 0, 1)
                bulge = np.sin(np.pi * ph) ** 1.5 * (0.35 + 0.65 * pal ** 0.8 + 0.3 * (1 - np.abs(c)))
                dr += D["swell"] * (0.7 if k == 2 else 1.0) * bulge * inb
            # the shafts narrow toward the tip; the last pad a little fuller
            dr -= D["taper"] * rho * (sv / Ls[3])
            padz = np.clip((sv - Ls[2]) / (Ls[3] - Ls[2]), 0, 1)
            dr += D["pad"] * pal ** 1.5 * np.sin(np.pi * np.clip(padz * 1.1, 0, 1))
            dr[nail_v[fv]] *= 0.3
            disp[fv] += rh * dr[:, None]
            # creases on the palm side: two at the middle joint, one at the last, one at
            # the finger's root; fine wrinkles over the back of the middle joint
            cw = D["crease_w"]
            line = (g(sv - (Ls[1] - 0.12), cw) + g(sv - (Ls[1] + 0.1), cw) + g(sv - Ls[2], cw)
                    + 0.8 * g(sv - 0.75, cw * 1.3))
            dark = D["crease"] * np.clip(line, 0, 1) * np.clip((pal - 0.25) / 0.5, 0, 1)
            # the back of the middle joint: a few loose folds across it (dark lines on a
            # lighter, redder pad of skin), fewer and fainter over the last joint
            fold = np.cos((sv - Ls[1]) * 2 * np.pi / 0.16) ** 6
            wr = D["wrinkle"] * g(sv - Ls[1], D["wrinkle_w"]) * (0.35 + 0.65 * fold) * dor ** 1.5
            fold2 = np.cos((sv - Ls[2]) * 2 * np.pi / 0.13) ** 6
            wr += 0.55 * D["wrinkle"] * g(sv - Ls[2], D["wrinkle_w"] * 0.7) * (0.35 + 0.65 * fold2) * dor ** 1.5
            shade_[fv] *= (1 - dark - wr)[:, None]
            # redder: the back knuckles, the fingertip (all round its last third), and the
            # skin round the nail
            red = D["red_knuckle"] * dor ** 1.2 * (g(sv - Ls[1], 0.32) + 0.7 * g(sv - Ls[2], 0.25)
                                                    + 0.8 * g(sv, 0.45))
            red += D["red_tip"] * np.clip((sv - Ls[2] - 0.45 * (Ls[3] - Ls[2])) / (0.5 * (Ls[3] - Ls[2])), 0, 1)
            if len(nv):
                dn = np.sqrt(((P[fv][:, None, :] - P[nv][None, ::3, :]) ** 2).sum(-1)).min(1)
                red += D["red_nail"] * g(dn, 0.22) * ~nail_v[fv]
            red = np.clip(red, 0, 0.45)
            shade_[fv, 0] *= 1 + 0.55 * red
            shade_[fv, 1] *= 1 - 0.35 * red
            shade_[fv, 2] *= 1 - 0.3 * red
            # pass 10 (the coordinator: «a paler palm edge»): the palm side lighter and less
            # red (thicker skin, less blood under it); the nail's free edge a thin pale line
            pl = D["pale"] * np.clip((pal - 0.3) / 0.5, 0, 1)
            shade_[fv] *= (1 + pl[:, None] * np.array([0.5, 0.9, 0.9]))
            nm = nail_v[fv]
            if nm.any():
                se = sv[nm].max()
                fe = np.clip(1 - (se - sv) / D["free_edge"], 0, 1) * nm
                shade_[fv] *= 1 + fe[:, None] * np.array([0.20, 0.17, 0.15])
        # the back of the hand raised over the four MCP heads
        hv = np.where(dom == o + HAND)[0]
        back = np.mean(backs, 0)
        back /= np.linalg.norm(back)
        # pass 10 (the coordinator: «the back of the hand is puffy and blocky ... a straight
        # ulnar edge»): the dorsum's dome flattened, and the edge on the little finger's side
        # drawn in toward its knuckle; the knuckle row a lower, narrower relief on the back only
        c0 = P[hv].mean(0)
        axh = geo.nrm(np.mean(mcp_heads, 0) - B[o + HAND][1])
        ul = mcp_heads[3] - mcp_heads[0]
        ul = geo.nrm(ul - back * (ul @ back) - axh * (ul @ axh))
        # (a field over every vertex of this hand, the fingers' and thumb's too, fading out
        # past the knuckles: moved by the bone each vertex follows most, the seams tore)
        av = np.where(np.isin(dom, _hand_bones(s)))[0]
        hp = np.percentile((P[hv] - c0) @ back, D["flat_pct"])
        l0 = np.percentile((P[hv] - c0) @ ul, 70)
        a1 = float(np.mean([(k - B[o + HAND][1]) @ axh for k in mcp_heads]))
        hgt = (P[av] - c0) @ back
        a_ = (P[av] - B[o + HAND][1]) @ axh
        l_ = (P[av] - c0) @ ul
        fade = np.clip(1.0 - (a_ - a1) / 1.0, 0, 1)
        # the thumb keeps its own shape past its first joint
        tb0, tb1 = np.asarray(B[o + 6][1], float), np.asarray(B[o + 7][1], float)
        tl = max(float(np.linalg.norm(tb1 - tb0)), 1e-6)
        tt = (P[av] - tb0) @ ((tb1 - tb0) / tl) / tl
        th_ = np.isin(dom[av], [o + 6, o + 7, o + 8])
        fade = np.where(th_, fade * np.clip(1.5 - tt, 0, 1), fade)
        disp[av] -= np.outer(np.maximum(0.0, hgt - hp) * D["flat"] * fade, back)
        ramp = np.clip((a_ / max(a1, 1e-6) - 0.35) / 0.65, 0, 1) ** 1.5 * fade
        disp[av] -= np.outer(D["ulnar"] * ramp * np.maximum(0.0, l_ - l0), ul)
        # the palm and its ulnar edge paler, as on the fingers
        pl = D["pale"] * np.maximum(np.clip(-hgt / 0.8, 0, 1), 0.7 * np.clip((l_ - l0) / 1.2, 0, 1)) * fade
        shade_[av] *= (1 + pl[:, None] * np.array([0.5, 0.9, 0.9]))
        for k in mcp_heads:
            d = P[hv] - k
            along = d @ back
            lat = np.linalg.norm(d - np.outer(along, back), axis=1)
            bump = D["mcp"][0] * g(lat, D["mcp"][1]) * np.clip(along / 0.3 + 0.5, 0, 1)
            disp[hv] += np.outer(bump, back)
    P = P + disp
    # the wrists: a wrist is wider across than the forearm's round end, with the ulna's
    # head standing on its back at the little finger's side (the coordinator: the wrist
    # met the sleeve abruptly, without its volume)
    for s in (0, 1):
        o = side(s)
        wr = B[o + HAND][1]
        b = B[o + FO2]
        ax = geo.nrm(b[2] - b[1])                          # toward the hand
        kn = [B[o + 6 + f * 3][1] for f in range(5)]
        u = kn[4] - kn[1]
        u = geo.nrm(u - ax * (u @ ax))                     # toward the little finger
        dors = -hr.palm_normal(fig, s)
        dors = geo.nrm(dors - ax * (dors @ ax) - u * (dors @ u))
        sv = np.where(np.isin(dom, [o + FO2, o + HAND]) & ~fig["hand_v"] | (dom == o + HAND))[0]
        sv = sv[np.isin(sv, np.unique(fig["tris"][fig["mat"] == SKIN]))]
        q = P[sv] - wr
        sa = q @ ax
        rel = q - np.outer(sa, ax)
        w = np.exp(-(sa / D["wrist_len"]) ** 2) * (sa < 1.5)
        P[sv] += np.outer((rel @ u) * D["wrist_wide"] * w, u)
        ring = np.abs(sa) < 0.8
        R = float(np.median(np.linalg.norm(rel[ring], axis=1))) if ring.sum() > 5 else 2.5
        bump_at = wr - ax * 0.6 + geo.nrm(u * 0.75 + dors * 0.65) * R
        d2 = np.sum((P[sv] - bump_at) ** 2, axis=1)
        nrm_ = rel / np.maximum(np.linalg.norm(rel, axis=1, keepdims=True), 1e-6)
        P[sv] += nrm_ * (D["ulna"] * np.exp(-d2 / 0.7 ** 2))[:, None]
    # pass 10 (the coordinator: «little lumps along the fingers»): the hands' surface smoothed
    # (Taubin: a smoothing step and an inflating one, so it does not shrink); the creases and
    # the redder skin are vertex colour and stay
    P = _taubin(P, fig["tris"], fig["hand_v"], D["smooth"])
    P = _snap_hanging(P, fig)
    fig["pos"] = P
    fig["shade"] = shade_


def _snap_hanging(P, fig):
    """The midpoints `_subdivide` made on an edge whose other triangle was not split (the
    hand's border with the arm; the fingers' with the palm, split once more) put back on
    their edge's line: moved off it, they open a crack along the border."""
    T = fig["tris"]
    n = np.int64(len(P))
    e = np.sort(np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]), 1).astype(np.int64)
    ek = np.unique(e[:, 0] * n + e[:, 1])
    P = P.copy()
    for ms, pr in fig.get("mids", []):
        ps = np.sort(pr, 1).astype(np.int64)
        h = np.isin(ps[:, 0] * n + ps[:, 1], ek)
        P[ms[h]] = (P[pr[h, 0]] + P[pr[h, 1]]) * 0.5
    return P


def _taubin(P, T, sel, iters, lam=0.5, mu=-0.53):
    """Taubin smoothing of the vertices `sel` whose triangles all lie in `sel` (the rest fixed).
    The mesh's copies of one point (its uv seams run along the hand's sides) move as one, or
    the seams would open; a point near a triangle that is not all in `sel` stays (the split
    edges at the hand's border end in a midpoint its unsplit neighbour does not share)."""
    if iters <= 0:
        return P
    key = np.round(P / 1e-4).astype(np.int64)
    _, wid = np.unique(key, axis=0, return_inverse=True)
    wid = wid.ravel()
    nW = wid.max() + 1
    tin = sel[T].all(1)
    Tw = wid[T]
    E = np.concatenate([Tw[tin][:, [0, 1]], Tw[tin][:, [1, 2]], Tw[tin][:, [2, 0]]])
    E = np.unique(np.concatenate([E, E[:, ::-1]]), axis=0)
    E = E[E[:, 0] != E[:, 1]]
    inner = np.zeros(nW, bool)
    inner[np.unique(Tw[tin])] = True
    edge_t = ~tin & sel[T].any(1)
    inner[np.unique(Tw[edge_t])] = False
    bp = P[np.unique(T[edge_t])]
    cand = np.nonzero(inner)[0]
    Q = np.zeros((nW, 3))
    Q[wid] = P
    if len(bp):
        near = np.zeros(len(cand), bool)
        for c0 in range(0, len(cand), 4000):
            c = cand[c0:c0 + 4000]
            d2 = ((Q[c][:, None, :] - bp[None, ::2, :]) ** 2).sum(-1).min(1)
            near[c0:c0 + 4000] = d2 < 0.25 ** 2
        inner[cand[near]] = False
    deg = np.bincount(E[:, 0], minlength=nW).astype(float)
    m = inner & (deg > 0)
    for _ in range(iters):
        for k in (lam, mu):
            acc = np.zeros_like(Q)
            np.add.at(acc, E[:, 0], Q[E[:, 1]])
            avg = acc / np.maximum(deg, 1)[:, None]
            Q[m] += k * (avg[m] - Q[m])
    return Q[wid]


def tex(who, name, mode="RGB"):
    im = Image.open(os.path.join(FIGS, f"{who}_{name}.png")).convert(mode)
    return np.asarray(im, float) / 255.0


# The figures' look, calibrated against the app's Arcus picture (`calib.py`): the skin's
# albedo (sRGB), the hair's colour (sRGB) and its strands' contrast, the skin's sheen.
LOOK = {
    # measured against the app's picture (calib.py, 2026-12-19, CIEDE2000): face 1.33, hair 1.21
    # hand_tint: the hands' albedo against the face's (handlook.py, the medium shot: the hands
    # on the keys (pass 6) turn their backs away from the key light, so hers is lighter than
    # her face's albedo to read the same, within dE00 3 of the face)
    "woman": dict(skin=(180, 112, 94), hand_tint=(1.32, 1.24, 1.24), nail_tint=(0.93, 0.80, 0.84), hair=(150, 116, 90), hair_mode="cards", strand=3.0, card_contrast=4.5, card_blur=2.0, card_off_max=1.6,
                  scalp=0.9, skin_spec=0.4, skin_wrap=0.9, sss=(0.55, 0.16, 0.07), hair_sheen=0.8,
                  hair_spec=0.45, hair_rough=0.42, detail=0.35, detail_red=0.5),
    # face 1.20, hair 1.87
    "man": dict(skin=(188, 116, 98), hand_tint=(0.98, 0.93, 0.93), nail_tint=(0.86, 0.72, 0.76), hair=(57, 44, 39), hair_mode="cards", strand=2.0, card_contrast=2.0, card_blur=2.0,
                scalp=0.9, skin_spec=0.4, skin_wrap=0.9, sss=(0.55, 0.16, 0.07), hair_sheen=0.8,
                hair_spec=0.45, hair_rough=0.42, detail=0.35, detail_red=0.5),
}


def materials(scene, who, prefix="fig_"):
    """The figure's materials into the scene (names prefixed by the figure)."""
    p = prefix
    lk = LOOK[who]
    skin_d = tex(who, "skin", "L")
    base = np.array(lin(lk["skin"]))
    skin = base[None, None, :] * (0.62 + 0.75 * skin_d[..., None])
    # The skin as the Arcus scene draws it (ADR 0159, `bowed_draw_tris::skin_tone`): matte,
    # its detail from the albedo, a warm light in its shade; it does not mirror the stage's
    # strip lights (that read as plastic, the owner's review of 2026-12-19).
    scene.mat(p + "skin", Mat("diel", tex=skin, rough=0.58, f0=0.028, spec=lk["skin_spec"], wrap=lk["skin_wrap"],
                              sss=lk["sss"], strips=False))
    scene.mat(p + "lips", Mat("diel", albedo=lin((176, 104, 98)), rough=0.45, f0=0.03, spec=0.5,
                              wrap=0.5, sss=(0.4, 0.08, 0.04), strips=False))
    # The hair cards: the texture's red is the strands' grey over 128, its alpha the
    # coverage (green and blue are the strands' way, `cards.rs`), as the app reads it
    hair = tex(who, "hair", "RGBA")
    hair_col = np.array(lin(lk["hair"]))
    grey = hair[..., :1]
    gk = lk.get("card_contrast", 1.6)
    htex = hair_col[None, None, :] * np.clip(1.0 + gk * (grey - 0.47), 0.15, 1.8)
    # the coverage taken over a few texels, as the app's card levels take it (`cards.rs`: a
    # strand pattern finer than a sample is its coverage and mean): stray wisps fall under
    # the test and leave the head of hair whole, not tufts standing off it
    cover = hair[..., 3]
    if lk.get("card_blur", 0) > 0:
        from shade import blur as _blur
        cover = _blur(cover, lk["card_blur"]) * lk.get("card_gain", 1.15)
    scene.mat(p + "hair", Mat("diel", tex=htex, alpha_tex=cover, rough=0.5, f0=0.035,
                              spec=0.35, wrap=0.3, sheen=0.35, sheen_col=hair_col * 1.4,
                              strips=False))
    # the scalp under the hair's edge: the hair's roots with some of the skin (`hair_at`)
    root = hair_col * lk.get("scalp", 0.45) + base * (0.5 if who == "woman" else 0.3)
    if lk.get("hair_mode", "shell") == "shell":
        scene.mat(p + "scalp", Mat("diel", albedo=root, rough=0.7, f0=0.03, spec=0.3,
                                   strips=False))
    else:
        # the app's scalp (`Tex::Scalp`, `scalp_strands`): the hair's strands across, the
        # skin showing through at the hairline (its second uv: degrees in from it)
        st = strand_tex(hair_col, contrast=lk["strand"])[0]            # (w, 3)
        v = np.linspace(0, SCALP_DEG, 64)[:, None, None]
        e = np.clip(v / lk.get("hairline_deg", 6.0), 0, 1)
        skin_c = base * (0.62 + 0.75 * float(np.median(skin_d)))
        # the roots: the skin a little through the hair near its line
        stex = (st[None, :, :] * lk.get("scalp", 0.9) * (0.75 + 0.25 * e) + skin_c[None, None, :] * 0.25 * (1 - e))[::-1]
        # the hairline cut out (alpha), broken up along it as hair's own tips are: a skin-
        # coloured strip of the scalp read as a band over the forehead
        rng = np.random.default_rng(11)
        jag = np.convolve(rng.normal(size=st.shape[0]), np.ones(9) / 9, mode="same") * 2.2
        cut = lk.get("hairline_cut", 2.0)
        alpha = (np.linspace(0, SCALP_DEG, 64)[:, None] - cut + jag[None, :] > 0).astype(float)[::-1]
        scene.mat(p + "scalp", Mat("diel", tex=stex, alpha_tex=alpha, rough=lk["hair_rough"], f0=0.035,
                                   spec=lk["hair_spec"], wrap=0.35, sheen=lk["hair_sheen"] * 0.6,
                                   sheen_col=hair_col * 1.5, strips=False))
    brow = tex(who, "brow", "LA")
    scene.mat(p + "brow", Mat("diel", albedo=hair_col * 0.7, alpha_tex=brow[..., 1], rough=0.6))
    lash = tex(who, "lash", "LA")
    scene.mat(p + "lash", Mat("diel", albedo=(0.01, 0.01, 0.01), alpha_tex=lash[..., 1], rough=0.6))
    scene.mat(p + "velvet", Mat("cloth", albedo=lin((20, 15, 24)), rough=0.9, f0=0.02, spec=0.08,
                                sheen=0.9, sheen_col=lin((120, 96, 140))))
    scene.mat(p + "wool", Mat("cloth", albedo=lin((30, 31, 37)), rough=0.85, f0=0.03, spec=0.12,
                              sheen=0.35, sheen_col=lin((110, 114, 130))))
    scene.mat(p + "shirt", Mat("diel", albedo=lin((214, 214, 210)), rough=0.8, f0=0.03, spec=0.4,
                               wrap=0.3, strips=False))
    scene.mat(p + "tie", Mat("diel", albedo=lin((30, 36, 70)), rough=0.4, f0=0.04, sheen=0.4))
    scene.mat(p + "shoes", Mat("diel", albedo=lin((10, 10, 10)), rough=0.2, f0=0.05))
    scene.mat(p + "eye", Mat("diel", albedo=lin((226, 220, 214)), rough=0.08, f0=0.05))
    scene.mat(p + "iris", Mat("diel", albedo=lin((70, 80, 70)), rough=0.08, f0=0.05))
    # The hands' skin: the face's, a little less light wrapped round and through it (a
    # finger is thin: the face's wrap and scatter lit it through, a glow at medium shot)
    hand = base[None, None, :] * lk.get("hand_tint", (1.0, 1.0, 1.0)) * (0.62 + 0.75 * skin_d[..., None])
    # pass 10: a softer sheen than the face's (the coordinator: «a softer specular»)
    scene.mat(p + "skin_hand", Mat("diel", tex=hand, rough=0.7, f0=0.028, spec=lk.get("hand_spec", 0.28),
                                   wrap=lk.get("hand_wrap", 0.45), sss=lk.get("hand_sss", (0.3, 0.08, 0.035)),
                                   strips=False))
    # The nails: nearly the skin's colour (the bed's pink under a clear plate), a soft
    # sheen; white tips read as a French manicure (the owner, 2026-12-19). Pass 10: pinker (the
    # bed's blood), only a little glossier than the skin; a thin pale free edge (vertex colour)
    nail = np.clip(base * np.array(lk.get("hand_tint", (1.0, 1.0, 1.0)))
                   * np.array(lk.get("nail_tint", (1.0, 0.95, 0.96))), 0, 1)
    scene.mat(p + "nail", Mat("diel", albedo=nail, rough=0.52, f0=0.03, spec=0.34,
                              wrap=lk.get("hand_wrap", 0.45), sss=lk.get("hand_sss", (0.3, 0.08, 0.035)),
                              strips=False))
    scene.mat(p + "jewel", Mat("metal", f0=lin((236, 200, 130)), rough=0.15))
    # The combed hair as the Arcus scene draws it (`bowed_draw_tris::hair_at` and
    # `strand_lines`): the hair's shell, its value in soft bands across the strands and a
    # fine line every half unit of the across coordinate (the shell's first uv), deeper or
    # lighter by a hash of its number, so the strands run as the hair is combed and wind
    # round her bun. Her cards are left out, as the app's drawn picture leaves them.
    scene.mat(p + "hair_shell", Mat("diel", tex=strand_tex(hair_col, contrast=lk["strand"]), rough=lk["hair_rough"],
                                    f0=0.035, spec=lk["hair_spec"], wrap=0.35, sheen=lk["hair_sheen"],
                                    sheen_col=hair_col * 1.5, strips=False))
    if lk.get("hair_mode", "shell") == "cards":
        # as the app's Photographic picture: the hair mesh in strands, the cards over it lit
        # as one head of hair, the scalp under them; the Drawn picture's thick shell left out
        return {SKIN: p + "skin", "hand": p + "skin_hand", LIPS: p + "lips", HAIR: p + "hair_shell", VELVET: p + "velvet",
                WOOL: p + "wool", SHIRT: p + "shirt", TIE: p + "tie", SHOES: p + "shoes",
                EYE: p + "eye", IRIS: p + "iris", LASH: p + "lash", NAIL: p + "nail",
                JEWEL: p + "jewel", CARD_HAIR: p + "hair", CARD_BROW: p + "brow",
                CARD_LASH: p + "lash", SHELL: None, SCALP: p + "scalp"}
    shell = (HAIR, SHELL) if who == "woman" else (SHELL,)
    return {SKIN: p + "skin", "hand": p + "skin_hand", LIPS: p + "lips", HAIR: p + "scalp", VELVET: p + "velvet",
            WOOL: p + "wool", SHIRT: p + "shirt", TIE: p + "tie", SHOES: p + "shoes",
            EYE: p + "eye", IRIS: p + "iris", LASH: p + "lash", NAIL: p + "nail",
            JEWEL: p + "jewel", CARD_HAIR: p + "hair", CARD_BROW: p + "brow",
            CARD_LASH: p + "lash", SHELL: None, SCALP: p + "scalp",
            **{k: p + "hair_shell" for k in shell},
            **({CARD_HAIR: None} if who == "woman" else {})}


ACROSS = (-14.0, 72.0)     # the shells' across coordinate's span, mapped onto the texture
SCALP_DEG = 30.0           # the scalp texture's rows: degrees in from the hairline


def strand_tex(hair_col, w=8192, contrast=1.0):
    """A strip texture along the across coordinate: `hair_at`'s bands and `strand_lines`'
    lines (every 0.5, 1.22 or 0.66 of the hair, 0.4 … 0.7 seen)."""
    a = np.linspace(ACROSS[0], ACROSS[1], w)
    k = 0.9 + 0.07 * np.sin(a * 2.1) + 0.05 * np.sin(a * 5.3 + 1.7) + 0.04 * np.sin(a * 13.0 + 0.4)
    step = 0.5
    s = np.round(a / step)
    h = ((s.astype(np.int64) * 1103515245 + 12345) >> 8) & 255
    light = (h % 3) == 0
    kk = np.where(light, 1.22, 0.66)
    op = 0.4 + 0.3 * ((h >> 2) % 4) / 3.0
    wid = np.where(light, 0.045, 0.06)
    on = np.clip(1 - np.abs(a - s * step) / wid, 0, 1) * op
    v = k * (1 - on + on * kk)
    rng = np.random.default_rng(7)
    v = v * (1 + 0.05 * np.convolve(rng.normal(size=w), np.ones(5) / 5, mode="same"))
    # more contrast: the strands' value spread round its mean (1 as drawn)
    v = np.clip(1.0 + (v - v.mean()) * contrast, 0.05, 3.0) * v.mean()
    col = np.clip(v[:, None] * np.asarray(hair_col)[None, :], 0, 1)
    return np.repeat(col[None, :, :], 4, axis=0)


# ----------------------------------------------------------------------------------------
# Posing


class Pose:
    def __init__(self, fig):
        self.fig = fig
        self.B = fig["bones"]
        self.n = len(self.B)
        self.L = [np.eye(3) for _ in range(self.n)]
        self.root = np.zeros(3)
        self.abs = {}      # bone -> (G, at) fixed absolutely (arms, hands, fingers)

    def fk(self):
        B = self.B
        G = [None] * self.n
        H = [None] * self.n
        for i, (par, head, tail, x) in enumerate(B):
            if i in self.abs:
                G[i], H[i] = self.abs[i]
                continue
            if par < 0:
                G[i] = self.L[i]
                H[i] = head + self.root
            else:
                G[i] = G[par] @ self.L[i]
                H[i] = H[par] + G[par] @ (head - B[par][1])
        return G, H

    def point(self, bone, rest_pt):
        G, H = self.fk()
        return H[bone] + G[bone] @ (np.asarray(rest_pt) - self.B[bone][1])


def skin(fig, G, H):
    pos, ids, ws = fig["pos"], fig["ids"], fig["ws"]
    B = fig["bones"]
    out = np.zeros_like(pos)
    tot = np.zeros(len(pos))
    for j in range(4):
        b = ids[:, j]
        w = ws[:, j]
        Gs = np.stack(G)[b]
        Hs = np.stack(H)[b]
        heads = np.stack([bb[1] for bb in B])[b]
        out += (Hs + np.einsum("nij,nj->ni", Gs, pos - heads)) * w[:, None]
        tot += w
    return out / np.maximum(tot, 1e-6)[:, None]


def frame_cols(a, b):
    """An orthonormal frame (columns) from a main axis a and a second b."""
    a = geo.nrm(a)
    b = b - a * (b @ a)
    b = geo.nrm(b)
    return np.stack([a, b, np.cross(a, b)], 1)


def pose_arm(pose, s, wrist, pole, hand_xf):
    """The arm from the shoulder to `wrist` (posed hand head), the elbow toward `pole`; the
    hand and fingers from `hand_xf` (hand_rig.pose_joints' output)."""
    B = pose.B
    o = side(s)
    G, H = pose.fk()
    S = H[o + UP1]
    rest_S, rest_E, rest_W = B[o + UP1][1], B[o + FO1][1], B[o + HAND][1]
    a = np.linalg.norm(rest_E - rest_S)
    b = np.linalg.norm(rest_W - rest_E)
    E = hr.knee(S, wrist, a, b, pole - (S + wrist) / 2)
    # the bend's plane kept from rest
    u0, f0 = rest_E - rest_S, rest_W - rest_E
    n0 = np.cross(u0, f0)
    u1, f1 = E - S, wrist - E
    n1 = np.cross(u1, f1)
    if np.linalg.norm(n1) < 1e-6:
        n1 = n0
    Gu = frame_cols(u1, n1) @ frame_cols(u0, n0).T
    Gf = frame_cols(f1, n1) @ frame_cols(f0, n0).T
    # the forearm takes a share of the hand's roll about its own axis
    Rh = hand_xf[o + HAND][0]
    rel = Rh @ Gf.T
    ax = geo.nrm(f1)
    # twist of rel about ax (swing-twist)
    q_axis_ref = np.cross(ax, [0.3, 0.9, 0.1])
    q_axis_ref = geo.nrm(q_axis_ref - ax * (q_axis_ref @ ax))
    v = rel @ q_axis_ref
    v = geo.nrm(v - ax * (v @ ax))
    tw = np.arctan2(np.cross(q_axis_ref, v) @ ax, q_axis_ref @ v)
    G1 = hr.about(ax, tw * 0.35) @ Gf
    G2 = hr.about(ax, tw * 0.8) @ Gf
    pose.abs[o + UP1] = (Gu, S)
    mid = S + Gu @ (B[o + UP2][1] - rest_S)
    pose.abs[o + UP2] = (Gu, mid)
    pose.abs[o + FO1] = (G1, E)
    pose.abs[o + FO2] = (G2, E + G1 @ (B[o + FO2][1] - rest_E))
    for k, (Rk, at, head) in hand_xf.items():
        pose.abs[k] = (Rk, at)
    return E


def rest_hand_lengths(fig, s):
    o = side(s)
    B = fig["bones"]
    wr = B[o + HAND][1]
    kn = [B[o + 6 + f * 3][1] for f in range(5)]
    return wr, kn


# Per finger (index, middle, ring, little): how much the last joint bends for the middle
# joint's bend. Measured on the reference photos by `hands.py` (2026-12-19): the index,
# middle and ring bend their last joint about 0.6 of the middle one; the little finger more
# than its middle joint (it curls in at its tip).
COUPLE = (0.6, 0.6, 0.65, 1.3)
# The thumb's metacarpal opens this far from the index's (degrees), turned out of the palm's
# plane up to 130° (opposed, round the tube: the right thumb under its hook), and its two
# joints bend within these. Pass 6 (contact first): wide enough that each thumb reaches its
# rest or hook from where the fingers put the hand; the photos' thumbs (`hands.py`) bend
# 13-54° and 5-35°.
THUMB_OPEN = (25.0, 95.0)
THUMB_MISS = {}
CHAIN_OVER = {}     # hand -> finger -> its joints from the knuckle (`grip.lay`, player.py)
THUMB_RANGE = ((10.0, 55.0), (5.0, 40.0))


def _clamp_bend(a, b, lo, hi, side):
    """`b` re-aimed so its angle from `a` lies in [lo, hi] degrees, in the plane of a and
    b (or of a and `side` when they are parallel)."""
    a = geo.nrm(a)
    b = geo.nrm(b)
    ang = np.degrees(np.arccos(np.clip(a @ b, -1, 1)))
    w = b - a * (a @ b)
    if np.linalg.norm(w) < 1e-6:
        w = side - a * (a @ side)
    w = geo.nrm(w)
    t = np.radians(np.clip(ang, lo, hi))
    return a * np.cos(t) + w * np.sin(t)


def _rot_toward(a, b, ang):
    """`a` turned toward `b` by at most `ang` radians."""
    a, b = geo.nrm(a), geo.nrm(b)
    full = np.arccos(np.clip(a @ b, -1, 1))
    if full < 1e-6:
        return a
    ax = np.cross(a, b)
    if np.linalg.norm(ax) < 1e-9:
        return a
    return hr.about(ax, min(ang, full)) @ a


def finger_chain(fig, s, wrist, fingers, thumb, couple=COUPLE):
    """Each finger's joints [knuckle, middle, last, tip] (the hand turned as
    `hand_rig.hand_turn`); the fingers curl as `hand_rig.curl` with their own coupling,
    the thumb's metacarpal kept in its cone and its joints in their range."""
    o = side(s)
    B = fig["bones"]
    R = hr.hand_turn(fig, s, fingers, wrist)
    wr = B[o + HAND][1]
    chains = []
    for f in range(5):
        j = thumb if f == 0 else fingers[f - 1]
        bs = [B[o + 6 + f * 3 + k] for k in range(3)]
        ls = [float(np.linalg.norm(b[2] - b[1])) for b in bs]
        k0 = wrist + R @ (bs[0][1] - wr)
        tip = np.asarray(j[3], float)
        if f in CHAIN_OVER.get(s, {}):
            chains.append([k0 + d for d in CHAIN_OVER[s][f]])
            if f == 0:               # an authored thumb (player.py, pass 8): no search
                THUMB_MISS[s] = 0.0
            continue
        if f > 0:
            keep = hr.COUPLE
            hr.COUPLE = couple[f - 1]
            try:
                chains.append(hr.curl(k0, tip, j[1], ls))
            finally:
                hr.COUPLE = keep
            continue
        rest_m = R @ geo.nrm(bs[0][2] - bs[0][1])
        index_m = R @ geo.nrm(B[o + 6 + 3][1] - wr)
        palm_n = geo.nrm(R @ hr.palm_normal(fig, s))       # out of the palm
        rad = rest_m - index_m * (rest_m @ index_m) - palm_n * (rest_m @ palm_n)
        rad = geo.nrm(rad)                                  # the thumb's side, in the palm
        best = None
        # the metacarpal opened from the index's by `th`, turned out of the palm's plane
        # toward its front by `ps` (a thumb round a tube); its joints solved to the target
        # with their bends in range, the knuckle standing away from the palm
        for th in np.radians(np.arange(THUMB_OPEN[0], THUMB_OPEN[1] + 0.1, 5.0)):
            for ps in np.radians(np.arange(-30.0, 131.0, 10.0)):
                m = index_m * np.cos(th) + (rad * np.cos(ps) + palm_n * np.sin(ps)) * np.sin(th)
                pip = k0 + m * ls[0]
                d = tip - pip
                if np.linalg.norm(d) < ls[1] + ls[2] - 0.05:
                    dip = hr.knee(pip, tip, ls[1], ls[2], pip - palm_n * 3.0)
                    u1 = geo.nrm(dip - pip)
                else:
                    u1 = geo.nrm(d)
                u1 = _clamp_bend(m, u1, *THUMB_RANGE[0], palm_n)
                dip = pip + u1 * ls[1]
                u2 = _clamp_bend(u1, tip - dip, *THUMB_RANGE[1], palm_n)
                end = dip + u2 * ls[2]
                miss = np.linalg.norm(end - tip)
                if best is None or miss < best[0] - 1e-6:
                    best = (miss, [k0, pip, dip, end])
        THUMB_MISS[s] = best[0]
        chains.append(best[1])
    return R, chains


def pose_fingers(fig, s, wrist, fingers, thumb, couple=COUPLE):
    """As `hand_rig.pose_joints`, with `finger_chain`'s joints: per bone (rot, at, head)."""
    o = side(s)
    B = fig["bones"]
    R, chains = finger_chain(fig, s, wrist, fingers, thumb, couple)
    wr = B[o + HAND][1]
    xf = {o + HAND: (R, wrist, wr)}
    for f, ch in enumerate(chains):
        for k in range(3):
            b = B[o + 6 + f * 3 + k]
            rest_y = R @ geo.nrm(b[2] - b[1])
            xf[o + 6 + f * 3 + k] = (hr.between(rest_y, ch[k + 1] - ch[k]) @ R, ch[k], b[1])
    return xf


def chain_landmarks(wrist, chains):
    """`finger_chain`'s joints as the detector's 21 landmarks."""
    return np.array([wrist] + [p for ch in chains for p in ch])


def landmarks(fig, G, H, s):
    """The posed hand as MediaPipe's 21 landmarks (0 the wrist; 1-4 the thumb's base, MCP,
    IP and tip; then the index, middle, ring and little: MCP, PIP, DIP, tip), so
    `hands.py` measures the rig's own angles beside what the detector reads off a render."""
    o = side(s)
    B = fig["bones"]
    out = [H[o + HAND]]
    for f in range(5):
        for k in range(3):
            out.append(H[o + 6 + f * 3 + k])
        b = o + 6 + f * 3 + 2
        out.append(H[b] + G[b] @ (B[b][2] - B[b][1]))
    return np.array(out)


def hand_on(fig, s, wrist, up, palm, tips, poles, thumb_tip, thumb_pole):
    """Targets for hand_rig.pose_joints: the hand's frame from a wrist point, the way along
    the knuckles (index to little, `up`) and the palm's facing; tips and poles per finger."""
    wr, kn = rest_hand_lengths(fig, s)
    # the rest hand: wrist -> middle knuckles, index -> little
    rest_mid = (kn[2] + kn[3]) / 2
    L = np.linalg.norm(rest_mid - wr)
    spread = np.linalg.norm(kn[1] - kn[4])
    # the way from the wrist to the knuckles that turns the rest palm onto `palm`
    rx, ry = kn[1] - kn[4], rest_mid - wr
    Fr = hr.frame(rx, ry)
    c = Fr.T @ hr.palm_normal(fig, s)
    up = geo.nrm(up)
    e1 = geo.nrm(np.cross(up, [0.0, 0.0, 1.0]) if abs(up[2]) < 0.9 else np.cross(up, [1.0, 0, 0]))
    e2 = np.cross(up, e1)
    best, fwd = -9, None
    for th in np.linspace(0, 2 * np.pi, 144, endpoint=False):
        y = np.cos(th) * e1 + np.sin(th) * e2
        pn = c[0] * up + c[1] * y + c[2] * np.cross(up, y)
        sc = pn @ geo.nrm(palm)
        if sc > best:
            best, fwd = sc, y
    mid = wrist + fwd * L
    ki = mid + up * spread * 0.5
    kl = mid - up * spread * 0.5
    fingers = []
    for f in range(4):
        k = ki + (kl - ki) * (f / 3.0)
        fingers.append([k, poles[f], None, tips[f]])
    thumb = [wrist, thumb_pole, None, thumb_tip]
    return fingers, thumb


def mesh_parts(fig, posed, matmap):
    """(pos, tris, mat name, uv, col, normals or None) per material of the posed figure. The
    hair cards take their normals the way out from the hair's middle (one smooth light over
    every card, as the app lights them)."""
    out = []
    lum = fig["lum"]
    red = fig["red"]
    # the corners' detail as `skin_at` takes it (lum at most 1.1), its range eased: full,
    # it blotches a face seen close in this renderer's light
    lk = LOOK[fig["who"]]
    lum = np.minimum(lum, 1.1) ** lk.get("detail", 0.7)
    rk = lk.get("detail_red", 1.0)
    col = np.stack([lum * (1 + 0.22 * rk * red), lum * (1 - 0.12 * rk * red), lum * (1 - 0.18 * rk * red)], 1)
    col = col * fig["shade"]
    if "ao" in fig:
        # the hands' crevice occlusion (`cavity.py`): deep between the fingers and where they
        # meet the palm or the horn; the open skin untouched
        a = np.clip((fig["ao"] - 0.3) / 0.62, 0.0, 1.0)
        col = col * (0.25 + 0.75 * a ** 1.4)[:, None]
    for m in np.unique(fig["mat"]):
        name = matmap.get(int(m))
        if name is None:
            continue
        t = fig["tris"][fig["mat"] == m]
        if int(m) == CARD_HAIR and lk.get("card_off_max"):
            # the cards standing off the head (her ponytail's ends over the bun): seen by
            # this renderer's alpha test they read as a tuft, the curtain through them
            P0 = fig["pos"]
            cv = np.unique(t)
            sv = np.unique(fig["tris"][np.isin(fig["mat"], (HAIR, SHELL, SCALP))])
            d = np.sqrt(((P0[cv][:, None, :] - P0[sv][None, :, :]) ** 2).sum(-1)).min(1)
            dv = np.zeros(len(P0))
            dv[cv] = d
            t = t[dv[t].max(1) <= lk["card_off_max"]]
        c = col if int(m) in (SKIN, LIPS, NAIL) else None
        uv = fig["uv"]
        if name.endswith("hair_shell"):
            uv = np.stack([(uv[:, 0] - ACROSS[0]) / (ACROSS[1] - ACROSS[0]), np.full(len(uv), 0.5)], 1)
            uv[:, 0] = np.clip(uv[:, 0], 0.0005, 0.9995)
        if int(m) == SCALP and matmap.get(CARD_HAIR):
            uv = np.stack([(uv[:, 0] - ACROSS[0]) / (ACROSS[1] - ACROSS[0]),
                           np.clip(uv[:, 1] / SCALP_DEG, 0.002, 0.998)], 1)
            uv[:, 0] = np.clip(uv[:, 0], 0.0005, 0.9995)
        nor = None
        if int(m) == CARD_HAIR:
            hv = np.unique(fig["tris"][np.isin(fig["mat"], (HAIR, SHELL, SCALP, CARD_HAIR))])
            mid = posed[hv].mean(0)
            nor = posed - mid
            nor = nor / np.maximum(np.linalg.norm(nor, axis=1, keepdims=True), 1e-9)
        if int(m) == SKIN and matmap.get("hand") and "hand_v" in fig:
            # the hands' skin as its own material (`skin_hand`)
            hv = fig["hand_v"][t].all(1)
            out.append((posed, t[hv], matmap["hand"], uv, c, nor))
            t = t[~hv]
        out.append((posed, t, name, uv, c, nor))
    return out


def cuffs(fig, P, G, H, hem=0.45, back=1.4, n=28):
    """Her sleeves' hems (the owner, 2026-12-19: the wrist met the sleeve abruptly, a line
    painted across it): where the velvet meets the skin at each wrist, a rolled edge with
    its thickness, so the sleeve ends as cloth does, over the wrist. (pos, tris) per side."""
    T, M = fig["tris"], fig["mat"]
    dom = fig["ids"][np.arange(len(fig["pos"])), fig["ws"].argmax(1)]
    cl = np.zeros(len(P), bool)
    cl[np.unique(T[M == VELVET])] = True
    sk = np.zeros(len(P), bool)
    sk[np.unique(T[M == SKIN])] = True
    out = []
    for s in (0, 1):
        o = side(s)
        m = cl & sk & np.isin(dom, [o + FO1, o + FO2, o + HAND])
        if m.sum() < 8:
            continue
        b = fig["bones"][o + FO2]
        ax = geo.nrm(G[o + FO2] @ (b[2] - b[1]))           # toward the hand
        q = P[m]
        c = q.mean(0)
        e1 = geo.nrm(np.cross(ax, [0.0, 1.0, 0.0]) if abs(ax[1]) < 0.9 else np.cross(ax, [1.0, 0, 0]))
        e2 = np.cross(ax, e1)
        d = q - c
        ang = np.arctan2(d @ e2, d @ e1)
        rad = np.hypot(d @ e1, d @ e2)
        al = d @ ax
        rings = []
        for i in range(n):
            a0 = -np.pi + 2 * np.pi * i / n
            w = np.exp(-((np.angle(np.exp(1j * (ang - a0)))) / (2 * np.pi / n)) ** 2)
            r = (rad * w).sum() / w.sum()
            z = (al * w).sum() / w.sum()
            rings.append((a0, r, z))
        pts = []
        for a0, r, z in rings:
            u = e1 * np.cos(a0) + e2 * np.sin(a0)
            # the lip at the edge, its outer face, the hem's back running under the sleeve
            pts += [c + ax * (z + 0.12) + u * (r - 0.08), c + ax * (z + 0.15) + u * (r + hem * 0.8),
                    c + ax * (z - 0.25) + u * (r + hem), c + ax * (z - back) + u * (r + hem * 0.35)]
        pts = np.array(pts)
        tri = []
        for i in range(n):
            j = (i + 1) % n
            for k in range(3):
                a, b2, c2, d2 = i * 4 + k, j * 4 + k, j * 4 + k + 1, i * 4 + k + 1
                tri += [(a, b2, c2), (a, c2, d2)]
        out.append((pts, np.array(tri)))
    return out


def gown(fig, P, sole_y=0.0, flare=1.0):
    """A standing concert gown in velvet: rings from the waist to the floor, each wide enough
    to hold the posed body at its height, flaring into soft folds at the hem."""
    B = fig["bones"]
    tri_v = np.unique(fig["tris"][np.isin(fig["mat"], [VELVET])].ravel())
    # only the trunk and the legs (the sleeves are velvet too)
    legs = [HIPS, SPINE] + [side(s) + k for s in (0, 1) for k in (THIGH, SHIN, FOOT)]
    share = np.zeros(len(P))
    for j in range(4):
        share += np.where(np.isin(fig["ids"][:, j], legs), fig["ws"][:, j], 0)
    tri_v = tri_v[share[tri_v] > 0.6]
    pts = P[tri_v]
    y_waist = np.percentile(pts[:, 1], 88)
    ys = np.linspace(y_waist, sole_y + 0.3, 46)
    n = 72
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    rings = []
    prev = None
    for k, y in enumerate(ys):
        u = k / (len(ys) - 1)
        near = pts[np.abs(pts[:, 1] - y) < 3.0]
        if len(near) > 20 and u < 0.55:
            cx, cz = near[:, 0].mean(), near[:, 2].mean()
            rx = (near[:, 0].max() - near[:, 0].min()) / 2 + 1.4
            rz = (near[:, 2].max() - near[:, 2].min()) / 2 + 1.4
        else:
            cx, cz, rx, rz = prev
        if prev is not None:
            # never narrower below than above (a gown falls, it does not cling)
            rx, rz = max(rx, prev[2]), max(rz, prev[3])
        g = max(0.0, (u - 0.35) / 0.65)
        rxx = rx + flare * 9.0 * g ** 1.6
        rzz = rz + flare * 8.0 * g ** 1.6
        fold = 1 + (0.012 + 0.05 * g ** 1.5) * np.sin(a * 11 + 0.7 * np.sin(a * 3)) * flare
        ring = np.stack([cx + rxx * np.sin(a) * fold, np.full(n, y), cz + rzz * np.cos(a) * fold], 1)
        rings.append(ring)
        prev = (cx, cz, rx, rz)
    pos = np.concatenate(rings)
    tris = geo.grid_tris(len(rings), n)
    return pos, tris
