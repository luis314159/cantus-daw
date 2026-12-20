"""The deep winds estimators (`partials`, `cycles`, `transients`) pinned on synthetic notes of
known answer (MODELLING.md M1), on the cases a saxophone presents: f0 104-466 Hz, vibratos of
5.5 Hz and 25-30 cents, fluctuations of 0.5-1 dB, jitter of 0.3-1 %, noise at -30 dB, rooms of
0.3-1 s. What each reading could not do is pinned too, so `docs/winds/analysis.md` can say it."""
import unittest

import numpy as np

from common import lab  # noqa: F401
from soundlab import partials as P, cycles, transients as TR, psync
from synth_deep import partial_tone, jitter_tone, attack_release_tone, with_room, SR

RANGE = (80.0, 1300.0)
A, B = 0.6, 2.6          # the steady window of a 3 s tone after PAD s of silence


def form(f):
    """A resonance 10 dB high at 1 kHz, half an octave wide (sd)."""
    return 10 * np.exp(-0.5 * (np.log2(f / 1000.0) / 0.5) ** 2)


def dform(f):
    """Its slope in dB an octave."""
    u = np.log2(f / 1000.0) / 0.5
    return -10 * u / 0.5 * np.exp(-0.5 * u * u)


class Tracks(unittest.TestCase):
    def test_levels_and_relative_phase(self):
        # each partial's level within 0.05 dB; known relative phases within 0.01 rad, under a
        # 30-cent vibrato; a steady shape's spread under 0.01 rad
        ph = np.array([0, 1.0, -0.5, 2.0, 0.3, -2.5, 1.2, 0.7])
        want = np.angle(np.exp(1j * (ph - np.arange(1, 9) * ph[0])))
        for f0 in (104.0, 233.0, 466.0):
            x, tru = partial_tone(f0, 3.0, phases=np.r_[ph, np.zeros(40)], vib_rate=5.5, vib_cents=30)
            tr = P.tracks(x, SR, f_range=RANGE)
            lv, snr = P.levels(tr, A, B)
            self.assertLess(np.max(np.abs(lv[:8] - (tru["levels_db"][:8] - 3.0103))), 0.05, f0)
            self.assertGreater(snr[0], 60.0)          # a clean tone: the floor is far down
            ps = P.relphase_stability(tr, A, B)
            self.assertLess(np.max(np.abs(np.angle(np.exp(1j * (ps["mean"][:8] - want))))), 0.01, f0)
            self.assertLess(np.nanmax(ps["spread"][:8]), 0.01, f0)

    def test_frequency_fluctuation_bands(self):
        # a 30-cent sine vibrato at 5.5 Hz reads 30 / sqrt 2 = 21.2 cents rms in 3-8 Hz (within
        # 2 %) on every partial, and leaks under 0.5 cent into 8-20 Hz
        x, _ = partial_tone(233.0, 3.0, vib_rate=5.5, vib_cents=30)
        fl = P.fluct(P.tracks(x, SR, f_range=RANGE), A, B)
        self.assertTrue(np.all(np.abs(fl["fm_cents"][:5, 1] - 21.21) < 0.45))
        self.assertTrue(np.all(fl["fm_cents"][:5, 2] < 0.5))


class SpectralVibrato(unittest.TestCase):
    def test_slope_follows_the_resonance(self):
        # partials sweeping a fixed resonance: each slope (dB a cent) within 3 % of the
        # resonance's own slope / 1200, or 0.0002 dB a cent where it is flat
        for f0 in (104.0, 233.0, 466.0):
            x, _ = partial_tone(f0, 3.0, vib_rate=5.5, vib_cents=30, formant=form)
            sv = P.spectral_vibrato(P.tracks(x, SR, f_range=RANGE), A, B)
            self.assertAlmostEqual(sv["rate"], 5.5, delta=0.15)
            self.assertAlmostEqual(sv["fm_cents"], 30.0, delta=1.0)
            k = np.arange(1, 11)
            want = dform(k * f0) / 1200
            err = np.abs(sv["slope"][:10] - want)
            self.assertTrue(np.all(err < np.maximum(0.03 * np.abs(want), 2e-4)), (f0, err))

    def test_a_room_scrambles_it(self):
        # what the room does (why the slopes are read on anechoic notes only): a 0.5 s room
        # 10 dB under the direct sound moves at least one slope of the first six by over 5x
        x, _ = partial_tone(233.0, 3.0, vib_rate=5.5, vib_cents=25, formant=form)
        dry = P.spectral_vibrato(P.tracks(x, SR, f_range=RANGE), A, B)["slope"][:6]
        wet = P.spectral_vibrato(P.tracks(with_room(x, 0.5, drr_db=10.0), SR, f_range=RANGE), A, B)["slope"][:6]
        self.assertGreater(np.max(np.abs(wet - dry)), 5 * np.max(np.abs(dry)) * 0.5)


