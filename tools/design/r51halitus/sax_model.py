"""Round 51, Halitus's window: the alto and the tenor saxophone as a 3-D model, in cm.

The approved saxophone of `r51/design` (`tools/design/r51/sax.py`: gold lacquer, pearls to
the audience, neck and mouthpiece to the left, bell to the right), rebuilt so that it can be
FINGERED: every tone hole of the instrument, its cup, and the touch that moves it. Where each
part stands was measured on two front photographs (an alto and a tenor, F:/projects/cantus-refs,
not in the repository) as positions in a frontal plane; the shapes are ours. No photograph,
texture or mesh from anywhere is used.

The specs below are in the units of that measurement: (x right, y down), `k` units to the cm,
the body's axis from `ax0` to `ax1`. `build(inst, down)` returns [(element, material, mesh)];
`down` is the set of elements in their moved state: a cup that stands open, closed; one that
stands closed, open; a touch, pressed.
"""
import numpy as np

import geo
import plates

# ---- the two instruments -----------------------------------------------------------------
# cups: name: (x, y, radius cm, angle round the tube, deg: 0 to the audience, + to the bell)
ALTO = dict(
    name="alto", k=32.5, ax0=(395.0, 340.0), ax1=(461.5, 1845.0),
    top=286.0, r_top=1.19, r_bot=2.62, r_bow=2.80, bow_x=251.0, band_y=1806.0,
    bell_y=1400.0, r_bell=3.35, rim=(758.0, 1150.0, 2.6), rim_n=(0.46, 0.76, 0.46), R_rim=6.05,
    neck=((397, 286, 0), (393, 236, 0), (378, 178, -.1), (340, 128, -.2), (270, 100, -.4), (180, 76, -.6), (100, 56, -.8)),
    r_neck=(1.16, .70), mp=(7.9, 1.16), cork=2.1,
    cups=dict(
        hFs=(427, 408, .86, 27), pF=(446, 466, .84, 92), pE=(405, 503, .92, 2), pEb=(450, 556, .86, 92),
        pD=(452, 610, .80, 100), smC=(440, 655, .70, 24),
        B=(456, 742, 1.42, 32), bis=(463, 846, 1.30, 34), A=(464, 955, 1.42, 29), G=(474, 1056, 1.47, 33),
        Gs=(475, 1186, 1.58, 27), Fs=(474, 1311, 1.66, 22), F=(470, 1422, 1.70, 15),
        E=(482, 1577, 1.90, 17), D=(486, 1732, 2.10, 15), Eb=(392, 1880, 1.95, -88),
        sC=(361, 712, .85, -80), sBb=(361, 862, .95, -84),
    ),
    # on the bow and the bell: (x, y, radius, normal)
    bcups=dict(C=(502, 1962, 2.12, (-.10, -.30, .95)), Cs=(652, 1896, 2.12, (.02, -.12, .99)),
               lB=(618, 1722, 2.36, (-.42, .0, .91)), lBb=(612, 1532, 2.46, (-.42, .0, .91))),
    pearls=dict(t1=(480, 750, .66), tbis=(497, 800, .50), t2=(502, 856, .66), t3=(538, 911, .68),
                r1=(476, 1475, .64), r2=(478, 1585, .64), r3=(463, 1680, .66)),
    rods_x=(305, 318, 330), stack_x=(366, 384), low_x=(545, 560, 572),
    side=((312, 1326, 1.22), (319, 1399, 1.0), (323, 1466, 1.0)), side_w=.40,
    hf=(383, 1526), alt=(376, 1622), pinky=(352, 1760), table=(590, 1000),
    palm=((522, 706), (548, 800), (430, 0)), front=(458, 698), strapless=True, S=1.0,
    guard=((655, 1470), (655, 1790)), brace_y=1285.0,
)
TENOR = dict(
    name="tenor", k=21.5, ax0=(482.0, 280.0), ax1=(486.0, 1690.0),
    top=226.0, r_top=1.40, r_bot=3.22, r_bow=3.45, bow_x=191.0, band_y=1652.0,
    bell_y=1290.0, r_bell=3.95, rim=(757.0, 1012.0, 3.4), rim_n=(0.40, 0.78, 0.48), R_rim=7.45,
    neck=((480, 226, 0), (478, 176, 0), (466, 124, 0), (428, 92, -.1), (380, 92, -.2), (330, 122, -.4), (285, 150, -.5),
          (232, 164, -.6)),
    r_neck=(1.40, .80), mp=(8.9, 1.32), cork=2.2,
    cups=dict(
        hFs=(490, 305, .92, 22), pF=(513, 355, .92, 90), pE=(491, 400, .98, 22), pEb=(514, 450, .95, 92),
        pD=(516, 515, .88, 98), smC=(503, 583, 1.0, 26),
        B=(504, 680, 1.78, 24), bis=(503, 779, 1.55, 24), A=(503, 879, 1.66, 22), G=(502, 976, 1.86, 20),
        Gs=(501, 1083, 1.75, 18), Fs=(497, 1197, 2.0, 13), F=(491, 1307, 2.05, 7),
        E=(498, 1426, 2.12, 9), D=(489, 1571, 2.36, 3), Eb=(420, 1716, 2.25, -88),
        sC=(450, 640, 1.0, -80), sBb=(449, 800, 1.1, -84),
    ),
    bcups=dict(C=(506, 1778, 2.45, (-.10, -.32, .94)), Cs=(590, 1712, 2.35, (.0, -.12, .99)),
               lB=(576, 1532, 2.62, (-.42, .0, .91)), lBb=(580, 1352, 2.72, (-.42, .0, .91))),
    pearls=dict(t1=(527, 713, .74), tbis=(532, 747, .52), t2=(531, 786, .74), t3=(551, 824, .74),
                r1=(478, 1350, .74), r2=(477, 1429, .74), r3=(458, 1493, .76)),
    rods_x=(410, 419, 428), stack_x=(440, 452), low_x=(533, 545, 556),
    side=((380, 1252, 1.18), (380, 1305, 1.02), (381, 1357, 1.02)), side_w=.44,
    hf=(427, 1389), alt=(425, 1452), pinky=(394, 1537), table=(592, 868),
    palm=((561, 640), (585, 715), (430, 0)), front=(526, 660), strapless=True, S=1.18,
    guard=((580, 1318), (580, 1590)), brace_y=1165.0,
)

