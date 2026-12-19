"""The modal saxophone (`subjects/winds-sax/modal_sax.py`): its acoustics on what a body of
known shape must give, and its renders as the lab requires of a model (MODELLING.md M1, the
baselines' rules): deterministic, tuned within 3 cents, its fundamental sounding."""
import os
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

    def test_the_radiation_stays_bounded(self):
        # the walk down from the mouthpiece blew up above 20 kHz (|H| 6e30 at 21.4 kHz for
        # alto 68) and the FIR's window leaked it over the whole band (-8 to +18 dB): over every
        # fingering the response's largest value stays within 10 x its 0.2-8 kHz median, and
        # nothing is left above RAD_TOP + 4 kHz
        fr = np.arange(M.NFIR // 2 + 1) * SR / M.NFIR
        band = (fr > 200) & (fr < 8000)
        for inst, notes in (("alto", (49, 56, 68, 73, 80)), ("tenor", (44, 50, 60, 70, 75))):
            for midi in notes:
                a = np.abs(M.Voice(midi, inst).H)
                self.assertLess(a.max() / np.median(a[band]), 10.0, (inst, midi))
                self.assertEqual(float(a[fr >= M.RAD_TOP + 4000].max()), 0.0)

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

    def test_the_jaw_vibrato_colours_in_antiphase(self):
        # Iowa's anechoic vibrato (deep.py): the fundamental's level nearly still (0.1-0.25 dB),
        # partials 2-8 moving 2-8 dB and falling as the pitch rises. The model's, measured by
        # the same estimator, within those
        from soundlab import partials
        y, _ = M.render(68, "ff", 2.5, "v4", vib=True)
        tr = partials.tracks(y, SR, kmax=8)
        t0 = 0.1 + 0.8
        sv = partials.spectral_vibrato(tr, t0, t0 + 1.4)
        self.assertLess(abs(sv["rate"] - 4.85), 0.1)
        am = np.array(sv["am_db"], float)
        sl = np.array(sv["slope"], float)
        self.assertLess(am[0], 0.4)
        self.assertTrue(1.5 < np.nanmedian(am[1:8]) < 8.0, am)
        self.assertTrue(np.all(sl[1:8][np.isfinite(sl[1:8])] < 0), sl)


class Aire(unittest.TestCase):
    def test_the_air_control_is_null_at_its_default_and_moves_the_noise(self):
        # «Aire» (the turbulence in the reed channel, dB): at 0 the render is the version's to
        # the bit; at +12 dB the noise between the partials rises
        base, _ = M.render(61, "mf", 0.6, version="v12", tune=False)
        zero, _ = M.render(61, "mf", 0.6, version="v12", tune=False, aire_db=0.0)
        self.assertTrue(np.array_equal(base, zero))
        for midi in (56, 73):     # and the latest, in both registers (v15 moves only the first)
            a, _ = M.render(midi, "ff", 0.5, version=M.LATEST, tune=False)
            z, _ = M.render(midi, "ff", 0.5, version=M.LATEST, tune=False, aire_db=0.0)
            self.assertTrue(np.array_equal(a, z))
        more, _ = M.render(61, "mf", 0.6, version="v12", tune=False, aire_db=12.0)
        self.assertFalse(np.array_equal(base, more))

        from soundlab import octave

        def between(y):           # energy between the partials re on them, the held part
            f0 = octave.shs_f0(y, SR, 150.0, 600.0, t0=0.4, t1=0.9)    # untuned: read it
            x = y[int(0.4 * SR):int(0.9 * SR)]
            S = np.abs(np.fft.rfft(x * np.hanning(len(x)))) ** 2
            fr = np.fft.rfftfreq(len(x), 1 / SR)
            k = fr / f0
            on = np.abs(k - np.round(k)) < 0.1
            band = (fr > 200) & (fr < 8000)
            return 10 * np.log10(S[band & ~on].sum() / S[band & on].sum())
        self.assertGreater(between(more), between(base) + 6.0)   # measured +10.6 dB


class RoundFourNulls(unittest.TestCase):
    def test_the_round_four_terms_at_zero_touch_no_sample(self):
        # round 4's terms (the noise trim, the tongue's push, the low notes' accent, v17's wander
        # filter and the signals it applies to, v20's drift) are skipped at zero, so v15 renders
        # to the bit with them present (and v15's own renders on disk were reproduced to the bit
        # after they were added)
        base, _ = M.render(56, "ff", 0.5, version="v15", tune=False)
        zeros = dict(noise_trim_db={"alto": {"ff": (0.0, 61, 66)}}, tongue_push={"ff": 0.0},
                     accent_low={"alto": (0.0, 50.0, 58, 61, ("ff",))}, tongue_open_ms=4.0,
                     fluct_lp=0.0, fluct_lp_on=("cents",), drift_db=0.0)
        orig = M.params
        M.params = lambda v: {**orig("v15"), **zeros} if v == "_zero" else orig(v)
        try:
            zero, _ = M.render(56, "ff", 0.5, version="_zero", tune=False)
        finally:
            M.params = orig
        self.assertTrue(np.array_equal(base, zero))


class Ladder(unittest.TestCase):
    # the notes the latest version cannot play at all, at any breath, named so that nothing
    # leaves the ladder unseen. v8: the computed bore's second register on the tenor's B-flat 4
    # fingering (mf, pp). v11 added alto E5 pp (73): with the voicing only under the measured
    # tone-hole cutoff (1014 Hz on the alto) the mode at twice the note is no longer pulled onto
    # it, and at pp the reed period-doubles (278 Hz) at every breath scale; the voicing would
    # have to reach 1300 Hz to keep it (probed: 1014 and 1150 fail), at the edge of the
    # measurement's uncertainty, so it was not moved for this note's sake (analysis 7.6). v11
    # also made tenor 70 mf play on the 2.5 s renders; it stays listed until the ladder shows it
    CANNOT = {("tenor", 70, "mf"), ("tenor", 70, "pp"), ("alto", 73, "pp")}

    @unittest.skipIf(os.environ.get("SOUNDLAB_LIGHT"), "36 renders, ~6 minutes")
    def test_every_note_of_the_ladder_sounds_its_note(self):
        # the deep analysis's twelve notes at pp, mf and ff, the latest version: each sounds
        # its note to the octave-aware check over every second of the held note (v6-v7 played
        # alto 56 and tenor 50 an octave up through an octave-blind one), and a render's own
        # verdict never says ok where that check says no
        from soundlab import octave
        sys.path.insert(0, str(lab / "subjects" / "winds-sax"))
        import deep
        for inst, notes in deep.TARGETS.items():
            for midi in notes:
                for dyn in deep.DYNS:
                    y, info = M.render(midi, dyn, 1.5, inst=inst)
                    ok, f0, oe = octave.sounds_throughout(y, SR, deep.midi_hz(midi), M.PRE + 1.5)
                    self.assertFalse(info["ok"] and not ok, (inst, midi, dyn, f0, oe))
                    if (inst, midi, dyn) not in self.CANNOT:
                        self.assertTrue(ok, (inst, midi, dyn, f0, oe))


if __name__ == "__main__":
    unittest.main()
