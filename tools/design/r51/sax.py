"""Round 51 design: the alto and the tenor saxophone as a 3-D model in cm.

The instrument's own frame: y up the body, the U of the bow in the x-y plane, the bell at +x,
the pearl keys facing +z, the mouthpiece pointing to -x. Dimensions are a Yamaha-class
student/pro alto's and tenor's, measured from published drawings and photographs to the
centimetre (a sheet's accuracy, not a maker's).

`build(inst, pressed, finish)` returns the meshes with their material names and the points a
player's fingers and mouth go to.
"""
import numpy as np

import geo

# The two instruments: lengths in cm, radii outer.
ALTO = dict(
    name="alto", top=56.0, bot=10.0, r_top=1.35, r_bot=2.95, bow_c=5.35, r_bow=3.25,
    bell_top=27.0, r_bell_tube=(3.4, 4.05), bell_flare=((11.3, 31.0, 4.5), (11.9, 34.0, 5.2), (12.6, 36.4, 6.3)),
    rim=0.36, bell_tilt=(16.0, 9.0),
    neck=((0, 0), (0, 3.2), (0, 7.4), (-3.4, 11.2), (-9.4, 11.6), (-14.8, 9.6)), r_neck=(1.25, 0.72),
    mp_len=8.2, mp_r=1.32, scale=1.0,
    # the keys: name, y along the body, angle round it (deg; 0 = the pearls' side, +90 = the
    # bell's side, -90 = the player's side), cup radius
    stack=(("B", 46.2, 6, 1.02), ("A", 42.2, 6, 1.12), ("G", 37.7, 6, 1.22),
           ("F", 29.6, 8, 1.42), ("E", 25.6, 8, 1.52), ("D", 21.6, 8, 1.62)),
    side=(("Fp", 51.0, -80, 0.7), ("C2", 49.0, -125, 0.85), ("Gs", 38.8, -78, 1.05),
          ("C", 16.4, 52, 2.0), ("Eb", 19.2, 112, 1.85), ("Cs", 14.0, -70, 1.85),
          ("Bis", 44.3, 4, 0.0)),
    extra=((48.6, 62, 0.72), (45.4, 74, 0.8), (40.6, 70, 0.92), (33.6, 42, 1.3), (31.4, 74, 1.12),
           (27.6, 58, 1.32), (23.4, 76, 1.42), (35.4, -42, 1.12), (19.0, -38, 1.6), (53.2, -60, 0.6)),
)
TENOR = dict(ALTO)
TENOR.update(
    name="tenor", top=72.0, bot=13.0, r_top=1.62, r_bot=3.75, bow_c=6.9, r_bow=4.2,
    bell_top=35.0, r_bell_tube=(4.4, 5.2), bell_flare=((14.6, 40.0, 5.8), (15.4, 44.0, 6.6), (16.3, 47.0, 7.7)),
    rim=0.42, bell_tilt=(14.0, 8.0),
    # the tenor's neck: up, a rise and the characteristic bend down to the cork
    neck=((0, 0), (0, 4.8), (-0.6, 10.6), (-4.2, 15.6), (-10.6, 16.8), (-16.8, 15.2), (-20.8, 13.2)),
    r_neck=(1.52, 0.86), mp_len=9.6, mp_r=1.55, scale=1.28,
    stack=(("B", 59.6, 6, 1.25), ("A", 54.4, 6, 1.38), ("G", 48.6, 6, 1.5),
           ("F", 38.2, 8, 1.75), ("E", 33.0, 8, 1.88), ("D", 27.8, 8, 2.0)),
    side=(("Fp", 65.8, -80, 0.85), ("C2", 63.2, -125, 1.05), ("Gs", 50.0, -78, 1.3),
          ("C", 21.0, 52, 2.5), ("Eb", 24.7, 112, 2.3), ("Cs", 18.0, -70, 2.3),
          ("Bis", 57.2, 4, 0.0)),
    extra=tuple((13.0 + (y - 10.0) * 59.0 / 46.0, p, r * 1.24) for y, p, r in ALTO["extra"]),
)


def r_body(I, y):
    t = np.clip((I["top"] - y) / (I["top"] - I["bot"]), 0, 1)
    return I["r_top"] + (I["r_bot"] - I["r_top"]) * t


