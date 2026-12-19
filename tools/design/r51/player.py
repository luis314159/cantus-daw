"""Round 51 design: a realistic figure playing the alto or the tenor saxophone.

`build(who, inst, note, ...)` poses the figure, places the saxophone at its mouth and puts
its fingers on the keys of the note's fingering. The PlayRig (ADR 0159) for the winds, as a
sketch: the head and its jaw, standing, the left hand over the right, each thumb on its rest,
the playing fingers exact on their pearls and the others hovering over theirs.
"""
import numpy as np

import figure as F
import geo
import hand_rig as hr
import hands as HM
import mats
import sax
from shade import Mat, lin

hr.RELAX = (0.3, 1.0)

# Written fingerings (the six main pearls, the left hand's B A G and the right's F E D; the
# octave key for the upper register).
FINGERING = {
    "C#5": (), "C5": ("A",), "B4": ("B",), "Bb4": ("B", "Bis"), "A4": ("B", "A"),
    "G4": ("B", "A", "G"), "F#4": ("B", "A", "G", "E"), "F4": ("B", "A", "G", "F"),
    "E4": ("B", "A", "G", "F", "E"), "D4": ("B", "A", "G", "F", "E", "D"),
    "D5": ("B", "A", "G", "F", "E", "D", "oct"), "G5": ("B", "A", "G", "oct"),
}

# How each instrument is held, measured on the photos (sheet 09) in the player's frame
# (facing +z, the left at +x):
#   mp_up    the mouthpiece's rise into the lips above the horizontal (deg)
#   mp_from  where it comes from, seen from above: + = from the player's left-front (deg)
#   side     the body's lean, its top toward the player's left (deg)
#   fwd      the body's lean, its top away from the player (deg)
# (Photos 21, 22, 26: the alto hangs in front from the strap, a little to the right, its
# mouthpiece rising about 25 degrees into the lips. Photos 25, 29, 36: the tenor across the
# body from the right hip, about 30 degrees, the neck reaching the lips from the left. The
# head bows a little to meet it.)
# A pressed finger's end past its pearl's middle, round the tube, and over it (in the
# instrument's scale): its pad lies on the pearl. A finger up hovers this far over its pearl.
PAD_PAST, PAD_OVER, HOVER = 0.45, 0.30, 0.8
# The knuckles are placed so the playing fingers bend as the reference photos' hands do:
# per hand (left, right) the medians of `hands.py` over the photos (MCP, then PIP; index,
# middle, ring; tools/design/r51/hands-photos.json, 2026-12-19).
HAND_TARGET = {0: ((50.0, 49.0, 55.0), (51.0, 54.0, 44.0)),
               1: ((41.0, 52.0, 43.0), (57.0, 37.0, 35.0))}

HOLD = {
    "alto": dict(mp_up=26.0, mp_from=5.0, side=22.0, fwd=4.0, head_pitch=12.0, neck_pitch=7.0,
                 head_yaw=-3.0, head_roll=-3.0, chest=(4.0, -6.0), elbow_l=(30, -26, -10),
                 elbow_r=(-34, -24, -14), weight=1.1, mouth_k=0.27),
    "tenor": dict(mp_up=24.0, mp_from=22.0, side=30.0, fwd=6.0, head_pitch=11.0, neck_pitch=7.0,
                  head_yaw=-6.0, head_roll=-5.0, chest=(7.0, -14.0), elbow_l=(32, -18, -14),
                  elbow_r=(-42, -26, -18), weight=1.4, knees=0.75, stance=2.5, mouth_k=0.31),
}


def _toward(a, b, ang):
    return F._rot_toward(a, b, ang)


