"""Round 51, Halitus: the picture as the app would put it together, at 2x (884 x 1052), from
the layers it would ship and nothing else:

1. the curtain, half size, stretched;
2. the instrument at rest;
3. for every key that has moved, its piece cut from the one picture with every key moved;
4. the breath, a ribbon along the bore (a strip of triangles in the app);
5. the keywork again over the breath, so that the breath runs inside the tube;
6. the touches held, lit, and the holes the sound leaves by.

`still()` gives the composite with no light on it, to be compared with a true render of the
same fingering (`compare()`), `sizes()` writes the app's files and says how large they are.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402
from PIL import Image  # noqa: E402
from scipy import ndimage as nd  # noqa: E402

import fingering as fg  # noqa: E402
import tone  # noqa: E402

LAYERS = os.environ.get("HALITUS_LAYERS", ".")
PLACES = json.load(open(os.path.join(HERE, "places.json")))
ICE = np.array([206, 248, 250]) / 255          # its brightest
AIR = np.array([70, 208, 226]) / 255           # the breath
LIT = np.array([116, 240, 255]) / 255          # a touch that is held
BORE = np.array([5, 34, 42]) / 255             # the dark inside the tube
FIXED = {"body", "stand", "cork", "mouthpiece", "-"}
S = 2
_cache = {}


def layer(inst, state):
    k = (inst, state)
    if k not in _cache:
        z = np.load(os.path.join(LAYERS, f"{inst}-{state}.npz"))
        names = [q.split("|")[0] for q in z["keys"]] + ["-"]
        ids = sorted(set(names))
        lut = np.array([ids.index(n) for n in names])
        own = lut[np.where(z["own"] < 0, len(names) - 1, z["own"])]
        _cache[k] = (tone.rgba(z["im"].astype(np.float32)), own, ids)
    return _cache[k]


def owned(inst, state, elem):
    _, own, ids = layer(inst, state)
    return own == ids.index(elem) if elem in ids else np.zeros(own.shape, bool)


def piece(inst, elem):
    """Where the moved picture replaces the rest one when `elem` has moved: a soft mask."""
    k = (inst, "piece", elem)
    if k not in _cache:
        a, b = owned(inst, "rest", elem), owned(inst, "active", elem)
        if not (a | b).any():
            _cache[k] = None
            return None
        m = nd.binary_dilation(a | b, iterations=3)
        _, own, ids = layer(inst, "active")
        fixed = np.isin(own, [i for i, n in enumerate(ids) if n in FIXED or n == elem or n == "works" or n == "guard"])
        m &= fixed | a
        _cache[k] = nd.gaussian_filter(m.astype(np.float32), .8)
    return _cache[k]


def still(inst, down):
    base = layer(inst, "rest")[0].copy()
    act = layer(inst, "active")[0]
    pm = lambda q: np.dstack([q[..., :3] * q[..., 3:], q[..., 3]])
    out, A = pm(base), pm(act)
    for e in sorted(down):
        m = piece(inst, e)
        if m is not None:
            out = out * (1 - m[..., None]) + A * m[..., None]
    return out                       # premultiplied


def compare(inst, note):
    """The composite against a true render of the same fingering, over the instrument."""
    t = layer(inst, str(note))[0]
    t = np.dstack([t[..., :3] * t[..., 3:], t[..., 3]])
    q = still(inst, fg.of(inst, note)["down"])
    d = np.abs(t - q).max(-1)
    on = t[..., 3] > .5
    rest = still(inst, ())
    moved = np.abs(t - rest).max(-1)
    return dict(note=note, mean=float(d[on].mean() * 255), p99=float(np.percentile(d[on], 99) * 255),
                over32=float((d[on] > 32 / 255).mean() * 100), unmoved_over32=float((moved[on] > 32 / 255).mean() * 100))


def field(inst):
    """For each pixel near the bore: the way along it, and how far off its centre (0 ... 1)."""
    k = (inst, "field")
    if k not in _cache:
        from scipy.spatial import cKDTree
        B = np.array(PLACES[inst]["bore"])
        n = 1600
        t = np.linspace(0, len(B) - 1, n)
        q = np.stack([np.interp(t, np.arange(len(B)), B[:, i]) for i in range(4)], 1)
        T = cKDTree(q[:, :2] * S)
        H, W = 526 * S, 442 * S
        yy, xx = np.mgrid[0:H, 0:W]
        d, i = T.query(np.stack([xx.ravel() + .5, yy.ravel() + .5], 1), distance_upper_bound=80)
        ok = np.isfinite(d)
        s = np.zeros(d.shape)
        off = np.full(d.shape, 9.0)
        s[ok] = q[i[ok], 3]
        off[ok] = d[ok] / (q[i[ok], 2] * S)
        _cache[k] = s.reshape(H, W), off.reshape(H, W)
    return _cache[k]


def wave(inst, written, s, end):
    """The breath's pressure along the bore, 0 ... 1: a cone's standing wave that ends at the
    first open hole, one belly in the first register, two in the second (three in the palm
    keys' notes only for the mode; the player's ear knows them as the second register)."""
    x0 = PLACES[inst]["apex"]
    L = (end + x0) * 1.06
    n = 1 if written <= 73 else 2
    if written >= 86:
        n = 2
    r = s + x0
    k = n * np.pi / L
    # a cone's pressure falls as 1 / r on its way: drawn at a quarter power of it, or the
    # ribbon would be bright in the neck alone; where it swells and where it is still is true
    q = np.linspace(x0, end + x0, 400)
    p = np.abs(np.sin(k * (L - r))) / r ** .25
    p0 = np.abs(np.sin(k * (L - q))) / q ** .25
    return np.clip(p / p0.max(), 0, 1)


def end_of(inst, hole):
    return PLACES[inst]["bore"][-1][3] if hole == "bell" else PLACES[inst]["holes"][hole][2]


def leaves(hole, end, s):
    """Where the ribbon ends: about the open hole, or fading into the bell's mouth."""
    if hole == "bell":
        return np.clip((end * .985 - s) / (end * .09), 0, 1) ** 1.3
    return np.clip((end + 1.6 - s) / 3.2, 0, 1)


