"""A trombone (`docs/winds/w2.md` sections 6, 11.5 and 12.3): round 3's sketch (one lip, a modal
bore, a few notes, `probe` / `scan` / `attack`) and round 4's first model (`tb_render`,
`TB_VERSIONS`): a two-mode lip, the forward wave steepened along the cylinder (brassiness), the
player. Python, offline, deterministic; a research model, not product code.

**The bore** (from the lips): the mouthpiece's cup as a lumped volume (`cup_v`) at the throat,
the throat and the backbore, the leadpipe, the slide (a cylinder whose length the slide's
position adds to), the tuning slide and the bell's Bessel flare (`r = b / (s + s0)^eps`, s from
the mouth). Published orders of magnitude for a tenor trombone (Fletcher & Rossing ch. 14;
Campbell, Gilbert & Myers 2021), not one measured instrument. Its input impedance is fitted as
modes (`modal_sax.modes`, the reeds' fit, with `modal_clarinet.broad_line` above `f_modes`).
For each note the slide is moved (by bisection) until the chosen resonance stands at the note.

**The radiation** is the volume flow carried forward to the bell's mouth through the same
transfer matrices, radiated as a monopole (jw U): a stand-in for the bell's real directivity.

**The lip** (Adachi & Sato 1996's outward-striking valve, one mass, made dimensionless as the
reed's loop): x'' / w_l^2 + x' / (Q_l w_l) + x = x0 + k_l (gamma - p), the opening h = max(x, 0),
the flow u = zeta h sqrt(|gamma - p|) sign(gamma - p), the pressure from the modes (the same
implicit solve as `modal_sax.loop`). The mouth pressure opens the lips (the reed's closes the
reed): that sign is the whole difference.

**The player** (sketch): gamma rises from 0 over `t_tongue` (the tongue's release of the
pressure behind it), holds, falls over 60 ms; `lip_ratio` sets w_l against the wanted
resonance. Nothing else: no noise, no vibrato, no brassiness (the shock stage of §6 step 3).

    python -I lip_trombone.py probe                  # the bore: peaks of each position
    python -I lip_trombone.py scan <midi> [ratios]   # where the lip locks against lip_ratio
    python -I lip_trombone.py attack <midi> [key=value ...]   # the attack gates against the takes
    python -I lip_trombone.py render <midi> <out.wav> [key=value ...]
"""
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parents[1]))
import modal_sax as S  # noqa: E402
import modal_clarinet as MC  # noqa: E402

RHO, C = S.RHO, S.C
SR = S.SR
OS = 2

GEO = dict(cup_v=9.0e-6, r_throat=0.0034, throat_len=0.008, bb_len=0.075, r_bb=0.0046,
           lp_len=0.25, r_lp=0.00625, slide_len=1.30, r_slide=0.00625, tune_len=0.55, r_tune=0.0066,
           bell_len=0.90, r_bell=0.108, bell_eps=1.3, f_modes=1600.0, dx=0.005)
# the positions' semitones and the resonance used, per target (the usual slide chart)
CHART = {41: (5, 2), 46: (0, 2), 50: (3, 3), 53: (0, 3), 55: (3, 4), 58: (0, 4), 60: (2, 5), 62: (0, 5), 65: (0, 6),
         68: (2, 8), 70: (0, 8)}   # round 25: D4 (1st position, partial 5) and A-flat 4 (3rd) for Copley & Strong's notes
# (round 34, 34.6: A-flat 4's partial corrected from 6 to 8, the one that sounds on every survey render,
# 2 seeds x 3 dynamics; a label only: its position, so its bore, is unchanged, and v74's lip never reads it)
# Round 34: the semitones between the cells, at the standard tenor chart's positions (position - 1,
# partial): only where CHART has no entry, so every cell note keeps its bore to the bit.
CHART_SEMI = {42: (4, 2), 43: (3, 2), 44: (2, 2), 45: (1, 2), 47: (6, 3), 48: (5, 3), 49: (4, 3), 51: (2, 3),
              52: (1, 3), 54: (4, 4), 56: (2, 4), 57: (1, 4), 59: (3, 5), 61: (1, 5), 63: (2, 6), 64: (1, 6),
              66: (4, 8), 67: (3, 8), 69: (1, 8)}


def chart_of(midi):
    return CHART[midi] if midi in CHART else CHART_SEMI[midi]


# Round 5 (`docs/winds/w2-brass.md`): a measured tenor trombone, Braden's template of a Conn 88H
# large-bore tenor (A. Braden, PhD thesis, Edinburgh 2006, table 5.1: "detailed measurements
# were taken of the geometry of a real trombone"; units there cm). Each segment is (tag, kind,
# length m, r0 m, r1 m, flare): CYL / CONE / BESS (r = b / (x0 - x)^eps, Braden's B.1, as the
# v1-v7 bell). Braden's first element is a measured list (mouthpiece and leadpipe, 26.145 cm,
# 12.86 -> 6.64 mm) not printed; it is split here as the published parts of a tenor mouthpiece
# (Bach 6 1/2 AL class: 25.4 mm cup, 7.0 mm throat; the cup a hemisphere of 4.3 cm3 kept lumped
# as `cup_v`, 1.3 cm deep), a backbore 3.5 -> 5.0 mm over 6.8 cm and the leadpipe's venturi 5.0 ->
# 6.64 mm over the rest (17.8 cm): that split is an estimate, the rest is Braden's.
SEGS_88H = (("mp", "CYL", 0.0070, 0.0035, 0.0035, 0.0),
            ("mp", "CONE", 0.0680, 0.0035, 0.0050, 0.0),
            ("lp", "CONE", 0.1775, 0.0050, 0.00664, 0.0),
            ("slide", "CYL", 1.39439, 0.00695, 0.00695, 0.0),
            ("neck", "CYL", 0.2691, 0.00725, 0.00725, 0.0),
            ("tune", "CONE", 0.2199, 0.00755, 0.00990, 0.0),
            ("tune", "CYL", 0.06732, 0.00990, 0.00990, 0.0),
            ("bell", "CONE", 0.05336, 0.01053, 0.01105, 0.0),
            ("bell", "BESS", 0.15042, 0.01105, 0.01507, 1.260),
            ("bell", "BESS", 0.15042, 0.01507, 0.02228, 0.894),
            ("bell", "BESS", 0.09685, 0.02228, 0.04118, 0.494),
            ("bell", "BESS", 0.05593, 0.04118, 0.10860, 1.110))
# Round 34: the outer slide tubes' inner radius, for `geometry("88h_legs")`. Not published for a
# .547 slide; Votaw's handslide repair guide sells a 0.585" mandrel "matching" popular models
# (a mandrel is about 0.005" under its pipe: 0.520" pipe, 0.515" mandrel), so a pipe of about
# 0.590" (r 7.49 mm); bars 0.580-0.600" (r 7.37-7.62 mm). Docs 34.7.
SLIDE_OUTER_R = 0.00749
GEO_88H = dict(segs=SEGS_88H, cup_v=4.3e-6, r_throat=0.0035, slide_len=1.39439, f_modes=1600.0, dx=0.005, fit="nnls")


def profile_segs(g, slide_len):
    """(x, r, d, tag) for a `segs` geometry: the slide's segment takes `slide_len`."""
    xs, rs, ds, tags, x = [], [], [], [], 0.0
    parts = []
    for tag, kind, ln, r0, r1, eps in g["segs"]:
        if tag == "slide" and g.get("slide_outer") and slide_len > g["slide_closed"]:
            # round 34 (`slide_outer`): a player's slide out of first position is the closed slide
            # (its inner tubes) split at the bow, with both outer legs' bared length between, at the
            # outer tubes' radius, a step at each end; without it the slide is one cylinder
            half = 0.5 * g["slide_closed"]
            ro = g["slide_outer"]
            parts += [(tag, kind, half, r0, r1, eps), (tag, "CYL", slide_len - g["slide_closed"], ro, ro, 0.0),
                      (tag, kind, half, r0, r1, eps)]
        elif tag == "slide":
            parts.append((tag, kind, slide_len, r0, r1, eps))
        else:
            parts.append((tag, kind, ln, r0, r1, eps))
    for tag, kind, ln, r0, r1, eps in parts:
        n = max(int(round(ln / g["dx"])), 1)
        u = (np.arange(n) + 0.5) / n
        if kind == "BESS":
            s0 = ln / ((r1 / r0) ** (1 / eps) - 1)     # distance from the mouth's singular point
            b = r1 * s0 ** eps
            r = b / ((1 - u) * ln + s0) ** eps
        else:
            r = r0 + (r1 - r0) * u
        rs.extend(r)
        xs.extend(x + u * ln)
        ds.extend([ln / n] * n)
        tags.extend([tag] * n)
        x += ln
    return np.array(xs), np.array(rs), np.array(ds), np.array(tags)


def profile(g, slide_len):
    """(x, r): the segments' radii from the throat to the bell, every `dx`."""
    if "segs" in g:
        return profile_segs(g, slide_len)[:3]
    parts = [(g["throat_len"], lambda u: g["r_throat"] + 0 * u),
             (g["bb_len"], lambda u: g["r_throat"] + (g["r_bb"] - g["r_throat"]) * u),
             (g["lp_len"], lambda u: g["r_bb"] + (g["r_lp"] - g["r_bb"]) * u),
             (slide_len, lambda u: g["r_slide"] + 0 * u),
             (g["tune_len"], lambda u: g["r_slide"] + (g["r_tune"] - g["r_slide"]) * u)]
    # the bell: r = b / (s + s0)^eps from the mouth back, joining r_tune at its throat
    L, eps, r0, r1 = g["bell_len"], g["bell_eps"], g["r_tune"], g["r_bell"]
    s0 = L / ((r1 / r0) ** (1 / eps) - 1)
    b = r1 * s0 ** eps
    parts.append((L, lambda u: b / ((1 - u) * L + s0) ** eps))
    xs, rs, ds, x = [], [], [], 0.0
    for ln, fn in parts:
        n = max(int(round(ln / g["dx"])), 1)
        u = (np.arange(n) + 0.5) / n
        rs.extend(fn(u))
        xs.extend(x + u * ln)
        ds.extend([ln / n] * n)
        x += ln
    return np.array(xs), np.array(rs), np.array(ds)


class Bore:
    def __init__(self, g=None, slide_len=None):
        self.g = dict(g or GEO)
        self.slide_len = self.g["slide_len"] if slide_len is None else slide_len
        self.x, self.r, self.dxs = profile(self.g, self.slide_len)
        self.Zc_in = RHO * C / (np.pi * self.g["r_throat"] ** 2)
        if "segs" in self.g:
            tags = profile_segs(self.g, self.slide_len)[3]
            self.i_bell = int(np.argmax(tags == "bell"))
            self.i_lp = int(np.argmax(tags == "lp"))
            cyl = np.isin(tags, ("lp", "slide", "neck", "tune"))
            self.L_steep = float(np.sum(self.dxs[cyl]))
        else:
            nb = max(int(round(self.g["bell_len"] / self.g["dx"])), 1)
            self.i_bell = len(self.r) - nb
            self.i_lp = sum(max(int(round(self.g[k] / self.g["dx"])), 1) for k in ("throat_len", "bb_len"))
            self.L_steep = self.g["lp_len"] + self.slide_len + self.g["tune_len"]

    def walk(self, f):
        """Z at the lips (the cup's volume in parallel with the throat), and each segment's
        input impedance, mouth to throat (for the forward pass)."""
        Z = S.rad_impedance(f, self.r[-1]) * RHO * C / (np.pi * self.r[-1] ** 2)
        Zs = [None] * len(self.r)
        for i in range(len(self.r) - 1, -1, -1):
            Zc = RHO * C / (np.pi * self.r[i] ** 2)
            tn = np.tan(S.wavenumber(f, self.r[i]) * self.dxs[i])
            Z = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
            Zs[i] = Z
        Ycup = 1j * 2 * np.pi * f * self.g["cup_v"] / (RHO * C * C)
        return 1.0 / (1.0 / Z + Ycup), Zs

    def radiation(self, f):
        """The flow at the bell for a unit flow at the lips, radiated as a monopole (jw U)."""
        Zin, Zs = self.walk(f)
        p = Zin * 1.0
        U = p / Zs[0]                         # the cup takes its share
        for i in range(len(self.r)):
            Zc = RHO * C / (np.pi * self.r[i] ** 2)
            kl = S.wavenumber(f, self.r[i]) * self.dxs[i]
            p, U = p * np.cos(kl) - 1j * Zc * U * np.sin(kl), U * np.cos(kl) - 1j * p * np.sin(kl) / Zc
        return 1j * 2 * np.pi * f * U


def _bell_transmission(self, f):
    """Radiated pressure (monopole j w rho U / 4 pi, as `radiation`'s scale: j w U) per unit
    forward wave at the bell's throat: p = 1 + R, U = (1 - R) / Z_c there, R from the bell's
    input impedance, then the transfer matrices to the mouth."""
    _, Zs = self.walk(f)
    ib = self.i_bell
    Zc = RHO * C / (np.pi * self.r[ib] ** 2)
    R = (Zs[ib] - Zc) / (Zs[ib] + Zc)
    p, U = 1.0 + R, (1.0 - R) / Zc
    for i in range(ib, len(self.r)):
        Zc = RHO * C / (np.pi * self.r[i] ** 2)
        kl = S.wavenumber(f, self.r[i]) * self.dxs[i]
        p, U = p * np.cos(kl) - 1j * Zc * U * np.sin(kl), U * np.cos(kl) - 1j * p * np.sin(kl) / Zc
    return 1j * 2 * np.pi * f * U


Bore.bell_transmission = _bell_transmission


def _forward_at_leadpipe(self, f):
    """The forward wave's pressure at the leadpipe's start per unit pressure at the lips (the
    cup): U into the throat = 1 / Z_throat (the cup's volume takes the rest), carried by the
    transfer matrices to the leadpipe, split as (p + Z_c U) / 2."""
    _, Zs = self.walk(f)
    p = np.ones(len(f), complex)
    U = p / Zs[0]
    i_lp = self.i_lp
    for i in range(i_lp):
        Zc = RHO * C / (np.pi * self.r[i] ** 2)
        kl = S.wavenumber(f, self.r[i]) * self.dxs[i]
        p, U = p * np.cos(kl) - 1j * Zc * U * np.sin(kl), U * np.cos(kl) - 1j * p * np.sin(kl) / Zc
    Zc = RHO * C / (np.pi * self.r[i_lp] ** 2)
    return 0.5 * (p + Zc * U)


Bore.forward_at_leadpipe = _forward_at_leadpipe


def fit_nnls(f, Zn, w, Q, f_max):
    """The residues of the modes and the broad line (`modal_clarinet.broad_line`'s mode at 1.6
    f_max, Q 0.6) fitted by non-negative least squares under 2 f_max. Round 5: the unconstrained
    solve clipped at 0 (`broad_line`) is fine on the v1 bore's 15 modes but on the 88H's 26 it
    lands 10-35 dB over the bore at 0.3-3 kHz (the clipped residues no longer balance)."""
    from scipy.optimize import nnls
    wd, qd = 2 * np.pi * 1.6 * f_max, 0.6
    w2, Q2 = np.append(w, wd), np.append(Q, qd)
    sel = f < 2 * f_max
    s = 2j * np.pi * f[sel]
    wt = 1.0 / np.maximum(np.abs(Zn[sel]), 0.05)        # relative error: the minima count too
    A = np.stack([s / (s * s + (wn / qn) * s + wn * wn) for wn, qn in zip(w2, Q2)], axis=1)
    A = A * wt[:, None]
    C2, _ = nnls(np.concatenate([A.real, A.imag]), np.concatenate([(Zn[sel] * wt).real, (Zn[sel] * wt).imag]))
    return w2, Q2, C2, 0.0


def peaks(bore, fmax=1600.0):
    from scipy.signal import find_peaks
    f = np.arange(15.0, fmax, 0.5)
    Z, _ = bore.walk(f)
    m = 20 * np.log10(np.abs(Z) / bore.Zc_in)
    pk, _ = find_peaks(m, prominence=3.0)
    return f[pk], m[pk]


def slide_for(midi, g=None):
    """The slide length that puts resonance `mode` (counted from the lowest peak, the pedal's
    missing one included) at the note."""
    g = g or GEO
    pos, mode = chart_of(midi)
    f = 440.0 * 2 ** ((midi - 69) / 12)
    lo, hi = 0.3, 4.0
    for _ in range(30):
        mid = 0.5 * (lo + hi)
        fp, _ = peaks(Bore(g, mid), f * 1.5)
        fm = fp[mode - 1] if len(fp) >= mode else 0.0
        if fm > f:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


