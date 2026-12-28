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
C_AIR = C                  # the speed of sound, where `C` names the modes' weights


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
            reg_t=0.008, reg_at=0.2, reg_loss=False, neck_from=None, neck_at=None, hole_fc=None,
            body_vent=None)
TENOR = dict(ALTO, f_low=103.83, r_in=0.0078, r_bell=0.075)
# v32-v33: the register vent as a real one (`geometry`): Keefe's losses in its narrow chimney,
# and from the written A4 fingering up (n_open >= NECK_FROM: written A5 and over, alto concert
# C5 = 72, tenor concert G4 = 67) the neck's own vent, at a fixed place near the top
NECK_FROM = 11
NECK_AT = {"alto": 0.016, "tenor": 0.02}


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
        if g.get("hole_fc"):
            self.size_holes(g["hole_fc"])
        self.mp_len = g["mp_vol"] * self.x0 / 3.0         # the mouthpiece cylinder (same volume)
        self.Zc_in = RHO * C / (np.pi * g["r_in"] ** 2)

    def size_holes(self, fc):
        """Round 14 trial: each hole's radius set so the open-hole lattice's cutoff there is `fc`
        (Benade's f_c = 0.11 c (b / a) / sqrt(s t_e), s half the spacing to the hole above, t_e
        the chimney with Keefe's end corrections), at most 0.95 of the bore: a lattice whose
        cutoff holds across the range, where one hole ratio for every hole lets it rise from the
        bell to the top (tenor 725 Hz at B-flat 2 to 1.56 kHz at E-flat 5)."""
        t = self.g["t"]
        out = []
        for m, (i, b, a) in enumerate(self.holes):
            j = self.holes[m + 1][0] if m + 1 < len(self.holes) else self.holes[m - 1][0]
            s_ = abs(self.x[i] - self.x[j]) / 2
            lo, hi = 0.05 * a, 0.95 * a
            for _ in range(60):
                bb = 0.5 * (lo + hi)
                f_ = 0.11 * C * (bb / a) / math.sqrt(s_ * (t + bb * (1.40 - 0.58 * (bb / a) ** 2)))
                lo, hi = (bb, hi) if f_ < fc else (lo, bb)
            out.append((i, 0.5 * (lo + hi), a))
        self.holes = out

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
            if g.get("body_vent") is not None:
                # v65: the body's vent at one place (m under the body's top) for every fingering it serves
                reg_i = int(np.clip(round(g["body_vent"] / self.dx), 1, len(self.x) - 1))
            if g.get("neck_from") is not None and n_open >= g["neck_from"]:
                # v33: the neck's vent (written A5 up), a fixed distance under the body's top
                reg_i = int(np.clip(round(g["neck_at"] / self.dx), 0, len(self.x) - 1))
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
                zr = self.hole_z(f, g["reg_r"], self.r[i], True, t=g["reg_t"], vent=True)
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

    def hole_z(self, f, b, a, is_open, t=None, vent=False):
        k = 2 * np.pi * f / C
        Zh = RHO * C / (np.pi * b * b)
        t = self.g["t"] if t is None else t
        if is_open:
            te = t + b * (1.40 - 0.58 * (b / a) ** 2)
            xi = 0.25 * (k * b) ** 2
            if vent and self.g.get("reg_loss"):
                # v32: the register vent's own losses (Keefe 1990's open hole: the series
                # resistance alpha t of the chimney's walls, alpha the bore's own visco-thermal
                # constant at the vent's radius, and the edge's k d_v ln(2 b / r_c) / 4, d_v the
                # viscous boundary layer, r_c 0.5 mm). The vent is the one narrow hole: in it the
                # walls' resistance is ~35x the radiation's, which alone left it lossless
                fp = np.maximum(f, 1.0)
                alpha = 3e-5 * np.sqrt(fp) / b
                dv = np.sqrt(2 * 1.8e-5 / (RHO * 2 * np.pi * fp))
                xi = xi + alpha * t + 0.25 * k * dv * math.log(2 * b / 0.0005)
            return Zh * (1j * k * te + xi) + 1e-9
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