DOME = .095      # how much a cup's top rises, of its radius

TOUCHES = ("t1", "tbis", "t2", "t3", "tGs", "tCs", "tB", "tBb", "r1", "r2", "r3", "tEb", "tC",
           "palmD", "palmEb", "palmF", "sideE", "sideC", "sideBb")
CLOSED_AT_REST = ("hFs", "pF", "pE", "pEb", "pD", "Gs", "Eb", "Cs", "sC", "sBb", "oct1", "oct2")


class Frame:
    """The measurement's plane to centimetres: x right, y up, z to the audience; the body's
    axis at x = 0, its foot (the bow's centre height) at y = 0."""

    def __init__(self, I):
        self.I = I
        a, b = np.array(I["ax0"]), np.array(I["ax1"])
        self.o = b
        d = (a - b) / np.linalg.norm(a - b)
        self.up = d
        self.rt = np.array([-d[1], d[0]])

    def __call__(self, x, y, z=0.0):
        v = (np.array([x, y], float) - self.o)
        return np.array([v @ self.rt / self.I["k"], v @ self.up / self.I["k"], z])


def nrm(v):
    return geo.nrm(v)


def rbody(I, fr, y):
    top = fr(I["ax0"][0], I["top"])[1]
    t = np.clip((top - y) / top, 0, 1)
    return I["r_top"] + (I["r_bot"] - I["r_top"]) * t


def spline(ctrl, k):
    ctrl = np.asarray(ctrl, float)
    P = np.vstack([2 * ctrl[0] - ctrl[1], ctrl, 2 * ctrl[-1] - ctrl[-2]])
    out = []
    per = max(2, k // (len(ctrl) - 1))
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1:i + 3]
        for t in np.linspace(0, 1, per, endpoint=False):
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(ctrl[-1])
    return np.array(out)