class Voice:
    def __init__(self, midi, g=None, slide=None):
        g = g or GEO
        self.midi, self.f = midi, 440.0 * 2 ** ((midi - 69) / 12)
        self.pos, self.mode = chart_of(midi)
        self.slide = slide_for(midi, g) if slide is None else slide
        self.bore = Bore(g, self.slide)
        fg = np.arange(10.0, 8000.0, 0.5)
        Zin, _ = self.bore.walk(fg)
        Zn = Zin / self.bore.Zc_in
        self.w, self.Q, self.C, self.d, _ = S.modes(fg, Zn, g["f_modes"])
        if g.get("fit") == "nnls":
            self.w, self.Q, self.C, self.d = fit_nnls(fg, Zn, self.w, self.Q, g["f_modes"])
        else:
            self.w, self.Q, self.C, self.d = MC.broad_line(fg, Zn, self.w, self.Q, self.d, g["f_modes"])
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        fr[0] = 1.0
        H = self.bore.radiation(fr)
        H[0] = 0.0
        H = H * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        ir = np.fft.irfft(H, S.NFIR)
        tail = S.NFIR // 4
        ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        nrm = np.max(np.abs(ir))
        self.ir = ir / nrm
        # round 4: the bell's transmission of a forward wave arriving at its throat (radiated
        # pressure per Pa, the reflected share left in the bore), on the same scale as `ir`
        # (lip flow in the loop's units, p_M / Z_c at the throat): the steepened wave's path out
        T = self.bore.bell_transmission(fr)
        T[0] = 0.0
        T = T * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        irp = np.fft.irfft(T, S.NFIR) * self.bore.Zc_in
        irp[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.ir_p = irp / nrm
        # the forward wave at the leadpipe's start per unit pressure in the cup (the exact
        # linear split p+ = (p + Z_c U) / 2 there): what the steepening starts from
        G = self.bore.forward_at_leadpipe(fr)
        G[0] = 0.0
        G = G * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        g = np.fft.irfft(G, S.NFIR)
        g[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.g_fwd = g


def lip_loop(n, sr, w, Q, C, d, gamma, zeta, wl, ql, x0, kl=1.0):
    """`modal_sax.loop` with the lip: the drive's sign turned (gamma - p opens) and the opening
    max(x, 0) of a valve resting at x0. Returns (p, u, x)."""
    b0, b2, a1, a2 = S.biquads(w, Q, C, sr)
    V = float(b0.sum()) + d
    sb2 = float(b2.sum())
    T = 1.0 / sr
    c1 = 1.0 / (wl * wl * T * T)
    c2 = 1.0 / (ql * 2 * wl * T)
    den = c1 + c2
    p1 = np.zeros(len(w))
    p2 = np.zeros(len(w))
    u2 = x1 = x2 = pp = 0.0
    x1 = x2 = x0
    P, U, X = np.empty(n), np.empty(n), np.empty(n)
    for i in range(n):
        g = gamma[i]
        x = ((x0 + kl * (g - pp)) - x1 * (1.0 - 2.0 * c1) - x2 * (c1 - c2)) / den
        W = float(sb2 * u2 - np.dot(a1, p1) - np.dot(a2, p2))
        A = zeta * (x if x > 0.0 else 0.0)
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
        u2 = u
        x2, x1 = x1, x
        pp = p
        P[i], U[i], X[i] = p, u, x
    return P, U, X


BASE = dict(gamma=0.35, zeta=0.25, kl=3.0, lip_ratio=0.9, ql=3.0, x0=0.02, t_tongue=0.015, t_release=0.06)
_VOICES = {}


def geometry(name="v1", cup_v=None):
    """The bore by name: "v1" (rounds 3-4: published orders of magnitude), "88h" (round 5:
    Braden's measured Conn 88H); `cup_v` replaces the lumped cup's volume."""
    g = dict(GEO if name == "v1" else GEO_88H)
    if cup_v:
        g["cup_v"] = float(cup_v)
    if name == "88h_legs":
        # round 34: the slide's extension as two outer legs (`profile_segs`); first position, the
        # closed slide, stays the 88H's own first position
        g["slide_closed"] = position_len(g, 0)
        g["slide_outer"] = SLIDE_OUTER_R
    return g


def voice(midi, geo="v1", cup_v=None, slide=None):
    """The note's bore. slide None: the slide set so the note's own resonance (CHART's mode) is the
    note (rounds 3-13). slide "position" (round 14): the slide at the note's position, set as a
    player sets it: `position_len`, the same bore for every note of a position."""
    key = (midi, geo, cup_v, slide)
    if key not in _VOICES:
        g = geometry(geo, cup_v)
        L = None
        if slide == "position":
            L = position_len(g, chart_of(midi)[0])
        elif isinstance(slide, tuple):  # ("position", semitones further out): the slide moved
            L = position_len(g, chart_of(midi)[0] + slide[1])
        _VOICES[key] = Voice(midi, g, L)
    return _VOICES[key]


_POS_LEN = {}


def position_len(g, pos, F=58.27):
    """Round 14: the slide length of position `pos` (0 = first): the one that tunes the bore's
    fourth resonance to 4 F 2^(-pos/12). Braden (thesis, Edinburgh 2006, section 7.1) measured
    the Conn 88H with BIAS: its second resonance is flat of the fourth by about 63 cents in first
    position (Fig. 8.4; "for each trombone the second peak is rather flat", 7.2.1), and the
    fourth is the one players tune by. So B-flat 2 in first position sounds well above its own
    resonance, held by the harmonics on peaks 4, 6, 8 (Beauchamp 2012: the played harmonics sit
    on the peaks). On the 88H here the second peak is 70 cents under the fourth at Braden's
    slide, 76 in first position, 177 in sixth; the positions come out 8.8, 17.7, 27.7, 37.9,
    48.2 and 59.7 cm out per side (`tb_probe14.py positions`)."""
    key = (tuple(g.get("segs", ())), g.get("cup_v"), pos, F) + (
        (g["slide_outer"], g["slide_closed"]) if g.get("slide_outer") else ())
    if key not in _POS_LEN:
        tgt = 4 * F * 2 ** (-pos / 12)
        lo, hi = 0.5, 4.0
        for _ in range(40):
            mid = 0.5 * (lo + hi)
            fp, _ = peaks(Bore(g, mid), tgt * 1.6)
            if fp[3] > tgt:
                lo = mid
            else:
                hi = mid
        _POS_LEN[key] = 0.5 * (lo + hi)
    return _POS_LEN[key]


def synth(midi, dur=1.5, **over):
    """(y at SR, pressure at the lips at SR, info) for one note at the sketch's one dynamic."""
    from scipy import signal
    p = dict(BASE, **over)
    v = voice(midi)
    sr2 = SR * OS
    n = int((S.PRE + dur + 0.3) * sr2)
    t = np.arange(n) / sr2 - S.PRE
    gam = p["gamma"] * np.clip(t / p["t_tongue"], 0, 1) * np.clip(1 - (t - dur) / p["t_release"], 0, 1)
    wl = 2 * np.pi * v.f * p["lip_ratio"]
    P, U, X = lip_loop(n, sr2, v.w, v.Q, v.C, v.d, gam, p["zeta"], wl, p["ql"], p["x0"], p["kl"])
    pm = signal.resample_poly(P, 1, OS)
    um = signal.resample_poly(U, 1, OS)
    y = signal.fftconvolve(um, v.ir)[:len(um)]
    a, b = int((S.PRE + 0.4) * SR), int((S.PRE + dur - 0.1) * SR)
    return y, pm, {"closed": float(np.mean(X[int((S.PRE + 0.4) * sr2):int((S.PRE + dur) * sr2)] <= 0.0)),
                   "rms": float(np.sqrt(np.mean(pm[a:b] ** 2)))}


def played(y, f):
    """(cents re the note, shs f0) of the held part."""
    from soundlab import octave
    import baselines
    fm = baselines.pitch_of(y, f)
    ok, f0, _ = octave.sounds_at(y, SR, f)
    return (1200 * np.log2(fm / f) if fm else None), f0, ok


def probe():
    for midi in sorted(CHART):
        sl = slide_for(midi)
        fp, mp = peaks(Bore(GEO, sl))
        f = 440.0 * 2 ** ((midi - 69) / 12)
        pos, mode = chart_of(midi)
        base = fp[1] / 2
        print(f"{midi} pos {pos + 1} resonance {mode}: slide {sl:.3f} m; peaks " +
              " ".join(f"{x / base:.2f}({m:.0f})" for x, m in zip(fp[:10], mp[:10])) + f"  (note {f:.1f} Hz)", flush=True)


def scan(midi, ratios, **over):
    f = 440.0 * 2 ** ((midi - 69) / 12)
    for r in ratios:
        y, pm, inf = synth(midi, 1.0, lip_ratio=r, **over)
        c, f0, ok = played(y, f)
        print(f"  {midi} lip {r:.2f}: cents {None if c is None else round(c, 1)} shs {f0:.1f} sounds {ok} "
              f"closed {inf['closed']:.2f} rms {inf['rms']:.3g}", flush=True)


def attack(midi, **over):
    """The attack gates (`signature.sig`: the peak over steady, the -20 to -1 dB time, the upper
    band's lag; the harmonic slope) on a render, against the trombone's takes at mf/f."""
    import signature
    import w2common as W
    f = 440.0 * 2 ** ((midi - 69) / 12)
    y, pm, inf = synth(midi, 1.5, **over)
    c, f0, ok = played(y, f)
    import baselines
    if c is not None and abs(c) > 0.5:
        y = baselines.varispeed(y, 2 ** (c / 1200))
    m = signature.sig(y, f)
    rows = [mm for e, mm in signature.load(("trombone",)) if e["note"] == midi and W.DCLASS.get(e["dyn"]) in ("mid", "loud")] \
        if hasattr(signature, "load") else []
    print(f"  {midi} model: plays {None if c is None else round(c, 1)} cents, peak {m['atk_peak']:.1f} dB, rise {m['atk_ms']:.0f} ms, "
          f"upper lag {m['hi_lag_ms']:.0f} ms, slope {m['slope']:.1f} dB/oct, centroid {m['centroid']:.0f} Hz, closed {inf['closed']:.2f}")
    if rows:
        med = lambda k: float(np.nanmedian([r.get(k, np.nan) for r in rows]))  # noqa: E731
        print(f"  {midi} takes ({len(rows)}): peak {med('atk_peak'):.1f} dB, rise {med('atk_ms'):.0f} ms, upper lag "
              f"{med('hi_lag_ms'):.0f} ms, slope {med('slope'):.1f} dB/oct, centroid {med('centroid'):.0f} Hz")
    return y, m


# ---- round 4 (`docs/winds/w2.md` §12.3): from the sketch to a first model

LAST = {}


def lip2_loop(n, sr, w, Q, C, d, gamma, zeta, lips, x0, noise=None, tongue=None, detune=None, lip_detune=None,
              sweep=0.0, w_note=1.0, area_q=1.0, h_s=1.0, contact=0.0, contact_exp=1.0, gap_at=None,
              stick=False, cdamp=0.0, ceil=0.0, ceil_k=0.0, ceil_damp=0.0, swing=None, sdamp=None):
    """The lip with one or two mechanical modes on the modal bore. `lips`: [(w_j, Q_j, k_j,
    s_j)], each mode x_j'' + (w_j / Q_j) x_j' + w_j^2 x_j = w_j^2 s_j k_j (gamma - p): s = +1 the
    outward-striking mode (the mouth pressure opens it: plays above its frequency), s = -1 the
    inward-striking or transverse mode (closes with the pressure difference: plays below it).
    The opening h = max(x0 + sum x_j, 0); the flow u = zeta h tongue (1 + noise) sqrt(|gamma - p|)
    sign(.), solved with the bore's instantaneous part as `modal_sax.loop` does. Two modes, one
    below the note and one above, are what artificial and real lips show (Newton, Campbell &
    Gilbert 2008; Cullen, Gilbert & Campbell 2000) and what the sketch's one outward mode
    lacked (it played 40-100 cents sharp). Round 5: `sweep` adds the air the outward mode
    displaces as the lips move into the cup, sweep dx/d(w_note t) (Boutin, Fletcher, Smith &
    Wolfe, SMAC 2013: at B-flat 2 the lips move downstream before they part, a flow of the
    order of the whole acoustic flow). Returns (p, u, h)."""
    x0_arr = None
    if np.ndim(x0):                 # round 6: the press follows the mouth pressure's course
        x0_arr = np.asarray(x0, float)
    gamma = np.broadcast_to(np.asarray(gamma, float), (n,))
    zeta = np.broadcast_to(np.asarray(zeta, float), (n,))
    acc = [0.0, 0.0]
    noise = np.zeros(n) if noise is None else noise
    tongue = np.ones(n) if tongue is None else tongue
    b0, b2, a1, a2 = S.biquads(w, Q, C, sr)
    V = float(b0.sum()) + d
    sb2 = float(b2.sum())
    T = 1.0 / sr
    m = len(lips)
    c1 = [1.0 / (wl * wl * T * T) for wl, ql, kl, sg in lips]
    c2 = [1.0 / (ql * 2 * wl * T) for wl, ql, kl, sg in lips]
    ks = [kl * sg for wl, ql, kl, sg in lips]
    ka = [kl for wl, ql, kl, sg in lips]     # round 6: the lips' contact pushes every mode open
    hp = 0.0
    xa = [0.0] * m
    xb = [0.0] * m
    p1 = np.zeros(len(w))
    p2 = np.zeros(len(w))
    u2 = pp = 0.0
    P, U, H = np.empty(n), np.empty(n), np.empty(n)
    US = np.zeros(n)
    if swing is not None:           # round 10: the lips' swing into the cup as its own motion
        # (Boutin et al. 2015: the longitudinal deflection leads the opening and sweeps air,
        # 180 of the 400 cm^3/s peak to peak at B-flat 2): an outward-driven oscillator (w_s,
        # Q_s, k_s) whose velocity, times `gain`, is flow into the cup; it does not open the lips
        ws_, qs_, kks_, gs_ = swing
        sc1 = 1.0 / (ws_ * ws_ * T * T)
        sc2 = 1.0 / (qs_ * 2 * ws_ * T)
        sxa = sxb = 0.0
    for i in range(n):
        if detune is not None and i % 32 == 0:
            b0, b2, a1, a2 = S.biquads(w * detune[i], Q, C, sr)
            V = float(b0.sum()) + d
            sb2 = float(b2.sum())
        if lip_detune is not None and i % 32 == 0:     # the lip's tension wanders
            c1 = [1.0 / ((wl * lip_detune[i]) ** 2 * T * T) for wl, ql, kl, sg in lips]
            c2 = [1.0 / (ql * 2 * wl * lip_detune[i] * T) for wl, ql, kl, sg in lips]
        g = gamma[i]
        h = x0 if x0_arr is None else x0_arr[i]
        if gap_at is not None and i == gap_at[0]:   # round 6: the lips held apart by the tongue's
            xa[0] = xb[0] = gap_at[1] - h - sum(xa[1:])   # tip let go from that opening, at rest
        us = 0.0
        for j in range(m):
            drv = ks[j] * (g - pp)
            if contact and hp < 0.0:    # the lips in contact: a restoring pressure that grows
                drv += ka[j] * contact * h_s * (-hp / h_s) ** contact_exp   # with the overlap
            if ceil and hp > ceil * h_s:    # round 9: the opening saturates (Fletcher & Tarnopolsky
                drv -= ka[j] * ceil_k * (hp - ceil * h_s)   # 1999: tissue and the cup's rim, ~1 mm;
                # `ceil_abs` in tb_synth: at the static opening of that gamma, whatever the dynamic)
            cj = c2[j] * (1.0 + cdamp) if (cdamp and hp < 0.0) else c2[j]   # round 7: the tissue's
            if ceil_damp and ceil and hp > ceil * h_s:
                cj = c2[j] * (1.0 + ceil_damp)
            if sdamp is not None:       # round 20: the lips held by the player at the release,
                cj = cj * (1.0 + sdamp[i])   # their own ringing damped (`start_damp`)
            x = (drv - xa[j] * (1.0 - 2.0 * c1[j]) - xb[j] * (c1[j] - cj)) / (c1[j] + cj)   # loss in contact
            if sweep and j == 0:        # the outward mode's motion into the cup displaces air
                us = sweep * (x - xa[j]) * sr / w_note
            xb[j], xa[j] = xa[j], x
            h += x
        if swing is not None:
            sx = (kks_ * (g - pp) - sxa * (1.0 - 2.0 * sc1) - sxb * (sc1 - sc2)) / (sc1 + sc2)
            us += gs_ * (sx - sxa) * sr / w_note
            sxb, sxa = sxa, sx
        if gap_at is not None and len(gap_at) > 2 and gap_at[0] < i < gap_at[0] + gap_at[2]:
            # round 7: the tongue's tip withdraws over gap_at[2] samples (a raised cosine); while
            # the lips would close past it they ride on it (their speed the tongue's)
            g_t = gap_at[1] * 0.5 * (1.0 + math.cos(math.pi * (i - gap_at[0]) / gap_at[2]))
            if h < g_t:
                xa[0] += g_t - h
                h = g_t
        if stick and h < 0.0:          # round 7: the lips meet and stay met: the soft tissue takes
            xa[0] -= h                  # their momentum (an inelastic closure), so they rest shut
            for j in range(m):          # until the pressure and their spring open them again
                xb[j] = xa[j]
            h = 0.0
        W = float(sb2 * u2 - np.dot(a1, p1) - np.dot(a2, p2)) + V * us
        hh = h if h > 0.0 else 0.0
        if area_q != 1.0 and hh > 0.0:      # round 6: the open area grows as h^q (q > 1: the
            hh = h_s * (hh / h_s) ** area_q  # slit widens as it opens; Bromage et al. 2010)
        A = zeta[i] * hh * tongue[i] * (1.0 + noise[i])
        if A <= 0.0:
            u = 0.0
        else:
            A2 = A * A
            dg = g - W
            if dg >= 0.0:
                u = 0.5 * (-A2 * V + math.sqrt(A2 * A2 * V * V + 4.0 * A2 * dg))
            else:
                u = 0.5 * (A2 * V - math.sqrt(A2 * A2 * V * V - 4.0 * A2 * dg))
        if sweep and i > n // 3:
            acc[0] += us * us
            acc[1] += u * u
        u += us
        pn = b0 * u + b2 * u2 - a1 * p1 - a2 * p2
        p = float(pn.sum()) + d * u
        p2, p1 = p1, pn
        u2 = u
        pp = p
        hp = h
        P[i], U[i], H[i] = p, u, h
        US[i] = us
    LAST["us"] = US
    LAST["sweep_share"] = math.sqrt(acc[0] / acc[1]) if acc[1] > 0 else 0.0
    return P, U, H


def steepen(pf, sr, length, beta=1.2):
    """Nonlinear propagation of a forward plane wave pf (Pa) along `length` m of cylinder: each
    point travels at c + beta pf / (rho c), so it arrives `-length beta pf / (rho c^3)` s early
    (the first-order solution of the simple-wave equation, Hamilton & Blackstock; the trombone's
    "brassiness", Hirschberg et al. 1996). Where the arrival times would cross (a shock) the
    later sample is held at the earlier's time (the shock front). Returns the wave at the end of
    the cylinder on the input's time grid (the common delay L / c taken out)."""
    t = np.arange(len(pf)) / sr
    arr = t - length * beta * pf / (RHO * C ** 3)
    arr = np.maximum.accumulate(arr)
    return np.interp(t, arr, pf)


def steepen_split(pf, sr, bore, beta=1.2, n_steps=12, loss=1.0):
    """Round 5: the forward wave carried from the leadpipe's start to the bell's throat in
    `n_steps` steps (split-step: the simple-wave shift of `steepen` over each step at the local
    amplitude, then the wall's loss over the step, exp(-alpha(f) dx) with `modal_sax.wavenumber`'s
    alpha = 3e-5 sqrt(f) / r), the amplitude following the bore's radius (p r constant: the
    energy p^2 S carried through a slowly widening tube; the 88H's leadpipe widens 5.0 -> 6.6 mm
    and its tuning slide 7.6 -> 9.9 mm). The same steps without the shift give the linear wave;
    returns their difference at the bell's throat (Pa), what the steepening added. v3-v7's
    `steepen` took one lossless step of L = the leadpipe, slide and tuning slide, at the
    leadpipe's amplitude, and radiated the difference at that amplitude."""
    m = (np.arange(len(bore.r)) >= bore.i_lp) & (np.arange(len(bore.r)) < bore.i_bell)
    xs, rs, ds = bore.x[m], bore.r[m], bore.dxs[m]
    edges = np.linspace(xs[0] - ds[0] / 2, xs[-1] + ds[-1] / 2, n_steps + 1)
    r0 = rs[0]
    n = len(pf)
    nf = 1 << int(np.ceil(np.log2(n + 1)))
    f = np.fft.rfftfreq(nf, 1 / sr)
    t = np.arange(n) / sr
    w_nl = np.asarray(pf, float).copy()      # the wave as p r / r0 (its leadpipe-start scale)
    w_li = w_nl.copy()
    for k in range(n_steps):
        sel = (xs >= edges[k]) & (xs < edges[k + 1])
        dx = float(np.sum(ds[sel]))
        rk = float(np.mean(rs[sel])) if sel.any() else r0
        amp = r0 / rk
        arr = t - dx * beta * (w_nl * amp) / (RHO * C ** 3)
        w_nl = np.interp(t, np.maximum.accumulate(arr), w_nl)
        if loss:
            att = np.exp(-loss * 3e-5 * np.sqrt(np.maximum(f, 1.0)) / rk * dx)
            w_nl = np.fft.irfft(np.fft.rfft(w_nl, nf) * att, nf)[:n]
            w_li = np.fft.irfft(np.fft.rfft(w_li, nf) * att, nf)[:n]
    return (w_nl - w_li) * r0 / bore.r[bore.i_bell]


TB_BASE = dict(gamma={"pp": 0.45, "mf": 0.75, "ff": 1.15}, zeta=0.25, x0=0.02, wander_on="bore", lip_gain=1.0,
               lips=((0.82, 3.0, 10.0, 1.0),), t_tongue=0.015, t_release=0.08, overshoot=0.0, tongue_ms=0.0,
               p_ref=0.0, beta=1.2, noise=0.0, noise_band=(150.0, 3000.0), fluct_gamma=0.0, fluct_cents=0.0,
               flutter_cents=0.0, jitter_cents=0.0, fluct_hi=20.0, fluct_lp=3.0, air_db=0.0,
               air_band=(300.0, 6000.0), tongue_leak=0.0, tongue_open_ms=4.0)
TB_VERSIONS = {
    # v1, the sketch made a model (§11.5's measured needs): one outward lip, 10 x the reed's
    # compliance, its frequency 18 % under the note, three dynamics (gamma 0.45 / 0.75 / 1.15:
    # where the sketch's lip speaks, mid and the top it holds), a 15 ms ramp, no player
    "v1": dict(),
    # v2, the lip's second mode (pitch): an inward-striking mode at 1.2 x the note (compliance
    # 4, Q 3) beside the outward one at 0.82 x. On B-flat 2, G3 and F4 at mf the one-mode lip
    # played 40-78 cents sharp of its bore or not at all; with both modes 4-22 cents
    "v2": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.2, 3.0, 4.0, -1.0))),
    # v3, the brassiness: the forward wave steepened along the leadpipe, slide and tuning slide
    # (`steepen`, beta 1.2), its added harmonics radiated through the bell. The pressure scale
    # p_M = 6 kPa puts the mouth pressure at 2.7 / 4.5 / 6.9 kPa (pp / mf / ff) and the cup's
    # peak at about 8.5 kPa at ff (Hirschberg et al. 1996 measured about 10 kPa at the ff that
    # made shock waves). Probed on B-flat 2 and G3: the slope rises 6-8 dB an octave from pp to
    # ff (takes 10-20), the centroid 0.5-1.5 octave; at 3 kPa it moved half as much, at 12 kPa
    # G3 ff read a centroid of 1.55 kHz (takes 0.87-0.97)
    "v3": dict(p_ref=6000.0),
    # v4, the player (stand-ins for the player's randomness, sized on Iowa's and TinySOL's
    # medians at B-flat 2, G3 and F4 mf, two probes): v2 had none (noise to harmonics -72 dB
    # against -32/-35, the pitch's 8-20 Hz flutter 0.004 cent rms against 0.94/0.38, the level's
    # 3-8 Hz 0.001 dB against 0.12; ratios 9-22 held out) and its release fell at 343 dB/s
    # (takes 64): the turbulence riding the lip's flow 0.03 (150-1000 Hz; the takes' floor is
    # 80 % locked to the period), the breath's wander 2.5 % under 8 Hz, the slide's and lip's
    # pitch wander 3 cents under 8 Hz, a flutter of 2 cents at 8-25 Hz and 0.3 at 40-1500 Hz
    # (the bore's modes detuned: the lip follows about a third), the breath let go over 0.45 s
    "v4": dict(noise=0.03, noise_band=(150.0, 1000.0), fluct_gamma=0.025, fluct_lp=8.0, fluct_cents=3.0,
               flutter_cents=2.0, jitter_cents=0.3, t_release=0.45),
    # v5, the player's pitch wander moves the lip's tension, not the bore: v4's waveform-shape
    # churn read 5.5 held out (the partials' relative phases wandering: the detuned bore's
    # resonances slide under fixed harmonics) and the partials' frequencies moved apart (2.2).
    # Probed at G3 mf: the churn 0.26 -> 0.045 rad (takes 0.02-0.10) with the lip's frequency
    # moved 3 x the wander's cents (the bore pulls the note back: the lip moves it about a
    # third); the wander's sizes re-set for that path (flutter 2.0 -> 1.4, slow 3 -> 4.5 cents)
    "v5": dict(wander_on="lip", lip_gain=3.0, flutter_cents=1.4, fluct_cents=4.5),
    # v6, the turbulence for the listener: v4 failed AIR in 28 cells, the floor between the
    # partials at 2-8 kHz 4-21 dB over every take (Iowa's G3 mf: -40.7 / -56.0 dB at 2-4 / 4-8
    # kHz, v4 -33.7 / -43.7): the flow's turbulence rides the brassy upper partials, so it
    # sits under all of them. 0.03 at 150-1000 Hz -> 0.012 at 100-600 Hz (probed at G3 and F2
    # mf: G3 -44 / -57 dB, F2 still 14-24 dB over at 2-8 kHz)
    "v6": dict(noise=0.012, noise_band=(100.0, 600.0)),
    # v7, the breath's and lip's wander under 3 Hz, not 8: v6's level flutter 3-8 Hz read 3.29
    # held out (+0.14 dB rms over the takes) and the listener's GRAIN failed at F2 and B-flat 2
    # loud. Probed at F2, B-flat 2, G3, F4 mf: the level's 3-8 Hz flutter 0.22-0.30 -> 0.10-0.13
    # dB (Iowa 0.07-0.15, TinySOL 0.08-0.18), the pitch's 8-20 Hz flutter and jitter unchanged;
    # halving the breath's wander instead left it at 0.16-0.22
    "v7": dict(fluct_lp=3.0),
    # ---- round 5 (`docs/winds/w2-brass.md`): the player sized on TinySOL only, judged on Iowa
    # v8, a measured trombone: Braden's Conn 88H (thesis table 5.1) for v1's orders of magnitude,
    # the cup 4.3 cm3 (a 25.4 mm hemispherical cup; with it the bore's peak 5 / peak 2 is 2.616,
    # Braden's computed 88H 2.612; 9 cm3 gives 2.562), its modes fitted by NNLS (the clipped
    # solve put the 88H's line 10-35 dB high over 300 Hz). Probed at F2 mf against TinySOL: the
    # centroid 1128 -> 542 Hz (TinySOL 609), the floor at 2-4 kHz -23.5 -> -34.7 dB (-44.1);
    # but G3 ff and B-flat 4 ff read 3.4-3.9 kHz (TinySOL 1.0)
    "v8": dict(geo="88h"),
    # v9, the steepening along the real bore: split-step over 12 steps from the leadpipe to the
    # bell's throat, the wall's loss on each step, the amplitude following the radius (p r
    # constant), the added wave radiated at the bell throat's amplitude. Probed: B-flat 4 ff
    # centroid 3877 -> 1157 Hz (TinySOL 1036; lossless 1759), G3 mf 1124 -> 530 (492)
    "v9": dict(steep_split=12),
    # v10, the attack (the late partials: v9 read 6.23 held out, partials 2-5 at 32-87 ms after
    # the fundamental at mf against TinySOL's -2 to 21): the lips pressed shut at rest, the press
    # taking 0.9 of the static opening k_net gamma (the louder, the harder: the mouthpiece force
    # rises with intensity), and the tongue letting the pressure go in 3 ms, not 15. A lip that
    # opens around a wide static gap swings sinusoidally until it is big enough to close (the
    # partials come with the closing, 50-90 ms on); pressed shut and let go, it closes from the
    # first cycle. Probed at D3 mf and G3 pp: the build 67.5 / 68.5 -> 0.5 / 25 ms (TinySOL 4 /
    # 0), odd/even at G3 pp 7.7 -> -0.9 dB (-4.4); the -1 to -20 dB rise 123 -> 226-266 ms
    # (TinySOL 58 / 52; the sweep flow, x0_rel 0.6 and the tongue's seal alone were weaker)
    "v10": dict(x0_rel=0.9, t_tongue=0.003),
    # v11, the loud end (sized on TinySOL): v10's slope sat at -9 to -13.5 dB an octave at every
    # dynamic (TinySOL -4 to -10 at ff), the lip's own spectrum fixed (-13.6 at G3 from gamma
    # 0.25 to 1.15) and the steepening too weak at 1.15 to brighten it. Scanned: G3 ff wants
    # gamma 1.6 (centroid 995 Hz, TinySOL 1001), B-flat 4 1.15 (960, 1036), F2 over 2.0 (669
    # at 2.0, 853). So ff = 1.6 at G3, times (f / 196 Hz)^-0.39 (F2 2.19, B-flat 4 1.14): 13 /
    # 9.6 / 6.9 kPa in the mouth. A player's stand-in: Fletcher & Tarnopolsky (1999) give the
    # direction (a lower note takes more flow for a given pressure) but not this size
    "v11": dict(gamma={"pp": 0.45, "mf": 0.75, "ff": 1.6}, ff_tilt=0.39),
    # v12, the lip's Q 3 -> 2 on both modes (odd/even: v11 read 5.15 against TinySOL; the lips
    # close 46-49 % of every cycle, a near-square flow whose second harmonic falls in its notch:
    # at F4 pp the flow's h2 -21 dB, h3 -6). Newton, Campbell & Gilbert (2008) measured human lips'
    # Q well under the replica lips'. Probed at F4 pp, D3 mf, B-flat 2 mf: odd/even 4.3 / 4.5 /
    # 0.3 -> -1.6 / 2.0 / -2.7 dB (TinySOL -18.5 / 0.4 / -1.5); the cost: mf centroids 80-100
    # Hz darker and slower rises (D3 mf 590 ms). The lip's pressed share stays (0.5 and 0.7
    # changed the closing by 2-3 % and lost the build)
    "v12": dict(lips=((0.82, 2.0, 10.0, 1.0), (1.2, 2.0, 4.0, -1.0))),
    # v13, the attack's peak (the listener: v10-v12 fired BLUNT at 13-31 cells' gates, the
    # attack's level peak 0-2 dB over the steady against the takes' 1-12; the pressed lips let
    # go by a 3 ms tongue rise smoothly to the steady level). v12's Q 2 is undone (TinySOL
    # median 1.14 against v11's 1.12, 31 listener failures against 13: rejected, numbers in
    # w2-brass.md) and the pressure behind the tongue overshoots as it lets go (30 ms), 1.2 of
    # the steady at pp and mf, 0.5 at ff (where the takes' peaks are 3 dB or less over a loud
    # steady). Probed on v10/v11: F2 mf peak 0.2 -> 5.8 dB (TinySOL 7.6), rise 216 -> 43 ms;
    # B-flat 2 mf 6.5 (5.8), G3 mf 4.1 (3.1), C4 mf 1.3 (-0.3), F4 pp 4.7 (4.2); ff F2 / G3 /
    # B-flat 4 6.7 / 3.2 / 3.2 (11.6 / 3.2 / -1.6). The size is a player's stand-in (no
    # published mouth-pressure trace of a tongued trombone attack was found to size it)
    "v13": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.2, 3.0, 4.0, -1.0)),
                overshoot={"pp": 1.2, "mf": 1.2, "ff": 0.5}),
    # v14, the flutter's band (8-25 Hz) of order 4 for 2 (zero-phase), the same total power (see
    # v15: not the same power in the band), skirts
    # that no longer reach 30-80 Hz, whose sidebands land in the floor between the partials
    # (v13's last 3 listener failures, AIR at F2 mf / pp and B-flat 2 mf). Probed: B-flat 2 mf air
    # 2-4 / 4-8 kHz -44.1 / -47.5 -> -51.9 / -59.9 dB (TinySOL -50.4 / -56.1; the flutter off
    # -52.1 / -63.1), F2 mf -42.1 / -45.8 -> -48.4 / -50.8 (-44.1 / -52.0); nothing else moves
    "v14": dict(flutter_order=4),
    # v15, v14 as it was meant: v14 scaled the steeper band to the same total power, which puts
    # 0.75 of it in 8-20 Hz against the order-2 band's 0.59 (+1 dB of flutter where the ratio
    # test reads it; found reading the code after the tables, `_flutter_match`). Here the steeper
    # band carries the order-2 band's 8-20 Hz power (gain 0.89)
    "v15": dict(flutter_match=True),
    # ---- round 6 (`docs/winds/w2-brass.md` section 6)
    # v16, the press follows the mouth pressure (the attack's sharp start): v15's press was set
    # once from the steady pressure, so the tongue's overshoot (2.2 x at mf) blew the pressed lips
    # open into another regime for 30-80 ms (G3 mf +182 cents at 20 ms, TinySOL +45). The steady
    # pitch does not depend on the pressure when the press scales with it (G3 mf +10.9 / +11.5
    # cents at gamma 0.5 / 1.65), so with the press following the pressure's course the overshoot
    # scales the lip's motion without moving its pitch: G3 mf glide at 20 ms +182 -> -33, B-flat 2
    # mf +73 -> +11 (TinySOL -13). The mouthpiece force rises and falls with the blowing pressure
    # (Bianco et al. 2012, trumpet)
    "v16": dict(press_follow=1.0),
    # v17, the lip's inward mode at 1.1 x the note, not 1.2: at C4 (resonance 5) 1.2 x is the
    # next resonance (6 / 5 = 1.2), and the start rang on both for 110 ms (beats at 43 Hz, the
    # pitch +190 to +490 cents; C4 ff glide +293 at 20 ms, TinySOL -9). 1.1 sits under the next
    # resonance's ratio up to resonance 9 (10 / 9). Newton, Campbell & Gilbert (2008): a weaker
    # second, inward-striking resonance above the played note; its distance is not given there
    "v17": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.1, 3.0, 4.0, -1.0))),
    # v18 (on v16; v17 rejected: TinySOL median 1.10 against v16's 0.95, the ff centroids 300 Hz
    # darker, odd/even 6.51, 3 listener failures), the lips held apart by the tongue's tip until
    # it lets go (2 x the free lips' static opening k_net gamma), so the first opening is the
    # "explosive opening" Hruska, Svejda & Gustar (Vienna Talk 2015) filmed in tongued trumpet
    # attacks. v16's press took the attack's peak with it (F2 pp 4.3 -> 2.8 dB, the takes 6.9-7.4:
    # BLUNT at W2's gates). Probed on v16: F2 pp peak 2.8 -> 4.2 dB, C4 ff 3.5 -> 4.8, G3 mf 2.3 ->
    # 2.7; 0.5 and 1.0 moved it 0.5 dB or less. The gap's size is a stand-in
    "v18": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.2, 3.0, 4.0, -1.0)), tongue_gap=2.0),
    # v19 (on v18), the lips' contact: v18's lips pass through each other when they close (the
    # opening is max(h, 0) of modes that feel nothing at h < 0), so they stay shut half of every
    # cycle, a near-square flow with its notch on h2 (round 5, 2.5). A restoring pressure
    # contact x overlap pushes every mode open while they touch: the open share 0.51 -> 0.57 at
    # 0.05, 0.68 at 0.2. Probed on v15: F4 pp odd/even +4.4 -> -0.4 dB (TinySOL -18.5), B-flat 2
    # mf +0.3 -> +3.0 (-1.5), D3 mf +4.5 -> +9.9 (+0.4); 0.2 darkened every mf (B-flat 2 centroid
    # 376 -> 247 Hz, TinySOL 628)
    "v19": dict(contact=0.05),
    # v20 (on v18; v19 rejected: TinySOL median 1.29, the churn 0.83 -> 3.26, 11 listener
    # failures at W2's gates, D3 ff a slow swell), the open area as h^q with q 1.5: the lips'
    # opening widens as it heightens (Bromage, Campbell & Gilbert, Acta Acustica 2010, measured
    # this area-height law on players' lips; their values were not reachable here, q is sized on
    # TinySOL). A smooth opening has no corner at the closing, so the flow's notch moves off h2.
    # Probed on v15: odd/even F4 pp / D3 mf / B-flat 2 mf +4.4 / +4.5 / +0.3 -> +3.4 / +3.0 / -1.4 dB
    # (TinySOL -18.5 / +0.4 / -1.5), centroids 554 / 439 / 376 -> 673 / 472 / 434 Hz (557 / 620 / 628)
    "v20": dict(contact=0.0, area_q=1.5),
    # v21 (on v18), q 2.0 instead: F4 pp / D3 mf / B-flat 2 mf odd/even +2.7 / +2.7 / -1.4,
    # centroids 812 / 528 / 525 Hz
    "v21": dict(contact=0.0, area_q=2.0),
    # v22 (on v18; v20 and v21 rejected: TinySOL 1.18 / 1.18, 7 / 6 listener failures, AIR at
    # F2 ff, F4 and B-flat 4 pp: the brighter flow carries the turbulence into 2-8 kHz; the colour
    # law 3.00 -> 2.06 / 2.09 and, at q 1.5, the coherence 3.26 -> 2.39 were their gains), the
    # tongue's gap 3 x the free static opening: v18's last listener failure was F2 mf (BLUNT, peak
    # 3.3 dB, takes 5.3 / 6.6). Probed: F2 mf peak 3.3 -> 5.9 dB, F2 pp 4.2 -> 6.6 (6.5); a longer
    # overshoot (50 ms) gave F2 mf 4.6 and F2 pp nothing
    "v22": dict(area_q=1.0, tongue_gap=3.0),
    # v23 (on v22), pp nearer the threshold: the pp mouth pressure (gamma 0.45, v1's "where the
    # sketch's lip speaks") put soft notes as far over the lip's threshold as mf (the loop's gain
    # goes as sqrt(gamma) when the press scales with it), so pp had mf's near-square flow. Players'
    # pp is played near the threshold. Probed on v18 at F4 / B-flat 4 / G3 pp, gamma 0.45 -> 0.2:
    # odd/even +4.3 / +2.9 / -0.9 -> +0.2 / -1.4 / -6.8 dB (TinySOL -18.5 / -12.4 / -4.4),
    # centroids 554 / 586 / 442 -> 451 / 508 / 363 Hz (557 / 538 / 341); 0.3 halfway
    "v23": dict(gamma={"pp": 0.2, "mf": 0.75, "ff": 1.6}),
    # v24 (on v22; v23 rejected: TinySOL 0.93 with 9 cells over 1.5, 1 / 2 listener failures), the
    # inward lip mode midway between the note's resonance and the next (1 + 1/2n) with ff's
    # pressure re-sized for it: at 1.2 x the inward mode sits on C4's resonance 6 and the start
    # beats for 110 ms (6.4). Probed (flow7) at G3 / C4 / B-flat 2 / F4 ff, gamma 1.6 / 2.1 / 2.6:
    # centroids 717 / 1372 / 2209, 736 / 1143 / 1873, 559 / 821 / 1163, 752 / 1015 / 1444 Hz
    # (TinySOL 1001 / 902 / 899 / 946): ff's gamma 1.9 sits at their median. Rejected: TinySOL
    # 0.94 -> 1.05 (8 over 1.5), odd/even 5.19 -> 6.41, coherence 2.52 -> 4.29, listener 2 / 2 (AIR
    # at F2 ff, GRAIN at B-flat 2 ff)
    "v24": dict(inward_mid=1.0, gamma={"pp": 0.45, "mf": 0.75, "ff": 1.9}),
    # v25 (on v22; v24 rejected), the inward lip mode weaker, k 4 -> 3: the odd/even (6.5). The two
    # modes' balance is a stand-in (Newton, Campbell & Gilbert 2008 found the inward resonance
    # weaker than the outward, no numbers reachable here). Probed (flow8 / att8) at F4 pp / D3 mf /
    # B-flat 2 mf / G3 ff, k 4 / 3 / 2: odd/even +4.3 / +1.8 / -1.4, +4.5 / +3.4 / +2.3, +0.2 / -0.2 /
    # -1.1, +4.3 / +1.5 / -0.9 dB (TinySOL -18.5 / +0.4 / -1.5 / -2.7); centroids 553 / 533 / 509,
    # 438 / 427 / 398, 376 / 340 / 312, 953 / 1009 / 888 Hz (557 / 620 / 628 / 1001); k 2 broke the
    # start (F4 pp -244 cents at 20 ms, G3 ff peak 3.1 -> 1.2 dB), so 3
    # Rejected: TinySOL median 0.94 -> 0.94 but 8 over 1.5: odd/even 5.19 -> 3.62, coherence 2.52 ->
    # 4.66, pitch at 20 ms 1.06 -> 1.58, brightening soft to loud 1.16 -> 1.73; listener 2 / 3
    # (GRAIN at B-flat 2 ff, a 240 ms swell at D3 ff)
    "v25": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.2, 3.0, 3.0, -1.0)), inward_mid=0.0,
                gamma={"pp": 0.45, "mf": 0.75, "ff": 1.6}),   # v24's two undone
    # Round 7. v26 (on v22; v23-v25 undone), the bell radiates as an open end, not a monopole:
    # the on-axis far field over the monopole's for the same flow at the mouth, 2 / |1 - R| from
    # Levine & Schwinger's on-axis gain (Aarts 2026, arXiv 2612.01816, Eq. 6), the bore's own R
    # (`bell_gain`). 0 dB at ka 0.17 (F2), +2.6 at 500 Hz, +5.6 at 1 kHz, +6.2 over 1.4 kHz. The
    # colour probe (`tb_probe7.py colour`, v22 against TinySOL, each cell's shape) wanted -2 to -8 dB
    # more at 500-1000 Hz at every dynamic (a linear stage's signature), +13 / +6 / +1 dB less at
    # 2-4 kHz at pp / mf / ff (the source's) and the fundamentals under 125 Hz 15-17 dB weaker.
    # Probed offline on v22's renders (`axis`): F2 / B-flat 2 / D3 mf centroids 365 / 376 / 438 ->
    # 506 / 548 / 543 Hz (TinySOL 609 / 628 / 620), but every ff and every pp above D3 over-bright
    # (G3 ff 953 -> 1310, 1001; F4 pp 553 -> 745, 557)
    # Rendered: TinySOL 0.94 -> 0.93 but 9 features over 1.5 (centroid 0.83 -> 1.53, crest 1.66,
    # slope 1.72), listener 2 / 2 (AIR at F4 pp, a 228 ms swell at D3 ff): rejected
    "v26": dict(lips=((0.82, 3.0, 10.0, 1.0), (1.2, 3.0, 4.0, -1.0)), inward_mid=0.0,
                gamma={"pp": 0.45, "mf": 0.75, "ff": 1.6}, bell_dir=1.0),
    # v27 (on v26), the microphone 30 degrees off the bell's axis (LS Eq. VI.9's pattern; the takes'
    # microphone angles are not published, so the angle is a stand-in sized on TinySOL): offline
    # 0 / 30 / 45 / 60 degrees, median |log2| centroid error 0.23 / 0.16 / - / - (v22 0.12); 30
    # degrees: F2 / B-flat 2 / D3 mf 458 / 484 / 504 Hz, G3 ff 1014, F4 pp 658
    # Rendered: TinySOL 0.94 -> 0.88 (6 over 1.5; centroid 0.87, colour law 3.03 -> 2.97, crest 0.83,
    # noise to harmonics 0.75), listener 0 / 0 (the first version with no failure at either gate)
    "v27": dict(bell_axis=30.0),
    # v28 (on v27), the lips' tissue loses energy while they touch (`contact_damp`: their damping x
    # (1 + c) while closed; an inelastic, not an elastic, contact). Measured lips stay shut a large
    # share of each cycle and open "in an approximately sinusoidal manner" (Stevenson 2009, Edinburgh
    # PhD, horn F3 mf, high-speed video), and the brassy loud sound comes from the nonlinear
    # propagation, not from the lips being constrained (ibid.). The free swing through the overlap
    # gave every cell a near-square flow (open 0.51). Probed on v22 / v27 at c 0 / 2 / 5: F4 pp
    # odd/even +4.3 / -9.9 / -11.1 dB (TinySOL -18.5), its h1-8 -1 -8 -18 -22 -40 -30 -47 -37 at 2
    # (TinySOL -4 -2 -21 -27 -44 -43 -48 -56); but every mf and ff darker (F2 mf centroid 458 ->
    # 273, G3 ff 1014 -> 492, C4 mf 690 -> 431; TinySOL 609 / 1001 / 707), the steepening's scale
    # 6 -> 13 kPa winning back ff only (G3 ff 689). A full stick (no rebound, `stick`) shut the lips
    # 0.63-0.76 of the cycle and lost the note. c 1 and 0.5 sized here on TinySOL
    # Rendered: TinySOL 0.88 -> 0.99 (7 over 1.5), odd/even 5.37 -> 3.31 but the slope change soft to
    # loud 1.82 -> 5.03, colour law 3.50, coherence 3.41; listener W2 / sax 6 / 8 (BLUNT at F2 / B-flat 2 /
    # D3 ff, AIR at F2 pp): rejected
    "v28": dict(contact_damp=1.0),
    # v29 (on v27; v28 rejected), c 0.5: TinySOL 1.00 (6 over 1.5), odd/even 4.11, slope change 3.02,
    # centroid 0.65; listener W2 / sax 2 / 3 (AIR at F2 pp, a 238 ms swell at D3 ff): rejected. The loss in
    # contact moves the odd/even the takes' way at every note (the flow's notch leaves h2) and darkens
    # the soft and low notes; the brightness the takes keep must then come from elsewhere
    "v29": dict(contact_damp=0.5),
    # Round 8. v30 (on v27; v28 / v29's contact loss undone first), the lip channel's conductance
    # zeta 0.25 -> 0.5 with the tissue's loss in contact c 2. Boutin, Fletcher, Smith & Wolfe (JASA
    # 137, 2015; trombone, mp, one advanced player) measured the mouthpiece pressure's h2 5.0 dB
    # under h1 at B-flat 2 and 14.0 under at F4, the lips shut only 10 % / 6 % of the cycle, the mouth
    # at 1.4 kPa; Fletcher & Tarnopolsky (JASA 105, 1999, trumpet): the mouthpiece pressure rises
    # each cycle to nearly the blowing pressure. v27's cup h2: -17 / -30 dB, shut 0.49. Probed (flow,
    # `cup h2-4`): zeta 0.25 / 0.5 / 1.0 -> B-flat 2 mf cup h2 -17 / -13 / -11, F4 pp -30 / -19 / -15;
    # unpressed lips (x0_rel 0) open 0.58 at most: the open share 0.9 is out of this lip's reach.
    # zeta brightens everything (G3 ff 1014 -> 1983 Hz at 0.5) and the contact loss darkens it back
    # and turns the odd/even: zeta 0.5 + c 2 at B-flat 2 mf / F4 pp / G3 ff / F2 mf centroid 444 /
    # 601 / 862 / 408 Hz (TinySOL 628 / 557 / 1001 / 609), odd/even -4.8 / +1.7 / +0.7 / -8.5 dB
    # (-1.5 / -18.5 / -2.7 / +0.8); with c 1: 532 / 736 / 1552 / 508
    # Rendered: TinySOL 0.88 -> 1.02 (6 over 1.5): odd/even 5.37 -> 3.48, but coherence 2.64 -> 3.71
    # and the pitch at 20 ms 1.05 -> 1.96; listener W2 / sax 2 / 3 (GRAIN at B-flat 2 ff, a 236 ms
    # swell at D3 ff, BLUNT at C4 ff): rejected
    "v30": dict(contact_damp=2.0, zeta=0.5),
    # v31 (on v30), c 1.5 between the two: TinySOL 1.01 (5 over 1.5; odd/even 4.70, coherence 4.34,
    # pitch at 20 ms 2.01, slope change soft to loud 1.82 -> 1.09), listener 2 / 3 (the same three):
    # rejected. Iowa, read once with the round's ladder, preferred it (1.04 against v27's 1.09)
    "v31": dict(contact_damp=1.5),
    # v32, round 9: the lip rebuilt on Boutin, Fletcher, Smith & Wolfe 2015's measurements
    # (`tb_probe9.py lip`). Three changes on v27 (v28-v31's contact loss and zeta undone):
    # (1) the lips' contact elastic (`contact` 5: the tissue pushes back as they meet), so they
    # part again at once: open 0.90-0.93 of the cycle (measured 0.90 at B-flat 2, 0.94 at F4;
    # v27 0.51); (2) the channel's conductance per note, zeta 1.0 at B-flat 2 falling as 1 / f
    # (`zeta_exp`; F&T's pressure scale rising as f, Boutin's aperture falling as it), so the
    # flow is limited by the bore at the low notes (the cup's plateau near the mouth pressure and
    # deep dip while shut, Boutin's Fig. 6) and nearly sinusoidal at the high ones (Fig. 8);
    # (3) the player aims the lip 19 cents above the bore's resonance (`lip_aim`; measured
    # 1.1 %). At B-flat 2 mp: cup h2 -4 dB (measured -5.0; v27 -18), F4 -13 (-14.0; v27 -30)
    "v32": dict(contact_damp=0.0, zeta=1.0, zeta_exp=1.0, contact=5.0, lip_aim=19.0),
    # v33: v32 with the pressure scale following the note (Fletcher & Tarnopolsky 1999's
    # threshold proportional to the frequency): 2414 Pa per gamma unit at B-flat 2 (Boutin's
    # 1.4 kPa at mp, gamma 0.58 between pp and mf), 1800 at F2, 7230 at F4 (v27: 6000 at all)
    "v33": dict(ft_ref=2414.0),
    # v34: v33 played louder at ff and the opening saturating there (F&T: the lip opening stops
    # growing, tissue and the cup's rim, at about 1 mm; `ceil_abs`: at the static opening of
    # gamma 2.5), the attack's push gentler for the wider lip. ff gamma 2.4 (1.6): v33's ff
    # had the mid notes' spectra of an mf and F2 / B-flat 2 ff in another regime; with the
    # ceiling both speak (`tb_probe6.py flow`, G3 / C4 / F4 ff within 1-6 dB of TinySOL at h1-h5).
    # The overshoot 0.3 / 0.3 / 0.2 (1.2 / 1.2 / 0.5) and the tongue's gap 1 (3): v32's start
    # played 130-160 cents sharp at 20 ms and peaked 6-11 dB over the steady level
    "v34": dict(gamma={"pp": 0.45, "mf": 0.75, "ff": 2.4}, ceil_abs=2.5, ceil_k=40.0,
                overshoot={"pp": 0.3, "mf": 0.3, "ff": 0.2}, tongue_gap=1.0),
    # v35: v34 with no overshoot and no tongue's gap (the start left to the lip alone)
    "v35": dict(overshoot={"pp": 0.0, "mf": 0.0, "ff": 0.0}, tongue_gap=0.0),
    # v36: v35 with the flow's turbulence and the fast pitch jitter halved (the wider channel
    # carries more of both: v35's jitter 3.51, noise to harmonics 2.45 on TinySOL, v27 0.87 / 0.75)
    "v36": dict(noise=0.006, jitter_cents=0.15),
    # v37, round 10: the lips pressed half as hard (x0_rel 0.5, 0.9) and their contact a tissue
    # law: stiffening as they press (force as the overlap squared, `contact_exp` 2) and lossy
    # (`contact_damp` 2), the conductance 0.75 at B-flat 2. The listener's grain (`tb_probe9.py
    # gate`, x the takes' largest, fires over 2): v36 2.2-3.6 at B-flat 2 mf to B-flat 4 mf, here
    # 0.3-1.9; the press was the cause (x0_rel 0.9 -> 0.5 alone: 0.7-1.4)
    "v37": dict(x0_rel=0.5, contact_exp=2.0, contact=50.0, contact_damp=2.0, zeta=0.75),
    # v38: v37 with the player's slow pitch wander on the lip at gain 1 (3: the wider lip turns
    # v27's wander into air between the partials, AIR at F2 mf +5 dB over every take, 1 -> -3),
    # ff blown harder (gamma 3.5) against an opening that saturates with loss (`ceil_damp` 3: the
    # tissue at its stretch; without it ff at gamma 3.5-5 goes irregular, AIR +30 dB), and the
    # pressure scale 3000 Pa per gamma unit at B-flat 2 (2414 from Boutin's one player at mp:
    # F&T's players differ by 2x in K; at 2414 ff stays an mf's colour, at 4000 G3-B-flat 4 ff
    # come within 1-6 dB of TinySOL at h1-h5 with the top partials too strong)
    "v38": dict(lip_gain=1.0, gamma={"pp": 0.45, "mf": 0.75, "ff": 3.5}, ceil_damp=3.0, ft_ref=3000.0),
    # v39: v38 at 4000 Pa per gamma unit
    "v39": dict(ft_ref=4000.0),
    # v40: v38's pressure scale (3000) with ff at gamma 2.0 and no per-register tilt (v11's 0.39
    # left the low ff notes blown past their lip: F2 ff on the subharmonic, D3 ff 3 % sharp), the
    # slow wander back on the bore's tuning (on the wider lip it was air between the partials),
    # and v34's tongue overshoot 0.3 / 0.3 / 0.2 back (v35-v38 built partials 2-5 22-42 ms late).
    # The listener's AIR at ff is the lip going irregular past its pressure (`tb_probe9.py gate`,
    # dB over every take): B-flat 2 / B-flat 4 ff +17.6 / +21.5 at gamma 3.0, +1.4 / +8.3 at 2.5,
    # +1.1 / -4.0 at 2.0; noise, jitter, the player's wander and the overshoot change it < 6 dB
    "v40": dict(ft_ref=3000.0, ff_tilt=0.0, wander_on="bore", gamma={"pp": 0.45, "mf": 0.75, "ff": 2.0},
                overshoot={"pp": 0.3, "mf": 0.3, "ff": 0.2}),
    # v41: v40 at ff gamma 2.5
    "v41": dict(gamma={"pp": 0.45, "mf": 0.75, "ff": 2.5}),
    # v42: v40 with the wander back on the lip at gain 1.5 (on the bore it churned the partials'
    # phases: B-flat 2 / G3 / F4 mf 0.23 / 0.24 / 0.46 rad, takes 0.02-0.14; on the lip at 1 /
    # 2: 0.06 / 0.03 / 0.07, 0.09 / 0.05 / 0.10; "both" 0.30 / 0.27 / 0.49), the steepening's
    # scale 7000 Pa per gamma at B-flat 2 growing as f^0.5 (ff at 2.0 was an mf's colour, 385-565
    # Hz; scale x f^0.3 / 0.45 / 0.6 at 7000: G3 ff 866 / 1132 / 1527, F4 ff 600 / 840 / 1437,
    # B-flat 4 ff 542 / 625 / 914; TinySOL 1001 / 946 / 1036), the ff overshoot 0.5 (F2 ff BLUNT)
    "v42": dict(wander_on="lip", lip_gain=1.5, ft_ref=7000.0, ft_exp=0.5, gamma={"pp": 0.45, "mf": 0.75, "ff": 2.0},
                overshoot={"pp": 0.3, "mf": 0.3, "ff": 0.5}),
    # v43: v42 at 6500 Pa x f^0.6
    "v43": dict(ft_ref=6500.0, ft_exp=0.6),
    # v44: v43 with the ff turbulence 0.002 (the steepened noise was v43's ff AIR: B-flat 3 / F4 /
    # B-flat 4 ff fine at noise 0, jitter and wander no cause) and ff at gamma 2.3 x (f / 196)^-0.13
    # (F2 ff wants 2.5 to speak, B-flat 4 ff 2.0 before its AIR: 41ff GRAIN 6.0 / 3.1 / 0.3 at
    # 2.0 / 2.25 / 2.5, 70ff AIR +2.6 / +9.3 / +17.3)
    "v44": dict(noise={"pp": 0.006, "mf": 0.006, "ff": 0.002}, gamma={"pp": 0.45, "mf": 0.75, "ff": 2.3},
                ff_tilt=0.13),
    # v45: v44 with no turbulence at ff (v44's F4 / B-flat 4 ff AIR +5.9 / +4.7 at 0.002)
    "v45": dict(noise={"pp": 0.006, "mf": 0.006, "ff": 0.0}),
    # v46, round 11: v44 with the lip aimed 30 cents over the bore's resonance (19 in v32-v45) and
    # the ff overshoot 0.2 (0.5 in v42-v45). The start's pitch at 20 ms (`tb_probe6.py attack`):
    # the aim is the lever (B-flat 2 mf -214 / -115 / -80 / +13 cents at aim 0 / 19 / 30 / 40, F4 pp
    # -403 / -151 / -13 / -23; TinySOL -13, -43), the overshoot moves ff (D3 ff +370 at 0.5, -220
    # with none, +20 at 0.2 with aim 30; TinySOL +56) and G3 ff's attack peak (+11.8 dB at 0.5,
    # +4.8 at 0.2; TinySOL +3.2: the click)
    "v46": dict(lip_aim=30.0, overshoot={"pp": 0.3, "mf": 0.3, "ff": 0.2}),
    # v47: v46 with the conductance 1.0 at B-flat 2 (v37's 0.75 left the cup pressure far under
    # Boutin et al.'s at their B-flat 2: `tb_probe9.py lip`, mouth gamma 0.58, cup h2 -8.6 dB and
    # max / min +0.42 / -0.40 x the mouth pressure, Boutin -5.0 and +1.0 / -2.4; at 1.0: -6.5 and
    # +0.61 / -0.84, F4 -10.5 and +0.68 / -1.23, Boutin -14.0 and +0.86 / -0.97). B-flat 2 mf's
    # centroid 452 -> 565 Hz (TinySOL 628), its colour law 1.02 -> 2.03 (4.84)
    "v47": dict(zeta=1.0),
    # v48: v47 with the open area as h^1.5 (round 6's `area_q`): the colour law at B-flat 2 / C4 /
    # F4 / B-flat 4 mf 1.0 / 2.3 / 1.5 / 1.2 -> 3.2 / 4.3 / 3.6 / 2.4 (TinySOL 4.8 / 2.2 / 2.8 / 3.8)
    "v48": dict(area_q=1.5),
    # v49 (on v47; v48 rejected): the lip's 8-25 Hz flutter 1.4 -> 0.5 cents and the pp turbulence
    # 0.006 -> 0.003 (`tb_probe6.py coh`, frequency coherence F2 mf / B-flat 2 pp / D3 pp 0.89 /
    # 0.78 / 0.78, TinySOL 0.98 / 0.97 / 0.95: no flutter 0.94 / 0.89 / 0.83, no turbulence 0.88 /
    # 0.79 / 0.93; jitter and the pressure's wander no cause), the steepening 6500 -> 5800 Pa
    # (v47's B-flat 2 / D3 ff 1553 / 1977 Hz and AIR +6.7 / +7.2; TinySOL 899 / 858)
    "v49": dict(area_q=1.0, flutter_cents=0.5, noise={"pp": 0.003, "mf": 0.006, "ff": 0.0}, ft_ref=5800.0),
    # v50: v49 with the flutter 0.9 cents on the lip and the bore together (`flutter_on` "both":
    # v49's 0.5 on the lip lost the 10-30 Hz pitch and level flutter, 1.27 / 1.99 -> 1.98 / 2.79;
    # coherence at F2 mf / B-flat 2 pp / D3 pp / C4 mf, 1.4 cents on the lip 0.89 / 0.82 / 0.86 /
    # 0.68, on both 0.92 / 0.82 / 0.89 / 0.78, 1.0 on both 0.93 / 0.85 / 0.88 / 0.78) and the
    # steepening 6200 Pa
    "v50": dict(flutter_cents=0.9, flutter_on="both", ft_ref=6200.0),
    # v51 (on v49; v50 rejected): the steepened part's 20 ms peak held under 1.3 x its steady
    # median (`steep_cap`). The click was the steepening alone: at G3 ff the mouthpiece wave moved
    # 1.0-1.2 x its steady peak at the attack and the release, the steepened part 2.7-3.0 x, the
    # sound 2.8 / 2.3 x; with the cap 1.4 / 1.2 x (TinySOL's attack peaks +3 to +8.6 dB in level)
    "v51": dict(flutter_cents=0.5, flutter_on=None, ft_ref=5800.0, steep_cap=1.3),
    # Round 12's ladder (`docs/winds/w2-brass.md` section 12), on v27's parameters (`_base`): the
    # played transfer function T = P_out / P_mouthpiece (tb_probe12) against Beauchamp's played
    # trombone (Vienna Talk 2010). v27 below cutoff 10.7-12.6 dB per octave (his 11-15: right);
    # above it v27's pp rose 4-5 dB to 4.5 kHz (his fell 13-27), mf - pp at 2.5 kHz 0-3.5 dB (his
    # 9-17), ff - pp 10-18 (his 22-27). The bore's brassiness B 0.71 (Myers et al. 2010's tenor
    # trombone 0.70) and E 5.7 (Campbell & Myers 2023's tenors 5-7); v27's ff mouthpiece +12 / -19
    # kPa (Gilbert & Petiot's +15 / -20): the bore and the ff pressure are right, the fall of the
    # linear part above cutoff and the steepening at mf are not. v52 is the offline fit to his bands
    # (`tb_probe12.py fit`: summed squared distance 3683 -> 724 over B-flat 2, F3, B-flat 3, F4):
    # the linear part low-passed at 1.1 kHz, the steepening nearly off at pp. Rejected: TinySOL 1.00
    # (9 over 1.5; v27 0.88, 6), listener 1 / 1 (F2 ff BLUNT); centroid B-flat 2 mf 410 Hz (take 628,
    # v27 484), F4 ff 666 (take 946). With the bell measured right the sound is darker still: the
    # colour the takes have and v27 lacks is the mouthpiece's (v27's B-flat 2 mf h2 -16 dB re h1),
    # not the bell's. mf's band shape (Beauchamp: +6 dB at 2-3 kHz, -7 at 4-5) no steepening gain
    # gives: the steepened part comes out flat to 5 kHz
    "v52": dict(_base="v27", lin_lp=(1100.0, 2), steep_gain={"pp": 0.1, "mf": 0.5, "ff": 0.7}),
    # Round 13's ladder (section 13): the mouthpiece spectrum. Beauchamp 2012's T below 1 kHz is
    # one curve for every note and dynamic (Table 1), so a take's mouthpiece harmonics are its
    # radiated ones less that curve (`tb_probe13.py`). v27's h2 sat 9-16 dB under the takes' at
    # B-flat 2, B-flat 3, C4, F4 and 20+ at F2. At B-flat 2 the cause is the bore's second
    # resonance, 62-70 cents under the series of the higher ones: played on its own peak the
    # note's harmonics miss theirs. No lip knob closed it (zeta 0.5 / 1.0, x0_rel 0.5, area_q
    # 1.5-3: h2 moved 1-5 dB); the lip aimed where the harmonics sit on the peaks did
    # (`coop_cents`: B-flat 2 +62 cents, every other note -8 to +10): B-flat 2 mf rms 14.2 -> 4.3 dB,
    # but by lowering h1 off its own peak, not by raising the harmonics: the played T (output over
    # mouthpiece) went from Beauchamp's +10 at h2 to -5 and the sound darker. Rejected (below)
    "v53": dict(_base="v27", lip_aim="coop"),
    # v54: v27 on a bore whose resonances above the note's own are moved to the note's harmonic
    # series (`aligned_voice`: F2 by 154 cents, B-flat 2 by 62, the rest by -8 to +10), the lip
    # on its own peak as in v27 (v53's ladder: TinySOL 0.87 (6) but 4 / 5 listener failures, all
    # at B-flat 2: pp and mf darker, centroid 297 / 340 Hz against the take's 425 / 628, and ff
    # without its attack peak, the lip played 62 cents off its own peak). Mouthpiece rms (tb_probe13):
    # F2 mf 22.1 -> 11.8, B-flat 2 mf 14.2 -> 7.1. Ladder: TinySOL 0.84 (6; odd/even 5.37 -> 4.48,
    # slope change 1.82 -> 1.10, coherence 2.64 -> 3.81), 20 / 21 sound; listener 4 / 4: F2 ff
    # jumps to its octave (its h2 now on a peak), B-flat 2 mf and ff GRAIN (the steepened part's
    # level, 0.42 dB at 2-20 Hz against v27's 0.32; with p_ref 0 the cell passes). B-flat 2 mf's
    # centroid 624 Hz (take 628, v27 484). Half the move (`mode_align=0.5`) keeps F2 ff on its
    # note but B-flat 2 ff's GRAIN stays (and at 0.3, and with p_ref 3500-4500). Rejected
    "v54": dict(_base="v27", mode_align=True),
    # Round 14 (section 14): the second resonance's flatness is the 88H's own. Braden measured it
    # (thesis 2006, Fig. 8.4: peak 2 63 cents under peak 4 with BIAS; his calculation from the
    # bore this model follows, 69; this model 70). What was not a trombone was the slide: every
    # note had its own slide length, set so its own resonance was the note. v55 plays every note
    # at its position (`position_len`: the fourth resonance tuned, the same bore for all of a
    # position's notes) with the lip at the regime where the note's harmonics sit on the peaks
    # (`coop_cents`, re the note's own resonance). Each note's regime then falls within -15 to +16
    # cents of the note with no slide moved (F2's own resonance 173 cents under it, B-flat 2's 77);
    # the slide's last small move tunes it as before
    "v55": dict(_base="v27", slide="position", lip_aim="coop"),
    # v56: v55 re-sized on its bore. The slide moves the bore itself (`slide_rebuild`: modes,
    # radiation and forward wave from the moved length, not a scale on the modes); the lip no
    # more than 60 cents above its own resonance (`lip_aim_cap`, the slide does the rest: at 80
    # B-flat 2 ff lost its attack peak, at the full +180 F2 sat on the edge of its C3 regime and
    # started there); the steepening 0.7 at ff (B-flat 2 ff 1327 -> 841 Hz, take 899; the 4-8 kHz
    # AIR gone); the lip's slow pitch wander 2.5 cents (4.5: off its own peak the wander moves
    # the level, B-flat 2 ff 0.27 dB at 2-20 Hz, 0.15 without it)
    "v56": dict(_base="v27", slide="position", lip_aim="coop", slide_rebuild=True, lip_aim_cap=60.0,
                steep_gain={"pp": 1.0, "mf": 1.0, "ff": 0.7}, fluct_cents=2.5),
    # v57: v56 with the slow pitch wander back at 4.5 cents but on the lip and the bore together
    # (`wander_on="both"`: the regime keeps its place on the peaks as it wanders, so the level
    # stays; v56's 2.5 cents took frequency coherence 0.98 -> 3.43 and pitch wander 1.15 ->
    # 1.74), and the steepening per note (`steep_gain_exp` 0.68: x 0.7 at B-flat 2, 1.8 at
    # B-flat 4) where v56's 0.7 at every ff left the high notes dark (B-flat 4 ff 735 Hz, take
    # 1036) and the soft-to-loud slope change 4.61
    "v57": dict(_base="v27", slide="position", lip_aim="coop", slide_rebuild=True, lip_aim_cap=60.0,
                steep_gain=1.0, steep_gain_exp=0.68, wander_on="both"),
    # v58: v56 with v27's wander (4.5 cents on the lip; v57's "both" churned, 0.86 -> 6.47, as
    # round 10 found) and v57's steepening per note instead of v56's 0.7 at every ff
    "v58": dict(_base="v27", slide="position", lip_aim="coop", slide_rebuild=True, lip_aim_cap=60.0,
                steep_gain=1.0, steep_gain_exp=0.68),
    # round 15: v55 (no slide rebuild, no aim cap: they made B-flat 2 ff's GRAIN, 0.42 dB against
    # v55's 0.27); the ff steepening sized per note on TinySOL fits gain 1.02 x (f / 196)^0.04,
    # i.e. v55's own (no exponent); F2, its partial-2 regime held by the upper peaks: the lip's
    # wander at half at ff (its slow pitch wander 2.3 -> 1.2 c, takes 0.3-3.3; grain 0.45 -> 0.26
    # dB; at mf it fell into C3) and the pressure behind the tongue at ff 2.5 (attack peak -4.5 -> +8.7 dB, takes +8.4)
    "v59": dict(_base="v55", slide_guard=150.0,
                low_notes=(100.0, {"lip_gain": {"ff": 1.5}, "overshoot": {"ff": 2.5}})),
    # round 16: the player per note (`note_table`), fitted cell by cell on the TinySOL take's own
    # centroid, slow pitch wander and attack peak (`tb_fit16.py fit`); knots at the seven notes
    "v60": dict(_base="v55", slide_guard=150.0, note_table={
        "lip_gain": {"ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0}},
        "noise": {"pp": {41: 0.006, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.012, 65: 0.012, 70: 0.012}},
        "overshoot": {"ff": {41: 2.5, 46: 2.2, 50: 0.5, 55: 0.5, 60: 0.5, 65: 0.5, 70: 0.5}},
        "fluct_gamma": {"ff": {41: 0.025, 46: 0.006, 50: 0.025, 55: 0.025, 60: 0.025, 65: 0.025, 70: 0.025}},
        "gamma": {"mf": {41: 1.3, 46: 0.75, 50: 0.75, 55: 0.75, 60: 0.75, 65: 0.75, 70: 0.75}},
        "steep_gain": {"ff": {41: 1.0, 46: 0.72, 50: 0.81, 55: 1.16, 60: 1.50, 65: 0.79, 70: 1.10}},
    }),
    "v61": dict(_base="v55", slide_guard=150.0, note_table={
        "lip_gain": {"ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0}},
        "noise": {"pp": {41: 0.006, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.012, 65: 0.012, 70: 0.012}},
        "overshoot": {"ff": {41: 2.5, 46: 2.2, 50: 0.5, 55: 0.5, 60: 0.5, 65: 0.5, 70: 0.5}},
        "fluct_gamma": {"ff": {41: 0.025, 46: 0.006, 50: 0.025, 55: 0.025, 60: 0.025, 65: 0.025, 70: 0.025}},
        "gamma": {"mf": {41: 1.3, 46: 0.75, 50: 0.75, 55: 0.75, 60: 0.75, 65: 0.75, 70: 0.75},
                  "pp": {41: 0.45, 46: 0.45, 50: 0.45, 55: 0.25, 60: 0.25, 65: 0.25, 70: 0.25}},
        "steep_gain": {"ff": {41: 1.0, 46: 0.72, 50: 0.81, 55: 1.16, 60: 1.50, 65: 0.79, 70: 1.10},
                       "mf": {41: 1.0, 46: 3.0, 50: 2.3, 55: 1.0, 60: 1.0, 65: 1.0, 70: 1.0}},
    }),
    "v62": dict(_base="v55", slide_guard=150.0, note_table={
        "lip_gain": {"ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0}},
        "noise": {"pp": {41: 0.006, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.012, 65: 0.012, 70: 0.012}},
        "overshoot": {"ff": {41: 2.5, 46: 2.2, 50: 0.5, 55: 0.5, 60: 0.1, 65: 0.0, 70: 0.25},
                      "mf": {41: 1.2, 46: 1.2, 50: 1.2, 55: 1.2, 60: 0.0, 65: 0.0, 70: 0.6}},
        "fluct_gamma": {"ff": {41: 0.025, 46: 0.006, 50: 0.025, 55: 0.025, 60: 0.025, 65: 0.025, 70: 0.025}},
        "gamma": {"mf": {41: 1.3, 46: 0.75, 50: 0.75, 55: 0.75, 60: 0.75, 65: 0.75, 70: 0.75},
                  "pp": {41: 0.45, 46: 0.45, 50: 0.45, 55: 0.25, 60: 0.25, 65: 0.25, 70: 0.25}},
        "steep_gain": {"ff": {41: 1.0, 46: 0.72, 50: 0.81, 55: 1.16, 60: 1.50, 65: 0.79, 70: 1.10},
                       "mf": {41: 1.0, 46: 3.0, 50: 2.3, 55: 1.0, 60: 1.0, 65: 1.0, 70: 1.0}},
    }),
    "v63": dict(_base="v55", slide_guard=150.0, note_table={
        "lip_gain": {"ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0}},
        "noise": {"pp": {41: 0.006, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.012, 65: 0.012, 70: 0.012}},
        "overshoot": {"ff": {41: 2.5, 46: 2.2, 50: 0.5, 55: 0.5, 60: 0.1, 65: 0.0, 70: 0.25},
                      "mf": {41: 1.2, 46: 1.2, 50: 1.2, 55: 1.2, 60: 0.0, 65: 0.0, 70: 0.6}},
        "fluct_gamma": {"ff": {41: 0.025, 46: 0.006, 50: 0.025, 55: 0.025, 60: 0.025, 65: 0.025, 70: 0.025}},
        "gamma": {"mf": {41: 1.3, 46: 0.75, 50: 0.75, 55: 0.75, 60: 0.75, 65: 0.75, 70: 0.75},
                  "pp": {41: 0.45, 46: 0.45, 50: 0.45, 55: 0.25, 60: 0.25, 65: 0.25, 70: 0.25}},
        # round 17: the lips' rest opening at C4-B-flat 4 (unpressed, `x0_rel` 0), fitted on the TinySOL
        # takes' odd/even (neighbours' median); the closed share falls from 0.49 to 0.22-0.37
        "x0_rel": {"pp": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.9, 65: 0.0, 70: 0.0},
                   "mf": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.0, 65: 0.0, 70: 0.0},
                   "ff": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.0, 65: 0.0, 70: 0.0}},
        "x0": {"pp": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 0.02, 65: 2.0, 70: 2.9},
               "mf": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 10.0, 65: 5.0, 70: 5.0},
               "ff": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 2.0, 65: 10.0, 70: 10.0}},
        "steep_gain": {"ff": {41: 1.0, 46: 0.72, 50: 0.81, 55: 1.16, 60: 1.50, 65: 0.79, 70: 1.10},
                       "mf": {41: 1.0, 46: 3.0, 50: 2.3, 55: 1.0, 60: 1.0, 65: 1.0, 70: 1.0}},
    }),
    "v64": dict(_base="v55", slide_guard=150.0, note_table={
        "lip_gain": {"ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0},
                     "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 3.0, 70: 3.0}},
        "noise": {"pp": {41: 0.006, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.012, 65: 0.012, 70: 0.012}},
        "overshoot": {"ff": {41: 2.5, 46: 2.2, 50: 0.5, 55: 0.5, 60: 0.1, 65: 0.0, 70: 0.25},
                      "mf": {41: 2.7, 46: 1.2, 50: 1.2, 55: 1.2, 60: 0.0, 65: 0.0, 70: 0.6}},
        "fluct_gamma": {"ff": {41: 0.025, 46: 0.006, 50: 0.025, 55: 0.025, 60: 0.025, 65: 0.025, 70: 0.025}},
        "gamma": {"mf": {41: 1.3, 46: 0.75, 50: 0.75, 55: 0.75, 60: 0.75, 65: 0.75, 70: 0.75},
                  "pp": {41: 0.45, 46: 0.45, 50: 0.45, 55: 0.2, 60: 0.25, 65: 0.25, 70: 0.25}},
        # round 17: the lips' rest opening at C4-B-flat 4 (unpressed, `x0_rel` 0), fitted on the TinySOL
        # takes' odd/even (neighbours' median); the closed share falls from 0.49 to 0.22-0.37
        "x0_rel": {"pp": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.9, 65: 0.0, 70: 0.0},
                   "mf": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.0, 65: 0.0, 70: 0.0},
                   "ff": {41: 0.9, 46: 0.9, 50: 0.9, 55: 0.9, 60: 0.0, 65: 0.0, 70: 0.0}},
        "x0": {"pp": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 0.02, 65: 2.0, 70: 2.9},
               "mf": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 10.0, 65: 5.0, 70: 5.0},
               "ff": {41: 0.02, 46: 0.02, 50: 0.02, 55: 0.02, 60: 2.0, 65: 10.0, 70: 10.0}},
        # round 17: refitted on the TinySOL neighbours' median, on this table (items 1 and 4)
        "steep_gain": {"ff": {41: 1.0, 46: 0.68, 50: 0.86, 55: 1.2, 60: 1.1, 65: 0.5, 70: 0.3},
                       "mf": {41: 1.0, 46: 3.0, 50: 2.33, 55: 1.0, 60: 1.0, 65: 1.0, 70: 1.0}},
        # round 17: the lip channel's conductance, the colour of the open high soft notes
        "zeta": {"pp": {41: 0.25, 46: 0.25, 50: 0.25, 55: 0.25, 60: 0.25, 65: 0.18, 70: 0.25},
                 "mf": {41: 0.25, 46: 0.25, 50: 0.25, 55: 0.25, 60: 0.25, 65: 0.13, 70: 0.12}},
        # round 17: F2 mf's tongue let go over 30 ms, its overshoot refitted (+7 dB)
        "t_tongue": {"mf": {41: 0.03, 46: 0.003, 50: 0.003, 55: 0.003, 60: 0.003, 65: 0.003, 70: 0.003}},
    }),
    # Round 16's ladder (v27 stays official until the owner's ear: the summaries disagree): TinySOL
    # median (over 1.5) / listener sax, W2: v60 0.88 (6) / 0, 0; v62 0.89 (5) / 0, 0 (v27 0.88 (6)
    # / 0, 0). Iowa once: v62 1.29 (7), v27 1.09 (9). v61 (v62 without the high notes' overshoot)
    # was not laddered. Clips 80-82 (v62 against v27). Odd/even (6.76) is not in the table's reach:
    # C4 mf's press 0.95-1.1 moves it 9 -> 6 dB (take -1.3)
    # Round 15's ladder, rejected (v27 stays, bit-identical): v59 TinySOL 0.99 (6) / listener sax,
    # W2: 5, 6 (v55 9, 11). F2 ff passes every gate; left: F2 pp-mf dark (AIR 0.2-1 kHz), B-flat 2
    # ff bright (AIR 4-8 kHz; 0.73 at ff alone clears it) and blunt (+0.7 dB, takes +7.1)
    # Round 14's ladder, all rejected (v27 stays, bit-identical). TinySOL median (over 1.5) /
    # listener sax, W2: v55 0.92 (7) / 9, 11 (frequency coherence 0.98 and partials 2-5 0.85, the
    # best yet; F2 at every dynamic on the edge of its C3 regime, B-flat 2 ff bright); v56 0.95
    # (6) / 4, 3 (coherence 3.43, slope change 4.61); v57 1.11 (6) / 4, 4 (churn 6.47); v58 1.14
    # (5) / 4, 5. Left: B-flat 2 ff's GRAIN (the lip's wander off its own peak moves the level),
    # the starts on the new regime
    # Round 11's ladder, all rejected (v27 stays, bit-identical; v49 the best of the new lip).
    # TinySOL median (features over 1.5) / listener sax, W2: v44 1.09 (8) / 4, 2; v46 1.40 (12) /
    # 2, 0; v47 1.17 (8) / 4, 3; v48 1.36 (11; C4 ff silent) / 14, 14; v49 1.16 (8) / 1, 0; v50
    # 1.21 (6) / 3, 2; v51 1.21 (8) / 2, 1. Iowa once: v27 1.09 (9), v44 1.41 (12), v49 1.33 (12).
    # Probed, not adopted: the steepening at a steady amplitude per dynamic (`steep_pa`) and by the
    # wave's steepest slope (`steep_shock`): ff's centroid per note at one setting still spans
    # 375-2414 Hz; the swing at Boutin's swept share (0.45 at B-flat 2) sits on a regime jump
    # (0.25 at gain 0.2, 0.79 and cup h3 +18 dB at 0.35)
    # Round 10's ladder, all rejected (v27 stays; v44 the best of the new lip). TinySOL median
    # (features over 1.5) / renders that sound / listener sax, W2: v27 0.88 (6) / 21 / 0, 0; v37
    # 1.24 (10) / 21 / 5; v38 1.26 (10) / 19 / 17; v39 1.29 (11) / 19 / 17-18; v40 1.07 (9) / 20 /
    # 1, 0 (the churn 8.99: the wander on the bore); v41 1.14 (9) / 21 / 2, 1; v42 1.13 (7) / 20 /
    # 4, 6; v43 1.09 (6) / 20 / 6, 7; v44 1.09 (8) / 21 / 4, 2; v45 1.17 (8) / 21 / 4, 2. Iowa once:
    # v27 1.09 (9), v36 1.42 (13), v44 1.41 (12; the pitch at 20 ms 4.64, v27 2.15). v44's G3 ff
    # opens with a click 12 dB over its steady peak (the attack's wave steepened at once). The
    # swing (swept flow, `swing`) at gain 0.05 changed little, at 0.2 broke every cell it touched.
    # Round 9's ladder, all rejected (v27 stays). TinySOL median (features over 1.5) / renders
    # that sound / listener failures sax / W2: v27 0.88 (6) / 21 / 0 / 0; v32 1.36 (13) / 19 /
    # 39 / 40; v33 1.25 (10) / 19; v34 1.27 (10) / 18 / 44 / 47; v35 1.25 (10) / 20 / 45 / 46;
    # v36 1.12 (8) / 20 / 36 / 36. Iowa, once: v27 1.09 (9), v32 1.47, v35 1.39, v36 1.42 (13).
    # Won: odd/even 5.37 -> 2.50-2.99 (Iowa 4.26 -> 1.67-2.40), the build of partials 2-5 1.77
    # -> 1.08, F4 pp's colour. Lost: brightening soft to loud 1.20 -> 4.2-4.6, the colour law
    # 2.97 -> 4.8-5.2, the pitch at 20 ms 1.05 -> 2.6-3.1, and the listener: the loud notes
    # breathy (AIR: an irregular lip at ff) and the level grained 0.5-1 dB at 2-20 Hz at most
    # notes (the takes at most 0.2): the elastic contact makes the lip an impact oscillator that
    # beats against the bore (B-flat 4 mf: 0.31 dB without the contact, 1.05 with; damping the
    # contact leaves 0.7-0.9)
}
TB_LATEST = "v27"


