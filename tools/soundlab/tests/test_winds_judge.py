"""The perceptual judge's skeleton (`soundlab/judge.py`) on simulated listeners whose answers
follow known rules: fitted on two thirds, it predicts the held-out third (AUC over the study's
0.8) and names the cue the listener hears; on a listener who guesses it does not pretend to.
The results reader is held on the page's own JSON shape (pref questions, catches)."""
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np

from common import lab  # noqa: F401
from soundlab import judge

KEYS = ["psync.nhr_db", "vibrato.extent_pp_cents", "centroid.mean_hz", "attack.burst_db", "modulation.depth[3]"]


def simulated(n, rule, seed=1, guess=0.15, slip=0.05):
    """n trials: a recording's features and a variant's moved on one key at a time by a graded
    step (as the ladder does). `rule(distance vector) -> P(he hears it)`; heard, he names the
    recording (wrong at `slip`); not heard, he says "can't tell" as the page asks, but guesses
    at `guess` (guess=1: a listener who always guesses)."""
    rng = np.random.default_rng(seed)
    feats, answers, lad = {}, {}, {}
    base = {"psync": {"nhr_db": -25.0}, "vibrato": {"extent_pp_cents": 40.0}, "centroid": {"mean_hz": 900.0},
            "attack": {"burst_db": -10.0}, "modulation": {"depth": [0.1, 0.1, 0.1, 0.1, 0.1]}}
    for i in range(n):
        rec = judge.flatten(base)
        rec = {k: v * (1 + 0.05 * rng.standard_normal()) for k, v in rec.items()}   # notes differ
        var = dict(rec)
        cue = KEYS[i % len(KEYS)]
        step = rng.choice([0.0, 0.25, 0.5, 1.0, 2.0])
        var[cue] = rec[cue] + step * abs(rec[cue]) * 0.5
        t = f"c{i:03d}"
        feats[t] = {"variant": var, "recording": rec}
        d = np.array([abs(var[k] - rec[k]) / abs(rec[k]) for k in KEYS])
        if rng.random() < rule(d):
            answers[t] = 0.0 if rng.random() < slip else 1.0
        elif rng.random() < guess:
            answers[t] = float(rng.random() < 0.5)
        else:
            answers[t] = 0.5
        lad[t] = {"note": {"path": f"note{i % 4}.wav"}, "tag": f"{cue}-{i}", "cue": cue}
    return feats, answers, lad


class Judge(unittest.TestCase):
    def test_the_split_is_a_third_and_stable(self):
        keys = [f"note{i % 7}.wav|tag{i}" for i in range(3000)]
        h = np.array([judge.held_out(k) for k in keys])
        self.assertAlmostEqual(h.mean(), 1 / 3, delta=0.03)
        self.assertEqual(list(h[:50]), [judge.held_out(k) for k in keys[:50]])

    def test_a_listener_who_hears_the_noise(self):
        # he gets it right when the noise moved by more than ~20 % of its level, guesses otherwise
        def rule(d):
            return 1 / (1 + np.exp(-(d[0] - 0.2) * 30))
        feats, answers, lad = simulated(400, rule)
        X, y, held, ids, keys = judge.assemble(feats, answers, lad)
        ev = judge.report(X, y, held, keys)
        self.assertGreater(ev["n"], 100)
        self.assertGreaterEqual(ev["auc"], judge.GATE_AUC)
        self.assertTrue(ev["passes"])
        self.assertLess(ev["logloss"], ev["logloss_constant"])
        self.assertEqual(ev["weights"][0]["key"], "psync.nhr_db")

    def test_a_listener_who_hears_two_cues(self):
        def rule(d):
            return 1 / (1 + np.exp(-(1.5 * d[1] + d[2] - 0.25) * 20))
        feats, answers, lad = simulated(500, rule, seed=4)
        X, y, held, ids, keys = judge.assemble(feats, answers, lad)
        ev = judge.report(X, y, held, keys)
        self.assertGreaterEqual(ev["auc"], judge.GATE_AUC)
        self.assertEqual({w["key"] for w in ev["weights"][:2]}, {"vibrato.extent_pp_cents", "centroid.mean_hz"})

    def test_a_listener_who_hears_nothing(self):
        feats, answers, lad = simulated(400, lambda d: 0.0, seed=7, guess=1.0)
        X, y, held, ids, keys = judge.assemble(feats, answers, lad)
        ev = judge.report(X, y, held, keys)
        self.assertLess(ev["auc"], 0.7)
        self.assertFalse(ev["passes"])

    def test_guessing_caps_the_auc(self):
        # the same ear as the noise listener, but he never says "can't tell": the coin flips on
        # what he cannot hear hold the AUC near 0.6 — why the page asks him not to guess
        def rule(d):
            return 1 / (1 + np.exp(-(d[0] - 0.2) * 30))
        feats, answers, lad = simulated(400, rule, guess=1.0)
        X, y, held, ids, keys = judge.assemble(feats, answers, lad)
        ev = judge.report(X, y, held, keys)
        self.assertLess(ev["auc"], 0.75)

    def test_chance_is_the_floor(self):
        w, b = np.array([0.0]), -50.0
        self.assertAlmostEqual(float(judge.predict(np.zeros((1, 1)), w, b)[0]), 0.5, places=6)

    def test_reading_the_page_results(self):
        tokens = {"tA": "variant", "tB": "recording", "tC": "recording"}
        res = {"kit": "sax-cal-x", "pref": [
            {"phrase": "c01", "one": "tA", "two": "tB", "choice": "two"},       # right
            {"phrase": "c02", "one": "tB", "two": "tA", "choice": "two"},       # wrong
            {"phrase": "c03", "one": "tA", "two": "tB", "choice": "same"},      # can't tell
            {"phrase": "c04", "one": "tA", "two": "tB", "choice": None},        # unanswered
            {"phrase": "c01", "one": "tB", "two": "tC", "choice": "same"},      # a catch, passed
            {"phrase": "c02", "one": "tC", "two": "tB", "choice": "one"}]}      # a catch, failed
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "r.json"
            p.write_text(json.dumps({"results": res}), encoding="utf-8")
            ans, catch = judge.read_results(p, tokens)
        self.assertEqual(ans, {"c01": 1.0, "c02": 0.0, "c03": 0.5})
        self.assertEqual(catch, [1, 2])

    def test_flatten_and_distances(self):
        f = judge.flatten({"a": {"x": 1.0, "v": [1.0, None, 3.0], "flag": True}, "_errors": {"b": "x"}})
        self.assertEqual(f, {"a.x": 1.0, "a.v[0]": 1.0, "a.v[2]": 3.0})
        sc = judge.scales([{"k": 0.0}, {"k": 2.0}, {"k": 4.0}])
        d = judge.distances({"k": 1.0}, {"k": 3.0}, sc, ["k", "missing"])
        self.assertAlmostEqual(d[0], 2.0 / (1.4826 * 2.0))
        self.assertEqual(d[1], 0.0)


if __name__ == "__main__":
    unittest.main()
