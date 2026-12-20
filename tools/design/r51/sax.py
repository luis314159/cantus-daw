"""Round 51 design: the alto and the tenor saxophone as a 3-D model in cm.

The instrument's own frame: y up the body, the U of the bow in the x-y plane, the bell at +x,
the pearl keys facing +z. The neck rises and bends over to the side away from the bell (-x)
and back (-z), NECK_BACK degrees out of the bow's plane: seen from the pearls with the bell on
the right, the mouthpiece points left, as in every catalogue photo (05, 09, 16, 17); the
player's left hand comes from the bell's side, the right from the neck's. Dimensions are a Yamaha-class
student/pro alto's and tenor's, measured from published drawings and photographs to the
centimetre (a sheet's accuracy, not a maker's).

`build(inst, pressed, finish)` returns the meshes with their material names and the points a
player's fingers and mouth go to.
"""
import numpy as np

import geo

# The two instruments: lengths in cm, radii outer.
ALTO = dict(
    name="alto", top=56.0, bot=10.0, r_top=1.22, r_bot=3.25, bow_c=5.1, r_bow=3.45,
    bell_top=20.5, r_bell_tube=(3.6, 4.15), bell_flare=((10.7, 23.8, 4.4), (11.2, 26.2, 4.9), (11.8, 28.0, 5.7)),
    rim=0.38, bell_tilt=(16.0, 30.0),
    # the alto's neck: (way out from the body, height); its mouthpiece rising about 15 degrees
    # from square to the body (photo 05)
    neck=((0, 0), (0, 3.0), (-0.3, 7.0), (-2.6, 10.4), (-7.4, 11.8), (-14.0, 13.6)), r_neck=(1.25, 0.72),
    mp_len=8.2, mp_r=1.32, scale=1.0,
    # the keys: name, y along the body, angle round it (deg; 0 = the pearls' side, +90 = the
    # bell's side, -90 = the player's side), cup radius
    stack=(("B", 46.2, -8, 1.02), ("A", 42.2, -8, 1.12), ("G", 37.7, -8, 1.22),
           ("F", 29.6, -22, 1.42), ("E", 25.6, -22, 1.52), ("D", 21.6, -22, 1.62)),
    side=(("Fp", 51.0, -80, 0.7), ("C2", 49.0, -125, 0.85), ("Gs", 38.8, 62, 1.05),
          ("C", 16.4, 52, 2.0), ("Eb", 19.2, 112, 1.85), ("Cs", 14.0, 70, 1.85),
          ("Bis", 44.3, 18, 0.0)),
    extra=((48.6, 62, 0.72), (45.4, 74, 0.8), (40.6, 70, 0.92), (33.6, 42, 1.3), (31.4, 74, 1.12),
           (27.6, 58, 1.32), (23.4, 76, 1.42), (35.4, -42, 1.12), (19.0, -38, 1.6), (53.2, -60, 0.6),
           (50.0, -110, 0.8), (42.0, -140, 0.9), (30.5, -120, 1.2), (24.0, -100, 1.5), (36.5, 100, 1.0),
           (21.0, 95, 1.6), (45.0, 128, 0.85), (13.6, 130, 1.9)),
)
TENOR = dict(ALTO)
TENOR.update(
    name="tenor", top=72.0, bot=13.0, r_top=1.5, r_bot=4.1, bow_c=6.5, r_bow=4.4,
    bell_top=26.5, r_bell_tube=(4.6, 5.3), bell_flare=((13.7, 30.6, 5.6), (14.3, 33.6, 6.2), (15.0, 35.8, 7.0)),
    rim=0.44, bell_tilt=(14.0, 28.0),
    # the tenor's neck: straight up, the arc over, its hump, then the S that flattens into
    # the cork (photos 16, 17)
    neck=((0, 0), (0, 4.6), (-0.6, 8.8), (-2.9, 11.6), (-6.7, 12.8), (-10.7, 12.0), (-14.3, 10.1),
          (-17.7, 9.1), (-21.2, 8.9)),
    r_neck=(1.52, 0.86), mp_len=9.6, mp_r=1.55, scale=1.28,
    stack=(("B", 59.6, -8, 1.25), ("A", 54.4, -8, 1.38), ("G", 48.6, -8, 1.5),
           ("F", 38.2, -22, 1.75), ("E", 33.0, -22, 1.88), ("D", 27.8, -22, 2.0)),
    side=(("Fp", 65.8, -80, 0.85), ("C2", 63.2, -125, 1.05), ("Gs", 50.0, 62, 1.3),
          ("C", 21.0, 52, 2.5), ("Eb", 24.7, 112, 2.3), ("Cs", 18.0, 70, 2.3),
          ("Bis", 57.2, 18, 0.0)),
    extra=tuple((13.0 + (y - 10.0) * 59.0 / 46.0, p, r * 1.24) for y, p, r in ALTO["extra"]),
    # the pearls from the middle key's (along the body, sideways toward the bell; cm),
    # measured on photo 16 (a Yamaha tenor from the front, `PEARLS` below)
    pearls={"B": (3.1, 0.0), "A": (0.0, 0.0), "G": (-1.6, 0.85),
            "F": (3.4, 0.0), "E": (0.0, 0.0), "D": (-2.8, -0.85)},
    pearl_d=1.4,
    thumb_rest=3.4,           # the thumb rest above the B pearl (cm; the alto's 3.0 by B-A)
    guard_big=True,
)