# round 17: v64 without the conductance knots and F2 mf's slow tongue and its overshoot (v63 ->
# v64 lost frequency coherence 1.27 -> 1.72): the rest opening with the steepening and pp refits
_t65 = {k: v for k, v in TB_VERSIONS["v64"]["note_table"].items() if k not in ("zeta", "t_tongue")}
_t65["overshoot"] = dict(_t65["overshoot"], mf={**_t65["overshoot"]["mf"], 41: 1.2})
TB_VERSIONS["v65"] = dict(_base="v55", slide_guard=150.0, note_table=_t65)
# Round 17's ladder (none beats v62 or v27; v27 stays, bit-identical). TinySOL median (over 1.5) /
# listener sax, W2: v63 1.06 (4) / 1, 1 (B-flat 4 ff AIR); v64 0.94 (7) / 0, 0; v65 1.04 (6) / 0, 0
# (v62 0.89 (5), v27 0.88 (6)). The rest opening takes odd/even 6.76 -> 2.37 (Iowa, held out,
# 6.14 -> 2.31) and costs level flutter 3-8 Hz 0.89 -> 1.44 and churn 1.03 -> 1.36. Iowa once at
# the end: v64 1.20 (8), v62 1.29 (7), v27 1.09 (9)


# round 18: v63's open lips made steady. Per cell on the TinySOL neighbours: the open lip's
# pitch follows its tension more, so the lip's wander is sized down at F4-B-flat 4 (F4 ff 1.03
# meets the takes' churn 0.04; B-flat 4 mf 0.5-1.5 spans 0.03-0.08; their slow wander then
# 0.0-0.5 c, takes 0.0-0.3) and C4 mf's turbulence to 0.003 (frequency coherence 0.73 -> 0.96,
# takes 0.97). v64's refits kept except F4's conductance knots (pp 0.18: coherence 0.79 -> 0.44;
# mf 0.13: 0.95 -> 0.79); B-flat 4 mf's (0.12) costs none and stays
_t66 = {k: (dict(v) if isinstance(v, dict) else v) for k, v in TB_VERSIONS["v64"]["note_table"].items()
        if k != "t_tongue"}
