"""The artificial listener (`soundlab/battery.py`, `lab.py listen`) on synthetic notes whose
faults are known: three "takes" of one tone, and models that are the same tone, the tone an
octave up, the tone a fifth off, a slow swell, a darker one; and (round 4) a breathier one, a
grainy one (its level shaken at 12 Hz) and a blunt one (no accent where the takes have one);
and (round 5) a drier one."""
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np

from common import lab  # noqa: F401
from soundlab import audio, battery

SR = 48000


def tone(f0, seed, rise=0.012, dur=1.6, tilt=-6.0, fall=0.12, octave_up=False, noise_db=-60.0, accent_db=4.0,
         am_db=0.0):
    """A held harmonic note: 14 partials at `tilt` dB an octave (odd and even alike), a
    raised-cosine attack of `rise` s and fall of `fall` s, a little pitch wander and breath."""
    rng = np.random.default_rng(seed)
    t = np.arange(int((dur + fall + 0.3) * SR)) / SR
    f = f0 * 2 if octave_up else f0
    ph = 2 * np.pi * np.cumsum(f * (1 + 0.0005 * np.sin(2 * np.pi * 0.7 * t + seed))) / SR
    y = sum(10 ** (tilt * np.log2(k) / 20) * np.sin(k * ph + rng.uniform(0, 6.28)) for k in range(1, 15)
            if k * f < SR / 2.2)
    y = y + 10 ** (noise_db / 20) * rng.standard_normal(len(t)) * np.max(np.abs(y))
    t0 = 0.1
    env = np.clip((t - t0) / rise, 0, 1)
    env = 0.5 - 0.5 * np.cos(np.pi * env)
    u = np.clip((t - t0 - dur) / fall, 0, 1)
    env = env * (0.5 + 0.5 * np.cos(np.pi * u))
    env = env * (1 + (10 ** (accent_db / 20) - 1) * np.exp(-np.maximum(t - t0, 0) / 0.05))   # the tongue's accent
    env = env * 10 ** (am_db * np.sin(2 * np.pi * 12.0 * t) / 20)
    return 0.3 * y * env


class Battery(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = Path(tempfile.mkdtemp(prefix="battery-"))
        f0 = 220.0
        for i in range(3):
            audio.write(cls.dir / f"take{i}.wav", tone(f0, i, rise=0.010 + 0.004 * i, tilt=-6.0 + 0.5 * i)[:, None], SR)
        models = {"same": tone(f0, 9, rise=0.012), "octave": tone(f0, 9, octave_up=True),
                  "fifth": tone(f0 * 1.5, 9), "swell": tone(f0, 9, rise=0.30),
                  "dark": tone(f0, 9, tilt=-14.0), "airy": tone(f0, 9, noise_db=-25.0),
                  "grainy": tone(f0, 9, am_db=1.0), "blunt": tone(f0, 9, accent_db=0.0),
                  "dry": tone(f0, 9, noise_db=-85.0)}
        cls.res = {}
        for name, y in models.items():
            audio.write(cls.dir / f"{name}.wav", y[:, None], SR)
            man = {"notes": [{"name": name, "f0": f0, "model": f"{name}.wav",
                              "refs": ["take0.wav", "take1.wav", "take2.wav"], "anechoic": [True] * 3}]}
            p = cls.dir / f"{name}.json"
            p.write_text(json.dumps(man), encoding="utf-8")
            cls.res[name] = battery.run(p)

    def test_the_same_tone_passes_every_gate(self):
        txt, fails, rank = self.res["same"]
        self.assertEqual(fails, [], txt)

    def test_an_octave_up_fails_the_pitch_gate(self):
        txt, fails, rank = self.res["octave"]
        self.assertTrue(any("PITCH" in f for f in fails), txt)

    def test_a_fifth_off_fails_the_pitch_gate(self):
        txt, fails, rank = self.res["fifth"]
        self.assertTrue(any("PITCH" in f for f in fails), txt)

    def test_a_slow_swell_is_flagged_and_ranked_first(self):
        txt, fails, rank = self.res["swell"]
        self.assertTrue(any("ATTACK" in f for f in fails), txt)
        self.assertTrue(rank[0][0].startswith(("rise", "t:", "atk")), txt)     # an attack reading

    def test_a_darker_tone_ranks_its_upper_harmonics_and_sharpness(self):
        txt, fails, rank = self.res["dark"]
        # its breath is set re its own peak, and its floor at 1-4 kHz reads ~4 dB under the
        # takes': DRY says so rightly; no other gate may fire
        self.assertEqual([f for f in fails if ": DRY: " not in f], [], txt)
        top = [k for k, _ in rank[:6]]
        self.assertTrue(any(k.startswith("h") and int(k[1:].split()[0]) >= 6 for k in top) or "sharp" in top, txt)
        same = dict(self.res["same"][2])
        self.assertLess(np.median(same["sharp"]), np.median(dict(rank)["sharp"]), txt)

    def test_a_breathier_tone_fails_the_air_gate_and_the_same_does_not(self):
        txt, fails, rank = self.res["airy"]
        self.assertTrue(any(f.split(": ")[1].startswith("AIR") for f in fails), txt)
        self.assertFalse(any("AIR" in f for f in self.res["same"][1]), self.res["same"][0])

    def test_a_drier_tone_fails_the_dry_gate_and_the_same_does_not(self):
        txt, fails, rank = self.res["dry"]
        self.assertTrue(any(f.split(": ")[1].startswith("DRY") for f in fails), txt)
        self.assertFalse(any("DRY" in f for f in self.res["same"][1]), self.res["same"][0])
        self.assertFalse(any("DRY" in f for f in self.res["airy"][1]), self.res["airy"][0])

    def test_a_grainy_level_fails_the_grain_gate(self):
        txt, fails, rank = self.res["grainy"]
        self.assertTrue(any("GRAIN" in f for f in fails), txt)
        self.assertFalse(any("GRAIN" in f for f in self.res["same"][1]), self.res["same"][0])

    def test_an_attack_without_the_accent_is_blunt(self):
        txt, fails, rank = self.res["blunt"]
        self.assertTrue(any("BLUNT" in f for f in fails), txt)
        self.assertFalse(any("BLUNT" in f for f in self.res["same"][1]), self.res["same"][0])


if __name__ == "__main__":
    unittest.main()