def hold_rotation(H, sp, yaw_body=0.0):
    """The instrument's rotation from two measured directions: the mouthpiece's (exact) and
    the body's lean (as near as the neck's shape allows), solved by Kabsch."""
    e, a = np.radians(H["mp_up"]), np.radians(H["mp_from"])
    # the tip points into the mouth: back (-z), up, and toward the right when it comes
    # from the left
    m_w = np.array([-np.sin(a) * np.cos(e), np.sin(e), -np.cos(a) * np.cos(e)])
    sd, fw = np.radians(H["side"]), np.radians(H["fwd"])
    b_w = geo.nrm(np.array([np.sin(sd), np.cos(sd) * np.cos(fw), np.cos(sd) * np.sin(fw)]))
    m_s = geo.nrm(sp["mouth_dir"])
    b_s = np.array([0.0, 1.0, 0.0])
    A = np.stack([m_s * 6.0, b_s])
    B = np.stack([m_w * 6.0, b_w])
    U, _, Vt = np.linalg.svd(B.T @ A)
    D = np.diag([1.0, 1.0, np.sign(np.linalg.det(U @ Vt))])
    R = U @ D @ Vt
    return geo.rot((0, 1, 0), yaw_body) @ R


def mouth_rest(fig, k=0.27):
    m = fig["marks"]
    eyes = (m["eye.L"] + m["eye.R"]) / 2
    chin = m["chin"]
    # the lips: about a quarter to a third of the way from the chin to the eyes, a little
    # forward (the man's face is longer: his lips sit higher on that line)
    return chin + (eyes - chin) * k + np.array([0, 0, 0.6])


