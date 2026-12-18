"""The modal saxophone (`subjects/winds-sax/modal_sax.py`): its acoustics on what a body of
known shape must give, and its renders as the lab requires of a model (MODELLING.md M1, the
baselines' rules): deterministic, tuned within 3 cents, its fundamental sounding."""
import sys
import unittest

import numpy as np

from common import lab

sys.path.insert(0, str(lab / "subjects" / "winds-sax"))
import modal_sax as M  # noqa: E402
import baselines  # noqa: E402

SR = 48000


class Acoustics(unittest.TestCase):
    def test_a_closed_cylinder_reads_its_quarter_waves(self):
        # one cylinder walked by the same steps (no holes, no flare): an open pipe of length L
        # driven at its closed end peaks at odd multiples of c / 4 (L + 0.61 a), within 1 %
        L, a = 0.5, 0.008
        h = M.Horn.__new__(M.Horn)
        h.g = dict(M.ALTO, r_in=a)
        h.x = np.arange(0, L, 0.004) + 0.002
        h.dx = 0.004
        h.r = np.full(len(h.x), a)
        h.holes = []
        h.mp_len = 1e-6
        h.x0 = 0.0
        f = np.arange(50.0, 1500.0, 0.5)
        Zin, _, _ = h.walk(f, 0)
        from scipy.signal import find_peaks
        pk, _ = find_peaks(np.abs(Zin))
        want = np.array([1, 3, 5]) * M.C / (4 * (L + 0.61 * a))
        # the visco-thermal loss slows the wave by as much as it damps it (Keefe: the phase
        # velocity c (1 - alpha c / w)): 1.6 % at 170 Hz in this 8 mm tube
        for _ in range(3):
            alpha = 3e-5 * np.sqrt(want) / a
            want = np.array([1, 3, 5]) * M.C / (4 * (L + 0.61 * a)) / (1 + alpha * M.C / (2 * np.pi * want))
        self.assertTrue(np.all(np.abs(f[pk][:3] / want - 1) < 0.003), (f[pk][:3], want))

    def test_the_saxophone_body(self):
        # a low note's first resonances near 1 : 2 : 3 (the mouthpiece's volume in place of
        # the apex), the first under the second (the cone's weak first mode at mid notes),
        # and the radiation a high-pass: 4 kHz louder than 250 Hz
        v = M.Voice(52, "alto")
        r = v.w_raw[:3] / v.w_raw[0]
        self.assertTrue(abs(r[1] - 2) < 0.06 and abs(r[2] - 3) < 0.1, r)
        fr = np.arange(len(v.H)) * SR / M.NFIR
        H = np.abs(v.H)
        self.assertGreater(H[np.searchsorted(fr, 4000)], 3 * H[np.searchsorted(fr, 250)])

    def test_the_modal_fit(self):
        # the modes and the line together within 1.5 dB rms of the body's impedance where it
        # stands over 3 Z_c under 4 kHz (the peaks the reed plays on); the anti-resonances'
        # dips are where the error lives (5.2 dB rms over the whole band, measured)
        for midi in (52, 61, 68):
            v = M.Voice(midi, "alto")
            fg = np.arange(10.0, 12000.0, 1.0)
            Zin, _, _ = v.horn.walk(fg, v.horn.note_holes(v.f, v.register), v.register)
            Zn = Zin / v.horn.Zc_in
            _, _, _, _, fit = M.modes(fg, Zn, M.ALTO["f_modes"])
            s = (fg < 4000) & (np.abs(Zn) > 3)
            err = 20 * np.log10(np.abs(fit[s]) / np.abs(Zn[s]))
            self.assertLess(float(np.sqrt(np.mean(err ** 2))), 1.5, midi)


class Renders(unittest.TestCase):
    def test_tuned_sounding_and_deterministic(self):
        for midi, dyn, inst, ver in ((61, "mf", "alto", "v1"), (68, "ff", "alto", "v4"), (50, "f", "tenor", "v3")):
            y, info = M.render(midi, dyn, 1.2, ver, inst=inst)
            f = 440.0 * 2 ** ((midi - 69) / 12)
            c, h, f1 = baselines.judge_note(y, f)
            self.assertLess(abs(c), 3.0, (midi, ver, c))
            self.assertGreater(f1, -30.0, (midi, ver, f1))
            self.assertTrue(np.all(np.isfinite(y)))
        y1, _ = M.render(61, "mf", 1.0, "v4")
        y2, _ = M.render(61, "mf", 1.0, "v4")
        self.assertTrue(np.array_equal(y1, y2))
        y3, _ = M.render(61, "mf", 1.0, "v4", seed=99)
        self.assertFalse(np.array_equal(y1, y3))


if __name__ == "__main__":
    unittest.main()