NECK_BACK = 42.0      # the neck's turn out of the bow's plane, toward -z (deg)
PEARL_OFF = 26.0      # the pearls sit this far round from their cups, toward the bell
# PEARLS: where each pearl sits from its hand's middle one (A, E): (along the body, sideways
# toward the bell; cm). Measured on the front photos of an alto (09, a Selmer) and a tenor
# (16, a Yamaha), each scaled by its body tube's diameter just under the neck socket (ours:
# alto 2.44 cm, tenor 3.0 cm), cross-checked against a 13 mm pearl (the two scales differ by
# 7-15 %; the mean is used). Alto: B 3.0 above A (106 px at 34.8 px/cm), the G pearl 1.6
# below A and 1.2 toward the bell (on its arm, right of the stack), F 3.0 above E, D 2.4
# below and 0.5 toward the player. Tenor (24 px/cm): 3.1, (-1.6, 0.85), 3.4, (-2.8, -0.85).
# The pearls themselves: 1.3-1.5 cm across on both. The hands of pass 7 reach them with
# arched fingers (pass 6 had drawn them together, 2.1-2.4 cm, so straight fingers fitted).
PEARLS = {"B": (2.85, 0.0), "A": (0.0, 0.0), "G": (-1.5, 1.15),
          "F": (2.95, 0.0), "E": (0.0, 0.0), "D": (-2.3, -0.5)}