def breath(inst, written, hole, dyn, aire):
    """The ribbon's cover, 0 ... 1, at 2x."""
    s, off = field(inst)
    end = end_of(inst, hole)
    w = wave(inst, written, s, end) ** .8
    d = np.clip(dyn, 0, 4) / 4
    half = (.10 + .56 * w) * (.62 + .38 * d)
    q = (.30 + .70 * w) * np.exp(-(off / half) ** 2 * 1.1) * (.74 + .26 * d)
    q *= leaves(hole, end, s)                          # out by the open hole
    q *= np.clip(s / 2.2, 0, 1) ** .6
    return np.clip(q, 0, 1)


def grains(inst, hole, aire):
    """The breath's own noise: sparks along the bore, as many as Aire says."""
    if aire <= 0:
        return None
    rng = np.random.default_rng(11)
    B = np.array(PLACES[inst]["bore"])
    end = end_of(inst, hole)
    n = int(end * .34 * aire)
    s = rng.uniform(3, end - 1, n)
    at = [np.interp(s, B[:, 3], B[:, i]) for i in range(3)]
    j = np.interp(s, B[:, 3], np.arange(len(B)))
    dx, dy = np.interp(j, np.arange(len(B)), np.gradient(B[:, 0])), np.interp(j, np.arange(len(B)), np.gradient(B[:, 1]))
    k = np.hypot(dx, dy)
    o = rng.uniform(-.60, .60, n) * at[2]
    im = np.zeros((526 * S, 442 * S))
    x, y = (at[0] - dy / k * o) * S, (at[1] + dx / k * o) * S
    yy, xx = np.mgrid[-4:5, -4:5]
    for px, py, r in zip(x, y, rng.uniform(1.0, 1.9, n)):
        ix, iy = int(px), int(py)
        if 5 < ix < im.shape[1] - 5 and 5 < iy < im.shape[0] - 5:
            dot = np.clip(r + .5 - np.hypot(xx - px + ix, yy - py + iy), 0, 1)
            im[iy - 4:iy + 5, ix - 4:ix + 5] = np.maximum(im[iy - 4:iy + 5, ix - 4:ix + 5], dot)
    return im * .85


def halo(shape, x, y, r, a):
    yy, xx = np.mgrid[0:shape[0], 0:shape[1]]
    d = np.hypot(xx + .5 - x * S, yy + .5 - y * S) / (r * S)
    return a * np.clip(1 - d, 0, 1) ** 2


