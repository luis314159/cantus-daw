"""A saxophone from its physics, for the winds' deep analysis (`docs/winds/analysis.md`): a
beating reed on a modal bore computed from a conical body with a tone-hole lattice and a
bell, radiated through the holes and the bell. Python, offline, deterministic: a research
model to find what the Rust voice (W1) must have, not product code. Cantus's own code (GPL
tools); the formulas are the textbook ones, named where used.

**1. The body** (`Horn`). A cone of half-angle `theta` from a virtual apex, its first `x0` cut
off and replaced by a mouthpiece cavity of the missing volume (Benade's equivalence), in 4 mm
cylindrical steps with visco-thermal losses (Keefe's wavenumber, k = w / c + (1 - j) alpha,
alpha = 3e-5 sqrt(f) / r per metre); a short exponential flare to the bell. Tone holes, one a
semitone up from the lowest note, of radius `hole_ratio` times the bore's and chimney `t`;
the note opens every hole from its own down (a plain fingering). Each open hole is a shunt
Z = (rho c / pi b^2) (j k t_e + radiation), t_e = t + b (1.40 - 0.58 (b/a)^2) (Keefe 1990's
inner and outer end corrections); a closed one is its chimney's compliance. The open ends
(holes, bell) radiate as an unflanged pipe (Norris & Sheng's |R| and end correction).
`impedance(f)` walks the transfer matrices from the bell to the reed; `radiation(f)` walks
back down with p_in = 1 and sums every open end's volume velocity, j w rho U / 4 pi d, at a
listener 1 m to the side of the lattice's middle: the transfer from the mouthpiece pressure to
the sound in the room. Its high-pass, the lattice's cutoff and the bell's are therefore
computed, not drawn.

**2. The modes** (`modes`). Each peak of Z_in / Z_c under `f_modes` becomes one resonance,
C_n s / (s^2 + (w_n / Q_n) s + w_n^2), w_n and Q_n from the peak and its -3 dB width, the
C_n then fitted together by least squares on the whole band, with a resistive term for what the
peaks do not hold (the lattice above its cutoff is nearly a matched line).

**3. The loop** (`play`): Kergomard's dimensionless reed (p and u re the closing pressure and
Z_c; gamma the mouth pressure, zeta the embouchure), a one-mass reed under its resonance with
the lip's damping, Bernoulli's flow through the opening and the reed **beating** on the lay
(x = -1); each mode is a bilinear biquad (prewarped at w_n), so p = V u + W with W from the
past, and u is solved in closed form each sample (Guillemain, Kergomard & Voinier 2005).
Run at twice the rate and decimated.
"""
import json
import math
from pathlib import Path

import numpy as np

import sys as _sys
_sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from soundlab import octave  # noqa: E402

RHO, C = 1.2, 343.0


def _unflanged(ka):
    """Norris & Sheng's unflanged pipe: (|R|, end correction / a)."""
    mag = (1 + 0.2 * ka - 0.084 * ka ** 2) / (1 + 0.2 * ka + (0.5 - 0.084) * ka ** 2)
    dl = 0.6133 * (1 + 0.044 * ka ** 2) / (1 + 0.19 * ka ** 2) - 0.02 * np.sin(2 * ka) ** 2
    return np.clip(mag, 0.0, 1.0), dl


def rad_impedance(f, a):
    """The radiation impedance of an open end of radius a, re rho c / pi a^2."""
    k = 2 * np.pi * f / C
    mag, dl = _unflanged(k * a)
    R = -mag * np.exp(-2j * k * dl * a)
    return (1 + R) / (1 - R)


def wavenumber(f, r):
    w = 2 * np.pi * f
    alpha = 3e-5 * np.sqrt(np.maximum(f, 1.0)) / r
    return w / C + (1 - 1j) * alpha


ALTO = dict(f_low=138.59, r_in=0.0062, theta=math.radians(1.9), hole_ratio=0.78, t=0.004,
            flare=0.12, r_bell=0.062, f_modes=5000.0, n_holes=22, mp_vol=1.4, reg_r=0.002,
            reg_t=0.008, reg_at=0.2)
TENOR = dict(ALTO, f_low=103.83, r_in=0.0078, r_bell=0.075)


class Horn:
    """One saxophone body (a dict like ALTO), its holes placed once for the whole range."""

    def __init__(self, geo=ALTO, dx=0.004):
        self.g = dict(geo)
        g = self.g
        tan = math.tan(g["theta"])
        self.x0 = g["r_in"] / tan                         # the missing apex
        self.Ltot = C / (2 * g["f_low"]) * 0.93           # cone + apex; tuned later by scaling
        L = self.Ltot - self.x0
        n = max(int(L / dx), 10)
        self.dx = L / n
        xs = self.x0 + (np.arange(n) + 0.5) * self.dx     # segment centres from the apex
        r = xs * tan
        # the flare: the last `flare` m widen exponentially to r_bell
        fl = xs > self.x0 + L - g["flare"]
        if fl.any():
            r0 = r[fl][0]
            u = (xs[fl] - xs[fl][0]) / g["flare"]
            r[fl] = r0 * (g["r_bell"] / r0) ** (u ** 2)
        self.x, self.r = xs, r
        # holes: the m-th hole's distance from the apex shortens the cone a semitone at a time
        self.holes = []
        for m in range(1, g["n_holes"] + 1):
            xh = self.x0 + (self.Ltot * 2 ** (-m / 12) - 0.6 * g["r_bell"] * 2 ** (-m / 12) - self.x0)
            i = int(np.clip(np.searchsorted(xs, xh), 0, n - 1))
            a = r[i]
            self.holes.append((i, a * g["hole_ratio"], a))
        self.mp_len = g["mp_vol"] * self.x0 / 3.0         # the mouthpiece cylinder (same volume)
        self.Zc_in = RHO * C / (np.pi * g["r_in"] ** 2)

    def walk(self, f, n_open, register=1):
        """(Zin, Ztop, shunts): the input impedance (ohms) with holes 1..n_open open (the
        note's own and every hole below it), and per segment the impedance looking
        down from its top, and the shunt (hole) impedance there or None. Register 2 opens the
        register hole (radius 1.4 mm, chimney 8 mm) a fifth of the way down the sounding
        length, which weakens and detunes the first resonance."""
        g = self.g
        Zl = rad_impedance(f, self.r[-1]) * RHO * C / (np.pi * self.r[-1] ** 2)
        # hole m (1 nearest the bell) is open for m <= n_open: the note's own hole and every
        # hole below it
        hole_at = {i: (m, b, a) for m, (i, b, a) in enumerate(self.holes, 1)}
        reg_i = None
        if register > 1:
            L_sound = self.holes[n_open - 1][0] if n_open > 0 else len(self.x)
            reg_i = max(1, int(g["reg_at"] * L_sound))
        Ztop = np.empty((len(self.x), len(f)), complex)
        shunts = [None] * len(self.x)
        Z = Zl
        for i in range(len(self.x) - 1, -1, -1):
            r = self.r[i]
            Zc = RHO * C / (np.pi * r * r)
            k = wavenumber(f, r)
            tn = np.tan(k * self.dx)
            Z = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
            if i in hole_at:
                m, b, a = hole_at[i]
                is_open = m <= n_open
                shunts[i] = (self.hole_z(f, b, a, is_open), is_open)
                Z = 1.0 / (1.0 / Z + 1.0 / shunts[i][0])
            if i == reg_i:
                zr = self.hole_z(f, g["reg_r"], self.r[i], True, t=g["reg_t"])
                shunts[i] = (zr, True)
                Z = 1.0 / (1.0 / Z + 1.0 / zr)
            Ztop[i] = Z
        # the mouthpiece cylinder
        r = g["r_in"]
        Zc = RHO * C / (np.pi * r * r)
        k = wavenumber(f, r)
        tn = np.tan(k * self.mp_len)
        Zin = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
        return Zin, Ztop, shunts

    def hole_z(self, f, b, a, is_open, t=None):
        k = 2 * np.pi * f / C
        Zh = RHO * C / (np.pi * b * b)
        t = self.g["t"] if t is None else t
        if is_open:
            te = t + b * (1.40 - 0.58 * (b / a) ** 2)
            return Zh * (1j * k * te + 0.25 * (k * b) ** 2) + 1e-9
        return -1j * Zh / np.tan(k * t + 1e-9)

    def note_holes(self, f_target, register):
        """How many holes to open for a sounding frequency (register 2 plays the octave below's
        fingering on its second resonance)."""
        f_fing = f_target / register
        m = int(round(12 * math.log2(f_fing / self.g["f_low"])))
        return int(np.clip(m, 0, len(self.holes)))

    def radiation(self, f, Zin, Ztop, shunts, dist=1.0):
        """The transfer from the mouthpiece pressure to the pressure at a listener `dist` m
        to the side of the open ends' middle: walk down with p_in = 1, every open hole and the
        bell a monopole j w rho U / (4 pi d) e^(-j k d)."""
        w = 2 * np.pi * f
        r = self.g["r_in"]
        Zc = RHO * C / (np.pi * r * r)
        k = wavenumber(f, r)
        p = np.ones(len(f), complex)
        U = p / Zin
        cs, sn = np.cos(k * self.mp_len), np.sin(k * self.mp_len)
        p, U = cs * p - 1j * Zc * sn * U, -1j * sn / Zc * p + cs * U
        srcs = []                                     # (position m, U)
        # top of segment 0 is the mouthpiece's far end; go down segment by segment
        for i in range(len(self.x)):
            if shunts[i] is not None:
                zs, is_open = shunts[i]
                Uh = p / zs
                if is_open:
                    srcs.append((self.x[i] - self.x0, Uh))
                U = U - Uh
            rr = self.r[i]
            Zc = RHO * C / (np.pi * rr * rr)
            k = wavenumber(f, rr)
            cs, sn = np.cos(k * self.dx), np.sin(k * self.dx)
            p, U = cs * p - 1j * Zc * sn * U, -1j * sn / Zc * p + cs * U
        srcs.append((self.x[-1] - self.x0, U))
        xm = float(np.mean([s[0] for s in srcs[-6:]]))
        kk = w / C
        out = np.zeros(len(f), complex)
        for xs, Us in srcs:
            d = math.hypot(dist, xs - xm)
            out += 1j * w * RHO * Us / (4 * np.pi * d) * np.exp(-1j * kk * d)
        return out


