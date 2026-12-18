"""Scavone's "cyclone" saxophone (ICMC 2002; MUMT 618 week 10, as winds-design.md §2.1 describes
it), written for Cantus's winds W0 as the second baseline — a reference for the judge, not
product code. Cantus's own code (GPL tools); no third-party source was copied.

**The bore.** A truncated cone of length L whose missing tip is x0 long. The tip's volume is
put back as a cylinder of the same radius and length x0 / 3 (the "cyclone": the mouthpiece's
volume where the apex would be). The frustum is the planar waveguide of a cylinder of length
L with a shunt inertance M = rho x0 / S at its small end: a frustum's input admittance with an
open far end is (S / j rho c)(cot kL + 1 / (k x0)) [the standard truncated-cone formula,
cot(theta) = 1 / (k x0)], exactly a cylinder's in parallel with that inertance. So:

    reed | cylinder x0/3 | junction (shunt inertance) | cylinder L (the cone) | open end

**The junction.** Pressure waves on equal-area lines meeting a shunt inertance: the junction
pressure is H(s) (p1+ + p2-) with H(s) = 2 s tau / (1 + 2 s tau), tau = x0 / c — a first-order
high-pass — and each outgoing wave is the junction pressure less the incoming one. H is made
discrete by the bilinear transform, which keeps it passive, so the loop cannot gain energy
there (the "conical-bore instability" of a decreasing taper does not arise: there is one
junction, of growing taper).

**The reed** is STK's clarinet reed table (Smith's memoryless reed: offset 0.7, slope -0.3,
clipped to [-1, 1]); **the open end** reflects -0.95 times a one-pole low-pass at the tone-hole lattice's cutoff
(6 f0 clamped to 600-1500 Hz by default: UNSW measures about 800 Hz on a tenor and 1.3 kHz
on a soprano; a fixed 1 kHz let the low notes jump two octaves at mf) — with STK's
two-point average there instead, every note sounded on a mode 2.5-7 times too high, the
truncated cone's weak low resonances losing to the upper ones;
**the sound** is the wave transmitted at the open end. The breath is STK's: an envelope with
20 % multiplicative noise and an optional vibrato.

**What it took to make it play (measured, `baselines.py` searches it per note).** The bore's
input impedance, computed from these same waveguide equations, has its peaks on a harmonic
series (0.98, 1.95, 2.94 f at beta = 0.11: the model is right), but the first peak stands
only 11 dB over the mouthpiece's Z0 (reflectance 0.57) against a cylinder's 32 dB: the cone's
weak lowest mode. STK's reed table cannot make the loop gain exceed one there, and the bore
stayed silent at every pressure without breath noise (what sounded was noise filtered by the
bore). The first peak's height grows with k x0 = pi beta: at beta = 0.3 it is 26.7 dB (0.91).
So the baseline runs at beta 0.3 (0.4 or 0.2 when a note will not speak) with the tone-hole
cutoff at 6, 4, 3, 2.5, 2 or 1.5 f0 (300 Hz to 0.3 sr) — the first setting whose tuned note
sounds its fundamental with a harmonic spectrum. A tenor's real beta is nearer 0.1: this is a
baseline that plays, not a fitted tenor. **What it sounds like:** a grid over beta 0.3-0.5,
pressure 0.9-1.3 and cutoff 1.5-6 f0 (at 58 and 72) found three regimes only — the octave
(fundamental under -45 dB), a near-sine (fundamental over -0.2 dB of the energy) and noise; most
notes pass as the near-sine (beta 0.4). It is the "plainly a model" anchor of the ladder, not a
saxophone timbre; a reed with a real stiffness and a bore of a tenor's beta are W1's. The playing frequency of a complete cone is c / (2 (L + x0)); the truncation, the
junction and the reed move it, so the length is then tuned until the note sounds at the
asked pitch.
"""
import math

import numpy as np

C = 343.0


