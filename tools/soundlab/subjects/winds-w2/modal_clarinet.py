"""A B-flat clarinet from its physics, W2's first model (`docs/winds/w2.md` section 4): the
saxophone's reed and player (`../winds-sax/modal_sax.py`, used as they are, never copied) on a
**cylindrical** bore with a tone-hole lattice, a bell and a **register key** that plays the
twelfth. Python, offline, deterministic: a research model, not product code.

**The bore** (`Bore`, a `modal_sax.Horn` with a cylinder's geometry). A cylinder of radius
`r` (7.3 mm: the B-flat clarinet's 14.6 mm bore) from the reed to the bell, the last `bell_len`
flaring to `r_bell`; the mouthpiece and barrel are part of the cylinder (`mp_len` adds the
reed's equivalent volume as a short cylinder at the top). One tone hole a semitone, 19 of
them (D3 to A-flat 4 concert, the chalumeau and the throat), of radius `hole_ratio` x the bore's
and chimney `t`; **each hole is placed so that its fingering's first impedance peak sounds its
semitone** (a bisection on the computed impedance; the saxophone's `Horn` places them by a
rule), so the inharmonicity each fingering has comes from the lattice, not from a misplaced
hole. Keefe's open and closed hole impedances, Norris-Sheng's unflanged radiation, visco-thermal
losses: `modal_sax.Horn.walk`'s transfer matrices.

**The register key.** A small hole (`reg_r` 1.5 mm, a 13 mm tube) at a **fixed** place
`reg_x` from the top, the clarinet's compromise (one key for every clarion note), opened for
the clarion: concert A4 to B-flat 5 (MIDI 69-82) are the chalumeau fingerings D3-E-flat 4 on
their **third** resonance, the twelfth. A cylinder closed at the reed has resonances near
1 : 3 : 5..., which is why its low register lacks even harmonics; in the clarion the note's
partials fall between the bore's resonances (2f lies between 5f/3 and 7f/3) and the odd/even
difference fades (winds-design 1.2). Nothing in the model forces either: they come from the
impedance.

**The modes, the reed, the player, the radiation, the tuning**: `modal_sax`'s (`modes`,
`loop`, `controls`, `synth`): the clarinet's `Voice` is put in `modal_sax`'s voice cache under
the instrument name "clarinet", so `modal_sax.synth` plays it with the parameters this file's
versions give. The radiation is the computed transfer from the mouthpiece to a listener 1 m to
the side (holes and bell as monopoles); a calibration curve, when a version has one, is this
file's own (`modal_clarinet_eq-<v>.json`) and applied after `synth`.

    python -I modal_clarinet.py probe            # the bore: each fingering's peaks, the cutoff
    python -I modal_clarinet.py render <midi> <dyn> <out.wav> [--version v3]
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SAX = HERE.parent / "winds-sax"
sys.path.insert(0, str(SAX))
sys.path.insert(0, str(HERE.parents[1]))
import modal_sax as S  # noqa: E402
from soundlab import octave  # noqa: E402

RHO, C = S.RHO, S.C
SR = S.SR
INST = "clarinet"

CLARINET = dict(f_low=146.83, r=0.0073, L=0.60, bell_len=0.09, r_bell=0.030, hole_ratio=0.5, t=0.0045,
                n_holes=19, mp_len=0.03, reg_r=0.0015, reg_t=0.013, reg_x=0.155, reg_res=0.04, f_modes=4500.0)
CLARION = (69, 82)        # concert A4 .. B-flat 5: chalumeau fingerings on the twelfth


class Bore(S.Horn):
    """The clarinet's cylinder (see the module's text); `walk`, `hole_z` and `radiation` are
    the saxophone's transfer matrices, with the register hole at a fixed place."""

    def __init__(self, geo=CLARINET):
        self.g = dict(geo)
        g = self.g
        self.x0 = 0.0
        self.mp_len = g["mp_len"]
        g["r_in"] = g["r"]
        self.Zc_in = RHO * C / (np.pi * g["r"] ** 2)
        self.holes = []
        self._geometry()
        self._place_holes()

    def _geometry(self):
        g = self.g
        n = max(int(g["L"] / 0.004), 10)
        self.dx = g["L"] / n
        xs = (np.arange(n) + 0.5) * self.dx
        r = np.full(n, g["r"])
        fl = xs > g["L"] - g["bell_len"]
        u = (xs[fl] - (g["L"] - g["bell_len"])) / g["bell_len"]
        r[fl] = g["r"] * (g["r_bell"] / g["r"]) ** (u ** 2)
        self.x, self.r = xs, r
        self.Ltot = g["L"]

    def first_peak(self, n_open, f_lo, f_hi):
        f = np.arange(f_lo, f_hi, 0.25)
        Z, _, _ = self.walk(f, n_open, 1)
        return float(f[np.argmax(np.abs(Z))])

    def _place_holes(self):
        """Hole m (1 nearest the bell) where fingering m's first peak is f_low 2^(m/12); the
        bore itself is cut so that all holes closed sounds f_low (its length scaled)."""
        g = self.g
        # the length: all closed sounds f_low
        for _ in range(6):
            f1 = self.first_peak(0, g["f_low"] * 0.7, g["f_low"] * 1.4)
            k = f1 / g["f_low"]
            if abs(1200 * math.log2(k)) < 1.0:
                break
            g["L"] = g["L"] * k
            self._geometry()
        self.holes = []
        n = len(self.x)
        for m in range(1, g["n_holes"] + 1):
            target = g["f_low"] * 2 ** (m / 12)
            lo_i = (self.holes[-1][0] - 1) if self.holes else n - 2
            hi_i = 2
            # the hole's index: the peak rises as the hole moves up (towards index 0)
            a, b = hi_i, lo_i
            for _ in range(14):
                mid = (a + b) // 2
                self.holes.append((mid, self.r[mid] * g["hole_ratio"], self.r[mid]))
                f1 = self.first_peak(m, target * 0.8, target * 1.25)
                self.holes.pop()
                if f1 < target:
                    b = mid
                else:
                    a = mid
                if b - a <= 1:
                    break
            i = b if abs(self._f_with(m, b, target) - target) < abs(self._f_with(m, a, target) - target) else a
            self.holes.append((i, self.r[i] * g["hole_ratio"], self.r[i]))

    def _f_with(self, m, i, target):
        self.holes.append((i, self.r[i] * self.g["hole_ratio"], self.r[i]))
        f1 = self.first_peak(m, target * 0.8, target * 1.25)
        self.holes.pop()
        return f1

    def walk(self, f, n_open, register=1):
        """As `modal_sax.Horn.walk`, the register hole (register > 1) at the fixed `reg_x`."""
        g = self.g
        Zl = S.rad_impedance(f, self.r[-1]) * RHO * C / (np.pi * self.r[-1] ** 2)
        hole_at = {i: (m, b, a) for m, (i, b, a) in enumerate(self.holes, 1)}
        reg_i = int(np.clip(round((g["reg_x"] - self.mp_len) / self.dx), 1, len(self.x) - 1)) if register > 1 else None
        Ztop = np.empty((len(self.x), len(f)), complex)
        shunts = [None] * len(self.x)
        Z = Zl
        for i in range(len(self.x) - 1, -1, -1):
            r = self.r[i]
            Zc = RHO * C / (np.pi * r * r)
            k = S.wavenumber(f, r)
            tn = np.tan(k * self.dx)
            Z = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
            if i in hole_at:
                m, b, a = hole_at[i]
                is_open = m <= n_open
                shunts[i] = (self.hole_z(f, b, a, is_open), is_open)
                Z = 1.0 / (1.0 / Z + 1.0 / shunts[i][0])
            if i == reg_i:
                # + the linearised vortex loss at a small hole played loud (rho v / pi b^2 per
                # unit flow, v the acoustic velocity in the hole: Dalmont & Frappe 2007's
                # nonlinear loss, here a resistance `reg_res` x Z_hole)
                zr = self.hole_z(f, g["reg_r"], self.r[i], True, t=g["reg_t"]) + \
                    g.get("reg_res", 0.0) * RHO * C / (np.pi * g["reg_r"] ** 2)
                shunts[i] = (zr, True)
                Z = 1.0 / (1.0 / Z + 1.0 / zr)
            Ztop[i] = Z
        r = g["r"]
        Zc = RHO * C / (np.pi * r * r)
        k = S.wavenumber(f, r)
        tn = np.tan(k * self.mp_len)
        Zin = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
        return Zin, Ztop, shunts


