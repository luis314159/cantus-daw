"""The winds estimators (W0) pinned on synthetic notes of known answer (MODELLING.md M1), on the
cases a saxophone presents: f0 from 104 Hz (tenor's low A-flat) to 523 Hz, vibratos of 5-6 Hz
and +-25-30 cents, breath noise at -10 to -30 dB, onsets of 300-1500 dB/s, slurs of a semitone
to an octave in 20-120 ms."""
import unittest

import numpy as np

from common import lab  # noqa: F401
from soundlab import psync, onsets, slur, modfb
from soundlab.features import Note, analyse
from synth_winds import wind_tone, onset_tone, slur as mk_slur, am_tone, midi_hz, SR

RANGE = (80.0, 1300.0)


def circ(a, b):
    d = (a - b) % 1.0
    return min(d, 1.0 - d)


class Split(unittest.TestCase):
    def test_x_is_h_plus_r_and_the_harmonic_floor(self):
        # A noiseless tone leaves under -50 dB of itself in the residual, vibrato and jitter
        # included (110 Hz with a 30-cent vibrato and 2 dB of AM: -57 dB measured).
        for kw in (dict(f0=110.0, vib_rate=5.5, vib_cents=30, am_db=2.0), dict(f0=233.0, vib_rate=5.5, vib_cents=30),
                   dict(f0=466.0, jitter_cents=5.0), dict(f0=233.0)):
            x, _ = wind_tone(dur=2.0, **kw)
            sp = psync.split(x, SR, f_range=RANGE)
            self.assertLess(float(np.max(np.abs(sp["h"] + sp["r"] - x))), 1e-12)   # to rounding
            s = slice(int(0.2 * SR), int(1.8 * SR))
            floor = 10 * np.log10(np.mean(sp["r"][s] ** 2) / np.mean(x[s] ** 2))
            self.assertLess(floor, -50.0, kw)

    def test_noise_to_harmonic_ratio(self):
        for f0, nhr in ((110.0, -10.0), (233.0, -20.0), (466.0, -30.0), (233.0, -30.0)):
            x, _ = wind_tone(f0, dur=2.0, vib_rate=5.5, vib_cents=25, nhr_db=nhr, mod_a=0.5)
            sp = psync.split(x, SR, f_range=RANGE)
            h, n = psync.powers(sp, int(0.2 * SR), int(1.8 * SR))
            self.assertAlmostEqual(10 * np.log10(n / h), nhr, delta=0.5, msg=(f0, nhr))

    def test_period_locked_share_depth_and_phase(self):
        # share = (a^2/2)/(1 + a^2/2) for a power profile 1 + a cos; 1 - d for a gate of duty d
        for f0 in (110.0, 233.0, 466.0):
            for kw in (dict(mod_a=0.0), dict(mod_a=0.5), dict(mod_a=1.0), dict(gate_duty=0.25), dict(gate_duty=0.5)):
                x, tr = wind_tone(f0, dur=2.0, vib_rate=5.5, vib_cents=25, nhr_db=-20, mod_phase=0.3, **kw)
                sp = psync.split(x, SR, f_range=RANGE)
                L = psync.locked(sp, psync.bandpass(sp["r"], SR, 1000.0, 20000.0), SR)
                self.assertAlmostEqual(L["share"], tr["share"], delta=0.04, msg=(f0, kw))
                if tr["share"] > 0.1:
                    want = 0.3 + (kw["gate_duty"] / 2 if "gate_duty" in kw else 0.0)
                    self.assertLess(circ(L["phase"], want), 0.04, (f0, kw, L["phase"]))

    def test_the_feature_through_the_registry(self):
        x, tr = wind_tone(233.0, dur=2.5, vib_rate=5.5, vib_cents=25, nhr_db=-20, mod_a=1.0)
        r = analyse(Note(x[:, None], SR, "sustained", RANGE, 58), ["psync"])["psync"]
        self.assertAlmostEqual(r["nhr_db"], -20.0, delta=0.7)
        self.assertAlmostEqual(r["locked_share"], tr["share"], delta=0.05)
        self.assertEqual(len(r["bands_hz"]), len(r["nhr_band_db"]))


class Onsets(unittest.TestCase):
    RATES = [300, 475, 600, 700, 800, 950, 1100, 1300]
    STARTS = [0.0, 0.002, 0.004, 0.006, 0.008, 0.010, 0.012, 0.014]

    def test_rates_and_times(self):
        for f0, top in ((104.0, 900), (233.0, 1500), (523.0, 1500)):
            x, tr = onset_tone(f0, self.RATES, self.STARTS, nh=8)
            x = x + 1e-5 * np.random.default_rng(1).standard_normal(len(x))
            r = onsets.onsets(x, SR, f0, 0.2, (0.8, 1.4), nh=8)
            for k, (rt, st) in enumerate(zip(self.RATES, self.STARTS)):
                if rt > top:
                    continue
                self.assertAlmostEqual(r["rate_db_s"][k] / rt, 1.0, delta=0.05, msg=(f0, k + 1))
                self.assertAlmostEqual(r["t20_ms"][k], 1000 * (st + 60.0 / rt), delta=2.0, msg=(f0, k + 1))
            self.assertAlmostEqual(r["rate_h1_db_s"], 300.0, delta=15.0)


