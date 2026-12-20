"""The winds' round-2 estimators pinned on signals of known answer (MODELLING.md M1): the octave a
note sounds in (`octave`) and the auditory front end that weighs a difference by what a
listener hears (`percept`), on the cases a saxophone presents (f0 104-415 Hz, weak or missing
fundamentals, the second register's sunk odd partials, masked partials, attacks of 20-120 ms,
envelope fluctuation and periodicity)."""
import os
import unittest

import numpy as np

from common import lab  # noqa: F401
from soundlab import octave as O, percept as P

SR = 48000


def tone(f, levels_db, dur=1.5, phases=None, sr=SR):
    t = np.arange(int(dur * sr)) / sr
    ph = np.zeros(len(levels_db)) if phases is None else phases
    return sum(10 ** (l / 20) * np.sin(2 * np.pi * k * f * t + p)
               for k, (l, p) in enumerate(zip(levels_db, ph), 1) if k * f < sr / 2 - 500)


BASE = [-6 * np.log2(k) for k in range(1, 21)]


class Octave(unittest.TestCase):
    def test_the_note_its_octave_and_a_missing_fundamental(self):
        # a full tone and one whose fundamental is 30 dB down sound their note; one whose odd
        # partials sank 30 dB (the second register) sounds the octave; a dark one its note
        for f in (104.0, 147.0, 208.0, 415.0):
            full = tone(f, BASE)
            missing = tone(f, [-30.0] + BASE[1:])
            octave = tone(f, [l - 30 if k % 2 else l for k, l in enumerate(BASE, 1)])
            dark = tone(f, [-20 * np.log2(k) for k in range(1, 21)])
            for y, want, sounds in ((full, f, True), (missing, f, True), (octave, 2 * f, False), (dark, f, True)):
                ok, f0, oe = O.sounds_at(y, SR, f)
                self.assertLess(abs(1200 * np.log2(f0 / want)), 15, (f, want, f0))
                self.assertEqual(ok, sounds, (f, want, oe))
            self.assertAlmostEqual(O.odd_even_db(octave, SR, f), O.odd_even_db(full, SR, f) - 30, delta=0.5)

    @unittest.skipUnless(os.environ.get("SOUNDLAB_REFS") and not os.environ.get("SOUNDLAB_LIGHT"), "references")
    def test_every_matched_reference_sounds_its_note(self):
        # the check does not call a real horn wrong: the 116 matched takes all pass (their
        # odd/even reads -9.5 dB at the lowest)
        import sys
        sys.path.insert(0, str(lab / "subjects" / "winds-sax"))
        import deep
        from soundlab import audio
        for g, midi, r in deep.matched():
            x, _ = audio.read(deep.ref_root() / r["path"], SR, channels=1)
            x = x[:, 0]
            _, _, a, b, *_ = deep.windows(x / np.max(np.abs(x)), SR)
            ok, f0, oe = O.sounds_at(x[int(a * SR):], SR, deep.midi_hz(midi))
            self.assertTrue(ok, (r["path"], f0, oe))


class Loudness(unittest.TestCase):
    def test_a_1khz_tone_against_ansi(self):
        # 40 / 60 / 80 / 90 dB SPL: 1 / 4 / 16 / 32 sone (ANSI S3.4); at threshold, nothing
        t = np.arange(2 * SR) / SR
        got = [P.steady(np.sqrt(2) * np.sin(2 * np.pi * 1000 * t) * 10 ** (L / 20), SR, 0.2, 1.8, scale=1.0)["N"]
               for L in (3.4, 40, 60, 80, 90)]
        self.assertLess(got[0], 0.01)
        for g, want in zip(got[1:], (1, 4, 16, 32)):
            self.assertLess(abs(np.log2(g / want)), 0.15, got)

    def test_masking_hides_a_weak_partial_and_not_a_lone_one(self):
        # a partial raised 6 dB: alone (its neighbours 40 dB under it), its band's excitation
        # rises ~6 dB; 40 dB under a neighbour one partial away (f0 100 Hz, at 2.1 kHz: a
        # dozen partials per ERB), it moves the pattern under 1 dB
        f0 = 100.0
        lv = np.full(40, -60.0)
        lv[20] = 0.0                       # 2.1 kHz
        a = tone(f0, lv)
        lv2 = lv.copy()
        lv2[20] += 6
        b = tone(f0, lv2)
        ea = P.steady(a * 1e3, SR, 0.2, 1.4, scale=1.0)
        eb = P.steady(b * 1e3, SR, 0.2, 1.4, scale=1.0)
        i = np.argmin(np.abs(ea["fc"] - 2100))
        self.assertAlmostEqual(eb["E_db"][i] - ea["E_db"][i], 6.0, delta=0.3)
        lv = np.full(40, -10.0)
        lv[20] = 0.0
        lv[21] = -40.0
        a = tone(f0, lv)
        lv[21] += 6
        b = tone(f0, lv)
        d = P.steady(b * 1e3, SR, 0.2, 1.4, scale=1.0)["E_db"] - P.steady(a * 1e3, SR, 0.2, 1.4, scale=1.0)["E_db"]
        self.assertLess(np.max(np.abs(d)), 1.0)


    def test_sharpness_of_critical_band_noises(self):
        # a critical band of noise at 1 kHz is 1 acum (the unit's definition), read within
        # 0.1; at 2.2, 5 and 10 kHz it rises (Zwicker & Fastl fig. 9.1: ~1.5, ~3, ~6)
        from scipy import signal
        w = np.random.default_rng(1).standard_normal(3 * SR)
        got = []
        for lo, hi in ((920, 1080), (2000, 2320), (4500, 5600), (9000, 11000)):
            x = signal.sosfiltfilt(signal.butter(8, [lo, hi], btype="bandpass", fs=SR, output="sos"), w)
            x = x / np.sqrt(np.mean(x ** 2)) * 1e3
            got.append(P.sharpness(P.steady(x, SR, 0.5, 2.5, scale=1.0)))
        self.assertAlmostEqual(got[0], 1.0, delta=0.1)
        self.assertTrue(1.3 < got[1] < 1.8 and 2.5 < got[2] < 4.0 and 5.0 < got[3] < 8.0, got)


