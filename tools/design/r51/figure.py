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
    return fig


def tex(who, name, mode="RGB"):
    im = Image.open(os.path.join(FIGS, f"{who}_{name}.png")).convert(mode)
    return np.asarray(im, float) / 255.0


def materials(scene, who, prefix="fig_"):
    """The figure's materials into the scene (names prefixed by the figure)."""
    p = prefix
    skin_d = tex(who, "skin", "L")
    base = np.array(lin((208, 154, 126)) if who == "woman" else lin((190, 136, 106)))
    skin = base[None, None, :] * (0.62 + 0.75 * skin_d[..., None])
    scene.mat(p + "skin", Mat("diel", tex=skin, rough=0.42, f0=0.028, wrap=0.45,
                              sss=(0.42, 0.10, 0.04)))
    scene.mat(p + "lips", Mat("diel", albedo=lin((170, 92, 88)), rough=0.3, f0=0.03, wrap=0.4,
                              sss=(0.3, 0.05, 0.03)))
    hair = tex(who, "hair", "RGBA")
    hair_col = np.array(lin((226, 196, 140)) if who == "woman" else lin((60, 40, 28)))
    htex = hair_col[None, None, :] * (0.45 + 0.8 * hair[..., :3].mean(-1, keepdims=True))
    scene.mat(p + "hair", Mat("diel", tex=htex, alpha_tex=hair[..., 3], rough=0.45, f0=0.035,
                              spec=0.5, sheen=0.25, sheen_col=lin((200, 160, 110))))
    scene.mat(p + "scalp", Mat("diel", albedo=hair_col * 0.7, rough=0.6, f0=0.03))
    brow = tex(who, "brow", "LA")
    scene.mat(p + "brow", Mat("diel", albedo=hair_col * 0.7, alpha_tex=brow[..., 1], rough=0.6))
    lash = tex(who, "lash", "LA")
    scene.mat(p + "lash", Mat("diel", albedo=(0.01, 0.01, 0.01), alpha_tex=lash[..., 1], rough=0.6))
    scene.mat(p + "velvet", Mat("cloth", albedo=lin((20, 15, 24)), rough=0.9, f0=0.02, spec=0.08,
                                sheen=0.9, sheen_col=lin((120, 96, 140))))
    scene.mat(p + "wool", Mat("cloth", albedo=lin((30, 31, 37)), rough=0.85, f0=0.03, spec=0.12,
                              sheen=0.35, sheen_col=lin((110, 114, 130))))
    scene.mat(p + "shirt", Mat("diel", albedo=lin((232, 232, 228)), rough=0.7, f0=0.03, wrap=0.2))
    scene.mat(p + "tie", Mat("diel", albedo=lin((30, 36, 70)), rough=0.4, f0=0.04, sheen=0.4))
    scene.mat(p + "shoes", Mat("diel", albedo=lin((10, 10, 10)), rough=0.2, f0=0.05))
    scene.mat(p + "eye", Mat("diel", albedo=lin((226, 220, 214)), rough=0.08, f0=0.05))
    scene.mat(p + "iris", Mat("diel", albedo=lin((70, 80, 70)), rough=0.08, f0=0.05))
    scene.mat(p + "nail", Mat("diel", albedo=lin((232, 186, 176)), rough=0.2, f0=0.05, wrap=0.3,
                              sss=(0.2, 0.05, 0.03)))
    scene.mat(p + "jewel", Mat("metal", f0=lin((236, 200, 130)), rough=0.15))
    return {SKIN: p + "skin", LIPS: p + "lips", HAIR: p + "scalp", VELVET: p + "velvet",
            WOOL: p + "wool", SHIRT: p + "shirt", TIE: p + "tie", SHOES: p + "shoes",
            EYE: p + "eye", IRIS: p + "iris", LASH: p + "lash", NAIL: p + "nail",
            JEWEL: p + "jewel", CARD_HAIR: p + "hair", CARD_BROW: p + "brow",
            CARD_LASH: p + "lash", SHELL: None, SCALP: p + "scalp"}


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
    """(pos, tris, mat name, uv, col) per material of the posed figure."""
    out = []
    lum = fig["lum"]
    red = fig["red"]
    col = np.stack([lum * (1 + 0.25 * red), lum * (1 - 0.05 * red), lum * (1 - 0.08 * red)], 1)
    for m in np.unique(fig["mat"]):
        name = matmap.get(int(m))
        if name is None:
            continue
        t = fig["tris"][fig["mat"] == m]
        c = col if int(m) in (SKIN, LIPS, NAIL) else None
        out.append((posed, t, name, fig["uv"], c))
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