class Slurs(unittest.TestCase):
    @staticmethod
    def want_ms(tr, shape, tol_cents):
        q = tol_cents / abs(tr["cents"])
        u = np.arccos(1 - 2 * q) / np.pi if shape == "cosine" else q
        return tr["dur_ms"] * (1 - 2 * u)

    def test_duration_path_dip_burst(self):
        cases = [(58, 60, 0.04, 0, None, "cosine"), (58, 65, 0.06, 6, None, "linear"),
                 (62, 50, 0.08, 3, 12, "cosine"), (45, 52, 0.12, 0, 6, "linear"), (70, 71, 0.02, 0, None, "cosine")]
        for a, b, T, dip, burst, shape in cases:
            x, tr = mk_slur(midi_hz(a), midi_hz(b), trans_s=T, dip_db=dip, burst_db=burst, shape=shape)
            res = slur.analyse(x, SR, (90.0, 1200.0))
            self.assertEqual(len(res["transitions"]), 1, (a, b))
            q = res["transitions"][0]
            self.assertAlmostEqual(q["interval_cents"], tr["cents"], delta=5.0)
            want = self.want_ms(tr, shape, max(15.0, 0.1 * abs(tr["cents"])))
            self.assertAlmostEqual(q["dur_ms"], want, delta=max(3.0, 0.12 * want), msg=(a, b, q["dur_ms"], want))
            if dip:
                self.assertAlmostEqual(q["dip_db"], dip, delta=1.0)
            else:
                self.assertLess(q["dip_db"], 1.5)
            if burst:
                self.assertGreater(q["burst_db"], burst - 7.5)
                self.assertLess(q["burst_db"], burst + 3.0)
            else:
                self.assertLess(q["burst_db"], 4.0)          # the projection's own blur
            if not burst:                                    # a noise burst is broadband too
                self.assertLess(q["click_db"], 1.5)
            self.assertEqual(res["click_s"], [])

    def test_the_path_follows_the_shape(self):
        # sampled between the tol crossings: a linear path is linear there
        x, tr = mk_slur(midi_hz(55), midi_hz(67), trans_s=0.1, shape="linear")
        p = slur.analyse(x, SR, (90.0, 1200.0))["transitions"][0]["path"]
        want = [0.1 + 0.8 * u for u in (0.1, 0.3, 0.5, 0.7, 0.9)]
        self.assertLess(max(abs(a - b) for a, b in zip(p, want)), 0.06, p)

    def test_clicks(self):
        # click_db, WG6's measure: a step of 0.4 rms in the transition reads 4 dB or more
        # (5.2 and 12 dB measured; a clean transition under 1.5);
        # the detector finds it where the noise is low (-50 dB) and misses it at -35 dB (the
        # floor, said in slur.py), and never fires on a clean note
        for nhr in (-35.0, -50.0):
            x, tr = mk_slur(midi_hz(55), midi_hz(62), trans_s=0.05, click=0.4, nhr_db=nhr)
            res = slur.analyse(x, SR, (90.0, 1200.0))
            self.assertGreater(res["transitions"][0]["click_db"], 4.0)
            if nhr == -50.0:
                self.assertEqual(len(res["click_s"]), 1)
                self.assertAlmostEqual(res["click_s"][0], tr["click_s"], delta=0.03)
        for f0 in (110.0, 233.0, 466.0):
            x, _ = wind_tone(f0, dur=3.0, vib_rate=5.5, vib_cents=25, nhr_db=-25, gate_duty=0.3)
            self.assertEqual(len(slur.clicks(x, SR, f_lo=90.0)[0]), 0, f0)


class Modulation(unittest.TestCase):
    def test_depth_in_the_right_band(self):
        for fc, rate, depth in ((1000.0, 8.0, 0.3), (2500.0, 32.0, 0.2), (400.0, 2.0, 0.5), (4000.0, 64.0, 0.1)):
            x, _ = am_tone(fc, rate, depth, dur=4.0)
            r = modfb.modulation(x, SR)
            D = np.array([np.nan if v is None else v for v in r["depth"]]).reshape(len(r["erb_hz"]), -1)
            i = int(np.argmin(np.abs(np.array(r["erb_hz"]) - fc)))
            j = modfb.MOD_FC.index(rate)
            self.assertAlmostEqual(D[i, j], depth, delta=0.02, msg=(fc, rate))
            others = np.delete(D[i], j)
            self.assertLess(np.nanmax(others), 0.02, (fc, rate))

    def test_unreadable_bands_are_left_out(self):
        x, _ = am_tone(1000.0, 8.0, 0.0, dur=2.0)
        r = modfb.modulation(x, SR)
        D = np.array([np.nan if v is None else v for v in r["depth"]]).reshape(len(r["erb_hz"]), -1)
        self.assertTrue(np.all(np.isnan(D[:, :3])))     # 0.5, 1 and 2 Hz need > 2 s
        self.assertLess(np.nanmax(D), 0.005)


class VibratoAtWindRates(unittest.TestCase):
    def test_the_labs_cycle_reading(self):
        x, _ = wind_tone(233.0, dur=3.0, vib_rate=5.2, vib_cents=25.0)
        r = analyse(Note(x[:, None], SR, "sustained", RANGE, 58), ["vibrato"])["vibrato"]
        self.assertAlmostEqual(r["rate_hz"], 5.2, delta=0.15)
        self.assertAlmostEqual(r["extent_pp_cents"], 50.0, delta=5.0)
        self.assertLess(r["rate_jitter"], 0.05)


if __name__ == "__main__":
    unittest.main()
