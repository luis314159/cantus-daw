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
import cavity
import grip as GR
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


HOLD = {
    "alto": dict(mp_up=26.0, mp_from=5.0, side=22.0, fwd=4.0, head_pitch=12.0, neck_pitch=7.0,
                 head_yaw=-3.0, head_roll=-3.0, chest=(4.0, -6.0), elbow_l=(30, -26, -10),
                 elbow_r=(-34, -24, -14), weight=1.1, mouth_k=0.27),
    "tenor": dict(mp_up=24.0, mp_from=22.0, side=30.0, fwd=6.0, head_pitch=11.0, neck_pitch=7.0,
                  head_yaw=-6.0, head_roll=-5.0, chest=(7.0, -14.0), elbow_l=(32, -18, -14),
                  elbow_r=(-42, -26, -18), weight=1.4, knees=0.75, stance=2.5, mouth_k=0.31),
}


# The hand placements found, by (who, instrument, the hand's keys down, hand, GRIP_VER): they do not
# depend on where the body holds the horn (the search is in its frame). Kept in memory and,
# when R51_PLACE_CACHE names a file, on disk (the search takes about a minute a hand).
GRIP_VER = ("10a", "10a")   # per hand: left, right (both authored since pass 10; the rig changed)
THUMB_BENT = 0.9           # the left thumb's base to tip at most this share of its length
ROLLS = tuple(float(x) for x in os.environ.get("R51_ROLLS", "-60,-30,0,30,60").split(","))
_PLACE_CACHE = {}


def _place_cache():
    p = os.environ.get("R51_PLACE_CACHE")
    if p and not _PLACE_CACHE.get("_loaded") and os.path.exists(p):
        _PLACE_CACHE.update(json.load(open(p)))
    _PLACE_CACHE["_loaded"] = True
    return _PLACE_CACHE


def _place_cache_put(k, v):
    _PLACE_CACHE[k] = v
    p = os.environ.get("R51_PLACE_CACHE")
    if p:
        disk = json.load(open(p)) if os.path.exists(p) else {}
        disk[k] = v
        json.dump(disk, open(p, "w"), indent=0)