class Cyclone:
    def __init__(self, f, sr=48000, beta=0.3, seed=1, length_scale=1.0, cutoff=None):
        self.sr = float(sr)
        Ltot = C / (2.0 * f) * length_scale
        x0 = beta * Ltot
        self.dA = (x0 / 3.0) / C * self.sr          # the input cylinder, samples one way
        self.dB = (Ltot - x0) / C * self.sr          # the frustum's planar equivalent
        tau = x0 / C
        self.a = 4.0 * tau * self.sr                 # bilinear: 2 tau * (2 / T)
        self.rng = np.random.default_rng(seed)
        # the open end's reflection: a one-pole low-pass at the tone-hole cutoff (UNSW: about
        # 800 Hz on a tenor, 1.3 kHz on a soprano): above it the wave leaves the horn
        cutoff = cutoff or min(1500.0, max(600.0, 6.0 * f))
        self.lp = math.exp(-2 * math.pi * cutoff / self.sr)
        self.noise_gain, self.vibrato_gain, self.vib_freq = 0.2, 0.0, 5.5
        self.offset, self.slope = 0.7, -0.3          # STK Clarinet's reed table
        self.bell_gain = 0.95

    def render(self, n, pm, attack_s=0.03, release_s=0.05, hold=None):
        """n samples blowing at mouth pressure pm (0.6-1.0), a linear attack and release."""
        sr = self.sr
        hold = n - int(0.25 * sr) if hold is None else hold
        nz = self.rng.uniform(-1.0, 1.0, n)
        # the delay lines: integer ring buffers read with linear interpolation
        dA, dB = self.dA, self.dB
        size = int(max(dA, dB)) + 4
        Ar, Al, Br, Bl = [0.0] * size, [0.0] * size, [0.0] * size, [0.0] * size
        iA, fA = int(dA), dA - int(dA)
        iB, fB = int(dB), dB - int(dB)
        a = self.a
        g1, g2 = a / (1.0 + a), (1.0 - a) / (1.0 + a)
        s_prev = y_prev = 0.0
        lp = self.lp
        bell_prev = 0.0
        out = np.empty(n)
        w = 2 * math.pi * self.vib_freq / sr
        up, down = max(int(attack_s * sr), 1), max(int(release_s * sr), 1)
        w_ptr = 0
        for i in range(n):
            env = pm * (i / up if i < up else (1.0 if i < hold else max(0.0, 1.0 - (i - hold) / down)))
            breath = env * (1.0 + self.noise_gain * nz[i])
            if self.vibrato_gain:
                breath *= 1.0 + self.vibrato_gain * math.sin(w * i)
            # read every line's output (written dX samples ago)
            k0 = (w_ptr - iA) % size
            k1 = (w_ptr - iA - 1) % size
            at_reed = Al[k0] * (1 - fA) + Al[k1] * fA        # left-going, arrived at the reed
            at_junc = Ar[k0] * (1 - fA) + Ar[k1] * fA        # right-going, arrived at the junction
            k0 = (w_ptr - iB) % size
            k1 = (w_ptr - iB - 1) % size
            at_bell = Br[k0] * (1 - fB) + Br[k1] * fB
            back = Bl[k0] * (1 - fB) + Bl[k1] * fB           # left-going, arrived at the junction
            # the reed (STK's clarinet: pressureDiff = reflected - breath)
            pd = at_reed - breath
            r = self.offset + self.slope * pd
            r = 1.0 if r > 1.0 else (-1.0 if r < -1.0 else r)
            to_bore = breath + pd * r
            # the junction: pj = H (p1+ + p2-), H(z) = a (1 - z^-1) / ((1 + a) + (1 - a) z^-1)
            s = at_junc + back
            pj = g1 * (s - s_prev) - g2 * y_prev
            s_prev, y_prev = s, pj
            # the open end: reflection -0.95 x one-pole low-pass (the tone-hole cutoff); the
            # transmitted wave is heard
            bell_prev = (1.0 - lp) * at_bell + lp * bell_prev
            refl = -self.bell_gain * bell_prev
            out[i] = at_bell + refl
            Ar[w_ptr] = to_bore
            Al[w_ptr] = pj - at_junc
            Br[w_ptr] = pj - back
            Bl[w_ptr] = refl
            w_ptr += 1
            if w_ptr == size:
                w_ptr = 0
        return out