def curtain(inst, room):
    im = np.load(os.path.join(LAYERS, f"cur-{inst}-{room}.npy"))
    im = np.dstack([nd.gaussian_filter(im[..., i], .9) for i in range(4)])
    q = tone.rgba(im, ev=0.0)[..., :3]
    return np.asarray(Image.fromarray((q * 255 + .5).astype(np.uint8)).resize((884, 1052), Image.BICUBIC), float) / 255


def scene(inst, room, note=None, dyn=2.0, aire=0.0, marks=True):
    """The whole picture, 884 x 1052 rgb 0 ... 1."""
    out = curtain(inst, room)
    if note is None:
        q = still(inst, ())
        return out * (1 - q[..., 3:]) + q[..., :3]
    f = fg.of(inst, note)
    q = still(inst, f["down"])
    out = out * (1 - q[..., 3:]) + q[..., :3]
    # the keywork that stays in front of the breath
    K = np.load(os.path.join(LAYERS, f"cov-{inst}-rest.npy"))
    act = np.load(os.path.join(LAYERS, f"cov-{inst}-active.npy"))
    for e in sorted(f["down"]):
        m = piece(inst, e)
        if m is not None:
            K = K * (1 - m) + act * m
    on = ((1 - K) * (q[..., 3] > .3))[..., None]
    # the tube opened along the breath's way: the dark of the bore, then the breath in it
    s0, off = field(inst)
    end = end_of(inst, f["first"])
    way = leaves(f["first"], end, s0) * np.clip(s0 / 1.6, 0, 1) ** .5
    dark = (np.clip((.78 - off) / .14, 0, 1) * way * .90)[..., None] * on
    out = out * (1 - dark) + BORE * dark
    b = breath(inst, f["written"], f["first"], dyn, aire)[..., None] * on
    hot = np.clip(b * 1.9 - .80, 0, 1)
    col = AIR * (1 - hot) + ICE * hot
    out = out * (1 - b) + col * b
    g = grains(inst, f["first"], aire)
    if g is not None:
        g = g[..., None] * on
        out = out * (1 - g) + ICE * g
    # by which holes it leaves
    hx = PLACES[inst]["holes"]
    d = .55 + .45 * dyn / 4
    glow = np.zeros(out.shape[:2])
    if f["first"] == "bell":
        from PIL import ImageDraw
        lip = Image.new("L", (out.shape[1], out.shape[0]))
        ImageDraw.Draw(lip).polygon([(x * S, y * S) for x, y in PLACES[inst]["lip"]], fill=255)
        m = np.asarray(lip, float) / 255
        glow = nd.gaussian_filter(m, 7) * (.70 + .30 * dyn / 4)
    else:
        x, y, w0 = hx[f["first"]]
        glow = np.maximum(glow, halo(glow.shape, x, y, 38, 1.7 * d))
        for h, _ in fg.LADDER[:-1]:
            shut = (h in fg.CLOSED_AT_REST) != (h in f["moved"])
            if not shut and hx[h][2] > w0 + .5:
                glow = np.maximum(glow, halo(glow.shape, hx[h][0], hx[h][1], 26, .80 * d * np.exp(-(hx[h][2] - w0) / 20)))
        glow = np.clip(glow, 0, 1) * (1 - .88 * K)      # it slips out from under the cup, round its rim
    if f["first"] == "bell":
        # the mouth: the metal takes the breath's colour and keeps its own light and shade
        g = .92 * glow[..., None]
        v = np.clip(out @ np.array([.30, .55, .15]), 0, 1)[..., None]
        out = out * (1 - g) + np.clip(AIR * (.16 + .92 * v) + np.clip(v - .75, 0, 1) * .8, 0, 1) * g
        far = nd.gaussian_filter(m, 26)[..., None] * (1 - m[..., None]) * .30 * d
        out = 1 - (1 - out) * (1 - far * AIR)
    else:
        out = 1 - (1 - out) * (1 - glow[..., None] * AIR)
    if marks:
        for m in lit_faces(inst, f):
            far = nd.distance_transform_edt(~m)
            face = nd.gaussian_filter(m.astype(float), .6)[..., None]
            ring = (np.clip(far / 1.0, 0, 1) * np.clip(4.0 - far, 0, 1))[..., None]
            edge = (np.clip(far - 2.6, 0, 1) * np.clip(6.6 - far, 0, 1))[..., None] * .92
            soft = (np.exp(-(far / 9) ** 2) * .42)[..., None]
            out = 1 - (1 - out) * (1 - soft * AIR)
            out = out * (1 - edge) + BORE * .7 * edge       # a dark line parts it from the breath
            out = out * (1 - .90 * face) + LIT * .90 * face
            out = out * (1 - ring) + ICE * ring
    return np.clip(out, 0, 1)