def broad_line(f, Zn, w, Q, d, f_max):
    """The resistive line above the modes as a broad resonance instead of a constant.
    `modal_sax.modes` adds the line's resistance d (about Z_c) at every frequency; on a cone,
    whose partials all sit near impedance peaks, that is harmless. A cylinder's even partials
    sit at impedance **minima** 20-30 dB under Z_c (alto clarinet D3: -21 dB at h2, -21 at h4
    in the computed bore), and a constant d filled them to about 0 dB: the loop's pressure
    carried its even partials 20 dB too strong, and the radiation (whose transfer peaks there)
    made them as loud as the odd ones (v1: h2 -1.8 dB re h1 where every set reads -35 to -45).
    The line becomes one broad mode at 1.6 f_max (Q 0.6) that reaches d there and falls away
    under the modes; every C_n is fitted again with it, by least squares under 2 f_max."""
    wd, qd = 2 * np.pi * 1.6 * f_max, 0.6
    w2, Q2 = np.append(w, wd), np.append(Q, qd)
    sel = f < 2 * f_max
    s = 2j * np.pi * f[sel]
    A = np.stack([s / (s * s + (wn / qn) * s + wn * wn) for wn, qn in zip(w2, Q2)], axis=1)
    sol, *_ = np.linalg.lstsq(np.concatenate([A.real, A.imag]), np.concatenate([Zn[sel].real, Zn[sel].imag]), rcond=None)
    C2 = np.maximum(sol, 0.0)
    return w2, Q2, C2, 0.0


