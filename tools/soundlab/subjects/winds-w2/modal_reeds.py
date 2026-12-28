"""The double reeds from their physics, W2's third model (`docs/winds/w2.md` section 11): the
oboe and the bassoon as the saxophone's reed and player (`../winds-sax/modal_sax.py`, used as
they are) on a **narrow cone** that starts at a **staple** (oboe) or a **bocal** (bassoon) and
a reed, with a tone-hole lattice and a bell. Python, offline, deterministic: a research model,
not product code.

**The bore** (`ConeBore`, the clarinet's `Bore` with a cone's profile). From the reed's tip:

- the reed's own channel, a short cylinder (`reed_len`, `reed_r`: a stand-in for the two blades'
  flattened channel, whose shape the model does not have);
- the staple or bocal, a narrow cone (`st_len`, `st_r0` -> `st_r1`);
- the body, a cone from `st_r1` to `r_end`, its length cut so that all holes closed sounds
  `f_low`; the bell's last `bell_len` flaring to `r_bell`.

One tone hole a semitone (the plain fingering, no cross fingerings), each placed by bisection so
that its fingering's first impedance peak sounds its semitone (`modal_clarinet.Bore`'s rule),
of radius `hole_ratio` x the bore's there and chimney `t`. **The formant is not drawn**: the
double reeds' fixed formant (oboe about 1.4 kHz, bassoon about 500 Hz, §2.2) is meant to come
from the lattice's cutoff (small holes on a narrow bore with long chimneys pass the wave out
above it, and radiate it) and from the reed and staple's small volume at the top. Whether it
does is the first thing measured (`probe`: the cutoff, the radiation's maxima).

**The registers.** A cone's resonances stand near 1 : 2 : 3, so the second register is the
octave: the fingering an octave down, a vent (`reg_r`, `reg_t`) opened at `reg_at` of the
sounding length from the top (the oboe's octave keys, the bassoon's flick keys: one fixed share,
a stand-in for the several keys). The oboe's top target (F6) plays the B-flat 4 fingering on its
third resonance with a second vent (`reg3_at`), the half-hole's role.

**The reed** is the saxophone's single-reed loop (Kergomard's dimensionless reed, beating, the
lip's damping): a **stand-in** for the double reed, whose channel adds a flow resistance and a
pressure drop between the blades that the single-reed equation does not have (Almeida, Vergez &
Causse 2007). The modes are normalised to Z_c at the staple's (bocal's) foot, where the body's
cone starts.

    python -I modal_reeds.py probe oboe              # each fingering's peaks, the cutoff, the radiation's maxima
    python -I modal_reeds.py scan oboe 65 [gammas] [key=value ...]   # where the note speaks
    python -I modal_reeds.py render oboe <midi> <dyn> <out.wav> [--version v1]
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SAX = HERE.parent / "winds-sax"
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(SAX))
sys.path.insert(0, str(HERE.parents[1]))
import modal_sax as S  # noqa: E402
import modal_clarinet as MC  # noqa: E402
from soundlab import octave  # noqa: E402

RHO, C = S.RHO, S.C
SR = S.SR

# The geometries: published orders of magnitude (Fletcher & Rossing ch. 15; Nederveen 1998; the
# oboe's staple 47 mm, the bassoon's bocal about 0.3 m), not one measured instrument (M22).
GEO = {
    "oboe": dict(f_low=233.08, reed_len=0.025, reed_r=0.0025, st_len=0.047, st_r0=0.0012, st_r1=0.0022,
                 L=0.60, r_end=0.0085, bell_len=0.07, r_bell=0.019, hole_ratio=0.35, t=0.0045, n_holes=16,
                 reg_r=0.0008, reg_t=0.006, reg_at=0.25, reg3_at=0.16, f_modes=6000.0, reed_v=0.0,
                 registers=((58, 73, 1), (74, 86, 2), (87, 92, 3))),
    "bassoon": dict(f_low=58.27, reed_len=0.05, reed_r=0.004, st_len=0.30, st_r0=0.0025, st_r1=0.0045,
                    L=2.30, r_end=0.020, bell_len=0.10, r_bell=0.021, hole_ratio=0.35, t=0.020, n_holes=20,
                    reg_r=0.0010, reg_t=0.010, reg_at=0.25, reg3_at=0.16, f_modes=3000.0, broad_line=True, reed_v=0.0,
                    registers=((34, 53, 1), (54, 72, 2))),
}


def register_of(inst, midi):
    for a, b, r in GEO[inst]["registers"]:
        if a <= midi <= b:
            return r
    return 1


class ConeBore(MC.Bore):
    """A double reed's bore (see the module's text): `walk`, `hole_z`, `radiation` are the
    saxophone's transfer matrices; the holes are placed by the clarinet's bisection."""

    def __init__(self, geo):
        self.g = dict(geo)
        g = self.g
        self.x0 = 0.0
        self.mp_len = g["reed_len"]
        g["r"] = g["reed_r"]                  # the cylinder `walk` puts at the top: the reed
        g["r_in"] = g["st_r1"]
        self.Zc_in = RHO * C / (np.pi * g["st_r1"] ** 2)
        self.holes = []
        self._geometry()
        self._place_holes()

    def _geometry(self):
        g = self.g
        Ltot = g["st_len"] + g["L"]
        n = max(int(Ltot / 0.004), 10)
        self.dx = Ltot / n
        xs = (np.arange(n) + 0.5) * self.dx
        r = np.where(xs < g["st_len"], g["st_r0"] + (g["st_r1"] - g["st_r0"]) * xs / g["st_len"],
                     g["st_r1"] + (g["r_end"] - g["st_r1"]) * (xs - g["st_len"]) / g["L"])
        fl = xs > Ltot - g["bell_len"]
        if fl.any():
            r0 = r[fl][0]
            u = (xs[fl] - xs[fl][0]) / g["bell_len"]
            r[fl] = r0 * (g["r_bell"] / r0) ** (u ** 2)
        self.x, self.r = xs, r
        self.Ltot = Ltot
        self.i_body = int(np.searchsorted(xs, g["st_len"]))

    def walk(self, f, n_open, register=1):
        """As `modal_sax.Horn.walk`; register 2 opens the vent at `reg_at` of the sounding
        length (from the top of the bore to the first open hole), register 3 also the one at
        `reg3_at`."""
        g = self.g
        Zl = S.rad_impedance(f, self.r[-1]) * RHO * C / (np.pi * self.r[-1] ** 2)
        hole_at = {i: (m, b, a) for m, (i, b, a) in enumerate(self.holes, 1)}
        L_sound = self.holes[n_open - 1][0] if n_open > 0 else len(self.x)
        vents = set()
        if register >= 2:
            vents.add(max(1, int(g["reg_at"] * L_sound)))
        if register >= 3:
            vents.add(max(1, int(g["reg3_at"] * L_sound)))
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
            if i in vents:
                zr = self.hole_z(f, g["reg_r"], self.r[i], True, t=g["reg_t"])
                shunts[i] = (zr, True)
                Z = 1.0 / (1.0 / Z + 1.0 / zr)
            Ztop[i] = Z
        r = g["reed_r"]
        Zc = RHO * C / (np.pi * r * r)
        k = S.wavenumber(f, r)
        tn = np.tan(k * self.mp_len)
        Zin = Zc * (Z + 1j * Zc * tn) / (Zc + 1j * Z * tn)
        if g.get("reed_v"):           # round 4: the reed's equivalent volume (Nederveen), a lumped
            # compliance at the reed's tip in parallel with its channel (§12.1)
            Zin = 1.0 / (1.0 / Zin + 1j * 2 * np.pi * f * g["reed_v"] / (RHO * C * C))
        return Zin, Ztop, shunts

    def radiation(self, f, Zin, Ztop, shunts, dist=1.0):
        """`modal_sax.Horn.radiation`, starting from the reed's channel (the flow into the
        channel: the reed's equivalent volume takes its share of the input flow first)."""
        if self.g.get("reed_v"):
            Zin = 1.0 / (1.0 / Zin - 1j * 2 * np.pi * f * self.g["reed_v"] / (RHO * C * C))
        self.g["r_in"] = self.g["reed_r"]
        try:
            return S.Horn.radiation(self, f, Zin, Ztop, shunts, dist)
        finally:
            self.g["r_in"] = self.g["st_r1"]

    def hole_z(self, f, b, a, is_open, t=None):
        """`modal_sax.Horn.hole_z` with the chimney's visco-thermal loss (the wavenumber of a
        tube of the hole's radius): the bassoon's long chimneys (20 mm) are a quarter wave at
        4.3 kHz, where a lossless closed hole shorts the bore and the radiation's walk blew up."""
        k = S.wavenumber(f, b)
        Zh = RHO * C / (np.pi * b * b)
        t = self.g["t"] if t is None else t
        if is_open:
            te = t + b * (1.40 - 0.58 * (b / a) ** 2)
            k0 = 2 * np.pi * f / C
            return Zh * (1j * k * te + 0.25 * (k0 * b) ** 2) + 1e-9
        return -1j * Zh / np.tan(k * t + 1e-9)

    def note_holes(self, f_target, register):
        f_fing = f_target / register
        m = int(round(12 * math.log2(f_fing / self.g["f_low"])))
        return int(np.clip(m, 0, len(self.holes)))