_t66["overshoot"] = dict(_t66["overshoot"], mf={**_t66["overshoot"]["mf"], 41: 1.2})
_t66["zeta"] = {"mf": {41: 0.25, 46: 0.25, 50: 0.25, 55: 0.25, 60: 0.25, 65: 0.25, 70: 0.12}}
_t66["lip_gain"] = {
    "ff": {41: 1.5, 46: 0.5, 50: 3.0, 55: 3.0, 60: 3.0, 65: 1.0, 70: 1.0},
    "mf": {41: 2.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 1.0, 70: 0.8},
    "pp": {41: 0.5, 46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0, 65: 1.0, 70: 1.0}}
_t66["noise"] = dict(_t66["noise"], mf={41: 0.012, 46: 0.012, 50: 0.012, 55: 0.012, 60: 0.003, 65: 0.012,
                                         70: 0.012})
TB_VERSIONS["v66"] = dict(_base="v55", slide_guard=150.0, note_table=_t66)
# round 18: v66 with the ff steepening refitted on TinySOL's centroids corrected for half the
# room (the Iowa/TinySOL centroid ratio at catalogue notes outside the fit, tb_fit16 room:
# ff x1.31-1.38). F2 ff stays at 1.0: 1.2 gives AIR/PITCH before it reaches the target
_t67 = dict(_t66)
_t67["steep_gain"] = dict(_t66["steep_gain"],
                          ff={41: 1.0, 46: 0.77, 50: 0.955, 55: 1.3, 60: 1.22, 65: 0.62, 70: 0.46})