def modes(f, Zn, f_max):
    """Fit Zn (Z_in / Z_c on the grid f) by sum_n C_n s / (s^2 + (w_n / Q_n) s + w_n^2) + d.
    Returns (w, Q, C, d, fitted Zn)."""
    from scipy.signal import find_peaks
    mag = np.abs(Zn)
    sel = f < f_max
    pk, _ = find_peaks(20 * np.log10(mag[sel]), prominence=1.0)
    w, Q = [], []
    for i in pk:
        half = mag[i] / math.sqrt(2)
        lo = i
        while lo > 0 and mag[lo] > half:
            lo -= 1
        hi = i
        while hi < len(mag) - 1 and mag[hi] > half:
            hi += 1
        bw = max(f[hi] - f[lo], f[1] - f[0])
        w.append(2 * np.pi * f[i])
        Q.append(f[i] / bw)
    w, Q = np.array(w), np.array(Q)
    # the resistive term: what the line is above the modes (the lattice and the bell pass the
    # wave out there, Z ~ Z_c). Fitted with the modes it came out at 0.17 Z_c where the bore
    # reads ~1: every partial over 5 kHz lost 15 dB and the reed's corner with it.
    hi = (f >= f_max) & (f < 2 * f_max)
    d = float(np.median(Zn[hi].real)) if hi.any() else 0.0
    s = 2j * np.pi * f[sel]
    A = np.stack([s / (s * s + (wn / qn) * s + wn * wn) for wn, qn in zip(w, Q)], axis=1)
    AA = np.concatenate([A.real, A.imag])
    bb = np.concatenate([Zn[sel].real - d, Zn[sel].imag])
    sol, *_ = np.linalg.lstsq(AA, bb, rcond=None)
    C = np.maximum(sol, 0.0)
    s_all = 2j * np.pi * f
    fit = sum(c * s_all / (s_all * s_all + (wn / qn) * s_all + wn * wn) for c, wn, qn in zip(C, w, Q)) + d
    return w, Q, C, d, fit


def biquads(w, Q, C, sr):
    """Each mode's bilinear biquad, prewarped at w_n: (b0, b2, a1, a2) arrays."""
    T = 1.0 / sr
    K = w / np.tan(w * T / 2)
    B = w / Q
    a0 = K * K + B * K + w * w
    return C * K / a0, -C * K / a0, (2 * w * w - 2 * K * K) / a0, (K * K - B * K + w * w) / a0


def opening(y, lay):
    """The reed channel's opening for a displacement 1 + x = y: a hard corner at the lay
    (max(y, 0)) when lay = 0, else the reed curling onto the curved lay, a softplus of width
    `lay` (the channel closes progressively over the last `lay` of the travel)."""
    if lay <= 0.0:
        return y if y > 0.0 else 0.0
    z = y / lay
    return lay * (z + math.log1p(math.exp(-z))) if z > 0 else lay * math.log1p(math.exp(z))


def loop(n, sr, w, Q, C, d, gamma, zeta, wr, qr, noise=None, tongue=None, detune=None, lay=0.0, push=None):
    """The reed on the modal bore for n samples at rate sr. gamma, zeta: arrays (n) or
    scalars; noise: an array (n) of relative flow noise (u -> u (1 + noise)); tongue: an array
    (n) in [0, 1], the share of the reed's opening the tongue leaves (0: closed); detune: an
    array (n) of the modes' frequency ratio (vibrato, a drift), applied every 32 samples;
    push: an array (n) of the tongue's force on the reed, in the mouth pressure's units (it
    closes the reed while the pressure builds behind it; v19), or None.
    Returns (p, u, x): the mouthpiece pressure, the flow and the reed's displacement."""
    gamma = np.broadcast_to(np.asarray(gamma, float), (n,))
    zeta = np.broadcast_to(np.asarray(zeta, float), (n,))
    noise = np.zeros(n) if noise is None else noise
    tongue = np.ones(n) if tongue is None else tongue
    b0, b2, a1, a2 = biquads(w, Q, C, sr)
    V = float(b0.sum()) + d
    sb2 = float(b2.sum())
    T = 1.0 / sr
    c1 = 1.0 / (wr * wr * T * T)
    c2 = qr / (2 * wr * T)
    den = c1 + c2
    p1 = np.zeros(len(w))
    p2 = np.zeros(len(w))
    u1 = u2 = 0.0
    x1 = x2 = 0.0
    pp = 0.0
    P = np.empty(n)
    U = np.empty(n)
    X = np.empty(n)
    for i in range(n):
        if detune is not None and i % 32 == 0:
            b0, b2, a1, a2 = biquads(w * detune[i], Q, C, sr)
            V = float(b0.sum()) + d
            sb2 = float(b2.sum())
        g = gamma[i]
        # the reed, explicit from the past pressure
        gf = g if push is None else g + push[i]
        x = ((pp - gf) - x1 * (1.0 - 2.0 * c1) - x2 * (c1 - c2)) / den
        if x < -1.0:
            x = -1.0
            x1 = -1.0                                  # it stops on the lay
        W = float(sb2 * u2 - np.dot(a1, p1) - np.dot(a2, p2))
        A = zeta[i] * opening(1.0 + x, lay) * tongue[i] * (1.0 + noise[i])
        if A <= 0.0:
            u = 0.0
        else:
            A2 = A * A
            dg = g - W
            if dg >= 0.0:
                u = 0.5 * (-A2 * V + math.sqrt(A2 * A2 * V * V + 4.0 * A2 * dg))
            else:
                u = 0.5 * (A2 * V - math.sqrt(A2 * A2 * V * V - 4.0 * A2 * dg))
        pn = b0 * u + b2 * u2 - a1 * p1 - a2 * p2
        p = float(pn.sum()) + d * u
        p2, p1 = p1, pn
        u2, u1 = u1, u
        x2, x1 = x1, x
        pp = p
        P[i], U[i], X[i] = p, u, x
    return P, U, X