PEARL_D = 1.3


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
    fr = r1 + (radii_ctrl[-1] - r1) * (np.exp(3.0 * tt) - 1) / (np.exp(3.0) - 1)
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
    cb, sb = np.cos(np.radians(NECK_BACK)), np.sin(np.radians(NECK_BACK))
    nk = np.array([(x * cb, y, x * sb) for x, y in I["neck"]])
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
    rod_main = -62.0         # the angle of the main stack's rod (the neck's side, photo 16)
    mids = {k: I["stack"][1][1] for k in ("B", "A", "G")}
    mids.update({k: I["stack"][4][1] for k in ("F", "E", "D")})
    PE = I.get("pearls", PEARLS)
    pearl_y = {name: mids[name] + PE[name][0] for name, y, _, _ in I["stack"]}
    for name, y, phi, rc in I["stack"]:
        closed = name in pressed
        cup_c, n_out = _tone_hole(out, I, y, phi, rc, closed, hinge_phi=rod_main)
        # the pearl on a short arm beside its cup, toward the bell's side (photos 09, 16),
        # where the photos put it from its hand's middle pearl (`PEARLS`)
        lift = (1.55 + (0.0 if closed else 0.5)) * S
        side_deg = np.degrees(PE[name][1] / (r_body(I, pearl_y[name]) + lift))
        pp, n_out = surface(I, pearl_y[name], phi + PEARL_OFF + side_deg, lift=lift)
        cup_top = cup_c + geo.nrm(cup_c - np.array([0, y, 0])) * 0.45 * S
        out.append((geo.sweep([cup_top, pp - n_out * 0.1], 0.2 * S, n=8, up=n_out, squash=0.5), "brass"))
        top = pp
        pr = 0.5 * I.get("pearl_d", PEARL_D)           # the white pearl (its brass rim round it)
        ptop = top + n_out * 0.10
        out.append((geo.sweep([top - n_out * 0.05, ptop + n_out * 0.06], pr + 0.13 * S, n=28, cap1=True), "brass"))
        out.append((_pearl(ptop + n_out * 0.04, n_out, pr), "pearl"))
        pts["touch_" + name] = ptop + n_out * 0.25
        pts["n_" + name] = n_out
        # the arm from the cup to the rod
        rodp = surface(I, y, rod_main, lift=0.95 * S)[0]
        out.append((geo.sweep([cup_c + n_out * 0.25, rodp], 0.16 * S, n=8), "brass"))
    # the bis key's small pearl between B and A
    nm, yb_, phb, _ = [s for s in I["side"] if s[0] == "Bis"][0]
    yb_ = (pearl_y["B"] + pearl_y["A"]) / 2       # between the B and A pearls
    bp, bn = surface(I, yb_, phb, lift=0.85 * S)
    out.append((geo.sweep([bp - bn * 0.05, bp + bn * 0.16], 0.36 * S, n=18, cap1=True), "brass"))
    out.append((_pearl(bp + bn * 0.14, bn, 0.27 * S), "pearl"))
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
    span = I["top"] - I["bot"]
    for phi, y0, y1, lift in ((rod_main, I["bot"] + 0.04 * span, I["stack"][0][1] + 2.5, 0.95),
                              (rod_main + 14, I["bot"] + 0.10 * span, I["stack"][2][1] + 1.0, 1.25),
                              (-58, I["bot"] + 0.06 * span, I["side"][2][1] + 3, 0.95),
                              (-36, I["stack"][-1][1] - 3, I["top"] - 3.0, 1.15),
                              (96, I["bot"] + 0.05 * span, I["stack"][0][1] + 3, 0.95),
                              (120, I["stack"][-1][1] - 2, I["stack"][1][1], 1.2)):
        ys = np.linspace(y0, y1, 24)
        rod = [surface(I, y, phi, lift=lift * S)[0] for y in ys]
        out.append((geo.sweep(rod, 0.23 * S, n=10, cap0=True, cap1=True), "brass"))
        for y in np.linspace(y0 + 0.5, y1 - 0.5, max(3, int((y1 - y0) / 7.5))):
            p, n_ = surface(I, y, phi)
            out.append((geo.sweep([p - n_ * 0.1, p + n_ * lift * S], 0.26 * S, n=10, cap1=True), "brass"))
            out.append((geo.sphere(p + n_ * lift * S, 0.3 * S, n=8), "brass"))
    # the left hand's palm keys and the front F (flat touches)
    for i, (y, phi) in enumerate(((I["stack"][0][1] + 5.6, 100), (I["stack"][0][1] + 3.6, 112),
                                  (I["stack"][0][1] + 1.6, 96))):
        p, n_ = surface(I, y, phi, lift=1.1 * S)
        out.append((geo.sweep([p - np.array([0, 1.1, 0]), p + np.array([0, 1.1, 0])], 0.72 * S, n=16,
                              up=n_, squash=0.28, cap0=True, cap1=True), "brass"))
        q, m_ = surface(I, y + 1.5, phi - 25)
        out.append((geo.sweep([p, q + m_ * 0.6 * S], 0.16 * S, n=8), "brass"))
    # the side keys for the right hand (three spatulas toward the bell)
    for y in (I["stack"][3][1] + 3.5, I["stack"][4][1] + 1.0, I["stack"][5][1] + 3.0):
        p, n_ = surface(I, y, -80, lift=0.95 * S)
        out.append((geo.sweep([p - np.array([0, 1.0, 0]), p + np.array([0, 1.0, 0])], 0.5 * S, n=16,
                              up=n_, squash=0.32, cap0=True, cap1=True), "brass"))
    # the left pinky's table (G#, C#, B, Bb) and the right pinky's Eb/C spatulas
    yt = I["stack"][2][1] - 2.6
    for i, (dy, dph) in enumerate(((0.9, 0), (-0.9, 0), (0.9, -16), (-0.9, -16))):
        p, n_ = surface(I, yt + dy, 48 + dph, lift=1.05 * S)
        out.append((geo.sweep([p - np.array([0, 0.75, 0]), p + np.array([0, 0.75, 0])], 0.48 * S, n=14,
                              up=n_, squash=0.35, cap0=True, cap1=True), "brass"))
    pts["touch_table"] = surface(I, yt, 40, lift=1.4 * S)[0]
    yr = I["stack"][5][1] - 3.6
    for dy in (0.9, -0.9):
        p, n_ = surface(I, yr + dy, -44, lift=1.05 * S)
        out.append((geo.sweep([p - np.array([0, 0.75, 0]), p + np.array([0, 0.75, 0])], 0.5 * S, n=14,
                              up=n_, squash=0.35, cap0=True, cap1=True), "brass"))
    pts["touch_EbC"] = surface(I, yr, -44, lift=1.5 * S)[0]
    # the low B and Bb on the bell tube, their rod down the body, their guard
    lowB = []
    for yy, rr in ((I["bot"] + (I["bell_top"] - I["bot"]) * 0.78, 2.2), (I["bot"] + (I["bell_top"] - I["bot"]) * 0.30, 2.3)):
        c = np.array([x2 + 0.25, yy, 0])
        n_ = geo.nrm(np.array([-0.55, 0, 1.0]))
        rb = I["r_bow"] + (r1 - I["r_bow"]) * (yy - I["bot"]) / (I["bell_top"] - I["bot"])
        cc = c + n_ * (rb + 0.3)
        out.append((geo.sweep([cc - n_ * 1.2, cc - n_ * 0.2], rr * S * 0.92, n=28), "brass"))
        out.append((_cup(cc, n_, rr * S * 1.08, 0.8 * S), "brass"))
        out.append((geo.sweep([cc - n_ * 0.35, cc - n_ * 0.55], rr * S, n=24), "pad"))
        lowB.append((cc, n_, rr * S))
    _guard(out, lowB, S, big=I.get("guard_big", False))
    # key guards: wire arcs over the low C and Eb
    lowC = []
    for name in ("C", "Eb"):
        nm_, y, phi, rc = [s for s in I["side"] if s[0] == name][0]
        p, n_ = surface(I, y, phi, lift=(0.95 + 0.4) * S)
        lowC.append((p, n_, rc * 1.08))
    _guard(out, lowC, S, big=I.get("guard_big", False))
    # the thumb rest (left), the octave thumb key, the thumb hook (right), the strap ring. The
    # rest sits behind, turned a little toward the bell's side, and ABOVE the B pearl (pass 8,
    # measured on photo 26, where the rest is seen beside the tube with the thumb's tip on it:
    # 3.4 +- 0.5 cm above the B pearl, the scale from the index and middle tips on B and A,
    # 3.0 cm apart; until pass 7 it sat 0.6 cm below B, so the thumb, too near, stood up):
    # the thumb, bent on it, lies diagonally behind the hand, its tip just under the octave key
    yl = pearl_y["B"] + I.get("thumb_rest", 3.0)
    p, n_ = surface(I, yl, 175, lift=0.15)
    out.append((geo.sweep([p, p + n_ * 0.55 * S], 0.85 * S, n=24, cap1=True), "rubber"))
    pts["thumb_L"] = p + n_ * 0.9 * S
    p2, n2 = surface(I, yl + 2.2, 188, lift=0.7 * S)
    out.append((geo.sweep([p2 - np.array([0, 0.6, 0]), p2 + np.array([0, 0.9, 0])], 0.42 * S, n=12,
                          up=n2, squash=0.4, cap0=True, cap1=True), "brass"))
    yr2 = I["stack"][4][1] + 0.5
    p, n_ = surface(I, yr2, -172, lift=0.05)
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
    dome = geo.lathe([(r, 0), (r * 0.95, h * 0.12), (r * 0.7, h * 0.22), (0.01, h * 0.26)],
                     c + n * h * 0.5, n, 28)
    return geo.concat([p1, dome])


