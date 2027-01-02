"""The rules of promotion, tried on made-up answers."""

import json
import pathlib
import tempfile
import unittest

import improve


def answers(marks):
    """marks: {(subject, lang): [right or not, …]}"""
    return {(f"course exercise {lang}", f"{subject}-{i}", "q"): {"group": f"course exercise {lang}", "id": f"{subject}-{i}", "request": "q", "answer": str(m),
            "subject": subject, "level": "x", "lang": lang, "right": None if m else False}
            for (subject, lang), row in marks.items() for i, m in enumerate(row)}


ALL = {"readings": {"before": {"mean": 3, "serious": 2}, "after": {"mean": 4, "serious": 1}}, "final": True, "phone": True}


class Promotion(unittest.TestCase):
    def reasons(self, before, after, **more):
        return improve.judge(improve.paired(answers(before), answers(after)), **{**ALL, **more})

    def test_a_clear_gain_everywhere_is_promoted(self):
        self.assertEqual(self.reasons({("a", "fr"): [0] * 20 + [1] * 20}, {("a", "fr"): [1] * 40}), [])

    def test_luck_is_not_progress(self):
        self.assertTrue(self.reasons({("a", "fr"): [0] * 3 + [1] * 37}, {("a", "fr"): [1] * 40}))

    def test_a_gain_never_hides_a_loss_elsewhere(self):
        before = {("a", "fr"): [0] * 40, ("b", "en"): [1] * 30}
        after = {("a", "fr"): [1] * 40, ("b", "en"): [1] * 22 + [0] * 8}
        self.assertIn("b", " ".join(self.reasons(before, after)))

    def test_nothing_missing_is_forgiven(self):
        before, after = {("a", "fr"): [0] * 40}, {("a", "fr"): [1] * 40}
        for name in ("readings", "final", "phone"):
            self.assertEqual(len(self.reasons(before, after, **{name: None})), 1, name)

    def test_the_same_questions_or_nothing(self):
        with self.assertRaises(SystemExit):
            improve.paired(answers({("a", "fr"): [1] * 3}), answers({("a", "fr"): [1] * 4}))

    def test_names_stay_hidden_until_all_is_read(self):
        with tempfile.TemporaryDirectory() as folder:
            place = pathlib.Path(folder)
            for name, right in (("before", 1), ("after", 0)):
                (place / f"{name}.jsonl").write_text("\n".join(map(json.dumps, answers({("a", "fr"): [right] * 4}).values())))
            improve.blind([place / "before.jsonl", place / "after.jsonl"], folder)
            self.assertNotRegex((place / "pairs.md").read_text(), "before|after")
            key = json.loads((place / "key.json").read_text())
            score = {"relevant": 2, "right": 2, "clear": 1}
            (place / "scores.json").write_text(json.dumps({"1A": score}))
            with self.assertRaises(SystemExit):
                improve.reveal(folder)
            (place / "scores.json").write_text(json.dumps({k: score if key[k] == "after" else {**score, "right": 0} for k in key}))
            told = improve.reveal(folder)
            self.assertEqual((told["before"]["serious"], told["after"]["serious"]), (4, 0))


if __name__ == "__main__":
    unittest.main()
