"""Round 51, Halitus: the picture as the app would put it together, at 2x (884 x 1052), from
the files it would ship and nothing else:

1. the curtain, half size, stretched;
2. the instrument, its moved keys written into it from their sheet;
3. the breath: the bore's dark and the ribbon, a strip of triangles; its light at the holes;
4. the keywork over the breath: the same picture by the keywork's share of each pixel;
5. a mark on every touch held.

picture.py ship <folder>/ship        writes the files, and their places into places.json
picture.py compare alto:69 ...       the picture so made against a true render of the fingering
picture.py <inst> <room> <note|-> <dynamic> <aire> <out.png>
HALITUS_LAYERS is the folder of the layers; the files are read from its `ship`.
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


def compare(inst, note):
    """The composite against a true render of the same fingering, over the instrument."""
    t = layer(inst, str(note))[0]
    t = np.dstack([t[..., :3] * t[..., 3:], t[..., 3]])
    q = app(inst).hold(fg.of(inst, note)["down"])[0]
    d = np.abs(t - q).max(-1)
    on = t[..., 3] > .5
    rest = app(inst).rest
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


def mix_in(out, col, a):
    """A flat colour painted over the picture with a cover, as the app's meshes are."""
    a = a[..., None] if a.ndim == 2 else a
    return out * (1 - a) + np.asarray(col) * a


def glow_in(out, a):
    """Light laid on: the breath's colour premultiplied, with only part of its cover (the one
    way to add light the app's painter has)."""
    return out * (1 - .55 * a[..., None]) + AIR * a[..., None]


class App:
    """One instrument as the app holds it: made from the files `ship` writes and the table in
    places.json, from nothing else. A change of fingering rewrites the places of the keys
    that moved (`TextureHandle::set_partial`); the breath runs between the two pictures."""

    def __init__(self, inst):
        d = os.path.join(LAYERS, "ship")
        im = lambda n: np.asarray(Image.open(os.path.join(d, n)), np.float32) / 255
        self.inst, self.at = inst, PLACES[inst]
        r = im(f"halitus-{inst}.png")
        self.rest = np.dstack([r[..., :3] * r[..., 3:], r[..., 3]])          # premultiplied
        self.cut = im(f"halitus-{inst}-cut.png")                             # the keywork's share
        self.keys = im(f"halitus-{inst}-keys.png")
        self.masks = im(f"halitus-{inst}-masks.png")[..., :2]                # moved, its keywork
        self.room = {}
        for q in ("noche", "papel"):
            c = Image.open(os.path.join(d, f"halitus-{inst}-{q}.png"))
            self.room[q] = np.asarray(c.resize((442 * S, 526 * S), Image.BICUBIC), float) / 255

    def hold(self, down):
        """(the picture, the keywork's share) with those elements moved."""
        q, k = self.rest.copy(), self.cut.copy()
        for e in sorted(down):
            if e not in self.at["sheet"]:
                continue
            sx, sy, w, h, x, y = self.at["sheet"][e]
            p = self.keys[sy:sy + h, sx:sx + w]
            m, c = np.moveaxis(self.masks[sy:sy + h, sx:sx + w], -1, 0)
            pm = np.dstack([p[..., :3] * p[..., 3:], p[..., 3]])
            t = (slice(y, y + h), slice(x, x + w))
            q[t] = q[t] * (1 - m[..., None]) + pm * m[..., None]
            k[t] = k[t] * (1 - m) + c * m
        return q, k


_apps = {}


def app(inst):
    if inst not in _apps:
        _apps[inst] = App(inst)
    return _apps[inst]


def capsule(shape, t):
    """The distance to a touch's mark: a pill between two points, less its radius (2x px)."""
    x0, y0, x1, y1, r = [v * S for v in t]
    yy, xx = np.mgrid[0:shape[0], 0:shape[1]] + .5
    dx, dy = x1 - x0, y1 - y0
    u = np.clip(((xx - x0) * dx + (yy - y0) * dy) / max(dx * dx + dy * dy, 1e-6), 0, 1)
    return np.hypot(xx - x0 - u * dx, yy - y0 - u * dy) - r