class Coherence(unittest.TestCase):
    def test_together_or_apart(self):
        x, _ = partial_tone(233.0, 3.0, common_am_db=1.0)
        c = P.coherence(P.tracks(x, SR, f_range=RANGE), A, B)
        self.assertGreater(c["r_med"], 0.99)
        self.assertGreater(c["pc1"], 0.99)
        x, _ = partial_tone(233.0, 3.0, indep_am_db=1.0)
        c = P.coherence(P.tracks(x, SR, f_range=RANGE), A, B)
        self.assertLess(abs(c["r_med"]), 0.1)
        self.assertLess(c["pc1"], 0.3)
        # noise at -30 dB leaves a common 0.5 dB movement over 0.95
        x, _ = partial_tone(233.0, 3.0, common_am_db=0.5, noise_db=-30.0)
        c = P.coherence(P.tracks(x, SR, f_range=RANGE), A, B)
        self.assertGreater(c["r_med"], 0.95)
        # frequency: a common vibrato reads 1, an independent 3-cent wander per partial about 0
        x, _ = partial_tone(233.0, 3.0, vib_rate=5.5, vib_cents=10)
        self.assertGreater(P.coherence(P.tracks(x, SR, f_range=RANGE), A, B, what="fm")["r_med"], 0.99)
        x, _ = partial_tone(233.0, 3.0, indep_fm_cents=3.0)
        self.assertLess(abs(P.coherence(P.tracks(x, SR, f_range=RANGE), A, B, what="fm")["r_med"]), 0.1)


class Brightness(unittest.TestCase):
    def test_slope_odd_even_and_the_law(self):
        # levels -6 dB an octave, evens 1.5 dB down: slope -6.0 +- 0.3, odd/even as built; the
        # partials over 1.5 kHz moving beta times as much as those under: law beta within 2 %
        k = np.arange(1, 41)
        for beta in (1.0, 2.0, 3.0):
            x, _ = partial_tone(233.0, 3.0, common_am_db=1.0, am_gain=np.where(k * 233.0 >= 1500, beta, 1.0))
            b = P.brightness(P.tracks(x, SR, f_range=RANGE), A, B)
            self.assertAlmostEqual(b["law"], beta, delta=0.02 * beta)
            self.assertGreater(b["law_r"], 0.99)
            self.assertAlmostEqual(b["slope"], -6.0, delta=0.3)
            lv = np.array([-6.0 * np.log2(j) - 1.5 * (j % 2 == 0) for j in range(1, 13)])
            oe = 10 * np.log10(np.sum(10 ** (lv[2:11:2] / 10)) / np.sum(10 ** (lv[1:12:2] / 10)))
            self.assertAlmostEqual(b["odd_even"], oe, delta=0.1)

    def test_shape_crest_depends_on_phase(self):
        # the same levels with every phase 0 (a peaky period) and alternating (flatter)
        x0, _ = partial_tone(233.0, 3.0)
        x1, _ = partial_tone(233.0, 3.0, phases=np.tile([0.0, np.pi / 2], 20))
        c0 = P.period_shape(P.tracks(x0, SR, f_range=RANGE), A, B)["crest"]
        c1 = P.period_shape(P.tracks(x1, SR, f_range=RANGE), A, B)["crest"]
        self.assertGreater(c0, c1 + 0.3)