TB_VERSIONS["v67"] = dict(_base="v55", slide_guard=150.0, note_table=_t67)
# round 18: v67 with the breath's wander let past 3 Hz. `fluct_lp` 3 Hz (from v7) left no motion
# where the takes have it: the pp takes' level moves 6-10 dB more at 10-30 Hz. Opened to 30 Hz
# and sized down (0.025 -> 0.015), F4 pp meets grain 0.13 / 0.13 and -44 / -45 dB; the cells
# that already moved as the takes do keep 3 Hz
_MID7 = (41, 46, 50, 55, 60, 65, 70)
_t68 = dict(_t67)
_t68["fluct_lp"] = {"pp": dict(zip(_MID7, (30.0,) * 7)),
                    "mf": dict(zip(_MID7, (30.0, 30.0, 3.0, 3.0, 8.0, 8.0, 30.0))),
                    "ff": dict(zip(_MID7, (30.0, 30.0, 3.0, 3.0, 3.0, 8.0, 30.0)))}
_t68["fluct_gamma"] = {"pp": dict(zip(_MID7, (0.025, 0.015, 0.02, 0.015, 0.02, 0.015, 0.015))),
                       "mf": dict(zip(_MID7, (0.025, 0.025, 0.025, 0.025, 0.02, 0.02, 0.015))),
                       "ff": dict(zip(_MID7, (0.025, 0.01, 0.012, 0.012, 0.012, 0.025, 0.025)))}
TB_VERSIONS["v68"] = dict(_base="v55", slide_guard=150.0, note_table=_t68)
# v68 at mf/ff opened cells it had not been tried on: F2 mf/ff and B-flat 2 mf fire GRAIN (0.41-
# 0.46 dB, takes 0.21), B-flat 2 and F4 mf AIR. v69: the open wander at pp only, mf and ff as v67
_t69 = dict(_t67)
_t69["fluct_lp"] = {"pp": _t68["fluct_lp"]["pp"]}
_t69["fluct_gamma"] = dict(_t67["fluct_gamma"], pp=_t68["fluct_gamma"]["pp"])
TB_VERSIONS["v69"] = dict(_base="v55", slide_guard=150.0, note_table=_t69)
# v70: v69 with v68's mf/ff wander kept where it fired no gate (C4 and B-flat 4 mf, B-flat 2-B-flat 4
# ff); F2 mf/ff, B-flat 2 mf and F4 mf as v67
_t70 = dict(_t69)
_t70["fluct_lp"] = dict(_t69["fluct_lp"], mf=dict(zip(_MID7, (3.0, 3.0, 3.0, 3.0, 8.0, 3.0, 30.0))),
                        ff=dict(zip(_MID7, (3.0, 30.0, 3.0, 3.0, 3.0, 8.0, 30.0))))
_t70["fluct_gamma"] = dict(_t69["fluct_gamma"],
                           mf=dict(zip(_MID7, (0.025, 0.025, 0.025, 0.025, 0.02, 0.025, 0.015))),
                           ff=_t68["fluct_gamma"]["ff"])
TB_VERSIONS["v70"] = dict(_base="v55", slide_guard=150.0, note_table=_t70)


# round 19: v70 with the steepening following the breath's wander (`steep_follow`, k per cell). The
# takes brighten 2-5 dB above 1.5 kHz per dB of level under it within the note; v70 held its
# colour (C4 mf -0.16, C4 ff -0.05, G3 mf 1.28). k interpolated per cell between k 0 and 7 to the
# TinySOL neighbours' law; the breath's wander scaled by the level flutter k 0 had over what k
# adds. At pp and at F2 mf the steepening is too small to follow (the law barely moves at k 7)
_t71 = dict(_t70)
_t71["steep_follow"] = {"pp": dict(zip(_MID7, (0.0, 0.0, 0.0, 0.0, 0.0, 3.8, 0.0))),
                        "mf": dict(zip(_MID7, (0.0, 4.7, 0.0, 8.0, 7.3, 1.3, 1.7))),
                        "ff": dict(zip(_MID7, (2.2, 0.0, 0.0, 0.0, 3.2, 1.0, 1.5)))}
_t71["fluct_gamma"] = {"pp": dict(zip(_MID7, (0.025, 0.015, 0.02, 0.015, 0.02, 0.013, 0.015))),
                       "mf": dict(zip(_MID7, (0.025, 0.023, 0.025, 0.022, 0.010, 0.0195, 0.011))),
                       "ff": dict(zip(_MID7, (0.022, 0.01, 0.012, 0.012, 0.0107, 0.0195, 0.0165)))}
TB_VERSIONS["v71"] = dict(_base="v55", slide_guard=150.0, note_table=_t71)
# v71 fired AIR at B-flat 2 mf and F4 mf (4-8 kHz 3.6 / 3.1 dB over the takes: the following
# steepened part's motion reads as breath) and BLUNT at F2 ff: v72 leaves those three as v70
_t72 = dict(_t71)
_t72["steep_follow"] = dict(_t71["steep_follow"], mf=dict(zip(_MID7, (0.0, 0.0, 0.0, 8.0, 7.3, 0.0, 1.7))),
                            ff=dict(zip(_MID7, (0.0, 0.0, 0.0, 0.0, 3.2, 1.0, 1.5))))
_t72["fluct_gamma"] = dict(_t71["fluct_gamma"],
                           mf=dict(zip(_MID7, (0.025, 0.025, 0.025, 0.022, 0.010, 0.025, 0.011))),
                           ff=dict(zip(_MID7, (0.025, 0.01, 0.012, 0.012, 0.0107, 0.0195, 0.0165))))
TB_VERSIONS["v72"] = dict(_base="v55", slide_guard=150.0, note_table=_t72)
# v73: v72 with G3 mf/ff and D3 ff's lips no longer pressed shut half the cycle (x0_rel 0; the
# rest opening x0 sized on the TinySOL neighbours' odd/even: G3 mf +3.3 -> -2.8 dB, takes -2.4;
# G3 ff +7.1 -> -1.6, takes -1.5; D3 ff +2.9 -> -1.3, takes +0.1) and their ff steepening refitted
# on the centroid the opening raised; F4 pp's linear part falling above 1.5 kHz (Beauchamp's pp T,
# round 12: 643 -> 593 Hz, odd/even -8.8 -> -13.5, takes 557 / -15.8); F2 mf's tongue let go over
# 30 ms with the overshoot 2.5 (pitch at 20 ms +224 -> +163 cents, attack +6.4 dB, takes +8 / +7.1)
_t73 = dict(_t72)
_t73["x0"] = dict(_t72["x0"], mf={**_t72["x0"]["mf"], 55: 2.0}, ff={**_t72["x0"]["ff"], 50: 0.7, 55: 2.0})
_t73["x0_rel"] = dict(_t72["x0_rel"], mf={**_t72["x0_rel"]["mf"], 55: 0.0},
                      ff={**_t72["x0_rel"]["ff"], 50: 0.0, 55: 0.0})
_t73["steep_gain"] = dict(_t72["steep_gain"], ff={**_t72["steep_gain"]["ff"], 50: 0.8, 55: 0.97})
_t73["lin_lp_hz"] = {"pp": dict(zip(_MID7, (20000.0, 20000.0, 20000.0, 20000.0, 20000.0, 1500.0, 20000.0)))}
_t73["overshoot"] = dict(_t72["overshoot"], mf={**_t72["overshoot"]["mf"], 41: 2.5})
_t73["t_tongue"] = {"mf": dict(zip(_MID7, (0.03, 0.003, 0.003, 0.003, 0.003, 0.003, 0.003)))}
TB_VERSIONS["v73"] = dict(_base="v55", slide_guard=150.0, note_table=_t73)
# Round 19's ladder. TinySOL median (over 1.5) / listener sax, W2: v70 0.87 (3) / 0, 0; v71 0.90 (3)
# / 3, 2; v72 0.90 (3) / 0, 0 (colour law 3.09 -> 1.96); v73 0.83 (1) / 0, 0 (odd/even 2.41 -> 1.29).
# Iowa once at the end: v73 1.23 (6), v70 1.06 (7), v27 1.09 (9): the summaries disagree, so v73
# goes to the owner's ear (clips 60-63) and v70 stays; v27 and v70 bit-identical


# round 20: v73 with the following slowed (`steep_follow_lp` 3 Hz): the brightness follows the
# breath's slower motion only. C4 mf / B-flat 4 ff / F4 ff / G3 mf: level flutter 3-8 Hz 0.27 / 0.22
# / 0.19 / 0.16 -> 0.18 / 0.16 / 0.17 / 0.14 (takes 0.17 / 0.15 / 0.10 / 0.15), the law 1.02 / 2.53 /
# 2.46 / 3.14 -> 0.85 / 2.39 / 2.30 / 3.06 (takes 2.78 / 2.47 / 2.41 / 4.14); churn unchanged
TB_VERSIONS["v74"] = dict(_base="v55", slide_guard=150.0, note_table=_t73, steep_follow_lp=3.0)
# Round 26: v78 (on v74), the breath's last share arriving slowly where the swap ranking put the
# attack first (`tb_swap26.py`, w2-brass.md section 26): `settle_share` / `settle_ms` per note, read
# off `tb_swap26.py var` on the TinySOL takes (high ff and mf 55 / 65 gain, the low ff and mf 70 lose)
_t78 = dict(_t73, settle_share={"ff": {41: 0.0, 46: 0.0, 50: 0.0, 55: 0.0, 60: 0.5, 65: 0.5, 70: 0.6},
                                "mf": {41: 0.0, 46: 0.0, 50: 0.0, 55: 0.5, 60: 0.3, 65: 0.5, 70: 0.0}},
              settle_ms={"ff": {41: 80.0, 70: 120.0}, "mf": {41: 80.0, 70: 80.0}})
TB_VERSIONS["v78"] = dict(_base="v55", slide_guard=150.0, note_table=_t78, steep_follow_lp=3.0)
# Round 27: the lips' closure. Read cycle by cycle (`tb_lip24.py columns`), v74's lips are shut
# 0.29-0.49 of the cycle at every Copley & Strong column (measured 0.05-0.20; rounds 24-25's fold
# had read 0.00 above B-flat 3). The tissue's loss while they touch (`contact_damp` 2, with a
# light elastic contact, Hertz-like `contact_exp` 1.5) shortens the closure and gives B-flat 2
# its odd partials; sized per register on the columns (cost: closed share 0.05, h2 / h3 3 dB;
# D4 held out): 0.3 at B-flat 2 (cost 118 / 87 -> 33 / 21 f / mp), 0.1 from F3 to D4 at f
# (28 / 39 / 15 -> 21 / 23 / 9), off above (F4 / A-flat 4 f 19 / 23 -> 28 / 24 with it) and
# off from B-flat 3 at mp (18 / 10 / 23 -> 59 / 24 / 53 with it). pp takes mf's law (no column).
_cl79 = {"ff": {41: 0.3, 46: 0.3, 50: 0.2, 55: 0.1, 60: 0.1, 65: 0.0, 70: 0.0},
         "mf": {41: 0.3, 46: 0.3, 50: 0.2, 55: 0.05, 60: 0.0, 65: 0.0, 70: 0.0}}
_cd79 = {"ff": {41: 2.0, 46: 2.0, 50: 2.0, 55: 2.0, 60: 2.0, 65: 0.0, 70: 0.0},
         "mf": {41: 2.0, 46: 2.0, 50: 2.0, 55: 2.0, 60: 0.0, 65: 0.0, 70: 0.0}}
_t79 = dict(_t73, contact=dict(_cl79, pp=_cl79["mf"]), contact_damp=dict(_cd79, pp=_cd79["mf"]))
TB_VERSIONS["v79"] = dict(_base="v55", slide_guard=150.0, note_table=_t79, steep_follow_lp=3.0,
                          contact_exp=1.5)
# v79 on the takes (`tb_swap26.py var`, total JND as is -> v79): G3 ff 11.3 -> 9.5 and C4 ff
# 14.7 -> 14.1, their starts darker and slower as the real ones (-4 to -8 ERB and -10 to -13 dB
# at 30 ms); B-flat 2 ff 9.3 -> 13.7 and mf 10.3 -> 14.0 (a bright start, +1.8 dB over: its start
# was fitted on the old lip). v80: the closure only where it is mild, ff D3-C4 (contact 0.1).
_t80 = dict(_t73, contact={"ff": {41: 0.0, 46: 0.0, 50: 0.1, 55: 0.1, 60: 0.1, 65: 0.0, 70: 0.0}},
            contact_damp={"ff": {41: 0.0, 46: 0.0, 50: 2.0, 55: 2.0, 60: 2.0, 65: 0.0, 70: 0.0}})
TB_VERSIONS["v80"] = dict(_base="v55", slide_guard=150.0, note_table=_t80, steep_follow_lp=3.0,
                          contact_exp=1.5)
# Round 28: v81, v74's player on the closure law fitted on Copley & Strong's ten columns (D4 held
# out; `tb_closure28.py fit`): s = 0.076 (gamma / 1.6)^-1.25 exp(-0.20 (midi - 60)), capped at 3
# (the largest s read); contact 0.1 s, contact_damp 2 s. Summed column cost 450 -> 261.
TB_VERSIONS["v81"] = dict(_base="v55", slide_guard=150.0, note_table=_t73, steep_follow_lp=3.0,
                          contact_exp=1.5, closure_law=(0.076, -1.25, -0.20, 0.1, 2.0, 3.0))
# v82: v81 with the steepening refitted (`tb_fit16.py fit v81 <cell> steep_gain cen ... --nb
# --to=v74`, one sweep of three per ff and mf cell the law changes; the best of three, the current
# value on a tie): B-flat 2 ff 0.77 -> 1.7 (centroid 444 -> 572, v74 980), D3 ff 0.8 -> 1.019 (met),
# G3 mf 1.0 -> 1.578 (met). F2 ff/mf, B-flat 2 mf and D3 mf do not move with the steepening at all
# (the closure's loss leaves the flow too weak to steepen): 317-333 Hz / 279 / 311 against v74's
# 643-349 / 508 / 618.
_t82 = dict(_t73, steep_gain={"ff": {**_t73["steep_gain"]["ff"], 46: 1.7, 50: 1.019},
                              "mf": {**_t73["steep_gain"]["mf"], 55: 1.578}})
TB_VERSIONS["v82"] = dict(TB_VERSIONS["v81"], note_table=_t82)
# v83: v82 with the press refitted (`tb_fit16.py fit v82 <cell> x0_rel oe 0.9,0.6,0.3 --nb`, one
# sweep per cell where it is on; met or the best of three): F2 ff 0.695, B-flat 2 ff 0.40, F2 mf
# 0.6, B-flat 2 mf 0.628, D3 mf 0.539, F2 pp 0.671, G3 pp 0.776; B-flat 2, D3 and C4 pp keep 0.9.
# Lightening the press gives the low notes back their regime (B-flat 2 mf grain 4.2 -> 0.14) but
# not their colour (B-flat 2 / D3 mf 352-357 / 324 Hz against the takes' 568 / 620); every pp cell
# from F2 to G3 fires AIR at every press.
_t83 = dict(_t82, x0_rel={"ff": {**_t82["x0_rel"]["ff"], 41: 0.695, 46: 0.40},
                          "mf": {**_t82["x0_rel"]["mf"], 41: 0.6, 46: 0.628, 50: 0.539},
                          "pp": {**_t82["x0_rel"]["pp"], 41: 0.671, 55: 0.776}})
TB_VERSIONS["v83"] = dict(TB_VERSIONS["v81"], note_table=_t83)
# v84: v83 with B-flat 2's start refitted (`tb_fit16.py fit v83 <cell> overshoot pk ... --nb`, one
# sweep each): ff 2.2 -> 1.607, mf 1.2 -> 0.457 meet the neighbours' attack peak (7.65 dB); both
# fire AIR at every value and keep their colour (ff 1920 Hz against the take's 848, mf 339 / 568).
_t84 = dict(_t83, overshoot={"ff": {**_t83["overshoot"]["ff"], 46: 1.607},
                             "mf": {**_t83["overshoot"]["mf"], 46: 0.457}})
TB_VERSIONS["v84"] = dict(TB_VERSIONS["v81"], note_table=_t84)
# v85 (round 29, w2-brass.md 29.2-29.4): v74 with pp's start only replaced (`start_splice`, the held
# note v74's bit for bit from 150 ms): the tongue's gap at the release fitted on the TinySOL take's
# start centroid (`tb_attack29.py fit v74 <note> tongue_gap ...`, best of three): F2 0, B-flat 2 0,
# D3 1.0, G3 0, C4 2.0 (v74 3; F4 and B-flat 4 pp keep 3 and render as v74). The excess brightness
# at 20-40 ms: 2.59 / 3.08 / 0.71 / 1.92 / 0.31 -> 0.82 / 1.32 / 0.14 / 0.10 / 0.05 ERB.
TB_VERSIONS["v85"] = dict(TB_VERSIONS["v74"], start_splice={
    "base": "v74", "t0": 0.12, "t1": 0.15,
    "over": {"pp": {"tongue_gap": {41: 0.0, 46: 0.0, 50: 1.0, 55: 0.0, 60: 2.0, 65: 3.0, 70: 3.0}}}})
# v85's ladder: TinySOL 0.80 (1) as v74, but the listener fails F2 pp BLUNT (the attack +1.7 dB over
# the steady, the take +7.4): at F2 the gap also gave the attack its peak. v86 (the one repair 29.0's
# amendment allows): v85 with F2 pp's gap put back to v74's 3, nothing refitted
TB_VERSIONS["v86"] = dict(TB_VERSIONS["v74"], start_splice={
    "base": "v74", "t0": 0.12, "t1": 0.15,
    "over": {"pp": {"tongue_gap": {41: 3.0, 46: 0.0, 50: 1.0, 55: 0.0, 60: 2.0, 65: 3.0, 70: 3.0}}}})
# v86's ladder: TinySOL 0.81 (1) against v74's 0.80 (1), listener 0 / 0: over the rule's median by
# 0.01, so v74 stays (w2-brass.md 29.6); v86 is the best pp start so far.
# Round 30: v74 on another seed (every parameter v74's), the ladder's own noise (30.0's tolerance)
TB_VERSIONS["v74s"] = dict(TB_VERSIONS["v74"], seed_offset=7919)
# Round 30 (30.0 amended): the judgement on four seeds, the same for every version, fixed before
# any of them was read: <version>r<k>, k = 1..4 (seed 7919 is v74s's)
SEED_OFFSETS = (7919, 15401, 23003, 30011)
# Round 30 step 2: v87, the steepened part scaled in the start only from G3 up at ff and at F4 mf;
# the best of 0.25 / 0.5 / 0.75 on the attack distance was 0.25 at all five cells (fit30-steep.txt).
# Below G3, at pp and at the other mf notes, v87 is v74 (the knots are not extrapolated)
TB_VERSIONS["v87"] = dict(TB_VERSIONS["v74"], start_splice={
    "base": "v74", "t0": 0.12, "t1": 0.15,
    "over": {"ff": {"steep_amount": {55: 0.25, 60: 0.25, 65: 0.25, 70: 0.25}},
             "mf": {"steep_amount": {65: 0.25}}}})
for _b in ("v70", "v74", "v78", "v86", "v87"):
    for _k, _o in enumerate(SEED_OFFSETS, 1):
        TB_VERSIONS[f"{_b}r{_k}"] = dict(TB_VERSIONS[_b], seed_offset=_o)