def scene(inst, room, note=None, dyn=2.0, aire=0.0, marks=True):
    """The whole picture, 884 x 1052 rgb 0 ... 1, painted in the app's order."""
    A = app(inst)
    out = A.room[room]
    f = fg.of(inst, note) if note is not None else dict(down=())
    q, K = A.hold(f["down"])
    out = out * (1 - q[..., 3:]) + q[..., :3]
    if note is None:
        return np.clip(out, 0, 1)
    first, d = f["first"], .55 + .45 * dyn / 4
    s0, off = field(inst)
    end = end_of(inst, first)
    inside = np.clip((.98 - off) / .10, 0, 1)
    # the tube opened along the breath's way: the dark of the bore, then the breath in it
    way = leaves(first, end, s0) * np.clip(s0 / 1.6, 0, 1) ** .5
    out = mix_in(out, BORE, np.clip((.78 - off) / .14, 0, 1) * way * .90)
    b = (breath(inst, f["written"], first, dyn, aire) * inside)[..., None]
    hot = np.clip(b * 1.9 - .80, 0, 1)
    out = out * (1 - b) + (AIR * (1 - hot) + ICE * hot) * b
    g = grains(inst, first, aire)
    if g is not None:
        out = mix_in(out, ICE, g)
    # where it leaves, under the cups: it slips out round their rims
    hx = PLACES[inst]["holes"]
    if first != "bell":
        x, y, w0 = hx[first]
        glow = halo(out.shape, x, y, 38, 1.3 * d)
        for h, _ in fg.LADDER[:-1]:
            shut = (h in fg.CLOSED_AT_REST) != (h in f["moved"])
            if not shut and hx[h][2] > w0 + .5:
                glow = np.maximum(glow, halo(out.shape, hx[h][0], hx[h][1], 26, .62 * d * np.exp(-(hx[h][2] - w0) / 20)))
        out = glow_in(out, np.clip(glow, 0, 1))
    # the keywork again, over the breath
    c = q[..., :3] / np.maximum(q[..., 3:], 1e-3)
    out = out * (1 - K[..., None]) + c * K[..., None]
    if first == "bell":
        # the mouth takes the breath's colour and keeps its own light and shade: a small
        # picture the app makes when it loads the instrument, faded in with the dynamic
        from PIL import ImageDraw
        lip = Image.new("L", (out.shape[1], out.shape[0]))
        ImageDraw.Draw(lip).polygon([(x * S, y * S) for x, y in PLACES[inst]["lip"]], fill=255)
        m = np.asarray(lip, float) / 255
        v = np.clip(out @ np.array([.30, .55, .15]), 0, 1)[..., None]
        lit = np.clip(AIR * (.16 + .92 * v) + np.clip(v - .75, 0, 1) * .8, 0, 1)
        out = mix_in(out, lit, .92 * nd.gaussian_filter(m, 7) * (.70 + .30 * dyn / 4))
        out = glow_in(out, nd.gaussian_filter(m, 26) * (1 - m) * .30 * d)
    if marks:
        T = PLACES[inst]["touches"]
        for t in list(f["held"]) + (["tOct"] if f["octave"] else []):
            k = capsule(out.shape[:2], T[t]) / S                # in points
            cover = lambda r: np.clip((r - k) * S + .5, 0, 1)
            out = glow_in(out, np.exp(-(np.clip(k, 0, None) / 4.5) ** 2) * .55)
            out = mix_in(out, BORE * .6, cover(1.5) * .95)      # a dark line parts it from the brass
            out = mix_in(out, [1, 1, 1], cover(.2))             # a white ring
            out = mix_in(out, LIT, cover(-1.2))
    return np.clip(out, 0, 1)


