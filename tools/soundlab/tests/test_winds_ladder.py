"""The degradation ladder (`soundlab/ladder.py`, winds-design.md §5.1) on a synthetic blown note
of known make (`synth_winds.sax_note`): every cue at strength 0 is the note to the bit, every
step moves the cue it names — read by the lab on the variant, as the ladder's key records it —
and leaves the note's length, and its pitch where the cue is not the pitch, alone."""
import unittest

import numpy as np

from common import lab  # noqa: F401
from soundlab import ladder as L
from synth_winds import sax_note, SR

RANGE = (60.0, 1500.0)


def db(v):
    return 10 * np.log10(np.sum(v * v) + 1e-30)


class Ladder(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.x, cls.truth = sax_note(vib_irregular=1.0)
        cls.ctx = L.Ctx(cls.x, SR, RANGE, 58)
        cls.cache = {}

    def run_cue(self, cue, steps=None):
        if cue not in self.cache:
            self.cache[cue] = {e["step_text"]: (y, e["measured"]) for _, _, _, y, e in
                               L.build(self.ctx, {cue: steps or L.CUES[cue]})}
        return self.cache[cue]

    def test_strength_zero_is_the_note_to_the_bit(self):
        for cue, fn in L.VARIANTS.items():
            with self.subTest(cue=cue):
                y = fn(self.ctx, L.NULL[cue])
                self.assertTrue(np.array_equal(y, self.x))

    def test_the_reader_is_transparent(self):
        # the pitch cues re-time the note through psync's spline: read at its own samples it
        # gives the note back within -60 dB (-64 measured)
        q = np.arange(len(self.x), dtype=float)
        self.assertLess(db(L.reader(self.x)(q) - self.x) - db(self.x), -60.0)

    def test_every_step_keeps_the_length_and_is_finite(self):
        for cue, steps in L.CUES.items():
            for s in steps:
                with self.subTest(cue=cue, step=s):
                    y = L.VARIANTS[cue](self.ctx, s)
                    self.assertEqual(len(y), len(self.x))
                    self.assertTrue(np.all(np.isfinite(y)))

    def test_noise_steps(self):
        # -3 and -6 dB land within 1 dB; -12 within 2.5 dB; "off" removes the noise between the
        # harmonics (what the smoother kept in h, a third of the noise's power within ~f0/7 of
        # each harmonic, stays: the reading floors 12-13 dB under the note's own)
        r = self.run_cue("noise")
        before = r["-3"][1]["before"]["nhr_db"]
        self.assertAlmostEqual(before, self.truth["nhr_db"], delta=1.0)
        for k, d, tol in (("-3", -3, 1.0), ("-6", -6, 1.0), ("-12", -12, 2.5)):
            self.assertAlmostEqual(r[k][1]["after"]["nhr_db"] - before, d, delta=tol)
        self.assertLess(r["-inf"][1]["after"]["nhr_db"], before - 10)

    def test_vibrato_freeze(self):
        r = self.run_cue("vibrato_freeze")
        v0 = r["1"][1]["before"]["vib_rms_cents"]
        self.assertGreater(v0, 10.0)
        self.assertAlmostEqual(r["0.5"][1]["after"]["vib_rms_cents"] / v0, 0.5, delta=0.1)
        self.assertLess(r["1"][1]["after"]["vib_rms_cents"], 0.1 * v0)

    def test_vibrato_regular_keeps_the_depth_and_evens_it(self):
        m = self.run_cue("vibrato_regular")["1"][1]
        b, a = m["before"], m["after"]
        self.assertAlmostEqual(a["vib_rms_cents"] / b["vib_rms_cents"], 1.0, delta=0.1)
        self.assertLess(a["depth_irregularity"], 0.75 * b["depth_irregularity"])
        self.assertLess(a["rate_irregularity"], 0.75 * b["rate_irregularity"])

    def test_jitter_removed_to_the_trackers_floor(self):
        # the flutter (3 cents rms in 14-35 Hz, read 2 by the split's phase) goes to the floor a
        # note without it reads (0.9 cents: the noise's own effect on the track)
        m = self.run_cue("jitter")["1"][1]
        self.assertGreater(m["before"]["flutter_cents"], 1.5)
        self.assertLess(m["after"]["flutter_cents"], 1.2)
        self.assertLess(m["after"]["flutter_cents"], 0.6 * m["before"]["flutter_cents"])

    def test_attack_swap_takes_the_burst_and_the_build(self):
        # the note's onset: harmonics entering 4 ms apart in order (rho ~ 1) under a 12 dB noise
        # burst; from 60 ms on the swap has neither
        r = self.run_cue("attack_swap")
        b = r["30"][1]["before"]
        self.assertGreater(b["noise_burst_db_over_steady"], 10.0)
        self.assertGreater(b["build_order_rho"], 0.9)
        for k in ("60", "100"):
            a = r[k][1]["after"]
            self.assertLess(a["noise_burst_db_over_steady"], b["noise_burst_db_over_steady"] - 5.0)
            self.assertLess(a["build_order_rho"], 0.5)
        a30 = r["30"][1]["after"]["noise_burst_db_over_steady"]
        self.assertLess(a30, b["noise_burst_db_over_steady"])     # graded: 30 ms takes part

    def test_attack_smooth(self):
        m = self.run_cue("attack_smooth")["1"][1]
        self.assertLess(m["after"]["noise_burst_db_over_steady"], m["before"]["noise_burst_db_over_steady"] - 5.0)

    def test_demod_takes_the_lock(self):
        # the note's noise: power 1 + cos over the period (share 1/3)
        r = self.run_cue("demod")
        s0 = r["1"][1]["before"]["locked_share"]
        self.assertAlmostEqual(s0, 1 / 3, delta=0.05)
        self.assertLess(r["0.5"][1]["after"]["locked_share"], 0.7 * s0)
        self.assertLess(r["1"][1]["after"]["locked_share"], 0.08)

    def test_demod_keeps_the_noise_level(self):
        y = L.v_demod(self.ctx, 1.0)
        sp = L.psync.split(y[self.ctx.a:self.ctx.b], SR, f_range=RANGE)
        self.assertAlmostEqual(db(sp["r"]) - db(self.ctx.sp["r"]), 0.0, delta=0.5)

    def test_static_envelope(self):
        r = self.run_cue("static_env")
        s0 = r["1"][1]["before"]["shape_std_db"]
        self.assertGreater(s0, 0.5)                    # the note's colour sways +-2 dB at 0.7 Hz
        self.assertLess(r["0.5"][1]["after"]["shape_std_db"], 0.65 * s0)
        self.assertLess(r["1"][1]["after"]["shape_std_db"], 0.15 * s0)

    def test_tilt_is_monotonic_in_the_centroid(self):
        r = self.run_cue("tilt")
        c = [r[f"{s:g}"][1]["after"]["centroid_hz"] for s in L.CUES["tilt"]]
        c0 = r["1"][1]["before"]["centroid_hz"]
        self.assertTrue(all(a < b for a, b in zip(c, c[1:])))
        self.assertLess(c[2], c0)
        self.assertGreater(c[3], c0)

    def test_dynamic_law_pulls_the_tilt_to_the_soft_note(self):
        # a soft note of the same pitch: the upper harmonics 4 dB an octave lower
        soft_x, _ = sax_note(vib_irregular=1.0, tilt_db=-9.0)
        soft = L.Ctx(soft_x, SR, RANGE, 58)
        t_loud, t_soft = L.harmonic_tilt_db(self.ctx), L.harmonic_tilt_db(soft)
        self.assertLess(t_soft, t_loud - 3.0)
        self.assertTrue(np.array_equal(L.v_dynamic_law(self.ctx, 0.0, soft), self.x))
        y = L.v_dynamic_law(self.ctx, 1.0, soft)
        t_flat = L.measure("dynamic_law", y, SR, RANGE, 58)["harmonic_tilt_db_oct"]
        self.assertAlmostEqual(t_flat, t_soft, delta=1.0)
        y5 = L.v_dynamic_law(self.ctx, 0.5, soft)
        t_half = L.measure("dynamic_law", y5, SR, RANGE, 58)["harmonic_tilt_db_oct"]
        self.assertTrue(t_soft < t_half < t_loud)

    def test_names_are_unique(self):
        tags = [L.name_of(c, s) for c, ss in L.CUES.items() for s in ss]
        self.assertEqual(len(tags), len(set(tags)))


if __name__ == "__main__":
    unittest.main()
