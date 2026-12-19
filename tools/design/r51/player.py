"""Round 51 design: a realistic figure playing the alto or the tenor saxophone.

`build(who, inst, note, ...)` poses the figure, places the saxophone at its mouth and puts
its fingers on the keys of the note's fingering. The PlayRig (ADR 0159) for the winds, as a
sketch: the head and its jaw, standing, the left hand over the right, each thumb on its rest,
the playing fingers exact on their pearls and the others hovering over theirs.
"""
import json
import os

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
PAD_FLAT = 0.06       # the pad's face this far over the pearl's touch point
CHORD_W = 4.0         # the placement's reach term (each pearl at the photo finger's span)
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


POSE = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "hands-pose.json")))
_POSE_CACHE = {}
_PLACE_CACHE = {}     # (who, instrument, keys down, hand) -> the placement (it does not
                      # depend on where the body holds the horn: the search is in its frame)


def photo_pose(s, cpal):
    """The photo's hand (`hands-pose.json`) in its own frame (index-to-little knuckles,
    wrist-to-middle knuckles, as `hand_rig.frame`): per finger the three bones' ways, and
    each finger's last-joint coupling (its DIP over its PIP). Mirrored when the detector's
    hand turns the other way from ours (the palm's side, `cpal`, the rest hand's)."""
    key = (s, round(float(cpal[2]), 3))
    if key in _POSE_CACHE:
        return _POSE_CACHE[key]
    locs, cpls = [], []
    for world in POSE[str(s)]["worlds"]:
        P = np.array(world, float)
        for mirror in (1.0, -1.0):
            Q = P * np.array([mirror, 1.0, 1.0])
            Fp = hr.frame(Q[5] - Q[17], Q[9] - Q[0])
            bend = Fp.T @ (Q[11] - Q[9])            # the middle finger curls toward the palm
            if np.sign(bend[2]) == np.sign(cpal[2]) or mirror < 0:
                a = HM.angles(Q)
                lc, cp = {}, [0.0]
                for f in range(1, 5):
                    j = [0, 5, 9, 13, 17][f]
                    # the metacarpal's way, then the three bones' (the knuckle's rotation
                    # is carried from the metacarpal, so it survives the rig's own palm)
                    lc[f] = ([Fp.T @ geo.nrm(Q[j] - Q[0])]
                             + [Fp.T @ geo.nrm(Q[j + k + 1] - Q[j + k]) for k in range(3)])
                    nm = ["", "index", "middle", "ring", "pinky"][f]
                    cp.append(float(np.clip(a["dip_" + nm] / max(a["pip_" + nm], 1.0), 0.4, 1.4)))
                locs.append(lc)
                cpls.append(cp)
                break
    # more than one photo: each bone's way averaged (in the hand's frame)
    loc = {f: [geo.nrm(sum(lc[f][k] for lc in locs)) for k in range(4)] for f in range(1, 5)}
    cpl = list(np.mean(cpls, 0))
    _POSE_CACHE[key] = (loc, cpl)
    return loc, cpl


def _rotvec(a, b):
    """The rotation (axis times angle) taking way `a` onto way `b`."""
    a, b = geo.nrm(a), geo.nrm(b)
    ax = np.cross(a, b)
    n = np.linalg.norm(ax)
    if n < 1e-9:
        return np.zeros(3)
    return ax / n * np.arccos(np.clip(a @ b, -1, 1))


def _turn(v, rv, lam):
    ang = float(np.linalg.norm(rv))
    return v if ang < 1e-9 else hr.about(rv / ang, ang * lam) @ v