def faces_of(inst):
    """Where each touch's face is seen, from the picture with every key pressed."""
    z = np.load(os.path.join(LAYERS, f"{inst}-active.npz"))
    own, keys = z["own"], [str(k) for k in z["keys"]]
    for t in fg.TOUCHES:
        k = f"{t}|pearl"
        ids = [i for i, q in enumerate(keys) if (q == k if k in keys else q.split("|")[0] == t)]
        m = np.isin(own, ids)
        if k not in keys:                               # the plate, not the arm it rides on
            m = next(q for q in (nd.binary_opening(m, iterations=i) for i in (4, 3, 2, 1)) if q.sum() > 24)
        lab, n = nd.label(m)
        if n:
            yield t, lab == 1 + int(np.argmax(nd.sum(m, lab, range(1, n + 1))))
        else:
            print("not seen:", inst, t)


def touch_marks(inst):
    """A mark for each touch: a pill laid on its face, two points and a radius, in points; no
    two that a fingering holds together touch each other."""
    out = {}
    for t, m in faces_of(inst):
        ys, xs = np.nonzero(m)
        p = np.stack([xs + .5, ys + .5], 1) / S
        c = p.mean(0)
        w, v = np.linalg.eigh(np.cov((p - c).T))
        a = v[:, 1]
        L, h = 1.9 * np.sqrt(max(w[1], 0)), 1.9 * np.sqrt(max(w[0], 0))
        pearl = t in ("t1", "t2", "t3", "r1", "r2", "r3")
        r = 6.6 if pearl else float(np.clip(h + .4, 4.2, 5.6))
        L = 0 if pearl else max(L - r, 0)
        out[t] = [c[0] - a[0] * L, c[1] - a[1] * L, c[0] + a[0] * L, c[1] + a[1] * L, r]

    def near(p, q):
        """(the gap between two marks, the way from the first to the second)"""
        A, B = ([np.array(e[:2]) + (np.array(e[2:4]) - e[:2]) * u for u in np.linspace(0, 1, 12)] for e in (p, q))
        k, v = min(((np.hypot(*(j - i)), tuple(j - i)) for i in A for j in B), key=lambda e: e[0])
        return k - p[4] - q[4], np.array(v) / max(k, 1e-6)
    gap = lambda p, q: near(p, q)[0]
    a, b = fg.RANGE[inst]
    pairs = set()
    for n in range(a, b + 1):
        f = fg.of(inst, n)
        h = sorted(set(f["held"]) | ({"tOct"} if f["octave"] else set()))
        pairs |= {(i, j) for i in h for j in h if i < j}
    six = ("t1", "t2", "t3", "r1", "r2", "r3")          # the pearls alike, as large as they can be
    r = min([6.6] + [(gap(out[i], out[j]) + 13.2 - 1.2) / 2 for i, j in pairs if i in six and j in six])
    for t in six:
        out[t][4] = r
    was = {t: list(v) for t, v in out.items()}
    for _ in range(80):                                 # the others give way: aside, then smaller
        for i, j in sorted(pairs):
            k, v = near(out[i], out[j])
            if k >= 1.2:
                continue
            for t, w in ((i, -v), (j, v)):
                if t in six:
                    continue
                e = [q + d * .25 for q, d in zip(out[t][:4], (w[0], w[1], w[0], w[1]))]
                if np.hypot(e[0] - was[t][0], e[1] - was[t][1]) < 3.6:
                    out[t][:4] = e
                elif out[t][4] > 3.9:
                    out[t][4] *= .98
                else:
                    c = [(e[0] + e[2]) / 2, (e[1] + e[3]) / 2] * 2
                    out[t][:4] = [m + (q - m) * .9 for q, m in zip(out[t][:4], c)]
    low = min((round(float(gap(out[i], out[j])), 1), i, j) for i, j in pairs)
    print(inst, "pearls' marks", round(2 * r, 1), "pt; the closest two held together", low)
    return {t: [round(float(q), 1) for q in v] for t, v in out.items()}


def png(q8, path, mode):
    Image.fromarray(q8, mode).save(path, optimize=True)
    return os.path.getsize(path)


