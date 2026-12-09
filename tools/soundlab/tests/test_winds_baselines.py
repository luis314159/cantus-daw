"""The W0 baselines (`subjects/winds-sax/baselines.py`): STK's Saxofony and the cyclone bore,
rendered offline. Each lands within a few cents of the asked note with its fundamental sounding
(not the octave above), and the same note list gives the same bytes."""
import hashlib
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

from common import lab  # noqa: F401

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "subjects" / "winds-sax"))
import baselines as B  # noqa: E402

NOTES = [(58, "mf"), (72, "p"), (49, "ff")]


class Pitch(unittest.TestCase):
    def test_each_model_sounds_the_asked_note(self):
        for model in ("stk", "cyclone"):
            for midi, dyn in NOTES:
                with self.subTest(model=model, midi=midi, dyn=dyn):
                    y, info = B.MODELS[model](midi, dyn, 1.2)
                    c, h, f1 = B.judge_note(y, B.midi_hz(midi))
                    self.assertIsNotNone(c)
                    self.assertLess(abs(c), 3.0)            # cents
                    self.assertGreater(h, -3.0)             # periodic: the harmonics hold the energy
                    self.assertGreater(f1, -30.0)           # the fundamental sounds (not the octave)
                    self.assertTrue(info["ok"])

    def test_stk_untuned_is_the_faithful_port(self):
        # --no-tune renders STK's own delay-line length: within 30 cents of the note at 58 (its
        # tuning error is the reed table's phase; Cantus's tuning takes it out).
        y, info = B.render_stk(58, "mf", 1.2, tune=False)
        self.assertEqual(info["vari_cents"], 0.0)
        self.assertAlmostEqual(info["f_set"], B.midi_hz(58))
        c, _, _ = B.judge_note(y, B.midi_hz(58))
        self.assertLess(abs(c), 30.0)


class Determinism(unittest.TestCase):
    def test_the_same_notes_give_the_same_bytes(self):
        notes = [{"name": "a", "midi": 58, "dyn": "mf", "dur": 0.8}, {"name": "b", "midi": 70, "dyn": "f", "dur": 0.8}]
        tmp = Path(tempfile.mkdtemp(prefix="winds-baselines-"))
        try:
            digests = []
            for run in ("one", "two"):
                B.render(notes, tmp / run, log=lambda *_: None)
                digests.append({p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                                for p in sorted((tmp / run).glob("*"))})
            self.assertEqual(digests[0], digests[1])
            self.assertEqual(len(digests[0]), 5)            # 2 models x 2 notes + baselines.json
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_seeds_differ_by_note(self):
        a, _ = B.render_stk(58, "mf", 0.5, tune=False)
        b, _ = B.render_stk(58, "mf", 0.5, tune=False, seed=7)
        self.assertGreater(float(np.max(np.abs(a - b))), 0.0)


if __name__ == "__main__":
    unittest.main()