class Time(unittest.TestCase):
    def test_attack_order_and_release(self):
        # partials 1-3 enter at once, 8-30 (3-12 kHz at 400 Hz) `lag` ms later: the order
        # reads the lag within 6 ms; an exponential release of 60 dB/s at ~75 dB SPL (well
        # over the threshold, where loudness goes as intensity^0.27) falls to 10 % of its
        # loudness (-10 / 0.27 = -37 dB) in 617 ms, read within 15 %
        f0 = 400.0
        for lag in (0.0, 20.0, 40.0):
            t = np.arange(int(2.5 * SR)) / SR
            on = 0.3
            y = np.zeros_like(t)
            for k in range(1, 31):
                if 3 < k < 8:
                    continue
                t0 = on + (lag / 1000 if k >= 8 else 0.0)
                env = np.clip((t - t0) / 0.01, 0, 1) * 10 ** (np.minimum(0, -60 * (t - 1.8)) / 20)
                y += 10 ** (-6 * np.log2(k) / 20) * env * np.sin(2 * np.pi * k * f0 * t)
            tc = P.timecourse(y * 3000, SR, scale=1.0)
            ar = P.attack_release(tc, 0.8, 1.7, t_rel=1.8)
            self.assertAlmostEqual(ar["order"], lag, delta=6.0, msg=ar)
            self.assertAlmostEqual(ar["low_fall"], 10 / P.ALPHA / 60 * 1000, delta=0.15 * 617)


class Envelopes(unittest.TestCase):
    def test_fluctuation_and_periodicity(self):
        # a 2 kHz tone at 4 Hz AM depth 0.5 reads 20 log(0.5 / sqrt 2) = -9.0 dB at 2 kHz;
        # two equal tones 150 Hz apart around 3 kHz: an envelope |cos| whose component at 150
        # Hz is 2/3 of its mean; a lone tone reads none; a cosine-phase complex (f0 150,
        # partials 10-40) is periodic in its envelope far more than a Schroeder-phase one
        t = np.arange(2 * SR) / SR
        am = (1 + 0.5 * np.sin(2 * np.pi * 4 * t)) * np.sin(2 * np.pi * 2000 * t)
        e = P.envelopes(am, SR, 150.0, 0.25, 1.75, lo=1900, hi=2200)
        self.assertAlmostEqual(e["fluct_db"][0], -9.03, delta=0.6)
        pair = np.sin(2 * np.pi * 2925 * t) + np.sin(2 * np.pi * 3075 * t)
        e = P.envelopes(pair, SR, 150.0, 0.25, 1.75, lo=2950, hi=3100)
        self.assertAlmostEqual(e["m_f0"][0], 2 / 3, delta=0.06)
        # the same pair 5 Hz wider (a note 57 cents off its nominal f0) reads the same: the first
        # version, a DFT at exactly f0 over 1.5 s, read it as nearly nothing
        wide = np.sin(2 * np.pi * 2922.5 * t) + np.sin(2 * np.pi * 3077.5 * t)
        e = P.envelopes(wide, SR, 150.0, 0.25, 1.75, lo=2950, hi=3100)
        self.assertAlmostEqual(e["m_f0"][0], 2 / 3, delta=0.06)
        e = P.envelopes(np.sin(2 * np.pi * 3000 * t), SR, 150.0, 0.25, 1.75, lo=2950, hi=3100)
        self.assertLess(e["m_f0"][0], 0.02)
        # a cosine-phase complex (f0 150, partials 10-60) is pulse-like in every filter from
        # 3 to 8 kHz (its envelope's f0 component nears 2x its mean); with odd and even partials
        # in alternating sine and cosine phase the envelope repeats at 2 f0 (Patterson 1987)
        # and its f0 component vanishes. (A Schroeder-phase complex is no control: it is flat
        # as a waveform, but each filter still sees its sweep pass once a period.)
        k = np.arange(1, 61)
        lv = np.where(k >= 10, 0.0, -80.0)
        ec = P.envelopes(tone(150.0, lv, 2.0, np.full(60, np.pi / 2)), SR, 150.0, 0.25, 1.75, lo=3000, hi=8000)
        ea = P.envelopes(tone(150.0, lv, 2.0, np.where(k % 2 == 1, np.pi / 2, 0.0)), SR, 150.0, 0.25, 1.75,
                         lo=3000, hi=8000)
        self.assertGreater(np.min(ec["m_f0"]), 1.3)
        self.assertLess(np.max(ea["m_f0"]), 0.1)


if __name__ == "__main__":
    unittest.main()
