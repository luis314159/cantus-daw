"""A flute from its physics, W2's first jet (`docs/winds/w2.md` section 5): a jet-drive exciter
(Verge, Hirschberg & Causse 1997's model in its simplest delayed form) on a modal **admittance**
of an open cylinder with a tone-hole lattice, computed with the saxophone's transfer matrices
(`../winds-sax/modal_sax.py`). Python, offline, deterministic: a research model.

**The pipe.** A cylinder of radius 9.5 mm (the Boehm flute's 19 mm bore) from the cork to the
foot, open at the foot; the embouchure hole 17 mm from the cork (a short closed cavity on its
other side) is where the jet drives it. The jet sees the pipe's input impedance looking down
from the embouchure in parallel with the cork cavity, in series with the embouchure hole's own
inertance and radiation: the flute speaks at the **minima** of that impedance (the peaks of the
admittance Y), which come near 1 : 2 : 3 (both ends open). Thirteen tone holes, one a semitone
(C4 to C5 fingerings), large (`hole_ratio` 0.75 of the bore) and short (`t` 3 mm), each placed
by bisection on the computed admittance (as the clarinet's). Y is fitted as modes
(`modal_sax.modes` on Z_c Y) with the line above them as one broad mode (`modal_clarinet`'s
`broad_line`, which keeps the minima between the peaks).

**The jet** (per sample, at 96 kHz). The acoustic flow out of the embouchure hole, v (from the
modes, driven by the pressure source), deflects the jet at the flue; the deflection travels to
the labium at about half the jet's speed, so it arrives `tau` later, grown: eta(t) = g v(t -
tau) + y0, y0 the labium's offset (the even partials' source). The flow into the pipe is the
jet's share inside the labium, Q = Q_j tanh(eta / b); its rate of change, with the jet's
turbulence riding on it, is the pressure source that drives the modes: dp = -K dQ/dt. The
player sets tau to a fixed share of the note's period (a faster jet for a higher note, Fletcher's
rule; the octave above is the same fingering with the period halved), Q_j with the breath (the
dynamic), and the turbulence: the noise is "a key part of the tone" (Verge & Hirschberg 1996).

**The sound** is the flow radiated from the embouchure hole and from the open end and holes
(the transfer from the embouchure's flow to a listener 1 m to the side), as monopoles.

    python -I jet_flute.py probe
    python -I jet_flute.py render <midi> <dyn> <out.wav> [--version v1]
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
from soundlab import octave  # noqa: E402

RHO, C = S.RHO, S.C
SR = S.SR
OS = 2
FLUTE = dict(f_low=261.63, r=0.0095, L=0.62, hole_ratio=0.75, t=0.003, n_holes=12, emb_x=0.017,
             emb_r=0.005, emb_t=0.0045, f_modes=5000.0)


class Pipe(MC.Bore):
    """The flute's cylinder, open at the foot, seen from the embouchure (the module's text)."""

    def __init__(self, geo=FLUTE):
        g = dict(geo)
        g.update(bell_len=0.001, r_bell=g["r"], mp_len=0.0, reg_r=0.001, reg_t=0.01, reg_x=0.1)
        self.g = g
        self.x0 = 0.0
        self.mp_len = 0.0
        g["r_in"] = g["r"]
        self.Zc_in = RHO * C / (np.pi * g["r"] ** 2)
        self.holes = []
        self._geometry()
        self._place_holes()

    def z_seen(self, f, n_open):
        """The impedance the jet drives: (the pipe below || the cork cavity) + the hole."""
        g = self.g
        Zp, _, _ = self.walk(f, n_open, 1)
        k = 2 * np.pi * f / C
        Zc = RHO * C / (np.pi * g["r"] ** 2)
        Zcork = -1j * Zc / np.tan(k * g["emb_x"] + 1e-12)       # a closed cavity
        Zpar = 1.0 / (1.0 / Zp + 1.0 / Zcork)
        b = g["emb_r"]
        Zh = RHO * C / (np.pi * b * b)
        te = g["emb_t"] + 0.6 * b + 0.6 * b
        Zemb = Zh * (1j * k * te + 0.25 * (k * b) ** 2)
        return Zpar + Zemb

    def first_peak(self, n_open, f_lo, f_hi):
        """The first admittance peak (the minimum of z_seen) in [f_lo, f_hi)."""
        f = np.arange(f_lo, f_hi, 0.25)
        return float(f[np.argmin(np.abs(self.z_seen(f, n_open)))])


_PIPE = {}


def pipe():
    if "p" not in _PIPE:
        _PIPE["p"] = Pipe()
    return _PIPE["p"]


def fingering(midi):
    """(holes open, register): the first octave C4-B4 on its first mode, C5-B5 the same
    fingerings overblown, the third octave on the third mode of a first-octave fingering (or
    the fourth, from about G6)."""
    f = 440.0 * 2 ** ((midi - 69) / 12)
    for reg in (1, 2, 3, 4):
        m = int(round(12 * math.log2(f / reg / FLUTE["f_low"])))
        if 0 <= m <= FLUTE["n_holes"] - 1 + (1 if reg == 1 else 0):
            return m, reg
    return 0, 1


class Voice:
    """One note's admittance modes and its radiation from the embouchure's flow."""

    def __init__(self, midi):
        h = pipe()
        self.midi = midi
        self.f = 440.0 * 2 ** ((midi - 69) / 12)
        self.n_open, self.register = fingering(midi)
        fg = np.arange(10.0, 12000.0, 1.0)
        Yn = h.Zc_in / h.z_seen(fg, self.n_open)
        self.Yn = Yn
        self.w, self.Q, self.Cm, self.d, _ = S.modes(fg, Yn, h.g["f_modes"])
        self.w, self.Q, self.Cm, self.d = MC.broad_line(fg, Yn, self.w, self.Q, self.d, h.g["f_modes"])
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        self.f_mode = float(self.w[self.i_note] / (2 * np.pi))
        # the radiation: from the embouchure's flow v, the hole itself (a monopole) and the pipe
        # below it (the saxophone's walk, from the pressure at the top of the pipe)
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        fr[0] = 1.0
        Zp, Zt, sh = h.walk(fr, self.n_open, 1)
        Hp = h.radiation(fr, Zp, Zt, sh)               # listener pressure per unit pipe-top pressure
        k = 2 * np.pi * fr / C
        Zc = RHO * C / (np.pi * h.g["r"] ** 2)
        Zcork = -1j * Zc / np.tan(k * h.g["emb_x"] + 1e-12)
        Zpar = 1.0 / (1.0 / Zp + 1.0 / Zcork)
        # the flow v leaves the pipe through the embouchure: the pipe's top pressure is -Zpar v;
        # the hole radiates v itself, 1 m away
        Hemb = 1j * 2 * np.pi * fr * RHO / (4 * np.pi * 1.0)
        H = Hemb - Zpar * Hp
        H[0] = 0.0
        H = H * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        self.H = H


_VOICES = {}


def voice(midi):
    if midi not in _VOICES:
        _VOICES[midi] = Voice(midi)
    return _VOICES[midi]


def loop(n, sr, w, Q, Cm, drive, tau, y0, g_jet, b_jet, turb, sign=-1.0, a_lp=1.0, order=1):
    """The jet on the modal admittance for n samples at rate sr: drive (the jet's flow scale
    Q_j, an array), tau (the jet's delay in samples, an array), y0 (the labium's offset in
    units of the jet's width), g_jet (the deflection per unit flow), b_jet (the jet's half
    width), turb (the turbulence on the jet's deflection, an array). Returns (v, Q): the flow
    out of the embouchure and the flow the jet puts into the pipe. a_lp: the jet's receptivity
    as a one-pole low-pass on the deflection (1.0: none); without it the odd modes whose phase
    repeats the note's (5f at tau = T/4 or 3T/4) win."""
    b0, b2, a1, a2 = S.biquads(w, Q, Cm, sr)
    nm = len(w)
    p1 = np.zeros(nm)
    p2 = np.zeros(nm)
    u1 = u2 = 0.0
    V = np.zeros(n)
    Qo = np.zeros(n)
    hist = np.zeros(n + 8)
    qprev = 0.0
    lp = lp2 = 0.0
    for i in range(n):
        # the jet's deflection arrives tau samples after the flow that made it (linear
        # interpolation in the history)
        t = i - tau[i]
        j = int(t)
        fr_ = t - j
        vd = (hist[j] * (1 - fr_) + hist[j + 1] * fr_) if j >= 0 else 0.0
        lp += a_lp * (vd - lp)
        if order > 1:
            lp2 += a_lp * (lp - lp2)
        eta = g_jet * (lp2 if order > 1 else lp) + y0 + turb[i]
        q = drive[i] * math.tanh(eta / b_jet)
        dp = sign * (q - qprev) * sr * 1e-3     # the pressure source (scaled: the modes' C carry Z_c)
        qprev = q
        vn = b0 * dp + b2 * u2 - a1 * p1 - a2 * p2
        v = float(vn.sum())
        p2, p1 = p1, vn
        u2, u1 = u1, dp
        hist[i] = v
        V[i] = v
        Qo[i] = q
    return V, Qo


# ---- the player and the versions (`docs/winds/w2.md` section 5)

BASE = dict(
    # the jet's flow scale per dynamic (the breath), its delay as a share of the note's period
    # (the player's jet speed and distance), the labium's offset and the deflection gain
    drive={"pp": 0.010, "p": 0.014, "mf": 0.020, "f": 0.028, "ff": 0.036},
    tau_ratio=0.30, y0=0.25, g_jet=1.0, b_jet=1.0, sign=-1.0, jet_lp=0.0,
    turb=0.0, turb_band=(200.0, 8000.0),
    t_attack=0.04, t_release=0.12, chiff=0.0, vib_depth=0.0, vib_rate=5.0, wander=0.0,
    vib_delay=0.3, vib_fade=0.4, vib_tilt_db=0.0, vib_lo_db=0.0, vib_cents=0.0,
)
VERSIONS = {
    # v1: the physics alone, a breath ramped in and out
    # (W2 4-5: the jet speaks its note on the first mode with the source's sign +1 and the delay
    # a quarter period, or sign -1 and three quarters; the fifth mode repeats that phase, so the
    # jet's receptivity is a low-pass at 2x the note; the labium's offset 0.5 of the jet's
    # half-width gives the even partials; the gain from the loop-gain target per dynamic)
    # a two-pole low-pass at 2.5x the note (one pole let C4-D4 jump to their 4th mode at the
    # gain they need) and a delay of 0.15 period (the low-pass's lag takes the rest of the
    # quarter period): every note C4-A5 then speaks its mode from loop gain 2.6 to 3.4
    "v1": dict(sign=1.0, tau_ratio=0.15, jet_lp=2.5, jet_lp_order=2, y0=0.5,
               loop_gain={"pp": 2.5, "p": 2.7, "mf": 2.9, "f": 3.2, "ff": 3.5}),
    # v2: the breath, "a key part of the tone" (section 2.3: the flute's floor between the
    # partials 6-10 dB over the reeds', about -32 dB re the partials pooled): turbulence on the
    # jet (it rides the tone) and the breath itself, band noise at -30 dB re the note whose
    # envelope is the breath's, not the tone's, so it leads the tone in the attack (the chiff)
    "v2": dict(turb=0.08, air_db=-30.0, air_band=(700.0, 7000.0)),
    # v3: v2's breath where the takes have it. The listener read v2's floor 3-13 dB over every
    # take at 4-8 kHz in 13 of 21 cells (and in range under 4 kHz), and the ratio table its jitter
    # 2.08 -> 3.56 and the partials' frequencies out of step (0.73 -> 3.54) since the turbulence
    # rode the jet's deflection: the breath's band now stops at 4.5 kHz, and the turbulence on
    # the deflection is halved (0.08 -> 0.04)
    "v3": dict(turb=0.04, air_band=(700.0, 4500.0)),
    # v4: v3's signed medians: the floor still +5.1 dB (noise to harmonics; +6.0 at 2-8 kHz) and
    # the listener's AIR firing in 32 cells, so the breath 5 dB down (-30 -> -35 dB); the slow
    # pitch and level wander 38-40 dB of power under the takes' (the jet had none), so the
    # breath wanders 1 % (pink, under 3 Hz: the saxophone player's rate), which moves the jet's
    # speed and so its level and, through the delay, its pitch; the fundamental's rise 49 ms slow,
    # so the breath ramps in 20 ms (was 40)
    "v4": dict(air_db=-35.0, wander=0.01, t_attack=0.02),
}
LATEST = "v4"

# The vibrato, **off in every version** (the references the ratio test and the blind A/B use are
# the non-vibrato runs; `render(..., vib=True)` turns it on). As measured (`docs/winds/w2.md`
# 2.3, Iowa's vibrato runs at mf): 4.7 Hz; the pitch 9.9 cents rms (about +-14); the first
# partial's level 1.3 dB rms and partials 3-8 4.3 dB rms (about +-6 dB): a flutist's vibrato is
# mostly the upper partials' level. The breath is moved at the rate (`vib_depth`, 10 %: the jet's
# speed, so its level). The jet alone gives little of the rest (`vib_fit`, the physics alone:
# 10 % of breath moves h1 0.5 dB rms, h3-8 1.3, the pitch 0.1 cent: the pipe's resonance holds
# the pitch), so three stand-ins, in step with the breath, make up the measured motion: the
# pitch (`vib_cents`, a time warp of the voice before the breath noise is added), the level under
# 2.5 x the note (`vib_lo_db`) and above it (`vib_tilt_db`, the jet's changing offset on the
# labium in the real instrument). Fitted by `vib_fit` on G4, F5 and A5 at mf (section 10.3).
VIB = dict(vib_rate=4.7, vib_depth=0.10, vib_cents=11.0, vib_lo_db=1.15, vib_tilt_db=4.4)


def params(version):
    p = dict(BASE)
    for v in VERSIONS:
        p.update(VERSIONS[v])
        if v == version:
            break
    return p


PRE = 0.1


def controls(n, sr, f, dur, dyn, p, seed):
    t = np.arange(n) / sr
    on, off = PRE, PRE + dur
    rise = np.clip((t - on) / p["t_attack"], 0, 1)
    fall = np.clip(1 - (t - off) / p["t_release"], 0, 1)
    env = (0.5 - 0.5 * np.cos(np.pi * rise)) * fall
    rng = np.random.default_rng(seed)
    breath = np.ones(n)
    if p["wander"]:
        breath = breath * (1 + p["wander"] * S.pink(n, seed + 1, 3.0, sr))
    if p["vib_depth"]:
        breath = breath * (1 + p["vib_depth"] * vib_wave(t, p))
    drive = p["drive"][dyn] * env * breath
    # a faster jet with more breath: the delay shrinks as the square root of the pressure
    tau = p["tau_ratio"] * sr / f / np.sqrt(np.maximum(breath, 0.5))
    turb = np.zeros(n)
    if p["turb"]:
        nb = S.band_noise(n, seed + 4, p["turb_band"][0], p["turb_band"][1], sr)
        turb = p["turb"] * nb * np.sqrt(np.maximum(env, 0.0))
        if p["chiff"]:          # the breath before the tone: the jet's noise, before it locks
            turb = turb * (1 + p["chiff"] * np.exp(-np.maximum(t - on, 0) / 0.03) * (t >= on))
    del rng
    return drive, tau, turb


def vib_wave(t, p):
    """The vibrato's waveform at times t (s): a sine at `vib_rate` from `vib_delay` after the
    note's start, faded in over `vib_fade`."""
    vt = np.maximum(t - PRE - p["vib_delay"], 0)
    return np.sin(2 * np.pi * p["vib_rate"] * vt) * np.clip(vt / p["vib_fade"], 0, 1)


def vib_colour(y, f, p):
    """The vibrato's stand-ins (see `VIB`), in step with the breath: the pitch moved by
    `vib_cents` (a time warp), then the part of y above 2.5 f (a zero-phase 4th-order split)
    moved by `vib_tilt_db` and the rest by `vib_lo_db`, each times the vibrato's waveform."""
    from scipy import signal
    if not p.get("vib_depth"):
        return y
    w = vib_wave(np.arange(len(y)) / SR, p)
    if p.get("vib_cents"):
        rate = 2 ** (p["vib_cents"] * w / 1200)
        pos = np.concatenate([[0.0], np.cumsum(rate[:-1])])
        y = np.interp(pos, np.arange(len(y)), y, right=0.0)
    if p.get("vib_tilt_db") or p.get("vib_lo_db"):
        hi = signal.sosfiltfilt(signal.butter(4, min(2.5 * f, 0.45 * SR), "highpass", fs=SR, output="sos"), y)
        y = (y - hi) * 10 ** (p.get("vib_lo_db", 0.0) * w / 20) + hi * 10 ** (p.get("vib_tilt_db", 0.0) * w / 20)
    return y


def lp_coef(p, f, sr):
    """The jet's low-pass coefficient: cutoff jet_lp x the note (0: none)."""
    if not p.get("jet_lp"):
        return 1.0
    return 1.0 - math.exp(-2 * math.pi * p["jet_lp"] * f / sr)


def jet_gain(v, dyn, p, sr):
    """The deflection gain that puts the jet's small-signal loop gain at the dynamic's target
    `loop_gain` (the player who blows the note just so far over its threshold): the loop is
    g K w |Y(f)| sech^2(y0/b) / b |LP(f)| with K the source's scale (drive x 1e-3, the
    derivative's sr cancelling its per-sample difference). Without it the gain grows with the
    note (w |Y|): C4 and D4 stayed silent where G4 sounded. None: the fixed `g_jet`."""
    if not p.get("loop_gain"):
        return p["g_jet"]
    w = 2 * math.pi * v.f_mode
    y_abs = float(np.abs(v.Yn[int(round(v.f_mode)) - 10]))
    a = lp_coef(p, v.f, sr)
    lp = abs(a / (1 - (1 - a) * np.exp(-1j * w / sr))) ** int(p.get("jet_lp_order", 1))
    s = (1 - math.tanh(p["y0"] / p["b_jet"]) ** 2) / p["b_jet"]
    return p["loop_gain"][dyn] / (p["drive"][dyn] * 1e-3 * w * y_abs * s * lp)


def synth(midi, dyn, dur, p, scale=1.0, seed=1):
    from scipy import signal
    v = voice(midi)
    sr2 = SR * OS
    n = int((PRE + dur + 0.5) * sr2)
    f_play = v.f
    drive, tau, turb = controls(n, sr2, f_play, dur, dyn, p, seed)
    g = jet_gain(v, dyn, p, sr2)
    V, Q = loop(n, sr2, v.w * scale, v.Q, v.Cm, drive, tau, p["y0"], g, p["b_jet"], turb, p["sign"], lp_coef(p, f_play, sr2), int(p.get("jet_lp_order", 1)))
    vm = signal.resample_poly(V, 1, OS)
    # the radiation FIR, scaled with the modes (a pipe tuned by scaling is a pipe scaled)
    fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
    H = np.interp(fr / scale, fr, np.abs(v.H)) * np.exp(1j * np.interp(fr / scale, fr, np.unwrap(np.angle(v.H))))
    ir = np.fft.irfft(H, S.NFIR)
    tail = S.NFIR // 4
    ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
    y = signal.fftconvolve(vm, ir)[:len(vm)]
    y = vib_colour(y, f_play, p)
    if p.get("air_db"):            # the breath (v2): band noise on the breath's envelope
        env = signal.resample_poly(drive, 1, OS)[:len(y)]
        env = env / (np.max(env) + 1e-12)
        a, b = int((PRE + 0.3) * SR), int((PRE + min(dur, 0.9)) * SR)
        ref = float(np.sqrt(np.mean(y[a:b] ** 2))) if b > a else float(np.sqrt(np.mean(y ** 2)))
        nz = S.band_noise(len(y), seed + 9, p["air_band"][0], p["air_band"][1], SR)
        y = y + 10 ** (p["air_db"] / 20) * ref * env * nz
    return y, {"q_rms": float(np.sqrt(np.mean(Q ** 2))), "g_jet": float(g)}


TRIES = (1.0, 0.9, 1.1, 0.8, 1.2, 0.7, 1.35)


def render(midi, dyn="mf", dur=2.5, version=None, tune=True, seed=None, release_s=None, vib=False):
    """(y, info): the modes scaled until the note is within 0.5 cent (0.8 s renders); if it does
    not sound its note, the jet's delay share is moved by TRIES; a varispeed for the rest."""
    import baselines
    version = version or LATEST
    p = params(version)
    if vib:
        p.update(VIB if vib is True else vib)
    seed = S._seed(midi, dyn) if seed is None else seed
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = voice(midi)
    sc0 = f / v.f_mode
    first = res = None
    tr0 = p["tau_ratio"]
    for k in (TRIES if tune else (1.0,)):
        p["tau_ratio"] = tr0 * k
        if tune:
            yt, sc, _ = baselines._tuned(lambda q: synth(midi, dyn, 0.8, p, q, seed)[0], f, sc0, lambda q, r: q / r, True)
            c, h, f1 = baselines.judge_note(yt, f)
            if not (c is not None and abs(c) < 3.0 and h > -6.0 and f1 > -30.0) or not octave.sounds_at(yt, SR, f)[0]:
                continue
        else:
            sc = sc0
        y, inf = synth(midi, dyn, dur, p, sc, seed)
        vc = 0.0
        if tune:
            fm = baselines.pitch_of(y, f)
            if fm:
                vc = 1200 * np.log2(fm / f)
                if abs(vc) >= 0.5:
                    y = baselines.varispeed(y, 2 ** (vc / 1200))
        c, h, f1 = baselines.judge_note(y, f)
        ok = c is not None and abs(c) < 3.0 and f1 > -30.0 and octave.sounds_throughout(y, SR, f, PRE + dur)[0]
        cur = (y, inf, sc, k, vc, c, h, f1, ok)
        first = first or cur
        if ok or not tune:
            res = cur
            break
    if res is None:
        if first is None:
            p["tau_ratio"] = tr0
            y, inf = synth(midi, dyn, dur, p, sc0, seed)
            c, h, f1 = baselines.judge_note(y, f)
            first = (y, inf, sc0, 1.0, 0.0, c, h, f1, False)
        res = first
    y, inf, sc, k, vc, c, h, f1, ok = res
    sounds, f_shs, oe = octave.sounds_throughout(y, SR, f, PRE + dur)
    return y, {"version": version, "scale": sc, "tau_ratio": tr0 * k, "ok": bool(ok and sounds), "cents": c,
               "harmonic_db": h, "fundamental_db": f1, "register": v.register, "sounds_at_note": sounds,
               "shs_f0": f_shs, "odd_even_db": oe}


def probe():
    for midi in (60, 62, 67, 71, 72, 77, 81, 86, 91):
        v = voice(midi)
        fk = v.w / (2 * np.pi)
        mag = 20 * np.log10(np.abs(v.Yn))
        print(f"{midi} open {v.n_open} reg {v.register}: note {v.f:.1f}; peaks " +
              " ".join(f"{x:.0f}({x / v.f:.2f},{mag[int(x) - 10]:.0f})" for x in fk[:8]))


def scan(midi, dyn="mf", version=None, **over):
    """Where the jet speaks: tau_ratio 0.05-1.5 for both signs of the source, the untuned
    pipe (scale 1): the last 0.3 s's level, its pitch re the note, harmonic and fundamental
    shares, and whether the SHS reads the note."""
    import baselines
    p = params(version or LATEST)
    p.update(over)
    v = voice(midi)
    for sign in (-1.0, 1.0):
        for tr in np.arange(0.05, 1.51, 0.05):
            p["tau_ratio"], p["sign"] = float(tr), sign
            y, _ = synth(midi, dyn, 0.7, p, 1.0, 1)
            tail = y[int((PRE + 0.4) * SR):int((PRE + 0.7) * SR)]
            lev = 20 * np.log10(np.sqrt(np.mean(tail ** 2)) + 1e-12)
            fm = baselines.pitch_of(tail, v.f_mode)
            c, h, f1 = baselines.judge_note(tail, v.f_mode)
            at = octave.sounds_at(tail, SR, v.f_mode)[0]
            print(f"sign {sign:+.0f} tau {tr:.2f}: level {lev:6.1f} dB, f {fm or 0:7.1f} (mode {v.f_mode:.1f}), "
                  f"cents {c if c is None else round(c, 1)}, harm {h:.1f}, fund {f1:.1f}, at note {at}", flush=True)


def grid(midi, dyn="mf", version=None):
    """The loop alone (no radiation) over sign x tau x gain x low-pass: the jet's swing, the
    strongest frequency of the flow and its partials 1-6 (dB re the strongest of them)."""
    p = params(version or LATEST)
    v = voice(midi)
    sr2 = SR * OS
    n = int((PRE + 0.6) * sr2)
    for lpm in (0.0, 2.0, 4.0):
        p["jet_lp"] = lpm
        for g in (1.0, 3.0, 10.0):
            for sign in (1.0, -1.0):
                for tr in (0.1, 0.2, 0.25, 0.3, 0.4, 0.6, 0.7, 0.75, 0.8, 0.9):
                    p.update(tau_ratio=tr, g_jet=g, sign=sign)
                    drive, tau, turb = controls(n, sr2, v.f, 0.6, dyn, p, 1)
                    V, _ = loop(n, sr2, v.w, v.Q, v.Cm, drive, tau, p["y0"], g, p["b_jet"], turb, sign, lp_coef(p, v.f, sr2))
                    x = V[int((PRE + 0.35) * sr2):]
                    x = x - x.mean()
                    sw = g * np.sqrt(np.mean(x ** 2)) / p["b_jet"]
                    X = np.abs(np.fft.rfft(x * np.hanning(len(x))))
                    fr = np.fft.rfftfreq(len(x), 1 / sr2)
                    hs = [np.max(X[max(int(round(h * v.f_mode * len(x) / sr2)) - 3, 0):int(round(h * v.f_mode * len(x) / sr2)) + 4]) for h in range(1, 7)]
                    hs = 20 * np.log10(np.array(hs) / (max(hs) + 1e-30) + 1e-12)
                    print(f"lp {lpm:.0f} g {g:4.1f} sign {sign:+.0f} tau {tr:.2f}: swing {sw:7.3f} peak {fr[int(np.argmax(X))]:7.1f} Hz  "
                          + " ".join(f"{u:5.0f}" for u in hs), flush=True)


def sweep(midis, dyn, grid_over, version=None):
    """The radiated sound (untuned, 0.7 s) over every combination of the lists given
    (key=v1,v2,...): the strongest frequency re the note's mode, h1-8 re the strongest, and
    the jet's swing."""
    import itertools
    p0 = params(version or LATEST)
    keys = list(grid_over)
    for midi in midis:
        v = voice(midi)
        for combo in itertools.product(*[grid_over[k] for k in keys]):
            p = dict(p0, **dict(zip(keys, combo)))
            if "loop_gain" in keys:
                p["loop_gain"] = {d: p["loop_gain"] for d in ("pp", "p", "mf", "f", "ff")}
            y, inf = synth(midi, dyn, 0.7, p, 1.0, 1)
            x = y[int((PRE + 0.35) * SR):int((PRE + 0.7) * SR)]
            x = x - x.mean()
            X = np.abs(np.fft.rfft(x * np.hanning(len(x))))
            fr = np.fft.rfftfreq(len(x), 1 / SR)
            hs = [np.max(X[max(int(round(h * v.f_mode * len(x) / SR)) - 3, 0):int(round(h * v.f_mode * len(x) / SR)) + 4]) for h in range(1, 9)]
            hs = 20 * np.log10(np.array(hs) / (max(hs) + 1e-30) + 1e-12)
            tag = " ".join(f"{k}={c}" for k, c in zip(keys, combo))
            print(f"{midi} {tag}: peak {fr[int(np.argmax(X))] / v.f_mode:5.2f} x mode; g {inf['g_jet']:.2f}; q_rms {inf['q_rms']:.4f}; h1-8 "
                  + " ".join(f"{u:4.0f}" for u in hs), flush=True)


def look(midi, dyn="mf", out=None, version=None, **over):
    """One untuned note's insides: the jet's swing (eta re b), the flow's and the radiated
    sound's first ten partials (dB re the strongest), and where the spectrum's peak is."""
    from scipy import signal
    p = params(version or LATEST)
    p.update(over)
    v = voice(midi)
    sr2 = SR * OS
    n = int((PRE + 1.0 + 0.5) * sr2)
    drive, tau, turb = controls(n, sr2, v.f, 1.0, dyn, p, 1)
    V, Q = loop(n, sr2, v.w, v.Q, v.Cm, drive, tau, p["y0"], p["g_jet"], p["b_jet"], turb, p["sign"], lp_coef(p, v.f, sr2))
    y, _ = synth(midi, dyn, 1.0, p, 1.0, 1)
    a, b = int((PRE + 0.6) * sr2), int((PRE + 1.0) * sr2)
    vt = V[a:b]
    print(f"eta swing (g v, re b): rms {p['g_jet'] * np.sqrt(np.mean(vt ** 2)) / p['b_jet']:.3f}, "
          f"max {p['g_jet'] * np.max(np.abs(vt)) / p['b_jet']:.3f}; q rms re drive "
          f"{np.sqrt(np.mean(Q[a:b] ** 2)) / max(np.max(drive), 1e-12):.3f}")
    for name, x, rate in (("flow v", vt, sr2), ("sound", y[int((PRE + 0.6) * SR):int((PRE + 1.0) * SR)], SR)):
        x = x - np.mean(x)
        w = np.hanning(len(x))
        X = np.abs(np.fft.rfft(x * w))
        fr = np.fft.rfftfreq(len(x), 1 / rate)
        k = int(np.argmax(X))
        hs = []
        for h in range(1, 11):
            j = int(round(h * v.f_mode * len(x) / rate))
            hs.append(np.max(X[max(j - 3, 0):j + 4]))
        hs = 20 * np.log10(np.array(hs) / (max(hs) + 1e-30) + 1e-12)
        print(f"{name}: peak at {fr[k]:.1f} Hz (mode {v.f_mode:.1f}); h1-10 dB " + " ".join(f"{u:.0f}" for u in hs))
    if out:
        from soundlab import audio
        audio.write(out, (0.5 * y / (np.max(np.abs(y)) or 1.0))[:, None], SR)
    del signal


def vib_fit(depths, tilts, midis=(67, 77, 81), dyn="mf", dur=3.0, los=(None,), cents=(None,)):
    """The vibrato's readings (`signature.motion`: the 3-9 Hz band of the pitch, cents rms, of
    the first partial's level and of partials 3-8's median, dB rms; the rate) on renders with
    `VIB` at each vib_depth x vib_tilt_db, against Iowa's vibrato runs (`docs/winds/w2.md` 2.3:
    4.73 Hz, 9.9 cents, h1 1.26 dB, h3-8 4.26 dB, the medians at mf)."""
    import signature
    print("target (Iowa vib mf medians): rate 4.73 Hz, pitch 9.9 cents rms, h1 1.26 dB rms, h3-8 4.26 dB rms")
    import itertools
    for d, tl, lo, ct in itertools.product(depths, tilts, los, cents):
        if True:
            rows = []
            over = dict(VIB, vib_depth=d, vib_tilt_db=tl)
            over.update({k: v for k, v in (("vib_lo_db", lo), ("vib_cents", ct)) if v is not None})
            for m in midis:
                y, _ = render(m, dyn, dur, vib=over)
                f0 = 440.0 * 2 ** ((m - 69) / 12)
                mo = signature.motion(np.asarray(y, float), SR, f0, PRE + 0.9, PRE + dur - 0.1)
                rows.append((mo.get("vib_rate", np.nan), mo.get("fm_cents", np.nan), mo.get("am_h1", np.nan), mo.get("am_up", np.nan)))
            r = np.array(rows)
            print(f"depth {d:.3f} tilt {tl:4.1f} lo {over['vib_lo_db']:.1f} cents {over['vib_cents']:.0f}: rate {np.median(r[:, 0]):.2f} pitch {np.median(r[:, 1]):5.1f} c  "
                  f"h1 {np.median(r[:, 2]):4.2f} dB  h3-8 {np.median(r[:, 3]):4.2f} dB   per note " +
                  " ".join(f"[{a:.0f}c {b:.1f}/{c:.1f}]" for _, a, b, c in rows), flush=True)


def main(argv):
    if argv and argv[0] == "vibfit":
        g = {a.split("=")[0]: [float(u) for u in a.split("=")[1].split(",")] for a in argv[1:] if "=" in a}
        vib_fit(g.get("depth", [VIB["vib_depth"]]), g.get("tilt", [VIB["vib_tilt_db"]]), los=g.get("lo", [None]),
                cents=g.get("cents", [None]))
        return 0
    if argv and argv[0] == "sweep":
        g = {a.split("=")[0]: [float(u) for u in a.split("=")[1].split(",")] for a in argv[3:] if "=" in a}
        sweep([int(u) for u in argv[1].split(",")], argv[2], g)
        return 0
    if argv and argv[0] == "grid":
        grid(int(argv[1]), argv[2] if len(argv) > 2 else "mf")
        return 0
    if argv and argv[0] == "look":
        over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv[3:] if "=" in a and not a.startswith("out=")}
        out = next((a[4:] for a in argv if a.startswith("out=")), None)
        look(int(argv[1]), argv[2], out, **over)
        return 0
    if argv and argv[0] == "probe":
        probe()
        return 0
    if argv and argv[0] == "scan":
        over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv[3:] if "=" in a}
        scan(int(argv[1]), argv[2] if len(argv) > 2 else "mf", **over)
        return 0
    if argv and argv[0] == "render":
        from soundlab import audio
        ver = argv[argv.index("--version") + 1] if "--version" in argv else None
        y, info = render(int(argv[1]), argv[2], version=ver)
        audio.write(argv[3], (0.5 * y / np.max(np.abs(y)))[:, None], SR)
        print(info)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