def surface(I, y, phi, lift=0.0):
    """A point on the body's surface at height y, angle phi (deg), and its outward normal."""
    r = r_body(I, y) + lift
    a = np.radians(phi)
    n = np.array([np.sin(a), 0.0, np.cos(a)])
    return np.array([0.0, y, 0.0]) + n * r, n


def body_path(I):
    """The bore's centre line from the neck's socket down, round the bow and up the bell,
    with the outer radius along it."""
    pts, rad = [], []
    ys = np.linspace(I["top"], I["bot"], 60)
    for y in ys:
        pts.append((0, y, 0))
        rad.append(r_body(I, y))
    c = I["bow_c"]
    for a in np.linspace(0, np.pi, 40)[1:]:
        pts.append((c - c * np.cos(a), I["bot"] - c * np.sin(a) * 1.05, 0))
        rad.append(I["r_bot"] + (I["r_bow"] - I["r_bot"]) * np.sin(a / 2) ** 0.6)
    x2 = 2 * c
    r0, r1 = I["r_bell_tube"]
    for y in np.linspace(I["bot"], I["bell_top"], 24)[1:]:
        t = (y - I["bot"]) / (I["bell_top"] - I["bot"])
        pts.append((x2 + 0.5 * t * t, y, 0))
        rad.append(I["r_bow"] + (r1 - I["r_bow"]) * t if t > 0 else r0)
    return np.array(pts, float), np.array(rad, float)