def cup_mesh(c, n, r, h):
    """A key's cup: a turned skirt, a rounded shoulder and a barely domed top."""
    a = np.linspace(0, np.pi / 2, 9)
    f = min(.20, r * .16)
    prof = [(r * .93, -.02), (r, .02), (r, h - f)]
    prof += [(r - f + f * np.cos(t), h - f + f * np.sin(t)) for t in a[1:]]
    prof += [(r * q, h + r * DOME * (1 - q * q)) for q in np.linspace(.84, 0.004, 12)]
    return geo.lathe(prof, c, n, 72)


def chimney(c, n, r, h):
    return geo.lathe([(r, -1.2), (r, h - .05), (r - .03, h), (r - .10, h), (r - .13, h - .05), (r - .13, -1.0)], c, n, 56)


def needle(a, b, w0, w1, up, squash=.62):
    """A key's arm: a blade from the rod to a point on the cup, ridged along its length."""
    t = np.linspace(0, 1, 22)
    p = np.asarray(a)[None] * (1 - t[:, None]) + np.asarray(b)[None] * t[:, None]
    p = p + np.asarray(up)[None] * (np.sin(np.pi * t) * .10)[:, None]
    w = w0 + (w1 - w0) * t ** 1.4
    return geo.sweep(p, w, n=14, up=up, squash=squash, cap0=True, cap1=True)


def planar(m, k):
    """The nacre's own picture laid flat across a pearl, a different place of it on each."""
    p, t, n, _ = m
    return p, t, n, np.stack([p[:, 0] * .19 + .37 * k, p[:, 1] * .19 + .53 * k], 1)