_BORES = {}


def geo_key(inst, geo=None):
    """The voice cache's instrument key: the instrument's name, or with a version's own geometry
    (`params(...)["geo"]`, round 4) the name and that geometry, so a version's bore never
    changes an earlier version's renders."""
    return inst if not geo else inst + "@" + ",".join(f"{k}={geo[k]:g}" for k in sorted(geo))


def bore(inst, geo=None):
    k = geo_key(inst, geo)
    if k not in _BORES:
        _BORES[k] = ConeBore(dict(GEO[inst], **(geo or {})))
    return _BORES[k]


class Voice(S.Voice):
    """One note's modes and radiation on the instrument's bore."""

    def __init__(self, inst, midi, geo=None):
        h = bore(inst, geo)
        g = h.g
        self.midi, self.inst = midi, inst
        self.f = 440.0 * 2 ** ((midi - 69) / 12)
        self.register = register_of(inst, midi)
        self.horn = h
        fg = np.arange(10.0, 12000.0, 1.0)
        self.n_open = h.note_holes(self.f, self.register)
        Zin, Zt, sh = h.walk(fg, self.n_open, self.register)
        self.Zin = Zin / h.Zc_in
        self.fg = fg
        self.w, self.Q, self.C, self.d, _ = S.modes(fg, self.Zin, g["f_modes"])
        if g.get("broad_line"):           # the clarinet's line above the modes (`modal_clarinet.broad_line`)
            self.w, self.Q, self.C, self.d = MC.broad_line(fg, self.Zin, self.w, self.Q, self.d, g["f_modes"])
        self.w_raw = self.w.copy()
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        fr[0] = 1.0
        Zr, Ztr, shr = h.walk(fr, self.n_open, self.register)
        H = h.radiation(fr, Zr, Ztr, shr)
        H[0] = 0.0
        H = H * np.clip((S.RAD_TOP + 4000.0 - fr) / 4000.0, 0.0, 1.0) ** 2
        ir = np.fft.irfft(H, S.NFIR)
        tail = S.NFIR // 4
        ir[-tail:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(tail) / tail)
        self.ir = ir / np.max(np.abs(ir))
        self.H = H
        # the note's mode: the one nearest the note (its register's)
        self.i_note = int(np.argmin(np.abs(self.w / (2 * np.pi) - self.f)))
        self.f_mode = float(self.w[self.i_note] / (2 * np.pi))

    def voiced(self, h, top=2500.0):
        return self.w.copy()