# Pass 8 (the coordinator, 2026-12-19: «stop optimising the left hand and pose it by hand»).
# Seven passes of a search over the hand's placement, with each finger solved to reach its
# pearl, kept the left hand's fingers straight and fanned, its knuckles on the tube's front and
# its thumb standing up. The left hand is now posed as an animator poses it, one pose per
# figure, its values written out here:
#   fwd, line  the hand's two ways in the tube's frame at the pearls (front: the pearls'
#              facing; side: toward the bell, the side the photos' cameras see; up the tube):
#              the metacarpals (wrist to the middle knuckles) and the knuckle line (index to
#              little). The back of the hand faces the player's left, the knuckles beside the
#              tube (68-77 deg round from the pearls for her, 70-82 for him), off it with air
#              under the palm, the wrist behind and a little below.
#   fingers    per finger (index, middle, ring, little): knuckle, middle and last joint bends
#              and the spread (deg, + toward the index): the ring and little fingers closed
#              against their neighbours, the index opened toward B (the B and A pearls are
#              3.0 cm apart on the alto, 3.4 on the tenor: wider than two fingers side by
#              side, so the index stands a finger's gap apart, as on photo 26).
#   thumb      its metacarpal opened from the index's and turned out of the palm's plane, then
#              its two joints bent (deg): diagonal round the back onto its rest.
# The values were read off the photos (`orient8.py` in the design notes, sheet 09): the hand's
# turn and the bends that make the rig's 21 landmarks, seen from each photo's camera, match
# the detector's on photos 26 and 21 (her) and 25 (him), with the pads on their pearls, the
# thumb on its rest and nothing inside the horn. The hand is then set rigidly where those ways
# put it with the pads on their pearls (`_rigid`); each knuckle and middle joint of the index,
# middle and ring may give `AUTH_SLACK` deg to land its pad, never the pose's character.
# Pass 9: with the fingers 7 % thinner the ring and little fingers spread less (ring 3-4 deg,
# little 4-6 deg) so neighbours touch again (gaps <= 1.7 mm), and the thumb re-bent a little
# onto its rest (the hand moved ~2 mm with the longer last phalanges).
# Pass 10 (the coordinator: fingers wrapping past the tube's far edge, stacked alike): read
# again off photo 26 from its corrected camera (`match.py`, m26), with the coordinator's gates
# as costs (`orient10.py` in the design notes): no finger more than 2 mm past the horn's far
# silhouette from that camera, the middle and ring curled more than the index, a slight fan,
# the shape error within 10 %. Him: off photo 25 the same way.
LEFT_POSE = {
    "woman": dict(fwd=(0.970, -0.013, 0.241), line=(-0.109, -0.310, 0.944),
                  fingers=((17.4, 71.2, 42.2, -11.7), (32.5, 64.8, 36.6, -9.7),
                           (38.3, 58.5, 43.3, -11.5), (7.9, 58.5, 36.9, -16.6)),
                  thumb=(56.0, -18.0, 51.4, 29.5)),
    "man": dict(fwd=(0.908, -0.136, 0.397), line=(-0.277, -0.324, 0.904),
                fingers=((20.0, 69.6, 36.4, 2.7), (39.3, 58.1, 32.6, 0.7),
                         (47.2, 48.3, 37.4, -3.9), (23.2, 79.3, 5.0, -7.9)),
                thumb=(55.3, 0.7, 22.1, 47.4)),
}
# Pass 10 (the coordinator, 2026-12-19: the right hand «reads as a spider or claw»): the right
# hand is authored too, the same way (`RIGHT_POSE`, its side the neck's: the frame's side
# column points round the tube toward the hand's own side). Read off photos 32 (her) and 36
# (him) with: the pads on F, E and D, the thumb on its hook, the middle joints bent 70-90 deg
# and the last ones 0.15-0.5 of them (a pressing finger's tip flattens), the knuckles bent
# 25-60 deg (no straight root and hooked tip), neighbours' middle joints within 2 mm, and the
# wrist kept toward the forearm's line (the search's hand stood 75 deg off it: the claw).
# Pass 11 (the coordinator: pass 10's right hands «tangled ... like a spider»; photos 32 and 36
# show a relaxed hand lying along the keys): the right hand is the search's again (pass 9's
# family), now on the rig with the closer knuckles; RIGHT_POSE stays for R51_RIGHT_AUTHORED=1.
RIGHT_POSE = {
    "woman": dict(fwd=(0.971, -0.159, 0.176), line=(-0.050, 0.006, 0.999),
                  fingers=((25.9, 28.0, 14.0, 26.3), (22.9, 52.4, 26.2, 27.5),
                           (29.3, 50.8, 25.4, 27.3), (50.8, 36.6, 18.3, 32.4)),
                  thumb=(40.0, -20.0, 30.0, 20.0)),
    "man": dict(fwd=(0.985, -0.150, -0.090), line=(0.216, -0.163, 0.963),
                fingers=((17.5, 36.4, 18.2, 45.2), (19.8, 52.8, 26.4, 42.3),
                         (23.4, 50.2, 25.1, 37.4), (43.4, 37.9, 18.9, 40.8)),
                thumb=(40.0, -20.0, 30.0, 20.0)),
}
AUTH_SLACK = 8.0          # deg each knuckle and middle joint may move from the authored pose
LAST_HAND = {0: {}, 1: {}}  # the last authored hands' joints (for the checks)
LAST_LEFT = LAST_HAND[0]


def _rigid(P, Q, w, U=(), V=(), wd=()):
    """The rotation and shift taking points P onto Q (weights w) and ways U onto V (weights
    wd): weighted Kabsch."""
    P, Q, w = np.asarray(P, float), np.asarray(Q, float), np.asarray(w, float)
    pc = (w[:, None] * P).sum(0) / w.sum()
    qc = (w[:, None] * Q).sum(0) / w.sum()
    Hm = ((P - pc) * w[:, None]).T @ (Q - qc)
    for u, v, k in zip(U, V, wd):
        Hm = Hm + k * np.outer(u, v)
    Us, _, Vt = np.linalg.svd(Hm)
    D = np.diag([1.0, 1.0, np.sign(np.linalg.det(Vt.T @ Us.T))])
    Rr = Vt.T @ D @ Us.T
    return Rr, qc - Rr @ pc