def loop(n, sr, w, Q, C, d, gamma, zeta, wr, qr, noise=None, tongue=None, detune=None, lay=0.0, push=None,
         contact=None, tract=None, reed_tau=0.0):
    """The reed on the modal bore for n samples at rate sr. gamma, zeta: arrays (n) or
    scalars; noise: an array (n) of relative flow noise (u -> u (1 + noise)); tongue: an array
    (n) in [0, 1], the share of the reed's opening the tongue leaves (0: closed); detune: an
    array (n) of the modes' frequency ratio (vibrato, a drift), applied every 32 samples;
    push: an array (n) of the tongue's force on the reed, in the mouth pressure's units (it
    closes the reed while the pressure builds behind it; v19), or None. contact: (y_c, k_c) or
    None (v26): over the last y_c of its travel the reed meets a growing restoring force,
    k_c (y_c - y)^2 / y_c in the same units (y = 1 + x its opening), the reed curling onto
    the lay and stiffening as it goes; strong enough, the reed no longer beats.
    tract: (w, Q, C) or None (round 13 trial): one resonance of the player's vocal tract in series
    with the reed, in the bore's units (Z / Z_c at the mouthpiece): the mouth pressure the reed
    sees is gamma less the tract's response to the same flow.
    reed_tau (round 14 trial): the flow the reed's own motion displaces, -reed_tau dx/dt in the
    bore's units (reed_tau = V_r / (S c), V_r the reed's equivalent volume, S the mouthpiece's
    section); it stops when the reed stops on the lay, and while the tongue holds it shut.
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
    if tract is not None:
        tb0, tb2, ta1, ta2 = (float(v_[0]) for v_ in biquads(np.array([tract[0]]), np.array([tract[1]]),
                                                             np.array([tract[2]]), sr))
    else:
        tb0 = tb2 = ta1 = ta2 = 0.0
    t1 = t2 = 0.0                                      # the tract's pressure, one and two back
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
        g = g - (tb2 * u2 - ta1 * t1 - ta2 * t2) - tb0 * u1 if tract is not None else g
        gf = g if push is None else g + push[i]
        if contact is not None and 1.0 + x1 < contact[0]:
            gf -= contact[1] * (contact[0] - 1.0 - x1) ** 2 / contact[0]
        x = ((pp - gf) - x1 * (1.0 - 2.0 * c1) - x2 * (c1 - c2)) / den
        xprev = x1
        if x < -1.0:
            x = -1.0
            x1 = -1.0                                  # it stops on the lay
        W = float(sb2 * u2 - np.dot(a1, p1) - np.dot(a2, p2))
        # the flow the reed's own motion displaces; none while the tongue holds it shut (an opening
        # share of exactly 0: the engine's tongue-stop; the reference's tongue leaks)
        flows = reed_tau and tongue[i] != 0.0
        ur = -reed_tau * sr * (x - xprev) if flows else 0.0
        if flows:
            W += V * ur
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
        if flows:
            u += ur
        pn = b0 * u + b2 * u2 - a1 * p1 - a2 * p2
        p = float(pn.sum()) + d * u
        if tract is not None:
            tn = tb0 * u + tb2 * u2 - ta1 * t1 - ta2 * t2
            t2, t1 = t1, tn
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
        self.n_open = n_open

    def lattice_fc(self):
        """v25: the open-hole lattice's cutoff under this fingering, from this body's own
        holes: Benade's f_c = 0.11 c (b / a) / sqrt(s t_e) (Benade 1960, JASA 32, 1591; 1976,
        Fundamentals of Musical Acoustics ch. 21), b the hole's radius, a the bore's, 2 s the
        spacing, t_e the chimney with Keefe's inner and outer end corrections (the walk's own),
        averaged over the three hole pairs just under the note's open hole (the lattice the
        standing wave meets first). No measured instrument enters it."""
        h, t = self.horn, self.horn.g["t"]
        out = []
        for m in (self.n_open - 1, self.n_open - 2, self.n_open - 3):
            if m < 1:
                continue
            i1, b1, a1 = h.holes[m - 1]
            i2, b2, a2 = h.holes[m]
            s_, b, a = abs(h.x[i1] - h.x[i2]) / 2, (b1 + b2) / 2, (a1 + a2) / 2
            te = t + b * (1.40 - 0.58 * (b / a) ** 2)
            out.append(0.11 * C * (b / a) / math.sqrt(s_ * te))
        if not out:                   # every hole shut: the first pair's
            i1, b1, a1 = h.holes[0]
            i2, b2, a2 = h.holes[1]
            s_, b, a = abs(h.x[i1] - h.x[i2]) / 2, (b1 + b2) / 2, (a1 + a2) / 2
            out.append(0.11 * C * (b / a) / math.sqrt(s_ * (t + b * (1.40 - 0.58 * (b / a) ** 2))))
        return float(np.mean(out))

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


def held_draw(make, n, n_ref, sr):
    """v27: a random signal whose first samples do not depend on how long the render's tail is
    (as a real-time engine's noise does not). `make(k, salt)` draws k samples; with `n_ref` < n
    the first n_ref are make(n_ref, 0)'s, the draw a render with the shorter tail makes, and the
    rest a second draw (salt 7919) joined by an equal-power crossfade over the first's last
    0.1 s. Without `n_ref` it is make(n, 0): every version before v27 draws as it did."""
    if not n_ref or n_ref >= n:
        return make(n, 0)
    a, b = make(n_ref, 0), make(n, 7919)
    xf = min(int(0.1 * sr), n_ref)
    u = 0.5 * np.pi * (np.arange(xf) + 0.5) / xf
    out = b.copy()
    out[:n_ref - xf] = a[:n_ref - xf]
    out[n_ref - xf:n_ref] = a[n_ref - xf:] * np.cos(u) + b[n_ref - xf:n_ref] * np.sin(u)
    return out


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
    radiate=True, octave_check=False, tail_s=0.4, voice_top=2500.0, first_db=0.0, first_db2=0.0, zeta_drift=0.0, scaled_db=0.0, voicing2=None, gamma2=1.0, wander_reg=None, onset_noise=None, cwander_reg=None, htrim=None,
    noise_trim_db=None, tongue_push=None, accent_low=None, tongue_open_ms=4.0, fluct_lp=0.0,
    fluct_lp_on=("gamma", "zeta", "cents"), drift_db=0.0, drift_hz=0.3, noise_note_db=None,
    lip_leak=None, wander_note=None, colour_wander=None, gamma_note=None, soft_reed=None,
    rel_table=None, drift_slope=0.0, noise_tail=None, sag_colour=True, colour_hold=1.0, piv_cross=False,
    drift_lead=0.0, vent_loss=False, neck_vent=False, neck_at=None, settle=None, settle_colour=True, colour_drift=None, cdrift_w=1.0, law_crit=False, settle_gamma=None, onset_colour=None, onset_pivot="loud", bloom=None, parity_floor=False, zeta_start=None, tract=None, mp_vol=None, reed_flow=None, reed_reg=None, eq_partials=False, air_db=None, onset_follow=False, air_shape=None, rest_open=None, body_vent=None,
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
    # 04: 6.8 JND drier). Alto MIDI 73 reads 4-20 dB over its takes at every dynamic. (Round 4
    # said "not the turbulence: -3 dB moved it 1-2 dB". Wrong, round 5: at ff it is the
    # turbulence, heard through the bore's inharmonic resonances - 40 dB less noise took the
    # floor down ~22 dB - and v22 trims it; at mf and pp it was the reed on its threshold, v21.)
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
    # v21: the soft second register's breath. At pp and mf, alto MIDI 73 and 78 sat on the
    # edge of the reed's threshold: the level shook (2-20 Hz grain 3.6-6.6x the takes' at pp)
    # and the floor between the partials rose 15-45 dB over the takes' by the seed, whatever
    # the turbulence (probed -4 to -24 dB, 3 seeds). A firmer breath on those notes holds the
    # note on every seed (probes at pp 0.50-0.53, mf 0.53-0.55; analysis 10.1)
    "v21": dict(gamma_note={"alto": {"pp": [(68, 0.0), (73, 0.02), (78, 0.04)],
                                     "mf": [(68, 0.0), (73, 0.03), (78, 0.02)]}}),
    # v22: the reed channel's turbulence per note and class (dB, straight lines between the
    # matched notes; p reads pp's row, f ff's). Round 5 found the breath of alto MIDI 73 IS the
    # turbulence: with it 40 dB down the floor between the partials fell ~22 dB at ff; it
    # reaches the listener through the bore's inharmonic resonances (peaks at 1.4, 2.5, 3.6,
    # 4.4, 5.6 x f0), which is why one trim per class could not fit every note. Each value
    # keeps the listener's air (re all the partials) at 0.2-1, 1-2 and 2-4 kHz inside the
    # takes' range at that note and class and nearest their median, never over their most
    # breathy (pp: 0.2-1 kHz only; above it v22's); probed at -24, -12, -6, 0, +4 dB
    # (analysis 10.2); alto 73 and 78 at mf and pp on v21, with three seeds. Alto 56 ff takes
    # +3.5, between its two bands (1-2 kHz 2 dB under the least breathy take, 2-4 kHz 1.7 over
    # the most). Tenor D3 (50) takes -4 and not the -6 its ff render asked: its listening clip
    # is f, whose breath sits ~2.5 dB under ff's, and at -6 it read 4-5 dB under its take at
    # 0.2-2 kHz (-3.5 first; -4 once v24's colour wander had lifted its ff render's 2-4 kHz
    # 0.9 dB, to 0.6 over its one take's +3 dB gate). 01/07 (alto 68 ff) is held at or under v20's (the owner: less air)
    "v22": dict(noise_note_db={
        "alto": {"ff": [(56, 3.5), (61, 4.0), (66, 2.0), (68, -3.0), (73, -8.0), (78, 8.5)],
                 "mf": [(56, 0.0), (61, 3.5), (66, 2.5), (68, -0.5), (73, -16.0), (78, -8.0)],
                 "pp": [(56, -3.0), (61, -11.5), (66, -5.0), (68, -19.5), (73, -24.0), (78, -8.0)]},
        "tenor": {"ff": [(46, -2.5), (50, -4.0), (55, 1.5), (60, 5.0), (70, -7.0)],
                  "mf": [(46, 3.5), (50, 5.0), (55, 0.0), (60, 4.5), (65, -3.0), (70, 5.5)],
                  "pp": [(46, 5.5), (55, 0.0), (60, 4.0)]}}),
    # v23: the breath heard beside the note, not through the bore (the air past the lips and
    # the mouthpiece), in two bands: a bright hiss (1-4 kHz) and a low breath (0.1-0.8 kHz),
    # each [(midi, dB re the held level)]. Where the takes' floor stayed over the model's
    # with v22's turbulence at its most (it cannot add breath without making another band too
    # breathy): at pp the floor at 1-4 kHz, 13-35 dB under every take; at mf/ff the high
    # notes' floor under their fundamental (alto 78, tenor 70) and tenor D3's (05), 4-10 dB
    # under. Each level brings the bands under the least breathy take into the takes' range
    # with no band over the most breathy, the air added in the listener's terms; a 1-8 kHz
    # hiss was tried too and lost to 1-4 kHz in every class that has one (analysis 10.3)
    "v23": dict(lip_leak={
        "alto": {"pp": [(1000.0, 4000.0, [(56, -50.0), (61, -46.0), (66, -42.0), (68, -49.0), (73, -46.0), (78, -48.0)])],
                 "mf": [(100.0, 800.0, [(56, -54.0), (61, -120.0), (73, -120.0), (78, -61.0)]),
                        (1000.0, 4000.0, [(56, -51.0), (61, -120.0), (68, -120.0), (73, -43.0), (78, -120.0)])],
                 "ff": [(100.0, 800.0, [(56, -48.0), (61, -120.0), (73, -120.0), (78, -51.0)]),
                        (1000.0, 4000.0, [(56, -54.0), (61, -120.0)])]},
        "tenor": {"pp": [(100.0, 800.0, [(46, -120.0), (55, -50.0), (60, -51.0)]),
                         (1000.0, 4000.0, [(46, -39.0), (55, -43.0), (60, -44.0)])],
                  "mf": [(1000.0, 4000.0, [(60, -120.0), (65, -42.0), (70, -120.0)])],
                  "ff": [(100.0, 800.0, [(46, -120.0), (50, -47.0), (55, -120.0), (60, -120.0), (70, -48.0)])]}}),

    # v24: the motion per note. The lip's wander (zeta) moved the level 2-4x the takes' at 2-20
    # Hz and the colour with it; the breath's (gamma) moved the slow level; the colour had no
    # motion of its own. A colour wander (dB an octave, 1/f to 20 Hz, turned about the note's
    # power-weighted octave so the level holds) is added, and per note the lip's and the
    # breath's wander are scaled (zeta, gamma) and the colour's set (dB an octave, its 1/f and
    # its slow part): the motion was split by renders with each alone (three seeds), the
    # variances taken to add, and the four chosen per note to bring level fast/slow and colour
    # fast/slow to the takes' median over every note of the instrument and class. (Two or
    # three takes of one note differ by a median factor of 2.3-4.6 in these readings, so one
    # note's median is not a target; the per-note values undo the model's own sensitivity,
    # which varies 4x from note to note.) The colour's slow part then read 0.7-0.9 of the
    # class's median on three seeds, short of the split's prediction, and was raised by the
    # shortfall (x1.37-1.45 on the alto, x1.1-1.22 on the tenor); tenor D3 ff's fast part went
    # 0.27 -> 0.15, which with v22's -4 dB keeps its 2-4 kHz breath under its one take's gate.
    # And the held note sags, as the takes' do: v20's drift is symmetric noise, and where it was
    # low at the onset and rising the listener read a swell, the attack's rise 300-870 ms on five
    # cells where the slowest take rises in under 200 (its ATTACK gate; v20's drift alone: alto
    # 66 ff 588 -> 62 ms without it). The takes' held level falls in 83 % of 86 (median -0.36
    # dB/s, 5 % start over 1 dB under their steady level). Anchoring the drift at the onset made
    # it worse (it still rose after); a sag of -0.28 dB/s on the breath, turned about the held
    # part's middle, reads -0.33 dB/s on the model (94 % falling) and takes out four gates
    # (alto 66 ff's ATTACK, three BLUNT) and adds none; -0.36 reads -0.51. The tuning renders
    # hold the level (`render`).
    # Two listening clips then read the slow colour 2.4x (03, alto C-sharp 4 pp: 0.86 dB against
    # 0.36) and 2.4x (04, A-flat 3 ff: 0.36 against 0.15) their takes: their slow parts go back
    # under the shortfall's raise (0.58 -> 0.3, 0.39 -> 0.2), the drift must not swell.
    # Analysis 10.4
    "v24": dict(
        drift_slope=-0.28,
        wander_note={
            "alto": {"ff": [(56, 0.55, 0), (61, 0, 0), (66, 0.4, 0.7), (68, 0.45, 0.8), (73, 0, 0.4), (78, 0, 0)],
                     "mf": [(56, 0, 1.2), (61, 0, 0.7), (66, 0, 1.3), (68, 0.15, 1.3), (73, 0.25, 1.2), (78, 0.4, 0.4)],
                     "pp": [(56, 0.8, 2), (61, 0, 2), (66, 0, 2), (68, 1.25, 2), (73, 0.85, 2), (78, 0.25, 2)]},
            "tenor": {"ff": [(46, 0.6, 0), (50, 0.4, 1.3), (55, 0.25, 0), (60, 0.3, 0.7), (70, 0.25, 0.5)],
                      "mf": [(46, 0.2, 1.2), (50, 0, 1.5), (55, 0, 1.5), (60, 0, 1.8), (65, 0, 1.9), (70, 0, 0)],
                      "pp": [(46, 0.8, 1.5), (55, 1, 2), (60, 0.85, 1.3)]}},
        colour_wander={
            "alto": {"ff": [(56, 0.09, 0.2), (61, 0.24, 0.35), (66, 0, 0.3), (68, 0, 0.39), (73, 0.21, 0.3), (78, 0.21, 0.61)],
                     "mf": [(56, 0.33, 0.3), (61, 0.39, 0.51), (66, 0.21, 0.34), (68, 0.21, 0.26), (73, 0.06, 0.3), (78, 0.39, 0.3)],
                     "pp": [(56, 0.42, 0.49), (61, 0.51, 0.3), (66, 0, 0.37), (68, 0, 0.37), (73, 0, 0), (78, 0, 0.25)]},
            "tenor": {"ff": [(46, 0.54, 0.32), (50, 0.15, 0.25), (55, 0.51, 0.43), (60, 0.3, 0.36), (70, 0.45, 0.14)],
                      "mf": [(46, 0.42, 0), (50, 0.33, 0.26), (55, 0.51, 0.29), (60, 0.36, 0.26), (65, 0.27, 0.18), (70, 0, 0.26)],
                      "pp": [(46, 0.18, 0.26), (55, 0, 0.43), (60, 0, 0.33)]}},
    ),
    # ---- round 5, part 2 (19 Dec): the owner asked for every improvement judged necessary.
    # v25: no number from UNSW's unlicensed impedance data. v11's voicing top (1014 / 760 Hz,
    # where UNSW's tenor stops being harmonic) and v15's first resonance (+1.3 dB, UNSW's peak
    # ratios) are refitted to the free takes alone (Iowa, TinySOL, Weresax, VCSL, SaxTimbre,
    # Good-sounds), with the listener's whole battery over the 33 matched cells: the alto's top
    # tried at 800 / 900 / 1014 / 1150 / 1300 Hz reads the same from 900 to 1150 (800: 11 more
    # gate failures, 1300: two), the tenor's at 600 / 680 / 760 / 850 / 950 the same from 600 to
    # 760 (850 and over: 8-9 more). The alto takes its window's middle; the tenor its top, 760:
    # at the middle (680) tenor F4 mf turned AIR at 0.2-1 kHz (5.4 dB over its breathiest take;
    # 1.3 at 760). The first resonance tried at 0 / 0.65 / 1.3 / 2 dB on the first register's
    # 14 cells: the spectrum and the breath do not tell them apart (within 0.1 JND), the attack
    # and the gates favour 2 dB (one gate fewer, the attack's readings 0.1 JND nearer): the
    # alto takes 2. On the tenor the window is bounded by two gates on the free takes: at 2 dB
    # listening clip 05 (D3 f) is 0.4 dB drier at 1-2 kHz on three seeds and two of them fail
    # its DRY gate; at 0.65 tenor D3 ff's breath at 2-4 kHz fails its one take's AIR gate.
    # The tenor takes the window's middle, 1.3 (v15's value, now found without UNSW). The top
    # computed from this body's own holes (Benade's cutoff, `Voice.lattice_fc`: alto 1075-1990, tenor 725-1310 Hz on the
    # matched notes) was
    # tried first and costs 16-18 more gate failures: v22-v24's tables were fitted through the
    # old voicing's inharmonic modes and would all need refitting (analysis 10.7; port-plan 8.2)
    "v25": dict(voice_top={"alto": 1025.0, "tenor": 760.0}, first_db={"alto": 2.0, "tenor": 1.3}),
    # v26: a pp whose reed does not beat (analysis 7.8's gap). Over the last y_c of its travel
    # the reed meets a restoring force k_c (y_c - y)^2 / y_c, the reed curling onto the lay and
    # stiffening (the effect Dalmont, Gilbert & Ollivier measured, JASA 114, 2003; the law is
    # ours). At (0.3, 4) no alto pp note closes at all (12-22 % of each cycle before) and every
    # one sounds; tried at (0.25, 6), (0.3, 4), (0.4, 3) on every pp cell against the pp takes,
    # the listener reads it no nearer them: the spectrum 0.3-0.5 JND further on the alto, the
    # breath within 0.3, and on the tenor it starts new AIR gates (B-flat 2, C4) and, at (0.4,
    # 3), a regime that wobbles (colour 17x). Alto only, then. NOT KEPT (v27 takes it out): the
    # step is here for the ear, the soft regime is the gap the owner's pp asked about
    "v26": dict(soft_reed={"alto": {"pp": (0.3, 4.0)}}),
    # v27: the release of the anechoic takes (no room), from v25 (v26's soft reed out). v24 let
    # go 210 ms before falling 20 dB and fell straight; Iowa's alto takes ease off over 410-610
    # ms first (-1.4 / -3.1 / -4.7 dB at 500 / 300 / 200 ms before, ff), then stop (-20 to -38 dB
    # in 50 ms). The level follows REL_IOWA (fitted on the odd notes, checked on the even; the
    # breath's own curve, REL_IOWA_BREATH, is what makes the level do so), its length the
    # class's: the take's own length was read through a room in five of the six sets, the v13
    # lesson (analysis 10.9)
    # Its tail is longer than v25's (1.0-1.4 s against 0.6), and the noises were drawn over the
    # whole render: the longer render drew another wander, breath and colour for the held note
    # too (the motion's readings moved up to 1.8x on a single seed). They are drawn now as a
    # 0.6 s tail would (`noise_tail`, `held_draw`): on the same tuning the held note is v25's
    # (under -120 dB 0.3 s before the note-off, where the release's zero-phase smoothing
    # reaches), and an engine's noise, drawn as it plays, never depends on the tail either
    "v27": dict(soft_reed=None, release="curve", rel_table="iowa", tail_s="auto", noise_tail=0.6),
    # ---- round 7 (20 Dec): what the engine's round 6 and the owner's blind test left.
    # v28: the sag (v24) on the level's breath only, as the engine has had it since its round 6.
    # Carried by the colour's law it darkened the held note -0.56 dB/s (the level over 1.5 kHz
    # less the level under it, the engine's ladder) where 99 TinySOL alto takes darken -0.16 and
    # 46 VCSL tenor takes -0.11, and the long clips started 2-5 dB over their middle
    "v28": dict(sag_colour=False),
    # v29: the held note's colour, apart from its level. Over the held part (onset + 0.5 s to the
    # end - 0.5 s, 0.4 s blocks; the slope of the level and of the brightness, the level over
    # 1.5 kHz less the level under it) the takes' brightness follows the level loosely: 0.57
    # dB/dB (r 0.48, 99 TinySOL alto takes), 0.51 (r 0.23, 124 Weresax alto), -0.41 (r -0.30, 46
    # VCSL tenor). v28 reads 1.31 dB/dB (r 0.72; 24 notes x 4 seeds, sag off): its breath's slow
    # course (the wander and the drift) moves the level twice, through the gain and through the
    # law's tilt, and where the drift rose after the onset the listener read a swell (the 10-90 %
    # rise over its gate on 10 of 28 renders of seven cells whose takes rise in 30-220 ms). So (1)
    # of the held note's slow course the colour follows only 0.4 of the law (the attack, the
    # accent and the release keep all of it: the anechoic takes' brightness falls 20 dB into the
    # release); (2) v24's colour wander turns about the cross-power octave (each band's share is
    # its cross-power with the whole, as the bands overlap; v24's squared bands put the pivot
    # 0.1-0.4 octave off and the wander moved the level). Read: 0.78 dB/dB (r 0.41; alto 0.84,
    # tenor 0.73), and the seven cells' slow rises 10 -> 5 of 28 (the law's share alone too). Not
    # kept: a colour drift of its own (0.9 / 0.7 dB an octave rms, alto / tenor, at the drift's
    # rate) brought the brightness's own motion to the takes' (what the level does not explain,
    # 0.213 / 0.273 dB/s against 0.215-0.263 / 0.278; v29 keeps v28's 0.10) but put the swells
    # back (alto C-sharp 4 ff 572 ms, tenor G3 mf 828; clip 04 2 of 4 seeds; the clips' attack
    # peaks +0.3-1.1 dB), and faded in over 1.25 s the fade was the swell (650-880 ms on three
    # renders of the seven cells) and the air bands moved with it (AIR/DRY on three cells). A
    # law share of 0.25 read 0.81 dB/dB (squared pivot) with less of the colour's life.
    # Analysis 11.1
    "v29": dict(colour_hold=0.4, piv_cross=True),
    # v30: the drift drawn stationary. v20's drift was low-passed (0.15 Hz, zero-phase) with
    # only 1 s of its draw thrown away at each end and scaled to unit rms over the render, so it
    # started far from its mean: at the onset 2-4 rms in three of four seeds (alto C-sharp 4 mf,
    # 7.7 s), the level 1-2.4 dB over or under its steady value and relaxing to it over ~1.5 s.
    # Where it started high the attack peaked over every take (clip 02 +5.4 dB on two seeds of
    # four, +1.7 on the others); where it started low the listener read a swell (the 10-90 %
    # rise 400-900 ms; v24 called it the drift "low at the onset and rising" and answered with
    # the sag, which stays: the takes' level falls). Thrown away now: 30 s at each end, and the
    # rms is the whole draw's, so the held note's drift is what it is at any moment, as the
    # engine's (a causal filter run 10 s before the note) always was. Read on seven cells whose
    # takes rise in 30-220 ms (4 seeds): slow rises 5 -> 2 of 28 (v28 10); the listening clips'
    # attack peaks the same on every seed (02 +3.2..+3.8 dB, was +2.2..+4.8 on v29, +1.7..+5.5 on
    # v28), clip 07's slow rises 2 of 4 -> 0. Analysis 11.2
    "v30": dict(drift_lead=30.0),
}
# v31: the tenor's f/ff breath beside the bore (v23's leak) at C3 and E3. v23's points were the
# matched cells' (46, 50, 55), so at 48 and 52 it fell between a point and "none" and the two
# notes read 6-10 dB under their VCSL f takes at 0.2-2 kHz (C3: -47.4 / -48.5 / -43.5 dB at
# 0.2-1 / 1-2 / 2-4 kHz against -37.3 / -38.5 / -36.3; E3: -48.3 / -46.8 against -41.7 / -42.0;
# 4 seeds), DRY on every seed. Probed at two levels each (4 seeds): C3 at -35 dB (0.1-0.8 kHz)
# and -37 (1-4 kHz) reads -35.9 / -40.4 / -38.3, no air gate; -40 / -42 left 1-2 and 2-4 kHz
# DRY. E3 at -44 / -45 reads -43.0 / -44.8 / -39.6 (one seed of four DRY at 1-2 or AIR at 2-4,
# the take's 2-4 kHz under the model's before any leak); -40 / -41 is AIR at 2-4 and 4-8 kHz on
# every seed. One take a note: the points follow VCSL's player on these two notes and nothing
# else; C3's take also attacks with an 8.4 dB peak in 24 ms (an accent, not the breath)
VERSIONS["v31"] = dict(lip_leak={**VERSIONS["v23"]["lip_leak"], "tenor": {
    **VERSIONS["v23"]["lip_leak"]["tenor"],
    "ff": [(100.0, 800.0, [(46, -120.0), (48, -35.0), (50, -47.0), (52, -44.0), (55, -120.0), (60, -120.0), (70, -48.0)]),
           (1000.0, 4000.0, [(46, -120.0), (48, -37.0), (50, -120.0), (52, -45.0), (55, -120.0)])]}})
# v32: the register vent's own losses. The vent was a lossless inertance (radiation only), so it
# detuned the fingering's first resonance but hardly damped it: on the second register the lower
# mode (~0.6 f) stood within 0-4 dB of the note's own from tenor A-flat 4 (66) and alto C5 (72) up
# (tenor B-flat 4: 0.3 dB). Keefe's open-hole resistance (the chimney's walls and its edge;
# `Horn.hole_z`) takes it down 3.2-5.6 dB on every second-register note and leaves the note's own
# within 0-1.7 dB; the first register is untouched (no vent). Analysis 12.1
VERSIONS["v32"] = dict(vent_loss=True)
# v33: the neck's vent. A saxophone has two: the body's, for written D5-G-sharp 5, and the neck's
# for written A5 up (one key, switched by the mechanism). The model had one, moved with the
# fingering (0.2 of the sounding length), which put it ~8 cm under the top at tenor B-flat 4; the
# neck's sits a fixed short way under the mouthpiece. Placed 2 cm under the body's top (the alto
# scaled, 1.6 cm), the lower mode of written A5 up falls a further 1.5-4 dB. Analysis 12.1
VERSIONS["v33"] = dict(neck_vent=True)
# v34: the breath settles after the tongue lets it go, on the level only. The takes' level at
# 50-100 ms after the onset is 0.8 dB under the level at 0.7-1.2 s (mf, 37 takes; ff 0.1) and
# reaches it by 200-400 ms; the model sat at it from 50 ms (+0.1, ff +0.7), so its 2 ms attack
# peak read 2.3 dB over the note's (ff 2.9) where the takes read 1.4. The level's breath is times
# 1 - a e^(-t / tau) from the release: mf a 0.206 (-2 dB) over 90 ms, f/ff 0.06 over 80 ms, none
# at p/pp (their takes swell or not, no median to follow). Carried by the colour too (the law, as
# the attack's) it matched the takes' darker onset but slowed the listener's rise on six cells
# (BLUNT and ATTACK 32 -> 39); on the level only 32 -> 33, and the listening clips' attack peaks
# 01 1.47 -> 1.27, 02 3.66 -> 2.97, 04 4.23 -> 4.04, 07 1.47 -> 1.27 dB (takes 0.84, 0.52-2.92,
# 3.43, 0.89). Analysis 12.2
VERSIONS["v34"] = dict(settle={"mf": (0.206, 90.0), "ff": (0.06, 80.0)}, settle_colour=False)
# v35 (candidate): the mf attack where it read blunt. Alto A-flat 3 mf's takes peak 5.3-5.8 dB
# over the note at the onset (good-sounds) and carry -44.5..-46 dB of air at 1-2 kHz; the
# model's peaked 3.4 with -51. v18's low accent is given to the alto's mf too, and its mf 1-4
# kHz leak at 56 raised to -45 (57-61 unchanged: the point at 57 is the old line's own value).
# The tongue's push (v18, f and ff) is given to every dynamic (a tongued attack at any): tenor
# B-flat 2 mf rose in 150-170 ms where its slowest take rises in 100 (with the push 74-136),
# B-flat 2 pp in 242-280 against 26-116 (124), C4 pp in 188-234 against 26 (62-70); the
# engine had it on its lowest notes since its round 6 (`LOW_PUSH`). And v22's turbulence at the notes
# v32-v33 changed: the vents' losses damp the bore's inharmonic resonances that carry the reed's
# turbulence out (alto C-sharp 5's air fell 3-9 dB, under every take at ff) and the neck's vent
# moved them (alto A-flat 5 rose 7-8 dB at 1-4 kHz, over every take; tenor B-flat 4 mf 2-5 dB):
# alto 73 ff -8 -> -2, mf -16 -> -12; alto 78 ff 8.5 -> 0.5, mf -8 -> -15; tenor 70 mf 5.5 -> 1.5,
# each band back inside its takes' range (analysis 12.3). The alto's neck vent 3 cm under the
# top, not v33's 1.6: there alto F-sharp 5 pp began on its lower register for 50-60 ms (an attack
# 9-10 dB over the note, the engine's 6-8), from 3 cm up it does not; alto 73 ff then -4. Tenor
# B-flat 4 pp, which the engine holds on p's breath, read 12 dB over its takes' air there:
# its turbulence -10 dB (65 kept at 60's +4) and its hiss -48 (65 at -44)
VERSIONS["v35"] = dict(
    accent_low={"alto": (3.0, 50.0, 58, 61, ("mf", "f", "ff"))},
    tongue_push={"pp": 2.0, "p": 2.0, "mf": 2.0, "f": 2.0, "ff": 2.0},
    lip_leak={**VERSIONS["v31"]["lip_leak"], "alto": {
        **VERSIONS["v31"]["lip_leak"]["alto"],
        "mf": [(100.0, 800.0, [(56, -54.0), (61, -120.0), (73, -120.0), (78, -61.0)]),
               (1000.0, 4000.0, [(56, -45.0), (57, -64.8), (61, -120.0), (68, -120.0), (73, -43.0), (78, -120.0)])]}},
    noise_note_db={**VERSIONS["v22"]["noise_note_db"],
                   "alto": {"ff": [(56, 3.5), (61, 4.0), (66, 2.0), (68, -3.0), (73, -4.0), (78, 0.5)],
                            "mf": [(56, 0.0), (61, 3.5), (66, 2.5), (68, -0.5), (73, -12.0), (78, -15.0)],
                            "pp": VERSIONS["v22"]["noise_note_db"]["alto"]["pp"]},
                   "tenor": {**VERSIONS["v22"]["noise_note_db"]["tenor"],
                             "mf": [(46, 3.5), (50, 5.0), (55, 0.0), (60, 4.5), (65, -3.0), (70, 1.5)],
                             "pp": [(46, 5.5), (55, 0.0), (60, 4.0), (65, 4.0), (70, -10.0)]}},
    neck_at={"alto": 0.03, "tenor": 0.02})
VERSIONS["v35"]["lip_leak"]["tenor"] = {
    **VERSIONS["v31"]["lip_leak"]["tenor"],
    "pp": [(100.0, 800.0, [(46, -120.0), (55, -50.0), (60, -51.0)]),
           (1000.0, 4000.0, [(46, -39.0), (55, -43.0), (60, -44.0), (65, -44.0), (70, -48.0)])]}
# v36 (round 9): the onset's colour. The takes' mf onsets come in 4 dB darker than their held
# note at 25-50 ms (2.5 at 50-100, 1 at 100-200; the 33 cells' takes, `onsetbr.py`) and 0.8-1.9
# dB under it: a softer reed motion is a darker one. The model's loop is at full beating from
# 25 ms at the tuned breath: lowering the mouth pressure 3-6 % after the tongue (`settle_gamma`)
# moved neither its level (0.0-0.2 dB) nor its brightness (0.0-0.1 dB) on alto 61/68 mf, so the
# loop cannot carry the swell's colour (v34's settle, on the level after the loop, carried its
# level without it). v36 darkens the onset as a colour course, -A e^(-t/tau) dB an octave from
# the tongue's release, at mf, turned about the note's power octave (the cross-power pivot, the
# engine's `piv`): the power holds, the loudness dips with the colour as the takes' does. About
# the loudness octave (`onset_pivot="loud"`, trial oc3) the level rose 1-1.4 dB at 25-100 ms to
# hold the loudness and the attack peak 1.7 -> 2.5 dB (takes 1.4); here 1.6. The ff takes' onset
# is as bright as the model's at 25-50 ms, the pp takes' gap comes later (50-200 ms): not this
# shape. And the alto's pp takes swell in from 6-13 dB under their held level at 25-50 ms where
# the tenor's start at it: v34's settle per instrument, the alto's pp 0.75 over 100 ms.
VERSIONS["v36"] = dict(
    onset_colour={"alto": {"mf": (3.0, 80.0)}, "tenor": {"mf": (3.0, 80.0)}},
    onset_pivot=0.0,
    settle={"alto": {"pp": (0.75, 100.0), "mf": (0.206, 90.0), "ff": (0.06, 80.0)},
            "tenor": {"mf": (0.206, 90.0), "ff": (0.06, 80.0)}})
# v37 (round 10): the colour's smoothing critically damped (`law_crit`). v7's 8 Hz Butterworth,
# run forward and back, rings: its step overshoots 3.2 % about 80 ms after the tongue's release,
# so every attack brightened about 0.3 dB an octave over its held colour at 50-150 ms -- a
# filter's ring, not a breath. The takes' ff and pp onsets are no brighter than their held note
# there; the model's read +1.4 / +1.7 dB at 50-100 ms (v36, the 33 cells, 2 seeds). Critically
# damped: ff +1.4 -> +0.8, pp +1.7 -> +1.2; the battery 22 -> 25 gate failures, two of the three
# tenor B-flat 4 mf at the reference's fixed breath (its note leaves on one seed; the engine
# holds it), one tenor C4 mf BLUNT seed. Round 8's S7 (the same on v33-v34) read slower rises;
# with v36's onset colour none (no ATTACK added).
VERSIONS["v37"] = dict(law_crit=True)
# v38 (round 10): tenor B-flat 2's breath. Its takes rise in 56-100 ms at mf (median 88) and
# 26-116 at pp (71); v37 rose in 116-184 (ATTACK on 2 seeds of 4) and 126-188 (1 of 4): the
# lowest note's breath sat near its threshold. The bore's damping is not the cause: with the
# held level kept, a bore 1.25-2 times lossier changes the rise only through the breath it then
# asks for (round 10's pilot: at K 1.5 the level asks x1.19 at mf and the note rises in 70-76 ms;
# the same breath at K 1 rises in 72-84; K 1.5 at its own breath 164). A firmer breath at the
# lowest notes, as players give them: mf +6 % (+0.031), pp and p +12 % (+0.059), from A-flat 2
# to B-flat 2, gone by C3 (D3 takes no more: its search falls back to x0.88, its second
# register). B-flat 2 then rises in 84-110 (mf) and 74-160 ms (pp), 4 seeds: no gate fails
# where v37 failed 4. **Not adopted** (LATEST stays v37): the engine's voice at that breath is
# rough where this one is not (its level moves 0.25-0.39 dB at 2-20 Hz, the takes' at most 0.08),
# breathier at pp (0.2-1 kHz air 4 dB over every take) and B-flat 2 p leaves its octave on G8's
# seeds; its first tries, +9 % and +6 %, did not hold 16 seeds there. Analysis 14.4
VERSIONS["v38"] = dict(gamma_note={**VERSIONS["v21"]["gamma_note"],
                                   "tenor": {"pp": [(46, 0.059), (48, 0.0)], "mf": [(46, 0.031), (48, 0.0)]}})
# v39 (round 11): the mf note blooms, then relaxes. Against a window late in the note (1.5-2.4 s
# after the attack's 10 % point, in takes and renders alike), the takes' mf level sits 0.7-1.5 dB
# over it from 0.2 to ~1 s and their colour 1.2-1.8 dB brighter (power over 1.5 kHz re under),
# both back by ~1.8 s (the 33 cells' 37 mf takes, alto and tenor alike; `courses.py`); the model
# held both flat (its sag 0.3 dB, its colour -0.3). The breath blooms at mf from the tongue's
# release, flat to t1 and a raised cosine to nothing at t2: the colour's breath by 8 %, the level's
# by 0 (alto) and 7 % (tenor), t1/t2 0.7/1.5 s (alto) and 0.9/1.8 s (tenor). Fitted on alto 56,
# 66, 73 and tenor 46, 55, 65; held out on alto 61, 68, 78 and tenor 50, 60, 70, mean |error| of
# the course over 0.2-1.8 s, level/brightness dB: alto 0.27/1.01 -> 0.12/0.36, tenor 0.81/1.13 ->
# 0.12/0.18. The mf cells' gates 14 -> 4 (3 seeds): tenor B-flat 2 and F4 mf no longer swell
# (their takes' fast rise was the bloom), tenor C5 mf no longer blunt. pp and ff unchanged (their
# takes' courses are the model's). Analysis 15.2
VERSIONS["v39"] = dict(bloom={"alto": {"mf": (0.0, 0.08, 700.0, 1500.0)},
                              "tenor": {"mf": (0.07, 0.08, 900.0, 1800.0)}},
                       gamma_note=VERSIONS["v21"]["gamma_note"])   # v37's: v38's breath not kept
# v40 (round 12): the octave check's per-note floor on the odd partials (`PARITY_FLOOR`, tenor
# B-flat 2 at -3 dB): the search no longer keeps a near-octave reed there. At v39's f and ff
# breath (0.545-0.57) B-flat 2 plays -3 to -9 dB; at 0.47-0.52 its fundamental, +4.6 to +6.4 (its
# takes +1.7 to +7.2 at ff) and 1.5 dB louder; 0.535 is the octave. Every other note renders as
# v39's. Analysis 16.3
VERSIONS["v40"] = dict(parity_floor=True)
# v41 (round 13): the tenor's calibration curve below 178 Hz. Its 112 and 141 Hz points (+10 to
# +13 and +6 to +7 dB, v19) reach only the fundamentals of tenor 44-53, and they were fitted on
# renders that did not play those fundamentals: v5 (eq v6's +15.8 / +12.0) played tenor 50 mf
# and ff and 46 ff in the octave (heard 293 and 233 Hz, the fundamental -44 and -27 dB re the
# whole) and 46 mf near it (-24); v11 and v12 (eq v12, v14 = v19) played 46 mf and ff in the
# near-octave reed (-14 to -17), and each later calibration only moved the curve it had. Since
# v40 the notes play their fundamental and the curve lifts it: the engine's tenor 44-50 held
# fundamental -1 to -4 dB re the whole against its takes' -10 to -17 (44 and 46: 16 takes of
# SaxTimbre, VCSL and Good-sounds), the centroid 210-375 Hz against 450-620. v41 holds the curve
# at its 178 Hz point below 178 Hz (pooled and per class; no new number): the fundamental's
# share at 44 / 46, soft mid loud, -6 / -9 / -13 and -8 / -11 / -15 (takes -14 / -14 / -15 and
# -14 / -12 / -16). The balance of odd partials falls with the fundamental (46: +6 -> +2 dB; its
# takes -1.2 to +7.6). The turbulence per note (v22's `noise_note_db`) was fitted against the same
# inflated whole: with the fundamental gone the loudness law asks 0.7-6.5 dB more level of tenor
# 44-53 (`refinish_halitus.py` on the Rust voice), and the air between the partials rose with it
# (46 ff 2-4 kHz -38..-43 -> -36..-40, its takes -41..-47). The tenor's turbulence at 44-53 is
# moved down by the level the law added, per class (pp: pp and p; mf; ff: f and ff), so the air
# keeps its level re the note's. The tenor's notes over 53 move only under 178 Hz, where the
# curve also shapes their breath and attack (tenor 55 mf: -28 dB re the note over a 0.6 s render,
# 98 % of it under 200 Hz). Analysis 17.1
VERSIONS["v41"] = dict(eq="v41", noise_note_db={
    "alto": VERSIONS["v35"]["noise_note_db"]["alto"],
    "tenor": {"ff": [(44, -6.3), (45, -8.7), (46, -4.8), (47, -6.7), (48, -4.1), (49, -5.1), (50, -5.3), (51, -3.7), (52, -2.3), (53, -1.0), (54, 0.4), (55, 1.5), (60, 5.0), (70, -7.0)],
              "mf": [(44, 1.2), (45, -1.1), (46, 2.3), (47, 0.7), (48, 3.2), (49, 3.7), (50, 4.3), (51, 3.8), (52, 3.0), (53, 2.4), (54, 1.0), (55, 0.0), (60, 4.5), (65, -3.0), (70, 1.5)],
              "pp": [(44, 0.9), (45, -0.7), (46, 2.5), (47, 0.4), (48, 1.8), (49, 1.5), (50, 1.5), (51, 1.3), (52, 1.0), (53, 0.9), (54, 0.6), (55, 0.0), (60, 4.0), (65, 4.0), (70, -10.0)]}})
# v42 (round 14, a trial for v43's calibration): the tenor's mouthpiece cavity 1.2 times the missing
# apex's volume (1.4 since v1, never sized). Analysis 18.1
VERSIONS["v42"] = dict(mp_vol={"tenor": 1.2})
# v43: the tenor's calibration moved by the curve v42's renders ask (`deep.py calibrate-ex --per-class
# --pp-own` on modal:v42, every calibration note in its own register); the alto's is v41's.
# Analysis 18.1
VERSIONS["v43"] = dict(eq="v43")
# v44 (round 14 trial): the reed's own motion as a flow (Chaigne & Kergomard's -S_r dy/dt), its
# equivalent volume a share of the mouthpiece's (the cavity smaller by the same, so the volume the
# bore sees at low frequency is v41's): UNSW's tenor reed, 3.25 ml against the missing apex's 15.0 cm3.
VERSIONS["v44"] = dict(mp_vol=None, eq="v41", reed_flow={"tenor": 0.217, "alto": 0.217})
# v45 (round 15): the reed under the player's lip, per register, and the flow its own motion
# displaces (round 14's missing piece at B-flat 2). The reed's resonance and the growth of its
# stiffness with the lip's load are Tonetti & Piana's (2025, a tenor reed under an artificial lip,
# CC BY 3.0): 1.53 kHz at 250 g to 1.78 kHz at 1000 g, the load taken from the lightest at the
# bottom note to the heaviest at the top (players bite harder up high; no measurement per register
# was found). Its damping twice that foam lip's (q_r 0.22-0.31; v1-v44 2 kHz, 0.6) and its
# equivalent volume 0.085 x the missing apex at 250 g, shrinking as the reed stiffens, are fitted to
# the takes (analysis 19.1; 0.085 is also UNSW's 3.25 ml tenor reed scaled from a bare reed to a
# lipped one). The cavity stays v41's 1.4: the reed's volume is added to it, not taken from it.
VERSIONS["v45"] = dict(reed_flow=None, mp_vol={"tenor": 1.485, "alto": 1.485}, reed_reg={
    "tenor": {"lip": [(44, 250.0), (75, 1000.0)], "r": 0.085, "qx": 2.0},
    "alto": {"lip": [(49, 250.0), (80, 1000.0)], "r": 0.085, "qx": 2.0}})
# v46: the calibration moved by the curve v45's renders ask (`deep.py calibrate-ex --per-class
# --pp-own` on modal:v45), both instruments. Analysis 19.2
VERSIONS["v46"] = dict(eq="v46")
# v47: the breath law with the reed of v45: the tenor's palm keys at mf. Under v45 (and v41) tenor
# B-flat 4 mf at the class's breath (0.52) plays its bore's lower mode louder than the note (19-28 dB);
# the offset is the least breath, on a 0.02 grid, that holds each note clean (the note 10 dB or more
# over 0.4-0.9 f, every 0.5 s, 3 seeds of 3; `hold12.py`): 70 +0.02, 71 +0.06, 72 +0.04, none at 69
# and 73 (74 and 75 fall to the lower mode from 0.56). The alto's are v21's. Analysis 19.3
VERSIONS["v47"] = dict(gamma_note={**VERSIONS["v21"]["gamma_note"], "tenor": {
    "mf": [(69, 0.0), (70, 0.02), (71, 0.06), (72, 0.04), (73, 0.0)]}})
# v48 (round 17): the calibration per register. One curve over the range was fitted on B-flat 2's
# second harmonic at 141-283 Hz and took tenor 55-65's fundamentals 1-3 dB further under their takes
# (analysis 20.4); a curve fitted on each register's calibration notes alone, the low one to
# tenor 50 / alto 61 and the high one from tenor 55 / alto 66, straight between, held out tenor
# 5.86 / 5.99 -> 5.22 / 5.53 dB and alto 5.15 / 6.03 -> 4.70 / 5.59 (median / mean) when estimated
# from v46's residuals. **Not adopted** (LATEST stays v47): fitted for real, the tenor gains on every
# set (fresh 7.22 / 7.58 -> 4.92 / 5.73) but the alto loses (fresh 6.39 / 7.04 -> 7.08 / 7.43) and the
# battery 17 -> 27 (the air between the harmonics moves with the curve). Analysis 21.2
VERSIONS["v48"] = dict(eq="v48")
# v49 (round 18): v48's curves per register for the tenor alone (its fresh notes 7.22 / 7.58 -> 4.92 /
# 5.73 dB); the alto keeps v46's one curve (two calibration notes per register were too few).
# **Not adopted** (LATEST stays v47): the reference's battery 17 -> 23, and 23 again with the
# tenor's turbulence per note moved to the takes' air (`fit_air18.py`): the curve shapes the air
# between the harmonics with them, and a level per note cannot undo a shape. Analysis 22
VERSIONS["v49"] = dict(eq="v49")
# v50 (round 19): v49's curves per register on the partials only. The calibration's whole-range
# curve (v46's, unchanged) shapes the radiated note between its partials, where the air is, and the
# register's curve shapes lobes at each partial (`partial_comb`, a Gaussian of 0.05 f around k f):
# round 18 found the register curve reshaping the air with the partials. **Not adopted** (LATEST
# stays v47): the tenor's held-out 6.41 / 6.19 -> 5.73 / 5.61 dB and fresh 7.22 / 7.58 -> 6.05 / 6.73,
# but the battery 17 -> 24, its air read re the note's whole level, which the partials' curve moves.
# Analysis 23
VERSIONS["v50"] = dict(eq_partials=True)
# v51 (round 20): v50 with the air following the partials' level: each note's air between the
# partials raised or lowered by the change in its radiated partials' energy that the register curve
# makes, measured on renders per note and dynamic (`modal_sax_air-v51.json`, `air_db`), its shape
# the whole range's curve. A spectral template (1/k^n, n 2-8) missed the measured change by 2.5-3 dB
# RMS. **Not adopted** (LATEST stays v47): the tenor's held-out 6.41 / 6.19 -> 5.74 / 5.56 dB and
# fresh 7.22 / 7.58 -> 6.03 / 6.70, the battery 17 -> 18 (tenor 60 mf's attack peak 0.2-0.3 dB lower
# re its steady note, two seeds of six under the gate; 70 mf's air under 1 kHz on one seed). Analysis 24
VERSIONS["v51"] = dict(air_db="v51")
# v52 (round 21): v51 with the onset at the partials' level (`onset_follow`) and tenor 70 mf's air
# refitted on its takes (the file's `fix`: its air under 1 kHz -38.4 dB median against the takes'
# -42.1, the bore's lower mode 43-45 dB under the note: air, not a regime). It passes rule I here
# (the battery 16, the tenor's held-out 6.41 / 6.19 -> 5.74 / 5.56 and fresh 7.22 / 7.58 -> 6.03 /
# 6.69 dB), and its engine port is built and null at v47's data (`rust-work\r21\port-v52.patch`),
# but **not adopted** (LATEST stays v47): in the engine tenor B-flat 2 between f and ff reads its
# fundamental -18.5 dB re the harmonics, under round 13's guard (-18; the takes -10.5 to -17), the
# low register's loud curve (4 pairs) taking it 3 dB down. Analysis 25
VERSIONS["v52"] = dict(air_db="v52", onset_follow=True)
# v53 (round 22): v52 with the tenor's low register's loud curve held to its fundamental's share. The
# calibration's 112 Hz band reads h2-h3's spread as well as h1, and asked 3 dB less there where the
# fundamental re the harmonics (round 13's guard's measure) already sat under every loud take at
# 46: +3.5 dB at 112 Hz brings it to the takes' range (-16.1 to -6.1; v52 -19.6). The air measured
# again on it, 70 mf's fix kept (the high register is unchanged). Analysis 26
VERSIONS["v53"] = dict(eq="v53", air_db="v53")
# v54 (round 23): tenor B-flat 2 pp's air refitted on its takes: real air (the note 46-53 dB over the
# band under it), its 0.2-1 kHz air -41.2 dB median against the takes' -43.6 and -42.2 at most. The
# file's fix at 46 pp alone, sized until that median reaches the takes' highest: -1.0 dB moved it 0.5
# (the air term acts between the partials, the band holds their lobes too), -2.0 brings it to -42.2.
# Its 1-2 kHz air, 7 dB under the takes', is the noise's shape, not its level. Tenor 50 ff's (one loud
# take) is left. Analysis 27
VERSIONS["v54"] = dict(air_db="v54")
# v55 (round 24): the breath between the partials gets its own curve per instrument and class
# (`air_shape`, between the partials only), fitted on the calibration cells: the median over each
# class's cells of the takes' air less the model's in the battery's bands (0.2-1, 1-2, 2-4 kHz); the
# model's air was 3-7 dB dry at 1-2 kHz and up to 6 dB breathy under 1 kHz at mf. The level-matched
# air of v51-v54 stays. **Not adopted** (LATEST stays v54): the reference's battery 16 -> 14, but rule I
# fails: held out the tenor 5.74 / 5.55 -> 5.44 / 5.59 dB (9 of 19 cells better), the alto 5.56 / 6.65
# -> 5.68 / 6.73 (12 of 30); fresh the tenor 6.03 / 6.69 -> 5.75 / 6.94 (8 of 23), the alto 6.39 / 7.04
# -> 6.14 / 7.09 (20 of 48). Analysis 28
VERSIONS["v55"] = dict(air_shape="v55")
# v56 (round 25): v55's curve where one measure asks for it. The battery's three air bands put
# inside the spectral residual (17 third octaves + 3 air bands, RMS, model less takes: one number
# per cell, for fitting and judging); v55's curve scaled per instrument and class by 0, 0.5 or 1,
# the scale chosen on the calibration cells alone: the alto's loud class takes it whole, every
# other class none. Held out the alto 5.62 / 6.49 -> 5.62 / 6.45 dB (8 of its 10 loud cells
# better), fresh 6.50 / 6.85 -> 6.41 / 6.83 (13 of 16); the tenor's pick (pp whole) failed fresh
# and is not taken. Analysis 29
VERSIONS["v56"] = dict(air_shape="v56")
# v57 (round 25): alto F#5's air. The top notes the tuner plays on the scaled bore (a tuned scale
# over 1.3: alto 78-80, tenor 74-75 loud) sound the fingering's lower mode; the fingering's own mode
# then sits at ~1.7 f, between the first two partials, where the real body has no resonance, and
# the breath rang in it (alto 78 mf 1-2 kHz +16 dB over its takes). Its weight down by 0, 6, 12 or
# 20 dB, fitted on alto 78 alone (seeds 7 and 11, the one measure: 6.33 / 5.70 -> 5.71 / 5.55 dB at
# -6, -12 and -20 worse). Held out has no note on the scaled bore; fresh, read once, every one of
# the eight cells that play there is nearer its takes (alto 79-80 9.58 -> 8.65 ... 4.87 -> 4.77,
# tenor 74 ff 6.69 -> 6.26, 75 ff 5.41 -> 5.12). Analysis 29
VERSIONS["v57"] = dict(scaled_db=-6.0)
# v58 (round 25, after the owner's "ya suena casi igual que el real", analysis 31): the attack
# and the held note's motion, measured the same way on the takes and the model (`onset25.py`: the
# first 150 ms' excitation course and the modulation filterbank's 2-64 Hz depths, in JNDs),
# fitted on the calibration notes:
# - the alto at mf: the tongue's release lets a burst of air through, the turbulence +12 dB gone
#   in 30 ms (`onset_noise`: its first 40 ms too quiet and too dark against the takes'), and its
#   onset darker and longer where its takes' upper partials come 60-150 ms after the low ones
#   (6 dB an octave over 120 ms to its 70, back to v36's 3 / 80 ms by 73). The burst at f and ff
#   too passed rule I, but blunted the engine's alto A-flat 3 ff attack on one seed (its peak
#   2.9 -> 1.1 dB re the held note, the battery's BLUNT): kept to mf;
# - the colour's fast wander down in the first register (tenor x0.5, alto x0.6): the model's
#   2-16 Hz modulation there was 2-5 dB over its takes'.
# Held out and fresh (median / mean, JND): the alto's attack 7.05 / 8.32 -> 6.44 / 8.04 and
# 7.43 / 8.57 -> 6.90 / 8.35, its motion 3.64 / 3.85 -> 3.26 / 3.52 and 3.64 / 4.01 -> 3.50 / 3.89;
# the tenor's motion 3.13 / 3.53 -> 2.69 / 3.17 and 4.36 / 4.53 -> 3.85 / 3.89, its attack held
# (4.74 / 5.33 -> 4.74 / 5.32, 5.33 / 6.21 -> 5.33 / 6.20). The three cuts the owner
# approved (3 seeds): B-flat 2 f 13.06 -> 12.58, B3 mf 11.45 -> 11.30, B4 mf 11.67 -> 11.67 JND.
# The tenor's burst (+12 dB at f and ff, at mf from 50, gone by 71) took those cuts further
# (11.57 / 10.48 / 11.67) and its fresh notes too, but its held-out attack's mean went 5.33 ->
# 5.37 (one cell, A-flat 2 ff, 8.5 -> 11.0): not taken.
VERSIONS["v58"] = dict(
    onset_noise={"alto": {"mf": (12.0, 30.0)}},
    onset_colour={"alto": {"mf": [(56, 6.0, 120.0), (70, 6.0, 120.0), (73, 3.0, 80.0)]}, "tenor": {"mf": (3.0, 80.0)}},
    cwander_reg={"tenor": (0.5, 1.0), "alto": (0.6, 1.0)})
# v59 (round 25, part 3): the tenor's quiet start, its burst at mf alone (as the alto's: at f and
# ff the burst blunted the engine's alto A-flat 3 ff, so the loud class keeps none on both), from
# its 55, gone by 71 (B4 mf, an approved cut, as v58). From 50 instead, the reference's battery
# went 16 -> 17 (tenor D3 mf's 0.2-1 kHz air), so it starts at 55. Held out and fresh (median /
# mean, JND): the attack 4.74 / 5.32 -> 4.68 / 5.27 and 5.33 / 6.20 -> 5.26 / 6.15, the motion
# unmoved; A-flat 2 ff (the held-out cell v58's tenor burst lost) untouched; the three cuts
# 12.58 / 11.30 / 11.67 -> 12.58 / 10.48 / 11.67; the reference's battery 16, the same cells.
# Analysis 32
VERSIONS["v59"] = dict(
    onset_noise={"alto": {"mf": (12.0, 30.0)},
                 "tenor": {"mf": [(50, 0.0, 30.0), (55, 12.0, 30.0), (65, 12.0, 30.0), (71, 0.0, 30.0)]}})
# v60 (round 25, part 6): the alto's pp onset. Measured with pp and p apart (the soft class had pooled
# TinySOL's pp with Weresax's p; the model renders each): against p the model's attack was already near
# (3.6-5.4 JND), against pp 7-18. TinySOL's pp swells in slowly (h1 10-90 % in 130-670 ms, the upper
# partials 140-170 ms later on the low notes) where the model rose in 165-190 ms at every note with its
# partials together: the pp settle per note and a darker onset at the low pp notes alone (`settle`'s
# and `onset_colour`'s "p" kept apart from "pp", `dyn_entry`), fitted on the calibration cells, then
# held back where the engine's battery asked (61, 66 rose too slowly on its tuned breath, 78 too
# bluntly: the darkening above 61 was what slowed 66). A trial
# with the top notes' second partial -8 dB (`htrim`, v60a) closed the upper register's distance on
# held-out and fresh notes but put alto C#5's air over its takes (AIR at mf and ff): not taken.
# Analysis 35
VERSIONS["v60"] = dict(
    settle={"alto": {"pp": [(56, 0.8, 380.0), (61, 0.8, 150.0), (66, 0.8, 60.0), (68, 0.8, 200.0),
                            (73, 0.8, 200.0), (78, 0.8, 50.0)],
                     "p": (0.75, 100.0), "mf": (0.206, 90.0), "ff": (0.06, 80.0)},
            "tenor": {"mf": (0.206, 90.0), "ff": (0.06, 80.0)}},
    onset_colour={"alto": {"pp": [(56, 12.0, 250.0), (61, 6.0, 250.0), (64, 0.0, 250.0)], "p": (0.0, 80.0),
                           "mf": [(56, 6.0, 120.0), (70, 6.0, 120.0), (73, 3.0, 80.0)]},
                  "tenor": {"mf": (3.0, 80.0)}})
# v61 (round 25, part 6): the alto's top notes' second partial. From 72 up every class's h2 sits 10-25 dB
# over its takes' (h1 3-13 dB under): partial 2's lobe -8 dB from 73 to 76, -4 at 78 (its h2 3-13 dB over),
# none at 71 (`htrim`). Alone (v60a)
# it put alto C#5's air over its takes at mf and ff (the battery's AIR: its partials lower, its air re
# them higher); the turbulence at 73 then 3 dB lower at mf and ff (`noise_note_db`); at 78 -8 put the
# engine's F#5 ff air over its takes (its battery's AIR), -4 does not. Analysis 35
VERSIONS["v61"] = dict(
    htrim={"alto": {2: [(71, 0.0), (73, -8.0), (76, -8.0), (78, -4.0)]}},
    noise_note_db={
        "alto": {
            "ff": [(56, 3.5), (61, 4.0), (66, 2.0), (68, -3.0), (73, -7.0), (78, 0.5)],
            "mf": [(56, 0.0), (61, 3.5), (66, 2.5), (68, -0.5), (73, -15.0), (78, -15.0)],
            "pp": [(56, -3.0), (61, -11.5), (66, -5.0), (68, -19.5), (73, -24.0), (78, -8.0)],
        },
        "tenor": {
            "ff": [(44, -6.3), (45, -8.7), (46, -4.8), (47, -6.7), (48, -4.1), (49, -5.1), (50, -5.3),
                  (51, -3.7), (52, -2.3), (53, -1.0), (54, 0.4), (55, 1.5), (60, 5.0), (70, -7.0)],
            "mf": [(44, 1.2), (45, -1.1), (46, 2.3), (47, 0.7), (48, 3.2), (49, 3.7), (50, 4.3), (51, 3.8),
                  (52, 3.0), (53, 2.4), (54, 1.0), (55, 0.0), (60, 4.5), (65, -3.0), (70, 1.5)],
            "pp": [(44, 0.9), (45, -0.7), (46, 2.5), (47, 0.4), (48, 1.8), (49, 1.5), (50, 1.5), (51, 1.3),
                  (52, 1.0), (53, 0.9), (54, 0.6), (55, 0.0), (60, 4.0), (65, 4.0), (70, -10.0)],
        }})
# v62 (round 27): the alto's top pp onset. TinySOL's pp at 72-78 starts dark, its upper partials late; the
# model's first 60 ms sat 20-29 dB over it at 1-4 kHz (78 pp: +22 to +26, +1 by 150 ms; 73 pp: +22 to +29
# all through). v60's onset darkening stopped at 64; it comes back from 70: 0 at 70, 24 dB an octave at 73
# over 200 ms and at 78 over 80 ms, held past 78 (`onset_colour`'s pp per note; p, mf and ff untouched).
# 78's time is the one whose loudness rise matches its pp take (148-152 ms against 142; 200 ms read 306-372,
# 120 ms 180-192), fitted on the calibration's 73 and 78 pp. Calibration pp attack 9.88 -> 4.85 (73), 10.27
# -> 6.19 (78); held out 72 4.26 -> 3.89, 75 7.76 -> 7.21; fresh (read once) 71, 76, 77, 79, 80 nearer (79
# 12.73 -> 8.25, 80 13.25 -> 8.28), 74 farther (7.53 -> 9.03). A lower turbulence at the release first
# (the model's pre-tone noise 11 dB over the take's at 75 and 78 pp) raised that noise: not taken.
# Analysis 37
VERSIONS["v62"] = dict(
    onset_colour={"alto": {"pp": [(56, 12.0, 250.0), (61, 6.0, 250.0), (64, 0.0, 250.0), (70, 0.0, 200.0),
                                  (73, 24.0, 200.0), (78, 24.0, 80.0)],
                           "p": (0.0, 80.0), "mf": [(56, 6.0, 120.0), (70, 6.0, 120.0), (73, 3.0, 80.0)]},
                  "tenor": {"mf": (3.0, 80.0)}})
# v63 (round 28): the alto's p attack. Weresax, the only p source, plays a light tongued p (3.5-5 dB under
# its f, +1 to +3 dB of overshoot in its first 60 ms; its files are cut below the rise, both round robins
# and both microphones agree): h1 rises in 16-50 ms from 61 up. v62's p settled from 25 % over 100 ms
# (143-187 ms). The p settle 0.2 over 40 ms to 73; 78 keeps v62's (its p colour, too bright, read worse
# heard sooner: calibration, both round robins, every seed). Judged paired on seeds 11-13. Analysis 38.2
VERSIONS["v63"] = dict(
    settle={"alto": {"pp": [(56, 0.8, 380.0), (61, 0.8, 150.0), (66, 0.8, 60.0), (68, 0.8, 200.0),
                            (73, 0.8, 200.0), (78, 0.8, 50.0)],
                     "p": [(56, 0.2, 40.0), (73, 0.2, 40.0), (78, 0.75, 100.0)],
                     "mf": (0.206, 90.0), "ff": (0.06, 80.0)},
            "tenor": {"mf": (0.206, 90.0), "ff": (0.06, 80.0)}})
# v64 (round 29, analysis 39): the alto's mf at the top notes, the reed's rest opening (`rest_open`). The
# partial-5 hole at 70-77 is made in the reed's flow: just past the beating threshold the flow is nearly an
# even function of the pressure and its odd partials cancel (h2 as strong as h1; the vent, the radiation,
# the bore, the reed's resonance and a softer closure ruled out one at a time). The same mouth pressure
# nearer the closing pressure (the embouchure firmer): gamma x a, zeta / sqrt(a), the sound / a. One curve,
# 1 at 69 and 77, 1.18 from 71 to 75 (fitted on calibration 73 at seed 7: mf 11.94 -> 10.47 JND). The same
# curve at ff fitted 73 too but read worse on held-out 70 and 72 ff at three seeds of four: ff keeps v63's.
# The curve's first draw went down to 1.09 at 77: there 77 mf no longer spoke on its own bore but on the
# scaled bore's lower mode (scale 1.65, where 78 plays) while its p, f and ff stayed on the note's own, a
# change of instrument in the middle of a crescendo. 77 flips from a = 1.05 (1.04 holds; seeds 11-13), so
# the curve comes down as it goes up, 1.18 at 75, 1.09 at 76, 1 at 77: 77 keeps its partial-5 hole.
# The firmer reed left 73 mf's air between the partials 0.6-3.8 dB lower (the listener's DRY at 1-2 kHz on
# two seeds of four): the turbulence's knot at 73 mf 2 dB up (-15 -> -13), the least that clears it.
VERSIONS["v64"] = dict(rest_open={"alto": {"mf": [(69, 1.0), (70, 1.09), (71, 1.18), (75, 1.18), (76, 1.09),
                                                  (77, 1.0)]}})
VERSIONS["v64"]["noise_note_db"] = {
    "alto": {**VERSIONS["v61"]["noise_note_db"]["alto"],
             "mf": [(56, 0.0), (61, 3.5), (66, 2.5), (68, -0.5), (73, -13.0), (78, -15.0)]},
    "tenor": VERSIONS["v61"]["noise_note_db"]["tenor"]}
# v65 (round 31, a trial; REFUTED: tuned with the bend limit on alto 71 and tenor 66, 39 of 40 renders at
# every dynamic on seeds 7, 11-13 lost the octave or played aperiodic; docs/round51/sax.md, round 31 §6): the
# body's register vent at one place for the whole of its range. v1-v64 opened
# it at a fifth of each fingering's sounding length (0.08-0.14 m under the alto body's top): every
# fingering's second mode rose 18-67 c (alto 65-71) and 17-57 c (tenor 60-66) over its closed-vent place
# (`paper54.py`), and the tuner moved the tube back 57-77 c; alto written D5 sat 60 c over F#5 before
# tuning. Ukshini & Dirckx (Applied Acoustics 206, 109309, 2023), a Selmer alto under an artificial mouth,
# tuned on written F#5: written D5 30-40 c sharp under nearly every lip force and pressure, the vent
# being one place for D-G#. The rule: the vent sits where written D's own mode (with the reed's
# compliance) comes 30-40 c over written F#'s: alto 0.205 m (+28 c), 292 mm from this bore's tip. Ukshini
# & Dirckx (Acoustics 7(1) 15, 2025, CC BY 4.0) put that alto's D fingering's second-mode node at
# 320-335 mm from the tip and its body valve near it: 0.205 is 35 mm above it (at the node, 0.240 m, D
# comes 5 c over F#). The tenor (no measurement) by the same rule: 0.286 m (+33 c). The neck's vent stays.
VERSIONS["v65"] = dict(body_vent={"alto": 0.205, "tenor": 0.286})
# v66 (round 31, a candidate; REFUTED on its first render, seed 7: alto 71 mf at the -50 c bound still +15.7 c
# sharp (the paper said -11..-17 c), tenor 66 mf aperiodic at +331 c with no scale found (the paper said it
# speaks at -31..-36); the predictor, mode 2's shift alone, is what failed; round 31 §6): the
# mouthpiece cavity from the published texts, and the body's vent placed again on that bore.
# - The cavity plus the reed: the middle of Chen, Smith & Wolfe 2009's soprano total (Acoustics
#   Australia 37:18; a 2.25 cm3 mouthpiece and a 1.2-1.9 cm3 reed against a 3.35 cm3 missing cone:
#   1.03-1.24 x the apex), 1.135; less the reed's 0.085, a cavity of 1.05 (was 1.4, never sized).
#   Nederveen's rule (the real and fictitious cavities about the truncation's volume) agrees. The
#   check, not the source: the UNSW tenor's first-register f2/2f1 (reed removed, median +24.8 c)
#   meets the model's bare at 1.04-1.05 (1.4 sat 47 c flat of it). Open: the model's f2/2f1 rises
#   across the register where the measured one dips (-23..+18 c about the median).
# - The body vent where written D5 sounds 30-40 c over F#5 (Ukshini & Dirckx 2023) on that bore:
#   0.175 m alto, 0.24 m tenor. The 2025 paper's order (the valve nearest D's node) is not met.
VERSIONS["v66"] = dict(mp_vol={"alto": 1.135, "tenor": 1.135}, body_vent={"alto": 0.175, "tenor": 0.24})
LATEST = "v64"

# v13's release: (dB, ms after the breath starts to fall) per dynamic class, the median over
# the calibration sets' matched takes (`rel_stats`: loud 24 takes, mid 13, soft 19), made
# monotone; after the last point the level goes on at the last segment's slope to -70 dB
REL_CURVE = {
    "loud": ((0, 0), (-3, 38), (-6, 65), (-10, 85), (-15, 105), (-20, 133), (-30, 280), (-40, 385), (-50, 480), (-60, 525)),
    "mid": ((0, 0), (-3, 110), (-6, 150), (-10, 225), (-15, 277), (-20, 335), (-30, 425), (-40, 528), (-50, 608), (-60, 705)),
    "soft": ((0, 0), (-3, 315), (-6, 425), (-10, 510), (-15, 1095), (-20, 1325), (-30, 1558), (-40, 1700), (-50, 2075)),
}
# v27: the release of the anechoic Iowa alto takes (no room), (dB, ms) from the breath's
# first easing: the level (20 ms frames) re steady, aligned where it first falls 20 dB under
# and stays, read 700 ms before to 150 ms after; the median over the odd MIDI notes (ff: the
# 16 separate pitches; mf, pp: the 1997 chromatic runs cut at their silences, 16 each), the
# even ones kept to check it (within 1.4 dB to -40 dB; analysis 10.7, `rel_iowa.py`)
REL_IOWA = {
    "loud": ((0, 0), (-0.8, 200), (-2.7, 400), (-4.6, 500), (-7.9, 600), (-11.7, 650), (-15.7, 680), (-19.8, 700), (-25.3, 720), (-36.1, 750), (-44.0, 800), (-50.6, 850)),
    "mid": ((0, 0), (-0.4, 200), (-1.9, 400), (-3.4, 500), (-7.0, 600), (-11.5, 650), (-16.1, 680), (-20.3, 700), (-25.9, 720), (-30.6, 750), (-36.3, 800), (-39.7, 850)),
    "soft": ((0, 0), (-1.5, 200), (-4.5, 400), (-7.9, 500), (-10.8, 600), (-13.0, 650), (-16.7, 680), (-19.9, 700), (-24.4, 720), (-31.9, 750), (-35.8, 800), (-39.0, 850)),
}

# ... and the breath that makes the rendered level follow it: the colour follows the breath, so
# the level falls faster than the breath (alto C-sharp 4 mf: -7.6 dB 500 ms in, where the takes
# are at -3.4). Each knot moved by the median shortfall over eight notes (alto 56, 61, 68, 73,
# tenor 50, 55, 60, 65) until the rendered level's median is within 0.1 dB of REL_IOWA at
# every knot (`relfit.py`, drift and sag off; the notes spread 1-13 dB about it, the loud
# class most)
REL_IOWA_BREATH = {
    "loud": ((0.0, 0), (-0.4, 200), (-1.5, 400), (-2.7, 500), (-4.9, 600), (-7.9, 650), (-11.4, 680), (-15.1, 700), (-20.5, 720), (-31.7, 750), (-38.8, 800), (-45.3, 850)),
    "mid": ((0.0, 0), (-0.3, 200), (-1.1, 400), (-1.8, 500), (-4.6, 600), (-8.6, 650), (-13.1, 680), (-16.7, 700), (-23.1, 720), (-27.4, 750), (-33.2, 800), (-36.3, 850)),
    "soft": ((0.0, 0), (-1.1, 200), (-3.6, 400), (-6.7, 500), (-9.3, 600), (-11.3, 650), (-15.3, 680), (-18.1, 700), (-22.8, 720), (-31.0, 750), (-34.2, 800), (-37.3, 850)),
}


def rel_curve(dyn, release_s=None, table=None):
    """(dB, s) knots of v13's release for a dynamic, carried on to -70 dB. With `release_s`
    the curve's time is scaled so that it reaches -40 dB that many seconds after the breath
    starts to fall: how long a player takes to let go is the player's (`listen.py` copies it
    from each take with the held length; the curve's shape stays the class's). With
    `table="iowa"` (v27) the knots are REL_IOWA_BREATH's and `release_s` is not used."""
    k = np.array((REL_IOWA_BREATH if table == "iowa" else REL_CURVE)[CLASS[dyn]], float)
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
    stl = None
    bl_ = blm = None
    t_on, t_off = PRE, PRE + dur
    t_rel = t_on + p["tongue_ms"] / 1000 if p["attack"] == "tongue" else t_on
    env = np.clip((t - t_on) / p["t_attack"], 0, 1)
    if p["attack"] == "tongue":   # the pressure builds behind the tongue, overshoots, settles
        env = env * (1 + p["overshoot"] * np.exp(-np.maximum(t - t_rel, 0) / 0.04))
    if p["release"] in ("taper", "taper_tail", "curve"):
        if p["release"] == "curve":   # v13: the measured level curve of the class
            kd, ks = rel_curve(dyn, None if p["rel_table"] == "iowa" else p.get("release_s"), p["rel_table"])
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
        st_ = dyn_entry(p["settle"], dyn)
        if st_ and st_[0]:        # v34: the breath settles after the tongue lets it go (a, ms)
            stl = 1.0 - st_[0] * np.exp(-np.maximum(t - t_rel, 0.0) / (st_[1] / 1000))
            breath = breath * stl
        bl_ = (p.get("bloom") or {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
        if bl_ and (bl_[0] or bl_[1]):   # r11: the held note blooms, then relaxes (level, colour, ms, ms)
            u_ = np.clip((t - t_rel - bl_[2] / 1000) / ((bl_[3] - bl_[2]) / 1000), 0.0, 1.0)
            blm = 0.5 + 0.5 * np.cos(np.pi * u_)
            breath = breath * (1.0 + bl_[0] * blm)
        sg_ = (p.get("settle_gamma") or {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
        if sg_ and sg_[0]:        # r9 trial: the mouth pressure itself settles after the tongue
            gamma = gamma * (1.0 - sg_[0] * np.exp(-np.maximum(t - t_rel, 0.0) / (sg_[1] / 1000)))
    else:
        rel = np.clip(1 - (t - t_off) / p["t_release"], 0, 1)
        gamma = g0 * env * rel
        breath = env * rel
    zeta = np.full(n, p["zeta"])
    zs_ = p.get("zeta_start")
    if zs_ and zs_[0]:            # r13 trial: the reed's resting opening at the tongue's release
        zeta = zeta * (1.0 + zs_[0] * np.exp(-np.maximum(t - t_rel, 0.0) / (zs_[1] / 1000)))
    rng = seed
    nr = int((PRE + dur + p["noise_tail"]) * sr) if p["noise_tail"] is not None else None

    def slow(v, which):           # v17: the wander's part above `fluct_lp` Hz taken out
        if not p["fluct_lp"] or which not in p["fluct_lp_on"]:
            return v
        from scipy import signal
        return signal.sosfiltfilt(signal.butter(2, p["fluct_lp"], fs=sr, output="sos"), v)
    held = np.ones(n)             # v29: the held note's slow course (the wander and the drift)
    sagf = None
    if p["fluct_gamma"]:
        wander = p["fluct_gamma"] * held_draw(lambda k, s: slow(pink(k, rng + 1 + s, p["fluct_hi"], sr), "gamma"), n, nr, sr)
        gamma = gamma * (1 + wander)
        breath = breath * (1 + wander)
        held = held * (1 + wander)
    if p["drift_db"]:             # the player's slow shaping of the held note: the level (and the
        # colour that follows the breath) drifts under `drift_hz`, `drift_db` rms; the loop's
        # gamma is left alone (a breath that moved the reed this much would leave the note's
        # window, M38). Drawn at 100 Hz and interpolated: a 0.3 Hz filter at 96 kHz is ill-posed
        from scipy import signal

        def drift(k, s):
            if p["drift_lead"]:   # v30: a stationary draw, as the engine's (`drift_lead`)
                L = int(p["drift_lead"] * 100)
                m = int(np.ceil(k / sr * 100)) + 2 * L
                dv = np.random.default_rng(rng + 8 + s).standard_normal(m)
                dv = signal.sosfiltfilt(signal.butter(2, p["drift_hz"], fs=100.0, output="sos"), dv)
                dv = (dv / (np.std(dv) + 1e-12))[L:m - L]
                return np.interp(np.arange(k) / sr, np.arange(len(dv)) / 100.0, dv)
            m = int(np.ceil(k / sr * 100)) + 200
            dv = np.random.default_rng(rng + 8 + s).standard_normal(m)
            dv = signal.sosfiltfilt(signal.butter(2, p["drift_hz"], fs=100.0, output="sos"), dv)[100:m - 100]
            dv = dv / (np.std(dv) + 1e-12)
            return np.interp(np.arange(k) / sr, np.arange(len(dv)) / 100.0, dv)
        dfac = 10 ** (p["drift_db"] * held_draw(drift, n, nr, sr) / 20)
        breath = breath * dfac
        held = held * dfac
    if p["drift_slope"]:          # v24: the held note sags, as the takes' do (dB/s over the held
        # part, turned about its middle so that the held level is the class's; held past both ends)
        sagf = 10 ** (p["drift_slope"] * (np.clip(t - t_on, 0.0, dur) - 0.5 * dur) / 20)
        breath = breath * sagf
    # what the colour follows, re the level's breath (None: the same breath, every version to
    # v27 to the bit). v28: not the sag. v29: of the held note's slow course (the breath's wander
    # and the drift) only the share `colour_hold`; the attack, the accent and the release keep
    # the whole law
    cmul = None
    k_hold = p["colour_hold"]
    if k_hold != 1.0 or (sagf is not None and not p["sag_colour"]):
        cmul = (1.0 + k_hold * (held - 1.0)) / held
        if sagf is not None and not p["sag_colour"]:
            cmul = cmul / sagf
    sc_ = p["settle_colour"]
    if isinstance(sc_, dict):
        sc_ = sc_.get({"p": "pp", "f": "ff"}.get(dyn, dyn), True)
    if stl is not None and not sc_:
        cmul = (1.0 if cmul is None else cmul) / stl
    if blm is not None and bl_[1] != bl_[0]:   # r11: the colour's share of the bloom
        cmul = (1.0 if cmul is None else cmul) * (1.0 + bl_[1] * blm) / (1.0 + bl_[0] * blm)
    if p["fluct_zeta"]:
        zeta = zeta * (1 + p["fluct_zeta"] * held_draw(lambda k, s: slow(pink(k, rng + 2 + s, p["fluct_hi"], sr), "zeta"), n, nr, sr))
    if p["zeta_drift"]:           # r25 trial: the lip's own slow drift (the player's voicing), drawn
        # as the breath's drift (stationary, under `drift_hz`) but on its own seed: the reed's
        # opening moves the colour against the level by a ratio of its own, the breath by the law's
        from scipy import signal as _sz

        def zdrift(k, s):
            L = int((p["drift_lead"] or 30.0) * 100)
            m = int(np.ceil(k / sr * 100)) + 2 * L
            dv = np.random.default_rng(rng + 14 + s).standard_normal(m)
            dv = _sz.sosfiltfilt(_sz.butter(2, p["drift_hz"], fs=100.0, output="sos"), dv)
            dv = (dv / (np.std(dv) + 1e-12))[L:m - L]
            return np.interp(np.arange(k) / sr, np.arange(len(dv)) / 100.0, dv)
        zeta = zeta * (1 + p["zeta_drift"] * held_draw(zdrift, n, nr, sr))
    cents = np.zeros(n)
    if p["fluct_cents"]:
        cents += p["fluct_cents"] * held_draw(lambda k, s: slow(pink(k, rng + 3 + s, p["fluct_hi"], sr), "cents"), n, nr, sr)
    if p["flutter_cents"]:
        cents += p["flutter_cents"] * held_draw(lambda k, s: band_noise(k, rng + 5 + s, 8.0, 25.0, sr), n, nr, sr)
    if p["jitter_cents"]:         # cycle to cycle: the turbulence's push on each period
        cents += p["jitter_cents"] * held_draw(lambda k, s: band_noise(k, rng + 6 + s, 40.0, 1500.0, sr), n, nr, sr)
    if p["vib_cents"]:
        vib = vib_wave(t, p)
        cents += p["vib_cents"] * vib
        zeta = zeta * (1 + p["vib_zeta"] * vib)
    if p["glide_cents"]:
        cents += p["glide_cents"] * np.exp(-np.maximum(t - t_rel, 0) / (p["glide_ms"] / 1000))
    noise = max(p["noise"], p["seed_noise"]) * held_draw(lambda k, s: band_noise(k, rng + 4 + s, p["noise_band"][0], p["noise_band"][1], sr), n, nr, sr)
    on_ = (p["onset_noise"] or {}).get(dyn) if isinstance(p["onset_noise"], dict) else p["onset_noise"]
    if on_ and isinstance(on_[0], (list, tuple)):      # per note: [(midi, dB, ms), ...]
        mi = p.get("_midi", 0)
        on_ = (float(np.interp(mi, [w[0] for w in on_], [w[1] for w in on_])),
               float(np.interp(mi, [w[0] for w in on_], [w[2] for w in on_])))
    if on_ and on_[0]:                       # r25 trial: the tongue's release lets a burst of air through (the
        # takes' first 40 ms brighter and louder than the reed's own start): the turbulence up by
        # A dB at the release, gone with tau ms
        noise = noise * 10 ** (on_[0] * np.exp(-np.maximum(t - t_rel, 0.0) / (on_[1] / 1000.0)) / 20)
    if p["aire_db"]:              # «Aire»: the player's choice of a breathier tone (the owner,
        # 18 Dec: "more airy, if one wants"): the turbulence in the reed channel, in dB. At 0 the
        # line is skipped and the render is v12's to the bit (test_winds_modal.Aire)
        noise = noise * 10 ** (p["aire_db"] / 20)
    tongue = None
    if p["attack"] == "tongue" and p["tongue_ms"]:
        tongue = np.clip((t - t_rel) / (p["tongue_open_ms"] / 1000), 0, 1)
        tongue = p["tongue_leak"] + (1 - p["tongue_leak"]) * tongue
    detune = 2 ** (cents / 1200) if np.any(cents) else None
    return gamma, zeta, noise, tongue, detune, breath, cmul


PRE = 0.1
_VOICES = {}


def geometry(inst, p=None):
    """The body for a version's parameters: v32's vent losses (`vent_loss`), v33's neck vent
    (`neck_vent`) and v42's mouthpiece volume (`mp_vol`, re the missing apex) on the instrument's
    dict."""
    g = dict(ALTO if inst == "alto" else TENOR)
    if p is not None and p.get("vent_loss"):
        g["reg_loss"] = True
    if p is not None and p.get("neck_vent"):
        g["neck_from"], g["neck_at"] = NECK_FROM, (p.get("neck_at") or NECK_AT)[inst]
    mv = p.get("mp_vol") if p is not None else None
    if mv is not None:
        g["mp_vol"] = mv.get(inst, g["mp_vol"]) if isinstance(mv, dict) else mv
    if p is not None and p.get("body_vent"):
        g["body_vent"] = p["body_vent"][inst]
    rf = reed_vol(p, inst)
    if rf:
        g["mp_vol"] = g["mp_vol"] - rf      # the reed's share of the volume moves to its motion
    return g


def reed_vol(p, inst):
    """The reed's equivalent volume re the missing apex (round 14 trial `reed_flow`; round 15's
    `reed_reg`: its value at the lightest lip of the table, the cavity's share), or 0."""
    rr = (p.get("reed_reg") or {}).get(inst) if p is not None else None
    if rr:
        return float(rr["r"])
    rf = p.get("reed_flow") if p is not None else None
    return float(rf.get(inst, 0.0) if isinstance(rf, dict) else (rf or 0.0))


# Round 15: a tenor reed (Legere 3) on its mouthpiece under an artificial lip, the lip's load (g)
# against the fitted one-mass reed: stiffness k_r (Pa/m), resonance (rad/s), damping ratio. Tonetti
# & Piana, "Imaging-based saxophone reed modelling", Forum Acusticum 2025 (CC BY 3.0), table 1.
REED_LIP = ((0.0, 6.01e6, 6.97e3, 3.95e-2), (250.0, 1.54e7, 9.59e3, 5.40e-2),
            (500.0, 1.50e7, 9.92e3, 6.24e-2), (750.0, 1.78e7, 1.04e4, 6.27e-2),
            (1000.0, 1.95e7, 1.12e4, 7.71e-2))


def reed_at(p, inst, midi, x0):
    """(resonance Hz, q_r, the reed flow's time constant s) for a note. Without `reed_reg` the
    version's wr_hz and qr and round 14's `reed_flow`. With it (round 15 trial): the lip's load
    interpolated over the note from `reed_reg[inst]["lip"]` [(midi, g), ...], the reed of REED_LIP at
    that load (q_r = 2 zeta), and its equivalent volume `r` (re the missing apex) at the table's
    lightest playing load (250 g) scaled by that load's stiffness over the note's."""
    rr = (p.get("reed_reg") or {}).get(inst)
    if not rr:
        return p["wr_hz"], p["qr"], reed_vol(p, inst) * x0 / 3.0 / C_AIR
    ms, gs = zip(*rr["lip"])
    load = float(np.interp(midi, ms, gs))
    tab = np.array(REED_LIP)
    kr = float(np.interp(load, tab[:, 0], tab[:, 1]))
    w = float(np.interp(load, tab[:, 0], tab[:, 2]))
    z = float(np.interp(load, tab[:, 0], tab[:, 3]))
    q = 2.0 * z * float(rr.get("qx", 1.0))
    return w / (2 * np.pi), q, float(rr["r"]) * (1.54e7 / kr) * x0 / 3.0 / C_AIR


def voice(midi, inst, p=None):
    g = geometry(inst, p)
    k = (midi, inst, bool(g["reg_loss"]), g["neck_from"], g["neck_at"], g["mp_vol"], g.get("body_vent"))
    if k not in _VOICES:
        _VOICES[k] = Voice(midi, inst, g)
    return _VOICES[k]


EQ_FILE = Path(__file__).resolve().parent / "modal_sax_eq.json"


TILT_TOP = 6000.0


PARTIAL_LOBE = 0.05   # v50: the partials' lobes, a Gaussian of this share of the note's frequency


def partial_comb(fr, f0):
    """v50: 1 at each partial k f0 (to the top), falling as a Gaussian of PARTIAL_LOBE f0 around it,
    0 between them: where the partials are and the air between them is not."""
    k = np.arange(1, int(fr[-1] / f0) + 2)
    d = fr[:, None] - k[None, :] * f0
    return np.clip(np.exp(-0.5 * (d / (PARTIAL_LOBE * f0)) ** 2).sum(axis=1), 0.0, 1.0)


def partials_db(p, inst, midi, dyn):
    """v51: the change in a note's radiated partials' energy (dB) that the register curve makes,
    measured on renders (`modal_sax_air-<name>.json`, per dynamic, straight between the notes);
    0 without a table."""
    name = p.get("air_db")
    if not name:
        return 0.0
    d = json.loads((Path(__file__).resolve().parent / f"modal_sax_air-{name}.json").read_text(encoding="utf-8"))
    rows = (d.get(inst) or {}).get(dyn)
    if not rows:
        return 0.0
    return float(np.interp(midi, [r[0] for r in rows], [r[1] for r in rows]))


def air_db(p, inst, midi, dyn):
    """v51: the air's level (dB) for a note: its partials' change (`partials_db`); v52: plus the
    file's `fix` at that note and dynamic, refitted on the calibration notes' takes."""
    name = p.get("air_db")
    if not name:
        return 0.0
    d = json.loads((Path(__file__).resolve().parent / f"modal_sax_air-{name}.json").read_text(encoding="utf-8"))
    fix = dict(map(tuple, ((d.get("fix") or {}).get(inst) or {}).get(dyn) or []))
    return partials_db(p, inst, midi, dyn) + float(fix.get(midi, 0.0))


AIR_BANDS = (447.2, 1414.2, 2828.4)   # v55: the battery's air bands' centres (0.2-1, 1-2, 2-4 kHz)


def air_shape(p, inst, dyn):
    """v55: the air's own curve for an instrument and class, (fc, dB) at AIR_BANDS (held beyond,
    straight between in log frequency), from `modal_sax_airshape-<name>.json`; None without one."""
    name = p.get("air_shape")
    if not name:
        return None
    d = json.loads((Path(__file__).resolve().parent / f"modal_sax_airshape-{name}.json").read_text(encoding="utf-8"))
    rows = (d.get(inst) or {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    return (np.array(AIR_BANDS), np.array(rows, float)) if rows else None


def tilt_filter(v, s_db_oct, eq=None, air=None, trim=None):
    """The radiation FIR with a tilt of s dB an octave above the note (re the note's
    fundamental, held flat above TILT_TOP: a tilt carried to 24 kHz lifts the reed's clicks
    above the bore's cut-off by tens of dB) and, if given, the calibration curve eq = (fc, dB)
    by partial frequency. v50: eq = (fc, dB, dB_partials) shapes the air between the partials by
    the first curve and the partials by the second (`partial_comb`). v55: `air` = (fc, dB), the air's
    own curve, between the partials only."""
    fr = np.arange(NFIR // 2 + 1) * SR / NFIR
    g = s_db_oct * np.log2(np.clip(fr, v.f, max(TILT_TOP, v.f)) / v.f)
    if eq is not None:
        lf = np.log2(np.maximum(fr, 20.0))
        g = g + np.interp(lf, np.log2(eq[0]), eq[1])
        if len(eq) >= 3:
            comb = partial_comb(fr, v.f)
            dg = np.interp(lf, np.log2(eq[0]), eq[2]) - np.interp(lf, np.log2(eq[0]), eq[1])
            g = g + comb * dg
            if len(eq) == 4 and eq[3]:          # v51: the air at the partials' level
                g = g + (1.0 - comb) * eq[3]
    if air is not None:
        g = g + (1.0 - partial_comb(fr, v.f)) * np.interp(np.log2(np.maximum(fr, 20.0)), np.log2(air[0]), air[1])
    for k, db in (trim or ()):    # r25 part 6: partial k's own lobe moved by db (`htrim`)
        g = g + db * np.exp(-0.5 * ((fr - k * v.f) / (PARTIAL_LOBE * v.f)) ** 2)
    H = v.H * 10 ** (g / 20)
    ir = np.fft.irfft(H, NFIR)
    tail = NFIR // 4
    ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
    return ir / np.max(np.abs(np.fft.irfft(v.H, NFIR)))


def tilt_bands(v, s_db_oct, eq=None, air=None, trim=None):
    """[(octave L, FIR)]: tilt_filter's response split by triangular weights in log2(f / f0)
    centred on whole octaves 0..L_top (L_top: TILT_TOP's octave), the first and last bands
    holding everything beyond them; the FIRs sum to tilt_filter's."""
    fr = np.arange(NFIR // 2 + 1) * SR / NFIR
    x = np.log2(np.clip(fr, v.f, max(TILT_TOP, v.f)) / v.f)
    top = int(np.ceil(x.max()))
    H = np.fft.rfft(tilt_filter(v, s_db_oct, eq, air, trim))
    out = []
    for L in range(top + 1):
        wgt = np.clip(1.0 - np.abs(x - L), 0.0, 1.0)
        if L == top:
            wgt = np.where(x >= L, 1.0, wgt)
        out.append((L, np.fft.irfft(H * wgt, NFIR)))
    return out


def dyn_entry(table, dyn):
    """A dynamic's entry of a per-class table: its own (r25 part 6: "p" apart from "pp" where the
    table has one), else its class's (p -> pp, f -> ff)."""
    t = table or {}
    return t[dyn] if dyn in t else t.get({"p": "pp", "f": "ff"}.get(dyn, dyn))


def htrim(p, inst, midi):
    """r25 part 6: [(k, dB)] for a note: partial k's lobe moved by dB, the dB per partial straight
    between notes (`htrim`: {inst: {k: [(midi, dB), ...]}}, held flat past the ends)."""
    t = (p.get("htrim") or {}).get(inst) or {}
    out = [(int(k), float(np.interp(midi, [q[0] for q in pts], [q[1] for q in pts]))) for k, pts in t.items()]
    return [(k, d) for k, d in out if d]


def eq_file(which=True):
    """The calibration curve's file: v6's `modal_sax_eq.json` (eq=True), or a later
    calibration's own file (eq="v9" -> modal_sax_eq-v9.json), so a recalibration never changes
    an earlier version's render."""
    return EQ_FILE if which is True else EQ_FILE.with_name(f"modal_sax_eq-{which}.json")


CLASS = {"pp": "soft", "p": "soft", "mf": "mid", "f": "loud", "ff": "loud"}


def load_eq(inst, which=True, dyn=None, midi=None, split=False):
    """(fc, dB) of a calibration curve; a file with a curve per dynamic class (`by_class`, v12)
    gives the class's where it has one, the pooled one otherwise. v48: a file with a curve per
    register (`by_register`: "low" and "high", each fitted on its own calibration notes) gives
    the low one up to `from` and the high one from `to`, straight between by the note (`midi`;
    without it, the whole range's curve)."""
    f = eq_file(which)
    if not f.exists():
        return None
    d = json.loads(f.read_text(encoding="utf-8")).get(inst)
    if not d:
        return None

    def pick(c):
        bc = c.get("by_class") or {}
        return np.array(bc.get("pp") if dyn == "pp" and "pp" in bc else bc.get(CLASS.get(dyn), c["db"]), float)
    br = d.get("by_register")
    if br and midi is not None:
        w = float(np.clip((midi - br["from"]) / (br["to"] - br["from"]), 0.0, 1.0))
        reg = (1.0 - w) * pick(br["low"]) + w * pick(br["high"])
        if split:              # v50: the whole range's curve for the air, the register's for the partials
            return np.array(d["fc"], float), pick(d), reg
        return np.array(d["fc"], float), reg
    return np.array(d["fc"], float), pick(d)


def rest_open(p, inst, midi, dyn):
    """Round 29 (analysis 39): the reed's rest opening re the version's, as the factor a it divides the
    opening by (the embouchure firmer: a > 1). The closing pressure falls with the opening, so the same
    mouth pressure is a times nearer it (gamma x a), the reed channel's flow coefficient goes as the
    root of the opening over its stiffness (zeta / sqrt(a)), and the pressures, in units of the closing
    pressure, come out a times smaller (the sound / a). `rest_open`: {inst: {class: [(midi, a), ...]}},
    straight lines between the points, 1 outside; p reads pp's row, f ff's. None: 1 everywhere."""
    ro = (p.get("rest_open") or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    if not ro:
        return 1.0
    return float(np.interp(midi, [w[0] for w in ro], [w[1] for w in ro], left=1.0, right=1.0))


def gamma_offset(p, midi, inst, dyn):
    """v21: the mouth pressure per note, an offset on the class's (`gamma_note`: [(midi, d
    gamma), ...] per instrument and class; the soft second register needs a firmer breath)."""
    gn = (p["gamma_note"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    return float(np.interp(midi, [w[0] for w in gn], [w[1] for w in gn])) if gn else 0.0


def synth(midi, dyn, dur, p, scale=1.0, inst="alto", seed=1, gamma_scale=1.0):
    """One render at SR (not tuned): the loop at OS x SR, decimated, radiated; with v3 on, the
    level follows the breath; with v5, the colour follows the dynamic and the breath."""
    from scipy import signal
    v = voice(midi, inst, p)
    sr2 = SR * OS
    tail = rel_curve(dyn, None if p["rel_table"] == "iowa" else p.get("release_s"), p["rel_table"])[1][-1] + 0.1 if p["tail_s"] == "auto" else p["tail_s"]
    n = int((PRE + dur + tail) * sr2)
    nr = int((PRE + dur + p["noise_tail"]) * sr2) if p["noise_tail"] is not None else None
    nro = -(-nr // OS) if nr else None                # the same at SR, after the decimation
    nn = (p["noise_note_db"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    nd = 0.0
    if nn:                        # v22: the turbulence per note, [(midi, dB), ...] per class,
        # straight lines between the points (held flat past the ends). The jitter is the
        # turbulence's push on each period, so it follows the turbulence down (never above
        # v16's 0.2 cents, where its grain was measured)
        nd = float(np.interp(midi, [q[0] for q in nn], [q[1] for q in nn]))
        if nd < 0 and p["jitter_cents"]:
            p = dict(p, jitter_cents=p["jitter_cents"] * 10 ** (nd / 20))
    dg = gamma_offset(p, midi, inst, dyn)
    if dg:
        p = dict(p, gamma=dict(p["gamma"], **{dyn: p["gamma"][dyn] + dg}))
    wn = (p["wander_note"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    if wn:                        # v24: the lip's and the breath's wander per note and class,
        # [(midi, zeta scale, gamma scale), ...] on fluct_zeta and fluct_gamma
        ms = [w[0] for w in wn]
        p = dict(p, fluct_zeta=p["fluct_zeta"] * float(np.interp(midi, ms, [w[1] for w in wn])),
                 fluct_gamma=p["fluct_gamma"] * float(np.interp(midi, ms, [w[2] for w in wn])))
    wr = (p["wander_reg"] or {}).get(inst)
    if wr:                                    # r25 trial: the held note's motion per register
        k = wr[0] if v.register == 1 else wr[1]
        p = dict(p, fluct_zeta=p["fluct_zeta"] * k, fluct_gamma=p["fluct_gamma"] * k)
    if p["settle"] and inst in p["settle"]:   # r9: the settle per instrument
        p = dict(p, settle=p["settle"][inst])
    def _per_note(v_):
        return isinstance(v_, (list, tuple)) and len(v_) > 0 and isinstance(v_[0], (list, tuple))
    if p["settle"] and any(_per_note(v_) for v_ in p["settle"].values()):
        # r25 part 6: a class's settle per note, [(midi, a, ms), ...] straight between the notes
        p = dict(p, settle={d_: (tuple(float(np.interp(midi, [w[0] for w in v_], [w[i] for w in v_])) for i in (1, 2))
                                 if _per_note(v_) else v_) for d_, v_ in p["settle"].items()})
    if p["bloom"]:                            # r11: the bloom per instrument
        p = dict(p, bloom=p["bloom"].get(inst))
    if p["onset_noise"]:          # r25 trial: the burst per instrument and note
        onz = p["onset_noise"]
        p = dict(p, _midi=midi, onset_noise=onz.get(inst) if isinstance(onz, dict) and inst in onz else onz)
    gamma, zeta, noise, tongue, detune, breath, cmul = controls(n, sr2, dur, dyn, p, seed)
    gamma = gamma * gamma_scale
    ro = rest_open(p, inst, midi, dyn)
    if ro != 1.0:                 # round 29: the reed's rest opening (gamma x a, zeta / sqrt(a))
        gamma = gamma * ro
        zeta = zeta / math.sqrt(ro)
    if p["gamma2"] != 1.0 and v.register == 2:   # r25 trial: the second register nearer its threshold
        gamma = gamma * p["gamma2"]
    top = p["voice_top"][inst] if isinstance(p["voice_top"], dict) else p["voice_top"]
    if top == "lattice":          # v25: the lattice's cutoff, computed from this body (Benade)
        top = v.lattice_fc()
    C = v.C
    fdb = p["first_db"][inst] if isinstance(p["first_db"], dict) else p["first_db"]
    if fdb and v.register == 1:   # v15: the note's own resonance against the next
        C = C.copy()
        C[v.i_note] *= 10 ** (fdb / 20)
    fdb2 = p["first_db2"][inst] if isinstance(p["first_db2"], dict) else p["first_db2"]
    if fdb2 and v.register == 2:  # r25 trial: the note's own resonance in the second register
        C = C.copy()
        C[v.i_note] *= 10 ** (fdb2 / 20)
    if p["scaled_db"] and scale > 1.3:   # r25 trial: on the scaled bore (the top notes' lower mode
        # plays the note) the fingering's own mode sits at ~1.7 f, between the first two partials,
        # where no resonance of the real body is: its strength, dB
        C = C.copy()
        C[v.i_note] *= 10 ** (p["scaled_db"] / 20)
    trim = (p["noise_trim_db"] or {}).get(inst, {}).get(dyn, 0.0)
    if isinstance(trim, (tuple, list)):   # (dB, from, to): none at MIDI <= from, all from `to` up
        trim = trim[0] * float(np.clip((midi - trim[1]) / (trim[2] - trim[1]), 0.0, 1.0))
    if trim:                      # v16: the breath noise per instrument and dynamic (dB)
        noise = noise * 10 ** (trim / 20)
    if nd:                        # v22: the turbulence per note (its jitter: before `controls`)
        noise = noise * 10 ** (nd / 20)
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
    sr_ = (p["soft_reed"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    wr_hz, qr, tau = reed_at(p, inst, midi, v.horn.x0)
    P, U, X = loop(n, sr2, v.voiced(p["voicing"] if p["voicing2"] is None or v.register != 2 else p["voicing2"], top) * scale, v.Q, C, v.d, gamma, zeta, 2 * np.pi * wr_hz, qr,
                   noise=noise, tongue=tongue, detune=detune, lay=p["lay"], push=push,
                   contact=tuple(sr_) if sr_ else None, tract=tract_of(p, v, inst, midi),
                   reed_tau=tau)
    pm = signal.resample_poly(P, 1, OS)
    info = {"closed": float(np.mean(X[int(0.3 * sr2):int((PRE + dur) * sr2)] <= -0.999))}
    if not p["radiate"]:
        return pm, info
    bs = signal.sosfiltfilt(signal.butter(2, 30.0, fs=sr2, output="sos"), breath)[::OS][:len(pm)]
    r = bs - 1.0                                  # the breath re its held value
    cb = breath if cmul is None else breath * cmul   # what the colour follows (v28, v29)
    if p["law_hi"] < 30.0:                        # the colour follows only the breath's slow part
        rl = signal.sosfiltfilt(law_sos(p, sr2), cb)[::OS][:len(pm)] - 1.0
    elif cmul is None:
        rl = r
    else:
        rl = signal.sosfiltfilt(signal.butter(2, 30.0, fs=sr2, output="sos"), cb)[::OS][:len(pm)] - 1.0
    eq = load_eq(inst, p["eq"], dyn, midi, split=p["eq_partials"]) if p["eq"] else None
    if eq is not None and len(eq) == 3 and p["air_db"]:
        eq = (*eq, air_db(p, inst, midi, dyn))
    air = air_shape(p, inst, dyn)
    trim = htrim(p, inst, midi)
    s0 = p["tilt"][dyn]
    cw = (p["colour_wander"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    cws = float(np.interp(midi, [w[0] for w in cw], [w[2] if len(w) > 2 else 0.0 for w in cw])) if cw else 0.0
    cw = float(np.interp(midi, [w[0] for w in cw], [w[1] for w in cw])) if cw else 0.0
    cr = (p["cwander_reg"] or {}).get(inst)
    if cr:                        # r25 trial: the colour's fast wander per register
        cw = cw * (cr[0] if v.register == 1 else cr[1])
    cdr = (p["colour_drift"] or {}).get(inst, 0.0)
    if p["tilt_law"] or (p["vib_tilt"] and p["vib_cents"]) or cw or cws or cdr:
        # a tilt that moves in time, ds (dB an octave): the note split into octave bands above
        # its fundamental (triangular weights in log frequency that sum to one, so ds = 0 gives
        # the fixed filter to the bit), each band's level moved by ds times its octave. (A
        # cross-fade between two tilted filters, the first version, brightened the note by
        # ~4 dB at three octaves: amplitudes average, decibels do not.)
        ds = p["tilt_law"] * rl
        if p["vib_tilt"] and p["vib_cents"]:
            ds = ds + p["vib_tilt"] * vib_wave(np.arange(len(pm)) / SR, p)
        bands = [(L, signal.fftconvolve(pm, ir)[:len(pm)]) for L, ir in tilt_bands(v, s0, eq, air, trim)]
        piv = 0.0
        cwv = None
        if cw or cws:             # v24: the colour's own wander (dB an octave rms: a 1/f part to
            # 20 Hz and a slow part, noise low-passed at 1 Hz), turned about the note's
            # power-weighted octave so the level holds still
            seg = slice(int(PRE * SR), int((PRE + dur) * SR))
            if p["piv_cross"]:    # v29: each band's share of the note's power is its cross-power
                # with the whole (the bands overlap: a partial between two octaves is in both),
                # so a tilt about this octave holds the power to first order. v24's squared
                # bands put the pivot 0.1-0.4 octave off, and a slow tilt moved the level with
                # it (tenor D3 mf: the 0.4 s level's r 0.78 with the brightness)
                ys = sum(b_[seg] for _, b_ in bands)
                pw = np.array([np.mean(b_[seg] * ys) for _, b_ in bands])
            else:
                pw = np.array([np.mean(b_[seg] ** 2) for _, b_ in bands])
            piv = float(np.sum(pw * np.array([L for L, _ in bands])) / max(pw.sum(), 1e-30))
            cwv = np.zeros(len(pm))
            if cw:
                cwv += cw * held_draw(lambda k, s: pink(k, seed + 10 + s, p["fluct_hi"], SR), len(pm), nro, SR)
            if cws:               # drawn at 100 Hz and interpolated, as v20's drift
                def cslow(k, s):
                    m = int(np.ceil(k / SR * 100)) + 200
                    sv = np.random.default_rng(seed + 12 + s).standard_normal(m)
                    sv = signal.sosfiltfilt(signal.butter(2, 1.0, fs=100.0, output="sos"), sv)[100:m - 100]
                    sv = sv / (np.std(sv) + 1e-12)
                    return np.interp(np.arange(k) / SR, np.arange(len(sv)) / 100.0, sv)
                cwv += cws * held_draw(cslow, len(pm), nro, SR)
        cdv, pivn = None, 0.0
        if cdr:                   # v35: the colour's own slow drift (dB an octave rms, at the
            # drift's rate, drawn stationary as v30's), turned about the note's loudness octave:
            # each band's weight is what 1 dB on it adds to the held note's loudness (percept's
            # specific loudness), so the drift moves the colour and not the loudness (r7's drift
            # about the power octave moved the loudness of the first second: slow rises)
            from scipy import signal as _sg
            from soundlab import percept as _pc
            seg = slice(int(PRE * SR), int((PRE + dur) * SR))
            ys = sum(b_[seg] for _, b_ in bands)
            sc_ = _pc.spl_scale(ys, SR)
            n0 = _pc.steady(ys, SR, 0.0, len(ys) / SR, scale=sc_)["N"]
            wl = np.array([_pc.steady(ys + b_[seg] * (10 ** (1 / 20) - 1), SR, 0.0, len(ys) / SR, scale=sc_)["N"] - n0
                           for _, b_ in bands])
            pivn = float(np.sum(wl * np.array([L for L, _ in bands])) / max(wl.sum(), 1e-30))
            pivn = piv + p["cdrift_w"] * (pivn - piv)

            def cdrift(k, s_):
                L_ = int(p["drift_lead"] * 100) or 3000
                m_ = int(np.ceil(k / SR * 100)) + 2 * L_
                dv = np.random.default_rng(seed + 13 + s_).standard_normal(m_)
                dv = _sg.sosfiltfilt(_sg.butter(2, p["drift_hz"], fs=100.0, output="sos"), dv)
                dv = (dv / (np.std(dv) + 1e-12))[L_:m_ - L_]
                return np.interp(np.arange(k) / SR, np.arange(len(dv)) / 100.0, dv)
            cdv = cdr * held_draw(cdrift, len(pm), nro, SR)
        ocv, pivo = None, 0.0
        oc_ = dyn_entry((p.get("onset_colour") or {}).get(inst), dyn)
        if oc_ and isinstance(oc_[0], (list, tuple)):   # r25 trial: per note, [(midi, A, tau), ...]
            oc_ = (float(np.interp(midi, [w[0] for w in oc_], [w[1] for w in oc_])),
                   float(np.interp(midi, [w[0] for w in oc_], [w[2] for w in oc_])))
        if oc_ and oc_[0]:        # r9 trial: the onset darker than the held note, turned about
            # the note's loudness octave (or the power octave + an offset), so the loudness holds
            seg = slice(int(PRE * SR), int((PRE + dur) * SR))
            ys = sum(b_[seg] for _, b_ in bands)
            Ls = np.array([L for L, _ in bands])
            pw = np.array([np.mean(b_[seg] * ys) for _, b_ in bands])
            pivp = float(np.sum(pw * Ls) / max(pw.sum(), 1e-30))
            opv = p.get("onset_pivot", "loud")
            if isinstance(opv, dict):     # the loudness octave per note, a table (portable)
                pts = opv[inst]
                pivo = float(np.interp(midi, [q[0] for q in pts], [q[1] for q in pts]))
            elif opv == "loud":
                from soundlab import percept as _pc
                sc_ = _pc.spl_scale(ys, SR)
                n0 = _pc.steady(ys, SR, 0.0, len(ys) / SR, scale=sc_)["N"]
                wl = np.array([_pc.steady(ys + b_[seg] * (10 ** (1 / 20) - 1), SR, 0.0, len(ys) / SR, scale=sc_)["N"] - n0
                               for _, b_ in bands])
                pivo = float(np.sum(wl * Ls) / max(wl.sum(), 1e-30))
            else:
                pivo = pivp + float(p["onset_pivot"])
            info["onset_pivots"] = (pivp, pivo)
            t_ = np.arange(len(pm)) / SR - (PRE + p["tongue_ms"] / 1000)
            if len(oc_) > 2 and oc_[2]:   # r10: a later course, (s/tau)^n e^(n (1 - s/tau)): A at tau
                u_ = np.maximum(t_, 0.0) / (oc_[1] / 1000)
                ocv = -oc_[0] * u_ ** oc_[2] * np.exp(oc_[2] * (1.0 - u_))
            else:
                ocv = -oc_[0] * np.exp(-np.maximum(t_, 0.0) / (oc_[1] / 1000))
        y = np.zeros(len(pm))
        for L, b_ in bands:
            y += b_ * 10 ** ((ds * L + (cwv * (L - piv) if cwv is not None else 0.0)
                              + (cdv * (L - pivn) if cdv is not None else 0.0)
                              + (ocv * (L - pivo) if ocv is not None else 0.0)) / 20)
    elif s0 or eq is not None:
        y = signal.fftconvolve(pm, tilt_filter(v, s0, eq, air, trim))[:len(pm)]
    else:
        y = signal.fftconvolve(pm, v.ir)[:len(pm)]
    if p["gain_follow"]:
        y = y * np.maximum(1.0 + r, 0.0) ** p["gain_follow"]
    if p["onset_follow"] and p["air_db"]:
        # v52: the attack's transient at the partials' level: the register curve lifts the held
        # note's partials and not the onset's broadband part, so the attack read re the held note
        # fell; the same change (`partials_db`) on the onset, full before the tongue lets go and
        # gone with the breath's settle (v34's time, mf 90 ms where the class has none)
        L = partials_db(p, inst, midi, dyn)
        if L:
            st = p["settle"] or {}
            tau = (st.get({"p": "pp", "f": "ff"}.get(dyn, dyn)) or (0.0, 90.0))[1] / 1000.0
            t_ = np.arange(len(y)) / SR - (PRE + p["tongue_ms"] / 1000)
            y = y * (1.0 + (10 ** (L / 20) - 1.0) * np.exp(-np.maximum(t_, 0.0) / tau))
    lk = (p["lip_leak"] or {}).get(inst, {}).get({"p": "pp", "f": "ff"}.get(dyn, dyn))
    if lk:                        # v23: the breath that leaks past the lips and the mouthpiece,
        # heard beside the note and not through the bore: [(lo Hz, hi Hz, [(midi, dB), ...])]
        # per instrument and class, dB re the held note's level, riding the breath (its rise,
        # wander and fall); -100 dB and under: none, so the notes between two such points are
        # the step before's. Returned apart (info["leak"]): `render` adds it once the note is
        # found, so that the search for the note's breath judges the note alone
        held = y[int((PRE + 0.3) * SR):int((PRE + max(dur, 0.4)) * SR)]
        ref = float(np.sqrt(np.mean(held ** 2))) if len(held) else 0.0
        leak = np.zeros(len(y))
        for j, (lo, hi, pts) in enumerate(lk):
            ldb = float(np.interp(midi, [q[0] for q in pts], [q[1] for q in pts]))
            if ldb > -100.0 and ref > 0.0:
                leak += ref * 10 ** (ldb / 20) * np.maximum(bs, 0.0) * held_draw(lambda k, s, j=j, lo=lo, hi=hi: band_noise(k, seed + 9 + 2 * j + s, lo, hi, SR), len(y), nro, SR)
        if np.any(leak):
            info["leak"] = leak * 10 ** (p["level_db"][dyn] / 20)
    if ro != 1.0:                 # round 29: the pressures in units of a closing pressure a times lower
        y = y / ro
        if info.get("leak") is not None:
            info["leak"] = info["leak"] / ro
    if p["shimmer_db"]:           # cycle to cycle: the breath's turbulence on the level
        y = y * 10 ** (p["shimmer_db"] * held_draw(lambda k, s: band_noise(k, seed + 7 + s, 40.0, 1500.0, SR), len(y), nro, SR) / 20)
    y = y * 10 ** (p["level_db"][dyn] / 20)
    return y, info


def law_sos(p, sr):
    """The colour's smoothing of the breath (v7: `law_hi` Hz, zero-phase). v35: critically damped
    (two real poles, each at law_hi / sqrt(sqrt(2) - 1), so -3 dB at law_hi once, as v7's
    Butterworth): the Butterworth's step overshoots 3.2 % at 80 ms after the tongue's release, so
    every attack brightened +0.3 dB an octave over its held colour (the onset's brightness +0.6 dB
    re 0.7-1.2 s at 50-100 ms where the takes read -0.2..-1.4)."""
    from scipy import signal
    if not p.get("law_crit"):
        return signal.butter(2, p["law_hi"], fs=sr, output="sos")
    wc = 2 * np.pi * p["law_hi"] / math.sqrt(math.sqrt(2.0) - 1.0)
    b, a = signal.bilinear([wc * wc], [1.0, 2 * wc, wc * wc], fs=sr)
    return signal.tf2sos(b, a)


def _seed(midi, dyn):
    return 1000 * int(midi) + sum(map(ord, dyn))


# the mouth pressure's scales tried in turn until a render sounds its note (v8 adds the last
# three: alto 56 ff needed 0.91 at v5, the edge of the old list)
# r12 (v40): the octave check's floor on the odd partials re the even, per note, where the takes
# say how low a real player's goes. The check's -15 dB (`octave.sounds_at`) tells the second
# register (-20 or less) from the note, but not a near-octave reed: at tenor B-flat 2 f and ff
# the tuned breath played -4 to -8 dB (its GRAIN) where its 15 takes, pp to ff, read -0.7 to
# +7.2 (analysis 16.3). A floor 2.3 dB under the takes' lowest. Only where takes measure it:
# elsewhere real notes read as low as -10 (tenor C4 pp), so no global floor holds.
PARITY_FLOOR = {("tenor", 46): -3.0}


def parity_floor(p, inst, midi):
    """The note's floor on its odd-re-even balance (dB) when the version asks for one."""
    return PARITY_FLOOR.get((inst, midi)) if p.get("parity_floor") else None


def in_octave(r, p, inst, midi):
    """An `octave.sounds_at` / `sounds_throughout` result, (ok, f0, odd-re-even dB), with the
    version's per-note floor on the balance (`PARITY_FLOOR`) applied."""
    fl = parity_floor(p, inst, midi)
    return bool(r[0]) and (fl is None or r[2] >= fl)


def tract_of(p, v, inst, midi):
    """Round 13 trial: the vocal tract's resonance for the loop, (w, Q, C) in the bore's units, from
    `tract` = {inst: (from MIDI, f, |Z| MPa s m^-3, Q)} (f: Hz, or a multiple of the note's
    frequency when under 10), or None."""
    tr = (p.get("tract") or {}).get(inst)
    if not tr or midi < tr[0]:
        return None
    f_t = tr[1] * v.f if tr[1] < 10 else tr[1]
    wt = 2 * np.pi * f_t
    return wt, tr[3], tr[2] * 1e6 / v.horn.Zc_in * wt / tr[3]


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
    v = voice(midi, inst, p)
    sc, gs, ok = f / v.f_mode, 1.0, False
    h = f1 = c = None
    first = None
    vc = 0.0
    y = None
    # v24: the tuning renders hold the note level (no sag): the sag is the held note's gesture,
    # and a short render tilted by it moved alto 78 mf's search to another breath (x0.94 for x1.03, the
    # reed no longer closing: h6-h12 15-40 dB down) though its level moved 0.1 dB
    pt = dict(p, drift_slope=0.0)
    for gs in (GAMMA_TRIES if tune else (1.0,)):
        if tune:
            def run(q, gs=gs):
                return synth(midi, dyn, 0.8, pt, q, inst, seed, gs)[0]
            yt, sc2, _ = baselines._tuned(run, f, sc, lambda q, r: q / r, True)
            c, h, f1 = baselines.judge_note(yt, f)
            if not (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0):
                continue
            if p["octave_check"] and not in_octave(octave.sounds_at(yt, SR, f), p, inst, midi):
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
            ok = in_octave(octave.sounds_throughout(y, SR, f, PRE + dur), p, inst, midi)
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
        ok = ok and in_octave((sounds, f_shs, oe), p, inst, midi)
    if inf.get("leak") is not None:   # v23: the lip leak, beside the note found
        lk = inf["leak"][:len(y)]
        y = y + np.pad(lk, (0, len(y) - len(lk)))
    return y, {"version": version, "scale": sc, "vari_cents": vc if abs(vc) >= 0.5 else 0.0,
               "gamma": (p["gamma"][dyn] + gamma_offset(p, midi, inst, dyn)) * gs, "ok": bool(ok), "harmonic_db": h, "fundamental_db": f1,
               "cents": c, "register": v.register, "closed": inf.get("closed"),
               "sounds_at_note": sounds, "shs_f0": f_shs, "odd_even_db": oe}
