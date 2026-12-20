"""Round 51 design: materials, the light and the finishing of a render (numpy).

The light follows the scenes' own recipe (ADR 0126): a key light with its shadow, strip
lights that lacquer and brass reflect as long crisp streaks, a warm rim from behind, the
room's floor bouncing light back up. Brass is a metal under a clear lacquer: the gold comes
from the metal reflecting a blurred room, the white streaks from the lacquer's own sharp
reflection on top, stronger at a grazing angle.
"""
import numpy as np


def nrm(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ----------------------------------------------------------------------------------------
# Materials


class Mat:
    def __init__(self, kind, albedo=(0.5, 0.5, 0.5), rough=0.5, f0=0.04, coat=0.0,
                 coat_rough=0.03, sheen=0.0, sheen_col=(1, 1, 1), tex=None, alpha_tex=None,
                 emit=0.0, aniso=0.0, wrap=0.0, sss=(0.0, 0.0, 0.0), spec=1.0, iri=0.0, strips=True):
        self.kind = kind            # 'metal', 'diel', 'skin', 'cloth', 'emit'
        self.albedo = np.array(albedo, float)
        self.rough = rough
        self.f0 = np.array(f0 if np.ndim(f0) else (f0, f0, f0), float)
        self.coat = coat
        self.coat_rough = coat_rough
        self.sheen = sheen
        self.sheen_col = np.array(sheen_col, float)
        self.tex = tex              # (h,w,3) float 0..1, sampled by uv
        self.alpha_tex = alpha_tex  # (h,w) 0..1, alpha-tested
        self.emit = emit
        self.wrap = wrap
        self.sss = np.array(sss, float)
        self.spec = spec
        self.iri = iri
        self.strips = strips


# Linear-light colours (the sRGB values squared, about).
def lin(c):
    return tuple((np.array(c, float) / 255.0) ** 2.2)


FINISHES = {
    # The lacquers a saxophone is sold in (a user's choice, as Chorda's finishes).
    "oro": dict(f0=lin((255, 224, 140)), rough=0.085, coat=1.0, name="Laca oro"),
    "vintage": dict(f0=lin((226, 178, 104)), rough=0.16, coat=0.8, name="Laca vintage (ámbar)"),
    "plata": dict(f0=lin((232, 232, 236)), rough=0.10, coat=0.6, name="Plateado"),
    "negro": dict(f0=lin((70, 64, 58)), rough=0.12, coat=1.0, name="Níquel negro"),
    "cobre": dict(f0=lin((226, 150, 110)), rough=0.20, coat=0.9, name="Bronce fosforado"),
}


def brass(finish="oro"):
    f = FINISHES[finish]
    return Mat("metal", f0=f["f0"], rough=f["rough"], coat=f["coat"], coat_rough=0.025)


# ----------------------------------------------------------------------------------------
# The light: a set of directions and the room's environment.


class Light:
    def __init__(self, key_dir=(-0.45, 0.75, 0.55), key_col=(1.0, 0.93, 0.82), key=2.3,
                 fill_dir=(0.8, 0.25, 0.5), fill_col=(0.70, 0.78, 1.0), fill=0.35,
                 rim_dir=(0.55, 0.45, -0.75), rim_col=(1.0, 0.85, 0.62), rim=2.2,
                 sky=(0.05, 0.05, 0.062), ground=(0.11, 0.075, 0.045),
                 strips=None, mood="noche"):
        self.key_dir = nrm(np.array(key_dir, float))
        self.key_col = np.array(key_col) * key
        self.fill_dir = nrm(np.array(fill_dir, float))
        self.fill_col = np.array(fill_col) * fill
        self.rim_dir = nrm(np.array(rim_dir, float))
        self.rim_col = np.array(rim_col) * rim
        self.sky = np.array(sky)
        self.ground = np.array(ground)
        # Strip lights seen in reflections: (azimuth deg, elevation deg, half-width deg,
        # half-height deg, intensity, colour). Azimuth 0 = toward the camera's side (+z).
        self.strips = strips if strips is not None else [
            (-58, 12, 5, 32, 7.0, (1.0, 0.95, 0.86)),
            (64, 18, 4, 28, 4.0, (0.85, 0.9, 1.0)),
            (0, 72, 30, 9, 3.0, (1.0, 0.96, 0.9)),
            (170, 25, 6, 25, 3.5, (1.0, 0.82, 0.58)),
            (8, 8, 38, 22, 0.55, (1.0, 0.9, 0.75)),
            (-120, 30, 25, 20, 0.6, (1.0, 0.88, 0.7)),
        ]
        self.mood = mood

    def env(self, d, strips=True):
        """Radiance seen along unit directions d (...,3)."""
        y = d[..., 1:2]
        t = smooth(-0.25, 0.35, y)
        base = self.ground * (1 - t) + self.sky * t
        # The floor's pool of warm light under the key.
        pool = np.exp(-((y + 0.55) / 0.22) ** 2) * np.array([0.10, 0.07, 0.04])
        out = base + pool
        az = np.degrees(np.arctan2(d[..., 0], d[..., 2]))
        el = np.degrees(np.arcsin(np.clip(d[..., 1], -1, 1)))
        for a, e, hw, hh, k, col in (self.strips if strips else []):
            da = (az - a + 180) % 360 - 180
            m = smooth(hw + 1.5, hw - 0.5, np.abs(da)) * smooth(hh + 3, hh - 1, np.abs(el - e))
            out = out + m[..., None] * k * np.array(col)
        return out

    def irradiance(self, n):
        """Diffuse light from the room alone (no direct lights)."""
        y = n[..., 1:2]
        return (self.ground * (0.5 - 0.5 * y) + self.sky * (0.5 + 0.5 * y)) * 3.2 + 0.012


# ----------------------------------------------------------------------------------------
# Shading


def fresnel(f0, ndv):
    return f0 + (1 - f0) * (1 - ndv) ** 5


def ggx(n, v, l, rough):
    h = nrm(v + l)
    ndh = np.clip((n * h).sum(-1), 0, 1)
    a2 = np.maximum(rough, 0.03) ** 4
    d = a2 / (np.pi * (ndh ** 2 * (a2 - 1) + 1) ** 2)
    return d


def blurred_env(light, r, rough, k=10, seed=3, strips=True):
    """The environment along reflected rays, blurred by roughness (jittered taps)."""
    if np.isscalar(rough) and rough < 0.02:
        return light.env(r, strips)
    rng = np.random.default_rng(seed)
    acc = np.zeros(r.shape)
    rr = np.asarray(rough)
    sc = (rr if np.ndim(rr) else np.full(r.shape[:-1], rr))[..., None] * 0.9
    for i in range(k):
        j = rng.normal(size=3)
        j = j / np.linalg.norm(j) * (0.25 + 0.75 * (i + 0.5) / k)
        acc += light.env(nrm(r + sc * j), strips)
    return acc / k


def shade(P, N, V, mat, light, shadow, ao, albedo=None, ssky=None):
    """Colour (P,3) in linear light for pixels of one material. `shadow` (P,) 1 lit … 0,
    `ao` (P,) ambient occlusion, `albedo` (P,3) overrides the material's (textures)."""
    alb = mat.albedo[None, :] if albedo is None else albedo
    ndv = np.clip((N * V).sum(-1), 1e-3, 1)[:, None]
    R = nrm(2 * (N * V).sum(-1, keepdims=True) * N - V)
    L = light.key_dir[None, :]
    ndl = (N * L).sum(-1)[:, None]
    sh = shadow[:, None]
    spot = getattr(light, "spot", None)
    if spot is not None:
        c, r, floor_lvl = spot
        rel = P - np.asarray(c)[None, :]
        along = rel @ light.key_dir
        d = np.linalg.norm(rel - along[:, None] * light.key_dir[None, :], axis=1)
        sh = sh * (floor_lvl + (1 - floor_lvl) * smooth(r * 1.25, r * 0.55, d))[:, None]
    a = ao[:, None]
    fill = np.clip((N * light.fill_dir).sum(-1), 0, 1)[:, None] * light.fill_col
    rimd = np.clip((N * light.rim_dir).sum(-1), 0, 1)[:, None]
    if mat.kind == "emit":
        return alb * mat.emit
    if mat.kind == "metal":
        f0 = mat.f0[None, :] if albedo is None else mat.f0[None, :] * albedo
        F = fresnel(f0, ndv)
        env = blurred_env(light, R, mat.rough)
        spec_key = ggx(N, V, L, mat.rough)[:, None] * np.clip(ndl, 0, 1) * sh * light.key_col * 0.25
        spec_rim = ggx(N, V, light.rim_dir[None, :], mat.rough)[:, None] * rimd * light.rim_col * 0.2
        col = F * (env * (0.35 + 0.65 * a) + spec_key + spec_rim)
        if mat.coat > 0:
            Fc = fresnel(0.04, ndv) * mat.coat
            envc = light.env(R)
            ck = ggx(N, V, L, mat.coat_rough)[:, None] * np.clip(ndl, 0, 1) * sh * light.key_col * 0.04
            col = col * (1 - Fc) + Fc * envc * (0.5 + 0.5 * a) + ck * mat.coat
        return col
    # Dielectrics: diffuse + a specular layer.
    if mat.wrap > 0:
        w = mat.wrap
        dif_k = np.clip((ndl + w) / (1 + w), 0, 1)
        # light scattered under the skin reddens the terminator
        term = np.clip(1 - np.abs(ndl) * 2.2, 0, 1) * mat.sss[None, :]
        key = light.key_col * (dif_k * (sh * 0.85 + 0.15) + term * sh)
    else:
        key = light.key_col * np.clip(ndl, 0, 1) * sh
    amb = light.irradiance(N) * a
    dif = alb * (key + fill + amb + rimd * light.rim_col * 0.12)
    F = fresnel(mat.f0[None, :], ndv) * mat.spec
    spec = F * (blurred_env(light, R, mat.rough, k=6, strips=mat.strips) * a
                + ggx(N, V, L, mat.rough)[:, None] * np.clip(ndl, 0, 1) * sh * light.key_col * 0.25)
    col = dif * (1 - F) + spec
    if mat.sheen > 0:
        sheen = (1 - ndv) ** 3 * mat.sheen
        col = col + sheen * mat.sheen_col * (light.key_col * np.clip(ndl + 0.3, 0, 1) * sh * 0.25
                                             + light.rim_col * rimd * 0.6 + 0.04)
    if mat.iri > 0:
        # Mother-of-pearl: a soft shift of hue with the view angle.
        ph = (1 - ndv) * 9.0 + (P[:, 0:1] * 0.7)
        tint = 0.5 + 0.5 * np.concatenate([np.cos(ph), np.cos(ph - 2.1), np.cos(ph - 4.2)], 1)
        col = col * (1 - mat.iri) + col * tint * mat.iri * 1.6
    if mat.emit > 0:
        # a surface lit by lights of its own (a curtain under its washes): its texture glows
        col = col + alb * mat.emit
    return col


# ----------------------------------------------------------------------------------------
# Finishing


def box_blur(img, r, axis):
    if r < 1:
        return img
    c = np.cumsum(img, axis=axis, dtype=np.float64)
    n = img.shape[axis]
    pad_shape = list(img.shape)
    pad_shape[axis] = 1
    c = np.concatenate([np.zeros(pad_shape), c], axis=axis)
    lo = np.clip(np.arange(n) - r, 0, n)
    hi = np.clip(np.arange(n) + r + 1, 0, n)
    s = np.take(c, hi, axis=axis) - np.take(c, lo, axis=axis)
    cnt = (hi - lo).astype(float)
    shp = [1] * img.ndim
    shp[axis] = n
    return s / cnt.reshape(shp)


def blur(img, sigma):
    """About a Gaussian: three box passes per axis."""
    if sigma <= 0.3:
        return img
    r = max(1, int(round(sigma * 0.9)))
    out = img.astype(np.float64)
    for _ in range(3):
        out = box_blur(out, r, 0)
        out = box_blur(out, r, 1)
    return out


def aces(x):
    a, b, c, d, e = 2.51, 0.03, 2.43, 0.59, 0.14
    return np.clip((x * (a * x + b)) / (x * (c * x + d) + e), 0, 1)


def to_srgb(lin_img):
    x = np.clip(lin_img, 0, 1)
    return np.where(x <= 0.0031308, 12.92 * x, 1.055 * np.power(x, 1 / 2.4) - 0.055)


def downsample(img, s):
    if s == 1:
        return img
    H, W = img.shape[:2]
    H2, W2 = H // s, W // s
    img = img[:H2 * s, :W2 * s]
    return img.reshape(H2, s, W2, s, *img.shape[2:]).mean((1, 3))
