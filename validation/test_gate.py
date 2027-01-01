"""The gate must let a good model in, and refuse it as soon as one thing is wrong."""
import copy
import unittest

from model_gate import judge

GOOD = {"examples": 100, "exact": 0.8, "no_problem_detected": 1.0, "useful": 0.95, "undetected_differences": 4}
COPY = {"examples": 100, "exact": 0.1, "no_problem_detected": 1.0, "useful": 0.08, "undetected_differences": 90}
PARTS = ["reel_analyse", "reel_scellee", "en_reel_analyse", "en_reel_scellee"]
MODEL = {"results": dict.fromkeys(PARTS, GOOD), "copy_baseline": dict.fromkeys(PARTS, COPY), "model": {"bytes": 50_000_000},
         "peak_memory_mb": 200, "latency_ms_one_thread": {"median": 300}, "phone": {"device": "x"}}


class Gate(unittest.TestCase):
    def test_a_good_model_enters(self):
        self.assertEqual(judge(MODEL), [])

    def test_each_weakness_is_enough_to_refuse(self):
        def change(**values):
            m = copy.deepcopy(MODEL)
            m["results"]["en_reel_scellee"] = {**GOOD, **values}
            return judge(m)
        for values in ({"no_problem_detected": 0.9}, {"useful": 0.6}, {"undetected_differences": 40}, {"examples": 20}):
            with self.subTest(values):
                reasons = change(**values)
                self.assertTrue(reasons and all(r.startswith("anglais") for r in reasons), reasons)

    def test_what_was_not_measured_refuses(self):
        for key in ("phone", "peak_memory_mb", "latency_ms_one_thread"):
            self.assertEqual(len(judge({k: v for k, v in MODEL.items() if k != key})), 1)
        self.assertIn("anglais : non mesuré", judge({**MODEL, "results": {k: GOOD for k in PARTS[:2]}}))


if __name__ == "__main__":
    unittest.main()