def lit_faces(inst, f):
    """The places a finger is on: the pearl of a pearl key, the plate of the others; for the
    thumb, which is behind, the vent it opens."""
    z = np.load(os.path.join(LAYERS, f"{inst}-active.npz"))
    own, keys = z["own"], [str(k) for k in z["keys"]]
    for t in list(f["held"]) + ([next(o for o in ("oct1", "oct2") if o in f["moved"])] if f["octave"] else []):
        k = f"{t}|pearl" if f"{t}|pearl" in keys else None
        ids = [i for i, q in enumerate(keys) if (q == k if k else q.split("|")[0] == t)]
        m = np.isin(own, ids)
        if not k:                                       # the plate, not the arm it rides on
            m = nd.binary_opening(m, iterations=5) if t not in ("oct1", "oct2") else m
        if m.any():
            m = nd.binary_fill_holes(nd.binary_closing(m, iterations=3))
            yield nd.gaussian_filter(m.astype(float), 1.6) > .5


def shipped(q8, path):
    Image.fromarray(q8, "RGBA").save(path, optimize=True)
    return os.path.getsize(path)


def sizes(out):
    """The app's files: each instrument at rest, the pieces of the moved keys packed in a
    sheet, the curtains at half size. PNG, the only format the app reads."""
    tot = 0
    for inst in ("alto", "tenor"):
        r = layer(inst, "rest")[0]
        q = (np.dstack([r[..., :3] * (r[..., 3:] > 0), r[..., 3]]) * 255 + .5).astype(np.uint8)
        n = shipped(q, os.path.join(out, f"halitus-{inst}.png"))
        act = layer(inst, "active")[0]
        boxes = []
        for e in layer(inst, "active")[2]:
            if e in FIXED or e in ("works", "guard"):
                continue
            m = piece(inst, e)
            if m is None:
                continue
            ys, xs = np.nonzero(m > .01)
            y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
            t = act[y0:y1, x0:x1].copy()
            t[..., 3] *= m[y0:y1, x0:x1]
            t[..., :3] *= t[..., 3:] > 0
            boxes.append((e, t))
        boxes.sort(key=lambda v: -v[1].shape[0])
        W, x, y, row, at = 512, 0, 0, 0, []
        for e, t in boxes:
            h, w = t.shape[:2]
            if x + w > W:
                x, y, row = 0, y + row + 1, 0
            at.append((x, y, t))
            x, row = x + w + 1, max(row, h)
        sheet = np.zeros((y + row, W, 4))
        for x, y, t in at:
            sheet[y:y + t.shape[0], x:x + t.shape[1]] = t
        k = shipped((sheet * 255 + .5).astype(np.uint8), os.path.join(out, f"halitus-{inst}-keys.png"))
        c = 0
        for room in ("noche", "papel"):
            im = np.load(os.path.join(LAYERS, f"cur-{inst}-{room}.npy"))
            v = (tone.rgba(im)[..., :3] * 255 + .5).astype(np.uint8)
            p = os.path.join(out, f"halitus-{inst}-{room}.png")
            Image.fromarray(v).save(p, optimize=True)
            c += os.path.getsize(p)
        print(f"{inst}: at rest {n / 1024:.0f} KB, {len(boxes)} pieces in {sheet.shape[1]} x {sheet.shape[0]} {k / 1024:.0f} KB, two curtains {c / 1024:.0f} KB")
        tot += n + k + c
    print(f"together {tot / 1024:.0f} KB")


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "compare":
        for a in sys.argv[2:]:
            i, n = a.split(":")
            print(i, {k: round(v, 2) for k, v in compare(i, int(n)).items()})
    elif what == "sizes":
        sizes(sys.argv[2])
    else:
        inst, room, note, dyn, aire, out = sys.argv[1:7]
        im = scene(inst, room, None if note == "-" else int(note), float(dyn), float(aire))
        Image.fromarray((im * 255 + .5).astype(np.uint8)).save(out)