def build(inst="alto", pressed=(), finish="oro", detail=1.0, octave=False):
    I = ALTO if inst == "alto" else TENOR
    S = I["scale"]
    out = []          # (mesh, material)
    pts = {}          # named points: touches, mouth tip, thumbs
    nseg = int(40 * detail)

    # --- the body, the bow and the bell tube: one swept tube
    path, rad = body_path(I)
    path, _ = geo.resample(path, 0.6)
    # radius re-sampled along the new points by nearest original index
    src, _ = body_path(I)
    d = np.linalg.norm(path[:, None, :] - src[None, :, :], axis=2)
    rad = rad[np.argmin(d, axis=1)]
    rad = np.convolve(np.pad(rad, 3, mode="edge"), np.ones(7) / 7, mode="valid")
    body_pts, body_rad = path, rad

    # --- the bell's flare: from the bell tube's top to the rim, tilted out and forward
    x2 = 2 * I["bow_c"] + 0.5
    r1 = I["r_bell_tube"][1]
    ctrl = [(x2, I["bell_top"], 0.0)] + [(x, y, 0.0) for x, y, _ in I["bell_flare"]]
    flare = geo.bezier(ctrl, 30)
    radii_ctrl = [r1] + [r for _, _, r in I["bell_flare"]]
    tt = np.linspace(0, 1, 30)
    # an exponential horn: slow, then quickly open at the end
    fr = r1 + (radii_ctrl[-1] - r1) * (np.exp(3.2 * tt) - 1) / (np.exp(3.2) - 1)
    tilt_x, tilt_z = I["bell_tilt"]
    # lean the flare's upper part forward (+z) a little
    flare[:, 2] += np.sin(np.radians(tilt_z)) * (flare[:, 1] - I["bell_top"]) * tt
    allp = np.vstack([body_pts[:-1], flare])
    allr = np.concatenate([body_rad[:-1], fr])
    # ease the joint between the bell tube and the flare
    j = len(body_pts) - 1
    allr[j - 4:j + 4] = np.linspace(allr[j - 4], allr[j + 4], 8)
    out.append((geo.sweep(allp, allr, n=nseg + 8, up=(0, 0, 1)), "brass"))
    # the rolled rim
    end = flare[-1]
    tan = geo.nrm(flare[-1] - flare[-3])
    rr = fr[-1] + I["rim"] * 0.6
    ring, _, _ = _ring_path(end, tan, rr, 64)
    out.append((geo.sweep(np.vstack([ring, ring[:1]]), I["rim"], n=12), "brass"))
    pts["bell"] = end
    pts["bell_dir"] = tan

    # --- the receiver ring at the top, the joints' bands
    for y, dr, h in ((I["top"] - 0.3, 0.28, 1.4), (I["bot"] + 0.4, 0.22, 1.2)):
        p = [(0, y + h / 2, 0), (0, y - h / 2, 0)]
        out.append((geo.sweep(p, r_body(I, y) + dr, n=nseg, cap0=True, cap1=True), "brass"))
    out.append((geo.sweep([(x2 - 0.2, I["bot"] + 0.6, 0), (x2 - 0.15, I["bot"] - 0.6, 0)],
                          I["r_bow"] + 0.22, n=nseg), "brass"))
    # the bow's guard (the plate under the bow)
    bc = I["bow_c"]
    gpath = [(bc + bc * 0.75 * np.cos(a), I["bot"] - bc * 1.05 * np.sin(a) - I["r_bow"] * 0.92, 0)
             for a in np.linspace(0.6, np.pi - 0.6, 16)]
    out.append((geo.sweep(gpath, 0.5 * S, n=10, squash=0.35, cap0=True, cap1=True), "brass"))

    # --- the brace between the body and the bell tube
    yb = I["bot"] + (I["bell_top"] - I["bot"]) * 0.55
    a_ = surface(I, yb, 90)[0]
    b_ = np.array([x2 - r1 * 0.95, yb + 1.0, 0])
    out.append((geo.sweep([a_, (a_ + b_) / 2 + np.array([0, 0.8, 0]), b_], 0.28 * S, n=10), "brass"))

    # --- the neck: up, the bend, to the cork
    nk = np.array([(0.0, y, x) for x, y in I["neck"]])
    nk[:, 1] += I["top"]
    neck = geo.bezier(nk, 50) if len(nk) <= 4 else _spline(nk, 60)
    nr = np.linspace(I["r_neck"][0], I["r_neck"][1], len(neck))
    out.append((geo.sweep(neck, nr, n=nseg - 8, up=(0, 0, 1)), "brass"))
    tn = geo.nrm(neck[-1] - neck[-4])
    # the cork, then the mouthpiece over it
    cork0 = neck[-1]
    cork = np.array([cork0 - tn * 0.4, cork0 + tn * 2.2])
    out.append((geo.sweep(cork, I["r_neck"][1] + 0.12, n=24, cap1=True), "cork"))
    mp0 = cork0 - tn * 0.2
    # the octave key's lever along the neck's top, its pad near the cork, its ring at the base
    up_n = np.cross(tn, (0, 0, 1))
    up_n = -up_n if up_n[1] < 0 else up_n
    k = int(len(neck) * 0.78)
    pad_c = neck[k] + _up(neck, k) * (nr[k] + 0.35)
    lever = np.array([neck[6] + _up(neck, 6) * (nr[6] + 0.5), neck[k // 2] + _up(neck, k // 2) * (nr[k // 2] + 0.55), pad_c])
    out.append((geo.sweep(geo.bezier(lever, 16), 0.13 * S, n=8), "brass"))
    out.append((_cup(pad_c, _up(neck, k), 0.52 * S, 0.32 * S), "brass"))
    out.append((geo.sweep([neck[3] - _tan(neck, 3) * 0.5, neck[3] + _tan(neck, 3) * 0.5], nr[3] + 0.18, n=32), "brass"))

    # --- the mouthpiece (black hard rubber), its ligature and the reed
    mp_len, mpr = I["mp_len"], I["mp_r"]
    # the mouthpiece points along tn, its table (the reed's side) faces down
    down = -_up_vec(tn)
    axisp = np.array([mp0 + tn * s for s in np.linspace(0, mp_len, 24)])
    u = np.linspace(0, 1, 24)
    mrad = mpr * (1 - 0.16 * u) * np.where(u > 0.78, np.sqrt(np.clip((1.02 - u) / 0.24, 0.05, 1)), 1)
    squash = 1 - 0.42 * np.clip((u - 0.45) / 0.55, 0, 1)
    # the beak slopes: shift the axis toward the table near the tip
    axisp = axisp + down[None, :] * (mpr * 0.35 * np.clip((u - 0.45) / 0.55, 0, 1))[:, None]
    m = geo.sweep(axisp, mrad, n=36, up=down, squash=squash, cap0=False, cap1=True)
    out.append((m, "rubber"))
    tip = axisp[-1] + tn * 0.15
    pts["mouth"] = tip
    pts["mouth_dir"] = tn
    pts["mouth_down"] = down
    # the reed under the table
    rp = np.array([mp0 + tn * (mp_len * 0.18) + down * (mpr * 0.86), tip + down * 0.18 - tn * 0.25])
    reed = geo.sweep(rp, mpr * 0.62, n=16, up=down, squash=0.12, cap0=True, cap1=True)
    out.append((reed, "reed"))
    # the ligature: two bands and its screws
    for s in (0.24, 0.40):
        c = mp0 + tn * (mp_len * s) + down * (mpr * 0.12)
        band = geo.sweep([c - tn * 0.32, c + tn * 0.32], mpr * (1 - 0.16 * s) * 1.06 + 0.12, n=36)
        out.append((band, "nickel"))
    sc = mp0 + tn * (mp_len * 0.32) - down * (mpr * 1.12)
    out.append((geo.sweep([sc - tn * 1.6, sc + tn * 1.6], 0.16 * S, n=10, cap0=True, cap1=True), "nickel"))

    # --- the keys
    rod_main = 34.0          # the angle of the main stack's rod
    for name, y, phi, rc in I["stack"]:
        closed = name in pressed
        cup_c, n_out = _tone_hole(out, I, y, phi, rc, closed, hinge_phi=rod_main)
        top = cup_c + n_out * (0.42 * S)
        # the pearl on its cup
        pr = 0.62 * S
        ptop = top + n_out * 0.12
        out.append((geo.sweep([top - n_out * 0.05, ptop + n_out * 0.15], pr + 0.1, n=28, cap1=True), "brass"))
        out.append((geo.sphere(ptop + n_out * 0.12, pr, n=10, scale=(1, 1, 1)), "pearl"))
        pts["touch_" + name] = ptop + n_out * (0.12 + pr * 0.55)
        pts["n_" + name] = n_out
        # the arm from the cup to the rod
        rodp = surface(I, y, rod_main, lift=0.95 * S)[0]
        out.append((geo.sweep([cup_c + n_out * 0.25, rodp], 0.16 * S, n=8), "brass"))
    # the bis key's small pearl between B and A
    nm, yb_, phb, _ = [s for s in I["side"] if s[0] == "Bis"][0]
    bp, bn = surface(I, yb_, phb, lift=0.85 * S)
    out.append((geo.sphere(bp + bn * 0.2, 0.36 * S, n=8), "pearl"))
    out.append((geo.sweep([bp - bn * 0.1, surface(I, yb_, rod_main, lift=0.95 * S)[0]], 0.12 * S, n=6), "brass"))
    pts["touch_Bis"] = bp + bn * 0.45
    # the side and back pads
    for name, y, phi, rc in I["side"]:
        if rc <= 0:
            continue
        closed = name in pressed if name not in ("C", "Eb") else name in pressed
        # the low C and Eb and the G# stand closed until pressed open; the others open
        if name in ("Gs", "Cs", "Eb"):
            closed = not (name in pressed)
        _tone_hole(out, I, y, phi, rc, closed, hinge_phi=phi + (40 if phi < 0 else -40))
    for y, phi, rc in I["extra"]:
        _tone_hole(out, I, y, phi, rc, True, hinge_phi=phi - 30)
    # the main rods along the body, on their posts
    for phi, y0, y1 in ((rod_main, I["stack"][-1][1] - 2.5, I["stack"][0][1] + 2.5),
                        (-58, I["side"][5][1] - 1, I["side"][2][1] + 3),
                        (96, I["stack"][-1][1] - 4, I["stack"][0][1] + 3)):
        a = surface(I, y0, phi, lift=0.95 * S)[0]
        b = surface(I, y1, phi, lift=0.95 * S)[0]
        out.append((geo.sweep([a, b], 0.21 * S, n=12, cap0=True, cap1=True), "brass"))
        for y in (y0 + 0.5, (y0 + y1) / 2, y1 - 0.5):
            p, n_ = surface(I, y, phi)
            out.append((geo.sweep([p - n_ * 0.1, p + n_ * 0.95 * S], 0.28 * S, n=10, cap1=True), "brass"))
    # the left hand's palm keys and the front F (flat touches)
    for i, (y, phi) in enumerate(((I["stack"][0][1] + 5.6, -100), (I["stack"][0][1] + 3.6, -112),
                                  (I["stack"][0][1] + 1.6, -96))):
        p, n_ = surface(I, y, phi, lift=1.0 * S)
        out.append((geo.sweep([p - np.array([0, 0.8, 0]), p + np.array([0, 0.8, 0])], 0.55 * S, n=16,
                              up=n_, squash=0.3, cap0=True, cap1=True), "brass"))
    # the side keys for the right hand (three spatulas toward the bell)
    for y in (I["stack"][3][1] + 3.5, I["stack"][4][1] + 1.0, I["stack"][5][1] + 3.0):
        p, n_ = surface(I, y, 78, lift=0.95 * S)
        out.append((geo.sweep([p - np.array([0, 1.0, 0]), p + np.array([0, 1.0, 0])], 0.5 * S, n=16,
                              up=n_, squash=0.32, cap0=True, cap1=True), "brass"))
    # the left pinky's table (G#, C#, B, Bb) and the right pinky's Eb/C spatulas
    yt = I["stack"][2][1] - 2.6
    for i, (dy, dph) in enumerate(((0.9, 0), (-0.9, 0), (0.9, -16), (-0.9, -16))):
        p, n_ = surface(I, yt + dy, -52 + dph, lift=1.05 * S)
        out.append((geo.sweep([p - np.array([0, 0.75, 0]), p + np.array([0, 0.75, 0])], 0.48 * S, n=14,
                              up=n_, squash=0.35, cap0=True, cap1=True), "brass"))
    pts["touch_table"] = surface(I, yt, -60, lift=1.4 * S)[0]
    yr = I["stack"][5][1] - 3.6
    for dy in (0.9, -0.9):
        p, n_ = surface(I, yr + dy, 30, lift=1.05 * S)
        out.append((geo.sweep([p - np.array([0, 0.75, 0]), p + np.array([0, 0.75, 0])], 0.5 * S, n=14,
                              up=n_, squash=0.35, cap0=True, cap1=True), "brass"))
    pts["touch_EbC"] = surface(I, yr, 30, lift=1.5 * S)[0]
    # the low B and Bb on the bell tube, their rod down the body, their guard
    for yy, rr in ((I["bot"] + (I["bell_top"] - I["bot"]) * 0.65, 2.1), (I["bot"] + (I["bell_top"] - I["bot"]) * 0.32, 2.2)):
        c = np.array([x2 + 0.25, yy, 0])
        n_ = geo.nrm(np.array([0.0, 0, -1.0]) + np.array([-0.35, 0, 0]))
        rb = I["r_bow"] + (r1 - I["r_bow"]) * (yy - I["bot"]) / (I["bell_top"] - I["bot"])
        cc = c + n_ * (rb + 0.3)
        out.append((_cup(cc, n_, rr * S, 0.55 * S), "brass"))
        out.append((geo.sweep([cc - n_ * 0.25, cc - n_ * 0.6], rr * S * 0.98, n=24), "pad"))
    # key guards: wire arcs over the low C and Eb
    for name in ("C", "Eb"):
        nm_, y, phi, rc = [s for s in I["side"] if s[0] == name][0]
        p, n_ = surface(I, y, phi, lift=1.4 * S)
        tang = np.array([np.cos(np.radians(phi)), 0, -np.sin(np.radians(phi))])
        arc = [surface(I, y + rc * 1.3 * np.cos(a), phi + 32 * np.sin(a) * (1 if phi > 0 else -1), lift=(1.5 + 0.6 * np.sin(a)) * S)[0]
               for a in np.linspace(0.2, np.pi - 0.2, 14)]
        out.append((geo.sweep(arc, 0.11 * S, n=6), "brass"))
        for e in (arc[0], arc[-1]):
            out.append((geo.sweep([e, e - n_ * 1.2], 0.1 * S, n=6), "brass"))
    # the thumb rest (left), the octave thumb key, the thumb hook (right), the strap ring
    yl = I["stack"][0][1] + 1.4
    p, n_ = surface(I, yl, 180, lift=0.15)
    out.append((geo.sweep([p, p + n_ * 0.55 * S], 0.85 * S, n=24, cap1=True), "rubber"))
    pts["thumb_L"] = p + n_ * 0.9 * S
    p2, n2 = surface(I, yl + 2.2, 175, lift=0.7 * S)
    out.append((geo.sweep([p2 - np.array([0, 0.6, 0]), p2 + np.array([0, 0.9, 0])], 0.42 * S, n=12,
                          up=n2, squash=0.4, cap0=True, cap1=True), "brass"))
    yr2 = I["stack"][4][1] + 0.5
    p, n_ = surface(I, yr2, 180, lift=0.05)
    hook = [p, p + n_ * 0.9 * S, p + n_ * 1.25 * S + np.array([0, -0.6, 0]) * S,
            p + n_ * 1.0 * S + np.array([0, -1.3, 0]) * S]
    out.append((geo.sweep(geo.bezier(hook, 14), 0.3 * S, n=10, squash=0.55, cap0=True, cap1=True), "brass"))
    pts["thumb_R"] = p + n_ * 0.75 * S + np.array([0, -0.9, 0]) * S
    ys_ = (I["stack"][2][1] + I["stack"][3][1]) / 2 + 1.5
    p, n_ = surface(I, ys_, 178, lift=0.1)
    ring, _, _ = _ring_path(p + n_ * 0.75, np.array([1.0, 0, 0]), 0.6 * S, 20)
    out.append((geo.sweep(np.vstack([ring, ring[:1]]), 0.1 * S, n=6), "brass"))
    pts["strap"] = p + n_ * 0.75
    pts["top"] = np.array([0, I["top"], 0])
    pts["bow"] = np.array([I["bow_c"], I["bot"] - I["bow_c"], 0])
    # The model was laid out with the bell at +x; a real saxophone, its pearls toward the
    # viewer and its thumbs behind, has the bell on the viewer's left: mirror x.
    out = [((_mx(p), t[:, ::-1], _mx(n), uv), m) for (p, t, n, uv), m in out]
    pts = {k: _mx(v) for k, v in pts.items()}
    return out, pts, I


def _mx(a):
    a = np.array(a, float)
    a[..., 0] = -a[..., 0]
    return a


# ----------------------------------------------------------------------------------------


def _ring_path(c, axis, r, n):
    ref = np.array([0, 1.0, 0]) if abs(axis[1]) < 0.9 else np.array([1.0, 0, 0])
    e1 = geo.nrm(ref - axis * (ref @ axis))
    e2 = np.cross(axis, e1)
    a = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return c + r * (np.cos(a)[:, None] * e1 + np.sin(a)[:, None] * e2), e1, e2


def _spline(ctrl, k):
    """Catmull-Rom through the control points."""
    P = np.vstack([ctrl[:1], ctrl, ctrl[-1:]])
    out = []
    per = max(2, k // (len(ctrl) - 1))
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, per, endpoint=False):
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(ctrl[-1])
    return np.array(out)


def _tan(path, i):
    i = min(max(i, 1), len(path) - 2)
    return geo.nrm(path[i + 1] - path[i - 1])


def _up_vec(t):
    u = np.array([0, 1.0, 0]) - t * t[1]
    return geo.nrm(u) if np.linalg.norm(u) > 1e-4 else np.array([1.0, 0, 0])


def _up(path, i):
    return _up_vec(_tan(path, i))


def _cup(c, n, r, h):
    """A key's cup: a shallow cylinder with a domed top."""
    p1 = geo.sweep([c - n * h * 0.5, c + n * h * 0.5], r, n=28, cap1=False)
    dome = geo.lathe([(r, 0), (r * 0.92, h * 0.25), (r * 0.6, h * 0.45), (0.01, h * 0.5)],
                     c + n * h * 0.5, n, 28)
    return geo.concat([p1, dome])


def _tone_hole(out, I, y, phi, rc, closed, hinge_phi):
    S = I["scale"]
    p, n = surface(I, y, phi)
    # the chimney
    out.append((geo.sweep([p - n * 0.3, p + n * 0.35 * S], rc * 0.92, n=28), "brass"))
    lift = 0.0 if closed else 0.55 * S
    # the open cup tilts about its hinge (toward the rod)
    cup_n = n
    if not closed:
        hinge_dir = np.array([0, 1.0, 0])
        cup_n = geo.rot(hinge_dir, -10 if hinge_phi > phi else 10) @ n
    cc = p + n * (0.35 * S + 0.25 * S + lift)
    out.append((_cup(cc, cup_n, rc * 1.08, 0.5 * S), "brass"))
    # the pad under the cup (seen when open)
    out.append((geo.sweep([cc - cup_n * 0.25 * S, cc - cup_n * 0.42 * S], rc * 1.0, n=24), "pad"))
    return cc, cup_n