def build(scene, who="woman", inst="alto", note="G4", finish="oro", breath=0.0, sway=0.0,
          offset=(0, 0, 0), yaw_body=0.0, gown=True, hold=None):
    """Adds the player and the instrument to `scene`; returns the named points."""
    n0 = len(scene.parts)
    fig = F.load(who)
    H = dict(HOLD[inst])
    if hold:
        H.update(hold)
    pose = F.Pose(fig)
    pose.root = np.array([0.0, -fig["sole"], 0.0])
    # the body: a slight lean back from the hips (the weight of the horn), the chest's breath
    lean, turn = H["chest"]
    # the weight on the right leg: the hips shift over it and drop on the other side, the
    # left knee eases; the spine answers so the head stays over the feet (contrapposto)
    w = H.get("weight", 1.0)
    hip_roll = 4.0 * w
    pose.root = pose.root + np.array([-2.6 * w, -0.6 * w, 0.0])
    pose.L[F.HIPS] = geo.rot((0, 1, 0), yaw_body) @ geo.rot((0, 0, 1), -hip_roll)
    stance = H.get("stance", 2.0)     # the feet a little apart (deg out at each hip)
    for s, sg in ((0, 1), (1, -1)):
        bend = (9.0 * w if s == 0 else 2.5 * w) * H.get("knees", 1.0)
        pose.L[F.side(s) + F.THIGH] = (geo.rot((0, 0, 1), hip_roll + sg * stance)
                                       @ geo.rot((1, 0, 0), -bend))
        pose.L[F.side(s) + F.SHIN] = geo.rot((1, 0, 0), bend * 1.7)
        pose.L[F.side(s) + F.FOOT] = geo.rot((1, 0, 0), -bend * 0.7)
    # the torso leans into the horn and turns toward it
    pose.L[F.SPINE] = (geo.rot((0, 0, 1), hip_roll * 1.3) @ geo.rot((1, 0, 0), lean + sway * 1.5)
                       @ geo.rot((0, 1, 0), turn * 0.5))
    pose.L[F.CHEST] = geo.rot((1, 0, 0), -1.5 * breath + lean * 0.4) @ geo.rot((0, 1, 0), turn * 0.5)
    pose.L[F.NECK] = geo.rot((1, 0, 0), H["neck_pitch"])
    pose.L[F.HEAD] = (geo.rot((1, 0, 0), H["head_pitch"]) @ geo.rot((0, 1, 0), H["head_yaw"])
                      @ geo.rot((0, 0, 1), H.get("head_roll", 0.0)))
    for s, sg in ((0, 1), (1, -1)):
        # the shoulders rise a little with the breath
        pose.L[F.side(s) + F.CLAV] = geo.rot((0, 0, 1), sg * 2.0 * breath)
    G, Hh = pose.fk()
    mouth = Hh[F.HEAD] + G[F.HEAD] @ (mouth_rest(fig, H.get("mouth_k", 0.27)) - fig["bones"][F.HEAD][1])
    face_fwd = G[F.HEAD] @ np.array([0, 0, 1.0])

    pressed = tuple(k for k in FINGERING[note] if k != "oct")
    parts, sp, I = sax.build(inst, pressed=pressed, finish=finish)
    R = hold_rotation(H, sp, yaw_body)
    tip_dir = R @ sp["mouth_dir"]
    target = mouth + tip_dir * 1.1
    t = target - R @ sp["mouth"]

    def W(p):
        return R @ np.asarray(p) + t

    def Wd(v):
        return R @ np.asarray(v)

    mats.sax_mats(scene, finish)
    for (p, tr, n, uv), m in parts:
        scene.add(W(p) if False else (p @ R.T + t), tr, m, normals=n @ R.T, uv=uv)

    # --- the hands (photos 21, 26, 31, 36): each wraps the body from its own side, the left
    # from the bell's (+x), the right from the neck's (-x); the knuckles a finger's breadth
    # off the tube at its side, the fingers arching over the front onto the pearls, the
    # thumb behind on its rest or under its hook, the little finger on its keys
    S = I["scale"]
    wr0, kn0 = F.rest_hand_lengths(fig, 0)
    Lh = np.linalg.norm((kn0[2] + kn0[3]) / 2 - wr0)

    def n_at(phi):
        a = np.radians(phi)
        return np.array([np.sin(a), 0.0, np.cos(a)])

    def axis(y):
        return np.array([0.0, y, 0.0])

    lh_keys = ("B", "A", "G")
    rh_keys = ("F", "E", "D")
    hands = {}
    placed = {}
    for s, keys, sgn, little in ((0, lh_keys, +1, "touch_table"), (1, rh_keys, -1, "touch_EbC")):
        stack = {k: (y, ph) for k, y, ph, _ in I["stack"]}
        phi_f = stack[keys[1]][1] + sax.PEARL_OFF       # where this hand's pearls face
        ys = [stack[k][0] for k in keys]
        ymid = ys[1] - 0.6 * S
        r = sax.r_body(I, ymid)
        # the tips: a pressed finger's pad on its pearl, so the finger's end lies a little
        # past the pearl's middle, round the tube away from the knuckles, a little over it;
        # a finger up hovers over its pearl
        tips = []
        poles = []
        for k in keys:
            n = sp["n_" + k]
            a_ = np.arctan2(n[0], n[2])
            tang = -sgn * np.array([np.cos(a_), 0.0, -np.sin(a_)])
            if k in pressed:
                p = sp["touch_" + k] + tang * PAD_PAST * S + n * PAD_OVER * S
            else:
                p = sp["touch_" + k] + n * HOVER * S
            tips.append(W(p))
            poles.append(W(axis(sp["touch_" + k][1]) + n_at(phi_f + sgn * 58) * (r + 7.0 * S)))
        tips.append(W(sp[little]))       # the little finger's is set below, from the ring's
        poles.append(W(axis(sp[little][1] - 1.0) + n_at(phi_f + sgn * 70) * (r + 6.0 * S)))
        thumb_tip = W(sp["thumb_L" if s == 0 else "thumb_R"])
        thumb_pole = W(axis(sp["thumb_L" if s == 0 else "thumb_R"][1] - 1.5)
                       + n_at(phi_f + sgn * 150) * (r + 5.0 * S))
        wr1, kn1 = F.rest_hand_lengths(fig, s)
        cpal = hr.frame(kn1[1] - kn1[4], (kn1[2] + kn1[3]) / 2 - wr1).T @ hr.palm_normal(fig, s)

        def place(kphi, koff, dy=0.0):
            phi_k = phi_f + sgn * kphi                     # the knuckles round the tube
            kmid = axis(ymid + dy * S) + n_at(phi_k) * (r + koff * S)
            # the metacarpals run round the tube toward the front, the wrist a little lower
            tg = -sgn * np.array([np.cos(np.radians(phi_k)), 0.0, -np.sin(np.radians(phi_k))])
            fwd = geo.nrm(tg + n_at(phi_k) * 0.18 + np.array([0, 0.32, 0]))
            wrist = W(kmid - fwd * Lh)
            up = Wd(geo.nrm(np.array([0, 1.0, 0]) - fwd * fwd[1]))
            fw = Wd(fwd)
            palm = cpal[0] * up + cpal[1] * fw + cpal[2] * np.cross(up, fw)
            fingers, thumb = F.hand_on(fig, s, wrist, up, palm, tips, poles, thumb_tip, thumb_pole)
            return wrist, fingers, thumb

        # where the knuckles go: the place round the tube and off it whose three playing
        # fingers bend as the photos' hands do (`hands.py`'s medians, per hand)
        tm, tp = HAND_TARGET[s]
        best = None
        # (and how high along the tube: the hand high enough that the thumb reaches its
        # rest or hook lying round the tube's back, not standing up along it)
        for dy in H.get("knuckle_dys", (-0.5, 0.5, 1.5, 2.5)):
            for kphi in H.get("knuckle_phis", np.arange(70.0, 111.0, 5.0)):
                for koff in np.arange(2.0, 6.01, 0.5):
                    wrist, fingers, thumb = place(kphi, koff, dy)
                    _, ch = F.finger_chain(fig, s, wrist, fingers, thumb)
                    A = HM.angles(F.chain_landmarks(wrist, ch))
                    err = sum((A["mcp_" + f] - tm[i]) ** 2 + (A["pip_" + f] - tp[i]) ** 2
                              for i, f in enumerate(("index", "middle", "ring")))
                    err += 100.0 * F.THUMB_MISS[s] ** 2       # the thumb on its rest or hook
                    if best is None or err < best[0]:
                        best = (err, kphi, koff, dy)
        kphi, koff = H.get("knuckle_phi", best[1]), H.get("knuckle_off", best[2])
        wrist, fingers, thumb = place(kphi, koff, best[3])
        # the little finger curls in beside the ring finger (photos: its middle joint ~30°,
        # its last more), a little apart from it, over its keys
        R0, ch = F.finger_chain(fig, s, wrist, fingers, thumb)
        ring = ch[3]
        e = geo.nrm(ring[3] - ring[0])
        yv = ring[1] - ring[0]
        yv = geo.nrm(yv - e * (yv @ e))
        nrm_p = geo.nrm(np.cross(e, yv))
        o = F.side(s)
        B = fig["bones"]
        k0p = wrist + R0 @ (B[o + 6 + 12][1] - B[o + F.HAND][1])
        lp = [float(np.linalg.norm(B[o + 6 + 12 + k][2] - B[o + 6 + 12 + k][1])) for k in range(3)]
        bp = np.radians(H.get("little_pip", 32.0))
        cp = F.COUPLE[3]
        rx = lp[0] + lp[1] * np.cos(bp) + lp[2] * np.cos(bp + cp * bp)
        ry = lp[1] * np.sin(bp) + lp[2] * np.sin(bp + cp * bp)
        reach = np.hypot(rx, ry)
        # apart from the ring finger (about the way out of the palm), toward the little
        # finger's own side, and turned a little more into the palm at its knuckle
        apart = np.radians(H.get("little_apart", 12.0))
        ep = hr.about(yv, apart) @ e
        if (k0p - ring[0]) @ (ep - e) < 0:
            ep = hr.about(yv, -apart) @ e
        ep = _toward(ep, -yv, np.radians(H.get("little_tuck", 14.0)))
        fingers[3][3] = k0p + ep * reach
        fingers[3][1] = k0p + ep * reach * 0.5 + yv * 6.0
        xf = F.pose_fingers(fig, s, wrist, fingers, thumb)
        G0, H0 = pose.fk()
        sh = H0[F.side(s) + F.UP1]
        el = np.array(H["elbow_l"] if s == 0 else H["elbow_r"], float)
        pole = sh + geo.rot((0, 1, 0), yaw_body) @ el
        F.pose_arm(pose, s, wrist, pole, xf)
        hands[s] = (wrist, [f[3] for f in fingers])
        placed[s] = (kphi, koff, best[3], float(np.sqrt(best[0])), F.THUMB_MISS[s])

    G, Hh = pose.fk()
    P = F.skin(fig, G, Hh)
    off = np.asarray(offset, float)
    scene.mat("strap", Mat("cloth", albedo=lin((16, 16, 18)), rough=0.8, f0=0.03, sheen=0.3,
                           sheen_col=lin((70, 70, 76))))
    ring = W(sp["strap"])
    hook = ring + Wd(np.array([0, 1.6, -0.6]))
    m = geo.sweep([ring, hook], 0.18, n=8, cap0=True, cap1=True)
    scene.add(m[0], m[1], "nickel", normals=m[2])
    nb = Hh[F.NECK]
    Gc = G[F.CHEST]
    # where the strap lies on the collar: each side of the neck's base, then behind it
    sides = [nb + Gc @ np.array([sg * 5.6, -1.0, 1.2]) for sg in (1, -1)]
    back = nb + Gc @ np.array([0.0, 1.8, -5.2])
    pad = hook + Wd(np.array([0, 5.0, 0]))
    for sd in sides:
        path = geo.bezier([hook, pad, (pad + sd) / 2 + Gc @ np.array([0, 0, 2.0]), sd], 24)
        m = geo.sweep(path, 0.55, n=10, squash=0.25, up=Gc @ np.array([0, 0, 1.0]))
        scene.add(m[0], m[1], "strap", normals=m[2])
    arc = geo.bezier([sides[0], nb + Gc @ np.array([6.4, 0.6, -4.2]), back,
                      nb + Gc @ np.array([-6.4, 0.6, -4.2]), sides[1]], 30)
    m = geo.sweep(arc, 1.1, n=12, squash=0.2, up=Gc @ np.array([0, 1.0, 0]))
    scene.add(m[0], m[1], "strap", normals=m[2])
    mm = F.materials(scene, who, prefix=who + "_")
    for pos, tr, name, uv, col, nor in F.mesh_parts(fig, P, mm):
        scene.add(pos + off, tr, name, uv=uv, col=col, normals=nor)
    for cp, ct in F.cuffs(fig, P, G, Hh):
        scene.add(cp + off, ct, mm[F.VELVET])
    if gown and who == "woman":
        gp, gt = F.gown(fig, P, 0.0)
        scene.add(gp + off, gt, mm[F.VELVET])
    # move the instrument by the same offset (added above at t): shift its parts
    if np.any(off):
        for p in scene.parts[n0:]:
            if p["mat"] in ("brass", "nickel", "rubber", "reed", "cork", "pad", "pearl", "strap"):
                p["pos"] = p["pos"] + off
    pts = dict(mouth=mouth + off, bell=W(sp["bell"]) + off, bell_dir=Wd(sp["bell_dir"]), top=W(sp["top"]) + off,
               bow=W(sp["bow"]) + off, head=Hh[F.HEAD] + off, hips=Hh[F.HIPS] + off,
               height=P[:, 1].max(), hands=hands, R=R, t=t + off,
               landmarks={s: F.landmarks(fig, G, Hh, s) + off for s in (0, 1)}, placed=placed)
    return pts