def voice(inst, midi, geo=None):
    k = (midi, geo_key(inst, geo))
    if k not in S._VOICES:
        S._VOICES[k] = Voice(inst, midi, geo)
    return S._VOICES[k]


# ---- the versions (`docs/winds/w2.md` section 11): each adds one thing to the one before

BASE = dict(S.BASE, gamma={"pp": 0.46, "p": 0.48, "mf": 0.50, "f": 0.53, "ff": 0.56},
            zeta=0.30, wr_hz=3000.0, qr=1.0, voicing=0.0, voice_top=2500.0, octave_check=True)
REED = {"oboe": dict(), "bassoon": dict()}
VERSIONS = {
    # v1: the physics alone, played with a ramp in and out, no noise
    "v1": dict(release="ramp", t_release=0.05),
    # v2: the shared player: the saxophone's (round 4) as the clarinet's v6 left it (no tongue
    # push), with the clarinet's unlocked breath and onset glide (its v3-v4 values)
    "v2": dict(MC.SAX_PLAYER, tongue_push=None, noise=0.005, air_db=-42.0, air_band=(400.0, 7000.0),
               glide_cents=15.0, glide_ms=30.0),
    # v3 on: the fits, per instrument (`VERSIONS_INST`)
    "v3": dict(), "v4": dict(), "v5": dict(), "v6": dict(),
    # round 4 (§12): v7 on, per instrument too
    "v7": dict(), "v8": dict(), "v9": dict(), "v10": dict(), "v11": dict(), "v12": dict(),
}
# round 4 (§12): oboe v9 (v10 and v11 measured and set aside), bassoon v10 (v9, v11, v12 set aside)
LATEST = {"oboe": "v9", "bassoon": "v10"}