_BORE = {}


def bore(geo_key="default"):
    if geo_key not in _BORE:
        _BORE[geo_key] = Bore(CLARINET)
    return _BORE[geo_key]


def register_of(midi):
    return 3 if CLARION[0] <= midi <= CLARION[1] else 1


class Voice(S.Voice):
    """One clarinet note's modes and radiation (the saxophone's `Voice` with this bore)."""

    def __init__(self, midi, h=None):
        h = h or bore()
        g = h.g
        self.midi, self.inst = midi, INST
        self.f = 440.0 * 2 ** ((midi - 69) / 12)
        self.register = register_of(midi)
        self.horn = h
        fg = np.arange(10.0, 12000.0, 1.0)
        n_open = h.note_holes(self.f, self.register)
        self.n_open = n_open
        Zin, Zt, sh = h.walk(fg, n_open, self.register)
        self.Zin = Zin / h.Zc_in
        self.w, self.Q, self.C, self.d, _ = S.modes(fg, self.Zin, g["f_modes"])
        if g.get("broad_line", True):
            self.w, self.Q, self.C, self.d = broad_line(fg, self.Zin, self.w, self.Q, self.d, g["f_modes"])
        self.w_raw = self.w.copy()
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        fr[0] = 1.0
        Zr, Ztr, shr = h.walk(fr, n_open, self.register)
        H = h.radiation(fr, Zr, Ztr, shr)
        H[0] = 0.0
        H = H * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        ir = np.fft.irfft(H, S.NFIR)
        tail = S.NFIR // 4
        ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.ir = ir / np.max(np.abs(ir))
        self.H = H
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        self.f_mode = float(self.w[self.i_note] / (2 * np.pi))

    def voiced(self, h, top=2500.0):
        """No voicing: the cylinder's own modes (the saxophone's stand-in is not carried over)."""
        return self.w.copy()


def voice(midi):
    k = (midi, INST)
    if k not in S._VOICES:
        S._VOICES[k] = Voice(midi)
    return S._VOICES[k]


# ---- the versions: each adds one thing to the one before (`docs/winds/w2.md` section 4)

# the reed on a cylinder. A scan of the breath window (gamma 0.38-0.70 at seven notes, the
# reed's resonance 2-2.5 kHz, q_r 0.5-1.0, zeta 0.3-0.35; `docs/winds/w2.md` 4.1): with the
# saxophone's lightly damped reed (q_r 0.35-0.6) the chalumeau squeals on its 5th and 6th
# resonances and D4 never speaks its note; with the lip's damping at q_r 1.0 every note of the
# chalumeau and the throat sounds its fundamental from gamma 0.42 to 0.70, and the clarion from
# 0.46 (A5 to 0.50: above it the 5th resonance wins). Kergomard's lossless threshold is 1/3,
# beating from 1/2: the window sits where the losses put it.
BASE = dict(S.BASE, gamma={"pp": 0.43, "p": 0.45, "mf": 0.48, "f": 0.53, "ff": 0.58},
            gamma_clarion={"pp": 0.46, "p": 0.47, "mf": 0.48, "f": 0.50, "ff": 0.52},
            zeta=0.30, wr_hz=2500.0, qr=1.0, voicing=0.0, voice_top=2500.0, octave_check=True)