def bend_onto(k0, m, dirs, lens, target):
    """The photo's finger (its bones' ways `dirs` after the metacarpal `m`) landed on
    `target`: every bend scaled by one factor (the last joint, firmer, by its square
    root) so the tip is as far from the knuckle as the target, then the whole finger swung about its knuckle onto it. The bends keep the
    photo's proportions; the knuckle takes the swing. Returns the four joints."""
    rvs = [_rotvec(m, dirs[0]), _rotvec(dirs[0], dirs[1]), _rotvec(dirs[1], dirs[2])]

    def chain(lam):
        pts, prev, T = [k0], m, np.eye(3)
        for k in range(3):
            d = _turn(prev, T @ rvs[k], lam if k < 2 else lam ** 0.5)   # the last joint firmer
            T = hr.between(dirs[k], d)
            pts.append(pts[-1] + d * lens[k])
            prev = d
        return pts
    want = float(np.linalg.norm(target - k0))
    lo, hi = 0.2, 2.2               # more bend, a shorter reach
    for _ in range(30):
        mid = (lo + hi) / 2
        if np.linalg.norm(chain(mid)[3] - k0) > want:
            lo = mid
        else:
            hi = mid
    pts = chain((lo + hi) / 2)
    Rs = hr.between(pts[3] - k0, target - k0)
    return [k0] + [k0 + Rs @ (p - k0) for p in pts[1:]]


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

        def place(kphi, koff, dy=0.0, rise=0.32, roll=0.0):
            phi_k = phi_f + sgn * kphi                     # the knuckles round the tube
            kmid = axis(ymid + dy * S) + n_at(phi_k) * (r + koff * S)
            # the metacarpals run round the tube toward the front, the wrist a little lower
            tg = -sgn * np.array([np.cos(np.radians(phi_k)), 0.0, -np.sin(np.radians(phi_k))])
            fwd = geo.nrm(tg + n_at(phi_k) * 0.18 + np.array([0, rise, 0]))
            wrist = W(kmid - fwd * Lh)
            up_s = geo.nrm(np.array([0, 1.0, 0]) - fwd * fwd[1])
            up = Wd(hr.about(fwd, np.radians(roll)) @ up_s)     # the hand turned about its length
            fw = Wd(fwd)
            palm = cpal[0] * up + cpal[1] * fw + cpal[2] * np.cross(up, fw)
            fingers, thumb = F.hand_on(fig, s, wrist, up, palm, tips, poles, thumb_tip, thumb_pole)
            return wrist, fingers, thumb

        # Retargeted from photos' hands (the coordinator, 2026-12-19: «retarget, don't
        # optimise to medians»): each finger's joints turn, from its metacarpal on, as the
        # photos' (`hands-pose.json`: the mean of 21, 22 and 26 for the left, of 35 and 36
        # for the right). The hand is placed where that pose brings the three playing
        # fingers' ends nearest their pearls, each pearl as far from its knuckle as the
        # photo's fingertip, and the thumb onto its rest or hook; then a small correction
        # (`bend_onto`: the same bends scaled by one factor, the finger swung about its
        # knuckle) lands each pad on its pearl.
        loc, cpl = photo_pose(s, cpal)
        o = F.side(s)
        B = fig["bones"]

        def retarget(wrist, fingers):
            Fr = hr.frame(fingers[0][0] - fingers[3][0], (fingers[1][0] + fingers[2][0]) * 0.5 - wrist)
            R = hr.hand_turn(fig, s, fingers, wrist)
            out = []
            for f in range(1, 5):
                k0 = wrist + R @ (B[o + 6 + f * 3][1] - B[o + F.HAND][1])
                # the photo's joint rotations: its finger turned so its metacarpal lies
                # along the rig's, the bends from there on as the photo's
                Rm = hr.between(loc[f][0], Fr.T @ geo.nrm(k0 - wrist))
                pts = [k0]
                for k in range(3):
                    lk = float(np.linalg.norm(B[o + 6 + f * 3 + k][2] - B[o + 6 + f * 3 + k][1]))
                    pts.append(pts[-1] + Fr @ (Rm @ loc[f][k + 1]) * lk)
                out.append(pts)
            return out

        def fit(c):
            wrist, fingers, thumb = place(*c)
            rt = retarget(wrist, fingers)
            e = sum(float(np.sum((rt[i][3] - fingers[i][3]) ** 2)) for i in range(3))
            # and each pearl as far from its knuckle as the photo's fingertip is from its
            # own: the correction then only turns the finger, it neither straightens it
            # (a pearl out of reach) nor folds it
            e += CHORD_W * sum((float(np.linalg.norm(fingers[i][3] - rt[i][0]))
                                - float(np.linalg.norm(rt[i][3] - rt[i][0]))) ** 2 for i in range(3))
            F.finger_chain(fig, s, wrist, fingers, thumb)
            return e + 25.0 * F.THUMB_MISS[s] ** 2       # the thumb on its rest or hook
        ck = (who, inst, pressed, s)
        cands = [] if ck not in _PLACE_CACHE else [_PLACE_CACHE[ck]]
        for rise in ((0.0, 0.3, 0.6) if not cands else ()):
            for dy in (-1.0, 0.5, 2.0):
                for kphi in np.arange(10.0, 111.0, 20.0):
                    for koff in np.arange(2.0, 9.1, 1.75):
                        for roll in (-60.0, -30.0, 0.0, 30.0, 60.0):
                            c = (kphi, koff, dy, rise, roll)
                            cands.append((fit(c),) + c)
        # then finer round the best few (a coordinate search)
        cands.sort(key=lambda c: c[0])
        steps = (5.0, 0.5, 0.5, 0.1, 7.5)
        refined = []
        for c0 in (cands[:6] if ck not in _PLACE_CACHE else ()):
            c, e = list(c0[1:]), c0[0]
            for _ in range(3):
                for j, st in enumerate(steps):
                    for sg in (-1, 1):
                        tt = list(c)
                        tt[j] += sg * st
                        if j == 1 and tt[1] < 1.5:
                            continue
                        et = fit(tuple(tt))
                        if et < e:
                            c, e = tt, et
            refined.append((e,) + tuple(c))
        cands = sorted(refined + cands[:20], key=lambda c: c[0])
        cands.sort(key=lambda c: c[0])
        best = cands[0]
        _PLACE_CACHE[ck] = best
        wrist, fingers, thumb = place(*best[1:])
        rt = retarget(wrist, fingers)
        # the correction: each playing finger keeps the photo's bends, all scaled by one
        # factor so its pad reaches its pearl, and swings about its knuckle onto it; the
        # little finger, free, takes the photo's pose as it is
        over = {}
        for i in range(4):
            k0 = rt[i][0]
            if i < 3:
                m = geo.nrm(k0 - wrist)
                dirs = [geo.nrm(rt[i][k + 1] - rt[i][k]) for k in range(3)]
                lens = [float(np.linalg.norm(rt[i][k + 1] - rt[i][k])) for k in range(3)]
                ch = bend_onto(k0, m, dirs, lens, fingers[i][3])
            else:
                ch = rt[i]
            over[i + 1] = [p - k0 for p in ch]
            fingers[i][1] = ch[1]
            fingers[i][3] = ch[3]
        F.CHAIN_OVER[s] = over
        couple = tuple(cpl[1:])
        xf = F.pose_fingers(fig, s, wrist, fingers, thumb, couple)
        G0, H0 = pose.fk()
        sh = H0[F.side(s) + F.UP1]
        el = np.array(H["elbow_l"] if s == 0 else H["elbow_r"], float)
        pole = sh + geo.rot((0, 1, 0), yaw_body) @ el
        F.pose_arm(pose, s, wrist, pole, xf)
        hands[s] = (wrist, [f[3] for f in fingers])
        F.finger_chain(fig, s, wrist, fingers, thumb, couple)
        F.CHAIN_OVER.pop(s, None)
        placed[s] = tuple(best[1:]) + (float(np.sqrt(fit(best[1:]) / 3)), F.THUMB_MISS[s])

    G, Hh = pose.fk()
    P = F.skin(fig, G, Hh)
    # the pads pressed flat on their pearls: a pressing finger's last phalanx, where it
    # would sink into the pearl, held on its face (the flesh gives, as a pad does)
    domv = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    for s, keys in ((0, lh_keys), (1, rh_keys)):
        o = F.side(s)
        for i, k in enumerate(keys):
            if k not in pressed:
                continue
            c = W(sp["touch_" + k])
            n = geo.nrm(Wd(sp["n_" + k]))
            vi = np.where(domv == o + 6 + (i + 1) * 3 + 2)[0]
            q = P[vi] - c
            h = q @ n
            lat = np.linalg.norm(q - np.outer(h, n), axis=1)
            lift = PAD_FLAT * S
            m = (h < lift) & (lat < 1.1 * S)
            P[vi[m]] += np.outer(lift - h[m], n) * np.clip(1.4 - lat[m] / (1.1 * S), 0, 1)[:, None]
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