def params(inst, version):
    p = dict(BASE)
    p.update(REED[inst])
    for v in VERSIONS:
        p.update(VERSIONS[v])
        p.update((VERSIONS_INST.get(inst) or {}).get(v, {}))
        if v == version:
            break
    return p


# per-instrument additions to a version (the fits differ by instrument)
VERSIONS_INST = {
    "oboe": {
        # v3, the reed fitted (§11.3): the blades close from their edges in, so the channel
        # shuts progressively (`lay` 0.2: the saxophone's curved-lay softplus, a stand-in for the
        # two blades), and the reed's resonance at 2.2 kHz (was 3; chosen by the formant reading
        # among 1.5, 2.2 and 3 kHz, not measured: 1.5 kHz broke G5-C6, whose second partial
        # sits on it). v2 put its strongest partial at 3.1 kHz, h6-h10 20-35 dB over the takes.
        "v3": dict(wr_hz=2200.0, lay=0.2),
        # v4, the breath and the colour's law from v2's signed medians (every set): the noise
        # locked to the period +0.23 of the floor, the floor at 2-8 kHz +8.8 dB and against the
        # partials +5.3 dB -> the flow's turbulence 0.005 -> 0.002 (-8 dB) and the unlocked
        # breath -42 -> -46 dB; the level's flutter 10-30 Hz +12 dB and the shimmer +0.06 -> the
        # opening's wander halved (fluct_zeta 0.06 -> 0.03); the slope's change pp to ff 0.8 dB
        # an octave against the takes' 3.4 -> the dynamic's tilt spread +-1.3 around mf.
        "v4": dict(noise=0.002, air_db=-46.0, fluct_zeta=0.03,
                   tilt={"pp": -1.3, "p": -0.7, "mf": 0.0, "f": 0.6, "ff": 1.3}),
        # v5, the formant's stand-in: the excitation's calibration per dynamic class
        # (`deep_w2.py calibrate-ex --per-class`, the clarinet's v5 method) on TinySOL and
        # Good-sounds, **Iowa held out**. Labelled: it is what the bore and the reed did not give.
        "v5": dict(reed_eq="v5"),
        # v6, the air for the listener (§11.4): v5 failed AIR in most sounding cells by 3-7 dB
        # over every take (the oboe's takes are clean: their floor -50 to -66 dB re the note)
        # and read the noise against the partials 1.8 and at 2-8 kHz 1.6 over: the unlocked
        # breath -46 -> -54 dB, the flow's turbulence 0.002 -> 0.001.
        "v6": dict(noise=0.001, air_db=-54.0),
        # v7 (round 4, §12.1), **the formant from the reed and the staple**, the stand-in curve
        # taken out: the reed's channel at its real width (radius 1.25 mm: the blades' slit,
        # about 5 mm2, was a 2.5 mm cylinder whose quarter wave stood at 3.4 kHz in every
        # fingering) and the reed's compliance as a lumped volume at its tip (Nederveen's
        # equivalent volume, 0.1 cm3). That volume against the channel's and the staple's
        # inertance raises the input impedance's peaks at 0.8-1.6 kHz by 5-15 dB: read on four
        # volumes (0.1, 0.15, 0.2, 0.37 cm3) by the strongest partial and the centroid at mf,
        # 0.1 gave the takes' formant (strongest partial median 1.57 kHz, takes 1.39-1.64), and
        # C4 at mf and F6 sound for the first time. A chosen value, not a measured reed.
        "v7": dict(geo={"reed_r": 0.00125, "reed_v": 0.1e-6}, reed_eq=None),
        # v8, v4's dynamic tilt taken out (a stand-in no longer needed): v7's slope change pp
        # to ff read 6.1 dB an octave against the takes' 3.4 (ratio 2.87 held out): the reed and
        # staple now change the colour with the level by themselves, and the tilt doubled it.
        "v8": dict(tilt={"pp": 0.0, "p": 0.0, "mf": 0.0, "f": 0.0, "ff": 0.0}),
        # v9, the lip's wander on the reed made slow (under 3 Hz, as the breath's and the
        # pitch's already were): v7's pitch flutter at 8-20 Hz read 0.7 cent rms over the takes
        # (ratio 4.5 held out); at G5 mf it was 1.12 cents with the lip's wander and 0.21
        # without, because the opening now sets the pitch more (the peaks the reed and staple
        # raise are not harmonic: 1 : 2.07 : 3.14).
        "v9": dict(fluct_lp_on=("gamma", "zeta", "cents")),
        # v10, the breath in the reed's channel back up: v9 read the noise against the partials
        # 6.7 dB under Iowa's takes (ratio 2.4 held out), its jitter 0.07 % and its shimmer 0.02
        # dB under, the locked share 0.07 under (v6 had taken the turbulence down for the
        # listener's AIR on the old reed); the turbulence riding the flow 0.001 -> 0.002 (+6 dB;
        # probed at D5 mf and G5 pp: 0.003 put the noise at Iowa's)
        "v10": dict(noise=0.002),
        # v11 (on v9: v10 is rejected, held out 1.19 -> 1.32 and the listener's AIR failures
        # 9 -> 26; its turbulence goes back to v9's 0.001): the pitch's 8-20 Hz flutter, v9's
        # largest held-out ratio (4.2): 0.20 cent rms against 0.27 (TinySOL), 0.30 (Iowa), 0.44
        # (Good-sounds) -> flutter_cents 0.25 -> 0.45 (a stand-in: the player's fast wander)
        "v11": dict(noise=0.001, flutter_cents=0.45),
    },
    "bassoon": {
        # v3, the breath and the colour from v2's signed medians (every set; two sets only):
        # the floor at 2-8 kHz +12.1 dB while the noise against the partials was near (ratio
        # 1.2) and the locked share 0.09 under -> the unlocked breath's band 0.4-7 -> 0.2-2.5 kHz
        # and -42 -> -44 dB; the harmonic slope +3.3 dB an octave and its change pp to ff 0.25
        # against 2.4 -> the dynamic's tilt -3.3 at mf, spread +-1.1; the level's flutter
        # (8-20 Hz +0.10 dB rms, 10-30 Hz +6.9 dB) -> fluct_zeta 0.06 -> 0.03.
        "v3": dict(air_db=-44.0, air_band=(200.0, 2500.0), fluct_zeta=0.03,
                   tilt={"pp": -4.4, "p": -3.9, "mf": -3.3, "f": -2.7, "ff": -2.2}),
        # v4, the formant's stand-in: the excitation's calibration per dynamic class on TinySOL
        # alone (**Iowa held out**: one calibration set, so its column is the only test).
        "v4": dict(reed_eq="v4"),
        # v5, the air and the grain for the listener (§11.4): v4 failed AIR at 2-4 kHz in 12 of
        # 21 cells by 1-4 dB over the takes' 95th percentile (the turbulence riding the flow:
        # the unlocked breath stops at 2.5 kHz) and GRAIN (the level's movement 2.4-2.5 times
        # the takes') in three -> the turbulence 0.005 -> 0.0025, fluct_zeta 0.03 -> 0.015.
        "v5": dict(noise=0.0025, fluct_zeta=0.015),
        # v6 (round 4, §12.2), the breath made in the reed's channel: v5's floor was 0.23 less
        # locked to the period than the takes' (0.02 against 0.20-0.31: ratio 2.9 held out) and
        # 5 dB over them at 2-8 kHz; the unlocked breath (band noise added after the model) taken
        # out and the turbulence riding the flow doubled (0.0025 -> 0.005), which keeps the noise
        # against the partials (probed at B-flat 2 and G3 mf: -42 dB; takes -40 to -44).
        "v6": dict(noise=0.005, air_db=0.0),
        # v7, the tongued start: v6's partials 2-5 reached -20 dB 12-21 ms after the fundamental
        # (takes 3-9 ms; ratio 3.4 held out): the tongue holds the reed shut while the pressure
        # builds behind it and lets go (`tongue_push`, the saxophone's v18), at every dynamic.
        "v7": dict(tongue_push={"pp": 2.0, "p": 2.0, "mf": 2.0, "f": 2.0, "ff": 2.0}),
        # v8, the player's motion fitted to the bassoon's takes (a stand-in, as the saxophone's
        # and the clarinet's: the pink wanders' sizes, not their cause). v7 against Iowa's medians:
        # the pitch's 8-20 Hz flutter 0.28 cent rms (takes 0.63), its 0.5-2 Hz wander's power
        # 2.5 dB under, the level's 3-8 Hz flutter 0.10 dB rms (takes 0.23) -> flutter_cents
        # 0.25 -> 0.55, fluct_cents 1.2 -> 1.6, the lip's wander on the reed 0.015 -> 0.035.
        "v8": dict(flutter_cents=0.55, fluct_cents=1.6, fluct_zeta=0.035),
        # v9, the dynamic's tilt spread taken out (v3's +-1.1 dB an octave around mf): v8's
        # centroid rose 0.26 octave from pp to ff against Iowa's 0.12 (ratio 2.2 held out); the
        # per-class calibration (v4) already carries TinySOL's colour per dynamic.
        "v9": dict(tilt={"pp": -3.3, "p": -3.3, "mf": -3.3, "f": -3.3, "ff": -3.3}),
        # v10 (on v8: v9 is rejected, held out 1.38 -> 1.56: without the spread the slope's
        # change pp to ff fell to a third of Iowa's, ratio 0.93 -> 2.72; its tilt goes back to
        # v3's): the lip's wander on the reed made slow (under 3 Hz), as the oboe's v9. v8's
        # larger wander put the level's 8-20 Hz flutter at ratio 2.8 (0.72 at v7) and the
        # listener's GRAIN in four cells, and the floor's locked share fell (its sidebands).
        "v10": dict(tilt={"pp": -4.4, "p": -3.9, "mf": -3.3, "f": -2.7, "ff": -2.2}, fluct_lp_on=("gamma", "zeta", "cents")),
        # v11, the formant from the reed and the bocal, the stand-in curve (v4) taken out (the
        # oboe's v7 on the bassoon): the reed's channel at 2.5 mm (was a 4 mm cylinder of
        # 2.5 cm3) and its equivalent volume 0.5 cm3 at the tip. Read at mf on F2, B-flat 2, G3
        # and C4 without any tilt: the centroid 425 / 482 / 391 / 539 Hz (the plain bore's 256 /
        # 385 / 341 / 675; takes 500-550 at B-flat 2 and G3), chosen among channels of 2.2,
        # 2.5, 3, 3.5 mm and volumes of 0.3-1.0 cm3 (2.2 mm with 1 cm3 did not sound).
        "v11": dict(geo={"reed_r": 0.0025, "reed_v": 0.5e-6}, reed_eq=None),
        # v12, the mean of v3's tilt taken out (-3.3 dB an octave at mf, the spread kept): it
        # darkened the bore's too-bright fundamental region that the curve and v11's reed now
        # handle; the centroids above were read without it
        "v12": dict(tilt={"pp": -1.1, "p": -0.6, "mf": 0.0, "f": 0.6, "ff": 1.1}),
    },
}