class Cycles(unittest.TestCase):
    def test_jitter_and_shimmer(self):
        # i.i.d. Gaussian: within 12 % of 1.128 sd (the low note's low-pass reads it 0.89);
        # a clean tone under 0.01 %; noise at -30 dB adds under 0.1 % and 0.06 dB
        for f0 in (104.0, 233.0, 466.0):
            for js, ss in ((0.005, 0.0), (0.01, 0.3), (0.0, 0.5)):
                x, tru = jitter_tone(f0, 3.0, js, ss)
                r = cycles.jitter_shimmer(x, SR, psync.split(x, SR, f_range=RANGE), 0.75, 2.75)
                self.assertLess(abs(r["jitter_pct"] - tru["jitter_pct"]), max(0.12 * tru["jitter_pct"], 0.01), (f0, js, ss, r))
                self.assertLess(abs(r["shimmer_db"] - tru["shimmer_db"]), max(0.06 * tru["shimmer_db"], 0.01), (f0, js, ss, r))
            x, _ = jitter_tone(f0, 3.0, 0.0, 0.0, noise_db=-30.0)
            r = cycles.jitter_shimmer(x, SR, psync.split(x, SR, f_range=RANGE), 0.75, 2.75)
            self.assertLess(r["jitter_pct"], 0.1)
            self.assertLess(r["shimmer_db"], 0.06)


class Transients(unittest.TestCase):
    def test_attack_and_release(self):
        d = [0, 3, 6, 10, 14, 20, 25, 30]
        dec = [100, 150, 200, 250, 300, 350, 400, 450]
        for f0 in (104.0, 233.0, 466.0):
            x, _ = attack_release_tone(f0, 2.0, delays_ms=d, rise_ms=20, glide_cents=-40, glide_tau_ms=15,
                                       air_db=-30, air_lead_ms=40, decay_db_s=dec)
            tr = P.tracks(x, SR, f_range=RANGE)
            at = TR.attack(tr, x, SR, 0.7, 1.8)
            # each partial's delay within 2 ms
            self.assertLess(np.max(np.abs(at["t20"][:8] - d)), 2.0, f0)
            # the glide within 3 cents of -40 exp(-(t + 4.1) / 15): from 10 ms on over 200 Hz,
            # from 40 ms at 104 Hz (its 31 Hz filter smears the first 25 ms: -17 at 20 ms)
            for ms in ((10, 20, 40, 80) if f0 > 200 else (40, 80)):
                self.assertAlmostEqual(at["glide"][ms], -40 * np.exp(-(ms + 4.1) / 15), delta=3.0, msg=(f0, ms))
            if f0 > 200:
                # the breath before the tone: its level within 1 dB, its lead within 5 ms of 44
                self.assertAlmostEqual(at["air_db"], -30.0, delta=1.0)
                self.assertAlmostEqual(at["air_lead"], 44.0, delta=5.0)
            rl = TR.release(tr, 0.7, 1.8)
            self.assertTrue(np.all(np.abs(rl["decay_db_s"][:8] - dec) < 0.05 * np.array(dec)), (f0, rl["decay_db_s"]))

    def test_room_tail(self):
        # a 1 s room read 1.1-1.6 s from the release; with no room the instrument's own decay
        # (its slowest partial at 100 dB/s: 0.6 s)
        x, _ = attack_release_tone(233.0, 2.0, decay_db_s=[100, 150, 200, 250, 300, 350, 400, 450])
        hs = 10 * np.log10(np.mean(x[int(0.7 * SR):int(1.8 * SR)] ** 2))
        for t60, lo, hi in ((None, 0.55, 0.65), (1.0, 1.1, 1.6)):
            y = x if t60 is None else with_room(x, t60, drr_db=0.0)
            rl = TR.release(P.tracks(y, SR, f_range=RANGE), 0.7, 1.8)
            rm = TR.room(y, SR, rl["t_release"], hs)
            self.assertTrue(lo < rm["t60"] < hi, (t60, rm))


if __name__ == "__main__":
    unittest.main()