def ship(out):
    """The app's files. For each instrument: the picture at rest; the keywork's share of each
    pixel (grey: the cut that lets the breath run behind the keys); the moved keys packed in a
    sheet; that sheet's two masks (red: where the key is replaced, green: the keywork's
    share there); the two curtains at half size. PNG, the only format the app reads. The
    sheet's places and the touches' marks go into places.json."""
    os.makedirs(out, exist_ok=True)
    u8 = lambda q: (np.clip(q, 0, 1) * 255 + .5).astype(np.uint8)
    tot = 0
    for inst in ("alto", "tenor"):
        size = {}
        r = layer(inst, "rest")[0]
        save = lambda n, q, mode: size.__setitem__(n, png(q, os.path.join(out, f"halitus-{inst}{n}.png"), mode))
        save("", u8(np.dstack([r[..., :3] * (r[..., 3:] > 0), r[..., 3]])), "RGBA")
        cov = {s: np.minimum(np.load(os.path.join(LAYERS, f"cov-{inst}-{s}.npy")), layer(inst, s)[0][..., 3]) for s in ("rest", "active")}
        save("-cut", u8(cov["rest"]), "L")
        act = layer(inst, "active")[0]
        boxes = []
        for e in layer(inst, "active")[2]:
            m = None if e in FIXED or e in ("works", "guard") else piece(inst, e)
            if m is None:
                continue
            ys, xs = np.nonzero(m > .01)
            t = (slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1))
            c = act[t].copy()
            c[..., :3] *= (c[..., 3:] > 0) & (m[t] > .004)[..., None]
            c[..., 3] *= m[t] > .004
            boxes.append((e, c, np.dstack([m[t], cov["active"][t] * (m[t] > .004), 0 * m[t]]), int(xs.min()), int(ys.min())))
        boxes.sort(key=lambda v: -v[1].shape[0])
        W, x, y, row, sheet = 512, 0, 0, 0, {}
        for e, c, _, px, py in boxes:
            h, w = c.shape[:2]
            if x + w > W:
                x, y, row = 0, y + row + 1, 0
            sheet[e] = [x, y, w, h, px, py]
            x, row = x + w + 1, max(row, h)
        K, M = np.zeros((y + row, W, 4)), np.zeros((y + row, W, 3))
        for e, c, m, _, _ in boxes:
            x, y, w, h = sheet[e][:4]
            K[y:y + h, x:x + w], M[y:y + h, x:x + w] = c, m
        save("-keys", u8(K), "RGBA")
        save("-masks", u8(M), "RGB")
        for room in ("noche", "papel"):
            save("-" + room, u8(tone.rgba(np.load(os.path.join(LAYERS, f"cur-{inst}-{room}.npy")))[..., :3]), "RGB")
        PLACES[inst]["sheet"] = sheet
        PLACES[inst]["touches"] = touch_marks(inst)
        n = sum(size.values())
        print(f"{inst}:", ", ".join(f"{k or 'rest'} {v / 1024:.0f}" for k, v in size.items()), f"KB; {len(sheet)} pieces in {K.shape[1]} x {K.shape[0]}; {n / 1024:.0f} KB")
        tot += n
    json.dump(PLACES, open(os.path.join(HERE, "places.json"), "w"))
    print(f"together {tot / 1024:.0f} KB; the cut (cut + masks) is in it; places.json {os.path.getsize(os.path.join(HERE, 'places.json')) / 1024:.0f} KB")


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "compare":
        for a in sys.argv[2:]:
            i, n = a.split(":")
            print(i, {k: round(v, 2) for k, v in compare(i, int(n)).items()})
    elif what == "ship":
        ship(sys.argv[2])
    else:
        inst, room, note, dyn, aire, out = sys.argv[1:7]
        im = scene(inst, room, None if note == "-" else int(note), float(dyn), float(aire))
        Image.fromarray((im * 255 + .5).astype(np.uint8)).save(out)