# Round 31 step 1 (w2-brass.md 31.1-31.2): F2's swell. F2 takes off barely above threshold, and at
# ff the steepening sits near its shock onset. v88h: F2 ff's held steepening 0.85 (its sharpness
# into the takes' range, air and wander down) and a take-off pressure 10 % higher decaying over
# 100 ms (`settle` with a negative share), the whole note. v88: v88h with F2 pp's take-off the
# same, spliced in the start only (from 0.5 s; the held note is v88h's from 0.6 s)
TB_VERSIONS["v88h"] = dict(TB_VERSIONS["v74"], cell_params={(41, "ff"): {"steep_gain": 0.85, "settle": (-0.10, 100.0)}})
TB_VERSIONS["v88"] = dict(TB_VERSIONS["v88h"], start_splice={
    "base": "v88h", "t0": 0.5, "t1": 0.6, "over": {"pp": {"settle": {41: (-0.10, 100.0)}}}})
# the four extra judging seeds fixed in 30.0's amendment, r5-r8
SEED_OFFSETS_EXTRA = (38069, 45007, 52021, 60013)
for _b in ("v74", "v88", "v88h"):
    for _k, _o in enumerate(SEED_OFFSETS + SEED_OFFSETS_EXTRA, 1):
        TB_VERSIONS[f"{_b}r{_k}"] = dict(TB_VERSIONS[_b], seed_offset=_o)
# Round 33 (w2-brass.md 33.0): seeds 5-8 were read for the failures' causes (32.2), so the untouched
# check moves to four new offsets, fixed before any round 33 fit: r9-r12
SEED_OFFSETS_R33 = (67003, 74017, 81019, 88037)
for _k, _o in enumerate(SEED_OFFSETS_R33, 9):
    TB_VERSIONS[f"v74r{_k}"] = dict(TB_VERSIONS["v74"], seed_offset=_o)
# Round 33 (w2-brass.md 33.1-33.3): the lip's slow wander set from one target. The target: a line of
# log slow pitch wander in the note per dynamic through the takes' pooled cell medians (TinySOL,
# Iowa, VSCO-2 CE; `tb_wander33.py target`). The note's wander is linear in the lip's drive (the
# transfer's own slope on lip_gain +0.08, `tb_wander33.py mechanism`), so lip_gain = v74's x target /
# v74's wander (seeds 0-8), knot by knot (`tb_wander33.py law`). B-flat 2 mf's steepening 1.5 in both
# (32.2). F2 ff and F2 pp keep v74's; at the pp cells where v86 moves the tongue's gap (B-flat 2,
# D3, G3, C4) the start keeps v74's lip (spliced from 0.12-0.15 s, as v86).
_t89 = dict(TB_VERSIONS["v74"]["note_table"])
_t89["lip_gain"] = {d: dict(kn) for d, kn in _t89["lip_gain"].items()}
_t89["lip_gain"]["pp"][46] = 1.82
_t89["lip_gain"]["mf"].update({41: 1.48, 46: 1.03})
_t89["steep_gain"] = dict(_t89["steep_gain"], mf={**_t89["steep_gain"]["mf"], 46: 1.5})
TB_VERSIONS["v89h"] = dict(TB_VERSIONS["v74"], note_table=_t89)
TB_VERSIONS["v89"] = dict(TB_VERSIONS["v89h"], start_splice={
    "base": "v89h", "t0": 0.12, "t1": 0.15, "over": {"pp": {"lip_gain": {46: 3.0}}}})
_t90 = dict(_t89)
_t90["lip_gain"] = {
    "pp": {41: 0.5, 46: 1.82, 50: 4.71, 55: 11.11, 60: 18.72, 65: 3.24, 70: 11.36},
    "mf": {41: 1.48, 46: 1.03, 50: 2.61, 55: 3.21, 60: 1.88, 65: 1.08, 70: 12.39},
    "ff": {41: 1.5, 46: 0.38, 50: 2.48, 55: 4.18, 60: 4.01, 65: 1.39, 70: 2.78}}
TB_VERSIONS["v90h"] = dict(TB_VERSIONS["v74"], note_table=_t90)
TB_VERSIONS["v90"] = dict(TB_VERSIONS["v90h"], start_splice={
    "base": "v90h", "t0": 0.12, "t1": 0.15, "over": {"pp": {"lip_gain": {46: 3.0, 50: 3.0, 55: 3.0, 60: 3.0}}}})
# v91: G3 pp's breath noise alone (no law over the blowing pressure: a power law in gamma leaves
# 3.2 dB rms against 3.3 for one value, w2-brass.md 33.4): 0.012 -> 0.005, where its air at 0.2-1 kHz
# meets the takes' median; held note only (a tongue-gap cell)
_t91 = dict(TB_VERSIONS["v74"]["note_table"])
_t91["noise"] = dict(_t91["noise"], pp={**_t91["noise"]["pp"], 55: 0.005})
TB_VERSIONS["v91h"] = dict(TB_VERSIONS["v74"], note_table=_t91)
TB_VERSIONS["v91"] = dict(TB_VERSIONS["v91h"], start_splice={
    "base": "v91h", "t0": 0.12, "t1": 0.15, "over": {"pp": {"noise": {55: 0.012}}}})
# Round 34 step 1 (w2-brass.md 34.1): v74 with the slide moved back when its last move threw the note
# into another regime (`slide_revert`: v74r12's F2 mf, survey seed 29's F2 ff) or when the tracker's
# reading is not the pitch heard (`slide_check`: the survey's A-flat 2 pp on seed 1)
TB_VERSIONS["v93"] = dict(TB_VERSIONS["v74"], slide_revert=True, slide_check=True, held_check=True)
# Round 34 step 2 (w2-brass.md 34.2): v92, the five undecided parts summed with step 1's cure. The
# held note: v88h's F2 ff, v89h's lips (F2 mf, B-flat 2 mf and pp) and B-flat 2 mf's steepening,
# v91h's G3 pp noise, `slide_revert`. The starts, each part's own: v86's pp tongue gap, v87's loud
# steepening from G3 up, v88's F2 pp take-off (its own 0.5-0.6 s span), v89's B-flat 2 pp lip and
# v91's G3 pp noise kept at v74's in the start (where v86's gap also acts, one variant carries both)
_t92 = dict(_t89)
_t92["noise"] = _t91["noise"]
TB_VERSIONS["v92h"] = dict(TB_VERSIONS["v74"], note_table=_t92, slide_revert=True, slide_check=True, held_check=True,
                           cell_params={(41, "ff"): {"steep_gain": 0.85, "settle": (-0.10, 100.0)}})
TB_VERSIONS["v92"] = dict(TB_VERSIONS["v92h"], start_splice={
    "base": "v92h", "t0": 0.12, "t1": 0.15, "windows": {"41-pp": (0.5, 0.6)},
    "over": {"pp": {"tongue_gap": {41: 3.0, 46: 0.0, 50: 1.0, 55: 0.0, 60: 2.0, 65: 3.0, 70: 3.0},
                    "lip_gain": {46: 3.0}, "noise": {55: 0.012}, "settle": {41: (-0.10, 100.0)}},
             "ff": {"steep_amount": {55: 0.25, 60: 0.25, 65: 0.25, 70: 0.25}},
             "mf": {"steep_amount": {65: 0.25}}}})
# the untouched check's four new offsets, fixed in 34.2 before v92 was rendered: r13-r16
SEED_OFFSETS_R34 = (95003, 102001, 109013, 116009)
for _k, _o in enumerate(SEED_OFFSETS_R34, 13):
    TB_VERSIONS[f"v74r{_k}"] = dict(TB_VERSIONS["v74"], seed_offset=_o)
    TB_VERSIONS[f"v92r{_k}"] = dict(TB_VERSIONS["v92"], seed_offset=_o)
for _k, _o in enumerate(SEED_OFFSETS, 1):
    TB_VERSIONS[f"v92r{_k}"] = dict(TB_VERSIONS["v92"], seed_offset=_o)
# round 34 (34.4): v93 on the judging seeds and the untouched check's, the base v92 is judged against
for _k, _o in list(enumerate(SEED_OFFSETS, 1)) + list(enumerate(SEED_OFFSETS_R34, 13)):
    TB_VERSIONS[f"v93r{_k}"] = dict(TB_VERSIONS["v93"], seed_offset=_o)
# round 34 (34.23-34.24): v97's judging ladder seeds, r17-r20 the verdict, r21-r24 the re-judgement if
# a cell fails; primes whose seeds meet no earlier ladder, survey (seeding 1 or 2, k <= 40) or each
# other's at any cell 41-70 (offsets = 500 mod 1000 by construction). Fixed before any v97 render.
SEED_OFFSETS_R34B = (123503, 130513, 137507, 144511, 151517, 158519, 165523, 172507)
for _k, _o in enumerate(SEED_OFFSETS_R34B, 17):
    TB_VERSIONS[f"v93r{_k}"] = dict(TB_VERSIONS["v93"], seed_offset=_o)
    TB_VERSIONS[f"v92r{_k}"] = dict(TB_VERSIONS["v92"], seed_offset=_o)     # if the owner adopts v92
# Round 34 (34.7): v94, v93 on a slide built as a player's (`geometry("88h_legs")`): out of first
# position the two outer legs' bared length at the outer tubes' radius, a step at each end. A
# candidate, not rendered until the coordinator has its bars.
TB_VERSIONS["v94"] = dict(TB_VERSIONS["v93"], geo="88h_legs")
for _k, _o in list(enumerate(SEED_OFFSETS, 1)) + list(enumerate(SEED_OFFSETS_R34, 13)):
    TB_VERSIONS[f"v94r{_k}"] = dict(TB_VERSIONS["v94"], seed_offset=_o)
# Round 34 (34.8): v95, v93 with the second-partial notes of positions 5-7 (F2, F-sharp 2) lipped up
# toward the note before the slide moves (`lip_lift`), no further above the bore's own resonance than
# trombonists were measured to lip B-flat 2 up and hold it: Boutin, Smith & Wolfe (JASA 147, 2020)
# 116-126 Hz lipping up, on a bore peak of 113.0-113.9 Hz (Boutin et al. 2013, the same YBL 321):
# 126 / 113.45 Hz = +181 cents. Their summary for the average player is smaller ("lipping up roughly
# half a semitone" above normal playing, which is ~+20 c above the peak): with that cap the rule moves
# nothing, since v74's F2 pp already sounds 67 c above its resonance.
TB_VERSIONS["v95"] = dict(TB_VERSIONS["v93"], lip_lift={"positions": (4, 5, 6), "cap": 181.0})
for _k, _o in list(enumerate(SEED_OFFSETS, 1)) + list(enumerate(SEED_OFFSETS_R34, 13)):
    TB_VERSIONS[f"v95r{_k}"] = dict(TB_VERSIONS["v95"], seed_offset=_o)
# v89 on v93 (34.11): v89's note table and start splice with v93's slide cures, to tell whether
# v89's one silent B-flat 2 pp seed (survey seed 23, seeding 1) is v89's lip or v74's missing cure.
TB_VERSIONS["v89sh"] = dict(TB_VERSIONS["v93"], note_table=_t89)
TB_VERSIONS["v89s"] = dict(TB_VERSIONS["v89sh"], start_splice={
    "base": "v89sh", "t0": 0.12, "t1": 0.15, "over": {"pp": {"lip_gain": {46: 3.0}}}})
# v96 (w2-brass.md 34.14): v93 with each note's pitch swing brought to the takes' pooled law, at the
# band's nearer edge, by the lip's wander gain at that note (`tb_swing34.py rule v93`, v93's renders:
# m = edge / median swing outside the band). Factors within 10 % of 1 are left at 1 (below the
# median's own uncertainty); G2 pp (a flicker between regimes, not wander) is left out.
TB_VERSIONS["v96"] = dict(TB_VERSIONS["v93"], wander_scale={
    "pp": {41: 1.351, 54: 1.119, 63: 1.224, 64: 1.562, 65: 1.992, 66: 1.827, 67: 2.022, 68: 1.723, 69: 1.846,
           70: 1.389},
    "mf": {43: 0.432, 44: 0.539, 45: 0.877, 46: 0.812, 64: 1.266, 65: 1.601, 66: 1.311, 69: 1.193, 70: 1.566},
    "ff": {47: 1.117, 64: 1.286, 65: 1.187, 66: 1.118}})
for _k, _o in list(enumerate(SEED_OFFSETS, 1)) + list(enumerate(SEED_OFFSETS_R34, 13)):
    TB_VERSIONS[f"v96r{_k}"] = dict(TB_VERSIONS["v96"], seed_offset=_o)
# Round 34 (34.23 rule 3): v97's calibration, a trial factor (x1.5 under the band, x1/1.5 over) at the
# rule cells that v96's renders do not calibrate precisely enough (`tb_wander97.py trial`), rendered on
# survey seeding 1 k 1-2 only, paired with v93's. A probe, never a candidate.
TB_VERSIONS["v97cal"] = dict(TB_VERSIONS["v93"], wander_scale={
    "pp": {44: 0.6667, 55: 1.5, 62: 1.5, 63: 1.5},
    "mf": {45: 0.6667, 59: 0.6667, 60: 0.6667, 64: 1.5, 67: 1.5, 68: 1.5, 69: 1.5},
    "ff": {47: 1.5, 66: 1.5}})
# Round 34 (34.25): v97, v93 with the swing of 27 cells brought inside the takes' law (34.23's rule:
# v93's base on 12 renders a cell, the response slope from v96's or v97cal's paired renders, the aim
# inside the band by the medians' noise; `tb_wander97.py rule 4`). F2 pp (b 0.10) and A-flat 2 pp
# (b -0.19) fail the response test and stay at v93. Written before any verdict render.
TB_VERSIONS["v97"] = dict(TB_VERSIONS["v93"], wander_scale={
    "pp": {55: 1.198, 62: 1.233, 63: 1.384, 64: 2.096, 65: 2.124, 66: 2.472, 67: 2.181, 68: 1.922, 69: 1.725,
           70: 1.707},
    "mf": {43: 0.236, 44: 0.441, 45: 0.69, 46: 0.602, 59: 0.787, 60: 0.822, 64: 1.35, 65: 1.853, 66: 1.523,
           67: 1.281, 68: 1.22, 69: 1.529, 70: 1.944},
    "ff": {47: 1.254, 64: 1.268, 65: 1.429, 66: 1.275}})
for _k, _o in enumerate(SEED_OFFSETS_R34B, 17):
    TB_VERSIONS[f"v97r{_k}"] = dict(TB_VERSIONS["v97"], seed_offset=_o)
for _b in ("v89", "v90", "v91"):
    for _k, _o in enumerate(SEED_OFFSETS + SEED_OFFSETS_EXTRA + SEED_OFFSETS_R33, 1):
        TB_VERSIONS[f"{_b}r{_k}"] = dict(TB_VERSIONS[_b], seed_offset=_o)
# Round 20's ladder: v74 TinySOL 0.80 (1) / listener 0, 0; Iowa once at the end 1.21 (6) against
# v70's 1.06 (7): the summaries disagree, v74 goes to the owner's ear (clips 64-65), v70 stays.
# `start_damp` 6, 50 ms with F2 mf's overshoot 4.0 puts its pitch at 20 ms at +7 cents (take +8)
# but fires BLUNT (attack -4.0 dB, take +7.1): not in a version


# round 21: v74 with B-flat 4 pp's linear part falling above the bell's cutoff at the knee round 12
# fitted to Beauchamp's measured played T (Second Vienna Talk 2010, Figs. 8-12: pp -10 / -15 dB at
# 2-3 / 4-5 kHz re 0.7-1.3 kHz; `tb_probe12.py fit`'s best over B-flat 2-F4: 1.1 kHz, order 2).
# B-flat 4 pp's linear part reads +6.3 dB there (`tb_probe12.py v74 70`), -16.5 with the knee
_t75 = dict(_t73)
_t75["lin_lp_hz"] = {"pp": dict(zip(_MID7, (20000.0, 20000.0, 20000.0, 20000.0, 20000.0, 1500.0, 1100.0)))}
TB_VERSIONS["v75"] = dict(_base="v55", slide_guard=150.0, note_table=_t75, steep_follow_lp=3.0)
# Round 21: v75 TinySOL 0.80 (1), listener 0, 0, but odd/even 1.29 -> 1.49 and the colour law 2.30 ->
# 2.54 against v74: not a candidate. F2 mf with start_damp 6, 50 ms and overshoot_delay 40: pitch at
# 20 ms +16 cents, attack +8.1 dB (take +8 / +7.1) but another regime (PITCH); press_course 0.56, 80
# ms: odd/even -7.2 -> +2.0 (take +0.2) but BLUNT. Not in a version


# round 22: v75 with B-flat 4 pp's steepening sized on Beauchamp's pp bands too. With the stages
# switched off one at a time (`tb_probe12.py v74 70`): noise off leaves the pp bands as they are
# (+4.7 / -1.7 dB at 2-3 / 4-5 kHz re 0.7-1.3 kHz), the bell's directivity off +6.8 / +0.4, the
# steepening off leaves the linear part's -16.5: the steepened part holds the top 20 dB over his
# measured pp fall (-10 / -15). Its scale x0.3 gives -3.7 / -10.7, x0.1 -7.8 / -15.6 (in his +-3)
_t76 = dict(_t75)
_t76["steep_gain"] = dict(_t75["steep_gain"], pp=dict(zip(_MID7, (1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.1))))
TB_VERSIONS["v76"] = dict(_base="v55", slide_guard=150.0, note_table=_t76, steep_follow_lp=3.0)
# Round 22: v76 TinySOL 0.80 (1), listener 0, 0; B-flat 4 pp 814 -> 739 Hz but odd/even -12.2 -> -19.1
# (takes 526 / -12.7), the set's odd/even 1.29 -> 1.49: not a candidate (the rest is the lip's spectrum)


# round 23: v74 with F2 mf's start searched as one (`tb_search22.py`: the lip's damping, the push and
# the press course on a grid, the regime tracked at 5 ms hops). The best point passing every gate
# and the regime: the lips' damping x(1 + 2) let go over 35 ms, the push 4.0 at 40 ms after the
# tongue, the press 0.9 -> 0.56 over 80 ms: odd/even -7.2 -> -3.0 dB (takes +0.2), centroid 349 ->
# 499 Hz (581), grain 0.34 -> 0.19 (0.15); pitch at 20 ms +163 -> +180 c (+8), attack +6.4 -> +5.0 dB
# (+7.1). F2 pp and ff: no point of the grid passes
_t77 = dict(_t73)
_t77["overshoot"] = dict(_t73["overshoot"], mf={**_t73["overshoot"]["mf"], 41: 4.0})
TB_VERSIONS["v77"] = dict(_base="v55", slide_guard=150.0, note_table=_t77, steep_follow_lp=3.0,
                          cell_params={(41, "mf"): dict(start_damp=(2.0, 35.0), overshoot_delay=40.0,
                                                        press_course=(0.56, 80.0))})
# Round 23: v77 TinySOL 0.80 (2), listener 0, 0: colour law 2.30 -> 1.96 but frequency coherence 1.31 ->
# 2.02 against v74's 0.80 (1): not a candidate


def tb_params(version):
    d_ = TB_VERSIONS.get(version, {})
    if "_base" in d_:               # round 12: a version on another's parameters, not on the
        # versions numbered before it (v52 on v27's, the official lip, not on v46-v51's)
        p = tb_params(d_["_base"])
        p.update({k: v for k, v in d_.items() if k != "_base"})
        return p
    p = dict(TB_BASE)
    for v, d in TB_VERSIONS.items():
        if "_base" in d:
            continue
        p.update(d)
        if v == version:
            break
    return p


_FM = {}


def _flutter_match(order, sr):
    """The gain that gives the steeper flutter band (zero-phase, order `order`) the 8-20 Hz power
    of the order-2 band (`S.band_noise`, one pass) when both are scaled to unit total power: the
    steeper band puts 0.75 of its power there, the order-2 band 0.59 (the rest in its skirts)."""
    key = (order, sr)
    if key not in _FM:
        from scipy import signal
        sh = []
        for o, pw in ((2, 2), (order, 4)):
            w, h = signal.sosfreqz(signal.butter(o, [8.0, 25.0], btype="bandpass", fs=sr, output="sos"),
                                   worN=2 ** 20, fs=sr)
            P = np.abs(h) ** pw
            m = (w >= 8.0) & (w <= 20.0)
            sh.append(P[m].sum() / P.sum())
        _FM[key] = math.sqrt(sh[0] / sh[1])
    return _FM[key]


def _start_damp(p, n, sr):
    """Round 20: `start_damp` (factor, ms): the lip modes' damping raised by `factor` at the
    tongue's release and let go over `ms` (a raised cosine), or None (off: v27-v73 unchanged).
    The release then does not ring the lips at their own frequency, sharp of the note (F2 mf
    +390 cents at 5 ms, at full level in 10 ms); the tone starts small and the bore's feedback
    grows it at the note, as the TinySOL take builds over ~40 ms (-15 / -24 dB in its first two
    10 ms, on pitch by 20 ms)"""
    sd = p.get("start_damp")
    if not sd or not sd[0]:
        return None
    t = np.arange(n) / sr - S.PRE
    u = np.clip(t / (sd[1] / 1000.0), 0.0, 1.0)
    return sd[0] * 0.5 * (1.0 + np.cos(np.pi * u))


def tb_controls(n, sr, dur, dyn, p, seed):
    """(gamma, noise, tongue, detune): the mouth pressure's ramp (or the tongue's release with an
    overshoot), its wander, the slide's and lip's slow pitch wander, the flow's turbulence."""
    t = np.arange(n) / sr - S.PRE
    g0 = p["gamma"][dyn]
    on = np.clip(t / p["t_tongue"], 0, 1)
    ov = p["overshoot"][dyn] if isinstance(p["overshoot"], dict) else p["overshoot"]
    if ov:                          # the pressure built behind the tongue, let go
        ovs = p.get("overshoot_s", 0.03)     # round 7: one per dynamic as a dict
        ovs = ovs[dyn] if isinstance(ovs, dict) else ovs
        if p.get("overshoot_delay"):    # round 21: the pulse let go `overshoot_delay` ms after
            # the tongue (a raised cosine up to it, then the same decay): with the lips held at
            # the release (`start_damp`) the push arrives as they are let go, the attack's peak
            # after the build as in the takes, not spent on held lips
            t0_ = p["t_tongue"] + p["overshoot_delay"] / 1000.0
            rise_ = 0.5 * (1.0 - np.cos(np.pi * np.clip(t / t0_, 0.0, 1.0)))
            on = on * (1 + ov * rise_ * np.exp(-np.maximum(t - t0_, 0) / ovs))
        else:
            on = on * (1 + ov * np.exp(-np.maximum(t - p["t_tongue"], 0) / ovs))
    st_ = p.get("settle")
    if not st_ and p.get("settle_share"):   # the same as two note-table knots (v78)
        st_ = (float(p["settle_share"]), float(p.get("settle_ms") or 80.0))
    if st_:                         # round 26: the breath's last part arrives slowly (the takes'
        # loudness and brightness reach the held note's over 100-200 ms; v74's by 60-80 ms):
        # (share, ms), or one per dynamic; the share missing at the tongue, gone with the time
        st_ = st_[dyn] if isinstance(st_, dict) else st_
        on = on * (1 - st_[0] * np.exp(-np.maximum(t - p["t_tongue"], 0) / (st_[1] / 1000.0)))
    rel = np.clip(1 - (t - dur) / p["t_release"], 0, 1)
    gam = g0 * on * rel
    LAST["gam_env"] = gam.copy()    # the course without the breath's wander (the press follows it)
    # the press set before the tongue lets go (the pressure builds behind it over 50 ms), held
    # through the note and let go with the breath; the overshoot is the part the press may lag
    LAST["press_base"] = g0 * np.clip((t + 0.05) / 0.05, 0, 1) * rel
    LAST["press_dev"] = gam - g0 * np.clip(t / p["t_tongue"], 0, 1) * rel
    LAST["breath_w"] = None
    if p["fluct_gamma"]:
        from scipy import signal
        wv = S.pink(n, seed + 1, p["fluct_hi"], sr)
        if p["fluct_lp"]:
            wv = signal.sosfiltfilt(signal.butter(2, p["fluct_lp"], fs=sr, output="sos"), wv)
        gam = gam * (1 + p["fluct_gamma"] * wv)
        LAST["breath_w"] = 1 + p["fluct_gamma"] * wv    # round 19: the wander alone (`steep_follow`)
    cents = np.zeros(n)
    if p["fluct_cents"]:
        from scipy import signal
        wv = S.pink(n, seed + 3, p["fluct_hi"], sr)
        if p["fluct_lp"]:
            wv = signal.sosfiltfilt(signal.butter(2, p["fluct_lp"], fs=sr, output="sos"), wv)
        cents += p["fluct_cents"] * wv
    LAST["cents_slow"] = cents.copy()     # round 6: the slow wander and the fast motion apart
    if p["flutter_cents"]:
        if p.get("flutter_order", 2) == 2:
            cents += p["flutter_cents"] * S.band_noise(n, seed + 5, 8.0, 25.0, sr)
        else:                       # round 5: a steeper band (the same noise, filtered harder)
            from scipy import signal
            wv = np.random.default_rng(seed + 5).standard_normal(n)
            sos = signal.butter(int(p["flutter_order"]), [8.0, 25.0], btype="bandpass", fs=sr, output="sos")
            wv = signal.sosfiltfilt(sos, wv)
            g = 1.0
            if p.get("flutter_match"):  # v15: the order-2 band's power in 8-20 Hz, not its total
                g = _flutter_match(int(p["flutter_order"]), sr)
            cents += p["flutter_cents"] * g * wv / (np.std(wv) + 1e-12)
    if p["jitter_cents"]:
        cents += p["jitter_cents"] * S.band_noise(n, seed + 6, 40.0, 1500.0, sr)
    LAST["cents_fast"] = cents - LAST["cents_slow"]
    nz = p["noise"][dyn] if isinstance(p["noise"], dict) else p["noise"]   # round 10: one per dynamic
    noise = nz * S.band_noise(n, seed + 4, p["noise_band"][0], p["noise_band"][1], sr) if nz else None
    tongue = None
    if p["tongue_ms"]:              # the tongue seals the lips while the pressure builds, lets go
        tongue = p["tongue_leak"] + (1 - p["tongue_leak"]) * np.clip((t - p["tongue_ms"] / 1000) / (p["tongue_open_ms"] / 1000), 0, 1)
    detune = 2 ** (cents / 1200) if np.any(cents) else None
    return gam, noise, tongue, detune