# ---- the voice: one note's bore and radiation, the player, the versions

SR = 48000
OS = 2                      # the loop runs at OS x SR
NFIR = 8192


RAD_TOP = 12000.0


class Voice:
    """One note's acoustics: the modes of its fingering and its radiation filter."""

    def __init__(self, midi, inst="alto", geo=None):
        g = dict(geo or (ALTO if inst == "alto" else TENOR))
        self.midi, self.inst = midi, inst
        self.f = 440.0 * 2 ** ((midi - 69) / 12)
        # the sounding range: the second register from written D5 (alto: concert F4 = 65;
        # tenor: concert C4 = 60)
        self.register = 2 if midi >= (65 if inst == "alto" else 60) else 1
        h = Horn(g)
        self.horn = h
        fg = np.arange(10.0, 12000.0, 1.0)
        n_open = h.note_holes(self.f, self.register)
        Zin, Zt, sh = h.walk(fg, n_open, self.register)
        self.w, self.Q, self.C, self.d, _ = modes(fg, Zin / h.Zc_in, g["f_modes"])
        self.w_raw = self.w.copy()
        fr = np.arange(NFIR // 2 + 1) * SR / NFIR
        fr[0] = 1.0
        Zr, Ztr, shr = h.walk(fr, n_open, self.register)
        H = h.radiation(fr, Zr, Ztr, shr)
        H[0] = 0.0
        # the walk from the mouthpiece down is ill-conditioned where the losses are large: above
        # ~20 kHz it grows without bound (|H| reached 6e30 at 21.4 kHz for alto 68, and half of
        # tenor 46's energy sat above 18 kHz). Nothing the analysis or the ear uses lies there:
        # the response is faded out from RAD_TOP to RAD_TOP + 4 kHz.
        H = H * np.clip((RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        ir = np.fft.irfft(H, NFIR)
        tail = NFIR // 4
        ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.ir = ir / np.max(np.abs(ir))
        self.H = H
        # the mode nearest the note (its register's): what the tuning scales against
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        self.f_mode = float(self.w[self.i_note] / (2 * np.pi))

    def voiced(self, h, top=2500.0):
        """The modes with their deviation from the note's harmonic series cut to (1 - h): a
        stand-in for the maker's voicing (neck taper, hole placement, the reed's volume) that
        this body's plain geometry does not have (MODELLING M22: the obligation is to replace it
        by a measured bore). Modes under the note (the register's first) keep their place."""
        w = self.w.copy()
        w0 = w[self.i_note]
        for j in range(self.i_note + 1, len(w)):
            tgt = w0 * round(w[j] / w0 * 2) / 2 if self.register > 1 else w0 * round(w[j] / w0)
            if w[j] / (2 * np.pi) < top:
                w[j] = w[j] + h * (tgt - w[j])
        return w


def pink(n, seed, hi=20.0, sr=SR):
    """A unit-rms 1/f-like movement up to `hi` Hz: three octave-spaced low-passed noises
    summed with equal rms (a slow wander with some faster flutter)."""
    from scipy import signal
    rng = np.random.default_rng(seed)
    out = np.zeros(n)
    for j, fc in enumerate((hi / 8, hi / 4, hi / 2, hi)):
        wv = rng.standard_normal(n + sr)
        sos = signal.butter(2, fc, fs=sr, output="sos")
        wv = signal.sosfiltfilt(sos, wv)[sr // 2:sr // 2 + n]
        out += wv / (np.std(wv) + 1e-12) * (0.5 ** (j * 0.5))
    return out / (np.std(out) + 1e-12)


def band_noise(n, seed, lo, hi, sr):
    from scipy import signal
    wv = np.random.default_rng(seed).standard_normal(n)
    sos = signal.butter(2, [lo, min(hi, 0.45 * sr)], btype="bandpass", fs=sr, output="sos")
    wv = signal.sosfilt(sos, wv)
    return wv / (np.std(wv) + 1e-12)


BASE = dict(
    # mouth pressure per dynamic, inside the window where the note sounds its fundamental (the
    # onset is subcritical: under ~0.47 the reed does not speak, over ~0.6 the octave wins)
    gamma={"pp": 0.49, "p": 0.505, "mf": 0.52, "f": 0.545, "ff": 0.57},
    zeta=0.4, wr_hz=2000.0, qr=0.6, voicing=0.7, seed_noise=1e-3, lay=0.0,
    attack="ramp", t_attack=0.03, release="ramp", t_release=0.05,
    noise=0.0, noise_band=(300.0, 9000.0), aire_db=0.0,
    fluct_gamma=0.0, fluct_zeta=0.0, fluct_cents=0.0, fluct_hi=20.0, flutter_cents=0.0,
    jitter_cents=0.0, shimmer_db=0.0,
    vib_cents=0.0, vib_rate=5.2, vib_zeta=0.0, vib_tilt=0.0,
    tongue_ms=0.0, tongue_leak=0.0, overshoot=0.0, glide_cents=0.0, glide_ms=30.0,
    gain_follow=0.0, level_db={"pp": 0.0, "p": 0.0, "mf": 0.0, "f": 0.0, "ff": 0.0},
    tilt={"pp": 0.0, "p": 0.0, "mf": 0.0, "f": 0.0, "ff": 0.0}, tilt_law=0.0, law_hi=30.0, eq=False,
    radiate=True, octave_check=False, tail_s=0.4, voice_top=2500.0, first_db=0.0,
    noise_trim_db=None, tongue_push=None, accent_low=None, tongue_open_ms=4.0, fluct_lp=0.0,
    fluct_lp_on=("gamma", "zeta", "cents"), drift_db=0.0, drift_hz=0.3,
)
# each version adds one thing to the one before (docs/winds/analysis.md, "the model's steps")
VERSIONS = {
    "v1": {},
    # v2: turbulence in the reed channel, riding the flow (so locked to the period)
    "v2": dict(noise=0.02, noise_band=(150.0, 2500.0)),
    # v3: the player's breath, lip and jaw wander (1/f-like), and the level following the
    # breath (the lip's closing pressure: the physics alone holds the level within 2 dB)
    "v3": dict(fluct_gamma=0.02, fluct_zeta=0.02, fluct_cents=1.2, flutter_cents=0.25, fluct_hi=20.0,
               jitter_cents=0.4, shimmer_db=0.08, gain_follow=1.0),
    # v4: a tongued attack (the pressure builds behind the tongue, a little air leaks, the
    # tongue lets go, the pitch settles) and a breath that tapers at the release
    "v4": dict(attack="tongue", t_attack=0.025, tongue_ms=30.0, tongue_leak=0.03, overshoot=0.08,
               glide_cents=-10.0, glide_ms=25.0, release="taper", t_release=0.35),
    # v5: the measured colour and its law. v4 is brighter than the references at every
    # dynamic, most at pp (slope ref - model, `deep.py tilt --from modal:v4`: alto -6.3 / -2.5 /
    # -0.7, tenor -2.8 / -2.3 / -0.8 dB/oct at pp / mf / ff), and it hardly brightens within
    # the note (colour law 1.1-1.4 dB/dB against the references' 1.8-2.9): the dynamic's tilt,
    # and the colour following the breath (tilt_law 9 dB an octave per unit of breath: probed on
    # alto 61 mf, 68 ff and tenor 55 mf, 4.5 / 9 / 15 gave laws 0.4 / 0.7 / 1.0, 1.6 / 1.7 / 1.8
    # and - / 1.6 / 1.7). With them what v4's tables showed off: the turbulence
    # -3 dB (noise to harmonics +3.5 dB), the shimmer to 0.03 dB (+0.05 dB), and no glide (the
    # pitch at 20 ms read 9 cents under the references with it)
    "v5": dict(tilt={"pp": -4.5, "p": -3.5, "mf": -2.4, "f": -1.2, "ff": -0.7}, tilt_law=9.0,
               noise=0.014, shimmer_db=0.03, glide_cents=0.0),
    # v6: the radiation's level per third of an octave calibrated on the references' envelope
    # (`deep.py calibrate --from modal:v5`, modal_sax_eq.json)
    "v6": dict(eq=True),
    # v7: the colour follows only the breath's movement under 8 Hz: with v5's 30 Hz, the level's
    # 10-30 Hz flutter read 10.5 dB over the references' (ratio 1.50, against v4's 1.10)
    "v7": dict(law_hi=8.0),
    # v8: a render passes only if it sounds its note (the octave-aware check): v6-v7's alto 56
    # ff/mf and tenor 50 ff played the octave (odd partials -21 to -29 dB re even), and tenor 70
    # mf/pp no note at all; the tables had measured them as the note (analysis 7.1)
    "v8": dict(octave_check=True),
    # v9: the radiation's calibration redone in the ear's domain (`deep.py calibrate-ex --from
    # modal:v8 --to v9`, TinySOL/Weresax/VCSL/SaxTimbre only, modal_sax_eq-v9.json): at equal
    # loudness v8 read 1.5-4 dB short at 315-630 Hz, 4-7 dB loud near 800 Hz and 1.3 kHz and
    # 4-10 dB loud at 5-6 kHz against every set, held-out ones included (analysis 7.3)
    "v9": dict(eq="v9"),
    # v10: the release's raised cosine kept to -20 dB (its first 20 dB matched) and carried on
    # at its own slope there to -70 dB: it dived from -35 dB to nothing in ~20 ms where every
    # real take falls smoothly past -60 dB (analysis 7.4)
    "v10": dict(release="taper_tail", tail_s=0.6),
    # v11: the "voicing" (the modes pulled 70 % of the way onto the note's harmonics) only under
    # the tone-hole lattice's cutoff, as measured: a real tenor's resonances follow 1:2:3 up to
    # ~760 Hz and turn irregular and 14-23 dB weaker above (UNSW compendium, Chen, Smith & Wolfe
    # 2009: fc 760 +- 250 Hz tenor, 1340 +- 240 soprano; `bore_probe.py`), where v10 made them
    # harmonic to 2.5 kHz. The alto's cutoff is the tenor's scaled by the two bodies' size
    # (f_low ratio 1.335: 1014 Hz; the same scaling puts the soprano at 1520, 13 % over its 1340)
    "v11": dict(voice_top={"alto": 1014.0, "tenor": 760.0}),
    # v12: the radiation recalibrated after v11 changed the instrument (MODELLING M33), in the
    # ear's domain as v9, and per dynamic class where the class has 8 pairs or more: v8 read
    # the alto's soft renders 6-12 dB brighter at 1-4 kHz than its mid and loud ones against
    # the same sets (`deep.py calibrate-ex --from modal:v11 --to v12 --per-class`; v11's alto
    # soft asked -7 to -11 dB at 1.8-3.6 kHz; the tenor's soft class, 5 pairs, keeps the pooled
    # curve; analysis 7.7)
    "v12": dict(eq="v12"),
    # v13: the release's level curve copied from the calibration sets, per dynamic class. Over
    # every matched take (`rel_stats`, analysis 7.4) the time from the last 20 ms frame within
    # 1 dB of steady to -3 / -10 / -20 / -40 dB is 90 / 155 / 240 / 505 ms (TinySOL, Weresax,
    # VCSL, SaxTimbre) and 275 / 612 / 750 / 897 ms on the held-out sets (Iowa, Good-sounds);
    # v12's raised cosine gives 45 / 140 / 210 / 298 at every dynamic: the first 6 dB twice as
    # fast as the real ones and the last 30 three times as fast, and soft notes, which the
    # references let go slowest (-20 dB at 1.3 s), as fast as loud ones.
    # NOT KEPT (analysis 7.4): the matched release decay improved (0.98 -> 0.80, held out 1.03 ->
    # 0.83), but on the listening pairs the ear's release readings got worse on 4 of 6 notes
    # (Iowa's anechoic ff: tail 21 -> 29 JND on alto A-flat 4). The calibration sets are rooms:
    # the slow -30..-60 dB part of their median is reverberation, and the anechoic takes have the
    # opposite shape (a gentle -1..-4 dB over ~0.5 s, then a stop: -20 to -50 dB in ~50 ms)
    "v13": dict(release="curve", tail_s="auto"),
    # v14: v12's calibration again, from v12 (the release back to v10's: v13 is not kept). One
    # pass of v12 took half of the alto pp's 2-3 kHz excess (+10..+12 -> +6 dB against the
    # sets) and left the loud alto +5 dB at 5 kHz; the owner's ear caught the pp (the real one
    # "an octave lower / its treble cut": analysis 8.2). Against the pp takes alone (`--pp-own`:
    # TinySOL alto, SaxTimbre tenor; the soft class had pooled them with Weresax's p, which is
    # brighter than the model where TinySOL's pp is 12-19 dB darker) pp gets its own curve
    "v14": dict(release="taper_tail", tail_s=0.6, eq="v14"),
    # v15: the note's own resonance 1.3 dB stronger against the next, in the first register.
    # UNSW's measured tenor has its second impedance peak 4.9 / 3.2 / 1.3 dB over its first on
    # sounding B-flat 2 / D3 / G3, the computed bore 6.0 / 5.0 / 2.6 (`bore_probe.py`): the
    # computed one favours the octave by 1.1-1.8 dB (median 1.3). That is why the octave check
    # had to lower the breath on the low notes (alto A-flat 3 ff to 0.91 of its pressure, tenor
    # D3 ff to 0.88), and a reed near its threshold speaks slowly: the owner heard 04's attack
    # as a swell ("el nuestro es más suave... el real tiene más ataque"), and `lab.py listen`
    # reads its rise at 156 ms where the slowest take rises in 74 (analysis 8.1). The alto is
    # given the tenor's figure (no alto measurement). Measured: 04's rise 156 -> 74 ms (the
    # battery's ATTACK gate passes), the matched "partials 2-5 after the fundamental" 2.06 ->
    # 1.52 (held out 1.97 -> 1.24); all sets 0.91 -> 0.93, held out 0.79 -> 0.81; the register-2
    # notes are untouched. UNSW's data has no stated licence: research use only (port-plan 6)
    "v15": dict(first_db=1.3),
    # ---- round 4 (19 Dec): the owner on the engine's renders of v15. He caught 01, 02, 04 and
    # 07 (alto, Iowa's and TinySOL's takes) and heard the real one "más gravecito y dulce", ours
    # "más aeroso, menos cuerpo, más agudo y plano", and 04's real attack "más de golpe". Each
    # step answers one cue as measured over every matched pair (analysis 9).
    # v16: less breath between the partials. Over every alto set the floor between the
    # partials (per band, re the partials) read +6.1 / +4.6 / +2.8 / 0.0 dB at 0.2-1 / 1-2 / 2-4 /
    # 4-8 kHz at f/ff and +7.0 at 0.2-1 kHz at mf (the pooled 0.2-8 kHz reading, ruled by the
    # 4-8 kHz band, had called it fine). The low band is mostly the cycle-to-cycle shimmer's and
    # jitter's sidebands (probes: shimmer and jitter halved/off -1.2 to -3.3 dB there, the noise
    # -3 dB moves every band by ~-2.5 to -3): shimmer off, jitter 0.4 -> 0.2 cents, and the
    # alto's turbulence -6 dB at f/ff from MIDI 66 up, none at 61 and under. The excess grows
    # with the note: per alto f/ff note (the takes' median minus v15, 0.2-1 / 1-2 / 2-4 kHz)
    # 56 asks +1/0/-3 dB, 61 +1/+8/-3, 66 -6/-7/-1, 68 -8/-6/-9, 78 -7/-1/+3. A flat -3 dB (the
    # first v16) left 68 ff 2-6 dB breathy and put 56 ff 4-8 dB under every take (the battery's
    # 04: 6.8 JND drier). Alto MIDI 73 reads 4-20 dB over its takes at every dynamic and is not
    # the turbulence: -3 dB moved it 1-2 dB
    "v16": dict(shimmer_db=0.0, jitter_cents=0.2,
                noise_trim_db={"alto": {"f": (-6.0, 61, 66), "ff": (-6.0, 61, 66)}}),
    # v17: the player's motion as the takes have it: the level steady, the colour alive. Read by
    # rate over every alto and tenor mf/f/ff pair (harmonic levels, 10 ms frames; ~1-3 Hz "fast",
    # under 1 Hz "slow"): the takes' total level moves 0.05-0.09 dB fast and 0.04-0.10 slow,
    # while each partial re the total (the colour, h2-8) moves 0.26-0.42 dB fast and 0.21-0.26
    # slow. v16's colour moved about as theirs fast (0.23-0.40) and less slow (0.09-0.19), but
    # its level 3-7x theirs, its partials moving together (level coherence across partials
    # +0.47 r over the takes'). The breath's wander drives the level (the level follows it), the
    # embouchure's the colour. So the breath's wander stops at 3 Hz (filtered, not a pink with a
    # lower top: a unit-rms pink to 3 Hz moved 1.4x the old slow part under 3 Hz and lost alto
    # F#5 ff and tenor B-flat 4 mf to another register) and is a quarter as deep, 2 % -> 0.5 %;
    # the embouchure's runs to 20 Hz as before, 2 % -> 6 %. Probes (6 notes, 2 seeds): level
    # 0.093 / 0.056 dB, colour 0.28 / 0.11 dB, centroid fast 0.021 harmonics (takes 0.016-0.031).
    # (A first v17 that filtered all three wanders and halved the breath's left the colour
    # still, 0.11-0.20 fast, and the held-out sets' per-partial flutter read it: 8-20 Hz
    # -0.43 dB, ratio 0.48 -> 1.26.)
    "v17": dict(fluct_lp=3.0, fluct_lp_on=("gamma", "cents"), fluct_gamma=0.005, fluct_zeta=0.06),
    # v18: a tongued attack. At f/ff the tongue holds the reed shut (a force of 2x the
    # breath's units) while the pressure builds, then lets go: alto C#4 ff reached -1 dB in
    # 52-75 ms (3 seeds) against the takes' 14-25, tenor B-flat 2 ff 45-62 against 9-36, tenor
    # D3 f 48-132; with it 29-37, 28, 34 ms, and tenor D3 f no longer needs its breath lowered to
    # hold the octave (x0.91-1.0 -> x0.97-1.0). And the low notes' accent: every alto set's
    # f/ff takes peak 3-5 dB over their steady level at MIDI 49-58 (sounding C#3 to B-flat 3)
    # and 1-2 dB above (the owner's 04, "más de golpe"; the model 1.6-3.9 on 3 seeds):
    # +3 dB on the breath the level follows, 50 ms, full to 58 and gone by 61. (+2 dB gave A-flat
    # 3 ff 2.3-3.5 on 3 seeds, under the takes' median 3.4; +3: 3.4-3.8, the pair's 4.4 within 1;
    # +3 over 80 ms overshot, 4.6-5.0)
    "v18": dict(tongue_push={"f": 2.0, "ff": 2.0}, accent_low={"alto": (3.0, 50.0, 58, 61, ("f", "ff"))}),
    # v19: the body the anechoic take has ("más gravecito y dulce"). The ear judges the pair (M50):
    # 01, 04 and 07 are Iowa's anechoic alto, whose f/ff the model read 4.24 dB short in
    # 200-800 Hz re 1-4 kHz (TinySOL +1.3, Weresax -1.6: the pooled -2.2 hid it). The alto's loud
    # class is moved by the Iowa f/ff pairs alone (6, `calibrate-ex --per-class` on v18):
    # +1.7 to +2.2 dB at 224-449 Hz, -0.4 to -1.1 at 1.4-4.5 kHz, the bands under the lowest
    # matched fundamental held at 224's (the file says how it was made: modal_sax_eq-v19.json)
    "v19": dict(eq="v19"),
    # v20: the player's slow shape of the held note ("plano", and the brief's "a natural slow
    # fluctuation, not vibrato"). Over the steady part (1.6 s) the takes' level drifts 0.22-1.10
    # dB/s (|slope|, median per instrument and class: alto f/ff 0.22, mf 0.49, tenor f/ff 0.27,
    # mf 1.10); v19's 0.07-0.24, its wander now stopping at 3 Hz and a quarter as deep (v17). A
    # drift under 0.15 Hz, 0.25 dB rms, on the breath the level and the colour follow, not on
    # the loop's gamma (G8 untouched: the loop's arrays are v19's to the bit). Probes (6 notes,
    # 3 seeds): 0.35 dB rms gave 0.66 dB/s and the 0.5-2 Hz power -16.5 dB (takes -14 to -24);
    # 0.5 dB at 0.3 Hz put 0.5-2 Hz at -12, over every set
    "v20": dict(drift_db=0.25, drift_hz=0.15),
}
LATEST = "v20"

# v13's release: (dB, ms after the breath starts to fall) per dynamic class, the median over
# the calibration sets' matched takes (`rel_stats`: loud 24 takes, mid 13, soft 19), made
# monotone; after the last point the level goes on at the last segment's slope to -70 dB
REL_CURVE = {
    "loud": ((0, 0), (-3, 38), (-6, 65), (-10, 85), (-15, 105), (-20, 133), (-30, 280), (-40, 385), (-50, 480), (-60, 525)),
    "mid": ((0, 0), (-3, 110), (-6, 150), (-10, 225), (-15, 277), (-20, 335), (-30, 425), (-40, 528), (-50, 608), (-60, 705)),
    "soft": ((0, 0), (-3, 315), (-6, 425), (-10, 510), (-15, 1095), (-20, 1325), (-30, 1558), (-40, 1700), (-50, 2075)),
}


def rel_curve(dyn, release_s=None):
    """(dB, s) knots of v13's release for a dynamic, carried on to -70 dB. With `release_s`
    the curve's time is scaled so that it reaches -40 dB that many seconds after the breath
    starts to fall: how long a player takes to let go is the player's (`listen.py` copies it
    from each take with the held length; the curve's shape stays the class's)."""
    k = np.array(REL_CURVE[CLASS[dyn]], float)
    db, ms = k[:, 0], k[:, 1]
    slope = (db[-1] - db[-2]) / (ms[-1] - ms[-2])          # dB per ms, negative
    end = ms[-1] + (-70.0 - db[-1]) / slope
    db, ts = np.append(db, -70.0), np.append(ms, end) / 1000.0
    if release_s:
        ts = ts * release_s / float(np.interp(40.0, -db, ts))
    return db, ts


def params(version):
    p = dict(BASE)
    for v in VERSIONS:
        p.update(VERSIONS[v])
        if v == version:
            break
    return p


# the jaw's vibrato (`render(..., vib=True)`), as Iowa's anechoic vibrato takes read (deep
# analysis): 4.7-4.9 Hz, the pitch only +-6-13 cents, the partials over the fundamental 2-8 dB,
# nearly all falling as the pitch rises (r -0.9 to -0.99), the fundamental 0.1-0.25 dB. The
# bore is detuned by the cents and the colour tilted in antiphase (`vib_tilt` dB an octave).
# -2.5 read 4.95 dB (median of partials 2-8 over the six notes) against Iowa's 3.08: -1.6.
VIB = dict(vib_cents=10.0, vib_rate=4.85, vib_zeta=0.0, vib_tilt=-1.6)


def vib_wave(t, p):
    return np.sin(2 * np.pi * p["vib_rate"] * np.maximum(t - PRE - 0.25, 0)) * np.clip((t - PRE - 0.25) / 0.4, 0, 1)


def controls(n, sr, dur, dyn, p, seed):
    """The player, as arrays at rate sr for n samples, the note held `dur` s from PRE s:
    (gamma, zeta, noise, tongue, detune, breath). `gamma` is the dimensionless mouth pressure
    the loop sees; `breath` (1 = the held note) is what the level and the colour follow. They
    differ only where the model cannot follow the player: its onset is subcritical (it speaks
    at full beating or not at all) and so is its extinction, so a release tapered in gamma
    stops dead within 50 ms. With release="taper" gamma holds while the breath fades (the lip
    relaxing the reed's closing pressure: a stand-in, MODELLING M22) and the loop is let go
    20 ms after the breath reaches zero."""
    t = np.arange(n) / sr
    g0 = p["gamma"][dyn]
    t_on, t_off = PRE, PRE + dur
    t_rel = t_on + p["tongue_ms"] / 1000 if p["attack"] == "tongue" else t_on
    env = np.clip((t - t_on) / p["t_attack"], 0, 1)
    if p["attack"] == "tongue":   # the pressure builds behind the tongue, overshoots, settles
        env = env * (1 + p["overshoot"] * np.exp(-np.maximum(t - t_rel, 0) / 0.04))
    if p["release"] in ("taper", "taper_tail", "curve"):
        if p["release"] == "curve":   # v13: the measured level curve of the class
            kd, ks = rel_curve(dyn, p.get("release_s"))
            fade = np.where(t < t_off, 1.0, 10 ** (np.interp(t - t_off, ks, kd) / 20))
            t_stop = t_off + ks[-1]
            fade = np.where(t < t_stop, fade, 0.0)
        elif p["release"] == "taper":   # the breath eased off: a raised-cosine fall
            u = np.clip((t - t_off) / p["t_release"], 0, 1)
            fade = 0.5 + 0.5 * np.cos(np.pi * u)
            t_stop = t_off + p["t_release"]
        else:                         # v10: the cosine to -20 dB, then on at its own slope to -70
            # the raised cosine dives from -35 dB to nothing in ~20 ms (the last of its 350 ms):
            # the render's level fell from -35 to -130 dB within 0.1 s where every real take
            # falls smoothly past -60 dB (Iowa's anechoic ones from -20 to -60 in 150-200 ms).
            # Its first 20 dB already matched (decay ratio 1.05), so it is kept there and
            # carried on in a straight line in dB at the slope it had at -20 dB (234 dB/s for
            # 0.35 s), and the reed is let go at -70 dB
            T = p["t_release"]
            uk = math.acos(2 * 0.1 - 1) / math.pi                  # where the cosine is 0.1
            slope = 20 / math.log(10) * (0.5 * math.pi * math.sin(math.pi * uk) / T) / 0.1   # dB/s
            tk = t_off + uk * T
            u = np.clip((t - t_off) / T, 0, 1)
            fade = np.where(t < tk, 0.5 + 0.5 * np.cos(np.pi * u), 0.1 * 10 ** (-slope * np.maximum(t - tk, 0) / 20))
            t_stop = tk + 50.0 / slope
            fade = np.where(t < t_stop, fade, 0.0)
        stop = np.clip(1 - (t - t_stop - 0.02) / 0.02, 0, 1)
        gamma = g0 * env * stop
        # the breath the listener hears rises over the tongue's release (t_attack after it)
        rise = np.clip((t - t_rel) / max(p["t_attack"], 1e-3), 0, 1)
        breath = (0.5 - 0.5 * np.cos(np.pi * rise)) * fade
    else:
        rel = np.clip(1 - (t - t_off) / p["t_release"], 0, 1)
        gamma = g0 * env * rel
        breath = env * rel
    zeta = np.full(n, p["zeta"])
    rng = seed
    def slow(v, which):           # v17: the wander's part above `fluct_lp` Hz taken out
        if not p["fluct_lp"] or which not in p["fluct_lp_on"]:
            return v
        from scipy import signal
        return signal.sosfiltfilt(signal.butter(2, p["fluct_lp"], fs=sr, output="sos"), v)
    if p["fluct_gamma"]:
        wander = p["fluct_gamma"] * slow(pink(n, rng + 1, p["fluct_hi"], sr), "gamma")
        gamma = gamma * (1 + wander)
        breath = breath * (1 + wander)
    if p["drift_db"]:             # the player's slow shaping of the held note: the level (and the
        # colour that follows the breath) drifts under `drift_hz`, `drift_db` rms; the loop's
        # gamma is left alone (a breath that moved the reed this much would leave the note's
        # window, M38). Drawn at 100 Hz and interpolated: a 0.3 Hz filter at 96 kHz is ill-posed
        from scipy import signal
        m = int(np.ceil(n / sr * 100)) + 200
        dv = np.random.default_rng(rng + 8).standard_normal(m)
        dv = signal.sosfiltfilt(signal.butter(2, p["drift_hz"], fs=100.0, output="sos"), dv)[100:m - 100]
        dv = dv / (np.std(dv) + 1e-12)
        breath = breath * 10 ** (p["drift_db"] * np.interp(np.arange(n) / sr, np.arange(len(dv)) / 100.0, dv) / 20)
    if p["fluct_zeta"]:
        zeta = zeta * (1 + p["fluct_zeta"] * slow(pink(n, rng + 2, p["fluct_hi"], sr), "zeta"))
    cents = np.zeros(n)
    if p["fluct_cents"]:
        cents += p["fluct_cents"] * slow(pink(n, rng + 3, p["fluct_hi"], sr), "cents")
    if p["flutter_cents"]:
        cents += p["flutter_cents"] * band_noise(n, rng + 5, 8.0, 25.0, sr)
    if p["jitter_cents"]:         # cycle to cycle: the turbulence's push on each period
        cents += p["jitter_cents"] * band_noise(n, rng + 6, 40.0, 1500.0, sr)
    if p["vib_cents"]:
        vib = vib_wave(t, p)
        cents += p["vib_cents"] * vib
        zeta = zeta * (1 + p["vib_zeta"] * vib)
    if p["glide_cents"]:
        cents += p["glide_cents"] * np.exp(-np.maximum(t - t_rel, 0) / (p["glide_ms"] / 1000))
    noise = max(p["noise"], p["seed_noise"]) * band_noise(n, rng + 4, p["noise_band"][0], p["noise_band"][1], sr)
    if p["aire_db"]:              # «Aire»: the player's choice of a breathier tone (the owner,
        # 18 Dec: "more airy, if one wants"): the turbulence in the reed channel, in dB. At 0 the
        # line is skipped and the render is v12's to the bit (test_winds_modal.Aire)
        noise = noise * 10 ** (p["aire_db"] / 20)
    tongue = None
    if p["attack"] == "tongue" and p["tongue_ms"]:
        tongue = np.clip((t - t_rel) / (p["tongue_open_ms"] / 1000), 0, 1)
        tongue = p["tongue_leak"] + (1 - p["tongue_leak"]) * tongue
    detune = 2 ** (cents / 1200) if np.any(cents) else None
    return gamma, zeta, noise, tongue, detune, breath


PRE = 0.1
_VOICES = {}


def voice(midi, inst):
    k = (midi, inst)
    if k not in _VOICES:
        _VOICES[k] = Voice(midi, inst)
    return _VOICES[k]


EQ_FILE = Path(__file__).resolve().parent / "modal_sax_eq.json"


TILT_TOP = 6000.0


def tilt_filter(v, s_db_oct, eq=None):
    """The radiation FIR with a tilt of s dB an octave above the note (re the note's
    fundamental, held flat above TILT_TOP: a tilt carried to 24 kHz lifts the reed's clicks
    above the bore's cut-off by tens of dB) and, if given, the calibration curve eq = (fc, dB)
    by partial frequency."""
    fr = np.arange(NFIR // 2 + 1) * SR / NFIR
    g = s_db_oct * np.log2(np.clip(fr, v.f, max(TILT_TOP, v.f)) / v.f)
    if eq is not None:
        g = g + np.interp(np.log2(np.maximum(fr, 20.0)), np.log2(eq[0]), eq[1])
    H = v.H * 10 ** (g / 20)
    ir = np.fft.irfft(H, NFIR)
    tail = NFIR // 4
    ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
    return ir / np.max(np.abs(np.fft.irfft(v.H, NFIR)))


def tilt_bands(v, s_db_oct, eq=None):
    """[(octave L, FIR)]: tilt_filter's response split by triangular weights in log2(f / f0)
    centred on whole octaves 0..L_top (L_top: TILT_TOP's octave), the first and last bands
    holding everything beyond them; the FIRs sum to tilt_filter's."""
    fr = np.arange(NFIR // 2 + 1) * SR / NFIR
    x = np.log2(np.clip(fr, v.f, max(TILT_TOP, v.f)) / v.f)
    top = int(np.ceil(x.max()))
    H = np.fft.rfft(tilt_filter(v, s_db_oct, eq))
    out = []
    for L in range(top + 1):
        wgt = np.clip(1.0 - np.abs(x - L), 0.0, 1.0)
        if L == top:
            wgt = np.where(x >= L, 1.0, wgt)
        out.append((L, np.fft.irfft(H * wgt, NFIR)))
    return out


def eq_file(which=True):
    """The calibration curve's file: v6's `modal_sax_eq.json` (eq=True), or a later
    calibration's own file (eq="v9" -> modal_sax_eq-v9.json), so a recalibration never changes
    an earlier version's render."""
    return EQ_FILE if which is True else EQ_FILE.with_name(f"modal_sax_eq-{which}.json")


CLASS = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}


def load_eq(inst, which=True, dyn=None):
    """(fc, dB) of a calibration curve; a file with a curve per dynamic class (`by_class`, v12)
    gives the class's where it has one, the pooled one otherwise."""
    f = eq_file(which)
    if not f.exists():
        return None
    d = json.loads(f.read_text(encoding="utf-8")).get(inst)
    if not d:
        return None
    bc = d.get("by_class") or {}
    db = bc.get("pp") if dyn == "pp" and "pp" in bc else bc.get(CLASS.get(dyn), d["db"])
    return np.array(d["fc"], float), np.array(db, float)


def synth(midi, dyn, dur, p, scale=1.0, inst="alto", seed=1, gamma_scale=1.0):
    """One render at SR (not tuned): the loop at OS x SR, decimated, radiated; with v3 on, the
    level follows the breath; with v5, the colour follows the dynamic and the breath."""
    from scipy import signal
    v = voice(midi, inst)
    sr2 = SR * OS
    tail = rel_curve(dyn, p.get("release_s"))[1][-1] + 0.1 if p["tail_s"] == "auto" else p["tail_s"]
    n = int((PRE + dur + tail) * sr2)
    gamma, zeta, noise, tongue, detune, breath = controls(n, sr2, dur, dyn, p, seed)
    gamma = gamma * gamma_scale
    top = p["voice_top"][inst] if isinstance(p["voice_top"], dict) else p["voice_top"]
    C = v.C
    if p["first_db"] and v.register == 1:     # v15: the note's own resonance against the next
        C = C.copy()
        C[v.i_note] *= 10 ** (p["first_db"] / 20)
    trim = (p["noise_trim_db"] or {}).get(inst, {}).get(dyn, 0.0)
    if isinstance(trim, (tuple, list)):   # (dB, from, to): none at MIDI <= from, all from `to` up
        trim = trim[0] * float(np.clip((midi - trim[1]) / (trim[2] - trim[1]), 0.0, 1.0))
    if trim:                      # v16: the breath noise per instrument and dynamic (dB)
        noise = noise * 10 ** (trim / 20)
    push = None
    tp = (p["tongue_push"] or {}).get(dyn, 0.0)
    if tp and tongue is not None:   # v18: the tongue holds the reed shut while the breath builds
        leak = p["tongue_leak"]
        push = tp * (1.0 - (tongue - leak) / (1.0 - leak))
    acc = (p["accent_low"] or {}).get(inst)
    if acc and dyn in acc[4]:       # v18: the low notes' accent, heard (a stand-in, M22)
        a_db, tau, m_full, m_zero = acc[:4]
        a_db = a_db * float(np.clip((m_zero - midi) / (m_zero - m_full), 0.0, 1.0))
        if a_db:
            t2 = np.arange(n) / sr2 - (PRE + p["tongue_ms"] / 1000)
            breath = breath * (1 + (10 ** (a_db / 20) - 1) * np.exp(-np.maximum(t2, 0) / (tau / 1000)))
    P, U, X = loop(n, sr2, v.voiced(p["voicing"], top) * scale, v.Q, C, v.d, gamma, zeta, 2 * np.pi * p["wr_hz"], p["qr"],
                   noise=noise, tongue=tongue, detune=detune, lay=p["lay"], push=push)
    pm = signal.resample_poly(P, 1, OS)
    info = {"closed": float(np.mean(X[int(0.3 * sr2):int((PRE + dur) * sr2)] <= -0.999))}
    if not p["radiate"]:
        return pm, info
    bs = signal.sosfiltfilt(signal.butter(2, 30.0, fs=sr2, output="sos"), breath)[::OS][:len(pm)]
    r = bs - 1.0                                  # the breath re its held value
    if p["law_hi"] < 30.0:                        # the colour follows only the breath's slow part
        rl = signal.sosfiltfilt(signal.butter(2, p["law_hi"], fs=sr2, output="sos"), breath)[::OS][:len(pm)] - 1.0
    else:
        rl = r
    eq = load_eq(inst, p["eq"], dyn) if p["eq"] else None
    s0 = p["tilt"][dyn]
    if p["tilt_law"] or (p["vib_tilt"] and p["vib_cents"]):
        # a tilt that moves in time, ds (dB an octave): the note split into octave bands above
        # its fundamental (triangular weights in log frequency that sum to one, so ds = 0 gives
        # the fixed filter to the bit), each band's level moved by ds times its octave. (A
        # cross-fade between two tilted filters, the first version, brightened the note by
        # ~4 dB at three octaves: amplitudes average, decibels do not.)
        ds = p["tilt_law"] * rl
        if p["vib_tilt"] and p["vib_cents"]:
            ds = ds + p["vib_tilt"] * vib_wave(np.arange(len(pm)) / SR, p)
        y = np.zeros(len(pm))
        for L, ir in tilt_bands(v, s0, eq):
            y += signal.fftconvolve(pm, ir)[:len(pm)] * 10 ** (ds * L / 20)
    elif s0 or eq is not None:
        y = signal.fftconvolve(pm, tilt_filter(v, s0, eq))[:len(pm)]
    else:
        y = signal.fftconvolve(pm, v.ir)[:len(pm)]
    if p["gain_follow"]:
        y = y * np.maximum(1.0 + r, 0.0) ** p["gain_follow"]
    if p["shimmer_db"]:           # cycle to cycle: the breath's turbulence on the level
        y = y * 10 ** (p["shimmer_db"] * band_noise(len(y), seed + 7, 40.0, 1500.0, SR) / 20)
    y = y * 10 ** (p["level_db"][dyn] / 20)
    return y, info


def _seed(midi, dyn):
    return 1000 * int(midi) + sum(map(ord, dyn))


# the mouth pressure's scales tried in turn until a render sounds its note (v8 adds the last
# three: alto 56 ff needed 0.91 at v5, the edge of the old list)
GAMMA_TRIES = (1.0, 0.97, 1.03, 0.94, 1.06, 0.91, 1.09, 0.88, 0.85, 0.82)


def render(midi, dyn="mf", dur=2.5, version=None, tune=True, inst="alto", seed=None, vib=False,
           release_s=None, aire_db=None):
    """(y at 48 kHz, info): the note tuned within 0.5 cent where it can be. The tuning is found
    on 0.8 s renders (the steady pitch does not depend on the note's length): the modes scaled
    by the measured ratio until within 0.5 cent (four corrections at most); if the note sounds
    on another mode (its fundamental under -30 dB of the energy, or not periodic), the mouth
    pressure is moved 3, 6 and 9 % either way until it does. The full note is then rendered once
    with what was found and what is left taken out by a varispeed (`vari_cents`).

    From v8 a render passes only if it sounds its note to the ear too, on the tuning render
    and on every second of the full one (`octave.sounds_throughout`: subharmonic summation
    within 50 cents, odd partials over -15 dB re even); if the full render fails, the next
    breath scale is tried. The period check above is octave-blind, and v6-v7 played alto
    A-flat 3 and tenor D3 in the second register through it (`info["sounds_at_note"]` reports
    it for every version). Earlier versions keep their old choice, to the bit."""
    import baselines
    version = version or LATEST
    p = params(version)
    if vib:
        p.update(VIB)
    if release_s:
        p["release_s"] = release_s
    if aire_db is not None:
        p["aire_db"] = aire_db
    seed = _seed(midi, dyn) if seed is None else seed
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = voice(midi, inst)
    sc, gs, ok = f / v.f_mode, 1.0, False
    h = f1 = c = None
    first = None
    vc = 0.0
    y = None
    for gs in (GAMMA_TRIES if tune else (1.0,)):
        if tune:
            def run(q, gs=gs):
                return synth(midi, dyn, 0.8, p, q, inst, seed, gs)[0]
            yt, sc2, _ = baselines._tuned(run, f, sc, lambda q, r: q / r, True)
            c, h, f1 = baselines.judge_note(yt, f)
            if not (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0):
                continue
            if p["octave_check"] and not octave.sounds_at(yt, SR, f)[0]:
                continue
            sc_try = sc2
        else:
            sc_try = sc
        y, inf = synth(midi, dyn, dur, p, sc_try, inst, seed, gs)
        vc = 0.0
        if tune:
            fm = baselines.pitch_of(y, f)
            if fm:
                vc = 1200 * np.log2(fm / f)
                if abs(vc) >= 0.5:
                    y = baselines.varispeed(y, 2 ** (vc / 1200))
            c, h, f1 = baselines.judge_note(y, f)
        ok = (not tune) or (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0)
        # the whole held note, not only its first second: a reed can flip register later
        # (v8's first pass: alto 56 ff and tenor 50 ff passed at 0.8 s and flipped by 1.5 s)
        if ok and p["octave_check"]:
            ok = octave.sounds_throughout(y, SR, f, PRE + dur)[0]
        if first is None:
            first = (y, inf, sc_try, gs, vc, c, h, f1)
        if ok or not p["octave_check"]:
            sc = sc_try
            break
    else:
        # nothing passed: the first full render, and `ok` False says so
        if first:
            y, inf, sc, gs, vc, c, h, f1 = first
        ok = False
    if y is None:                     # no try passed even the short check: render as asked
        gs = 1.0
        y, inf = synth(midi, dyn, dur, p, sc, inst, seed, gs)
        c, h, f1 = baselines.judge_note(y, f)
        ok = False
    sounds, f_shs, oe = octave.sounds_throughout(y, SR, f, PRE + dur)
    if p["octave_check"]:
        ok = ok and sounds
    return y, {"version": version, "scale": sc, "vari_cents": vc if abs(vc) >= 0.5 else 0.0,
               "gamma": p["gamma"][dyn] * gs, "ok": bool(ok), "harmonic_db": h, "fundamental_db": f1,
               "cents": c, "register": v.register, "closed": inf.get("closed"),
               "sounds_at_note": sounds, "shs_f0": f_shs, "odd_even_db": oe}