# the saxophone's player as round 4 left it (`modal_sax` v20's controls: none of its data -
# the radiation's calibration, the breath trim by note, the low notes' accent, the voicing, the
# first mode's boost - are the clarinet's)
SAX_PLAYER = dict(noise=0.014, noise_band=(150.0, 2500.0), fluct_gamma=0.005, fluct_zeta=0.06, fluct_cents=1.2,
                  flutter_cents=0.25, fluct_hi=20.0, fluct_lp=3.0, fluct_lp_on=("gamma", "cents"), jitter_cents=0.2,
                  shimmer_db=0.0, gain_follow=1.0, attack="tongue", t_attack=0.025, tongue_ms=30.0, tongue_leak=0.03,
                  overshoot=0.08, glide_cents=0.0, release="taper_tail", t_release=0.35, tail_s=0.6,
                  tongue_push={"f": 2.0, "ff": 2.0}, tilt_law=9.0, law_hi=8.0, drift_db=0.25, drift_hz=0.15)
VERSIONS = {
    # v1: the physics alone (the reed, the cylinder, the holes, the register key, the
    # radiation), played by the saxophone's plain player: a ramp in, a ramp out, no noise
    "v1": dict(release="ramp", t_release=0.05),
    # v2: the saxophone's player (turbulence riding the flow, the slow wanders, the tongue,
    # the release's taper, the colour following the breath, the slow drift)
    "v2": dict(SAX_PLAYER),
    # v3: the clarinet's breath and colour, from v2's ratio table (`docs/winds/w2.md` 4.3, the
    # signed medians over every set's matched takes). The noise: v2's floor read +6.8 dB over the
    # takes' (noise to harmonics), +9.3 dB at 2-8 kHz, and its period-locked share +0.14: the
    # saxophone's turbulence is 9 dB too much for a clarinet (0.014 -> 0.005). The colour: v2's
    # harmonic slope +3.2 dB an octave over the takes' (the centroid 387 Hz high) and its change
    # from pp to ff 7.4 dB an octave short of theirs, so the dynamic's tilt (the saxophone's v5
    # control, the radiation FIR's slope above the note) takes the median gap at mf and spreads
    # the change over the dynamics: pp -6.9, p -5.0, mf -3.2, f -1.8, ff -0.5 dB an octave.
    "v3": dict(noise=0.005, tilt={"pp": -6.9, "p": -5.0, "mf": -3.2, "f": -1.8, "ff": -0.5}),
    # v4: the breath that does not ride the reed, and the onset's pitch. v3 read the floor
    # between the partials 8.2 dB under the takes' (noise to harmonics; 2-8 kHz 6.2 under, the
    # tilt darkened the turbulence too) while its period-locked share stayed 0.11 over theirs:
    # the saxophone's turbulence multiplies the flow, so all of it is locked. v4 keeps it and adds
    # an unlocked band noise (0.4-7 kHz) at -42 dB re the note, following the note's envelope
    # (`add_breath`). And v3 started 9.8 cents flat 20 ms into the note (the takes start on
    # pitch): the saxophone's glide control lifts the first 30 ms by 15 cents, falling away.
    "v4": dict(air_db=-42.0, air_band=(400.0, 7000.0), glide_cents=15.0, glide_ms=30.0),
    # v5: the excitation's calibration per dynamic class (the saxophone's v12 method, `deep_w2.py
    # calibrate-ex --per-class`): minus the median (model - take) excitation difference per third
    # of an octave over TinySOL's and Good-sounds' matched takes (15-16 pairs a class), smoothed;
    # **Iowa held out**, so its column in the ratio table says whether the curve generalises.
    # Result: every set 0.82 -> 0.81, but Iowa held out 1.35 -> 1.38 and the features over 1.5
    # 3 -> 4: the curve fits the two calibration sets' rooms, not the clarinet. **Rejected**: the
    # latest stays v4 (`docs/winds/w2.md` 4.3).
    "v5": dict(cl_eq="v5"),
    # (2026-12-20: the Iowa notes cut at their tone, not their level (`refs_w2.tone_trim`): with
    # the chamber's hiss out of the takes, v5 reads 0.73 / 4 held out against v4's 0.86 / 4, and
    # 0.81 / 2 on every set against 0.93 / 1: the rejection above came from the cut, and v5 stands.)
    # v6: A5 (MIDI 81), the top of the clarion (`a5_probe.py`, `docs/winds/w2.md` 10.2). Its
    # fingering's next resonance (1452 Hz, the 5th of the D4 fingering) stands 1.4 dB over the
    # note's own and sharper (Q 76 against 46), so the note speaks only from gamma 0.46 to about
    # 0.49: at pp it sat on its threshold and grew for 324 ms (the takes' median 68), and at ff the
    # saxophone's tongue push (v18: the reed held shut while the breath builds) lost the note at
    # 0.52 and 0.50, so the render fell back to 0.47 and grew for 278 ms with its attack 10 dB
    # under the steady level. Three changes: the push is dropped (it was the saxophone's fit, never
    # the clarinet's); at the top of the clarion the breath never sits under 0.48 (`top_gamma`,
    # from MIDI 80); and the breath noise (the turbulence and the unlocked breath) falls 8 dB from
    # MIDI 77 to 81 (`top_trim`: A5's floor read 6-9 dB over every take in every band). Bore
    # changes (longer chimneys, smaller holes, the register hole's loss) and the reed's
    # resonance moved the 1452 Hz peak little and slowed the other dynamics; they were not kept.
    "v6": dict(tongue_push=None, top_gamma=(0.48, 80, 81), top_trim=(-8.0, 77, 81)),
}
LATEST = "v4"