class Build:
    def __init__(self, inst, down=()):
        self.I = ALTO if inst == "alto" else TENOR
        self.fr = Frame(self.I)
        self.down = set(down)
        self.out = []
        self.pts = {}
        self.S = self.I["S"]

    def add(self, mesh, mat="key", elem="body"):
        self.out.append((elem, mat, mesh))

    # -- small hardware
    def ball(self, p, r, elem="works"):
        self.add(geo.sphere(p, r, n=18), "key", elem)

    def rod(self, x, y0, y1, z, r=.155, posts=(), elem="works", x1=None):
        x1 = x if x1 is None else x1
        a, b = self.fr(x, y0, z), self.fr(x1, y1, z)
        S = self.S
        self.add(geo.sweep([a, b], r * S, n=20, cap0=True, cap1=True), "key", elem)
        for y in posts:
            t = (y - y0) / (y1 - y0)
            self.post(a + (b - a) * t, S=S, elem=elem)
        return a, b

    def post(self, p, S=1.0, elem="works", r=.30):
        self.ball(p, r * S, elem)
        ax = np.array([0, p[1], 0])
        d = nrm(p - ax)
        rb = rbody(self.I, self.fr, p[1])
        self.add(geo.sweep([ax + d * (rb - .1), p - d * r * .6 * S], .17 * S, n=16), "key", elem)
        self.add(geo.lathe([(.42 * S, 0), (.42 * S, .06), (.24 * S, .16), (.19 * S, .5)], ax + d * (rb - .03), d, 28),
                 "key", elem)

    def sleeve(self, a, b, y0, y1, r=.215, elem="works"):
        """A key's hinge tube on a rod between two heights, with its two collars."""
        t0, t1 = (y0 - a[1]) / (b[1] - a[1]), (y1 - a[1]) / (b[1] - a[1])
        p, q = a + (b - a) * t0, a + (b - a) * t1
        S = self.S
        self.add(geo.sweep([p, q], r * S, n=20, cap0=True, cap1=True), "key", elem)
        for e, s in ((p, 1), (q, -1)):
            d = nrm(q - p) * s
            self.add(geo.sweep([e, e + d * .10], (r + .05) * S, n=22, cap0=True, cap1=True), "key", elem)

    # -- a cup on the body
    def body_cup(self, name, x, y, r, phi, hinge):
        I, fr = self.I, self.fr
        yc = fr(x, y)[1]
        rb = rbody(I, fr, yc)
        a = np.radians(phi)
        n = np.array([np.sin(a), 0, np.cos(a)])
        base = np.array([0, yc, 0]) + n * rb
        self.hole(name, base, n, r, hinge, h=.42 * self.S)

    def hole(self, name, base, n, r, hinge, h=.45, arm=True):
        S = self.S
        rest_closed = name in CLOSED_AT_REST
        closed = rest_closed != (name in self.down)
        self.add(chimney(base, n, r * .90, h), "body", "body")
        hinge = np.asarray(hinge, float)
        lift = 0.0 if closed else (.46 if r > 1.2 else .34) * S
        # open, the cup swings about its hinge: its far edge higher
        hd = hinge - base
        hd = hd - n * (hd @ n)
        L = max(np.linalg.norm(hd), r)
        hd = nrm(hd)
        ang = np.degrees(np.arctan2(lift, L))
        R = geo.rot(np.cross(n, -hd), -ang) if not closed else np.eye(3)
        nn = R @ n
        c = base + n * (h + .10 * S + lift)
        # where it stands at rest, whatever it does now: the guards are set over that place
        up = 0.0 if rest_closed else (.46 if r > 1.2 else .34) * S
        n0 = n if rest_closed else geo.rot(np.cross(n, -hd), -np.degrees(np.arctan2(up, L))) @ n
        self.pts["rest_" + name] = base + n * (h + .10 * S + up) + n0 * (.40 if r > 1.2 else .30) * S
        self.pts["rest_n_" + name] = n0
        elem = name
        self.add(geo.lathe([(.01, -.10), (r * .9, -.10), (r * .965, -.07), (r * .97, .10)], c, nn, 56), "pad", elem)
        H = (.40 if r > 1.2 else .30) * S
        self.add(cup_mesh(c, nn, r, H), "key", elem)
        self.pts["cup_" + name] = c + nn * H
        self.pts["n_" + name] = nn
        if arm:
            top = c + nn * (H + r * DOME + .02)
            edge = c + hd * r + nn * (H * .75)
            h0 = hinge + 0 * n
            tip = top - hd * r * .28
            self.add(needle(h0, edge + nn * .12, .17 * S, .16 * S, nn), "key", elem)
            self.add(needle(edge + nn * .11, tip, .165 * S, .012, nn), "key", elem)
        return c, nn


    def pearl(self, name, x, y, r, z, hinge, elem=None, n=None):
        """A mother-of-pearl touch in its brass bezel, on an arm to the rod."""
        S = self.S
        p = self.fr(x, y, z)
        n = nrm(np.array([.20, .03, 1.0])) if n is None else nrm(n)
        if name in self.down:
            p = p - n * .40 * S
        rr = r
        self.add(geo.lathe([(rr * .55, -.34), (rr + .05, -.24), (rr + .09, -.10), (rr + .09, .06), (rr + .05, .10), (rr - .01, .09), (rr - .02, 0)],
                           p, n, 56), "key", name)
        dome = [(rr * q, .055 + .07 * (1 - q * q)) for q in np.linspace(1, .004, 12)]
        self.add(planar(geo.lathe(dome, p, n, 56), len(self.pts)), "pearl", name)
        if hinge is not None:
            self.add(needle(np.asarray(hinge, float), p - n * .22, .17 * S, .13 * S, n, .8), "key", name)
        self.pts[name] = p + n * .12
        self.pts["n_" + name] = n
        return p

    def plate(self, name, outline, frame, th=.16, holes=(), mat="key", bulge=0.0, elem=None):
        """A cut plate with rounded edges in its own frame (origin, e1, e2)."""
        for m in plates.plate(outline, frame, th, holes, bulge):
            self.add(planar(m, len(self.pts)) if mat == "pearl" else m, mat, elem or name)