def _left_authored(fig, s, who, targets, rest_on, sp, W, Wd, phi_f, thumb_tip, thumb_pole, trial=None,
                   little="touch_table", sgn=1):
    """An authored hand (`LEFT_POSE`, `RIGHT_POSE`): returns (best, laid, wrist, fingers, thumb,
    terms), `laid` shaped as `grip.lay`'s. `trial` overrides the pose's values (the authoring
    checks)."""
    A = dict((LEFT_POSE if s == 0 else RIGHT_POSE)[who])
    env = "R51_LEFT_POSE" if s == 0 else "R51_RIGHT_POSE"
    if os.environ.get(env):
        A.update(json.loads(os.environ[env]))
    if trial:
        A.update(trial)
    o = F.side(s)
    B = fig["bones"]
    wr = B[o + F.HAND][1]
    kn = [B[o + 6 + f * 3][1] - wr for f in range(1, 5)]
    tc, tn = rest_on(W(sp[little]))
    little_t = (tc + tn * GR.HOVER_PAD, tn, False, tc)
    tg = list(targets[:3]) + [little_t]
    base = np.array(A["fingers"], float)

    def hand_at(Rr, wrist, angs):
        fingers = [[wrist + Rr @ kn[f], None, None, None] for f in range(4)]
        return fingers, GR.authored(fig, s, wrist, fingers, angs)

    tb = [B[o + 6 + k] for k in range(3)]
    tls = [float(np.linalg.norm(b[2] - b[1])) for b in tb]

    def thumb_at(Rr, wrist, th):
        """The thumb at authored bends (deg): its metacarpal opened from the index's by `open`
        and turned out of the palm's plane by `turn`, then its two joints bent toward the palm;
        returns the chain [base, MCP, IP, tip] and its pad (on the rest)."""
        k0 = wrist + Rr @ (tb[0][1] - wr)
        index_m = Rr @ geo.nrm(B[o + 6 + 3][1] - wr)
        palm_n = geo.nrm(Rr @ hr.palm_normal(fig, s))
        rest_m = Rr @ geo.nrm(tb[0][2] - tb[0][1])
        rad = geo.nrm(rest_m - index_m * (rest_m @ index_m) - palm_n * (rest_m @ palm_n))
        op, tu, b1, b2 = np.radians(th)
        m = index_m * np.cos(op) + (rad * np.cos(tu) + palm_n * np.sin(tu)) * np.sin(op)
        wv = geo.nrm(palm_n - m * (m @ palm_n))
        u1 = np.cos(b1) * m + np.sin(b1) * wv
        u2 = np.cos(b1 + b2) * m + np.sin(b1 + b2) * wv
        ch = [k0, k0 + m * tls[0]]
        ch.append(ch[1] + u1 * tls[1])
        ch.append(ch[2] + u2 * tls[2])
        pad = ch[2] + u2 * tls[2] * 0.6
        return ch, pad

    a_f = np.radians(phi_f)
    Fr = np.stack([Wd(np.array([np.sin(a_f), 0.0, np.cos(a_f)])),
                   Wd(np.array([np.sin(a_f + sgn * np.pi / 2), 0.0, np.cos(a_f + sgn * np.pi / 2)])),
                   Wd(np.array([0.0, 1.0, 0.0]))], 1)     # columns: front, side, up (world)
    dm = np.zeros((4, 2))
    Rr, wrist = np.eye(3), np.zeros(3)
    for _ in range(4):
        angs = base.copy()
        angs[:, 0] += dm[:, 0]
        angs[:, 1] += dm[:, 1]
        angs[:, 2] += 0.4 * dm[:, 1]
        fingers0, (ch0, _, pads0, vols0, _) = hand_at(np.eye(3), np.zeros(3), angs)
        P, Q, w = [], [], []
        # the pads on their pearls set where the hand is; its authored ways, how it is turned
        P = [pads0[i] for i in range(3)]
        Q = [tg[i][0] for i in range(3)]
        mid0 = (ch0[1][0] + ch0[2][0]) / 2.0
        U = [geo.nrm(mid0), geo.nrm(ch0[0][0] - ch0[3][0])]
        V = [geo.nrm(Fr @ np.asarray(A["fwd"], float)), geo.nrm(Fr @ np.asarray(A["line"], float))]
        Rr, wrist = _rigid(P, Q, [1.0] * 3, U=U, V=V, wd=[500.0, 500.0])
        # each finger's small give onto its pad's mark (the little finger, with no key, keeps
        # its authored curl)
        for f in range(3):
            bestf = None
            for a1 in np.arange(-AUTH_SLACK, AUTH_SLACK + 0.1, 2.0):
                for a2 in np.arange(-AUTH_SLACK, AUTH_SLACK + 0.1, 2.0):
                    an = angs.copy()
                    an[f, 0] = base[f, 0] + a1
                    an[f, 1] = base[f, 1] + a2
                    an[f, 2] = base[f, 2] + 0.4 * a2
                    _, (_, _, pads, _, _) = hand_at(Rr, wrist, an)
                    e = float(np.linalg.norm(pads[f] - tg[f][0])) + 0.002 * (a1 * a1 + a2 * a2) / AUTH_SLACK
                    if bestf is None or e < bestf[0]:
                        bestf = (e, a1, a2)
            dm[f] = bestf[1:]
    angs = base.copy()
    angs[:, 0] += dm[:, 0]
    angs[:, 1] += dm[:, 1]
    angs[:, 2] += 0.4 * dm[:, 1]
    fingers, (chains, angs_t, pads, vols, gaps) = hand_at(Rr, wrist, angs)
    thumb = [wrist, thumb_pole, None, thumb_tip]
    miss = [float(np.linalg.norm(pads[i] - tg[i][0])) for i in range(4)]
    laid = (chains, angs_t, miss, vols, pads, gaps, tg)
    for i, ch in enumerate(chains):
        fingers[i][1] = ch[1]
        fingers[i][3] = ch[3]
    F.CHAIN_OVER[s] = {i + 1: [p - ch[0] for p in ch] for i, ch in enumerate(chains)}
    tmiss = None
    if "thumb" in A:
        tch, tpad = thumb_at(Rr, wrist, A["thumb"])
        F.CHAIN_OVER[s][0] = [p - tch[0] for p in tch]
        tmiss = float(np.linalg.norm(tpad - thumb_tip))
    _, chs = F.finger_chain(fig, s, wrist, fingers, thumb)
    over = F.CHAIN_OVER.pop(s, None)
    terms = dict(pads=miss, gaps=[float(g) for g in gaps], angs=angs.tolist(),
                 thumb_miss=float(F.THUMB_MISS[s]) if tmiss is None else tmiss)
    LAST_HAND[s].update(chains=chains, pads=pads, targets=tg, wrist=wrist, thumb=chs[0], R=Rr, Fr=Fr, thumb_tip=thumb_tip,
                     hand_at=hand_at, thumb_at=thumb_at, over=over)
    best = (float(sum(m * m for m in miss[:3])),) + tuple(Rr.ravel()) + tuple(wrist) + tuple(dm.ravel())
    return best, laid, wrist, fingers, thumb, terms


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
    grips = {}
    for s, keys, sgn, little in ((0, lh_keys, +1, "touch_table"), (1, rh_keys, -1, "touch_EbC")):
        stack = {k: (y, ph) for k, y, ph, _ in I["stack"]}
        phi_f = stack[keys[1]][1] + sax.PEARL_OFF       # where this hand's pearls face
        ys = [stack[k][0] for k in keys]
        ymid = ys[1] - 0.6 * S
        r = sax.r_body(I, ymid)
        # the contacts (`grip.contacts`): each pad on its pearl, or just over it
        targets = GR.contacts(sp, keys, pressed, W, Wd, S)
        tips = [t[0] if t[0] is not None else W(sp[little]) for t in targets]
        poles = [p + Wd(n_at(phi_f)) * 5.0 for p in tips]
        thumb_tip = W(sp["thumb_L" if s == 0 else "thumb_R"])
        thumb_pole = W(axis(sp["thumb_L" if s == 0 else "thumb_R"][1] - 1.5)
                       + n_at(phi_f + sgn * 150) * (r + 5.0 * S))
        wr1, kn1 = F.rest_hand_lengths(fig, s)
        cpal = hr.frame(kn1[1] - kn1[4], (kn1[2] + kn1[3]) / 2 - wr1).T @ hr.palm_normal(fig, s)

        def place(kphi, koff, dy=0.0, rise=0.32, roll=0.0, wrap=0.18):
            phi_k = phi_f + sgn * kphi                     # the knuckles round the tube
            kmid = axis(ymid + dy * S) + n_at(phi_k) * (r + koff * S)
            # the metacarpals run round the tube toward the front (`wrap` below 0: in round it,
            # above: out from it), `rise` up along it
            tg = -sgn * np.array([np.cos(np.radians(phi_k)), 0.0, -np.sin(np.radians(phi_k))])
            fwd = geo.nrm(tg + n_at(phi_k) * wrap + np.array([0, rise, 0]))
            wrist = W(kmid - fwd * Lh)
            up_s = geo.nrm(np.array([0, 1.0, 0]) - fwd * fwd[1])
            up = Wd(hr.about(fwd, np.radians(roll)) @ up_s)     # the hand turned about its length
            fw = Wd(fwd)
            palm = cpal[0] * up + cpal[1] * fw + cpal[2] * np.cross(up, fw)
            fingers, thumb = F.hand_on(fig, s, wrist, up, palm, tips, poles, thumb_tip, thumb_pole)
            return wrist, fingers, thumb

        tube_axis = geo.nrm(Wd(np.array([0.0, 1.0, 0.0])))

        def rest_on(p):
            """The horn's body surface nearest `p` and its way out (world)."""
            q = R.T @ (p - t)
            d = geo.nrm(np.array([q[0], 0.0, q[2]]))
            return W(np.array([0.0, q[1], 0.0]) + d * sax.r_body(I, q[1])), Wd(d)

        def clear(p, m):
            """How far `p` is nearer the horn's body than `m` (its scale) — 0 when clear."""
            q = R.T @ (p - t)
            return max(0.0, sax.r_body(I, q[1]) + m * S - float(np.hypot(q[0], q[2])))

        # Contact first (the coordinator, 2026-12-19, pass 6): the hand is placed where every
        # finger reaches its contact with a real finger's bends on a key, the neighbours
        # together and the thumb on its rest or hook; if a contact is out of reach the hand
        # moves, not the finger (`grip.cost`).
        def fit(c):
            wrist, fingers, thumb = place(*c)
            e = GR.cost(fig, s, wrist, fingers, targets, clear, rest_on, axis=tube_axis)
            _, chs = F.finger_chain(fig, s, wrist, fingers, thumb)
            e += 400.0 * F.THUMB_MISS[s] ** 2             # the thumb on its rest or hook
            if s == 0:
                # the left thumb bent on its rest, not stretched straight up to it (it then
                # stands above the hand, seen from the player's left: photos 21, 26)
                th = chs[0]
                reach = np.linalg.norm(th[3] - th[0])
                tlen = sum(np.linalg.norm(th[k + 1] - th[k]) for k in range(3))
                e += 400.0 * max(0.0, reach - THUMB_BENT * tlen) ** 2
            return e
        ck = "|".join((who, inst, ",".join(k for k in keys if k in pressed), str(s), GRIP_VER[s]))
        authored = (who in LEFT_POSE and not os.environ.get("R51_LEFT_SEARCH")) if s == 0 else (
            who in RIGHT_POSE and bool(os.environ.get("R51_RIGHT_AUTHORED")))
        if authored:
            args = (fig, s, who, targets, rest_on, sp, W, Wd, phi_f, thumb_tip, thumb_pole)
            kw = dict(little=little, sgn=sgn)
            best, laid, wrist, fingers, thumb, aterms = _left_authored(*args, **kw)
            LAST_HAND[s]["redo"] = lambda trial, args=args, kw=kw: _left_authored(*args, trial=trial, **kw)
            LAST_HAND[s]["clear"] = clear
            chains = laid[0]
            F.CHAIN_OVER[s] = dict(LAST_HAND[s]["over"])   # the fingers' and the thumb's chains
            for i, ch in enumerate(chains):
                fingers[i][1] = ch[1]
                fingers[i][3] = ch[3]
            xf = F.pose_fingers(fig, s, wrist, fingers, thumb)
            G0, H0 = pose.fk()
            sh = H0[F.side(s) + F.UP1]
            pole = sh + geo.rot((0, 1, 0), yaw_body) @ np.array(H["elbow_l" if s == 0 else "elbow_r"], float)
            o_ = F.side(s)
            LAST_HAND[s].update(shoulder=sh, pole=pole, arm=(
                float(np.linalg.norm(pose.B[o_ + F.FO1][1] - pose.B[o_ + F.UP1][1])),
                float(np.linalg.norm(pose.B[o_ + F.HAND][1] - pose.B[o_ + F.FO1][1]))))
            F.pose_arm(pose, s, wrist, pole, xf)
            hands[s] = (wrist, [f[3] for f in fingers])
            F.finger_chain(fig, s, wrist, fingers, thumb)
            F.CHAIN_OVER.pop(s, None)
            grips[s] = (chains, laid[6], laid)
            placed[s] = tuple(best[1:]) + (float(best[0]), aterms["thumb_miss"], aterms)
            continue
        cached = _place_cache().get(ck)
        if cached is None and os.environ.get("R51_PLACE_CACHE") and os.path.exists(os.environ["R51_PLACE_CACHE"]):
            cached = json.load(open(os.environ["R51_PLACE_CACHE"])).get(ck)   # another run's
        cands = [] if cached is None else [tuple(cached)]
        for rise in ((-1.0, -0.4, 0.2, 0.6) if not cands else ()):
            for dy in (-2.0, 0.0, 2.0):
                for kphi in np.arange(10.0, 186.0, 25.0):       # to the tube's back (a wrap)
                    for koff in (2.0, 3.5, 5.0, 6.5):
                        for roll in ROLLS:
                            for wrap in (-0.4, 0.0, 0.3):
                                c = (kphi, koff, dy, rise, roll, wrap)
                                cands.append((fit(c),) + c)
        # then finer round the best few (a coordinate search)
        cands.sort(key=lambda c: c[0])
        steps = (5.0, 0.5, 0.5, 0.1, 7.5, 0.1)
        refined = []
        for c0 in (cands[:6] if cached is None else ()):
            c, e = list(c0[1:]), c0[0]
            for _ in range(4):
                for j, st in enumerate(steps):
                    for sg in (-1, 1):
                        tt = list(c)
                        tt[j] += sg * st
                        if j == 1 and tt[1] < 1.0:
                            continue
                        et = fit(tuple(tt))
                        if et < e:
                            c, e = tt, et
            refined.append((e,) + tuple(c))
        cands = sorted(refined + cands[:20], key=lambda c: c[0])
        best = cands[0]
        if cached is None:
            _place_cache_put(ck, [float(x) for x in best])
        wrist, fingers, thumb = place(*best[1:])
        laid = GR.lay(fig, s, wrist, fingers, targets, rest_on)
        chains = laid[0]
        F.CHAIN_OVER[s] = {i + 1: [p - ch[0] for p in ch] for i, ch in enumerate(chains)}
        for i, ch in enumerate(chains):
            fingers[i][1] = ch[1]
            fingers[i][3] = ch[3]
        xf = F.pose_fingers(fig, s, wrist, fingers, thumb)
        G0, H0 = pose.fk()
        sh = H0[F.side(s) + F.UP1]
        el = np.array(H["elbow_l"] if s == 0 else H["elbow_r"], float)
        pole = sh + geo.rot((0, 1, 0), yaw_body) @ el
        o_ = F.side(s)
        LAST_HAND[s].update(shoulder=sh, pole=pole, wrist=wrist, arm=(
            float(np.linalg.norm(pose.B[o_ + F.FO1][1] - pose.B[o_ + F.UP1][1])),
            float(np.linalg.norm(pose.B[o_ + F.HAND][1] - pose.B[o_ + F.FO1][1]))))
        F.pose_arm(pose, s, wrist, pole, xf)
        hands[s] = (wrist, [f[3] for f in fingers])
        F.finger_chain(fig, s, wrist, fingers, thumb)
        F.CHAIN_OVER.pop(s, None)
        grips[s] = (chains, laid[6], laid)
        terms = {}
        GR.cost(fig, s, wrist, fingers, targets, clear, rest_on, terms, axis=tube_axis)
        _, chs = F.finger_chain(fig, s, wrist, fingers, thumb)
        terms["thumb_reach"] = float(np.linalg.norm(chs[0][0] - thumb_tip))
        terms["thumb_len"] = float(sum(np.linalg.norm(chs[0][k + 1] - chs[0][k]) for k in range(3)))
        placed[s] = tuple(best[1:]) + (float(best[0]), F.THUMB_MISS[s], terms)

    G, Hh = pose.fk()
    P = F.skin(fig, G, Hh)
    # (pass 7: the pads are no longer pressed flat on their pearls; the tip stays round and
    # meets its pearl's face, the pearl hiding what little sinks in)
    domv = fig["ids"][np.arange(len(P)), fig["ws"].argmax(1)]
    contact = {s: GR.report(fig, s, P, grips[s][0], grips[s][1], S, grips[s][2]) for s in (0, 1)}
    # the crevices: each hand vertex shaded by what closes over it (its own fingers, the
    # palm, the horn under it; `cavity.py`), into its vertex colour
    sax_parts = [(q["pos"], q["tris"]) for q in scene.parts[n0:]]
    Nv = cavity.normals(P, fig["tris"])
    ao = np.ones(len(P))
    for s in (() if os.environ.get("R51_NO_AO") else (0, 1)):
        hv = np.where(fig["hand_v"] & np.isin(domv, F._hand_bones(s)))[0]
        ao[hv] = cavity.vertex_ao(P[hv], Nv[hv], [(P, fig["tris"])] + sax_parts)
    fig["ao"] = ao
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
               landmarks={s: F.landmarks(fig, G, Hh, s) + off for s in (0, 1)}, placed=placed, contact=contact)
    return pts