def table_value(knots, midi):
    """A per-note parameter between the fitted notes: {midi: value} interpolated smoothly in the
    note number (monotone cubic, PCHIP, as Halitus's breath table; linear with two knots),
    held at the end values outside the fitted range."""
    ks = sorted((int(k), float(x)) for k, x in knots.items())
    xs = np.array([k for k, _ in ks], float)
    ys = np.array([x for _, x in ks], float)
    m = float(np.clip(midi, xs[0], xs[-1]))
    if len(xs) == 1:
        return float(ys[0])
    if len(xs) == 2:
        return float(np.interp(m, xs, ys))
    from scipy.interpolate import PchipInterpolator
    return float(PchipInterpolator(xs, ys)(m))


def note_params(p, midi, dyn):
    """Round 16: `note_table` {param: {dyn or "all": {midi: value}}} applied to the parameters
    (a per-dynamic dict such as `overshoot`, `steep_gain` or `gamma`, after `ff_tilt`, gets
    that dynamic's entry; a single value such as `lip_gain` or `x0_rel` is replaced)."""
    p = dict(p)
    for name, per in p["note_table"].items():
        knots = per.get(dyn, per.get("all"))
        if not knots:
            continue
        val = table_value(knots, midi)
        cur = p.get(name)
        if isinstance(cur, dict) or name in ("overshoot", "steep_gain", "gamma"):
            d_ = dict(cur) if isinstance(cur, dict) else {d: (cur if cur is not None else 1.0)
                                                          for d in ("pp", "mf", "ff")}
            d_[dyn] = val
            p[name] = d_
        else:
            p[name] = val
    return p