def _pearl(c, n, r):
    """A mother-of-pearl disc, slightly domed, set flush in its bezel."""
    return geo.lathe([(r, 0.0), (r * 0.9, 0.07), (r * 0.55, 0.12), (0.01, 0.14)], c, n, 24)


def _guard(out, cups, S, big=False):
    """A key guard: a pierced plate on two feet, standing over the given cups (centre,
    outward normal, radius), as on every real saxophone's low keys."""
    cs = np.array([c for c, _, _ in cups])
    ns = np.array([n for _, n, _ in cups])
    n = geo.nrm(ns.mean(axis=0))
    rr = max(r for _, _, r in cups)
    off = 0.85 * S + (0.35 if big else 0.0)
    a, b = cs[0] + n * off, cs[-1] + n * off
    d = geo.nrm(b - a) if np.linalg.norm(b - a) > 1e-3 else np.array([0, 1.0, 0])
    a, b = a - d * rr * 1.05, b + d * rr * 1.05
    path = [a + (b - a) * t + n * 0.35 * S * np.sin(np.pi * t) for t in np.linspace(0, 1, 18)]
    w = rr * (1.05 if big else 0.95)
    out.append((geo.sweep(path, w, n=24, up=n, squash=0.09, cap0=True, cap1=True), "brass"))
    # the piercings: dark round openings over each cup, and the cups' own screws
    for c, nn, r in cups:
        h = c + n * (off + 0.35 * S + 0.12)
        out.append((geo.disc(h, n, r * 0.42, n=24), "rubber"))
        out.append((geo.sweep([h - n * 0.05, h + n * 0.05], r * 0.5, n=24), "brass"))
    for e in (a, b):
        out.append((geo.sweep([e, e - n * (off + 0.3)], 0.22 * S, n=10), "brass"))


