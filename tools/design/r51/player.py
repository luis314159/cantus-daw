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

# How each instrument is held: the roll in its own frontal plane (the top toward the
# player's left), the pitch (the top toward the player), the yaw (the pearls toward the
# player's right), and where the bell sits from the player's middle.
# (Photos 21, 22, 26: the alto hangs from the strap in front, a little to the right, its
# bottom swung toward the right hip. Photos 25, 29, 32: the tenor at the right side, tilted
# about 35 degrees, the bell by the right thigh. The head bows a little to meet the
# mouthpiece, which comes up to the lips from below.)
HOLD = {
    "alto": dict(roll=-13.0, pitch=-5.0, yaw=-24.0, head_pitch=14.0, neck_pitch=8.0, head_yaw=-3.0,
                 chest=(4.0, -6.0), elbow_l=(30, -26, -10), elbow_r=(-34, -24, -14),
                 weight=1.0, mouth_k=0.27),
    "tenor": dict(roll=-24.0, pitch=14.0, yaw=-38.0, head_pitch=13.0, neck_pitch=8.0, head_yaw=-8.0,
                  chest=(5.0, -12.0), elbow_l=(28, -20, -16), elbow_r=(-38, -30, -20),
                  weight=1.0, mouth_k=0.31),
}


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
    for s, sg in ((0, 1), (1, -1)):
        bend = 9.0 * w if s == 0 else 0.0
        pose.L[F.side(s) + F.THIGH] = geo.rot((0, 0, 1), hip_roll) @ geo.rot((1, 0, 0), -bend)
        pose.L[F.side(s) + F.SHIN] = geo.rot((1, 0, 0), bend * 1.7)
        pose.L[F.side(s) + F.FOOT] = geo.rot((1, 0, 0), -bend * 0.7)
    # the torso leans into the horn and turns toward it
    pose.L[F.SPINE] = (geo.rot((0, 0, 1), hip_roll * 1.3) @ geo.rot((1, 0, 0), lean + sway * 1.5)
                       @ geo.rot((0, 1, 0), turn * 0.5))
    pose.L[F.CHEST] = geo.rot((1, 0, 0), -1.5 * breath + lean * 0.4) @ geo.rot((0, 1, 0), turn * 0.5)
    pose.L[F.NECK] = geo.rot((1, 0, 0), H["neck_pitch"])
    pose.L[F.HEAD] = geo.rot((1, 0, 0), H["head_pitch"]) @ geo.rot((0, 1, 0), H["head_yaw"])
    for s, sg in ((0, 1), (1, -1)):
        # the shoulders rise a little with the breath
        pose.L[F.side(s) + F.CLAV] = geo.rot((0, 0, 1), sg * 2.0 * breath)
    G, Hh = pose.fk()
    mouth = Hh[F.HEAD] + G[F.HEAD] @ (mouth_rest(fig, H.get("mouth_k", 0.27)) - fig["bones"][F.HEAD][1])
    face_fwd = G[F.HEAD] @ np.array([0, 0, 1.0])

    pressed = tuple(k for k in FINGERING[note] if k != "oct")
    parts, sp, I = sax.build(inst, pressed=pressed, finish=finish)
    R = geo.rot((0, 1, 0), H["yaw"] + yaw_body) @ geo.rot((1, 0, 0), H["pitch"]) @ geo.rot((0, 0, 1), H["roll"])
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

    # --- the hands
    r_top = sax.r_body(I, I["stack"][1][1])
    r_low = sax.r_body(I, I["stack"][4][1])
    S = I["scale"]

    def tip_of(key, hover):
        p = sp["touch_" + key]
        n = sp["n_" + key] if ("n_" + key) in sp else np.array([0, 0, 1.0])
        return W(p + n * (0.0 if not hover else 1.1 * S))

    lh_keys = ("B", "A", "G")
    rh_keys = ("F", "E", "D")
    hands = {}
    for s, keys, sgn, r, little in ((0, lh_keys, +1, r_top, "touch_table"),
                                    (1, rh_keys, -1, r_low, "touch_EbC")):
        ys = [sp["touch_" + k][1] for k in keys]
        ymid = (ys[0] + ys[2]) / 2
        tips = [tip_of(k, k not in pressed) for k in keys]
        tips.append(W(sp[little] + np.array([0, 0, 1.0]) * 0.6 * S))
        # the hand beside the tube on its own side, the wrist toward the player
        wrist = W(np.array([sgn * (r + 2.6 * S), ymid - 1.2 * S, -6.4 * S]))
        up = Wd(np.array([0, 1.0, 0]))
        palm = Wd(geo.nrm(np.array([-sgn * 1.0, 0, -0.25])))
        poles = []
        for k, tp in zip(keys + ("L",), tips):
            pole = tp + Wd(np.array([sgn * 2.5, 0.0, 2.6]) * S)
            poles.append(pole)
        thumb_tip = W(sp["thumb_L" if s == 0 else "thumb_R"])
        thumb_pole = thumb_tip + Wd(np.array([sgn * 2.0, -1.0, -2.0]) * S)
        fingers, thumb = F.hand_on(fig, s, wrist, up, palm, tips, poles, thumb_tip, thumb_pole)
        xf = hr.pose_joints(fig, s, wrist, fingers, thumb)
        G0, H0 = pose.fk()
        sh = H0[F.side(s) + F.UP1]
        el = np.array(H["elbow_l"] if s == 0 else H["elbow_r"], float)
        pole = sh + geo.rot((0, 1, 0), yaw_body) @ el
        F.pose_arm(pose, s, wrist, pole, xf)
        hands[s] = (wrist, tips)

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
    for pos, tr, name, uv, col in F.mesh_parts(fig, P, mm):
        scene.add(pos + off, tr, name, uv=uv, col=col)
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
               height=P[:, 1].max(), hands=hands, R=R, t=t + off)
    return pts