def tb_synth(midi, dyn, dur, p, scale=1.0, seed=1):
    """(y at SR, info): the lip on the note's bore (its modes scaled by `scale`: the player's
    slide), radiated from the bell; with `p_ref` > 0 the forward wave steepened along the
    cylindrical part (§12.3) and its added harmonics radiated."""
    from scipy import signal
    sl_ = p.get("slide")
    if sl_ == "position" and p.get("_slide_off"):     # round 14: the slide moved from its position
        sl_ = ("position", round(float(p["_slide_off"]), 4))
    v = voice(midi, p.get("geo", "v1"), p.get("cup_v"), sl_)
    if p.get("mode_align"):
        v = aligned_voice(v, float(p["mode_align"]))
    if p.get("ff_tilt"):            # round 5: the loud pressure per register (the player)
        g = dict(p["gamma"])
        g["ff"] = g["ff"] * (v.f / 196.0) ** (-p["ff_tilt"])
        p = dict(p, gamma=g)
    if p.get("note_table"):         # round 16: the player per note, fitted cell by cell on TinySOL
        p = note_params(p, midi, dyn)
    if p.get("cell_params") and (midi, dyn) in p["cell_params"]:   # round 23: switches set for one
        # cell only (the start's `start_damp`, `overshoot_delay`, `press_course` are not table knots)
        p = dict(p, **p["cell_params"][(midi, dyn)])
    if p.get("lip_kscale"):         # round 25: the lips' pressure gain (each mode's k, its opening
        # per unit pressure) scaled, a table knot: with the rest opening it sizes the opening's
        # waveform on Copley & Strong's measured open areas (closed share, h2, h3)
        p = dict(p, lips=tuple((r, q, k * float(p["lip_kscale"]), s_) for r, q, k, s_ in p["lips"]))
    if p.get("low_notes") and v.f < p["low_notes"][0]:   # round 15: the long positions' partial-2
        # notes (F2 at 87 Hz, its second peak 177 cents under the note), whose regime the bore's
        # upper peaks hold and its second only weakly: (split Hz, {param: value}); "overshoot"
        # merges into the per-dynamic dict, any other parameter is replaced
        ov_ = p["overshoot"] if isinstance(p["overshoot"], dict) else {d: p["overshoot"] for d in ("pp", "mf", "ff")}
        lo_ = dict(p["low_notes"][1])
        if "overshoot" in lo_:
            lo_["overshoot"] = dict(ov_, **lo_["overshoot"])
        if isinstance(lo_.get("lip_gain"), dict):   # the lip's wander per dynamic
            lo_["lip_gain"] = lo_["lip_gain"].get(dyn, p.get("lip_gain", 1.0))
        p = dict(p, **lo_)
    sr2 = SR * OS
    n = int((S.PRE + dur + p["t_release"] + 0.3) * sr2)
    gam, noise, tongue, detune = tb_controls(n, sr2, dur, dyn, p, seed)
    lips = [(2 * np.pi * v.f * r, q, k, s) for r, q, k, s in p["lips"]]
    if p.get("inward_mid") and len(lips) > 1:   # round 6: the inward mode midway between the
        # note's resonance n and the next (ratio 1 + 1 / 2n, from v1's 1.2 at every note)
        w2_, q2_, k2_, s2_ = lips[1]
        lips[1] = (w2_ * (1 + 1 / (2 * v.mode)) / 1.2, q2_, k2_, s2_)
    if p.get("wander_scale"):       # round 34 (w2-brass.md 34.14): the note's pitch swing brought to
        # the takes' law, per note and dynamic, by the lip's wander gain (absent: 1, untouched)
        m_ = p["wander_scale"].get(dyn, {}).get(midi)
        if m_ is not None and m_ != 1.0:
            p = dict(p, lip_gain=p.get("lip_gain", 1.0) * float(m_))
    lip_det = None
    if p.get("flutter_on") and detune is not None:   # round 6: each motion its own path ("lip":
        # the lip's tension; "bore": the air column; "both": the whole oscillator's time base,
        # the lip and the bore by the same factor, so every partial moves by the same cents)
        lc, bc = np.zeros(n), np.zeros(n)
        for part, path in ((LAST["cents_slow"], p.get("wander_on")), (LAST["cents_fast"], p["flutter_on"])):
            if path == "lip":
                lc += part * p.get("lip_gain", 1.0)
            elif path == "bore":
                bc += part
            elif path == "both":
                lc += part * p.get("both_gain", 1.0)
                bc += part * p.get("both_gain", 1.0)
        lip_det = 2 ** (lc / 1200) if np.any(lc) else None
        detune = 2 ** (bc / 1200) if np.any(bc) else None
    elif p.get("wander_on") == "lip" and detune is not None:   # v5: the player's pitch wander
        # moves the lip's tension, not the bore (the slide holds still within a note)
        lip_det, detune = detune ** p.get("lip_gain", 1.0), None
    elif p.get("wander_on") == "both" and detune is not None:   # round 10: the lip and the bore
        # by the same cents (probed, not adopted: it churns as the bore alone does, B-flat 2 / G3 /
        # F4 mf 0.30 / 0.27 / 0.49 rad; takes 0.02-0.14)
        lip_det = detune ** p.get("both_gain", 1.0)
        detune = lip_det
    if p.get("aim_course"):         # round 15: the lip's tension over the start: `c0` cents (per
        # register, a dict "low" / "high" split at 150 Hz, or one value) off its aim at the
        # tongue's release, gliding to the aim over `ms` (a raised cosine); the player sets the
        # lips for the attack and settles them into the note's regime
        ac = p["aim_course"]
        c0_, ms_ = ac[0], ac[1]
        if isinstance(c0_, dict):
            c0_ = c0_["low"] if v.f < 150.0 else c0_["high"]
        if c0_:
            t_ = np.arange(n) / sr2 - S.PRE
            u_ = np.clip(t_ / (ms_ / 1000.0), 0.0, 1.0)
            cc_ = c0_ * 0.5 * (1.0 + np.cos(np.pi * u_))
            cc_[t_ < 0] = c0_
            ad_ = 2 ** (cc_ / 1200.0)
            lip_det = ad_ if lip_det is None else lip_det * ad_
    x0 = p["x0"]
    if p.get("x0_rel"):     # round 5: the lips pressed shut at rest, the harder the louder (the
        # mouthpiece force rises with intensity and pitch); x0_rel is the share of the static
        # opening k_net gamma the press takes away
        x0 = x0 - p["x0_rel"] * sum(k * s for r, q, k, s in p["lips"]) * p["gamma"][dyn]
        if p.get("press_follow"):   # round 6: the press rises and falls with the mouth pressure
            # (the mouthpiece force follows the blowing pressure; Bianco et al. 2012), so a
            # pressure leap at the tongue's release scales the lip's motion without blowing it open
            pf = float(p["press_follow"])
            env = LAST["gam_env"]
            if p.get("press_lag"):  # the press set before the release; the overshoot followed by
                # the face's muscles with a lag (one pole of `press_lag` s)
                from scipy import signal as sg_
                a_ = math.exp(-1.0 / (p["press_lag"] * sr2))
                env = LAST["press_base"] + sg_.lfilter([1 - a_], [1, -a_], LAST["press_dev"])
            x0 = p["x0"] - p["x0_rel"] * sum(k * s for r, q, k, s in p["lips"]) * \
                ((1 - pf) * p["gamma"][dyn] + pf * env)
    if p.get("press_course") and p.get("x0_rel"):   # round 21: the press held for the start, then
        # lightened for the steady note: x0_rel -> `press_course` (x0_rel_end, ms) over ms after the
        # release (a raised cosine). At F2 the press that keeps the start on pitch is the one that
        # weakens the odd partials (round 20: x0_rel 0.56 meets the takes' odd/even, its start
        # +291-312 cents); this lets the start keep it and the note lighten it
        rel_end, ms_ = p["press_course"]
        t_ = np.arange(n) / sr2 - S.PRE
        cr_ = 0.5 * (1.0 - np.cos(np.pi * np.clip(t_ / (ms_ / 1000.0), 0.0, 1.0)))
        rel_t = p["x0_rel"] + (rel_end - p["x0_rel"]) * cr_
        k_ = sum(k * s for r, q, k, s in p["lips"])
        if p.get("press_follow"):
            pf = float(p["press_follow"])
            x0 = p["x0"] - rel_t * k_ * ((1 - pf) * p["gamma"][dyn] + pf * LAST["gam_env"])
        else:
            x0 = p["x0"] - rel_t * k_ * p["gamma"][dyn]
    if p.get("closure_law"):        # round 28: the lips' closure (their contact and the tissue's
        # loss while they touch) as one smooth law of the note and the blowing pressure, sized on
        # Copley & Strong's columns: s = D (gamma / 1.6)^a exp(b (midi - 60)); contact = kc s,
        # contact_damp = kd s (off unless set)
        D_, a_, b_, kc_, kd_ = p["closure_law"][:5]
        m_ = 69.0 + 12.0 * math.log2(v.f / 440.0)
        s_ = D_ * (p["gamma"][dyn] / 1.6) ** a_ * math.exp(b_ * (m_ - 60.0))
        if len(p["closure_law"]) > 5:   # capped at the largest s the columns were read at
            s_ = min(s_, p["closure_law"][5])
        p = dict(p, contact=kc_ * s_, contact_damp=kd_ * s_)
    h_s = p.get("area_h", 1.0) * sum(k * s for r, q, k, s in p["lips"]) * p["gamma"][dyn]
    zeta = p["zeta"]
    if p.get("zeta_exp"):           # round 9: the lip channel's conductance per note. In the loop's
        # units zeta = w h_M Z_c sqrt(2 / (rho p_M)): with the pressure scale p_M rising as the note
        # (Fletcher & Tarnopolsky 1999) and the opening's scale h_M falling as it (their A; Boutin
        # et al. 2015's aperture, 35 mm^2 at B-flat 2, 12 at F4) zeta goes as f^-1.5; `zeta` is
        # its value at B-flat 2
        zeta = zeta * (v.f / 116.54) ** (-p["zeta_exp"])
    P, U, Hh = lip2_loop(n, sr2, v.w * scale, v.Q, v.C, v.d, gam, zeta, lips, x0, noise, tongue, detune, lip_det,
                         p.get("sweep", 0.0), 2 * np.pi * v.f, p.get("area_q", 1.0), h_s,
                         p.get("contact", 0.0), p.get("contact_exp", 1.0),
                         (int(S.PRE * sr2), p["tongue_gap"] * sum(k * s for r, q, k, s in p["lips"]) * p["gamma"][dyn],
                          int(p.get("gap_release", 0.0) * sr2))
                         if p.get("tongue_gap") else None, bool(p.get("stick")), p.get("contact_damp", 0.0),
                         p.get("ceil_abs", 0.0) / p["gamma"][dyn] if p.get("ceil_abs") else p.get("ceil", 0.0),
                         p.get("ceil_k", 0.0), p.get("ceil_damp", 0.0),
                         (2 * np.pi * v.f * p["swing"][0], p["swing"][1], p["swing"][2], p["swing"][3])
                         if p.get("swing") else None, _start_damp(p, n, sr2))
    pm = signal.resample_poly(P, 1, OS)
    um = signal.resample_poly(U, 1, OS)
    y = signal.fftconvolve(um, v.ir)[:len(um)]
    a, b = int((S.PRE + 0.4) * sr2), int((S.PRE + dur) * sr2)
    info = {"sweep_share": LAST.get("sweep_share", 0.0), "closed": float(np.mean(Hh[a:b] <= 0.0)), "p_peak": float(np.max(np.abs(P[a:b]))) if b > a else 0.0}
    p_ref = p["p_ref"]
    if p.get("ft_ref"):             # round 9: the pressure scale follows the note (Fletcher &
        # Tarnopolsky 1999: the threshold blowing pressure is nearly proportional to the note's
        # frequency), `ft_ref` Pa per gamma unit at B-flat 2 (116.54 Hz)
        p_ref = p["ft_ref"] * (v.f / 116.54) ** p.get("ft_exp", 1.0)
        # (round 10: `ft_exp` < 1, the loud wave's amplitude growing slower than the threshold;
        # at 1 the shock distance, ~ 1 / (amplitude f), shortens as f^2 and the top ff turns harsh)
    if p_ref and p.get("steep_gain"):   # round 10: the steepening's own scale over the lip's
        # (the forward wave's amplitude in Pa x `steep_gain`; v27 steepened at 13 kPa per gamma;
        # round 12: a dict per dynamic)
        sg_ = p["steep_gain"]
        p_ref = p_ref * (sg_[dyn] if isinstance(sg_, dict) else sg_)
        if p.get("steep_gain_exp"):     # round 12: x (f / 196)^exp, the steepening per note
            e_ = p["steep_gain_exp"]    # (round 15: or a dict per dynamic, fitted on TinySOL)
            e_ = e_.get(dyn, 0.0) if isinstance(e_, dict) else e_
            p_ref = p_ref * (v.f / 196.0) ** e_
    if p.get("lin_lp"):             # round 12: the linear radiation's fall above the bell's cutoff,
        # (knee Hz, order) of a Butterworth low-pass on the part radiated from the lip's flow, not on
        # the steepened part. Beauchamp (Vienna Talk 2010, Figs. 7-12) measured a played trombone's
        # T = P_out / P_mouthpiece per harmonic: at pp (no steepening to speak of) it falls 13-27 dB
        # from its peak near 1-1.5 kHz to 4.5-5 kHz while ff stays flat; v27's linear T rose 4-5 dB
        fk_, n_ = p["lin_lp"]
        sos_ = signal.butter(int(n_), fk_ / (SR / 2), output="sos")
        y = signal.sosfilt(sos_, y)
    elif 0 < (p.get("lin_lp_hz") or 0) < 15000.0:   # round 19: the same fall as a note_table knot (knee Hz, order 2;
        # 0 or 15 kHz and over = none): B-flat 4 pp's linear part (no steepening at pp) is 290 Hz brighter than the
        # takes whatever the lip's opening, conductance or pressure
        sos_ = signal.butter(2, p["lin_lp_hz"] / (SR / 2), output="sos")
        y = signal.sosfilt(sos_, y)
    if p.get("steep_sigma"):        # round 10 (probed, not adopted: G3 ff 573 Hz at sigma 1, F4 ff
        # 533 at 1 and 2568 at 2, B-flat 2 ff 1255 at 1): the steepening set by its shock-distance ratio
        # sigma = beta omega A L / (rho c^3) per dynamic (A the steady forward wave's peak, Pa;
        # L the path it steepens along), not by a pressure scale: at a scale the brightness
        # jumped with the note (G3 / F4 / B-flat 4 ff 866 / 600 / 542 Hz at 7000 x f^0.3, 1527 /
        # 1437 / 914 at f^0.6), the shock's onset being steep in the wave's amplitude
        pf1 = signal.fftconvolve(pm, v.g_fwd)[:len(pm)]
        ia, ib = int((S.PRE + 0.4) * SR), int((S.PRE + dur) * SR)
        A1 = float(np.percentile(np.abs(pf1[ia:ib]), 99)) if ib > ia + 100 else float(np.max(np.abs(pf1)))
        p_ref = p["steep_sigma"][dyn] * RHO * C ** 3 / (p["beta"] * 2 * np.pi * v.f * v.bore.L_steep * max(A1, 1e-12))
        info["steep_pa"] = p_ref * A1
    if p.get("steep_pa"):           # round 11: the forward wave's steady peak set in Pa per dynamic
        # (x (f / 196)^steep_pa_exp), not carried from the lip's amplitude: the lip's regime (its
        # aim, its gamma) moved that amplitude and with it the steep shock onset (v46's aim 30 took
        # G3 ff from 1047 Hz to 323). The level's motion within the note still steepens as before
        pf1 = signal.fftconvolve(pm, v.g_fwd)[:len(pm)]
        ia, ib = int((S.PRE + 0.4) * SR), int((S.PRE + dur) * SR)
        A1 = float(np.percentile(np.abs(pf1[ia:ib]), 99)) if ib > ia + 100 else float(np.max(np.abs(pf1)))
        tgt = p["steep_pa"][dyn] * (v.f / 196.0) ** p.get("steep_pa_exp", 0.0)
        p_ref = tgt / max(A1, 1e-12)
        info["steep_pa"] = tgt
    if p.get("steep_shock"):        # round 11: the path over the shock-forming distance per dynamic,
        # x_s = rho c^3 / (beta max dp/dt) from the steady forward wave's own steepest slope (its 99th
        # percentile), not from its peak: steep_sigma took the wave for a sinusoid
        pf1 = signal.fftconvolve(pm, v.g_fwd)[:len(pm)]
        ia, ib = int((S.PRE + 0.4) * SR), int((S.PRE + dur) * SR)
        sl = np.abs(np.diff(pf1[ia:ib] if ib > ia + 100 else pf1)) * SR
        S1 = float(np.percentile(sl, 99)) if len(sl) else 1.0
        p_ref = p["steep_shock"][dyn] * RHO * C ** 3 / (p["beta"] * v.bore.L_steep * max(S1, 1e-12))
        info["steep_pa"] = p_ref * float(np.percentile(np.abs(pf1[ia:ib]), 99)) if ib > ia + 100 else 0.0
    if p_ref and not p.get("steep_off"):   # round 29: `steep_off` drops the steepened part (a start swap)
        pf = signal.fftconvolve(pm, v.g_fwd)[:len(pm)] * p_ref
        if p.get("steep_follow") and LAST.get("breath_w") is not None:
            # round 19: the steepening's scale follows the breath's wander, (1 + w)^k: the lip
            # passes only part of the breath's motion to the wave (its regime holds the level),
            # while a player's louder breath also brightens; k sized on the takes' colour law
            # (dB above 1.5 kHz per dB under it, 0.5-15 Hz)
            # (the added part is read back at the wave's own scale: only the shock's strength
            # follows, not the level)
            fol_ = np.ones(len(pf))
            w_ = signal.resample_poly(LAST["breath_w"], 1, OS)[:len(pf)]
            if p.get("steep_follow_lp"):    # round 20: only the breath's slower motion followed
                # (Hz, two passes): the following at 8-30 Hz changed the wave's shape from one
                # cycle to the next (churn 0.72 -> 1.04, Iowa's crest factor 1.05 -> 1.50)
                w_ = 1.0 + signal.sosfiltfilt(signal.butter(2, p["steep_follow_lp"], fs=SR, output="sos"), w_ - 1.0)
            fol_[:len(w_)] = np.maximum(w_, 0.05) ** p["steep_follow"]
            pf = pf * fol_
        L = v.bore.L_steep
        if p.get("steep_split"):         # round 5: along the real bore, with its losses and taper
            d_ = steepen_split(pf, SR, v.bore, p["beta"], int(p["steep_split"]), p.get("steep_loss", 1.0)) / p_ref
        else:
            d_ = (steepen(pf, SR, L, p["beta"]) - pf) / p_ref
        if p.get("steep_follow") and LAST.get("breath_w") is not None:
            d_ = d_ / fol_
        # the steepened wave reaches the bell's throat L / c after the leadpipe's start
        d_ = np.interp(np.arange(len(d_)) - L / C * SR, np.arange(len(d_)), d_, left=0.0)
        y_add = signal.fftconvolve(d_, v.ir_p)[:len(d_)]
        if p.get("steep_cap"):      # round 11: the steepened part's 20 ms peak held under `steep_cap`
            # x its steady median: v49's G3 ff clicked at the attack and the release, the steepened
            # part 2.7-3.0 x its steady level while the mouthpiece wave moved 1.0-1.2 x (the shock's
            # onset steep in the wave's slope); a real shock's added part is bounded by the wave
            k_ = max(1, int(0.01 * SR))
            from scipy.ndimage import maximum_filter1d
            env = maximum_filter1d(np.abs(y_add), 2 * k_ + 1)   # the peak in each 20 ms
            ia, ib = int((S.PRE + 0.4) * SR), int((S.PRE + dur) * SR)
            ref = float(np.median(env[ia:ib])) if ib > ia + k_ else float(np.median(env))
            g_ = np.minimum(1.0, p["steep_cap"] * ref / np.maximum(env, 1e-12))
            g_ = signal.fftconvolve(g_, np.ones(k_) / k_, "same")
            y_add = y_add * g_
        if p.get("_debug"):
            info.update(pm=pm, pf=pf, y_lin=y.copy(), y_add=y_add, h_open=Hh[::OS], u_lip=um,
                        u_sw=signal.resample_poly(LAST["us"], 1, OS))
        if p.get("steep_amount") is not None:   # round 30: the steepened part scaled (a start swap
            y_add = y_add * float(p["steep_amount"])    # through `start_splice`; off unless set)
        if p.get("steep_ramp"):     # round 31: the steepened part let in over the start, (a0, T ms):
            # a0 at the tongue rising to 1 at T by a raised cosine (a start swap; off unless set)
            a0_, T_ = p["steep_ramp"]
            u_ = np.clip((np.arange(len(y_add)) / SR - S.PRE) / (float(T_) / 1000.0), 0.0, 1.0)
            y_add = y_add * (float(a0_) + (1.0 - float(a0_)) * 0.5 * (1.0 - np.cos(np.pi * u_)))
        y = y + y_add
        info["shock_share"] = float(np.sqrt(np.mean(d_[a // OS:b // OS] ** 2)) / (np.sqrt(np.mean(pm[a // OS:b // OS] ** 2)) + 1e-12))
    if p.get("bell_dir"):           # round 7: the bell's on-axis gain over the monopole
        y = signal.fftconvolve(y, bell_fir(v.bore.r[-1], p.get("bell_dir"), p.get("bell_axis", 0.0)), "same")
    if p["air_db"]:
        import modal_clarinet as MC_
        y = MC_.add_breath(y, p, seed)
    return y, info


def _ls_absR(ka):
    """Levine & Schwinger's |R| of an unflanged pipe (LS Eq. VI.3, as Aarts 2026 writes it)."""
    from scipy import special as sp_, integrate as si_
    if ka <= 0:
        return 1.0

    def f(t):
        if t <= 0:
            return 0.0
        x = ka * math.sin(t)
        return math.atan2(sp_.j1(x), -sp_.y1(x)) / math.sin(t)
    v, _ = si_.quad(f, 0, math.pi / 2, limit=200)
    return math.exp(-2 / math.pi * v)


def _ls_gain(ka, th):
    """Levine & Schwinger's power-gain function G(theta) of an unflanged pipe, normalised to a
    monopole of equal power (LS Eq. VI.9; Aarts 2026, arXiv 2612.01816, Eqs. 4-5, checked here
    against his benchmarks: ka 1, |R| 0.6951, G(0) 1.935)."""
    from scipy import special as sp_, integrate as si_
    s, c = max(math.sin(th), 1e-9), math.cos(th)
    R = _ls_absR(ka)

    def f(x):
        if x <= 0:
            return 0.0
        r = sp_.k1e(x) / (math.pi * sp_.i1e(x)) * math.exp(-2 * x)
        q = math.sqrt(x * x + ka * ka)
        return math.atan(r) / (q + ka * c) * x / q
    edges = (0, 1e-3, 0.1, 1, 5, 20, np.inf)
    tot = sum(si_.quad(f, a_, b_, limit=200)[0] for a_, b_ in zip(edges[:-1], edges[1:]))
    return (2 * math.sqrt(2 * ka / math.pi) * sp_.j1(ka * s) / (s * math.sqrt(1 + c)) * R / (1 - R * R)
            * math.exp(ka * c - tot / math.pi))


_LS_TAB = {}


def _ls_ratio(ka, axis_deg):
    """sqrt(G(theta) / G(0)): the far-field pressure at `axis_deg` off the bell's axis over the
    on-axis pressure, tabulated on ka 0.02-3.8 and interpolated."""
    if not axis_deg:
        return np.ones_like(ka)
    if axis_deg not in _LS_TAB:
        kg = np.linspace(0.02, 3.8, 96)
        th = math.radians(axis_deg)
        _LS_TAB[axis_deg] = (kg, np.array([math.sqrt(_ls_gain(k, th) / _ls_gain(k, 1e-6)) for k in kg]))
    kg, rt = _LS_TAB[axis_deg]
    return np.interp(ka, kg, rt)


def bell_gain(f, a, amount=1.0, axis_deg=0.0):
    """Round 7: the far-field pressure of an unflanged open end of radius a over the monopole's
    (j w rho U / 4 pi r) for the same volume flow U at the mouth. On the axis: Levine & Schwinger's
    power gain over a monopole of equal power is G(0) = (ka)^2 / (1 - |R|^2) (Aarts 2026, Eq. 6);
    the radiated power is |U|^2 Re Z_rad with Re z = (1 - |R|^2) / |1 - R|^2, so |p(0) /
    p_monopole| = 2 / |1 - R|: 1 at low ka (a monopole), 2 (+6 dB) as R -> 0. R is the bore's own
    end (`modal_sax._unflanged`, Norris & Sheng), so the gain and the bore's termination agree.
    Off the axis by `axis_deg`, times sqrt(G(theta) / G(0)) from LS Eq. VI.9. ka is held at 3.8
    (the first non-planar mode's cut-off is 3.83); `amount` scales the gain in dB."""
    ka = np.minimum(2 * np.pi * np.asarray(f, float) * a / C, 3.8)
    mag, dl = S._unflanged(ka)
    R = -mag * np.exp(-2j * ka * dl)
    return (2.0 / np.abs(1.0 - R) * _ls_ratio(ka, axis_deg)) ** amount


_BELL = {}


def bell_fir(a, amount=1.0, axis_deg=0.0, n=2048):
    """`bell_gain` as a zero-phase FIR at SR (`n` taps, centred, Hann-windowed)."""
    key = (round(float(a), 6), float(amount), float(axis_deg), n)
    if key not in _BELL:
        fr = np.fft.rfftfreq(n, 1.0 / SR)
        h = np.fft.irfft(bell_gain(fr, a, amount, axis_deg), n)
        h = np.roll(h, n // 2) * np.hanning(n)
        _BELL[key] = h
    return _BELL[key]


LIP_TRIES = (1.0, 0.97, 1.03, 0.94, 1.06, 0.91, 1.09, 0.88, 1.12)
# round 9: the Boutin lip (wide, its contact elastic) speaks over a wider span of tensions
LIP_TRIES_WIDE = (1.0, 0.9, 1.1, 0.8, 0.7, 1.2, 0.6, 1.3, 0.5)


def coop_cents(v, fmax=1000.0, lo=-40.0, hi=120.0, step=2.0):
    """Round 13: the cents above the note's own resonance at which the note's harmonics below
    `fmax` sit best on the bore's peaks: the c maximising sum_k |Z(k f c)| / k over the modal
    impedance. Beauchamp (Archives of Acoustics 2012, section 2.2) measured the played
    trombone's harmonics at the transfer's minima, i.e. on the input impedance's maxima; the
    88H's second resonance lies 62-70 cents under the series the higher ones make, so B-flat 2
    played on its own peak leaves its harmonics off theirs (h2 -16 dB re h1 at the mouthpiece
    where the takes, through Beauchamp's T, give -2)."""
    f_n = float(v.w[v.i_note] / (2 * np.pi))
    best, cb = -1.0, 0.0
    for c in np.arange(lo, hi + step / 2, step):
        f1 = f_n * 2 ** (c / 1200.0)
        k = np.arange(1, max(1, int(fmax // f1)) + 1)
        s_ = 2j * np.pi * f1 * k[:, None]
        Z = np.sum(v.C[None, :] * s_ / (s_ * s_ + (v.w / v.Q)[None, :] * s_ + (v.w ** 2)[None, :]), axis=1)
        sc = float(np.sum(np.abs(Z) / k))
        if sc > best:
            best, cb = sc, float(c)
    return cb


_ALIGNED = {}


def aligned_voice(v, frac=1.0):
    """Round 13: the note's bore with the resonances above the note's own moved by -coop_cents
    so the note's harmonics sit on them while the note itself stays on its own peak. Beauchamp
    (Archives of Acoustics 2012, section 2.2): on a played trombone the transfer's minima, the
    input impedance's maxima, "correspond closely to the playing frequencies" of every harmonic
    of the closed-position notes. The 88H as built here puts its second resonance 62-70 cents
    under the series of the higher ones in first position (B-flat 2) and about 150 under it in
    sixth (F2: C3, F3, A3, C4 each 130-160 cents sharp of F2's harmonics), so the lip either
    plays on its own peak with every harmonic off its peak (v27: mouthpiece h2 -16 dB where the
    takes give -2) or off its peak with the harmonics on theirs (v53, `lip_aim="coop"`). A
    stand-in for a bore error not yet found (the leadpipe split, the bell's low end), not a
    measurement; the radiation and the forward-wave filters stay the bore's. `frac` moves them
    that share of the way."""
    key = (id(v), frac)
    if key not in _ALIGNED:
        import copy
        c = coop_cents(v, lo=-40.0, hi=200.0)
        u = copy.copy(v)
        w = np.array(v.w, float)
        w[v.i_note + 1:] *= 2 ** (-frac * c / 1200.0)
        u.w = w
        u.align_cents = frac * c
        _ALIGNED[key] = u
    return _ALIGNED[key]


def _spliced_render(midi, dyn, dur, tune, seed, sp, base_render=None):
    """Round 29: a start replaced, the held note kept bit for bit. `sp` = {"base": version,
    "over": {dyn: {param: value or {midi: knot}}}, "t0": s, "t1": s}: the base version rendered as
    is, and again with the start-only overrides (a dict of knots is read at the note, PCHIP as the
    note table; an overridden parameter's own note-table knots at that dynamic are dropped); the
    variant aligned to the base within half a period over t0-t1 after the tongue and crossfaded
    into it by a raised cosine there. From t1 on the samples are the base's."""
    base = sp.get("base", "v74")
    ov = dict((sp.get("over") or {}).get(dyn) or {})
    y0, info = base_render if base_render is not None else tb_render(midi, dyn, dur, version=base, tune=tune, seed=seed)
    if not ov:
        return y0, dict(info, splice_lag=None)
    def _knots(v):
        return isinstance(v, dict) and v and all(isinstance(u, int) for u in v)
    # (round 30: knots interpolate between the notes they name; outside that range the note
    #  keeps the base, the override is not extrapolated)
    ov = {k: ((v[midi] if midi in v else table_value(v, midi)) if _knots(v) else v)
          for k, v in ov.items() if not (_knots(v) and not min(v) <= midi <= max(v))}
    pb_ = tb_params(base)
    pb_ = note_params(pb_, midi, dyn) if pb_.get("note_table") else pb_
    if all(k in pb_ and pb_[k] == v for k, v in ov.items()):
        return y0, dict(info, splice_lag=None)      # nothing changes at this note: the base as is
    nt = tb_params(base).get("note_table") or {}
    ov["note_table"] = {k: ({d: kn for d, kn in per.items() if d != dyn} if k in ov else per) for k, per in nt.items()}
    y1, info1 = tb_render(midi, dyn, dur, version=base, tune=tune, seed=seed, **ov)
    t0_, t1_ = (sp.get("windows") or {}).get(f"{midi}-{dyn}", (sp.get("t0", 0.12), sp.get("t1", 0.15)))
    n0 = int((S.PRE + t0_) * SR)    # (round 34: `windows` {"midi-dyn": (t0, t1)}, a cell's own span)
    n1 = int((S.PRE + t1_) * SR)
    half = int(0.5 * SR * 2 ** (-(midi - 69) / 12) / 440.0)
    ref = np.asarray(y0[n0:n1], float)
    best, lag = -np.inf, 0
    for L in range(-half, half + 1):
        a = n0 + L
        if a < 0 or a + len(ref) > len(y1):
            continue
        seg = np.asarray(y1[a:a + len(ref)], float)
        c = float(np.dot(seg, ref) / max(np.sqrt(np.dot(seg, seg) * np.dot(ref, ref)), 1e-20))
        if c > best:
            best, lag = c, L
    idx = np.arange(n1) + lag
    y1s = np.where((idx >= 0) & (idx < len(y1)), np.asarray(y1)[np.clip(idx, 0, len(y1) - 1)], 0.0)
    w = np.ones(n1)
    u = (np.arange(n0, n1) - n0) / max(n1 - n0, 1)
    w[n0:n1] = 0.5 * (1.0 + np.cos(np.pi * u))
    y = np.array(y0, copy=True)
    y[:n1] = (w * y1s + (1.0 - w) * np.asarray(y0[:n1], float)).astype(y.dtype)
    return y, dict(info, splice_lag=lag, splice_corr=best, variant_ok=info1.get("ok"))


def _reader2_f0(y, f):
    """Round 34 (w2-brass.md 34.1): the pitch the survey's reader 2 hears over the render's last
    second: `octave.shs_f0` within 2.6x of the note, its octave above taken as the note when the
    note's odd partials are there (odd/even > -15 dB; F2 ff's fundamental sits 12-17 dB under the
    strongest partial on the real takes too, so SHS reads F3 on 4 of 6 of them)."""
    from soundlab import octave
    f0 = octave.shs_f0(y, SR, lo=f / 2.6, hi=f * 2.6)
    if np.isfinite(f0) and abs(1200 * np.log2(f0 / (2 * f))) < 50.0 and octave.odd_even_db(y, SR, f) > -15.0:
        f0 = f0 / 2
    return float(f0)


def _held2(y, f, held, start=0.3, win=1.0):
    """Round 34: the note heard by reader 2 on every 1 s window of the held note (as
    `octave.sounds_throughout`, the octave above taken as the note when its odd partials are there)."""
    from soundlab import octave
    t0s = list(np.arange(start, max(held - win, start) + 1e-9, win))
    if held - win > start and t0s[-1] < held - win - 1e-6:
        t0s.append(held - win)
    for t0 in t0s:
        ok, f0, oe = octave.sounds_at(y, SR, f, t0=t0, t1=t0 + win)
        if not ok and not (np.isfinite(f0) and abs(1200 * np.log2(f0 / (2 * f))) < 50.0 and oe > -15.0):
            return False
    return True


def tb_render(midi, dyn="mf", dur=2.5, version=None, tune=True, seed=None, release_s=None, **over):
    """(y at SR, info): the player finds the note's slot and tunes it with the slide. On 0.8 s
    renders the lip's frequencies are moved by LIP_TRIES (the lip's tension) until the note
    sounds its fundamental throughout and within 60 cents; then the bore's modes are scaled (the
    slide: a trombonist plays in tune by moving it) until within 0.5 cent; the full note is
    rendered once and what is left taken out by a varispeed. `info["lip_cents"]` is how sharp the
    lip played the bore before the slide moved (the pitch the second lip mode is for)."""
    import baselines
    from soundlab import octave
    version = version or TB_LATEST
    p = tb_params(version)
    p.update(over)
    seed = S._seed(midi, dyn) if seed is None else seed
    if p.get("seed_offset"):        # round 30: the same version on another seed (the ladder's own noise)
        seed = seed + int(p["seed_offset"])
    if p.get("start_splice"):
        return _spliced_render(midi, dyn, dur, tune, seed, p["start_splice"])
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = voice(midi, p.get("geo", "v1"), p.get("cup_v"), p.get("slide"))
    # round 14: at a position the slide stays where the position is; the lip finds the note
    sc0 = 1.0 if p.get("slide") == "position" else f / float(v.w[v.i_note] / (2 * np.pi))
    base_lips = p["lips"]
    found = None
    tries = LIP_TRIES_WIDE if p.get("lip_aim") is not None else LIP_TRIES
    at_pos = p.get("slide") == "position"
    lim = (200 if at_pos else 120) if p.get("lip_aim") is not None else 60
    for ls in (tries if tune else (1.0,)):
        q = dict(p, lips=tuple((r * ls, a, b, c) for r, a, b, c in base_lips))
        y, _ = tb_synth(midi, dyn, 0.8, q, sc0, seed)
        fm = baselines.pitch_of(y, f)
        # round 14: at a position the first sound may lie far under the note (F2 on its own
        # resonance, 173 cents down): it must sound its own pitch's fundamental, not the note's
        if not fm or abs(1200 * np.log2(fm / f)) > lim or not octave.sounds_at(y, SR, fm if at_pos else f)[0]:
            continue
        found = (q, 1200 * np.log2(fm / f))
        break
    heard = [found] if found is not None else []    # round 34: every lip try that sounded (held_check)
    aim = 0.0
    if found is not None and p.get("lip_aim") is not None and tune:
        # round 9: the player sets the lip's tension so the note sounds `lip_aim` cents above the
        # bore's resonance before the slide moves (Boutin, Fletcher, Smith & Wolfe 2015: about
        # 1.1 %, 19 cents); a secant on the lip's frequencies from the first scale that spoke
        aim = coop_cents(v, hi=220.0) if p["lip_aim"] == "coop" else float(p["lip_aim"])
        if p.get("lip_aim_cap") is not None:    # round 14: the lip no further above its own
            aim = min(aim, float(p["lip_aim_cap"]))  # resonance than this; the slide does the rest
        if p.get("slide") == "position":    # round 14: the aim is re the bore's own resonance,
            # which at a position is not the note: the lip's cents are measured re the note
            aim += 1200 * np.log2(float(v.w[v.i_note] / (2 * np.pi)) / f)
        q0, c0 = found
        s0 = q0["lips"][0][0] / base_lips[0][0]
        s1 = s0 * (0.95 if c0 > aim else 1.05)
        for _ in range(6):
            if abs(c0 - aim) < 3:
                break
            q1 = dict(p, lips=tuple((r * s1, a, b, c) for r, a, b, c in base_lips))
            y, _ = tb_synth(midi, dyn, 0.8, q1, sc0, seed)
            fm = baselines.pitch_of(y, f)
            if not fm or abs(1200 * np.log2(fm / f)) > lim or not octave.sounds_at(y, SR, fm if at_pos else f)[0]:
                s1 = 0.5 * (s0 + s1)
                continue
            c1 = 1200 * np.log2(fm / f)
            found = (q1, c1)
            heard.append(found)
            s2 = s1 + (aim - c1) * (s1 - s0) / (c1 - c0) if c1 != c0 else s1 * 0.97
            s0, c0, s1 = s1, c1, float(np.clip(s2, 0.4 * s1, 1.6 * s1))
        lift = p.get("lip_lift")
        if lift and at_pos and v.mode == 2 and v.pos in lift["positions"] and found[1] < -3.0:
            # round 34 (w2-brass.md 34.8): a second-partial note far out on the slide, whose own
            # resonance lies well under the note (F2 in sixth: 173 c), is lipped up before the slide
            # moves: the lip aims at the note, no further above the bore's own resonance than players
            # are measured to lip a low note up (`cap`, cents) and never past the note; what is left
            # the slide takes. The rule's other notes and every other cell keep the tuning above.
            own = 1200 * np.log2(float(v.w[v.i_note] / (2 * np.pi)) / f)
            aim = min(0.0, own + float(lift["cap"]))
            q0, c0 = found
            s0 = q0["lips"][0][0] / base_lips[0][0]
            s1 = s0 * 1.03
            for _ in range(8):
                if abs(c0 - aim) < 3:
                    break
                q1 = dict(p, lips=tuple((r * s1, a, b, c) for r, a, b, c in base_lips))
                y, _ = tb_synth(midi, dyn, 0.8, q1, sc0, seed)
                fm = baselines.pitch_of(y, f)
                if not fm or abs(1200 * np.log2(fm / f)) > lim or not octave.sounds_at(y, SR, fm)[0]:
                    s1 = 0.5 * (s0 + s1)
                    continue
                c1 = 1200 * np.log2(fm / f)
                found = (q1, c1)
                heard.append(found)
                s2 = s1 + (aim - c1) * (s1 - s0) / (c1 - c0) if c1 != c0 else s1 * 1.02
                s0, c0, s1 = s1, c1, float(np.clip(s2, 0.7 * s1, 1.3 * s1))

    def play(found):
        # the slide's tuning and the full note on the lip `found` (rounds 14-34, unchanged)
        if found is None:
            q, lip_c = p, None
        else:
            q, lip_c = found
        sc = sc0
        slide_ev = []                   # round 34: what the slide's tries met (info["slide_events"])
        if tune and found is not None and at_pos and p.get("slide_rebuild"):
            # round 14: the slide moves the bore itself (modes, radiation, forward wave), not a scale
            # on the modes: the position's length moved by the pitch's error, in semitones
            off = 0.0
            for _ in range(4):
                q = dict(q, _slide_off=off)
                y, _ = tb_synth(midi, dyn, 0.8, q, sc, seed)
                fm = baselines.pitch_of(y, f)
                if not fm:
                    break
                c = 1200 * np.log2(fm / f)
                if abs(c) < 0.5:
                    break
                off = off + c / 100.0
            q = dict(q, _slide_off=off)
        elif tune and found is not None:
            sc_ok = sc
            for _ in range(4):
                y, _ = tb_synth(midi, dyn, 0.8, q, sc, seed)
                fm = baselines.pitch_of(y, f)
                if not fm:
                    slide_ev.append(("silent", float(sc)))
                    if p.get("slide_revert"):
                        sc = sc_ok
                    break
                c = 1200 * np.log2(fm / f)
                if p.get("slide_check"):
                    # round 34: the slide follows the tracker's reading only when the reader (SHS, the
                    # octave above taken as the note when its odd partials are there) hears the same
                    # pitch: v74's A-flat 2 pp (survey seed 1) read +146 c while it sounded +8 c, so the
                    # slide moved 150 c out, under the guard, into C-sharp 3's regime for the whole note
                    fh = _reader2_f0(y, f)
                    if not np.isfinite(fh) or abs(1200 * np.log2(fm / fh)) > 50.0:
                        slide_ev.append(("disagree", float(sc), float(c),
                                         float(1200 * np.log2(fh / f)) if np.isfinite(fh) else None))
                        sc = sc_ok
                        break
                if abs(c) < 0.5:
                    break
                if at_pos and p.get("slide_guard") and abs(c) > p["slide_guard"]:
                    # round 15: at a position the slide follows the pitch only near
                    # the note; a reading in another regime (F2 mf heard at C3) moved it 7 semitones
                    slide_ev.append(("regime", float(sc), float(c)))
                    if p.get("slide_revert"):   # round 34: the slide's last move threw the note into
                        sc = sc_ok              # another regime (v74r12's F2 mf: +17 c, then -371 c at
                    break                       # 0.99 of the bore), so the player moves it back
                sc_ok = sc
                sc = sc * f / fm
        y, info = tb_synth(midi, dyn, dur, q, sc, seed)
        vc = 0.0
        if tune:
            fm = baselines.pitch_of(y, f)
            if fm:
                vc = 1200 * np.log2(fm / f)
                if abs(vc) >= 0.5:
                    y = baselines.varispeed(y, 2 ** (vc / 1200))
        return q, lip_c, sc, slide_ev, y, info, vc

    q, lip_c, sc, slide_ev, y, info, vc = play(found)
    if p.get("held_check") and tune and found is not None and not _held2(y, f, S.PRE + dur):
        # round 34 (w2-brass.md 34.4): the note the tuning chose does not hold (v74's A-flat 2 pp,
        # survey seed 1: the lip's secant went from 0.952 of the note, -16 c, to 0.986, +7 c, where
        # the pp note fades and flips to the next regime 1.7 s in, at every slide position); the
        # player plays it again on the other lip settings that sounded, nearest the aim first
        lip0 = q["lips"][0][0] / base_lips[0][0]
        held_ev = ("held", float(lip0), None)
        for alt in sorted(heard, key=lambda u: abs(u[1] - aim)):
            if abs(alt[0]["lips"][0][0] / base_lips[0][0] - lip0) < 1e-9:
                continue
            r = play(alt)
            if _held2(r[4], f, S.PRE + dur):
                q, lip_c, sc, slide_ev, y, info, vc = r
                held_ev = ("held", float(lip0), float(q["lips"][0][0] / base_lips[0][0]))
                break
        slide_ev = list(slide_ev) + [held_ev]
    c, h, f1 = baselines.judge_note(y, f)
    sounds, f_shs, _ = octave.sounds_throughout(y, SR, f, S.PRE + dur)
    ok = bool(found is not None and c is not None and abs(c) < 3.0 and sounds)
    return y, {"version": version, "scale": sc, "slide_cents": 1200 * np.log2(sc / sc0) + 100 * float(q.get("_slide_off", 0.0)), "lip_cents": lip_c,
               "lip_scale": q["lips"][0][0] / base_lips[0][0], "vari_cents": vc, "gamma": p["gamma"][dyn],
               "ok": ok, "cents": c, "harmonic_db": h, "fundamental_db": f1, "sounds_at_note": sounds,
               "shs_f0": f_shs, "slide_events": slide_ev, **info}


def main(argv):
    over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv if "=" in a}
    if argv and argv[0] == "probe":
        probe()
        return 0
    if argv and argv[0] == "scan":
        rs = [float(u) for u in argv[2].split(",")] if len(argv) > 2 and "=" not in argv[2] else [0.8, 0.9, 1.0, 1.1, 1.2, 1.3]
        scan(int(argv[1]), rs, **over)
        return 0
    if argv and argv[0] == "attack":
        attack(int(argv[1]), **over)
        return 0
    if argv and argv[0] == "render":
        from soundlab import audio
        y, m = attack(int(argv[1]), **over)
        audio.write(argv[2], (0.5 * y / np.max(np.abs(y)))[:, None], SR)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