def _tone_hole(out, I, y, phi, rc, closed, hinge_phi):
    S = I["scale"]
    p, n = surface(I, y, phi)
    # the chimney
    rc = rc * 1.12
    out.append((geo.sweep([p - n * 0.3, p + n * 0.45 * S], rc * 0.92, n=28), "brass"))
    lift = 0.0 if closed else 0.55 * S
    # the open cup tilts about its hinge (toward the rod)
    cup_n = n
    if not closed:
        hinge_dir = np.array([0, 1.0, 0])
        cup_n = geo.rot(hinge_dir, -10 if hinge_phi > phi else 10) @ n
    cc = p + n * (0.45 * S + 0.35 * S + lift)
    out.append((_cup(cc, cup_n, rc * 1.1, 0.72 * S), "brass"))
    # the pad under the cup (seen when open)
    out.append((geo.sweep([cc - cup_n * 0.25 * S, cc - cup_n * 0.42 * S], rc * 1.0, n=24), "pad"))
    hp, hn = surface(I, y, hinge_phi, lift=1.05 * S)
    if np.linalg.norm(hp - cc) > rc * 1.2:
        a0 = cc + cup_n * 0.2 * S + geo.nrm(hp - cc) * rc * 0.9
        out.append((geo.sweep([a0, (a0 + hp) / 2 + hn * 0.25 * S, hp], 0.2 * S, n=8, up=hn, squash=0.6), "brass"))
        out.append((geo.sweep([hp - np.array([0, rc * 0.9, 0]), hp + np.array([0, rc * 0.9, 0])], 0.24 * S, n=10,
                              cap0=True, cap1=True), "brass"))
    return cc, cup_n