def params(version):
    p = dict(BASE)
    for v in VERSIONS:
        p.update(VERSIONS[v])
        if v == version:
            break
    return p


def eq_curve(p, dyn):
    """(fc, dB) of the version's calibration curve for the dynamic's class, or None."""
    if not p.get("cl_eq"):
        return None
    f = HERE / f"modal_clarinet_eq-{p['cl_eq']}.json"
    d = json.loads(f.read_text(encoding="utf-8"))
    db = (d.get("by_class") or {}).get(S.CLASS.get(dyn), d["db"])
    return np.array(d["fc"], float), np.array(db, float)


def post_eq(y, curve):
    """The calibration curve as a linear-phase FIR (it is a level per band, applied after the
    voice: the colour law's slow band gains commute with it to well under 0.1 dB)."""
    from scipy import signal
    if curve is None:
        return y
    n = 4096
    fr = np.arange(n // 2 + 1) * SR / n
    g = np.interp(np.log2(np.maximum(fr, 20.0)), np.log2(curve[0]), curve[1])
    h = np.fft.irfft(10 ** (g / 20), n)
    h = np.roll(h, n // 2) * np.hanning(n)
    return signal.fftconvolve(y, h)[n // 2:n // 2 + len(y)]


def add_breath(y, p, seed):
    """The breath that does not ride the reed's flow (v4): band noise at `air_db` re the note's
    steady RMS, its envelope the note's own (a 30 ms RMS, normalised to its steady median, so
    it starts, holds and dies with the tone). The saxophone's turbulence multiplies the flow
    (`modal_sax.loop`: u (1 + noise)), so all of it is locked to the period; a clarinet's floor
    is less locked (`docs/winds/w2.md` 4.3)."""
    if not p.get("air_db"):
        return y
    from scipy import signal
    y = np.asarray(y, float)
    w = int(0.03 * SR)
    env = np.sqrt(signal.fftconvolve(y ** 2, np.ones(w) / w, mode="same").clip(0))
    a, b = int((S.PRE + 0.3) * SR), int((S.PRE + 0.9) * SR)
    ref = float(np.median(env[a:b])) if b < len(env) else float(np.median(env))
    lo, hi = p.get("air_band", (400.0, 7000.0))
    nz = S.band_noise(len(y), seed + 9, lo, hi, SR)
    return y + 10 ** (p["air_db"] / 20) * ref * np.clip(env / (ref + 1e-12), 0, 1.2) * nz


GAMMA_TRIES = (1.0, 0.97, 1.03, 0.94, 1.06, 0.91, 1.09, 0.88, 1.12, 0.85, 1.15)


def render(midi, dyn="mf", dur=2.5, version=None, tune=True, seed=None, release_s=None, vib=False):
    """(y at 48 kHz, info): `modal_sax.render`'s procedure on the clarinet's voice and this
    file's parameters: the modes scaled until the note is within 0.5 cent on 0.8 s renders, the
    breath moved by GAMMA_TRIES until the note sounds (its fundamental present, periodic, not the
    twelfth: `octave.sounds_throughout` on the whole held note), a varispeed for what is left."""
    import baselines
    version = version or LATEST
    p = params(version)
    if register_of(midi) == 3 and p.get("gamma_clarion"):
        p["gamma"] = dict(p["gamma"], **p["gamma_clarion"])
    if p.get("top_gamma"):          # the breath's floor at the top of the clarion (see v6)
        g_min, m0, m1 = p["top_gamma"]
        fl = g_min * float(np.clip((midi - m0 + 1) / (m1 - m0 + 1), 0.0, 1.0))
        p["gamma"] = {d: max(g, fl) for d, g in p["gamma"].items()}
    if p.get("top_trim"):           # the breath at the top of the clarion (see v6)
        db, m0, m1 = p["top_trim"]
        db = db * float(np.clip((midi - m0) / (m1 - m0), 0.0, 1.0))
        if db:
            p["noise"] = p["noise"] * 10 ** (db / 20)
            if p.get("air_db"):
                p["air_db"] = p["air_db"] + db
    if vib:
        p.update(p.get("vib_params") or {})
    if release_s:
        p["release_s"] = release_s
    seed = S._seed(midi, dyn) if seed is None else seed
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = voice(midi)
    sc0 = f / v.f_mode
    first = None
    res = None
    for gs in (GAMMA_TRIES if tune else (1.0,)):
        if tune:
            def run(q, gs=gs):
                return S.synth(midi, dyn, 0.8, p, q, INST, seed, gs)[0]
            yt, sc, _ = baselines._tuned(run, f, sc0, lambda q, r: q / r, True)
            c, h, f1 = baselines.judge_note(yt, f)
            if not (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0):
                continue
            if not octave.sounds_at(yt, SR, f)[0]:
                continue
        else:
            sc = sc0
        y, inf = S.synth(midi, dyn, dur, p, sc, INST, seed, gs)
        y = add_breath(post_eq(y, eq_curve(p, dyn)), p, seed)
        vc = 0.0
        if tune:
            fm = baselines.pitch_of(y, f)
            if fm:
                vc = 1200 * np.log2(fm / f)
                if abs(vc) >= 0.5:
                    y = baselines.varispeed(y, 2 ** (vc / 1200))
        c, h, f1 = baselines.judge_note(y, f)
        ok = c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0
        ok = ok and octave.sounds_throughout(y, SR, f, S.PRE + dur)[0]
        cur = (y, inf, sc, gs, vc, c, h, f1, ok)
        if first is None:
            first = cur
        if ok or not tune:
            res = cur
            break
    if res is None:
        if first is None:          # nothing even spoke on the short renders: as asked
            y, inf = S.synth(midi, dyn, dur, p, sc0, INST, seed, 1.0)
            y = add_breath(post_eq(y, eq_curve(p, dyn)), p, seed)
            c, h, f1 = baselines.judge_note(y, f)
            first = (y, inf, sc0, 1.0, 0.0, c, h, f1, False)
        res = first
    y, inf, sc, gs, vc, c, h, f1, ok = res
    sounds, f_shs, oe = octave.sounds_throughout(y, SR, f, S.PRE + dur)
    return y, {"version": version, "scale": sc, "vari_cents": vc if abs(vc) >= 0.5 else 0.0,
               "gamma": p["gamma"][dyn] * gs, "ok": bool(ok and sounds), "harmonic_db": h, "fundamental_db": f1,
               "cents": c, "register": v.register, "closed": inf.get("closed"), "sounds_at_note": sounds,
               "shs_f0": f_shs, "odd_even_db": oe}


def probe():
    """Each fingering's impedance peaks (Hz, the ratio to the note, the peak's height in dB re
    Z_c) and where the peaks fade (the lattice's cutoff, read as the first peak under 6 dB)."""
    for midi in (50, 52, 55, 58, 62, 65, 67, 68, 72, 76, 81):
        v = voice(midi)
        fk = v.w / (2 * np.pi)
        fg = np.arange(10.0, 12000.0, 1.0)
        mag = 20 * np.log10(np.abs(v.Zin))
        pk = [(float(x), float(mag[int(x) - 10])) for x in fk[:9]]
        weak = next((x for x, m in pk if m < 6.0 and x > v.f), None)
        print(f"{midi} reg {v.register} open {v.n_open}: note {v.f:.1f}; peaks " +
              " ".join(f"{x:.0f}({x / v.f:.2f},{m:.0f})" for x, m in pk) + f"; under 6 dB from {weak}")
        del fg


def main(argv):
    if argv and argv[0] == "probe":
        probe()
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