def eq_curve(inst, p, dyn):
    """(fc, dB) of the version's calibration curve (`reed_eq`: `modal_reeds_eq-<inst>-<v>.json`,
    written by `deep_w2.py calibrate-ex`) for the dynamic's class, or None. A **stand-in** for
    what the bore and the reed do not give (the fixed formant first): it is a level per third of
    an octave, fitted on the calibration sets, never on the held-out one."""
    if not p.get("reed_eq"):
        return None
    d = json.loads((HERE / f"modal_reeds_eq-{inst}-{p['reed_eq']}.json").read_text(encoding="utf-8"))
    db = (d.get("by_class") or {}).get(S.CLASS.get(dyn), d["db"])
    return np.array(d["fc"], float), np.array(db, float)


def render(inst, midi, dyn="mf", dur=2.5, version=None, tune=True, seed=None, release_s=None, **over):
    """(y, info): `modal_clarinet.render`'s procedure on the instrument's voice: the modes scaled
    until the note is within 0.5 cent (0.8 s renders), the breath moved by GAMMA_TRIES until the
    note sounds its fundamental throughout, a varispeed for what is left."""
    import baselines
    version = version or LATEST[inst]
    p = params(inst, version)
    p.update(over)
    if release_s:
        p["release_s"] = release_s
    seed = S._seed(midi, dyn) if seed is None else seed
    f = 440.0 * 2 ** ((midi - 69) / 12)
    geo = p.get("geo")
    v = voice(inst, midi, geo)
    inst_v, inst = inst, geo_key(inst, geo)      # the synth's voice key; `inst_v` the name
    sc0 = f / v.f_mode
    first = res = None
    for gs in (MC.GAMMA_TRIES if tune else (1.0,)):
        if tune:
            def run(q, gs=gs):
                return S.synth(midi, dyn, 0.8, p, q, inst, seed, gs)[0]
            yt, sc, _ = baselines._tuned(run, f, sc0, lambda q, r: q / r, True)
            c, h, f1 = baselines.judge_note(yt, f)
            if not (c is not None and abs(c) < 3.0 and h > -3.0 and f1 > -30.0):
                continue
            if not octave.sounds_at(yt, SR, f)[0]:
                continue
        else:
            sc = sc0
        y, inf = S.synth(midi, dyn, dur, p, sc, inst, seed, gs)
        y = MC.add_breath(MC.post_eq(y, eq_curve(inst_v, p, dyn)), p, seed)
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
        first = first or cur
        if ok or not tune:
            res = cur
            break
    if res is None:
        if first is None:
            y, inf = S.synth(midi, dyn, dur, p, sc0, inst, seed, 1.0)
            y = MC.add_breath(y, p, seed)
            c, h, f1 = baselines.judge_note(y, f)
            first = (y, inf, sc0, 1.0, 0.0, c, h, f1, False)
        res = first
    y, inf, sc, gs, vc, c, h, f1, ok = res
    sounds, f_shs, oe = octave.sounds_throughout(y, SR, f, S.PRE + dur)
    return y, {"version": version, "scale": sc, "vari_cents": vc if abs(vc) >= 0.5 else 0.0,
               "gamma": p["gamma"][dyn] * gs, "ok": bool(ok and sounds), "harmonic_db": h, "fundamental_db": f1,
               "cents": c, "register": v.register, "closed": inf.get("closed"), "sounds_at_note": sounds,
               "shs_f0": f_shs, "odd_even_db": oe}


def probe(inst):
    """Each target's fingering: its impedance peaks (Hz, ratio to the note, dB re Z_c), where the
    peaks fade (the first above the note under 6 dB: the lattice's cutoff, roughly), and the
    radiation's maxima (|H| smoothed over a third of an octave, 300 Hz to 6 kHz)."""
    import w2common as W
    h = bore(inst)
    print(f"{inst}: body {h.g['L']:.3f} m + staple {h.g['st_len']} m; holes (m from top, radius mm): " +
          " ".join(f"{h.x[i]:.3f}/{b * 1e3:.1f}" for i, b, _ in h.holes))
    for midi in W.INSTRUMENTS[inst]["targets"]:
        v = voice(inst, midi)
        fk = v.w / (2 * np.pi)
        mag = 20 * np.log10(np.abs(v.Zin))
        pk = [(float(x), float(mag[int(x) - 10])) for x in fk[:9]]
        weak = next((x for x, m in pk if m < 6.0 and x > v.f * 1.5), None)
        fr = np.arange(S.NFIR // 2 + 1) * SR / S.NFIR
        Hd = 20 * np.log10(np.abs(v.H) + 1e-12)
        sm = np.array([np.mean(Hd[(fr > f0 * 2 ** -(1 / 6)) & (fr < f0 * 2 ** (1 / 6))]) for f0 in fr[1:]] if False else [])
        cen = 300 * 2 ** (np.arange(0, 4.33, 1 / 12))
        sm = np.array([np.mean(Hd[(fr > c0 * 2 ** -(1 / 6)) & (fr < c0 * 2 ** (1 / 6))]) for c0 in cen])
        from scipy.signal import find_peaks
        pks, pr = find_peaks(sm, prominence=1.0)
        mx = sorted(zip(pr["prominences"], cen[pks]), reverse=True)[:3]
        print(f"{midi} reg {v.register} open {v.n_open}: note {v.f:.1f}; peaks " +
              " ".join(f"{x:.0f}({x / v.f:.2f},{m:.0f})" for x, m in pk) + f"; fade from {weak}; radiation maxima " +
              ", ".join(f"{c0:.0f} Hz ({p_:.1f} dB)" for p_, c0 in mx) + f"; |H| peak at {cen[np.argmax(sm)]:.0f} Hz")


def scan(inst, midi, gammas, dur=0.8, **over):
    """Where the note speaks: short renders without tuning at each gamma; what it plays."""
    import baselines
    f = 440.0 * 2 ** ((midi - 69) / 12)
    v = voice(inst, midi)
    for g in gammas:
        p = params(inst, "v1")
        p.update(over)
        p["gamma"] = {d: g for d in p["gamma"]}
        y, inf = S.synth(midi, "mf", dur, p, f / v.f_mode, inst, 1, 1.0)
        c, hh, f1 = baselines.judge_note(y, f)
        ok, f0, oe = octave.sounds_at(y, SR, f)
        rms = float(np.sqrt(np.mean(y[int(0.5 * SR):] ** 2)))
        print(f"  {inst} {midi} gamma {g:.2f}: cents {c if c is None else round(c, 1)} harmonic {hh:.1f} f1 {f1:.1f} "
              f"sounds {ok} shs {f0:.1f} closed {inf['closed']:.2f} rms {rms:.3g}", flush=True)


def formant(inst, version=None, dyn="mf", midis=None, tune=True, **over):
    """The fixed formant, read as §2.2 reads the takes (`signature.harm_levels` / `spectral` on
    the steady part): per target, the strongest partial from h2 up (Hz, its number), the
    harmonic slope and the centroid; then the median over the targets."""
    import signature
    import w2common as W
    geo = {k: v for k, v in over.items() if k in GEO[inst]}
    over = {k: v for k, v in over.items() if k not in GEO[inst]}
    if geo:                         # a geometry variant: the bore and its voices built again
        GEO[inst] = dict(GEO[inst], **geo)
        _BORES.pop(inst, None)
        for k in [k for k in S._VOICES if k[1] == inst]:
            S._VOICES.pop(k)
    rows = []
    for midi in midis or W.INSTRUMENTS[inst]["targets"]:
        y, info = render(inst, midi, dyn, 1.4, version=version, tune=tune, **over)
        f0 = 440.0 * 2 ** ((midi - 69) / 12)
        sp = signature.spectral(signature.harm_levels(np.asarray(y, float), SR, f0, S.PRE + 0.5, S.PRE + 1.3), f0)
        rows.append((midi, sp["peak_hz"], sp["peak_k"], sp["slope"], sp["centroid"], info["ok"], info["gamma"]))
        print(f"  {inst} {midi} {dyn}: strongest >= h2 {sp['peak_hz']:6.0f} Hz (h{sp['peak_k']})  slope {sp['slope']:5.1f} dB/oct  "
              f"centroid {sp['centroid']:6.0f} Hz  ok {info['ok']} gamma {info['gamma']:.3f}", flush=True)
    r = np.array([x[1:5] for x in rows], float)
    print(f"  median: strongest {np.median(r[:, 0]):.0f} Hz [{np.percentile(r[:, 0], 25):.0f}-{np.percentile(r[:, 0], 75):.0f}], "
          f"number h{r[0, 1]:.0f} at the bottom / h{r[-1, 1]:.0f} at the top, slope {np.median(r[:, 2]):.1f}, centroid {np.median(r[:, 3]):.0f}")


def main(argv):
    if argv and argv[0] == "formant":
        ver = argv[argv.index("--version") + 1] if "--version" in argv else None
        over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv[2:] if "=" in a and not a.startswith("midis=")}
        midis = next(([int(u) for u in a[6:].split(",")] for a in argv if a.startswith("midis=")), None)
        formant(argv[1], ver, midis=midis, tune="--fast" not in argv, **over)
        return 0
    if argv and argv[0] == "probe":
        probe(argv[1])
        return 0
    if argv and argv[0] == "scan":
        gs = [float(u) for u in argv[3].split(",")] if len(argv) > 3 and "=" not in argv[3] else [0.40, 0.45, 0.50, 0.55, 0.60, 0.70]
        over = {a.split("=")[0]: float(a.split("=")[1]) for a in argv[3:] if "=" in a}
        scan(argv[1], int(argv[2]), gs, **over)
        return 0
    if argv and argv[0] == "render":
        from soundlab import audio
        ver = argv[argv.index("--version") + 1] if "--version" in argv else None
        y, info = render(argv[1], int(argv[2]), argv[3], version=ver)
        audio.write(argv[4], (0.5 * y / np.max(np.abs(y)))[:, None], SR)
        print(info)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
